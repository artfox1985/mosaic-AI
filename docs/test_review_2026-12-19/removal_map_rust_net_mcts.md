# Karte: tote Arme in `engine/src/net_mcts*` und Aufrufern (Stand 2026-12-20, nur gelesen)

Methode: Quelltext gelesen und mit `rg` gegriffen (Rust, `models/*.spec.json`, `models/*.recipe.json`, `tools/`, `engine/py`, Wurzel-`*.py`, `evaluations/`, `docs/`). Nichts kompiliert, nichts gelaufen. Zeilennummern = Stand dieser Sitzung. "(ungeprueft)" = nicht an der Quelle nachgesehen. Zahlen: Grundmenge und Einheit stehen dabei.

Grundmengen, die unten wiederkehren:
- **152 Spec-Dateien** `models/*.spec.json` (Einheit: Datei). `heuristik_variante` steht in allen 152 auf `hv1`. `implicit_minimax_alpha`, `long_row_init_shaping_w`, `score_utility_c` stehen in allen 152 auf 0.0.
- **41 Rezept-Dateien** `models/*.recipe.json` (Einheit: Datei).
- **275 Trainings-/Self-Play-Manifeste** `models/manifest_*.json` (Einheit: Datei). Sie tragen `engine_config` als Protokoll, gelesen wird dort nichts.

## 0. Befunde, die den Auftrag aendern (zuerst lesen)

1. **Arm 6 lebt zur Haelfte.** `tau_tiebreak_q = 2` steht in `common` von **12 von 41 Rezepten**, darunter das aktive `models/entity_g3_generation.recipe.json:8` und `entity_g4_*`. Modus 2 ist per `PREREG_asymmetric_selfplay.md` par.5e3 ins v35-Sockel-Rezept uebernommen. Der Zweig `tau_tiebreak_index`/`survivor_best_q_index` (`self_play/action_choice.rs:122-150`) und `root_own_stats` (`net_mcts/root_report.rs:451`, gelesen bei `:616`) sind Hauptpfad. **Tot** sind nur der Seitenknopf `MOSAIC_TAU_TIEBREAK_SIDE` (nur `models/v35_probes2.recipe.json:44,59` auf `true`, sonst 0) und Modus 1 (nur `v35_probes2.recipe.json:45-50`).
2. **Arm 2 hat einen lebenden Nachbarn mit gleichem Namen.** Der Fan-out der Mondreihenfolge (`moon_order_variants = 1`, Default, `knobs.rs:374`) ist der **Bestandspfad** (`node.rs:311`, nutzt `unique_moon_orders` und `plackett_luce_prob`). Weg A (`ChooseMoonTop`-Knoten, `game.rs:796`, Tor `extended_action_nodes`, Netzbreite >= 414 per `net_mcts.rs:141`) ist gebaut und im Aktionsraum. Ob die g3-Netze Weg A tatsaechlich fahren, ist ungeprueft (ONNX-Breite nicht gelesen). Zum Rueckbau frei ist nur die **Nachsuche** (`moon_order_variants = 2`).
3. **Arm 1: ein Verdikt verbietet das Loeschen ausdruecklich.** `PREREG_opponent_disruption.md:141` und `:303` schreiben "LOESCHVERBOT" fuer `provocation.rs::opponent_demand`/`preference_move_for_color`/`disruption_preference` und den `.or_else`-Zweig in `plate_builder.rs:262`. `PREREG_opponent_disruption_v2.md:13` und `:416` wiederholen es. Das ist ein Nutzer-Entscheid vor dem Rueckbau, kein Handgriff. Die Denial-Tie-Break-Preregs (`PREREG_denial_tiebreak.md`) tragen kein Loeschverbot (per `rg` nach "loeschverbot" in diesen Dateien: keine Fundstelle).
4. **`select_final_root_child` wohnt in `denial.rs:354-367`** und ist Hauptpfad (Aufrufer `net_mcts.rs:1395,1482,1526,1699`, `root_report.rs:181`). Beim Rueckbau von Arm 1 wandert es um, es faellt nicht weg.
5. **`game_weight_from_seed` (`shaping.rs:344`) ist gemeinsamer Besitz** von Arm 4, Arm 5 (`asym_preference.rs:83`), Arm 6 (`tau_tiebreak.rs:66`) und `dome_dice.rs:280` (Klasse W, lebt). `derive_search_seed`, `START_TILE_STREAM`, `START_SEARCH_STREAM` (ebenfalls `shaping.rs`) sind Kern und bleiben.
6. **`scoring.rs:160 scoring_progress` ist der Elo-Anker** (Gedaechtnis "wertung_progress = Elo-Anker", CLAUDE.md Anker-Invarianz). `shaping.rs:27` importiert es. Der Rueckbau von Arm 4 darf `scoring.rs` nicht anfassen. Nach jedem der Schritte unten gilt `/mosaic-anchor-invariance` (Engine-Aenderung plus Wheel-Neubau).
7. **Weitere Tote ausserhalb der sechs** (siehe Abschnitt 8): die Test-Review-Liste `stage2_rust_net_mcts.txt` loescht auch Tests von `implicit_minimax_alpha`, `score_utility`, `long_row_init`, `round_est`, `special_unlock`, `value_cal`, `round_transition_leaf`. Das ist Randbefund, nicht Auftrag.

Schluessel zur Lebendigkeit eines Arms, damit das nachpruefbar bleibt: "gesetzt auf Aus-Wert" = Rezept/Spec nennt den Knopf mit dem Default; "gesetzt auf An-Wert" = abweichender Wert; "erwaehnt" = nur Text.

---

## Arm 1: Denial / Stoerfenster

**Urteil: tot im Hauptpfad.** Alle Schalter stehen auf Default (Grundmenge: 41 Rezepte, 152 Specs, Einheit Datei): `rg` nach `MOSAIC_DENIAL`, `MOSAIC_COLOR_DENIAL`, `MOSAIC_OPPONENT_DISRUPTION` in `tools/`, `engine/py`, Wurzel-`*.py`, `models/*.recipe.json`, `models/*.spec.json` (ohne `retired_arms.py`-Treffer fuer AGGR_SIDE, ohne Prereg/Doku): **0 Treffer**. Die Treiber `tools/e3b_firing_rate.py` und `tools/color_denial_probe.py` gibt es nicht mehr (`ls`: fehlen; Commit `d55382ee` "Aufraeumen Stufe 1" hat sie entfernt). Es bleiben Artefakte in `evaluations/artifacts/` (`e3b_firing_rate.json`, `color_denial_probe*.json`).

