# Test-Review 2026-12-19: was bleibt, was weg kann

Auftrag (Nutzer): alle Python- und Rust-Tests durchsehen, welche noch relevant
sind und welche ueberholt; Credo **minimale Testanzahl, die das Meiste abdeckt,
was getestet gehoert**.

Die sieben `detail_*.md` in diesem Ordner tragen je Datei die Tabelle, die
konkreten Testnamen zum Streichen und die Pruefstellen. Dieses Blatt ist nur
die Zusammenfassung.

## Wie gemessen wurde (Regel 0)

- **Bestand:** Rust 1.105 `#[test]` (Grundmenge `engine/src`, `grep -c`, Einheit
  Testfunktion; zaehlt auch Tests hinter ausgeschalteten `cfg(feature)`-Bloecken,
  also eine Obergrenze). Python 1.453 `def test_` in 109 Dateien unter
  `tools/tests` (`grep -c`).
- **Python-Lauf gemessen** (unittest, je Test Dauer und Ergebnis): 1.428 Tests
  gelaufen, 1.422 gruen, 5 uebersprungen, 1 rot; Wanduhr 474 s. **GEBREMST**: eine
  Arena (6 Prozesse) lief nebenher, der Hook nennt rund 85 s. Warum 1.428 statt
  1.453: ungeprueft.
- **Rust nicht gelaufen** (kein `cargo` neben der Arena, siehe CLAUDE.md
  "Messungen laufen EXKLUSIV"). Ob alle Rust-Tests gruen sind: ungeprueft.
- **Urteile sind Agenten-Befunde** (7 Sonnet-Agenten, nur lesend). Sie haben
  Testnamen, Doc-Kommentare, Aufrufer und Prereg-Koepfe geprueft, **Testruempfe
  nur stichprobenartig gelesen** (z.B. 40 von 263 in `net_mcts/tests.rs`). Alle
  Soll-Zahlen sind Schaetzungen nach Testname, nicht gemessen. Ich habe die
  tragenden Stellen nachgeprueft (siehe unten); der Rest ist Behauptung.

## Ergebnis in Zahlen (Schaetzung der Agenten)

| Bereich | Ist (n) | Soll (n) | Detail |
| --- | ---: | ---: | --- |
| Python Guards/Rezepte/Cache-Keys | 316 | 149 | `detail_py_guards.md` |
| Python Arme/Features/Netze | 682 | 267 | `detail_py_arms.md` |
| Python Messwerkzeuge/Sonden/Server | 458 | 198 | `detail_py_tools.md` |
| Rust `net_mcts` | 281 | 85 | `detail_rust_net_mcts.md` |
| Rust Self-Play/Arena | 243 | 129 | `detail_rust_self_play.md` |
| Rust Netz/Entity/Solver/Infra | 261 | 124 | `detail_rust_net_infra.md` |
| Rust Spielregel-Kern | 320 | 176 | `detail_rust_core.md` |
| **Summe** | **2.561** | **1.128** | rund 56 % weniger |

(Python-Summe 1.456 statt 1.453: Dateien zwischen den Agenten-Bereichen
ueberlappen minimal.)

## Der Kern der Befunde

1. **Die meisten Loeschkandidaten sind Tests toter oder geschlossener Arme.**
   Tuerme-Netz (`PREREG_entity_shared_base_towers.md` Zeile 1: GESCHLOSSEN),
   Spaltenbauer, Provocation, Wertungsplatten-/Ownership-Shaping, Denial, Moon-
   Nachsuche, Value-Shrink, Asym-Vorzug, Tau-Tiebreak. Belege: Knopf-Default
   "aus" (`knob_registry.rs:175-178`), `VALUE_SHRINK_ENABLED = false`
   (`leaf_value.rs:205`), `ROUND_TRANSITION_SAMPLING = false` (`knobs.rs:45`),
   149 `models/*.spec.json` ohne gesetzte Felder (Agent-Befund).
2. **Die Tests fuer tote Knoepfe sind nur die halbe Rechnung.** Nach CLAUDE.md
   ("Rueckbau gehoert zum Verdikt") muss der Knopf-Zweig im Code mit. Tests
   allein loeschen laesst toten, ungesicherten Code stehen. Darum gehoert jede
   Loeschung unten in "Stufe 2" an einen Rueckbau-Entscheid.
