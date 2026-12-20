# Relevanz-Review Rust-Tests: engine/src/self_play/**, stack_stop_tests.rs, py.rs, lib.rs

Stand 2026-12-19, rein statisch (nur Lesen, kein cargo, kein Testlauf). Nichts geaendert.
Grundmenge: alle `#[test]` in den genannten Dateien, n = 243 (Zaehlung per `grep -c "#[test]"` je Datei; `self_play.rs` selbst traegt 0, es bindet nur die Testmodule ein, `self_play.rs:1226-1257`).
Einheit: Anzahl Testfunktionen. "Soll-n" = Anzahl nach Bereinigung (KEEP + neuer zentraler Distinguisher-Test, s.u.).

**Kennzeichnung:** KEEP = bleibt unveraendert. MERGE = Testname faellt weg, die Zusicherung geht in einen KEEP-Test derselben Gruppe auf (kein Verlust an Abdeckung). DELETE = ersatzlos (toter/negativer Arm, Konstanten-Pin, Messbericht, tautologisch, durch anderen Test abgedeckt).
Alles, was nicht mit Datei:Zeile belegt ist, steht ausdruecklich als "(Annahme/ungeprueft)".

## 0. Summen

| | n Tests | Anteil |
|---|---|---|
| Gesamt | 243 | |
| KEEP | 128 | 53 % |
| MERGE (zusammenfassen) | 53 | 22 % |
| DELETE (ersatzlos) | 62 | 26 % |
| Soll-n nach Bereinigung | 128 + 1 neuer zentraler Distinguisher-Test = 129 | -47 % |

(KEEP + MERGE + DELETE = 128 + 53 + 62 = 243.)

## 1. Befunde, die ueber mehrere Dateien tragen

**B1. Wer ist ueberhaupt aktiv?** Pruefstellen: `models/entity_g3_generation.recipe.json:6-90` (Erzeugungs-Rezept der Aktivlinie), `models/g2-b90s1.spec.json`, `models/g3-b18s2.spec.json`, `docs/knobs.md`.
- AKTIV in der Entity-Erzeugung g3/g4 (Rezept `common`/Klassen): `tau_tiebreak_q: 2`, `tau_argmax_from_move: 1`, `return_order_random_p: 0.81`, `start_slot_random_p: 0.15`, `tie_mirror_p: 0.5`, `label_rng_split`, `excursion_reshuffle`, Klassen `deviate_prob 1.0` (Weg C), `excursion_prob 1.0` plus `excursion_kl_weight`, Klasse `s1-dice` (`dome_dice`, `dome_dice_last_round 1`, `place_eps 0.02`, `prior_temp 2.0`), `MOSAIC_RECORD_PLAYED_ACTION=1`, `MOSAIC_STACK_DRAW_RESEARCH=1`; `start_by_search: 1` und `tiling_value_select: 1` (S0) in der Spec (`g2-b90s1.spec.json`). g4-Plan uebernimmt die Erzeugungs-Arten aus g3 (`PREREG_entity_g4_experiment_plan.md:703-710`).
- DAgger (`label_model`): nur in 4 Rezepten (`entity_g3_dagger_r1*`); Verdikt "Runde 1 und volles Fenster negativ", `--label-*` "bleiben" (`PREREG_entity_net_tiling.md` par.4i-h-4; `docs/audit_entity_prereg_vs_code.md:250`).
- NICHT in einem einzigen Rezept/Chain gesetzt (grep ueber `models/*.recipe.json`, `tools/chains/*`): `MOSAIC_ACTION_TEMP` (0 Treffer), `MOSAIC_SPALTENBAU/PLATTENBAU`, `MOSAIC_ASYM_VORZUG` (0), `MOSAIC_START_SLOT_P0/P1`, `MOSAIC_START_TILE_RANDOM_P0/P1` (0), `MOSAIC_RETURN_ORDER_MODE` (0 Setzungen; die Treffer in `models/manifest_train_*.json` sind nur das Protokoll mit Wert 0), `tau_tiebreak_side` (nur `expect_engine_config: 0` und `models/v35_probes2.recipe.json:44-59`, das ist die v35-Sonde vor der Entity-Linie), `leaf_sample_k` (nur `entity_g2_b28_calibration.recipe.json:13`), `pcr_full_prob` (nur `entity_g2_b28_offset_cause.recipe.json:135`, Wert 0 = value_only).
- Prereg-Verdikte dazu (Zeile 1): `PREREG_dome_return_order` "TRAEGT nein ... Knopf bleibt, Default 0"; `PREREG_start_dome_choice` "Slot gleichwertig, (0,0) ist der beste, Platte/Rotation kein Hebel"; `PREREG_asymmetric_selfplay` "nicht mehr verfolgt (Projektabschluss 2026-10-09)"; `PREREG_asymmetric_curriculum` "kein Signal"; `PREREG_pcr` "Negativ"; `PREREG_stack_draw_reservation_rule` "Default AUS, Abnahme n=200 ohne Staerkeunterschied"; `PREREG_entity_value_metric_validation` "Abgeschlossen 2026-12-14" (Hauptnutzer der Blatt-Stichprobe).
- CLAUDE.md "Rueckbau gehoert zum Verdikt": fuer jeden DELETE-Block unten gilt, dass der Test nur zusammen mit dem Knopf-Zweig sinnvoll geht; steht der Knopf auf "bleibt per Nutzer-Entscheid" (return_order_mode, targeted_branching), bleibt je 1 Bestandsidentitaets-Test.

**B2. Distinguisher-Eindeutigkeit steht in 6 Tests mit je EIGENER, handgepflegter und unvollstaendiger Liste.**
- Konstanten (16, `grep "const [A-Z_]*DISTINGUISHER"`): `moon_order.rs:90`, `round_transition.rs:233`, `asym_preference.rs:82` (lokal), `deviate.rs:33`, `dome_dice.rs:7/9/11`, `excursion.rs:9`, `label_sampling.rs:49`, `leaf_sample.rs:8`, `return_order.rs:261/268`, `tau_tiebreak.rs:48`, `teacher.rs:214`, `tiling_variants.rs:336`, `tie_mirror.rs:56`.
- Tests: `label_seed_distinguisher_is_unique` (11 Vergleichswerte, `review_2026_09_26_tests.rs:27`), `leaf_sample_seed_distinguisher_is_unique` (15, :53), `teacher_seed_distinguisher_is_unique` (`dagger_teacher_tests.rs:188`), `dome_dice_distinguishers_are_unique` (`dome_dice_tests.rs:273`), `tiling_search_distinguisher_is_unique` (13, `s2_tiling_tests.rs:214`), dazu `excursion_seed_counters_do_not_collide` (`tests.rs:3549`, anderer Gegenstand: Zaehler im Ausflug-Strom).
- Jede Liste fehlt mindestens ein Paar der anderen (z.B. fehlt in der Label-Liste `TIEBREAK_SIDE`, `TEACHER`, `DOME_DICE_*`, `LEAF_SAMPLE`, `TILING_SEARCH`; zu pruefen per Diff der Listen, hier nur am Listeninhalt gelesen). Neue Konstante => 6 Listen nachpflegen oder stillschweigend nicht erfasst.
- **Empfehlung:** EIN Test `all_seed_distinguishers_are_pairwise_distinct` mit allen 16 Konstanten (paarweise via Sortieren + Duplikatsuche). Ersetzt 5 Tests (4 ersatzlos + `excursion_seed_counters...` bleibt separat). Netto -5 +1.

