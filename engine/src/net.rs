//! ONNX-Netz-Inferenz via tract-onnx (Network-Modus, Phase B).
//!
//! Lädt ein nach ONNX exportiertes MosaicNet (`export_onnx.py`) und liefert
//! `(policy_logits[NUM_ACTIONS], value[1], moon_logits[5], points[1])`, die
//! Ausgaenge per NAME erkannt (K7, `CoreOutputs`; `moon` optional, dann leer).
//! `value` treibt bei `ACTIVE_LEAF=Net` (Stufe 2, Standard) tatsächlich die
//! PUCT-Suche (`net_mcts.rs::make_node`, `value_to_win_prob`) -- KORRIGIERT
//! ggü. frühem Kommentarstand hier, der noch von der Vor-Value-Head-
//! Rückholung stammte (siehe stage2_investigation.md für die Historie).
//! `points` bleibt reines Trainings-Zusatzsignal, wird in der Suche nirgends
//! gelesen. Frühere `dome_slot`/`dome_rotation`-Faktorisierungsköpfe (Baustein
//! A) sind mit Baustein B (zweistufiger Kuppel-Suchknoten, `game.rs`
//! `ChooseDomeSlot`/`ChooseDomeRotation`) entfallen -- die Slot/Rotations-Wahl
//! bekommt jetzt jeweils eigene Policy-IDs statt einer Prior-Faktorisierung.
//! Reines Rust — keine libtorch/onnxruntime-Abhängigkeit. `eval()` bleibt
//! Batch=1 (eine Stellung pro Forward). Paket 1 (Inferenz-Batching,
//! 2026-07-22) ergänzt `eval_pair()` mit einem eigenen, fest auf Batch=2
//! optimierten Plan -- für die Mover-/geflippte-Perspektive-Doppelauswertung
//! an jedem Suchblatt (`net_mcts.rs::make_node`/`net_leaf_eval`), damit dafür
//! EIN ONNX-Graph-Durchlauf statt zwei sequenzieller Batch=1-Aufrufe bezahlt
//! wird. Fixer Batch=2-Shape statt symbolischer Achse: `eval_pair` braucht
//! immer GENAU 2 Positionen, ein fester Shape lässt tract dieselben
//! Optimierungen (Constant-Folding etc.) wie beim Batch=1-Plan durchführen --
//! eine symbolische Batch-Achse böte hier keinen Vorteil (Batch ist nie etwas
//! anderes als 2), risikiert aber, dass manche Op-Typen (batchabhängige
//! Reshape/Broadcast-Zielformen) schlechter optimiert werden.

use tract_onnx::prelude::*;
use tract_onnx::tract_hir::infer::Factoid;
use tract_onnx::tract_hir::internal::DimLike;

/// Bindeglied zu `net_ort.rs` (Weg B) fuer `eval_batch` -- ZWEI Varianten je
/// nach `ort_cuda_probe`-Feature, damit `net.rs` UNBEDINGT `try_eval_batch`
/// aufrufen kann, ohne selbst zu wissen, ob `ort` ueberhaupt im
/// Abhaengigkeitsbaum ist (`ort` bleibt optional, siehe `Cargo.toml`). Bei
/// aktivem Feature: Knopf pruefen, ORT-CUDA versuchen, bei Fehler EINMAL
/// warnen und `None` liefern (Aufrufer faellt weiter auf tract
/// zurueck). Bei fehlendem Feature: `net_ort` existiert nicht einmal als
/// Modul (siehe `lib.rs`), diese Funktion ist dann ein reiner
/// Kompilierzeit-No-Op (wird zu einem `None`-Literal weginlined).
#[cfg(feature = "ort_cuda_probe")]
mod ort_cuda_hook {
    use super::Net;

    pub(super) fn try_eval_batch(
        net: &Net,
        feats: &[&[f32]],
    ) -> Option<Vec<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>> {
        if !crate::net_ort::ort_cuda_enabled() {
            return None;
        }
        match crate::net_ort::eval_batch_via_ort_cuda(net, feats) {
            Ok(rows) => Some(rows),
            Err(e) => {
                crate::net_ort::warn_ort_cuda_fallback_once(&e);
                None
            }
        }
    }

    /// Ownership-Verbraucher Teil 1: Pendant fuer den 6-Tupel-Vertrag
    /// (`opp_points` + `ownership`), siehe `Net::eval_batch_ex`.
    #[allow(clippy::type_complexity)]
    pub(super) fn try_eval_batch_ex(
        net: &Net,
        feats: &[&[f32]],
    ) -> Option<Vec<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>> {
        if !crate::net_ort::ort_cuda_enabled() {
            return None;
        }
        match crate::net_ort::eval_batch_ex_via_ort_cuda(net, feats) {
            Ok(rows) => Some(rows),
            Err(e) => {
                crate::net_ort::warn_ort_cuda_fallback_once(&e);
                None
            }
        }
    }
}
#[cfg(not(feature = "ort_cuda_probe"))]
mod ort_cuda_hook {
    use super::Net;

    pub(super) fn try_eval_batch(
        _net: &Net,
        _feats: &[&[f32]],
    ) -> Option<Vec<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>> {
        None
    }

    #[allow(clippy::type_complexity)]
    pub(super) fn try_eval_batch_ex(
        _net: &Net,
        _feats: &[&[f32]],
    ) -> Option<Vec<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>> {
        None
    }
}

// tract 0.23: `into_runnable()` liefert `Arc<TypedRunnableModel>` statt `SimplePlan`
// (Umstieg 2026-11-22, PREREG_entity_attention_architecture.md par.7b).
type Model = std::sync::Arc<TypedRunnableModel>;
/// Roh geparster (noch nicht Shape-fixierter) Graph, wie ihn `model_for_path`
/// liefert -- Basis für `with_input_fact`, egal ob Flat- oder Planes-Pfad.
type RawModel = InferenceModel;

/// Deklarierte Input-Form eines geladenen Netzes (Task #11 Phase 1+2,
/// 2D-Encoder-Kompatibilitätsschicht). Wird EINMAL beim Laden aus der ONNX-
/// Datei selbst bestimmt (`detect_layout`, per `probe_input_shape`-Beispiel
/// belegt: tract liefert die deklarierte, nicht-Batch-Dimension konkret,
/// die Batch-Achse bleibt erwartungsgemäß symbolisch) -- NICHT aus
/// `features::INPUT_SIZE` erraten. Rang 2 `[batch, N]` = der bisherige
/// flache Pfad (alle Bestandsmodelle v1..v18, N=708). Rang 4
/// `[batch, C, H, W]` = der Ein-Input-2D-Pfad (Phase 1, nie trainiert).
/// ZWEI Inputs (Rang 4 `[batch,C,H,W]` gefolgt von Rang 2 `[batch,F]`) =
/// `PlanesPlusFlat`, der tatsächlich trainierte Phase-2-2D-Pfad
/// (`Mosaic2DNet`, siehe archive/design_2d_encoder.md Abschnitt 8 Phase-2-
/// Entscheidung: Voll-Broadcast auf ein Rang-4-Tensor verworfen, eval_pair
/// brach dabei auf das 6,5-fache ein -- zwei getrennte Inputs bleiben
/// günstig). Jede andere Kombination ist ein Fehler -- bewusst kein
/// stiller Fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputLayout {
    Flat(usize),
    Planes { c: usize, h: usize, w: usize },
    /// Zwei ONNX-Graph-Inputs: Input 0 = Planes `[batch,c,h,w]` (Conv-Zweig),
    /// Input 1 = Flat `[batch,flat]` (der bestehende 708er `state_to_tensor`-
    /// Vektor, unveraendert). `eval`/`eval_pair` erwarten weiterhin EINEN
    /// zusammenhaengenden `&[f32]`-Puffer pro Sample -- Konvention: Planes-
    /// Teil (c*h*w Werte) gefolgt vom Flat-Teil (flat Werte), intern beim
    /// Tensor-Bau in zwei ONNX-Inputs gesplittet (siehe `build_inputs`).
    PlanesPlusFlat { c: usize, h: usize, w: usize, flat: usize },
}

impl InputLayout {
    /// Gesamtzahl der Eingabe-Floats pro Sample -- die Länge, die
    /// `eval`/`eval_pair` von ihrem `&[f32]`-Argument je Position erwarten.
    fn flat_len(&self) -> usize {
        match *self {
            InputLayout::Flat(n) => n,
            InputLayout::Planes { c, h, w } => c * h * w,
            InputLayout::PlanesPlusFlat { c, h, w, flat } => c * h * w + flat,
        }
    }

    /// Fixiert die Input-Fact(s) von `base` auf `batch` gemäß diesem Layout
    /// -- ein `with_input_fact`-Aufruf je ONNX-Graph-Input. Ersetzt das
    /// frühere `fact_for_batch` (Ein-Input-only), gemeinsame Stelle für
    /// `build_from_layout`s Batch=1- und Batch=2-Plan.
    fn apply_input_facts(&self, base: RawModel, batch: usize) -> TractResult<RawModel> {
        match *self {
            InputLayout::Flat(n) => base.with_input_fact(0, f32::fact([batch, n]).into()),
            InputLayout::Planes { c, h, w } => {
                base.with_input_fact(0, f32::fact([batch, c, h, w]).into())
            }
            InputLayout::PlanesPlusFlat { c, h, w, flat } => base
                .with_input_fact(0, f32::fact([batch, c, h, w]).into())?
                .with_input_fact(1, f32::fact([batch, flat]).into()),
        }
    }
}

/// Oberste Batchgroesse, fuer die `eval_batch` einen fest optimierten Plan
/// vorhaelt (Perf-Auftrag, 2026-08-02: Gumbel-Wurzel-Kandidaten-Buendelung).
/// URSPRUENGLICH exakt `net_mcts::GUMBEL_TOP_M` (16) gespiegelt, weil das
/// damals der EINZIGE Aufrufer mit N>2 war (`m_prime <= GUMBEL_TOP_M`).
///
/// Angehoben auf **128** (Verschraenkungs-Auftrag "dann leg los",
/// 2026-08-12, `net_batcher.rs`): der Sammel-Faden buendelt jetzt Zeilen
/// VIELER GLEICHZEITIGER Suchen zu einem `eval_batch`-Aufruf, dessen
/// Ober-Grenze nicht mehr an `GUMBEL_TOP_M` haengt, sondern an der
/// tatsaechlich erreichbaren Fadenzahl. Begruendung fuer GENAU 128, nicht
/// mehr, nicht weniger:
/// - `evaluations/interleave_batch_probe.json::verdict` nennt 128 explizit
///   als den Punkt, an dem die (separat zu bewertende) GPU-Gewinnzone
///   beginnt -- der natuerliche Ziel-Deckel fuer DIESEN Kanal.
/// - Ladezeit-Kosten GEMESSEN (nicht geschaetzt), `examples/
///   net_load_time_probe.rs`, Modell `alphazero_v20_2d_opp_brierbest.onnx`:
///   16 Plaene -> 0,293s, 128 Plaene -> 1,927s (+1,634s einmalig beim
///   Laden). Gegen eine Selfplay-Laufzeit von Minuten bis Stunden (siehe
///   `evaluations/selfplay_time_profile.json`: 500,6s fuer nur 30 Partien)
///   ist das vernachlässigbar.
/// - `eval_batch(128)` selbst (EIN Aufruf, tract/CPU): 30,167ms GEMESSEN --
///   skaliert nahezu LINEAR mit der Batchgroesse (128/16=8x Groesse,
///   30,167/3,333=9,05x Zeit) -- CPU-Batching bringt (anders als GPU) keinen
///   Sub-Linear-Gewinn; das rechtfertigt, den Deckel nicht ÜBER die
///   tatsaechlich angepeilte Ziel-Batchgroesse hinaus aufzublasen, nur weil
///   es ginge.
/// - Speicherkosten der zusaetzlichen Plaene NICHT einzeln gemessen
///   (ungeprueft) -- das Modell selbst ist klein (9MB ONNX), und der
///   RAM-Spielraum fuer die parallele Suche ist grosszuegig (`interleave_
///   batch_probe.json`: 16 GiB Deckel fuer bis zu 10782 gleichzeitige
///   Suchbaeume), Indiz fuer geringes Risiko, kein Beleg.
///
/// ABSICHTLICH als eigene lokale Konstante dupliziert statt aus
/// `net_mcts::GUMBEL_TOP_M` importiert (unveraendert bei 16): `net.rs` ist
/// die tiefere Schicht (net_mcts.rs haengt von net.rs/net_batcher.rs ab,
/// nicht umgekehrt), ein Re-Import wuerde diese Schichtung umkehren. Jedes
/// `net_mcts`-`m_prime` bleibt per Konstruktion `<= GUMBEL_TOP_M=16 <=
/// EVAL_BATCH_MAX_N` -- unbetroffen von der Anhebung. `eval_batch`/der
/// Sammel-Faden (`net_batcher.rs::configured_batch_max`) fallen fuer
/// N > `EVAL_BATCH_MAX_N` weiterhin auf einen klaren Fehler zurueck (kein
/// stiller Bug).
pub const EVAL_BATCH_MAX_N: usize = 128;

/// Feste Batch-Plaene fuer `eval_batch*` (`N in 1..=EVAL_BATCH_MAX_N`), je N
/// beim ersten Gebrauch gebaut (2026-12-01, par.10.15). Bis dahin wurden alle
/// 128 Plaene beim Laden eager gebaut (Begruendung damals: ein lazy Cache
/// braeuchte `Mutex`/`RefCell`); `OnceLock` je N ist `Sync`, sperrt nur
/// waehrend des einmaligen Baus dieses einen N und laesst `.run()` frei.
pub(crate) struct BatchPlans {
    base: RawModel,
    layout: InputLayout,
    plans: Vec<std::sync::OnceLock<Model>>,
}

impl BatchPlans {
    fn new(base: RawModel, layout: InputLayout) -> BatchPlans {
        BatchPlans { base, layout, plans: (0..EVAL_BATCH_MAX_N).map(|_| std::sync::OnceLock::new()).collect() }
    }

    /// Plan fuer Batch `n`; Fehler fuer `n` ausserhalb `1..=EVAL_BATCH_MAX_N`.
    fn get(&self, n: usize) -> TractResult<&Model> {
        if !(1..=EVAL_BATCH_MAX_N).contains(&n) {
            return Err(TractError::msg(format!(
                "eval_batch_ex: kein vorgebauter Plan fuer N={n} (gueltig: 1..={EVAL_BATCH_MAX_N})"
            )));
        }
        let cell = &self.plans[n - 1];
        if let Some(m) = cell.get() {
            return Ok(m);
        }
        let plan = self.layout.apply_input_facts(self.base.clone(), n)?.into_optimized()?.into_runnable()?;
        Ok(cell.get_or_init(|| plan))
    }

    /// Anzahl bisher gebauter Plaene (Tests, Diagnose).
    #[allow(dead_code)]
    pub(crate) fn built(&self) -> usize {
        self.plans.iter().filter(|c| c.get().is_some()).count()
    }
}

