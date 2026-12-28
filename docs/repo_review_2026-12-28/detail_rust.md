# Rückbau-Kandidaten Rust-Seite (Stand 2026-12-28, nur gelesen)

Umfang: engine/src, engine/examples, engine/benches, engine/tests, Cargo.toml. Nichts geändert, nichts
gebaut, nichts ausgeführt (nur Read/Grep/Glob, git log/blame/show/ls-files, wc, ls).

**Lesart der Zahlen:** Zeilenzahlen mit "ca." sind Schätzungen aus Fundstellen-Bereichen, Zahlen "wc" sind
ganze Dateien. Sie überlappen teils und sind nicht addierbar.

**Grep-Grundmenge "kein Python-Aufrufer":** *.py/*.ps1/*.js/*.sh ohne engine/ (außer engine/py),
engine/target, dist, archive, logs, evaluations, docs, models, data. Für die Bindungen in Abschnitt A.6
zusätzlich models/frozen_*/**/*.py: kein Treffer. Die ungenutzt-Aussagen beruhen auf Grep, nicht auf
Compiler-Warnungen (kein cargo).

**Eingefrorene Artefakte** (models/frozen_*) laufen auf eigenen Wheels: ein Rückbau in der Live-Engine
berührt sie nicht. Aber: Spec-Felder, die alte Spec-Dateien tragen und die die Live-Engine noch liest
(Pflichtfelder), müssen weiter angenommen werden (siehe B.0).

**In Arbeit (nicht als tot gewertet):** net_mcts.rs, search_config.rs, sim_budget.rs, net_mcts/tests.rs,
round_sims_factor.rs sind uncommitted geändert. Kandidaten, die diese Dateien berühren, erst danach.

**Schon erledigt laut docs/test_review_2026-12-19/dead_arm_removal_plan.md (12 Schritte)** wird nicht
gemeldet. Dortige "bleibt"-Entscheide: Aggressions-Bindungen (E6), planes_parity, profile_clones,
clone_cost, solver_input_cost_probe, ort_cuda_batch_probe.

---

## 0. Vorab: ein Fehler, kein Rückbau (bitte zuerst)

**Ein verwaistes `#[ignore]` legt einen fremden Test still.**
`engine/src/self_play/tests.rs:1675-1710` ist Doc-Kommentar plus `#[ignore = "Praemisse falsch: ...
Hybrid..."]` eines Hybrid-Paritätstests, dessen Funktion nicht mehr da ist. Attribute hängen am nächsten
Item: das ist `pcr_decide_full_extremes_are_deterministic_over_many_draws` (Zeile 1713-1754). Laut
git blame stammen Zeilen 1711-1712 aus `25b9f8df` (2026-12-20, "Rust-Tests verdichtet: Tabellentests"),
in diesem Commit wurden auch die PCR-Einzeltests in diese eine Funktion gezogen (PCR aus, eine Aktion,
Extreme). Folge (Herleitung aus der Attribut-Regel, nicht durch Testlauf belegt): diese Unit-Tests von
`pcr_decide_full` laufen im Normallauf nicht. Ein weiterer Test (`tests.rs:1780`) prüft die PCR-Wirkung
auf `policy_target_valid` und ist nicht betroffen.
Fix: Zeilen 1675-1710 löschen (ca. 36 Zeilen). Kein Spielpfad. Einstufung A.

---

## A: sicher tot (kein Verhalten, kein Vertrag, kein Anker; Aufrufer per Grep geprüft)

| Nr | Fundstelle | Beleg | ca. Zeilen |
| --- | --- | --- | --- |
| A.1 | features.rs:2261-2263 `features_for_layout`, 2279-2285 `..._with_chip_stage` | Aufrufer nur in Tests (chip_stage.rs, features.rs, pending_stage.rs, stack_stop_tests.rs:18). Tests auf den verbleibenden Einstieg umstellen | 15 |
| A.2 | net.rs:1591-1597 `split_planes_flat_batch` | nur net.rs:1837 und 1843 (Tests) | 8 |
| A.3 | envelope.rs: `deviation` 167, `best_hull` 221, `weighted_shares` 233, `deviation_frac` 356, `envelope_score_frac` 375, `..._frac_for` 420, `..._reach` 451, `projected_occupancy_slot` 506, `row_can_serve_hull` 577, `projected_occupancy_flush` 610, `envelope_score_flush` 696, `..._projected_slot` 727, `..._ownership` 900, `projected_mode` 292, `envelope_score_projected` 410, `search_shift` 1392 | außerhalb envelope.rs kein Aufrufer (Namens-Grep über engine/**/*.rs: sonst nur Erwähnungen in Registry-Texten und Kommentaren sowie das gleichnamige Wort "deviation" im Deviate-Code). Innerhalb nur Tests bzw. untereinander; Kommentar an `search_shift`: "nur noch Tests/Altpfaden". Der Äquivalenztest (ca. 1605-1669) kann feste Sollwerte über die `_in`-Formen halten. PREREG_code_cleanup_closeout par.8b führt das als "Test zuerst" | 90-120 |
| A.4 | mcts.rs:845-857 `root_child_stats` (hv1-Hülle) | kein einziger Aufrufer (Grep `root_child_stats(` über engine/); gerufen wird nur `..._with_variant` | 13 |
| A.5 | py.rs:939 `PyGame.ai_debug_log` + mcts.rs:600-642 `search_log_text` (+ Test mcts.rs:1440); py.rs:220 `reset_search_spec` | `ai_debug_log` ruft nur der Rust-Test py.rs:1769; der Doc-Kommentar nennt eine Route /api/ai/debug_log, die es in *.py, static/, templates/ nicht gibt. `search_log_text` hat sonst keinen Aufrufer. `reset_search_spec`: kein Aufrufer in Rust oder Python | 75 |
| A.6 | lib.rs-Bindungen ohne Python-Aufrufer: `ping` 86; `tiling_choice_state_json` 1807-1830 (durch `RefereeGame`-Methode mit einmal geladenem Netz ersetzt, referee.rs:319-325); `bootstrap_horizon_stage0_probe_json` ca. 3221-3324 (PREREG_bootstrap_horizon ENTSCHIEDEN, beide Arme negativ; danach kann `sample_round_transition_for_round` in self_play/round_transition.rs wieder privat werden); `not_deckel_diagnostics_json`/`reset_..`, `tiling_budget_stats_json`/`reset_..` 2697-2727; `reset_score_utility_stats` 1252-1256; `net_eval_failures`/`reset_..` 1258-1274 (Feld in engine_config_json bleibt) | Registrierungen lib.rs:3328-3401. Nur die Bindungen; ob die Rust-Zähler dahinter noch anderswo gebraucht werden, ist nicht geprüft. Doku/Preregs nennen einige Namen historisch | 200 |

