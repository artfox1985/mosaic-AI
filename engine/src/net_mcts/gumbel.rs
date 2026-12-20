//! Gumbel-Auswahl, Completed-Q, Backprop und Gumbel-Trace (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Gumbel AlphaZero (Danihelka/Guez/Schrittwieser/Silver, ICLR 2022) ───────
//
// Motivation (siehe evaluations/STATUS.md, "Struktureller Durchbruch"-
// Abschnitt): selbst nach den Widening-/Tiebreak-Fixes verteilt PUCT sein
// Sim-Budget bei ~150-195 Kandidaten in Runde 1 extrem duenn. Gumbel-Top-m +
// Sequential Halving konzentriert das Budget gezielt auf wenige Kandidaten
// statt "1 Besuch auf 150". Alle Formeln unten exakt aus der DeepMind-mctx-
// Referenzimplementierung (github.com/google-deepmind/mctx: seq_halving.py,
// qtransforms.py, action_selection.py, policies.py) uebernommen, NICHT nur
// aus der Paper-Prosa rekonstruiert -- siehe Plan-Dokument fuer die volle
// Herleitung/Quellenlage.

/// Gewicht der Q-Komponente relativ zum Log-Prior in Gumbel-Scores (§3 des
/// Plans): `σ(q) = (c_visit + max_N) · c_scale · q`. Paper-Werte (NICHT
/// mctx-Bibliotheks-Default 0.1 fuer c_scale) -- unsere Q sind schon
/// [0,1]-Win-Wahrscheinlichkeiten, keine zusaetzliche Min-Max-Rescale wie
/// bei mctx' unbeschraenkten Atari-Rewards noetig.
pub(super) const GUMBEL_C_VISIT: f64 = 50.0;
/// GEMESSEN UND BESTAETIGT (2026-07-29, Task #18) -- bleibt 1.0.
///
/// `tools/gumbel_scale_calibration.py` hat ueber 216 frozen-set-Stellungen
/// (v18_best @ 400 Sims, letzte Sequential-Halving-Phase) erhoben, wie schwer
/// `sigma(q)` gegenueber `ln(prior)` wiegt -- beide ueber DIESELBE
/// Kandidatenmenge:
///   delta_q          Median 0,0073   delta_ln(prior)  Median 1,11
///   max_N            Median 96       Verhaeltnis      Median 1,23
///   je Runde: 1,01 / 1,08 / 1,56 / 1,44
/// q und Prior wiegen also praktisch gleich schwer; fuer exakte Gleichheit
/// waere c_scale = 0,81 noetig. Die Begruendung oben traegt damit.
///
/// GEGENPROBE (gepaarter Arena-A/B, v18_best@400 vs v17_best@400, 400 Spiele
/// je Arm, identischer Basis-Seed 31415926), c_scale 1,0 gegen 0,3:
///   Arm 1,0: Champion 210:190 | Score 39,13 vs 37,77 (Summe 76,90) | Floor 13,85/14,97
///   Arm 0,3: Champion 248:152 | Score 35,59 vs 31,32 (Summe 66,91) | Floor 15,61/17,32
///   McNemar p = 0,0057
///
/// Die Siegquote spricht fuer 0,3 -- **uebernommen wurde es trotzdem NICHT**.
/// Bei 0,3 spielen BEIDE Seiten massiv schlechter: zehn Punkte weniger in der
/// Summe (-13 %) und deutlich mehr Bodenstrafen auf beiden Brettern. Ein
/// kleineres c_scale verschiebt Gewicht von der SUCHE zum Policy-Prior; die
/// Suche traegt dann weniger bei. Dass v18 dabei oefter gewinnt, misst nur, dass
/// v17 unter der verschlechterten Suche staerker einbricht (v18 hat den besseren
/// Prior) -- also RELATIVE Robustheit, nicht Staerke.
///
/// LEHRE: bei einer engine-weiten Aenderung, die BEIDE Seiten trifft, ist die
/// Siegquote im Champion-gegen-Vorgaenger-Duell KEIN gueltiges Staerkemass. Der
/// absolute Ø-Score ist hier das entscheidende Signal gewesen.
/// Laufzeit-Zelle fuer `MOSAIC_GUMBEL_C_SCALE` (Nutzer-Auftrag 2026-09-01:
/// "dann mach daraus einen knopf. damit wir uns das in der arena ansehen
/// koennen"). Vorher eine Konstante `1.0`.
///
/// ANLASS, gemessen: `tools/gumbel_scale_calibration.py` auf
/// `v23-b01_brierbest` (PREREG_prior_blind_spot par.G3) findet
/// `delta_q_median` 0,017 zwischen Geschwisterzuegen, waehrend
/// `delta_lnprior_median` bei 0,875 liegt -- der sigma-Term uebertoent den
/// Prior um Faktor 2,81 bei 400 Sims und 2,14 bei 100. Fuer Gleichgewicht
/// waere `c_scale` rund 0,36. Weil `max_N` im Faktor steckt, WAECHST das
/// Uebergewicht mit der Suchtiefe -- die mechanische Erklaerung dafuer, dass
/// tiefere Suche weniger Spalten baut (der Prior traegt das Spaltenwissen).
///
/// EINSCHRAENKUNG, ausdruecklich: prozessglobal, also NICHT pro Seite
/// setzbar. Eine Netz-gegen-Netz-Arena mit verschiedenen c_scale je Seite
/// braucht die Migration in `SearchConfig` (Praezedenz:
/// `implicit_minimax_alpha`, PREREG_agent_encapsulation par.1). Bis dahin
/// wird der Knopf ARMWEISE gemessen: beide Seiten eines Arms teilen ihn,
/// verglichen werden Arme gegen einen gemeinsamen Gegner.
static GUMBEL_C_SCALE_CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

/// Laufzeit-Wert von `c_scale`, einmalig aus `MOSAIC_GUMBEL_C_SCALE` gelesen
/// und gecacht. Default `1.0` = byte-identisches Bestandsverhalten.
pub(crate) fn gumbel_c_scale() -> f64 {
    *GUMBEL_C_SCALE_CELL.get_or_init(|| read_f64_env("MOSAIC_GUMBEL_C_SCALE", 1.0))
}

