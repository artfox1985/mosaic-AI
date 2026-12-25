# Werkzeug-Index (GENERIERT)

**Diese Datei wird erzeugt, nicht von Hand gepflegt:**
`python -X utf8 tools/generate_tools_index.py`. Wer sie editiert, verliert die
Aenderung beim naechsten Lauf; `--check` meldet Drift.

Sie beantwortet die Frage, die eine gepflegte Liste nicht beantworten kann:
**wird das Ding noch gebraucht?** Das Kriterium ist nachpruefbar -- wer nennt die
Datei, und ruft er sie auf oder erwaehnt er sie nur? -- und ausdruecklich eine
Verwendungs-Evidenz, KEIN Loeschvorschlag.

| Stufe | Bedeutung |
| --- | --- |
| **WIRED** | Code, Test, Haken, Skill oder CLAUDE.md RUFT es auf (Nennung ausserhalb eines Kommentars). Haengt im Betrieb. |
| **DOCUMENTED** | nur `docs/` oder ein Code-KOMMENTAR nennt es: Werkzeug mit Anleitung oder Quellenangabe, nichts ruft es automatisch. Normalfall fuer Sonden. |
| **CHRONICLE** | nur `evaluations/` nennt es, also ein Messbericht oder eine Prereg. Typisch fuer Einmal-Skripte, deren Lauf vorbei ist. |
| **UNNAMED** | niemand nennt es ausser ihm selbst. Kandidat fuer eine Ruecksprache -- aber nicht automatisch tot: ein Werkzeug, das man von Hand aufruft, steht nirgends. |

**Stand: 340 Dateien** = 157 WIRED + 130 DOCUMENTED + 41 CHRONICLE + 12 UNNAMED.