/// Geladenes, optimiertes Netz (thread-safe → über rayon teilbar).
pub struct Net {
    model: Model,
    /// Zweiter Plan, Batch fix = 2 (Paket 1, siehe Modul-Kommentar).
    model_pair: Model,
    /// Zusaetzliche fest optimierte Plaene fuer `eval_batch(N)`,
    /// `N in 1..=EVAL_BATCH_MAX_N` -- exakt dieselbe Technik wie
    /// `model`/`model_pair` (`with_input_fact` auf einen KONKRETEN Batch-Wert
    /// statt einer symbolischen Achse, dann `into_optimized().into_runnable()`).
    /// Bis 2026-12-01 EAGER beim Laden gebaut (Perf-Auftrag 2026-08-02, mit der
    /// Begruendung, ein lazy Cache braeuche `Mutex`/`RefCell`); seitdem je N
    /// beim ersten Gebrauch ueber `OnceLock` (`BatchPlans`), das `Sync` ist und
    /// `.run()` nicht sperrt.
    model_batch: BatchPlans,
    input_size: usize,
    layout: InputLayout,
    /// Task #28 (`PREREG_task28_aggression.md`, Engine-Vertrag): `true`, wenn
    /// die geladene ONNX-Datei einen ZUSAETZLICHEN Output namens
    /// `"opp_points"` deklariert (Gegner-Punkte-Kopf, hinter allen
    /// bestehenden Outputs angehaengt) -- per Output-NAME erkannt
    /// (`detect_opp_head`), nicht nur per Output-Anzahl, damit ein spaeterer
    /// weiterer Aux-Kopf diese Erkennung nicht bricht. Einmalig beim Laden
    /// bestimmt (siehe `build_from_layout`), danach nur noch gelesen --
    /// Index des `opp_points`-Outputs im ONNX-Graphen (per Namens-Erkennung
    /// beim Laden, `None` = Legacy-Modell ohne den Kopf). AUDIT-F1
    /// 2026-08-05: `eval_ex`/`eval_pair_ex`/`eval_batch_ex` extrahieren ueber
    /// DIESEN Index -- vorher wurde positionsbasiert `out[4]` gelesen, das
    /// ist aber der `ownership`-Head (opp_points liegt real auf Index 5).
    opp_head_index: Option<usize>,
    /// Ownership-Verbraucher Teil 1 (`PREREG_ownership_consumer.md` §1/§5
    /// Punkt 6): Index des `ownership`-Outputs im ONNX-Graphen, per
    /// Namens-Erkennung beim Laden bestimmt (`detect_own_head`), `None` bei
    /// einem Netz ohne den Kopf. GENAU dasselbe Muster wie
    /// `opp_head_index` -- Name statt Position, damit ein weiterer Aux-Kopf
    /// (points_dist/value_wdl_logits/opp_points haengen alle HINTER
    /// `ownership`, siehe `export_onnx.py:121ff`) die Erkennung nicht bricht.
    ///
    /// KOPFBREITE wird hier BEWUSST NICHT geprueft: der amtierende Champion
    /// `v21_2d_brierbest` traegt einen 72 breiten (untrainierten) Kopf, die
    /// Sweep-Checkpoints einen 140 breiten (72 Feld + 68 Konjunktionen, siehe
    /// `neural_net.py:1836-1848`). Beide muessen ladbar bleiben; ueber die
    /// Brauchbarkeit entscheidet der VERBRAUCHER
    /// (`net_mcts::ownership_leaf_shift`), nicht der Lader.
    own_head_index: Option<usize>,
    /// K7 (`PREREG_entity_search_generations.md` par.6): Indizes der
    /// Kernausgaenge policy/value/points (Pflicht) und moon (optional), beim
    /// Laden per NAME bestimmt (`detect_core_outputs`). Bis 2026-11-30 las
    /// `net.rs` diese vier rein positionell als `out[0..3]`; ein Netz ohne
    /// Mondkopf haette damit `points` als Mond und den naechsten Ausgang als
    /// `points` gelesen.
    core: CoreOutputs,
    /// Breite des Policy-Ausgangs (`out[core.policy]`), beim Laden AUS DEM ONNX gelesen
    /// (`detect_policy_width`) -- `None`, wenn die Fact des Ausgangs nicht
    /// konkret ist (kein bekanntes Export-Modell, siehe `detect_policy_width`).
    ///
    /// WOFUER: Weg A / R3 (`PREREG_moon_stack_order.md` par.12.6 Bauvorgabe 1,
    /// Regel `project_2d_encoder_must_be_additive`). Die Engine bildet IDs
    /// gegen [`crate::net_mcts::NUM_ACTIONS`] (414); ein Bestandsnetz hat aber
    /// nur 406 Ausgaenge. Statt Altnetze zu verwaisen, entscheidet DIESE Zahl,
    /// ob eine Seite die beiden zusaetzlichen Entscheidungsknoten ueberhaupt
    /// bekommt (`net_mcts::net_supports_extended_action_nodes`).
    policy_width: Option<usize>,
    /// Eingangsfassung (g2-b13, `input_rescale.rs`), beim Laden aus den
    /// ONNX-Metadaten gelesen (`mosaic.input_rescale`). Fehlt die Kennung:
    /// `Legacy`; unbekannter Wert: Ladefehler. Die Umrechnung selbst steht im
    /// Graphen (Weg B); tract/ORT skalieren nichts, die Merkmalsbauer liefern
    /// roh. Der native Pfad liest dieselbe Kennung (`entity_infer.rs`).
    input_scaling: crate::input_rescale::InputScaling,
    /// Merkmalsformel (`feature_formula.rs`), beim Laden aus den ONNX-Metadaten
    /// gelesen (`mosaic.feature_formula`). Fehlt die Kennung: Formel 1 (Bestand);
    /// unbekannter Wert: Ladefehler. `features::features_for_net` reicht sie an den
    /// Direktpfad; sie haengt am Netz, nicht an der Inferenzart (tract, ORT, nativ).
    feature_formula: crate::feature_formula::FeatureFormula,
    /// Dateipfad, unter dem dieses Netz geladen wurde (Weg B, `net_ort.rs`
    /// braucht ihn, um AUSSERHALB von tract eine eigene ORT-CUDA-Session auf
    /// derselben `.onnx`-Datei aufzubauen -- tract selbst haelt den Pfad
    /// nirgends vor, nur den geparsten Graphen). Rein additiv: kein
    /// bestehender Aufrufer liest dieses Feld.
    // Nur der ort_cuda_probe-Pfad liest dieses Feld -- ohne das Feature ist
    // es bewusst tot statt hinter cfg versteckt (Struktur-Layout stabil).
    #[cfg_attr(not(feature = "ort_cuda_probe"), allow(dead_code))]
    onnx_path: String,
    /// Eigene Entity-Inferenz (`entity_infer.rs`), nur bei
    /// `MOSAIC_ENTITY_NATIVE=1` UND einem Entity-ONNX (Einzelnetz, Akteur/Kritiker
    /// oder Zwei-Tuerme, `build_entity_native`) gesetzt. `Some` ersetzt
    /// in allen `eval*`-Methoden den tract-Lauf (ORT-CUDA behaelt Vorrang).
    native: Option<crate::entity_infer::EntityNet>,
    /// Aufrufzaehler dieses Netzes (Diagnose, nur bei
    /// `MOSAIC_PROFILE_SELFPLAY=1`; `profiling.rs` `NetCallStats`).
    stats: crate::profiling::selfplay_profile::NetCallStats,
}

impl Drop for Net {
    fn drop(&mut self) {
        self.stats.publish(&self.onnx_path, self.native.is_some());
    }
}

static ENTITY_NATIVE_ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// `MOSAIC_ENTITY_NATIVE=1` schaltet die eigene Entity-Inferenz ein (Default
/// AUS, nur der exakte Wert "1"). Einmal je Prozess gelesen.
pub fn entity_native_enabled() -> bool {
    *ENTITY_NATIVE_ENABLED
        .get_or_init(|| matches!(std::env::var("MOSAIC_ENTITY_NATIVE").ok().as_deref().map(str::trim), Some("1")))
}

/// Toleranz der Lade-Selbstpruefung nativ gegen tract (max. absolute
/// Abweichung je Ausgang auf vier synthetischen Eingaben). Ueberschritten ->
/// Ladefehler statt stillem Rueckfall.
const ENTITY_NATIVE_SELFCHECK_TOL: f32 = 1e-3;

/// Eine Zeile im 6er-Vertrag von `eval_batch_ex`
/// (policy, value, moon, points, opp_points, ownership).
///
/// `value` ist `[value]`, bei einem Netz mit dem Margin-Zusatzausgang `value_p`
/// (seit 2026-12-02) `[value, value_p]` -- in ALLEN `eval*`-Vertraegen, tract,
/// nativ und ORT gleich (`CoreOutputs::value_p`). Suchwert-Leser nehmen
/// `value[0]`, P(Sieg) liest [`value_p_of`].
pub(crate) type ExRow = (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>);

impl Net {
    /// Task #28: `true`, wenn dieses geladene Netz den optionalen
    /// `opp_points`-Output hat (siehe `opp_head_index`-Feld-Doku).
    pub fn has_opp_head(&self) -> bool {
        self.opp_head_index.is_some()
    }
    /// Ownership-Verbraucher Teil 1: `true`, wenn dieses geladene Netz einen
    /// `ownership`-Output hat (siehe `own_head_index`-Feld-Doku). Sagt NICHTS
    /// ueber Breite oder Guete des Kopfes aus.
    pub fn has_own_head(&self) -> bool {
        self.own_head_index.is_some()
    }
    /// K7: `true`, wenn dieses geladene Netz einen `moon`-Ausgang hat. Ohne
    /// ihn liefern alle `eval*`-Methoden einen LEEREN Mond-Vektor; die Leser
    /// (`net_mcts`: Plackett-Luce-Fan-out, `net_moon_scores`, Nachsuche)
    /// fuellen dann Nullen auf, also Gleichverteilung bzw. kanonische
    /// Reihenfolge.
    pub fn has_moon_head(&self) -> bool {
        self.core.moon.is_some()
    }

    /// K7: die beim Laden bestimmten Kernausgangs-Indizes. `pub(crate)` und
    /// nur fuer `net_ort.rs`, aus demselben Grund wie `opp_head_index` unten.
    #[cfg_attr(not(feature = "ort_cuda_probe"), allow(dead_code))]
    pub(crate) fn core_outputs(&self) -> CoreOutputs {
        self.core
    }

    /// ONNX-Ausgabeindex des `opp_points`- bzw. `ownership`-Kopfes (`None` =
    /// kein solcher Output). `pub(crate)` und NUR fuer `net_ort.rs`: der
    /// ORT-Kanal liest dieselben Ausgaenge aus einem EIGENEN Graphen und
    /// braucht dafuer dieselbe (namensbasiert beim Laden bestimmte)
    /// Index-Auskunft wie der tract-Pfad -- sonst haetten die beiden Backends
    /// unterschiedliche Annahmen, genau der AUDIT-F1-Fehler von 2026-08-05.
    #[cfg_attr(not(feature = "ort_cuda_probe"), allow(dead_code))]
    pub(crate) fn opp_head_index(&self) -> Option<usize> {
        self.opp_head_index
    }
    #[cfg_attr(not(feature = "ort_cuda_probe"), allow(dead_code))]
    pub(crate) fn own_head_index(&self) -> Option<usize> {
        self.own_head_index
    }
    /// Deklariertes Input-Layout dieses geladenen Netzes (Task #11 Phase 2,
    /// M3.5: Engine-Verdrahtung) -- Aufrufer nutzen dies, um pro Netz die
    /// passende Feature-Erzeugung zu waehlen (`features::features_for_net`),
    /// statt fest verdrahtet den flachen 708er-Pfad anzunehmen. `Copy`, also
    /// billig per Wert zurueckgegeben.
    pub fn layout(&self) -> InputLayout {
        self.layout
    }

    /// Gesamtlaenge des `&[f32]`-Merkmalspuffers je Position, den
    /// `eval`/`eval_pair`/`eval_batch` erwarten (= `layout().flat_len()`,
    /// hier nur oeffentlich gemacht -- Aufrufer ausserhalb von `net.rs`
    /// (`net_ort.rs`-/`net_batcher.rs`-Tests) brauchen diese Groesse, ohne
    /// `InputLayout::flat_len` selbst oeffentlich machen zu muessen). Rein
    /// additiv, keine bestehende Aufrufstelle betroffen.
    pub fn input_size(&self) -> usize {
        self.input_size
    }

    /// Breite des Policy-Ausgangs dieses Netzes (siehe Feld `policy_width`).
    /// `None` = nicht aus dem ONNX bestimmbar; Aufrufer behandeln das wie ein
    /// Altnetz (konservativ, also OHNE die zusaetzlichen Knoten).
    pub fn policy_width(&self) -> Option<usize> {
        self.policy_width
    }

    /// Eingangsfassung dieses Netzes (siehe Feld `input_scaling`).
    pub fn input_scaling(&self) -> crate::input_rescale::InputScaling {
        self.input_scaling
    }

    /// Merkmalsformel dieses Netzes (siehe Feld `feature_formula`).
    pub fn feature_formula(&self) -> crate::feature_formula::FeatureFormula {
        self.feature_formula
    }

    /// Dateipfad, unter dem dieses Netz geladen wurde (siehe `onnx_path`-
    /// Feld-Doku). `pub(crate)` -- nur `net_ort.rs` braucht das ausserhalb
    /// dieser Datei, kein Grund, es weiter als das nach aussen zu tragen.
    #[cfg_attr(not(feature = "ort_cuda_probe"), allow(dead_code))]
    pub(crate) fn onnx_path(&self) -> &str {
        &self.onnx_path
    }

    /// Lädt ein ONNX-Netz; `input_size` muss zur Feature-Länge passen
    /// (siehe `features::INPUT_SIZE` — dort übergeben, nicht hier hardcoden).
    /// Baut aus derselben geparsten Graph-Struktur ZWEI unabhängig optimierte
    /// Pläne (Batch=1 für `eval`, Batch=2 für `eval_pair`) -- ein `.clone()`
    /// vor dem jeweiligen `with_input_fact`/`into_optimized`, kein zweites
    /// Parsen der Datei von der Platte nötig.
    ///
    /// UNVERÄNDERTES Verhalten ggü. vor Task #11 (Phase 1, 2D-Encoder-
    /// Kompatibilitätsschicht): erzwingt weiterhin IMMER Rang 2 `[batch,
    /// input_size]`, unabhängig davon, was die ONNX-Datei selbst deklariert
    /// -- alle 8 bestehenden Aufrufstellen (`lib.rs`, `py.rs`, `self_play.rs`,
    /// `net_mcts.rs`, `round_transition_deep.rs`, Beispiele) bleiben also
    /// byte-identisch unangetastet. Teilt sich die eigentliche Lade-Logik nur
    /// intern mit `load_auto` (`build_from_layout`) -- kein zweiter,
    /// abweichender Codepfad.
    pub fn load(path: &str, input_size: usize) -> TractResult<Net> {
        let base: RawModel = tract_onnx::onnx().model_for_path(path)?;
        Net::build_from_layout(base, InputLayout::Flat(input_size), path)
    }

    /// Neuer Konstruktor (Task #11 Phase 1): liest die deklarierte Input-Form
    /// AUS DEM MODELL selbst statt sie vom Aufrufer zu verlangen. Rang 2
    /// `[_, N]` -> `InputLayout::Flat(N)` (bestehendes Verhalten, N=708 für
    /// alle Bestandsmodelle -- `Net::load(path, 708)` und `Net::load_auto(path)`
    /// sind für diese Modelle bit-identisch, siehe
    /// `examples/net_load_auto_backcompat.rs`). Rang 4 `[_, C, H, W]` ->
    /// `InputLayout::Planes` (neuer 2D-Pfad). Jeder andere Rang/nicht-konkrete
    /// Nicht-Batch-Dimension ist ein harter Fehler.
    pub fn load_auto(path: &str) -> TractResult<Net> {
        let base: RawModel = tract_onnx::onnx().model_for_path(path)?;
        let layout = detect_layout(&base)?;
        Net::build_from_layout(base, layout, path)
    }

    /// Wie [`Net::load_auto`], aber mit eingeschalteter nativer Entity-Inferenz
    /// unabhaengig von `MOSAIC_ENTITY_NATIVE` (Tests, Paritaets-Werkzeug).
    /// Kein Entity-Netz -> Fehler.
    pub fn load_auto_forcing_native(path: &str) -> TractResult<Net> {
        let mut net = Net::load_auto(path)?;
        if net.native.is_none() {
            net.native = build_entity_native(net.layout, path, &net.model_batch, net.core, net.opp_head_index)?;
        }
        if net.native.is_none() {
            return Err(TractError::msg(format!("{path}: kein Entity-Netz, native Inferenz nicht anwendbar")));
        }
        Ok(net)
    }