3. **Verdichten statt loeschen** bei lebendem Code: rund 35 Spec-Parser-Tests in
   `net_mcts/tests.rs` mit gleichem Boilerplate werden ein Tabellentest; sechs
   Distinguisher-Eindeutigkeitstests werden einer (16 Konstanten); ein Test,
   der alle 43 `models/*.recipe.json` gegen den echten Parser prueft, ersetzt
   die Rezept-Daten-Pins.
4. **Quelltext-Pins** (Regex auf Quelltext, `tools/tests/source_parser.py`,
   woertliche Zeilen wie `assertIn('if loss_weighting != "fixed":...', text)`
   in `test_train_manifest_flags.py`) pruefen Zeilenform, nicht Verhalten. Nur
   die echten Invarianten behalten.
5. **Dreifach-Literal:** der Stolperdraht `"484772bf96fb"` steht in
   `test_chip_memory_cache_keys.py:29`, `test_supply_demand_cache_keys.py:27`,
   `test_window_cache_key_planes_ablation.py:60`; eine Stelle genuegt.

## Vorgehen in Stufen

**Stufe 1: ohne Entscheid, ohne Codeaenderung (sichere Treffer)**
- 5 uebersprungene Python-Tests, deren Kette geloescht ist (Commit `3e87761b`):
  3x `test_towers_value_arms.ChainDryRun`, `test_train_recipe.G2B35Recipe.
  test_chain_maps_arms_to_existing_classes`, `test_self_play_recipe...
  test_v34_draft_mirrors_the_v33_generation_flag_by_flag`.
- 2 `#[ignore]`-Tests in `entity_infer.rs`, die `g1-b18/b28/b37` laden; die
  Modelle liegen nicht mehr in `models/` (geprueft).
- Rust-`#[ignore]`-Sonden und `stack_draw_*`-Sonden im Self-Play (Agent: 4
  `#[ignore]`, ein Test ohne `assert!`).
- `ort_cuda_*`/`interleaved_*` hinter dem Feature `ort_cuda_probe` ohne Default
  (`Cargo.toml:46`): laufen im Hook nie.
- Doppeltes Literal (Punkt 5).

**Stufe 2: Rueckbau-Entscheid noetig (Nutzer)**
- Tuerme-Arm komplett: Python rund 107 Tests (`test_towers_followup_arms`,
  `test_entity_towers_net`, 54 von 70 in `test_towers_value_arms`), Rust 14 in
  `entity_infer.rs`, Fixture `towers_value_block_mini.onnx` (702 KB).
  **Kopplung:** `test_towers_followup_arms.py` liefert Helfer (`_net`,
  `_EpochRun`, `_states_equal`) an `test_policy_certainty`, `test_towers_value_arms`,
  `test_lr_start_fraction`, `test_param_head_shared`; erst auslagern.
  `ParametricMarginLogits` (`entity_towers_net.py:122`) bleibt (aktives Netz,
  `neural_net.py:1849`).
- `column_build.rs` (23 von 27; 4 bleiben, `features.rs:2071` braucht
  `cell_is_completable`), `provocation.rs` (18), `scoring.rs` (21), Round5-Messsonden.
- `net_mcts/tests.rs`: Denial/Stoerfenster (23), Wertungsplatten-/Ownership-
  Shaping (25) plus Value-Shrink (5), Moon-Nachsuche (10).
- Einmal-Sonden abgeschlossener Preregs: `value_decision_skew`,
  `search_decision_regret`, `value_tower_move_outcome` (geprueft: kein
  fremder Nutzer ausser Prereg/Doku). Werkzeug und Test zusammen archivieren,
  nicht nur den Test.
- `test_dagger_freeze` (Arm negativ, Rueckbau wartet laut Agent auf Nutzer,
  `PREREG_entity_net_tiling.md:1186-1192`), `test_file_row_weight`,
  `test_g3_training_knobs` (Prereg noch OFFEN).
