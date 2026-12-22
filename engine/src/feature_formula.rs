//! Versionierte Merkmalsformel je Netz ("Formel 2"),
//! `evaluations/PREREG_entity_net_tiling.md` par.4i-h-11 ("Bauplan Formel 2").
//!
//! Formel 1 ist der Bestand (jedes Netz ohne Kennung). Formel 2 aendert GENAU zwei
//! Eingabestellen und sonst nichts:
//!
//! * **B1** Erreichbarkeit: Flach-Abschnitt 11 (`plate_builder::achievable_column_fill`,
//!   6 Werte) und Planes-Kanal 76 (`completability::cell_is_completable`) rechnen mit
//!   `color_supply::still_reachable_colors(state, state.current_player)` statt
//!   `color_supply::remaining_colors(state)`. Beide Zaehlungen lesen nur oeffentliche
//!   Felder (`provocation.rs`), die Formel zieht also keine verdeckte Information ein.
//! * **B2** Sichtwert P.14 (`tiled_max_row`, 2 Werte): ausserhalb von `Phase::Tiling`
//!   als -1 (Vektorwert 0), weil die Sperre dort der Wert der VORRUNDE ist.
//!
//! # Kennung IM MODELL
//!
//! `ModelProto.metadata_props`, Muster `input_rescale.rs`:
//!
//! | Schluessel | Wert | Bedeutung |
//! |---|---|---|
//! | `mosaic.feature_formula` | fehlt | Formel 1 (jedes Bestandsnetz) |
//! | `mosaic.feature_formula` | `2` | Formel 2 |
//! | `mosaic.feature_formula` | alles andere, oder doppelt | Ladefehler |
//!
//! Auch `1` ist ein Ladefehler: Formel 1 wird nie geschrieben, ein ausdruecklicher
//! Eintrag waere ein zweiter Weg zum selben Bestand.

use tract_onnx::prelude::Framework;

/// Schluessel in `ModelProto.metadata_props`.
pub const FEATURE_FORMULA_META_KEY: &str = "mosaic.feature_formula";
/// Wert fuer Formel 2.
pub const FEATURE_FORMULA_V2_VALUE: &str = "2";

/// Merkmalsformel eines Netzes bzw. eines Aufrufs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FeatureFormula {
    /// Bestand.
    #[default]
    V1,
    /// B1 plus B2 (siehe Moduldoku).
    V2,
}

impl FeatureFormula {
    pub fn is_v2(self) -> bool {
        self == FeatureFormula::V2
    }

    /// Kurzname fuer Logs.
    pub fn as_str(self) -> &'static str {
        match self {
            FeatureFormula::V1 => "1",
            FeatureFormula::V2 => FEATURE_FORMULA_V2_VALUE,
        }
    }

    /// Aus der Zahl des pyo3-Arguments (`formula=1|2`); alles andere ist ein Fehler.
    pub fn from_number(n: i64) -> Result<FeatureFormula, String> {
        match n {
            1 => Ok(FeatureFormula::V1),
            2 => Ok(FeatureFormula::V2),
            other => Err(format!("feature formula {other} unbekannt (erlaubt: 1 oder 2)")),
        }
    }
}

/// Formel aus (Schluessel, Wert)-Paaren der Metadaten. Fehlender Schluessel heisst
/// Formel 1; unbekannter Wert oder doppelter Schluessel ist ein Fehler.
pub fn formula_from_metadata<'a, I>(props: I) -> Result<FeatureFormula, String>
where
    I: IntoIterator<Item = (&'a str, &'a str)>,
{
    let mut found: Option<FeatureFormula> = None;
    for (key, value) in props {
        if key != FEATURE_FORMULA_META_KEY {
            continue;
        }
        if found.is_some() {
            return Err(format!("Metadaten-Schluessel {FEATURE_FORMULA_META_KEY:?} doppelt"));
        }
        found = Some(match value {
            FEATURE_FORMULA_V2_VALUE => FeatureFormula::V2,
            other => {
                return Err(format!(
                    "Metadaten {FEATURE_FORMULA_META_KEY:?} = {other:?} unbekannt (erwartet \
                     {FEATURE_FORMULA_V2_VALUE:?} oder kein Eintrag); Engine zu alt fuer dieses Netz?"
                ))
            }
        });
    }
    Ok(found.unwrap_or_default())
}

/// Formel aus einem bereits gelesenen ONNX-Protobuf.
pub fn formula_from_proto(proto: &tract_onnx::pb::ModelProto) -> Result<FeatureFormula, String> {
    formula_from_metadata(proto.metadata_props.iter().map(|p| (p.key.as_str(), p.value.as_str())))
}