    /// Gemeinsamer Bauschritt für `load`/`load_auto`: fixiert die Input-Fact
    /// auf Batch=1 (für `model`) bzw. Batch=2 (für `model_pair`) gemäß
    /// `layout`, dann `into_optimized().into_runnable()` -- exakt dieselbe
    /// Operationsfolge, die `load` vor Task #11 direkt (unfaktoriert) ausführte.
    /// `path` NEU (Weg B): nur fuer das `onnx_path`-Feld durchgereicht, sonst
    /// unveraendert -- tract selbst braucht den Pfad hier nicht mehr, `base`
    /// ist schon der geparste Graph.
    fn build_from_layout(base: RawModel, layout: InputLayout, path: &str) -> TractResult<Net> {
        // Task #28: NUR am rohen, noch nicht optimierten Graph zuverlaessig
        // lesbar (`into_optimized()` kann Outlet-Reihenfolge/-Labels
        // veraendern) -- analog zu `detect_layout`, das aus demselben Grund
        // ebenfalls vor jedem `apply_input_facts`/`into_optimized` laeuft.
        let opp_head_index = detect_opp_head(&base)?;
        // Ownership-Verbraucher Teil 1: gleiche Stelle, gleiche Begruendung.
        let own_head_index = detect_own_head(&base)?;
        // K7: Kernausgaenge per Name, gleiche Stelle, gleiche Begruendung.
        let core = detect_core_outputs(&base)?;
        // g2-b13: Eingangsfassung aus den ONNX-Metadaten (eigener Protobuf-Lauf,
        // `model_for_path` reicht die Metadaten nicht weiter). Unbekannter Wert
        // oder doppelter Schluessel: Ladefehler, nie stiller Bestand.
        let input_scaling = crate::input_rescale::read_onnx_input_scaling(path).map_err(TractError::msg)?;
        // Merkmalsformel (`feature_formula.rs`): gleiche Stelle, gleiche Regel.
        let feature_formula = crate::feature_formula::read_onnx_feature_formula(path).map_err(TractError::msg)?;
        let model = layout
            .apply_input_facts(base.clone(), 1)?
            .into_optimized()?
            .into_runnable()?;
        let model_pair = layout
            .apply_input_facts(base.clone(), 2)?
            .into_optimized()?
            .into_runnable()?;
        // `eval_batch`-Plaene (Perf-Auftrag, 2026-08-02): EAGER fuer
        // `N in 1..=EVAL_BATCH_MAX_N` gebaut, siehe `model_batch`-Feld-
        // Kommentar fuer die Sync-Begruendung. `N=1`/`N=2` dupliziert bewusst
        // `model`/`model_pair` (eigener, unabhaengiger Plan) -- haelt
        // `eval_batch` als eigenstaendigen Pfad einfach/isoliert von
        // `eval`/`eval_pair`, minimal messbarer Mehraufwand beim Laden (siehe
        // `examples/eval_batch_build_cost.rs`), aber NULL Risiko fuer die
        // bestehenden `eval`/`eval_pair`-Pfade (komplett unangetastet).
        // 2026-12-01 (par.10.15, Vorschlag 2 aus par.10.13): die Plaene werden
        // NICHT mehr eager gebaut, sondern je `N` beim ersten Gebrauch
        // (`BatchPlans`, `OnceLock` je N -- `Sync` ohne Lock um `.run()`).
        // Derselbe Bauweg (`apply_input_facts` + `into_optimized` +
        // `into_runnable`) auf derselben geparsten Basis, also derselbe Plan;
        // gebaut werden nur die Batchgroessen, die der Lauf wirklich benutzt
        // (mit eigener Inferenz nur N = 4 fuer die Lade-Selbstpruefung).
        let model_batch = BatchPlans::new(base, layout);
        let policy_width = detect_policy_width(&model, core.policy);
        let native = if entity_native_enabled() {
            build_entity_native(layout, path, &model_batch, core, opp_head_index)?
        } else {
            None
        };
        Ok(Net {
            model,
            model_pair,
            model_batch,
            input_size: layout.flat_len(),
            layout,
            opp_head_index,
            own_head_index,
            core,
            policy_width,
            input_scaling,
            feature_formula,
            onnx_path: path.to_string(),
            native,
            stats: Default::default(),
        })
    }

    /// `true`, wenn dieses Netz die eigene Entity-Inferenz benutzt.
    pub fn native_active(&self) -> bool {
        self.native.is_some()
    }

    /// Die geladene native Entity-Inferenz (Paritaets-/Benchmark-Werkzeuge).
    pub(crate) fn native(&self) -> Option<&crate::entity_infer::EntityNet> {
        self.native.as_ref()
    }

    /// Native Auswertung im 6er-Zeilenvertrag (siehe `ExRow`).
    fn native_rows(&self, nat: &crate::entity_infer::EntityNet, feats: &[&[f32]]) -> TractResult<Vec<ExRow>> {
        native_rows_for(nat, self.layout, feats)
    }

    /// Nur der tract-Zweig von [`Net::eval_batch_ex`] (ohne ORT, ohne nativen
    /// Pfad, ohne Profil) -- fuer Paritaets- und Benchmark-Werkzeuge.
    pub(crate) fn eval_batch_ex_tract(&self, feats: &[&[f32]]) -> TractResult<Vec<ExRow>> {
        eval_batch_ex_tract_with(&self.model_batch, self.layout, self.core, self.opp_head_index,
            self.own_head_index, feats)
    }

    /// Baut die ONNX-Eingabe-Tensor(en) für `samples.len()` Positionen --
    /// `samples[i]` ist EIN zusammenhaengender Puffer der Länge
    /// `layout.flat_len()` (Konvention siehe `InputLayout`-Doku). Beim
    /// Flat-/Planes-Layout (unverändert ggü. vor Task #11 Phase 2) EIN
    /// Tensor `[batch, N]` bzw. `[batch, C, H, W]`. Bei `PlanesPlusFlat`
    /// wird jedes Sample intern in Planes-Teil (erste `c*h*w` Werte) und
    /// Flat-Teil (restliche `flat` Werte) gesplittet, dann je Teil
    /// batch-weise zu einem eigenen Tensor zusammengesetzt (ZWEI ONNX-
    /// Graph-Inputs, Reihenfolge Planes zuerst, Flat zweitens -- muss zum
    /// Export in `export_onnx.py`s 2D-Zweig passen).
    fn build_inputs(&self, samples: &[&[f32]]) -> TractResult<TVec<TValue>> {
        build_inputs_for(self.layout, samples)
    }
}

/// Rumpf von `Net::build_inputs` mit explizitem Layout (2026-11-30
/// herausgezogen, siehe `eval_batch_ex_tract_with`); unveraendert.
fn build_inputs_for(layout: InputLayout, samples: &[&[f32]]) -> TractResult<TVec<TValue>> {
        let batch = samples.len();
        match layout {
            InputLayout::Flat(n) => {
                let mut buf = Vec::with_capacity(batch * n);
                for s in samples {
                    // Auf die MODELLBREITE kuerzen: neue Merkmale haengen
                    // hinten, Altmodelle sehen damit unveraendert ihre ersten
                    // n Werte (Befund 2026-08-25, siehe
                    // `split_planes_flat_batch_src`).
                    buf.extend_from_slice(&s[..n.min(s.len())]);
                }
                let t: Tensor = tract_ndarray::Array2::from_shape_vec((batch, n), buf)?.into();
                Ok(tvec!(t.into()))
            }
            InputLayout::Planes { c, h, w } => {
                let mut buf = Vec::with_capacity(batch * c * h * w);
                for s in samples {
                    buf.extend_from_slice(s);
                }
                let t: Tensor = tract_ndarray::Array4::from_shape_vec((batch, c, h, w), buf)?.into();
                Ok(tvec!(t.into()))
            }
            InputLayout::PlanesPlusFlat { c, h, w, flat: flat_n } => {
                let planes_len = c * h * w;
                // Quell-Grenze ist die Breite, die der BAUER liefert -- nicht
                // die des Modells. Sonst verschiebt sich der Flat-Block,
                // sobald der Bauer eine Ebene mehr hat (siehe `..._src`).
                let (planes_buf, flat_buf) = split_planes_flat_batch_src(
                    samples, crate::features::NUM_PLANES_VALUES, planes_len, flat_n);
                let planes_t: Tensor = tract_ndarray::Array4::from_shape_vec((batch, c, h, w), planes_buf)?.into();
                let flat_t: Tensor = tract_ndarray::Array2::from_shape_vec((batch, flat_n), flat_buf)?.into();
                Ok(tvec!(planes_t.into(), flat_t.into()))
            }
        }
    }

impl Net {
    /// Forward-Pass für eine Stellung. Gibt (policy_logits, value, moon_logits,
    /// points) -- per Ausgangsname bestimmt (K7, `CoreOutputs`); `moon_logits`
    /// ist LEER bei einem Netz ohne Mondkopf.
    pub fn eval(
        &self,
        feats: &[f32],
    ) -> TractResult<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)> {
        // Task #32 (`profiling.rs`-Modulkopf "Task #32"): DIREKT im
        // Methodenkoerper statt an den Aufrufstellen instrumentiert, damit
        // JEDER `Net::eval*`-Aufruf erfasst ist, auch solche ausserhalb des
        // Task-#80/#81-`timed_net_eval`-Wrappers (z.B. `lib.rs`, `py.rs`,
        // `self_play.rs::negamax_value`).
        self.stats.timed(
            1,
            || {
                if let Some(nat) = &self.native {
                    let mut r = self.native_rows(nat, &[feats])?;
                    let (p, v, m, pt, _, _) = r.remove(0);
                    return Ok((p, v, m, pt));
                }
                let inputs = self.build_inputs(&[feats])?;
                let out = self.model.run(inputs)?;
                let (policy, value, moon, points) = self.core.read(&out)?;
                Ok((policy, value, moon, points))
            },
        )
    }

    /// Forward-Pass für ZWEI unabhängige Stellungen in einem Batch=2-Aufruf
    /// (Paket 1, Inferenz-Batching) -- elementweise äquivalent zu
    /// `eval(feats_a)` + `eval(feats_b)` (siehe Paritätstest
    /// `eval_pair_matches_two_single_evals` unten), aber EIN ONNX-Graph-
    /// Durchlauf statt zwei. Zeile 0 = `feats_a`, Zeile 1 = `feats_b`;
    /// Rückgabe entsprechend `(ergebnis_a, ergebnis_b)`, jeweils in derselben
    /// `(policy_logits, value, moon_logits, points)`-Reihenfolge wie `eval`.
    pub fn eval_pair(
        &self,
        feats_a: &[f32],
        feats_b: &[f32],
    ) -> TractResult<(
        (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>),
        (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>),
    )> {
        // Task #32: siehe `eval`-Kommentar oben.
        self.stats.timed(
            2,
            || {
                if let Some(nat) = &self.native {
                    let mut r = self.native_rows(nat, &[feats_a, feats_b])?;
                    let (pb, vb, mb, ptb, _, _) = r.pop().expect("zwei Zeilen");
                    let (pa, va, ma, pta, _, _) = r.pop().expect("zwei Zeilen");
                    return Ok(((pa, va, ma, pta), (pb, vb, mb, ptb)));
                }
                let inputs = self.build_inputs(&[feats_a, feats_b])?;
                let out = self.model_pair.run(inputs)?;
                let (policy, value, moon, points) = self.core.read(&out)?;
                let (policy_a, policy_b) = split_batch2(policy);
                let (value_a, value_b) = split_batch2(value);
                let (moon_a, moon_b) = split_batch2(moon);
                let (points_a, points_b) = split_batch2(points);
                Ok(((policy_a, value_a, moon_a, points_a), (policy_b, value_b, moon_b, points_b)))
            },
        )
    }

    /// Forward-Pass fuer `feats.len()` UNABHAENGIGE Stellungen in EINEM
    /// Batch=N-Aufruf (Perf-Auftrag, 2026-08-02: Verallgemeinerung von
    /// `eval_pair` auf beliebiges `N` -- gleiche Technik, fest optimierter
    /// Plan statt symbolischer Batch-Achse, siehe `model_batch`-Feld-
    /// Kommentar). Elementweise aequivalent zu `N` sequenziellen
    /// `eval(feats[i])`-Aufrufen (Paritaetstest
    /// `eval_batch_matches_n_single_evals` unten), aber EIN ONNX-Graph-
    /// Durchlauf. Zeile `i` = `feats[i]`, Rueckgabe in derselben Reihenfolge.
    ///
    /// Erfordert `1 <= feats.len() <= EVAL_BATCH_MAX_N` (kein Plan fuer
    /// `N=0` -- ein leerer Batch ist immer ein Aufrufer-Bug, kein
    /// gueltiger Sonderfall; kein Plan fuer `N > EVAL_BATCH_MAX_N`, siehe
    /// dortiger Kommentar) -- sonst ein klarer Fehler statt eines stillen
    /// Fallbacks auf Einzelaufrufe (Aufrufer, die N kennen sollten -- z.B.
    /// `net_mcts`s Gumbel-Wurzel mit `m_prime <= GUMBEL_TOP_M` -- bekommen
    /// so einen sofortigen Fehlschlag statt einer versteckten
    /// Performance-Regression, falls sich die beiden Konstanten je
    /// auseinander bewegen).
    pub fn eval_batch(
        &self,
        feats: &[&[f32]],
    ) -> TractResult<Vec<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>> {
        // Rangfolge der zwei Backends (festgelegt in `net_ort.rs`-
        // Modulkommentar; Weg A / Torch-IPC ist 2026-08-15 entfernt, gemessen
        // verworfen -- PREREG_gpu_inference_path.md §9: 0,30x/0,55x):
        //   1) Weg B: ORT-CUDA (`net_ort.rs`) -- ZUERST geprueft.
        //   2) tract (Bestandsverhalten) -- IMMER als letzter Fallback.
        // Bei (1) aus (Default) wird `net_ort` ueberhaupt nicht betreten --
        // der Code unten laeuft dann BYTE-IDENTISCH wie vor Weg B.
        // `ort_cuda_hook::try_eval_batch` ist bei fehlendem
        // `ort_cuda_probe`-Feature ein Kompilierzeit-No-Op (siehe dortige
        // Definition unten) -- `ort` bleibt eine optionale Abhaengigkeit,
        // ein Bau ohne das Feature zieht sie nicht herein.
        if let Some(rows) = ort_cuda_hook::try_eval_batch(self, feats) {
            return Ok(rows);
        }
        // Task #32: siehe `eval`-Kommentar oben.
        self.stats.timed(
            feats.len(),
            || {
                let n = feats.len();
                if !(1..=EVAL_BATCH_MAX_N).contains(&n) {
                    return Err(TractError::msg(format!(
                        "eval_batch: kein vorgebauter Plan fuer N={n} (gueltig: 1..={EVAL_BATCH_MAX_N})"
                    )));
                }
                if let Some(nat) = &self.native {
                    return Ok(self
                        .native_rows(nat, feats)?
                        .into_iter()
                        .map(|(p, v, m, pt, _, _)| (p, v, m, pt))
                        .collect());
                }
                let model = self.model_batch.get(n)?;
                let inputs = self.build_inputs(feats)?;
                let out = model.run(inputs)?;
                let (policy, value, moon, points) = self.core.read(&out)?;
                let policy_rows = split_batch_n(policy, n);
                let value_rows = split_batch_n(value, n);
                let moon_rows = split_batch_n_or_empty_rows(moon, n);
                let points_rows = split_batch_n(points, n);
                Ok((0..n)
                    .map(|i| {
                        (
                            policy_rows[i].clone(),
                            value_rows[i].clone(),
                            moon_rows[i].clone(),
                            points_rows[i].clone(),
                        )
                    })
                    .collect())
            },
        )
    }

    // ── Task #28 (`PREREG_task28_aggression.md`): `opp_points`-erweiterte
    // Varianten. Getrennte Methoden statt `eval`/`eval_pair`/`eval_batch`-
    // Signaturaenderung -- deren 4-Tupel-Rueckgabetyp und ALLE bestehenden
    // Aufrufstellen (net_mcts.rs-Nicht-Blend-Pfade, self_play.rs, py.rs,
    // lib.rs, examples/) bleiben dadurch komplett unangetastet (Additiv-
    // Regel, siehe Modul-Kommentar). Jeweils EIN Forward-Pass liefert
    // ohnehin schon alle ONNX-Outputs -- der 5. Output wird hier nur
    // zusaetzlich ausgelesen, kein zweiter ONNX-Aufruf.

    /// Wie [`Net::eval`], zusaetzlich der optionale `opp_points`-Kopf als 5.
    /// und der optionale `ownership`-Kopf als 6. Rueckgabewert -- jeweils
    /// leerer `Vec`, wenn das Netz den Output nicht hat
    /// (`has_opp_head()`/`has_own_head() == false`) ODER der Graph trotz
    /// erkanntem Kopf unerwartet zu wenige Outputs liefert (defensiv,
    /// sollte durch die Namens-Erkennung beim Laden nie vorkommen).
    ///
    /// Ownership-Verbraucher Teil 1 (`PREREG_ownership_consumer.md`): der 6.
    /// Rueckgabewert ist der ROHE Kopf-Ausgang, also **Logits** (der Kopf
    /// endet auf `nn.Linear` ohne Sigmoid, `neural_net.py:2390-2394`; das
    /// Training nutzt `binary_cross_entropy_with_logits`,
    /// `train.py:1171-1172`). Die Sigmoid-Umrechnung macht der Verbraucher,
    /// nicht diese Schicht -- `net.rs` reicht Koepfe unveraendert durch.
    #[allow(clippy::type_complexity)]
    pub fn eval_ex(
        &self,
        feats: &[f32],
    ) -> TractResult<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)> {
        // Task #32: siehe `eval`-Kommentar oben.
        self.stats.timed(
            1,
            || {
                if let Some(nat) = &self.native {
                    return Ok(self.native_rows(nat, &[feats])?.remove(0));
                }
                let inputs = self.build_inputs(&[feats])?;
                let out = self.model.run(inputs)?;
                let (policy, value, moon, points) = self.core.read(&out)?;
                let opp_points: Vec<f32> = read_optional_head(&out, self.opp_head_index)?;
                let ownership: Vec<f32> = read_optional_head(&out, self.own_head_index)?;
                Ok((policy, value, moon, points, opp_points, ownership))
            },
        )
    }

    /// Wie [`Net::eval_pair`], zusaetzlich `opp_points` (5. Tupel-Element)
    /// und `ownership` (6.) je Zeile, gleiche Leer-Semantik wie
    /// [`Net::eval_ex`].
    #[allow(clippy::type_complexity)]
    pub fn eval_pair_ex(
        &self,
        feats_a: &[f32],
        feats_b: &[f32],
    ) -> TractResult<(
        (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>),
        (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>),
    )> {
        // Task #32: siehe `eval`-Kommentar oben.
        self.stats.timed(
            2,
            || {
                if let Some(nat) = &self.native {
                    let mut r = self.native_rows(nat, &[feats_a, feats_b])?;
                    let b = r.pop().expect("zwei Zeilen");
                    let a = r.pop().expect("zwei Zeilen");
                    return Ok((a, b));
                }
                let inputs = self.build_inputs(&[feats_a, feats_b])?;
                let out = self.model_pair.run(inputs)?;
                let (policy, value, moon, points) = self.core.read(&out)?;
                let opp_points: Vec<f32> = read_optional_head(&out, self.opp_head_index)?;
                let ownership: Vec<f32> = read_optional_head(&out, self.own_head_index)?;
                let (policy_a, policy_b) = split_batch2(policy);
                let (value_a, value_b) = split_batch2(value);
                let (moon_a, moon_b) = split_batch2(moon);
                let (points_a, points_b) = split_batch2(points);
                let (opp_a, opp_b) = split_batch2(opp_points);
                let (own_a, own_b) = split_batch2(ownership);
                Ok((
                    (policy_a, value_a, moon_a, points_a, opp_a, own_a),
                    (policy_b, value_b, moon_b, points_b, opp_b, own_b),
                ))
            },
        )
    }

    /// Wie [`Net::eval_batch`], zusaetzlich `opp_points` (5. Tupel-Element)
    /// und `ownership` (6.) je Zeile. `split_batch_n` (unveraendert fuer
    /// policy/value/moon/points wiederverwendet) wuerde bei LEEREM
    /// `opp_points`/`ownership` (Modell ohne den Kopf) NICHT `n` leere Zeilen
    /// liefern, sondern eine leere Liste (0/N teilt nicht sauber je Zeile
    /// auf) -- `split_batch_n_or_empty_rows` deckt genau diesen Fall ab,
    /// damit `opp_rows[i]`/`own_rows[i]` fuer JEDES `i in 0..n` definiert
    /// bleibt.
    ///
    /// ORT-CUDA (Weg B): seit dem Ownership-Verbraucher Teil 1 laeuft der
    /// ORT-Kanal AUCH ueber diese Methode (`ort_cuda_hook::try_eval_batch_ex`)
    /// -- noetig, weil der Sammel-Faden (`net_batcher.rs::collector_loop`)
    /// jetzt hier statt bei `eval_batch` einhaengt und seinen GPU-Pfad sonst
    /// verloeren wuerde. Bei ausgeschaltetem Knopf (Default) ODER einem Bau
    /// ohne `--features ort_cuda_probe` (jeder heutige Wheel-Bau) ist der
    /// Aufruf ein No-Op und der tract-Zweig unten laeuft unveraendert.
    #[allow(clippy::type_complexity)]
    pub fn eval_batch_ex(
        &self,
        feats: &[&[f32]],
    ) -> TractResult<Vec<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>> {
        if let Some(rows) = ort_cuda_hook::try_eval_batch_ex(self, feats) {
            return Ok(rows);
        }
        // Task #32: siehe `eval`-Kommentar oben.
        self.stats.timed(
            feats.len(),
            || {
                let n = feats.len();
                if let Some(nat) = &self.native {
                    if !(1..=EVAL_BATCH_MAX_N).contains(&n) {
                        return Err(TractError::msg(format!(
                            "eval_batch_ex: kein vorgebauter Plan fuer N={n} (gueltig: 1..={EVAL_BATCH_MAX_N})"
                        )));
                    }
                    return self.native_rows(nat, feats);
                }
                eval_batch_ex_tract_with(&self.model_batch, self.layout, self.core, self.opp_head_index,
                    self.own_head_index, feats)
            },
        )
    }
}

