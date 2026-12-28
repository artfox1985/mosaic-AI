> Nachprüfung 2026-12-28: `selfplay_thread_scaling.ps1` und `entity_g4_compare_generation.ps1` gehören nicht in A (die g5-Vorlage ruft sie auf). Maßgeblich ist `delete_list_tools.txt`.

# Review tools/: Lösch-Kandidaten (Stand 2026-12-28, nur gelesen)

## 0. Methode und Grenzen

- Grundmenge: `git ls-files tools` = **391 Dateien** (Auftrag nennt 390; `tools/probes/arena_forced_floor_share.py` kam während der Prüfung mit `5e88ec1c` dazu). Zusätzlich liegt `tools/probes/floor_choice_twin_probe.py` unversioniert im Baum (parallele Arbeit, nicht bewertet). Es laufen parallel Training und Commits.
- Referenzsuche: Stamm-Namen als ganzes Wort über die versionierten Textdateien ohne dist/, archive/, logs/, engine/target, models/, data/, evaluations/artifacts/, docs/*.html, docs/tools_index.md, docs/test_review_*; dazu eine Import-Suche über alle *.py und eine Pfadsuche in models/*.recipe.json. Die Sammelauswertung lief mit lesendem `grep | awk` in Bash (das Grep-Werkzeug kann nicht deduplizieren).
- Nicht ausgeführt: kein Python, kein Test. "Kein Aufrufer" ist ein statischer Befund; dynamisch zusammengesetzte Pfade wären nicht erkannt.
- Prereg-Status aus Zeile 1: E = ENTSCHIEDEN, U = UEBERHOLT, O = OFFEN. "PR x" = evaluations/PREREG_x.md. Die Zuordnung "Messung abgeschlossen" bei Erwähnung in einem offenen Plan ist Herleitung, die Planabschnitte sind nicht einzeln gelesen.
- Zeilenzahlen: gezählt (`wc -l`).
- Einstufung: A = sicher (keine Aufrufer außerhalb des eigenen Bündels), B = Nutzer-Entscheid, C = unsicher.

## 1. Gruppen (alle 391)

| Gruppe | Inhalt | Zahl |
| --- | --- | --- |
| 1 Infrastruktur, die läuft | 67 Werkzeuge in tools/, 3 Hooks, 30 Sonden, 106 Testdateien (inkl. 2 Helfer) | 206 |
| 2 Sonden und Einmal-Werkzeuge ohne laufenden Aufrufer | 74 Sonden, 21 Werkzeuge (inkl. lib/cpu_free.sh) | 95 |
| 3 Sonden zu OFFENEN Preregs | | 14 |
| 4 tools/chains/ | 7 aktiv, 9 Vorlagen/offen, 21 abgeschlossene Ketten, 16 Berichte, 2 env-JSON | 55 |
| 5 Tests an Kandidaten (Einmal-Sonden u. ä.) | | 20 |
| 6 unklar/neu | arena_forced_floor_share.py | 1 |

Summe 391. Test ohne vorhandenen Gegenstand: **keiner gefunden** (alle Importe der Tests lösen auf Repo-Modul, Stdlib oder Paket auf).

Einstufung: **A 95 Dateien, rund 17.300 Zeilen** (54 Sonden 13.096, 11 Werkzeuge 1.543, 6 Tests 1.068, 24 Ketten-Dateien 1.627). **B 72**, **C 9**, **behalten 215**.

## 2. Braucht das Dashboard die Ketten für "Abgeschlossen"?

Nein, funktional nicht. `tools/generate_dashboard.py:209-237` liest nur `*.ps1` und `*_remote.md`; Statusdateien ohne Kette bleiben Aufgaben mit Titel = Statusname und Notiz "Statusdatei ohne Kette" (Z. 296-302). Verlust: Titel und Prereg-Verweis in der Tabelle der letzten 30 (Z. 601-615). Herleitung: alte Statusdateien können an die breiten Muster von entity_g4_cell_arena / entity_g4_train fallen und unter deren Titel erscheinen. CLAUDE.md (Generationswechsel) und Commit `d55382ee` (alle Ketten gelöscht) stützen das Löschen.

## 3. Beim Löschen mitziehen

- Pre-push fährt alle tools/tests (`tools/hooks/pre-push:235-245`): Sonde und Test im selben Commit entfernen.
- `tools/size_baseline.json`: verwaiste Einträge stören die Ratsche nicht (`check_conventions.py:176-181`), trotzdem austragen (build_cache_serial).
- `tools/backup_excludes.txt:33` nennt build_cache_serial im Kommentar.
- `docs/tools_index.md` neu erzeugen (`tools/generate_tools_index.py`).
- models/*.recipe.json nennen build_window_entity_g2/_b07/_chipmem/g3 und build_dose_curve_g2 in Kommentarfeldern (Herkunft, kein Aufruf).
- Engine-Kommentare nennen etliche Sonden (z. B. envelope.rs, tiling_enumeration.rs, knob_registry.rs); kein Aufruf.

## 4. Doppelte Funktionen

| Funktion | Varianten | Wer ruft was | Urteil |
| --- | --- | --- | --- |
| Cache-Bau | build_cache_incremental / _parallel / _serial | incremental: Ketten g4_train, g4_cache_watch; es importiert `merge`, `window_key_for_entries` aus parallel (Z. 362); train.py:3646 nennt beide; serial nur Referenz für die längst gelöschte cache_parity_probe | serial A, die zwei anderen bleiben |
| Arena | arena.py, paired_gating.py, paired_arena_env_ab.py + arm_worker, hybrid_paired_arena.py, anchor_arena.py, frozen_referee_match.py | Ketten rufen paired_gating und frozen_referee_match; env_ab (zuletzt 2026-09-21) und hybrid (2026-09-02, PR entity_search_hybrid U) ruft kein Skript | env_ab, arm_worker, hybrid B |
| Fensterlisten | build_window_entity_g2, _b07, _chipmem, g3, g4 | nur g4 ist aktuell (test, PR g4 O) | vier alte A |
| Block-/Zell-Auswertung | pool_arena_cells, gating_block_z, arena_block_summary, value_swap_block_summary, paired_reference_arena_summary, plan_s/plan_t_factorial_summary | pool (g4) und arena_block_summary (Skill) laufen | Rest A bzw. B |
| Ziele je Trainingszeile | build_line_parts, build_row_masks | line_parts importiert Helfer aus row_masks (Z. 113, 193) | siehe B-Bündel Zeilenmaske |

## 5. Gruppe 1: bleibt (Kurzliste)

- Sonden (30): arena_block_summary, arena_column_probe, arena_load_bytecheck, arena_round_breakdown, arena_seed_variance, chip_usage_from_arena, column_build_structural_probe, column_completion_gap_probe, row_preference_probe, corpus_diversity_watch, input_range_survey, net_search_divergence, value_tower_move_divergence, swarm_move_agreement, sims_information_check, generator_repro_probe, line_points_probe, line_completion_probe, value_head_buildup, corpus_column_outcome_symmetry_probe, paired_gating_board_calls_bytecheck, round_block_probe, entity_native_margin_parity, entity_infer_parity_bench, referee_arena_summary, selfplay_bitcheck, selfplay_cost_profile, generation_probe_report, g4_probe_chunk_check, g2_probe_chunk_check.
- Gründe: CLAUDE.md/Skills, Importe aus build_line_parts, anchor_arena, verify_frozen_heuristic, aktive Ketten (block_stages ruft round_block_probe und entity_native_margin_parity), Dashboard-Daten (referee_arena_summary).
- Hinweis Rückbau: line_points_probe, line_completion_probe und value_head_buildup stehen in probes/, sind aber Bibliothek für build_line_parts (Knopf laut PR entity_line_parts_value_head E "bleibt"). Aufräum-Option: die vier benutzten Funktionen nach tools/ ziehen.
- Werkzeuge (67 in tools/): alle nicht in A oder B genannten, darunter Hooks-Generatoren, Elo, Backup, Release, epoch_tradeoff_view (Nutzer-Gedächtnisnotiz), die Kalibrierwerkzeuge aus docs/promotion_checklist.md (r4, r4b, r5, platt_fit, platt_fit_dump, gumbel_scale_calibration, build_frozen_golden_probe; ob sie für die Entity-Linie noch gelten, ungeprüft).
- Ketten aktiv (7, nicht anfassen): entity_g4_cold_start.ps1 (Status "laeuft"), entity_g4_train.ps1, entity_g4_cell_arena.ps1 (g4-b05-Arena wartet), entity_g4_cache_watch.ps1, entity_block_stages.ps1, entity_g4_lambda_sweep.ps1, entity_g4_lambda_sweep_remote.md (PR g4_lambda_sweep O).

## 6. Einstufung A (pfadgenau)

### A1 Werkzeuge (11)

| Pfad | Z. | Referenzen | Prereg / Hinweis |
| --- | --- | --- | --- |
| tools/build_cache_serial.py | 73 | size_baseline, Kommentar backup_excludes, PR | cache_build_time E |
| tools/restic_env.sh | 32 | nur PR/EV; die laut Kopf sourcenden tools/restic_*.sh gibt es nicht | code_cleanup_closeout E; falls du `mosaic_restic_env` von Hand nutzt, behalten |
| tools/lib/cpu_free.sh | 79 | nur PR code_cleanup_closeout | kein Skript sourct es |
| tools/build_dose_curve_g2.py | 101 | PR, Rezept-Kommentar | entity_g2_dose_curve E |
| tools/build_train_val_brier_file_sets.py | 178 | PR | entity_g2_lambda_sweep E |
| tools/build_window_entity_g2.py | 155 | Kommentar/Meldung in b07 und target_audit, PR | entity_g2_window E |
| tools/build_window_entity_g2_b07.py | 123 | Berichte, PR, Rezept | entity_g3_window E |
| tools/build_window_entity_g2_chipmem.py | 118 | Kommentar b07, PR, Rezept | entity_g2_window E |
| tools/build_window_entity_g3.py | 356 | Kommentar value_tower_move_divergence, PR, Rezept | entity_g3_window E |
| tools/lambda_by_round_analysis.py | 170 | nur PR entity_value_target | E |
| tools/select_arena_epoch.py | 158 | Docstring lambda_sweep_readout, Bericht, PR | entity_g2_window E; Bündel mit dose_curve_pairs, lambda_sweep_* |

### A2 Sonden in tools/probes/ (54)

Alle: kein Import und kein Aufruf aus einem Werkzeug, das bleibt.

| Pfad (tools/probes/) | Z. | Referenzen | Prereg |
| --- | --- | --- | --- |
| arena_inference_share_probe.py | 139 | PR | arena_concurrent_board_calls U |
| arena_two_process_check.py | 187 | measured_runtimes, PR | ebenso U |
| arena_sequential_stop_replay.py | 65 | PR | entity_value_metric_validation E |
| baseline_vs_dgen.py | 35 | PR | foreign_position_baseline E |
| booked_paired_ubrier.py | 410 | Kommentare, PR | entity_search_generations E |
| chip_round_points.py | 114 | PR | entity_net_tiling E |
| deviate_redraw_acceptance.py | 201 | PR | deviation_diversity_rebuild E |
| dose_curve_pairs.py | 115 | Subprozess aus select_arena_epoch und lambda_sweep_readout (beide A), PR | entity_g2_dose_curve E |
| lambda_sweep_readout.py | 242 | lambda_sweep_recalc | entity_g2_lambda_sweep E |
| lambda_sweep_recalc.py | 148 | PR | entity_g3_window E |
| envelope_profile_fit.py | 237 | PR | entity_g3_experiment_plan E; Hülle wird zurückgebaut (g4-Plan par.12u) |
| frozen_twin_identity.py | 124 | PR | entity_net_tiling E |
| g3_b09_stage2_rule.py | 207 | PR | entity_g3_window E (auch g4-Plan O) |
| game_boundary_heuristic_probe.py | 189 | Kommentar margin_dist.py, PR | entity_value_target E |
| input_block_ablation.py | 190 | measured_runtimes, PR g4 O | entity_search_generations E |
| intermediate_node_sight_probe.py | 658 | Kommentar pending_stage.rs; Import nur aus stack_front (A) | entity_input_sight_gaps E |
| stack_front_sight_probe.py | 565 | PR | ebenso E |
| pending_stage_window_count.py | 151 | PR | ebenso E |
| leaf_sample_scale_fit.py | 298 | PR | entity_value_metric_validation E |
| leaf_value_round_scale_fit.py | 211 | Kommentare in A-Sonden, PR | ebenso E |
| value_offset_game_bootstrap.py | 185 | Kommentar envelope_profile_fit, PR | entity_leaf_value_calibration E |
| value_tower_metric_sweep.py | 226 | PR | entity_value_metric_validation E |
| value_tower_metrics.py | 197 | Import nur aus sweep (A), measured_runtimes | ebenso E |
| value_swap_block_summary.py | 119 | PR | ebenso E |
| win_prob_calibration_slope.py | 146 | PR | entity_shared_base_towers E |
| margin_moments_export_bitcheck.py | 50 | keine gefunden | ebenso E |
| margin_moments_record_probe.py | 256 | PR | ebenso E |
| margin_round_spread.py | 101 | docs/domain_knowledge, PR | ebenso E |
| level_server_fidelity.py | 121 | PR | difficulty_levels E |
| loader_throughput_probe.py | 248 | keine gefunden | Lader-Umbau 2026-12-03, ohne eigene Prereg |
| sparse_policies_check.py | 113 | Kommentar knob_registry/loader_throughput, PR | entity_search_generations E |
| margin_dist_count.py | 201 | docs/solver_inputs_inventory, PR | ebenso E |
| stack_chance_from_arena.py | 108 | PR | ebenso E |
| paired_reference_arena_summary.py | 129 | PR | entity_net_tiling E |
| plan_s_factorial_summary.py | 276 | PR | entity_g3_experiment_plan E (ggf. Vorlage für den g5-Versuchsplan) |
| plan_t_factorial_summary.py | 299 | PR | ebenso E |
| r1_build_value_residual.py | 179 | PR | entity_round1_search_depth E |
| reachability_count_gap.py | 133 | PR | entity_net_tiling E |
| round_block_near_target_probe.py | 685 | PR | entity_leaf_value_calibration E |
| round_margin_distribution_count.py | 316 | Kommentare, PR | entity_round_result_heads E |
| round5_enumeration_probe.py | 301 | Kommentar tiling_enumeration.rs, Test (A3) | entity_net_tiling E |
| tiling_choice_compare.py | 305 | Kommentar lib.rs, PR | entity_net_tiling |
| solver_free_value_gap.py | 99 | Kommentar tiling_module, PR g4 O | entity_net_tiling E |
| solver_value_learnability.py | 584 | Kommentare engine/py, Test (A3) | ebenso E |
| stale_tiling_lock_in_solver_preview.py | 196 | PR | ebenso E |
| states_per_game_probe.py | 171 | keine gefunden | entity_value_target E |
| subsample_mask_equivalence_probe.py | 104 | PR | ebenso E |
| tiling_cell_rows_train.py | 767 | Test (A3), PR | entity_net_tiling E (Trainer der Zell-Variante) |
| tiling_s0_from_arena.py | 215 | Bericht, Kommentar tiling_variants.rs | ebenso E |
| tiling_st_cost_from_arena.py | 171 | Ketten st_cost_gate und b31_st (A4), Test (A3) | ebenso E |
| train_val_brier_readout.py | 368 | env-JSON, measured_runtimes | entity_g2_lambda_sweep E |
| two_pass_arm_cost_probe.py | 246 | PR | entity_g3_experiment_plan E |
| two_pass_mechanism_probe.py | 568 | Test (A3), PR | ebenso E |
| single_pass_target_quality_probe.py | 427 | Import nur aus two_pass_* (A), Test (A3), PR (auch deviation_excursion_benefit O) | ebenso E |

### A3 Tests (6, zusammen mit ihrer Sonde)

| Pfad | Z. |
| --- | --- |
| tools/tests/test_round5_enumeration_probe.py | 162 |
| tools/tests/test_solver_value_learnability.py | 217 |
| tools/tests/test_tiling_cell_rows_train.py | 433 |
| tools/tests/test_tiling_st_cost_probe.py | 54 |
| tools/tests/test_two_pass_mechanism_probe.py | 110 |
| tools/tests/test_single_pass_target_quality_probe.py | 92 |

### A4 Ketten-Dateien (24, alle tools/chains/)

| Pfad | Z. | Beleg "abgeschlossen" |
| --- | --- | --- |
| entity_g2_lambda_sweep_arena.ps1 | 82 | PR g2_window E |
| entity_g2_progress_arena.ps1 | 48 | ebenso |
| entity_g2_train_val_brier_env.json | 33 | mit train_val_brier_readout |
| entity_g3_b31_prior_only_arena.ps1 | 86 | Status fertig (t118/t119); g4-Plan O nennt sie |
| entity_g3_b31_st_arena.ps1 | 97 | Status fertig (t112/t113) |
| entity_g4_absorption.ps1 | 30 | Status fertig; g4-Plan O |
| entity_g4_compare_generation.ps1 | 59 | PR generation_cost E; keine lokale Statusdatei |
| entity_g4_compare_probe_chunk.ps1 | 79 | Status fertig, PR E |
| entity_g4_frozen_tessa.ps1 | 57 | keine lokale Statusdatei; Ergebnis laut g4-Plan par.12d registriert (dort nicht nachgelesen) |
| entity_g4_frozen_tessa_remote.md | 75 | ebenso |
| entity_g4_frozen_tessa_envelope_remote.md | 77 | ebenso |
| entity_g4_redraw_generation.ps1 | 54 | Neuerzeugung abgenommen (PR deviation_excursion_benefit par.11) |
| entity_g4_redraw_generation_remote.md | 66 | ebenso |
| entity_g4_s2_pull_watch.ps1 | 73 | Status g4_s2_pull fertig |
| entity_g4_sims_preview.ps1 | 54 | Status fertig |
| entity_generation_cost_profile.ps1 | 30 | Status fertig, PR E |
| entity_round1_search_depth.ps1 | 47 | Status fertig, PR E |
| entity_st_cost_gate.ps1 | 111 | Status fertig, PR net_tiling E |
| selfplay_thread_scaling.ps1 | 49 | Status fertig, PR E |
| fetch_route_discovery.ps1 | 18 | PR route_discovery E |
| route_discovery_remote.md | 72 | ebenso |
| position_probes_remote.md | 119 | PR excursion_move_choice, foreign_position E |
| entity_g2_b71_report.md | 18 | keine Referenz gefunden |
| entity_g2_b87_arena_report.md | 193 | keine Referenz gefunden |

## 7. Einstufung B (Nutzer-Entscheid)

### B1 Bündel Zeilenmaske (Arme abgeschlossen: b06/b07 gestrichen, b15/b16 ausgewertet; CLAUDE.md "Rückbau gehört zum Verdikt")
Erst `_CacheView`, `check_rounds`, `apply_*_environment` nach build_line_parts ziehen; außerhalb tools/ hängen engine/py/row_mask.py und train.py `--row-mask` daran. PR g4 und deviation_excursion_benefit sind O.
- tools/build_row_masks.py (351)
- tools/tests/test_build_row_masks.py (167), tools/tests/test_row_mask.py (162)
- tools/probes/deviation_dose_count.py (149), tools/probes/deviation_novelty.py (394): nur noch von build_row_masks importiert
- tools/probes/probe_val_data.py (132) + tools/tests/test_probe_val_data.py (45): Importe aus deviation_novelty und solver_free_value_gap

### B2 Bündel Ausflug (Klasse entfällt ab g5; Rückbau "mit dem g5-Rezept", PR deviation_excursion_benefit par.11)
- tools/probes/excursion_contrast_robustness.py (187) + tools/tests/test_excursion_contrast_robustness.py (46)
- tools/probes/excursion_pair_cost.py (420), tools/probes/deviation_cost_distribution.py (389)
- tools/probes/deviate_side_margin_probe.py (213)

### B3 Bündel Stellungs-/Entdeckungs-Sonden (PR excursion_move_choice, foreign_position, route_discovery, tiling_choice_exploration alle E; route_chain_discovery wurde heute noch repariert, `814f8682`)
- tools/probes/position_probe_common.py (246), excursion_move_choice.py (328), foreign_position_baseline.py (334)
- tools/probes/route_discovery.py (401), route_chain_discovery.py (322), tiling_choice_exploration.py (279)
- tools/tests/test_position_probes.py (184), test_route_discovery.py (73), test_route_chain_discovery.py (58), test_tiling_choice_exploration.py (47)

### B4 Sonden zum offenen g4-Plan bzw. zu adaptive_sims (Messung nach Herleitung erledigt)
- tools/probes/averaged_target_gap.py (281), policy_certainty_noise_precheck.py (158), g3_target_noise_floor.py (157, Bibliothek der beiden)
- tools/probes/corpus_completeness_check.py (94) + tools/tests/test_corpus_completeness_check.py (29): evtl. für g5-Korpus wieder gebraucht
- tools/probes/corpus_s0_chip_target_count.py (23), round5_tiling_choice_regret.py (433)
- tools/probes/wegc_forced_site_count.py (138): PR search_prior_divergence_map O, Nr. 3 gemessen
- tools/probes/node_sims_from_arena.py (127): adaptive_sims O, "Wiedervorlage g5"
- tools/probes/entity_capacity_probe.py (350), entity_role_ablation_probe.py (1635) + tools/tests/test_entity_capacity_probe.py (103), test_entity_role_ablation_probe.py (266)
- tools/probes/value_residual_report.py (870) + tools/tests/test_value_residual_report.py (217): **blockiert**, solange tools/tests/test_audit_flat_columns.py, line_completion_probe und value_head_buildup daraus importieren

### B5 Werkzeuge
| Pfad | Z. | Frage an dich |
| --- | --- | --- |
| tools/paired_arena_env_ab.py | 299 | Env-A/B noch gewollt, oder reicht paired_gating mit Specs? Referenzen: working_rules, measured_runtimes, viele E/U-Preregs, Kommentare |
| tools/paired_arena_arm_worker.py | 152 | nur Worker von env_ab |
| tools/hybrid_paired_arena.py | 263 | Hybrid-Suche (PR entity_search_hybrid U); Engine-Einstieg `net_vs_net_arena_match_hybrid` wäre Rückbau-Kandidat mit |
| tools/export_actor_critic_onnx.py (+ tools/probes/actor_critic_parity.py, actor_critic_native_parity.py unter C) | 184 | Akteur/Kritiker hängt noch in engine/src/entity_infer.rs |
| tools/search_trace_export.py | 272 | nur für docs/entity_search_walkthrough.html |
| tools/correct_corpus_k1_k2.py (+ probes/correct_corpus_k1_k2_check.py 106, tests/test_correct_corpus_k1_k2.py 253) | 428 | gibt es noch alte Korpora, die korrigiert werden müssen? docs/architecture_reference nennt beide |
| tools/relabel_drafts_with_net.py | 207 | g4-Plan nennt es als vorhandenes Nachsuch-Werkzeug |
| tools/gating_block_z.py | 117 | Test review2, Preregs v31-v35; pool_arena_cells deckt g4 ab (Gleichwertigkeit ungeprüft) |
| tools/brier_best_checkpoint.py | 110 | docs/pitfalls, PR v35_window E, Test review2 (Test dann kürzen, nicht löschen) |

### B6 Ketten: Vorlagen für g5 bzw. offene Prereg
- tools/chains/entity_g4_generation.ps1 (80), entity_g4_generation_s2_remote.md (204), entity_g4_generation_probe.ps1 (147), entity_g4_probe_chunk.ps1 (69), entity_g4_wheel_bitcheck.ps1 (33)
- tools/chains/entity_g4_promotion.ps1 (54), level_nosearch_arena.ps1 (93, von promotion gerufen)
- tools/chains/entity_g3_diag2_remote.md (63), entity_g3_diag3_remote.md (80)
- tools/chains/entity_g2_tessa_val_eval_env.json (83): von entity_capacity_probe (B4) und select_arena_epoch (A1) genannt

### B7 Berichte in tools/chains/ (Dokumente, keine Skripte)
Nur aus Preregs/Berichten referenziert, also nach deiner Regel löschbar mit Git-Historie; mein Vorschlag ist aber **nach archive/ verschieben**, weil Preregs für Zahlen und Herleitungen dorthin zeigen. entity_gap_report_g4.md (aktueller Lagebericht) und entity_path_to_2000_report.md (vom Skill gap-report genannt) würde ich am Ort lassen.
- entity_g2_b07_report.md (82), b16 (211), b28_tessa (91), b45 (76), b68 (125), b87_seed3 (287), b87_tessa (190), block_arms (306), package (314), stage2_stage3 (349)
- entity_gap_report_g2.md (316), g3 (349), g4 (352), entity_path_to_2000_report.md (233)

## 8. Einstufung C (unsicher)

| Pfad | Z. | Warum |
| --- | --- | --- |
| tools/probes/actor_critic_parity.py | 170 | hängt an B5 (Akteur/Kritiker im Engine-Pfad) |
| tools/probes/actor_critic_native_parity.py | 216 | ebenso |
| tools/probes/entity_row_info_parity.py | 127 | Paritätssonde für eine lebende Eingabe (row info) |
| tools/probes/native_bit_snapshot.py | 105 | wiederverwendbarer Bit-Vergleich nach Umbauten an entity_infer.rs |
| tools/probes/target_audit.py (+ tools/tests/test_target_audit.py 165) | 889 | Netz-Audit "Zielprüfungen"; Turnover-Skill nennt das Audit, nicht diese Datei |
| tools/probes/arena_game_log_mechanisms.py | 145 | in Lageberichten g3/g4 benutzt, ohne Prereg |
| tools/probes/arena_start_stone_and_floor_anatomy.py | 109 | ebenso |
| tools/probes/triangle_hull_coverage_probe.py | 347 | arena_column_probe importiert es (Z. 161); erst mit Hüllen-Rückbau |

## 9. Behalten trotz Sonderlage

- tools/probes/search_prior_divergence_map.py (736) + Test: PR O, Lauf Nr. 1/2/4 wartet auf Freigabe.
- tools/probes/arena_forced_floor_share.py (301): heute entstanden, wird von floor_choice_twin_probe importiert.

## 10. Nebenbefund (außerhalb tools/, nicht geprüft in der Tiefe)

Verweise auf Dateien, die es unter tools/ nicht mehr gibt: docs/generation_naming.md (night_v30_*.sh, night_v29_*.sh, pad_policy_head_export.py), docs/promotion_checklist.md (parity_probe.py), docs/architecture_reference.md (probes/round_transition_leaf_sight_gate.py, ppo/nosearch_match.py), docs/working_rules.md (night_v35_*.sh, tests/train_resume_pause_test.sh), docs/backup_restore.md (mosaic_backup_seed.ps1), Kopfkommentare in build_cache_* und anchor_arena.py (cache_parity_probe, anchor_referee_parity_probe).