### Dateien/Funktionen nur fuer diesen Arm
| Stelle | Inhalt | grobe Zeilen |
| --- | --- | --- |
| `net_mcts/denial.rs:1-337` | `denial_tiebreak_eps`, `denial_uncert_z`, `denial_min_visit_frac` (OnceLock-Leser), Zaehler `DENIAL_TIEBREAK_FIRED/TOTAL`, `note_denial_tiebreak`, `denial_tiebreak_stats`, `reset_denial_tiebreak_stats`, `opp_points_forecast_from_root_perspective`, `apply_denial_tiebreak_with`, `denial_uncert_qualifies`, `apply_denial_tiebreak_uncert_with`, `assert_denial_tiebreak_config_not_conflicting`, `apply_denial_tiebreak` | ~335 |
| `net_mcts/denial.rs:369-496` | Stoerfenster-Zaehlmodus: `COLOR_DENIAL_PROBE_*`, `color_denial_probe_z`, `..._min_visit_frac`, `color_denial_probe_stats`, `reset_...`, `color_denial_probe_with`, `color_denial_probe` | ~130 |
| `net_mcts/denial.rs:339-367` | `select_final_root_child` | **bleibt (Hauptpfad), umziehen** |
| `net_mcts/knobs.rs:874-890` | `WARNED_NO_OPP_HEAD_DENIAL_TIEBREAK`, `warn_missing_opp_head_for_denial_tiebreak_once` | ~17 |
| `lib.rs:1268-1347` und `3473-3480` | PyO3: `denial_tiebreak_stats`, `reset_denial_tiebreak_stats`, `color_denial_probe_stats`, `reset_color_denial_probe_stats` (Python-Aufrufer: **0**, per `rg` ueber `*.py` ohne `.claude/`) | ~90 |
| `provocation.rs:~593-800` (Stoerungsteil) | `disruption_active_env`, `disruption_active`, `opponent_demand`, `preference_move_for_color`, `disruption_preference` | ~210 |

### Zweige im Hauptpfad
- `net_mcts.rs:1477-1478` (Reuse-Zweig: `color_denial_probe(...)`, `apply_denial_tiebreak(...)`).
- `denial.rs:361-362` in `select_final_root_child` (`color_denial_probe`, `apply_denial_tiebreak`).
- `plate_builder.rs:262` `.or_else(|| crate::provocation::disruption_preference(state))` in `drafting_preference`.
- `net_mcts.rs:52` (`mod denial;`) und `:73` (`pub use denial::*;`).

### Knoepfe / Felder
Es gibt **keine** SearchConfig-/Spec-Felder (alles Env-Knoepfe, OnceLock).
| Knopf | Lesestelle | Default | Registry (`knob_registry.rs`) |
| --- | --- | --- | --- |
| `MOSAIC_DENIAL_TIEBREAK_EPS` | `denial.rs:15-17` | 0.0 | `:94` Aktiv |
| `MOSAIC_DENIAL_UNCERT_Z` | `denial.rs:29-31` | 0.0 | `:95` Aktiv |
| `MOSAIC_DENIAL_MIN_VISIT_FRAC` | `denial.rs:38-40` | 0.5 | `:96` Aktiv |
| `MOSAIC_COLOR_DENIAL_PROBE_Z` | `denial.rs:394-397` | 0.0 | `:97` Diagnose |
| `MOSAIC_COLOR_DENIAL_PROBE_MIN_VISIT_FRAC` | `denial.rs:401-404` | 0.5 | `:98` Diagnose |
| `MOSAIC_OPPONENT_DISRUPTION` | `provocation.rs:602-611` | aus | `:193` Diagnose |

Die Registry-Wachen (`knob_registry.rs` Tests `all_mosaic_env_vars_in_code_are_registered` und die Gegenrichtung `registered_non_dead_knobs_exist_in_code`, gelesen Zeilen ~330-420) zwingen beim Loeschen zu zwei Schritten: Eintrag auf `Tot` stellen (Vorbild `MOSAIC_UNLOCK_SHAPING_W`, `:243`, `MOSAIC_AGGR_OWN_Q_EPS`, `:242`) oder entfernen. `docs/knobs.md` ist generiert (`tools/generate_knob_docs.py`), nicht von Hand.

### Wer setzt sie noch
Gesetzt auf Aus-Wert / An-Wert: nirgends (s.o.). Nur erwaehnt: `docs/knobs.md:43-45,94,119-120,190-194,284`, `evaluations/PREREG_denial_tiebreak.md`, `_opponent_disruption*.md`, `evaluations/review/code_review_2026-09-11_*.md`.

### Kopplung
- Serde/Schema: keine (kein Spec-Feld). `engine_config_json` (`lib.rs:1134-1190`) fuehrt die Denial-Knoepfe nicht (per Durchsicht der Schluessel dort; ungeprueft Zeile fuer Zeile, aber `rg MOSAIC_DENIAL lib.rs` liefert nur die Funktionen oben).
- `Node::points_forecast`/`opp_points_forecast` (`node.rs:24-38`) **bleiben**: sie speisen `score_utility.rs:111`, GUI-/Debug-JSON (`net_mcts.rs:978-998,1064,1783-1784,1970-1971`, `root_report.rs:28-62`, `gumbel.rs:703-730`).
- `opponent_demand_acute`, `disruption_score`, `floor_line_growth` (`provocation.rs:676,697,716`) haben **einen weiteren Nutzer**: `plate_builder_v3.rs:404-422` (hv3-Heuristik). Alle 152 Specs sind `hv1`, ob hv3 anderswo (Referee, Arena: `referee.rs:205`) lebt, ist ungeprueft. Diese drei Funktionen bleiben, bis hv3 geklaert ist.
- `provocation::remaining_colors`/`still_reachable_colors` sind **Hauptpfad** (`features.rs:889,1750,2138`, `serialize.rs:272`, `envelope.rs`, `lib.rs:2318`). `provocation.rs` faellt nie ganz.
- `completed_q_per_candidate` (`gumbel.rs`) bleibt (Hauptauswahl).
- Naechster verwandter Knopf, **lebt**: `MOSAIC_AGGR_LAMBDA`/`MOSAIC_POINTS_UTILITY_W` (`knobs.rs`, `get_aggression_params`), GUI-Regler `server.py:1888-1925` (`/api/aggression`). Nicht mitloeschen.