Einordnung A.6: bei `tiling_budget_stats_json` und `not_deckel_diagnostics_json` kann der Nutzer eine
Ad-hoc-Diagnose per `python -c` behalten wollen; im Baum ruft sie nichts.

---

## B: Nutzer-Entscheid nötig (Arm entschieden oder ruhend, aber gebaut/behalten)

### B.0 Gemeinsames Risiko der Such-Knöpfe
`implicit_minimax_alpha`, `long_row_init_shaping_w`, `score_utility_c/b`, `envelope_search_c`,
`envelope_tiling_w`, `envelope_tiling_value_w`, `envelope_projection_mode`, `envelope_flush_w`,
`envelope_hull_form`, `special_row6_w` sind **Pflichtfelder** der Spec (`get_required`,
search_config.rs). Ein Rückbau braucht "annehmen und ignorieren, wenn 0", sonst brechen alle Specs
(unbekannt oder fehlend ist ein Fehler). Für Spec-Felder gibt es bisher keinen Stilllegungs-Mechanismus
(nur die hv2/hv3-Abweisung). In allen models/**/*.json geprüft: kein Wert ungleich 0 für
implicit_minimax_alpha, long_row_init_shaping_w, score_utility_c, envelope_tiling_w,
envelope_tiling_value_w, envelope_flush_w, dead_cell_w, out_wild_w, round_est_c, special_unlock_w;
Setzer der zugehörigen MOSAIC_-Variablen nur die Abbildung in spec_env.py.

### B.1 Große Blöcke

