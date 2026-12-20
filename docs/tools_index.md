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

**Stand: 347 Dateien** = 301 WIRED + 30 DOCUMENTED + 10 CHRONICLE + 6 UNNAMED.

## WIRED (301)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/analyze_game_log.py` | tools/analyze_game_log.py -- wiederverwendbares Werkzeug zur Analyse von | Aufruf 8, Kommentar 11, Regeln 540, docs 7, evaluations 64 | 2026-10-08 |
| `tools/anchor_arena.py` | Arena gegen den EINGEFRORENEN Anker (B2 der Kapselungs-Kette). | Kommentar 1, Regeln 80, docs 5, evaluations 6 | 2026-12-19 |
| `tools/arena.py` | Mosaic-AI — Arena (Rust-Engine) | Aufruf 32, Kommentar 8, Regeln 579, docs 19, evaluations 282 | 2026-10-03 |
| `tools/arena_luck_correction.py` | Glueckskorrektur einer vorhandenen gepaarten Arena nach dem AIVAT-Muster. | Kommentar 2, Regeln 31, docs 2, evaluations 1 | 2026-12-02 |
| `tools/arena_trends.py` | Mosaic-AI — Arena-Trend-Log (Task #92, 2026-07-24, Nutzer-Anstoss). | Regeln 36, docs 3, evaluations 1 | 2026-07-24 |
| `tools/argmax_profile.sh` | argmax-Instrument (Tor 2a, docs/generation_loop.md): 200 Partien @400, Seed 20260931, deterministisch, | Regeln 61, docs 1, evaluations 6 | 2026-09-04 |
| `tools/backup_common.ps1` | (kein Kopfkommentar) | Aufruf 3, Kommentar 1, Regeln 36, docs 1 | 2026-08-31 |
| `tools/block_stats.py` | tools/block_stats.py -- Blockmittel fuer Arena-Auswertungen, EINE Bauform. | Aufruf 1, Regeln 30, docs 3, evaluations 1 | 2026-09-21 |
| `tools/brier_best_checkpoint.py` | Welche Checkpoint-Datei eines Trainingslaufs ist die Brier-beste? (Code-Review 2, Befund 1) | Aufruf 1, Regeln 43, docs 4, evaluations 1 | 2026-10-06 |
| `tools/build_cache_incremental.py` | Cache JE DATEI, auch WAEHREND der Erzeugung (PREREG_cache_build_time.md par.6, | Aufruf 17, Kommentar 2, Regeln 261, docs 9, evaluations 18 | 2026-12-19 |
| `tools/build_cache_parallel.py` | Parallel gebauter Trainings-Cache (PREREG_cache_build_time.md Hebel 1). | Aufruf 5, Kommentar 4, Regeln 104, docs 5, evaluations 3 | 2026-12-03 |
| `tools/build_cache_serial.py` | Seriell gebauter Referenz-Cache (PREREG_cache_build_time.md par.4). | Regeln 36, docs 3, evaluations 2 | 2026-11-30 |
| `tools/build_dose_curve_g2.py` | Dosispruefung g2 (PREREG_entity_g2_dose_curve.md par.7b, Ausfuehrung 2026-12-03): Listen und Traeger-Manifeste | Regeln 18, evaluations 2 | 2026-12-05 |
| `tools/build_entity_row_info_test_onnx.py` | Erzeuger des Test-Fixtures `engine/tests/fixtures/entity_row_info_mini.onnx` (Schritt B, | Aufruf 1, Regeln 2, docs 1 | 2026-12-18 |
| `tools/build_frozen_golden_probe.py` | Golden-Probe-Generator fuer eingefrorene Champion-Artefakte | Aufruf 1, Regeln 61, docs 3, evaluations 5 | 2026-12-17 |
| `tools/build_release.py` | Mosaic-AI — Release-Build-Skript (Task #96) | Regeln 66, docs 6, evaluations 3 | 2026-09-21 |
| `tools/build_train_val_brier_file_sets.py` | tools/build_train_val_brier_file_sets.py -- die zwei Dateimengen des Train/Val-Brier-Tests | Regeln 12, evaluations 2 | 2026-12-05 |
| `tools/build_window_entity_g2.py` | tools/build_window_entity_g2.py -- Fensterliste des g2-Trainings (Arm g2-b01) bauen. | Aufruf 1, Kommentar 1, Regeln 30, evaluations 2 | 2026-12-03 |
| `tools/build_window_entity_g2_b07.py` | tools/build_window_entity_g2_b07.py -- Fenster fuer Arm g2-b07 (Austausch der aeltesten Aera). | Regeln 42, docs 5, evaluations 1 | 2026-12-08 |
| `tools/build_window_entity_g2_chipmem.py` | tools/build_window_entity_g2_chipmem.py -- Teilfenster fuer g2-b14 (Chip-Gedaechtnis) und seinen Zwilling. | Aufruf 1, Regeln 24, docs 1, evaluations 1 | 2026-12-03 |
| `tools/build_window_entity_g3.py` | tools/build_window_entity_g3.py -- Fensterlisten des g3-Trainings (Plan T) bauen. | Aufruf 2, Kommentar 1, Regeln 20, evaluations 1 | 2026-12-12 |
| `tools/cache_doctor.py` | Doktor fuer die FENSTER-Caches (`data/.cache_<schluessel>.h5`): wem gehoert | Aufruf 4, Regeln 60, docs 7 | 2026-09-16 |
| `tools/cache_inventory.py` | Inventar der Datei-Cache-Bloecke: welcher Block gehoert zu welcher Datei? | Aufruf 1, Regeln 61, docs 4, evaluations 2 | 2026-08-30 |
| `tools/chains/entity_d3_arena.ps1` | D3 Gesamtnetz in der Suche (evaluations/PREREG_entity_net_tiling.md par.4i-h-5, Nutzer 2026-12-17: "Ja, messen"): | Kommentar 1, Regeln 3, evaluations 1 | 2026-12-17 |
| `tools/chains/entity_d3_chaincheck.ps1` | Ketten-Pruefung D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5, "Ketten-Pruefung"; Nutzer 2026-12-17: "plan das ein"): | Regeln 3, docs 2, evaluations 1 | 2026-12-18 |
| `tools/chains/entity_d3_remedy_smokes.ps1` | D3 Abhilfe-Smokes nach der verfehlten Stufe 1 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): je Variante | Regeln 2, evaluations 1 | 2026-12-17 |
| `tools/chains/entity_d3_stage1.ps1` | D3 Stufe 1 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Rest der Stufe nach dem laufenden Training g3-b24s1_t1. | Regeln 2, evaluations 1 | 2026-12-16 |
| `tools/chains/entity_d3_trunk_smoke.ps1` | D3 Abhilfe-Smoke "Rumpf-Eingang" (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): das Tiling-Modul liest | Kommentar 1, Regeln 4, evaluations 1 | 2026-12-17 |
| `tools/chains/entity_g2_lambda_sweep_arena.ps1` | lambda-Sweep ohne Maske, Arena EINES Punkts gegen g2-b28sN (PREREG_entity_g2_window.md par.5b, Absatz | Regeln 24, docs 2, evaluations 1 | 2026-12-05 |
| `tools/chains/entity_g2_progress_arena.ps1` | Fortschritts-Lauf gegen den Erzeuger g1-b58 (PREREG_entity_g2_window.md par.9, "Fortschritt": feste 200 Paare je | Regeln 42, docs 4, evaluations 2 | 2026-12-06 |
| `tools/chains/entity_g3_absorption.ps1` | Rueckblick zur g3-Vorbereitung (PREREG_entity_g3_window.md par.13.4, Sims-Messung Teil c): | Kommentar 1, Regeln 6 | 2026-12-11 |
| `tools/chains/entity_g3_absorption_epochs.ps1` | Rueckblick zur g3-Vorbereitung (PREREG_entity_g3_window.md par.13.4, Sims-Messung Teil c): | Regeln 12, evaluations 1 | 2026-12-11 |
| `tools/chains/entity_g3_b01_start.ps1` | Start von g3-b01 (s1, dann s2) sobald die Teilmenge 26.000 vollstaendig ist (Nutzer 2026-12-12: "Starte g3-b01 | Regeln 6 | 2026-12-12 |
| `tools/chains/entity_g3_b06_tessa_arena.ps1` | g4-Paket ohne Kopf-Ast gegen Tessa: Arena g3-b06sN (Seite A, Fenster 52.000 plus Chip-Gedaechtnis, Loeser-Eingaben, | Aufruf 1, Kommentar 1, Regeln 4, evaluations 1 | 2026-12-19 |
| `tools/chains/entity_g3_b10.ps1` | g3-b10 (Stufe 2 des Asts par.15, evaluations/PREREG_entity_g3_window.md par.15.2, par.15.3, par.15.5 Nr. 5/6, par.15.6): | Aufruf 1, Regeln 4, evaluations 1 | 2026-12-15 |
| `tools/chains/entity_g3_b11.ps1` | g3-b11 (Ast par.15, evaluations/PREREG_entity_g3_window.md par.15.2, par.15.3, par.15.5 Nr. 3/4, par.15.6): Rundenbloecke der | Aufruf 2, Kommentar 5, Regeln 22, evaluations 9 | 2026-12-16 |
| `tools/chains/entity_g3_b11_arena.ps1` | g3 Ast par.15: Arena g3-b11sN (Seite B, Kandidat) gegen den Bezug g3-b01sN (Seite A), Seed gegen Seed | Kommentar 1, Regeln 8, evaluations 2 | 2026-12-14 |
| `tools/chains/entity_g3_b13_tiling.ps1` | g3-b13: Netz-Tiling S1 auf einem g3-Netz (PREREG_entity_net_tiling.md par.4i-f, Bauform par.4i-b/par.4i-e, Vorbild | Regeln 7, docs 3 | 2026-12-13 |
| `tools/chains/entity_g3_b14.ps1` | g3-b14sN: S4-Eingang (ohne Loeser-Werte) in g3 pruefen, EIN Training von der Fensterliste bis zum exportierten Netz | Kommentar 1, Regeln 11, evaluations 5 | 2026-12-15 |
| `tools/chains/entity_g3_b14_arena.ps1` | S4-Eingang in g3: Arena g3-b14sN (Seite B, Kandidat ohne Loeser-Werte) gegen den Bezug g3-b01sN (Seite A), Seed gegen Seed | Kommentar 2, Regeln 10, docs 1, evaluations 1 | 2026-12-15 |
| `tools/chains/entity_g3_b18_arena.ps1` | g4 par.9a, Kontrast Kopf-Ast auf 52.000 mit Chip-Gedaechtnis und S0: Arena g3-b18sN (Seite B, Paket MIT Kopf-Ast) gegen | Kommentar 1, Regeln 5, docs 1 | 2026-12-15 |
| `tools/chains/entity_g3_b20.ps1` | g3-b20sN (evaluations/PREREG_entity_net_tiling.md par.4i-h): Schueler "g3-b18 ohne Loeser-Eingaben". EIN Lauf je Seed von der | Regeln 9, evaluations 10 | 2026-12-20 |
| `tools/chains/entity_g3_b20_arena.ps1` | DAgger-Schueler g3-b20 (evaluations/PREREG_entity_net_tiling.md par.4i-h-3: g3-b20 trainiert, Offline-Abstand zu g3-b16): | Kommentar 3, Regeln 11, docs 4, evaluations 1 | 2026-12-18 |
| `tools/chains/entity_g3_b21.ps1` | Hilfskoepfe points/opp_points ohne Gradient (evaluations/PREREG_entity_aux_heads.md par.7): Wrapper-Kette g3-b21 -> g3-b23, | Regeln 5, docs 1, evaluations 1 | 2026-12-16 |
| `tools/chains/entity_g3_b23_arena.ps1` | Hilfskoepfe points/opp_points (evaluations/PREREG_entity_aux_heads.md par.7.4): Arena g3-b23sN (Seite B, Punktegewicht 0, | Kommentar 2, Regeln 8, docs 1, evaluations 1 | 2026-12-16 |
| `tools/chains/entity_g3_c2_profile.ps1` | Nach den Lehrerlaeufen und der Epochen-Nachrechnung (PREREG_entity_g3_window.md par.13.4): | Regeln 6 | 2026-12-11 |
| `tools/chains/entity_g3_cache_blocks_main.ps1` | Datei-Bloecke des g3-Fensters mitlaufend zur Erzeugung (Fahrplan PREREG_entity_g3_experiment_plan.md par.10.3 | Kommentar 4, Regeln 32, evaluations 1 | 2026-12-12 |
| `tools/chains/entity_g3_cache_blocks_remote.ps1` | Datei-Bloecke fuer Dateien der zweiten Maschine (s2, Tessa), erst NACH Kopie und Hash-Abgleich | Regeln 6 | 2026-12-12 |
| `tools/chains/entity_g3_divergence_sims.ps1` | Vorab-Messung g3, Teil (b) (PREREG_entity_g3_window.md par.13.4, Sims-Messung): Divergenz Netz gegen Suche je | Kommentar 1, Regeln 16, evaluations 2 | 2026-12-11 |
| `tools/chains/entity_g3_einpass_smoke.ps1` | Einpass-Smoke vor der g3-Erzeugung (PREREG_entity_g3_window.md par.13.4). | Regeln 6 | 2026-12-11 |
| `tools/chains/entity_g3_generation_main.ps1` | g3-Erzeugung auf der Hauptmaschine (PREREG_entity_g3_experiment_plan.md par.10.3 Phase 1, Variante a): | Regeln 6 | 2026-12-11 |
| `tools/chains/entity_g3_kopf_ast_52k.ps1` | Kopf-Ast auf 52.000 mit Chip-Gedaechtnis, Wrapper-Kette (evaluations/PREREG_entity_g4_experiment_plan.md par.9, Kontrast | Kommentar 1, Regeln 4, docs 1 | 2026-12-15 |
| `tools/chains/entity_g3_plan_s.ps1` | g3 Plan S: sieben gepaarte Arenen je Seed auf dem Erzeuger g2-b87 (evaluations/PREREG_entity_g3_experiment_plan.md | Aufruf 1, Kommentar 1, Regeln 24, docs 1 | 2026-12-13 |
| `tools/chains/entity_g3_plan_t.ps1` | g3 Plan T: EIN Training (Zelle x Seed) von der Fensterliste bis zum exportierten Netz | Aufruf 4, Kommentar 4, Regeln 76, docs 6, evaluations 3 | 2026-12-16 |
| `tools/chains/entity_g3_plan_t_arena.ps1` | g3 Plan T: Arenen je Zelle und Trainings-Seed (evaluations/PREREG_entity_g3_experiment_plan.md par.3 "Arena je Lauf", | Aufruf 1, Regeln 17, docs 2 | 2026-12-13 |
| `tools/chains/entity_g3_s2_sims_stage.ps1` | Netz-Tiling S2, Schritt 1: Sims-Stufe der Minisuche per Arena waehlen (evaluations/PREREG_entity_net_tiling.md par.4i-a, | Regeln 24, docs 3, evaluations 1 | 2026-12-13 |
| `tools/chains/entity_g3_sims_runs.ps1` | Vorab-Messungen g3 nach dem Einpass-Smoke (PREREG_entity_g3_window.md par.13.4): | Regeln 6 | 2026-12-11 |
| `tools/chains/entity_g3_speed_probe.ps1` | Klaerung des Widerspruchs Kostenprofil 2,53 s gegen Smoke-Arm B 5,95 s je Partie (PREREG_entity_g3_window.md | Regeln 6 | 2026-12-11 |
| `tools/chains/entity_g3_speed_probe_c.ps1` | Wiederholung Arm C nach dem Neustart (Nutzer 2026-12-11: "ja, haeng arm c dran"), gepaart zur Wiederholung von | Regeln 6 | 2026-12-11 |
| `tools/chains/entity_g3_two_pass_arms.ps1` | g3 par.12b Stufe 2: drei gepaarte Arenen je Seed, Arme S, Z-d, E+ (evaluations/PREREG_entity_g3_experiment_plan.md, | Regeln 18, docs 2, evaluations 1 | 2026-12-13 |
| `tools/chains/entity_g4_generation_probe.ps1` | Erzeugungs-Sonde g4, Arme E / Z / S (evaluations/PREREG_entity_g4_experiment_plan.md par.4b, Registrierung VOR dem Lauf). | Aufruf 1, Regeln 6, docs 1, evaluations 1 | 2026-12-14 |
| `tools/chains/entity_st_cost_gate.ps1` | Stufe ST, Schritt 1: Kostentor ohne Arena-Urteil (evaluations/PREREG_entity_net_tiling.md par.4i-d Schritt 1, Bauform | Aufruf 1, Regeln 10, docs 3, evaluations 1 | 2026-12-20 |
| `tools/chains/g3_block_stages.ps1` | Gemeinsame Block-/Export-Stufen der g3-Ketten (Punktquelle: tools/chains/entity_g3_plan_t.ps1, dort bis 2026-12-14 | Aufruf 4, Regeln 19, docs 2, evaluations 3 | 2026-12-18 |
| `tools/chance_node_pretest.py` | tools/chance_node_pretest.py -- Billiger Vortest zur Stochastic-MuZero- | Regeln 36, docs 2, evaluations 2 | 2026-09-21 |
| `tools/check_conventions.py` | tools/check_conventions.py -- Konventions-Linter (Baustein A5). | Aufruf 5, Kommentar 2, Regeln 173, docs 10, evaluations 12 | 2026-12-20 |
| `tools/check_g3_blocks.py` | Prueft die Datei-Bloecke einer g3-Liste: vorhanden, lesbar, Zeilenzahl stimmig (Fahrplan | Aufruf 1, Regeln 12 | 2026-12-12 |
| `tools/checkpoint_val_eval.py` | tools/checkpoint_val_eval.py -- Trainings-Checkpoints auf einer Val-Dateiliste | Aufruf 23, Kommentar 2, Regeln 341, docs 17, evaluations 282 | 2026-12-13 |
| `tools/claude_play.py` | Spiel-Interface Claude gegen Netz (PREREG_claude_play_interface.md, Nutzer-Auftrag 2026-09-06). | Aufruf 4, Kommentar 1, Regeln 121, docs 3, evaluations 14 | 2026-12-01 |
| `tools/corpus_sanity_check.py` | Sanity-Check eines Self-Play-Korpus auf den sechs Standard-Kennzahlen | Aufruf 4, Regeln 208, docs 5, evaluations 38 | 2026-10-04 |
| `tools/correct_corpus_k1_k2.py` | K1/K2-Korrektur alter Self-Play-Korpora (PREREG_entity_search_generations.md par.3, par.6). | Aufruf 2, Regeln 36, docs 3, evaluations 2 | 2026-11-30 |
| `tools/d3_graft_round_blocks.py` | Arm D3 Stufe 1 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): setzt die Rundenbloecke des | Aufruf 3, Regeln 10, docs 1, evaluations 1 | 2026-12-16 |
| `tools/dashboard_referee_edge.py` | Dashboard-Vergleich aus Referee-Kanten gegen die EINGEFRORENE Tessa (`v35-b16_frozen`). | Aufruf 1 | 2026-12-20 |
| `tools/elo_tracker.py` | Mosaic-AI -- Elo-Tracking-Infrastruktur (Task #62) | Aufruf 4, Kommentar 1, Regeln 212, docs 12, evaluations 15 | 2026-12-19 |
| `tools/epoch_tradeoff_view.py` | Terminal-Grafik: Wert-Brier gegen Policy-Val je Epoche, relativ zu einem Bezugspunkt. | Aufruf 1, Regeln 12, docs 2 | 2026-12-04 |
| `tools/eu_offline_metric.py` | tools/eu_offline_metric.py -- Offline-Metrik fuer E[u] (U-Brier) aus den Dumps von | Aufruf 6, Kommentar 1, Regeln 60, docs 2, evaluations 10 | 2026-12-02 |
| `tools/export_actor_critic_onnx.py` | Akteur und Kritiker aus zwei fertigen Entity-Netzen als EIN ONNX (g2-b30, | Aufruf 2, Kommentar 2, Regeln 55, docs 4, evaluations 3 | 2026-12-11 |
| `tools/freeze_heuristic.py` | Friert eine Heuristik als vollstaendiges Agenten-Artefakt ein. | Aufruf 1, Regeln 60, docs 5, evaluations 4 | 2026-12-20 |
| `tools/frozen_champion_worker.py` | Wave-3-Worker (PREREG_agent_encapsulation.md par.8): persistenter Prozess | Aufruf 1, Kommentar 1, Regeln 53, docs 1, evaluations 3 | 2026-09-12 |
| `tools/frozen_name_dialect.py` | Uebersetzt Heuristik-Variantennamen an der Grenze zu einem eingefrorenen | Aufruf 1, Kommentar 5, Regeln 56, docs 3 | 2026-09-12 |
| `tools/frozen_referee_match.py` | Wave-3-Referee (PREREG_agent_encapsulation.md par.8): Partie-Serie Seite A | Aufruf 7, Kommentar 2, Regeln 144, docs 4, evaluations 14 | 2026-12-20 |
| `tools/game_log_report.py` | tools/game_log_report.py -- die MARKDOWN-DARSTELLUNG einer Partie-Analyse. | Kommentar 1, Regeln 48, docs 2, evaluations 3 | 2026-10-08 |
| `tools/gating_block_z.py` | tools/gating_block_z.py -- Block-z je Tor-1-Seed und gepoolt, aus paired_gating-Artefakten. | Aufruf 1, Regeln 90, docs 1, evaluations 10 | 2026-10-03 |
| `tools/generate_carrier_manifest.py` | Erzeuger fuer Policy-Traeger-Manifeste (Rekonstruktion, 2026-08-29). | Regeln 79, docs 2, evaluations 8 | 2026-09-04 |
| `tools/generate_dashboard.py` | tools/generate_dashboard.py -- erzeugt docs/dashboard.html, das Uebergabe-Dashboard | Aufruf 3, Regeln 19, docs 3 | 2026-12-20 |
| `tools/generate_knob_docs.py` | Erzeugt docs/knobs.md aus der MOSAIC_*-Knopf-Registratur. | Aufruf 2, Kommentar 1, Regeln 127, docs 6, evaluations 11 | 2026-08-27 |
| `tools/generate_prereg_index.py` | tools/generate_prereg_index.py -- erzeugt den Tabellenteil von | Aufruf 3, Regeln 192, docs 7, evaluations 19 | 2026-08-15 |
| `tools/generate_tools_index.py` | Erzeugt `docs/tools_index.md`: was liegt in tools/, wozu, und wird es benutzt? | Regeln 30, docs 2, evaluations 1 | 2026-09-09 |
| `tools/gumbel_scale_calibration.py` | tools/gumbel_scale_calibration.py -- Task #18, Schritt 1: ist GUMBEL_C_SCALE | Kommentar 1, Regeln 85, docs 3, evaluations 9 | 2026-12-17 |
| `tools/hooks/pre-commit` | tools/hooks/pre-commit -- ruft den Konventions-Linter (Baustein A5) auf. | Aufruf 18, Kommentar 2, Regeln 227, docs 8, evaluations 11 | 2026-12-14 |
| `tools/hooks/pre-push` | tools/hooks/pre-push -- Golden-Waechter (A1-A4, `cargo test --release`), aber | Aufruf 5, Kommentar 4, Regeln 167, docs 10, evaluations 10 | 2026-12-08 |
| `tools/hybrid_paired_arena.py` | Task #88 (Hybrid-Suche 2x2, kausaler Kopf-Test) -- gepaarter Arena-Runner | Kommentar 1, Regeln 48, docs 3, evaluations 2 | 2026-09-02 |
| `tools/lambda_by_round_analysis.py` | tools/lambda_by_round_analysis.py -- Auswertung der Analyse lambda je Runde | Regeln 12, evaluations 2 | 2026-12-01 |
| `tools/lib/cpu_free.sh` | shellcheck shell=bash | Regeln 18, evaluations 1 | 2026-09-21 |
| `tools/margin_m1_analysis.py` | tools/margin_m1_analysis.py -- Auswertung von Ast M, Stufe M1 | Aufruf 1, Regeln 18, evaluations 6 | 2026-12-02 |
| `tools/migrate_cache_key_to_names.py` | Praegt einem vorhandenen Fenster-Cache den dateinamenbasierten Schluessel auf und benennt ihn um | Aufruf 1, Kommentar 2, Regeln 36, docs 3 | 2026-12-03 |
| `tools/mosaic_backup.ps1` | (kein Kopfkommentar) | Aufruf 2, Regeln 62, docs 4, evaluations 1 | 2026-08-31 |
| `tools/mosaic_backup_credential.ps1` | (kein Kopfkommentar) | Aufruf 1, Regeln 24, docs 1 | 2026-08-31 |
| `tools/paired_arena_arm_worker.py` | Ein-Arm-Worker für den gepaarten Speed-Bündel-A/B (Phase 2a/2b, | Aufruf 1, Kommentar 1, Regeln 90, docs 2, evaluations 9 | 2026-09-03 |
| `tools/paired_arena_env_ab.py` | tools/paired_arena_env_ab.py -- generischer gepaarter Zwei-Arm-A/B fuer | Aufruf 3, Regeln 216, docs 6, evaluations 26 | 2026-09-21 |
| `tools/paired_gating.py` | Gepaartes Netz-vs-Netz-Gating als STANDARD-Werkzeug fuer Kandidaten- | Aufruf 34, Kommentar 6, Regeln 552, docs 16, evaluations 49 | 2026-12-20 |
| `tools/plate_points_from_arena.py` | Wertungsplatten-Punkte und Strafleiste aus gepaarten Arena-Ergebnissen ziehen. | Aufruf 15, Kommentar 1, Regeln 340, docs 11, evaluations 234 | 2026-09-21 |
| `tools/platt_fit.py` | tools/platt_fit.py -- Platt-Kalibrierungs-Fit des Value-Kopfs gegen den | Aufruf 1, Kommentar 2, Regeln 104, docs 4, evaluations 9 | 2026-09-21 |
| `tools/platt_fit_dump.py` | tools/platt_fit_dump.py -- Platt-Fit (A, B) fuer die Anzeige-Kalibrierung aus einem | Kommentar 1, Regeln 4, docs 1, evaluations 1 | 2026-12-17 |
| `tools/probes/actor_critic_native_parity.py` | g2-b30: native Inferenz des zusammengesetzten Netzes (Akteur und Kritiker) gegen PyTorch. | Aufruf 1, Regeln 24, docs 1, evaluations 1 | 2026-12-05 |
| `tools/probes/actor_critic_parity.py` | g2-b30: Paritaet des zusammengesetzten Netzes (Akteur und Kritiker) im Inferenzpfad der Arena. | Aufruf 1, Regeln 30, docs 1, evaluations 1 | 2026-12-05 |
| `tools/probes/arena_block_summary.py` | Block-Auswertung einer gepaarten Arena (Artefakt-Praefix `towers_a1_`, g2-Linie; frueher Name | Aufruf 1, Regeln 141, docs 18, evaluations 5 | 2026-12-20 |
| `tools/probes/arena_column_probe.py` | Volle Spalten in der ARENA -- aus den Partie-Logs rekonstruiert. | Aufruf 17, Kommentar 1, Regeln 280, docs 6, evaluations 28 | 2026-12-01 |
| `tools/probes/arena_inference_share_probe.py` | Anteil der Netz-Inferenz an der Partiezeit der Netz-gegen-Netz-Arena. | Regeln 12, evaluations 1 | 2026-12-08 |
| `tools/probes/arena_load_bytecheck.py` | Byte-Pruefung einer Arena gegen ihr eigenes Artefakt unter anderer Lastlage (2026-12-04). | Regeln 37, docs 4 | 2026-12-14 |
| `tools/probes/arena_round_breakdown.py` | Rundenweise Auswertung einer gepaarten Arena aus dem mitgeschriebenen Partie-Log (`--log-games`). | Aufruf 15, Regeln 118, docs 7, evaluations 165 | 2026-12-20 |
| `tools/probes/arena_seed_variance.py` | Streuung zwischen Trainings-Seeds gegen Blockrauschen, aus vorhandenen Arena-Artefakten. | Regeln 25, docs 2, evaluations 1 | 2026-12-10 |
| `tools/probes/arena_sequential_stop_replay.py` | tools/probes/arena_sequential_stop_replay.py -- Wald-Abbruch an Arenen fester Laenge nachspielen. | Regeln 6, evaluations 1 | 2026-12-13 |
| `tools/probes/arena_two_process_check.py` | Zwei Paar-Arenen als zwei PROZESSE: stoeren sie sich wie zwei Brett-Aufrufe in einem Prozess? | Regeln 18, docs 1, evaluations 2 | 2026-12-14 |
| `tools/probes/booked_paired_ubrier.py` | tools/probes/booked_paired_ubrier.py -- gepaarter Offline-Vergleich des Wertkopfs, gebuchte | Aufruf 1, Regeln 24, docs 1, evaluations 9 | 2026-12-02 |
| `tools/probes/chip_round_points.py` | Chip-Punkte-Zerlegung: Tiling-Punkte je Brett und Runde gegen Chip-Komplettierungen. | Regeln 4, evaluations 1 | 2026-12-16 |
| `tools/probes/chip_usage_from_arena.py` | Chip-Nutzung je Runde aus einem Arena-Artefakt (paired_gating --log-games). | Aufruf 9, Regeln 17, docs 2, evaluations 33 | 2026-12-14 |
| `tools/probes/column_build_structural_probe.py` | Strukturelle Spaltenbau-Messung an VORHANDENEN Arena-Partien (Auftrag | Aufruf 1, Kommentar 1, Regeln 56, docs 3, evaluations 1 | 2026-08-25 |
| `tools/probes/column_completion_gap_probe.py` | Vollendungs-Luecken-Sonde (Auftrag 2026-08-23, Erweiterung von | Regeln 38, docs 2, evaluations 1 | 2026-08-25 |
| `tools/probes/corpus_column_outcome_symmetry_probe.py` | PREREG_heuristic_v2_long_rows.md par.3b.4, Stufe 0 -- Symmetrie-Pruefung. | Regeln 42, docs 2, evaluations 3 | 2026-08-28 |
| `tools/probes/correct_corpus_k1_k2_check.py` | Abnahme (b) der K1/K2-Korpuskorrektur (tools/correct_corpus_k1_k2.py) auf echten Dateien. | Regeln 18, docs 2 | 2026-11-30 |
| `tools/probes/deviate_side_margin_probe.py` | Margin der abweichenden Seite in Weg-C-Partien. | Regeln 6, evaluations 1 | 2026-12-03 |
| `tools/probes/dose_curve_pairs.py` | tools/probes/dose_curve_pairs.py -- gepaarte Vergleiche der g2-Dosispruefung aus EINEM Artefakt von | Aufruf 2, Regeln 54, docs 1, evaluations 5 | 2026-12-05 |
| `tools/probes/entity_capacity_probe.py` | Auslastung des Entity-Netzes je Schicht und Runde (Diagnose, ohne Training). | Aufruf 2, Regeln 25, docs 2, evaluations 1 | 2026-12-05 |
| `tools/probes/entity_infer_parity_bench.py` | Eigene Entity-Inferenz gegen tract 0.23 und ONNX Runtime (CPU): Paritaet und Durchsatz. | Aufruf 1, Regeln 36, docs 3, evaluations 1 | 2026-12-20 |
| `tools/probes/entity_native_margin_parity.py` | Ast M, Stufe M2: native Entity-Inferenz gegen PyTorch, Margin- und WDL-Kopf. | Aufruf 6, Kommentar 1, Regeln 86, docs 3, evaluations 3 | 2026-12-18 |
| `tools/probes/entity_role_ablation_probe.py` | Rollenbezogene Auslastung des Entity-Netzes: Wichtigkeit je Einheit und Rolle, Mittelwert-Ablation (Diagnose). | Aufruf 1, Regeln 42, docs 5, evaluations 5 | 2026-12-20 |
| `tools/probes/entity_row_info_parity.py` | Paritaet der Reihen-Info am Zell-Token (Schritt B, PREREG_entity_net_tiling.md par.4i-h-8) auf echten | Kommentar 1, Regeln 3, docs 1, evaluations 1 | 2026-12-18 |
| `tools/probes/envelope_profile_fit.py` | Huellenprofil w_e je Traeger aus einem checkpoint_val_eval-Dump (Faktor D von Plan S, | Regeln 12, evaluations 2 | 2026-12-11 |
| `tools/probes/g2_probe_chunk_check.py` | Pruefung des Probe-Chunks vor der g2-Erzeugung (PREREG_entity_search_generations.md par.6c Nr. 5, | Regeln 6, evaluations 1 | 2026-12-02 |
| `tools/probes/g3_b09_stage2_rule.py` | tools/probes/g3_b09_stage2_rule.py -- Stufe-2-Regel von g3-b09 (PREREG_entity_g3_window.md par.15.3). | Aufruf 2, Regeln 12, evaluations 5 | 2026-12-16 |
| `tools/probes/g3_target_noise_floor.py` | Rauschboden der Suchziele (PREREG_entity_g3_window.md par.13.4, Sims-Messung Teil a / c). | Aufruf 2, Regeln 12, evaluations 2 | 2026-12-11 |
| `tools/probes/g4_probe_chunk_check.py` | Pruefung des Probe-Chunks vor der g4-Erzeugung (PREREG_entity_g4_experiment_plan.md par.11d Nr. 6). | Aufruf 1, evaluations 3 | 2026-12-20 |
| `tools/probes/game_boundary_heuristic_probe.py` | M1c-Vorpruefung (evaluations/PREREG_entity_value_target.md par.4j, "M1c"): taugt die | Aufruf 1, Regeln 18, evaluations 1 | 2026-12-01 |
| `tools/probes/generation_probe_report.py` | Auswertung der Erzeugungs-Sonde E/Z/S (PREREG_entity_g4_experiment_plan.md par.4b). | Aufruf 1, Regeln 6, evaluations 1 | 2026-12-14 |
| `tools/probes/generator_repro_probe.py` | Reproduziert der heutige Build den v22-Korpus-Erzeuger? (Nutzer-Auftrag 2026-08-26) | Regeln 50, docs 3, evaluations 5 | 2026-12-19 |
| `tools/probes/input_range_survey.py` | Wertebereich JEDES Netzeingangs: Flachvektor-Spalten und Ebenen-Kanaele. | Regeln 19, evaluations 4 | 2026-12-02 |
| `tools/probes/lambda_sweep_readout.py` | tools/probes/lambda_sweep_readout.py -- Diagnose des lambda-Sweeps ohne Maske nach der Leseregel in | Aufruf 1, Regeln 24, docs 1, evaluations 1 | 2026-12-05 |
| `tools/probes/lambda_sweep_recalc.py` | tools/probes/lambda_sweep_recalc.py -- die zwei offenen Nachrechnungen zum lambda-Sweep | Regeln 18, evaluations 3 | 2026-12-11 |
| `tools/probes/leaf_sample_scale_fit.py` | Fit der Blattwert-Skala auf Suchblaettern (evaluations/PREREG_entity_value_metric_validation.md par.7f, | Regeln 18, evaluations 6 | 2026-12-08 |
| `tools/probes/leaf_value_round_scale_fit.py` | Fit der Blattwert-Skala je Runde fuer die Kalibrierungs-Arena g2-b66 | Aufruf 3, Regeln 42, evaluations 14 | 2026-12-08 |
| `tools/probes/loader_throughput_probe.py` | Lader-Durchsatz und Lader-Paritaet auf einem echten Trainings-Cache (Lader-Umbau 2026-12-03: | Regeln 6 | 2026-12-03 |
| `tools/probes/margin_dist_count.py` | Ast M, Stufe M0: Zaehlung der Margin-Zielgroessen je Runde | Regeln 15, docs 1, evaluations 3 | 2026-12-02 |
| `tools/probes/margin_moments_export_bitcheck.py` | Bitgleichheit des ONNX-Exports ohne Momente-Schalter (PREREG_entity_shared_base_towers.md | Regeln 6, docs 1 | 2026-12-20 |
| `tools/probes/margin_moments_record_probe.py` | Ende-zu-Ende-Probe des Form-Felds (PREREG_entity_shared_base_towers.md par.5d, Teil 2): | Regeln 12, evaluations 1 | 2026-12-05 |
| `tools/probes/margin_round_spread.py` | Bedingte Streuung der Endmargin je Runde (sigma_r) aus Dumps von | Regeln 24, docs 1, evaluations 4 | 2026-12-05 |
| `tools/probes/native_bit_snapshot.py` | Bit-Schnappschuss der nativen Entity-Inferenz ueber das installierte Wheel (vor/nach einem Umbau). | Regeln 18, docs 1, evaluations 1 | 2026-12-05 |
| `tools/probes/net_search_divergence.py` | tools/probes/net_search_divergence.py -- wie oft und wie weit weicht die Suche vom rohen | Aufruf 9, Regeln 55, docs 2, evaluations 24 | 2026-12-05 |
| `tools/probes/node_sims_from_arena.py` | Sims je Knotenart aus einem Arena-Artefakt (PREREG_entity_search_generations.md par.4d, Arm R2). | Regeln 18, evaluations 2 | 2026-12-01 |
| `tools/probes/paired_gating_board_calls_bytecheck.py` | Byte-Pruefung `--board-calls` in tools/paired_gating.py (2026-12-04). | Aufruf 2, Regeln 36, docs 2, evaluations 1 | 2026-12-14 |
| `tools/probes/paired_reference_arena_summary.py` | Gepaarte Auswertung einer Arena gegen eine Bezugs-Arena mit gleichen Seeds und gleicher Seite A. | Regeln 3, evaluations 2 | 2026-12-18 |
| `tools/probes/plan_s_factorial_summary.py` | Auswertung von g3 Plan S (2^(4-1), Generator D = ABC) nach PREREG_entity_g3_experiment_plan.md par.5 und par.6. | Regeln 18, docs 1, evaluations 1 | 2026-12-13 |
| `tools/probes/plan_t_factorial_summary.py` | Auswertung von g3 Plan T (2^(4-1), Generator E = ACD) nach PREREG_entity_g3_experiment_plan.md par.3 und par.6. | Regeln 4, evaluations 1 | 2026-12-14 |
| `tools/probes/referee_arena_summary.py` | Auswertung einer `frozen_referee_match`-Serie mit gespiegelten Seeds (jeder Seed zweimal, beide Sitzordnungen). | Aufruf 4, evaluations 1 | 2026-12-20 |
| `tools/probes/round5_enumeration_probe.py` | SR5 Schritt 1 (offline): Runde-5-Tiling, Bestand gegen Abschluss-Aufzaehlung | Aufruf 1, Kommentar 1, Regeln 15, docs 4, evaluations 1 | 2026-12-14 |
| `tools/probes/round_block_near_target_probe.py` | Rundenbloecke gegen ein fernes und ein nahes Ziel, auf Stellungen gespielter Partien | Regeln 24, evaluations 7 | 2026-12-08 |
| `tools/probes/round_block_probe.py` | tools/probes/round_block_probe.py -- A1-Sonde: Rundenbloecke auf eingefrorenem Rumpf | Aufruf 14, Kommentar 2, Regeln 237, docs 19, evaluations 237 | 2026-12-20 |
| `tools/probes/round_margin_distribution_count.py` | tools/probes/round_margin_distribution_count.py -- Auszaehlung der Rundenmargin vor dem Bau von | Regeln 12, evaluations 2 | 2026-12-08 |
| `tools/probes/row_preference_probe.py` | Musterreihen-Praeferenz-Sonde (Auftrag 2026-08-23): prueft die Nutzer- | Regeln 44, docs 1, evaluations 2 | 2026-09-21 |
| `tools/probes/search_decision_regret.py` | tools/probes/search_decision_regret.py -- K8c Tessa-Regret der Suchentscheidung. | Aufruf 1, Regeln 12, docs 3, evaluations 2 | 2026-12-13 |
| `tools/probes/selfplay_bitcheck.py` | Bitgleich-Vergleich zweier Self-Play-Laeufe derselben Klasse (gleiche Seeds), etwa vor und nach einem Wheel-Wechsel. | Aufruf 1 | - |
| `tools/probes/selfplay_cost_profile.py` | Self-Play-Kostenprofil @400: s je Partie und Aufteilung nach Kostenposten. | Aufruf 4, Regeln 44, docs 2, evaluations 5 | 2026-12-20 |
| `tools/probes/sims_information_check.py` | Information oder Rauschen: bringt die doppelte Sims-Zahl einen BESSEREN Wurzelwert? | Aufruf 1, Regeln 31, docs 2, evaluations 6 | 2026-12-05 |
| `tools/probes/single_pass_target_quality_probe.py` | Sonde Zielqualitaet: Einpass gegen zwei Paesse (PREREG_entity_g3_experiment_plan.md par.12a). | Aufruf 1, Regeln 12, docs 4, evaluations 2 | 2026-12-13 |
| `tools/probes/solver_free_value_gap.py` | Netz-Tiling (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Abstand eines loeserfreien Netzes zum | Regeln 3, evaluations 2 | 2026-12-18 |
| `tools/probes/solver_value_learnability.py` | Schritt A (evaluations/PREREG_entity_net_tiling.md par.4i-h-8): Lernbarkeit der 92 Loeser-Werte. | Aufruf 3, Regeln 5, docs 2, evaluations 9 | 2026-12-18 |
| `tools/probes/sparse_policies_check.py` | Abnahme duenne Policy-Ziele (engine/py/sparse_policies.py; Fahrplan | Aufruf 1, Regeln 18, evaluations 2 | 2026-12-02 |
| `tools/probes/stack_chance_from_arena.py` | K6b-Auswertung eines gepaarten Arena-Artefakts (`tools/paired_gating.py --log-games`). | Regeln 12, evaluations 1 | 2026-12-01 |
| `tools/probes/stale_tiling_lock_in_solver_preview.py` | Sonde: rechnet die Loeser-Vorschau mitten im Drafting mit der Reihen-Sperre der Vorrunde? | Regeln 2, evaluations 1 | 2026-12-18 |
| `tools/probes/states_per_game_probe.py` | M1c-Vorpruefung (evaluations/PREREG_entity_value_target.md par.4j, "M1c"): Zahl der Partien und | Regeln 6 | 2026-12-01 |
| `tools/probes/subsample_mask_equivalence_probe.py` | Pruefung "q je Runde" gegen das skalare q (evaluations/PREREG_entity_value_target.md par.10.31). | Regeln 12, evaluations 2 | 2026-12-02 |
| `tools/probes/swarm_move_agreement.py` | Zugvergleich Schwarm-Suche gegen Erzeuger-Suche auf denselben Stellungen. | Aufruf 2, Kommentar 1, Regeln 49, docs 3, evaluations 6 | 2026-12-05 |
| `tools/probes/target_audit.py` | Netz-Audit, Pruefung (3) "Zielpruefungen Z1-Z3" (PREREG_entity_search_generations.md, Abschnitt | Aufruf 1, Regeln 18, docs 5, evaluations 2 | 2026-12-20 |
| `tools/probes/tiling_cell_rows_train.py` | tools/probes/tiling_cell_rows_train.py -- g2-b16 (Netz-Tiling S1): NUR die 36 Zell-Zeilen lernen. | Aufruf 2, Regeln 30, docs 3, evaluations 3 | 2026-12-13 |
| `tools/probes/tiling_choice_compare.py` | Tiling-Wahl zweier Netze vergleichen (S0, Runde 1-4), offline auf vorhandenen Partien. | Kommentar 1, Regeln 8, docs 3, evaluations 1 | 2026-12-16 |
| `tools/probes/tiling_module_fidelity.py` | Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Treue des Tiling-Moduls. | Aufruf 8, Kommentar 3, Regeln 23, docs 2, evaluations 3 | 2026-12-17 |
| `tools/probes/tiling_module_native_check.py` | Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): laedt die Engine das Gesamtnetz (Tiling-Modul vor dem | Regeln 4, evaluations 1 | 2026-12-17 |
| `tools/probes/tiling_module_value_ablation.py` | Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): welche der 92 Werte tragen den Wertabstand? | Aufruf 2, Regeln 8, evaluations 1 | 2026-12-17 |
| `tools/probes/tiling_s0_from_arena.py` | Tiling-Zaehler aus einem Arena-Artefakt (PREREG_entity_search_generations.md par.4i, S0). | Aufruf 1, Kommentar 1, Regeln 36, docs 3, evaluations 1 | 2026-12-10 |
| `tools/probes/tiling_st_cost_from_arena.py` | Kostenzaehler der Stufe ST aus einem Arena-Artefakt (PREREG_entity_net_tiling.md par.4i-d Schritt 1). | Aufruf 2, Regeln 11, evaluations 1 | 2026-12-18 |
| `tools/probes/train_val_brier_readout.py` | tools/probes/train_val_brier_readout.py -- Auswertung des Train/Val-Brier-Tests nach der Leseregel in | Aufruf 1, Regeln 30, docs 3, evaluations 3 | 2026-12-05 |
| `tools/probes/triangle_hull_coverage_probe.py` | PREREG_heuristic_v2_long_rows.md par.3b.8 Stufe D -- Huellen-Deckung. | Aufruf 1, Kommentar 1, Regeln 48, docs 2, evaluations 3 | 2026-09-21 |
| `tools/probes/two_pass_arm_cost_probe.py` | Kostenmessung der drei Arena-Arme S, Z-d, E+ (PREREG_entity_g3_experiment_plan.md par.12b "Stufe 2: Festlegung"). | Aufruf 1, Regeln 12, docs 3, evaluations 2 | 2026-12-20 |
| `tools/probes/two_pass_mechanism_probe.py` | Sonde Stufe 1 der par.12b-Registrierung (PREREG_entity_g3_experiment_plan.md): was tut der zweite Pass? | Aufruf 1, Regeln 12, docs 3, evaluations 1 | 2026-12-13 |
| `tools/probes/value_decision_skew.py` | K9 Entscheidungs-Schieflage des Wert-Turms (`PREREG_entity_value_metric_validation.md` par.6b). | Aufruf 1, Regeln 10, docs 3, evaluations 2 | 2026-12-13 |
| `tools/probes/value_offset_game_bootstrap.py` | Versatz des Blattwerts je Runde mit Partie-Bootstrap aus einem checkpoint_val_eval-Dump. | Aufruf 1, Regeln 30, evaluations 8 | 2026-12-08 |
| `tools/probes/value_residual_report.py` | tools/probes/value_residual_report.py -- Residuen-Report des Wertkopfs (Netz-Audit, | Aufruf 2, Regeln 43, docs 3, evaluations 15 | 2026-12-05 |
| `tools/probes/value_swap_block_summary.py` | Block-Auswertung einer Wert-Tausch-Arena aus tools/chains/entity_g2_value_swap_arena.ps1. | Regeln 12, docs 2, evaluations 1 | 2026-12-20 |
| `tools/probes/value_tower_metric_sweep.py` | Sichtung: viele Kennzahlen des Wert-Turms ueber alle vorhandenen Tuerme-Staende | Aufruf 1, Regeln 18, docs 1, evaluations 2 | 2026-12-05 |
| `tools/probes/value_tower_metrics.py` | Kandidaten-Kennzahlen des Wert-Turms je Runde aus Dumps von | Aufruf 2, Regeln 30, docs 2, evaluations 3 | 2026-12-05 |
| `tools/probes/value_tower_move_divergence.py` | tools/probes/value_tower_move_divergence.py -- K8a Zugabweichung zweier Wert-Tuerme. | Aufruf 5, Regeln 112, docs 15, evaluations 32 | 2026-12-20 |
| `tools/probes/value_tower_move_outcome.py` | tools/probes/value_tower_move_outcome.py -- K8b Ausgang an den Zugabweichungen zweier Wert-Tuerme. | Aufruf 1, Regeln 10, docs 4, evaluations 2 | 2026-12-13 |
| `tools/probes/win_prob_calibration_slope.py` | Kalibrierungs-Steigung des Wertkopfs je Runde aus Dumps von | Regeln 18, evaluations 4 | 2026-12-05 |
| `tools/probes/world_check_cost_probe.py` | Kostensonde fuer Arm W2 von Ast W (PREREG_entity_search_knobs.md par.4b, Festlegung 2026-12-13). | Aufruf 1, Regeln 9, docs 2, evaluations 1 | 2026-12-13 |
| `tools/probes/world_check_shadow_eval.py` | tools/probes/world_check_shadow_eval.py -- Ast W: Schattenlauf W0 auswerten, Specs ableiten. | Aufruf 2, Regeln 12, docs 2, evaluations 1 | 2026-12-13 |
| `tools/r4_value_calibration.py` | Mosaic-AI -- Runde-4-Ende-Value-Kalibrierung gegen exakte Ground Truth | Aufruf 1, Regeln 61, docs 4, evaluations 7 | 2026-10-02 |
| `tools/r4b_zone_probe.py` | tools/r4b_zone_probe.py -- Endspiel-Zonen-URSACHENANALYSE (v20-Aera-Task, | Regeln 61, docs 3, evaluations 6 | 2026-10-02 |
| `tools/r5_value_calibration.py` | Mosaic-AI -- Runde-5-Value-/Punkte-Kopf-Kalibrierung gegen exakte Ground Truth | Aufruf 1, Kommentar 1, Regeln 96, docs 4, evaluations 10 | 2026-11-30 |
| `tools/recipe_config.py` | Rezeptdateien fuer Werkzeuge mit vielen Flags -- EIN gemeinsamer Helfer. | Aufruf 4, Kommentar 3, Regeln 52, docs 6, evaluations 3 | 2026-12-16 |
| `tools/relabel_drafts_with_net.py` | PREREG_reanalyze_label_depth.md par.A4 -- Reanalyze im engeren Sinn: die | Regeln 30, docs 1, evaluations 3 | 2026-09-03 |
| `tools/rename_model_version.py` | Ein trainiertes Modell nachtraeglich auf einen neuen Versionsnamen umbenennen | Regeln 12, docs 1 | 2026-12-02 |
| `tools/restic_env.sh` | Sammelstelle fuer die restic-Umgebung. Von tools/restic_*.sh gesourcet. | Regeln 36, docs 1, evaluations 4 | 2026-09-20 |
| `tools/round_block_forms.py` | Form der A1-Rundenbloecke (evaluations/PREREG_entity_shared_base_towers.md par.9, par.10): | Aufruf 5, Kommentar 1, Regeln 73, docs 9, evaluations 180 | 2026-12-20 |
| `tools/round_seam_metric.py` | tools/round_seam_metric.py -- Naht an der Rundengrenze, berichtigte Form gegen das Endergebnis | Aufruf 4, Kommentar 1, Regeln 42, docs 3, evaluations 1 | 2026-12-02 |
| `tools/runtime_block.py` | tools/runtime_block.py -- der `laufzeit`-Pflichtblock fuer Mess-Artefakte. | Aufruf 1, Kommentar 1, Regeln 42, docs 1, evaluations 2 | 2026-09-21 |
| `tools/scoring_tile_sensitivity.py` | Mosaic-AI -- Wertungsplatten-Diagnose, Teil 3: Policy-/Value-Sensitivitaet | Kommentar 1, Regeln 36, docs 2, evaluations 2 | 2026-09-21 |
| `tools/search_trace_export.py` | Such-Trace je Zug einer geloggten Partie exportieren, fuer docs/entity_search_walkthrough.html. | Regeln 1 | 2026-12-18 |
| `tools/select_arena_epoch.py` | tools/select_arena_epoch.py -- Arena-Stand eines Arms nach der Auswahlregel in | Aufruf 1, Regeln 30, docs 2, evaluations 1 | 2026-12-03 |
| `tools/set_champion.py` | tools/set_champion.py -- setzt den amtierenden Champion fuer das Server- | Aufruf 3, Kommentar 1, Regeln 85, docs 4, evaluations 2 | 2026-07-27 |
| `tools/snapshot_models.ps1` | (kein Kopfkommentar) | Aufruf 2, Regeln 30, docs 3 | 2026-08-31 |
| `tools/spec_add_field.py` | Ein Pflichtfeld in lebende Spec-Dateien nachziehen (models/*.spec.json). | Aufruf 3, Kommentar 1, Regeln 72, docs 3, evaluations 5 | 2026-09-07 |
| `tools/stamp_cache_key.py` | Praegt einem VORHANDENEN Trainings-Cache seinen Fenster-Schluessel auf | Aufruf 5, Kommentar 1, Regeln 56, docs 2 | 2026-11-30 |
| `tools/stats_exact.py` | tools/stats_exact.py -- exakte Tests ohne scipy, EINE Bauform. | Aufruf 1, Regeln 24, docs 2, evaluations 1 | 2026-09-21 |
| `tools/tests/net_test_helpers.py` | Gemeinsame Test-Helfer: Mini-Netz (gemeinsames Entity-Netz, CPU, ohne Daten) und ein echter | Aufruf 1, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/source_parser.py` | Hilfsmodul der Rezept-Tests: den argparse-Parser eines Werkzeugs aus | Aufruf 2, Kommentar 2, Regeln 42, docs 4 | 2026-09-27 |
| `tools/tests/test_action_id_mirror.py` | Waechter gegen stille Aktions-ID-Kollisionen: Python-Spiegel gegen Rust. | Aufruf 1, Kommentar 1, Regeln 31, docs 3, evaluations 2 | 2026-12-20 |
| `tools/tests/test_analyze_game_log_moon_nodes.py` | Mondreihenfolge eines Netz-Steinzugs aus den `choose_moon_top`-Zeilen | Regeln 18, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_analyze_game_log_pass.py` | Pass als eigene Log-Zeile (Nutzer 2026-09-07; PREREG_action_id_logging.md S2, Luecke 1 | Regeln 12, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_asymmetric_policy_masks.py` | Policy-Masken des asymmetrischen Self-Plays in der Bauschleife (Bauplan 7, Tests 8.3). | Regeln 6, docs 3 | 2026-12-20 |
| `tools/tests/test_block_key_file_size.py` | Code-Review #23b: die Dateigroesse steht im Block-Schluessel (file_cache_key.per_file_cache_key). | Regeln 6, docs 3 | 2026-12-20 |
| `tools/tests/test_block_stats.py` | Waechter fuer die EINE Blockmittel-Regel (Durchsicht 2026-09-21, par.8h Fund 3). | Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_cache_doctor.py` | Waechter fuer `tools/cache_doctor.py` -- die fuenf Defekte der Abnahme vom | Regeln 12, docs 3 | 2026-12-20 |
| `tools/tests/test_cache_key_feature_formula_version.py` | Waechter: die Merkmals-FORMEL und die Merkmals-QUELLE stehen in BEIDEN | Aufruf 1, Regeln 24, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_cache_key_knobs_are_env_coupled.py` | Waechter: jeder DATENWIRKSAME Knopf des Fenster-Schluessels muss aus der | Aufruf 3, Kommentar 1, Regeln 36, docs 4, evaluations 1 | 2026-12-20 |
| `tools/tests/test_cache_key_path_form.py` | Waechter: die PFADFORM der Dateiliste im Fenster-Schluessel muss bei | Aufruf 1, Kommentar 1, Regeln 30, docs 5 | 2026-12-20 |
| `tools/tests/test_cache_overwrite_guard.py` | Der Ueberschreib-Schutz in `build_cache_parallel.merge` (2026-09-16). | Regeln 12, docs 3 | 2026-12-20 |
| `tools/tests/test_champion_gui_spec.py` | Waechter fuer `champion_gui_spec.py` (Promotion g3-b18s2): Spec-Fundort mit Export-Endung, | Kommentar 1, Regeln 1, docs 1 | 2026-12-17 |
| `tools/tests/test_chip_memory_cache_keys.py` | Flachvektor-Knoepfe (Ast C Chip-Gedaechtnis, E4 Angebots-Bedarfs-Block) in BEIDEN | Aufruf 2, Regeln 12, docs 5, evaluations 1 | 2026-12-20 |
| `tools/tests/test_chip_memory_features.py` | Ast C (Chip-Gedaechtnis), Python-Seite: Spiegel, Knopf, Schaltstelle, Paritaet. | Aufruf 2, Kommentar 1, Regeln 18, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_chip_policy_target.py` | S3 des Netz-Tilings, Python-Teil (`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7). | Aufruf 1, Kommentar 1, Regeln 2, docs 2 | 2026-12-20 |
| `tools/tests/test_chip_stage_features.py` | S3 des Netz-Tilings: Eingangsblock "offene Chip-Stufe" und bedingtes Lernziel | Aufruf 1, Kommentar 1, Regeln 3, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_claude_play_board_hints.py` | Die Brett-Hilfen von `tools/claude_play.py` an nachgebauten Stellungen. | Regeln 6, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_corpus_io_atomic.py` | Code-Review 2026-09-26 #23: `corpus_io.dump_records` schreibt atomar | Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_correct_corpus_k1_k2.py` | Abnahmen fuer tools/correct_corpus_k1_k2.py (PREREG_entity_search_generations.md par.6). | Aufruf 1, Regeln 18, docs 2, evaluations 1 | 2026-11-30 |
| `tools/tests/test_elo_tracker_convergence.py` | Der Elo-Fit laeuft bis zur Konvergenz, nicht fest 500 Iterationen (Nutzer-Auftrag 2026-12-11). | Regeln 6, docs 2 | 2026-12-11 |
| `tools/tests/test_elo_tracker_unbeaten.py` | Code-Review 2026-09-26 #20: ein Knoten mit NUR Siegen oder NUR Niederlagen | Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_elo_tracker_units.py` | Block-Bootstrap und Frueh-Stopp-Markierung im Elo-Tracker (2026-09-12). | Regeln 12, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_entity_capacity_probe.py` | Synthetische Tests der Auslastungssonde (tools/probes/entity_capacity_probe.py), CPU, winzige Tensoren. | Regeln 6, docs 1, evaluations 1 | 2026-12-04 |
| `tools/tests/test_entity_net.py` | MosaicEntityNet (PREREG_entity_attention_architecture.md, Arm `fs_entity`). | Regeln 12, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_entity_role_ablation_probe.py` | Synthetische Tests der rollenbezogenen Auslastungssonde (tools/probes/entity_role_ablation_probe.py). | Aufruf 1, Regeln 6, docs 4 | 2026-12-20 |
| `tools/tests/test_entity_row_info.py` | Schritt B (PREREG_entity_net_tiling.md par.4i-h-8): Reihen-Info auf dem Zell-Token, | Kommentar 1, Regeln 1, docs 4 | 2026-12-20 |
| `tools/tests/test_export_partial_load.py` | Code-Review 2026-09-26 #18: der ONNX-Export bricht ab, wenn der Checkpoint | Regeln 6, docs 5 | 2026-12-20 |
| `tools/tests/test_g2_record_fields_tolerated.py` | Waechter: die g2-Record-Felder aendern am Fenster-Cache nichts. | Regeln 12, docs 2, evaluations 2 | 2026-12-20 |
| `tools/tests/test_input_rescale_v1.py` | g2-b13 Weg B: Skalierung der Netzeingaenge IM GRAPHEN (Python-Seite). | Regeln 6, docs 3 | 2026-12-20 |
| `tools/tests/test_ladder_identity_fallback.py` | Namensaufloesung KI-Modell -> Elo-Leiter (Nutzer-Meldung 2026-09-09: das | Kommentar 1, Regeln 12, docs 1 | 2026-09-09 |
| `tools/tests/test_lr_start_fraction.py` | g3-b10 (PREREG_entity_g3_window.md par.15.2/15.3/15.5 Nr. 6): `--lr-schedule-start-epoch` mit Bruchteil. | Aufruf 1, Regeln 6, docs 1, evaluations 1 | 2026-12-20 |
| `tools/tests/test_margin_booked_features.py` | Offene Rundenabrechnung in den verbuchten Stand (par.6c), Python-Seite. | Aufruf 1, Kommentar 1, Regeln 6, docs 3 | 2026-12-20 |
| `tools/tests/test_margin_dist_head.py` | Ast M, Stufen M0/M1: Margin-Verteilungs-Kopf (evaluations/PREREG_entity_search_generations.md | Kommentar 1, Regeln 6, docs 3 | 2026-12-20 |
| `tools/tests/test_name_path_cache_key_guard.py` | Waechter: auch der NAMENSPFAD des Fenster-Caches prueft Name gegen Inhalt. | Regeln 18, docs 4 | 2026-12-20 |
| `tools/tests/test_no_raw_corpus_readers.py` | Waechter: Korpusdateien werden ueber `corpus_io` gelesen, nicht roh. | Regeln 12, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_no_solver_inputs.py` | S4-Eingangsvariante ohne Loeser-Werte, Python-Teil | Aufruf 1, Regeln 2, docs 2 | 2026-12-20 |
| `tools/tests/test_paired_gating_fixed_length.py` | `--fixed-length` in `tools/paired_gating.py` (2026-10-08, | Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_paired_gating_recipe.py` | Rezeptdatei in `tools/paired_gating.py` (Klasse = Lauf; docs/working_rules.md | Kommentar 1, Regeln 12, docs 2 | 2026-12-20 |
| `tools/tests/test_paired_gating_resume.py` | Zwischenstand je Block und `--resume` in `tools/paired_gating.py` | Aufruf 1, Kommentar 1, Regeln 30, docs 4 | 2026-12-20 |
| `tools/tests/test_param_head_shared.py` | g3-b09 (evaluations/PREREG_entity_g3_window.md par.15): parametrischer Wert-HAUPTkopf (`logistic`) | Aufruf 1, docs 2 | 2026-12-20 |
| `tools/tests/test_policy_mask_fallback.py` | Code-Review 2026-09-26 #16: ein Record mit `fallback_random_action: true` | Aufruf 1, Regeln 12, docs 2 | 2026-12-20 |
| `tools/tests/test_policy_mask_revealed_fronts.py` | K2-Korpuskorrektur (PREREG_entity_search_generations.md par.3/par.6): ein | Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_pre_push_logtext.py` | Code-Review 2026-09-26 #19: die Logtext-Herabstufung im pre-push-Haken | Kommentar 1, Regeln 12, docs 3 | 2026-12-20 |
| `tools/tests/test_recipe_config.py` | Rezeptdatei-Helfer `tools/recipe_config.py` (Regel "Rezeptdatei statt langer | Aufruf 3, Regeln 12, docs 5 | 2026-12-20 |
| `tools/tests/test_replayer_skips_diagnostic_lines.py` | Diagnosezeilen im Partie-Log brechen den Replayer nicht mehr. | Regeln 12, docs 4 | 2026-12-20 |
| `tools/tests/test_review2_measurement_chain.py` | Code-Review 2 (2026-10-02), Paket Messkette: Befunde 1, 3 und 4. | Regeln 12, docs 2 | 2026-10-06 |
| `tools/tests/test_round_block_forms.py` | Form der A1-Rundenbloecke: Bestandspfad bitgleich (tools/round_block_forms.py, | Kommentar 1, Regeln 18, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_round_block_probe.py` | A1-Sonde auf eingefrorenem Rumpf (tools/probes/round_block_probe.py, | Kommentar 1, Regeln 18, docs 4, evaluations 1 | 2026-12-20 |
| `tools/tests/test_round_dist_convolved.py` | g2-b87, Zielquelle `d` (evaluations/PREREG_entity_round_result_heads.md par.11; | Aufruf 1, docs 2 | 2026-12-20 |
| `tools/tests/test_round_seam_metric.py` | Naht an der Rundengrenze (tools/round_seam_metric.py, PREREG_entity_value_target.md par.4k, | Regeln 6, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_runtime_block_fields.py` | Waechter: jeder `laufzeit`-Block traegt seine vier Pflichtfelder. | Regeln 12, docs 1, evaluations 1 | 2026-09-21 |
| `tools/tests/test_search_decision_regret.py` | Tests fuer tools/probes/search_decision_regret.py (K8c) ohne Engine und ohne Val-Dateien. | Kommentar 1, Regeln 3, docs 2 | 2026-12-13 |
| `tools/tests/test_self_play_recipe.py` | Rezeptdatei in `self_play.py` (STATUS Fahrplan 3e, docs/working_rules.md | Regeln 12, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_selfplay_manifest_flags.py` | Jedes argparse-Flag von self_play.py mit Verhaltenswirkung landet im Lauf-Manifest. | Aufruf 1, Regeln 18, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_server_edge_cases.py` | Code-Review 2 (2026-10-02), Paket Server: Randfaelle der HTTP-Schicht. | Regeln 12, docs 2 | 2026-11-30 |
| `tools/tests/test_silent_skip_rule.py` | Waechter fuer Regel 5 des Konventions-Linters (stille Test-Skips). | Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_sims_information_check.py` | Tests fuer tools/probes/sims_information_check.py auf synthetischen Records. | Aufruf 1, Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_single_pass_target_quality_probe.py` | Tests der Metrik-Funktionen der Sonde Zielqualitaet (PREREG_entity_g3_experiment_plan.md par.12a). | Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_solver_value_learnability.py` | Schritt A (PREREG_entity_net_tiling.md par.4i-h-8): `tools/probes/solver_value_learnability.py`. | Aufruf 1, Regeln 1, docs 2 | 2026-12-20 |
| `tools/tests/test_spec_add_field.py` | tools/spec_add_field.py: Feld landet vor 'heuristik_variante', wird nie ueberschrieben, --check schreibt nicht. | Regeln 12, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_spec_env.py` | Waechter fuer die EINE Spec-Feld-Abbildung (Durchsicht 2026-09-21, par.8h Fund 6). | Aufruf 1, Regeln 18, docs 4, evaluations 1 | 2026-12-20 |
| `tools/tests/test_stage3_arena_incomplete.py` | Waechter fuer Code-Review 2026-10-02 Befund 20: die Stufe-3-Arena in | Regeln 6, docs 1 | 2026-10-03 |
| `tools/tests/test_start_tile_replay_from_log.py` | Die Startsetzung des Replays kommt AUS DEM LOG, nicht aus der Handregel. | Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_stats_exact.py` | Waechter fuer den EINEN exakten Binomialtest (Durchsicht 2026-09-21, par.8h Punkt 4). | Regeln 12, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_target_audit.py` | Tests fuer die reine Logik von tools/probes/target_audit.py (synthetische Policy-Vektoren und | Kommentar 1, Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_tiling_cell_policy.py` | S1 des Netz-Tilings, Python-Teil (`evaluations/PREREG_entity_net_tiling.md` par.4i-b, P2). | Aufruf 1, Kommentar 1, Regeln 12, docs 2 | 2026-12-20 |
| `tools/tests/test_tiling_cell_rows_train.py` | g2-b16 (Netz-Tiling S1): Werkzeug tools/probes/tiling_cell_rows_train.py, kleines synthetisches Modell. | Kommentar 1, Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_tiling_module.py` | Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Tiling-Modul vor dem Drafting-Netz, | Regeln 2, docs 4, evaluations 1 | 2026-12-17 |
| `tools/tests/test_towers_value_arms.py` | Bausteine, die nach dem Schliessen des Tuerme-Arms (evaluations/PREREG_entity_shared_base_towers.md | Aufruf 1, Regeln 30, docs 8, evaluations 2 | 2026-12-20 |
| `tools/tests/test_train_manifest_flags.py` | Jedes argparse-Flag von train.py mit Verhaltenswirkung landet im Manifest (`_cli_args`). | Aufruf 1, Kommentar 2, Regeln 48, docs 8, evaluations 2 | 2026-12-20 |
| `tools/tests/test_train_recipe.py` | Rezeptdatei in `train.py` (Klasse = Trainings-Arm; docs/working_rules.md | Regeln 18, docs 5 | 2026-12-20 |
| `tools/tests/test_trajectory_bootstrap.py` | Trajektorien-Bootstrap (PREREG_v35_window.md par.12a, Arm v35-b03). | Aufruf 1, Regeln 18, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_trajectory_variant_cache_keys.py` | Varianten b11 bis b15 des Trajektorien-Bootstraps in BEIDEN Cache-Schluesseln | Regeln 12, docs 2, evaluations 1 | 2026-12-20 |
| `tools/tests/test_unrated_reason.py` | Grund der Ungewertetheit im Historien-Eintrag (Nutzer-Meldung 2026-09-09: | Kommentar 1, Regeln 12, docs 1 | 2026-09-09 |
| `tools/tests/test_upward_tolerant_divergence.py` | Waechter fuer den aufwaerts-toleranten Record-Vergleich (Nutzer-Entscheid 2026-09-13). | Regeln 18, docs 2, evaluations 2 | 2026-12-20 |
| `tools/tests/test_value_decision_skew.py` | Tests fuer tools/probes/value_decision_skew.py (K9, PREREG_entity_value_metric_validation.md par.6b). | Regeln 3, docs 2, evaluations 1 | 2026-12-13 |
| `tools/tests/test_value_residual_report.py` | Residuen-Report des Wertkopfs (tools/probes/value_residual_report.py, Netz-Audit Pruefung (2), | Kommentar 1, Regeln 6, docs 2 | 2026-12-20 |
| `tools/tests/test_value_target_lambda_by_round.py` | lambda je Runde (PREREG_entity_search_generations.md par.4e). | Regeln 6, docs 1, evaluations 1 | 2026-12-01 |
| `tools/tests/test_value_tower_move_divergence.py` | Tests fuer tools/probes/value_tower_move_divergence.py ohne Engine. | Kommentar 1, Regeln 6, docs 3 | 2026-12-20 |
| `tools/tests/test_value_tower_move_outcome.py` | Tests fuer tools/probes/value_tower_move_outcome.py (K8b) ohne Engine. | Kommentar 1, Regeln 6, docs 2, evaluations 1 | 2026-12-13 |
| `tools/tests/test_widen_flat_input_weight.py` | Warmstart-Verbreiterung der ersten Flach-Schicht (`train.widen_flat_input_weight`). | Regeln 12, docs 3, evaluations 1 | 2026-12-20 |
| `tools/tests/test_window_cache_key_planes_ablation.py` | Der Fenster-Cache-Schluessel muss den Ablations-Schalter kennen. | Aufruf 1, Kommentar 1, Regeln 42, docs 4, evaluations 3 | 2026-12-20 |
| `tools/tests/test_window_key_covers_data_knobs.py` | Jeder Knopf, der die ZIELE oder EINGABEN im Cache veraendert, steht im | Regeln 18, docs 3, evaluations 2 | 2026-12-20 |
| `tools/tests/test_world_check_shadow_eval.py` | Tests fuer tools/probes/world_check_shadow_eval.py (Ast W, W0) ohne Engine. | Kommentar 1, Regeln 6, docs 2, evaluations 1 | 2026-12-13 |
| `tools/verify_backup.ps1` | (kein Kopfkommentar) | Aufruf 1, Regeln 43, docs 4 | 2026-09-09 |
| `tools/verify_frozen_heuristic.py` | Prueft ein eingefrorenes Heuristik-Artefakt gegen seine Golden Probe. | Aufruf 2, Kommentar 3, Regeln 136, docs 5, evaluations 12 | 2026-11-30 |
| `tools/window_train_split.py` | tools/window_train_split.py -- den Train/Val-Split von train.py VORAB | Aufruf 6, Kommentar 2, Regeln 144, docs 4, evaluations 11 | 2026-12-03 |

## DOCUMENTED (30)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/chains/bridge_tessa_wega.ps1` | Bruecken-Kante ueber Weg A (evaluations/PREREG_entity_net_tiling.md par.4i-h-11; Nutzer 2026-12-19: "tessa mit einem | Kommentar 2, docs 1 | 2026-12-19 |
| `tools/chains/entity_g3_b30_s_arena.ps1` | Arm S am g3-Netz (evaluations/PREREG_entity_net_tiling.md par.4i-h-12; eingetaktet 2026-12-20 auf Meldung der | docs 1, evaluations 1 | 2026-12-20 |
| `tools/chains/entity_g4_probe_chunk.ps1` | Probe-Chunk vor der g4-Erzeugung (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 6, Nutzer 2026-12-20: | docs 1, evaluations 2 | 2026-12-20 |
| `tools/chains/g3_b30_frozen_tessa_arena.ps1` | g3-b30sN gegen das EINGEFRORENE v35-b16 (Tessa) ueber den Referee (evaluations/PREREG_entity_net_tiling.md par.4i-h-11; | docs 1, evaluations 1 | 2026-12-19 |
| `tools/probes/arena_game_log_mechanisms.py` | Lesende Auswertung von Arena-Partielogs: wo bleiben Punkte liegen? Kein Engine-Aufruf. | docs 1 | 2026-12-20 |
| `tools/probes/arena_start_stone_and_floor_anatomy.py` | Zweite Lesung: Startstein-Wert und Anatomie der Strafleisten-Steine. Nur Logs. | docs 1 | 2026-12-20 |
| `tools/probes/averaged_target_gap.py` | Abstand des rohen Netzes zum EINZELNEN gegen das GEMITTELTE Suchziel | docs 1, evaluations 2 | 2026-12-20 |
| `tools/probes/deviation_cost_distribution.py` | Diag-2: Verteilung der Abweichkosten von Weg C. | docs 2, evaluations 1 | 2026-12-20 |
| `tools/probes/deviation_novelty.py` | Diag-1: sind Stellungen hinter einer Abweichung fuer das Netz anders als normale? | docs 1, evaluations 1 | 2026-12-20 |
| `tools/probes/excursion_pair_cost.py` | Diag-3: Paar Hauptpartie und Ausflug -- ordnet die Wertseite Geschwisterzuege richtig? | docs 2, evaluations 1 | 2026-12-20 |
| `tools/probes/reachability_count_gap.py` | Sonde: wie weit liegen die zwei Vorratszaehlungen der Erreichbarkeit auseinander? | docs 2, evaluations 1 | 2026-12-19 |
| `tools/probes/round5_tiling_choice_regret.py` | Vorpruefung Tiling-Wahl in Runde 5 gegen den wahren Endstand | docs 1, evaluations 1 | 2026-12-20 |
| `tools/tests/test_chip_usage_from_arena.py` | Test fuer tools/probes/chip_usage_from_arena.py gegen ECHTE Logzeilen. | docs 2 | 2026-12-20 |
| `tools/tests/test_claude_play_moon_source.py` | K11 (PREREG_entity_search_generations.md par.3, Nachtrag Regel-Abgleich). | docs 1 | 2026-12-01 |
| `tools/tests/test_epoch_tradeoff_view.py` | Terminal-Grafik Brier gegen Policy (`tools/epoch_tradeoff_view.py`). | docs 2 | 2026-12-20 |
| `tools/tests/test_eu_offline_metric.py` | Offline-Metrik fuer E[u] (evaluations/PREREG_entity_value_target.md par.4l, | docs 2 | 2026-12-20 |
| `tools/tests/test_feature_formula.py` | Formel 2 (PREREG_entity_net_tiling.md par.4i-h-11, "Bauplan Formel 2"): Python-Seite, | docs 1 | 2026-12-20 |
| `tools/tests/test_g3_training_knobs.py` | g3 Plan T, Faktoren C und E (evaluations/PREREG_entity_g3_experiment_plan.md par.3, par.10.4). | docs 2 | 2026-12-20 |
| `tools/tests/test_generate_dashboard.py` | Waechter fuer `tools/generate_dashboard.py`. | docs 2 | 2026-12-20 |
| `tools/tests/test_margin_moments_export.py` | par.5d (Form-Feld, evaluations/PREREG_entity_shared_base_towers.md): Export-Schalter der | docs 3 | 2026-12-20 |
| `tools/tests/test_net_search_divergence.py` | Tests fuer tools/probes/net_search_divergence.py auf synthetischen Daten. | docs 2 | 2026-12-20 |
| `tools/tests/test_paired_gating_board_calls.py` | `--board-calls {sequential,parallel}` in `tools/paired_gating.py` (2026-12-04). | docs 2 | 2026-12-20 |
| `tools/tests/test_pending_stage_features.py` | g4: Zwischenstufen-Block (pending stage, 902 Werte), Python-Seite. | Kommentar 1 | - |
| `tools/tests/test_policy_width_415_to_451.py` | Policy-Breite 415 -> 451 (S1 des Netz-Tilings, `evaluations/PREREG_entity_net_tiling.md` par.4i-b, P2). | docs 2 | 2026-12-20 |
| `tools/tests/test_retired_towers.py` | Waechter fuer das zurueckgebaute Tuerme-Netz (E3, 2026-12-20, `engine/py/retired_towers.py`): | docs 1 | 2026-12-20 |
| `tools/tests/test_round5_enumeration_probe.py` | Tests der SR5-Sonde (tools/probes/round5_enumeration_probe.py) mit Attrappe des Rust-Einstiegs. | docs 3 | 2026-12-20 |
| `tools/tests/test_sparse_policies.py` | Duenne Policy-Ziele (engine/py/sparse_policies.py): Zugriff bitgleich zum dichten Tensor. | docs 2 | 2026-12-20 |
| `tools/tests/test_swarm_move_agreement.py` | Tests fuer tools/probes/swarm_move_agreement.py auf synthetischen Records. | docs 2 | 2026-12-20 |
| `tools/tests/test_tiling_st_cost_probe.py` | Tests des ST-Kostenlesers (tools/probes/tiling_st_cost_from_arena.py): Zeilenformat gegen den Rust-Test | docs 2 | 2026-12-20 |
| `tools/tests/test_two_pass_mechanism_probe.py` | Tests der Sonde tools/probes/two_pass_mechanism_probe.py (reine Funktionen, synthetische Daten; unittest). | docs 2 | 2026-12-13 |

## CHRONICLE (10)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/build_window_entity_g4.py` | tools/build_window_entity_g4.py -- Fensterlisten des g4-Trainings bauen. | evaluations 1 | 2026-12-20 |
| `tools/chains/entity_g3_b31_arena.ps1` | Kontroll-Training Merkmalsformel 2 (evaluations/PREREG_entity_net_tiling.md par.4i-h-11, par.4i-h-13; Nutzer 2026-12-19: | evaluations 1 | 2026-12-20 |
| `tools/chains/entity_g4_absorption.ps1` | Rueckblick zum Generationswechsel g3 -> g4 (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 8; Skill | evaluations 1 | 2026-12-20 |
| `tools/chains/entity_g4_generation.ps1` | g4-Erzeugung (evaluations/PREREG_entity_g4_experiment_plan.md par.11d; Rezept models/entity_g4_generation.recipe.json). | evaluations 1 | 2026-12-20 |
| `tools/chains/entity_g4_sims_preview.ps1` | Sims-Vorschau g4 mit dem Erzeuger g3-b31s1 (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 7; Skill | evaluations 2 | 2026-12-20 |
| `tools/chains/tessa_october_vs_prewega.ps1` | Kante Oktober-Tessa gegen prewega-Tessa (evaluations/PREREG_entity_net_tiling.md par.4i-h-11; Nutzer 2026-12-19: | evaluations 1 | 2026-12-19 |
| `tools/probes/corpus_s0_chip_target_count.py` | Zaehlt je Korpus-Klasse die Tiling-Waehler (`tiling_choice.chooser`) und die daraus ableitbaren Chip-Policy-Ziele | evaluations 2 | 2026-12-19 |
| `tools/probes/frozen_twin_identity.py` | Sind zwei eingefrorene Artefakte desselben Netzes Zug fuer Zug GLEICH? (PREREG_entity_net_tiling.md par.4i-h-11) | evaluations 1 | 2026-12-19 |
| `tools/probes/intermediate_node_sight_probe.py` | Zwischenknoten-Sonde: wie oft, wie entschieden, und sieht das Champion-Netz die erste Stufe nicht? | evaluations 2 | 2026-12-20 |
| `tools/probes/policy_certainty_noise_precheck.py` | Vorpruefung zu g4 T4 (PREREG_entity_g4_experiment_plan.md par.7 Nr. 7): trifft das Gewicht der | evaluations 2 | 2026-12-20 |

## UNNAMED (6)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/arena_progress.py` | Knappe Fortschrittszeile je Block fuer `frozen_referee_match` (Nutzer 2026-12-19: Werte, die sich je Block nicht | niemand | 2026-12-20 |
| `tools/chains/b30_tessa_wega_after_bridge.ps1` | Nach der Bruecken-Kante (tools/chains/bridge_tessa_wega.ps1) beide Seeds g3-b30 gegen Tessa auf dem Weg-A-Wheel | niemand | 2026-12-19 |
| `tools/chains/entity_g3_ref_probes.ps1` | Referenz-Proben der g3-Erzeugung fuer die Reproduktionspruefung der zweiten Maschine | niemand | 2026-12-11 |
| `tools/chains/entity_g4_wheel_bitcheck.ps1` | Bitgleich-Vergleich der g4-Erzeugungsform nach dem Wheel-Wechsel a1f56b5e -> f62b34ef (Tuerme-Rueckbau der Test-Review- | niemand | - |
| `tools/probes/pending_stage_window_count.py` | Zaehlung des Zwischenstufen-Blocks auf einem Korpus (PREREG_entity_input_sight_gaps.md par.7a/par.7b). | niemand | - |
| `tools/tests/test_dashboard_referee_edge.py` | Tests fuer tools/dashboard_referee_edge.py: Referee-Kanten gegen die eingefrorene Tessa im Dashboard. | niemand | 2026-12-20 |