/// Formel der ONNX-Datei unter `path` (liest nur den Protobuf, baut keinen Plan).
pub fn read_onnx_feature_formula(path: &str) -> Result<FeatureFormula, String> {
    let proto = tract_onnx::onnx()
        .proto_model_for_path(path)
        .map_err(|e| format!("{path}: ONNX-Protobuf nicht lesbar: {e}"))?;
    formula_from_proto(&proto).map_err(|e| format!("{path}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_parsing() {
        assert_eq!(formula_from_metadata(std::iter::empty::<(&str, &str)>()), Ok(FeatureFormula::V1));
        assert_eq!(formula_from_metadata([("producer", "x")]), Ok(FeatureFormula::V1));
        assert_eq!(formula_from_metadata([(FEATURE_FORMULA_META_KEY, "2")]), Ok(FeatureFormula::V2));
        // Laut statt still: unbekannter Wert, auch "1", Leerzeichen, doppelt.
        for bad in ["1", "3", "v2", " 2", "2 ", ""] {
            assert!(formula_from_metadata([(FEATURE_FORMULA_META_KEY, bad)]).is_err(), "Wert {bad:?}");
        }
        assert!(formula_from_metadata([(FEATURE_FORMULA_META_KEY, "2"), (FEATURE_FORMULA_META_KEY, "2")]).is_err());
        assert_eq!(FeatureFormula::default(), FeatureFormula::V1);
    }

    #[test]
    fn number_parsing() {
        assert_eq!(FeatureFormula::from_number(1), Ok(FeatureFormula::V1));
        assert_eq!(FeatureFormula::from_number(2), Ok(FeatureFormula::V2));
        for bad in [0i64, 3, -1] {
            assert!(FeatureFormula::from_number(bad).is_err(), "Wert {bad}");
        }
    }

    /// Bestandsnetz-Fixture ohne Kennung: der Lader liefert Formel 1.
    #[test]
    fn fixture_onnx_without_marker_is_formula_1() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("net_k7_nomoon.onnx");
        let f = read_onnx_feature_formula(p.to_str().expect("Pfad")).expect("Fixture lesbar");
        assert_eq!(f, FeatureFormula::V1);
    }

    /// Das geladene Netz haelt die gelesene Formel (hier: Fixture ohne Kennung -> Formel 1).
    #[test]
    fn loaded_net_carries_the_formula() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("net_k7_nomoon.onnx");
        let net = crate::net::Net::load_auto(p.to_str().expect("Pfad")).expect("Fixture ladbar");
        assert_eq!(net.feature_formula(), FeatureFormula::V1);
    }

    // == Formel 2 gegen Formel 1 und JSON- gegen Direktpfad ====================

    use crate::features::{
        features_for_layout_formula, solver_free_width_of, state_to_features, state_to_features_2d_direct_with_formula,
        state_to_features_direct_no_solver_with_formula, state_to_features_direct_with_formula,
        state_to_features_no_solver_with_formula, state_to_features_with_formula, state_to_planes_direct_with_formula,
        INPUT_SIZE, NUM_PLANES_CHANNELS, NUM_PLANES_VALUES, REACHABILITY_CHANNEL, SOLVER_INPUT_INDICES,
    };
    use crate::game::{drafting_actions, Game, TilingMove};
    use crate::net::InputLayout;
    use crate::serialize::{json_to_state, state_to_json};
    use crate::state::{setup_new_game, GameState, Phase};
    use crate::tiling_solver::TilingStep;
    use rand::rngs::StdRng;
    use rand::seq::IndexedRandom;
    use rand::SeedableRng;

    /// Abschnitt 11 (6 Werte) endet bei der Breite VOR dem Plattentyp-Anbau
    /// (`features.rs` `LEN_BEFORE_PLATE_TYPE_SIGHT` = 714); der Test unten belegt
    /// die Stelle am Wert, nicht an der Konstante.
    const B1_FLAT_START: usize = 708;
    /// Abschnitt 16 beginnt bei 755; P.14 sind dessen Indizes 36 und 37
    /// (`push_sight_values`-Tabelle). Auch das wird unten am Wert belegt.
    const B2_FLAT_START: usize = 755 + 36;

    /// Ganze Zufallspartie ueber alle Runden (Muster `chip_memory.rs`): Drafting
    /// zufaellig, Tiling ueber den Heuristik-Loeser. Sammelt jeden Zustand.
    fn random_full_game_states(seed: u64) -> Vec<GameState> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game { state: setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        let mut out = vec![game.state.clone()];
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        out.push(game.state.clone());
        for _ in 0..4000 {
            match game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&game.state);
                    let Some(a) = actions.choose(&mut rng).cloned() else { break };
                    game.apply_drafting(&a).expect("Aktion aus drafting_actions");
                }
                Phase::Tiling => {
                    let pi = game.state.current_player;
                    match crate::self_play::resolve_tiling_step(&game.state, pi, None) {
                        TilingStep::Place(ta) => {
                            game.apply_single_tiling(pi, &ta).expect("Loeser-Zug");
                        }
                        TilingStep::Chips { row, chips } => {
                            crate::round_end::apply_bonus_chips_with(&mut game.state.players[pi], row, &chips);
                        }
                        TilingStep::End => {
                            game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).expect("EndTiling");
                        }
                    }
                }
                _ => break,
            }
            out.push(game.state.clone());
        }
        out
    }

    fn all_states() -> Vec<GameState> {
        (0..14u64).flat_map(|seed| random_full_game_states(20261219 + seed)).collect()
    }

    /// Planes-Weg des pyo3-Exports `state_planes_from_json`.
    fn planes_via_json(json: &serde_json::Value, formula: FeatureFormula) -> Vec<f32> {
        let mut rng = StdRng::seed_from_u64(0);
        let state = json_to_state(json, &mut rng).expect("json_to_state");
        state_to_planes_direct_with_formula(&state, formula)
    }

    fn diff_indices(a: &[f32], b: &[f32]) -> Vec<usize> {
        assert_eq!(a.len(), b.len());
        (0..a.len()).filter(|&i| a[i].to_bits() != b[i].to_bits()).collect()
    }

    /// Stellen der Abweichung im Flachteil der Basis (888er, mit Loeser-Werten).
    fn expected_flat_diff_set(solver_free: bool) -> Vec<usize> {
        let base: Vec<usize> = (B1_FLAT_START..B1_FLAT_START + 6).chain([B2_FLAT_START, B2_FLAT_START + 1]).collect();
        if !solver_free {
            return base;
        }
        // Loeser-freier Vektor: die Stellen aus `SOLVER_INPUT_INDICES` fehlen, alles dahinter rueckt vor.
        base.into_iter()
            .map(|i| {
                assert!(!SOLVER_INPUT_INDICES.contains(&i), "Stelle {i} ist ein Loeser-Wert");
                i - SOLVER_INPUT_INDICES.iter().filter(|&&r| r < i).count()
            })
            .collect()
    }

    /// Formel 1 ist der Bestand: die `_with_formula`-Varianten mit `V1` sind Bit fuer
    /// Bit die alten Funktionen, auf JEDEM Zustand ganzer Partien.
    #[test]
    fn formula_1_is_bit_identical_to_the_legacy_functions() {
        let mut n = 0usize;
        for (i, s) in all_states().iter().enumerate() {
            let j = state_to_json(s, true);
            assert_eq!(
                state_to_features_direct_no_solver_with_formula(s, FeatureFormula::V1),
                crate::features::state_to_features_direct_no_solver(s),
                "Zustand {i}"
            );
            assert_eq!(
                state_to_planes_direct_with_formula(s, FeatureFormula::V1),
                crate::features::state_to_planes_direct(s),
                "Zustand {i}"
            );
            assert_eq!(
                state_to_features_no_solver_with_formula(&j, FeatureFormula::V1),
                crate::features::state_to_features_no_solver(&j),
                "Zustand {i}"
            );
            if i % 9 == 0 {
                assert_eq!(
                    state_to_features_direct_with_formula(s, FeatureFormula::V1),
                    crate::features::state_to_features_direct(s),
                    "Zustand {i}"
                );
                assert_eq!(
                    state_to_features_with_formula(&j, FeatureFormula::V1),
                    state_to_features(&j),
                    "Zustand {i}"
                );
            }
            n += 1;
        }
        assert!(n > 1000, "zu wenige Zustaende: {n}");
    }

    /// Formel 2: JSON-Pfad gleich Direktpfad, Wert fuer Wert, flach (mit und ohne
    /// Loeser-Werte) und Planes, ueber alle Phasen und Runden. Dazu die Zaehlung,
    /// dass die Partien Tiling und mehrere Runden wirklich erreichen.
    #[test]
    fn formula_2_json_path_equals_direct_path() {
        let mut n = 0usize;
        let mut n_full = 0usize;
        let mut per_phase = [0usize; 6];
        let mut per_round = [0usize; 7];
        for (i, s) in all_states().iter().enumerate() {
            let j = state_to_json(s, true);
            let ctx = format!("Zustand {i} (Runde {}, Phase {})", s.round_number, s.phase.as_str());
            let direct = state_to_features_direct_no_solver_with_formula(s, FeatureFormula::V2);
            let via = state_to_features_no_solver_with_formula(&j, FeatureFormula::V2);
            assert_eq!(diff_indices(&direct, &via), Vec::<usize>::new(), "{ctx}: flach ohne Loeser");
            let pd = state_to_planes_direct_with_formula(s, FeatureFormula::V2);
            let pj = planes_via_json(&j, FeatureFormula::V2);
            assert_eq!(diff_indices(&pd, &pj), Vec::<usize>::new(), "{ctx}: Planes");
            if i % 9 == 0 {
                let direct = state_to_features_direct_with_formula(s, FeatureFormula::V2);
                let via = state_to_features_with_formula(&j, FeatureFormula::V2);
                assert_eq!(diff_indices(&direct, &via), Vec::<usize>::new(), "{ctx}: flach mit Loeser");
                n_full += 1;
            }
            per_phase[["start_placement", "drafting", "tiling", "scoring", "end", "final"]
                .iter()
                .position(|p| *p == s.phase.as_str())
                .unwrap_or(0)] += 1;
            per_round[(s.round_number as usize).min(6)] += 1;
            n += 1;
        }
        eprintln!("Paritaet Formel 2: {n} Zustaende (davon {n_full} mit Loeser), je Phase [start,draft,tiling,scoring,end,final] {per_phase:?}, je Runde {per_round:?}");
        assert!(n > 1000, "zu wenige Zustaende: {n}");
        assert!(per_phase[2] > 100, "zu wenige Tiling-Zustaende: {per_phase:?}");
        assert!((2..=5).all(|r| per_round[r] > 50), "Runden 2-5 nicht abgedeckt: {per_round:?}");
    }

    /// Formel 2 gegen Formel 1 weicht NUR an B1/B2 ab: Flach die sechs Werte von
    /// Abschnitt 11 und die zwei P.14-Werte, Planes nur Kanal 76. Und die Abweichung
    /// kommt wirklich vor (sonst prueft der Test nichts).
    #[test]
    fn formula_2_differs_from_formula_1_only_at_b1_and_b2() {
        let flat_set = expected_flat_diff_set(false);
        let mut b1_flat = 0usize;
        let mut b2_flat = 0usize;
        let mut b1_planes = 0usize;
        let mut either = 0usize;
        let mut n = 0usize;
        for (i, s) in all_states().iter().enumerate() {
            let ctx = format!("Zustand {i} (Runde {}, Phase {})", s.round_number, s.phase.as_str());
            // Die Stellen am Wert belegen, nicht an der Konstante.
            let v1 = state_to_features_direct_no_solver_with_formula(s, FeatureFormula::V1);
            let v2 = state_to_features_direct_no_solver_with_formula(s, FeatureFormula::V2);
            let set_free = expected_flat_diff_set(true);
            let d = diff_indices(&v1, &v2);
            assert!(d.iter().all(|x| set_free.contains(x)), "{ctx}: loeserfrei weicht an {d:?} ab, erlaubt {set_free:?}");
            let p1 = state_to_planes_direct_with_formula(s, FeatureFormula::V1);
            let p2 = state_to_planes_direct_with_formula(s, FeatureFormula::V2);
            let dp = diff_indices(&p1, &p2);
            assert!(dp.iter().all(|x| x / 36 == REACHABILITY_CHANNEL), "{ctx}: Planes weichen ausserhalb Kanal 76 ab: {dp:?}");
            b1_planes += usize::from(!dp.is_empty());
            let mut flat_diff_here = false;
            if i % 9 == 0 {
                let f1 = state_to_features_direct_with_formula(s, FeatureFormula::V1);
                let f2 = state_to_features_direct_with_formula(s, FeatureFormula::V2);
                let df = diff_indices(&f1, &f2);
                assert!(df.iter().all(|x| flat_set.contains(x)), "{ctx}: flach weicht an {df:?} ab, erlaubt {flat_set:?}");
                // Belege am Wert: Abschnitt 11 und P.14 stehen an den Stellen.
                let cur = s.current_player;
                let rem1 = crate::color_supply::remaining_colors(s);
                let rem2 = crate::color_supply::still_reachable_colors(s, cur);
                let a1 = crate::completability::achievable_column_fill(&s.players[cur], &rem1);
                let a2 = crate::completability::achievable_column_fill(&s.players[cur], &rem2);
                for c in 0..6 {
                    assert_eq!(f1[B1_FLAT_START + c], (a1[c] / 6.0) as f32, "{ctx}: B1 Formel 1 Stelle {c}");
                    assert_eq!(f2[B1_FLAT_START + c], (a2[c] / 6.0) as f32, "{ctx}: B1 Formel 2 Stelle {c}");
                }
                for (k, pi) in [cur, 1 - cur].into_iter().enumerate() {
                    let t = s.players[pi].tiled_max_row;
                    assert_eq!(f1[B2_FLAT_START + k], (t + 1) as f32 / 6.0, "{ctx}: B2 Formel 1 Spieler {k}");
                    let want2 = if s.phase == Phase::Tiling { (t + 1) as f32 / 6.0 } else { 0.0 };
                    assert_eq!(f2[B2_FLAT_START + k], want2, "{ctx}: B2 Formel 2 Spieler {k}");
                }
                b1_flat += usize::from(df.iter().any(|x| (B1_FLAT_START..B1_FLAT_START + 6).contains(x)));
                b2_flat += usize::from(df.iter().any(|x| *x >= B2_FLAT_START));
                flat_diff_here = !df.is_empty();
            }
            either += usize::from(flat_diff_here || !dp.is_empty());
            n += 1;
        }
        eprintln!("Formel 2 weicht ab: B1 flach {b1_flat}, B2 flach {b2_flat}, B1 Planes {b1_planes}, irgendwo {either} (von {n} Zustaenden, flach mit Loeser nur jeder 9.)");
        assert!(b1_flat > 0, "B1 flach weicht nie ab");
        assert!(b2_flat > 0, "B2 flach weicht nie ab");
        assert!(b1_planes > 0, "B1 Planes weicht nie ab");
    }

    /// Dieselbe Aussage durch den Dispatch des Netzes, an allen Breiten mit
    /// angehaengten Bloecken, flach und 2D, mit und ohne Loeser-Werte.
    #[test]
    fn formula_2_diff_set_holds_at_every_width() {
        let bases = [INPUT_SIZE, crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE];
        let mut widths: Vec<usize> = Vec::new();
        for b in bases {
            for extra in [0usize, 30, 2, 32, 36] {
                widths.push(b + extra);
            }
        }
        // Zwischenstufen-Breiten (1187, 1235) mit Chip-Gedaechtnis und Buchung.
        for b in [
            crate::pending_stage::PENDING_STAGE_ONLY_INPUT_SIZE,
            crate::pending_stage::PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE,
        ] {
            for extra in [0usize, 30, 2, 32] {
                widths.push(b + extra);
            }
        }
        let legacy_widths = widths.clone();
        for w in legacy_widths {
            let free = solver_free_width_of(w);
            if crate::features::solver_free_legacy_width(free).is_some() {
                widths.push(free);
            }
        }
        let states: Vec<GameState> = all_states().into_iter().step_by(23).collect();
        let mut checked = 0usize;
        let mut differing = 0usize;
        for w in widths {
            let free = crate::features::solver_free_legacy_width(w).is_some();
            let flat_set = expected_flat_diff_set(free);
            for (layout, planes_len) in [
                (InputLayout::Flat(w), 0usize),
                (InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: w }, NUM_PLANES_VALUES),
            ] {
                for (i, s) in states.iter().enumerate() {
                    let a = features_for_layout_formula(layout, s, FeatureFormula::V1);
                    let b = features_for_layout_formula(layout, s, FeatureFormula::V2);
                    assert_eq!(a.len(), b.len());
                    assert_eq!(a.len(), planes_len + w, "Breite {w}: Laenge");
                    for x in diff_indices(&a, &b) {
                        if x < planes_len {
                            assert_eq!(x / 36, REACHABILITY_CHANNEL, "Breite {w} Zustand {i}: Planes-Stelle {x}");
                        } else {
                            assert!(flat_set.contains(&(x - planes_len)), "Breite {w} Zustand {i}: Flach-Stelle {} nicht erlaubt {flat_set:?}", x - planes_len);
                        }
                    }
                    differing += usize::from(a != b);
                    checked += 1;
                }
            }
        }
        eprintln!("Breiten-Test: {checked} Puffer-Paare, davon {differing} mit Abweichung");
        assert!(differing > 0, "Formel 2 weicht an keiner Breite ab");
        // Die 2D-Hilfsfunktion und der Dispatch sind dieselbe Rechnung.
        for s in states.iter().take(10) {
            let direct = state_to_features_2d_direct_with_formula(s, FeatureFormula::V2);
            let via = features_for_layout_formula(
                InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: INPUT_SIZE },
                s,
                FeatureFormula::V2,
            );
            assert_eq!(direct, via);
        }
    }
}