/// tract-Zweig von `Net::eval_batch_ex`, unveraendert aus dem frueheren
/// Methodenkoerper herausgezogen (2026-11-30), damit die Lade-Selbstpruefung
/// der nativen Entity-Inferenz und die Paritaets-Werkzeuge ihn ohne nativen
/// Pfad aufrufen koennen.
fn eval_batch_ex_tract_with(
    model_batch: &BatchPlans,
    layout: InputLayout,
    core: CoreOutputs,
    opp_head_index: Option<usize>,
    own_head_index: Option<usize>,
    feats: &[&[f32]],
) -> TractResult<Vec<ExRow>> {
    let n = feats.len();
    let model = model_batch.get(n)?;
    let inputs = build_inputs_for(layout, feats)?;
    let out = model.run(inputs)?;
    let (policy, value, moon, points) = core.read(&out)?;
    let opp_points: Vec<f32> = read_optional_head(&out, opp_head_index)?;
    let ownership: Vec<f32> = read_optional_head(&out, own_head_index)?;
    let policy_rows = split_batch_n(policy, n);
    let value_rows = split_batch_n(value, n);
    let moon_rows = split_batch_n_or_empty_rows(moon, n);
    let points_rows = split_batch_n(points, n);
    let opp_rows = split_batch_n_or_empty_rows(opp_points, n);
    let own_rows = split_batch_n_or_empty_rows(ownership, n);
    Ok((0..n)
        .map(|i| {
            (
                policy_rows[i].clone(),
                value_rows[i].clone(),
                moon_rows[i].clone(),
                points_rows[i].clone(),
                opp_rows[i].clone(),
                own_rows[i].clone(),
            )
        })
        .collect())
}

/// Planes-/Flach-Zerlegung eines Merkmalspuffers wie `Net::build_inputs` fuer
/// `PlanesPlusFlat`: Planes ab 0 auf die Modellbreite, Flach ab der
/// Quell-Grenze `NUM_PLANES_VALUES` (siehe `split_planes_flat_batch_src`).
pub(crate) fn native_rows_for(
    nat: &crate::entity_infer::EntityNet,
    layout: InputLayout,
    feats: &[&[f32]],
) -> TractResult<Vec<ExRow>> {
    let has_opp = nat.has_opp_head();
    Ok(native_outputs_for(nat, layout, feats)?
        .into_iter()
        .map(|o| {
            let opp = if has_opp { vec![o.opp_points.unwrap_or(0.0)] } else { Vec::new() };
            // Margin-Kopf: Zeile `[value, value_p]` wie im tract-Pfad
            // (`CoreOutputs::read` mit `value_p`); die Lade-Selbstpruefung
            // vergleicht beide Laengen und bricht bei Uneinigkeit ab. Mit den
            // Graph-Ausgaengen `value_m1`/`value_m2` (par.5d) zusaetzlich
            // `[.., value_m1, value_m2]`.
            let value = match o.margin {
                Some(m) => match m.moments {
                    Some((m1, m2)) => vec![o.value, m.value_p, m1, m2],
                    None => vec![o.value, m.value_p],
                },
                None => vec![o.value],
            };
            (o.policy, value, Vec::new(), vec![o.points], opp, Vec::new())
        })
        .collect())
}

/// Wie [`native_rows_for`], aber die vollen nativen Ausgaben je Zeile (inklusive der
/// Wertgroessen des Margin-Kopfs, `EntityOutput::margin`) -- fuer Paritaets-Werkzeuge
/// (Ast M, Stufe M2).
pub(crate) fn native_outputs_for(
    nat: &crate::entity_infer::EntityNet,
    layout: InputLayout,
    feats: &[&[f32]],
) -> TractResult<Vec<crate::entity_infer::EntityOutput>> {
    let InputLayout::PlanesPlusFlat { c, h, w, flat } = layout else {
        return Err(TractError::msg("native Entity-Inferenz: Layout ist nicht PlanesPlusFlat"));
    };
    let planes_len = c * h * w;
    let src = crate::features::NUM_PLANES_VALUES;
    let mut planes: Vec<&[f32]> = Vec::with_capacity(feats.len());
    let mut flats: Vec<&[f32]> = Vec::with_capacity(feats.len());
    for s in feats {
        if s.len() < src + flat || s.len() < planes_len {
            return Err(TractError::msg(format!(
                "native Entity-Inferenz: Merkmalspuffer {} Werte, erwartet mindestens {}",
                s.len(),
                src + flat
            )));
        }
        planes.push(&s[..planes_len]);
        flats.push(&s[src..src + flat]);
    }
    Ok(nat.forward(&planes, &flats))
}

/// Baut die native Entity-Inferenz, wenn das ONNX ein Entity-Netz ist, und
/// prueft sie beim Laden gegen tract (vier synthetische Eingaben, Batch 4).
/// Erkannt werden das Einzelnetz (Initializer `conv.pos`, `EntityNet::load`) und
/// seit 2026-12-04 das Akteur/Kritiker-ONNX aus tools/export_actor_critic_onnx.py
/// (`actor.conv.pos` UND `critic.conv.pos`, `EntityNet::load_actor_critic`: Policy
/// vom Akteur, alles andere vom Kritiker). Ein ONNX des entfernten Tuerme-Netzes
/// (`towers.conv.pos`) bricht mit `TOWERS_REMOVED_MSG` ab (E3, 2026-12-20), eines des entfernten
/// Gesamtnetzes mit Tiling-Modul (`base.conv.pos` und `tiling_module.out.weight`) mit
/// `TILING_MODULE_REMOVED_MSG` (E7, 2026-12-21).
/// Die Selbstpruefung gegen tract laeuft fuer beide gleich (policy, value samt value_p,
/// points, opp_points). Kein Entity-Netz -> `None` (tract bleibt). Entity-Netz, aber Laden
/// oder Selbstpruefung scheitert -> Fehler: ein eingeschalteter Schalter, der still
/// auf tract zurueckfiele, wuerde jede Messung mit ihm verfaelschen.
fn build_entity_native(
    layout: InputLayout,
    path: &str,
    model_batch: &BatchPlans,
    core: CoreOutputs,
    opp_head_index: Option<usize>,
) -> TractResult<Option<crate::entity_infer::EntityNet>> {
    let InputLayout::PlanesPlusFlat { c, h, w, flat } = layout else {
        return Ok(None);
    };
    if h * w != 36 || core.moon.is_some() {
        return Ok(None);
    }
    // Einzelnetz zuerst (Bestandsweg); das Akteur/Kritiker-ONNX traegt kein `conv.pos`
    // (Praefix `actor.`/`critic.`).
    use crate::entity_infer::EntityNet;
    let loaded = if EntityNet::onnx_is_entity(path) {
        EntityNet::load(path, c, flat)
    } else if EntityNet::onnx_is_actor_critic(path) {
        EntityNet::load_actor_critic(path, c, flat)
    } else if EntityNet::onnx_is_removed_towers(path) {
        // Kein stiller Rueckfall auf tract: ein eingeschalteter Schalter mit entferntem Netz meldet sich.
        Err(crate::entity_infer::TOWERS_REMOVED_MSG.to_string())
    } else if EntityNet::onnx_is_removed_tiling_module(path) {
        // Wie bei den Tuermen: kein stiller Rueckfall auf tract.
        Err(crate::entity_infer::TILING_MODULE_REMOVED_MSG.to_string())
    } else {
        return Ok(None);
    };
    let nat = loaded.map_err(|e| TractError::msg(format!("MOSAIC_ENTITY_NATIVE=1: {path}: {e}")))?;
    if nat.has_opp_head() != opp_head_index.is_some() {
        return Err(TractError::msg("MOSAIC_ENTITY_NATIVE=1: opp_points-Kopf nativ und in tract uneinig"));
    }
    // Synthetische Eingaben: Planes/Flach in [0, 1), deterministisch.
    let src = crate::features::NUM_PLANES_VALUES;
    let len = src + flat;
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let samples: Vec<Vec<f32>> = (0..4)
        .map(|_| {
            (0..len)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    (seed >> 40) as f32 / (1u64 << 24) as f32
                })
                .collect()
        })
        .collect();
    let refs: Vec<&[f32]> = samples.iter().map(|v| v.as_slice()).collect();
    let want = eval_batch_ex_tract_with(model_batch, layout, core, opp_head_index, None, &refs)?;
    let got = native_rows_for(&nat, layout, &refs)?;
    let mut worst = max_abs_diff_rows(&want, &got);
    let first_diff = first_diff_rows(&want, &got, ENTITY_NATIVE_SELFCHECK_TOL);
    // Ast M, A1 (M2): mit Rundenbloecken zusaetzlich zwei Bloecke zu vier Eingaben, deren
    // Rundenwert (Flachindex 0, `round_number / 6`) jede Runde 1..5 abdeckt -- die
    // Zufallseingaben oben treffen nicht sicher jeden Block. Ohne Bloecke unveraendert.
    if nat.has_round_blocks() {
        for rounds in [[1u32, 2, 3, 4], [5, 4, 3, 2]] {
            let extra: Vec<Vec<f32>> = samples
                .iter()
                .zip(rounds)
                .map(|(s, r)| {
                    let mut s = s.clone();
                    s[src] = r as f32 / 6.0;
                    s
                })
                .collect();
            let refs: Vec<&[f32]> = extra.iter().map(|v| v.as_slice()).collect();
            let want = eval_batch_ex_tract_with(model_batch, layout, core, opp_head_index, None, &refs)?;
            let got = native_rows_for(&nat, layout, &refs)?;
            worst = worst.max(max_abs_diff_rows(&want, &got));
        }
    }
    if !(worst <= ENTITY_NATIVE_SELFCHECK_TOL) {
        return Err(TractError::msg(format!(
            "MOSAIC_ENTITY_NATIVE=1: Selbstpruefung gegen tract gescheitert (max. Abweichung {worst} > \
             {ENTITY_NATIVE_SELFCHECK_TOL}), {}; erste Stelle: {}",
            nat.describe(),
            first_diff.unwrap_or_else(|| "nur in den Zusatzbloecken (Rundenbloecke)".to_string())
        )));
    }
    announce_native_path(&nat.describe(), worst);
    Ok(Some(nat))
}

/// Meldet den nativen Pfad EINMAL je Prozess und Netzbeschreibung (Nutzer 2026-12-20: die Zeile
/// wiederholte sich bei jedem Laden eines Netzes und fuellte das Arena-Terminal). Gleiche
/// Beschreibung = gleiche Bauform; die Selbstpruefung laeuft trotzdem bei jedem Laden, gemeldet
/// wird bei einer Wiederholung nur eine groessere Abweichung als bisher gesehen.
fn announce_native_path(describe: &str, worst: f32) {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static SEEN: OnceLock<Mutex<HashMap<String, f32>>> = OnceLock::new();
    let mut seen = SEEN.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    match seen.get_mut(describe) {
        None => {
            eprintln!("[entity_infer] nativer Pfad aktiv: {describe} (Selbstpruefung max. Abweichung {worst:.2e})");
            seen.insert(describe.to_string(), worst);
        }
        Some(prev) if worst > *prev => {
            eprintln!("[entity_infer] Selbstpruefung erneut: max. Abweichung {worst:.2e} (bisher {:.2e})", *prev);
            *prev = worst;
        }
        Some(_) => {}
    }
}