- Examples: von 8 bleibt laut Agent nur `solver_input_cost_probe`;
  `rotation_divergence_910002_probe.rs` hatte 13 Commits seit 2026-10-01 und
  wird bei jeder Signaturaenderung mitgerissen (geprueft).

**Stufe 3: Verdichten (lebender Code)**
Tabellentests statt Einzelfaelle: `game` 45 zu 33, `scoring` 35 zu 14,
`features` 39 zu 25, `serialize` 23 zu 14, `test_trajectory_bootstrap` 47 zu
12, `test_tiling_module` 40 zu 8, `test_claude_play_board_hints` 35 zu 12,
`test_recipe_config` und andere (siehe Detail).

## Was NICHT angefasst werden darf (Agenten-Befund, teils nachgeprueft)

- Informationsmengen-/Perspektiv-Invarianten (Label-RNG-Trennung,
  Ausflug-Neumischung, Betrachter-Determinisierung): CLAUDE.md "Symmetrische
  Defekte sieht keine Arena".
- Regelkern (`board`, `dome`, `factory`, `execution`, `validation`) und die
  Paritaets-/Anker-Fixtures: `anchor_behaviour_v1` (Drafting) und `_v2`
  (Runde 5) sind zwei verschiedene Korpora, keine Doppelung (Agent-Befund).
- `mcts.rs` ist noch aktiv (`py.rs:1135` ruft `search_with_tree_variant`).
- `net_search_divergence`, `sims_information_check`, `swarm_move_agreement`
  stehen im Generationswechsel-Skill.

## Offene Widersprueche und echte Funde

- **Roter Test, echter Fund:** `test_runtime_block_fields` meldet
  `tools/probes/reachability_count_gap.py:121` (Block ohne `s_je_*`). Test
  bleibt; Sonde nachziehen oder archivieren.
- `PREREG_entity_g4_experiment_plan.md:47` sagt T4 "NICHT gebaut", aber
  `engine/py/policy_certainty.py` und sein Test existieren.
- `PREREG_async_search.md` Abschnitt 13 ("nie gemerged") gegen `net_batcher.rs`
  im Baum: klaeren, bevor dessen Tests fallen.
- `batch_prefetch.py` (9 Tests): ausser `train.py`, Sonde und Test kein Nutzer
  (Agent: auch kein Rezept/Kette).
- **Luecken statt Ueberschuss:** kein isolierter Test fuer
  `gumbel_final_root_action` (`gumbel.rs:641`); Teilbaum-Wiederverwendung nur
  mit Miss-Reason-Test.
- **Laufzeit:** 5 Tests fressen 262 von 464 Test-Sekunden (gebremst):
  `test_entity_role_ablation_probe.test_all` 75 s, `test_stats_exact`
  (wiederholt jeden McNemar-p) 63 s, `test_no_solver_inputs` 62 s,
  `test_correct_corpus_k1_k2` 30 s, `test_round_block_forms` 30 s. Beim
  Verdichten zuerst dort ansetzen; das Ziel "Python-Tests rund 85 s" aus dem
  Hook ist sonst nicht zu halten.
- Unter `.claude/worktrees/` liegen 6 weitere Arbeitsbaeume mit Testkopien;
  sie verfaelschen unspezifische Suchen (nicht Teil dieses Reviews).

## Stufe 1: umgesetzt am 2026-12-20

Entfernt:
- Python, 5 uebersprungene Tests samt ungenutzten Helfern
  (`ChainDryRun`, `test_chain_maps_arms_to_existing_classes`,
  `test_v34_draft_mirrors_the_v33_generation_flag_by_flag`, `V33_*`,
  `shell_command_args`, `PLACEHOLDER_OR_NEW`); das Literal `"484772bf96fb"`
  steht nur noch in `test_window_cache_key_planes_ablation.py`, die zwei
  Klon-Tests importieren es.
- Rust, 6 ignorierte oder kaputte Tests (`sync_only_repeatability_after_rng_split`,
  `run_net_vs_net_arena_hybrid_with_equal_models_matches_plain_arena`,
  `dice_tree_depth_report`, `tie_frequency_report`,
  `margin_native_matches_tract_on_real_nets`, `s0_reads_the_round_block_of_the_leaf`),
  die 3 `stack_draw_*`-Sondendateien (4 Tests) und die dadurch verwaisten
  Helfer (`MARGIN_TEST_NETS`, `state_in_round`, `report_dice_tree_means`,
  `DiceTreeShape`/`dice_tree_shape` in `net_mcts/chance.rs`, Hilfsfunktionen in
  `tau_tiebreak_tests.rs`).