| Nr | Kandidat | Beleg / Verdikt | ca. Zeilen | Risiko |
| --- | --- | --- | --- | --- |
| B.1 | ORT-CUDA: net_ort.rs (wc 493), Haken net.rs:41-80, Tests net_mcts/tests.rs ca. 3536-4136, examples/ort_cuda_batch_probe.rs (wc 228), Feature `ort_cuda_probe` + optionale Abhängigkeit `ort` in Cargo.toml, Knopf MOSAIC_ORT_CUDA_ENABLED | PREREG_gpu_inference_path ENTSCHIEDEN, "endgültig geschlossen" (Nutzer 2026-09-12); Schluss Z.2041: Code-Verbleib wie in den Abschlussabschnitten. detail_rust_net_infra.md empfahl Löschen, nicht ausgeführt | 1300 | hinter Feature, Default-Build unberührt |
| B.2 | Verschränkung: net_batcher.rs (wc 506, immer mitkompiliert), Verzweigungen self_play.rs:518-522/960-970, self_play/arena.rs:405-444, leaf_eval.rs:190/250, Tests tests.rs ca. 4140-4670, Knöpfe MOSAIC_INTERLEAVE_* | PREREG_async_search ENTSCHIEDEN; Schluss Z.976 wie oben; gpu-Prereg Z.299 "Die Verschränkung bleibt brauchbar". Kein Setzer außerhalb von Tests (nur Kommentare in self_play.py:457, selfplay_cost_profile.py:115). Default aus | 1100 | berührt Self-Play- und Arena-Schleife: Bitgleichheits-Nachweis nötig |
| B.3 | Stufe-3-Arena: self_play/stage3.rs (wc 581), lib.rs ca. 540-627 (Bindung + Alphabeta-Zähler in profiling_snapshot), self_play/tests.rs ca. 525-550; Python: tools/arena.py:501 `run_stage3_vs_stage1`, test_stage3_arena_incomplete.py | `run_stage3_vs_stage1` hat selbst keinen Aufrufer (nur Definition). detail_py_tools.md: "Entscheid hängt daran, ob die Stufe-3-Arena noch gebraucht wird". Letzte Änderung f36645ac 2026-12-20 | 650 Rust, 180 Python | eigener Pfad, kein Spielpfad |
| B.4 | Diagnose-Trio: self_play/diagnostics.rs (wc 585) + Bindungen `sibling_ranking_diagnostic`, `draw_stack_peek_impact_diagnostic`, `value_noise_floor_diagnostic` (lib.rs 241-308) | kein Python-Aufrufer. PREREG_code_cleanup_closeout par.8b Gruppe B "needs decision"; zwei stehen im lebenden docs/architecture_reference.md:133/145; value_noise_floor wurde in PREREG_r4_value_calibration benutzt (ENTSCHIEDEN); sibling_ranking: PREREG_plate_policy_supervision UEBERHOLT | 650 | keines |
| B.5 | Hybrid-Arena (Priors Netz A, Blattwert Netz B): self_play/arena.rs ca. 620-893, net_mcts.rs:1465-1546 `net_search_drafting_action_hybrid`, lib.rs ca. 418-460, self_play/tests.rs (siehe Abschnitt 0); tools/hybrid_paired_arena.py | Task #88 "entschieden: Value-Kopf trägt die Stärke" (TASK_NUMBER_REGISTRY.md:145, archive/history.md:3094). Einziger Aufrufer ist das Werkzeug, dessen Defaults auf models/alphazero_v10_best.onnx und v12_best.onnx zeigen (in models/ nicht vorhanden). Tiling der Hybrid-Seite bewusst ohne Netz (Kommentar in tests.rs:1692-1700), also auch als Instrument schief | 400 Rust, 260 Python | berührt net_mcts.rs (in Arbeit); hybrid-Zweige in make_node vor dem Rückbau separat prüfen (nicht geprüft) |
| B.6 | chip_policy.rs (wc 387), Spec-Feld `chip_policy_prior` (search_config.rs ca. 1414-1430), `net_supports_chip_policy` net_mcts.rs:186 | Modulkopf "GEBAUT, NICHT GESPIELT"; `chip_prior_net` nur in eigenen Tests; PREREG_entity_net_tiling par.4i-h-7: Vorrat für die geführte Suche, Feld von keinem Spielpfad gelesen | 400-450 | Aktions-IDs 451-466 sind Vertrag (NUM_ACTIONS 467) und bleiben; chip_stage.rs lebt; MOSAIC_CHIP_POLICY ist Trainingsseite (bleibt) |
| B.7 | Hüllen-Arme ohne Übernahme: K3-R (Modus 2, MOSAIC_ENVELOPE_REACH_W), K3-O (Modus 3), K3-P2 (Modus 4, SLOT_W), K3-F (envelope_flush_w), dead_cell_w, out_wild_w, envelope_tiling_w, envelope_tiling_value_w; envelope.rs ca. 1175-1333 und zugehörige Helfer | PREREG_geometric_envelope ENTSCHIEDEN (par.13: K3-P c 1.0, Hüllform 2, K5 bleiben; "keine weiteren Arme"); par.8.9a "K3-R und K3-O bleiben gebaut"; par.8.11a P2 trägt nicht; par.8.14 F trägt nicht; par.8.6a/c Tiling-Gewichte null, "bleibt gebaut"; par.12c "Knöpfe ohne Rezeptwirkung". Keine Spec setzt Modus 2/3/4 (Modus 0 nur models/k3v_off.spec.json, genutzt von tools/claude_play.py:1216) | mehrere Hundert (nicht ausgemessen) | Pflichtfelder (B.0); Modus 1 ist der Spielpfad |
| B.8 | Blatt-Terme: implizites Minimax (gumbel.rs ca. 352-620 anteilig, node.rs `im_value`), Long-Row-Init (node.rs:756-770 + shaping.rs), Score-Utility (score_utility.rs wc 135, node.rs:720-727), K4 Rundenschätzung (round_estimates.rs:49-142, node.rs:806-825), K6 Spezialstein-Ertrag (round_estimates.rs:144-191, node.rs:827-845) | PREREG_implicit_minimax_backup (alpha 0.0, par.3b); PREREG_long_row_payoff (B1 NEGATIV); PREREG_saturating_score_utility (NEIN, par.15-17); PREREG_round_estimate_leaf_term (NEGATIV par.7c/d, "ruht" 7e); PREREG_special_tile_yield (K6 schadet, 13.7/13.8). K5 `special_row6_w` LEBT (1.0 in Specs) | 500-700 | K4/K6 sind optionale Felder (einfachster Teil); Rest Pflichtfelder. Bitgleichheit bei Gewicht 0 nachweisen; Anker läuft auf der Heuristik, nicht auf diesen Netzpfaden (nicht geprüft) |
| B.9 | Blatt-Variante B: Knopf MOSAIC_ROUND_TRANSITION_LEAF / `round_transition_leaf` (net_mcts/tiling_leaf.rs ca. 20-35 und 478-530, round_transition.rs ca. 218-330 und Tests 825-958, lib.rs ca. 2998-3113 `round_transition_leaf_fill_diag_json`) | PREREG_round_transition_search_sampling 17.9 NEGATIV; kein Spec setzt das Feld. Der Stichentscheid-Zweig `net_tiling_tiebreak` bleibt an (16.12) und gehört NICHT dazu | 400 | nahe am Suchblatt: Bitgleichheit nötig |
| B.10 | round_transition_resample.rs (wc 288) + `autoplay_to_next_round_and_resample_json` (lib.rs 3185-3219) | Bindung ohne Aufrufer; Cleanup-Prereg par.8i Punkt 10: offener Nutzer-Entscheid. `autoplay_to_round5_...` lebt (tools/r4_value_calibration.py:253), vor Rückbau Abhängigkeit zwischen beiden prüfen | 100-320 | keines |
| B.11 | Bindungen ohne Aufrufer mit Werkzeug-Charakter: `tiling_candidates_json` (lib 2825-2873), `advance_after_tiling_json` (2901-2926), `profiling_reset/snapshot` (576-627) | in Preregs als Werkzeug genannt (claude_play_interface, round_transition_search_sampling); kein Skript im Baum ruft sie | 120 | keines |