**B3. Ignorierte/berichtende Tests (4 Stueck, laufen nie im Standardlauf):** `dice_tree_depth_report` (`dome_dice_tests.rs:758`, "Messbericht ... nur auf Anweisung"), `tie_frequency_report` (`tau_tiebreak_tests.rs:236`), `sync_only_repeatability_after_rng_split` (`tests.rs:1855`, `#[ignore]`, haengt an lokalem Checkpoint), `run_net_vs_net_arena_hybrid_with_equal_models_matches_plain_arena` (`tests.rs:1947`, Ignore-Grund: "Praemisse falsch" -- der Test belegt selbst, dass er nicht gelten kann). Alle vier DELETE.

**B4. Messsonden als `#[test]`:** `stack_draw_depth_probe.rs`, `stack_draw_depth_columns.rs`, `stack_draw_reservation_check.rs` sind Sonden zu `PREREG_stack_draw_reservation_rule.md` (ENTSCHIEDEN, Default AUS). `depth_and_cost_of_active_version` (`stack_draw_reservation_check.rs:15`) hat KEINE `assert!` (nur println); `ziehtiefe_haengt_an_wertungsplatte_6...` (`stack_draw_depth_probe.rs:177-184`) haelt die Pathologie des Bestandsregimes fest und wuerde beim Umschalten des Defaults rot. Alle 4 DELETE (samt Hilfsfunktionen `ziehbereites_spiel`, `brett_vorbereiten`, `ziehtiefe`).

**B5. Datei-Abhaengigkeit beim Aufraeumen:** `sr5_tests.rs` und `tiling_config_step_tests.rs` rufen `super::s2_tiling_tests::tiling_state_with_choices()` (`sr5_tests.rs:143,159`, `tiling_config_step_tests.rs:33`). Beim Kuerzen von `s2_tiling_tests.rs` diesen Helfer (und `find_tiling_state`, `s2_tiling_tests.rs:22-55`) behalten oder nach `tiling_variants`-Testhelfer verschieben. Zwei Tests in `sr5_tests.rs` (`s0_first_legal_step_without_solver`, `s0_empty_set_escalates_and_picks_by_value`) testen S0, nicht SR5; S0 ist Standard (`g2-b90s1.spec.json`: `tiling_value_select: 1`; `PREREG_entity_net_tiling.md` Kopf "S0 ist Standard") -> falsch einsortiert, KEEP und umziehen nach `tiling_config_step_tests.rs`.

## 2. Tabelle je Datei/Gruppe

| Datei | n | KEEP | MERGE | DELETE | Soll-n | Urteil | Begruendung mit Pruefstelle |
|---|---|---|---|---|---|---|---|
| `self_play/tests.rs` (80) | 80 | 41 | 18 | 21 | 41 | REDUCE (Detail Abschnitt 3) | Aktivlinie traegt Weg C/B, Tau-Modus 2, Netz-Paritaet; Heuristik-Arme (ACTION_TEMP, Asym-Vorzug, Provokation, PCR) und 4 Wegwerf-/Ignore-Tests raus |
| `dagger_teacher_tests.rs` | 10 | 6 | 3 | 1 | 6 | REDUCE | Lehrer-Pfad bleibt (`--label-*` "bleiben", `audit_entity_prereg_vs_code.md:250`), aber 3 Detailtests gehen in Hauptinvariante auf, Distinguisher -> zentral |
| `dome_dice_tests.rs` | 23 | 15 | 5 | 3 | 15 | REDUCE | Klasse W ist in g3 Erzeugung (10 % der Partien, `entity_g3_generation.recipe.json` Klasse `s1-dice`; g4: "Wuerfel 4.000", `PREREG_entity_g4_experiment_plan.md:703`); 4 Quellenregel-Tests und 2 Temperatur-Tests je zusammenfassbar |
| `return_order_tests.rs` | 6 | 2 | 1 | 3 | 2 | REDUCE (Rest DELETE) | `return_order_mode` 1/2: Verdikt "traegt nein", in keinem Rezept gesetzt (Manifeste zeigen 0) |
| `return_order_random_tests.rs` | 11 | 5 | 6 | 0 | 5 | REDUCE | Knopf aktiv (`return_order_random_p: 0.81`), aber 11 Tests pruefen 5 Eigenschaften |
| `start_slot_tests.rs` | 24 | 10 | 3 | 11 | 10 | REDUCE | Aktiv: `start_slot_random_p` 0.15 + `start_by_search` 1; tot: erzwungener Slot P0/P1 und `START_TILE_RANDOM` (Stufe-0-Sonde, "Slot ist geschlossen") |
| `review_2026_09_26_tests.rs` | 11 | 5 | 3 | 3 | 5 | REDUCE | Datumsname ist Verdacht, bestaetigt nur zur Haelfte: Label-RNG-Trennung und Ausflug-Neumischung sind Dauer-Invarianten (aktiv: `label_rng_split`, `excursion_reshuffle` in Rezept), Distinguisher/Parser/Fallback-Detail nicht |
| `s1_tiling_tests.rs` | 3 | 1 | 0 | 2 | 1 | REDUCE | S1 "spielt schwaecher als S0" (`PREREG_entity_net_tiling.md:387`), "keine Voraussetzung von S4 mehr" (:576-586); in keiner aktuellen Spec (`tiling_policy` nur in `g2-b101..103*.spec.json`) |
| `s2_tiling_tests.rs` | 7 | 2 | 1 | 4 | 2 | REDUCE | S2: Sims-Stufe 8 gewaehlt (:430) aber "ZURUECKGESTELLT ... nur auf eigenes Wort" (:565-585); nur Messspecs `g2-b101-103` |
| `sr5_tests.rs` | 9 | 5 | 2 | 2 | 5 | REDUCE | SR5 gebaut, aber in keiner Spec (`round5_tiling_enumeration` 0 Treffer in `models/*.spec.json`), "runde 5 ist mir egal ... Arena entfaellt" (`PREREG_entity_net_tiling.md:918`); 2 der 9 Tests sind S0 (aktiv) |
| `tiling_config_step_tests.rs` | 2 | 2 | 0 | 0 | 2 | KEEP | S0-Paritaet GUI/Referee/Arena, Anlass Promotion g3-b18s2 (`tiling_config_step.rs`-Kopf) |
| `tau_tiebreak_tests.rs` | 4 | 0 | 0 | 4 | 0 | DELETE | `tau_tiebreak_side` nur noch als `expect 0`; Klasse "nicht mehr verfolgt"; 1 von 4 ist `#[ignore]`-Bericht (:236) |
| `state_exact_fields_tests.rs` | 4 | 2 | 1 | 1 | 2 | REDUCE | Pflichtfeld g3 (`PREREG_entity_g3_window.md:633`), aber `..._size_per_record` ist eine Messung (eprintln, `state_exact_fields_tests.rs:118-153`) |
| `stack_draw_depth_probe.rs`, `stack_draw_depth_columns.rs`, `stack_draw_reservation_check.rs` | 4 | 0 | 0 | 4 | 0 | DELETE | Sonden zu ENTSCHIEDENER Prereg, Default AUS, 1 Test ohne `assert!` |
| `stack_stop_tests.rs` | 19 | 14 | 3 | 2 | 14 | REDUCE | Informationsmengen/Perspektive (K2/K3/K4/K8): hoechster Wert im Projekt; nur Konstanten-Pin und 414er-Rueckfall raus |
| `py.rs` (`mod tests`) | 15 | 13 | 2 | 0 | 13 | KEEP (leicht) | GUI-/Binding-Validierung (Befunde 1-6), Regel-/Zustandsschutz |
| `lib.rs` | 11 | 5 | 5 | 1 | 5 | REDUCE | Vertragshash-Golden gewollt (`DESIGN_conventions_as_checks.md` A2); 8 weitere Tests sind Bindungs-Tests fuer Sonden (`tools/probes/*`) |
| `self_play.rs` | 0 | | | | 0 | n.a. | nur `mod`-Einbindung (:1226-1257), kein `#[test]` |
| **Summe** | **243** | **128** | **53** | **62** | **128 (+1)** | | |

