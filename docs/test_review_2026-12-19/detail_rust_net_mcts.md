# Review Rust-Tests engine/src/net_mcts/ (statisch, nichts ausgefuehrt, nichts geaendert)

Stand 2026-12-19, nur gelesen (Read/Grep/git-freie Dateipruefung). KEIN cargo, kein Testlauf. Regel 0: Pruefstellen `datei:zeile` stehen in der Tabelle; ausdruecklich UNGEPRUEFTES ist in Abschnitt "Grenzen" gelistet.

**Grundmenge:** 281 `#[test]` in 3 Dateien (tests.rs 263, dome_dice_chance_tests.rs 11, stack_chance_tests.rs 7; die uebrigen `net_mcts/*.rs` tragen 0, Beleg: `grep -c "#[test]"`). Einheit: Test-Funktionen.

**Summe:** KEEP 84, REDUCE (wegfaltbar, Abdeckung bleibt in einem KEEP-Test) 64, DELETE 133. Soll-n nach Bereinigung = 84 + 1 neuer tabellengetriebener Spec-Test = 85 (von 281; 70 % weniger).

## Wie die Lebendigkeit bestimmt wurde (Pruefstellen)

- **Spec-Scan** (Skript ueber `models/*.spec.json`, n = 149 Dateien, Einheit Spec-Datei; dazu `models/frozen_champions/g3-b18s2/spec.json` und `v35-b16/spec.json`): Felder `implicit_minimax_alpha`, `long_row_init_shaping_w`, `score_utility_c`, `floor_shaping_w`, `envelope_tiling_w`, `envelope_tiling_value_w`, `envelope_flush_w` sind in **0 von 149** Dateien ungleich 0. Live (in 143 von 143 g*-Specs; `envelope_search_c` ungleich 0 nur in 139 von 143): K3-P (`envelope_search_c`, `envelope_projection_mode`, `envelope_hull_form`), `special_row6_w`, `start_by_search`, `node_kind_net_sims`, `pcr_cheap_node_kinds`, `r5_net_sims`, `tiling_value_select`, `stack_chance`; `r5_net_solver` ist in allen g*-Specs ausdruecklich 0 (Netz spielt R5). Optional/Experiment live: `leaf_value_round_scale` (34 Dateien), `tiling_leaf_enumeration` (5), `two_pass_*` (2-3), `world_check` (2), `tree_reuse` (8 nonzero).
- **Rezepte** (`models/entity_g3_generation.recipe.json`, `entity_g4_generation_probe.recipe.json`, jeweils `env`/`common`/`classes`): `MOSAIC_ENTITY_NATIVE=1`, `MOSAIC_SINGLE_PASS_OTHER_VAL=1`, `MOSAIC_R5_NET_SOLVER=0`, `tau_tiebreak_q 2`, `dome_dice` in Klasse `s1-dice`/`s2-dice` -> W-Wuerfel-Pfad lebt, Denial/ISMCTS/Moon-Nachsuche kommen nicht vor.
- **Tote Konstanten:** `VALUE_SHRINK_ENABLED = false` (`net_mcts/leaf_value.rs:205`), `ROUND_TRANSITION_SAMPLING = false` (`net_mcts/knobs.rs:45`), `BATCH_ROOT_EXPANSION = false` (`net_mcts/determinize.rs:53`), `PLATE_SHAPING_ENABLED = cfg!(feature="plate_shaping")` (`shaping.rs:142`, Feature ohne default, `engine/Cargo.toml:37-46`), `ort_cuda_probe` nur Feature (`Cargo.toml:46`).
- **Verdikte** = Zeile 1 der jeweiligen `evaluations/PREREG_*.md` (in der Spalte genannt).

## Tabelle je Testgruppe