/// Anzahl der per Gumbel-Top-m an der Wurzel gezogenen Kandidaten (vor
/// Sequential Halving). Paper-/mctx-Standardwert, aus Go/Schach-Experimenten
/// mit aehnlichem/groesserem Verzweigungsfaktor -- fuer dieses Spiel noch
/// nicht eigens kalibriert (siehe Plan-Dokument, "Offene Risiken").
///
/// Dient seit Task #14 (PCR-Vorbereitung, 2026-08-02) als OBERE Grenze
/// (Ceiling) fuer `gumbel_top_m_for_budget` unten, nicht mehr als der fuer
/// JEDEN Suchaufruf feste Wert -- bleibt als eigene Konstante bestehen, weil
/// `lib.rs::engine_config_json` sie weiterhin als Referenz-/Ceiling-Wert ins
/// Lauf-Manifest schreibt (das tatsaechliche, budgetabhaengige M eines
/// einzelnen Suchaufrufs steht dort NICHT drin, nur die Obergrenze).
pub const GUMBEL_TOP_M: usize = 16;

/// Sim-budget-abhaengige Ober-Grenze fuer die Gumbel-Top-m-Kandidatenzahl
/// (Task #14, PCR-Vorbereitung, 2026-08-02): vorher war `GUMBEL_TOP_M` eine
/// reine Compile-Time-Konstante, gleich fuer JEDEN Suchaufruf, unabhaengig
/// vom tatsaechlichen Sim-Budget dieses Zugs. Mit Playout-Cap-Randomization
/// (KataGo-Vorbild, siehe `self_play.rs`) laufen im selben Prozess klassische
/// Voll-Suchen (400/600 Sims) UND sehr guenstige Cheap-Suchen (z.B. 150 Sims
/// oder weniger). Bei fixem M=16 wuerde eine Cheap-Suche mit z.B. 64 Sims
/// versuchen, 16 Kandidaten ueber `ceil(log2(16))=4` Sequential-Halving-Phasen
/// zu verteilen: 16*4=64 Sim-"Slots" (siehe `remaining_slots` unten) sind dann
/// schon aufgebraucht, nur um JEDEN Kandidaten EINMAL pro Phase zu besuchen --
/// keine Reserve mehr fuer die eigentliche Differenzierung (Sequential
/// Halving braucht MEHRERE Besuche pro Kandidat pro Phase, damit die
/// Q-Schaetzung, nach der die naechste Haelfte eliminiert wird, ueberhaupt
/// aussagekraeftig ist).
///
/// Formel: `m(budget) = clamp(round(budget / 16), 4, GUMBEL_TOP_M)`.
/// - Referenzteiler 16: bei den bisherigen Standard-Budgets ergibt
///   `round(400/16)=25` bzw. `round(600/16)=38`, beide werden vom oberen
///   Clamp auf `GUMBEL_TOP_M=16` gekappt -- IDENTISCHES Verhalten zur alten
///   fixen Konstante bei allen bisher produktiv genutzten Sim-Zahlen (400,
///   600). Regressionstest: `gumbel_top_m_for_budget_unchanged_at_400_and_600_sims`.
/// - Obere Grenze `GUMBEL_TOP_M`: der bisherige Paper-/mctx-Standardwert wird
///   durch die Skalierung nie ueberschritten -- keine unkalibrierte
///   Vergroesserung der Wurzelbreite ueber den bisher genutzten Bereich
///   hinaus.
/// - Untere Grenze 4: unter 4 Kandidaten verliert Sequential Halving an Sinn
///   (mit `ceil(log2(m))`-Phasen braucht selbst `m=2` schon eine
///   Halbierungs-Phase; bei `m=1` degeneriert die Suche zur reinen
///   Tiefensuche eines einzigen Zugs, siehe `candidates.len() <= 1`-Zweig
///   unten) -- 4 haelt auch bei sehr kleinen Cheap-Budgets eine minimale
///   Kandidaten-Diversitaet an der Wurzel.
/// - Dazwischen (z.B. Cheap-Suche mit 150 Sims -> `round(150/16)=9`):
///   proportional zum Budget, damit jeder Halbierungs-"Slot"
///   (`remaining_slots = remaining_phases * current.len()`, s.u.) im Schnitt
///   in einer aehnlichen Groessenordnung Sims pro Kandidat bleibt wie beim
///   bisherigen 400/600-Sims-Betrieb bei M=16.
pub fn gumbel_top_m_for_budget(sims: u32) -> usize {
    if let Some(m) = gumbel_top_m_override() {
        return m;
    }
    let raw = (sims as f64 / 16.0).round() as i64;
    raw.clamp(4, GUMBEL_TOP_M as i64) as usize
}

/// Fester Wurzelbreiten-Override via `MOSAIC_GUMBEL_TOP_M` (PREREG_
/// suchpfad_nachmessungen.md, Messung 2 -- m-Formel vs feste Breite bei
/// niedrigen Sims). `0`/nicht gesetzt/nicht parsbar = `None` = Formel
/// (Bestandsverhalten). Einmalig gelesen (OnceLock, #30-Muster); wirkt
/// auf JEDEN `gumbel_top_m_for_budget`-Aufruf, `m_prime = min(m, n_root)`
/// begrenzt weiterhin auf die legale Zugzahl.
pub(super) fn gumbel_top_m_override() -> Option<usize> {
    static CELL: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let m = read_f64_env("MOSAIC_GUMBEL_TOP_M", 0.0);
        if m >= 1.0 { Some(m.round() as usize) } else { None }
    })
}

/// τ-Annealing-Schwelle fuer den SELF-PLAY-Zugwahl-Pfad via
/// `MOSAIC_TAU_ARGMAX_FROM_MOVE` (`evaluations/PREREG_search_path_remeasurements.md`,
/// Messung 3 -- "fruehe Zuege τ=1 (Sampling, Bestandsverhalten), ab einem
/// Schwellen-Zug argmax"). `0`/nicht gesetzt/nicht parsbar = `None` = AUS
/// (Bestandsverhalten: die GANZE Partie wird weiterhin proportional zur
/// Besuchsverteilung gesampelt, siehe `self_play::net_drafting_policy`).
/// Einmalig gelesen (OnceLock, #30-Muster). N>=1: ab dem N-ten Halbzug EINER
/// Partie (1-basiert, beide Spieler zusammen gezaehlt -- siehe
/// `self_play::play_net_self_play_game`s `move_number`-Zaehler) wird statt
/// gesampelt der argmax der bestehenden Besuchsverteilung gespielt
/// (Gleichstand: deterministisch der erste Eintrag, siehe
/// `self_play::argmax_index`). Vorab-Festlegung im PREREG: Schwelle 30 (grob
/// Runde 1+, siehe `evaluations/actions_per_round.md`: ~11 Zuege/Runde/
/// Spieler). Wirkt NUR im Self-Play-Pfad (`self_play::net_drafting_policy`,
/// einziger produktiver Aufrufer ist `run_net_self_play`/
/// `play_net_self_play_game`) -- der Arena-/GUI-Pfad
/// (`net_search_state_json`/`net_search_with_tree` in `lib.rs`) ruft weder
/// diese Funktion noch `net_drafting_policy` auf und bleibt unveraendert.
pub(crate) fn tau_argmax_from_move() -> Option<usize> {
    static CELL: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let n = read_f64_env("MOSAIC_TAU_ARGMAX_FROM_MOVE", 0.0);
        if n >= 1.0 { Some(n.round() as usize) } else { None }
    })
}