## 3. Detail je Gruppe, mit Namen

### 3.1 `self_play/tests.rs` (80 -> 41)

Quelle der Zeilen: `tests.rs`, Funktionskopf je Test (Zeile der `fn`).

**A. Rollout/Buchhaltung**
- KEEP `tile_color_accounting_invariant_holds_throughout_random_games` (L64, Regeltreue: 13 Steine je Farbe immer exakt).
- DELETE `rollout_repetitions_actually_diverge_in_bag_and_dome_order` (L149): "Diagnose (Nutzer-Anstoss)", der Test mischt Beutel und Stapel SELBST (`g.state.bag.tiles.shuffle`, `determinize_dome_pool`, L180-182) und prueft dann, dass das Ergebnis verschieden ist -- belegt den Testaufbau, nicht Produktionscode (Stoerfall-Beleg "Weg 1" Heuristik-MCTS).

**B. Stapelzug-Aufloeser** (`resolve_and_apply_stack_draw`; im Netzpfad mit Policy-Breite >= 414 ersetzt vom Knoten-Tor, `docs/knobs.md` `MOSAIC_STACK_DRAW_RESEARCH`)
- KEEP `resolve_and_apply_stack_draw_produces_valid_placement` (L227), `stack_move_is_decided_by_the_loop_with_the_gate` (L303), `loop_ownership_ignores_return_order_mode_and_the_randomizer` (L371).
- DELETE `stack_move_stays_with_the_resolver_without_the_gate` (L277: der Doc-Kommentar sagt selbst, es sei "Zeile fuer Zeile das Verhalten", das L227 festschreibt), `resolve_and_apply_stack_draw_finds_high_value_tile_when_worthwhile` (L398: "hier kuenstlich uebertrieben ... reine Mechanismus-Pruefung").

**C.** KEEP `unified_loop_starts_from_seeded_state_and_terminates` (L446; Seeding-Einstieg `seed_positions_path` ist weiter Teil der API, `lib.rs:517`).

**D. Abbruch-/Fertig-Vertrag** (11 -> 5)
- KEEP `step_limit_aborts_deterministically_and_marks_incomplete` (L597), `selfplay_records_carry_abort_reason_only_when_aborted` (L645), `flag01_parser_is_uniform` (L707), `completion_fields_follow_the_contract` (L740), `watchdog_reports_done_panic_and_timeout_separately` (L764).
- MERGE: `hang_alarm_marks_incomplete` (L609) -> L597, `game_loop_abort_prefers_step_limit` (L729) -> L740, `selfplay_abort_counts_summary_only_when_something_aborted` (L791) -> L645.
- DELETE: `summary_marks_regular_game_completed` (L582, Regelfall, durch L740/L935 mitgeprueft), `stage3_arena_marks_aborted_games_incomplete` (L621; Stufe-3-Negamax-Arena `tools/arena.py:501 run_stage3_vs_stage1`, in keinem Entity-Rezept/Chain, **Annahme: Arm ruht, nicht geprueft ob Prereg abgeschlossen**), `arena_hang_alarm_is_generous` (L755: Konstanten-Pin "1.800 s statt 180 s").

**E. Heuristik-Pfad (Anker-Treiber, `self_play.py --mode mcts`; `hv1` einzig spielbare Variante laut `self_play.py:541-560`)** (8 -> 5)
- KEEP `run_self_play_returns_valid_json` (L935), `run_self_play_writes_per_game_progress_and_heartbeat` (L947), `arena_match_produces_results` (L985), `no_tiling_deadlock_across_seeds` (L1029), `action_to_id_direct_matches_json_path_across_random_games` (L1079).
- MERGE `play_one_game_terminates_with_records` (L875) -> L935/L1029.
- DELETE `hv3_reaches_the_recording_self_play_path` (L811: Einmal-Abnahme des Variantendurchreichens; aktuelle Specs fuehren `"heuristik_variante": "hv1"`, `g2-b90s1.spec.json`; **Hv3-Verbraucher sonst nicht gesucht, Annahme**), `hv1_self_play_is_unchanged_by_the_variant_parameter` (L859: vergleicht zwei Hv1-Laeufe mit demselben Seed, belegt nur Determinismus, nicht "unveraendert"; die Ankerzusage traegt `/mosaic-anchor-invariance` und die Golden Probe).