/// Maximale absolute Abweichung ueber policy, value, points, opp_points zweier
/// Zeilenlisten (NaN zaehlt als unendlich).
///
/// Ausnahme (par.5d): die Margin-Momente auf den Plaetzen 2 und 3 der
/// `value`-Zeile (`value_m1`, `value_m2`, in Punkten bzw. Punkten^2, Betrag bis
/// in die Tausende) gehen RELATIV ein, `|p - q| / max(1, |p|)`; absolut waere
/// die f32-Rundung allein schon ueber der Toleranz der Selbstpruefung. Zeilen
/// ohne Momente (jedes Bestandsnetz, hoechstens zwei Werte) rechnen unveraendert.
/// Erste Stelle, an der zwei Zeilenlisten ueber `tol` auseinanderliegen, fuer die Meldung der
/// Lade-Selbstpruefung: "Zeile r, Kopf s (0 policy, 1 value, 2 points, 3 opp_points), Stelle j: a gegen b".
pub(crate) fn first_diff_rows(a: &[ExRow], b: &[ExRow], tol: f32) -> Option<String> {
    for (r, (x, y)) in a.iter().zip(b.iter()).enumerate() {
        for (slot, (u, v)) in [(&x.0, &y.0), (&x.1, &y.1), (&x.3, &y.3), (&x.4, &y.4)].into_iter().enumerate() {
            for (j, (p, q)) in u.iter().zip(v.iter()).enumerate() {
                let mut d = (p - q).abs();
                if slot == 1 && j >= 2 {
                    d /= p.abs().max(1.0);
                }
                if d.is_nan() || d > tol {
                    return Some(format!("Zeile {r}, Kopf {slot}, Stelle {j}: tract {p} gegen nativ {q}"));
                }
            }
        }
    }
    None
}

pub(crate) fn max_abs_diff_rows(a: &[ExRow], b: &[ExRow]) -> f32 {
    let mut worst = 0.0f32;
    if a.len() != b.len() {
        return f32::INFINITY;
    }
    for (x, y) in a.iter().zip(b.iter()) {
        for (slot, (u, v)) in [(&x.0, &y.0), (&x.1, &y.1), (&x.3, &y.3), (&x.4, &y.4)].into_iter().enumerate() {
            if u.len() != v.len() {
                return f32::INFINITY;
            }
            for (j, (p, q)) in u.iter().zip(v.iter()).enumerate() {
                let mut d = (p - q).abs();
                if slot == 1 && j >= 2 {
                    d /= p.abs().max(1.0);
                }
                worst = if d.is_nan() { f32::INFINITY } else { worst.max(d) };
            }
        }
    }
    worst
}

/// Liest die im ONNX-Graph DEKLARIERTE Input-Fact aus (VOR jedem
/// `with_input_fact`-Override) und bestimmt daraus das `InputLayout`
/// (Task #11 Phase 1). Beweis, dass das überhaupt geht, siehe
/// `examples/probe_input_shape.rs` -- gegen `alphazero_v18_best.onnx`
/// liefert tract für den einzigen Input `batch,708,F32`: Rang konkret (2),
/// Dim 0 symbolisch (`Sym(batch)`, aus `export_onnx.py`s `dynamic_axes`),
/// Dim 1 konkret (`Val(708)`) -- die Batch-Achse ist erwartungsgemäß NIE
/// konkret (sonst könnte `eval_pair` seinen festen Batch=2-Plan nicht bauen),
/// alle übrigen Achsen sind es bei jedem regulär exportierten Modell
/// (`export_onnx.py` exportiert immer mit `torch.zeros(1, in_size)`/
/// `torch.rand(1, in_size)` als Dummy, die Nicht-Batch-Dims sind also
/// niemals symbolisch). Ein Manifest-Feld als Fallback ist NICHT nötig --
/// die deklarierte Fact ist für jedes bisher exportierte Modell sauber lesbar.
/// Liest Rang + konkrete Nicht-Batch-Dimensionen EINES Inputs (Outlet) aus.
fn concrete_rank(fact: &InferenceFact) -> TractResult<usize> {
    fact.shape
        .rank()
        .concretize()
        .ok_or_else(|| TractError::msg("Input-Rang nicht konkret bestimmbar (symbolischer Rang)"))
        .map(|r| r as usize)
}

fn concrete_dim(fact: &InferenceFact, d: usize) -> TractResult<usize> {
    fact.shape
        .dim(d)
        .and_then(|f| f.concretize())
        .ok_or_else(|| TractError::msg(format!("Input-Dimension {d} nicht konkret (symbolisch/unbekannt)")))?
        .to_usize()
        .map_err(|e| TractError::msg(format!("Input-Dimension {d} nicht in usize konvertierbar: {e}")))
}

/// Rang 2 `[_, N]` -> `Flat(N)`, Rang 4 `[_, C, H, W]` -> `Planes{c,h,w}`.
/// Gemeinsame Auswertung für den Ein-Input-Fall UND je Outlet des
/// Zwei-Input-Falls (Task #11 Phase 2).
fn detect_single_outlet(fact: &InferenceFact) -> TractResult<InputLayout> {
    match concrete_rank(fact)? {
        2 => Ok(InputLayout::Flat(concrete_dim(fact, 1)?)),
        4 => Ok(InputLayout::Planes {
            c: concrete_dim(fact, 1)?,
            h: concrete_dim(fact, 2)?,
            w: concrete_dim(fact, 3)?,
        }),
        other => Err(TractError::msg(format!(
            "Unerwarteter Input-Rang {other} (erwartet 2 = Flat[batch,N] oder 4 = Planes[batch,C,H,W])"
        ))),
    }
}

/// Reine Kombinationslogik (kein tract-Aufruf): leitet aus den je ONNX-Input
/// bereits erkannten Einzel-Layouts das Gesamt-`InputLayout` ab. Von
/// `detect_layout` getrennt, damit die Regel -- EIN Input = Flat/Planes
/// unverändert, ZWEI Inputs NUR in der Reihenfolge Planes(Rang4) dann
/// Flat(Rang2) = `PlanesPlusFlat`, alles andere ein harter Fehler -- ohne
/// echtes ONNX-Modell testbar ist (siehe `tests::combine_layouts_*`).
fn combine_layouts(inputs: &[InputLayout]) -> TractResult<InputLayout> {
    match inputs {
        [] => Err(TractError::msg("ONNX-Modell hat keinen Input")),
        [single] => Ok(*single),
        // Task #11 Phase 2: Zwei-Input-Modell (Mosaic2DNet-Export) -- Input 0
        // MUSS Rang 4 (Planes) sein, Input 1 Rang 2 (Flat), siehe
        // `export_onnx.py`s 2D-Zweig und `InputLayout::PlanesPlusFlat`-Doku.
        [InputLayout::Planes { c, h, w }, InputLayout::Flat(flat)] => {
            Ok(InputLayout::PlanesPlusFlat { c: *c, h: *h, w: *w, flat: *flat })
        }
        [a, b] => Err(TractError::msg(format!(
            "Zwei-Input-Modell mit unerwarteter Kombination (erwartet Input 0 = Planes[batch,C,H,W], \
             Input 1 = Flat[batch,N]): {a:?} / {b:?}"
        ))),
        other => Err(TractError::msg(format!(
            "Unerwartete Anzahl ONNX-Inputs: {} (erwartet 1 = Flat/Planes oder 2 = PlanesPlusFlat)",
            other.len()
        ))),
    }
}

/// Breite des ERSTEN ONNX-Ausgangs (`policy`, positionell gelesen wie in
/// `eval`/`eval_pair`/`eval_batch`) aus dem bereits optimierten Plan. Der Plan
/// ist auf Batch=1 fixiert, seine Ausgangs-Fact also `[1, N]` mit konkretem
/// `N` -- anders als die Ausgangs-Facts des ROHEN `InferenceModel`, die vor der
/// Analyse unbestimmt sein duerfen (deshalb HIER und nicht neben
/// `detect_opp_head`).
///
/// `None` statt Fehler: eine unkonkrete Ausgangsform ist kein Ladefehler (das
/// Netz laeuft weiter), sondern nur "Breite unbekannt". Der einzige Verbraucher
/// (`net_mcts::net_supports_extended_action_nodes`) faellt dann auf das
/// Bestandsverhalten zurueck.
fn detect_policy_width(plan: &Model, policy_index: usize) -> Option<usize> {
    let fact = plan.model().output_fact(policy_index).ok()?;
    let dims = fact.shape.as_concrete()?;
    dims.last().copied()
}

/// K7 (`PREREG_entity_search_generations.md` par.6, 2026-11-30): ONNX-Indizes
/// der Kernausgaenge. `policy`, `value` und `points` sind Pflicht, `moon` ist
/// optional (das Entity-Netz unter Gumbel-Suche hat keinen Mondkopf; bei
/// 414er-Netzen entscheidet ohnehin der Mondknoten).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CoreOutputs {
    pub(crate) policy: usize,
    pub(crate) value: usize,
    pub(crate) moon: Option<usize>,
    pub(crate) points: usize,
    /// Zusatzausgang `value_p` = P(Sieg) des Margin-Kopfs (Ast M,
    /// `neural_net.py` `output_names`: nur bei `value_head_variant == "margin"`),
    /// `None` bei jedem anderen Netz. Ist er da, traegt die `value`-ZEILE zwei
    /// Werte `[value, value_p]` (siehe [`interleave_value_p`]); Leser des
    /// Suchwerts lesen weiter `value[0]`, nur der zweite Wurzelwert liest
    /// [`value_p_of`].
    pub(crate) value_p: Option<usize>,
    /// Zusatzausgaenge `value_m1` = E[x] und `value_m2` = E[x^2] der
    /// Margin-Verteilung des Blatts (x = Endmargin in Punkten aus Sicht des
    /// Ziehenden; `PREREG_entity_shared_base_towers.md` par.5d, "BAUFORM des
    /// Record-Felds"). Nur GEMEINSAM und nur zusammen mit `value_p` gueltig
    /// ([`output_core_indices`] prueft das beim Laden). Sind sie da, traegt die
    /// `value`-Zeile vier Werte `[value, value_p, value_m1, value_m2]` (siehe
    /// [`interleave_value_p_moments`]); Leser: [`value_moments_of`]. `value[0]`
    /// und [`value_p_of`] lesen unveraendert dieselben Stellen.
    pub(crate) value_moments: Option<(usize, usize)>,
}

impl CoreOutputs {
    /// Die vier Kernausgaenge eines Laufs, `moon` LEER, wenn der Kopf fehlt.
    /// Mit `value_p` sind die `value`-Werte zeilenweise mit ihm verschraenkt,
    /// mit `value_moments` zusaetzlich mit E[x] und E[x^2].
    fn read(&self, out: &TVec<TValue>) -> TractResult<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)> {
        let value = read_head(out, self.value)?;
        let value = match (self.value_p, self.value_moments) {
            (None, _) => value,
            (Some(i), None) => interleave_value_p(value, read_head(out, i)?).map_err(TractError::msg)?,
            (Some(i), Some((i1, i2))) => {
                interleave_value_p_moments(value, read_head(out, i)?, read_head(out, i1)?, read_head(out, i2)?)
                    .map_err(TractError::msg)?
            }
        };
        Ok((
            read_head(out, self.policy)?,
            value,
            read_optional_head(out, self.moon)?,
            read_head(out, self.points)?,
        ))
    }
}

/// Verschraenkt den flachen Batch-Ausgang `value` ([N] bzw. [N, 1]) mit
/// `value_p` (gleiche Laenge) zu `[v0, p0, v1, p1, ...]`, damit die
/// Zeilen-Splitter (`split_batch_n`, `split_batch2`) je Zeile `[v_i, p_i]`
/// liefern. Ungleiche Laengen sind ein Fehler (kein stilles Abschneiden).
pub(crate) fn interleave_value_p(value: Vec<f32>, value_p: Vec<f32>) -> Result<Vec<f32>, String> {
    if value.len() != value_p.len() {
        return Err(format!(
            "value_p: {} Werte, value: {} -- erwartet je Zeile genau einen Wert in beiden",
            value_p.len(),
            value.len()
        ));
    }
    Ok(value.into_iter().zip(value_p).flat_map(|(v, p)| [v, p]).collect())
}

/// P(Sieg) einer `value`-Zeile, wenn das Netz den Margin-Zusatzausgang
/// `value_p` hat (Zeile `[value, value_p]`, siehe [`CoreOutputs::value_p`]);
/// `None` bei jedem anderen Netz (Zeile `[value]`).
pub(crate) fn value_p_of(value_row: &[f32]) -> Option<f32> {
    value_row.get(1).copied()
}

/// Wie [`interleave_value_p`], zusaetzlich mit den Margin-Momenten `value_m1`
/// (E[x]) und `value_m2` (E[x^2]): `[v0, p0, a0, b0, v1, p1, a1, b1, ...]`,
/// damit die Zeilen-Splitter je Zeile `[v_i, p_i, a_i, b_i]` liefern. Alle vier
/// Ausgaenge muessen gleich lang sein (kein stilles Abschneiden).
pub(crate) fn interleave_value_p_moments(
    value: Vec<f32>,
    value_p: Vec<f32>,
    value_m1: Vec<f32>,
    value_m2: Vec<f32>,
) -> Result<Vec<f32>, String> {
    let n = value.len();
    if value_p.len() != n || value_m1.len() != n || value_m2.len() != n {
        return Err(format!(
            "value/value_p/value_m1/value_m2: {}/{}/{}/{} Werte -- erwartet je Zeile genau einen Wert in allen vier",
            n,
            value_p.len(),
            value_m1.len(),
            value_m2.len()
        ));
    }
    let mut out = Vec::with_capacity(4 * n);
    for i in 0..n {
        out.extend_from_slice(&[value[i], value_p[i], value_m1[i], value_m2[i]]);
    }
    Ok(out)
}

/// (E[x], E[x^2]) der Margin-Verteilung einer `value`-Zeile, wenn das Netz die
/// Zusatzausgaenge `value_m1`/`value_m2` hat (Zeile `[value, value_p,
/// value_m1, value_m2]`, siehe [`CoreOutputs::value_moments`]); `None` bei
/// jeder kuerzeren Zeile. x = Endmargin in Punkten aus Sicht des am Blatt
/// Ziehenden.
pub(crate) fn value_moments_of(value_row: &[f32]) -> Option<(f32, f32)> {
    match value_row {
        [_, _, m1, m2, ..] => Some((*m1, *m2)),
        _ => None,
    }
}

/// Einen Pflicht-Ausgang lesen; ein fehlender Index ist ein Fehler, kein Panic.
fn read_head(out: &TVec<TValue>, idx: usize) -> TractResult<Vec<f32>> {
    let t = out.get(idx).ok_or_else(|| {
        TractError::msg(format!("ONNX-Lauf lieferte {} Ausgaenge, erwartet Index {idx}", out.len()))
    })?;
    Ok(t.to_plain_array_view::<f32>()?.iter().copied().collect())
}

/// Einen optionalen Ausgang lesen: kein Kopf oder zu wenige Ausgaenge ->
/// leerer Vektor (die etablierte "kein Kopf"-Konvention von opp_points/ownership).
fn read_optional_head(out: &TVec<TValue>, idx: Option<usize>) -> TractResult<Vec<f32>> {
    match idx {
        Some(i) if out.len() > i => read_head(out, i),
        _ => Ok(Vec::new()),
    }
}