/// Gueltigkeitspruefung von `MOSAIC_ACTION_TEMP` -- `None` = ungueltig.
/// Eigene reine Funktion, damit die Pruefung isoliert testbar bleibt: der
/// Getter darunter cached prozessweit (OnceLock), zwei Werte im selben
/// Testprozess sind ueber ihn nicht pruefbar (gleiches Muster wie
/// `self_play::sanitize_deviate_prob`).
pub(crate) fn sanitize_action_temp(raw: f64) -> Option<u8> {
    if raw == 0.0 {
        Some(0)
    } else if raw == 1.0 {
        Some(1)
    } else if raw == 2.0 {
        Some(2)
    } else {
        None
    }
}

/// Aktionsabhaengige Temperatur der Self-Play-Zugwahl im NETZ-Pfad via
/// `MOSAIC_ACTION_TEMP` (`evaluations/PREREG_v25_window.md` par.14, Arme S2
/// und S5). `0`/nicht gesetzt/nicht parsbar = `false` = AUS
/// (Bestandsverhalten: `self_play::net_drafting_policy` sampelt weiter
/// proportional zu den ROHEN Besuchszahlen, also fest τ = 1). `1` = AN: die
/// Gewichte der Zugwahl werden zu `visits^(1/T(n))`, mit der Staffel aus
/// `self_play::action_temp_for` (`n` = Zahl der legalen Aktionen) -- genau
/// die Formel, die der HEURISTIK-Pfad seit dem Port von `self_play.py:172`
/// faehrt. Einmalig gelesen (OnceLock, #30-Muster), einmalige Warnung bei
/// ungueltigem Wert (`sanitize_action_temp` oben).
///
/// MODUS statt Skalierungsfaktor: `1` = die Staffel des Heuristik-Pfads
/// (`self_play::action_temp_for`), `2` = die glatte Form von 0,2 bis 0,8 ueber
/// die Aktionszahl (`self_play::action_temp_smooth`, par.14d, Nutzer-Vorgabe
/// 2026-09-07). Beide sind VORREGISTRIERTE Regime; ein freier Faktor waere
/// dagegen ein nicht vorregistrierter Freiheitsgrad, und gemessen werden soll
/// die Form selbst, nicht ihre Skalierung. `0` bleibt AUS und bitidentisch.
///
/// Wirkt NUR im Self-Play-Pfad (`self_play::net_drafting_policy`) und dort
/// NUR im Sampling-Zweig: `deterministic` und der τ-Zweig
/// (`tau_argmax_from_move`) spielen argmax und bleiben unberuehrt -- eine
/// streng monotone Transformation aendert keinen argmax. Der Arena-/GUI-Pfad
/// ruft `net_drafting_policy` gar nicht auf (siehe `tau_argmax_from_move`).
pub(crate) fn action_temp_mode() -> u8 {
    static CELL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = read_f64_env("MOSAIC_ACTION_TEMP", 0.0);
        sanitize_action_temp(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_ACTION_TEMP={raw} ist weder 0 (aus), 1 (Staffel) noch 2 (glatt) -- bleibt AUS."
            );
            0
        })
    })
}

/// Schaltet die Suche komplett auf Gumbel-AlphaZero um (Wurzel: Gumbel-Top-m
/// + Sequential Halving statt Dirichlet-Noise + PUCT; Tiefe≥1: neue
/// deterministische Auswahlregel statt `best_puct`; Policy-Ziel: completed-Q-
/// Softmax statt Besuchsanteil). Standardmaessig AUS, bis Phase 3 (Arena-
/// Validierung ohne Neu-Training) ein Ergebnis liefert -- gleiches Muster
/// wie `ACTIVE_LEAF`/`MIRROR_OTHER_VAL`.
pub const USE_GUMBEL_SEARCH: bool = true;

/// Schaltet die dynamic_sims-Entkopplung im Gumbel-Netzpfad frei (externer
/// Befund, 2026-07-20, siehe `net_effective_sims`). Standardmäßig AN
/// (Nutzer-Entscheidung, 2026-07-21) -- Arena-Ablation davor (n=100, Netz
/// fest auf 330 Sims vs. Heuristik unverändert bei 150) ergab 20:80 (20%),
/// innerhalb des Rauschbands der 22-26%-Bestmarke, kein klarer Effekt in
/// diesem einzelnen Test, aber auch keine Verschlechterung -- die
/// theoretische Begründung (Gumbel-Wurzelbreite ist fix, dynamic_sims'
/// Kopplung an die Aktionszahl hat dort keine Grundlage mehr) bleibt
/// unabhängig vom uneindeutigen Arena-Ergebnis gültig.
/// **WICHTIG für alle Aufrufstellen mit `base_sims`** (Server-Mensch-vs-KI,
/// `self_play.py --mode network`, Arena-Konstanten): `dynamic_sims` skalierte
/// einen Wert wie 150 bisher automatisch auf ~185-499 hoch (siehe
/// `evaluations/actions_per_round.md`) -- mit dieser Umstellung ist der
/// übergebene Wert jetzt die TATSÄCHLICHE Sims-Zahl, keine Basis mehr.
/// Bestehende `base_sims`-Werte ggf. entsprechend nach oben anpassen, um
/// dieselbe effektive Suchtiefe zu behalten (z.B. `arena.py`s bisheriges
/// `NET_SIMS=150` ⇒ vergleichbar wäre eher ~300-330 flach).
pub const DECOUPLE_NET_SIMS_FROM_ACTIONS: bool = true;