**F. Netz-Pfad/Arena**
- KEEP `self_play_records_stop_and_choice_with_gate` (L1212), `net_parity_hash_matches_champion_fixture` (L1473, Pflicht-Golden), `run_net_vs_net_arena_seeds_deterministically_like_run_net_arena_match` (L1559), `run_net_arena_match_with_explicit_seeds_predicts_scoring_tiles` (L1606), `shadow_search_volume_does_not_shift_factory_supply_stream` (L1723; Determinismus bei gleichem Seed, `PREREG_search_rng_split`).
- DELETE `sync_only_repeatability_after_rng_split` (L1855, `#[ignore]`), `run_net_vs_net_arena_hybrid_with_equal_models_matches_plain_arena` (L1947, `#[ignore = "Praemisse falsch ..."]`).

**G. PCR** (5 -> 2; `PREREG_pcr` Negativ, `PREREG_pcr_mild` verfehlt; einziger Verbraucher `pcr_full_prob 0` = value_only in `entity_g2_b28_offset_cause.recipe.json:135`)
- KEEP `pcr_decide_full_extremes_are_deterministic_over_many_draws` (L2027), `pcr_full_prob_gates_policy_target_valid_and_stays_off_by_default` (L2074).
- MERGE `pcr_decide_full_none_when_pcr_off_and_consumes_no_rng` (L2001), `pcr_decide_full_single_action_is_always_full_without_rng_draw` (L2015) -> L2027.
- DELETE `pcr_decide_full_matches_target_probability_over_many_draws` (L2039; Statistik eines negativ entschiedenen Arms).

**H. root_child_q** (2 -> 1): KEEP `root_child_q_present_for_real_decisions_absent_for_shortcuts_and_tiling` (L2237); MERGE `root_child_q_field_respects_override_and_empty_input` (L2194; haengt an einer test-only Override-Infrastruktur).

**I. tau-Zugwahl** (4 -> 2): KEEP `tau_tiebreak_mode1_breaks_visit_ties_by_q` (L2335), `tau_tiebreak_mode2_picks_best_q_among_survivors` (L2355; Modus 2 ist aktiv, `tau_tiebreak_q: 2`); MERGE `argmax_index_picks_largest_entry` (L2315) -> L2335; DELETE `tau_argmax_from_move_defaults_to_off_regardless_of_move_number` (L2405: Default-Pin; die Kette setzt den Knopf, `tau_argmax_from_move: 1`).

**J. action_temp** (6 -> 1; `MOSAIC_ACTION_TEMP` in keinem Rezept, ENTSCHIEDEN `PREREG_v25_window par.14`): KEEP `action_temp_for_matches_heuristic_staircase` (L2427, Stufenkanten der Heuristik-Defaultstaffel); DELETE `action_temp_off_keeps_raw_visit_weights` (L2442), `action_temp_on_sharpens_toward_most_visited_move` (L2466), `action_temp_env_parsing_falls_back_to_off` (L2491), `action_temp_smooth_interpolates_between_registered_anchors` (L2510), `action_temp_smooth_explores_more_than_staircase_where_mass_is` (L2537).

**K. Provokation** (2 -> 1; `PREREG_provocation` "Protokoll", keine Entity-Setzung): KEEP `provocation_default_off_is_always_a_superset_over_seeds_and_rounds` (L2566); DELETE `provocation_with_knob_set_reaches_final_phase_without_deadlock` (L2630).

**L. Asym-Vorzug** (3 -> 0; `PREREG_asymmetric_curriculum` "kein Signal", `MOSAIC_ASYM_VORZUG` 0 Setzungen): DELETE `asym_preference_active_defaults_to_off` (L2694), `asym_preference_side_is_deterministic_and_approaches_50_50` (L2708), `asym_preference_side_50_50_over_derived_game_seeds` (L2734). (Den lokalen Wert `0xA5A5...` in der zentralen Distinguisher-Liste weiter fuehren, solange `asym_preference.rs:82` existiert.)

**M. Weg C / Abweichung** (12 -> 7; aktiv, 11.000 von 20.000 g3-Partien, aber Nutzen nirgends gemessen: `PREREG_entity_deviation_excursion_benefit` OFFEN, "Nutzen nirgends gemessen")
- KEEP `deviation_is_off_by_default_and_draws_no_random_number` (L2762), `deviation_site_is_deterministic_per_game_seed_and_spreads` (L2824), `deviation_round_follows_the_measured_round_mass` (L2853), `deviate_env_sanitizers_reject_nonsense_and_keep_valid_values` (L2965), `deviation_candidates_are_drawn_from_the_legal_actions` (L2985), `deviation_best_action_plays_a_legal_action_and_is_reproducible` (L3047), `deviation_best_action_never_returns_the_excluded_search_move` (L3125).
- MERGE `both_deviation_paths_are_structurally_inert_when_off` (L2790) -> L2762; `deviation_index_in_round_is_geometric_with_the_round_rate` (L2880), `deviation_round_never_draws_round_five` (L2913), `deviation_site_rate_matches_the_knob` (L2941) -> L2853 (ein Verteilungstest mit 3 Auswertungen); `deviation_best_action_is_none_when_the_exclusion_empties_the_pool` (L3164) -> L3125.

**N. Ausflug / KL-Gewicht** (12 -> 7)
- KEEP `excursion_is_off_by_default_and_gate_draws_no_random_number` (L3208), `reservoir_step_is_uniform_at_equal_weights` (L3229), `excursion_kl_weight_off_reproduces_the_legacy_weight_bit_for_bit` (L3301), `policy_kl_is_zero_for_identical_and_matches_a_hand_value` (L3337), `branch_kl_is_stamped_only_on_the_first_record_and_only_when_set` (L3426), `excursion_deviates_once_at_its_first_move_and_then_plays_argmax` (L3494), `excursion_seed_counters_do_not_collide` (L3549).
- MERGE `round_profile_excludes_round5_from_the_reservoir` (L3266) -> L3229; `excursion_kl_weight_on_is_profile_times_kl` (L3396) -> L3301; `policy_kl_by_id_groups_by_action_id_and_rejects_mismatched_pairs` (L3365) -> L3337; `deviation_field_marks_before_at_and_after` (L3446), `stamp_excursion_branch_hits_every_record` (L3465) -> L3426.
- Hinweis: `excursion_kl_weight` steht im g3-Rezept (Klasse `s1-excursion`), PREREG_targeted_branching sagt aber "Linie abgeschlossen; Knopf bleibt nur per Nutzer-Entscheid". Bleibt der Knopf nicht, entfallen L3301/3337/3426 zusammen mit ihm (3 weitere Tests).