### Prereg / Verdikt
- `PREREG_denial_tiebreak.md`: ENTSCHIEDEN, "E3 GESCHEITERT"; E3b-Feuerrate-Messung dahinter.
- `PREREG_opponent_disruption.md`: ENTSCHIEDEN 2026-08-15, ABLEHNUNG, **LOESCHVERBOT**.
- `PREREG_opponent_disruption_v2.md`: UEBERHOLT, Stoerfensteranteil 7,63 % bei 400 Sims (n und Grundmenge im Prereg par.11, ungeprueft).
- Test-Review: 23 Denial-/Stoerfenster-Tests entfernt (`stage2_rust_net_mcts.txt`), Testcode ohne Denial-Treffer (`rg denial net_mcts/tests.rs`: nur zwei Kommentare zu Aggression, `:3491,3550`).

### Reste im Testcode
Keine Denial-Fixtures. `net_mcts/tests.rs:3491-3550` betrifft Aggression/Task #28 (lebt).

### Rueckbau-Risiko (Bitgleichheit)
Gering. Beide Pfade steigen bei Default vor jedem Netz-/RNG-Zugriff aus (`denial.rs:141-143` `eps <= 0.0`, `:252-254` `z <= 0.0`, `:440-442` `z <= 0.0`); keine Funktion zieht aus `rng`. Entfernen aendert die Suche nicht. Der einzige zusaetzliche Effekt war ein Panic bei `eps>0 && z>0` (`:305-315`).

---

## Arm 2: Moon-Nachsuche

**Urteil: tot (Nachsuche), Fan-out und Weg A leben.** Gesetzt: nirgends. Grundmenge 152 Specs und 41 Rezepte (Einheit Datei): `rg 'moon_order_(variants|search)'` in `models/*.spec.json` 0 Treffer, in `models/*.recipe.json` 0 Treffer; `rg MOSAIC_MOON_ORDER` in `tools/`, `engine/py`, Wurzel: nur Ausnahmeliste `tools/tests/test_window_key_covers_data_knobs.py:91-93`, `spec_env.py:81-83`, Probe `tools/probes/two_pass_arm_cost_probe.py:22,39`. In allen 275 Manifesten steht `"moon_order_variants": 1` (Protokoll, per `rg -o`, kein Leser).

### Nur fuer die Nachsuche
| Stelle | Inhalt | Zeilen |
| --- | --- | --- |
| `net_mcts/moon_order.rs:76-365` | `MOON_ORDER_SEARCH_SEED_DISTINGUISHER`, `net_moon_scores`, `choose_moon_order_with`, `moon_order_post_search_applies`, `MOON_ORDER_DIAG`, `take_moon_order_diag`, `moon_order_post_search` | ~290 |
| `net_mcts/knobs.rs:370-525`, `:695-725` | `MOON_ORDER_VARIANTS_DEFAULT/_POST_SEARCH/_MAX`, `read_moon_order_variants_env`, `MOON_ORDER_SEARCH_SIMS_DEFAULT`, `MOON_ORDER_SEARCH_SCALE_DEFAULT`, `moon_order_scale_factor`, `read_moon_order_search_scale_env`, `read_moon_order_search_sims_env` | ~200 |
| `search_config.rs:217-238` (Felder), `:756-758` (from_env), `:864-866` (KNOWN_FIELDS), `:1153-1205` (Parser), `:1800-1802` (Ctor) | `moon_order_variants` (u8), `moon_order_search_sims` (u32), `moon_order_search_scale` (u32) | ~70 |
| `lib.rs:1134-1141` | Manifest-Schluessel `moon_order_variants`, `moon_order_search_sims`, `moon_order_search_scale` | 8 |
| `self_play/game_loop.rs:58,1040-1044` | `take_moon_order_diag()` und Logzeile `[moon_order] applied= changed=` | ~8 |
| `spec_env.py:16,78-83` | Abbildung der drei Felder | 6 |

### Zweige im Hauptpfad (Pass-through, wenn Tor zu)
Aufrufer von `moon_order_post_search`: `net_mcts.rs:1402,1418,1489,1531,1556,1669,1685`; `root_report.rs:188`; `self_play/net_drafting_policy.rs:290`. `node.rs:311` (`moon_order_variants == MOON_ORDER_VARIANTS_DEFAULT`, Bedingung wird unbedingt wahr), `node.rs:663` (reicht `search_config.moon_order_variants` durch), `node.rs:195-222` (`build_untried_actions*`-Parameter `moon_order_variants`). Test-Aufrufe mit `MOON_ORDER_VARIANTS_DEFAULT` in `tests.rs:189,209,289,325,2696,3937-3938,4100-4101,4386,4555-4557,4810-4811`, `dome_dice_chance_tests.rs:61,200`, `leaf_eval.rs:488`.

### Knoepfe / Felder
| Knopf / Feld | Default | Registry |
| --- | --- | --- |
| `MOSAIC_MOON_ORDER_VARIANTS` / `moon_order_variants` | 1 (Fan-out an) | `:122` Diagnose |
| `MOSAIC_MOON_ORDER_SEARCH_SIMS` / `moon_order_search_sims` | 256 | `:123` Diagnose |
| `MOSAIC_MOON_ORDER_SEARCH_SCALE` / `moon_order_search_scale` | 0 | `:124` Diagnose |

**Nicht Teil des Rueckbaus, lebt:** `MOSAIC_MOON_TARGET_SOURCE` (`knob_registry.rs:200`, Aktiv, Trainingsseite `corpus_dataset.py:~305-340`), `NodeKindSims.moon_order` (`node_sims_diag.rs:17-99`, Spec-Feld `node_kind_net_sims`), der Mond-Kopf im Netz (`net.rs:379`, `entity_infer.rs:1859`).