/// Sims-Skalierung für NETZGEFÜHRTE Suche (Gumbel oder PUCT-Legacy) --
/// externer Befund (2026-07-20): `mcts::dynamic_sims`s Kopplung an die
/// Aktionszahl war für die alte PUCT-Zwangs-Expansion begründet (mehr
/// Kandidaten -> mehr Sims nötig, sonst Breitensuche ohne Differenzierung).
/// Mit Gumbel-Top-m + Sequential Halving ist die Wurzelbreite FIX
/// (`GUMBEL_TOP_M`) -- 195 legale Aktionen kosten nicht mehr Suchaufwand
/// als 44, dieselben Sims werden unabhängig von der Aktionszahl sinnvoll
/// auf `GUMBEL_TOP_M` Kandidaten verteilt. Die Kopplung ist im Gumbel-Pfad
/// daher THEORETISCH eine Fehlallokation (Zusatzbudget an breiten Wurzeln,
/// wo es am wenigsten bringt; Einsparung an engen Stellungen, wo es am
/// meisten hilft) -- EMPIRISCH aber noch nicht bestätigt (siehe
/// `DECOUPLE_NET_SIMS_FROM_ACTIONS`-Kommentar), daher Toggle statt Standard.
/// Bei `USE_GUMBEL_SEARCH=true UND DECOUPLE_NET_SIMS_FROM_ACTIONS=true`:
/// `base_sims` unverändert zurückgeben. Sonst (inkl. PUCT-Legacy-Pfad, wo
/// `dynamic_sims` weiterhin seine ursprüngliche Begründung hat): normales
/// `dynamic_sims`-Verhalten. Betrifft NUR netzgeführte Suche -- die
/// Heuristik-MCTS (`mcts.rs`) behält `dynamic_sims` an ihren eigenen
/// Aufrufstellen unverändert (braucht die Skalierung weiterhin, da sie
/// klassisches PUCT+Widening ohne Gumbel nutzt).
pub fn net_effective_sims(base_sims: u32, num_actions: usize) -> u32 {
    if USE_GUMBEL_SEARCH && DECOUPLE_NET_SIMS_FROM_ACTIONS {
        base_sims
    } else {
        crate::mcts::dynamic_sims(base_sims, num_actions)
    }
}

/// Gumbel(0,1)-Ziehung: `-ln(-ln(U))`, `U ~ Uniform(0,1)` (offenes Intervall,
/// `U=0` waere `ln(0)=-inf`).
pub(crate) fn sample_gumbel<R: Rng + ?Sized>(rng: &mut R) -> f64 {
    let u: f64 = rng.random_range(f64::MIN_POSITIVE..1.0);
    -(-u.ln()).ln()
}

/// `σ(q) = (c_visit + max_N) · c_scale · q` -- siehe Modul-Kommentar.
pub(crate) fn gumbel_sigma(q: f64, max_n: u32) -> f64 {
    (GUMBEL_C_VISIT + max_n as f64) * gumbel_c_scale() * q
}

/// Eigener Netz-/DFS-Blattwert von `nid`, aus der Sicht des an DIESEM Knoten
/// ziehenden Spielers (`state.current_player`) -- NICHT `nodes[nid].value`
/// (das akkumuliert aus der Sicht des Spielers, der in `nid` HINEIN gezogen
/// ist, i.d.R. der GEGNER von `state.current_player`). Für `v_mix` brauchen
/// wir explizit die Perspektive des Spielers, dessen Kinder gerade bewertet
/// werden -- exakt dieselbe Perspektive, in der `nodes[cid].value/visits`
/// für Kinder von `nid` bereits akkumuliert (deren `player_who_acted` ist
/// der Zieher AN `nid`, siehe `make_node`-Aufruf beim Expandieren).
pub(super) fn node_own_value(nodes: &[Node], nid: usize) -> f64 {
    nodes[nid].leaf_value[nodes[nid].state.current_player]
}

/// `v_mix` (§4 des Plans) -- PRIOR-gewichtet über besuchte Kinder von `nid`
/// (NICHT visit-gewichtet, ein leicht zu verwechselnder Punkt):
/// `v_mix = (v(nid) + N_total · Σ_besucht[π(a)·Q(a)] / Σ_besucht[π(a)]) / (1 + N_total)`.
/// Fällt bei `N_total=0` (noch kein Kind besucht) exakt auf `v(nid)` zurück.
pub(super) fn v_mix(nodes: &[Node], nid: usize) -> f64 {
    let v_node = node_own_value(nodes, nid);
    let n_total: f64 = nodes[nid].children.iter().map(|&c| nodes[c].visits as f64).sum();
    if n_total <= 0.0 {
        return v_node;
    }
    let mut prior_sum = 0.0f64;
    let mut weighted_q_sum = 0.0f64;
    for &c in &nodes[nid].children {
        if nodes[c].visits == 0 {
            continue;
        }
        let p = (nodes[c].prior as f64).max(1e-9);
        let q = nodes[c].value / nodes[c].visits as f64;
        prior_sum += p;
        weighted_q_sum += p * q;
    }
    if prior_sum <= 0.0 {
        return v_node;
    }
    (v_node + n_total * (weighted_q_sum / prior_sum)) / (1.0 + n_total)
}

/// `(Prior, completed Q)` je Kandidat von `nid`, Reihenfolge: erst
/// `children` (besucht → eigenes Q), dann `untried` (unbesucht → `v_mix`,
/// derselbe Wert für alle unbesuchten Kandidaten desselben Knotens).
pub(super) fn completed_q_per_candidate(nodes: &[Node], nid: usize) -> Vec<(f64, f64)> {
    let vmix = v_mix(nodes, nid);
    let mut out: Vec<(f64, f64)> =
        Vec::with_capacity(nodes[nid].children.len() + nodes[nid].untried.len());
    for &c in &nodes[nid].children {
        let prior = nodes[c].prior as f64;
        let q = if nodes[c].visits > 0 { nodes[c].value / nodes[c].visits as f64 } else { vmix };
        out.push((prior, q));
    }
    for (_, prior) in &nodes[nid].untried {
        out.push((*prior as f64, vmix));
    }
    out
}

// ── PREREG_implicit_minimax_backup.md par.1: Implicit-Minimax-Backups
// (Baier/Winands) -- additiver Backup-/Selektionspfad, siehe `Node::im_value`-
// Doku fuer die Perspektiv-Konvention.

/// Reine Mischformel `Q = (1-alpha)*Q_MC + alpha*v_IM` (PREREG par.1). Kein
/// Env-/Node-Zugriff -- direkt testbar, gleiches Trennungsmuster wie
/// `calibrate_win_prob_with`. Early-Out bei `alpha==0.0` (Default): gibt
/// `q_mc` UNVERAENDERT zurueck, byte-identisches Bestandsverhalten (keine
/// Rundungsdifferenz durch die Mischrechnung selbst).
pub(crate) fn mix_q_with_implicit_minimax(q_mc: f64, v_im: f64, alpha: f64) -> f64 {
    if alpha == 0.0 {
        return q_mc;
    }
    (1.0 - alpha) * q_mc + alpha * v_im
}