### 3.2 `dagger_teacher_tests.rs` (10 -> 6)
- KEEP `teacher_does_not_change_the_game` (:92), `deferred_teacher_labels_equal_inline_labels` (:135), `teacher_policies_are_distributions_over_the_record_mask` (:165), `teacher_conflicts_and_width_check` (:212), `record_played_action_off_is_byte_identical_and_on_is_additive` (:261; `MOSAIC_RECORD_PLAYED_ACTION=1` in 10 von 41 Rezepten), `teacher_action_is_the_teacher_search_choice` (:345).
- MERGE `record_played_action_on_marks_drafting_records_with_mask_actions` (:303) -> :261, `teacher_label_without_decision_has_no_chosen` (:414) -> :345, `teacher_label_replaces_root_margin_fields` (:436) -> :92.
- DELETE `teacher_seed_distinguisher_is_unique` (:188) -> zentraler Test (B2).

### 3.3 `dome_dice_tests.rs` (23 -> 15)
- KEEP `dome_dice_knob_parsers`, `dice_phase_round_rule`, `dice_source_is_uniform_over_display_slots_and_stack_top`, `dice_stack_draw_takes_the_top_plate_for_one_point`, `deviation_choosing_plate_triggers_dice`, `dome_dice_side_balance`, `place_eps_candidates_window`, `tempered_weights_interpolate_between_argmax_and_uniform`, `dome_dice_roll_is_reproducible_per_index`, `forced_dome_move_writes_no_records_and_stamps_fields`, `opening_dice_only_in_round_one`, `forced_pin_steps_apply_exactly_like_apply_drafting`, `root_choice_of_the_plate_edge_triggers_the_real_dice`, `side_search_configs_give_every_search_of_a_w_game_the_dice_side`, `deviation_pool_collapses_plate_actions` (15).
- MERGE `dice_source_falls_back_when_display_or_stack_empty`, `dice_source_none_when_both_empty`, `round_four_single_stack_plate` -> `dice_source_is_uniform...`; `tempered_source_weights_sum_priors_per_plate` -> `tempered_weights...`; `single_slot_skips_the_search` -> `dice_stack_draw_takes_the_top_plate...`.
- DELETE `dome_dice_distinguishers_are_unique` (-> zentral), `dice_off_is_byte_identical` (:525; der Doc-Kommentar :521-523 verweist selbst auf `net_parity_hash_matches_champion_fixture` als Abdeckung desselben), `dice_tree_depth_report` (:759, `#[ignore]`).
- Randbemerkung (Annahme, ungeprueft): `dome_dice_last_round` ist im g3-Rezept 1; Runden 2-4-Pfad (`dice_phase_round_rule` mit `Some(4)`) bleibt als Bestand getestet, das kostet nichts.

### 3.4 `return_order_tests.rs` (6 -> 2) und `return_order_random_tests.rs` (11 -> 5)
- `return_order_tests.rs`: KEEP `mode_zero_returns_the_draw_order` (:84, Bitidentitaetszusage), `mode_two_puts_the_matching_tile_on_top` (:115); MERGE `tile_score_counts_special_wild_and_matching_rows` (:148) -> :115; DELETE `order_permutations_counts_and_starts_with_the_draw_order` (:43), `best_scored_index_prefers_the_first_candidate_on_a_tie` (:65), `mode_one_without_a_net_falls_back_to_the_draw_order` (:162) -- das alles ist Modus 1 (netzbewertet, "TRAEGT nein: 74:76", `PREREG_dome_return_order`; kein Rezept setzt den Modus).
- `return_order_random_tests.rs`: KEEP `p_zero_and_short_rests_draw_no_random_number` (:44), `p_one_shuffles_the_whole_rest_without_a_cap` (:76), `two_rest_tiles_are_never_shuffled_but_three_are` (:180), `the_record_field_is_additive_and_keeps_the_policy_target` (:302), `the_carrier_reaches_the_applied_return_order` (:326). MERGE `return_order_random_p_accepts_only_probabilities` (:22) + `return_order_random_p_is_off_by_default` (:34) -> :44; `the_same_seed_repeats_and_different_seeds_spread` (:109) -> :76; `no_carrier_and_p_zero_leave_everything_alone` (:151) -> :44; `round_five_is_never_shuffled_and_rounds_one_to_four_are_equal` (:219) + `round_five_draws_no_random_number` (:273) -> :180.

### 3.5 `start_slot_tests.rs` (24 -> 10)
- KEEP (aktiv: `start_slot_random_p` 0.15, `start_by_search` 1): `start_slot_random_p_accepts_only_probabilities` (:125, nimmt :136 auf), `p_zero_consumes_no_random_number` (:148), `p_one_always_draws_a_free_slot_and_covers_the_grid` (:170, nimmt :194 auf), `a_randomized_start_placement_marks_its_record` (:215), `a_forced_slot_places_the_start_tile_in_that_slot` (:32; Kern von `choose_start_placement_with_slot`, den die Streuung benutzt), `start_placement_search_seed_steps_are_zero_then_one` (:361), `searched_start_placement_is_a_legal_candidate` (:410), `searched_start_record_carries_the_contract_fields` (:453, nimmt :326 auf), `the_start_search_leaves_the_game_rng_untouched` (:516), `start_records_belong_to_the_placing_player` (:288; Perspektive der Ego-Sicht).
- MERGE `start_slot_random_p_is_off_by_default` (:136), `the_draw_stays_inside_the_given_free_slots` (:194), `start_by_search_off_yields_no_search_params` (:326).
- DELETE (toter Zweig, "Stufe 0 ... Slot ist geschlossen", `docs/knobs.md` `MOSAIC_START_SLOT_P0/_TILE_RANDOM_P0`; in keinem Rezept/Chain): `parse_start_slot_maps_index_to_row_and_column` (:15), `parse_start_slot_rejects_out_of_range_and_garbage` (:23), `without_the_knob_the_choice_is_the_legacy_choice` (:50), `a_forced_slot_keeps_the_hand_rule_scoring` (:78), `an_occupied_forced_slot_falls_back_to_the_legacy_choice` (:101), `parse_start_tile_random_accepts_only_zero_and_one` (:566), `start_tile_random_is_off_by_default` (:578), `unset_knob_keeps_the_legacy_choice_and_draws_nothing` (:588), `a_random_start_tile_stays_inside_the_given_slot` (:614), `the_random_start_tile_covers_every_candidate_of_the_slot` (:638), `an_empty_candidate_selection_draws_nothing` (:672).