### Serde-/Schema-Kopplung (was bricht beim Loeschen)
- Spec-Parser: unbekanntes Feld = **harter Fehler** (`search_config.rs:~890-900`). Entfernt man `moon_order_*` aus KNOWN_FIELDS, schlaegt jede Spec mit dem Feld fehl. Ist-Stand: 0 der 152 Specs tragen es (ungeprueft: `models/frozen_champions/*/` Spec-Kopien, da die Frozen-Artefakte ihr eigenes Wheel mitbringen, laufen sie nicht auf dem neuen Parser).
- `tools/tests/test_spec_env.py:38-55` liest KNOWN_FIELDS aus dem Rust-Text und verlangt Abbildung in `spec_env.SPEC_TO_ENV` oder `UNMAPPED_ON_PURPOSE`. Beides im selben Zug mitziehen.
- `tools/tests/test_window_key_covers_data_knobs.py:91-93` listet die drei Knoepfe als Ausnahme (Test pruefte, ob jeder Datenknopf im Fensterschluessel steht; nach Loeschen Eintraege entfernen).
- Recipe-Wache `expect_engine_config` (`tools/recipe_config.py:785-815`): ein erwarteter, aber fehlender Schluessel ist eine Abweichung. **Kein** Rezept erwartet `moon_order_*` (0 von 41), das Entfernen der Manifest-Schluessel bricht also keinen Lauf.
- Vollstaendige `SearchConfig`-Literale, die mitgezogen werden muessen: `net_mcts/tests.rs:723-790` (`search_config_off`, Zeilen 750-755), `engine/examples/rotation_divergence_910002_probe.rs:80-173` (Zeilen 114-120). Der Example ist die bekannte Stolperfalle aus CLAUDE.md ("Push scheitert am pre-push-Hook"): vor dem Push `cargo test --release --no-run`.
- Logparser: `tools/analyze_game_log.py:215` (`DIAGNOSTIC_LINE_MARKERS` enthaelt `"[moon_order]"`) und `tools/tests/test_replayer_skips_diagnostic_lines.py:27` lesen alte Logs; Marker **bleibt**.
- Distinguisher-Liste: `self_play/review_2026_09_26_tests.rs:45` (`MOON_ORDER_SEARCH_SEED_DISTINGUISHER`), Kommentare in `tie_mirror.rs:52`, `round_transition.rs:227`, `label_sampling.rs:44`. Test `all_seed_distinguishers_are_pairwise_distinct` verliert einen Eintrag.
- `docs/architecture_reference.md:136`: die Zeile "`net_mcts.rs::moon_order_post_search` ... Wurzel-Determinisierung der MONDSTAPEL-Nachsuche" steht in der Liste "Wo der Code Information ABSICHTLICH vernichtet" (CLAUDE.md "Symmetrische Defekte"). Beim Rueckbau Zeile streichen/umschreiben. Auch `:149-150`, `:177` pruefen (sprechen von Fan-out und Weg A, bleiben).

### Prereg / Verdikt
`PREREG_moon_stack_order.md`: ENTSCHIEDEN, "Stufe 1-3 NULL, Hebel flach (12.3b)"; Weg A GEBAUT und abgenommen (12.6/12.10-12.12), v30-Korpus traegt den Knoten mit Policy-Ziel. Stufe 3 = die Nachsuche. Rueckbau-Entscheid steht dort nicht ausdruecklich (ungeprueft, ob ein Absatz "Code bleibt" existiert; `rg loeschverbot` in der Datei: keine Fundstelle).

### Reste im Testcode
Entfernt: `choose_moon_order_with_...`, `moon_order_post_search_gate_...`, `moon_order_scale_factor_...`, `moon_order_diagnostics_reset_on_read`, Env-Leser-Tests, Spec-Tests (`stage2_rust_net_mcts.txt`). Verblieben: `tests.rs:2122` (Kommentar zu `moon_order_post_search`), der Ausnahme-Test `moon_post_search_determinizes_for_the_mover_not_for_the_player_to_move` (laut `stage2_rust_net_mcts.txt` bewusst behalten; liegt in `tests.rs`, **vor dem Rueckbau loeschen**, ungeprueft, ob er die Nachsuche aufruft).

### Rueckbau-Risiko (Bitgleichheit)
Gering fuer den Hauptpfad: `moon_order_post_search_applies` (`moon_order.rs:213-226`) gibt bei `variants != 2` vor jedem Netzaufruf `false`, `rng.random()` (`:328`) wird erst dahinter gezogen. Wichtig: `build_untried_actions` darf **nicht** auf "Fan-out aus" vereinfacht werden, nur die Bedingung `== DEFAULT` wird unbedingt wahr. Wert 0 (kanonisch) und 2 gehen verloren; Rezepte nutzen sie nicht (0 von 41).

---

## Arm 3: Value-Shrink

**Urteil: tot, Compile-Zeit-Konstante.** `pub const VALUE_SHRINK_ENABLED: bool = false;` (`leaf_value.rs:205`). Kein Env-Knopf, kein Spec-Feld, kein Registry-Eintrag.

### Nur dieser Arm
`leaf_value.rs:~172-243`: `VALUE_SHRINK_ENABLED`, `VALUE_SHRINK_PER_ROUND`, `value_shrink_weight`, `apply_value_shrink` (~70 Zeilen inkl. Kommentar).

### Zweige im Hauptpfad
- `leaf_eval.rs:425` `apply_scoring_shaping(apply_value_shrink(raw, state.round_number), state)` (`net_leaf_eval`; Aufruf-Verschachtelung mit Arm 4).
- `node.rs:762` `today_value = apply_value_shrink(today_value, state.round_number);`
- `root_report.rs:98-102` `if VALUE_SHRINK_ENABLED { 0.5 + value_shrink_weight(..) * (blended_raw - 0.5) } else { blended_raw }`.
- Kommentare: `node.rs:41,52,606,756-761`, `leaf_eval.rs:402-412`, `root_report.rs:24,43-44`, `shaping.rs:120-133`.

### Wer setzt es noch
Nur Werkzeuge, die die Konstante per Wheel-Neubau toggeln: `tools/paired_arena_shrink_ab.py` (218 Zeilen), `tools/paired_arena_shrink_arm_worker.py` (63 Zeilen). Beide sind im Baum, referenziert in `docs/tools_index.md`, `docs/working_rules.md:24`, `tools/size_baseline.json`, `evaluations/PREREG_value_scale_correction.md`. Zwei weitere derselben Bauform fuer Arm 4: `tools/paired_arena_plate_ab.py` (269) und `_plate_arm_worker.py` (61).

### Kopplung
Keine Serde-/Manifest-Kopplung. `tests.rs:3420` ist nur noch ein Abschnittskommentar ("Task #78 ... Platzhalter-Kalibrierung") ohne Test. Die 5 Shrink-Tests sind entfernt.

### Prereg / Verdikt
Kein eigenes Prereg. Befund im Code-Kommentar `leaf_value.rs:~185-203`: gepaarter A/B 2026-07-23, 100 Spiele je Arm, ON 50:50 gegen OFF 61:39, McNemar p=0,117 (zitiert aus dem Kommentar, ungeprueft gegen `evaluations/STATUS.md`, das gibt es nicht mehr). Beleg-Verweis in `evaluations/TASK_NUMBER_REGISTRY.md`, `PREREG_value_scale_correction.md` (betrifft `MOSAIC_VALUE_CAL_A/B`, ein anderer Arm).