/// Backup-Kern (PREREG par.1): aktualisiert `nodes[nid].im_value` per
/// Minimax ueber die BESUCHTEN Kinder von `nid`, aus der Sicht des an `nid`
/// ziehenden Spielers (`nodes[nid].state.current_player`). Kinder von `nid`
/// teilen sich per Konstruktion GENAU diese Perspektive als ihr eigenes
/// `player_who_acted` (derselbe Grund, aus dem `completed_q_per_candidate`s
/// Kinder-Q-Werte ohne Vorzeichenwechsel vergleichbar sind) -- deshalb reicht
/// ein direkter Index `im_value[mover]` je Kind, KEINE Negation wie bei
/// alternierendem Negamax. Minimax = der Zieher waehlt das fuer sich selbst
/// beste besuchte Kind; DESSEN VOLLER `im_value`-Vektor (beide Spieler) wird
/// uebernommen -- nicht nur die eigene Komponente, denn die Wahl legt fest,
/// welcher Zweig ueberhaupt weitergespielt wird, und damit AUCH den Wert des
/// Gegners. Ohne besuchte Kinder (frischer Blattknoten): unveraendert, bleibt
/// der bei der Knotenerzeugung gesetzte `leaf_value`-Wert stehen ("Blatt/
/// Neuexpansion: v_IM = Netz-Value des Knotens", PREREG par.1). Reine
/// Arithmetik, kein Netz-/RNG-Zugriff -- wird daher IMMER mitgefuehrt,
/// unabhaengig vom `MOSAIC_IMPLICIT_MINIMAX_A`-Knopf (siehe `backprop_path`).
pub(super) fn update_im_value_backup(nodes: &mut [Node], nid: usize) {
    // Klasse W (par.3b): am Zufallsknoten waehlt niemand -- dort ist der
    // implizite Wert der besuchsgewichtete Mittelwert der Ausgaenge
    // (Erwartungswert), nicht das Maximum.
    let stack_weights =
        if is_stack_chance_kind(&nodes[nid].dice) { Some(stack_chance_child_weights(nodes, nid)) } else { None };
    if nodes[nid].dice == DiceNodeKind::Chance || stack_weights.is_some() {
        let (mut sum, mut n) = ([0.0f64; 2], 0.0f64);
        for (k, &c) in nodes[nid].children.iter().enumerate() {
            // K6: am Stapel-Zufallsknoten gewichtet die Wahrscheinlichkeit des
            // Ausgangs (nur besuchte), am Wuerfel die Besuchszahl (Bestand).
            let w = match &stack_weights {
                Some(ws) if nodes[c].visits > 0 => ws[k],
                Some(_) => 0.0,
                None => nodes[c].visits as f64,
            };
            if w > 0.0 {
                sum[0] += w * nodes[c].im_value[0];
                sum[1] += w * nodes[c].im_value[1];
                n += w;
            }
        }
        if n > 0.0 {
            nodes[nid].im_value = [sum[0] / n, sum[1] / n];
        }
        return;
    }
    let mover = nodes[nid].state.current_player;
    let mut best: Option<[f64; 2]> = None;
    let mut best_score = f64::NEG_INFINITY;
    for &c in &nodes[nid].children {
        if nodes[c].visits == 0 {
            continue;
        }
        let score = nodes[c].im_value[mover];
        if score > best_score {
            best_score = score;
            best = Some(nodes[c].im_value);
        }
    }
    if let Some(v) = best {
        nodes[nid].im_value = v;
    }
}

/// Gemeinsamer Backprop-Kern der drei (vormals duplizierten) Backprop-
/// Stellen in `build_gumbel_tree_inner` (`descend_and_backprop` + beide
/// `visit_candidate!`-Zweige): aktualisiert `visits`/`value` (Bestands-
/// verhalten, UNVERAENDERT -- byte-identische Rechenreihenfolge wie vorher)
/// UND -- additiv, PREREG_implicit_minimax_backup.md par.1 -- `im_value`
/// entlang desselben Pfads von `leaf_nid` bis zur Wurzel. `update_im_value_
/// backup` laeuft fuer JEDEN Knoten NACH dessen `visits`/`value`-Update, aber
/// noch INNERHALB derselben Schleifeniteration -- alle Geschwister-Kinder
/// weiter unten im Baum haben ihren `im_value` zu diesem Zeitpunkt bereits
/// aus fruaheren Besuchen (oder eben JETZT, auf demselben Pfad) korrekt
/// gesetzt.
pub(super) fn backprop_path(nodes: &mut [Node], leaf_nid: usize) {
    let value = nodes[leaf_nid].leaf_value;
    // Zweiter Akkumulator (Stichentscheid Modus 2), gleiche Perspektive wie
    // `value`. `own_leaf_value == leaf_value`, also `own_value_sum == value`.
    let own = nodes[leaf_nid].own_leaf_value;
    // Zweiter Wurzelwert: P(Sieg) des Blatts, gleiche Perspektive wie `value`.
    let win_p = nodes[leaf_nid].win_p_leaf;
    // Form-Feld (par.5d): Margin-Momente des Blatts, `None` = kein Beitrag.
    let margin = nodes[leaf_nid].margin_leaf;
    let mut cur = Some(leaf_nid);
    while let Some(i) = cur {
        nodes[i].visits += 1;
        nodes[i].value += value[nodes[i].player_who_acted];
        nodes[i].own_value_sum += own[nodes[i].player_who_acted];
        nodes[i].win_p_sum += win_p[nodes[i].player_who_acted];
        add_margin_contribution(&mut nodes[i], margin);
        update_im_value_backup(nodes, i);
        // K6: Wert des Stapel-Zufallsknotens = Summe p*Q ueber die besuchten
        // Ausgaenge (normiert), nicht der Besuchsmittelwert. Ohne Feld nie
        // betreten (es gibt dann keinen solchen Knoten).
        if is_stack_chance_kind(&nodes[i].dice) {
            rebalance_stack_chance_value(nodes, i);
        }
        cur = nodes[i].parent;
    }
}

