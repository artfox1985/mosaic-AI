# Review Python-Tests (tools/tests), Teil "Werkzeuge und Sonden" (43 Dateien)

Stand 2026-12-19, rein statisch (Lesen/grep, kein Testlauf). Alle Pfade relativ zum Projekt.
n = Anzahl `def test_`-Funktionen je Datei (Grundmenge: Testfunktionen, Einheit: Tests). Bei den zwei Pytest-Stil-Dateien
(`test_entity_capacity_probe.py`, `test_entity_role_ablation_probe.py`) zaehlen die Modul-Funktionen, der Wrapper
`test_all` (ruft sie als subTest auf, `test_entity_capacity_probe.py:94-99`, `test_entity_role_ablation_probe.py:564-569`)
ist nicht mitgezaehlt (5 bzw. 22 statt 6 bzw. 23).

**Summen:** 43 Dateien, 458 Tests -> Soll 198.
KEEP unveraendert: 3 Dateien / 17 Tests. REDUCE: 34 Dateien / 395 -> 181 Tests. DELETE: 6 Dateien / 46 Tests -> 0.

## Verwendete Belege (Pruefstellen, gelten fuer die Tabelle)

- **B1** `.claude/skills/mosaic-generation-turnover/SKILL.md:62-80`: nennt `net_search_divergence.py`, `sims_information_check.py`,
  `swarm_move_agreement.py` als Vorab-Messungen des Generationswechsels (Pflichtablauf). Zeilen 214-224 (Netz-Audit): Residuen-Report
  und Zielpruefungen Z1-Z3 (entsprechen `value_residual_report` / `target_audit` laut Prereg-Verweisen, siehe B7).
- **B2** `.claude/skills/mosaic-anchor-invariance/SKILL.md` nennt `generator_repro_probe` (grep-Treffer) und `tools/elo_tracker.py` (Zeilen 9, 102, 114).
- **B3** Ketten: `tools/chains/entity_g4_generation_probe.ps1:10,57,119` (net_search_divergence), `entity_g3_dagger_r1_train.ps1:21,121,198` und
  `entity_g3_b13_tiling.ps1:117,172` (value_tower_move_divergence), `entity_g3_dagger_r1_train.ps1:181` (build_dagger_r1_lists).
- **B4** `tools/chains/*.ps1`: 11 Zeilen mit `--board-calls sequential` (z. B. `entity_g3_b23_arena.ps1:65`, `entity_g3_plan_t_arena.ps1:86`);
  `--board-calls parallel` nur in g2-Berichten/Laufzeittabelle (`docs/measured_runtimes.md:120-121`, 2026-12-04/06). `--resume`: `entity_g3_s2_sims_stage.ps1:53`,
  `entity_g3_two_pass_arms.ps1:64`, `entity_st_cost_gate.ps1:79`. `--fixed-length`: 24 Treffer in `tools/chains` (grep).
- **B5** Prereg-Kopf Zeile 1 (`head -1`): ENTSCHIEDEN: `PREREG_entity_capacity_probe`, `PREREG_entity_value_metric_validation`, `PREREG_entity_g2_net_audit`,
  `PREREG_entity_g2_generation_sims`, `PREREG_entity_value_target`, `PREREG_entity_search_generations`. OFFEN: `PREREG_entity_net_tiling`,
  `PREREG_entity_search_knobs`, `PREREG_entity_g3_experiment_plan`, `PREREG_entity_g4_experiment_plan`, `PREREG_entity_g3_window`.
- **B6** Code-Nutzer (grep `*.py,*.rs,*.ps1,*.sh`, ohne tools/tests): `value_tower_move_outcome`, `value_decision_skew`, `search_decision_regret`,
  `two_pass_mechanism_probe`: kein Nutzer ausser eigener Datei (je 0 fremde Treffer; `search_decision_regret.py:5` nur selbst).
  `single_pass_target_quality_probe` wird importiert von `tools/probes/two_pass_arm_cost_probe.py:36` und `tools/probes/world_check_cost_probe.py:30`.
  `eu_offline_metric.utility` wird importiert von `tools/round_seam_metric.py:82`.
  `entity_capacity_probe` wird importiert von `entity_role_ablation_probe.py:74`.