| Gruppe | n Tests | Urteil | Soll-n | Begruendung mit Pruefstelle |
|---|---|---|---|---|
| A Sonden, geschlossene Straenge, Feature-Gates | 13 | REDUCE/DELETE (K1/R0/D12) | 1 | **KEEP 1:** reine Funktion der Paar-Zerlegung (Review #11), billig, keine Datei noetig (tests.rs:20) **DELETE 12:** Feature ort_cuda_probe (Cargo.toml:46, im Default-Lauf gar nicht gebaut) bzw. #[ignore]; Strang ENDGUELTIG geschlossen (PREREG_gpu_inference_path.md Z.1, PREREG_async_search.md Z.1); #[ignore] (tests.rs:105/3212/5056/5684/5973), Messsonde bzw. veraltete Schwelle, kein Regressionsschutz; BATCH_ROOT_EXPANSION = false (determinize.rs:53), Arm nie aktiviert ...  |
| B Gumbel-Kern (v_mix, completed-Q, Auswahl, Backprop) | 10 | REDUCE/DELETE (K8/R0/D2) | 8 | **KEEP 8:** schuetzt Gumbel-Wurzelmathematik (gumbel.rs:311 v_mix, :337 completed_q, :519 improved_policy, :612 select, :440 backprop); schuetzt gumbel_top_m_for_budget (gumbel.rs:128), live ueber node_kind_net_sims-Budgets; Suchseed-Ableitung (Reproduzierbarkeit der Partien, net_mcts.rs:28) **DELETE 2:** Tautologie: rechnet die Formel von gumbel_sigma (gumbel.rs:291) im Test nach bzw. prueft nur rand-Determinismus (tests.rs:658,669)  |
| C Implicit-Minimax (alpha=0) | 10 | DELETE (K0/R0/D10) | 0 | **DELETE 10:** implicit_minimax_alpha in 0 von 149 Spec-Dateien ungleich 0 (Skript ueber models/*.spec.json); PREREG_implicit_minimax_backup.md Z.1 "kein Gewinn", alpha 0,0  |
| D Denial-Tiebreak E3 und Stoerfenster-Probe | 23 | DELETE (K0/R0/D23) | 0 | **DELETE 23:** PREREG_denial_tiebreak.md Z.1 "E3 GESCHEITERT"; MOSAIC_DENIAL_TIEBREAK_EPS Default 0 (denial.rs:14), in keiner Spec und in den zwei gelesenen g3/g4-Rezepten nicht gesetzt; color_denial_probe UEBERHOLT (PREREG_opponent_disruption_v2.md Z.1); pinnt Konstanten toter Knoepfe (Floor-W, Denial-eps, ISMCTS-k, tau) auf ihren Default: Tautologie (tests.rs:202)  |
| E Langreihen-Init, K1 Score-Utility, K4 Rundenschaetzer, K6 Spezial-Freischaltung | 19 | DELETE (K0/R0/D19) | 0 | **DELETE 19:** Feld in 0 von 149 Spec-Dateien ungleich 0 bzw. in keiner Spec; Verdikte: PREREG_long_row_payoff.md Z.1 "B1 NEGATIV", PREREG_saturating_score_utility.md Z.1 "NEIN", PREREG_round_estimate_leaf_term.md Z.1 "SCHADET", PREREG_special_tile_yield.md Z.1 "K6 schadet"  |
| F Spec- und Env-Parser (SearchConfig::from_spec_file / from_env) | 39 | REDUCE/DELETE (K4/R31/D4) | 5 | **KEEP 4:** Vorfall 2026-08-26: Spec muss ANKOMMEN, nie still als hv1 laufen (tests.rs:1521-1530 Doc); Happy-Path ueber den vollen Pflichtfeld-Satz (11 asserts); Basis aller Spec-Pruefungen; unbekanntes Feld = harter Fehler (haelt die Spec ehrlich) ... **REDUCE 31:** je ein Feld "optional + validiert" mit demselben 25-35-Zeilen-Boilerplate (SPEC_MIN_FIELDS + write-Closure); in EINEN tabellengetriebenen Test (Feld, ok-Wert, Fehlwerte) zusammenfassen **DELETE 4:** pinnt Defaults (single_pass/r5 = Bestand): Tautologie, Defaults stehen im Tabellentest (tests.rs:2373); Knopf tot, in keiner Spec: round_net_sims (abgeloest durch node_kind_net_sims; PREREG_entity_search_knobs.md Z.1 "Sims je Runde 50/150/700/700 verliert"), round_transition_leaf (PREREG_round_transition_search_sampling.md Z.1 "Variante B NEGATIV"), return_order_mode (PREREG_dome_return_order.md Z.1 "TRAEGT nein"; nur 3 Spec-Dateien, keine g*) Verdichten: ca. 35 Tests, jeder mit gleichem Boilerplate (`SPEC_MIN_FIELDS` tests.rs:~1570 + `write`-Closure). Soll: 4 vorhandene KEEP + 1 neuer Tabellentest (Feld, ok-Wert, Fehlwerte, "fehlt = Bestand"). Hauptschutz bleibt der Vorfall 2026-08-26 (Spec darf nie still als hv1 laufen). |
| G Mondstapel-Reihenfolge (Fan-out, Nachsuche, Weg C) | 15 | REDUCE/DELETE (K4/R1/D10) | 4 | **KEEP 4:** Weg-A-Tor (ChooseMoonTop; node_kind moon_order=96 in jeder g*-Spec): Praedikat = Permutationstor; Fan-out (Default 1 = live): eindeutige Permutationen; Fan-out-Prior: Plackett-Luce summiert zu 1 ... **REDUCE 1:** Monotonie-Sanity; durch Summen-Test und Fan-out-Default-Test mit abgedeckt **DELETE 10:** variants=0 / =2 (Nachsuche) / scale / diag: Nachsuche "traegt NICHT" (PREREG_moon_stack_order.md par.9h Z.748), Weg C "GESTRICHEN" (par.11 Z.1242); moon_order_variants in keiner Spec-Datei  |
| H Kandidatenaufbau (build_untried_actions) | 4 | REDUCE (K3/R1/D0) | 3 | **KEEP 3:** Cutoff + Fan-out-Masse (node.rs:203); ChooseDomeSlot-Priors unabhaengig (Kuppelplatten-Entscheid, eigene Aktions-IDs); DrawStack-Kandidaten tragen Masse **REDUCE 1:** Doppelung: beide pruefen Summe in [CUTOFF,1]; Kappung in priors_reach_cutoff mit abdecken  |
| I Blatt-Stichprobe (MOSAIC_LEAF_SAMPLE_K, Messinstrument) | 3 | REDUCE (K2/R1/D0) | 2 | **KEEP 2:** Perspektive/Tiefe des Samplers auf kleinem Baum, exakte Werte; zweiter Blattwert/Einpass-Nullsumme am echten Baum (two_pass_mechanism_probe.py nutzt den Einstieg) **REDUCE 1:** Algorithm R, 2000x200-Zufallsschleife fuer einen Standardalgorithmus; Instrument zu (PREREG_entity_value_metric_validation.md Z.1 "Abgeschlossen 2026-12-14")  |
| J Blattwert-Lesung, Perspektive, Margin | 6 | REDUCE (K5/R1/D0) | 5 | **KEEP 5:** Perspektive net_margin_leaf (Vorzeichen, Spielerindex); Wurzelmittel mit Zaehler; Momente nur wenn vorhanden ... **REDUCE 1:** gleiches Muster wie leaf_margin_moments_read_only_when_present (beide pruefen "Suchwert unberuehrt"); zusammenlegen  |
| K Einpass-/Zweipass-Blattwert (E1, S-Arm) | 4 | REDUCE (K3/R1/D0) | 3 | **KEEP 3:** Einpass ist Nullsumme, kein geflippter Pass (leaf_eval.rs:335); Zweipass-Symmetrie (S-Arm, g4-Erzeugung); two_pass_max_depth begrenzt zweiten Pass nach Ply **REDUCE 1:** Randfall (depth 0 = Wurzel allein, Baum = Stock) in two_pass_max_depth_limits_second_pass_by_ply einfaltbar  |
| L Determinisierung / Informationsmengen / ISMCTS-Wald / Root-Report | 11 | REDUCE/DELETE (K6/R0/D5) | 6 | **KEEP 6:** Betrachter-bewusste Wurzel-Determinisierung (eigener Block bleibt, fremder gemischt); Aufrufer start_placement.rs:279 live. Test heisst nach totem Nachsuche-Arm: umbenennen; determinize_root_for(None) = Stock, inkl. RNG-Verbrauch (Bit-Identitaet); Wald mit n=1 = Einzelbaum (k=1 ist der Produktionspfad: net_mcts.rs:1654/1683) ... **DELETE 5:** k>1 (ISMCTS): PREREG_ismcts_determinizations.md Z.1 "Mitteln ueber Welten schadet aktiv"; num_determinizations() = 1 (determinize.rs:245)  |
| M Sim-Budget (node_kind, PCR, R5) | 8 | REDUCE/DELETE (K5/R2/D1) | 5 | **KEEP 5:** Knotenart-Klassifikation (node_kind_net_sims in 143 von 149 Spec-Dateien); Sims je Knotenart ersetzen Basis in R1-4; PCR-Billigzweig je Knotenart (pcr_cheap_node_kinds in 143 von 149 Spec-Dateien) ... **REDUCE 2:** Gegenprobe zu r5_switch_gates_the_solver_per_side (gleiches Tor, andere Stellung); einfaltbar; prueft nur das Format einer Logzeile (node_sims_diag.rs) **DELETE 1:** round_net_sims abgeloest durch node_kind_net_sims, in keiner Spec  |
| N Tiling im Blatt (ST/SR5, tiling_leaf_*) | 7 | REDUCE (K3/R4/D0) | 3 | **KEEP 3:** ST-Blatt aus: bitidentisch (tiling_leaf.rs:243); ST nimmt das Maximum ueber die eigenen Abschluesse (g3-b30s1_st.spec.json: tiling_leaf_enumeration 1); SR5: beste Endwertung (SR5 eingetaktet, PREREG_entity_net_tiling.md Z.576-586) **REDUCE 4:** Aus-/Negativfaelle ("laesst R5/Drafting in Ruhe"): in die Aus-Identitaet einfaltbar; Zaehler/Logzeile (Diagnostik)  |
| O Rundenuebergang-Blatt Variante B | 3 | DELETE (K0/R0/D3) | 0 | **DELETE 3:** ROUND_TRANSITION_SAMPLING = false (knobs.rs:45); round_transition_leaf 0 in jeder Spec; PREREG_round_transition_search_sampling.md Z.1 "Blatt (Variante B) NEGATIV"  |
| P Startsetzung per Suche (start_by_search=1 in 148 von 148 Spec-Dateien mit dem Feld) | 3 | REDUCE/DELETE (K2/R0/D1) | 2 | **KEEP 2:** Aktions-IDs der Startsetzung = action_to_id; Priors aus Sicht des SETZENDEN (Perspektive) **DELETE 1:** pinnt Default 0, aber alle Specs setzen 1: Tautologie (tests.rs:4339)  |
| Q Weltencheck, Diagnoseeinstiege, Netzpfad | 10 | REDUCE/DELETE (K8/R1/D1) | 8 | **KEEP 8:** Ast W OFFEN (PREREG_entity_search_knobs.md Z.1): Wurzelfilter auf Finalisten; world_check aus/Schatten: Zug unveraendert; Blatt-Bericht Einpass/Zweipass (two_pass_mechanism_probe.py nutzt ihn) ... **REDUCE 1:** Rauchtest, durch entity_native_matches_tract_on_fixture_states und k7_net_without_moon_loads_and_searches abgedeckt **DELETE 1:** Ausspiel-Einstieg fuer abgeschlossene Probe value_tower_move_outcome.py (PREREG_entity_value_metric_validation.md Z.1 "Abgeschlossen 2026-12-14"); Wert gering  |
| R Value-Shrink, Floor-Shaping, Plattenshaping | 12 | REDUCE/DELETE (K1/R0/D11) | 1 | **KEEP 1:** Floor-Delta (Ego-Sicht, Nullsumme); floor_shaping_w = 0 in allen g*-Specs, ohne Feld gilt 0,3 (leaf_value.rs:151) **DELETE 11:** VALUE_SHRINK_ENABLED = false (leaf_value.rs:205), A/B negativ (Doc leaf_value.rs:180ff); opp_bias=2 nie genutzt (Default 1,0); Env-Muster-Pin = Tautologie; Cargo-Feature plate_shaping aus (Cargo.toml:44), PLATE_SHAPING_ENABLED = cfg!(feature) (shaping.rs:142); A/B nicht signifikant  |
| S Wertungsplatten-/Ownership-Shaping (Default aus, NEGATIV/UEBERHOLT) | 27 | REDUCE/DELETE (K2/R0/D25) | 2 | **KEEP 2:** Identitaets-Waechter der Kette in net_leaf_eval (leaf_eval.rs:424-425 ruft apply_scoring_shaping immer); ein Test genuegt; Identitaets-Waechter der Ownership-Stufe in net_leaf_eval **DELETE 25:** PREREG_scoring_plate_injection.md Z.1 "NEGATIV", PREREG_shaping_scale_per_round.md Z.1 "Injektionslinie ... zu Ende gemessen"; MOSAIC_WERTUNG_SHAPING_W Default 0, in keiner Spec; Ownership: PREREG_ownership_consumer.md Z.1 "UEBERHOLT ... in allen Formen negativ" Code lebt noch in `net_leaf_eval` (leaf_eval.rs:424-425), laeuft aber auf Identitaet (w=0). Zwei Identitaets-Waechter genuegen; der Rest gehoert zusammen mit dem Code zurueckgebaut (CLAUDE.md "Rueckbau gehoert zum Verdikt"). |
| T Aggressions-Blend (GUI-Regler /api/aggression), f64-Env-Leser, Value-Kalibrierung | 34 | REDUCE/DELETE (K10/R19/D5) | 10 | **KEEP 10:** w=0 ignoriert Punkte/Opp-Kopf vollstaendig (Default-Pfad jeder Suche, leaf_eval.rs:141); Blend-Formel von Hand (GUI-Regler live: server.py:1914); opp_aware_points_utility: Handrechnung ... **REDUCE 19:** fehlender Opp-Kopf: Fallback; durch w_zero-/full_blend-Test mit abgedeckt; vier Varianten derselben Formel (Klemmung, Nulleingaben, lambda hoch/negativ): Handrechnung genuegt; Klemmung w / lambda / Randwerte: ein Klemmtest genuegt ... **DELETE 5:** pinnt Default 0 / Identitaet (Tautologie); Env-Leser der Kalibrierung: dreimal derselbe read_f64_env-Pfad, MOSAIC_VALUE_CAL_* nie gesetzt Blend per GUI-Regler live (`server.py:1914`), Default 0 und PREREG_task28 ohne signifikanten Arm; Kalibrierung A/B (`MOSAIC_VALUE_CAL_*`) in keiner Spec: Eigenschaftstest statt 15 Einzelfaelle. |
| U Blattwert-Skala je Runde (leaf_value_round_scale, in 34 von 34 Spec-Dateien mit dem Feld nonzero) | 2 | KEEP (K2/R0/D0) | 2 | **KEEP 2:** scale_leaf_value_for_round: Formel, Rundenwahl, Reihenfolge; Wirkort am echten Netz (#[ignore], braucht Champion-Datei; entscheiden: un-ignorieren oder durch Fixture-Variante ersetzen)  |
| W Wuerfel-Kuppelplatten (dome_dice_chance_tests.rs) | 11 | REDUCE/DELETE (K10/R0/D1) | 10 | **KEEP 10:** W-Knoten: genau eine Plattenkante, Prior-Summe (chance.rs/node.rs build_untried_actions_dice :246); Informationsvernichtung ABSICHTLICH, schuetzenswert; Wurzel W vs G am echten Netz; dome_dice_last_round (g3-Rezept: dome_dice_last_round 1, models/entity_g3_generation.recipe.json) ... **DELETE 1:** laeuft mit set_dice_tree_features_for_test(widening:false) (dome_dice_chance_tests.rs:267); Produktion hat immer widening an (chance.rs:116-125): getestet wird eine Nicht-Produktionsform  |
| X Stapel-Zufallsknoten K6 + Reuse (stack_chance_tests.rs) | 7 | REDUCE (K5/R2/D0) | 5 | **KEEP 5:** stack_chance in 143 von 149 Spec-Dateien = 1; Ausgaenge folgen Typanteilen; INFORMATIONSMENGE des Ziehenden (symmetrischer Defekt unsichtbar fuer Arena): besonders schuetzenswert ... **REDUCE 2:** Spec-Feld optional 0/1: in den Spec-Tabellentest; Format einer Logzeile  |

## Konkrete Testnamen

### A Sonden, geschlossene Straenge, Feature-Gates

**DELETE (12):** `ort_cuda_matches_tract_gumbel_root_selection`, `ort_cuda_single_deviation_gap_diagnostic`, `ort_cuda_topm_distribution_vs_selfcontrol`, `interleaved_matches_synchronous_gumbel_root_selection`, `interleaved_throughput_vs_synchronous`, `part_e_net_half_oracle_agreement_probe`, `part2_leaf_generation_rate_probe`, `batch_root_expansion_latency_bench`, `net_leaf_eval_sign_mostly_agrees_with_exact_dfs_ground_truth`, `win_p_leaf_source_per_net_kind_on_real_nets`, `batched_root_expansion_matches_sequential_within_tolerance`, `batched_pair_keeps_opp_points`

**KEEP (1):** `split_batched_pair_keeps_opp_points_column`

### B Gumbel-Kern (v_mix, completed-Q, Auswahl, Backprop)

**DELETE (2):** `gumbel_sigma_matches_formula_directly`, `sample_gumbel_is_reproducible_with_fixed_seed`

**KEEP (8):** `v_mix_falls_back_to_node_own_value_when_no_child_visited`, `v_mix_matches_hand_computed_example_with_two_visited_children`, `completed_q_uses_own_q_for_visited_and_v_mix_for_unvisited`, `improved_policy_sums_to_one_and_matches_hand_example`, `gumbel_select_child_can_pick_a_strongly_preferred_unvisited_candidate_over_existing_children`, `backprop_path_updates_visits_value_and_im_value_together`, `gumbel_top_m_for_budget_unchanged_at_400_and_600_sims`, `derive_search_seed_is_deterministic_and_spreads_move_index`

### C Implicit-Minimax (alpha=0)

**DELETE (10):** `mix_q_with_implicit_minimax_is_identity_at_alpha_zero`, `mix_q_with_implicit_minimax_blends_at_nonzero_alpha`, `update_im_value_backup_picks_the_movers_best_visited_child_full_vector`, `update_im_value_backup_ignores_unvisited_children`, `completed_q_per_candidate_mixed_matches_plain_at_alpha_zero`, `completed_q_per_candidate_mixed_differs_from_plain_at_nonzero_alpha`, `search_config_with_different_alpha_in_same_process_yields_different_selection`, `search_config_from_env_defaults_to_zero_alpha`, `search_config_from_env_reads_set_value`, `read_f64_env_implicit_minimax_a_default_and_parsing`

### D Denial-Tiebreak E3 und Stoerfenster-Probe

**DELETE (23):** `opp_points_forecast_uses_own_opp_head_when_child_mover_equals_root_player`, `opp_points_forecast_uses_own_points_head_when_child_mover_is_the_opponent`, `opp_points_forecast_is_none_when_the_needed_head_is_missing_on_the_child`, `denial_tiebreak_eps_zero_returns_baseline_unchanged_byte_identical`, `denial_tiebreak_swaps_to_lower_opp_points_inside_the_window`, `denial_tiebreak_ignores_candidates_outside_the_window`, `denial_tiebreak_single_child_returns_baseline_unchanged`, `denial_tiebreak_missing_opp_head_is_inert_and_does_not_touch_counters`, `denial_uncert_qualifies_rejects_candidate_with_too_few_visits`, `denial_uncert_qualifies_accepts_candidate_inside_the_se_window`, `denial_uncert_qualifies_rejects_candidate_outside_the_se_window`, `denial_uncert_qualifies_with_z_zero_only_the_winner_itself_qualifies`, `denial_uncert_qualifies_handles_zero_visits_and_zero_se_edge_cases`, `denial_tiebreak_config_panics_when_both_mechanisms_are_set`, `denial_tiebreak_config_allows_either_mechanism_alone_or_neither`, `denial_tiebreak_uncert_z_zero_returns_baseline_unchanged_byte_identical`, `denial_tiebreak_uncert_swaps_to_lower_opp_points_inside_the_se_window`, `denial_tiebreak_uncert_visit_gate_excludes_low_visit_candidate`, `denial_tiebreak_uncert_missing_opp_head_is_inert_and_does_not_touch_counters`, `color_denial_probe_z_zero_counts_nothing`, `color_denial_probe_counts_windows_and_disruptability`, `color_denial_probe_rejects_disruption_move_that_fills_the_floor_line`, `env_knoepfe_defaults_sind_bestandsverhalten`

### E Langreihen-Init, K1 Score-Utility, K4 Rundenschaetzer, K6 Spezial-Freischaltung

**DELETE (19):** `long_rows_started_is_a_step_function_not_a_ramp`, `long_row_init_delta_is_zero_sum_between_egos`, `long_row_init_scale_matches_floor_term_shift_magnitude`, `score_utility_term_is_zero_at_root_margin_and_antisymmetric`, `score_utility_term_matches_prereg_examples`, `score_margin_points_matches_points_to_pts_and_flags_clamp`, `with_root_margin_is_identity_when_c_is_zero_and_flips_for_player_one`, `apply_score_utility_is_zero_sum_perspective_aware_and_clamped`, `search_config_from_env_score_utility_defaults`, `search_config_from_env_score_utility_reads_set_values`, `search_config_from_spec_file_validates_score_utility_b`, `sanitized_score_utility_b_falls_back_on_non_positive`, `round_estimate_shift_is_zero_when_off_or_in_round_five_and_bounded_by_c`, `round_estimate_points_matches_player_total_parts_and_is_off_at_c_zero`, `search_config_from_spec_file_takes_round_estimate_knobs_as_optional_fields`, `special_unlock_shift_is_zero_when_off_and_is_antisymmetric`, `special_unlock_shift_state_uses_board_progress_and_is_off_at_w_zero`, `search_config_from_spec_file_takes_special_unlock_knobs_as_optional_fields`, `search_config_from_spec_file_takes_cell_knobs_as_optional_fields`

### F Spec- und Env-Parser (SearchConfig::from_spec_file / from_env)

**DELETE (4):** `single_pass_and_r5_defaults_are_the_stock_behaviour`, `search_config_spec_round_net_sims_is_optional_and_validated`, `search_config_spec_round_transition_leaf_is_optional_and_validated`, `search_config_from_spec_file_takes_return_order_mode_as_optional_field`

**REDUCE (wegfalten) (31):** `search_config_spec_tau_tiebreak_q_is_optional_and_validated`, `search_config_spec_net_tiling_tiebreak_is_optional_and_validated`, `search_config_spec_floor_shaping_w_is_optional_and_validated`, `search_config_spec_tiling_value_select_is_optional_and_validated`, `search_config_spec_leaf_value_round_scale_is_optional_and_validated`, `search_config_spec_tiling_policy_is_optional_and_validated`, `search_config_spec_chip_policy_prior_is_optional_and_validated`, `search_config_spec_round5_tiling_enumeration_is_optional_and_validated`, `search_config_spec_tiling_leaf_enumeration_is_optional_and_validated`, `search_config_spec_tiling_leaf_round5_is_optional_and_needs_st`, `search_config_spec_single_pass_and_r5_fields_are_optional_and_validated`, `search_config_spec_r5_solver_fields_are_optional_and_validated`, `search_config_spec_r5_net_sims_is_optional_and_validated`, `search_config_spec_node_kind_net_sims_is_optional_and_validated`, `search_config_spec_pcr_cheap_node_kinds_is_optional_and_validated`, `search_config_spec_world_check_fields_are_optional_and_validated`, `search_config_from_spec_file_takes_start_by_search_as_optional_field`, `search_config_from_spec_file_rejects_projection_mode_out_of_range`, `search_config_from_spec_file_validates_envelope_hull_form`, `search_config_from_spec_file_validates_special_row6_w`, `search_config_from_spec_file_rejects_short_envelope_profile`, `search_config_from_spec_file_requires_score_utility_fields`, `search_config_from_env_envelope_defaults_and_profile`, `search_config_from_spec_file_rejects_unknown_variant`, `search_config_from_spec_file_requires_variant_field`, `search_config_from_spec_file_rejects_missing_file`, `search_config_from_spec_file_rejects_pre_rename_names`, `search_config_from_spec_file_accepts_hv3`, `tau_tiebreak_q_env_text_is_sanitized`, `single_pass_split_warns_only_on_mismatch`, `r5_net_sims_with_solver_on_warns_but_loads`

**KEEP (4):** `search_config_from_spec_file_rejects_hv2_variant`, `search_config_from_spec_file_accepts_hv1`, `search_config_from_spec_file_rejects_unknown_field`, `search_config_spec_two_pass_fields_are_optional_validated_and_exclusive`

### G Mondstapel-Reihenfolge (Fan-out, Nachsuche, Weg C)

**DELETE (10):** `build_untried_actions_moon_order_variants_off_yields_canonical_order_only`, `build_untried_actions_moon_order_post_search_does_not_fan_out`, `moon_order_post_search_gate_opens_only_for_value_two`, `moon_order_scale_factor_falls_with_the_round_and_is_clamped`, `moon_order_diagnostics_reset_on_read`, `choose_moon_order_with_picks_the_order_the_evaluator_prefers`, `read_moon_order_variants_env_defaults_to_fan_out_and_rejects_invalid`, `read_moon_order_search_sims_env_defaults_and_rejects_invalid`, `search_config_from_spec_file_takes_moon_order_variants_as_optional_field`, `search_config_from_spec_file_takes_moon_order_search_sims_as_optional_field`

**REDUCE (wegfalten) (1):** `plackett_luce_prefers_higher_scored_color_first`

**KEEP (4):** `moon_order_choice_predicate_matches_unique_moon_orders`, `unique_moon_orders_dedups_repeated_colors`, `plackett_luce_probs_sum_to_one_over_all_unique_orders`, `build_untried_actions_moon_order_variants_default_is_the_fan_out_bestand`

### H Kandidatenaufbau (build_untried_actions)

**REDUCE (wegfalten) (1):** `build_untried_actions_truncates_long_tail_for_peaked_policy`

**KEEP (3):** `build_untried_actions_priors_reach_cutoff_and_expand_moon_orders`, `build_untried_actions_dome_slot_candidates_get_independent_direct_priors`, `build_untried_actions_draw_stack_candidates_carry_positive_mass`

### I Blatt-Stichprobe (MOSAIC_LEAF_SAMPLE_K, Messinstrument)

**REDUCE (wegfalten) (1):** `leaf_reservoir_slot_fills_k_and_is_deterministic`

**KEEP (2):** `leaf_sampler_depth_and_perspective_on_small_tree`, `leaf_sampler_other_value_source_and_value_on_real_tree`

### J Blattwert-Lesung, Perspektive, Margin

**REDUCE (wegfalten) (1):** `leaf_win_prob_reads_value_p_only_when_present`

**KEEP (5):** `net_margin_leaf_sign_and_perspective`, `root_margin_mean_divides_by_contributing_visits`, `leaf_margin_moments_read_only_when_present`, `net_leaf_eval_is_invariant_to_which_player_is_flagged_current`, `net_eval_failure_counter_counts_and_resets`

### K Einpass-/Zweipass-Blattwert (E1, S-Arm)

**REDUCE (wegfalten) (1):** `two_pass_max_depth_tree_matches_stock_and_depth_zero_is_root_only`

**KEEP (3):** `single_pass_leaf_skips_the_flipped_pass_and_is_zero_sum`, `two_pass_symmetric_leaf_is_zero_sum_average_of_both_passes`, `two_pass_max_depth_limits_second_pass_by_ply`

### L Determinisierung / Informationsmengen / ISMCTS-Wald / Root-Report

**DELETE (5):** `build_determinized_forest_draws_three_different_determinizations_at_n_equals_3`, `average_completed_q_policy_averages_matching_actions_across_worlds`, `average_completed_q_raw_averages_raw_q_without_renormalizing_to_one`, `aggregate_root_child_stats_sums_visits_and_weighted_averages_q_across_worlds`, `split_sims_across_worlds_puts_remainder_on_first_world`

**KEEP (6):** `moon_post_search_determinizes_for_the_mover_not_for_the_player_to_move`, `determinize_root_for_none_is_the_stock_determinization`, `build_determinized_forest_with_n_equals_1_matches_single_tree_stats_and_policy`, `root_completed_q_policy_pairs_each_action_with_its_own_probability`, `root_completed_q_raw_reports_own_q_for_visited_and_vmix_for_unvisited_in_policy_order`, `root_report_chosen_equals_arena_choice`

### M Sim-Budget (node_kind, PCR, R5)

**DELETE (1):** `round_net_sims_replaces_base_only_in_rounds_1_to_4`

**REDUCE (wegfalten) (2):** `r5_switch_off_searches_round5_with_the_net`, `node_sims_diag_line_only_when_configured`

**KEEP (5):** `node_kind_of_classifies_each_kind`, `node_kind_net_sims_replaces_base_per_node_kind_in_rounds_1_to_4`, `pcr_cheap_base_sims_allocates_node_kinds_only_with_field`, `r5_net_sims_applies_only_in_round5_with_net_search`, `r5_switch_gates_the_solver_per_side`

### N Tiling im Blatt (ST/SR5, tiling_leaf_*)

**REDUCE (wegfalten) (4):** `tiling_leaf_leaves_round_five_and_drafting_nodes_alone`, `tiling_leaf_round5_off_leaves_round_five_alone`, `tiling_leaf_search_counts_arrivals_and_formats_the_line`, `tiling_leaf_line_format`

**KEEP (3):** `tiling_leaf_off_or_without_context_is_bit_identical`, `tiling_leaf_takes_the_maximum_over_the_own_completions`, `tiling_leaf_round5_takes_the_best_final_score_completion`

### O Rundenuebergang-Blatt Variante B

**DELETE (3):** `round_transition_leaf_off_is_bit_identical_and_draws_no_rng`, `round_transition_leaf_on_evaluates_the_next_round_state`, `round_transition_leaf_context_draws_exactly_one_number`

### P Startsetzung per Suche (start_by_search=1 in 148 von 148 Spec-Dateien mit dem Feld)

**DELETE (1):** `start_by_search_is_off_by_default`

**KEEP (2):** `start_action_ids_match_action_to_id`, `start_placement_priors_use_the_placing_players_view`

### Q Weltencheck, Diagnoseeinstiege, Netzpfad

**DELETE (1):** `playout_from_state_completes_is_deterministic_and_rejects_illegal_first_move`

**REDUCE (wegfalten) (1):** `entity_native_search_step_runs`

**KEEP (8):** `world_check_root_filter_restricts_root_to_finalists`, `world_check_off_and_shadow_keep_the_move_and_shadow_records_entries`, `leaf_children_report_modes_share_mover_pass`, `restore_round_dome_count_repairs_reconstruction_and_keeps_real_states`, `k7_net_without_moon_loads_and_searches`, `entity_native_matches_tract_on_fixture_states`, `hybrid_search_with_equal_nets_matches_plain_search`, `gumbel_trace_collection_does_not_change_search`

### R Value-Shrink, Floor-Shaping, Plattenshaping

**DELETE (11):** `value_shrink_per_round_table_is_monotone_and_normalized`, `value_shrink_weight_maps_round_number_and_clamps_out_of_range`, `apply_value_shrink_matches_current_toggle_state`, `round1_weight_pulls_harder_toward_half_than_round5_weight`, `floor_shaping_additive_is_unaffected_by_shrink_when_applied_after_it`, `floor_shaping_delta_ego_bias_two_doubles_opp_term`, `floor_shaping_opp_bias_default_is_env_knob_pattern`, `plate_shaping_delta_matches_scoring_progress_difference`, `plate_shaping_disabled_is_exact_identity`, `plate_shaping_marginal_isolates_parent_baseline`, `plate_shaping_disabled_search_matches_pre_task93_tree`

**KEEP (1):** `floor_shaping_delta_ego_bias_one_matches_legacy_delta`

### S Wertungsplatten-/Ownership-Shaping (Default aus, NEGATIV/UEBERHOLT)

**DELETE (25):** `scoring_shaping_defaults_reproduce_existing_behavior`, `apply_scoring_shaping_with_zero_weight_is_exact_identity`, `net_leaf_eval_matches_pre_scoring_shaping_path_when_weight_is_zero`, `apply_scoring_shaping_with_is_per_player_absolute_not_ego_only`, `apply_scoring_shaping_with_both_sides_gain_no_antisymmetry`, `apply_scoring_shaping_with_rejects_difference_form_same_margin_different_level`, `apply_scoring_shaping_with_clamps_extreme_shifts_to_unit_interval`, `scoring_scale_profile_active_defaults_to_off`, `scoring_scale_for_round_is_always_the_old_constant_with_inactive_profile`, `scoring_scale_for_round_follows_par4_with_active_profile`, `scoring_scale_for_round_clamps_outside_1_to_5`, `apply_scoring_shaping_full_with_inactive_profile_reproduces_old_formula_bit_exactly`, `apply_scoring_shaping_full_with_active_profile_changes_the_result`, `apply_scoring_shaping_full_floor_and_tiling_term_stay_on_flat_denominator_with_active_profile`, `alte_unlock_knoepfe_sind_zurueckgebaut`, `merged_shaping_is_exact_identity_by_default`, `set_game_shaping_weight_overrides_default_but_only_on_the_setting_thread`, `net_leaf_eval_matches_pre_unlock_shaping_path_when_weight_is_zero`, `net_leaf_eval_matches_pre_ownership_shaping_path_when_weight_is_zero`, `ownership_shaping_tolerates_missing_and_too_narrow_head`, `ownership_shaping_returns_exactly_the_prereg_formula_and_the_right_half`, `ownership_knobs_default_to_off_weight_and_unit_criteria`, `ownership_scale_defaults_to_scoring_shaping_scale_per_criterion`, `ownership_shaping_full_with_default_denominator_reproduces_old_formula_bit_exactly`, `ownership_scale_je_kriterium_aendert_den_shift_gegenueber_flachem_default`

**KEEP (2):** `scoring_shaping_disabled_by_default_is_exact_identity`, `ownership_shaping_is_exact_identity_by_default`

### T Aggressions-Blend (GUI-Regler /api/aggression), f64-Env-Leser, Value-Kalibrierung

**DELETE (5):** `points_utility_w_and_aggr_lambda_default_to_zero`, `value_cal_a_and_b_default_to_identity`, `read_f64_env_value_cal_a_default_and_parsing`, `read_f64_env_value_cal_b_default_and_parsing`, `read_f64_env_value_cal_invalid_falls_back_to_documented_default`

**REDUCE (wegfalten) (19):** `blended_leaf_win_prob_with_missing_opp_head_falls_back_to_legacy`, `opp_aware_points_utility_clamps_to_valid_tanh_range`, `opp_aware_points_utility_zero_inputs_yield_midpoint`, `opp_aware_points_utility_higher_lambda_lowers_utility_for_positive_opp`, `opp_aware_points_utility_negative_opp_with_lambda_raises_utility`, `set_aggression_params_clamps_w_to_zero_one`, `set_aggression_params_clamps_lambda_aggr_to_zero_five`, `set_aggression_params_boundary_values_are_kept_unclamped`, `read_f64_env_missing_var_yields_default`, `read_f64_env_negative_and_whitespace_values_are_parsed`, `read_f64_env_empty_value_falls_back_to_default_no_panic`, `calibrate_win_prob_with_identity_at_exact_boundaries`, `calibrate_win_prob_with_b_greater_than_one_stretches_above_half`, `calibrate_win_prob_with_b_greater_than_one_stretches_below_half`, `calibrate_win_prob_with_b_less_than_one_shrinks_toward_half`, `calibrate_win_prob_with_positive_a_shifts_up`, `calibrate_win_prob_with_negative_a_shifts_down`, `blended_leaf_win_prob_with_applies_calibration_to_wr_when_w_is_zero`, `blended_leaf_win_prob_with_default_calibration_matches_pre_task30_result`

**KEEP (10):** `blended_leaf_win_prob_with_w_zero_ignores_points_and_opp_entirely`, `blended_leaf_win_prob_with_full_blend_matches_hand_calculation`, `opp_aware_points_utility_matches_hand_calculation`, `set_aggression_params_round_trips_valid_values`, `set_aggression_params_non_finite_inputs_fall_back_to_zero`, `read_f64_env_valid_value_is_parsed`, `read_f64_env_invalid_value_falls_back_to_default_no_panic`, `calibrate_win_prob_with_preserves_order_for_random_pairs_and_params`, `calibrate_win_prob_with_identity_at_default_params`, `blended_leaf_win_prob_with_calibration_affects_only_wr_not_points_or_opp`

### U Blattwert-Skala je Runde (leaf_value_round_scale, in 34 von 34 Spec-Dateien mit dem Feld nonzero)

**KEEP (2):** `scale_leaf_value_for_round_default_formula_round_choice_and_order`, `leaf_value_round_scale_acts_on_node_leaf_value_on_real_net`

### W Wuerfel-Kuppelplatten (dome_dice_chance_tests.rs)

**DELETE (1):** `chance_node_rolls_per_visit_and_shares_equal_outcomes`

**KEEP (10):** `collapse_replaces_plate_actions_by_one_edge_with_summed_prior`, `w_root_has_one_plate_edge_and_g_root_is_unchanged`, `collapse_respects_dice_last_round`, `w_tree_after_last_round_has_no_chance_nodes`, `first_outcomes_under_widening_follow_the_dice_rules`, `assigned_plate_has_exactly_one_outcome`, `forced_pin_steps_leave_no_single_action_nodes_in_the_tree`, `chance_node_value_is_the_visit_mean_over_outcomes`, `root_policy_target_splits_plate_mass_by_prior`, `push_dice_split_by_prior_copy_and_own_prior`

### X Stapel-Zufallsknoten K6 + Reuse (stack_chance_tests.rs)

**REDUCE (wegfalten) (2):** `k6_spec_field_is_optional_and_validated`, `k6_diag_line_only_when_configured`

**KEEP (5):** `k6_root_visits_equal_sims_and_field_off_builds_no_stack_chance_nodes`, `k6_draw_outcomes_follow_type_shares`, `k6_stop_outcomes_come_only_from_the_drawers_information_set`, `k6_twins_and_determinism`, `take_reuse_start_reports_miss_reason`

## Vorschlag Code-Rueckbau (gehoert zum Verdikt, CLAUDE.md "Rueckbau gehoert zum Verdikt")

Wer die DELETE-Tests streicht, ohne den Code zu streichen, laesst toten Zweig ungeschuetzt stehen; wer den Code streicht, braucht die Tests nicht mehr. Kandidaten (jeweils nur nach Nutzer-Entscheid, ich aendere nichts): `VALUE_SHRINK_*` (leaf_value.rs), Wertungsplatten-/Ownership-Shaping in `shaping.rs` + Aufrufe in `leaf_eval.rs`, Plate-Shaping-Feature, Denial-Tiebreak/Stoerfenster (`denial.rs`, 496 Zeilen), Implicit-Minimax (`gumbel.rs:361-500`), K1/K4/K6-Terme, ISMCTS-Wald k>1 (`determinize.rs:255-368`), Moon-Nachsuche/Weg C (`moon_order.rs`), `round_transition_leaf`/`ROUND_TRANSITION_SAMPLING`, `BATCH_ROOT_EXPANSION`, `ort_cuda_probe` + `net_ort.rs` + die drei `ort_cuda_*`-Tests (705 Zeilen, tests.rs:7519-8380), `net_batcher`-Verschraenkung (Strang ENDGUELTIG geschlossen). Hilfsfunktionen, die nur diese Tests nutzen, fallen mit (`gumbel_topm_set` tests.rs:7468, `legal_logits_sorted` :7486, `gumbel_scored_sorted` :7685, `busy_spin` :8543, `freqs_over_seeds` :8189; ungeprueft ob sonst genutzt).

## Luecken (was die Tests NICHT schuetzen) -- ungeprueft auf Vollstaendigkeit

1. **Gumbel-Endauswahl** `gumbel_final_root_action` (gumbel.rs:641): in tests.rs kein isolierter Test (Treffer nur in Sonden und in Gleichheitstests tests.rs:5831-5930). Zwei kleine Handrechnungs-Tests (Gleichstand der Besuche -> Prior+sigma; leere Kinder -> None) waeren 2 Tests, die die geloeschten ort_cuda-Sonden ersetzen.
2. **Teilbaum-Wiederverwendung** (`reuse.rs:192` `retained_world_matches`, `:281` `extract_subtree`): in den drei Dateien nur `take_reuse_start_reports_miss_reason` (stack_chance_tests.rs:233); ein Test "Reuse-Baum liefert auf dem Wurzelkind dieselbe Statistik wie ein frisch gebauter" fehlt (UNGEPRUEFT, ob er in `self_play/` steht: `grep` nach den Funktionsnamen fand ausserhalb net_mcts nur `self_play/drafting_agents.rs` ohne Test).
3. **Determinisierung des verdeckten Stapels** (`determinize.rs:123` `determinize_hidden_information_for`): die Tests liegen zum Teil ausserhalb (`engine/src/stack_stop_tests.rs`, `self_play/tests.rs`), nicht in meinem Auftrag; hier nur `moon_post_search_determinizes_for_the_mover...` (tests.rs:2729) und `determinize_root_for_none_...` (:2783). Der erste traegt einen irrefuehrenden Namen (nennt den toten Nachsuche-Arm, prueft aber die lebende Betrachter-Determinisierung, Aufrufer `start_placement.rs:279`): umbenennen, nicht loeschen.

## Grenzen (Regel 0: ungeprueft/Annahme)

- **Annahme:** Spec-Felder, die in keiner `models/*.spec.json` ungleich 0 sind, sind im Spielpfad nicht aktiv. Ungeprueft: Specs, die Ketten zur Laufzeit erzeugen (`tools/chains/*`), und der Env-Weg (`SearchConfig::from_env`) fuer Seiten ohne Spec.
- Die Rumpf-Lektuere deckt nicht jeden der 281 Tests ab: tiefer gelesen (Rumpf) sind rund 40 (u. a. tests.rs:20-500, 658-925, 1233-1330, 1499-1700, 2729-2815, 3187-3360, 5179-5260, 5395-5430, 5590-5612, 8935-9023, dome_dice_chance_tests.rs:265-408/468-490); die uebrigen sind nach Name, Doc-Kommentar, Zeilenzahl und Verdikt des zugehoerigen Knopfs eingestuft. Je Einstufung, die nur auf dem Knopf-Verdikt beruht (Gruppen C, D, E, O, R, S, T-Kalibrierung), gilt: Knopf aus + Prereg negativ + in keiner Spec; ob ein anderer Nutzer (GUI, `server.py`) den Zweig noch erreicht, ist nur fuer den Aggressions-Regler geprueft (`server.py:1914`).
- Tests, die ein echtes Modell laden, wurden nicht auf Dateiexistenz geprueft (`test_model_path`, `test_champion_model_path`); `#[ignore]`-Zaehlung: 11 (tests.rs:106,1879,3212,5056,5684,5973,7529,7712,7996,8385,8569, Beleg `grep`).
- Zeilennummern beziehen sich auf den Arbeitsbaum vom 2026-12-19.