/// Wie [`completed_q_per_candidate`], aber die Q-Komponente besuchter Kinder
/// wird per `alpha` mit `im_value` gemischt (`mix_q_with_implicit_minimax`,
/// PREREG par.1). NUR fuer die Tiefe-≥1-Selektion (`gumbel_select_child`) --
/// bewusst NICHT als Ersatz fuer `completed_q_per_candidate` selbst, dessen
/// bestehende Aufrufstellen (`root_completed_q_policy`/`root_completed_q_raw`
/// -- die nach aussen gegebenen Policy-Targets -- sowie die Wurzel-Tie-
/// Break-Sonden) UNVERAENDERT bleiben (minimal-invasive Designentscheidung,
/// siehe Abnahmebericht: Mischung wirkt nur auf die interne Suchselektion,
/// nie auf trainingsrelevante Ausgaben). Unbesuchte Kandidaten bekommen wie
/// bisher `v_mix` OHNE Mischung -- kein `im_value` vorhanden, da noch nicht
/// expandiert. Bei `alpha==0.0` liefert `mix_q_with_implicit_minimax` fuer
/// jedes besuchte Kind exakt `q_mc` zurueck -- Ergebnis dann zahlengleich zu
/// `completed_q_per_candidate` (siehe Paritaetstest).
pub(super) fn completed_q_per_candidate_mixed(nodes: &[Node], nid: usize, alpha: f64) -> Vec<(f64, f64)> {
    let vmix = v_mix(nodes, nid);
    let mover = nodes[nid].state.current_player;
    let mut out: Vec<(f64, f64)> =
        Vec::with_capacity(nodes[nid].children.len() + nodes[nid].untried.len());
    for &c in &nodes[nid].children {
        let prior = nodes[c].prior as f64;
        let q = if nodes[c].visits > 0 {
            let q_mc = nodes[c].value / nodes[c].visits as f64;
            mix_q_with_implicit_minimax(q_mc, nodes[c].im_value[mover], alpha)
        } else {
            vmix
        };
        out.push((prior, q));
    }
    for (_, prior) in &nodes[nid].untried {
        out.push((*prior as f64, vmix));
    }
    out
}

/// Softmax über `f64`-Scores (eigene Kopie statt `net::softmax`, das auf
/// `f32` arbeitet -- Gumbel-Score-Summen (Log-Prior + σ(Q)) profitieren von
/// der zusätzlichen Präzision).
pub(crate) fn softmax_f64(scores: &[f64]) -> Vec<f64> {
    let m = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = scores.iter().map(|&x| (x - m).exp()).collect();
    let sum: f64 = exps.iter().sum();
    if sum > 0.0 {
        exps.iter().map(|&e| e / sum).collect()
    } else {
        vec![1.0 / scores.len().max(1) as f64; scores.len()]
    }
}

/// `π'_node(a) = softmax(ln(prior(a)) + σ(completedQ(a)))` über
/// `children ∪ untried` von `nid`, gleiche Reihenfolge wie
/// `completed_q_per_candidate`. `max_N` (für σ) = größte Besuchszahl unter
/// `nid`s Kindern JETZT (wächst über die Suche).
pub(super) fn improved_policy(nodes: &[Node], nid: usize) -> Vec<f64> {
    let max_n = nodes[nid].children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
    let cq = completed_q_per_candidate(nodes, nid);
    let scores: Vec<f64> =
        cq.iter().map(|&(p, q)| p.max(1e-9).ln() + gumbel_sigma(q, max_n)).collect();
    softmax_f64(&scores)
}

/// Wie [`improved_policy`], aber ueber `completed_q_per_candidate_mixed`
/// (PREREG_implicit_minimax_backup.md par.1) statt der ungemischten
/// `completed_q_per_candidate` -- NUR fuer `gumbel_select_child` (Tiefe-≥1-
/// Selektion), siehe dortige Doku fuer die minimal-invasive Scope-
/// Entscheidung. Bei `alpha==0.0` zahlengleich zu `improved_policy` (die
/// Mischformel selbst ist dann ein Early-Out, siehe `mix_q_with_implicit_
/// minimax`).
fn improved_policy_mixed(nodes: &[Node], nid: usize, alpha: f64) -> Vec<f64> {
    let max_n = nodes[nid].children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
    let cq = completed_q_per_candidate_mixed(nodes, nid, alpha);
    let scores: Vec<f64> =
        cq.iter().map(|&(p, q)| p.max(1e-9).ln() + gumbel_sigma(q, max_n)).collect();
    softmax_f64(&scores)
}

/// PUCT: bestes Kind = argmax Q + c·P·√N_parent/(1+N_child). Priors über die
/// Kinder normalisiert (wie agents/mcts.py `_best_child`).
pub(super) fn best_puct(nodes: &[Node], nid: usize, c_puct: f64) -> usize {
    let sqrt_pv = (nodes[nid].visits.max(1) as f64).sqrt();
    let psum: f64 = nodes[nid]
        .children
        .iter()
        .map(|&c| nodes[c].prior as f64)
        .sum::<f64>()
        .max(1e-8);
    let mut best = nodes[nid].children[0];
    let mut best_score = f64::NEG_INFINITY;
    for &cid in &nodes[nid].children {
        let n = nodes[cid].visits as f64;
        let q = if n > 0.0 { nodes[cid].value / n } else { 0.0 };
        let p = nodes[cid].prior as f64 / psum;
        let score = q + c_puct * p * sqrt_pv / (1.0 + n);
        if score > best_score {
            best_score = score;
            best = cid;
        }
    }
    best
}

/// Meistbesuchtes Wurzelkind (Tiebreak: Mittelwert Q, dann Prior) – Pendant
/// zu `mcts::best_root_child`. Externer Bugfix-Hinweis (2026-07-20): ein
/// reines `max_by_key(|c| nodes[c].visits)` ist hier ein echter Bug --
/// Rusts `max_by_key`/`max_by` liefern bei Gleichstand das LETZTE Maximum,
/// Kinder werden aber in ABSTEIGENDER Prior-Reihenfolge expandiert (siehe
/// `build_net_tree`s `untried.remove(0)`), das letzte (gleichstehende) Kind
/// ist also das mit dem NIEDRIGSTEN Prior im behaltenen Set. Besuchsgleich-
/// stand ist in frühen, hochverzweigten Runden wegen der (jetzt engeren,
/// aber nicht eliminierten) Voll-Expansions-Neigung der Normalfall --
/// ohne Tiebreak würde dort systematisch der am schlechtesten bewertete
/// Kandidat gespielt.
pub(super) fn best_root_child(nodes: &[Node], children: &[usize]) -> Option<usize> {
    children.iter().copied().max_by(|&a, &b| {
        let qa = if nodes[a].visits > 0 { nodes[a].value / nodes[a].visits as f64 } else { 0.0 };
        let qb = if nodes[b].visits > 0 { nodes[b].value / nodes[b].visits as f64 } else { 0.0 };
        nodes[a]
            .visits
            .cmp(&nodes[b].visits)
            .then(qa.partial_cmp(&qb).unwrap_or(std::cmp::Ordering::Equal))
            .then(nodes[a].prior.partial_cmp(&nodes[b].prior).unwrap_or(std::cmp::Ordering::Equal))
    })
}