Belege: die drei geaenderten Python-Dateien gruen (67, 20, 33 Tests), dazu die
zwei Cache-Key-Tests; `cargo test --release --no-run` kompiliert alle Ziele
(Beispiele, Benches) ohne neue Warnungen; gefilterter Rust-Lauf
(`tiebreak_side dome_dice stack_draw layer_norm`) 52 Tests gruen. Der volle
Rust-Lauf und die volle Python-Suite wurden NICHT wiederholt.

Bewusst NICHT in Stufe 1 (aus dem Plan genommen):
- `ort_cuda_*` (3 Tests hinter dem Cargo-Feature `ort_cuda_probe`): ohne das
  Feature nicht kompilierbar, also nicht pruefbar; haengen an Helfern im
  Testmodul und am Example `ort_cuda_batch_probe`.
- `interleaved_*` (2 Tests): beruehren `net_batcher.rs`, dessen Prereg
  (`PREREG_async_search.md` Abschnitt 13) dem Baum widerspricht; erst klaeren.

## Stufe 2: umgesetzt am 2026-12-20 (nur Tests, kein Produktionscode)

Entfernt wurden nur Tests geschlossener oder toter Arme (DELETE-Urteile der
`detail_*.md`, je Test per grep gegen Rezepte, Specs und Ketten nachgeprueft).
Listen der entfernten Namen: `stage2_*.txt` in diesem Ordner.

| Bereich | entfernt (n Tests) |
| --- | ---: |
| Python Tuerme-Arm (2 Dateien ganz, 1 teilweise) | 86 |
| Python uebrige tote Arme und Zeilenform-Pins (6 Dateien ganz, 35 teilweise) | 245 |
| Rust `net_mcts` | 120 |
| Rust Self-Play/Arena | 37 |
| Rust Netz/Solver/Envelope | 31 |
| Rust Regelkern (column_build, provocation, scoring, round5, serialize) | 78 |

Belege nach Stufe 2 (beide Laeufe GEBREMST: Cache-Bau und Training liefen nebenher):
- Rust `cargo test --release -- --test-threads=4`: 810 bestanden, 0 rot, 9
  ignoriert (vorher 1.058 / 0 / 27); alle Ziele (Examples, Benches)
  kompilieren ohne neue Warnungen.
- Python, volle Suite: 1.075 Tests, alle gruen, 140 s (vorher 1.406 Tests,
  259 s).
- `tools/check_conventions.py`: alle Regeln gruen; Prereg-Index unveraendert.

Nebenwirkungen, die nachgezogen wurden:
- `knob_registry::registered_non_dead_knobs_exist_in_code` schlug an, weil die
  gestrichenen Tests die einzigen Lesestellen von `MOSAIC_PLATTENKOPF_GAMES` und
  `_SIMS` waren: beide auf `Tot` gesetzt; die Lesestelle von
  `MOSAIC_SCORE_UTILITY_B` (`net_mcts/search_config.rs`) steht jetzt in einer
  Zeile (der Waechter erkennt nur einzeilige Lesestellen; keine
  Verhaltensaenderung). `docs/knobs.md` und `docs/tools_index.md` neu erzeugt.

Bewusst behalten, obwohl ein Bericht DELETE sagte (Agenten-Pruefung, je mit
Beleg in `stage2_*.txt`): `return_order_mode` 1 (in drei Specs gesetzt),
`single_pass_other_val`/`r5_net_solver` (aktiv), `leaf_sample_k` (in
`entity_g2_b28_calibration.recipe.json` gesetzt), Hv3-/Hv1-Tests,
`test_tiling_module.py` (Knopf in `entity_g3_d3.recipe.json` und fuenf
`entity_d3_*`-Ketten; Entscheid beim Nutzer), der parametrische Wert-Kopf
(`value_head_param logistic` im g3-Rezept), Wanduhr-Tests, `stage3_arena_*`.