### B.2 Kleinere Knöpfe und Gerüste

| Nr | Kandidat | Beleg / Verdikt | ca. Zeilen |
| --- | --- | --- | --- |
| B.12 | `HeuristicVariant` mit nur noch EINER Variante Hv1 (mcts.rs:96-101): `_with_variant`-Hüllen und Durchreichen (156 Vorkommen von Variant/`heuristik_variante` in 21 Dateien unter engine/src) | Doc-Kommentar: bleibt als Schnittstelle (Spec-Feld `heuristik_variante`), gewollt in Rückbau-Schritt 6b. Vereinfachung, kein toter Arm | 100-200; berührt den Anker-Pfad, also Zug-für-Zug-Prüfung |
| B.13 | MOSAIC_TILING_PUNKTE_W (self_play/tiling_resolve.rs:115-161) | "gemessen wirkungslos", Cleanup-Prereg Gruppe B; kein Setzer außerhalb engine | 40 |
| B.14 | MOSAIC_TILING_SELECT (tiling_solver.rs ca. 1256-1380) | PREREG_t37 H0 geschlossen, aber ausdrücklich Z.38-39: "bleibt als inerter Knopf" | 50 |
| B.15 | MOSAIC_NUM_DETERMINIZATIONS / ISMCTS-Wald (net_mcts.rs 1380-1399 und Waldpfade, determinize.rs) | PREREG_ismcts_determinizations: k=1 bleibt, Z.75/114 "bleibt als inerter Pfad". `aggregate_root_child_stats` hat weitere Nutzer (root_report.rs:635) | nicht ausgemessen |
| B.16 | MOSAIC_VOLLE_VERSORGUNG (state.rs ca. 788) | PREREG_placement_side widerlegt; Wächtertest knob_registry.rs:506-510 verlangt Status Diagnose (Test mitändern) | klein, nicht ausgemessen |
| B.17 | MOSAIC_FLOOR_SHAPING_OPP_BIAS (leaf_value.rs:181, node.rs:738-752) | PREREG_aggression_style E2 ENTSCHIEDEN, keine Übernahme | klein |
| B.18 | MOSAIC_DOME_POOL_KNOWLEDGE Opt-out (state.rs:388, chance.rs:329/466) | PREREG_dome_stack_information_sets: Variante A bleibt | klein |
| B.19 | examples/profile_clones.rs (wc 94) + benches/clone_cost.rs (wc 53) + Feature `clone_profiling` + cfg-Blöcke in profiling.rs + Dev-Abhängigkeit criterion | Frage beantwortet (Commit 821b1793: Fund 9/10 gemessen, Bau lohnt nicht), aber früher bewusst behalten; measured_runtimes.md:280 zitiert den Bench | 150 plus profiling-Anteil |
| B.20 | examples/solver_input_cost_probe.rs (wc 156, zuletzt 2026-12-14), planes_parity.rs (wc 53, 2026-08-27) | frühere Behalte-Entscheide (bis S4 bzw. bis Ersatz der Parität geprüft) | 210 |