### Rueckbau-Risiko
Null: `apply_value_shrink` gibt bei `false` `value` unveraendert zurueck (`leaf_value.rs:~237-240`), `root_report.rs` nimmt `blended_raw`. Compilerverhalten: Konstante `false`, Zweig wird wegoptimiert; das Ergebnis ist bitgleich. Einziges Risiko ist ein Tippfehler in der Klammerung bei `leaf_eval.rs:425`.

---

## Arm 4: Wertungsplatten- und Ownership-Shaping in der Suche

**Urteil: tot im Hauptpfad, aber der mit Abstand verflochtenste Arm.** Alle Knoepfe Default aus (Grundmenge: Env-Lesen; `rg MOSAIC_WERTUNG|MOSAIC_OWNERSHIP_W|MOSAIC_OWNERSHIP_GEW|MOSAIC_OWNERSHIP_SCALE|MOSAIC_OWNERSHIP_CONJ|MOSAIC_TILING_W` in `tools/`, `engine/py`, Wurzel-`*.py`, `models/*.recipe.json`, `models/*.spec.json`: **0 Treffer**; nur Rust, Preregs, `docs/`). Keine SearchConfig-/Spec-Felder.

### Nur fuer diesen Arm (`shaping.rs`, 1087 Zeilen gesamt)
| Stelle | Inhalt | Zeilen |
| --- | --- | --- |
| `shaping.rs:109-232` | Task-#93-Plattenshaping: `PLATE_SHAPING_SCALE/_WEIGHT/_ENABLED` (`cfg!(feature = "plate_shaping")`, `Cargo.toml:44`), `plate_shaping_delta`, `apply_plate_shaping`, `plate_shaping_marginal` | ~125 |
| `shaping.rs:234-800` | Wertungs-Shaping: `WERTUNG_SHAPING_*`, `scoring_shaping_weight(s)`, `scoring_shaping_alphas`, `scoring_floor_weight`, `tiling_weight` (`MOSAIC_TILING_W`), `tiling_potenzial`, `scoring_round_gain`, `scoring_scale_profile_active`, `scoring_scale_for_round`, `apply_scoring_shaping_full`, `apply_scoring_shaping`; Partie-Streuung `GAME_WEIGHT`, `set_game_shaping_weight`, `with_game_scatter_suspended`, `scoring_scatter_max` | ~560 |
| `shaping.rs:802-1060` | Ownership-Shaping: `ownership_weight(s)`, `ownership_scale`, `apply_ownership_shaping_full`, `apply_ownership_shaping`, `ownership_conj`, Warnungen | ~260 |
| `shaping.rs:1070-1087` | `UNLOCK_SHAPING_WEIGHT/_BETA` | ~18 |
| `lib.rs:2396-2510` | PyO3 `scoring_shaping_e_json`, `ownership_ek_plate_points_json` (Python-Aufrufer: **0**; nur `docs/`, `night_run_20260902.md`, Preregs) | ~115 |
| `net_mcts.rs:26-34` | `use`/`pub use`-Zeilen fuer die obigen | 9 |

### Zweige im Hauptpfad
- `node.rs:886` `apply_plate_shaping`, `:894` `apply_scoring_shaping`, `:901` `apply_ownership_shaping(today_value, &state, &ownership)`.
- `leaf_eval.rs:424-428` `apply_ownership_shaping(apply_scoring_shaping(...), state, &own_map)`. `own_map` ist der Ownership-Kopf-Output, der ueber `make_node`/`net_leaf_eval` mitgereicht wird. Er hat weitere Nutzer (Envelope-Modus 3, Tiling-Pol); den Kopf-Durchlauf also nicht mit entfernen.
- Streuung je Partie: `self_play.rs:663-668` (Hauptpartie), `:795-800` (Ausflug), `:932-937` (Playout); Kommentare `self_play.rs:298,386-394,656`. `round_transition_deep.rs:688,723,756,816` (4x `with_game_scatter_suspended`), `:1190-1225` (ein Test, der `set_game_shaping_weight` nutzt). `engine/examples/self_play_throughput_probe.rs:190-192` (`scoring_scatter_max`, `set_game_shaping_weight`, `game_weight_from_seed`).
- `shaping.rs:26-27` importiert `read_f64_env`, `floor_penalties`, `FLOOR_SHAPING_SCALE`, `scoring_progress`.

### Knoepfe (alle `Aktiv`/`Diagnose`, Default aus; `knob_registry.rs`)
`MOSAIC_WERTUNG_SHAPING_W` (`:77`, 0.0), `_WERTUNG_ALPHA` (`:78`, 2.0), `_WERTUNG_ROUND_GAIN` (`:79`, 0.0), `_WERTUNG_FLOOR_W` (`:80`, 0.0), `MOSAIC_TILING_W` (`:81`, 0.0), `_WERTUNG_SCALE_PROFILE` (`:82`, aus), `_WERTUNG_STREUUNG_MAX` (`:83`, 0.0), `MOSAIC_OWNERSHIP_W` (`:84`, 0.0), `_OWNERSHIP_GEW` (`:85`), `_OWNERSHIP_SCALE` (`:86`), `MOSAIC_OWNERSHIP_CONJ` (`:148`). Bereits `Tot`: `MOSAIC_UNLOCK_SHAPING_W`/`_UNLOCK_BETA` (`:243-244`, Warn-Stub `shaping.rs:478-481`; Test `knob_registry.rs:548` verlangt Status `Tot`).