Auslegungen, die der Nutzer kennen sollte: S1/S2-Tiling-Tests wurden als
geschlossen gewertet, obwohl Messspecs `g2-b16*` und `g2-b101..103*` die Knoepfe
noch setzen; die g2-Tuerme-Rezepte `entity_g2_b35`/`_b52` setzen
`margin_form_sigma` weiter.

### Was jetzt als Folgearbeit offen ist (nicht umgesetzt)
1. **Code-Rueckbau der toten Zweige** (Plan: `dead_arm_removal_plan.md`,
   Karten `removal_map_*.md`; noch nicht umgesetzt; Korrekturen: Tau-Tiebreak
   Q=2 lebt, `dagger_freeze`/`file_row_weight` sind seit `6b07a729` entfernt)
   (jetzt ungetestet): Spaltenbauer,
   Provocation, Wertungs-/Ownership-Shaping, Denial, Moon-Nachsuche,
   Value-Shrink, Asym-Vorzug, Tau-Tiebreak, Tuerme-Netz
   (`engine/py/entity_towers_net.py`, `tools/export_towers_onnx.py`), samt
   Fixture `towers_value_block_mini.onnx` (von keinem Test mehr gelesen).
2. (erledigt) Verweise auf geloeschte Testdateien sind nachgezogen.
3. **Einmal-Sonden** (Werkzeug und Test zusammen archivieren): `value_decision_skew`,
   `search_decision_regret`, `value_tower_move_outcome`, `two_pass_mechanism_probe`.
4. **Offene Entscheide**: `test_dagger_freeze`, `test_file_row_weight`,
   `test_g3_training_knobs`, `test_world_check_shadow_eval`, `net_batcher` samt
   `interleaved_*`, `ort_cuda_*`.
5. **Zwei Luecken** (`gumbel_final_root_action`, Teilbaum-Wiederverwendung); der
   vorgeschlagene Test "alle `models/*.recipe.json` gegen den echten Parser" ist
   noch nicht gebaut, die v34-/v35_probes2-Daten-Pins sind weg.

## Stufe 3: umgesetzt am 2026-12-20 (Verdichten, nur Tests)

Tests mit gleicher Pruefstruktur auf verschiedenen Eingaben sind in
Tabellentests aufgegangen (Python `subTest(case=...)`, Rust Fall-Array mit
Fallnamen in der Assert-Meldung); jede Eingabe und jede Erwartung steht weiter
als Zeile oder Block da. Ersatzlos weg sind nur belegte Tautologien oder
Tests, deren Eigenschaft ein bleibender Test mit denselben Eingaengen prueft.
Die Liste alt -> neu steht je Bereich in `stage3_py_guards.txt`,
`stage3_py_arms.txt`, `stage3_py_tools.txt`, `stage3_rust_core.txt`,
`stage3_rust_net_infra.txt`, `stage3_rust_net_mcts.txt`,
`stage3_rust_self_play.txt`.

Gemessen (nach Stufe 3, Einheit: Testfunktionen bzw. unittest-Faelle der ganzen
Suite, Laeufe GEBREMST durch Cache-Bau und Training nebenher):

- **Python:** 1.075 -> 734 Tests, davon 733 gruen, in 110 s (vorher 140 s). Der
  eine rote Test (`test_no_raw_corpus_readers`, Sonde `averaged_target_gap.py`)
  stammt aus einer fremden Aenderung und ist nicht Teil dieser Arbeit.
- **Rust:** 810 -> 601 bestanden, 0 rot, 9 ignoriert, 147 s Testlauf (vorher
  230 s); alle Ziele (Examples, Benches) kompilieren ohne neue Warnungen.

Bewusst NICHT verdichtet (Dauer-Invarianten und offene Entscheide): Perspektive,
Gumbel, Determinisierung, Budget, Paritaets- und Golden-Tests, `#[ignore]`-Messtests,
`ort_cuda_*`, `interleaved_*`, `net_batcher`, `test_tiling_module.py`,
Einmal-Sonden. Die Gruende je Datei stehen in den `stage3_*.txt`.
