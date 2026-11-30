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

**Stand: 123 Dateien** = 111 WIRED + 1 DOCUMENTED + 1 CHRONICLE + 10 UNNAMED.

## WIRED (111)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/analyze_game_log.py` | tools/analyze_game_log.py -- wiederverwendbares Werkzeug zur Analyse von | Aufruf 5, Kommentar 10, Regeln 95, docs 4, evaluations 63 | 2026-10-08 |
| `tools/anchor_arena.py` | Arena gegen den EINGEFRORENEN Anker (B2 der Kapselungs-Kette). | Kommentar 1, Regeln 14, docs 4, evaluations 6 | 2026-09-12 |
| `tools/arena.py` | Mosaic-AI — Arena (Rust-Engine) | Aufruf 9, Kommentar 7, Regeln 80, docs 6, evaluations 176 | 2026-10-03 |
| `tools/arena_trends.py` | Mosaic-AI — Arena-Trend-Log (Task #92, 2026-07-24, Nutzer-Anstoss). | Regeln 5, docs 2, evaluations 1 | 2026-07-24 |
| `tools/argmax_profile.sh` | argmax-Instrument (Tor 2a, docs/generation_loop.md): 200 Partien @400, Seed 20260931, deterministisch, | Regeln 11, docs 1, evaluations 6 | 2026-09-04 |
| `tools/backup_common.ps1` | (kein Kopfkommentar) | Aufruf 3, Kommentar 1, Regeln 6, docs 1 | 2026-08-31 |
| `tools/block_stats.py` | tools/block_stats.py -- Blockmittel fuer Arena-Auswertungen, EINE Bauform. | Aufruf 1, Regeln 6, docs 1, evaluations 1 | 2026-09-21 |
| `tools/brier_best_checkpoint.py` | Welche Checkpoint-Datei eines Trainingslaufs ist die Brier-beste? (Code-Review 2, Befund 1) | Aufruf 1, Kommentar 1, Regeln 7, docs 3, evaluations 1 | 2026-10-06 |
| `tools/build_cache_incremental.py` | Cache JE DATEI, auch WAEHREND der Erzeugung (PREREG_cache_build_time.md par.6, | Aufruf 7, Regeln 30, docs 6, evaluations 15 | 2026-11-30 |
| `tools/build_cache_parallel.py` | Parallel gebauter Trainings-Cache (PREREG_cache_build_time.md Hebel 1). | Aufruf 4, Kommentar 3, Regeln 14, docs 4, evaluations 2 | 2026-11-30 |
| `tools/build_cache_serial.py` | Seriell gebauter Referenz-Cache (PREREG_cache_build_time.md par.4). | Regeln 6, docs 2, evaluations 2 | 2026-11-30 |
| `tools/build_frozen_golden_probe.py` | Golden-Probe-Generator fuer eingefrorene Champion-Artefakte | Aufruf 1, Regeln 11, docs 3, evaluations 4 | 2026-09-21 |
| `tools/build_release.py` | Mosaic-AI — Release-Build-Skript (Task #96) | Regeln 12, docs 6, evaluations 4 | 2026-09-21 |
| `tools/cache_doctor.py` | Doktor fuer die FENSTER-Caches (`data/.cache_<schluessel>.h5`): wem gehoert | Aufruf 4, Regeln 10, docs 4, evaluations 2 | 2026-09-16 |
| `tools/cache_inventory.py` | Inventar der Datei-Cache-Bloecke: welcher Block gehoert zu welcher Datei? | Aufruf 1, Regeln 11, docs 4, evaluations 4 | 2026-08-30 |
| `tools/chance_node_pretest.py` | tools/chance_node_pretest.py -- Billiger Vortest zur Stochastic-MuZero- | Regeln 6, docs 2, evaluations 2 | 2026-09-21 |
| `tools/check_conventions.py` | tools/check_conventions.py -- Konventions-Linter (Baustein A5). | Aufruf 6, Kommentar 2, Regeln 31, docs 4, evaluations 12 | 2026-09-27 |
| `tools/checkpoint_val_eval.py` | tools/checkpoint_val_eval.py -- Trainings-Checkpoints auf einer Val-Dateiliste | Kommentar 1, Regeln 8, docs 3, evaluations 18 | 2026-11-30 |
| `tools/corpus_sanity_check.py` | Sanity-Check eines Self-Play-Korpus auf den sechs Standard-Kennzahlen | Aufruf 3, Regeln 43, docs 4, evaluations 40 | 2026-10-04 |
| `tools/correct_corpus_k1_k2.py` | K1/K2-Korrektur alter Self-Play-Korpora (PREREG_entity_search_generations.md par.3, par.6). | Aufruf 2, docs 1, evaluations 2 | 2026-11-30 |
| `tools/elo_tracker.py` | Mosaic-AI -- Elo-Tracking-Infrastruktur (Task #62) | Aufruf 4, Kommentar 1, Regeln 35, docs 7, evaluations 15 | 2026-09-27 |
| `tools/freeze_heuristic.py` | Friert eine Heuristik als vollstaendiges Agenten-Artefakt ein. | Aufruf 1, Regeln 10, docs 3, evaluations 4 | 2026-09-12 |
| `tools/frozen_champion_worker.py` | Wave-3-Worker (PREREG_agent_encapsulation.md par.8): persistenter Prozess | Aufruf 1, Kommentar 1, Regeln 14, docs 1, evaluations 3 | 2026-09-12 |
| `tools/frozen_name_dialect.py` | Uebersetzt Heuristik-Variantennamen an der Grenze zu einem eingefrorenen | Aufruf 1, Kommentar 5, Regeln 9, docs 2 | 2026-09-12 |
| `tools/frozen_referee_match.py` | Wave-3-Referee (PREREG_agent_encapsulation.md par.8): Partie-Serie Seite A | Aufruf 3, Kommentar 2, Regeln 29, docs 4, evaluations 15 | 2026-09-25 |
| `tools/game_log_report.py` | tools/game_log_report.py -- die MARKDOWN-DARSTELLUNG einer Partie-Analyse. | Kommentar 1, Regeln 9, docs 2, evaluations 3 | 2026-10-08 |
| `tools/gating_block_z.py` | tools/gating_block_z.py -- Block-z je Tor-1-Seed und gepoolt, aus paired_gating-Artefakten. | Aufruf 1, Regeln 14, docs 2, evaluations 7 | 2026-10-03 |
| `tools/generate_carrier_manifest.py` | Erzeuger fuer Policy-Traeger-Manifeste (Rekonstruktion, 2026-08-29). | Regeln 14, docs 2, evaluations 8 | 2026-09-04 |
| `tools/generate_knob_docs.py` | Erzeugt docs/knobs.md aus der MOSAIC_*-Knopf-Registratur. | Aufruf 2, Kommentar 1, Regeln 21, docs 4, evaluations 10 | 2026-08-27 |
| `tools/generate_prereg_index.py` | tools/generate_prereg_index.py -- erzeugt den Tabellenteil von | Aufruf 2, Regeln 34, docs 3, evaluations 19 | 2026-08-15 |
| `tools/generate_tools_index.py` | Erzeugt `docs/tools_index.md`: was liegt in tools/, wozu, und wird es benutzt? | Regeln 5, docs 2, evaluations 1 | 2026-09-09 |
| `tools/gumbel_scale_calibration.py` | tools/gumbel_scale_calibration.py -- Task #18, Schritt 1: ist GUMBEL_C_SCALE | Kommentar 1, Regeln 15, docs 3, evaluations 8 | 2026-09-25 |
| `tools/hooks/pre-commit` | tools/hooks/pre-commit -- ruft den Konventions-Linter (Baustein A5) auf. | Aufruf 8, Kommentar 1, Regeln 23, docs 4, evaluations 7 | 2026-09-06 |
| `tools/hooks/pre-push` | tools/hooks/pre-push -- Golden-Waechter (A1-A4, `cargo test --release`), aber | Aufruf 4, Kommentar 4, Regeln 27, docs 6, evaluations 10 | 2026-10-09 |
| `tools/hybrid_paired_arena.py` | Task #88 (Hybrid-Suche 2x2, kausaler Kopf-Test) -- gepaarter Arena-Runner | Kommentar 1, Regeln 8, docs 3, evaluations 2 | 2026-09-02 |
| `tools/lib/cpu_free.sh` | shellcheck shell=bash | Regeln 8, evaluations 1 | 2026-09-21 |
| `tools/mosaic_backup.ps1` | (kein Kopfkommentar) | Aufruf 2, Regeln 13, docs 4, evaluations 1 | 2026-08-31 |
| `tools/mosaic_backup_credential.ps1` | (kein Kopfkommentar) | Aufruf 1, Regeln 4, docs 1 | 2026-08-31 |
| `tools/paired_arena_arm_worker.py` | Ein-Arm-Worker für den gepaarten Speed-Bündel-A/B (Phase 2a/2b, | Aufruf 2, Kommentar 1, Regeln 20, docs 1, evaluations 9 | 2026-09-03 |
| `tools/paired_arena_env_ab.py` | tools/paired_arena_env_ab.py -- generischer gepaarter Zwei-Arm-A/B fuer | Aufruf 3, Regeln 44, docs 5, evaluations 26 | 2026-09-21 |
| `tools/paired_arena_plate_ab.py` | Gepaarter A/B fuer Task #93 (Wertungsplatten-Shaping-Toggle, 2026-07-25): | Kommentar 2, Regeln 12, docs 3, evaluations 4 | 2026-09-21 |
| `tools/paired_arena_plate_arm_worker.py` | Ein-Arm-Worker fuer den Task-#93-Wertungsplatten-Shaping-A/B | Aufruf 1, Regeln 5, docs 2 | 2026-07-28 |
| `tools/paired_arena_shrink_ab.py` | Gepaarter A/B fuer Task #78 (v12c Value-Shrinkage-Toggle, 2026-07-23): | Aufruf 1, Kommentar 1, Regeln 8, docs 3, evaluations 1 | 2026-09-21 |
| `tools/paired_arena_shrink_arm_worker.py` | Ein-Arm-Worker fuer den Task-#78-Value-Shrinkage-A/B (VALUE_SHRINK_ENABLED | Aufruf 2, Regeln 6, docs 2 | 2026-07-23 |
| `tools/paired_gating.py` | Gepaartes Netz-vs-Netz-Gating als STANDARD-Werkzeug fuer Kandidaten- | Aufruf 15, Kommentar 4, Regeln 68, docs 7, evaluations 37 | 2026-10-08 |
| `tools/plate_points_from_arena.py` | Wertungsplatten-Punkte und Strafleiste aus gepaarten Arena-Ergebnissen ziehen. | Kommentar 1, Regeln 42, docs 4, evaluations 161 | 2026-09-21 |
| `tools/platt_fit.py` | tools/platt_fit.py -- Platt-Kalibrierungs-Fit des Value-Kopfs gegen den | Kommentar 2, Regeln 18, docs 5, evaluations 8 | 2026-09-21 |
| `tools/probes/arena_column_probe.py` | Volle Spalten in der ARENA -- aus den Partie-Logs rekonstruiert. | Aufruf 2, Kommentar 1, Regeln 37, docs 3, evaluations 24 | 2026-09-19 |
| `tools/probes/column_build_structural_probe.py` | Strukturelle Spaltenbau-Messung an VORHANDENEN Arena-Partien (Auftrag | Aufruf 1, Kommentar 2, Regeln 13, docs 1, evaluations 1 | 2026-08-25 |
| `tools/probes/column_completion_gap_probe.py` | Vollendungs-Luecken-Sonde (Auftrag 2026-08-23, Erweiterung von | Regeln 9, docs 1, evaluations 1 | 2026-08-25 |
| `tools/probes/corpus_column_outcome_symmetry_probe.py` | PREREG_heuristic_v2_long_rows.md par.3b.4, Stufe 0 -- Symmetrie-Pruefung. | Regeln 7, docs 2, evaluations 3 | 2026-08-28 |
| `tools/probes/generator_repro_probe.py` | Reproduziert der heutige Build den v22-Korpus-Erzeuger? (Nutzer-Auftrag 2026-08-26) | Regeln 4, evaluations 3 | 2026-09-21 |
| `tools/probes/row_preference_probe.py` | Musterreihen-Praeferenz-Sonde (Auftrag 2026-08-23): prueft die Nutzer- | Regeln 11, docs 1, evaluations 2 | 2026-09-21 |
| `tools/probes/triangle_hull_coverage_probe.py` | PREREG_heuristic_v2_long_rows.md par.3b.8 Stufe D -- Huellen-Deckung. | Aufruf 1, Kommentar 1, Regeln 9, docs 1, evaluations 3 | 2026-09-21 |
| `tools/r4_value_calibration.py` | Mosaic-AI -- Runde-4-Ende-Value-Kalibrierung gegen exakte Ground Truth | Aufruf 1, Regeln 11, docs 3, evaluations 6 | 2026-10-02 |
| `tools/r4b_zone_probe.py` | tools/r4b_zone_probe.py -- Endspiel-Zonen-URSACHENANALYSE (v20-Aera-Task, | Regeln 11, docs 3, evaluations 5 | 2026-10-02 |
| `tools/r5_value_calibration.py` | Mosaic-AI -- Runde-5-Value-/Punkte-Kopf-Kalibrierung gegen exakte Ground Truth | Aufruf 1, Kommentar 1, Regeln 20, docs 4, evaluations 11 | 2026-11-30 |
| `tools/recipe_config.py` | Rezeptdateien fuer Werkzeuge mit vielen Flags -- EIN gemeinsamer Helfer. | Aufruf 1, Kommentar 1, Regeln 6, docs 2, evaluations 2 | 2026-10-04 |
| `tools/relabel_drafts_with_net.py` | PREREG_reanalyze_label_depth.md par.A4 -- Reanalyze im engeren Sinn: die | Regeln 5, docs 1, evaluations 2 | 2026-09-03 |
| `tools/restic_env.sh` | Sammelstelle fuer die restic-Umgebung. Von tools/restic_*.sh gesourcet. | Regeln 7, docs 1, evaluations 4 | 2026-09-20 |
| `tools/runtime_block.py` | tools/runtime_block.py -- der `laufzeit`-Pflichtblock fuer Mess-Artefakte. | Aufruf 1, Kommentar 1, Regeln 7, docs 1, evaluations 2 | 2026-09-21 |
| `tools/scoring_tile_sensitivity.py` | Mosaic-AI -- Wertungsplatten-Diagnose, Teil 3: Policy-/Value-Sensitivitaet | Kommentar 1, Regeln 8, docs 2, evaluations 2 | 2026-09-21 |
| `tools/set_champion.py` | tools/set_champion.py -- setzt den amtierenden Champion fuer das Server- | Aufruf 3, Kommentar 1, Regeln 17, docs 5, evaluations 2 | 2026-07-27 |
| `tools/snapshot_models.ps1` | (kein Kopfkommentar) | Aufruf 1, Regeln 5, docs 3 | 2026-08-31 |
| `tools/spec_add_field.py` | Ein Pflichtfeld in lebende Spec-Dateien nachziehen (models/*.spec.json). | Aufruf 3, Kommentar 1, Regeln 12, docs 1, evaluations 5 | 2026-09-07 |
| `tools/stamp_cache_key.py` | Praegt einem VORHANDENEN Trainings-Cache seinen Fenster-Schluessel auf | Aufruf 4, Regeln 9, docs 2 | 2026-11-30 |
| `tools/stats_exact.py` | tools/stats_exact.py -- exakte Tests ohne scipy, EINE Bauform. | Aufruf 1, Regeln 3, evaluations 1 | 2026-09-21 |
| `tools/tests/source_parser.py` | Hilfsmodul der Rezept-Tests: den argparse-Parser eines Werkzeugs aus | Aufruf 2, Kommentar 1, Regeln 5, docs 2 | 2026-09-27 |
| `tools/tests/test_action_id_mirror.py` | Waechter gegen stille Aktions-ID-Kollisionen: Python-Spiegel gegen Rust. | Kommentar 1, Regeln 4, docs 1, evaluations 1 | 2026-11-30 |
| `tools/tests/test_analyze_game_log_moon_nodes.py` | Mondreihenfolge eines Netz-Steinzugs aus den `choose_moon_top`-Zeilen | Regeln 2, docs 1, evaluations 1 | 2026-10-08 |
| `tools/tests/test_analyze_game_log_pass.py` | Pass als eigene Log-Zeile (Nutzer 2026-09-07; PREREG_action_id_logging.md S2, Luecke 1 | Regeln 2, evaluations 1 | 2026-09-10 |
| `tools/tests/test_cache_doctor.py` | Waechter fuer `tools/cache_doctor.py` -- die fuenf Defekte der Abnahme vom | Regeln 2, docs 1 | 2026-09-16 |
| `tools/tests/test_cache_key_feature_formula_version.py` | Waechter: die Merkmals-FORMEL und die Merkmals-QUELLE stehen in BEIDEN | Aufruf 1, Regeln 4, docs 1, evaluations 1 | 2026-09-17 |
| `tools/tests/test_cache_key_knobs_are_env_coupled.py` | Waechter: jeder DATENWIRKSAME Knopf des Fenster-Schluessels muss aus der | Aufruf 2, Kommentar 1, Regeln 5, docs 1 | 2026-09-17 |
| `tools/tests/test_cache_key_path_form.py` | Waechter: die PFADFORM der Dateiliste im Fenster-Schluessel muss bei | Aufruf 1, Kommentar 1, Regeln 5, docs 2 | 2026-09-17 |
| `tools/tests/test_cache_overwrite_guard.py` | Der Ueberschreib-Schutz in `build_cache_parallel.merge` (2026-09-16). | Regeln 2, docs 1 | 2026-09-16 |
| `tools/tests/test_correct_corpus_k1_k2.py` | Abnahmen fuer tools/correct_corpus_k1_k2.py (PREREG_entity_search_generations.md par.6). | Aufruf 1, evaluations 1 | 2026-11-30 |
| `tools/tests/test_elo_tracker_units.py` | Block-Bootstrap und Frueh-Stopp-Markierung im Elo-Tracker (2026-09-12). | Regeln 2, evaluations 1 | 2026-09-12 |
| `tools/tests/test_ladder_identity_fallback.py` | Namensaufloesung KI-Modell -> Elo-Leiter (Nutzer-Meldung 2026-09-09: das | Kommentar 1, Regeln 1 | 2026-09-09 |
| `tools/tests/test_margin_thresholds.py` | E2-Arm: Margen-Schwellen am WDL-Logit (`--margin-thresholds`). | Kommentar 1, Regeln 2, docs 1 | 2026-11-30 |
| `tools/tests/test_moon_target_from_policy.py` | Das Ziel des `moon`-Kopfs aus der Suchverteilung (Arm v29-b04). | Regeln 1 | 2026-09-16 |
| `tools/tests/test_name_path_cache_key_guard.py` | Waechter: auch der NAMENSPFAD des Fenster-Caches prueft Name gegen Inhalt. | Regeln 3, docs 2 | 2026-09-16 |
| `tools/tests/test_no_raw_corpus_readers.py` | Waechter: Korpusdateien werden ueber `corpus_io` gelesen, nicht roh. | Regeln 1, evaluations 1 | 2026-09-21 |
| `tools/tests/test_paired_gating_recipe.py` | Rezeptdatei in `tools/paired_gating.py` (Klasse = Lauf; docs/working_rules.md | Kommentar 1, Regeln 1 | 2026-09-27 |
| `tools/tests/test_paired_gating_resume.py` | Zwischenstand je Block und `--resume` in `tools/paired_gating.py` | Aufruf 1, Regeln 3, docs 2 | 2026-10-08 |
| `tools/tests/test_policy_mask_fallback.py` | Code-Review 2026-09-26 #16: ein Record mit `fallback_random_action: true` | Aufruf 1 | 2026-09-27 |
| `tools/tests/test_pre_push_logtext.py` | Code-Review 2026-09-26 #19: die Logtext-Herabstufung im pre-push-Haken | Kommentar 1, Regeln 1 | 2026-09-27 |
| `tools/tests/test_recipe_config.py` | Rezeptdatei-Helfer `tools/recipe_config.py` (Regel "Rezeptdatei statt langer | Regeln 1, docs 1 | 2026-10-04 |
| `tools/tests/test_replayer_skips_diagnostic_lines.py` | Diagnosezeilen im Partie-Log brechen den Replayer nicht mehr. | Regeln 2, docs 1 | 2026-09-17 |
| `tools/tests/test_review2_measurement_chain.py` | Code-Review 2 (2026-10-02), Paket Messkette: Befunde 1, 3 und 4. | Regeln 1, docs 1 | 2026-10-06 |
| `tools/tests/test_runtime_block_fields.py` | Waechter: jeder `laufzeit`-Block traegt seine vier Pflichtfelder. | Regeln 1, evaluations 1 | 2026-09-21 |
| `tools/tests/test_self_play_recipe.py` | Rezeptdatei in `self_play.py` (STATUS Fahrplan 3e, docs/working_rules.md | Regeln 1, evaluations 1 | 2026-10-09 |
| `tools/tests/test_selfplay_manifest_flags.py` | Jedes argparse-Flag von self_play.py mit Verhaltenswirkung landet im Lauf-Manifest. | Aufruf 1, Regeln 3, evaluations 1 | 2026-10-04 |
| `tools/tests/test_server_edge_cases.py` | Code-Review 2 (2026-10-02), Paket Server: Randfaelle der HTTP-Schicht. | Regeln 1, docs 1 | 2026-11-24 |
| `tools/tests/test_spec_add_field.py` | tools/spec_add_field.py: Feld landet vor 'heuristik_variante', wird nie ueberschrieben, --check schreibt nicht. | Aufruf 1, Regeln 3, evaluations 1 | 2026-09-06 |
| `tools/tests/test_spec_env.py` | Waechter fuer die EINE Spec-Feld-Abbildung (Durchsicht 2026-09-21, par.8h Fund 6). | Aufruf 1, Regeln 2, evaluations 1 | 2026-09-21 |
| `tools/tests/test_start_tile_replay_from_log.py` | Die Startsetzung des Replays kommt AUS DEM LOG, nicht aus der Handregel. | Regeln 1 | 2026-09-12 |
| `tools/tests/test_stats_exact.py` | Waechter fuer den EINEN exakten Binomialtest (Durchsicht 2026-09-21, par.8h Punkt 4). | Regeln 1, evaluations 1 | 2026-09-21 |
| `tools/tests/test_supply_demand_features.py` | E4-Block (Angebots-Bedarfs-Sicht), Python-Seite: Spiegel, Knopf, Schaltstelle. | Kommentar 1, Regeln 1 | 2026-10-02 |
| `tools/tests/test_train_manifest_flags.py` | Jedes argparse-Flag von train.py mit Verhaltenswirkung landet im Manifest (`_cli_args`). | Aufruf 2, Kommentar 1, Regeln 5, evaluations 1 | 2026-09-06 |
| `tools/tests/test_train_recipe.py` | Rezeptdatei in `train.py` (Klasse = Trainings-Arm; docs/working_rules.md | Regeln 2, docs 2 | 2026-11-30 |
| `tools/tests/test_trajectory_bootstrap.py` | Trajektorien-Bootstrap (PREREG_v35_window.md par.12a, Arm v35-b03). | Aufruf 1, Regeln 2, evaluations 1 | 2026-10-08 |
| `tools/tests/test_trajectory_variant_cache_keys.py` | Varianten b11 bis b15 des Trajektorien-Bootstraps in BEIDEN Cache-Schluesseln | Regeln 1, evaluations 1 | 2026-11-30 |
| `tools/tests/test_unrated_reason.py` | Grund der Ungewertetheit im Historien-Eintrag (Nutzer-Meldung 2026-09-09: | Kommentar 1, Regeln 1 | 2026-09-09 |
| `tools/tests/test_upward_tolerant_divergence.py` | Waechter fuer den aufwaerts-toleranten Record-Vergleich (Nutzer-Entscheid 2026-09-13). | Regeln 3, evaluations 2 | 2026-09-20 |
| `tools/tests/test_weight_average.py` | Gewichtsmittelung (`weight_average.py`, train.py `--weight-average`), Schwerpunkt | Regeln 1, evaluations 1 | 2026-11-30 |
| `tools/tests/test_window_cache_key_planes_ablation.py` | Der Fenster-Cache-Schluessel muss den Ablations-Schalter kennen. | Aufruf 1, Kommentar 1, Regeln 6, evaluations 3 | 2026-11-30 |
| `tools/tests/test_window_key_covers_data_knobs.py` | Jeder Knopf, der die ZIELE oder EINGABEN im Cache veraendert, steht im | Regeln 2, evaluations 1 | 2026-10-08 |
| `tools/verify_backup.ps1` | (kein Kopfkommentar) | Aufruf 1, Regeln 8, docs 4 | 2026-09-09 |
| `tools/verify_frozen_heuristic.py` | Prueft ein eingefrorenes Heuristik-Artefakt gegen seine Golden Probe. | Aufruf 2, Kommentar 3, Regeln 23, docs 2, evaluations 11 | 2026-11-30 |
| `tools/window_train_split.py` | tools/window_train_split.py -- den Train/Val-Split von train.py VORAB | Aufruf 6, Kommentar 2, Regeln 22, docs 3, evaluations 13 | 2026-11-30 |

## DOCUMENTED (1)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/probes/correct_corpus_k1_k2_check.py` | Abnahme (b) der K1/K2-Korpuskorrektur (tools/correct_corpus_k1_k2.py) auf echten Dateien. | docs 1 | 2026-11-30 |

## CHRONICLE (1)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/tests/test_entity_net.py` | MosaicEntityNet (PREREG_entity_attention_architecture.md, Arm `fs_entity`). | evaluations 1 | 2026-11-30 |

## UNNAMED (10)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/tests/test_asymmetric_policy_masks.py` | Policy-Masken des asymmetrischen Self-Plays in der Bauschleife (Bauplan 7, Tests 8.3). | niemand | 2026-10-03 |
| `tools/tests/test_block_stats.py` | Waechter fuer die EINE Blockmittel-Regel (Durchsicht 2026-09-21, par.8h Fund 3). | niemand | 2026-09-21 |
| `tools/tests/test_corpus_io_atomic.py` | Code-Review 2026-09-26 #23: `corpus_io.dump_records` schreibt atomar | niemand | 2026-09-27 |
| `tools/tests/test_elo_tracker_unbeaten.py` | Code-Review 2026-09-26 #20: ein Knoten mit NUR Siegen oder NUR Niederlagen | niemand | 2026-09-27 |
| `tools/tests/test_export_partial_load.py` | Code-Review 2026-09-26 #18: der ONNX-Export bricht ab, wenn der Checkpoint | niemand | 2026-09-27 |
| `tools/tests/test_paired_gating_fixed_length.py` | `--fixed-length` in `tools/paired_gating.py` (2026-10-08, | niemand | 2026-10-08 |
| `tools/tests/test_policy_mask_revealed_fronts.py` | K2-Korpuskorrektur (PREREG_entity_search_generations.md par.3/par.6): ein | niemand | 2026-11-30 |
| `tools/tests/test_silent_skip_rule.py` | Waechter fuer Regel 5 des Konventions-Linters (stille Test-Skips). | niemand | 2026-09-21 |
| `tools/tests/test_stage3_arena_incomplete.py` | Waechter fuer Code-Review 2026-10-02 Befund 20: die Stufe-3-Arena in | niemand | 2026-10-03 |
| `tools/tests/test_supply_demand_cache_keys.py` | E4-Knopf in BEIDEN Cache-Schluesseln, Default unberuehrt (braucht den Patch). | niemand | 2026-11-30 |