### Kopplung (hier liegt das Risiko)
- **Geteilt mit lebendem Code:** `game_weight_from_seed` (s.o. Befund 5), `sigmoid` (`shaping.rs:912`; Nutzer `self_play/tiling_resolve.rs:229`, `lib.rs:2495,2501`), `derive_search_seed`, `START_TILE_STREAM`, `START_SEARCH_STREAM` (`net_mcts.rs:31-34` re-exportiert, Nutzer in `self_play/*`, ungeprueft vollstaendig).
- **Geteilt mit Tiling-Zugwahl (`MOSAIC_TILING_PLATTEN_W`, `MOSAIC_OWNERSHIP_TILING_W`, beide `Aktiv`, Default 0.0, `knob_registry.rs:143,147`):** `tiling_solver.rs:1590-1591` ruft `scoring_shaping_alphas()` und `scoring_round_gain()`; `tiling_solver.rs:1598` ruft `scoring::scoring_progress_per_criterion`; `self_play/tiling_resolve.rs:210-229` nutzt `ownership_tiling_weight` und `sigmoid`. Wer `scoring_shaping_alphas`/`scoring_round_gain` loescht, muss `tiling_solver.rs` mitnehmen oder die zwei Leser dorthin verlegen. Ob der Tiling-Arm selbst tot ist, ist **nicht Teil dieses Auftrags und ungeprueft**.
- **Manifest/Python:** keine. `engine_config_json` fuehrt die Shaping-Knoepfe nicht (`rg MOSAIC_WERTUNG lib.rs`: 0). Kein Spec-Feld.
- `scoring.rs:160` (Elo-Anker) und `scoring.rs:254,271` (`scoring_progress_per_criterion`, `_alpha`): **nicht anfassen** (`scoring.rs:295-296` nennt `MOSAIC_WERTUNG_SHAPING_W` im Kommentar).
- `Cargo.toml:44` Feature `plate_shaping` (leer, Default aus). `tools/check_conventions.py:519` nennt den Test `plate_shaping_disabled_search_matches_pre_task93_tree` als "bekannten Treffer"; der Test ist geloescht, Kommentar nachziehen.
- Doku-Kopplung: `docs/knobs.md` (generiert).

### Prereg / Verdikt
`PREREG_scoring_plate_injection.md`: ENTSCHIEDEN, NEGATIV (Sweep 2026-08-11, Vertikale 0,70 auf 1,05 Plattenpunkte; N7 nach 2 von 25 Zellen abgebrochen). `PREREG_shaping_scale_per_round.md`: ENTSCHIEDEN, rundenblinder Nenner als Erklaerung ausgeschieden (Siege 284:295, p=0,34, n=407 Seeds). `PREREG_ownership_consumer.md`: UEBERHOLT, Verbraucher gebaut und in allen Formen negativ (`PREREG_ownership_coupling/_conjunction_terms/_reachability_target`, par.14). Kein Loeschverbot (per `rg loeschverbot` in den drei Dateien: keine Fundstelle). Zugehoerige weitere Preregs: `PREREG_ownership_corpus.md` (ENTSCHIEDEN, Tor A bestanden; der Kopf **lebt** fuer Envelope/Tiling).

### Reste im Testcode
`net_mcts/tests.rs:3463` (`scoring_shaping_disabled_by_default_is_exact_identity`), `:4996` (`ownership_shaping_is_exact_identity_by_default`), 25+5 Shaping-Tests sind entfernt. `round_transition_deep.rs:1190-1225` (Test zu `set_game_shaping_weight`).

### Rueckbau-Risiko (Bitgleichheit)
Gering fuer Zahlen, mittel fuer Aufwand. `apply_scoring_shaping_full` steigt bei `ws` alle 0, `floor_w == 0`, `tiling_w == 0` mit `return value` aus (`shaping.rs:676-678`), `apply_ownership_shaping_full` bei `w_own == 0.0` (`:971-973`), `apply_plate_shaping` bei `!PLATE_SHAPING_ENABLED` (`:181`). Die Streuung ist ein reiner Hash ohne RNG-Zug (`game_weight_from_seed` ist SplitMix64, siehe `asym_preference.rs:75-83`). Entfernen aendert also weder Werte noch RNG-Strom. Reihenfolge-Falle: `leaf_eval.rs:424-428` ist ein verschachtelter Ausdruck mit Arm 3.

---

## Arm 5: Asym-Vorzug (`MOSAIC_ASYM_VORZUG`)

**Urteil: tot.** Gesetzt: nirgends (`rg 'MOSAIC_ASYM_VORZUG|asym_vorzug|asym_preference'` in `tools/`, `engine/py`, Wurzel-`*.py`, `models/`: 0 Treffer; nur Rust, Preregs, `docs/knobs.md`). Kein Spec-Feld, kein Manifest-Schluessel, keine Python-Spiegelung.

### Nur fuer diesen Arm
| Stelle | Inhalt |
| --- | --- |
| `self_play/asym_preference.rs:51-95` | `asym_preference_active` (OnceLock auf `MOSAIC_ASYM_VORZUG`), `asym_preference_side` (lokaler Distinguisher `0xA5A5_A5A5_A5A5_A5A5`) (~45 Zeilen) |
| `self_play/net_game.rs:213-224,336,371-377` | Seitenwahl `preference_p0/p1`, Zaehler `greif_counter`, Logzeile `[asym_vorzug]` |
| `self_play/loop_config.rs:138-146` | Feld `preference_hits: Option<&Cell<[u64;2]>>`; gesetzt `None` in `self_play.rs:215`, `self_play/arena.rs:349,553`, `self_play/tests.rs:413,474,589` |
| `self_play/game_loop.rs:352-362` | Zaehlung `cfg.preference_hits` |
| `self_play/review_2026_09_26_tests.rs:26,44` | lokaler Distinguisher in der Eindeutigkeitsliste |
| `knob_registry.rs:152` | `MOSAIC_ASYM_VORZUG`, Diagnose, Default "aus" |

**Bleibt:** `builder_drafting_preference` (`asym_preference.rs:7-13`, Kette Provokation/Spaltenbau/Plattenbauer; alle drei sind bei unbesetzten Knoepfen No-Ops), `seed_state_fixup` (`:42`, Hauptpfad, hat nichts mit dem Arm zu tun), und `NetSelfPlayAgent.preference: true` fuer beide Seiten als Default (`net_game.rs:254,266`).

### Prereg / Verdikt
`PREREG_asymmetric_curriculum.md`: ENTSCHIEDEN, "kein Signal (k1-Rate 12,2 % = Grundrate), kein Siegverlust (199 gegen 205 von 407)", par.14-17. Kein Loeschverbot gefunden (`rg loeschverbot`: keine Fundstelle).

### Reste im Testcode
Nur die Distinguisher-Liste (`review_2026_09_26_tests.rs:44`) und `preference_hits: None` in sechs Struct-Literalen. Test-Review hat keinen eigenen Asym-Vorzug-Test gelistet (ungeprueft).

### Rueckbau-Risiko
Sehr gering. Bei `asym == false` wird kein Zufall gezogen; `preference_side = None`, beide `preference` = `true` (`net_game.rs:222-224`). Der Zaehler laeuft nur bei gesetztem `preference_hits`.

