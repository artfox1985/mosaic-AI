# Review Rust-Kern-Tests (statisch, nichts geaendert, nichts ausgefuehrt)

Stand 2026-12-19. Methode: Lesen/Grep/git log, KEIN cargo, KEIN Testlauf. Zaehlung = Zahl der `#[test]`-Zeilen je Datei (inkl. `#[ignore]`-Sonden), Grundmenge: `engine/src/<datei>.rs`, Einheit: Testfunktionen. `stack_stop_tests.rs` bewusst nicht erfasst.

**Summe:** n = 320 Tests in 20 Dateien. Soll-n = 176. Streichliste = 144 (davon 98 D = Abdeckung faellt weg, 46 M = in einen Tabellen-/Hosttest ueberfuehrt, Abdeckung bleibt). Unveraendert behalten = 176.

Legende: **D** = DELETE (Arm abgeschlossen/negativ, toter Pfad, Sonde, Konstanten- oder Wanduhr-Test). **M** = REDUCE (Dublette; Fall in Tabellen-/Property-Test mit dem genannten Host zusammenfuehren). `(:N)` = Zeile des Funktionskopfs im Arbeitsbaum.

## Gesamttabelle

| Datei | n Tests | Urteil | Soll-n | D | M | Begruendung mit Pruefstelle |
|---|---:|---|---:|---:|---:|---|
| game.rs | 45 | REDUCE (45 -> 33) | 33 | 2 | 10 | Kern-Regeln der Engine (Stapelzug-Kosten 1911/1943, Gleichstand 1962, is_over 2122/2140, Kuppel-Invarianten 2589/2656/2739) bleiben; die Knoten-Tore 406er..414er sind im Entity-Netz aktiv (NUM_ACTIONS 467, net_mcts.rs:114-179). Die Wuerfel-Pin-Tests (2831-3123) schuetzen eine Opt-in-Funktion: Default aus (knob_registry.rs:163), in keiner Kette unter tools/chains gesetzt (grep), PREREG_entity_dice_opening_class.md Zeile 1 = OFFEN, nichts gebaut. Behalten werden nur die Waechter, die Bestand/Leck schuetzen (3005, 3034, 2948, 2989, 3093, 3123). |
| scoring.rs | 35 | REDUCE (35 -> 14) | 14 | 19 | 2 | Behalten: Endwertung je Kriterium (1768-1849), Feature-Zaehlung (1794-1838; player_scoring_features laeuft in features/serialize/game_loop), scoring_progress (mcts.rs:82 = Heuristik-/Anker-Wertung), Ausschluss-Paare, Ownership-Index (envelope.rs/tiling_solver.rs rufen ownership_index_for_grid) und der eine Referenztest E_k(p=1) = calculate_end_scoring (2417). Streichen: alles, was nur an Armen mit negativem Verdikt und Default AUS haengt: Wertungsplatten-Injektion (PREREG_scoring_plate_injection NEGATIV; MOSAIC_WERTUNG_SHAPING_W knob_registry.rs:77), K6 Spezial-Freischaltung (PREREG_special_tile_yield 'K6 schadet'; MOSAIC_SPECIAL_UNLOCK_W :121 Default 0.0), Ownership-/Konjunktions-Verbraucher (PREREG_conjunction_terms NICHT-ERFOLG; MOSAIC_OWNERSHIP_W :84, _TILING_W :151, _CONJ :152, TILING_PLATTEN_W :147, alle Default aus). Die 4 #[ignore]-Sonden laufen nie in cargo test (Treiber fuer Messberichte). |
| features.rs | 39 | REDUCE (39 -> 25) | 25 | 1 | 13 | Hier liegt der wertvollste Teil: Direkt-/JSON-Paritaet, Sichtgleichheit gegen Wahrheitsquellen (Leck-Waechter 2538, 3210), ID-Raum (3394-3763), Layout-Dispatch fuer Entity-Eingaenge, Golden-Hash (4362, Fixture feature_contract_v1.txt). Die S4-Variante OHNE Loeser-Werte ist Aktivlinie (PREREG_entity_g4_experiment_plan.md:420, :576; features.rs:622-668). Streichen nur Wiederholungen: sechs 'ist hinten angehaengt'-Tests (2710, 2871, 2906, 3111, 3133, 3174) pruefen dasselbe Muster 'Alt-Praefix bleibt' fuer je eine Breite; ein Tabellentest ueber die Altbreiten 714/744/755/794/884 genuegt, der Golden-Hash (4362) fixiert die Gegenwart zusaetzlich. direct==json: drei Tests (3358/3365/3374) rufen denselben assert_feature_parity (2622) mit anderer Stellung. |
| state.rs | 18 | REDUCE (18 -> 13) | 13 | 2 | 3 | Determinisierungs-Statistik (K2/K8/K9: 1262, 1316, 1347, 1468, 1512) schuetzt die Informationsmenge (CLAUDE.md 'Symmetrische Defekte sieht keine Arena'; docs/architecture_reference.md Zeile 132) und bleibt. Streichen: zwei Tests, die einen ALTEN Codepfad nachbauen und gegen ihn bitgleich pruefen (einmalige Umbau-Abnahme), und Mehrfachfaelle derselben Terminierungs-Frage von fill_large_factory. |
| serialize.rs | 23 | REDUCE (23 -> 14) | 14 | 2 | 7 | Roundtrip (exact fuer Referee/Worker-Grenze, stable fuer Python/Training) und Informationsmengen-Tests (3765-3909) bleiben. roundtrip_exact_many_real_games (3069: 80 Seeds, Startsetzung, Pending-Zustaende, Runde 5, Zaehler n_pending/n_reached_round5) subsumiert die exakten Einzelfaelle; drei Random-Walk-Tests (3540-3554) sind dasselbe Geruest random_walk(seed) mit Seeds 11/2027/555. end_scoring_from_state: kein Python-Aufrufer ausserhalb von Worktrees/Archiv (grep: Treffer nur lib.rs, scoring.rs, serialize.rs, zwei PREREG-Texte). |
| round5.rs | 31 | REDUCE (31 -> 11), davon 8 #[ignore]-Sonden DELETE | 11 | 19 | 1 | Aktivlinie nutzt den Loeser nicht fuer Netzseiten: r5_net_solver 0 in den Entity-Ketten (tools/chains/entity_d3_chaincheck.ps1:4), PREREG_r5_net_vs_solver ENTSCHIEDEN: Netz schlaegt Loeser (480:320). Lebende Verbraucher: (a) exact_round5_outcome als 4->5-Bootstrap-Label (round_transition_deep.rs:702, self_play/round_transition.rs:32), (b) Heuristik-/Anker-Pfad mcts.rs:895/942/997 (Golden mcts.rs:1700-1745 deckt nur EINEN R5-Zustand, anchor_behaviour_v2.txt = 1 Datenzeile). Darum bleiben: Determinismus, Hidden-Chip-Invarianz (Leck), Chance-Knoten-Kern, Min-Knoten-Regression, Analyse-Dict. Streichen: 8 Messsonden (#[ignore], laufen nie), Konstanten-/Toggle-Tests (ROUND5_ENDSCORING_ENABLED ist 'pub const ... = true', tiling_solver.rs:107, der false-Zweig ist unerreichbar), Altknopf MOSAIC_R5_CHANCE_NODES=0, iterative Vertiefung (Default false, round5.rs:244; Loeser-Arm verloren), ein Wanduhr-Waechter. |
| column_build.rs | 27 | DELETE bis auf 4 (27 -> 4) | 4 | 23 | 0 | Spaltenbauer-Arm ist ENTSCHIEDEN und Default AUS (MOSAIC_SPALTENBAU knob_registry.rs:175, _SICHERHEITSNETZ/_JACKPOT/_SPECIAL 176-178, TRACE 193; PREREG_provocation.md Zeile 1: Abnahme nie erreicht). Kein Rezept setzt ihn (grep ueber *.py/*.json/*.ps1/*.sh/*.bat: nur evaluations/artifacts/paired_arena_env_column_build_*.json). ABER: cell_is_completable/column_is_completable sind Teil der Entity-Eingabe und der Huelle (features.rs:2071, serialize.rs:277, envelope.rs:469/1031/1186, lib.rs:2329). Genau diese Vollendbarkeits-Semantik und die Aus=Identitaet behalten (4 Tests: default_aus_liefert_ueberall_none, column_is_completable_detects_exhausted..., ..._stays_completable_on_transient_miscolor, ..._default_ignores_special_like_par14); Kosten-, Jackpot-, Streuungs-, Trace-Tests gehoeren dem stillgelegten Arm (Rueckbau gehoert zum Verdikt, CLAUDE.md Teil 3). |
| provocation.rs | 24 | REDUCE (24 -> 6) | 6 | 18 | 0 | Behalten (6): default_off_is_identity_even_for_conflicting_moves, color_index_covers..., remaining_colors_counts_every_visible_occurrence, still_reachable_colors_does_not_count_factory_tiles_as_lost, remaining_colors_ignores_phantom_tiles, still_reachable_colors_ignores_opponent_phantom_tiles: die Zaehl-Helfer laufen in die Entity-Eingabe (remaining_colors features.rs:1685/2068, serialize.rs:272, envelope.rs:1273/1372; still_reachable_colors lib.rs:2324) und prune_moves laeuft in JEDEM Zugerzeuger (validation.rs:269). Streichen: Beschneidungs-Arm (MOSAIC_PROVOKATION_SPALTE Default aus, knob_registry.rs:195; PREREG_provocation ENTSCHIEDEN) und Stoer-Arm (PREREG_opponent_disruption ENTSCHIEDEN 'ABLEHNUNG', MOSAIC_OPPONENT_DISRUPTION Default aus :197; Denial-Tiebreak 'E3 GESCHEITERT', einziger Rest-Verbraucher net_mcts/denial.rs:455-474 mit MOSAIC_DENIAL_TIEBREAK_EPS Default 0.0 :98). Hinweis: LOESCHVERBOT (PREREG_provocation.md:1788, PREREG_opponent_disruption.md:141/303) gilt dem CODE; die Tests koennen gehen, die Aus=Identitaet (264) sichert den Bestand. |
| round_end.rs | 15 | REDUCE (15 -> 11) | 11 | 0 | 4 | Rundenende-/Tiling-Regeln (Zug-Validierung, Linien-Wertung, Bodenstrafe, Chips) sind Kernregeln des Aktivpfads (round_end:: wird von ~40 Dateien benutzt, grep). Nur Dubletten streichen. |
| round_transition.rs | 11 | REDUCE (11 -> 7) | 7 | 2 | 2 | Rundenuebergangs-Sampling ist Label-Pfad (sample_round_transition_value: round_transition_deep.rs, self_play/round_transition.rs, self_play/label_sampling.rs) und bleibt mit Determinismus/Deckel-Test (936). Variante-B-Blatt: PREREG_round_transition_search_sampling 'Blatt NEGATIV (17.9)', Knopf MOSAIC_ROUND_TRANSITION_LEAF Default 0 (knob_registry.rs:129), aber round_transition_leaf_state hat Verbraucher net_mcts/tiling_leaf.rs:521 (ST-Arm), darum bleiben die Sichttor-Tests (1058, 1077, 1105, 1145). |
| round_transition_deep.rs | 11 | REDUCE (11 -> 7) | 7 | 4 | 0 | Label-Pfad der TD-Bootstrap-Werte (Aufrufer determinize.rs, leaf_eval.rs, label_sampling.rs, teacher.rs, watchdog.rs): Determinismus (1143, 1171), Streuungs-Unabhaengigkeit (1206), Kuppelstapel-Divergenz (1085), Min-Knoten (923) bleiben. Streichen: Dubletten zu round5.rs (Max-Knoten-Gegenprobe, Rauchtest) und die zwei Wanduhr-Waechter. |
| round_transition_resample.rs | 9 | REDUCE (9 -> 4) | 4 | 3 | 2 | Nur Python-Einstiege (lib.rs:3242-3314) fuer die Kalibrierwerkzeuge tools/r4_value_calibration.py (PREREG_r4_value_calibration und r5_value_calibration beide ENTSCHIEDEN, am Schluss-Champion nachgefahren). Diagnose-Baustein ohne Aktivpfad: Kern (Fliesen-Erhalt, Resample-Determinismus, gueltiger R5-Start, Varianten 1-4) genuegt. |
| tie_mirror.rs | 7 | REDUCE (7 -> 4) | 4 | 2 | 1 | Spiegelknopf: MOSAIC_TIE_MIRROR_P Default 0.0 (knob_registry.rs:185), PREREG_tie_mirror ENTSCHIEDEN ('keine Verschiebung nach rechts'). Nur Aus=Bitgleich, Muenze 0/1, Record-Feld-Tor und Thread-Local-Guard (Leck in Folgepartie) behalten. |
| board.rs | 4 | KEEP (4 -> 4) | 4 | 0 | 0 | Grundbausteine (Musterreihe, Zellabbildung, Spezialfeld-Freischaltung, Strafleiste mit Deckel); je 8-13 Zeilen, billig, Kernregeln. |
| dome.rs | 5 | KEEP (5 -> 5) | 5 | 0 | 0 | Pools/Rotation/Spezialfeld; special_tile_count_matches_catalog (dome.rs:377) ist Normierungs-Waechter fuer features.rs Abschnitt 15. Ueberschneidung mit board.rs:454 nur oberflaechlich (Platte vs. Raster). |
| factory.rs | 5 | KEEP (5 -> 5) | 5 | 0 | 0 | Sonne/Mond/Grosse-Fabrik-Marker: Kernregeln (docs/engine_manual.md), nirgends sonst getestet (Annahme). |
| execution.rs | 4 | KEEP (4 -> 4) | 4 | 0 | 0 | Zugausfuehrung inkl. Ueberlauf-Logzeile (execution.rs:473; Annahme: Log wird von tools/analyze_game_log.py geparst). |
| tile.rs | 2 | REDUCE (2 -> 1) | 1 | 1 | 0 | value_roundtrip bleibt (Farbnamen-Vertrag). |
| validation.rs | 1 | KEEP (1 -> 1) | 1 | 0 | 0 | K11 Mond-Teilzug-Regel (validation.rs:289); einziger Test, Abdeckung der Zugerzeugung duenn eher zu wenig als zu viel (Beobachtung, nicht Auftrag). |
| pending_stage.rs | 4 | REDUCE (4 -> 3) | 3 | 0 | 1 | Entity-Zwischenstufen-Block (EnvStage::from_state, Aktivlinie laut docs/architecture_reference.md Zeile 155): Layout, Record-Rekonstruktion, Plattenmuster-Eindeutigkeit bleiben. |

## Pruefstellen der tragenden Aussagen (geprueft in dieser Sitzung)

- Entity-Arenen fahren den Loeser nicht: `tools/chains/entity_d3_chaincheck.ps1:4` ("darin r5_net_solver 0"); `engine/src/round5.rs:198` Kommentar "0 in den v34/v35-Rezepten"; PREREG_r5_net_vs_solver.md Zeile 1: Netz schlaegt Loeser (480:320).
- Loeser-Verbraucher, die leben: `round_transition_deep.rs:702` und `self_play/round_transition.rs:32` (exact_round5_outcome als 4->5-Label); Heuristik `mcts.rs:895, 942, 997`. Anker-Golden deckt nur 5 Drafting-Zustaende + 1 R5-Zustand (`mcts.rs:1596-1745`; `tests/fixtures/anchor_behaviour_v2.txt` hat 1 Datenzeile).
- `ROUND5_ENDSCORING_ENABLED` ist `pub const ... = true` (`tiling_solver.rs:107`), der false-Zweig in round5.rs:444 ist nicht erreichbar.
- Knopf-Defaults (alle `engine/src/knob_registry.rs`): WERTUNG_SHAPING_W :77, OWNERSHIP_W :84, DENIAL_TIEBREAK_EPS :98, SPECIAL_UNLOCK_W :121 (0.0), R5_CHANCE_NODES :132, R5_NET_SOLVER :133, R5_SOLVER_ITERATIVE :135 (aus), TILING_PLATTEN_W :147, OWNERSHIP_TILING_W :151, OWNERSHIP_CONJ :152, DOME_DICE :163 (0), SPALTENBAU :175-178/:193, TIE_MIRROR_P :185 (0.0), PROVOKATION_SPALTE :195, OPPONENT_DISRUPTION :197.
- Prereg-Verdikte (Zeile 1): provocation, opponent_disruption ('ABLEHNUNG'), denial_tiebreak ('E3 GESCHEITERT'), tie_mirror, scoring_plate_injection (NEGATIV), conjunction_terms (NICHT-ERFOLG), special_tile_yield ('K6 schadet'), asymmetric_selfplay (Stoerer/Exploiter tragen nicht), r4/r5_value_calibration: alle ENTSCHIEDEN; entity_dice_opening_class: OFFEN, nichts gebaut.
- Helfer, die Aktivpfad bleiben: `provocation::remaining_colors` features.rs:1685/2068, serialize.rs:272, envelope.rs:1273/1372; `still_reachable_colors` lib.rs:2324; `column_build::cell_is_completable` features.rs:2071, serialize.rs:277, envelope.rs:469/1031/1186, lib.rs:2329; `prune_moves` validation.rs:269.
- S4 (Eingabe OHNE Loeser-Werte) ist Aktivlinie: PREREG_entity_g4_experiment_plan.md:420, :576; Code features.rs:622-668.
- `end_scoring_from_state` ohne Python-Aufrufer: grep ueber *.py/*.js/*.md/*.rs (ohne archive/, build/, .claude/worktrees) trifft nur lib.rs, scoring.rs, serialize.rs, evaluations/PREREG_ownership_corpus.md, PREREG_round_transition_search_sampling.md.
- Keine Aenderung an column_build.rs/provocation.rs/round5.rs seit 2026-11-01 (git log --since, leere Ausgabe).
- Wuerfel (Dome-Dice) in keiner Kette: grep DOME_DICE/dome_dice ueber tools/chains und Rezepte ohne Treffer.
- Spaltenbau/Provokation in keinem Rezept: grep MOSAIC_SPALTENBAU / MOSAIC_PROVOKATION_SPALTE ueber *.py/*.json/*.ps1/*.sh/*.bat (ohne archive/build/dist): nur evaluations/artifacts/paired_arena_env_*.json.

## Annahmen / ungeprueft (Regel 0)

- Ob jede **M**-Zusammenfuehrung exakt dieselben Behauptungen erhaelt, ist aus Namen, Doc-Kommentaren und teils Rumpf-Ausschnitten geschlossen, nicht Zeile fuer Zeile verglichen (Rumpf gelesen: round_end 739/939, serialize 3069/3540-3562, features 2622/3358-3392/4040-4095, round5 1138-1250/1759-1830/1966/2107-2125/2288, scoring 1299/1437, dome/board/tile, game 1884/2444/2523, round_transition 999).
- Dass `scoring_progress_alpha`/`unlock_progress_beta`/`expected_plate_points*` nur an Default-aus-Knoepfen haengen, ist aus Aufrufer-Grep (non-test) plus knob_registry.rs-Defaults geschlossen; ob ein Rezept ausserhalb von tools/chains (z.B. unversionierte Skripte) sie setzt, ist ungeprueft.
- Ob ein Test ausserhalb meiner Dateien (net_mcts/*, self_play/*) die gestrichenen Faelle bereits mitdeckt (z.B. Wuerfel-Pin in `net_mcts/dome_dice_chance_tests.rs`, `self_play/dome_dice_tests.rs`), ist ungeprueft.
- Golden-Hash (features.rs:4362) und Anker-Fixture fangen Schaeden nur fuer die dort abgedeckten Zustaende ab (s.o.), nicht fuer die Breite der gestrichenen Tests.
- LOESCHVERBOT (PREREG_provocation.md:1788, PREREG_opponent_disruption.md:141/303, _v2.md:416) bezieht sich auf CODE; ob es auch fuer Tests gelten soll, ist Nutzer-Entscheid. Ebenso: Bitgleichheit alter Seeds (state.rs 1195/1421) als Vertrag.
- Nicht ausgefuehrt: kein Test gestartet, keine Laufzeit gemessen; "Wanduhr-Waechter ist unter Last anfaellig" ist Herleitung (Grenzen liegen bei 3x Budget), nicht beobachtet.
- Zaehlung `#[test]` = Auftrag-Zahlen bestaetigt (game 45, scoring 35, features 39, state 18, serialize 23, round5 31, column_build 27, provocation 24, round_end 15); davon `#[ignore]`: scoring 4, round5 8.

## Streichliste je Datei (konkrete Testnamen)

### game.rs (45 -> 33)

- `moon_order_node_stays_off_when_only_one_colour_remains` (:1677) [M] in 1661 (off-Tor) als Tabelle
- `return_order_node_is_off_without_the_gate` (:1865) [M] in 1661 (off-Tor, bitgleich)
- `action_id_round_trip_covers_the_eight_new_ids` (:1884) [D] pinnt Konstanten 406..414/NUM_ACTIONS 467 (game.rs:1884-1909); features.rs:3394 (action_to_id_ranges...) prueft die NUM_ACTIONS-Grenze ohnehin
- `apply_drafting_blocked_while_start_tile_pending` (:2161) [M] Tabelle ueber Pending-Zustaende mit 2215/2284
- `apply_drafting_blocked_dome_display_pick_while_stack_draw_pending` (:2183) [M] Teilmenge von 2215 ("JEDE andere Aktion", Doc 2215-2222)
- `draw_from_stack_rejects_incomplete_return_order` (:2352) [M] Tabellentest "ungueltige Eingabe -> Err, kein Panic" (Host: ..._rejects_out_of_range_slot)
- `start_placement_rejects_out_of_range_indices` (:2425) [M] dito (A5-Klasse Panic->Err, game.rs:2383/2425)
- `drafting_loop_runs_to_tiling` (:2444) [D] Teilmenge von full_round_drafting_through_tiling_to_next_round (2523) und serialize.rs:3069 (80 echte Partien)
- `dome_dice_pin_stack_offers_only_chosen_tile_and_no_peek` (:2845) [M] Tabelle "Pin filtert Kandidaten" mit 2831
- `dome_dice_pin_stack_carries_pinned_return_order_without_the_gate` (:2866) [M] dito
- `dome_dice_pin_rotation_offers_single_rotation_and_clears_on_apply` (:2897) [M] dito
- `dome_dice_pin_return_first_offers_single_position` (:2916) [M] dito

### scoring.rs (35 -> 14)

- `plate_head_atom_identities_hold_on_real_end_boards` (:1111) [D] #[ignore] Mess-Treiber (scoring.rs:1111)
- `plate_head_reference_run_random` (:1686) [D] #[ignore] Mess-Treiber (1686)
- `plate_head_reference_run_heuristic` (:1703) [D] #[ignore] Mess-Treiber (1703)
- `plate_head_reference_run_random_without_start_tile` (:1730) [D] #[ignore] Mess-Treiber (1730)
- `plate_head_conjunction_atoms_match_spec` (:1299) [D] Konjunktions-Verbraucher: einziger Aufrufer expected_plate_points_conj in shaping.rs:1004/lib.rs:2509 (Default MOSAIC_OWNERSHIP_CONJ 0), PREREG_conjunction_terms NICHT-ERFOLG
- `conjunction_atom_ranges_match_label_builder` (:1437) [D] dito
- `unlock_progress_beta_is_strictly_increasing_and_convex_when_beta_above_one` (:2125) [D] K6-Arm (schadet, Default 0.0)
- `unlock_progress_beta_is_booked_per_slot_not_pooled` (:2185) [D] K6-Arm
- `unlock_progress_beta_weights_by_grid_row_lower_slots_worth_more` (:2219) [D] K6-Arm
- `special_unlock_leaf_term_pays_six_times_for_grid_row_six_versus_row_one` (:2272) [D] K6-Arm (Blattterm net_mcts::special_unlock_shift_from)
- `unlock_progress_beta_criterion6_addend_is_row_independent` (:2304) [D] K6-Arm
- `unlock_progress_beta_pays_regardless_of_scoring_tile_ids` (:2330) [D] K6-Arm
- `per_criterion_alphas_act_individually_and_round_gain_lifts` (:1905) [D] Shaping-Familie (WERTUNG_SHAPING_W Default aus); Rest deckt scoring_progress_alpha_matches...
- `scoring_progress_alpha_rewards_bundling_when_alpha_above_one` (:2020) [D] dito
- `expected_plate_points_synthetic_full_column_yields_exactly_seven` (:2464) [D] Ownership-Verbraucher (Konsument-Arena negativ, Default aus); 2417 bleibt als Referenz
- `expected_plate_points_criterion6_is_negative_additive_and_gated` (:2495) [D] dito
- `marginal_plate_points_last_gap_of_a_column_is_worth_the_full_column` (:2527) [D] einziger Verbraucher tiling_solver.rs:1472 ownership_marginals (MOSAIC_OWNERSHIP_TILING_W Default 0.0)
- `marginal_plate_points_respects_weights_and_zeroes_certain_fields` (:2579) [D] dito
- `marginal_plate_points_covers_the_additive_criteria` (:2614) [D] dito
- `scoring_features_empty_board_is_zero` (:1838) [M] in line_features_empty_board (Leerbrett-Test)
- `exclusion_partner_is_symmetric` (:2370) [M] in sampling_avoids_exclusion_conflicts

### features.rs (39 -> 25)

- `plate_type_sight_is_appended_after_old_vector` (:2710) [M] Tabelle Altbreiten (Host: ordered_designs_are_appended_after_884)
- `dome_pool_knowledge_is_appended_after_744` (:2871) [M] dito
- `sight_appendix_is_appended_after_755` (:2906) [M] dito
- `old_755_layout_keeps_the_old_vector` (:3111) [M] dito
- `tiling_projection_is_appended_after_794` (:3133) [M] dito
- `dome_pool_knowledge_is_zero_without_blocks_in_json_path` (:2797) [M] in dome_pool_knowledge_json_path_matches_hand_computed_values
- `direct_matches_json_path_on_fresh_start` (:3358) [M] in ..._across_random_drafting_games (gleicher assert_feature_parity)
- `direct_matches_json_path_in_tiling_phase` (:3374) [M] dito (Phase manuell umgeschaltet)
- `features_for_layout_planes_plus_flat_matches_state_to_features_2d_direct` (:3792) [M] Tabelle mit features_for_layout_flat_matches...
- `flat_blocks_without_margin_booked_are_unchanged` (:3959) [M] ein Test "ohne Zusatzblock bitgleich" mit ..._chip_memory_...
- `special_tile_channels_match_json_path_in_tiling_phase` (:4084) [M] in ..._across_random_drafting_games
- `special_tile_distance_zero_is_distinguishable_from_no_special_tile` (:4189) [M] in special_tile_channels_on_constructed_board
- `features_for_layout_bare_planes_panics` (:4236) [D] prueft Panic fuer ein nicht gebautes Layout (features.rs:4236); Fehlerklasse im Aktivpfad nicht erreichbar
- `features_for_layout_solver_free_widths_match_legacy_minus_solver_values` (:4510) [M] in solver_free_vector_is_legacy_minus_the_solver_values

### state.rs (18 -> 13)

- `empty_blocks_shuffle_the_whole_pool_like_before` (:1195) [D] Nachbau des Vor-K8-Pfads; einmalige Umbau-Abnahme (state.rs:1195)
- `k8_without_foreign_blocks_is_byte_identical_to_the_old_path` (:1421) [D] dito (Referenz = im Test nachgebauter Altpfad, 1421). Nur behalten, wenn der Nutzer Bitgleichheit alter Seeds als Vertrag will
- `fill_large_factory_monochrome_fallback_terminates` (:1048) [M] Terminierung: Host k10_skewed_bag... und ..._bag_underflows...
- `fill_large_factory_terminates_when_second_color_is_tower_only` (:1070) [M] dito
- `determinization_keeps_the_public_type_of_the_top_plate` (:1217) [M] Teilmenge von k9_top_plate_conditioning_matches_conditional_uniform (1262)

### serialize.rs (23 -> 14)

- `roundtrip_exact_fresh_game_start_placement` (:2823) [M] Teilmenge von 3069
- `roundtrip_exact_random_walk_multi_round` (:2924) [M] Teilmenge von 3069
- `roundtrip_exact_pending_dome_choice_from_draw_stack` (:3048) [M] mit ..._from_display als ein Test
- `roundtrip_fresh_game_start_placement` (:3453) [M] mit roundtrip_after_start_tiles_placed
- `roundtrip_random_walk_multi_round_seed_b` (:3547) [M] gleiches Geruest random_walk(seed) wie seed_a
- `roundtrip_random_walk_multi_round_seed_c` (:3554) [M] dito
- `end_scoring_from_state_is_exact_after_roundtrip` (:3260) [D] toter Python-Verbraucher (lib.rs:2125 pyfunction ohne Aufrufer)
- `end_scoring_from_state_empty_board_all_zero` (:3297) [D] dito
- `fresh_game_has_no_known_blocks` (:3837) [M] in own_block_carries_order_foreign_block_only_counts

### round5.rs (31 -> 11)

- `teil_d_permutation_sensitivity_probe` (:1400) [D] #[ignore] Sonde (1400)
- `node_budget_sufficiency_probe` (:1457) [D] #[ignore] Sonde (1457)
- `teil_e_oracle_agreement_probe` (:1502) [D] #[ignore] Sonde (1502)
- `chance_node_behaviour_divergence_probe` (:1559) [D] #[ignore] Sonde (1559)
- `teil_e_value_cost_of_divergence_probe` (:1604) [D] #[ignore] Sonde (1604)
- `r5_chance_arming_sign_probe` (:1696) [D] #[ignore] Sonde (1696)
- `round5_node_calibration_probe` (:1900) [D] #[ignore] Sonde (1900)
- `r5_iterative_deepening_calibration_probe` (:2314) [D] #[ignore] Sonde (2314)
- `node_budget_knob_defaults_to_the_constant` (:1385) [D] prueft Env-Default (round5.rs:1385)
- `choose_action_picks_a_legal_move` (:1770) [D] Rauchtest, von 1779/1831 mitgeprueft
- `choose_action_stays_within_time_budget` (:1810) [D] Wanduhr-Waechter (Grenze 3x TIME_BUDGET = 15 s, round5.rs:1810-1820); Determinismus-Test 1853 deckt die Knoten-Prioritaet
- `exact_round5_outcome_returns_complementary_probability_pair` (:1866) [M] in ..._favors_the_leading_player
- `player_total_exact_follows_toggle` (:2039) [D] Konstante true, Toggle-Zweig tot
- `endaware_formula_discriminates_from_old_formula` (:2066) [D] Befund-Test Task #21 gegen die alte Formel, die nur ueber die Konstante erreichbar waere
- `ordered_children_matches_the_old_ordering_at_a_max_node` (:1317) [D] Gegenprobe gegen die ALTE Sortierformel (einmaliger Fix-Beleg, PREREG_round5_minfix_elo_reset); Min-Knoten-Test 1245 bleibt
- `chance_off_keeps_exactly_one_outcome_per_child` (:1179) [D] Altknopf MOSAIC_R5_CHANCE_NODES=0 (knob_registry.rs:132), scharf seit 2026-08-10 (round5.rs:150-168)
- `deadline_for_budget_scales_with_the_budget` (:2095) [D] iterative Vertiefung: Default false (round5.rs:244), Arm verloren
- `iterative_with_huge_budget_matches_the_full_search` (:2170) [D] dito
- `iterative_is_deterministic_and_node_bound` (:2205) [D] dito
- `legacy_stats_replica_matches_choose_action_deadlined` (:2288) [D] Hilfs-Replik fuer die Kalibriersonde 2314

### column_build.rs (27 -> 4)

- `trace_line_is_always_none_without_trace_knob` (:1298) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `trace_line_has_sb_prefix_and_core_fields_when_knob_active` (:1318) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `trace_line_carries_no_offer_during_tiling` (:1348) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `scarcity_surcharge_is_linear_between_full_and_empty` (:1366) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `column_cost_open_row_gets_costlier_on_scarce_color` (:1390) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `column_cost_prefers_wild_and_existing_color` (:1417) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `special_cost_scales_with_open_slot_neighbours` (:1455) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `choose_column_scatters_under_seed_and_stays_stable_without_one` (:1518) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `target_column_switches_when_previous_column_gets_costlier` (:1552) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `preference_dome_choice_stage1_chooses_slot_in_target_column` (:1578) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `preference_dome_choice_stage2_chooses_rotation_with_best_score` (:1604) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `preference_dome_choice_ignores_slots_outside_the_target_column` (:1644) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `preference_move_passes_dynamic_column_to_provocation_core` (:1660) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `target_column_switches_on_incompletable_column_and_reports_it` (:1735) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `overpresence_preference_chooses_lowest_row_of_most_present_color` (:1784) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `cell_value_jackpot_beats_wild_and_open_row` (:1811) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `jackpot_knob_off_returns_round3_value` (:1839) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `jackpot_knob_default_is_the_round3_value_since_par15` (:1855) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `safety_net_knob_off_skips_completability_filter` (:1869) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `special_cost_par16_uses_real_neighbour_cost` (:1905) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `column_is_completable_par16_checks_special_neighbours` (:1921) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `special_neighbour_cells_returns_the_three_slot_neighbours_only_when_active` (:1959) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)
- `preference_move_serves_special_neighbours_when_target_column_finds_nothing` (:1978) [D] Spaltenbauer-Arm (Default aus, Verdikt ENTSCHIEDEN)

### provocation.rs (24 -> 6)

- `pruning_removes_wrong_color_in_required_row` (:285) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `wild_and_empty_slot_prune_nothing` (:315) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `pruning_over_the_real_generate_valid_moves` (:327) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `fallback_returns_unpruned_set_instead_of_empty` (:353) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `emptiness_invariant_survives_pruning` (:377) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `column_from_seed_is_deterministic_and_within_0_to_5` (:402) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `auto_mode_without_a_seed_has_no_effect` (:412) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `preference_move_for_column_accepts_any_color_at_a_wild_cell` (:988) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `preference_move_for_column_prefers_scarce_color_over_fuller_row` (:1028) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `preference_move_for_column_ignores_special_cells` (:1067) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `opponent_demand_counts_pattern_lines_and_open_dome_cells` (:1200) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `disruption_preference_is_off_without_knob` (:1229) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `disruption_preference_has_no_effect_after_round_4` (:1243) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `disruption_preference_chooses_the_scarce_color_the_opponent_needs` (:1262) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `drafting_preference_integration_without_disruption_knob_is_legacy` (:1301) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `opponent_demand_is_acute_plus_dome_cells` (:1320) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `floor_line_growth_counts_floor_moves_fully_and_row_overflow` (:1359) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt
- `disruption_score_caps_the_effect_at_acute_demand` (:1383) [D] Beschneidungs-/Stoer-Arm, Default aus, Verdikt abgelehnt

### round_end.rs (15 -> 11)

- `projected_unplaceable_penalty_escalates_with_existing_floor_tiles` (:811) [M] Tabelle mit ..._matches_actual_outcome (788)
- `projected_unplaceable_penalty_is_zero_when_row_still_placeable` (:829) [M] dito
- `bonus_chips_blocked_on_locked_row` (:939) [M] Top-down-Sperre prueft 739 (apply_bonus_chips_with) bereits; beide Aufrufer in einen Test
- `tiling_cell_ids_are_unique_over_legal_placements` (:988) [M] S1-ID-Bijektion prueft features.rs:3554 erschoepfend; nur den Generator-Anteil (liefert nur legale Platzierungen) in generate_tiling_actions_* uebernehmen

### round_transition.rs (11 -> 7)

- `sampling_produces_genuinely_different_bonus_chips` (:866) [M] in ..._different_factories (Mischregel, beide Pools)
- `averaging_is_plain_arithmetic_mean` (:901) [D] Arithmetik, von allen Determinismus-Tests mitgeprueft
- `sampling_stays_within_time_budget_on_real_state` (:999) [D] Wanduhr-Waechter (round_transition.rs:999-1013, Grenze 3x TIME_BUDGET)
- `leaf_fill_key_ignores_hidden_order_but_sees_the_board` (:1125) [M] in leaf_fill_is_deterministic_and_salt_bound

### round_transition_deep.rs (11 -> 7)

- `ordered_children_pruned_matches_the_old_ordering_at_a_max_node` (:992) [D] Gegenprobe gegen Altformel (einmaliger Fix-Beleg)
- `choose_drafting_action_pruned_picks_a_legal_move` (:1019) [D] Rauchtest
- `choose_drafting_action_pruned_stays_within_time_budget` (:1034) [D] Wanduhr-Waechter (1034)
- `simulate_one_round_stays_within_generous_time_budget` (:1120) [D] Wanduhr-Waechter (1120)

### round_transition_resample.rs (9 -> 4)

- `playout_is_deterministic_for_same_input` (:191) [M] Teilmenge von resample_determinism_same_seed_...
- `rejects_non_round4_input` (:244) [D] Eingabepruefung eines Diagnosewerkzeugs
- `rejects_non_tiling_phase_input` (:251) [D] dito
- `next_round_variant_matches_round5_variant_at_round4` (:260) [M] in next_round_variant_covers_rounds_1_to_4
- `next_round_variant_rejects_round5` (:292) [D] Eingabepruefung

### tie_mirror.rs (7 -> 4)

- `tie_mirror_p_accepts_only_probabilities` (:190) [D] Env-Parser eines Diagnoseknopfs
- `coin_at_half_splits_about_evenly` (:220) [D] Statistik eines abgeschlossenen Arms (n = 10.000 Seeds, tie_mirror.rs:220)
- `coin_is_deterministic_per_seed` (:232) [M] in coin_never_at_zero_always_at_one

### tile.rs (2 -> 1)

- `tile_counts` (:73) [D] prueft zwei Konstanten gegen sich selbst (tile.rs:73-76); setup_new_game_initial_counts (state.rs:999) zaehlt gegen die Wirklichkeit

### pending_stage.rs (4 -> 3)

- `fresh_state_block_is_zero` (:582) [M] in widths_and_layout


## Empfohlene Ersatztests (Property/Tabelle)

1. features.rs: EIN Tabellentest `legacy_widths_are_prefixes`: fuer jede Altbreite in {714, 744, 755, 794, 884} ist der Vektor das Praefix des aktuellen, die Zusatzbereiche liegen in den deklarierten Wertebereichen (ersetzt 6 Tests).
2. features.rs: EIN `direct_equals_json` ueber Zufallspartien inkl. manuell umgeschalteter Tiling-Phase, flach UND planes (ersetzt 3 + 2 Tests).
3. game.rs: EIN Tabellentest `pending_state_blocks_foreign_actions` (Zeilen = Pending-Zustaende start_tile/stack_draw/dome_rotation, Spalten = Aktionstypen) und EIN `invalid_input_is_err_not_panic` (ersetzt 5).
4. serialize.rs: `roundtrip_exact_many_real_games` + `roundtrip_stable` ueber 3 Seeds im selben Test (ersetzt 5).
5. Die 12 `#[ignore]`-Sonden (scoring 4, round5 8) gehoeren nach tools/probes oder gar nicht ins Repo: Messtreiber, die in `cargo test` nie laufen.