- **B7** `value_residual_report` in `PREREG_entity_search_generations.md` (ENTSCHIEDEN, "Pruefkanaele") und `PREREG_entity_g2_net_audit.md`;
  `target_audit` nur in `PREREG_entity_g2_net_audit.md` (ENTSCHIEDEN). Zuordnung zu B1-Zeilen 223/224: **Annahme** (Skill nennt keinen Dateinamen).
- **B8** Ergebnisse registriert: `PREREG_entity_g4_experiment_plan.md:290-340` (Rollen-/Zweig-Ablation gelaufen, Zahlen im Text);
  `PREREG_entity_g3_experiment_plan.md:839` (par.12b Stufe 1 ERGEBNIS, two_pass_mechanism_probe); Artefakte `evaluations/artifacts/`:
  `entity_capacity_probe.json`, `entity_role_ablation_probe.json`, `search_decision_regret.json`, `single_pass_target_quality_main.json`,
  `round5_enumeration_probe_g3_26k_20261215.json` (ls). `PREREG_entity_search_knobs.md:86`: W0 "GEBAUT 2026-12-13, nicht gelaufen".
- **B9** Dagger: `PREREG_entity_net_tiling.md:1186-1192`: Variante A negativ/nicht tragend, "Rueckbau ... BLEIBEN bis zum Nutzer-Entscheid".

## Tabelle