---

## Arm 6: Tau-Tiebreak

**Urteil: gespalten.** Siehe Befund 1.

| Teil | Status | Beleg |
| --- | --- | --- |
| Modus 2 (`tau_tiebreak_q = 2`, bestes Q der Halving-Ueberlebenden) | **LEBT** | 12 von 41 Rezepten setzen `common.tau_tiebreak_q: 2`, u.a. `entity_g3_generation.recipe.json:8`, `entity_g4_generation_probe.recipe.json:10`, `entity_g4_st_smoke.recipe.json:8`; `expect_engine_config.tau_tiebreak_q: 2` im selben Rezept (`:37,58`); `PREREG_asymmetric_selfplay.md` par.5e3 waehlt Modus 2 (Siegquote Knopfseite 0,755 [0,715; 0,795], n=200 Partien je Klasse) |
| Modus 1 (`TAU_TIEBREAK_Q_VISITS_THEN_Q`) | tot als eigener Wert; `visits_then_q_index` bleibt (Rueckfall von Modus 2 und `deterministic`-Zweig, `net_drafting_policy.rs:216-218`) | nur `v35_probes2.recipe.json:45-50,64-65,74-79,...` |
| `MOSAIC_TAU_TIEBREAK_SIDE` (Seitenknopf, `tiebreak_side`) | **tot** | `1`/`true` nur in `v35_probes2.recipe.json:44,49,59,64`; alle anderen 11 Rezepte tragen `tau_tiebreak_side: 0` in `expect_engine_config` |

### Nur der tote Teil (Seitenknopf plus Modus 1)
- `self_play/tau_tiebreak.rs:34-127`: `parse_side_flag`, `TIEBREAK_SIDE_DISTINGUISHER`, `tau_tiebreak_side_enabled`, `tiebreak_side_for`, `tiebreak_side_configs`, `tiebreak_side_conflict` (~95 Zeilen). Die erste Haelfte (`side_search_configs`, `:14-32`) ist Klasse W / Hauptpfad und bleibt.
- `self_play.rs:501-520` (Konfliktpruefung und Seitenzuweisung), `self_play/net_game.rs:237-243,358` (`tiebreak_on`, `tiebreak_side_configs`), `self_play/loop_config.rs:214-218` (`tiebreak_side: Option<usize>`; `None` in `self_play.rs:228`, `arena.rs:360,564`, `tests.rs:420,481,596`), `self_play/game_loop.rs:1162-1190` (Stempel `tiebreak_side` auf jeden Record), `self_play/leaf_sample.rs:47-57` (Konfliktliste), `lib.rs:1148` (`tau_tiebreak_side` im Manifest), `review_2026_09_26_tests.rs:36`.
- `self_play/tests.rs:2082-2154` (`tau_tiebreak_mode1_...`, `..._mode2_...`: **Modus 2 Test bleibt**).
- Python: `selfplay_knobs.py` Zeilen 111,144-145,194-195,356-399,445-446,479-480,498-499,564-565; `self_play.py:76-77,218-219,238,343-345,793-811,874-875`; `tools/probes/selfplay_cost_profile.py:52-53` (setzt `SIDE=0`, `Q=2`); `tools/tests/test_selfplay_manifest_flags.py:60-61`; `tools/tests/test_window_key_covers_data_knobs.py:95-98`.

### SearchConfig/Spec-Felder und Knoepfe
`tau_tiebreak_q` (`search_config.rs:240-250`, from_env `:759`, KNOWN_FIELDS `:868`, Parser `:1206-1230`, Ctor `:1803`; `knobs.rs:527-580`; `lib.rs:1145`; `spec_env.py:86`). Registry: `MOSAIC_TAU_TIEBREAK_Q` (`:90`, Diagnose, Default 0), `MOSAIC_TAU_TIEBREAK_SIDE` (`:93`, Diagnose, Default 0). Spec-Feld `tau_tiebreak_q`: **0 der 152 Specs** (`rg`), wirksam kommt der Wert aus dem Rezept ueber `--tau-tiebreak-q`/Env.

### Kopplung
- **Rezept-Wache bricht:** 12 Rezepte tragen `tau_tiebreak_side` in `expect_engine_config` (Zahl der Fundstellen je Datei: g3_einpass_smoke 4, v35_probes2 10, g3_sims_information 2, b28_calibration 2, g3_generation 5, b28_offset_cause 8, b87_fit 4, g2_generation 2, g2_generation_no_deviate 2, g4_generation_probe 3, g4_st_smoke 4, gen1_tessa 1). Entfernt man den Schluessel aus `engine_config_json` (`lib.rs:1148`), meldet `check_engine_config` (`tools/recipe_config.py:805-808`) "fehlt in engine_config" und der Lauf bricht vor dem ersten Spiel ab (`self_play.py:272-276`). Deshalb: **erst alle Rezept-Eintraege entfernen, dann den Schluessel.**
- Rezepte mit `tau_tiebreak_side` sind auch Testdaten (`tools/tests/test_recipe_config.py`, ungeprueft welche).
- Der Seitenknopf kollidiert mit Klasse W und Ausflug (`tiebreak_side_conflict`), hat also Querbezug zu `dome_dice`/`excursion`-Pruefungen in `self_play.rs:501-520`.
- Records: Feld `tiebreak_side` wird in alten Korpora gelesen? `tools/corpus_sanity_check.py:54` nennt es als Beispiel; ob ein Leser es braucht, ist ungeprueft.

### Prereg / Verdikt
`PREREG_asymmetric_selfplay.md`: ENTSCHIEDEN, nicht mehr verfolgt (Projektabschluss 2026-10-09, par.9); "Q-Stichentscheid Modus 2 sind im v35-Sockel umgesetzt". Frage 3 (par.5e3): beide Modi bestehen, Modus 2 gewaehlt. Verdikt-Text fuer den Seitenknopf selbst ist ein Messwerkzeug, kein Rezept.

### Rueckbau-Risiko
Seitenknopf: gering, `tiebreak_side_configs` ist bei `enabled = false` die Identitaet (`tau_tiebreak.rs:81-83`), kein RNG-Zug (`:67`, Hash). Modus 1 entfernen wuerde Konfigurationen mit `tau_tiebreak_q 1` abweisen, das lebt nur in `v35_probes2.recipe.json`. **Modus 2 nicht anfassen** (Hauptpfad der Erzeugung g3/g4, `RootOwnStats` und `halving_min_visits` laufen sonst ins Leere).