/// Tiefe-≥1-Auswahl über `children ∪ untried` von `nid` (Gumbel-Pendant zu
/// `best_puct`, §6 des Plans, JETZT mctx-treu ohne PUCT-geerbte Forced-
/// Expansion/Widening-Cap-Sonderbehandlung -- Paket 2 des Speed-Bündels,
/// 2026-07-22): `argmax[π'_node(a) − N(a)/(1+ΣN)]` über ALLE Kandidaten,
/// unbesuchte (untried) zählen mit `N(a)=0`, exakt wie mctx' `action_selection.py`
/// (vorher: nur über `nodes[nid].children`, WELCHE Kandidaten überhaupt als
/// Kind entstehen durften, entschied ein separater Progressive-Widening-Cap
/// -- beides jetzt entfernt, siehe `descend_and_backprop`).
///
/// Rückgabe: Index INNERHALB des Kombi-Vektors (`completed_q_per_candidate`-
/// Reihenfolge: erst `children`, dann `untried`). `< children.len()` heißt
/// bestehendes Kind (`nodes[nid].children[idx]`), sonst unbesuchter Kandidat
/// bei Offset `idx - children.len()` in `nodes[nid].untried` -- der Aufrufer
/// entscheidet anhand dieses Index, ob deszendiert oder on-demand expandiert
/// wird.
///
/// PREREG_implicit_minimax_backup.md par.1: EINZIGE Stelle, an der die
/// Implicit-Minimax-Beimischung wirkt (`MOSAIC_IMPLICIT_MINIMAX_A` ueber
/// `search_config.implicit_minimax_alpha`, PREREG_agent_encapsulation.md
/// par.4 Punkt 4, Pilot-Migration) -- bei `alpha==0.0` (Default) exakt der
/// ungemischte `improved_policy`-Aufruf von vorher, kein zusaetzlicher
/// Rechenpfad (Byte-Identitaet).
pub(super) fn gumbel_select_child(nodes: &[Node], nid: usize, search_config: &SearchConfig) -> usize {
    let alpha = search_config.implicit_minimax_alpha;
    let policy = if alpha == 0.0 {
        improved_policy(nodes, nid)
    } else {
        improved_policy_mixed(nodes, nid, alpha)
    };
    let n_children = nodes[nid].children.len();
    let sum_n: f64 = nodes[nid].children.iter().map(|&c| nodes[c].visits as f64).sum();
    let mut best = 0usize;
    let mut best_adv = f64::NEG_INFINITY;
    for (i, &p) in policy.iter().enumerate() {
        let n_a = if i < n_children { nodes[nodes[nid].children[i]].visits as f64 } else { 0.0 };
        let adv = p - n_a / (1.0 + sum_n);
        if adv > best_adv {
            best_adv = adv;
            best = i;
        }
    }
    best
}

/// Finale Wurzel-Zugwahl im Gumbel-Modus (§7 des Plans, `gumbel_scale=0` für
/// Arena/Produktion -- keine Ziehung): unter den Wurzelkindern mit
/// `N(a) == max_a N(a)` (den Sequential-Halving-Überlebenden), `argmax[
/// ln(prior(a)) + σ(completedQ(a))]`. Für besuchte Überlebende ist
/// `completedQ` immer das eigene Q (nie `v_mix`, siehe `completed_q`-
/// Kommentar), daher direkt `value/visits` statt der vollen
/// `completed_q_per_candidate`-Maschinerie.
pub(super) fn gumbel_final_root_action(nodes: &[Node]) -> Option<usize> {
    let children = &nodes[0].children;
    if children.is_empty() {
        return None;
    }
    let max_n = children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
    children
        .iter()
        .copied()
        .filter(|&c| nodes[c].visits == max_n)
        .max_by(|&a, &b| {
            let score = |cid: usize| -> f64 {
                let prior = (nodes[cid].prior as f64).max(1e-9);
                let q = if nodes[cid].visits > 0 { nodes[cid].value / nodes[cid].visits as f64 } else { 0.0 };
                prior.ln() + gumbel_sigma(q, max_n)
            };
            score(a).partial_cmp(&score(b)).unwrap_or(std::cmp::Ordering::Equal)
        })
}

/// Ein Wurzel-Kandidat in der Gumbel-Top-m-Auswahlphase (Anforderung 2b).
#[derive(Clone, Debug)]
pub struct GumbelTraceCandidate {
    pub description: String,
    pub prior: f64,
    pub ln_prior: f64,
    pub gumbel_g: f64,
    pub score: f64,
    pub selected_top_m: bool,
}

impl GumbelTraceCandidate {
    pub(super) fn to_json(&self) -> Value {
        json!({
            "description": self.description,
            "prior": self.prior,
            "ln_prior": self.ln_prior,
            "gumbel_g": self.gumbel_g,
            "score": self.score,
            "selected_top_m": self.selected_top_m,
        })
    }
}

/// Ein Kandidat innerhalb EINER Sequential-Halving-Phase (Anforderung 2c).
#[derive(Clone, Debug)]
pub struct GumbelPhaseCandidate {
    pub description: String,
    pub visits: u32,
    pub q: f64,
    pub sigma_q: f64,
    pub score: f64,
    pub eliminated: bool,
    /// PREREG_points_head_plates.md (Stufe 2): Netz-Kopf-Ausgaben AM
    /// KINDZUSTAND dieses Kandidaten (`Node::raw_value`/`points_forecast`/
    /// `opp_points_forecast`) -- der Suchlauf hat diesen Knoten an dieser
    /// Stelle bereits mindestens einmal besucht/expandiert (Sequential-
    /// Halving-Invariante: jeder `current`-Kandidat bekommt vor der Rangfolge
    /// mind. 1 Sim), reiner Lesezugriff, kein Zusatz-Netz-Aufruf. `None` nur
    /// bei wiederholt fehlgeschlagener Expansion (`apply_drafting`-Fehler,
    /// siehe `visit_candidate!`-Kommentar) oder fehlendem Kopf am Netz.
    pub raw_value: Option<f32>,
    pub points_forecast: Option<f32>,
    pub opp_points_forecast: Option<f32>,
    /// PREREG_reachability_target.md par.6 ("Ordnung gegen das Praedikat
    /// selbst"): Nachfolgezustand nach Anwenden dieses Kandidatenzugs, als
    /// Frontend-JSON (`state_to_json`, `scoring_confirmed=false` -- in der
    /// Drafting-Phase ohne Wirkung). Rein additiv: kostet nur bei
    /// `collect_trace=true` einen weiteren `state_to_json`-Aufruf je
    /// Kandidat, Self-Play/Arena rufen weiterhin immer mit `trace=None`.
    /// `None` nur bei fehlgeschlagener Expansion (siehe `raw_value`-Kommentar).
    pub successor_state_json: Option<String>,
    /// Ziehender Spieler an diesem Kindzustand (`Node::player_who_acted`) --
    /// noetig, um ein Praedikat egoseitig auf dem Nachfolgezustand
    /// auszuwerten (der Zug kann die Spielerreihenfolge wechseln).
    pub mover: Option<usize>,
}