| Datei | n | Urteil | Soll-n | Begruendung (Pruefstelle) |
|---|---|---|---|---|
| test_elo_tracker_convergence.py | 3 | KEEP | 3 | Elo-Leiter ist die Messgroesse (Skill B2); Konvergenz-/Pendant-Test sichert die Tessa-1660-Abweichung (`:1-8` Docstring). Je ein eigener Defekt. |
| test_elo_tracker_unbeaten.py | 7 | REDUCE | 4 | `unbeaten_label` (elo_tracker.py:567), `ci_label` (:587) sind Kleinstfunktionen; 7 Tests prueften je 1 Assert. Zusammenfassen: all_wins/mixed_none -> 1; zero_width/huge_width -> 1; normal_interval/anchor_exempt -> 1; `test_sweep_against_the_anchor` behalten (einziger Report-Test). |
| test_elo_tracker_units.py | 8 | REDUCE | 5 | `parse_units` `test_empty_is_none`/`test_full_blocks`/`test_last_block_may_be_short` -> 1; `test_independent_blocks_match_binomial_roughly` ("roughly" = weicher Assert) weg. Behalten: parse, rejects, one_unit_per_block_seed, correlated_blocks_widen, old_rows_defaults. |
| test_ladder_identity_fallback.py | 5 | REDUCE | 2 | `_ladder_identities` (player_profiles.py:179) ist eine 5-Zeilen-Namensfunktion; Behalten: checkpoint_suffix_yields_block_name, bare_suffix_not_stripped_to_empty. Rest ist dieselbe Funktion in Randvarianten. |
| test_unrated_reason.py | 4 | REDUCE | 2 | `record_unrated` (player_profiles.py:473): hints_reason + anchor_reason behalten; default_stays_hints und rating_untouched in einen Test. |
| test_stats_exact.py | 9 | REDUCE | 4 | Behalten: matches_a_brute_force_enumeration (n<=20 deckt n=0, Symmetrie, Perfect-Split mit ab), mcnemar_is_binomial_over_discordant (ein Alias-Test genuegt, `sign_test` ist dessen Kopie), definition_lives_in_exactly_one_place, every_recorded_mcnemar_p_is_reproduced (126 Artefakte, `:114`, Wert: Gating-Entscheide haengen daran). |
| test_block_stats.py | 10 | REDUCE | 5 | block_means: full_blocks, remainder (half-counts + below-dropped zusammen), block_size_zero/empty zusammen; block_t: zero_below_two+zero_without_spread zusammen, positive_shift; plate_points_from_arena behalten (einziger Aufrufer, Docstring `:14-17`). |
| test_paired_gating_board_calls.py | 19 | REDUCE | 8 | Gating traegt Promotionen (B4), aber `--board-calls parallel` ist Sonderbetrieb (g3-Ketten: nur sequential, B4). Dreifach-Duplikat "1 Thread abgelehnt": `test_one_and_negative_are_rejected` (:181), `test_parallel_with_one_thread_fails_before_any_call` (:192), `...before_the_first_block` (:237) -> 1. `test_default_equals_explicit_sequential`+`test_order_and_arguments_unchanged` -> 1. Exception-Familie (4) -> 2. split_values+odd_threads -> 1. Alternative: Parallel-Modus ausbauen (Regel "Rueckbau gehoert zum Verdikt"), dann 3 Tests. |
| test_paired_gating_resume.py | 18 | REDUCE | 11 | `--resume` ist in aktuellen Ketten aktiv (B4); Kern behalten. Zusammenfassen: partial_written_after_each_block + without_log_games_only_scoring_fields (2->1); resume_takes_over... + resume_prints_progress_line (->1); parameter_deviations/tampered_llr/foreign_file_aborts (3->1 mit subTest); main_resumes_and_deletes + main_without_resume_deletes (->1); resume_flag_parses (weg, durch main-Test mit abgedeckt). |
| test_paired_gating_fixed_length.py | 8 | REDUCE | 6 | `--fixed-length` in 24 Ketten-Treffern (B4). cli-Flag-Test weg (Ketten rufen ihn real); without_switch_the_sprt_stops_early + with_switch_all_pairs (->1). |
| test_stage3_arena_incomplete.py | 2 | DELETE | 0 | Stufe-3-Arena (arena.py:483 `find_incomplete_stage3_games`, :501 `run_stage3_vs_stage1`) ist Alt-2D-Pfad; keine Kette ruft `stage3_vs_stage1` (grep tools/chains: nur Treffer `entity_g3_kopf_ast_52k.ps1`, vermutlich unabhaengiger "stage3"-Text, **ungeprueft**). Entscheid haengt daran, ob die Stufe-3-Arena noch gebraucht wird; dann auch Funktion in arena.py archivierbar. |
| test_analyze_game_log_pass.py | 19 | REDUCE | 8 | `analyze_game_log` ist WIRED (paired_gating, 25 Code-Nutzer, Skill measurement-run:73). 4 Sprachvarianten-Tests (Pass/Chip/ChipChoice/DomeReturn) a 4-6 Tests. Je Zeilenart 2 behalten (classify + old-vs-new Toleranz). Wegkoennen: pass_line_with_space_in_name, round_prefix_is_stripped, symbol_only_difference_is_tolerated, different_round_is_not_tolerated, no_matching_candidate_returns_none, different_count_is_not_tolerated (dieselbe Toleranzregel 3x geprueft). |
| test_analyze_game_log_moon_nodes.py | 16 | REDUCE | 7 | Letzte Aenderung 2026-10-08, claude_play-Interface (Docstring `:1-4`). Derive-Tests (8) -> 3 (non_canonical, other_player_not_used, without_nodes_none); Candidate-Tests (4) -> 1; RealReplay a/b/c (3) -> a + c; workaround_switch behalten. |
| test_start_tile_replay_from_log.py | 4 | REDUCE | 2 | Anlass einmalig (A/B-Lauf 2026-09-12, Docstring). Behalten: both_lines_classify, run_loop_applies_logged_placement (searched_slot-Test ist derselbe Dispatch mit anderem Wert -> mit subTest in einen). |
| test_replayer_skips_diagnostic_lines.py | 6 | REDUCE | 2 | rt_leaf/moon_order sind 2 Zeilen derselben Markerliste: behalten rt_leaf_line_is_diagnostic (inkl. moon_order als subTest) und real_action_line_is_not_diagnostic. Weg: body_without_round_prefix, game_over_line, markers_are_a_list_both_entries (testet Konstante gegen sich). |
| test_runtime_block_fields.py | 5 | REDUCE | 4 | Waechter fuer Pflichtfelder `laufzeit` (CLAUDE.md Teil 4); no_block_omits + detector_would_notice + no_tool_subtracts_monotonic behalten. Helfer-Tests (`unit_parameter_renames`, `all_four_keys_present`) -> 1. |
| test_review2_measurement_chain.py | 9 | REDUCE | 4 | `validate_gating_params` (paired_gating.py:470, aufgerufen :871,:1301): 2 Tests behalten. `block_z`: 4 -> 2 (single_block_has_no_z, empty/identical zusammen). Brier-best-Tests (3): `tools/brier_best_checkpoint.py` hat keinen Nutzer in aktuellen Ketten (nur Dateinamen-Muster `brierbest` in `bridge_tessa_wega.ps1`, letzte Doku v35); **Annahme**: Entity-Linie waehlt Epoche anders; Test+Werkzeug archivierbar. |
| test_generate_dashboard.py | 12 | REDUCE | 8 | Dashboard ist Uebergabedokument, pre-commit erzeugt es (CLAUDE.md Teil 5): KEEP-Kern. Zusammenfassen: parse_status_variants+status_pattern_placeholders; explicit_dashboard_tag+user_wait_keyword (kleine Nebenregeln); chain_without_status_only_when_fresh (zeitabhaengig, 24 h Fenster -> flaky-anfaellig, **Annahme**) weg. |
| test_epoch_tradeoff_view.py | 8 | REDUCE | 4 | Terminal-Grafik fuer Training (Memory "Kennzahlen als Terminal-Grafik", **ungeprueft** ob aktuell benutzt; 0 Nutzer in chains/docs). Behalten: four_zones+threshold (1), pick_reference+best_in_target (1), manifest_then_resume_under_lists, report_marks_threshold. |
| test_server_edge_cases.py | 12 | KEEP | 12 | server.py = GUI-Produkt; Randfaelle HTTP-Schicht, Code-Review 2 (Docstring `:1-6`), eigene Profil-Datei isoliert. Je ein eigener Defekt, kein Duplikat erkannt. |
| test_champion_gui_spec.py | 9 | REDUCE | 6 | champion_gui_spec.py (Repo-Root) steuert Champion Sumsi in GUI (Promotion g3-b18s2, `:1`). Weg: test_name_candidates (in finds_spec_without_export_suffix mit abgedeckt), side_fields_are_known_to_spec_env (Rueckrichtung, in 1 Test mit every_side_field), unwired_fields_reported (Randfall). `test_real_entity_spec...` liest echte Datei (skipTest), Momentaufnahme -> behalten nur solange Champion g3-b18s2. |
| test_claude_play_board_hints.py | 35 | REDUCE | 12 | claude_play.py: letzte Aenderung 2026-12-01; Memory "Claude-Partien erst gegen finales Modell". Prinzip: Hinweistext-Detailtests sind Textformat-Tests. Behalten je Klasse 1-2: ForcedClearPreview (rotation_0 + rotation_180), RotationTable.matches_engine, StackKnowledge (mask_and_wild + pool_view_hidden), MoonOrder (mixed_must_be_stated), MoonTakeCount.counts, OverflowWarning (1), MoveParserTolerance, DrawnFrontsHiddenUntilStop (render_hides + choose_rejected). Wegkoennen u. a.: 180_twice_is_identity, special_line_names_missing_cells, colour_rich_row..., outer_counts_only_the_edge, pool_view_hidden_after_the_game, single_leftover/same_colour_leftovers/no_leftovers (3 -> 1), source_key_matches_the_display, buried_tiles/pool_only/absent_colour, partly_filled_row, no_warning_when_everything_fits, sun_moves_keep_old_shape, back_string/known_designs/legal_moves_offer_stop/after_stop/revealed_needs_both. |
| test_claude_play_moon_source.py | 2 | KEEP | 2 | K11-Regelabgleich (Aktion C), schuetzt vor illegalem Engine-Aufruf; klein. |
| test_correct_corpus_k1_k2.py | 7 | REDUCE | 2 | Einmal-Korpuskorrektur alter Korpora (PREREG_entity_search_generations ENTSCHIEDEN, B5; tools_index.md:44). Behalten: EngineOracle (`:187`, einzige Pruefung gegen die Engine) + test_split_a_b. Rest Randfaelle. Werkzeug + `tools/probes/correct_corpus_k1_k2_check.py` + Test als Paket archivierbar (Annahme: keine weitere Korpuskorrektur geplant). |
| test_build_dagger_r1_lists.py | 13 | REDUCE | 5 | Listenbau fuer DAgger (Kette `entity_g3_dagger_r1_train.ps1:181`); Variante f 2026-12-17. Behalten: find_dagger (1), draw deterministic, counts_and_share, val_overlap_aborts (+dagger overlap als subTest), full_list_is_window_plus_dagger. Abbruch-Faelle `missing_file` doppelt (:78, :111), `wrong_dagger_count` doppelt zu `not_100_aborts`. |
| test_dagger_freeze.py | 10 | REDUCE | 3 | Arm negativ, Rueckbau steht aus (B9). Behalten: invalid config, frozen_params_and_running_stats_unchanged, none_changes_nothing. Bei Nutzer-Entscheid Rueckbau: ganze Datei + `engine/py/dagger_freeze.py` weg (train.py:193,1206,3948). |
| test_entity_capacity_probe.py | 5 | DELETE | 0 | Einmal-Sonde, Prereg ENTSCHIEDEN, Ergebnis im Artefakt `evaluations/artifacts/entity_capacity_probe.json` (B5, B8). Funktionen (`sample_rows`, `capture_specs`) werden vom role_ablation-Test mit durchlaufen (B6). Paket Werkzeug+Test archivierbar (zusammen mit role_ablation_probe). |
| test_entity_role_ablation_probe.py | 22 | REDUCE | 4 | Einmal-Diagnose, Ergebnisse registriert (B8, `PREREG_entity_g4_experiment_plan.md:294-340`); Prereg g4 noch OFFEN und nennt `--branch-only` als Werkzeug -> Minimum behalten: null_plan_is_identity (hooks), evaluate_net_end_to_end, branch_ablation_hooks_cut_exactly_one_branch, usage_map_end_to_end. Die uebrigen 18 sind Einzelschritte (Ranking, Jaccard, Taylor, Bootstrap, Schwellen, Regel1/2, Verdikte, Carrier, Consumer, Spearman, Phase-Codes, towers-switch u. a.). |
| test_eu_offline_metric.py | 11 | REDUCE | 4 | `utility` wird von `round_seam_metric.py:82` importiert (B6) -> utility-Werte behalten; step_u_equals_brier; pav (4->1); eu_point_mass; Rest (rps, target_bin, crossfit) Einmal-Verdikt (value_target ENTSCHIEDEN). |
| test_net_search_divergence.py | 20 | REDUCE | 10 | WIRED in Generationswechsel (B1) und g4-Kette (B3). Behalten: masked_softmax, narrow_net_414_to_415 (2 -> 1), kl_known_value (+zero_for_identical), argmax_set_ties, decision_values_and_mismatch, stop_node_excluded, cell_fractions_and_quantiles, bootstrap_block_is_file, u_brier_values_and_sign, node_kind_fallback. |
| test_upward_tolerant_divergence.py | 14 | REDUCE | 8 | Gate der Anker-Invarianz (Skill B2, Docstring `:1-17` "Waechter... an Ausloesung GEGEN Wirkung"): Regel an beiden Seiten pruefen bleibt. Weg (zusammenlegen): identical_records_green (trivial), top_level_added_but_missing_red, list_length_mismatch+step_count (->1), chip_colors_order_insensitive+unused_chip_colors (->1), moon_top+row_colors_stay_order_sensitive (->1). |
| test_sims_information_check.py | 10 | REDUCE | 5 | WIRED in Generationswechsel (B1). EffectiveMargin (5) -> 2 (sign_from_mover_view, tie_follows_winner); PairedRows (5) -> 3 (win_mode_unchanged, u_mode, u_mode_skips_incomplete). |
| test_swarm_move_agreement.py | 9 | REDUCE | 5 | WIRED in Generationswechsel (B1). Behalten: game_key_drops_version, rank_counts_strictly_greater, metrics_and_exclusions, bootstrap_reproducible, diverged_trajectory_aborts (+diverged_played_action als subTest). Weg: run_files_pattern, missing_game, missing_fields (3 Abbruchfaelle -> 1). |
| test_target_audit.py | 18 | REDUCE | 8 | Teil des Netz-Audits (B7). LoaderReplicaTests (5) bilden train/loader-Logik nach -> nachgebaute Logik gegen Nachbau = Tautologie-Risiko (**Annahme**, nicht gegen `engine/py/corpus_dataset.py` verglichen): auf 2 kuerzen (wdl_outcome, policy_weight_ptv_and_ignore). PolicyTarget (5) -> 2, Sampling (5) -> 2, EngineRule (2) behalten. |
| test_value_residual_report.py | 13 | REDUCE | 6 | Netz-Audit-Pruefung 2 (B7). Behalten: decode_values, shifted_layout_is_flagged, per_file_group_sums, assess_flags_biased_group_only, shared_file_noise_cancels, groups_and_guard. Weg: index_table_anchors, open_units_per_plate, cross_round_open/other (3 Decodervarianten -> 1), bootstrap_nan_for_empty, assess_groups_and_list, rule_nets_registered. |
| test_value_tower_move_divergence.py | 12 | REDUCE | 7 | WIRED in Ketten (B3). Stichproben-Regel 5 -> 2 (rules, equal_per_round_and_cap), fraction 2 -> 1, compare, mean, kinds, cells, derive_seed behalten. |
| test_value_tower_move_outcome.py | 6 | DELETE | 0 | K8b, PREREG_entity_value_metric_validation ENTSCHIEDEN, kein Nutzer (B5, B6). Werkzeug+Test archivierbar. |
| test_value_decision_skew.py | 9 | DELETE | 0 | K9, gleiche Prereg ENTSCHIEDEN, kein Nutzer (B5, B6). Archivierbar. |
| test_single_pass_target_quality_probe.py | 9 | REDUCE | 3 | Sonde laut Prereg par.12a abgeschlossen (B8), ABER importiert von two_pass_arm_cost_probe.py:36 und world_check_cost_probe.py:30 (B6; letzteres Ast W, OPEN). Behalten: position_metrics_pairing, evaluate_runs_on_tiny_input, bootstrap_mean_games_and_nan. Rest (spearman, kl x3, sibling, outcome_brier) Einmal-Metrik. |
| test_two_pass_mechanism_probe.py | 12 | DELETE | 0 | par.12b Stufe 1 ERGEBNIS registriert (`PREREG_entity_g3_experiment_plan.md:839`), kein Nutzer (B6). Statistik-Helfer (boot_corr/boot_r2/kendall) pruefen numpy-Gegenwerte der Einmal-Sonde. Archivierbar. |
| test_search_decision_regret.py | 12 | DELETE | 0 | K8c, Prereg ENTSCHIEDEN, Artefakt `search_decision_regret.json` liegt (B5, B8), kein fremder Nutzer (B6). Archivierbar. |
| test_round5_enumeration_probe.py | 8 | REDUCE | 3 | SR5-Sonde, Lauf 2026-12-15 (Artefakt B8), Prereg net_tiling noch OFFEN. Behalten: is_round5_tiling_filters_phase_and_round, collect_marks_first_record_per_game_and_board, main_writes_result_with_runtime_block (Pflichtfeld laufzeit). |
| test_world_check_shadow_eval.py | 8 | REDUCE | 4 | W0 gebaut, NICHT gelaufen (`PREREG_entity_search_knobs.md:86`), also noch Zukunftswert. Behalten: rust_line_with_round_prefix, only_shadow_sides_count, threshold_largest_x..., derive_spec. Weg: counter_mismatch, kinds_below_five_percent (in threshold-Test), min_n_and_ties, smallest_f_and_base_spec. |

