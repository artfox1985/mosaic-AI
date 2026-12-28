# Rückbauplan der toten Zweige (Entwurf, 2026-12-20)

**Nachtrag 2026-12-28:** Die Schritte 1-12 sind umgesetzt; Ast W bleibt, bis Faktor S4 durch ist. Die im Text
genannten `README.md`, Karten (`removal_map_*`), Detailberichte und Lauflisten des Test-Reviews sind gelöscht und
liegen nur noch in der git-Historie. Der Text darunter ist der Stand vor der Umsetzung.

Folgearbeit 1 aus `README.md`: der Produktionscode der Arme, deren Tests im
Test-Review gelöscht wurden. Regel dahinter: CLAUDE.md Teil 3, "Rückbau gehört
zum Verdikt" und "Default aus heißt bitgleich". **Nichts davon ist umgesetzt.**
Das Dokument ist ein Plan, die Karten sind Agenten-Befunde (Sonnet, nur
lesend) und damit Behauptungen; die tragenden Punkte unten sind von mir
nachgeprüft und je mit Prüfstelle markiert, alles andere steht als
UNGEPRÜFT in den Karten.

Karten (je Fund `datei:zeile`, Zeilenzahlen der toten Bereiche aus
Funktionsgrenzen geschätzt, nicht gemessen):
- `removal_map_rust_net_mcts.md` (Denial, Moon-Nachsuche, Value-Shrink,
  Wertungs-/Ownership-Shaping, Asym-Vorzug, Tau-Tiebreak)
- `removal_map_rust_core.md` (column_build, provocation, scoring/shaping,
  Examples/Benches, PyO3-Reste)
- `removal_map_py_towers_probes.md` (Türme-Netz, Einmal-Sonden, Python-Reste,
  offene Entscheide)

## 1. Korrekturen am Review (nachgeprüft)

| Review-Annahme | Befund | Prüfstelle |
| --- | --- | --- |
| Tau-Tiebreak ist ein toter Arm | **Q=2 lebt**: `tau_tiebreak_q` steht in 12 von 41 Rezepten, darunter `models/entity_g3_generation.recipe.json` und g4-Rezepte (n = 12 Dateien, Grundmenge `models/*.recipe.json`). Tot sind nur der Seitenknopf `MOSAIC_TAU_TIEBREAK_SIDE` und Modus 1. | Grep, diese Sitzung |
| `test_dagger_freeze`, `test_file_row_weight` warten auf Entscheid | **Erledigt**: Commit `6b07a729` (2026-12-19) hat Code und Tests entfernt. | `git show --stat 6b07a729` |
| Einmal-Sonden haben "keinen fremden Nutzer" | Nur Python-Aufrufer sind null. `PREREG_entity_value_metric_validation.md` par.9 (Z.1351) schreibt "Werkzeuge bleiben im Baum" für K8a, K8b, K9. | Lesen, diese Sitzung |
| Türme-Arm kann weg | `PREREG_entity_shared_base_towers.md` par.13 (Nutzer 2026-12-08): "Code und Werkzeuge der Tuerme bleiben im Baum", Wiederaufnahme nur mit neuem Entscheid. | Lesen, diese Sitzung |
| Denial/Disruption kann weg | `PREREG_opponent_disruption.md` Z.141/303 und `_v2.md` Z.13/416 tragen ein ausdrückliches LOESCHVERBOT für `MOSAIC_OPPONENT_DISRUPTION` und den `.or_else`-Zweig. | Grep, diese Sitzung |

Folge: jeder Rückbau, der gegen eine "bleibt im Baum"-Zeile steht, ändert diese
Zeile in der Prereg im selben Commit und braucht den Nutzer-Entscheid vorher.

## 2. Entscheide, die vor dem jeweiligen Schritt beim Nutzer liegen

| Nr | Frage | Betrifft |
| --- | --- | --- |
| E1 | **ENTSCHIEDEN 2026-12-20 (Nutzer): aufheben und entfernen** (Preregs `PREREG_opponent_disruption.md` Z.141/303 und `_v2.md` Z.13/416 werden im Rueckbau-Commit angepasst; `opponent_demand_acute`, `floor_line_growth`, `disruption_score` bleiben fuer hv3 und die Denial-Sonde). Löschverbot aus den Disruption-Preregs aufheben (Knopf, `provocation.rs` Störungsteil, Vorzugskette)? | Schritt 6 |
| E2 | **ENTSCHIEDEN 2026-12-20 (Nutzer), zweimal: erst "hv3 bleibt" (Schritt 5), dann am selben Tag umgekehrt: "bau hv3 auch zurueck, die Schwierigkeitsstufen sind ueberholt" (`PREREG_difficulty_levels.md` UEBERHOLT 2026-12-02, `models/levels/` und `models/hv3.spec.json` existieren nicht mehr, `server.py` `DIFFICULTY_PRESETS` nennt nur Champion und Sims).** Frueherer Text: Bleibt Heuristik hv3 (`plate_builder_v3.rs`)? 0 von 152 Specs und 0 Rezepte setzen sie (Grep, diese Sitzung); sie hält `column_build::cell_value/cell_cost` und `provocation::{opponent_demand_acute, floor_line_growth, disruption_score}` am Leben. | Schritte 5 und 6 |
| E3 | **ENTSCHIEDEN 2026-12-20 (Nutzer): zurückbauen.** `PREREG_entity_shared_base_towers.md` par.13 ("Code und Werkzeuge der Tuerme bleiben im Baum", 2026-12-08) wird im Rückbau-Commit von Schritt 9 angepasst. Zehn alte `.pth` bleiben als Dateien, laden danach nicht mehr (klare Fehlermeldung). Frage war: Türme-Netz zurückbauen (par.13 aufheben)? | Schritt 9 |
| E4 | Einmal-Sonden und K8a/K8b/K9: löschen mit Git-Historie (üblich im Baum, Commits `d55382ee`, `502c7375`; ein `archive/`-Vorbild für Sonden gibt es nicht) oder an Ort und Stelle lassen? | Schritt 8 |
| E5 | **ENTSCHIEDEN 2026-12-20 (Nutzer): zurueckbauen.** Frueherer Text: `MOSAIC_PLATTENBAU` und `MOSAIC_ASYM_VORZUG` mit den Vorzugsketten: Entscheid steht laut Karte an der Vorzugskette. | Schritt 6 |
| E6 | `/api/aggression` in `server.py:1889-1945` (GUI-Regler `MOSAIC_AGGR_LAMBDA`, lebt): GUI-Teil, nur mit Entscheid. | Schritt 10 |
| E7 | `test_g3_training_knobs` (Weight-Decay, Form-Ziel: beide "kein Effekt", nur im g3-Train-Rezept), `test_tiling_module` (D3 negativ, `tiling_module.py` 592 Zeilen, fünf `entity_d3_*`-Ketten) und Ast W (`test_world_check_shadow_eval`, im g4-Plan Z.361 noch geplant). | Schritt 10 |

Ohne E1 bis E3 sind die Schritte 1 bis 5 und 7 trotzdem ausführbar.

