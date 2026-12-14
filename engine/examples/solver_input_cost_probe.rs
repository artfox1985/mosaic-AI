//! KOSTENMESSUNG der Loeser-Eingaben des Netz-Merkmalsvektors (S4-Eingangsvariante,
//! `PREREG_entity_net_tiling.md` par.4i-f, Inventur `docs/solver_inputs_inventory.md`).
//!
//! Frage: wie viel der Merkmalsbau-Zeit je Zustand steckt in den Loeser-Aufrufen
//! (`solve_round_final_score` fuer `estimated_score`, `project_max_tiling` fuer die
//! 90 Projektionswerte)? Gemessen wird ein Zustand zweimal hintereinander: der Bauer
//! OHNE die Werte (`state_to_features_direct_no_solver`) und der Bestandsbauer
//! (`state_to_features_direct`); die Differenz ist die Zeit der Loeser-Werte.
//!
//! Die Zustaende kommen aus Partien mit zufaelligen Drafting-Zuegen und dem exakten
//! Tiling-Loeser fuer die Tiling-Phase (wie `round_transition::resolve_to_pre_chance`);
//! jeder `stride`-te Zustand wird gemessen. Der thread-lokale Loeser-Zwischenspeicher
//! (`MOSAIC_TILING_CACHE`, Default an) ist wie im Spielpfad aktiv und bleibt ueber die
//! Partie bestehen; mit `MOSAIC_TILING_CACHE=0` laeuft die Messung ohne ihn.
//!
//! Einheit: Mikrosekunden je Merkmalsbau eines Zustands, einfaedig. Grundmenge: die
//! gemessenen Zustaende (n steht im Ergebnis, je Phase und Runde). Dies ist NICHT der
//! Anteil an der Partiezeit einer Suche: den liefert der Merkmalsbau-Anteil im
//! Self-Play-Kostenprofil (`profiling.rs`, Kategorie FeatureBuild) mal der hier
//! gemessenen Loeser-Quote.
//!
//! Aufruf (aus `engine/`): `cargo run --release --example solver_input_cost_probe --
//! --games 20 --stride 3 --seed 1 --out ../evaluations/artifacts/solver_input_cost.json`.
//! Nicht ausgefuehrt: Messlaeufe laufen exklusiv und nur auf Anweisung.

use mosaic_rust::features::{state_to_features_direct, state_to_features_direct_no_solver};
use mosaic_rust::game::{drafting_actions, Game, TilingMove};
use mosaic_rust::round_end::apply_bonus_chips_with;
use mosaic_rust::state::{setup_new_game, GameState, Phase};
use mosaic_rust::tiling_solver::{best_first_step_exact, TilingStep};
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::SeedableRng;
use std::collections::BTreeMap;
use std::time::Instant;

#[derive(Default)]
struct Acc {
    n: u64,
    free_ns: u128,
    full_ns: u128,
}

fn arg(name: &str, default: &str) -> String {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|x| x == name).and_then(|i| a.get(i + 1).cloned()).unwrap_or_else(|| default.to_string())
}

fn measure(state: &GameState, acc: &mut BTreeMap<String, Acc>) {
    let t0 = Instant::now();
    let free = state_to_features_direct_no_solver(state);
    let free_ns = t0.elapsed().as_nanos();
    let t1 = Instant::now();
    let full = state_to_features_direct(state);
    let full_ns = t1.elapsed().as_nanos();
    // Gegenprobe gegen Optimierung: beide Ergebnisse muessen benutzt werden.
    assert!(full.len() == free.len() + 92);
    for key in [
        "alle".to_string(),
        format!("phase_{}", state.phase.as_str()),
        format!("runde_{}_{}", state.round_number, state.phase.as_str()),
    ] {
        let a = acc.entry(key).or_default();
        a.n += 1;
        a.free_ns += free_ns;
        a.full_ns += full_ns;
    }
}

fn main() {
    let games: u64 = arg("--games", "10").parse().expect("--games");
    let stride: u64 = arg("--stride", "3").parse().expect("--stride");
    let seed: u64 = arg("--seed", "1").parse().expect("--seed");
    let out = arg("--out", "");
    let t_start = Instant::now();
    let mut acc: BTreeMap<String, Acc> = BTreeMap::new();
    let mut seen: u64 = 0;
    for g in 0..games {
        let mut rng = StdRng::seed_from_u64(seed.wrapping_add(g));
        let mut game = Game { state: setup_new_game(["A".into(), "B".into()], (g % 2) as usize, &mut rng) };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let mut guard = 0u32;
        loop {
            guard += 1;
            if guard > 3000 {
                break;
            }
            match game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&game.state);
                    let Some(a) = actions.choose(&mut rng).cloned() else { break };
                    if game.apply_drafting(&a).is_err() {
                        break;
                    }
                }
                Phase::Tiling => {
                    let pi = game.state.current_player;
                    match best_first_step_exact(&game.state, pi) {
                        TilingStep::Place(ta) => {
                            if game.apply_single_tiling(pi, &ta).is_err() {
                                break;
                            }
                        }
                        TilingStep::Chips { row, chips } => {
                            apply_bonus_chips_with(&mut game.state.players[pi], row, &chips);
                        }
                        TilingStep::End => {
                            if game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).is_err() {
                                break;
                            }
                        }
                    }
                }
                _ => break,
            }
            seen += 1;
            if seen % stride == 0 {
                measure(&game.state, &mut acc);
            }
        }
        eprintln!("[progress] Partie {}/{} fertig, {:.1}s, gemessene Zustaende {}", g + 1, games, t_start.elapsed().as_secs_f64(), acc.get("alle").map_or(0, |a| a.n));
    }
    let wall = t_start.elapsed().as_secs_f64();
    let mut rows = serde_json::Map::new();
    for (k, a) in &acc {
        let free_us = a.free_ns as f64 / a.n as f64 / 1000.0;
        let full_us = a.full_ns as f64 / a.n as f64 / 1000.0;
        rows.insert(
            k.clone(),
            serde_json::json!({
                "n_zustaende": a.n,
                "mittel_us_ohne_loeserwerte": free_us,
                "mittel_us_bestand": full_us,
                "loeser_anteil_am_merkmalsbau": if full_us > 0.0 { 1.0 - free_us / full_us } else { 0.0 },
            }),
        );
    }
    let result = serde_json::json!({
        "probe": "solver_input_cost_probe",
        "einheit": "Mikrosekunden je Merkmalsbau eines Zustands (einfaedig)",
        "grundmenge": "jeder stride-te Zustand von Partien mit Zufalls-Drafting und exaktem Tiling-Loeser",
        "parameter": {"games": games, "stride": stride, "seed": seed,
                      "tiling_cache": std::env::var("MOSAIC_TILING_CACHE").unwrap_or_else(|_| "(Default)".into())},
        "ergebnis": rows,
        "laufzeit": {"wanduhr_s": wall, "cpu_s": null, "threads": 1,
                     "s_je_partie": wall / games.max(1) as f64,
                     "cpu_s_hinweis": "nicht gemessen; einfaedig, Annahme cpu_s ~ wanduhr_s"},
    });
    let text = serde_json::to_string_pretty(&result).unwrap();
    println!("{text}");
    if !out.is_empty() {
        std::fs::write(&out, text).expect("--out schreiben");
    }
}
