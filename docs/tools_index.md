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

**Stand: 294 Dateien** = 142 WIRED + 79 DOCUMENTED + 32 CHRONICLE + 41 UNNAMED.

## WIRED (142)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/analyze_game_log.py` | tools/analyze_game_log.py -- wiederverwendbares Werkzeug zur Analyse von | Aufruf 8, Kommentar 11, Regeln 3, docs 3, evaluations 64 | 2026-12-29 |
| `tools/anchor_arena.py` | Arena gegen den EINGEFRORENEN Anker (B2 der Kapselungs-Kette). | Kommentar 1, Regeln 1, docs 5, evaluations 6 | 2026-12-19 |
| `tools/arena.py` | Mosaic-AI — Arena (Rust-Engine) | Aufruf 13, Kommentar 6, Regeln 3, docs 16, evaluations 385 | 2026-12-28 |
| `tools/arena_luck_correction.py` | Glueckskorrektur einer vorhandenen gepaarten Arena nach dem AIVAT-Muster. | Aufruf 1, Kommentar 2, docs 2, evaluations 2 | 2026-12-02 |
| `tools/argmax_profile.sh` | argmax-Instrument (Tor 2a, docs/generation_loop.md): 200 Partien @400, Seed 20260931, deterministisch, | Regeln 1, docs 1, evaluations 6 | 2026-09-04 |
| `tools/backup_common.ps1` | (kein Kopfkommentar) | Aufruf 3, docs 1 | 2026-08-31 |
| `tools/block_stats.py` | tools/block_stats.py -- Blockmittel fuer Arena-Auswertungen, EINE Bauform. | Aufruf 1, docs 1, evaluations 2 | 2026-12-28 |
| `tools/brier_best_checkpoint.py` | Welche Checkpoint-Datei eines Trainingslaufs ist die Brier-beste? (Code-Review 2, Befund 1) | Aufruf 1, docs 5, evaluations 1 | 2026-10-06 |
| `tools/build_cache_incremental.py` | Cache JE DATEI, auch WAEHREND der Erzeugung (PREREG_cache_build_time.md par.6, | Aufruf 12, Kommentar 1, docs 7, evaluations 19 | 2026-12-30 |
| `tools/build_cache_parallel.py` | Parallel gebauter Trainings-Cache (PREREG_cache_build_time.md Hebel 1). | Aufruf 3, Kommentar 4, docs 4, evaluations 4 | 2026-12-22 |
| `tools/build_entity_row_info_test_onnx.py` | Erzeuger des Test-Fixtures `engine/tests/fixtures/entity_row_info_mini.onnx` (Schritt B, | Aufruf 1 | 2026-12-18 |
| `tools/build_frozen_golden_probe.py` | Golden-Probe-Generator fuer eingefrorene Champion-Artefakte | Aufruf 1, docs 3, evaluations 5 | 2026-12-17 |
| `tools/build_line_parts.py` | tools/build_line_parts.py -- Ziele der Linien-Teile je Zeile des Trainings-Monolithen. | Aufruf 4, docs 1, evaluations 2 | 2026-12-24 |
| `tools/build_release.py` | Mosaic-AI — Release-Build-Skript (Task #96) | Regeln 2, docs 7, evaluations 3 | 2026-12-28 |
| `tools/build_row_masks.py` | tools/build_row_masks.py -- Zeilenmasken der zwei g4-Kontraste (Weg C, Ausflug). | Aufruf 4, docs 2, evaluations 1 | 2026-12-25 |
| `tools/cache_doctor.py` | Doktor fuer die FENSTER-Caches (`data/.cache_<schluessel>.h5`): wem gehoert | Aufruf 4, docs 6 | 2026-12-22 |
| `tools/cache_inventory.py` | Inventar der Datei-Cache-Bloecke: welcher Block gehoert zu welcher Datei? | Aufruf 1, Regeln 1, docs 4, evaluations 4 | 2026-08-30 |
| `tools/chains/entity_block_stages.ps1` | Gemeinsame Block- und Export-Stufen der g4-Trainingsketten (zurueckgeholt aus tools/chains/g3_block_stages.ps1, Commit | Aufruf 1, docs 1, evaluations 3 | 2026-12-28 |
| `tools/chains/entity_g4_cell_arena.ps1` | Abnahme-Arena einer g4-Zelle gegen ihren Bezug (evaluations/PREREG_entity_g4_experiment_plan.md par.12, Tabelle und | Aufruf 2, docs 4, evaluations 7 | 2026-12-30 |
| `tools/chains/entity_g4_train.ps1` | Trainingskette der g4-Zellen (evaluations/PREREG_entity_g4_experiment_plan.md par.12): je Seed Rumpf, Epochenwahl, | Aufruf 1, docs 3, evaluations 51 | 2026-12-30 |
| `tools/chains/entity_g5_generation.ps1` | g5-Erzeugung (evaluations/PREREG_entity_g5_plan.md par.2 und par.3; Rezept models/entity_g5_generation.recipe.json). | Aufruf 1, docs 1, evaluations 1 | 2026-12-30 |
| `tools/check_conventions.py` | tools/check_conventions.py -- Konventions-Linter (Baustein A5). | Aufruf 6, Kommentar 2, Regeln 3, docs 7, evaluations 12 | 2026-12-30 |
| `tools/checkpoint_val_eval.py` | tools/checkpoint_val_eval.py -- Trainings-Checkpoints auf einer Val-Dateiliste | Aufruf 7, Kommentar 2, Regeln 1, docs 12, evaluations 293 | 2026-12-30 |
| `tools/claude_play.py` | Spiel-Interface Claude gegen Netz (PREREG_claude_play_interface.md, Nutzer-Auftrag 2026-09-06). | Aufruf 4, Kommentar 1, Regeln 1, docs 2, evaluations 14 | 2026-12-24 |
| `tools/corpus_sanity_check.py` | Sanity-Check eines Self-Play-Korpus auf den sechs Standard-Kennzahlen | Aufruf 4, docs 5, evaluations 38 | 2026-10-04 |
| `tools/correct_corpus_k1_k2.py` | K1/K2-Korrektur alter Self-Play-Korpora (PREREG_entity_search_generations.md par.3, par.6). | Aufruf 2, docs 2, evaluations 2 | 2026-12-28 |
| `tools/dashboard_referee_edge.py` | Dashboard-Vergleich aus Referee-Kanten gegen die EINGEFRORENE Tessa (`v35-b16_frozen`). | Aufruf 1 | 2026-12-20 |
| `tools/elo_tracker.py` | Mosaic-AI -- Elo-Tracking-Infrastruktur (Task #62) | Aufruf 4, Kommentar 1, Regeln 3, docs 11, evaluations 15 | 2026-12-21 |
| `tools/epoch_tradeoff_view.py` | Terminal-Grafik: Wert-Brier gegen Policy-Val je Epoche, relativ zu einem Bezugspunkt. | Aufruf 1 | 2026-12-04 |
| `tools/eu_offline_metric.py` | tools/eu_offline_metric.py -- Offline-Metrik fuer E[u] (U-Brier) aus den Dumps von | Aufruf 4, evaluations 10 | 2026-12-02 |
| `tools/export_actor_critic_onnx.py` | Akteur und Kritiker aus zwei fertigen Entity-Netzen als EIN ONNX (g2-b30, | Aufruf 2, Kommentar 2, docs 3, evaluations 3 | 2026-12-11 |
| `tools/freeze_heuristic.py` | Friert eine Heuristik als vollstaendiges Agenten-Artefakt ein. | Aufruf 1, docs 3, evaluations 4 | 2026-12-28 |
| `tools/frozen_champion_worker.py` | Wave-3-Worker (PREREG_agent_encapsulation.md par.8): persistenter Prozess | Aufruf 3, Kommentar 1, Regeln 1, docs 1, evaluations 4 | 2026-09-12 |
| `tools/frozen_name_dialect.py` | Uebersetzt Heuristik-Variantennamen an der Grenze zu einem eingefrorenen | Aufruf 1, Kommentar 5, docs 2 | 2026-09-12 |
| `tools/frozen_referee_match.py` | Wave-3-Referee (PREREG_agent_encapsulation.md par.8): Partie-Serie Seite A | Aufruf 7, Kommentar 2, Regeln 1, docs 5, evaluations 14 | 2026-12-26 |
| `tools/gating_block_z.py` | tools/gating_block_z.py -- Block-z je Tor-1-Seed und gepoolt, aus paired_gating-Artefakten. | Aufruf 1, docs 2, evaluations 10 | 2026-10-03 |
| `tools/generate_carrier_manifest.py` | Erzeuger fuer Policy-Traeger-Manifeste (Rekonstruktion, 2026-08-29). | Regeln 1, docs 3, evaluations 8 | 2026-09-04 |
| `tools/generate_dashboard.py` | tools/generate_dashboard.py -- erzeugt docs/dashboard.html, das Uebergabe-Dashboard | Aufruf 4, Regeln 3, docs 2 | 2026-12-23 |
| `tools/generate_knob_docs.py` | Erzeugt docs/knobs.md aus der MOSAIC_*-Knopf-Registratur. | Aufruf 2, Kommentar 1, Regeln 1, docs 4, evaluations 11 | 2026-08-27 |
| `tools/generate_prereg_index.py` | tools/generate_prereg_index.py -- erzeugt den Tabellenteil von | Aufruf 3, Regeln 4, docs 5, evaluations 19 | 2026-08-15 |
| `tools/hooks/pre-commit` | tools/hooks/pre-commit -- ruft den Konventions-Linter (Baustein A5) auf. | Aufruf 18, Kommentar 2, Regeln 2, docs 6, evaluations 11 | 2026-12-14 |
| `tools/hooks/pre-push` | tools/hooks/pre-push -- Golden-Waechter (A1-A4, `cargo test --release`), aber | Aufruf 5, Kommentar 3, Regeln 2, docs 8, evaluations 11 | 2026-12-08 |
| `tools/margin_m1_analysis.py` | tools/margin_m1_analysis.py -- Auswertung von Ast M, Stufe M1 | Aufruf 1, evaluations 6 | 2026-12-02 |
| `tools/mosaic_backup.ps1` | (kein Kopfkommentar) | Aufruf 2, Regeln 2, docs 4, evaluations 1 | 2026-08-31 |
| `tools/paired_arena_arm_worker.py` | Ein-Arm-Worker für den gepaarten Speed-Bündel-A/B (Phase 2a/2b, | Aufruf 1, Kommentar 1, docs 2, evaluations 9 | 2026-09-03 |
| `tools/paired_arena_env_ab.py` | tools/paired_arena_env_ab.py -- generischer gepaarter Zwei-Arm-A/B fuer | Aufruf 3, docs 6, evaluations 27 | 2026-12-28 |
| `tools/paired_gating.py` | Gepaartes Netz-vs-Netz-Gating als STANDARD-Werkzeug fuer Kandidaten- | Aufruf 15, Kommentar 4, docs 12, evaluations 54 | 2026-12-28 |
| `tools/plate_points_from_arena.py` | Wertungsplatten-Punkte und Strafleiste aus gepaarten Arena-Ergebnissen ziehen. | Aufruf 2, Kommentar 1, Regeln 3, docs 9, evaluations 290 | 2026-12-28 |
| `tools/platt_fit.py` | tools/platt_fit.py -- Platt-Kalibrierungs-Fit des Value-Kopfs gegen den | Aufruf 1, Kommentar 2, docs 5, evaluations 9 | 2026-09-21 |
| `tools/pool_arena_cells.py` | Poolt die Arena-Artefakte einer Zelle ueber ihre Seeds: Siege, Margin auf Blockebene, die sechs Standard-Kennzahlen. | Aufruf 1, evaluations 2 | 2026-12-28 |
| `tools/prereg_todo_line.py` | OFFEN-Zeile einer Prereg (Zeile 2, `<!-- OFFEN: Punkt; Punkt -->`): Lesen und Hygiene-Pruefung. | Aufruf 2, Kommentar 1, Regeln 1 | 2026-12-21 |
| `tools/probes/actor_critic_native_parity.py` | g2-b30: native Inferenz des zusammengesetzten Netzes (Akteur und Kritiker) gegen PyTorch. | Aufruf 1, docs 2, evaluations 1 | 2026-12-05 |
| `tools/probes/actor_critic_parity.py` | g2-b30: Paritaet des zusammengesetzten Netzes (Akteur und Kritiker) im Inferenzpfad der Arena. | Aufruf 1, docs 2, evaluations 1 | 2026-12-05 |
| `tools/probes/anchor_player_fidelity.py` | Spielt die Stufe 1 (`anchor_player.py`) dieselben Zuege wie der Anker im Messaufbau? | Aufruf 1, evaluations 1 | 2026-12-28 |
| `tools/probes/arena_block_summary.py` | Block-Auswertung einer gepaarten Arena (Artefakt-Praefix `towers_a1_`, g2-Linie; frueher Name | Regeln 1, docs 9, evaluations 5 | 2026-12-20 |
| `tools/probes/arena_column_probe.py` | Volle Spalten in der ARENA -- aus den Partie-Logs rekonstruiert. | Aufruf 3, Kommentar 1, docs 4, evaluations 28 | 2026-12-01 |
| `tools/probes/arena_forced_floor_share.py` | Zwangsanteil der Strafleisten-Steine in einer geloggten Arena. | Aufruf 2, docs 3, evaluations 1 | 2026-12-28 |
| `tools/probes/arena_load_bytecheck.py` | Byte-Pruefung einer Arena gegen ihr eigenes Artefakt unter anderer Lastlage (2026-12-04). | Aufruf 1, Regeln 1, docs 3, evaluations 1 | 2026-12-14 |
| `tools/probes/arena_round_breakdown.py` | Rundenweise Auswertung einer gepaarten Arena aus dem mitgeschriebenen Partie-Log (`--log-games`). | Aufruf 1, docs 5, evaluations 223 | 2026-12-20 |
| `tools/probes/arena_seed_variance.py` | Streuung zwischen Trainings-Seeds gegen Blockrauschen, aus vorhandenen Arena-Artefakten. | Regeln 1, docs 2, evaluations 1 | 2026-12-27 |
| `tools/probes/chip_usage_from_arena.py` | Chip-Nutzung je Runde aus einem Arena-Artefakt (paired_gating --log-games). | Aufruf 2, evaluations 79 | 2026-12-14 |
| `tools/probes/chip_world_flip_probe.py` | Vorpruefung Zufallsknoten fuer Bonusplaettchen: aendert die gezogene Plaettchen-Welt den Zug des Champions? | Aufruf 1, evaluations 1 | 2026-12-30 |
| `tools/probes/column_build_structural_probe.py` | Strukturelle Spaltenbau-Messung an VORHANDENEN Arena-Partien (Auftrag | Aufruf 2, Kommentar 1, Regeln 2, docs 1, evaluations 2 | 2026-08-25 |
| `tools/probes/column_completion_gap_probe.py` | Vollendungs-Luecken-Sonde (Auftrag 2026-08-23, Erweiterung von | Regeln 2, docs 1, evaluations 1 | 2026-08-25 |
| `tools/probes/corpus_diversity_watch.py` | Vielfalt-Waechter je Generation, Groessen W1-W3 (PREREG_corpus_diversity_watch.md par.3-5). Liest nur Records, kein Netz. | Regeln 1, docs 1, evaluations 1 | 2026-12-25 |
| `tools/probes/deviation_novelty.py` | Diag-1: sind Stellungen hinter einer Abweichung fuer das Netz anders als normale? | Aufruf 2, docs 3, evaluations 3 | 2026-12-30 |
| `tools/probes/early_round_extension_probe.py` | Vierfache Suche in Runde 1 und 2: zeigt der Vorsprung nach der normalen Suche an, dass der Aufschlag nichts aendert? | Aufruf 1, evaluations 1 | 2026-12-30 |
| `tools/probes/entity_capacity_probe.py` | Auslastung des Entity-Netzes je Schicht und Runde (Diagnose, ohne Training). | Aufruf 2, docs 2, evaluations 1 | 2026-12-22 |
| `tools/probes/entity_infer_parity_bench.py` | Eigene Entity-Inferenz gegen tract 0.23 und ONNX Runtime (CPU): Paritaet und Durchsatz. | Aufruf 1, docs 1, evaluations 1 | 2026-12-20 |
| `tools/probes/entity_native_margin_parity.py` | Ast M, Stufe M2: native Entity-Inferenz gegen PyTorch, Margin- und WDL-Kopf. | Aufruf 4, Kommentar 1, evaluations 4 | 2026-12-23 |
| `tools/probes/entity_role_ablation_probe.py` | Rollenbezogene Auslastung des Entity-Netzes: Wichtigkeit je Einheit und Rolle, Mittelwert-Ablation (Diagnose). | Aufruf 1, docs 3, evaluations 5 | 2026-12-22 |
| `tools/probes/foreign_position_baseline.py` | Sonde Basislinie Fremdheitsaufschlag des Erzeugers g3-b31 (PREREG_foreign_position_baseline.md par.3-par.5). | Aufruf 1, docs 3, evaluations 3 | 2026-12-23 |
| `tools/probes/g3_target_noise_floor.py` | Rauschboden der Suchziele (PREREG_entity_g3_window.md par.13.4, Sims-Messung Teil a / c). | Aufruf 2, docs 1, evaluations 2 | 2026-12-11 |
| `tools/probes/input_range_survey.py` | Wertebereich JEDES Netzeingangs: Flachvektor-Spalten und Ebenen-Kanaele. | Regeln 1, evaluations 6 | 2026-12-28 |
| `tools/probes/level_engine_fidelity.py` | Spielt eine Stufe in der lebenden Engine dieselbe Partie wie frueher ganz in der eingefrorenen? (PREREG_difficulty_levels.md par.26) | Regeln 1, evaluations 1 | 2026-12-29 |
| `tools/probes/line_completion_probe.py` | tools/probes/line_completion_probe.py -- Lesekopf auf dem eingefrorenen Rumpf: kennt er, welche | Aufruf 2, evaluations 4 | 2026-12-24 |
| `tools/probes/line_points_probe.py` | Lesekopf-Vortest fuer Punkte je Spalte und Reihe (evaluations/PREREG_entity_line_points_probe.md). | Aufruf 2, evaluations 3 | 2026-12-25 |
| `tools/probes/net_search_divergence.py` | tools/probes/net_search_divergence.py -- wie oft und wie weit weicht die Suche vom rohen | Aufruf 5, Regeln 1, evaluations 33 | 2026-12-25 |
| `tools/probes/paired_gating_board_calls_bytecheck.py` | Byte-Pruefung `--board-calls` in tools/paired_gating.py (2026-12-04). | Aufruf 1, docs 2, evaluations 1 | 2026-12-14 |
| `tools/probes/probe_val_data.py` | Gemeinsame Datenhilfen der Entity-Sonden auf dem Val-Cache (Rezept-Umgebung, Checkpoint laden, Val-Datensatz, | Aufruf 2, docs 2 | 2026-12-30 |
| `tools/probes/r5_exact_endgame_probe.py` | Runde 5 exakt: ab welchem Halbzug loesbar, und was verschenkt das Netz dort? | Aufruf 1, docs 1, evaluations 3 | 2026-12-28 |
| `tools/probes/referee_arena_summary.py` | Auswertung einer `frozen_referee_match`-Serie mit gespiegelten Seeds (jeder Seed zweimal, beide Sitzordnungen). | Aufruf 2, evaluations 2 | 2026-12-20 |
| `tools/probes/round5_leaf_exactness_probe.py` | Runde 5, Ende des Draftings: wie weit liegt der Netzwert vom ausgerechneten Endstand weg? | Aufruf 1, evaluations 2 | 2026-12-30 |
| `tools/probes/round_block_probe.py` | tools/probes/round_block_probe.py -- A1-Sonde: Rundenbloecke auf eingefrorenem Rumpf | Aufruf 9, docs 9, evaluations 321 | 2026-12-26 |
| `tools/probes/route_chain_discovery.py` | Entdeckung, Teile `chain` und `replay`: lohnen sich ganze Zugketten, die das Netz nicht spielt? (evaluations/PREREG_route_discovery.md) | Aufruf 2, docs 2, evaluations 2 | 2026-12-28 |
| `tools/probes/route_discovery.py` | Entdeckung: sind Zuege und Runden-Plaene, die das Netz verwirft, besser, als es glaubt? (evaluations/PREREG_route_discovery.md) | Aufruf 1, docs 2, evaluations 2 | 2026-12-25 |
| `tools/probes/row_preference_probe.py` | Musterreihen-Praeferenz-Sonde (Auftrag 2026-08-23): prueft die Nutzer- | Regeln 2, docs 2, evaluations 2 | 2026-09-21 |
| `tools/probes/search_prior_divergence_map.py` | tools/probes/search_prior_divergence_map.py -- Kartierung der Diskrepanz Suchziel gegen | Aufruf 1, docs 1, evaluations 3 | 2026-12-22 |
| `tools/probes/selfplay_bitcheck.py` | Bitgleich-Vergleich zweier Self-Play-Laeufe derselben Klasse (gleiche Seeds), etwa vor und nach einem Wheel-Wechsel. | Aufruf 1, docs 1, evaluations 21 | 2026-12-21 |
| `tools/probes/selfplay_cost_profile.py` | Self-Play-Kostenprofil @400: s je Partie und Aufteilung nach Kostenposten. | Aufruf 3, docs 2, evaluations 8 | 2026-12-28 |
| `tools/probes/selfplay_move_rule_probe.py` | Zugwahl im Self-Play: wie oft waehlen drei Regeln nach DERSELBEN Suche verschiedene Zuege, und welcher ist besser? | Aufruf 2, docs 1, evaluations 2 | 2026-12-30 |
| `tools/probes/sims_information_check.py` | Information oder Rauschen: bringt die doppelte Sims-Zahl einen BESSEREN Wurzelwert? | Aufruf 1, Regeln 1, evaluations 6 | 2026-12-05 |
| `tools/probes/swarm_move_agreement.py` | Zugvergleich Schwarm-Suche gegen Erzeuger-Suche auf denselben Stellungen. | Aufruf 2, Kommentar 1, Regeln 1, docs 1, evaluations 6 | 2026-12-05 |
| `tools/probes/target_audit.py` | Netz-Audit, Pruefung (3) "Zielpruefungen Z1-Z3" (PREREG_entity_search_generations.md, Abschnitt | Aufruf 1, docs 3, evaluations 4 | 2026-12-30 |
| `tools/probes/tiling_choice_exploration.py` | F4: sind nicht gewaehlte Tiling-Abschluesse besser, als das Netz glaubt? (evaluations/PREREG_tiling_choice_exploration.md) | Aufruf 1, docs 2, evaluations 1 | 2026-12-25 |
| `tools/probes/value_head_buildup.py` | tools/probes/value_head_buildup.py -- unterschaetzt der Wertkopf gut vorbereitete Bretter am | Aufruf 1, evaluations 3 | 2026-12-25 |
| `tools/probes/value_residual_report.py` | tools/probes/value_residual_report.py -- Residuen-Report des Wertkopfs (Netz-Audit, | Aufruf 3, docs 3, evaluations 23 | 2026-12-24 |
| `tools/probes/value_tower_move_divergence.py` | tools/probes/value_tower_move_divergence.py -- K8a Zugabweichung zweier Wert-Tuerme. | Aufruf 2, Regeln 1, docs 6, evaluations 34 | 2026-12-20 |
| `tools/r4_value_calibration.py` | Mosaic-AI -- Runde-4-Ende-Value-Kalibrierung gegen exakte Ground Truth | Aufruf 1, docs 4, evaluations 7 | 2026-10-02 |
| `tools/r5_value_calibration.py` | Mosaic-AI -- Runde-5-Value-/Punkte-Kopf-Kalibrierung gegen exakte Ground Truth | Aufruf 1, Kommentar 1, docs 5, evaluations 10 | 2026-11-30 |
| `tools/recipe_config.py` | Rezeptdateien fuer Werkzeuge mit vielen Flags -- EIN gemeinsamer Helfer. | Aufruf 4, Kommentar 1, docs 2, evaluations 3 | 2026-12-28 |
| `tools/round_block_forms.py` | Form der A1-Rundenbloecke (evaluations/PREREG_entity_shared_base_towers.md par.9, par.10): | Aufruf 5, Kommentar 1, docs 4, evaluations 260 | 2026-12-28 |
| `tools/round_seam_metric.py` | tools/round_seam_metric.py -- Naht an der Rundengrenze, berichtigte Form gegen das Endergebnis | Aufruf 2, evaluations 1 | 2026-12-02 |
| `tools/runtime_block.py` | tools/runtime_block.py -- der `laufzeit`-Pflichtblock fuer Mess-Artefakte. | Aufruf 1, Kommentar 1, docs 1, evaluations 2 | 2026-09-21 |
| `tools/set_champion.py` | tools/set_champion.py -- setzt den amtierenden Champion fuer das Server- | Aufruf 3, Kommentar 1, Regeln 1, docs 4, evaluations 2 | 2026-12-27 |
| `tools/set_recipe_val_pool.py` | Traegt MOSAIC_VAL_POOL (Regex genau der Dateien einer Val-Liste) ins env eines Trainingsrezepts ein. | Aufruf 2, evaluations 1 | 2026-12-23 |
| `tools/snapshot_models.ps1` | (kein Kopfkommentar) | Aufruf 1, docs 3 | 2026-08-31 |
| `tools/spec_add_field.py` | Ein Pflichtfeld in lebende Spec-Dateien nachziehen (models/*.spec.json). | Aufruf 3, Kommentar 1, docs 1, evaluations 5 | 2026-12-28 |
| `tools/stamp_cache_key.py` | Praegt einem VORHANDENEN Trainings-Cache seinen Fenster-Schluessel auf | Aufruf 3, Kommentar 1, docs 3 | 2026-12-22 |
| `tools/stats_exact.py` | tools/stats_exact.py -- exakte Tests ohne scipy, EINE Bauform. | Aufruf 1, evaluations 1 | 2026-09-21 |
| `tools/tests/net_test_helpers.py` | Gemeinsame Test-Helfer: Mini-Netz (gemeinsames Entity-Netz, CPU, ohne Daten) und ein echter | Aufruf 1, evaluations 1 | 2026-12-28 |
| `tools/tests/source_parser.py` | Hilfsmodul der Rezept-Tests: den argparse-Parser eines Werkzeugs aus | Aufruf 2, Regeln 1, docs 2 | 2026-09-27 |
| `tools/tests/test_action_id_mirror.py` | Waechter gegen stille Aktions-ID-Kollisionen: Python-Spiegel gegen Rust. | Aufruf 1, Kommentar 1, docs 1, evaluations 2 | 2026-12-20 |
| `tools/tests/test_cache_key_feature_formula_version.py` | Waechter: die Merkmals-FORMEL und die Merkmals-QUELLE stehen in BEIDEN | Aufruf 1, docs 1, evaluations 1 | 2026-12-28 |
| `tools/tests/test_cache_key_knobs_are_env_coupled.py` | Waechter: jeder DATENWIRKSAME Knopf des Fenster-Schluessels muss aus der | Aufruf 2, docs 1, evaluations 1 | 2026-12-28 |
| `tools/tests/test_cache_key_path_form.py` | Waechter: die PFADFORM der Dateiliste im Fenster-Schluessel muss bei | Aufruf 1, Kommentar 1, docs 2 | 2026-12-22 |
| `tools/tests/test_chip_memory_cache_keys.py` | Flachvektor-Knopf (Ast C Chip-Gedaechtnis) in BEIDEN Cache-Schluesseln, Default unberuehrt. | Aufruf 2, evaluations 1 | 2026-12-28 |
| `tools/tests/test_chip_memory_features.py` | Ast C (Chip-Gedaechtnis), Python-Seite: Spiegel, Knopf, Schaltstelle, Paritaet. | Aufruf 2, Kommentar 1, docs 1, evaluations 1 | 2026-12-28 |
| `tools/tests/test_chip_policy_target.py` | S3 des Netz-Tilings, Python-Teil (`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7). | Aufruf 1, Kommentar 1 | 2026-12-22 |
| `tools/tests/test_chip_stage_features.py` | S3 des Netz-Tilings: Eingangsblock "offene Chip-Stufe" und bedingtes Lernziel | Aufruf 1, Kommentar 1, evaluations 1 | 2026-12-28 |
| `tools/tests/test_correct_corpus_k1_k2.py` | Abnahmen fuer tools/correct_corpus_k1_k2.py (PREREG_entity_search_generations.md par.6). | Aufruf 1, docs 1, evaluations 1 | 2026-11-30 |
| `tools/tests/test_entity_role_ablation_probe.py` | Synthetische Tests der rollenbezogenen Auslastungssonde (tools/probes/entity_role_ablation_probe.py). | Aufruf 1, docs 2 | 2026-12-20 |
| `tools/tests/test_entity_row_info.py` | Schritt B (PREREG_entity_net_tiling.md par.4i-h-8): Reihen-Info auf dem Zell-Token, | Aufruf 1, Kommentar 1 | 2026-12-28 |
| `tools/tests/test_lr_start_fraction.py` | g3-b10 (PREREG_entity_g3_window.md par.15.2/15.3/15.5 Nr. 6): `--lr-schedule-start-epoch` mit Bruchteil. | Aufruf 1, evaluations 1 | 2026-12-20 |
| `tools/tests/test_margin_booked_features.py` | Offene Rundenabrechnung in den verbuchten Stand (par.6c), Python-Seite. | Aufruf 1, Kommentar 1, docs 1 | 2026-12-28 |
| `tools/tests/test_paired_gating_resume.py` | Zwischenstand je Block und `--resume` in `tools/paired_gating.py` | Aufruf 1, Kommentar 1, docs 2 | 2026-12-20 |
| `tools/tests/test_param_head_shared.py` | g3-b09 (evaluations/PREREG_entity_g3_window.md par.15): parametrischer Wert-HAUPTkopf (`logistic`) | Aufruf 1 | 2026-12-21 |
| `tools/tests/test_policy_mask_fallback.py` | Code-Review 2026-09-26 #16: ein Record mit `fallback_random_action: true` | Aufruf 1 | 2026-12-20 |
| `tools/tests/test_recipe_config.py` | Rezeptdatei-Helfer `tools/recipe_config.py` (Regel "Rezeptdatei statt langer | Aufruf 3, docs 1 | 2026-12-20 |
| `tools/tests/test_retired_towers.py` | Waechter fuer das zurueckgebaute Tuerme-Netz (E3, 2026-12-20, `engine/py/retired_towers.py`): | Aufruf 1, Kommentar 1, docs 1 | 2026-12-22 |
| `tools/tests/test_round_dist_convolved.py` | g2-b87, Zielquelle `d` (evaluations/PREREG_entity_round_result_heads.md par.11; | Aufruf 1 | 2026-12-20 |
| `tools/tests/test_selfplay_manifest_flags.py` | Jedes argparse-Flag von self_play.py mit Verhaltenswirkung landet im Lauf-Manifest. | Aufruf 1, evaluations 1 | 2026-12-28 |
| `tools/tests/test_sims_information_check.py` | Tests fuer tools/probes/sims_information_check.py auf synthetischen Records. | Aufruf 1 | 2026-12-20 |
| `tools/tests/test_spec_env.py` | Waechter fuer die EINE Spec-Feld-Abbildung (Durchsicht 2026-09-21, par.8h Fund 6). | Aufruf 1, evaluations 1 | 2026-12-28 |
| `tools/tests/test_tiling_cell_policy.py` | S1 des Netz-Tilings, Python-Teil (`evaluations/PREREG_entity_net_tiling.md` par.4i-b, P2). | Aufruf 1, Kommentar 1 | 2026-12-30 |
| `tools/tests/test_tiling_module_core.py` | Kern des zurueckgebauten Arms D3 (`engine/py/tiling_module.py`, E7 2026-12-21): Index-Tabelle der 92 | Aufruf 1, docs 1 | 2026-12-21 |
| `tools/tests/test_towers_value_arms.py` | Bausteine, die nach dem Schliessen des Tuerme-Arms (evaluations/PREREG_entity_shared_base_towers.md | Aufruf 1, docs 3, evaluations 2 | 2026-12-28 |
| `tools/tests/test_train_manifest_flags.py` | Jedes argparse-Flag von train.py mit Verhaltenswirkung landet im Manifest (`_cli_args`). | Aufruf 1, Kommentar 1, docs 2, evaluations 3 | 2026-12-28 |
| `tools/tests/test_window_cache_key_planes_ablation.py` | Der Fenster-Cache-Schluessel muss den Ablations-Schalter kennen. | Aufruf 1, docs 1, evaluations 3 | 2026-12-30 |
| `tools/verify_backup.ps1` | (kein Kopfkommentar) | Aufruf 1, Regeln 1, docs 4 | 2026-09-09 |
| `tools/verify_frozen_heuristic.py` | Prueft ein eingefrorenes Heuristik-Artefakt gegen seine Golden Probe. | Aufruf 2, Kommentar 3, Regeln 1, docs 2, evaluations 13 | 2026-11-30 |
| `tools/window_train_split.py` | tools/window_train_split.py -- den Train/Val-Split von train.py VORAB | Aufruf 6, Kommentar 1, docs 4, evaluations 11 | 2026-12-22 |

## DOCUMENTED (79)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/arena_trends.py` | Mosaic-AI — Arena-Trend-Log (Task #92, 2026-07-24, Nutzer-Anstoss). | docs 2, evaluations 1 | 2026-07-24 |
| `tools/chains/entity_g4_cache_watch.ps1` | g4: Datei-Cache-Bloecke mitlaufend zur Erzeugung bauen (PREREG_entity_g4_experiment_plan.md par.11d) | Kommentar 1, docs 2, evaluations 2 | 2026-12-22 |
| `tools/chains/entity_g4_lambda_sweep.ps1` | lambda-Sweep g4 auf der zweiten Maschine (evaluations/PREREG_entity_g4_lambda_sweep.md par.7, Zusatzpunkt b21 par.9): ruft je Zelle und Seed die | docs 4, evaluations 3 | 2026-12-28 |
| `tools/chains/entity_g4_wheel_bitcheck.ps1` | Bitgleich-Vergleich der g4-Erzeugungsform nach dem Wheel-Wechsel a1f56b5e -> f62b34ef (Tuerme-Rueckbau der Test-Review- | docs 3, evaluations 2 | 2026-12-22 |
| `tools/chains/entity_g5_preview.ps1` | Vorab-Messungen g5 auf der Hauptmaschine (evaluations/PREREG_entity_g5_plan.md par.8; Skill mosaic-generation-turnover | docs 1, evaluations 1 | 2026-12-28 |
| `tools/chains/level_nosearch_arena.ps1` | Schwierigkeitsstufen: Kanten zwischen Gegnern OHNE Suche (evaluations/PREREG_difficulty_levels.md par.15; Nutzer 2026-12-26). | docs 1, evaluations 1 | 2026-12-27 |
| `tools/chains/selfplay_thread_scaling.ps1` | Thread-Skalierung der Entity-Erzeugung (evaluations/PREREG_entity_generation_cost.md par.15, Hebel 10 vorab). | docs 3, evaluations 1 | 2026-12-22 |
| `tools/chance_node_pretest.py` | tools/chance_node_pretest.py -- Billiger Vortest zur Stochastic-MuZero- | docs 3, evaluations 2 | 2026-09-21 |
| `tools/game_log_report.py` | tools/game_log_report.py -- die MARKDOWN-DARSTELLUNG einer Partie-Analyse. | Kommentar 1, docs 2, evaluations 3 | 2026-10-08 |
| `tools/generate_tools_index.py` | Erzeugt `docs/tools_index.md`: was liegt in tools/, wozu, und wird es benutzt? | docs 2, evaluations 2 | 2026-09-09 |
| `tools/gumbel_scale_calibration.py` | tools/gumbel_scale_calibration.py -- Task #18, Schritt 1: ist GUMBEL_C_SCALE | Kommentar 1, docs 3, evaluations 9 | 2026-12-17 |
| `tools/mosaic_backup_credential.ps1` | (kein Kopfkommentar) | docs 1 | 2026-08-31 |
| `tools/platt_fit_dump.py` | tools/platt_fit_dump.py -- Platt-Fit (A, B) fuer die Anzeige-Kalibrierung aus einem | Kommentar 1, docs 1, evaluations 1 | 2026-12-17 |
| `tools/probes/arena_game_log_mechanisms.py` | Lesende Auswertung von Arena-Partielogs: wo bleiben Punkte liegen? Kein Engine-Aufruf. | docs 3 | 2026-12-20 |
| `tools/probes/arena_start_stone_and_floor_anatomy.py` | Zweite Lesung: Startstein-Wert und Anatomie der Strafleisten-Steine. Nur Logs. | docs 3 | 2026-12-20 |
| `tools/probes/averaged_target_gap.py` | Abstand des rohen Netzes zum EINZELNEN gegen das GEMITTELTE Suchziel | docs 1, evaluations 2 | 2026-12-22 |
| `tools/probes/corpus_column_outcome_symmetry_probe.py` | PREREG_heuristic_v2_long_rows.md par.3b.4, Stufe 0 -- Symmetrie-Pruefung. | docs 3, evaluations 3 | 2026-08-28 |
| `tools/probes/corpus_completeness_check.py` | Vollstaendigkeit und Dubletten eines Self-Play-Korpus, Partie fuer Partie. | docs 2, evaluations 1 | 2026-12-23 |
| `tools/probes/corpus_s0_chip_target_count.py` | Zaehlt je Korpus-Klasse die Tiling-Waehler (`tiling_choice.chooser`) und die daraus ableitbaren Chip-Policy-Ziele | docs 1, evaluations 2 | 2026-12-19 |
| `tools/probes/correct_corpus_k1_k2_check.py` | Abnahme (b) der K1/K2-Korpuskorrektur (tools/correct_corpus_k1_k2.py) auf echten Dateien. | docs 2 | 2026-11-30 |
| `tools/probes/deviate_side_margin_probe.py` | Margin der abweichenden Seite in Weg-C-Partien. | docs 1, evaluations 2 | 2026-12-03 |
| `tools/probes/deviation_cost_distribution.py` | Diag-2: Verteilung der Abweichkosten von Weg C. | docs 2, evaluations 1 | 2026-12-20 |
| `tools/probes/deviation_dose_count.py` | tools/probes/deviation_dose_count.py -- wie viel Material liegt HINTER einer Abweichung? | docs 1, evaluations 3 | 2026-12-23 |
| `tools/probes/entity_row_info_parity.py` | Paritaet der Reihen-Info am Zell-Token (Schritt B, PREREG_entity_net_tiling.md par.4i-h-8) auf echten | Kommentar 1, docs 1, evaluations 1 | 2026-12-18 |
| `tools/probes/factory_permutation_probe.py` | Reagiert das Netz auf die Nummer der kleinen Fabriken? (`evaluations/PREREG_factory_permutation_augmentation.md` par.4) | docs 1, evaluations 1 | 2026-12-30 |
| `tools/probes/floor_choice_twin_probe.py` | Zwillings-Ausspielung: war ein gewaehlter Strafzug in Runde 5 schlechter als der straffreie Zug? | docs 4, evaluations 1 | 2026-12-28 |
| `tools/probes/forced_floor_origin_probe.py` | Wo entsteht die Zwangslage hinter den erzwungenen Strafleisten-Zuegen einer geloggten Arena? | docs 1, evaluations 1 | 2026-12-28 |
| `tools/probes/generator_repro_probe.py` | Reproduziert der heutige Build den v22-Korpus-Erzeuger? (Nutzer-Auftrag 2026-08-26) | docs 1, evaluations 5 | 2026-12-19 |
| `tools/probes/native_bit_snapshot.py` | Bit-Schnappschuss der nativen Entity-Inferenz ueber das installierte Wheel (vor/nach einem Umbau). | docs 2, evaluations 1 | 2026-12-05 |
| `tools/probes/node_sims_from_arena.py` | Sims je Knotenart aus einem Arena-Artefakt (PREREG_entity_search_generations.md par.4d, Arm R2). | docs 1, evaluations 2 | 2026-12-01 |
| `tools/probes/policy_certainty_noise_precheck.py` | Vorpruefung zu g4 T4 (PREREG_entity_g4_experiment_plan.md par.7 Nr. 7): trifft das Gewicht der | docs 1, evaluations 2 | 2026-12-20 |
| `tools/probes/position_probe_common.py` | Gemeinsame Bausteine der Stellungs-Sonden (`foreign_position_baseline.py`). | docs 1, evaluations 2 | 2026-12-28 |
| `tools/probes/round5_tiling_choice_regret.py` | Vorpruefung Tiling-Wahl in Runde 5 gegen den wahren Endstand | Kommentar 2, docs 2, evaluations 1 | 2026-12-20 |
| `tools/probes/triangle_hull_coverage_probe.py` | PREREG_heuristic_v2_long_rows.md par.3b.8 Stufe D -- Huellen-Deckung. | docs 1, evaluations 3 | 2026-09-21 |
| `tools/probes/wegc_forced_site_count.py` | tools/probes/wegc_forced_site_count.py -- erzwungene Weg-C-Stellen im ganzen Korpus zaehlen. | docs 1, evaluations 4 | 2026-12-22 |
| `tools/r4b_zone_probe.py` | tools/r4b_zone_probe.py -- Endspiel-Zonen-URSACHENANALYSE (v20-Aera-Task, | docs 4, evaluations 6 | 2026-10-02 |
| `tools/relabel_drafts_with_net.py` | PREREG_reanalyze_label_depth.md par.A4 -- Reanalyze im engeren Sinn: die | docs 3, evaluations 3 | 2026-09-03 |
| `tools/rename_model_version.py` | Ein trainiertes Modell nachtraeglich auf einen neuen Versionsnamen umbenennen | docs 1 | 2026-12-02 |
| `tools/scoring_tile_sensitivity.py` | Mosaic-AI -- Wertungsplatten-Diagnose, Teil 3: Policy-/Value-Sensitivitaet | Kommentar 1, docs 2, evaluations 2 | 2026-09-21 |
| `tools/search_trace_export.py` | Such-Trace je Zug einer geloggten Partie exportieren, fuer docs/entity_search_walkthrough.html. | docs 2 | 2026-12-18 |
| `tools/tests/test_analyze_game_log_moon_nodes.py` | Mondreihenfolge eines Netz-Steinzugs aus den `choose_moon_top`-Zeilen | docs 1, evaluations 1 | 2026-12-20 |
| `tools/tests/test_asymmetric_policy_masks.py` | Policy-Masken des asymmetrischen Self-Plays in der Bauschleife (Bauplan 7, Tests 8.3). | docs 1 | 2026-12-28 |
| `tools/tests/test_audit_flat_columns.py` | Spaltenzuordnung der Audit-Sonden bei Eingaengen ohne Loeser-Werte und mit Zwischenstufen-Block (g4, Breite 1127). | docs 1 | 2026-12-23 |
| `tools/tests/test_block_key_file_size.py` | Code-Review #23b: die Dateigroesse steht im Block-Schluessel (file_cache_key.per_file_cache_key). | docs 1 | 2026-12-22 |
| `tools/tests/test_build_row_masks.py` | `tools/build_row_masks.py` (PREREG_entity_deviation_excursion_benefit.md par.10.6): Fensterregel, | docs 1 | 2026-12-25 |
| `tools/tests/test_cache_doctor.py` | Waechter fuer `tools/cache_doctor.py` -- die fuenf Defekte der Abnahme vom | docs 2 | 2026-12-20 |
| `tools/tests/test_cache_overwrite_guard.py` | Der Ueberschreib-Schutz in `build_cache_parallel.merge` (2026-09-16). | docs 1 | 2026-12-20 |
| `tools/tests/test_champion_gui_spec.py` | Waechter fuer `champion_gui_spec.py` (Promotion g3-b18s2): Spec-Fundort mit Export-Endung, | Kommentar 1 | 2026-12-28 |
| `tools/tests/test_corpus_completeness_check.py` | Vollstaendigkeitspruefung: abgeschnittene Partie, Inhalts-Dublette unter anderer game_id. | docs 1 | 2026-12-23 |
| `tools/tests/test_elo_tracker_convergence.py` | Der Elo-Fit laeuft bis zur Konvergenz, nicht fest 500 Iterationen (Nutzer-Auftrag 2026-12-11). | docs 1 | 2026-12-11 |
| `tools/tests/test_entity_capacity_probe.py` | Synthetische Tests der Auslastungssonde (tools/probes/entity_capacity_probe.py), CPU, winzige Tensoren. | docs 1, evaluations 1 | 2026-12-04 |
| `tools/tests/test_export_partial_load.py` | Code-Review 2026-09-26 #18: der ONNX-Export bricht ab, wenn der Checkpoint | docs 1 | 2026-12-20 |
| `tools/tests/test_ladder_identity_fallback.py` | Namensaufloesung KI-Modell -> Elo-Leiter (Nutzer-Meldung 2026-09-09: das | Kommentar 1 | 2026-12-29 |
| `tools/tests/test_line_completion_probe.py` | Test der reinen Bausteine von tools/probes/line_completion_probe.py an von Hand nachrechenbaren | Kommentar 1 | 2026-12-24 |
| `tools/tests/test_line_points_probe.py` | Test der reinen Bausteine von tools/probes/line_points_probe.py an von Hand nachrechenbaren Faellen. | Kommentar 1, evaluations 1 | 2026-12-24 |
| `tools/tests/test_margin_dist_head.py` | Ast M, Stufen M0/M1: Margin-Verteilungs-Kopf (evaluations/PREREG_entity_search_generations.md | Kommentar 1 | 2026-12-30 |
| `tools/tests/test_name_path_cache_key_guard.py` | Waechter: auch der NAMENSPFAD des Fenster-Caches prueft Name gegen Inhalt. | docs 2 | 2026-12-30 |
| `tools/tests/test_paired_gating_recipe.py` | Rezeptdatei in `tools/paired_gating.py` (Klasse = Lauf; docs/working_rules.md | Kommentar 1 | 2026-12-20 |
| `tools/tests/test_pending_stage_features.py` | g4: Zwischenstufen-Block (pending stage, 299 Werte), Python-Seite. | Kommentar 1, docs 1, evaluations 1 | 2026-12-28 |
| `tools/tests/test_position_probes.py` | Synthetische Tests der Stellungs-Sonden (position_probe_common, | docs 1, evaluations 2 | 2026-12-28 |
| `tools/tests/test_pre_push_logtext.py` | Code-Review 2026-09-26 #19: die Logtext-Herabstufung im pre-push-Haken | Kommentar 1 | 2026-12-20 |
| `tools/tests/test_probe_val_data.py` | Reine Rechenfunktionen der Sondenhilfen `tools/probes/probe_val_data.py` (aus der Treue-Sonde des | docs 2 | 2026-12-21 |
| `tools/tests/test_replayer_skips_diagnostic_lines.py` | Diagnosezeilen im Partie-Log brechen den Replayer nicht mehr. | docs 1 | 2026-12-20 |
| `tools/tests/test_review2_measurement_chain.py` | Code-Review 2 (2026-10-02), Paket Messkette: Befunde 1, 3 und 4. | docs 1 | 2026-10-06 |
| `tools/tests/test_round_block_forms.py` | Form der A1-Rundenbloecke: Bestandspfad bitgleich (tools/round_block_forms.py, | Kommentar 1, evaluations 1 | 2026-12-20 |
| `tools/tests/test_round_block_probe.py` | A1-Sonde auf eingefrorenem Rumpf (tools/probes/round_block_probe.py, | Kommentar 1, evaluations 1 | 2026-12-20 |
| `tools/tests/test_route_chain_discovery.py` | Reine Funktionen von tools/probes/route_chain_discovery.py (evaluations/PREREG_route_discovery.md). | docs 1 | 2026-12-26 |
| `tools/tests/test_route_discovery.py` | Reine Funktionen von tools/probes/route_discovery.py (evaluations/PREREG_route_discovery.md). | docs 1 | 2026-12-25 |
| `tools/tests/test_row_mask.py` | Zeilenmaske `engine/py/row_mask.py` (PREREG_entity_deviation_excursion_benefit.md par.10.6): | docs 1 | 2026-12-30 |
| `tools/tests/test_search_prior_divergence_map.py` | Tests fuer tools/probes/search_prior_divergence_map.py an Handbeispielen. | Kommentar 1, evaluations 1 | 2026-12-22 |
| `tools/tests/test_server_edge_cases.py` | Code-Review 2 (2026-10-02), Paket Server: Randfaelle der HTTP-Schicht. | Kommentar 3, docs 1, evaluations 1 | 2026-12-29 |
| `tools/tests/test_target_audit.py` | Tests fuer die reine Logik von tools/probes/target_audit.py (synthetische Policy-Vektoren und | Kommentar 1, docs 1 | 2026-12-30 |
| `tools/tests/test_tiling_choice_exploration.py` | Reine Funktionen von tools/probes/tiling_choice_exploration.py (evaluations/PREREG_tiling_choice_exploration.md). | docs 1 | 2026-12-23 |
| `tools/tests/test_train_recipe.py` | Rezeptdatei in `train.py` (Klasse = Trainings-Arm; docs/working_rules.md | docs 2 | 2026-12-28 |
| `tools/tests/test_unrated_reason.py` | Grund der Ungewertetheit im Historien-Eintrag (Nutzer-Meldung 2026-09-09: | Kommentar 1 | 2026-09-09 |
| `tools/tests/test_value_head_buildup.py` | Test der reinen Bausteine von tools/probes/value_head_buildup.py an kleinen, von Hand | Kommentar 1 | 2026-12-24 |
| `tools/tests/test_value_residual_report.py` | Residuen-Report des Wertkopfs (tools/probes/value_residual_report.py, Netz-Audit Pruefung (2), | Kommentar 1, docs 1 | 2026-12-20 |
| `tools/tests/test_value_tower_move_divergence.py` | Tests fuer tools/probes/value_tower_move_divergence.py ohne Engine. | Kommentar 1 | 2026-12-20 |
| `tools/tests/test_window_key_covers_data_knobs.py` | Jeder Knopf, der die ZIELE oder EINGABEN im Cache veraendert, steht im | docs 1, evaluations 2 | 2026-12-30 |

## CHRONICLE (32)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/build_window_entity_g4.py` | tools/build_window_entity_g4.py -- Fensterlisten des g4-Trainings bauen. | evaluations 1 | 2026-12-25 |
| `tools/build_window_entity_g5.py` | tools/build_window_entity_g5.py -- Altbestand des g5-Fensters auswaehlen und als Liste schreiben. | evaluations 1 | 2026-12-28 |
| `tools/probes/f16_weight_rounding.py` | Wie stark aendern halb so grosse Gewichte (f16) die Ausgaben eines Entity-Netzes? | evaluations 1 | 2026-12-28 |
| `tools/probes/g2_probe_chunk_check.py` | Pruefung des Probe-Chunks vor der g2-Erzeugung (PREREG_entity_search_generations.md par.6c Nr. 5, | evaluations 1 | 2026-12-02 |
| `tools/probes/g4_probe_chunk_check.py` | Pruefung des Probe-Chunks vor der g4-Erzeugung (PREREG_entity_g4_experiment_plan.md par.11d Nr. 6). | evaluations 6 | 2026-12-20 |
| `tools/probes/generation_probe_report.py` | Auswertung der Erzeugungs-Sonde E/Z/S (PREREG_entity_g4_experiment_plan.md par.4b). | evaluations 2 | 2026-12-14 |
| `tools/probes/gpu_batch_throughput_entity.py` | Wie viele Stellungen je Sekunde rechnet die Grafikkarte mit einem Entity-Netz, je nach Buendelgroesse? | evaluations 1 | 2026-12-29 |
| `tools/probes/move_rule_corpus_compare.py` | Vergleicht zwei Saetze Self-Play-Partien, die sich nur in der Zugwahl unterscheiden (PREREG_selfplay_move_rule.md par.8). | evaluations 1 | 2026-12-30 |
| `tools/probes/points_target_bootstrap_share.py` | Wie viel vom Ziel des Kopfs `points` ist der Rundenend-Bootstrap `bootstrap_value`? | evaluations 1 | 2026-12-28 |
| `tools/probes/wheel_ab_wallclock.py` | Zwei Engine-Wheels gegeneinander: gleiche Partien? Und wie viel Wanduhr je Partie? | evaluations 1 | 2026-12-29 |
| `tools/tests/test_analyze_game_log_pass.py` | Pass als eigene Log-Zeile (Nutzer 2026-09-07; PREREG_action_id_logging.md S2, Luecke 1 | evaluations 1 | 2026-12-20 |
| `tools/tests/test_build_line_parts.py` | `tools/build_line_parts.py` (PREREG_entity_line_parts_value_head.md par.3): Ziele je Datei ueber | evaluations 1 | 2026-12-24 |
| `tools/tests/test_build_window_entity_g4.py` | Fensterbauer g4: Reihenfolge ueber einen fortgesetzten Lauf, Ueberhang und Luecke (ohne Korpusdateien). | evaluations 1 | 2026-12-25 |
| `tools/tests/test_claude_play_board_hints.py` | Die Brett-Hilfen von `tools/claude_play.py` an nachgebauten Stellungen. | evaluations 1 | 2026-12-24 |
| `tools/tests/test_difficulty_levels.py` | Waechter fuer die Schwierigkeitsstufen (`difficulty_levels.py`, PREREG_difficulty_levels.md par.22): Tabelle, | evaluations 1 | 2026-12-29 |
| `tools/tests/test_elo_tracker_units.py` | Block-Bootstrap und Frueh-Stopp-Markierung im Elo-Tracker (2026-09-12). | evaluations 1 | 2026-12-20 |
| `tools/tests/test_entity_net.py` | MosaicEntityNet (PREREG_entity_attention_architecture.md, Arm `fs_entity`). | evaluations 1 | 2026-12-28 |
| `tools/tests/test_factory_permutation.py` | Vertauschen der kleinen Fabriken im Training (`engine/py/factory_permutation.py`, Prereg par.3 Pflichttests 1 und 2). | evaluations 1 | 2026-12-30 |
| `tools/tests/test_factory_permutation_probe.py` | (kein Kopfkommentar) | evaluations 1 | 2026-12-30 |
| `tools/tests/test_frozen_referee_seating.py` | Wer beginnt in den Partien des Referees gegen eingefrorene Artefakte (`frozen_referee_match.seating`). | evaluations 1 | 2026-12-26 |
| `tools/tests/test_g2_record_fields_tolerated.py` | Waechter: die g2-Record-Felder aendern am Fenster-Cache nichts. | evaluations 3 | 2026-12-20 |
| `tools/tests/test_line_parts.py` | Linien-Teile im Hauptkopf `engine/py/line_parts.py` (PREREG_entity_line_parts_value_head.md par.3): | evaluations 1 | 2026-12-24 |
| `tools/tests/test_no_raw_corpus_readers.py` | Waechter: Korpusdateien werden ueber `corpus_io` gelesen, nicht roh. | evaluations 1 | 2026-12-21 |
| `tools/tests/test_round_seam_metric.py` | Naht an der Rundengrenze (tools/round_seam_metric.py, PREREG_entity_value_target.md par.4k, | evaluations 1 | 2026-12-20 |
| `tools/tests/test_runtime_block_fields.py` | Waechter: jeder `laufzeit`-Block traegt seine vier Pflichtfelder. | evaluations 1 | 2026-09-21 |
| `tools/tests/test_self_play_recipe.py` | Rezeptdatei in `self_play.py` (STATUS Fahrplan 3e, docs/working_rules.md | evaluations 1 | 2026-12-28 |
| `tools/tests/test_selfplay_followup_timeout.py` | Not-Deckel des Chunks: Formel ohne feste Klammer, waechst mit Folgepartien (Blatt-Stichprobe). | evaluations 1 | 2026-12-28 |
| `tools/tests/test_spec_add_field.py` | tools/spec_add_field.py: Feld landet vor 'heuristik_variante', wird nie ueberschrieben, --check schreibt nicht. | evaluations 1 | 2026-12-20 |
| `tools/tests/test_stats_exact.py` | Waechter fuer den EINEN exakten Binomialtest (Durchsicht 2026-09-21, par.8h Punkt 4). | evaluations 1 | 2026-12-20 |
| `tools/tests/test_upward_tolerant_divergence.py` | Waechter fuer den aufwaerts-toleranten Record-Vergleich (Nutzer-Entscheid 2026-09-13). | evaluations 2 | 2026-12-20 |
| `tools/tests/test_value_target_lambda_by_round.py` | lambda je Runde (PREREG_entity_search_generations.md par.4e). | evaluations 1 | 2026-12-01 |
| `tools/tests/test_widen_flat_input_weight.py` | Warmstart-Verbreiterung der ersten Flach-Schicht (`train.widen_flat_input_weight`). | evaluations 1 | 2026-12-20 |

## UNNAMED (41)

| Datei | Zweck | Genannt von | Letzter Commit |
| --- | --- | --- | --- |
| `tools/arena_progress.py` | Knappe Fortschrittszeile je Block fuer `frozen_referee_match` (Nutzer 2026-12-19: Werte, die sich je Block nicht | niemand | 2026-12-20 |
| `tools/tests/test_anchor_player.py` | Waechter fuer `anchor_player.py`: Stufe 1 spielt eine ganze Partie mit dem eingefrorenen Anker in der lebenden Engine. | niemand | 2026-12-29 |
| `tools/tests/test_arena_incomplete_games.py` | Waechter fuer Code-Review 2026-10-02 Befund 20: `tools/arena.py` wertet keine | niemand | 2026-12-28 |
| `tools/tests/test_block_stats.py` | Waechter fuer die EINE Blockmittel-Regel (Durchsicht 2026-09-21, par.8h Fund 3). | niemand | 2026-12-28 |
| `tools/tests/test_bootstrap_cache_keys.py` | Bootstrap-Knoepfe in BEIDEN Cache-Schluesseln (PREREG_v35_window.md par.14/par.19.4). | niemand | 2026-12-30 |
| `tools/tests/test_build_window_entity_g5.py` | Altbestand des g5-Fensters: Reihenfolge, Val-Ausschluss, fehlende Dateien (ohne Korpusdateien). | niemand | 2026-12-28 |
| `tools/tests/test_chip_usage_from_arena.py` | Test fuer tools/probes/chip_usage_from_arena.py gegen ECHTE Logzeilen. | niemand | 2026-12-20 |
| `tools/tests/test_chip_world_flip_probe.py` | Auswertung der Plaettchen-Vorpruefung (`tools/probes/chip_world_flip_probe.py`), ohne Suche. | niemand | 2026-12-30 |
| `tools/tests/test_claude_play_moon_source.py` | K11 (PREREG_entity_search_generations.md par.3, Nachtrag Regel-Abgleich). | niemand | 2026-12-01 |
| `tools/tests/test_coded_states.py` | Gepackte Eingaben (engine/py/coded_states.py): jeder Zugriff liefert die Bitmuster des dichten Tensors. | niemand | 2026-12-25 |
| `tools/tests/test_corpus_io_atomic.py` | Code-Review 2026-09-26 #23: `corpus_io.dump_records` schreibt atomar | niemand | 2026-12-20 |
| `tools/tests/test_dashboard_referee_edge.py` | Tests fuer tools/dashboard_referee_edge.py: Referee-Kanten gegen die eingefrorene Tessa im Dashboard. | niemand | 2026-12-20 |
| `tools/tests/test_early_round_extension_probe.py` | Auswertung von `tools/probes/early_round_extension_probe.py`, ohne Engine. | niemand | 2026-12-30 |
| `tools/tests/test_elo_tracker_unbeaten.py` | Code-Review 2026-09-26 #20: ein Knoten mit NUR Siegen oder NUR Niederlagen | niemand | 2026-12-20 |
| `tools/tests/test_epoch_tradeoff_view.py` | Terminal-Grafik Brier gegen Policy (`tools/epoch_tradeoff_view.py`). | niemand | 2026-12-20 |
| `tools/tests/test_eu_offline_metric.py` | Offline-Metrik fuer E[u] (evaluations/PREREG_entity_value_target.md par.4l, | niemand | 2026-12-20 |
| `tools/tests/test_feature_formula.py` | Formel 2 (PREREG_entity_net_tiling.md par.4i-h-11, "Bauplan Formel 2"): Python-Seite, | niemand | 2026-12-28 |
| `tools/tests/test_generate_dashboard.py` | Waechter fuer `tools/generate_dashboard.py`. | niemand | 2026-12-23 |
| `tools/tests/test_guided_game.py` | Tutorial-Spiel (guided_game.py): feste Vorgaben, Betriebsart je Runde, unterscheidbare Zuege, normale Partien frei. | niemand | 2026-12-27 |
| `tools/tests/test_input_rescale_v1.py` | g2-b13 Weg B: Skalierung der Netzeingaenge IM GRAPHEN (Python-Seite). | niemand | 2026-12-28 |
| `tools/tests/test_margin_bootstrap.py` | Margen-Bootstrap (PREREG_v35_window.md par.14): Zaehl-Hilfen, der Knopf-Leser | niemand | 2026-12-28 |
| `tools/tests/test_margin_moments_export.py` | par.5d (Form-Feld, evaluations/PREREG_entity_shared_base_towers.md): Export-Schalter der | niemand | 2026-12-20 |
| `tools/tests/test_net_search_divergence.py` | Tests fuer tools/probes/net_search_divergence.py auf synthetischen Daten. | niemand | 2026-12-20 |
| `tools/tests/test_no_solver_inputs.py` | S4-Eingangsvariante ohne Loeser-Werte, Python-Teil | niemand | 2026-12-28 |
| `tools/tests/test_paired_gating_board_calls.py` | `--board-calls {sequential,parallel}` in `tools/paired_gating.py` (2026-12-04). | niemand | 2026-12-20 |
| `tools/tests/test_paired_gating_fixed_length.py` | `--fixed-length` in `tools/paired_gating.py` (2026-10-08, | niemand | 2026-12-20 |
| `tools/tests/test_play_engine.py` | Waechter fuer `play_engine.py`: jedes mitgelieferte Netz spielt mit seiner eigenen Engine-Datei, und die kann alles, | niemand | 2026-12-29 |
| `tools/tests/test_policy_mask_revealed_fronts.py` | K2-Korpuskorrektur (PREREG_entity_search_generations.md par.3/par.6): ein | niemand | 2026-12-20 |
| `tools/tests/test_policy_width_415_to_451.py` | Policy-Breite 415 -> 451 (S1 des Netz-Tilings, `evaluations/PREREG_entity_net_tiling.md` par.4i-b, P2). | niemand | 2026-12-20 |
| `tools/tests/test_prereg_todo_line.py` | OFFEN-Zeile der Preregs: Lesen, "wartet auf Nutzer", Hygiene-Pruefung (tools/prereg_todo_line.py, Regel 9). | niemand | 2026-12-21 |
| `tools/tests/test_round5_leaf_exactness_probe.py` | Auswertung der Sonde Runde-5-Endstelle (`tools/probes/round5_leaf_exactness_probe.py`), ohne Engine. | niemand | 2026-12-30 |
| `tools/tests/test_search_player.py` | Waechter fuer `search_player.py`: der Zufall je Entscheid ist der der Engine, auch auf einer frischen Kopie. | niemand | 2026-12-29 |
| `tools/tests/test_selfplay_move_rule_probe.py` | Regeln und Auswertung der Sonde Zugwahl (`tools/probes/selfplay_move_rule_probe.py`), ohne Engine. | niemand | 2026-12-30 |
| `tools/tests/test_selfplay_seed_log.py` | Kein Chunk-Seed gelangt zweimal in den Korpus, auch nicht nach Retry, Teilrettung und Abbruch (Review 2026-12-28, M1). | niemand | 2026-12-30 |
| `tools/tests/test_silent_skip_rule.py` | Waechter fuer Regel 5 des Konventions-Linters (stille Test-Skips). | niemand | 2026-12-20 |
| `tools/tests/test_sparse_policies.py` | Duenne Policy-Ziele (engine/py/sparse_policies.py): Zugriff bitgleich zum dichten Tensor. | niemand | 2026-12-20 |
| `tools/tests/test_start_tile_replay_from_log.py` | Die Startsetzung des Replays kommt AUS DEM LOG, nicht aus der Handregel. | niemand | 2026-12-20 |
| `tools/tests/test_swarm_move_agreement.py` | Tests fuer tools/probes/swarm_move_agreement.py auf synthetischen Records. | niemand | 2026-12-20 |
| `tools/tests/test_teacher_player.py` | Der Lehrer ist immer der Meister mit doppelter Suche, unabhaengig vom Gegner der Partie (teacher_player.py). | niemand | 2026-12-27 |
| `tools/tests/test_tutorial_and_release_name.py` | Erklaervideo-Weg (Teilabrufe, fehlende Datei) und Release-Name aus dem Champion. | niemand | 2026-12-27 |
| `tools/tests/test_val_pool.py` | MOSAIC_VAL_POOL gegen val_frac (`engine/py/val_pool.py`, Review 2026-12-28, L5). | niemand | 2026-12-30 |