---

## 7. Abhaengigkeitsgraph der Arme

```
Arm 1 Denial ----(select_final_root_child)----> Hauptpfad Zugwahl (bleibt, umziehen)
   |  \--(opponent_demand_acute, disruption_score, floor_line_growth)--> plate_builder_v3 (hv3, Lage ungeklaert)
   \----(provocation.rs bleibt wegen remaining_colors/still_reachable_colors: features.rs, serialize.rs)

Arm 3 Value-Shrink ==(gleicher verschachtelter Ausdruck)== Arm 4 Shaping  [leaf_eval.rs:424-428]
Arm 4 --(game_weight_from_seed)--> Arm 5, Arm 6, dome_dice (lebt)           [shaping.rs:344]
Arm 4 --(scoring_shaping_alphas, scoring_round_gain, sigmoid)--> tiling_solver.rs / tiling_resolve.rs (Tiling-Arm, ungeprueft)
Arm 4 --(scoring_progress)--> scoring.rs:160 ELO-ANKER (nicht anfassen)
Arm 5 <-> Arm 6 : beide Schalter in LoopConfig (preference_hits, tiebreak_side), beide Distinguisher in review_2026_09_26_tests.rs,
                  beide Hash ueber game_weight_from_seed, net_game.rs:213-243 nebeneinander
Arm 2 <-> Arm 6 : beide SearchConfig-Felder + KNOWN_FIELDS + spec_env.py + engine_config_json (lib.rs:1134-1148)
Arm 2 <-> Arm 1 : nur Kommentar (moon_order.rs:119), kein Code
Arm 2 --(unique_moon_orders, plackett_luce_prob)--> node.rs:311 Fan-out (Hauptpfad, bleibt)
```

## 8. Empfohlene Rueckbau-Reihenfolge

1. **Arm 3 (Value-Shrink) plus Feature `plate_shaping`** aus Arm 4 als "Compile-Zeit-Schalter-Paket": 4 Aufrufstellen, 0 Env, 0 Spec; dazu `tools/paired_arena_{shrink,plate}_{ab,arm_worker}.py` (611 Zeilen) archivieren. Der Test `plate_shaping_disabled_search_matches_pre_task93_tree` ist schon weg.
2. **Arm 5 (Asym-Vorzug)**: klein, keine Python-Spiegelung. Vorher entscheiden, wohin `game_weight_from_seed` zieht (ein neutrales Modul neben `derive_search_seed`), weil Arm 4 sonst darueber stolpert.
3. **Arm 1 (Denial E3/E3b und Zaehlmodus)** nach Umzug von `select_final_root_child`; PyO3-Stats-Funktionen und `lib.rs:3473-3480` mit. **`MOSAIC_OPPONENT_DISRUPTION` und das `provocation.rs`-Stueck erst nach Nutzer-Entscheid** (LOESCHVERBOT in zwei Preregs).
4. **Arm 2 (Moon-Nachsuche)**: neun Aufrufstellen als Pass-through entfernen, Felder und KNOWN_FIELDS/`spec_env.py`/`test_window_key_covers_data_knobs.py` im selben Commit; `docs/architecture_reference.md:136` mitziehen. Gleichzeitig die zwei vollstaendigen `SearchConfig`-Literale (`tests.rs:723-790`, `rotation_divergence_910002_probe.rs:80-173`) anfassen und `cargo test --release --no-run` lassen.
5. **Arm 4 (Wertungs-/Ownership-Shaping)**, groesster Brocken: erst klaeren, ob `tiling_solver.rs`/`tiling_resolve.rs` (Tiling-Pole) mitgehen oder `scoring_shaping_alphas`/`scoring_round_gain`/`sigmoid` verlegt werden muessen. Danach `lib.rs`-PyO3-Paar (0 Python-Aufrufer), Streuung in `self_play.rs` (3 Stellen) und `round_transition_deep.rs` (4 Stellen plus 1 Test).
6. **Arm 6 nur der tote Teil (Seitenknopf, Modus 1)**, zuletzt, weil er Python (`selfplay_knobs.py`, `self_play.py`, 3 Tests) und 12 Rezepte beruehrt. Reihenfolge innerhalb: Rezept-Eintraege `tau_tiebreak_side` raus (und `v35_probes2.recipe.json` ggf. archivieren), dann Python-Flag, dann Rust. Modus 2 bleibt.

Bei jedem Schritt: Knopf in `knob_registry.rs` auf `Tot` stellen oder entfernen (Wachen in `knob_registry.rs` beachten), `python tools/generate_knob_docs.py`, Prereg-Kopf nachziehen (CLAUDE.md "Rueckbau gehoert zum Verdikt"), `cargo test --release --no-run` aus `engine/`, danach Anker-Invarianz (`/mosaic-anchor-invariance`). Default-aus-heisst-bitgleich: SHA-256-Beleg ist fuer **Trainingsknoepfe** vorgeschrieben (CLAUDE.md Teil 3); hier ist der Gegenbeleg ein Zug-fuer-Zug-Vergleich einer festen Seed-Reihe auf dem Live-Wheel gegen das Artefakt-Wheel (Anker-Skill).

## 9. Randbefund: weitere Kandidaten ausserhalb der sechs (ungeprueft, nur Hinweis)

- Spec-Pflichtfelder, alle 152 Specs auf Aus-Wert: `implicit_minimax_alpha` (0.0), `long_row_init_shaping_w` (0.0), `score_utility_c` (0.0, `score_utility_b` 20.0). Sie stehen als PFLICHTFELDER in `search_config.rs` (`get_required`, `:~920-935`) und blockieren deshalb jeden Spec-Umbau; `floor_shaping_w` steht in 146 von 152 Specs auf 0.0, der Env-Default 0,3 ist `Aktiv`.
- Env-Knoepfe ohne Spec-Feld in `net_mcts/*`: `round_est_c`, `special_unlock_w` (0 von 152 Specs), `MOSAIC_VALUE_CAL_A/B` (`knobs.rs:~905-918`, ENTSCHIEDEN ohne Wirkung), `MOSAIC_ROUND_TRANSITION_LEAF`.
- `MOSAIC_AGGR_LAMBDA`/`POINTS_UTILITY_W`: GUI-Regler, lebt.
- `tools/size_baseline.json` (Groessen-Ratsche, CLAUDE.md Teil 3) listet Dateien; nach Loeschen neu erzeugen, sonst nur Warnung.