impl GumbelPhaseCandidate {
    pub(super) fn to_json(&self) -> Value {
        json!({
            "description": self.description,
            "visits": self.visits,
            "q": self.q,
            "sigma_q": self.sigma_q,
            "score": self.score,
            "eliminated": self.eliminated,
            "raw_value": self.raw_value,
            "points_forecast": self.points_forecast,
            "opp_points_forecast": self.opp_points_forecast,
            "successor_state_json": self.successor_state_json,
            "mover": self.mover,
        })
    }
}

/// Eine Sequential-Halving-Phase (Anforderung 2c).
#[derive(Clone, Debug)]
pub struct GumbelPhase {
    pub phase: u32,
    pub sims_per_survivor: u32,
    pub candidates: Vec<GumbelPhaseCandidate>,
}

impl GumbelPhase {
    pub(super) fn to_json(&self) -> Value {
        json!({
            "phase": self.phase,
            "sims_per_survivor": self.sims_per_survivor,
            "candidates": self.candidates.iter().map(|c| c.to_json()).collect::<Vec<_>>(),
        })
    }
}

/// Ein Finalist der letzten Max-Visit-Menge (Anforderung 2d).
#[derive(Clone, Debug)]
pub struct GumbelFinalist {
    pub description: String,
    pub visits: u32,
    pub ln_prior: f64,
    pub sigma_q: f64,
    pub score: f64,
    /// PREREG_points_head_plates.md (Stufe 2): wie
    /// `GumbelPhaseCandidate::raw_value`/`points_forecast`/
    /// `opp_points_forecast`, hier für den bereits expandierten
    /// Wurzelkind-Knoten (`nodes[cid]`) dieses Finalisten -- reiner
    /// Lesezugriff, kein Zusatz-Netz-Aufruf.
    pub raw_value: Option<f32>,
    pub points_forecast: Option<f32>,
    pub opp_points_forecast: Option<f32>,
}

impl GumbelFinalist {
    pub(super) fn to_json(&self) -> Value {
        json!({
            "description": self.description,
            "visits": self.visits,
            "ln_prior": self.ln_prior,
            "sigma_q": self.sigma_q,
            "score": self.score,
            "raw_value": self.raw_value,
            "points_forecast": self.points_forecast,
            "opp_points_forecast": self.opp_points_forecast,
        })
    }
}

/// Granularer Gumbel-Such-Trace (Task #95, Anforderung 2) -- ersetzt den
/// bisherigen Platzhalter-Log-Eintrag „GUMBEL-SUCHE (kein granularer
/// Sim-Trace)" durch eine strukturierte Aufzeichnung von Top-m-Auswahl,
/// jeder Sequential-Halving-Phase und der finalen Wurzel-Zugwahl. Nur
/// befüllt, wenn `collect_trace=true` an `build_gumbel_tree`/`build_net_tree`
/// durchgereicht wird (siehe dortige Parameter) -- Self-Play/Arena rufen
/// IMMER mit `None`, byte-identisch zum Vor-Task-#95-Verhalten (Paritätstest
/// siehe Testmodul).
#[derive(Clone, Debug, Default)]
pub struct GumbelTrace {
    pub determinize_active: bool,
    pub root_value: Option<RootValueDebug>,
    pub top_m: Vec<GumbelTraceCandidate>,
    pub phases: Vec<GumbelPhase>,
    pub finalists: Vec<GumbelFinalist>,
}

impl GumbelTrace {
    pub fn to_json(&self) -> Value {
        json!({
            "determinize_active": self.determinize_active,
            "top_m_selection": self.top_m.iter().map(|c| c.to_json()).collect::<Vec<_>>(),
            "phases": self.phases.iter().map(|p| p.to_json()).collect::<Vec<_>>(),
            "final_selection": self.finalists.iter().map(|f| f.to_json()).collect::<Vec<_>>(),
        })
    }
}

/// Dispatcht die finale Wurzel-Zugwahl auf `gumbel_final_root_action`
/// (Gumbel-Modus) oder `best_root_child` (PUCT), je nach `USE_GUMBEL_SEARCH`.
/// Der Denial-Tie-Break (`apply_denial_tiebreak`) wirkt NUR im Gumbel-Zweig
/// (PREREG_denial_tiebreak.md: "Wirkt bei der finalen Wurzelzug-Wahl der
/// Netz-Suche (Gumbel-Pfad)") -- der PUCT-Legacy-Zweig bleibt unangetastet.
/// Gemeinsame Stelle für ALLE Aufrufer der finalen Zugwahl (Self-Play über
/// `net_search_drafting_action`/`net_root_child_stats_and_policy`, Arena über
/// `net_search_drafting_action[_hybrid]`, GUI/Debug über
/// `net_search_with_tree[_from_nodes]`) -- eine einzige Änderungsstelle wirkt
/// dadurch überall dort, wo die tatsächlich gespielte Aktion aus dem
/// Suchergebnis bestimmt wird, OHNE `root_q`/`root_child_q`/die aufgezeich-
/// neten Policy-Targets zu berühren (die werden weiterhin unabhängig davon in
/// `net_root_child_stats_and_policy` aus `nodes`/`forest` gebaut, siehe
/// dortige Kommentare) -- exakt dasselbe Trennungsmuster wie beim τ-
/// Annealing (Commit 4c5db0e): reine Zugwahl, kein Trainingsziel-Einfluss.
pub(super) fn select_final_root_child(nodes: &[Node]) -> Option<usize> {
    if USE_GUMBEL_SEARCH {
        gumbel_final_root_action(nodes).map(|baseline| {
            // PREREG_opponent_disruption_v2.md §5.2: reiner ZAEHLMODUS, VOR
            // dem Tie-Break und ohne Einfluss auf dessen Eingaben oder auf
            // den Rueckgabewert -- die gespielte Aktion bleibt exakt
            // `apply_denial_tiebreak(...)`.
            color_denial_probe(nodes, baseline);
            apply_denial_tiebreak(nodes, baseline)
        })
    } else {
        best_root_child(nodes, &nodes[0].children)
    }
}