---

## C: unsicher, erst prüfen

1. **Tot-Einträge der Registratur** (9: REACH_TARGET_K1, MEM_LOG_EVERY, PLATTENKOPF_GAMES, PLATTENKOPF_SIMS,
   MOON_TARGET_SOURCE, CACHE_ROOT_MARGIN_MOMENTS, MASK_DICE_TRIGGER, AGGR_OWN_Q_EPS, TORCH_IPC_ENABLED),
   je 1 Zeile. Nutzen klein, sie sind zugleich die Erklärung. Wächter:
   * TORCH_IPC_ENABLED wird von `mandated_statuses_are_recorded` (knob_registry.rs:511-513) verlangt.
   * AGGR_OWN_Q_EPS wird gelesen: retired_arms.py:53 (`environ.get(`); Entfernen bricht
     `all_mosaic_env_vars_in_code_are_registered`. Der Registry-Text begründet das Bleiben mit Kommentaren,
     der eigentliche Grund ist diese Lesestelle.
   * MOON_TARGET_SOURCE: als "Lesestelle" zählt derzeit nur die untracked Datei tmp_fw_train_head.py:4305
     im Repo-Wurzelordner (der Wächter scannt *.py der Wurzel). retired_towers.py liest über eine Konstante
     und zählt nicht.
2. **rtv-Label-Pfad** (round_transition_deep.rs wc 1177): Modul LEBT (label_sampling.rs); nur der
   `--rtv`-Zweig ist Default aus und in keinem Rezept/keiner Kette gefunden. Kein Modul-Kandidat.