## 3. Handgriff je Schritt (für jeden Schritt gleich)

1. **Vorher messen:** `cargo test --release --no-run` und ein Bitgleich-Beleg des
   Hauptpfads (Muster Commit `4d8aa7aa`: festes Rezept, gleiche Seeds, Record
   für Record vor und nach dem Umbau). Für Python-Teile: Cache-Key-Gleichheit
   und SHA-256 der Gewichte nach einer Epoche (CLAUDE.md "Default aus heißt
   bitgleich").
2. **Schnitt:** Code samt Knopf, Spec-Feld, PyO3-Funktion, Python-Spiegel.
3. **Nachziehen:** `engine/src/knob_registry.rs` (Eintrag auf `Tot`, Pin-Test
   `mandated_statuses_are_recorded` hält `SPALTENBAU`, `PLATTENBAU`,
   `PROVOKATION_SPALTE` als `Diagnose` fest), `tools/generate_knob_docs.py`,
   Prereg-Kopf und `tools/generate_prereg_index.py`, `docs/architecture_reference.md`
   ("Wo der Code Information ABSICHTLICH vernichtet", falls betroffen).
4. **Rückwärts-Prüfung:** Name des Arms über `evaluations/`, `docs/`, Code und
   `.claude/skills` greppen und jede Fundstelle lesen (CLAUDE.md Teil 5).
5. **Prüfen:** `cargo test --release --no-run` (examples/benches mitkompilieren),
   volle Suiten, `tools/check_conventions.py`; nach jeder Engine-Änderung
   `/mosaic-anchor-invariance`. ROT heißt Nutzer-Entscheid, nicht reparieren.
6. **Ein Commit je Schritt**, nur eigene Pfade.

Ausführung: Sonnet-Agenten bauen, ich prüfe jede tragende Zahl selbst
(Regel 0). Rust-Schritte laufen nacheinander (gleiche Dateien), Python-Schritte
können parallel zu einem Rust-Schritt laufen. Builds neben Entity-Arenen sind
erlaubt, Laufzeiten dann GEBREMST.

## 4. Schritte und Reihenfolge

Reihenfolge nach Verflechtung: erst, was ohne Kopplung geht, dann das
Gemeinsame auslagern, dann die verflochtenen Arme.

**Schritt 1: Value-Shrink und Cargo-Feature `plate_shaping`.** Compile-Zeit-
Konstante `VALUE_SHRINK_ENABLED = false` (`leaf_value.rs:205`), 3 Aufrufstellen
(`leaf_eval.rs:425`, `node.rs:762`, `root_report.rs:98`, geprüft per Grep:
Treffer in `node.rs:760` und `root_report.rs:98`). Dazu 4 Werkzeuge
`tools/paired_arena_{shrink,plate}_*` (611 Zeilen, ungeprüft). Risiko laut Karte
null. Eintrittsprobe, weil klein.

**Schritt 1: ERLEDIGT 2026-12-20** (Commit `cd096733`). Value-Shrink, Cargo-Feature `plate_shaping`, die vier `paired_arena_{shrink,plate}_*`-Werkzeuge und der dadurch durchgereichte Parameter `parent_state` (`make_node`, `make_node_at`, `node_from_net_outputs`, Tiling-Blatt-Hilfen, ca. 35 Aufrufstellen) sind entfernt. Belege: Bitgleichheit 10 Partien (g3-b18s2 gegen g3-b30s1, 100 Sims, Seed 20263101, Wheel vor/nach, Record fuer Record GLEICH, gebremst); Rust 601 gruen, 9 ignoriert; Python 733 von 734 (ein fremder roter Test). **Anker-Pruefung (massgeblich: Drift gegen `hv1_wega`):** GRUEN, 1.756 von 1.756 Schritten Feld fuer Feld gleich, einziges neues Feld `/state/tiling_done` (additiv, nicht rot), Wheel aus `cd096733` (`anchor_drift_hv1_wega_cd096733_20261220.json`, 26,0 s, 11 Threads). Schritt 1 bewegt den Anker nicht. Die Drift gegen `hv1_anchor_seg2` ist ROT (Schritt 0, `/scores[0]`), und zwar seit `1321c799` (Weg A, `PREREG_entity_net_tiling.md` par.4i-h-10; Bisect 2026-12-20: GRUEN `682bf83b`, `2c65626d`, `1e3a9030`; ROT `1321c799`, `9a35f035`; `34c70176` bis `e68e5c1b` nicht einzeln getestet). Das ist ERWARTET und registriert: dasselbe Bild steht in par.4i-h-11 (Wheel aus `34c70176`: seg2-Drift ROT, Konservierung `--venv` GRUEN, 1.763 Schritte). Nach Auskunft der Netz-Tiling-Sitzung (Nutzer-Entscheid 2026-12-19, aus einer Nachricht uebernommen, im Baum nicht selbst nachgelesen) bleibt Leiter-Segment 2, Anker-Kanten laufen gegen das eingefrorene Artefakt mit dessen eigenem Wheel, und `hv1_wega` (`docs/generation_naming.md` Z.84, "hv1 auf dem Weg-A-Wheel, kein aktiver Anker") ist die Drift-Referenz des lebenden Codes. Fuer jeden weiteren Rueckbau-Schritt gilt deshalb: Drift gegen `hv1_wega` muss GRUEN bleiben, die seg2-Drift bleibt ROT wie vorher. 

**Schritt 2: Examples und Bench: ERLEDIGT 2026-12-20.** Einzelpruefung aller 8 Examples und des Benches (Nutzer, Preregs, Kopplung); die Review-Annahme "nur `solver_input_cost_probe` bleibt" stimmte NICHT. **Geloescht (4):** `rotation_divergence_910002_probe.rs` (Einmal-Diagnose zu `PREREG_agent_encapsulation` par.8e, einziger Volltreffer-Literal auf `SearchConfig`), `self_play_throughput_probe.rs` (GPU-Durchsatz zu `PREREG_gpu_inference_path`, haengt an `scoring_scatter_max`/`game_weight_from_seed`), `entity_tract_smoke.rs` (Stufe-0-Ladetest `PREREG_entity_attention_architecture`; sein Referenz-Exporteur `tools/probes/entity_tract_smoke_export.py` ist nicht mehr im Baum), `golden_game_loop_capture.rs` (Golden-Record-Harness fuer den abgeschlossenen Umbau `PREREG_unified_game_loop` par.3.1; ruft die `run_*`-Einstiege und bricht bei jeder Signaturaenderung den Push; kein Test und kein Werkzeug liest seine Ausgabe). Alle vier Preregs sind ENTSCHIEDEN. **Bleiben (4):** `solver_input_cost_probe` (Kostentabelle `measured_runtimes.md`, `PREREG_entity_net_tiling`), `ort_cuda_batch_probe` (Feature `ort_cuda_probe`, haengt an der offenen Entscheidung zu `net_batcher`/`ort_cuda_*`), `planes_parity` (53 Zeilen, nur `features`/`serialize`, keine `run_*`-Kopplung; sein Gegenstueck im Wheel ist `state_planes_from_json`, Ersatz-Test fuer die Rust-Python-Paritaet der Planes nicht geprueft: UNGEPRUEFT), `profile_clones` samt `benches/clone_cost.rs` und Feature `clone_profiling` (zusammenhaengendes Profiling-Werkzeug, `profiling.rs`; eigener Entscheid, kein toter Arm). Beleg: `cargo test --release --no-run` und `cargo bench --no-run` kompilieren alle Ziele, nur die zwei Warnungen von vorher; die Lib-Test-Binary ist unveraendert (gleicher Hash), ein erneuter Testlauf war nicht noetig; kein Wheel gebaut, Anker unberuehrt. 

**Schritt 3: Gemeinsames auslagern: ERLEDIGT 2026-12-20** (reine Umzuege, kein Verhalten). Rust: `game_weight_from_seed`, `derive_search_seed`, `START_TILE_STREAM`, `START_SEARCH_STREAM` nach `engine/src/seed_streams.rs` (Re-Export in `net_mcts.rs` bleibt, `round_transition.rs` und `tie_mirror.rs` zeigen direkt darauf); `remaining_colors`, `still_reachable_colors`, `color_index` samt `subtract_phantom_tiles` und den fuenf zugehoerigen Tests nach `engine/src/color_supply.rs` (8 Dateien auf den neuen Pfad umgestellt); `select_final_root_child` von `denial.rs` nach `net_mcts/gumbel.rs`. Python: `ParametricMarginLogits`, `PARAM_*`-Konstanten und `_inv_softplus` nach `engine/py/parametric_margin.py`; `entity_towers_net.py` importiert von dort zurueck, `neural_net.py`, `tools/round_block_forms.py` und `test_towers_value_arms.py` zeigen direkt darauf; `VALUE_HEAD_PARAM_MODES` kommt aus `neural_net.py`. NICHT umgezogen: `sigmoid` (`shaping.rs`): sein Verbraucher in `self_play.rs` (`ownership_tiling_marginals`) gehoert zum Ownership-Shaping und faellt mit Schritt 7 oder bleibt dort; Floor- und Long-Row-Shaping bleiben in `shaping.rs` (leben, die Datei wird in Schritt 12 umbenannt). Belege: Rust 601 gruen, 9 ignoriert, 120,8 s; Wheel neu (installiert 12:35:26); Bitgleich-Arena 10 Partien (g3-b18s2 gegen g3-b30s1, 100 Sims, Seed 20263101) GLEICH gegen die Referenz VOR Schritt 1, also ueber Schritte 1 bis 3 hinweg (gebremst: Build/Training nebenher moeglich, Laufzeit 29,9 s je Partie bei Schritt 1 als Vergleich); Drift gegen `hv1_wega` GRUEN (`anchor_drift_hv1_wega_step3_20261220.json`); Python 733 von 734 (der fremde rote Test); Python-Anteil: SHA-256 von Ausgabe und Zustandswerten beider Kopfformen (Seed 7) vor und nach dem Umzug gleich (`d5e7cdb1...`). 

**Schritt 4: Asym-Vorzug: ERLEDIGT 2026-12-20.** Entfernt: `asym_preference_active`, `asym_preference_side` (`self_play/asym_preference.rs`), Seitenwahl, Zaehler `greif_counter` und Log-Zeile `[asym_vorzug]` in `net_game.rs`, Feld `preference_hits` in `loop_config.rs` samt Zaehlung in `game_loop.rs` und sechs `None`-Literalen, Distinguisher-Eintrag in `review_2026_09_26_tests.rs` (jetzt 14 benannte Konstanten), Registry-Eintrag `MOSAIC_ASYM_VORZUG` (`docs/knobs.md` neu erzeugt: 167 Knoepfe), Kommentarverweise. Bleibt: `builder_drafting_preference`, `seed_state_fixup`, `preference: true` beidseitig. Default aus ist bitgleich: Bitgleich-Arena 10 Partien (Referenz vor Schritt 1) GLEICH; Rust 601 gruen (115,3 s); Drift gegen `hv1_wega` GRUEN (`anchor_drift_hv1_wega_step4_20261220.json`); Python 733 von 734 (derselbe fremde rote Test); Wheel installiert 13:38:20. Verdikt-Vermerk in `PREREG_asymmetric_curriculum.md`, Abschnitt "Rueckbau des Knopfs".

**Schritt 5: Spaltenbauer: ERLEDIGT 2026-12-20** (nach E2: hv3 bleibt). `column_build.rs` von 1.292 auf 338 Zeilen: entfernt `MOSAIC_SPALTENBAU`, `_SICHERHEITSNETZ`, `_JACKPOT`, `_SPECIAL`, `_TRACE` (Registry-Eintraege weg, `docs/knobs.md` 162 Knoepfe, Pin-Test ohne SPALTENBAU), Zielspaltenwahl, `preference_move`/`preference_dome_choice`/`preference_tiling_step`, `overpresence_preference`, Trace; im Hauptpfad der Tiling-Hook in `tiling_solver.rs`, `column_build_trace` samt `[SB]`-Zeilen in `game_loop.rs`/`loop_config.rs`/`arena.rs`, in `plate_builder.rs` `SpaltenbauerLegacy`, die `is_active`-Zweige, der Kaskaden-Aufruf `set_game_seed` und (nach dem Wegfall ihres einzigen Aufrufers, der Trace-Zeile) die Methode `Plattenbauer::tiling_preference` samt neun Implementierungen und `tiling_preference_for_cells`. Bleibt in `column_build.rs`: `cell_cost`, `cell_cost_smart`, `scarcity_surcharge`, `special_cost`, `special_neighbour_cells_always`, `cell_value`, `cell_is_completable`, `column_is_completable` (Verbraucher: Planes-Kanal 76, Huelle, `plate_completability_json`, Plattenbauer, hv3), auf den AUS-Zweig festgeschrieben (`special_cost` Alt-Formel, `cell_value` 2,5, `column_is_completable` ohne Special-Pruefung). Drei Tests entfallen (`default_aus_liefert_ueberall_none` in `column_build.rs`, `mosaic_spaltenbau_on_is_behaviorally_identical_to_direct_targeting`, `cells_cost_matches_column_cost_for_column_geometry`; der Default-aus-Test von `plate_builder.rs` ist ohne Altknopf neu gefasst). Belege: Rust 598 gruen (601 minus 3 Tests), 117,9 s; Wheel installiert 13:52:18; Bitgleich-Arena 10 Partien GLEICH; Drift `hv1_wega` GRUEN (`anchor_drift_hv1_wega_step5_20261220.json`); Python 733 von 734 (derselbe fremde rote Test). **Grenze des Belegs:** weder die Entity-Arena noch der hv1-Anker rufen die festgeschriebenen Kosten-/Wertfunktionen im Hauptpfad auf (`cell_cost`/`cell_value` laufen nur ueber hv3 und den Plattenbau-Knopf); fuer sie traegt der Beleg nur die Rust-Suite (Plattenbauer- und hv3-Tests) und die Lesbarkeit der Festschreibung (AUS-Zweig war der Default). Vermerk in `PREREG_provocation.md`, Abschnitt "Rueckbau des Spaltenbau-Spielers".

**Schritt 6a: Denial-Tie-Break und Stoerfenster-Zaehlmodus: ERLEDIGT 2026-12-20.** Entfernt: `net_mcts/denial.rs` (E3 und E3b gemessen negativ, Knopf aus, 0 Setzer), `MOSAIC_DENIAL_TIEBREAK_EPS`, `_UNCERT_Z`, `_MIN_VISIT_FRAC`, `MOSAIC_COLOR_DENIAL_PROBE_Z`, `_MIN_VISIT_FRAC` (Registry und `docs/knobs.md`, jetzt 157 Knoepfe), die Warnfunktion in `knobs.rs`, die vier PyO3-Zaehler, die Nachbearbeitung in `select_final_root_child` und im Reuse-Pfad von `net_mcts.rs`. Belege: Rust 598 gruen (114,4 s); Wheel installiert 14:08:56; Bitgleich-Arena 10 Partien GLEICH; Drift `hv1_wega` GRUEN (`anchor_drift_hv1_wega_step6a_20261220.json`); Python 733 von 734 (derselbe fremde rote Test). Vermerk in `PREREG_denial_tiebreak.md`, Abschnitt "Rueckbau".

**Schritt 6b: hv3 zurueckgebaut: ERLEDIGT 2026-12-20** (E2 umgekehrt: Schwierigkeitsstufen ueberholt). Entfernt: `heuristic_v3.rs`, `plate_builder_v3.rs`, `HeuristicVariant::Hv3` und `is_hv3`, hv3-Zweige in `mcts.rs` (`player_total_with_variant`), `drafting_agents.rs`, `tiling_resolve.rs` (Parameter bleibt als `_variant`), `choose_start_placement_with_variant` samt Aufruf im Referee, zwei hv3-Tests (`hv3_reaches_the_recording_self_play_path`, Gegenprobe in `hv1_arm_is_bit_identical...`). Eine Spec mit `hv3` wird abgewiesen (Test-Zeile umgedreht auf `reject`). Belege: Rust 592 gruen (113,7 s); Wheel installiert 14:20:25; Bitgleich-Arena 10 Partien GLEICH; Drift `hv1_wega` GRUEN; Python 733 von 734 (derselbe fremde rote Test). Das Artefakt `hv3_generator` und `frozen_name_dialect.CANONICAL_NAMES` bleiben (Artefakt-Dialekt).

**Schritt 6c: Provocation, Plattenbau, Vorzugskette: ERLEDIGT 2026-12-20** (E5 und E1 entschieden). Entfernt: `provocation.rs` und `plate_builder.rs` ganz, `prune_moves` im Zuggenerator (`validation.rs`), Tiling-Vorzug (`preference_tiling_step*`, Hook in `best_first_step_exact_or_valued_envelope`), Vorzugskette `builder_drafting_preference`, Feld `preference` in `NetArenaAgent`, `NetSelfPlayAgent`, `DraftingDecision` und die Bedingungen `d.preference.is_none()` in `game_loop.rs`, `set_game_seed`-Aufrufe in `self_play.rs` und `arena.rs`, Knoepfe `MOSAIC_PLATTENBAU`, `_PROVOKATION_SPALTE`, `_VORZUG_SPALTE`, `_OPPONENT_DISRUPTION` (Registry, `docs/knobs.md` jetzt 153), dazu in `column_build.rs` alle Kosten-/Wert-Funktionen (nur `cell_is_completable`, `column_is_completable` und das hierher gezogene `achievable_column_fill` bleiben). Belege: Rust 587 gruen (115,5 s); Wheel installiert 14:33:36; Bitgleich-Arena 10 Partien GLEICH; Drift `hv1_wega` GRUEN (traegt den Wegfall von `prune_moves` im hv1-Zuggenerator); Python 733 von 734 (derselbe fremde rote Test). **Grenze des Belegs:** die Entity-Arena ruft die entfernten Heuristik-Pfade nicht auf; fuer sie tragen nur die Rust-Tests und die hv1-Drift. Rest: JSON-Feld `preference` in `net_search_root_report_states_json_batch` bleibt konstantes `null` (Leser `single_pass_target_quality_probe.py`, Schritt 11).

**Schritt 6: Provocation, Disruption, Vorzugskette.** Nur nach E1, E2, E5.
Heißester Haken `validation.rs:269` (`prune_moves`, jeder Zug des Hv1-Ankers):
Anker-Invarianz Pflicht. `tiling_solver.rs:1777-1850` samt Hook bei 1938.
Die Kette `provocation, plate_builder, disruption` liefert bei `preference: true`
`None`; sie hängt an `drafting_agents.rs`, `game_loop.rs`, `arena.rs`,
`stage3.rs`. Denial (`denial.rs` ohne `select_final_root_child`, ca. 465 Zeilen,
`knobs.rs:874-890`, PyO3-Stats `lib.rs:1268-1347`, `3473-3480`,
Hauptpfad-Zweige `net_mcts.rs:1477-1478`) ist laut Karte bitgleich, weil kein
RNG und Frühausstieg; die Denial-Tie-Break-Preregs haben kein Löschverbot, nur
`MOSAIC_OPPONENT_DISRUPTION` hat eins. `MOSAIC_AGGR_LAMBDA` lebt (GUI).
Denial ohne den Disruption-Teil kann vor E1 laufen.

**Schritt 7: Wertungs-/Ownership-Shaping** (`shaping.rs` ca. 800 tote Zeilen,
`scoring.rs` ca. 400, Streuung in `self_play.rs` und
`round_transition_deep.rs`, PyO3-Paar `lib.rs:2396-2510` ohne Python-Aufrufer).
`scoring.rs:160` (Elo-Anker) und `player_scoring_features` (868),
`calculate_end_scoring` NICHT anfassen. `unlock_progress_beta` hängt an K4/K6
in net_mcts. Gemeinsame Helfer mit `tiling_solver.rs`/`tiling_resolve.rs`
(`scoring_shaping_alphas`, `scoring_round_gain`, `sigmoid`): ob der
Tiling-Arm tot ist, ist ungeprüft und muss vorher geklärt werden.

**Schritt 7 Ergebnis: ERLEDIGT 2026-12-20** (Nutzer-Auftrag "Schritt 7 starten"). Entfernt: Wertungs-EGO-Shaping mit Partie-Streuung und Rundenprofil, Ownership-Verbraucher an Blatt (`net_leaf_eval`, `make_node`) UND Tiling (`ownership_tiling_marginals`, `own_marg`-Parameter in `best_first_step_exact_or_valued_envelope`, Aufrufer in `tiling_resolve.rs`, `py.rs`), plattenbewusster Tiling-Zweig (`MOSAIC_TILING_PLATTEN_W`/`_GEW`), `MOSAIC_TILING_W`, Freischalt-Shaping-Konstanten, `scoring_progress_alpha`, `scoring_progress_per_criterion`, `expected_plate_points(_conj)`, `marginal_plate_points`, `CONJUNCTION_ATOMS`/`ATOMS_*`, PyO3 `scoring_shaping_e_json` und `ownership_ek_plate_points_json` (0 getrackte Python-Aufrufer, per `git grep`), 16 Registry-Eintraege (Knopfdoku 153 auf 137), die zugehoerigen Tests. Geklaert (die offene Frage oben): der Tiling-Arm war tot, kein Setzer in Rezepten, Specs, Manifesten oder `tools/`. Bleiben: `scoring_progress` (Elo-Anker), `unlock_progress_beta` (K6), Ownership-Kopf-Formate (`OWNERSHIP_FIELDS`, `ownership_index_for_grid`), Strafleisten-/Langreihen-Shaping. Belege: Rust 581 gruen (vorher 587; 6 Tests mit den Armen entfernt), Wheel 15:18:34, Bitgleich-Arena GLEICH (10 Partien), Drift `hv1_wega` GRUEN, Python 733 von 734 (der eine rote Test ist der fremde `test_every_corpus_io_importer_has_an_absolute_anchor`). **Grenze des Belegs:** die Entity-Arena ruft die entfernten Pfade nicht auf; fuer die Heuristik-Seite tragen nur die Rust-Tests und der hv1-Drift. Die Prereg-Verdikte bleiben, Vermerke stehen in sieben Preregs.

**Schritt 8: Moon-Nachsuche und Tau-Seitenknopf.**
- Moon-Nachsuche: `moon_order.rs:76-365`, drei SearchConfig-Felder (5 Stellen),
  `knobs.rs:370-525`, `lib.rs:1134-1141`, `spec_env.py`, 9 Aufrufer von
  `moon_order_post_search`; Distinguisher-Liste und zwei Voll-Literale
  (`tests.rs:723`, `rotation_divergence_910002_probe.rs:80`) mitziehen. Der
  Fan-out `moon_order_variants` = 1 (`node.rs:311`) und Weg A (`ChooseMoonTop`)
  sind lebend und bleiben.
- Tau-Tiebreak: **nur** `MOSAIC_TAU_TIEBREAK_SIDE` und Modus 1
  (`tau_tiebreak.rs:34-127` plus Verdrahtung in `self_play.rs`, `net_game.rs`,
  `loop_config.rs`, `game_loop.rs`, `selfplay_knobs.py`, `self_play.py`). Q=2
  bleibt. **Fallstrick:** 12 Rezepte erwarten `tau_tiebreak_side` in
  `expect_engine_config`; Rezept-Einträge zuerst, dann den Schlüssel aus
  `engine_config_json`, sonst bricht die Rezept-Wache vor dem ersten Spiel ab.
  Danach `models/v35_probes2.recipe.json` als Einzelfall ansehen.

**Schritt 8 Ergebnis: ERLEDIGT 2026-12-20** (Nutzer-Auftrag "Schritt 8 starten"). Moon-Nachsuche: `moon_order_post_search` samt `choose_moon_order_with`, `net_moon_scores`, Diagnosezaehler und Logzeile `[moon_order]`, Distinguisher, die drei Felder `moon_order_variants`/`_search_sims`/`_search_scale` (SearchConfig, Spec, Manifest, `spec_env.py`), neun Aufrufstellen als Durchreiche entfernt, `build_untried_actions(_dice)` ohne den Parameter `moon_order_variants` (Fan-out unbedingt an; Wert 0 geht mit verloren). Fan-out und Weg A bleiben. Tau-Tiebreak: Seitenknopf `MOSAIC_TAU_TIEBREAK_SIDE` (Rust, `selfplay_knobs.py`, `self_play.py`, Manifest-Schluessel, Record-Feld `tiebreak_side`) und Modus 1; `tau_tiebreak_q` gilt nur noch mit 0 und 2. Rezepte: `tau_tiebreak_side` aus 43 `expect_engine_config`-Eintraegen in 11 Rezepten gestrichen, in `v35_probes2.recipe.json` zusaetzlich die Klassen `policy-tb1`/`policy-tb2`. Fund: die Karte nannte `rotation_divergence_910002_probe.rs`, die Datei existiert nicht mehr (kein Nachziehen noetig). Belege: Rust 579 gruen (vorher 581), Wheel 15:54:15, Bitgleich-Arena GLEICH (10 Partien), `hv1_wega`-Drift GRUEN, Python 728 von 729 (der eine rote Test ist der fremde Corpus-IO-Anker-Test), Knopfdoku 137 auf 133. **Grenze des Belegs:** die Bitgleich-Arena laeuft mit Modus 0 und ohne Seitenknopf; Modus 2 (Erzeugung g3/g4) deckt nur der Rust-Test `tau_tiebreak_mode2_picks_best_q_among_survivors`, die Rezept-Wache laeuft erst beim Start einer Erzeugung.

**Schritt 9: Türme-Netz.** Nur nach E3 und nach Schritt 3 (Auslagern von
`ParametricMarginLogits`). Python: `entity_towers_net.py` Rest,
`tools/export_towers_onnx.py` (298 Zeilen), `train.py` (264 Treffer:
`towers_config_error`, Parser mit 10 Optionen, Manifestfelder, `_onnx_exporter`;
nach CLAUDE.md in einem Baustein, nicht als Zweig), Tests, die Quelltext von
`train.py` lesen (`test_export_partial_load.py:72`, `test_train_manifest_flags.py:41-57`,
`test_entity_role_ablation_probe.py:180`). Rust: `ValueTower`, `HeadSet::Towers`,
`load_towers`, `towers_forward`, `value_block_input` in `entity_infer.rs`; drei
verbliebene Tests mit `towers_from`/`towers_rows`-Gerüst auf das Einzelnetz
umbauen. Fixture `towers_value_block_mini.onnx` (702 KB) ist verwaist (kein
`.rs`/`.py` liest sie, nur `build_towers_value_block_test_onnx.py` schreibt sie).
Zehn Rezepte setzen noch Türme-Optionen (`entity_g2_b35`, `b42-b46`, `b49`,
`b51`, `b52`, `b65`), `margin_form_sigma` nur noch b35 und b52: Muster
`retired_arms.py` (Variablentabelle, Fehlermeldung vor Probe/Manifest/Chunk).
`neural_net.py:2825-2842` liefert dann für die 10 alten `.pth` eine klare
Fehlermeldung. **Nicht löschen:** `tools/probes/towers_arena_block_summary.py`
(Skill `mosaic-generation-gap-report` nennt sie, `value_swap_block_summary.py:29`
importiert daraus); umbenennen.

**Schritt 9 Ergebnis: ERLEDIGT 2026-12-20, Wheel-Neubau und Anker-Pruefung GEMACHT (Nachtrag unten)** (Nutzer-Auftrag nach E3). Entfernt (Python): `entity_towers_net.py`, alle zehn `--towers-*`/`--entity-architecture`-Optionen samt Manifest-, Checkpoint- und Resume-Feldern in `train.py`, der Tuerme-Zweig in `neural_net.build_model_from_checkpoint` (jetzt klare Meldung bei Tuerme-Checkpoint), `towers_phase`/`towers`-Parameter in `train_losses.py`, `entity_row_info.py`, `feature_formula.py`, `tools/export_towers_onnx.py`, `towers_freeze_epoch.py`, `probes/towers_parity.py`, `probes/towers_value_swap_check.py`, Tuerme-Teile von drei Sonden und fuenf Tests. Neu: `engine/py/retired_towers.py` (Optionen, die zehn Rezepte, Tuerme-Checkpoint) mit `tools/tests/test_retired_towers.py` (4 Tests). Umbenannt: `towers_arena_block_summary.py` zu `arena_block_summary.py`. Rust: `ValueTower`, `ValueBlock`, `HeadSet::Towers`, `towers_forward`, Wert-Block in `entity_infer.rs` (3.887 auf 3.601 Zeilen), `net.rs`; ein ONNX mit Praefix `towers.` wird mit `TOWERS_REMOVED_MSG` abgelehnt (neuer Test). Fixture `towers_value_block_mini.onnx` und Erzeuger gestrichen; die drei Geruest-Tests sind auf das Einzelnetz umgebaut. Beleg: Rust 580 gruen (+1 neuer Test, 133,7 s, `cargo test --release`); Python 733 Tests (732 gruen, der eine rote ist der fremde Corpus-IO-Anker-Test); Default-bitgleich des Joint-Trainings: 3 Dateien `data/selfplay_g1-b58-g3-excursion_*`, 1 Epoche, d_model 16, Seed 123 (kalt) und 124 (Warmstart mit `--load`), SHA-256 des `state_dict` vorher = nachher (`ef043fb6...`, `1400f22c...`), Checkpoint-Schluessel, 45 Manifest-`cli_args`-Schluessel und `epoch_history` gleich; Konventions-Check gruen. **Grenze des Belegs:** (1) Die Rust-Inferenz ist nur per Test und Lesen belegt, NICHT per Anker-Invarianz: Drift, Bitgleich-Arena und `/mosaic-anchor-invariance` fehlen bis zum Wheel-Neubau nach der g4-Erzeugung. (2) Nicht per Lauf belegt: `weight_decay` mit `loss_weighting`, Resume. (3) Die zehn lokalen Tuerme-`.pth` und die zehn Rezepte (`entity_g2_b35`, `b42`-`b46`, `b49`, `b51`, `b52`, `b65`) bleiben als Dateien, laden bzw. starten aber nicht mehr. (4) Bewusst stehen blieb: Parser der Metadaten `mosaic.value_block`/`round_block_param` in `entity_infer.rs` (nur Rust-Leser, kein Schreiber mehr), `loss_weighting.py` (Kendall), `margin_form_*`; `towers_value_arms.py` testet weiter lebende Teile. Vermerk: `PREREG_entity_shared_base_towers.md` par.15.
**Schritt 9 Nachtrag, Wheel und Anker-Pruefung (2026-12-20, Nutzer: "fahre fort")**: Wheel aus dem Arbeitsbaum nach `f62b34ef` gebaut, installiert 21:20:28. Beleg (Kette `chain_verify`, fertig 21:39:25): `cargo test --release` 580 gruen, 0 rot, 9 ignoriert (152,5 s); hv1_wega-Drift GRUEN, 1/1 Dateien Feld fuer Feld gleich (additiv nur `/state/tiling_done`, nicht ROT); Bitgleich-Arena GLEICH, 10 Partien (5 Paare, 100 Sims, `MOSAIC_ENTITY_NATIVE=0`, Tau-Modus 0) gegen die Referenz vor dem Rueckbau; Python 733 Tests, nur der fremde Corpus-IO-Anker-Test rot. Python-Laufzeit 764,3 s (statt 103,9 s beim Schritt-9-Lauf): GEBREMST; laut g4-Sitzung lief 21:21-21:40 `verify_backup -Deep` (rund 37 GB I/O, Angabe der anderen Sitzung, nicht selbst geprueft). Kontrakt-Hash des installierten Wheels `a1741081e1b02a96` (`engine_config_json`). Bitgleich in Erzeugungsform (Messung der g4-Sitzung, 22:03, Angabe der anderen Sitzung, nicht selbst geprueft): Wheel `f62b34ef` gegen das Wheel `a1f56b5e`, Policy-Klasse 10.282 von 10.282 Records gleich, Ausflugsklasse 95 von 95 gemeinsamen Trajektorien gleich (ohne Lauf-ID). **Grenzen:** (1) Das Wheel entstand aus dem Arbeitsbaum, in dem eine andere Sitzung an `pending_stage.rs`, `features.rs`, `lib.rs` arbeitet (ungemergte Edits, mtime 21:24-21:26, nach dem Wheel 21:20:25); belegt ist nur, dass `pending_stage_values_from_json` (lib.rs) im Wheel FEHLT; ob fruehere Zwischenstaende dieser Dateien im Wheel stecken, ist NICHT geprueft (der Block ist knopfgeschuetzt und additiv). (2) Drift gegen `hv1_anchor_seg2` ist ROT (`evaluations/artifacts/anchor_drift_hv1_anchor_seg2_step9_20261220.json`: 0/1 Dateien gleich, erste Abweichung Schritt 0, `/scores[0]`), und das ist ERWARTET, kein neuer Befund: `.claude/skills/mosaic-anchor-invariance/SKILL.md` Abschnitt "Weg A 2026-12-19" (Zeile 157-175) fuehrt diese Drift seit Weg A (`1321c799`, Nutzer-Entscheid 2026-12-19) als erwartbar ROT; die Drift-Referenz ist `hv1_wega` (GRUEN in jedem Schritt), die Leiter haelt die Konservierung (`--venv`) gegen `hv1_anchor_seg2`: GRUEN, 1.763 Schritte (Messung der g4-Sitzung nach Schritt 9, Angabe der anderen Sitzung, nicht selbst gelaufen). Gleiche Abweichung schon in `anchor_drift_wega_wheel_20261219.json`.

**Schritt 10: Python-Reste und offene Entscheide.**
- Ohne Entscheid rückbaubar (Karte, ungeprüft im Detail): `conjunction_head`
  (immer False, ca. 10 Dateien, dazu `engine/py/reach_target.py` mit 104 Zeilen),
  `MOSAIC_MOON_TARGET_SOURCE=played` samt `moon_target_from_policy` und
  Cache-Key-Anteil, `MOSAIC_MASK_DICE_TRIGGER`. Vorher: Cache-Key-Gleichheit.
- Mit Entscheid E6/E7: `/api/aggression`, `test_g3_training_knobs`,
  `test_tiling_module` (Knopf in `entity_g3_d3.recipe.json`, fünf
  `entity_d3_*`-Ketten), Ast W.

**Schritt 10, Teil E6 (2026-12-21, Nutzer-Entscheid: "Nur die Route entfernen")**: `/api/aggression` (GET und POST) samt `_AGGRESSION_UNAVAILABLE_MSG` und Docstring-Zeilen aus `server.py` entfernt (5 Zeilen neu, 58 weg); Verweis in `static/js/app.js:380-386` nachgezogen. Bleiben: Rust-Bindungen `set_aggression_params`/`get_aggression_params` und die Knoepfe `MOSAIC_POINTS_UTILITY_W`/`MOSAIC_AGGR_LAMBDA`. Beleg: `py_compile server.py` ok, `test_server_edge_cases` und `test_spec_env` 21 Tests gruen; keine weitere Fundstelle von `/api/aggression` ausserhalb von archive, dist, Preregs und Test-Review-Dokumenten. Nicht gelaufen: ein Server-Start.

**Schritt 10, Teil E7 Weight Decay und Form-Ziel (2026-12-21, Nutzer-Entscheid: "Zurueckbauen")**: Verdikt `PREREG_entity_g3_experiment_plan.md` par.13a (16 Arenen zu 200 Paaren, Punkte je Partie B minus A): Weight Decay +0,28 (z 0,59), Form-Ziel +0,55 (z 1,13), beide "kein Effekt nachgewiesen", nicht Standard. Entfernt (Ausfuehrung Sonnet-Agent, von mir nachgeprueft): `--weight-decay` und `--margin-form-search-mu` samt `build_weight_decay_optimizer`, `weight_decay_error`, `margin_form_search_error` und beiden Zweigen in `train.py` (+3/-108), `engine/py/search_margin_form.py` (124 Zeilen), `tools/tests/test_g3_training_knobs.py` (260 Zeilen), die Cache-Verdrahtung des Env-Knopfs `MOSAIC_CACHE_ROOT_MARGIN_MOMENTS` auf der Python-Seite (`file_cache_key.py`, `corpus_dataset.py`, `corpus_cache_io.py`, `corpus_build.py`), die Rezept-Schluessel `weight_decay`/`margin_form_search_mu` in `entity_g3_train.recipe.json` und die Env-Zeile `MOSAIC_CACHE_ROOT_MARGIN_MOMENTS` in `entity_g3_train` und `entity_g3_d3`. Neu: Waechter `RETIRED_G3_PLAN_T_OPTIONS` in `engine/py/retired_towers.py` (+1 Test). CLAUDE.md nennt als Vorbild fuer Arm-Bausteine nun `engine/py/entity_row_info.py`. Beleg: Python-Suite 748 Tests, 0 rot (104,6 s); Default-bitgleich des Joint-Trainings (3 Dateien, 1 Epoche, d_model 16, Seed 123, gleiche Konfiguration wie Schritt 9): SHA-256 des `state_dict` `ef043fb6...` = Baseline, 45 `cli_args`-Schluessel wie zuvor; Cache-Schluessel ohne Knopf bitgleich (Fenster `5b1aa36c0328`, Block `38a92ff37f60`, je n=1, nur das Schluesselmaterial, nicht der Cache-Inhalt). **Grenzen:** (1) Alte g3-Bloecke und -Monolithe mit Momenten (Schluessel-Anhang `rootmarginmoments_v1`) findet Python nicht mehr; Rust schreibt die Record-Felder `root_margin_mean`/`root_margin_sq_mean` weiter. (2) `tools/check_g3_blocks.py` liest `root_margin_mean` aus den HDF5-Bloecken und setzt den Env-Knopf: bricht, ist NICHT angepasst (Entscheid offen). (3) `engine/src/knob_registry.rs:169` und `docs/knobs.md:229` fuehren `MOSAIC_CACHE_ROOT_MARGIN_MOMENTS` weiter (Rust-Aenderung braucht Wheel-Bau, steht aus). (4) Im Rezept `entity_g3_train.recipe.json` sind b03=b01, b04=b02, b07=b05, b08=b06 jetzt gleich, die Beschreibungstexte nennen die Knoepfe weiter (Historie). (5) `python train.py --help` und ein Start mit `--weight-decay` von Hand nicht gefahren, nur der Funktionstest. (6) `check_conventions` meldet Regel 6 (docs/knobs.md gegen Registratur), verursacht durch die fremde, ungemergte Registry-Zeile `MOSAIC_PENDING_STAGE_FEATURES` der g4-Sitzung, nicht durch diesen Rueckbau.

**Schritt 10, Teil E7 Tiling-Modul D3 (2026-12-21, Nutzer-Entscheid: "Gesamtnetz zurueckbauen, Kern behalten")**: Verdikt `PREREG_entity_net_tiling.md` par.4i-h-5 (Arena D3-Gesamtnetz gegen Loeser: -8,44 Punkte je Partie, SE 0,58, z -14,7, 80 Bloecke gepoolt, 400 Partien je Seed). Entfernt (Ausfuehrung zwei Sonnet-Agenten, von mir nachgeprueft): Python `--tiling-module-stage/-spec` und Einbau in `train.py` (-18), Gesamtnetz-Zweig in `export_onnx.py` (-42), `engine/py/tiling_module.py` von 592 auf rund 190 Zeilen (Kern: `SOLVER_INDICES`, `N_SOLVER`, `free_indices`, `parse_spec`, `SPEC_DEFAULTS`, `TilingModule`, `CellTilingModule`, Zell-Konstanten; Verbraucher `solver_value_learnability.py`, `solver_free_value_gap.py`, `entity_row_info`-Test), `tools/d3_graft_round_blocks.py`, `tools/probes/tiling_module_native_check.py`, `tiling_module_value_ablation.py`, `models/entity_g3_d3.recipe.json`, `tools/tests/test_tiling_module.py`; `tiling_module_fidelity.py` per `git mv` zu `tools/probes/probe_val_data.py` auf die Hilfsfunktionen gekuerzt (133 Zeilen; Aufrufer `solver_free_value_gap.py`, `deviation_novelty.py` nachgezogen); neue Tests `test_tiling_module_core.py`, `test_probe_val_data.py`; Waechter `RETIRED_D3_OPTIONS` und Pruefung auf `tiling_module.`-Checkpoint-Schluessel in `retired_towers.py`. Rust: `entity_infer.rs` 3.601 auf 3.116 Zeilen (Tiling-Modul, `load_tiling_module`, `from_weights_ex`, INT32/INT64-Skip, Erweiterungs-Gemm), `net.rs` lehnt ein ONNX mit `tiling_module.`-Initializern mit `TILING_MODULE_REMOVED_MSG` ab; bleiben: `lib.rs::tiling_completion_states_json` und `tiling_enumeration::completion_states_json` (lebender Leser `tools/probes/round5_tiling_choice_regret.py:159`, Doc-Kommentare umgeschrieben). Beleg (Kette `chain_verify`, Wheel installiert 01:59:58, Kette fertig 02:06:23): `cargo test --release` 577 gruen, 0 rot, 9 ignoriert (132,4 s; vorher 581 + 9: fuenf D3-Tests entfernt, einer neu); hv1_wega-Drift GRUEN (1/1 Dateien gleich, additiv nur `/state/tiling_done`); Bitgleich-Arena GLEICH (10 Partien, `MOSAIC_ENTITY_NATIVE=0`); Python 724 Tests, 0 rot (102,2 s); Konservierung `--venv` gegen `hv1_anchor_seg2` GRUEN (1.763 Schritte, 18,9 s; prueft das Artefakt-Wheel, nicht das Live-Wheel); Kontrakt-Hash unveraendert `a1741081e1b02a96`. **Grenzen:** (1) Die native Entity-Inferenz (`MOSAIC_ENTITY_NATIVE=1`, Spielpfad der Erzeugung) ist durch die Bitgleich-Arena (Modus 0) NICHT gedeckt; der Beleg dafuer ist der Bitgleich-Vergleich der g4-Sitzung in Erzeugungsform (`tools/chains/entity_g4_wheel_bitcheck.ps1`) auf diesem Wheel, Ergebnis AUS. (2) Die Sonden `solver_free_value_gap.py` und `deviation_novelty.py` sind nach dem Umbau nur per Import und Aufrufnamen geprueft, nicht gelaufen. (3) `tmp_fw_train_head.py` (untracked, fremd) enthaelt noch den alten D3-Code und liefe nicht mehr. (4) `docs/tools_index.md` und `docs/audit_entity_prereg_vs_code.md` nennen die entfernten Dateien (Index regeneriert die g4-Sitzung). (5) Kommentar in `features.rs:652` nennt noch den D3-Arm (fremde Datei).

**Schritt 11: Einmal-Sonden (E4).** `value_decision_skew` (301 Zeilen Werkzeug,
120 Test), `search_decision_regret` (424/157), `value_tower_move_outcome`
(336/97), `two_pass_mechanism_probe` (568/110; die Prereg
`PREREG_entity_g3_experiment_plan.md` ist OFFEN, die Sonde gehört also nicht zu
einer abgeschlossenen Prereg). Zwei der Sonden importieren
`value_tower_move_divergence.py` (K8a, 596 Zeilen, eigener Test). Fällt
`value_tower_move_outcome`, hat `net_playouts_from_state_json` (`lib.rs:434`)
keinen Aufrufer mehr; bei `two_pass_mechanism_probe` gilt das für
`net_leaf_children_states_json_batch`. Die PREREG-Zeile "Werkzeuge bleiben im
Baum" ist mitzuändern.

**Schritt 11, Nachtrag 2026-12-21 (Nutzer-Entscheid E4: nur drei loeschen).** Entfernt (Worktree `step10-rest`, ungetestet): `value_decision_skew`, `search_decision_regret`, `value_tower_move_outcome` je mit Test. Bleibt: `two_pass_mechanism_probe` (Prereg `PREREG_entity_g3_experiment_plan.md` OFFEN) und `value_tower_move_divergence.py` (K8a; Aufrufer `tools/chains/entity_g4_sims_preview.ps1`, Verweis in `.claude/skills/mosaic-generation-turnover/SKILL.md`, Plan Schritt 11 hatte das nicht erfasst). Folge: `net_playouts_from_state_json` (`lib.rs:425`) und sein Rust-Test haben keinen Python-Aufrufer mehr; Rueckbau braucht cargo und ein neues Wheel, daher nicht in diesem Zug. Prereg-Zeile "Werkzeuge bleiben im Baum" in `PREREG_entity_value_metric_validation.md` angepasst.

**Schritt 12: Umbenennungen** der verbliebenen Dateien (`shaping.rs`,
`provocation.rs`, `column_build.rs` heißen dann nicht mehr passend), zuletzt.

**Schritt 12, Nachtrag 2026-12-21 (Worktree step10-rest, ungetestet).** Umbenannt per `git mv` (reine Umbenennung, keine Funktion geaendert): `engine/src/column_build.rs` (200 Zeilen: `column_is_completable`, `cell_is_completable`, `achievable_column_fill`) wird `engine/src/completability.rs`, Modul `completability` in `lib.rs`; `engine/src/self_play/asym_preference.rs` (61 Zeilen, nur noch `seed_state_fixup`) wird `engine/src/self_play/state_fixup.rs`, `mod`/`use` in `self_play.rs` umgestellt. `shaping.rs` bleibt: Kopf-Doc "Langreihen-Initiierung und Floor-Shaping", der Name `shaping` passt weiter. `provocation.rs` gibt es seit Schritt 6c nicht mehr, nichts umzubenennen. Nachgezogen: 15 Dateien ausser dem Plan (2 umbenannte mit Kopf-Doc-Vermerk, 9 weitere Rust-Dateien mit Pfaden/Doc-Kommentaren, davon `knob_registry.rs` mit zwei `purpose`-Texten, dazu `engine/py/neural_net.py`, `tools/probes/reachability_count_gap.py`, `docs/pitfalls.md`, `docs/solver_inputs_inventory.md`); Preregs, `archive/`, `logs/`, `docs/test_review_2026-12-19/*` (ausser diesem Plan) und das generierte `docs/tools_index.md` unberuehrt. `docs/knobs.md` ist aus der Registry generiert und muss neu erzeugt werden (zwei Zeilen: `MOSAIC_ENVELOPE_REACH_W`, `MOSAIC_DEAD_CELL_W`). In `knob_registry.rs` ist im `MOSAIC_DEAD_CELL_W`-Text die veraltete Zeilenangabe `:563` mit dem Dateinamen entfallen (die Datei hat 202 Zeilen). Offene Verifikation: `cargo test --release`, `cargo test --release --no-run` (examples/benches), Wheel-Bau, Generator-Lauf fuer `docs/knobs.md` samt dem Registry-Waechter-Test; Anker-Drift nach dem Wheel-Bau gemaess `/mosaic-anchor-invariance` (Annahme: GRUEN, da reine Umbenennung, ungeprueft).

## 5. Größenordnung (Schätzung, nicht gemessen)

Tot grob: `column_build` 900, `provocation` bis zu 800 (bei E1/E2), `shaping`
800, `scoring` 400, `denial` 465, `moon_order` 290, `entity_towers_net`
700 plus Export 298, Rust-Türme in `entity_infer.rs` unbekannt. Dazu Python-
Reste und Sonden. Größenordnung zusammen mehrere tausend Zeilen Produktionscode.

## 6. Nebenfunde

- `tmp_fw_train_head.py` (untracked) ist eine Kopie von `train.py`; fremde Spur,
  nicht Teil des Rückbaus.
- Die Prereg nennt `round5_anchor.rs`, im Baum gibt es sie nicht (Karte,
  ungeprüft).
- Die Rust-Seite der Review-Karte meldet einen Verweis auf einen umbenannten
  Testnamen an `features.rs:3479`; dort nicht gefunden.
- Review-Zahl "149 Specs ohne gesetzte Felder" und Karten-Zahl "152 Specs":
  geprüft sind 152 `models/*.spec.json` (Grep, diese Sitzung). Die Karten-
  Angabe "Q=2 in 63 Specs" konnte ich in `*.spec.json` nicht bestätigen (0
  Treffer); sie bezieht sich auf eine andere Grundmenge und wird nicht
  verwendet.