## Test-Namen, die konkret wegkoennen

Vollstaendig (Datei komplett, 46 Tests): `test_stage3_arena_incomplete.py` (2, Entscheid haengt an Stufe-3-Arena, ungeprueft),
`test_entity_capacity_probe.py` (5), `test_value_tower_move_outcome.py` (6), `test_value_decision_skew.py` (9),
`test_two_pass_mechanism_probe.py` (12), `test_search_decision_regret.py` (12).

Einzeln (Auswahl der klarsten Duplikate/Randfaelle; Rest siehe Tabellenspalte Begruendung):
- stats_exact: `test_no_observation_cannot_be_rejected`, `test_a_perfect_split_is_the_least_surprising`, `test_it_is_symmetric`, `test_it_never_exceeds_one`, `test_sign_test_is_the_same`.
- paired_gating_board_calls: `test_one_and_negative_are_rejected`, `test_parallel_with_one_thread_fails_before_any_call`, `test_default_equals_explicit_sequential`, `test_flag_parses_and_defaults_to_sequential`.
- paired_gating_fixed_length: `test_flag_parses_and_defaults_off`.
- paired_gating_resume: `test_resume_flag_parses_and_defaults_off`, `test_main_without_resume_deletes_the_partial_too`, `test_foreign_file_aborts`, `test_resume_prints_progress_line`.
- analyze_game_log_*: `test_pass_line_with_space_in_name`, `test_round_prefix_is_stripped_like_other_lines`, `test_symbol_only_difference_is_tolerated`, `test_different_round_is_not_tolerated`, `test_different_count_is_not_tolerated`, `test_markers_are_a_list_both_entries`, `test_body_without_round_prefix_is_diagnostic`, `test_game_over_line_is_not_diagnostic`, `test_searched_slot_is_not_replaced_by_the_hand_rule_corner`.
- elo_tracker: `test_independent_blocks_match_binomial_roughly`, `test_mixed_or_empty_is_none`, `test_huge_width_stays_degenerate`.
- ladder_identity_fallback: `test_name_without_suffix_has_no_fallback`, `test_own_name_is_always_tried_first`, `test_only_one_suffix_is_stripped`.
- review2: `BrierBestCheckpoint.*` (3, Werkzeug ohne Ketten-Nutzer, Annahme), `BlockZ.test_identical_blocks`, `BlockZ.test_regular_case_unchanged`.
- entity_role_ablation_probe: u. a. `test_jaccard`, `test_spearman_and_group_carriers`, `test_phase_codes_from_states`, `test_threshold_levels_and_seed_combination`, `test_consumer_classes`, `test_carrier_set_hand_example_and_participation_ratio`, `test_map_layer_verdict_by_the_registered_wording`.
- claude_play_board_hints: `test_180_twice_is_identity`, `test_pool_view_is_hidden_after_the_game`, `test_absent_colour_is_zero`, `test_pool_only`, `test_no_warning_when_everything_fits`, `test_sun_moves_keep_their_old_shape`, `test_source_key_matches_the_display`.
- build_dagger_r1_lists: zweites `test_missing_file_aborts` (Klasse FullWindowTest), `test_wrong_dagger_count_aborts`, `test_order_of_pool_irrelevant`.
- dagger_freeze: `test_dotted_prefix`, `test_hook_survives_train_calls_and_copy`, `test_adamw_weight_decay_skips_frozen`, `test_option_default_none_and_guarded_call` (bei Verbleib des Arms).
- champion_gui_spec: `test_name_candidates`, `test_unwired_fields_are_reported_only_when_on`.
- generate_dashboard: `test_status_pattern_placeholders`, `test_chain_without_status_only_when_fresh_and_with_prereg`.