3. tiling_dup_stats.rs (wc 213) + tiling_leaf_totals.rs (wc 188): Zähler, einziger Python-Leser ist
   tools/probes/selfplay_cost_profile.py. Ob die Messfrage erledigt ist, nicht geprüft.
4. MOSAIC_VALUE_CAL_A/B (net_mcts/knobs.rs:714; Setzer nicht gefunden, nur Kommentar server.py:2118),
   MOSAIC_START_TILE_RANDOM_P0/P1 (start_placement.rs:212-214; Sonde start_dome_tile_probe in Doku genannt,
   Existenz nicht geprüft), MOSAIC_STACK_DRAW_RESERVATION (stack_draw.rs:340; Prereg "BEDINGT"),
   MOSAIC_SPECIAL_PLANES_OFF (features.rs:2023-2035, Teil des Cache-Schlüssels).
5. `two_pass_max_depth` (nur in g2-b105-Specs), `leaf_value_round_scale` (Messinstrument einer
   abgeschlossenen Prereg, in vielen g2-Specs gesetzt), `LEAF_SAMPLE_K` (nur ein Kalibrier-Rezept),
   `round5_tiling_enumeration` SR5 (PREREG_entity_net_tiling par.4i-g-1: SR5-Arena entfällt; kein Spec).
6. `resolve_and_apply_stack_draw` (self_play/stack_draw.rs:104-107, nur Tests): in Gruppe B bewusst behalten.
7. `RefereeGame.set_apply_modes` (referee.rs:533, ca. 6 Zeilen): kein Aufrufer mehr, aber
   docs/architecture_reference.md:69-71 schreibt den Aufruf für Referee-gegen-Arena-Vergleiche vor.
8. `mcts::search_action` (mcts.rs:895): Aufrufer nur Test mcts.rs:1259 und ein `#[ignore]`-Messtest
   (tiling_solver.rs:2406), dort ausdrücklich als Kompilier-Anker begründet (par.8g).
9. features.rs JSON-Pfad `state_to_features` (ca. 852-1447) neben `state_to_features_direct`: lebt
   (lib.rs:2345, py.rs:390), gewollter Zwilling. Nicht empfohlen.

## Kein Kandidat (geprüft, lebt)

* S1 `tiling_policy` / S2 `tiling_search` (wc 400): Nutzer-Satz "das netz-tiling kommt so oder so"
  (PREREG_entity_net_tiling Z.739-740).
* `return_order_mode` / `RETURN_ORDER_RANDOM_P` (Generations-Specs v33/v35, viele Rezepte),
  `two_pass_symmetric`, `stack_chance`, `tau_tiebreak_q`, `prior_only_rounds`, DEVIATE_*, EXCURSION_*,
  DOME_DICE_*, START_SLOT_RANDOM_P.
* Alle sechs Fixtures in engine/tests/fixtures haben Leser im Rust-Code.
* set_aggression_params/get_aggression_params: ohne Aufrufer, aber Nutzer-Entscheid E6 "bleibt".

## Veraltete Kommentare (Beifang)

* Verweise auf das nicht mehr vorhandene round5_anchor.rs, als gäbe es die Datei: search_config.rs:297,
  round5.rs:191 und 251, score_utility.rs:15 (mcts.rs:1616 nennt die Entfernung korrekt).
* knob_registry.rs: Verweise auf das gelöschte STATUS.md und alte Zeilenangaben "net_mcts.rs:219/734".
* py.rs:936: Route /api/ai/debug_log existiert nicht (fällt mit A.5).

## Nicht geprüft

* Keine Compiler-Warnungen, kein Testlauf; "ungenutzt" nur per Grep.
* round5.rs, tiling_enumeration.rs, tiling_solver.rs, mcts.rs, profiling.rs (wc 1040) nicht
  funktionsweise auf Test-only-Funktionen durchgegangen (außer den genannten).
* FrozenWorkerEngine-Methoden: Aufrufer nicht einzeln belegt.
* Rust-Zähler hinter den A.6-Bindungen; Hybrid-Zweige in make_node/determinize vor B.5.
* Zeilenschätzungen in B sind nicht ausgemessen, wo nicht "wc" steht.