/// Reine Namenslogik der Kernausgaenge (ohne ONNX-Datei testbar):
///
/// * Traegt KEIN Ausgang einen Namen, gilt die alte Positionsregel
///   0=policy, 1=value, 2=moon, 3=points (mindestens vier Ausgaenge). Am
///   2026-11-30 trug jedes ONNX unter `models/` Namen; der Rueckfall ist nur
///   fuer einen namenlosen Fremd-Export da.
/// * Sonst entscheidet der Name: `policy`, `value`, `points` muessen da sein
///   (sonst Ladefehler mit Namensliste), `moon` darf fehlen.
fn output_core_indices(names: &[Option<&str>]) -> Result<CoreOutputs, String> {
    if names.iter().all(|n| n.is_none()) {
        if names.len() < 4 {
            return Err(format!(
                "ONNX ohne Ausgangsnamen mit {} Ausgaengen -- Positionsregel braucht mindestens 4 \
                 (policy, value, moon, points)",
                names.len()
            ));
        }
        return Ok(CoreOutputs { policy: 0, value: 1, moon: Some(2), points: 3, value_p: None, value_moments: None });
    }
    let find = |want: &str| names.iter().position(|n| *n == Some(want));
    let required = |want: &str| {
        find(want).ok_or_else(|| {
            format!("ONNX-Ausgang {want:?} fehlt (Pflicht: policy, value, points); vorhanden: {names:?}")
        })
    };
    // Ast M V2: nur der exakte Name; `value_p_main` (A1-Kontrollausgang)
    // ist ein anderer Ausgang.
    let value_p = find("value_p");
    // par.5d (Form-Feld): `value_m1`/`value_m2` nur per exaktem Namen, nur als
    // Paar und nur mit `value_p` -- ein halber Satz ist ein Ladefehler, kein
    // stilles Ignorieren.
    let value_moments = match (find("value_m1"), find("value_m2")) {
        (None, None) => None,
        (Some(i1), Some(i2)) => {
            if value_p.is_none() {
                return Err(format!(
                    "ONNX-Ausgaenge \"value_m1\"/\"value_m2\" ohne \"value_p\" -- die Momente gelten nur \
                     zusammen mit value_p; vorhanden: {names:?}"
                ));
            }
            Some((i1, i2))
        }
        _ => {
            return Err(format!(
                "ONNX-Ausgang \"value_m1\" oder \"value_m2\" allein -- beide oder keiner; vorhanden: {names:?}"
            ));
        }
    };
    Ok(CoreOutputs {
        policy: required("policy")?,
        value: required("value")?,
        moon: find("moon"),
        points: required("points")?,
        value_p,
        value_moments,
    })
}

/// Wie [`detect_opp_head`], fuer die Kernausgaenge. Muss aus demselben Grund
/// VOR jedem `apply_input_facts`/`into_optimized()` laufen.
fn detect_core_outputs(model: &RawModel) -> TractResult<CoreOutputs> {
    let outlets = model.output_outlets()?;
    let names: Vec<Option<&str>> = outlets.iter().map(|&o| model.outlet_label(o)).collect();
    output_core_indices(&names).map_err(TractError::msg)
}

fn detect_layout(model: &RawModel) -> TractResult<InputLayout> {
    let mut layouts = Vec::with_capacity(model.inputs.len());
    for &outlet in &model.inputs {
        let fact = model.outlet_fact(outlet)?;
        layouts.push(detect_single_outlet(fact)?);
    }
    combine_layouts(&layouts)
}

/// Reine Namens-Pruefung (Task #28, `PREREG_task28_aggression.md`): der
/// ONNX-Vertrag fuer den kuenftigen Gegner-Punkte-Kopf ist "Modelle MIT dem
/// Kopf haengen GENAU EINEN zusaetzlichen Output namens `opp_points` HINTER
/// allen bestehenden Outputs an" -- Namens- statt Positions-/Anzahl-basiert
/// erkannt, damit ein spaeterer weiterer Aux-Kopf diese Erkennung nicht
/// bricht. Von `detect_opp_head` (die den tract-Graph abfragt) getrennt,
/// damit die eigentliche Entscheidungslogik OHNE ein echtes ONNX-Modell
/// testbar ist -- es existiert noch KEIN exportiertes Netz mit diesem Kopf
/// (Python-Export folgt erst nach diesem Engine-Auftrag, siehe PREREG
/// Abschnitt "Ausfuehrungsplan" Punkt 1 vs. 2) -- gleiches Trennungsmuster
/// wie `combine_layouts`/`detect_layout` oben (siehe `tests::combine_layouts_*`).
/// AUDIT-F1 2026-08-05: liefert den INDEX von `opp_points` statt nur
/// ja/nein. Die Extraktion las vorher positionsbasiert `out[4]` -- das ist
/// laut Export-Vertrag (export_onnx.py) aber der 72-dim `ownership`-Head;
/// `opp_points` haengt HINTER ownership (und ggf. points_dist/
/// value_wdl_logits), bei realen opp-Modellen also Index 5. Der Blend las
/// damit den rohen ownership-Logit von Feld (0,0) als "Gegner-Punkte".
fn output_opp_head_index(names: &[Option<&str>]) -> Option<usize> {
    names.iter().position(|n| *n == Some("opp_points"))
}

/// Liest die ONNX-Output-Namen aus dem ROHEN (noch nicht optimierten) Graph
/// und wertet sie per `output_names_have_opp_head` aus. Muss VOR jedem
/// `apply_input_facts`/`into_optimized()`-Aufruf laufen (siehe
/// `build_from_layout`) -- Optimierung kann Outlet-Reihenfolge/-Labels
/// veraendern, die ONNX-Deklaration selbst ist dagegen immer robust lesbar
/// (analog `detect_layout`s Input-seitiges Pendant).
fn detect_opp_head(model: &RawModel) -> TractResult<Option<usize>> {
    let outlets = model.output_outlets()?;
    let names: Vec<Option<&str>> = outlets.iter().map(|&o| model.outlet_label(o)).collect();
    Ok(output_opp_head_index(&names))
}

/// Ownership-Verbraucher Teil 1 (`PREREG_ownership_consumer.md` §5 Punkt 6):
/// Pendant zu [`output_opp_head_index`] fuer den `ownership`-Ausgang.
/// Namensbasiert aus demselben Grund -- laut `export_onnx.py:121` steht
/// `ownership` heute auf Index 4, aber `points_dist`/`value_wdl_logits`/
/// `opp_points` haengen dahinter und koennen sich verschieben; ein festes
/// `out[4]` waere genau der Fehler, den AUDIT-F1 2026-08-05 fuer
/// `opp_points` schon einmal aufgeraeumt hat (dort wurde der rohe
/// ownership-Logit von Feld (0,0) als "Gegner-Punkte" gelesen).
/// Reine Namens-Pruefung, ohne tract-Graph -> ohne ONNX-Datei testbar.
fn output_own_head_index(names: &[Option<&str>]) -> Option<usize> {
    names.iter().position(|n| *n == Some("ownership"))
}

/// Wie [`detect_opp_head`], fuer `ownership`. Muss aus demselben Grund VOR
/// jedem `apply_input_facts`/`into_optimized()` laufen.
fn detect_own_head(model: &RawModel) -> TractResult<Option<usize>> {
    let outlets = model.output_outlets()?;
    let names: Vec<Option<&str>> = outlets.iter().map(|&o| model.outlet_label(o)).collect();
    Ok(output_own_head_index(&names))
}

/// Teilt einen zeilenweise (Batch zuerst) flach ausgelesenen Batch=2-Output
/// exakt in der Mitte -- funktioniert für jede Kopfgröße (policy/value/moon/
/// points), solange der Tensor row-major mit Batch als führender Achse ist
/// (Standard-ONNX-Layout, hier immer erfüllt). Leerer Input (Kopf fehlt im
/// Checkpoint, z.B. `points` bei älteren Modellen) → zwei leere Vektoren.
fn split_batch2(flat: Vec<f32>) -> (Vec<f32>, Vec<f32>) {
    let half = flat.len() / 2;
    let mut a = flat;
    let b = a.split_off(half);
    (a, b)
}

/// Verallgemeinerung von `split_batch2` auf `n` Zeilen (Perf-Auftrag,
/// 2026-08-02, `eval_batch`) -- `flat` ist ein row-major `[n, row_width]`-
/// Puffer (Standard-ONNX-Ausgabelayout, Batch als fuehrende Achse), `n`
/// muss `flat.len()` gerade teilen (garantiert: jede der vier Kopf-
/// Ausgaben hat fuer alle `n` Zeilen dieselbe Breite).
// `pub(crate)`: Weg B (`net_ort.rs`) braucht denselben Zeilen-Split fuer
// ORT-Ausgaben wie der tract-Pfad hier -- keine zweite Implementierung, die
// gegen diese hier je auseinanderlaufen koennte.
pub(crate) fn split_batch_n(flat: Vec<f32>, n: usize) -> Vec<Vec<f32>> {
    if n == 0 {
        return Vec::new();
    }
    let row_width = flat.len() / n;
    flat.chunks(row_width.max(1)).map(|c| c.to_vec()).collect()
}

/// Wie `split_batch_n`, aber fuer optionale Koepfe (Task #28 `opp_points`):
/// ein LEERER `flat`-Puffer bedeutet "Kopf fehlt im Modell", nicht "0 Werte
/// pro Zeile" -- `split_batch_n` selbst wuerde dafuer (da `flat.len()/n == 0`
/// UND `flat` leer ist) `chunks(1)` auf einem leeren Slice aufrufen, was 0
/// Chunks statt `n` leerer Zeilen liefert. `eval_batch_ex`s Aufrufer indiziert
/// `opp_rows[i]` aber fuer JEDES `i in 0..n` -- diese Variante haelt die
/// Invariante "genau `n` Zeilen" auch im leeren Fall.
pub(crate) fn split_batch_n_or_empty_rows(flat: Vec<f32>, n: usize) -> Vec<Vec<f32>> {
    if flat.is_empty() {
        return vec![Vec::new(); n];
    }
    split_batch_n(flat, n)
}

/// Puffer-Split für `InputLayout::PlanesPlusFlat` (Task #11 Phase 2): jedes
/// Sample in `samples` ist EIN zusammenhaengender Puffer `[Planes-Teil
/// (planes_len Werte), Flat-Teil (flat_len Werte)]` -- baut daraus ZWEI
/// batch-weise Puffer (Planes zuerst, dann Flat je Sample angehängt), row-
/// major mit Batch als führender Achse (Standard-ONNX-Layout). Reine
/// Arithmetik ohne tract-Aufruf, daher direkt testbar (`tests::split_planes_flat_*`)
/// -- von `Net::build_inputs` für den eigentlichen Tensor-Bau genutzt.
// `pub(crate)`: Weg B (`net_ort.rs::build_ort_inputs`) braucht denselben
// Puffer-Split fuer `InputLayout::PlanesPlusFlat` wie `build_inputs` hier.
// Nur noch von den Tests aufgerufen (Z. 1174/1182), und das mit Absicht:
// diese Fassung ist die REFERENZ, gegen die `split_planes_flat_batch_src`
// geprueft wird -- sie haelt den Befund vom 2026-08-25 fest (die
// Modell-Laenge als Offset in den Puffer des BAUERS verschiebt den
// Flat-Block, sobald der Bauer breiter wird). Wer sie loescht, loescht
// die Gegenprobe.
#[allow(dead_code)]
pub(crate) fn split_planes_flat_batch(samples: &[&[f32]], planes_len: usize, flat_len: usize) -> (Vec<f32>, Vec<f32>) {
    // Bedeutung UNVERAENDERT: Quell- und Zielbreite des Planes-Blocks sind
    // gleich. Die Kompatibilitaets-Variante ist `..._src` und wird nur dort
    // benutzt, wo ein echter Feature-Puffer auf ein Modell trifft.
    split_planes_flat_batch_src(samples, planes_len, planes_len, flat_len)
}

/// Wie [`split_planes_flat_batch`], aber mit AUSDRUECKLICHER Quell-Laenge des
/// Planes-Blocks -- die Laenge, die der FEATURE-BAUER erzeugt, nicht die, die
/// das Modell erwartet.
///
/// **Warum das getrennt sein muss** (Befund 2026-08-25, vor dem Bau der
/// Erreichbarkeits-Ebenen): die alte Fassung schnitt den Flat-Block mit
/// `s[planes_len .. planes_len + flat_len]` und benutzte damit die
/// MODELL-Laenge als Offset in den Puffer des BAUERS. Solange beide Laengen
/// gleich waren, stimmte das. Sobald der Bauer eine Ebene mehr liefert als
/// ein Altmodell erwartet, verschiebt sich der Flat-Block um genau diese
/// Ebene: die Tensor-FORMEN bleiben gueltig, die WERTE sind falsch. Ein
/// stiller Datenfehler ohne Absturz -- die Sorte, die erst drei Messungen
/// spaeter auffaellt.
///
/// Richtig ist: den Planes-Block ab 0 auf die Modellbreite kuerzen (neue
/// Ebenen haengen hinten), und den Flat-Block ab der QUELL-Grenze lesen und
/// dort ebenfalls kuerzen. Damit bleiben Altmodelle bitgleich, waehrend der
/// Bauer waechst.
pub(crate) fn split_planes_flat_batch_src(
    samples: &[&[f32]],
    src_planes_len: usize,
    planes_len: usize,
    flat_len: usize,
) -> (Vec<f32>, Vec<f32>) {
    let batch = samples.len();
    let mut planes_buf = Vec::with_capacity(batch * planes_len);
    let mut flat_buf = Vec::with_capacity(batch * flat_len);
    for s in samples {
        planes_buf.extend_from_slice(&s[..planes_len]);
        flat_buf.extend_from_slice(&s[src_planes_len..src_planes_len + flat_len]);
    }
    (planes_buf, flat_buf)
}

/// Softmax über Logits (für Policy-Priors).
pub fn softmax(logits: &[f32]) -> Vec<f32> {
    let m = logits.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = logits.iter().map(|&x| (x - m).exp()).collect();
    let sum: f32 = exps.iter().sum();
    if sum > 0.0 {
        exps.iter().map(|&e| e / sum).collect()
    } else {
        vec![1.0 / logits.len() as f32; logits.len()]
    }
}

/// Sucht ein Testmodell und gibt seinen Pfad zurueck, oder `None`, wenn es
/// weder lokal noch als eingefrorenes Artefakt vorliegt. Siehe
/// [`test_model_path`] fuer die harte Variante (Regelfall).
///
/// Suchreihenfolge:
/// 1. `../models/<name>` -- Entwicklungs-Bequemlichkeit: was im Arbeits-
///    bestand liegt, gewinnt.
/// 2. `../models/frozen_champions/<stamm>/model.onnx` -- der Artefakt-Pfad,
///    wobei `<stamm>` aus `<name>` abgeleitet wird: Praefix `alphazero_` und
///    Endung `.onnx` abschneiden. Geprueft am amtierenden Champion:
///    `alphazero_v21_2d_brierbest.onnx` -> `v21_2d_brierbest` ->
///    `../models/frozen_champions/v21_2d_brierbest/model.onnx` (existiert,
///    2026-08-28 im Bestand nachgesehen).
#[cfg(test)]
pub(crate) fn test_model_path_opt(name: &str) -> Option<std::path::PathBuf> {
    let models = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
    let local = models.join(name);
    if local.exists() {
        return Some(local);
    }
    let stem = name.strip_suffix(".onnx").unwrap_or(name);
    let stem = stem.strip_prefix("alphazero_").unwrap_or(stem);
    let artifact = models.join("frozen_champions").join(stem).join("model.onnx");
    artifact.exists().then_some(artifact)
}

/// Pfad zu einem Testmodell -- EINZIGE Stelle, an der Testcode weiss, WO
/// Modelle liegen. Seit 2026-09-06 ist das feste Engine-Fixture
/// `models/engine_test.onnx` (Nutzer: "benenn es um auf engine_test.onnx"):
/// das fruehere v21_2d_brierbest-Modell (714 breit, untrainierter 72er
/// Ownership-Kopf), getrackt, unabhaengig vom amtierenden Champion.
/// Modelle liegen (vorher: 22 duplizierte `../models/...`-Pfadbauten in sechs
/// Dateien).
///
/// Anlass: das Aufraeumen von `models/` am 2026-08-28. Die alten Champion-
/// Gewichte liegen seither nicht mehr flach in `models/`, sondern nur noch im
/// eingefrorenen Artefakt (`models/frozen_champions/<name>/model.onnx`) --
/// die Tests, die hart auf `../models/alphazero_*.onnx` zeigten, waeren alle
/// gleichzeitig ausgefallen.
///
/// Suchreihenfolge und Namensableitung: siehe [`test_model_path_opt`]. Die
/// Ableitung ist bewusst generisch, damit ein KUENFTIGER Champion keine neue
/// Sonderregel braucht -- wer sein Artefakt nach dem Muster
/// `frozen_champions/<name ohne "alphazero_" und ohne ".onnx">/model.onnx`
/// ablegt, wird automatisch gefunden.
///
/// Fehlt beides, `panic!`t die Funktion (Nutzer-Regel "nie leer gruen": ein
/// Test ohne sein Modell muss LAUT scheitern, nicht still ueberspringen).
/// Wer bewusst ueberspringen will -- etwa fuer ein Alt-Modell ohne Artefakt
/// --, nimmt [`test_model_path_opt`] und dokumentiert das an der Aufrufstelle.
#[cfg(test)]
pub(crate) fn test_model_path(name: &str) -> std::path::PathBuf {
    test_model_path_opt(name).unwrap_or_else(|| {
        let models = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
        let stem = name.strip_suffix(".onnx").unwrap_or(name);
        let stem = stem.strip_prefix("alphazero_").unwrap_or(stem);
        panic!(
            "Testmodell {name:?} liegt WEDER unter {:?} NOCH als eingefrorenes \
             Artefakt unter {:?} -- Test-Voraussetzung fehlt, der Test darf nicht \
             leer-gruen bestehen (Nutzer-Regel: nie leer gruen). Bereitstellen: \
             entweder die Datei nach models/{name} kopieren, oder das Artefakt \
             models/frozen_champions/{stem}/model.onnx anlegen (Ablage eines \
             eingefrorenen Champions), oder den Test bewusst mit --skip abwaehlen.",
            models.join(name),
            models.join("frozen_champions").join(stem).join("model.onnx"),
        )
    })
}