## Archivierbare Pakete (Werkzeug + Test; nur genannt, nicht entschieden)

1. `tools/probes/entity_capacity_probe.py` + `entity_role_ablation_probe.py` + beide Tests (Ergebnis registriert; role_ablation noch von OFFENER g4-Prereg als Werkzeug genannt, B8).
2. `tools/probes/value_tower_move_outcome.py`, `value_decision_skew.py`, `search_decision_regret.py` + Tests (K8b/K8c/K9 der ENTSCHIEDENEN Prereg value_metric_validation).
3. `tools/probes/two_pass_mechanism_probe.py` + Test (par.12b Stufe 1 registriert).
4. `tools/correct_corpus_k1_k2.py` + `tools/probes/correct_corpus_k1_k2_check.py` + Test (Annahme: keine weitere Korpuskorrektur).
5. `engine/py/dagger_freeze.py` + Test (nur nach Nutzer-Entscheid Rueckbau, B9).
6. `tools/brier_best_checkpoint.py` (Teil von test_review2, Annahme: ungenutzt).
7. `arena.py` Stufe-3-Pfad (`run_stage3_vs_stage1`, `find_incomplete_stage3_games`) + Test (Annahme: Alt-2D).

## Grenzen dieser Pruefung (REGEL 0: ungeprueft)

- Kein Test wurde ausgefuehrt; Soll-n sind Lese-Urteile, keine Mutationsmessung (welche Tests je einen Defekt fangen, ist ungeprueft).
- Dass `PREREG_entity_g3_experiment_plan.md`/`PREREG_entity_g4_experiment_plan.md` OFFEN sind, heisst nicht, dass die genannten Sonden wiederkehren.
- `tools_index.md` fuehrt viele dieser Sonden nicht (Index deckt nur 123 Dateien, `docs/tools_index.md:17`); Nutzungsaussagen stuetzen sich auf grep, nicht auf den Index.
- grep in `tools/chains` zaehlte Treffer in `.md`-Berichten mit; "WIRED" meint hier Treffer in `.ps1`-Ketten bzw. Skills, wo ausdruecklich genannt.