## WIRED (157)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/analyze_game_log.py` | tools/analyze_game_log.py -- wiederverwendbares Werkzeug zur Analyse von | Aufruf 8, Kommentar 11, Regeln 3, docs 7, evaluations 64 | 2026-10-08 |
| `tools/anchor_arena.py` | Arena gegen den EINGEFRORENEN Anker (B2 der Kapselungs-Kette). | Kommentar 1, Regeln 1, docs 5, evaluations 6 | 2026-12-19 |
| `tools/arena.py` | Mosaic-AI — Arena (Rust-Engine) | Aufruf 23, Kommentar 8, Regeln 3, docs 17, evaluations 313 | 2026-10-03 |
| `tools/argmax_profile.sh` | argmax-Instrument (Tor 2a, docs/generation_loop.md): 200 Partien @400, Seed 20260931, deterministisch, | Regeln 1, docs 1, evaluations 6 | 2026-09-04 |
| `tools/backup_common.ps1` | (kein Kopfkommentar) | Aufruf 3, Kommentar 1, docs 1 | 2026-08-31 |
| `tools/block_stats.py` | tools/block_stats.py -- Blockmittel fuer Arena-Auswertungen, EINE Bauform. | Aufruf 1, docs 3, evaluations 1 | 2026-09-21 |
| `tools/brier_best_checkpoint.py` | Welche Checkpoint-Datei eines Trainingslaufs ist die Brier-beste? (Code-Review 2, Befund 1) | Aufruf 1, docs 4, evaluations 1 | 2026-10-06 |
| `tools/build_cache_incremental.py` | Cache JE DATEI, auch WAEHREND der Erzeugung (PREREG_cache_build_time.md par.6, | Aufruf 16, Kommentar 1, docs 9, evaluations 19 | 2026-12-22 |
| `tools/build_cache_parallel.py` | Parallel gebauter Trainings-Cache (PREREG_cache_build_time.md Hebel 1). | Aufruf 5, Kommentar 4, docs 6, evaluations 3 | 2026-12-22 |
| `tools/build_entity_row_info_test_onnx.py` | Erzeuger des Test-Fixtures `engine/tests/fixtures/entity_row_info_mini.onnx` (Schritt B, | Aufruf 1, docs 1 | 2026-12-18 |
| `tools/build_frozen_golden_probe.py` | Golden-Probe-Generator fuer eingefrorene Champion-Artefakte | Aufruf 1, docs 3, evaluations 5 | 2026-12-17 |
| `tools/build_line_parts.py` | tools/build_line_parts.py -- Ziele der Linien-Teile je Zeile des Trainings-Monolithen. | Aufruf 4, docs 1, evaluations 1 | 2026-12-24 |
| `tools/build_release.py` | Mosaic-AI — Release-Build-Skript (Task #96) | Regeln 1, docs 6, evaluations 3 | 2026-09-21 |
| `tools/build_row_masks.py` | tools/build_row_masks.py -- Zeilenmasken der zwei g4-Kontraste (Weg C, Ausflug). | Aufruf 4, docs 1, evaluations 1 | 2026-12-23 |
| `tools/build_window_entity_g2.py` | tools/build_window_entity_g2.py -- Fensterliste des g2-Trainings (Arm g2-b01) bauen. | Aufruf 1, Kommentar 1, evaluations 2 | 2026-12-03 |
| `tools/build_window_entity_g2_chipmem.py` | tools/build_window_entity_g2_chipmem.py -- Teilfenster fuer g2-b14 (Chip-Gedaechtnis) und seinen Zwilling. | Aufruf 1, evaluations 1 | 2026-12-03 |
| `tools/cache_doctor.py` | Doktor fuer die FENSTER-Caches (`data/.cache_<schluessel>.h5`): wem gehoert | Aufruf 4, docs 9 | 2026-12-22 |
| `tools/cache_inventory.py` | Inventar der Datei-Cache-Bloecke: welcher Block gehoert zu welcher Datei? | Aufruf 1, Regeln 1, docs 4, evaluations 4 | 2026-08-30 |
| `tools/chains/entity_block_stages.ps1` | Gemeinsame Block- und Export-Stufen der g4-Trainingsketten (zurueckgeholt aus tools/chains/g3_block_stages.ps1, Commit | Aufruf 1, evaluations 2 | 2026-12-23 |
| `tools/chains/entity_g4_generation_probe.ps1` | Erzeugungs-Sonde g4, Arme E / Z / S (evaluations/PREREG_entity_g4_experiment_plan.md par.4b, Registrierung VOR dem Lauf). | Aufruf 1, docs 1, evaluations 1 | 2026-12-14 |
| `tools/chains/entity_st_cost_gate.ps1` | Stufe ST, Schritt 1: Kostentor ohne Arena-Urteil (evaluations/PREREG_entity_net_tiling.md par.4i-d Schritt 1, Bauform | Aufruf 1, docs 3, evaluations 2 | 2026-12-20 |
| `tools/check_conventions.py` | tools/check_conventions.py -- Konventions-Linter (Baustein A5). | Aufruf 6, Kommentar 2, Regeln 3, docs 11, evaluations 12 | 2026-12-21 |
| `tools/checkpoint_val_eval.py` | tools/checkpoint_val_eval.py -- Trainings-Checkpoints auf einer Val-Dateiliste | Aufruf 20, Kommentar 2, Regeln 1, docs 14, evaluations 292 | 2026-12-22 |
| `tools/claude_play.py` | Spiel-Interface Claude gegen Netz (PREREG_claude_play_interface.md, Nutzer-Auftrag 2026-09-06). | Aufruf 4, Kommentar 1, Regeln 1, docs 3, evaluations 14 | 2026-12-24 |
| `tools/corpus_sanity_check.py` | Sanity-Check eines Self-Play-Korpus auf den sechs Standard-Kennzahlen | Aufruf 4, docs 6, evaluations 38 | 2026-10-04 |
| `tools/correct_corpus_k1_k2.py` | K1/K2-Korrektur alter Self-Play-Korpora (PREREG_entity_search_generations.md par.3, par.6). | Aufruf 2, docs 3, evaluations 2 | 2026-11-30 |
| `tools/dashboard_referee_edge.py` | Dashboard-Vergleich aus Referee-Kanten gegen die EINGEFRORENE Tessa (`v35-b16_frozen`). | Aufruf 1 | 2026-12-20 |
| `tools/elo_tracker.py` | Mosaic-AI -- Elo-Tracking-Infrastruktur (Task #62) | Aufruf 4, Kommentar 1, Regeln 3, docs 11, evaluations 15 | 2026-12-21 |
| `tools/epoch_tradeoff_view.py` | Terminal-Grafik: Wert-Brier gegen Policy-Val je Epoche, relativ zu einem Bezugspunkt. | Aufruf 1, docs 2 | 2026-12-04 |
| `tools/eu_offline_metric.py` | tools/eu_offline_metric.py -- Offline-Metrik fuer E[u] (U-Brier) aus den Dumps von | Aufruf 6, Kommentar 1, docs 2, evaluations 10 | 2026-12-02 |
| `tools/export_actor_critic_onnx.py` | Akteur und Kritiker aus zwei fertigen Entity-Netzen als EIN ONNX (g2-b30, | Aufruf 2, Kommentar 2, docs 4, evaluations 3 | 2026-12-11 |
| `tools/freeze_heuristic.py` | Friert eine Heuristik als vollstaendiges Agenten-Artefakt ein. | Aufruf 1, docs 5, evaluations 4 | 2026-12-20 |
| `tools/frozen_champion_worker.py` | Wave-3-Worker (PREREG_agent_encapsulation.md par.8): persistenter Prozess | Aufruf 1, Kommentar 1, Regeln 1, docs 1, evaluations 3 | 2026-09-12 |
| `tools/frozen_name_dialect.py` | Uebersetzt Heuristik-Variantennamen an der Grenze zu einem eingefrorenen | Aufruf 1, Kommentar 5, docs 3 | 2026-09-12 |
| `tools/frozen_referee_match.py` | Wave-3-Referee (PREREG_agent_encapsulation.md par.8): Partie-Serie Seite A | Aufruf 5, Kommentar 2, Regeln 1, docs 4, evaluations 14 | 2026-12-20 |
| `tools/gating_block_z.py` | tools/gating_block_z.py -- Block-z je Tor-1-Seed und gepoolt, aus paired_gating-Artefakten. | Aufruf 1, docs 1, evaluations 10 | 2026-10-03 |
| `tools/generate_carrier_manifest.py` | Erzeuger fuer Policy-Traeger-Manifeste (Rekonstruktion, 2026-08-29). | Regeln 1, docs 3, evaluations 8 | 2026-09-04 |
| `tools/generate_dashboard.py` | tools/generate_dashboard.py -- erzeugt docs/dashboard.html, das Uebergabe-Dashboard | Aufruf 4, Regeln 3, docs 3 | 2026-12-23 |
| `tools/generate_knob_docs.py` | Erzeugt docs/knobs.md aus der MOSAIC_*-Knopf-Registratur. | Aufruf 2, Kommentar 1, Regeln 1, docs 7, evaluations 11 | 2026-08-27 |
| `tools/generate_prereg_index.py` | tools/generate_prereg_index.py -- erzeugt den Tabellenteil von | Aufruf 3, Regeln 4, docs 8, evaluations 19 | 2026-08-15 |
| `tools/hooks/pre-commit` | tools/hooks/pre-commit -- ruft den Konventions-Linter (Baustein A5) auf. | Aufruf 18, Kommentar 2, Regeln 2, docs 8, evaluations 11 | 2026-12-14 |
| `tools/hooks/pre-push` | tools/hooks/pre-push -- Golden-Waechter (A1-A4, `cargo test --release`), aber | Aufruf 5, Kommentar 4, Regeln 1, docs 11, evaluations 11 | 2026-12-08 |
| `tools/margin_m1_analysis.py` | tools/margin_m1_analysis.py -- Auswertung von Ast M, Stufe M1 | Aufruf 1, evaluations 6 | 2026-12-02 |
| `tools/mosaic_backup.ps1` | (kein Kopfkommentar) | Aufruf 2, Regeln 2, docs 4, evaluations 1 | 2026-08-31 |
| `tools/mosaic_backup_credential.ps1` | (kein Kopfkommentar) | Aufruf 1, docs 1 | 2026-08-31 |
| `tools/paired_arena_arm_worker.py` | Ein-Arm-Worker für den gepaarten Speed-Bündel-A/B (Phase 2a/2b, | Aufruf 1, Kommentar 1, docs 2, evaluations 9 | 2026-09-03 |
| `tools/paired_arena_env_ab.py` | tools/paired_arena_env_ab.py -- generischer gepaarter Zwei-Arm-A/B fuer | Aufruf 3, docs 6, evaluations 26 | 2026-09-21 |
| `tools/paired_gating.py` | Gepaartes Netz-vs-Netz-Gating als STANDARD-Werkzeug fuer Kandidaten- | Aufruf 25, Kommentar 6, docs 12, evaluations 51 | 2026-12-20 |
| `tools/plate_points_from_arena.py` | Wertungsplatten-Punkte und Strafleiste aus gepaarten Arena-Ergebnissen ziehen. | Aufruf 6, Kommentar 1, Regeln 3, docs 10, evaluations 250 | 2026-09-21 |
| `tools/platt_fit.py` | tools/platt_fit.py -- Platt-Kalibrierungs-Fit des Value-Kopfs gegen den | Aufruf 1, Kommentar 2, docs 4, evaluations 9 | 2026-09-21 |
| `tools/prereg_todo_line.py` | OFFEN-Zeile einer Prereg (Zeile 2, `<!-- OFFEN: Punkt; Punkt -->`): Lesen und Hygiene-Pruefung. | Aufruf 2, Kommentar 1, Regeln 1 | 2026-12-21 |
| `tools/probes/actor_critic_native_parity.py` | g2-b30: native Inferenz des zusammengesetzten Netzes (Akteur und Kritiker) gegen PyTorch. | Aufruf 1, docs 1, evaluations 1 | 2026-12-05 |
| `tools/probes/actor_critic_parity.py` | g2-b30: Paritaet des zusammengesetzten Netzes (Akteur und Kritiker) im Inferenzpfad der Arena. | Aufruf 1, docs 1, evaluations 1 | 2026-12-05 |
| `tools/probes/arena_block_summary.py` | Block-Auswertung einer gepaarten Arena (Artefakt-Praefix `towers_a1_`, g2-Linie; frueher Name | Aufruf 1, Regeln 1, docs 11, evaluations 5 | 2026-12-20 |
| `tools/probes/arena_column_probe.py` | Volle Spalten in der ARENA -- aus den Partie-Logs rekonstruiert. | Aufruf 8, Kommentar 1, docs 4, evaluations 28 | 2026-12-01 |
| `tools/probes/arena_load_bytecheck.py` | Byte-Pruefung einer Arena gegen ihr eigenes Artefakt unter anderer Lastlage (2026-12-04). | Regeln 1, docs 3 | 2026-12-14 |
| `tools/probes/arena_round_breakdown.py` | Rundenweise Auswertung einer gepaarten Arena aus dem mitgeschriebenen Partie-Log (`--log-games`). | Aufruf 6, docs 5, evaluations 184 | 2026-12-20 |
| `tools/probes/arena_seed_variance.py` | Streuung zwischen Trainings-Seeds gegen Blockrauschen, aus vorhandenen Arena-Artefakten. | Regeln 1, docs 2, evaluations 1 | 2026-12-10 |
| `tools/probes/booked_paired_ubrier.py` | tools/probes/booked_paired_ubrier.py -- gepaarter Offline-Vergleich des Wertkopfs, gebuchte | Aufruf 1, docs 2, evaluations 13 | 2026-12-22 |
| `tools/probes/chip_usage_from_arena.py` | Chip-Nutzung je Runde aus einem Arena-Artefakt (paired_gating --log-games). | Aufruf 4, docs 2, evaluations 47 | 2026-12-14 |
| `tools/probes/column_build_structural_probe.py` | Strukturelle Spaltenbau-Messung an VORHANDENEN Arena-Partien (Auftrag | Aufruf 1, Kommentar 1, Regeln 2, docs 4, evaluations 1 | 2026-08-25 |
| `tools/probes/column_completion_gap_probe.py` | Vollendungs-Luecken-Sonde (Auftrag 2026-08-23, Erweiterung von | Regeln 2, docs 2, evaluations 1 | 2026-08-25 |
| `tools/probes/deviation_novelty.py` | Diag-1: sind Stellungen hinter einer Abweichung fuer das Netz anders als normale? | Aufruf 2, docs 3, evaluations 3 | 2026-12-22 |
| `tools/probes/dose_curve_pairs.py` | tools/probes/dose_curve_pairs.py -- gepaarte Vergleiche der g2-Dosispruefung aus EINEM Artefakt von | Aufruf 2, evaluations 5 | 2026-12-05 |
| `tools/probes/entity_capacity_probe.py` | Auslastung des Entity-Netzes je Schicht und Runde (Diagnose, ohne Training). | Aufruf 2, docs 3, evaluations 1 | 2026-12-22 |
| `tools/probes/entity_infer_parity_bench.py` | Eigene Entity-Inferenz gegen tract 0.23 und ONNX Runtime (CPU): Paritaet und Durchsatz. | Aufruf 1, docs 1, evaluations 1 | 2026-12-20 |
| `tools/probes/entity_native_margin_parity.py` | Ast M, Stufe M2: native Entity-Inferenz gegen PyTorch, Margin- und WDL-Kopf. | Aufruf 5, Kommentar 1, evaluations 4 | 2026-12-23 |
| `tools/probes/entity_role_ablation_probe.py` | Rollenbezogene Auslastung des Entity-Netzes: Wichtigkeit je Einheit und Rolle, Mittelwert-Ablation (Diagnose). | Aufruf 1, docs 6, evaluations 5 | 2026-12-22 |
| `tools/probes/excursion_contrast_robustness.py` | Sonde Vielfalt im Ausflug-Kontrast g4-b15 (mit) gegen g4-b16 (ohne): PREREG_entity_g4_experiment_plan.md par.12i. | Aufruf 1, evaluations 1 | 2026-12-25 |
| `tools/probes/excursion_move_choice.py` | Sonde Ausflug-Zugwahl (PREREG_excursion_move_choice.md par.3/par.4 Nr. 2). | Aufruf 1, docs 2, evaluations 3 | 2026-12-23 |
| `tools/probes/foreign_position_baseline.py` | Sonde Basislinie Fremdheitsaufschlag des Erzeugers g3-b31 (PREREG_foreign_position_baseline.md par.3-par.5). | Aufruf 2, docs 2, evaluations 2 | 2026-12-23 |
| `tools/probes/g3_target_noise_floor.py` | Rauschboden der Suchziele (PREREG_entity_g3_window.md par.13.4, Sims-Messung Teil a / c). | Aufruf 2, evaluations 2 | 2026-12-11 |
| `tools/probes/g4_probe_chunk_check.py` | Pruefung des Probe-Chunks vor der g4-Erzeugung (PREREG_entity_g4_experiment_plan.md par.11d Nr. 6). | Aufruf 2, evaluations 6 | 2026-12-20 |
| `tools/probes/game_boundary_heuristic_probe.py` | M1c-Vorpruefung (evaluations/PREREG_entity_value_target.md par.4j, "M1c"): taugt die | Aufruf 1, evaluations 1 | 2026-12-01 |
| `tools/probes/generation_probe_report.py` | Auswertung der Erzeugungs-Sonde E/Z/S (PREREG_entity_g4_experiment_plan.md par.4b). | Aufruf 1, evaluations 1 | 2026-12-14 |
| `tools/probes/input_range_survey.py` | Wertebereich JEDES Netzeingangs: Flachvektor-Spalten und Ebenen-Kanaele. | Aufruf 1, Regeln 1, evaluations 6 | 2026-12-23 |
| `tools/probes/intermediate_node_sight_probe.py` | Zwischenknoten-Sonde: wie oft, wie entschieden, und sieht das Champion-Netz die erste Stufe nicht? | Aufruf 1, Kommentar 1, evaluations 2 | 2026-12-20 |
| `tools/probes/lambda_sweep_readout.py` | tools/probes/lambda_sweep_readout.py -- Diagnose des lambda-Sweeps ohne Maske nach der Leseregel in | Aufruf 1, docs 1, evaluations 1 | 2026-12-05 |
| `tools/probes/leaf_value_round_scale_fit.py` | Fit der Blattwert-Skala je Runde fuer die Kalibrierungs-Arena g2-b66 | Aufruf 3, evaluations 14 | 2026-12-08 |
| `tools/probes/line_completion_probe.py` | tools/probes/line_completion_probe.py -- Lesekopf auf dem eingefrorenen Rumpf: kennt er, welche | Aufruf 2, evaluations 4 | 2026-12-24 |
| `tools/probes/line_points_probe.py` | Lesekopf-Vortest fuer Punkte je Spalte und Reihe (evaluations/PREREG_entity_line_points_probe.md). | Aufruf 2, evaluations 3 | 2026-12-25 |
| `tools/probes/net_search_divergence.py` | tools/probes/net_search_divergence.py -- wie oft und wie weit weicht die Suche vom rohen | Aufruf 7, Regeln 1, docs 3, evaluations 27 | 2026-12-22 |
| `tools/probes/paired_gating_board_calls_bytecheck.py` | Byte-Pruefung `--board-calls` in tools/paired_gating.py (2026-12-04). | Aufruf 2, docs 2, evaluations 1 | 2026-12-14 |
| `tools/probes/probe_val_data.py` | Gemeinsame Datenhilfen der Entity-Sonden auf dem Val-Cache (Rezept-Umgebung, Checkpoint laden, Val-Datensatz, | Aufruf 3, docs 2 | 2026-12-22 |
| `tools/probes/referee_arena_summary.py` | Auswertung einer `frozen_referee_match`-Serie mit gespiegelten Seeds (jeder Seed zweimal, beide Sitzordnungen). | Aufruf 2, evaluations 2 | 2026-12-20 |
| `tools/probes/round5_enumeration_probe.py` | SR5 Schritt 1 (offline): Runde-5-Tiling, Bestand gegen Abschluss-Aufzaehlung | Aufruf 1, Kommentar 1, docs 4, evaluations 1 | 2026-12-14 |
| `tools/probes/round_block_probe.py` | tools/probes/round_block_probe.py -- A1-Sonde: Rundenbloecke auf eingefrorenem Rumpf | Aufruf 14, docs 13, evaluations 276 | 2026-12-24 |
| `tools/probes/row_preference_probe.py` | Musterreihen-Praeferenz-Sonde (Auftrag 2026-08-23): prueft die Nutzer- | Regeln 2, docs 2, evaluations 2 | 2026-09-21 |
| `tools/probes/search_prior_divergence_map.py` | tools/probes/search_prior_divergence_map.py -- Kartierung der Diskrepanz Suchziel gegen | Aufruf 1, evaluations 2 | 2026-12-22 |
| `tools/probes/selfplay_bitcheck.py` | Bitgleich-Vergleich zweier Self-Play-Laeufe derselben Klasse (gleiche Seeds), etwa vor und nach einem Wheel-Wechsel. | Aufruf 1, evaluations 12 | 2026-12-21 |
| `tools/probes/selfplay_cost_profile.py` | Self-Play-Kostenprofil @400: s je Partie und Aufteilung nach Kostenposten. | Aufruf 4, docs 2, evaluations 6 | 2026-12-22 |
| `tools/probes/sims_information_check.py` | Information oder Rauschen: bringt die doppelte Sims-Zahl einen BESSEREN Wurzelwert? | Aufruf 1, Regeln 1, docs 2, evaluations 6 | 2026-12-05 |
| `tools/probes/single_pass_target_quality_probe.py` | Sonde Zielqualitaet: Einpass gegen zwei Paesse (PREREG_entity_g3_experiment_plan.md par.12a). | Aufruf 1, docs 4, evaluations 5 | 2026-12-23 |
| `tools/probes/solver_free_value_gap.py` | Netz-Tiling (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Abstand eines loeserfreien Netzes zum | Aufruf 2, docs 1, evaluations 2 | 2026-12-21 |
| `tools/probes/solver_value_learnability.py` | Schritt A (evaluations/PREREG_entity_net_tiling.md par.4i-h-8): Lernbarkeit der 92 Loeser-Werte. | Aufruf 4, docs 3, evaluations 9 | 2026-12-18 |
| `tools/probes/sparse_policies_check.py` | Abnahme duenne Policy-Ziele (engine/py/sparse_policies.py; Fahrplan | Aufruf 1, docs 1, evaluations 2 | 2026-12-22 |
| `tools/probes/swarm_move_agreement.py` | Zugvergleich Schwarm-Suche gegen Erzeuger-Suche auf denselben Stellungen. | Aufruf 2, Kommentar 1, Regeln 1, docs 3, evaluations 6 | 2026-12-05 |
| `tools/probes/target_audit.py` | Netz-Audit, Pruefung (3) "Zielpruefungen Z1-Z3" (PREREG_entity_search_generations.md, Abschnitt | Aufruf 1, docs 7, evaluations 4 | 2026-12-23 |
| `tools/probes/tiling_cell_rows_train.py` | tools/probes/tiling_cell_rows_train.py -- g2-b16 (Netz-Tiling S1): NUR die 36 Zell-Zeilen lernen. | Aufruf 1, docs 3, evaluations 3 | 2026-12-22 |
| `tools/probes/tiling_choice_exploration.py` | F4: sind nicht gewaehlte Tiling-Abschluesse besser, als das Netz glaubt? (evaluations/PREREG_tiling_choice_exploration.md) | Aufruf 1, docs 1, evaluations 1 | 2026-12-25 |
| `tools/probes/tiling_st_cost_from_arena.py` | Kostenzaehler der Stufe ST aus einem Arena-Artefakt (PREREG_entity_net_tiling.md par.4i-d Schritt 1). | Aufruf 3, evaluations 2 | 2026-12-18 |
| `tools/probes/train_val_brier_readout.py` | tools/probes/train_val_brier_readout.py -- Auswertung des Train/Val-Brier-Tests nach der Leseregel in | Aufruf 1, docs 3, evaluations 3 | 2026-12-05 |
| `tools/probes/triangle_hull_coverage_probe.py` | PREREG_heuristic_v2_long_rows.md par.3b.8 Stufe D -- Huellen-Deckung. | Aufruf 1, Kommentar 1, docs 3, evaluations 3 | 2026-09-21 |
| `tools/probes/two_pass_mechanism_probe.py` | Sonde Stufe 1 der par.12b-Registrierung (PREREG_entity_g3_experiment_plan.md): was tut der zweite Pass? | Aufruf 1, docs 3, evaluations 1 | 2026-12-13 |
| `tools/probes/value_head_buildup.py` | tools/probes/value_head_buildup.py -- unterschaetzt der Wertkopf gut vorbereitete Bretter am | Aufruf 1, evaluations 3 | 2026-12-25 |
| `tools/probes/value_offset_game_bootstrap.py` | Versatz des Blattwerts je Runde mit Partie-Bootstrap aus einem checkpoint_val_eval-Dump. | Aufruf 1, evaluations 8 | 2026-12-08 |
| `tools/probes/value_residual_report.py` | tools/probes/value_residual_report.py -- Residuen-Report des Wertkopfs (Netz-Audit, | Aufruf 3, docs 5, evaluations 23 | 2026-12-24 |
| `tools/probes/value_tower_metric_sweep.py` | Sichtung: viele Kennzahlen des Wert-Turms ueber alle vorhandenen Tuerme-Staende | Aufruf 1, docs 1, evaluations 2 | 2026-12-05 |
| `tools/probes/value_tower_metrics.py` | Kandidaten-Kennzahlen des Wert-Turms je Runde aus Dumps von | Aufruf 2, docs 2, evaluations 3 | 2026-12-05 |
| `tools/probes/value_tower_move_divergence.py` | tools/probes/value_tower_move_divergence.py -- K8a Zugabweichung zweier Wert-Tuerme. | Aufruf 2, Regeln 1, docs 9, evaluations 32 | 2026-12-20 |
| `tools/r4_value_calibration.py` | Mosaic-AI -- Runde-4-Ende-Value-Kalibrierung gegen exakte Ground Truth | Aufruf 1, docs 4, evaluations 7 | 2026-10-02 |
| `tools/r5_value_calibration.py` | Mosaic-AI -- Runde-5-Value-/Punkte-Kopf-Kalibrierung gegen exakte Ground Truth | Aufruf 1, Kommentar 1, docs 4, evaluations 10 | 2026-11-30 |
| `tools/recipe_config.py` | Rezeptdateien fuer Werkzeuge mit vielen Flags -- EIN gemeinsamer Helfer. | Aufruf 4, Kommentar 1, docs 7, evaluations 3 | 2026-12-16 |
| `tools/round_block_forms.py` | Form der A1-Rundenbloecke (evaluations/PREREG_entity_shared_base_towers.md par.9, par.10): | Aufruf 5, Kommentar 1, docs 8, evaluations 218 | 2026-12-20 |
| `tools/round_seam_metric.py` | tools/round_seam_metric.py -- Naht an der Rundengrenze, berichtigte Form gegen das Endergebnis | Aufruf 4, Kommentar 1, docs 3, evaluations 1 | 2026-12-02 |
| `tools/runtime_block.py` | tools/runtime_block.py -- der `laufzeit`-Pflichtblock fuer Mess-Artefakte. | Aufruf 1, Kommentar 1, docs 1, evaluations 2 | 2026-09-21 |
| `tools/select_arena_epoch.py` | tools/select_arena_epoch.py -- Arena-Stand eines Arms nach der Auswahlregel in | Aufruf 1, docs 1, evaluations 1 | 2026-12-03 |
| `tools/set_champion.py` | tools/set_champion.py -- setzt den amtierenden Champion fuer das Server- | Aufruf 3, Kommentar 1, Regeln 1, docs 4, evaluations 2 | 2026-07-27 |
| `tools/set_recipe_val_pool.py` | Traegt MOSAIC_VAL_POOL (Regex genau der Dateien einer Val-Liste) ins env eines Trainingsrezepts ein. | Aufruf 1, evaluations 1 | 2026-12-23 |
| `tools/snapshot_models.ps1` | (kein Kopfkommentar) | Aufruf 2, docs 3 | 2026-08-31 |
| `tools/spec_add_field.py` | Ein Pflichtfeld in lebende Spec-Dateien nachziehen (models/*.spec.json). | Aufruf 3, Kommentar 1, docs 3, evaluations 5 | 2026-09-07 |
| `tools/stamp_cache_key.py` | Praegt einem VORHANDENEN Trainings-Cache seinen Fenster-Schluessel auf | Aufruf 4, Kommentar 1, docs 3 | 2026-12-22 |
| `tools/stats_exact.py` | tools/stats_exact.py -- exakte Tests ohne scipy, EINE Bauform. | Aufruf 1, docs 2, evaluations 1 | 2026-09-21 |
| `tools/tests/net_test_helpers.py` | Gemeinsame Test-Helfer: Mini-Netz (gemeinsames Entity-Netz, CPU, ohne Daten) und ein echter | Aufruf 1, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/source_parser.py` | Hilfsmodul der Rezept-Tests: den argparse-Parser eines Werkzeugs aus | Aufruf 2, Kommentar 2, Regeln 1, docs 4 | 2026-09-27 |
| `tools/tests/test_action_id_mirror.py` | Waechter gegen stille Aktions-ID-Kollisionen: Python-Spiegel gegen Rust. | Aufruf 1, Kommentar 1, docs 3, evaluations 2 | 2026-12-20 |
| `tools/tests/test_cache_key_feature_formula_version.py` | Waechter: die Merkmals-FORMEL und die Merkmals-QUELLE stehen in BEIDEN | Aufruf 1, docs 4, evaluations 1 | 2026-12-22 |
| `tools/tests/test_cache_key_knobs_are_env_coupled.py` | Waechter: jeder DATENWIRKSAME Knopf des Fenster-Schluessels muss aus der | Aufruf 3, Kommentar 1, docs 5, evaluations 1 | 2026-12-22 |
| `tools/tests/test_cache_key_path_form.py` | Waechter: die PFADFORM der Dateiliste im Fenster-Schluessel muss bei | Aufruf 1, Kommentar 1, docs 6 | 2026-12-22 |
| `tools/tests/test_chip_memory_cache_keys.py` | Flachvektor-Knoepfe (Ast C Chip-Gedaechtnis, E4 Angebots-Bedarfs-Block) in BEIDEN | Aufruf 2, docs 6, evaluations 1 | 2026-12-22 |
| `tools/tests/test_chip_memory_features.py` | Ast C (Chip-Gedaechtnis), Python-Seite: Spiegel, Knopf, Schaltstelle, Paritaet. | Aufruf 2, Kommentar 1, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_chip_policy_target.py` | S3 des Netz-Tilings, Python-Teil (`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7). | Aufruf 1, Kommentar 1, docs 3 | 2026-12-22 |
| `tools/tests/test_chip_stage_features.py` | S3 des Netz-Tilings: Eingangsblock "offene Chip-Stufe" und bedingtes Lernziel | Aufruf 1, Kommentar 1, docs 3, evaluations 1 | 2026-12-22 |
| `tools/tests/test_correct_corpus_k1_k2.py` | Abnahmen fuer tools/correct_corpus_k1_k2.py (PREREG_entity_search_generations.md par.6). | Aufruf 1, docs 2, evaluations 1 | 2026-11-30 |
| `tools/tests/test_entity_role_ablation_probe.py` | Synthetische Tests der rollenbezogenen Auslastungssonde (tools/probes/entity_role_ablation_probe.py). | Aufruf 1, docs 4 | 2026-12-20 |
| `tools/tests/test_entity_row_info.py` | Schritt B (PREREG_entity_net_tiling.md par.4i-h-8): Reihen-Info auf dem Zell-Token, | Aufruf 1, Kommentar 1, docs 4 | 2026-12-21 |
| `tools/tests/test_lr_start_fraction.py` | g3-b10 (PREREG_entity_g3_window.md par.15.2/15.3/15.5 Nr. 6): `--lr-schedule-start-epoch` mit Bruchteil. | Aufruf 1, docs 1, evaluations 1 | 2026-12-20 |
| `tools/tests/test_margin_booked_features.py` | Offene Rundenabrechnung in den verbuchten Stand (par.6c), Python-Seite. | Aufruf 1, Kommentar 1, docs 4 | 2026-12-22 |
| `tools/tests/test_paired_gating_resume.py` | Zwischenstand je Block und `--resume` in `tools/paired_gating.py` | Aufruf 1, Kommentar 1, docs 4 | 2026-12-20 |
| `tools/tests/test_param_head_shared.py` | g3-b09 (evaluations/PREREG_entity_g3_window.md par.15): parametrischer Wert-HAUPTkopf (`logistic`) | Aufruf 1, docs 2 | 2026-12-21 |
| `tools/tests/test_policy_mask_fallback.py` | Code-Review 2026-09-26 #16: ein Record mit `fallback_random_action: true` | Aufruf 1, docs 2 | 2026-12-20 |
| `tools/tests/test_recipe_config.py` | Rezeptdatei-Helfer `tools/recipe_config.py` (Regel "Rezeptdatei statt langer | Aufruf 3, docs 5 | 2026-12-20 |
| `tools/tests/test_retired_towers.py` | Waechter fuer das zurueckgebaute Tuerme-Netz (E3, 2026-12-20, `engine/py/retired_towers.py`): | Aufruf 1, Kommentar 1, docs 1 | 2026-12-22 |
| `tools/tests/test_round_dist_convolved.py` | g2-b87, Zielquelle `d` (evaluations/PREREG_entity_round_result_heads.md par.11; | Aufruf 1, docs 2 | 2026-12-20 |
| `tools/tests/test_selfplay_manifest_flags.py` | Jedes argparse-Flag von self_play.py mit Verhaltenswirkung landet im Lauf-Manifest. | Aufruf 1, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_sims_information_check.py` | Tests fuer tools/probes/sims_information_check.py auf synthetischen Records. | Aufruf 1, docs 2 | 2026-12-20 |
| `tools/tests/test_solver_value_learnability.py` | Schritt A (PREREG_entity_net_tiling.md par.4i-h-8): `tools/probes/solver_value_learnability.py`. | Aufruf 2, docs 2 | 2026-12-20 |
| `tools/tests/test_spec_env.py` | Waechter fuer die EINE Spec-Feld-Abbildung (Durchsicht 2026-09-21, par.8h Fund 6). | Aufruf 1, docs 4, evaluations 1 | 2026-12-20 |
| `tools/tests/test_tiling_cell_policy.py` | S1 des Netz-Tilings, Python-Teil (`evaluations/PREREG_entity_net_tiling.md` par.4i-b, P2). | Aufruf 1, Kommentar 1, docs 3 | 2026-12-22 |
| `tools/tests/test_tiling_module_core.py` | Kern des zurueckgebauten Arms D3 (`engine/py/tiling_module.py`, E7 2026-12-21): Index-Tabelle der 92 | Aufruf 1, docs 1 | 2026-12-21 |
| `tools/tests/test_towers_value_arms.py` | Bausteine, die nach dem Schliessen des Tuerme-Arms (evaluations/PREREG_entity_shared_base_towers.md | Aufruf 1, docs 7, evaluations 2 | 2026-12-20 |
| `tools/tests/test_train_manifest_flags.py` | Jedes argparse-Flag von train.py mit Verhaltenswirkung landet im Manifest (`_cli_args`). | Aufruf 1, Kommentar 2, docs 6, evaluations 3 | 2026-12-24 |
| `tools/tests/test_trajectory_bootstrap.py` | Trajektorien-Bootstrap (PREREG_v35_window.md par.12a, Arm v35-b03). | Aufruf 1, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_window_cache_key_planes_ablation.py` | Der Fenster-Cache-Schluessel muss den Ablations-Schalter kennen. | Aufruf 1, Kommentar 1, docs 5, evaluations 3 | 2026-12-22 |
| `tools/verify_backup.ps1` | (kein Kopfkommentar) | Aufruf 1, Regeln 1, docs 4 | 2026-09-09 |
| `tools/verify_frozen_heuristic.py` | Prueft ein eingefrorenes Heuristik-Artefakt gegen seine Golden Probe. | Aufruf 2, Kommentar 3, Regeln 1, docs 2, evaluations 12 | 2026-11-30 |
| `tools/window_train_split.py` | tools/window_train_split.py -- den Train/Val-Split von train.py VORAB | Aufruf 6, Kommentar 1, docs 5, evaluations 11 | 2026-12-22 |

## DOCUMENTED (130)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/arena_luck_correction.py` | Glueckskorrektur einer vorhandenen gepaarten Arena nach dem AIVAT-Muster. | Kommentar 2, docs 2, evaluations 1 | 2026-12-02 |
| `tools/arena_trends.py` | Mosaic-AI — Arena-Trend-Log (Task #92, 2026-07-24, Nutzer-Anstoss). | docs 2, evaluations 1 | 2026-07-24 |
| `tools/build_cache_serial.py` | Seriell gebauter Referenz-Cache (PREREG_cache_build_time.md par.4). | docs 4, evaluations 2 | 2026-12-22 |
| `tools/build_window_entity_g2_b07.py` | tools/build_window_entity_g2_b07.py -- Fenster fuer Arm g2-b07 (Austausch der aeltesten Aera). | docs 3, evaluations 1 | 2026-12-08 |
| `tools/build_window_entity_g3.py` | tools/build_window_entity_g3.py -- Fensterlisten des g3-Trainings (Plan T) bauen. | Kommentar 1, evaluations 1 | 2026-12-12 |
| `tools/chains/entity_g2_lambda_sweep_arena.ps1` | lambda-Sweep ohne Maske, Arena EINES Punkts gegen g2-b28sN (PREREG_entity_g2_window.md par.5b, Absatz | docs 2, evaluations 2 | 2026-12-05 |
| `tools/chains/entity_g2_progress_arena.ps1` | Fortschritts-Lauf gegen den Erzeuger g1-b58 (PREREG_entity_g2_window.md par.9, "Fortschritt": feste 200 Paare je | docs 3, evaluations 3 | 2026-12-06 |
| `tools/chains/entity_g3_b31_prior_only_arena.ps1` | Arena Netz ohne Suche gegen Netz mit Suche am g3-b31-Netz (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 7 (3); | docs 1, evaluations 1 | 2026-12-23 |
| `tools/chains/entity_g4_cache_watch.ps1` | g4: Datei-Cache-Bloecke mitlaufend zur Erzeugung bauen (PREREG_entity_g4_experiment_plan.md par.11d) | Kommentar 1, docs 1, evaluations 2 | 2026-12-22 |
| `tools/chains/entity_g4_cell_arena.ps1` | Abnahme-Arena einer g4-Zelle gegen ihren Bezug (evaluations/PREREG_entity_g4_experiment_plan.md par.12, Tabelle und | docs 1, evaluations 1 | 2026-12-25 |
| `tools/chains/entity_g4_compare_generation.ps1` | Vergleichskorpus OHNE ST bei gleicher Rechenzeit (evaluations/PREREG_entity_generation_cost.md par.14; Nutzer | docs 1, evaluations 1 | 2026-12-23 |
| `tools/chains/entity_g4_frozen_tessa.ps1` | g4-b01 und g3-b31 gegen die EINGEFRORENE Tessa (models/frozen_champions/v35-b16, eigenes Wheel) ueber den Referee | docs 1, evaluations 1 | 2026-12-24 |
| `tools/chains/entity_g4_generation.ps1` | g4-Erzeugung (evaluations/PREREG_entity_g4_experiment_plan.md par.11d; Rezept models/entity_g4_generation.recipe.json). | docs 2, evaluations 1 | 2026-12-22 |
| `tools/chains/entity_g4_probe_chunk.ps1` | Probe-Chunk vor der g4-Erzeugung (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 6, Nutzer 2026-12-20: | docs 1, evaluations 2 | 2026-12-20 |
| `tools/chains/entity_g4_redraw_generation.ps1` | Policy-Klasse mit umgebautem Weg C fuer g4-b18, g4-b06 und g4-b07 (evaluations/PREREG_entity_g4_experiment_plan.md | docs 1 | 2026-12-24 |
| `tools/chains/entity_g4_sims_preview.ps1` | Sims-Vorschau g4 mit dem Erzeuger g3-b31s1 (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 7; Skill | docs 1, evaluations 2 | 2026-12-20 |
| `tools/chains/entity_g4_train.ps1` | Trainingskette der g4-Zellen (evaluations/PREREG_entity_g4_experiment_plan.md par.12): je Seed Rumpf, Epochenwahl, | docs 1, evaluations 21 | 2026-12-25 |
| `tools/chains/entity_g4_wheel_bitcheck.ps1` | Bitgleich-Vergleich der g4-Erzeugungsform nach dem Wheel-Wechsel a1f56b5e -> f62b34ef (Tuerme-Rueckbau der Test-Review- | docs 3, evaluations 2 | 2026-12-22 |
| `tools/chains/entity_generation_cost_profile.ps1` | Hebel 1 der Erzeugungskosten: Profil-Chunk in vier Armen E / ST / S / ST+S (evaluations/PREREG_entity_generation_cost.md | docs 1, evaluations 1 | 2026-12-22 |
| `tools/chains/selfplay_thread_scaling.ps1` | Thread-Skalierung der Entity-Erzeugung (evaluations/PREREG_entity_generation_cost.md par.15, Hebel 10 vorab). | docs 2, evaluations 1 | 2026-12-22 |
| `tools/chance_node_pretest.py` | tools/chance_node_pretest.py -- Billiger Vortest zur Stochastic-MuZero- | docs 2, evaluations 2 | 2026-09-21 |
| `tools/game_log_report.py` | tools/game_log_report.py -- die MARKDOWN-DARSTELLUNG einer Partie-Analyse. | Kommentar 1, docs 2, evaluations 3 | 2026-10-08 |
| `tools/generate_tools_index.py` | Erzeugt `docs/tools_index.md`: was liegt in tools/, wozu, und wird es benutzt? | docs 2, evaluations 2 | 2026-09-09 |
| `tools/gumbel_scale_calibration.py` | tools/gumbel_scale_calibration.py -- Task #18, Schritt 1: ist GUMBEL_C_SCALE | Kommentar 1, docs 3, evaluations 9 | 2026-12-17 |
| `tools/hybrid_paired_arena.py` | Task #88 (Hybrid-Suche 2x2, kausaler Kopf-Test) -- gepaarter Arena-Runner | Kommentar 1, docs 3, evaluations 2 | 2026-09-02 |
| `tools/platt_fit_dump.py` | tools/platt_fit_dump.py -- Platt-Fit (A, B) fuer die Anzeige-Kalibrierung aus einem | Kommentar 1, docs 1, evaluations 1 | 2026-12-17 |
| `tools/probes/arena_game_log_mechanisms.py` | Lesende Auswertung von Arena-Partielogs: wo bleiben Punkte liegen? Kein Engine-Aufruf. | docs 1 | 2026-12-20 |
| `tools/probes/arena_start_stone_and_floor_anatomy.py` | Zweite Lesung: Startstein-Wert und Anatomie der Strafleisten-Steine. Nur Logs. | docs 1 | 2026-12-20 |
| `tools/probes/arena_two_process_check.py` | Zwei Paar-Arenen als zwei PROZESSE: stoeren sie sich wie zwei Brett-Aufrufe in einem Prozess? | docs 1, evaluations 2 | 2026-12-14 |
| `tools/probes/averaged_target_gap.py` | Abstand des rohen Netzes zum EINZELNEN gegen das GEMITTELTE Suchziel | docs 2, evaluations 2 | 2026-12-22 |
| `tools/probes/corpus_column_outcome_symmetry_probe.py` | PREREG_heuristic_v2_long_rows.md par.3b.4, Stufe 0 -- Symmetrie-Pruefung. | docs 3, evaluations 3 | 2026-08-28 |
| `tools/probes/corpus_completeness_check.py` | Vollstaendigkeit und Dubletten eines Self-Play-Korpus, Partie fuer Partie. | docs 1, evaluations 1 | 2026-12-23 |
| `tools/probes/correct_corpus_k1_k2_check.py` | Abnahme (b) der K1/K2-Korpuskorrektur (tools/correct_corpus_k1_k2.py) auf echten Dateien. | docs 2 | 2026-11-30 |
| `tools/probes/deviation_cost_distribution.py` | Diag-2: Verteilung der Abweichkosten von Weg C. | docs 2, evaluations 1 | 2026-12-20 |
| `tools/probes/entity_row_info_parity.py` | Paritaet der Reihen-Info am Zell-Token (Schritt B, PREREG_entity_net_tiling.md par.4i-h-8) auf echten | Kommentar 1, docs 1, evaluations 1 | 2026-12-18 |
| `tools/probes/excursion_pair_cost.py` | Diag-3: Paar Hauptpartie und Ausflug -- ordnet die Wertseite Geschwisterzuege richtig? | docs 2, evaluations 1 | 2026-12-20 |
| `tools/probes/generator_repro_probe.py` | Reproduziert der heutige Build den v22-Korpus-Erzeuger? (Nutzer-Auftrag 2026-08-26) | docs 1, evaluations 5 | 2026-12-19 |
| `tools/probes/input_block_ablation.py` | tools/probes/input_block_ablation.py -- Netz-Audit Teil (5), Wirkungs-Inventur der Eingangs-Abschnitte. | docs 1, evaluations 3 | 2026-12-24 |
| `tools/probes/loader_throughput_probe.py` | Lader-Durchsatz und Lader-Paritaet auf einem echten Trainings-Cache (Lader-Umbau 2026-12-03: | docs 1 | 2026-12-22 |
| `tools/probes/margin_dist_count.py` | Ast M, Stufe M0: Zaehlung der Margin-Zielgroessen je Runde | docs 1, evaluations 3 | 2026-12-02 |
| `tools/probes/margin_moments_export_bitcheck.py` | Bitgleichheit des ONNX-Exports ohne Momente-Schalter (PREREG_entity_shared_base_towers.md | docs 1 | 2026-12-20 |
| `tools/probes/margin_round_spread.py` | Bedingte Streuung der Endmargin je Runde (sigma_r) aus Dumps von | docs 1, evaluations 4 | 2026-12-05 |
| `tools/probes/native_bit_snapshot.py` | Bit-Schnappschuss der nativen Entity-Inferenz ueber das installierte Wheel (vor/nach einem Umbau). | docs 1, evaluations 1 | 2026-12-05 |
| `tools/probes/plan_s_factorial_summary.py` | Auswertung von g3 Plan S (2^(4-1), Generator D = ABC) nach PREREG_entity_g3_experiment_plan.md par.5 und par.6. | docs 1, evaluations 1 | 2026-12-13 |
| `tools/probes/reachability_count_gap.py` | Sonde: wie weit liegen die zwei Vorratszaehlungen der Erreichbarkeit auseinander? | docs 4, evaluations 1 | 2026-12-22 |
| `tools/probes/round5_tiling_choice_regret.py` | Vorpruefung Tiling-Wahl in Runde 5 gegen den wahren Endstand | Kommentar 2, docs 2, evaluations 1 | 2026-12-20 |
| `tools/probes/round_block_near_target_probe.py` | Rundenbloecke gegen ein fernes und ein nahes Ziel, auf Stellungen gespielter Partien | docs 1, evaluations 7 | 2026-12-22 |
| `tools/probes/round_margin_distribution_count.py` | tools/probes/round_margin_distribution_count.py -- Auszaehlung der Rundenmargin vor dem Bau von | docs 1, evaluations 2 | 2026-12-22 |
| `tools/probes/tiling_choice_compare.py` | Tiling-Wahl zweier Netze vergleichen (S0, Runde 1-4), offline auf vorhandenen Partien. | Kommentar 1, docs 3, evaluations 1 | 2026-12-16 |
| `tools/probes/tiling_s0_from_arena.py` | Tiling-Zaehler aus einem Arena-Artefakt (PREREG_entity_search_generations.md par.4i, S0). | Kommentar 1, docs 2, evaluations 1 | 2026-12-10 |
| `tools/probes/two_pass_arm_cost_probe.py` | Kostenmessung der drei Arena-Arme S, Z-d, E+ (PREREG_entity_g3_experiment_plan.md par.12b "Stufe 2: Festlegung"). | docs 3, evaluations 2 | 2026-12-20 |
| `tools/probes/value_swap_block_summary.py` | Block-Auswertung einer Wert-Tausch-Arena aus tools/chains/entity_g2_value_swap_arena.ps1. | docs 2, evaluations 1 | 2026-12-20 |
| `tools/r4b_zone_probe.py` | tools/r4b_zone_probe.py -- Endspiel-Zonen-URSACHENANALYSE (v20-Aera-Task, | docs 3, evaluations 6 | 2026-10-02 |
| `tools/relabel_drafts_with_net.py` | PREREG_reanalyze_label_depth.md par.A4 -- Reanalyze im engeren Sinn: die | docs 2, evaluations 3 | 2026-09-03 |
| `tools/rename_model_version.py` | Ein trainiertes Modell nachtraeglich auf einen neuen Versionsnamen umbenennen | docs 1 | 2026-12-02 |
| `tools/restic_env.sh` | Sammelstelle fuer die restic-Umgebung. Von tools/restic_*.sh gesourcet. | docs 1, evaluations 4 | 2026-09-20 |
| `tools/scoring_tile_sensitivity.py` | Mosaic-AI -- Wertungsplatten-Diagnose, Teil 3: Policy-/Value-Sensitivitaet | Kommentar 1, docs 2, evaluations 2 | 2026-09-21 |
| `tools/tests/test_analyze_game_log_moon_nodes.py` | Mondreihenfolge eines Netz-Steinzugs aus den `choose_moon_top`-Zeilen | docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_analyze_game_log_pass.py` | Pass als eigene Log-Zeile (Nutzer 2026-09-07; PREREG_action_id_logging.md S2, Luecke 1 | docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_asymmetric_policy_masks.py` | Policy-Masken des asymmetrischen Self-Plays in der Bauschleife (Bauplan 7, Tests 8.3). | docs 4 | 2026-12-22 |
| `tools/tests/test_block_key_file_size.py` | Code-Review #23b: die Dateigroesse steht im Block-Schluessel (file_cache_key.per_file_cache_key). | docs 4 | 2026-12-22 |
| `tools/tests/test_block_stats.py` | Waechter fuer die EINE Blockmittel-Regel (Durchsicht 2026-09-21, par.8h Fund 3). | docs 2 | 2026-12-20 |
| `tools/tests/test_cache_doctor.py` | Waechter fuer `tools/cache_doctor.py` -- die fuenf Defekte der Abnahme vom | docs 5 | 2026-12-20 |
| `tools/tests/test_cache_overwrite_guard.py` | Der Ueberschreib-Schutz in `build_cache_parallel.merge` (2026-09-16). | docs 4 | 2026-12-20 |
| `tools/tests/test_champion_gui_spec.py` | Waechter fuer `champion_gui_spec.py` (Promotion g3-b18s2): Spec-Fundort mit Export-Endung, | Kommentar 1, docs 1 | 2026-12-24 |
| `tools/tests/test_chip_usage_from_arena.py` | Test fuer tools/probes/chip_usage_from_arena.py gegen ECHTE Logzeilen. | docs 2 | 2026-12-20 |
| `tools/tests/test_claude_play_board_hints.py` | Die Brett-Hilfen von `tools/claude_play.py` an nachgebauten Stellungen. | docs 2, evaluations 1 | 2026-12-24 |
| `tools/tests/test_claude_play_moon_source.py` | K11 (PREREG_entity_search_generations.md par.3, Nachtrag Regel-Abgleich). | docs 1 | 2026-12-01 |
| `tools/tests/test_corpus_io_atomic.py` | Code-Review 2026-09-26 #23: `corpus_io.dump_records` schreibt atomar | docs 2 | 2026-12-20 |
| `tools/tests/test_elo_tracker_convergence.py` | Der Elo-Fit laeuft bis zur Konvergenz, nicht fest 500 Iterationen (Nutzer-Auftrag 2026-12-11). | docs 2 | 2026-12-11 |
| `tools/tests/test_elo_tracker_unbeaten.py` | Code-Review 2026-09-26 #20: ein Knoten mit NUR Siegen oder NUR Niederlagen | docs 2 | 2026-12-20 |
| `tools/tests/test_elo_tracker_units.py` | Block-Bootstrap und Frueh-Stopp-Markierung im Elo-Tracker (2026-09-12). | docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_entity_capacity_probe.py` | Synthetische Tests der Auslastungssonde (tools/probes/entity_capacity_probe.py), CPU, winzige Tensoren. | docs 1, evaluations 1 | 2026-12-04 |
| `tools/tests/test_entity_net.py` | MosaicEntityNet (PREREG_entity_attention_architecture.md, Arm `fs_entity`). | docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_epoch_tradeoff_view.py` | Terminal-Grafik Brier gegen Policy (`tools/epoch_tradeoff_view.py`). | docs 2 | 2026-12-20 |
| `tools/tests/test_eu_offline_metric.py` | Offline-Metrik fuer E[u] (evaluations/PREREG_entity_value_target.md par.4l, | docs 2 | 2026-12-20 |
| `tools/tests/test_export_partial_load.py` | Code-Review 2026-09-26 #18: der ONNX-Export bricht ab, wenn der Checkpoint | docs 5 | 2026-12-20 |
| `tools/tests/test_feature_formula.py` | Formel 2 (PREREG_entity_net_tiling.md par.4i-h-11, "Bauplan Formel 2"): Python-Seite, | docs 2 | 2026-12-22 |
| `tools/tests/test_g2_record_fields_tolerated.py` | Waechter: die g2-Record-Felder aendern am Fenster-Cache nichts. | docs 2, evaluations 3 | 2026-12-20 |
| `tools/tests/test_generate_dashboard.py` | Waechter fuer `tools/generate_dashboard.py`. | docs 2 | 2026-12-23 |
| `tools/tests/test_input_rescale_v1.py` | g2-b13 Weg B: Skalierung der Netzeingaenge IM GRAPHEN (Python-Seite). | docs 2 | 2026-12-20 |
| `tools/tests/test_ladder_identity_fallback.py` | Namensaufloesung KI-Modell -> Elo-Leiter (Nutzer-Meldung 2026-09-09: das | Kommentar 1, docs 1 | 2026-09-09 |
| `tools/tests/test_line_completion_probe.py` | Test der reinen Bausteine von tools/probes/line_completion_probe.py an von Hand nachrechenbaren | Kommentar 1 | 2026-12-24 |
| `tools/tests/test_line_points_probe.py` | Test der reinen Bausteine von tools/probes/line_points_probe.py an von Hand nachrechenbaren Faellen. | Kommentar 1, evaluations 1 | 2026-12-24 |
| `tools/tests/test_margin_dist_head.py` | Ast M, Stufen M0/M1: Margin-Verteilungs-Kopf (evaluations/PREREG_entity_search_generations.md | Kommentar 1, docs 4 | 2026-12-25 |
| `tools/tests/test_margin_moments_export.py` | par.5d (Form-Feld, evaluations/PREREG_entity_shared_base_towers.md): Export-Schalter der | docs 3 | 2026-12-20 |
| `tools/tests/test_name_path_cache_key_guard.py` | Waechter: auch der NAMENSPFAD des Fenster-Caches prueft Name gegen Inhalt. | docs 5 | 2026-12-20 |
| `tools/tests/test_net_search_divergence.py` | Tests fuer tools/probes/net_search_divergence.py auf synthetischen Daten. | docs 2 | 2026-12-20 |
| `tools/tests/test_no_raw_corpus_readers.py` | Waechter: Korpusdateien werden ueber `corpus_io` gelesen, nicht roh. | docs 2, evaluations 1 | 2026-12-21 |
| `tools/tests/test_no_solver_inputs.py` | S4-Eingangsvariante ohne Loeser-Werte, Python-Teil | docs 3 | 2026-12-22 |
| `tools/tests/test_paired_gating_board_calls.py` | `--board-calls {sequential,parallel}` in `tools/paired_gating.py` (2026-12-04). | docs 2 | 2026-12-20 |
| `tools/tests/test_paired_gating_fixed_length.py` | `--fixed-length` in `tools/paired_gating.py` (2026-10-08, | docs 2 | 2026-12-20 |
| `tools/tests/test_paired_gating_recipe.py` | Rezeptdatei in `tools/paired_gating.py` (Klasse = Lauf; docs/working_rules.md | Kommentar 1, docs 2 | 2026-12-20 |
| `tools/tests/test_pending_stage_features.py` | g4: Zwischenstufen-Block (pending stage, 299 Werte), Python-Seite. | Kommentar 1, docs 1, evaluations 1 | 2026-12-22 |
| `tools/tests/test_policy_mask_revealed_fronts.py` | K2-Korpuskorrektur (PREREG_entity_search_generations.md par.3/par.6): ein | docs 2 | 2026-12-20 |
| `tools/tests/test_policy_width_415_to_451.py` | Policy-Breite 415 -> 451 (S1 des Netz-Tilings, `evaluations/PREREG_entity_net_tiling.md` par.4i-b, P2). | docs 2 | 2026-12-20 |
| `tools/tests/test_pre_push_logtext.py` | Code-Review 2026-09-26 #19: die Logtext-Herabstufung im pre-push-Haken | Kommentar 1, docs 3 | 2026-12-20 |
| `tools/tests/test_probe_val_data.py` | Reine Rechenfunktionen der Sondenhilfen `tools/probes/probe_val_data.py` (aus der Treue-Sonde des | docs 1 | 2026-12-21 |
| `tools/tests/test_replayer_skips_diagnostic_lines.py` | Diagnosezeilen im Partie-Log brechen den Replayer nicht mehr. | docs 4 | 2026-12-20 |
| `tools/tests/test_review2_measurement_chain.py` | Code-Review 2 (2026-10-02), Paket Messkette: Befunde 1, 3 und 4. | docs 2 | 2026-10-06 |
| `tools/tests/test_round5_enumeration_probe.py` | Tests der SR5-Sonde (tools/probes/round5_enumeration_probe.py) mit Attrappe des Rust-Einstiegs. | docs 3 | 2026-12-20 |
| `tools/tests/test_round_block_forms.py` | Form der A1-Rundenbloecke: Bestandspfad bitgleich (tools/round_block_forms.py, | Kommentar 1, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_round_block_probe.py` | A1-Sonde auf eingefrorenem Rumpf (tools/probes/round_block_probe.py, | Kommentar 1, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_round_seam_metric.py` | Naht an der Rundengrenze (tools/round_seam_metric.py, PREREG_entity_value_target.md par.4k, | docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_runtime_block_fields.py` | Waechter: jeder `laufzeit`-Block traegt seine vier Pflichtfelder. | docs 1, evaluations 1 | 2026-09-21 |
| `tools/tests/test_search_prior_divergence_map.py` | Tests fuer tools/probes/search_prior_divergence_map.py an Handbeispielen. | Kommentar 1, evaluations 1 | 2026-12-22 |
| `tools/tests/test_self_play_recipe.py` | Rezeptdatei in `self_play.py` (STATUS Fahrplan 3e, docs/working_rules.md | docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_server_edge_cases.py` | Code-Review 2 (2026-10-02), Paket Server: Randfaelle der HTTP-Schicht. | docs 2 | 2026-11-30 |
| `tools/tests/test_silent_skip_rule.py` | Waechter fuer Regel 5 des Konventions-Linters (stille Test-Skips). | docs 2 | 2026-12-20 |
| `tools/tests/test_single_pass_target_quality_probe.py` | Tests der Metrik-Funktionen der Sonde Zielqualitaet (PREREG_entity_g3_experiment_plan.md par.12a). | docs 2 | 2026-12-20 |
| `tools/tests/test_sparse_policies.py` | Duenne Policy-Ziele (engine/py/sparse_policies.py): Zugriff bitgleich zum dichten Tensor. | docs 2 | 2026-12-20 |
| `tools/tests/test_spec_add_field.py` | tools/spec_add_field.py: Feld landet vor 'heuristik_variante', wird nie ueberschrieben, --check schreibt nicht. | docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_stage3_arena_incomplete.py` | Waechter fuer Code-Review 2026-10-02 Befund 20: die Stufe-3-Arena in | docs 1 | 2026-10-03 |
| `tools/tests/test_start_tile_replay_from_log.py` | Die Startsetzung des Replays kommt AUS DEM LOG, nicht aus der Handregel. | docs 2 | 2026-12-20 |
| `tools/tests/test_stats_exact.py` | Waechter fuer den EINEN exakten Binomialtest (Durchsicht 2026-09-21, par.8h Punkt 4). | docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_swarm_move_agreement.py` | Tests fuer tools/probes/swarm_move_agreement.py auf synthetischen Records. | docs 2 | 2026-12-20 |
| `tools/tests/test_target_audit.py` | Tests fuer die reine Logik von tools/probes/target_audit.py (synthetische Policy-Vektoren und | Kommentar 1, docs 2 | 2026-12-22 |
| `tools/tests/test_tiling_cell_rows_train.py` | g2-b16 (Netz-Tiling S1): Werkzeug tools/probes/tiling_cell_rows_train.py, kleines synthetisches Modell. | Kommentar 1, docs 2 | 2026-12-20 |
| `tools/tests/test_tiling_st_cost_probe.py` | Tests des ST-Kostenlesers (tools/probes/tiling_st_cost_from_arena.py): Zeilenformat gegen den Rust-Test | docs 2 | 2026-12-20 |
| `tools/tests/test_train_recipe.py` | Rezeptdatei in `train.py` (Klasse = Trainings-Arm; docs/working_rules.md | docs 6 | 2026-12-22 |
| `tools/tests/test_trajectory_variant_cache_keys.py` | Varianten b11 bis b15 des Trajektorien-Bootstraps in BEIDEN Cache-Schluesseln | docs 3, evaluations 1 | 2026-12-22 |
| `tools/tests/test_two_pass_mechanism_probe.py` | Tests der Sonde tools/probes/two_pass_mechanism_probe.py (reine Funktionen, synthetische Daten; unittest). | docs 2 | 2026-12-13 |
| `tools/tests/test_unrated_reason.py` | Grund der Ungewertetheit im Historien-Eintrag (Nutzer-Meldung 2026-09-09: | Kommentar 1, docs 1 | 2026-09-09 |
| `tools/tests/test_upward_tolerant_divergence.py` | Waechter fuer den aufwaerts-toleranten Record-Vergleich (Nutzer-Entscheid 2026-09-13). | docs 2, evaluations 2 | 2026-12-20 |
| `tools/tests/test_value_head_buildup.py` | Test der reinen Bausteine von tools/probes/value_head_buildup.py an kleinen, von Hand | Kommentar 1 | 2026-12-24 |
| `tools/tests/test_value_residual_report.py` | Residuen-Report des Wertkopfs (tools/probes/value_residual_report.py, Netz-Audit Pruefung (2), | Kommentar 1, docs 2 | 2026-12-20 |
| `tools/tests/test_value_target_lambda_by_round.py` | lambda je Runde (PREREG_entity_search_generations.md par.4e). | docs 1, evaluations 1 | 2026-12-01 |
| `tools/tests/test_value_tower_move_divergence.py` | Tests fuer tools/probes/value_tower_move_divergence.py ohne Engine. | Kommentar 1, docs 3 | 2026-12-20 |
| `tools/tests/test_widen_flat_input_weight.py` | Warmstart-Verbreiterung der ersten Flach-Schicht (`train.widen_flat_input_weight`). | docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_window_key_covers_data_knobs.py` | Jeder Knopf, der die ZIELE oder EINGABEN im Cache veraendert, steht im | docs 4, evaluations 2 | 2026-12-22 |

## CHRONICLE (41)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/build_dose_curve_g2.py` | Dosispruefung g2 (PREREG_entity_g2_dose_curve.md par.7b, Ausfuehrung 2026-12-03): Listen und Traeger-Manifeste | evaluations 2 | 2026-12-05 |
| `tools/build_train_val_brier_file_sets.py` | tools/build_train_val_brier_file_sets.py -- die zwei Dateimengen des Train/Val-Brier-Tests | evaluations 2 | 2026-12-05 |
| `tools/build_window_entity_g4.py` | tools/build_window_entity_g4.py -- Fensterlisten des g4-Trainings bauen. | evaluations 1 | 2026-12-25 |
| `tools/chains/entity_g3_b31_st_arena.ps1` | Arena ST am g3-b31-Netz (evaluations/PREREG_entity_generation_cost.md par.2c; Nutzer 2026-12-22: "ist die frage ob st | evaluations 1 | 2026-12-22 |
| `tools/chains/entity_g4_absorption.ps1` | Rueckblick zum Generationswechsel g3 -> g4 (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 8; Skill | evaluations 1 | 2026-12-20 |
| `tools/chains/entity_g4_compare_probe_chunk.ps1` | Probe-Chunks der VERGLEICHSFORM fuer den Korpus-Vergleich (evaluations/PREREG_entity_generation_cost.md par.14; | evaluations 2 | 2026-12-23 |
| `tools/chains/entity_round1_search_depth.ps1` | Tiefere Suche in Runde 1 (evaluations/PREREG_entity_round1_search_depth.md par.2): g4-b01sN gegen sich selbst, | evaluations 1 | 2026-12-24 |
| `tools/lambda_by_round_analysis.py` | tools/lambda_by_round_analysis.py -- Auswertung der Analyse lambda je Runde | evaluations 2 | 2026-12-01 |
| `tools/lib/cpu_free.sh` | shellcheck shell=bash | evaluations 1 | 2026-09-21 |
| `tools/probes/arena_inference_share_probe.py` | Anteil der Netz-Inferenz an der Partiezeit der Netz-gegen-Netz-Arena. | evaluations 1 | 2026-12-08 |
| `tools/probes/arena_sequential_stop_replay.py` | tools/probes/arena_sequential_stop_replay.py -- Wald-Abbruch an Arenen fester Laenge nachspielen. | evaluations 1 | 2026-12-13 |
| `tools/probes/baseline_vs_dgen.py` | Auswertung der Basislinie (PREREG_foreign_position_baseline.md par.7): Aufschlag(X) minus D_gen. | evaluations 1 | 2026-12-24 |
| `tools/probes/chip_round_points.py` | Chip-Punkte-Zerlegung: Tiling-Punkte je Brett und Runde gegen Chip-Komplettierungen. | evaluations 1 | 2026-12-16 |
| `tools/probes/corpus_s0_chip_target_count.py` | Zaehlt je Korpus-Klasse die Tiling-Waehler (`tiling_choice.chooser`) und die daraus ableitbaren Chip-Policy-Ziele | evaluations 2 | 2026-12-19 |
| `tools/probes/deviate_redraw_acceptance.py` | Abnahme des Neuziehens an Zweierwahlen (PREREG_deviation_diversity_rebuild.md par.5, Bauform-Pruefungen Nr. 1-4). | evaluations 2 | 2026-12-25 |
| `tools/probes/deviate_side_margin_probe.py` | Margin der abweichenden Seite in Weg-C-Partien. | evaluations 2 | 2026-12-03 |
| `tools/probes/deviation_dose_count.py` | tools/probes/deviation_dose_count.py -- wie viel Material liegt HINTER einer Abweichung? | evaluations 2 | 2026-12-23 |
| `tools/probes/envelope_profile_fit.py` | Huellenprofil w_e je Traeger aus einem checkpoint_val_eval-Dump (Faktor D von Plan S, | evaluations 2 | 2026-12-11 |
| `tools/probes/frozen_twin_identity.py` | Sind zwei eingefrorene Artefakte desselben Netzes Zug fuer Zug GLEICH? (PREREG_entity_net_tiling.md par.4i-h-11) | evaluations 1 | 2026-12-19 |
| `tools/probes/g2_probe_chunk_check.py` | Pruefung des Probe-Chunks vor der g2-Erzeugung (PREREG_entity_search_generations.md par.6c Nr. 5, | evaluations 1 | 2026-12-02 |
| `tools/probes/g3_b09_stage2_rule.py` | tools/probes/g3_b09_stage2_rule.py -- Stufe-2-Regel von g3-b09 (PREREG_entity_g3_window.md par.15.3). | evaluations 5 | 2026-12-16 |
| `tools/probes/lambda_sweep_recalc.py` | tools/probes/lambda_sweep_recalc.py -- die zwei offenen Nachrechnungen zum lambda-Sweep | evaluations 3 | 2026-12-11 |
| `tools/probes/leaf_sample_scale_fit.py` | Fit der Blattwert-Skala auf Suchblaettern (evaluations/PREREG_entity_value_metric_validation.md par.7f, | evaluations 6 | 2026-12-08 |
| `tools/probes/margin_moments_record_probe.py` | Ende-zu-Ende-Probe des Form-Felds (PREREG_entity_shared_base_towers.md par.5d, Teil 2): | evaluations 1 | 2026-12-05 |
| `tools/probes/node_sims_from_arena.py` | Sims je Knotenart aus einem Arena-Artefakt (PREREG_entity_search_generations.md par.4d, Arm R2). | evaluations 2 | 2026-12-01 |
| `tools/probes/paired_reference_arena_summary.py` | Gepaarte Auswertung einer Arena gegen eine Bezugs-Arena mit gleichen Seeds und gleicher Seite A. | evaluations 2 | 2026-12-18 |
| `tools/probes/pending_stage_window_count.py` | Zaehlung des Zwischenstufen-Blocks auf einem Korpus (PREREG_entity_input_sight_gaps.md par.7a/par.7b). | evaluations 1 | 2026-12-20 |
| `tools/probes/plan_t_factorial_summary.py` | Auswertung von g3 Plan T (2^(4-1), Generator E = ACD) nach PREREG_entity_g3_experiment_plan.md par.3 und par.6. | evaluations 1 | 2026-12-14 |
| `tools/probes/policy_certainty_noise_precheck.py` | Vorpruefung zu g4 T4 (PREREG_entity_g4_experiment_plan.md par.7 Nr. 7): trifft das Gewicht der | evaluations 2 | 2026-12-20 |
| `tools/probes/position_probe_common.py` | Gemeinsame Bausteine der Stellungs-Sonden `excursion_move_choice.py` und `foreign_position_baseline.py`. | evaluations 2 | 2026-12-23 |
| `tools/probes/stack_chance_from_arena.py` | K6b-Auswertung eines gepaarten Arena-Artefakts (`tools/paired_gating.py --log-games`). | evaluations 1 | 2026-12-01 |
| `tools/probes/stack_front_sight_probe.py` | Vorderseiten-Sonde: sieht das Champion-Netz am Knoten "Stapelwahl nach dem Aufhoeren", WELCHE Platten gezogen wurden? | evaluations 2 | 2026-12-20 |
| `tools/probes/stale_tiling_lock_in_solver_preview.py` | Sonde: rechnet die Loeser-Vorschau mitten im Drafting mit der Reihen-Sperre der Vorrunde? | evaluations 1 | 2026-12-18 |
| `tools/probes/subsample_mask_equivalence_probe.py` | Pruefung "q je Runde" gegen das skalare q (evaluations/PREREG_entity_value_target.md par.10.31). | evaluations 2 | 2026-12-02 |
| `tools/probes/wegc_forced_site_count.py` | tools/probes/wegc_forced_site_count.py -- erzwungene Weg-C-Stellen im ganzen Korpus zaehlen. | evaluations 4 | 2026-12-22 |
| `tools/probes/win_prob_calibration_slope.py` | Kalibrierungs-Steigung des Wertkopfs je Runde aus Dumps von | evaluations 4 | 2026-12-05 |
| `tools/tests/test_build_line_parts.py` | `tools/build_line_parts.py` (PREREG_entity_line_parts_value_head.md par.3): Ziele je Datei ueber | evaluations 1 | 2026-12-24 |
| `tools/tests/test_build_window_entity_g4.py` | Fensterbauer g4: Reihenfolge ueber einen fortgesetzten Lauf, Ueberhang und Luecke (ohne Korpusdateien). | evaluations 1 | 2026-12-25 |
| `tools/tests/test_line_parts.py` | Linien-Teile im Hauptkopf `engine/py/line_parts.py` (PREREG_entity_line_parts_value_head.md par.3): | evaluations 1 | 2026-12-24 |
| `tools/tests/test_position_probes.py` | Synthetische Tests der Stellungs-Sonden (position_probe_common, excursion_move_choice, | evaluations 2 | 2026-12-23 |
| `tools/tests/test_selfplay_followup_timeout.py` | Not-Deckel des Chunks: Formel ohne feste Klammer, waechst mit Folgepartien (Blatt-Stichprobe, Ausflug). | evaluations 1 | 2026-12-21 |

## UNNAMED (12)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/arena_progress.py` | Knappe Fortschrittszeile je Block fuer `frozen_referee_match` (Nutzer 2026-12-19: Werte, die sich je Block nicht | niemand | 2026-12-20 |
| `tools/chains/entity_g4_s2_pull_watch.ps1` | Waechter: g4-Erzeugung Seed 2 von der zweiten Maschine abholen, sobald ihr Bericht fertig ist | niemand | 2026-12-23 |
| `tools/probes/states_per_game_probe.py` | M1c-Vorpruefung (evaluations/PREREG_entity_value_target.md par.4j, "M1c"): Zahl der Partien und | niemand | 2026-12-01 |
| `tools/search_trace_export.py` | Such-Trace je Zug einer geloggten Partie exportieren, fuer docs/entity_search_walkthrough.html. | niemand | 2026-12-18 |
| `tools/tests/test_audit_flat_columns.py` | Spaltenzuordnung der Audit-Sonden bei Eingaengen ohne Loeser-Werte und mit Zwischenstufen-Block (g4, Breite 1127). | niemand | 2026-12-23 |
| `tools/tests/test_build_row_masks.py` | `tools/build_row_masks.py` (PREREG_entity_deviation_excursion_benefit.md par.10.6): Fensterregel, | niemand | 2026-12-23 |
| `tools/tests/test_corpus_completeness_check.py` | Vollstaendigkeitspruefung: abgeschnittene Partie, Inhalts-Dublette unter anderer game_id. | niemand | 2026-12-23 |
| `tools/tests/test_dashboard_referee_edge.py` | Tests fuer tools/dashboard_referee_edge.py: Referee-Kanten gegen die eingefrorene Tessa im Dashboard. | niemand | 2026-12-20 |
| `tools/tests/test_excursion_contrast_robustness.py` | Auswertung der Sonde `excursion_contrast_robustness.py`, ohne Engine und ohne Netz. | niemand | 2026-12-25 |
| `tools/tests/test_prereg_todo_line.py` | OFFEN-Zeile der Preregs: Lesen, "wartet auf Nutzer", Hygiene-Pruefung (tools/prereg_todo_line.py, Regel 9). | niemand | 2026-12-21 |
| `tools/tests/test_row_mask.py` | Zeilenmaske `engine/py/row_mask.py` (PREREG_entity_deviation_excursion_benefit.md par.10.6): | niemand | 2026-12-24 |
| `tools/tests/test_tiling_choice_exploration.py` | Reine Funktionen von tools/probes/tiling_choice_exploration.py (evaluations/PREREG_tiling_choice_exploration.md). | niemand | 2026-12-23 |