/// Testhilfe (Ast M, M2): ALLE Ausgaenge eines tract-Laufs nach Namen, je Ausgang die
/// Werte aller Zeilen hintereinander. Namen am rohen Graphen bestimmt, gelesen am
/// optimierten Plan per Index -- dieselbe Annahme wie `detect_core_outputs`.
#[cfg(test)]
pub(crate) fn tract_named_outputs_for_test(path: &str, feats: &[&[f32]]) -> TractResult<Vec<(String, Vec<f32>)>> {
    let base: RawModel = tract_onnx::onnx().model_for_path(path)?;
    let layout = detect_layout(&base)?;
    let names: Vec<String> =
        base.output_outlets()?.iter().map(|&o| base.outlet_label(o).unwrap_or("").to_string()).collect();
    let plan = layout.apply_input_facts(base, feats.len())?.into_optimized()?.into_runnable()?;
    let out = plan.run(build_inputs_for(layout, feats)?)?;
    let mut res = Vec::with_capacity(names.len());
    for (i, name) in names.into_iter().enumerate() {
        res.push((name, read_head(&out, i)?));
    }
    Ok(res)
}

/// Name des AMTIERENDEN Champions aus `models/champion.txt` (ohne
/// `alphazero_`-Praefix, ohne Endung -- genau so, wie `tools/set_champion.py`
/// die Datei schreibt).
///
/// Anlass (Nutzer-Randbedingung 2026-08-28): "es gibt immer nur EINEN
/// Champion, Alt-Champions koennen rausrotieren". Testcode, der einen
/// Modellnamen HART verdrahtet, faellt beim naechsten Aufraeumen von
/// `models/` aus -- genau das ist am 2026-08-28 passiert (Aufraeumen der
/// flachen `models/alphazero_*.onnx`). Wer ein Netz nur als MECHANIK-
/// Traeger braucht (Batcher, Wurzel-Batching, Paritaets-Fixture), nimmt
/// diesen Einstieg und wird damit automatisch mit-rotiert.
///
/// Herkunft der Logik: aus `self_play.rs::tests::load_test_net_for_gating`
/// hierher gehoben (dort seit dem Champion-Pfad-Bugfix), damit die
/// `champion.txt`-Aufloesung EINMAL existiert statt je Modul dupliziert.
///
/// `panic!`t bei fehlender/leerer Datei (Nutzer-Regel "nie leer gruen").
#[cfg(test)]
pub(crate) fn test_champion_name() -> String {
    // Vorab-Probe vor einer Promotion (g3-b18s2): `MOSAIC_TEST_CHAMPION=<name>` laesst
    // die Suite so laufen, als stuende der Name in `models/champion.txt`, OHNE die Datei
    // zu aendern. Nur Testcode (`cfg(test)`), kein Spielpfad. Leer/ungesetzt = Bestand.
    if let Some(name) = std::env::var("MOSAIC_TEST_CHAMPION").ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
        return name;
    }
    let champion_txt =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../models/champion.txt");
    let raw = std::fs::read_to_string(&champion_txt).unwrap_or_else(|e| {
        panic!(
            "{champion_txt:?} nicht lesbar ({e}) -- der Test braucht den amtierenden \
             Champion, kein stiller Skip erlaubt (Nutzer-Regel: nie leer gruen)."
        )
    });
    let name = raw.trim().to_string();
    assert!(
        !name.is_empty(),
        "{champion_txt:?} ist leer -- der Test braucht den amtierenden Champion \
         (Nutzer-Regel: nie leer gruen)."
    );
    name
}