### 3.6 `review_2026_09_26_tests.rs` (11 -> 5)
Datumsname = Befund-Sammlung der Code-Review-Nachpruefung (#13/#14/#16, Kopf :1-5). Urteil je Befund:
- #13 (Label-RNG-Trennung): KEEP `label_streams_are_separate_and_reproducible` (:156), `label_split_makes_game_rng_independent_of_label_deadline` (:182; Dauer-Invariante Determinismus, inklusive Gegenprobe; Knopf `label_rng_split` steht im Rezept); DELETE `label_seed_distinguisher_is_unique` (:26).
- #14 (Ausflug-Neumischung, Informationsmenge): KEEP `excursion_reshuffle_keeps_public_and_own_knowledge` (:245, einer der wertvollsten Informationsmengen-Tests im Baum; `excursion_reshuffle` im Rezept); MERGE `excursion_reshuffle_is_deterministic_per_seed` (:310).
- #16 (Heuristik-Rueckfall-Feld): KEEP `heuristic_decision_flags_only_the_fallback` (:339); MERGE `fallback_field_only_when_fired` (:328), `default_records_carry_no_fallback_field` (:369).
- Blatt-Stichprobe: KEEP `leaf_sampler_does_not_change_main_game_records` (:100); DELETE `leaf_sample_seed_distinguisher_is_unique` (:52), `leaf_sample_k_parses_and_defaults_off` (:80). (`PREREG_entity_value_metric_validation` ENTSCHIEDEN/abgeschlossen; einziger Verbraucher ein Kalibrierlauf. Wird der Arm zurueckgebaut: auch den KEEP.)

### 3.7 Netz-Tiling-Block: `s1_tiling_tests.rs` (3 -> 1), `s2_tiling_tests.rs` (7 -> 2), `sr5_tests.rs` (9 -> 5), `tiling_config_step_tests.rs` (2 -> 2)
Verdikt-Lage aus `PREREG_entity_net_tiling.md` (Kopf OFFEN): S1 schwaecher als S0 (:387); "S1, S2, S3 sind KEINE Voraussetzung von S4 mehr" (:576-586); S2-Sims-Stufe 8 gewaehlt (:430), aber S2 "ZURUECKGESTELLT", laeuft nur auf eigenes Wort (:565-585); SR5 gebaut 2026-12-14 (:634), "runde 5 ist mir egal ... die Arena von SR5 entfaellt" (:918); S0 Standard. In den Spec-Dateien: `tiling_policy`/`tiling_search_sims` nur in `g2-b101..103s1/s2.spec.json` (Messspecs), `round5_tiling_enumeration` nirgends (grep `models/*.spec.json`: 0 Treffer).
- `s1_tiling_tests.rs`: KEEP `argmax_tiling_cell_picks_only_legal_cells` (:13, Korrektheit: nie eine illegale Zelle); DELETE `s1_is_off_without_field_round5_or_narrow_net` (:40), `tiling_s1_line_format` (:72; Logzeile wird nur von `tools/probes/tiling_s0_from_arena.py` gelesen).
- `s2_tiling_tests.rs`: KEEP `s2_search_picks_legal_cell_with_normalized_target_and_is_deterministic` (:62), `s2_field_on_narrow_net_keeps_records_bit_identical` (:167, "Default aus heisst bitgleich"); MERGE `s2_search_edge_cases` (:94); DELETE `s2_apply_step_and_tiling_choice_field` (:116), `s2_is_off_without_field_round5_or_narrow_net` (:151), `tiling_s2_line_format` (:199), `tiling_search_distinguisher_is_unique` (:213, -> zentral). Helfer `tiling_state_with_choices` BLEIBT (B5).
- `sr5_tests.rs`: KEEP `sr5_plays_first_step_of_highest_final_score_completion` (:51), `sr5_off_is_stock_behaviour` (:76), `sr5_adaptive_escalates_until_complete` (:125), `s0_first_legal_step_without_solver` (:142), `s0_empty_set_escalates_and_picks_by_value` (:158) (die letzten zwei = S0, umziehen); MERGE `sr5_adaptive_no_escalation_when_base_suffices` (:112), `sr5_adaptive_stops_at_max_escalations` (:172) -> :125; DELETE `sr5_does_not_act_before_round_5` (:90), `tiling_r5_line_format` (:98).
- `tiling_config_step_tests.rs`: KEEP beide (`s0_gate_needs_net_field_and_round_1_to_4`, `s0_step_equals_arena_value_select_step`): S0 ist Standard, der Test schuetzt genau den Vorfall "GUI spielte anderes Tiling als gemessen" (Dateikopf `tiling_config_step.rs`).
- Wenn der Nutzer S1/S2/SR5 per Verdikt zurueckbauen will: dann auch die verbleibenden s1 (1), s2 (2), sr5-SR5 (3) = 6 Tests mit dem Code.

### 3.8 `tau_tiebreak_tests.rs` (4 -> 0)
DELETE `tiebreak_side_is_balanced_reproducible_and_off_by_default` (:21), `tiebreak_side_configs_assign_mode_to_one_side_only` (:40), `tiebreak_side_conflicts_are_rejected` (:60), `tie_frequency_report` (:237, `#[ignore]`). Begruendung: `tau_tiebreak_side` nur in der v35-Sonde `models/v35_probes2.recipe.json:44-59` auf 1, in der Entity-Erzeugung immer 0 (`entity_g3_generation.recipe.json:36,57,93` als `expect_engine_config`); Verdikt "asymmetrisches Self-Play nicht mehr verfolgt". Der AKTIVE Teil (Modus 2) ist in `tests.rs` L2335/L2355 abgedeckt. (Code `tiebreak_side*` in `tau_tiebreak.rs` und die Konfliktpruefung in `run_net_self_play` waeren dann Rueckbau-Kandidaten, nicht Teil dieses Auftrags.)

### 3.9 `state_exact_fields_tests.rs` (4 -> 2)
KEEP `record_union_restores_the_exact_state` (:53), `tiling_record_union_equals_exact_json_of_the_pre_state` (:99); MERGE `record_field_has_no_log_exact` (:85); DELETE `state_exact_fields_size_per_record` (:118, Groessenmessung per eprintln, einzige Zusicherung `!acc.is_empty()`). Feld ist Pflichtfeld der g3-Records (`PREREG_entity_g3_window.md:633`).

### 3.10 `stack_draw_*` (4 -> 0)
siehe B4. DELETE `spaltenfuellstand_gegen_festes_spezialfeld_defizit`, `spaltenbau_beendet_die_tiefen_ziehungen_von_selbst` (`stack_draw_depth_columns.rs:98,124`), `ziehtiefe_haengt_an_wertungsplatte_6_und_am_brettniveau` (`stack_draw_depth_probe.rs:134`), `depth_and_cost_of_active_version` (`stack_draw_reservation_check.rs:15`).

### 3.11 `stack_stop_tests.rs` (19 -> 14)
Informationsmengen-Block (verdeckte Vorderseiten, fremde Rueckgabebloecke, Sicht je Spieler): Perspektive/Informationsmengen sind genau die Klasse, die CLAUDE.md "Symmetrische Defekte sieht keine Arena" als nicht-ersetzbar benennt -> hoechste Prioritaet, KEEP.
- MERGE (3 Namen fallen weg): `known_twin_differs_before_stop` (:181) -> `twin_states_differing_in_hidden_drawn_plate_look_alike_before_stop` (:132); `view_dome_pool_view_follows_the_viewer` (:763) und `view_hides_unrevealed_bonus_chips` (:790) -> `view_of_non_drafter_hides_drawn_plates_even_after_stop` (:730). `view_start_placement_moves_belong_to_the_placing_player` (:819) bleibt KEEP (eigene Perspektiv-Aussage, gehoert zu den 14).
- DELETE `extended_nodes_threshold_is_frozen_at_414` (:542; Konstanten-Pin `EXTENDED_NODES_MIN_POLICY_WIDTH == 414` und `NUM_ACTIONS == 467`; die Aktionszahl pinnt schon `contract_hash_matches_pinned_literal`, `lib.rs:3692`), `virtual_stop_logit_equals_old_choice_mass` (:508; Rueckfall fuer 414er-Netze. **Annahme, ungeprueft:** kein 414er-Netz mehr im Einsatz -- `models/frozen_champions` enthaelt nur g3-b18s2, v35-b16, v35-b16_prewega; Breite von v35-b16 nicht nachgemessen, Tessa gilt als "415er" laut `s2_tiling_tests.rs:3`. Vor dem Streichen Netzbreiten pruefen).

### 3.12 `py.rs` (15 -> 13)
Binding-Validierung der GUI-/Referee-Schnittstelle (Befunde 1-6 des Audits), Zustandsschutz, kein Messbezug. MERGE `apply_dome_stack_choose_invalid_rotation_leaves_state_untouched` (:1610) -> :1595, `select_scoring_is_rejected_after_the_game_has_started` (:1585) -> :1561. Rest KEEP, darunter `debug_endpoints_leave_game_rng_untouched` (:1753, Determinismus), `resample_hidden_keeps_multisets_and_top_type` (:1977, Informationsmenge), `from_state_json_exact_restores_the_exact_state` (:1961).

### 3.13 `lib.rs` (11 -> 5)
- `contract_stamp_tests`: KEEP `contract_hash_matches_pinned_literal` (:3692; gewollter Golden-Waechter laut `DESIGN_conventions_as_checks.md` A2, KEIN "Konstanten-Pin im schlechten Sinn"), `engine_config_json_exposes_matching_contract_hash` (:3718); DELETE `contract_canonical_string_reflects_current_constants` (:3706, Doc-Kommentar: "nicht Teil der eigentlichen Pruefung, sondern Dokumentation").
- `stone_move_outcomes_tests` (Verbraucher `tools/probes/target_audit.py`): KEEP `known_board_on_state` (:3803); MERGE `known_board_through_record_json` (:3813), `non_drafting_state_yields_empty_list` (:3823).
- Sonden-Bindungen (Verbraucher `tools/probes/round5_enumeration_probe.py`, `tiling_choice_compare.py`, `tiling_module_fidelity.py`): KEEP `compare_reports_both_ways_and_the_big_budget` (:3864), `s0_compare_schema_without_nets` (:3967); MERGE `compare_rejects_other_phases_rounds_and_bad_arguments` (:3886), `s0_compare_rejects_bad_json_and_wrong_phase_or_round` (:3937), `completion_states_binding_rejects_bad_input_and_returns_items` (:3952). Sind die Sonden abgeschlossen (SR5-Schritt 1 und D3-Modul-Verdikt "ersetzt den Loeser nicht", `PREREG_entity_net_tiling.md:1662`), koennen auch die zwei KEEP-Tests gehen (Annahme: Sonden-Status nicht einzeln geprueft).

## 4. Liste konkreter Testnamen zum Streichen

### 4.1 DELETE (62)
tests.rs (21): `rollout_repetitions_actually_diverge_in_bag_and_dome_order`, `stack_move_stays_with_the_resolver_without_the_gate`, `resolve_and_apply_stack_draw_finds_high_value_tile_when_worthwhile`, `summary_marks_regular_game_completed`, `stage3_arena_marks_aborted_games_incomplete`, `arena_hang_alarm_is_generous`, `hv3_reaches_the_recording_self_play_path`, `hv1_self_play_is_unchanged_by_the_variant_parameter`, `sync_only_repeatability_after_rng_split`, `run_net_vs_net_arena_hybrid_with_equal_models_matches_plain_arena`, `pcr_decide_full_matches_target_probability_over_many_draws`, `tau_argmax_from_move_defaults_to_off_regardless_of_move_number`, `action_temp_off_keeps_raw_visit_weights`, `action_temp_on_sharpens_toward_most_visited_move`, `action_temp_env_parsing_falls_back_to_off`, `action_temp_smooth_interpolates_between_registered_anchors`, `action_temp_smooth_explores_more_than_staircase_where_mass_is`, `provocation_with_knob_set_reaches_final_phase_without_deadlock`, `asym_preference_active_defaults_to_off`, `asym_preference_side_is_deterministic_and_approaches_50_50`, `asym_preference_side_50_50_over_derived_game_seeds`.
dagger (1): `teacher_seed_distinguisher_is_unique`.
dome_dice (3): `dome_dice_distinguishers_are_unique`, `dice_off_is_byte_identical`, `dice_tree_depth_report`.
return_order (3): `order_permutations_counts_and_starts_with_the_draw_order`, `best_scored_index_prefers_the_first_candidate_on_a_tie`, `mode_one_without_a_net_falls_back_to_the_draw_order`.
start_slot (11): `parse_start_slot_maps_index_to_row_and_column`, `parse_start_slot_rejects_out_of_range_and_garbage`, `without_the_knob_the_choice_is_the_legacy_choice`, `a_forced_slot_keeps_the_hand_rule_scoring`, `an_occupied_forced_slot_falls_back_to_the_legacy_choice`, `parse_start_tile_random_accepts_only_zero_and_one`, `start_tile_random_is_off_by_default`, `unset_knob_keeps_the_legacy_choice_and_draws_nothing`, `a_random_start_tile_stays_inside_the_given_slot`, `the_random_start_tile_covers_every_candidate_of_the_slot`, `an_empty_candidate_selection_draws_nothing`.
review (3): `label_seed_distinguisher_is_unique`, `leaf_sample_seed_distinguisher_is_unique`, `leaf_sample_k_parses_and_defaults_off`.
s1 (2): `s1_is_off_without_field_round5_or_narrow_net`, `tiling_s1_line_format`.
s2 (4): `s2_apply_step_and_tiling_choice_field`, `s2_is_off_without_field_round5_or_narrow_net`, `tiling_s2_line_format`, `tiling_search_distinguisher_is_unique`.
sr5 (2): `sr5_does_not_act_before_round_5`, `tiling_r5_line_format`.
tau_tiebreak (4): `tiebreak_side_is_balanced_reproducible_and_off_by_default`, `tiebreak_side_configs_assign_mode_to_one_side_only`, `tiebreak_side_conflicts_are_rejected`, `tie_frequency_report`.
state_exact (1): `state_exact_fields_size_per_record`.
stack_draw (4): `spaltenfuellstand_gegen_festes_spezialfeld_defizit`, `spaltenbau_beendet_die_tiefen_ziehungen_von_selbst`, `ziehtiefe_haengt_an_wertungsplatte_6_und_am_brettniveau`, `depth_and_cost_of_active_version`.
stack_stop (2): `extended_nodes_threshold_is_frozen_at_414`, `virtual_stop_logit_equals_old_choice_mass` (letzterer unter der Annahme "kein 414er-Netz mehr", vorher pruefen).
lib (1): `contract_canonical_string_reflects_current_constants`.

### 4.2 MERGE-away (53) -- Zusicherung in den genannten KEEP-Test verschieben
tests.rs (18): `hang_alarm_marks_incomplete`, `game_loop_abort_prefers_step_limit`, `selfplay_abort_counts_summary_only_when_something_aborted`, `play_one_game_terminates_with_records`, `pcr_decide_full_none_when_pcr_off_and_consumes_no_rng`, `pcr_decide_full_single_action_is_always_full_without_rng_draw`, `root_child_q_field_respects_override_and_empty_input`, `argmax_index_picks_largest_entry`, `both_deviation_paths_are_structurally_inert_when_off`, `deviation_index_in_round_is_geometric_with_the_round_rate`, `deviation_round_never_draws_round_five`, `deviation_site_rate_matches_the_knob`, `deviation_best_action_is_none_when_the_exclusion_empties_the_pool`, `round_profile_excludes_round5_from_the_reservoir`, `excursion_kl_weight_on_is_profile_times_kl`, `policy_kl_by_id_groups_by_action_id_and_rejects_mismatched_pairs`, `deviation_field_marks_before_at_and_after`, `stamp_excursion_branch_hits_every_record`.
dagger (3): `record_played_action_on_marks_drafting_records_with_mask_actions`, `teacher_label_without_decision_has_no_chosen`, `teacher_label_replaces_root_margin_fields`.
dome_dice (5): `dice_source_falls_back_when_display_or_stack_empty`, `dice_source_none_when_both_empty`, `round_four_single_stack_plate`, `tempered_source_weights_sum_priors_per_plate`, `single_slot_skips_the_search`.
return_order (1): `tile_score_counts_special_wild_and_matching_rows`.
return_order_random (6): `return_order_random_p_accepts_only_probabilities`, `return_order_random_p_is_off_by_default`, `the_same_seed_repeats_and_different_seeds_spread`, `no_carrier_and_p_zero_leave_everything_alone`, `round_five_is_never_shuffled_and_rounds_one_to_four_are_equal`, `round_five_draws_no_random_number`.
start_slot (3): `start_slot_random_p_is_off_by_default`, `the_draw_stays_inside_the_given_free_slots`, `start_by_search_off_yields_no_search_params`.
review (3): `excursion_reshuffle_is_deterministic_per_seed`, `fallback_field_only_when_fired`, `default_records_carry_no_fallback_field`.
s2 (1): `s2_search_edge_cases`.
sr5 (2): `sr5_adaptive_no_escalation_when_base_suffices`, `sr5_adaptive_stops_at_max_escalations`.
state_exact (1): `record_field_has_no_log_exact`.
stack_stop (3): `known_twin_differs_before_stop`, `view_dome_pool_view_follows_the_viewer`, `view_hides_unrevealed_bonus_chips`.
py (2): `apply_dome_stack_choose_invalid_rotation_leaves_state_untouched`, `select_scoring_is_rejected_after_the_game_has_started`.
lib (5): `known_board_through_record_json`, `non_drafting_state_yields_empty_list`, `compare_rejects_other_phases_rounds_and_bad_arguments`, `s0_compare_rejects_bad_json_and_wrong_phase_or_round`, `completion_states_binding_rejects_bad_input_and_returns_items`.

(Zaehlprobe stack_stop: 19 = 14 KEEP + 3 MERGE + 2 DELETE.)

## 5. Offene Punkte, nicht geprueft (REGEL 0)
- Ob Hv3, Stufe-3-Arena und der Mondstapel-/Wertungs-Heuristik-Pfad ausserhalb der Entity-Linie noch Verbraucher haben, ist NICHT geprueft (nur: keine Setzung in Rezepten/Chains/Specs).
- Die 414er-Breite: Netzbreite von `alphazero_v35-b16.onnx` nicht gemessen (nur Annahme "Tessa = 415er" aus `s2_tiling_tests.rs:3`).
- Dass jede der 6 Distinguisher-Listen mindestens ein Paar der anderen auslaesst, ist aus dem Lesen der Listen abgeleitet (Beispiele oben), kein Diff-Lauf.
- Keine Tests wurden ausgefuehrt; "tautologisch"/"redundant" folgt aus Lesen von Testkoerper und Doc-Kommentar, nicht aus einer Mutation (Mutationstest steht aus: fuer die MERGE-Kandidaten waere ein `cargo mutants`-artiger Lauf der Beleg, dass der KEEP-Test die Zusicherung wirklich auffaengt).
- Reihenfolge fuer die Umsetzung (Vorschlag): 1) Ignore-/Sonden-/Bericht-Tests (11 Tests, kein Verhaltensrisiko), 2) zentraler Distinguisher-Test, 3) tote Knoepfe (Start-Slot-P0/P1, START_TILE_RANDOM, Asym-Vorzug, ACTION_TEMP, tau_tiebreak_side) JE mit Code-Rueckbau laut CLAUDE.md "Rueckbau gehoert zum Verdikt", 4) Merges.