/// Pfad zum ONNX des amtierenden Champions -- [`test_champion_name`] plus
/// [`test_model_path`] (findet also sowohl `models/alphazero_<name>.onnx` als
/// auch `models/frozen_champions/<name>/model.onnx`).
#[cfg(test)]
pub(crate) fn test_champion_model_path() -> std::path::PathBuf {
    test_model_path(&format!("alphazero_{}.onnx", test_champion_name()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};

    // ── Task #11 Phase 2: Layout-Erkennung + Puffer-Split (rein, kein ONNX) ──

    #[test]
    fn flat_len_matches_layout_variant() {
        assert_eq!(InputLayout::Flat(708).flat_len(), 708);
        assert_eq!(InputLayout::Planes { c: 76, h: 6, w: 6 }.flat_len(), 76 * 6 * 6);
        assert_eq!(
            InputLayout::PlanesPlusFlat { c: 76, h: 6, w: 6, flat: 708 }.flat_len(),
            76 * 6 * 6 + 708
        );
    }

    #[test]
    fn combine_layouts_valid_inputs() {
        let flat = InputLayout::Flat(708);
        let planes = InputLayout::Planes { c: 76, h: 6, w: 6 };
        // Ein Input: durchreichen.
        assert_eq!(combine_layouts(&[flat]).unwrap(), flat);
        assert_eq!(combine_layouts(&[planes]).unwrap(), planes);
        // Zwei Inputs, Planes dann Flat: PlanesPlusFlat.
        let combined = combine_layouts(&[planes, flat]).expect("gueltige Kombination");
        assert_eq!(combined, InputLayout::PlanesPlusFlat { c: 76, h: 6, w: 6, flat: 708 });
    }

    #[test]
    fn combine_layouts_invalid_input_sets_are_hard_errors() {
        // Kein stiller Fallback. Tabelle: (Fall, Eingabe); jeder Fall war
        // frueher ein eigener Test bzw. eine eigene Zeile.
        let flat = InputLayout::Flat(708);
        let planes = InputLayout::Planes { c: 76, h: 6, w: 6 };
        let cases: Vec<(&str, Vec<InputLayout>)> = vec![
            // Flat zuerst, Planes zweitens -- NICHT die vereinbarte Konvention
            // (Planes muss Input 0 sein).
            ("wrong_order_flat_then_planes", vec![flat, planes]),
            ("two_flat_inputs", vec![InputLayout::Flat(708), InputLayout::Flat(5)]),
            ("zero_inputs", vec![]),
            ("three_inputs", vec![flat, flat, flat]),
        ];
        for (case, inputs) in cases {
            assert!(combine_layouts(&inputs).is_err(), "Fall {case}");
        }
    }

    #[test]
    fn split_planes_flat_batch_splits_each_sample_and_concatenates_per_part() {
        // 2 Samples, planes_len=3, flat_len=2 -- je Sample [p0,p1,p2,f0,f1].
        let sample_a: Vec<f32> = vec![1.0, 2.0, 3.0, 100.0, 200.0];
        let sample_b: Vec<f32> = vec![4.0, 5.0, 6.0, 300.0, 400.0];
        let (planes_buf, flat_buf) =
            split_planes_flat_batch(&[&sample_a, &sample_b], 3, 2);
        assert_eq!(planes_buf, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(flat_buf, vec![100.0, 200.0, 300.0, 400.0]);

        // Einzelnes Sample: Roundtrip.
        let sample: Vec<f32> = (0..79).map(|i| i as f32).collect(); // 76 planes + 3 flat
        let (planes_buf, flat_buf) = split_planes_flat_batch(&[&sample], 76, 3);
        assert_eq!(planes_buf.len(), 76);
        assert_eq!(flat_buf.len(), 3);
        assert_eq!(planes_buf, sample[..76].to_vec());
        assert_eq!(flat_buf, sample[76..].to_vec());
    }

    /// Lädt den amtierenden Champion für den Batching-Paritätstest (Paket 1).
    /// Bis 2026-08-15 zeigte der Lader auf `alphazero_v10_best.onnx` (existiert
    /// seit dem NUM_ACTIONS-Wechsel nicht mehr) und ÜBERSPRANG bei Abwesenheit
    /// still -- der Test lief seither leer-grün, ohne je zu prüfen. Deshalb
    /// jetzt: existierendes Modell + harter Fehler statt Skip (Nutzer-Regel:
    /// nie leer gruen; Präzedenz `self_play.rs::load_test_net_for_gating`).
    fn load_test_net() -> Net {
        let path = test_model_path("engine_test.onnx");
        Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht \
             leer-gruen bestehen (Nutzer-Regel: nie leer gruen). Lokales models/-Checkpoint \
             bereitstellen oder den Test bewusst mit --skip abwaehlen."
        ))
    }

    /// Paket 1, Kernabsicherung: `eval_pair(a, b)` muss elementweise (Toleranz
    /// 1e-5) exakt dasselbe liefern wie zwei getrennte `eval(a)` + `eval(b)`
    /// -- der Batch=2-Plan darf die Zahlen nicht verändern, nur die Anzahl
    /// der ONNX-Aufrufe reduzieren. Zufällige Feature-Vektoren reichen hier
    /// (reiner Zahlen-Durchlauf durch den Graphen, keine Spielzustands-
    /// Semantik nötig).
    #[test]
    fn eval_pair_matches_two_single_evals() {
        let net = load_test_net();
        let mut rng = StdRng::seed_from_u64(7);
        let close = |x: &[f32], y: &[f32]| -> bool {
            x.len() == y.len() && x.iter().zip(y).all(|(u, v)| (u - v).abs() < 1e-5)
        };
        for trial in 0..5u32 {
            let feats_a: Vec<f32> = (0..builder_input_len()).map(|_| rng.random_range(-1.0f32..1.0)).collect();
            let feats_b: Vec<f32> = (0..builder_input_len()).map(|_| rng.random_range(-1.0f32..1.0)).collect();
            let (pa, va, ma, pta) = net.eval(&feats_a).expect("eval a");
            let (pb, vb, mb, ptb) = net.eval(&feats_b).expect("eval b");
            let ((pa2, va2, ma2, pta2), (pb2, vb2, mb2, ptb2)) =
                net.eval_pair(&feats_a, &feats_b).expect("eval_pair");

            assert!(close(&pa, &pa2), "Durchlauf {trial}: policy_a weicht ab");
            assert!(close(&va, &va2), "Durchlauf {trial}: value_a weicht ab");
            assert!(close(&ma, &ma2), "Durchlauf {trial}: moon_a weicht ab");
            assert!(close(&pta, &pta2), "Durchlauf {trial}: points_a weicht ab");
            assert!(close(&pb, &pb2), "Durchlauf {trial}: policy_b weicht ab");
            assert!(close(&vb, &vb2), "Durchlauf {trial}: value_b weicht ab");
            assert!(close(&mb, &mb2), "Durchlauf {trial}: moon_b weicht ab");
            assert!(close(&ptb, &ptb2), "Durchlauf {trial}: points_b weicht ab");
        }
    }

    /// Laedt ein lokal vorhandenes Modell fuer `eval_batch`-Tests. Bis
    /// 2026-08-15 zeigte der Lader auf `alphazero_v18_best.onnx` (inzwischen
    /// ebenfalls aus dem Bestand gefallen) und gab bei Abwesenheit still
    /// `None` -- die drei `eval_batch`-Tests liefen seither leer-gruen.
    /// Jetzt: Champion + harter Fehler statt Skip (Nutzer-Regel: nie leer
    /// gruen).
    /// Vertragliche Eingabelaenge fuer `eval`/`eval_batch`: die Laenge, die
    /// der BAUER liefert, nicht die des Modells. Seit der Bauer breiter sein
    /// darf als ein Altmodell (`split_planes_flat_batch_src`) faellt beides
    /// auseinander -- `net.input_size()` ist die MODELL-Erwartung
    /// (`InputLayout::flat_len`), gefuettert wird aber immer der volle
    /// Bauer-Puffer, den die Schicht dann kuerzt. Tests, die mit
    /// `net.input_size()` synthetisieren, pruefen daher seit 2026-08-25 den
    /// falschen Vertrag (Symptom: `range end index ... out of range`).
    fn builder_input_len() -> usize {
        crate::features::NUM_PLANES_VALUES + crate::features::INPUT_SIZE
    }

    fn load_eval_batch_test_net() -> Net {
        let path = test_model_path("engine_test.onnx");
        Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht \
             leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ))
    }

    /// par.10.15: Batch-Plaene entstehen erst beim ersten Gebrauch, je N genau
    /// einer; ungueltige N bleiben ein Fehler.
    #[test]
    fn batch_plans_are_built_lazily_per_n() {
        let net = load_eval_batch_test_net();
        assert_eq!(net.model_batch.built(), 0, "beim Laden kein Batch-Plan");
        let f = vec![0.1f32; builder_input_len()];
        let refs: Vec<&[f32]> = vec![f.as_slice(); 3];
        net.eval_batch(&refs).expect("N=3");
        net.eval_batch(&refs).expect("N=3 erneut");
        assert_eq!(net.model_batch.built(), 1, "genau der Plan fuer N=3");
        assert!(net.eval_batch(&[]).is_err(), "N=0 bleibt ein Fehler");
        let too_many: Vec<&[f32]> = vec![f.as_slice(); EVAL_BATCH_MAX_N + 1];
        assert!(net.eval_batch(&too_many).is_err(), "N > EVAL_BATCH_MAX_N bleibt ein Fehler");
        assert_eq!(net.model_batch.built(), 1);
    }

    /// Diagnose (par.10.15, nicht im Standardlauf): Ladezeit mit lazy Plaenen
    /// und die Zeit, die der fruehere eager Bau aller 128 Batch-Plaene
    /// zusaetzlich kostete. Aufruf:
    /// `cargo test --release --lib batch_plan_build_cost -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn batch_plan_build_cost() {
        let path = crate::net::test_champion_model_path();
        let p = path.to_str().unwrap();
        let t0 = std::time::Instant::now();
        let net = Net::load_auto(p).expect("Champion ladbar");
        let load_s = t0.elapsed().as_secs_f64();
        let t1 = std::time::Instant::now();
        for n in 1..=EVAL_BATCH_MAX_N {
            net.model_batch.get(n).expect("Plan");
        }
        let all_s = t1.elapsed().as_secs_f64();
        eprintln!("[batch_plan_build_cost] {p}: load_auto {load_s:.3} s, alle 128 Batch-Plaene zusaetzlich {all_s:.3} s");
    }

    /// Perf-Auftrag (2026-08-02), Kernabsicherung fuer `eval_batch`: fuer
    /// mehrere `N` muss `eval_batch(feats[0..N])` elementweise (gleiche
    /// Toleranz 1e-5 wie `eval_pair_matches_two_single_evals` oben -- kein
    /// strengerer Anspruch als der bestehende Praezedenzfall, tract liefert
    /// fuer verschiedene Batch-Plaene NICHT garantiert bitgleiche Werte,
    /// siehe dortiger Kommentar) dasselbe liefern wie `N` sequenzielle
    /// `eval()`-Aufrufe. Deckt zusaetzlich `N=1` (Batch=1-eigener Plan,
    /// nicht `self.model` selbst) und `N=EVAL_BATCH_MAX_N` (Randwert) ab.
    #[test]
    fn eval_batch_matches_n_single_evals() {
        let net = load_eval_batch_test_net();
        let mut rng = StdRng::seed_from_u64(11);
        let close = |x: &[f32], y: &[f32]| -> bool {
            x.len() == y.len() && x.iter().zip(y).all(|(u, v)| (u - v).abs() < 1e-5)
        };
        for &n in &[1usize, 2, 3, 5, 9, 16] {
            let feats: Vec<Vec<f32>> = (0..n)
                .map(|_| (0..builder_input_len()).map(|_| rng.random_range(-1.0f32..1.0)).collect())
                .collect();
            let feats_refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();
            let single: Vec<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)> =
                feats.iter().map(|f| net.eval(f).expect("eval")).collect();
            let batched = net.eval_batch(&feats_refs).expect("eval_batch");
            assert_eq!(batched.len(), n, "N={n}: eval_batch muss genau N Ergebnisse liefern");
            for i in 0..n {
                assert!(close(&single[i].0, &batched[i].0), "N={n} Zeile {i}: policy weicht ab");
                assert!(close(&single[i].1, &batched[i].1), "N={n} Zeile {i}: value weicht ab");
                assert!(close(&single[i].2, &batched[i].2), "N={n} Zeile {i}: moon weicht ab");
                assert!(close(&single[i].3, &batched[i].3), "N={n} Zeile {i}: points weicht ab");
            }
        }
    }

    // ── Task #28 (`PREREG_task28_aggression.md`): `opp_points`-Kopf-Erkennung ──
    // Kein reales Modell mit dem Kopf existiert bislang (Python-Export folgt
    // erst nach diesem Engine-Auftrag) -- die Erkennungslogik ist deshalb rein
    // ueber die Namens-Liste getestet, kein ONNX-Zugriff noetig (analog
    // `combine_layouts_*` oben).

    #[test]
    fn output_opp_head_index_cases() {
        // Tabelle: (Fall, Namensliste, erwarteter Index). Jeder Fall war frueher
        // ein eigener Test.
        let cases: Vec<(&str, Vec<Option<&str>>, Option<usize>)> = vec![
            // REALER Export-Vertrag (export_onnx.py, gegen echtes ONNX
            // verifiziert 2026-08-05): opp_points haengt HINTER ownership.
            // AUDIT-F1: der Vorgaenger-Test liess `ownership` aus der Liste weg
            // und dokumentierte damit genau den Vertrag, den der Export nie
            // erfuellt hat -- die Extraktion las out[4] = ownership (72 Logits)
            // als Gegner-Punkte.
            (
                "real_export_order_is_five",
                vec![Some("policy"), Some("value"), Some("moon"), Some("points"),
                     Some("ownership"), Some("opp_points")],
                Some(5),
            ),
            // Vollausbau (points_dist + value_wdl_logits aktiv): opp_points
            // bleibt laut Export-Doku IMMER der zuletzt angehaengte Output.
            (
                "with_points_dist_and_wdl_is_last",
                vec![Some("policy"), Some("value"), Some("moon"), Some("points"),
                     Some("ownership"), Some("points_dist"), Some("value_wdl_logits"),
                     Some("opp_points")],
                Some(7),
            ),
            (
                "absent_on_legacy_model",
                vec![Some("policy"), Some("value"), Some("moon"), Some("points"),
                     Some("ownership")],
                None,
            ),
            // tract liefert `None`, wenn ein Outlet kein explizites Label hat --
            // darf die Suche nicht crashen lassen, nur "nicht gefunden" liefern.
            (
                "ignores_unnamed_or_unlabeled_outlets",
                vec![None, Some("value"), None, Some("points")],
                None,
            ),
            // Namens- statt Positions-basiert: auch wenn `opp_points`
            // (hypothetisch) nicht an letzter Stelle stuende, muss der korrekte
            // Index geliefert werden.
            (
                "is_position_independent",
                vec![Some("policy"), Some("opp_points"), Some("value")],
                Some(1),
            ),
            ("empty_list_is_none", vec![], None),
        ];
        for (case, names, expected) in cases {
            assert_eq!(output_opp_head_index(&names), expected, "Fall {case}");
        }
    }

    // ── Ownership-Verbraucher Teil 1: `ownership`-Kopf-Erkennung ──
    // Gleiches Muster wie oben: reine Namenslogik, kein ONNX-Zugriff.

    #[test]
    fn output_own_head_index_cases() {
        // Tabelle: (Fall, Namensliste, erwarteter Index).
        let cases: Vec<(&str, Vec<Option<&str>>, Option<usize>)> = vec![
            // `export_onnx.py:121` (`out_names = [policy, value, moon, points,
            // ownership]`): `ownership` steht auf Index 4, alle spaeteren Koepfe
            // haengen DAHINTER.
            (
                "real_export_order_is_four",
                vec![Some("policy"), Some("value"), Some("moon"), Some("points"),
                     Some("ownership"), Some("opp_points")],
                Some(4),
            ),
            // Alt-Export ohne den Kopf (real: `alphazero_v17_best.onnx`).
            (
                "absent_on_legacy_export",
                vec![Some("policy"), Some("value"), Some("moon"), Some("points")],
                None,
            ),
            ("empty_list_is_none", vec![], None),
            // Namens- statt positionsbasiert: eine verschobene Reihenfolge findet
            // den Kopf trotzdem (das ist der ganze Zweck der Erkennung).
            (
                "shifted_order_still_found",
                vec![Some("policy"), Some("ownership"), Some("value")],
                Some(1),
            ),
            // Unbenannte Outlets duerfen nicht faelschlich treffen.
            (
                "unnamed_outlets_do_not_match",
                vec![None, None, Some("ownership")],
                Some(2),
            ),
        ];
        for (case, names, expected) in cases {
            assert_eq!(output_own_head_index(&names), expected, "Fall {case}");
        }
    }

    // ── K7: Kernausgaenge per Name, moon optional ──

    #[test]
    fn output_core_indices_tessa_export_order() {
        // Tabelle: (Fall, Ausgangsnamen, erwartete Kernindizes). Jeder Fall
        // war frueher ein eigener Test.
        let cases: Vec<(&str, Vec<Option<&str>>, CoreOutputs)> = vec![
            // Tessa (`alphazero_v35-b16_brierbest.onnx`, am 2026-11-30 gelesen):
            // policy, value, moon, points, ownership, value_wdl_logits, opp_points.
            (
                "tessa_export_order",
                vec![Some("policy"), Some("value"), Some("moon"), Some("points"),
                     Some("ownership"), Some("value_wdl_logits"), Some("opp_points")],
                CoreOutputs { policy: 0, value: 1, moon: Some(2), points: 3, value_p: None, value_moments: None },
            ),
            // Neues Netz (K7): kein moon, kein ownership. `points` steht auf
            // Index 2 -- die alte Positionsregel haette es als Mond gelesen.
            (
                "without_moon_reads_points_by_name",
                vec![Some("policy"), Some("value"), Some("points"),
                     Some("value_wdl_logits"), Some("opp_points")],
                CoreOutputs { policy: 0, value: 1, moon: None, points: 2, value_p: None, value_moments: None },
            ),
            // Unbenannter Export: Positionsregel.
            (
                "unnamed_export_falls_back_to_positions",
                vec![None, None, None, None, None],
                CoreOutputs { policy: 0, value: 1, moon: Some(2), points: 3, value_p: None, value_moments: None },
            ),
        ];
        for (case, names, expected) in cases {
            assert_eq!(output_core_indices(&names), Ok(expected), "Fall {case}");
        }
        let too_short: Vec<Option<&str>> = vec![None, None, None];
        assert!(output_core_indices(&too_short).is_err(), "Fall unnamed_too_short");
    }

    #[test]
    fn output_core_indices_missing_required_head_is_an_error() {
        let names = vec![Some("policy"), Some("moon"), Some("points")];
        let err = output_core_indices(&names).unwrap_err();
        assert!(err.contains("\"value\""), "Fehlermeldung nennt den fehlenden Kopf: {err}");
    }

    /// Ast M V2: der Margin-Export (`neural_net.py` `output_names`) traegt
    /// `margin_logits`, `value_p`, `value_eu` und bei A1 `value_p_main`; nur der
    /// exakte Name `value_p` wird gelesen. WDL-Export ohne `value_p`: `None`.
    /// Dazu die Verschraenkung `value`/`value_p`: je Zeile `[v, p]`, die
    /// Zeilen-Splitter liefern genau das; ungleiche Laengen sind ein Fehler.
    #[test]
    fn output_core_indices_finds_value_p_only_by_exact_name() {
        let margin = vec![Some("policy"), Some("value"), Some("points"), Some("margin_logits"),
                          Some("value_p"), Some("value_eu"), Some("opp_points"),
                          Some("margin_round_logits"), Some("margin_leaf_logits"),
                          Some("value_p_main"), Some("value_eu_main")];
        assert_eq!(output_core_indices(&margin).unwrap().value_p, Some(4));
        let a1_main_only = vec![Some("policy"), Some("value"), Some("points"), Some("value_p_main")];
        assert_eq!(output_core_indices(&a1_main_only).unwrap().value_p, None);
        let wdl = vec![Some("policy"), Some("value"), Some("points"),
                       Some("value_wdl_logits"), Some("opp_points")];
        assert_eq!(output_core_indices(&wdl).unwrap().value_p, None);

        // Verschraenkung `value`/`value_p` (Zeilenform `[v, p]`).
        let flat = interleave_value_p(vec![0.2, -0.4, 0.6], vec![0.7, 0.1, 0.9]).unwrap();
        assert_eq!(flat, vec![0.2, 0.7, -0.4, 0.1, 0.6, 0.9]);
        let rows = split_batch_n(flat.clone(), 3);
        assert_eq!(rows, vec![vec![0.2, 0.7], vec![-0.4, 0.1], vec![0.6, 0.9]]);
        assert_eq!(value_p_of(&rows[1]), Some(0.1));
        let (a, b) = split_batch2(interleave_value_p(vec![0.2, -0.4], vec![0.7, 0.1]).unwrap());
        assert_eq!((a, b), (vec![0.2, 0.7], vec![-0.4, 0.1]));
        assert_eq!(value_p_of(&[0.2]), None, "Zeile ohne value_p");
        assert!(interleave_value_p(vec![0.2, 0.3], vec![0.7]).is_err());
    }

    /// par.5d (Form-Feld): `value_m1`/`value_m2` nur per exaktem Namen, nur als
    /// Paar und nur mit `value_p`; ohne beide (jedes Bestandsnetz) `None`.
    /// Dazu die Verschraenkung mit Momenten: je Zeile `[v, p, m1, m2]`; die
    /// Bestandsleser `value[0]` und `value_p_of` lesen unveraendert,
    /// `value_moments_of` liest die Plaetze 2 und 3 und gibt bei kuerzeren Zeilen
    /// `None`.
    #[test]
    fn output_core_indices_finds_value_moments_only_as_pair_with_value_p() {
        let full = vec![Some("policy"), Some("value"), Some("points"), Some("margin_logits"),
                        Some("value_p"), Some("value_eu"), Some("value_m1"), Some("value_m2")];
        let c = output_core_indices(&full).unwrap();
        assert_eq!((c.value_p, c.value_moments), (Some(4), Some((6, 7))));
        // Reihenfolge der Ausgaenge egal, nur der Name zaehlt.
        let swapped = vec![Some("value_m2"), Some("policy"), Some("value"), Some("points"),
                           Some("value_m1"), Some("value_p")];
        assert_eq!(output_core_indices(&swapped).unwrap().value_moments, Some((4, 0)));
        // Bestand ohne Momente: None, value_p unberuehrt.
        let margin = vec![Some("policy"), Some("value"), Some("points"), Some("value_p")];
        assert_eq!(output_core_indices(&margin).unwrap().value_moments, None);
        // Aehnliche Namen zaehlen nicht.
        let similar = vec![Some("policy"), Some("value"), Some("points"), Some("value_p"),
                           Some("value_m1_main"), Some("value_m2_main")];
        assert_eq!(output_core_indices(&similar).unwrap().value_moments, None);
        // Einer allein: Ladefehler.
        let only_m1 = vec![Some("policy"), Some("value"), Some("points"), Some("value_p"), Some("value_m1")];
        assert!(output_core_indices(&only_m1).is_err());
        let only_m2 = vec![Some("policy"), Some("value"), Some("points"), Some("value_p"), Some("value_m2")];
        assert!(output_core_indices(&only_m2).is_err());
        // Paar ohne value_p: Ladefehler.
        let no_p = vec![Some("policy"), Some("value"), Some("points"), Some("value_m1"), Some("value_m2")];
        assert!(output_core_indices(&no_p).is_err());

        // Verschraenkung mit Momenten (Zeilenform `[v, p, m1, m2]`).
        let flat = interleave_value_p_moments(
            vec![0.2, -0.4],
            vec![0.7, 0.1],
            vec![3.5, -6.0],
            vec![40.0, 52.0],
        )
        .unwrap();
        assert_eq!(flat, vec![0.2, 0.7, 3.5, 40.0, -0.4, 0.1, -6.0, 52.0]);
        let rows = split_batch_n(flat.clone(), 2);
        assert_eq!(rows, vec![vec![0.2, 0.7, 3.5, 40.0], vec![-0.4, 0.1, -6.0, 52.0]]);
        let (a, b) = split_batch2(flat);
        assert_eq!(a, rows[0]);
        assert_eq!(b, rows[1]);
        assert_eq!(rows[1][0], -0.4);
        assert_eq!(value_p_of(&rows[1]), Some(0.1));
        assert_eq!(value_moments_of(&rows[1]), Some((-6.0, 52.0)));
        assert_eq!(value_moments_of(&[0.2, 0.7]), None, "Zeile [value, value_p]");
        assert_eq!(value_moments_of(&[0.2]), None, "Zeile [value]");
        assert_eq!(value_moments_of(&[]), None);
        assert!(interleave_value_p_moments(vec![0.2, 0.3], vec![0.7, 0.1], vec![1.0], vec![1.0, 2.0]).is_err());
        assert!(interleave_value_p_moments(vec![0.2], vec![0.7], vec![1.0], vec![]).is_err());
    }

    // ── Task #28: `split_batch_n_or_empty_rows` (reine Puffer-Arithmetik) ──

    #[test]
    fn split_batch_n_or_empty_rows_empty_and_nonempty_input() {
        // Leerer opp-Puffer muss trotzdem N Zeilen liefern.
        let rows = split_batch_n_or_empty_rows(Vec::new(), 5);
        assert_eq!(rows.len(), 5, "leerer opp-Puffer muss trotzdem N Zeilen liefern");
        assert!(rows.iter().all(|r| r.is_empty()));
        // Nichtleerer Puffer: identisch zu `split_batch_n`.
        let flat = vec![1.0f32, 2.0, 3.0, 4.0];
        let expected = split_batch_n(flat.clone(), 2);
        let actual = split_batch_n_or_empty_rows(flat, 2);
        assert_eq!(actual, expected);
    }

    // ── Task #28: `eval_ex` muss auf Legacy-Modellen (kein opp-Kopf) exakt
    // dieselben ersten vier Ausgaben liefern wie `eval` -- byte-identischer
    // Kern, nur ein zusaetzlicher (hier leerer) 5. Wert.

    // ENTFERNT 2026-08-17 (Nutzer-Entscheid): der Test
    // `eval_ex_matches_eval_on_legacy_model_and_opp_is_empty` verlangte ein
    // Modell OHNE `opp_points`- UND OHNE `ownership`-Kopf als Fixture.
    //
    // Warum er weg ist, und zwar aus Ziel- und nicht aus Aufwandsgruenden: er
    // hat zum Ziel dieses Projekts (staerkerer Spieler, Hebel Plattenblick)
    // NICHTS beigetragen. Er versicherte gegen das Laden ausgemusterter
    // Checkpoints -- ein Pfad, den kein Schritt auf dem Weg zu Plattenpunkten
    // beruehrt.
    //
    // Dazu war die Fixture strukturell nicht haltbar: ein grosses,
    // gitignoriertes Gewichtsfile aus der Champion-Linie, in einem Repo, das
    // `models/` regelmaessig aufraeumt. Sie ist ZWEIMAL still verrottet -- erst
    // hing der Test an `v18_best` und lief nach dessen Wegfall wochenlang
    // leer-gruen, dann fehlte `v17_best` und er blockierte den Push.
    //
    // Kein aktuelles Modell kann ihn ersetzen: der Export-Vertrag
    // (`export_onnx.py:121`) haengt den Ownership-Kopf immer an, das gepruefte
    // Szenario ist also nicht mehr erzeugbar. Geprueft 2026-08-17: ALLE
    // verbliebenen Modelle in `models/` liefern `ownership`.
    //
    // Falls die Kopf-Erkennung je wieder abgesichert werden soll, dann mit
    // einer winzigen COMMITTETEN ONNX-Fixture alter Signatur -- nicht mit einem
    // Modell aus der laufenden Linie.
}
