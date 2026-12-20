# Karte Rueckbau Rust-Kern (column_build, provocation, scoring/shaping, round5/examples/benches)

Stand: 2026-12-20, nur gelesen (git grep, Datei-Lesen). Nichts gebaut, nichts gelaufen.
Pruefstellen als `datei:zeile`. **Zaehlbasis aller Aufrufer-Angaben:** `git grep` ueber getrackte Dateien
(`engine/src`, `engine/examples`, `engine/benches`, `*.py`, `models/*.json`, `tools/`), Einheit = Fundzeile bzw. Datei;
`.claude/worktrees/` ist ausgeschlossen. Zeilenzahlen toter Bereiche sind **Schaetzungen aus Funktionsgrenzen** (Abstand der
`fn`-Startzeilen, enthaelt Doc-Kommentare), nicht gemessen.
Alles, was nicht belegt ist, steht unter "Ungeprueft" (Abschnitt 8).

---------------------------------------------------------------------------------------------------

## 0. Die fuenf Querbefunde, die den Plan bestimmen

1. **hv3 haelt einen Teil des "toten" Codes am Leben.** `plate_builder_v3.rs` (607 Zeilen, hv3 = Huellen-Lehrer, `mcts.rs:98-104`
   `HeuristicVariant::Hv3`) ruft `column_build::cell_value` (`plate_builder_v3.rs:278`), ueber `plate_builder::target_index_generic`
   -> `cells_cost` (`plate_builder.rs:285-286`) `column_build::cell_cost`, und `provocation::opponent_demand_acute` / `floor_line_growth` /
   `disruption_score` (`plate_builder_v3.rs:404,417,422`). Erreichbar nur ueber `variant.is_hv3()` (`drafting_agents.rs:127,213`)
   und `tiling_resolve.rs:317`. **Kein Konsument im Trainingsbetrieb gefunden:** 0 von 152 `models/*.spec.json` setzen hv3
   (150 setzen `"heuristik_variante": "hv1"`, 2 ohne Feld), 0 Treffer `hv3` in `tools/chains` und `models/*.recipe.json`;
   Treffer nur in `tools/freeze_heuristic.py`, `tools/frozen_name_dialect.py`, `selfplay_worker.py:168`. Das eingefrorene Artefakt
   `models/frozen_heuristics/hv3_generator` traegt ein eigenes Wheel (Verzeichnislisting: `*.whl`, `venv`), braucht den
   Live-Code also nicht (Annahme aus dem Listing, nicht gestartet). **Entscheid fuer den Nutzer:** hv3 bleibt (dann bleiben
   `cell_cost`, `cell_value`, `cell_cost_smart`, `special_cost`, `scarcity_surcharge`, die Disruption-Bausteine) oder geht mit
   (dann faellt zusaetzlich `plate_builder_v3.rs`, `heuristic_v3.rs`, ein grosser Teil von `plate_builder.rs`).
2. **LOESCHVERBOT in Preregs** gegen den Rueckbau: `PREREG_opponent_disruption.md:141,303` und `_v2.md:416` ("der Code bleibt STEHEN
   (LOESCHVERBOT)"), `PREREG_provocation.md:1788` (dort nur auf k6-Geometrietest bezogen, `kuppeldraft_vorzug_k6`). Die
   CLAUDE.md-Regel "Rueckbau gehoert zum Verdikt" (Teil 3, 2026-12-13) ist juenger; ein Wiederaufheben muss als Nutzer-Entscheid
   in die Prereg-Koerper (Regel 0 / Rueckwaerts-Pruefung). `docs/test_review_2026-12-19/detail_rust_core.md:54` fuehrt dieselbe
   Frage als offen.
3. **Die Haken im Hauptpfad sind RNG-frei und bei Default No-Op.** Gelesen: keine einzige `rng`-Ziehung ausserhalb von
   `#[cfg(test)]` in `column_build.rs`, `provocation.rs`, `shaping.rs`, `plate_builder_v3.rs` (grep `rng|Rng|random(|shuffle`; die
   4+8 Treffer in column_build/provocation liegen alle in `mod tests`, Zeilen 1203-1212 bzw. 224-236, 806-815). Seed-Setzer
   (`plate_builder::set_game_seed`) schreiben nur thread-lokale Zellen. Der Rueckbau veraendert damit weder Ziehungsreihenfolge
   noch Partie-RNG-Strom.
4. **`scoring_progress` (scoring.rs:160) ist konstruktiv getrennt** von allen Shaping-Schwestern (Kommentar `scoring.rs:186-194`;
   `scoring_progress_alpha`/`_per_criterion`/`unlock_progress_beta` sind eigene Funktionen, kein gemeinsamer Rumpf). Gemeinsam ist
   nur `player_scoring_features` (scoring.rs:868), das auch features.rs:1644, serialize.rs:285, lib.rs:2319, game_loop.rs:1250 lesen.
   Der Anker haengt an `mcts.rs:82` (`player_total`). Rueckbau der Schwestern beruehrt `scoring_progress` nicht, **solange
   `player_scoring_features` und `scoring_progress` selbst nicht angefasst werden.**
5. **Live-Fremdkoerper in toten Dateien:** `shaping.rs` enthaelt Seed-Ableitung, die live ist und die Seitenwahl mehrerer Arme
   bestimmt (`game_weight_from_seed` wird als reiner Hash fuer `asym_preference_side` `asym_preference.rs:83`,
   `dome_dice_side` `dome_dice.rs:280`, `tau_tiebreak_side` `tau_tiebreak.rs:66` benutzt; `derive_search_seed` ~25 Dateien,
   `START_TILE_STREAM`/`START_SEARCH_STREAM`). Diese muessen **bitgleich** in ein neutrales Modul wandern, nicht geloescht werden.
   Ebenso `provocation.rs`: `remaining_colors`, `still_reachable_colors`, `color_index`, `subtract_phantom_tiles` sind lebend
   (features.rs:889,1750,2138; envelope.rs:1273,1372; serialize.rs:272; lib.rs:2318; feature_formula.rs:352-353).

---------------------------------------------------------------------------------------------------

## 1. EINHEIT 1: `engine/src/column_build.rs` (Spaltenbauer, 1292 Zeilen, 4 Tests uebrig)

**Prereg:** `PREREG_provocation.md` Zeile 1: ENTSCHIEDEN (Abnahme >= 7,00 vertikale Plattenpunkte nie erreicht, Max 5,95; §21 "Werkzeug in
Produktion" mit Datum 2026-08-21; die dortigen Verbraucher, Ownership-Lehrkorpus und Asym-Curriculum Arm S mit `MOSAIC_PLATTENBAU=1`, sind
Stand 2026-08-21, **aktueller Nutzer ungeprueft**: 0 Treffer fuer die Knopfnamen in `tools/`, `engine/py`, `models/*.json`, `*.py`).
Weitere: `PREREG_asymmetric_curriculum.md` ENTSCHIEDEN (kein Signal), `PREREG_ownership_corpus.md` ENTSCHIEDEN.

### 1a. Lebend (Aufrufer ausserhalb der Datei und ausserhalb Tests)
| Funktion (Zeile) | Echte Aufrufer | Zeilen (Schaetzung) |
|---|---|---|
| `cell_is_completable` 519 | `features.rs:2144`, `serialize.rs:277`, `envelope.rs:469,1031,1186`, `lib.rs:2323`, `plate_builder.rs:726` | ~26 |
| `column_is_completable` 462 | `lib.rs:2325` (PyO3 `plate_completability_json`, Python: `engine/py/reach_target.py:67,93`, 3 Sonden) | ~57 |
| `cell_cost` 233, `slot_neighbours` 256, `scarcity_surcharge` 286 (+`ENGPASS_MAX` 284), `special_cost` 315 | `plate_builder.rs:286` (`cells_cost`) -> `target_index_generic` -> `plate_builder_v3` (hv3) und die generischen Bauer | ~105 |
| `cell_cost_smart` 339, `special_neighbour_cells_always` 363 | `plate_builder.rs:321, 906, 918` (Diagonalen-/Eckenbauer, plate_builder-Knopf) | ~42 |
| `cell_value` 836 (+`JACKPOT_WERT` 827) | `plate_builder.rs:742`, `plate_builder_v3.rs:278` | ~44 |
Damit bleibt nach einem reinen Spaltenbauer-Rueckbau eine Rest-Datei von **~300 Zeilen** (Schaetzung) uebrig (heute 4 Tests, Zeilen
1198-1292). Reicht hv3 + plate_builder mit, schrumpft sie auf `cell_is_completable`/`column_is_completable` (~85 Zeilen, laut Review
`features.rs:2071`-Begruendung) und sollte umziehen (z.B. nach `supply`-nahem Modul), weil der Dateiname dann luegt.

### 1b. Tot (nur der Spaltenbauer-Knopf braucht es), ~900 Zeilen (Schaetzung)
`active_env` 76, `AKTIV_OVERRIDE`/`set_active_override_for_test` 90-105, `is_active` 107 (Aufrufer nur `plate_builder.rs:173,237`),
`safety_net_env/_active` 132/160, `jackpot_env/_active` 149/164, `special_env/_active` 174/185, `column_cost` 222 (nur Test
`plate_builder.rs:1429`), `SPALTEN_TOLERANZ` 381, `choose_column` 397, `PARTIE_SEED`/`LETZTER_WECHSEL`/`LETZTER_JACKPOT` 409-430,
`set_game_seed` 440 (Aufrufer nur `plate_builder.rs:144`; `plate_builder` hat eigenen `PARTIE_SEED`, `plate_builder.rs:132`),
`choose_best_completable_column` 545, `target_column_for_player` 568, `index_from_seed` 616, `target_column` 634, `preference_move` 648,
`special_neighbour_cells` 692, `special_neighbour_cells_for_list` 703, `cells_column_list` 718, `overpresence_preference` 746
(bereits `#[allow(dead_code)]`, "GEBAUT+GEMESSEN, aber NICHT verkettet"), `preference_tiling_step` 790, `slot_score` 871,
`preference_dome_choice` 907, `combination_has_jackpot` 1014, `trace_env/_is_active` 1035/1046, `offer_summary` 1055,
`no_preference_reason` 1089, `trace_line` 1133.
**Achtung, Verhaltens-Koppelung beim Streichen der Knopf-Funktionen:** `special_cost` liest `special_active()` (315-318: bei AUS Alt-Formel
`0,3 + 0,8*n`), `cell_value` liest `jackpot_active()` (836ff.: AUS = 2,5, EIN = `JACKPOT_WERT` 4,0). Beim Rueckbau werden beide Pfade
auf den **AUS-Zweig festgeschrieben** (= heutiger Default; hv3/plate_builder-Bauer laufen sonst bitgleich weiter). Das ist die
einzige Stelle in der Datei, an der "Knopf entfernen" eine Konstante statt eines Zweigs bedeutet.

### 1c. Hauptpfad-Haken (alle bei Default No-Op)
- `tiling_solver.rs:1938-1940` `column_build::preference_tiling_step` in `best_first_step_exact_or_valued_envelope` (aufgerufen von
  `self_play/tiling_resolve.rs:328`, `py.rs:1416`): frueher Ausstieg `if !is_active() return None` (`column_build.rs:791-793`, gelesen).
- `plate_builder.rs:172-175, 236-239` `active_builder` -> `SpaltenbauerLegacy` (196-217).
- `self_play/game_loop.rs:579-590, 976-982` `column_build::trace_line` hinter `pcfg.column_build_trace` (nur Netz-Seite der Arena,
  `arena.rs:296`; ohne `MOSAIC_SPALTENBAU_TRACE` liefert `trace_line` `None`). Feld `column_build_trace` steht in `loop_config.rs:43`,
  `arena.rs:296,317,517,541`, `net_game.rs:277,300`, `self_play.rs:188`, `self_play/tests.rs:394,455,570`, `drafting_agents.rs:36` (Kommentar).
  Beim Entfernen: Feld UND `tiling_preference_candidate` (game_loop.rs:878-882) mit.
- `self_play.rs:684, 801, 938` und `arena.rs:426,435,608,617,740,749`: `plate_builder::set_game_seed` (RNG-frei, siehe Querbefund 3).
- `lib.rs:2287-2335` `plate_completability_json` bleibt (lebend); nur Doc-Kommentare nennen `column_build.rs:563/643`.

### 1d. Knoepfe
| Knopf | Lesestelle | Default | Registry | Setzer |
|---|---|---|---|---|
| `MOSAIC_SPALTENBAU` | `column_build.rs:78` (OnceLock) | aus | `knob_registry.rs:171` Diagnose | 0 in `tools`, `engine/py`, `models/*.json`, `*.py`; 11 Preregs (nur Text) |
| `MOSAIC_SPALTENBAU_SICHERHEITSNETZ` | `:134` | aus | `:172` Diagnose | wie oben |
| `MOSAIC_SPALTENBAU_JACKPOT` | `:151` | aus | `:173` Diagnose | wie oben |
| `MOSAIC_SPALTENBAU_SPECIAL` | `:176` | aus | `:174` Diagnose | wie oben |
| `MOSAIC_SPALTENBAU_TRACE` | `:1037` | aus | `:189` Diagnose | wie oben |

**Registry-Mechanik (gelesen):** `knob_registry.rs` hat zwei Waechtertests: `all_mosaic_env_vars_in_code_are_registered` und
`registered_non_dead_knobs_exist_in_code` (ein nicht-toter Eintrag ohne LESESTELLE im Code ist ein Testfehler). Nach dem Code-Rueckbau
muss der Eintrag also auf `KnobStatus::Tot` (Muster `MOSAIC_AGGR_OWN_Q_EPS`, `knob_registry.rs:242`, Commit `4d8aa7aa`) oder ganz
weg. **Test `mandated_statuses_are_recorded` (knob_registry.rs:~534-547) pinnt `MOSAIC_SPALTENBAU`, `MOSAIC_PLATTENBAU`,
`MOSAIC_PROVOKATION_SPALTE` als `Diagnose`** und bricht beim Umstellen: mitaendern.

### 1e. PyO3 / Python
Nichts an `column_build` selbst exportiert; nur `plate_completability_json` (lebend, 4 Python-Nutzer: `engine/py/reach_target.py`,
`tools/probes/column_build_structural_probe.py`, `reachability_count_gap.py`, `triangle_hull_coverage_probe.py`). Die Sonde
`column_build_structural_probe.py` wird in CLAUDE.md Teil 4 (Standard-Kennzahlen) genannt: Name bleibt, sie liest nur das Arena-Log
(`arena.rs:223-224`) und `plate_completability_json`, **nicht** den `[SB]`-Trace (0 Treffer `[SB]` in der Sonde und in
`tools/analyze_game_log.py`).

---------------------------------------------------------------------------------------------------

## 2. EINHEIT 2: `engine/src/provocation.rs` (1016 Zeilen, 6 Tests uebrig) und die Vorzugskette

**Prereg:** `PREREG_provocation.md` ENTSCHIEDEN (siehe 1); `PREREG_opponent_disruption.md` ENTSCHIEDEN 2026-08-15, ABLEHNUNG, LOESCHVERBOT;
`PREREG_opponent_disruption_v2.md` UEBERHOLT 2026-08-18, "nichts gebaut", LOESCHVERBOT (Z.416).

### 2a. Lebend
| Funktion (Zeile) | Aufrufer |
|---|---|
| `remaining_colors` 453 (+`subtract_phantom_tiles` 518, Phantom-Abzug A2) | `features.rs:1750,2140`, `envelope.rs:1273,1372`, `serialize.rs:272`, `feature_formula.rs:352`, `plate_builder.rs` (4x), `plate_builder_v3.rs`, `column_build.rs` |
| `still_reachable_colors` 551 | `features.rs:889,2138`, `lib.rs:2318`, `feature_formula.rs:353`, `column_build.rs:599` |
| `color_index` 591 | `pending_stage.rs` (3x), `self_play/moon_order.rs`, `self_play/start_placement.rs`, `lib.rs:2364`, `plate_builder*.rs` |
| `opponent_demand_acute` 676, `floor_line_growth` 697, `disruption_score` 716 | `net_mcts/denial.rs:455,460,474` (`color_denial_probe_with`, Knopf `MOSAIC_COLOR_DENIAL_PROBE_Z`, Diagnose, `knob_registry.rs:97`) **und** `plate_builder_v3.rs:404,417,422` (hv3) |
Rest-Datei bei vollem Knopf-Rueckbau, hv3 + Denial-Sonde bleiben: ~350-400 Zeilen (Schaetzung); gehoert dann nach `supply.rs` o.ae.
(Dateiname `provocation` luegt). Faellt hv3 UND die Denial-Sonde (`net_mcts/denial.rs`, anderer Kartierer), bleiben nur die vier ersten Zeilen der Tabelle.

### 2b. Tot (~450 Zeilen ohne die Test-Module 218-296 und 801-1016, Schaetzung)
- Beschneidungsmodus: `Modus` (33ff.), `mode_env` 47, `MODUS_OVERRIDE`/`set_mode_override_for_test` 78-90, `mode` 92, `AUTO_SPALTE` 102,
  `set_target_column_seed` 125 (`#[allow(dead_code)]`, "bewusst unverdrahtet"), `column_from_seed` 135 (dito), `target_column` 145,
  `required_color_for` 161 (nur `prune_moves`:189), **`prune_moves` 180**.
- Vorzugsmodus: `preference_column` 297 (Aufrufer `tiling_solver.rs:1809` + eigener `preference_move`), `preference_move` 337,
  `preference_move_for_column` 349 (Aufrufer nur `column_build.rs:650`).
- Stoerung: `disruption_active_env/_active` 602/617 (+`DISRUPTION_OVERRIDE`-Zweig, laut Review-Stage2 schon entfernt), `opponent_demand` 642 (nur
  intern `:780`), `preference_move_for_color` 732 (nur intern `:798`), `disruption_preference` 773 (Aufrufer nur `plate_builder.rs:262`).

### 2c. Hauptpfad-Haken, alle bei Default No-Op
- **`validation.rs:269`: `crate::provocation::prune_moves(state, moves)` am Ende von `generate_valid_moves`** (gelesen, Z.263-269). Das ist die
  heisseste Stelle (Generator fuer Suche, GUI, `game::current_player_can_move`, Hv1-Anker). Bei Default laeuft `mode()` -> OnceLock, dann `return moves`
  (`provocation.rs:181-184`). Entfernen = Durchreichung entfaellt, Rueckgabewert identisch; **Pflichtpruefung Anker-Drift** (Skill
  `/mosaic-anchor-invariance`), weil die Stelle in jedem Zug des Hv1-Ankers liegt.
- `tiling_solver.rs:1777-1850` `preference_tiling_step` + `preference_tiling_step_for_column` (pub(crate), Aufrufer nur `column_build.rs:800` und
  `tiling_solver.rs:1810`) plus Hook `tiling_solver.rs:1938-1943` (zwei `if let Some(step) = ...`). ~80 Zeilen mit.
- **Vorzugskette** `provocation::preference_move -> plate_builder::drafting_preference -> plate_builder::dome_preference`:
  1. `self_play/asym_preference.rs:9-13` `builder_drafting_preference` (Aufrufer `drafting_agents.rs:273,345,429`, `lib.rs:1812`),
  2. `arena.rs:899-901`, `stage3.rs:453-455` (dieselbe Kette inline).
  Wirkung heute: **in jeder Netz-Arena und jedem Self-Play laeuft die Kette bei `preference: true` einmal je Drafting-Entscheid und liefert `None`**
  (Standard `preference: true` beidseitig: `arena.rs:287,491,493`, `net_game.rs:254,266`). Liefert sie je `Some`, wird die Suche UMGANGEN
  (`drafting_agents.rs:439-441`). Beim Rueckbau werden `DraftingDecision::preference`, `preference_hits`, `[asym_vorzug]`-Log (`net_game.rs:375`),
  `d.preference.is_none()`-Bedingungen (`game_loop.rs:359,416,507,521,586`) mit zu behandeln. **Das ist Self-Play-Verdrahtung (anderer Kartierer);
  hier nur als Abhaengigkeit.**
- Weitere Aufrufer in Tests: `self_play/tests.rs:2182-2246` `provocation_default_off_is_always_a_superset_over_seeds_and_rounds` nutzt
  `set_mode_override_for_test`/`Modus` (faellt mit `prune_moves`).

### 2d. Knoepfe
| Knopf | Lesestelle | Default | Registry | Setzer |
|---|---|---|---|---|
| `MOSAIC_PROVOKATION_SPALTE` | `provocation.rs:49` | aus | `knob_registry.rs:191` Diagnose (im Pin-Test!) | 0 in Tools/Modellen; 2 Preregs |
| `MOSAIC_VORZUG_SPALTE` | `provocation.rs:299` | aus | `:192` Diagnose | 0; 3 Preregs |
| `MOSAIC_OPPONENT_DISRUPTION` | `provocation.rs:604` | aus | `:193` Diagnose | 0; 3 Preregs |
| `MOSAIC_PLATTENBAU` (Nachbar, `plate_builder.rs:83`) | | aus (0..8/auto) | `:190` Diagnose (im Pin-Test!) | 0; 11 Preregs |
| `MOSAIC_ASYM_VORZUG` (Nachbar, `asym_preference.rs`) | | aus | `:152` Diagnose | 0; 4 Preregs |
`docs/knobs.md` (generiert, Zeilen 82-93 und 262-282) fuehrt alle; `tools/check_conventions.py` Regel 6 blockt beim Commit, wenn `docs/knobs.md` nach
Registry-Aenderung nicht neu erzeugt ist (`tools/generate_knob_docs.py`).

### 2e. PyO3 / Python
Keine PyO3-Funktion exportiert `provocation`. Sichtbar fuer Python: das JSON-Feld **`"preference"`** in `net_search_root_report_states_json_batch`
(`lib.rs:1819,1840` aus `builder_drafting_preference`). Python-Leser: `tools/probes/single_pass_target_quality_probe.py:274,376,391`. Beim
Rueckbau Feld entweder konstant `null` lassen oder in der Sonde streichen.

---------------------------------------------------------------------------------------------------

## 3. EINHEIT 3: `scoring.rs` (1421 Z., 14 Tests) und `shaping.rs` (1087 Z., 0 Tests)

**Anker, nicht anfassen:** `scoring_progress` 160-185 (Aufrufer `mcts.rs:20,82` = `player_total`, ferner `self_play.rs:43`, `self_play/stack_draw.rs:29`,
`tiling_solver.rs:908,919,2405`, `shaping.rs:27,153-154`), `calculate_end_scoring` 129, `player_scoring_features` 868, `player_line_features` 984,
`score_*`/`build_grid`/`collect_spaces`/`row_unique_colors` (704-845), `ALL_SCORING_TILES`/Zieher 16-100, `ownership_index_for_grid` 432
(Aufrufer `envelope.rs:920`, `tiling_solver.rs:1613`), `OWNERSHIP_FIELDS` 412 (Aufrufer `lib.rs`, `tiling_resolve.rs`, `tiling_solver.rs`).

### 3a. scoring.rs: Shaping-Anteile und ihre echten Konsumenten
| Funktion (Zeile) | Konsument ausserhalb scoring.rs | Hinter welchem Knopf / Status |
|---|---|---|
| `scoring_progress_alpha` 271, `scoring_progress_per_criterion` 254 | `shaping.rs:755`, `tiling_solver.rs:1598` (`ownership_tiling`), `lib.rs:2429` (PyO3 `scoring_shaping_e_json`) | `MOSAIC_WERTUNG_SHAPING_W` (Default 0), `MOSAIC_OWNERSHIP_TILING_W` (Default 0) |
| `unlock_progress_beta` 373 | `shaping.rs:763`, **`net_mcts/round_estimates.rs:188-189` (K6 `special_unlock_shift_state`, `node.rs:~876` hinter `search_config.special_unlock_w != 0`)**, `lib.rs:2432` | `MOSAIC_SPECIAL_UNLOCK_W` (Diagnose, Default 0; `PREREG_special_tile_yield.md` ENTSCHIEDEN, "K6 schadet") |
| `expected_plate_points_conj` 500, `expected_plate_points` 558 | `shaping.rs:1004,1011`, `lib.rs:2503` (PyO3 `ownership_ek_plate_points_json`) | `MOSAIC_OWNERSHIP_W` (Default 0) |
| `marginal_plate_points` 666 | `tiling_solver.rs:1490` | `MOSAIC_OWNERSHIP_TILING_W` (Default 0, `tiling_solver.rs:1442`) |
| `CONJUNCTION_ATOMS` 441 | `lib.rs` (3x), `shaping.rs` (4x) | `ATOMS_*`-Konstanten 447-453 und `CORNER_POINTS` 457: **0 externe Treffer** |
| `ownership_field_index` 422 | nur `ownership_index_for_grid` | lebend ueber dessen Aufrufer |
Gesamt Shaping-Teil in scoring.rs ~400-450 Zeilen (Schaetzung aus 254-686). **Aber:** `unlock_progress_beta` und `OWNERSHIP_FIELDS`/`ownership_index_for_grid`
haengen an K4/K6 (net_mcts) und am Ownership-Tiling (tiling_solver); sie fallen nur mit diesen Armen. K4 (`MOSAIC_ROUND_EST_C`,
`PREREG_round_estimate_leaf_term.md` ENTSCHIEDEN: "er SCHADET") und K6 gehoeren zum net_mcts-Kartierer.

### 3b. shaping.rs: lebend gegen tot
**Lebend, bitgleich erhalten (bei Datei-Rueckbau umziehen, nicht loeschen):**
- Seeds: `game_weight_from_seed` 344 (Aufrufer `asym_preference.rs:83`, `dome_dice.rs:280`, `tau_tiebreak.rs:66`, `self_play.rs` 3x), `derive_search_seed` 368 (referee 5x,
  py.rs 3x, game_loop 5x, ... ~25 Dateien), `START_TILE_STREAM` 405, `START_SEARCH_STREAM` 419; Re-Exporte in `net_mcts.rs:31-34`.
- `sigmoid` 912 (Aufrufer `entity_infer.rs` 5x, `net_mcts.rs`), `long_rows_started` 56 / `long_row_init_delta` 66 (`MOSAIC_LONG_ROW_INIT_W`, Aktiv Default 0;
  `node.rs`, `game_loop.rs`, `arena.rs`, `stage3.rs`), `floor_shaping_delta_ego` 89 (`MOSAIC_FLOOR_SHAPING_W` Default 0,3, **Aktiv**), `LONG_ROW_INIT_SHAPING_SCALE` 44.
**Tot-Kandidaten (~800 Zeilen, Schaetzung):**
| Block | Zeilen | Haken im Hauptpfad | Knopf (Registry) |
|---|---|---|---|
| Wertungsplatten-Shaping Task #93: `PLATE_SHAPING_*`, `plate_shaping_delta/_marginal`, `apply_plate_shaping` | 109-235 | `net_mcts/node.rs:886` (Compile-Konstante `PLATE_SHAPING_ENABLED = cfg!(feature="plate_shaping")`, Cargo.toml:41-44), `net_mcts.rs:26` Import | Cargo-Feature `plate_shaping` (Default aus); A/B p=0,7111 gegen Merge (`shaping.rs:~96-106`) |
| Wertungs-EGO-Shaping: `WERTUNG_SHAPING_*`, `scoring_shaping_weight(s)`, `scoring_shaping_alphas`, `scoring_floor_weight`, `scoring_round_gain`, `scoring_scale_profile_active`/`WERTUNG_SCALE_PROFILE`, `apply_scoring_shaping(_full)` | 239-810 | `leaf_eval.rs:424-425`, `node.rs:894` | `MOSAIC_WERTUNG_SHAPING_W` (Aktiv, 0), `_ALPHA`, `_ROUND_GAIN`, `_FLOOR_W`, `_SCALE_PROFILE` (Diagnose), `MOSAIC_TILING_W` (Aktiv, 0, `tiling_weight` 553 / `tiling_potenzial` 577) |
| Scatter: `GAME_WEIGHT`, `set_game_shaping_weight` 281, `with_game_scatter_suspended` 315, `scoring_scatter_max` 332 | 262-340 | `self_play.rs:663-668, 795-800, 932-937` (je ein `set_game_shaping_weight`), `round_transition_deep.rs:688,723,756,816,1216-1225`, `self_play_throughput_probe.rs:190-192` | `MOSAIC_WERTUNG_STREUUNG_MAX` (Aktiv, 0) |
| Ownership-Shaping: `ownership_weight(s)`, `ownership_scale`, `ownership_conj`, `apply_ownership_shaping(_full)` | 812-1075 | `leaf_eval.rs:424`, `node.rs:901` | `MOSAIC_OWNERSHIP_W/_GEW/_SCALE/_CONJ` (`_W` Aktiv 0; `PREREG_ownership_consumer.md` UEBERHOLT: "in allen Formen negativ gemessen") |
| `UNLOCK_SHAPING_WEIGHT/_BETA` | 1082-1087 | `UNLOCK_SHAPING_WEIGHT`: 0 Treffer; `_BETA`: nur Kommentar `round_estimates.rs:159` und Registry | `MOSAIC_UNLOCK_SHAPING_W/_BETA`: Registry `Tot` (243-244) |
Alle Hooks sind bei Default Fruehausstiege (Kommentare `node.rs:884-902`, `leaf_eval.rs:405-426`: "exakte Identitaet"). Einzige Gefahr:
die Shift-Bloecke in `make_node` stehen **vor** der Blattwert-Skala (`node.rs:~908`); beim Herausloesen die Reihenfolge der verbleibenden
Terme (Floor, Long-Row, K3/K4/K6) nicht verschieben.

### 3c. Prereg-Verdikte
`PREREG_scoring_plate_injection.md` ENTSCHIEDEN, NEGATIV (Vertikale nur 0,70 auf 1,05; N7 abgebrochen); `PREREG_shaping_scale_per_round.md` ENTSCHIEDEN
(par.13: rundenblinder Nenner als Erklaerung ausgeschieden, Injektionslinie zu Ende gemessen); `PREREG_ownership_consumer.md` UEBERHOLT;
`PREREG_ownership_corpus.md` ENTSCHIEDEN (Tor A bestanden; Kopf-Training, nicht der Verbraucher); `PREREG_reachability_target.md` ENTSCHIEDEN (Nicht-Erfolg);
`PREREG_special_tile_yield.md` ENTSCHIEDEN. Der Ownership-KOPF (Training, 140er Vektor) bleibt: `OWNERSHIP_FIELDS`/`CONJUNCTION_ATOMS`/`ownership_index_for_grid`
sind Format-/Geometrie-Konstanten, nicht Shaping.

### 3d. PyO3
- `scoring_shaping_e_json` (lib.rs:2412, registriert 3496) und `ownership_ek_plate_points_json` (lib.rs:2471, registriert 3497): **0 Aufrufer in getrackten `*.py`**.
  Nur Preregs/Night-Protokolle (`PREREG_round_transition_search_sampling.md:960`, `night_run_20260902.md:1020`) nennen den Namen. Doc-Kommentare in
  `features.rs:731`, `round_estimates.rs:180` verweisen darauf.
- `color_denial_probe_stats`/`reset_color_denial_probe_stats`, `denial_tiebreak_stats`: 0 Python-Aufrufer; Treiber `tools/color_denial_probe.py` existiert nicht mehr (`git ls-files`).
- Nicht Teil dieser Einheit, aber im selben Blockdatei: `score_utility_stats` hat Python-Aufrufer (`tools/paired_arena_arm_worker.py`, `paired_arena_env_ab.py`).

---------------------------------------------------------------------------------------------------

## 4. EINHEIT 4: Round5, Examples, Benches

### 4a. round5.rs (1605 Z., 14 Tests)
Produktionscode ist **lebend**; ich habe keinen toten Zweig gefunden. Gepruefte Aufrufer: `choose_action` (`mcts.rs:896,946`),
`choose_action_with_analysis` (`mcts.rs:998`), `_for_side` (`net_mcts.rs:1635`, `net_mcts/sim_budget.rs:141,167`), `choose_action_iterative` (`sim_budget.rs:162`),
`margin_to_win_prob` (`sim_budget.rs:163`), `exact_round5_outcome` (`round_transition_deep.rs:702`, `self_play/round_transition.rs:32`),
`TIME_BUDGET` (`round_transition_deep.rs:698`). Knoepfe `MOSAIC_R5_CHANCE_NODES`/`_NET_SOLVER`/`_NODE_BUDGET` Aktiv, `_SOLVER_ITERATIVE` Diagnose
(`knob_registry.rs:128-131`; Setzer: `spec_env.py` fuer ITERATIVE, 1 Preregs-Treffer). Der Review-Rueckbau betraf nur die 8 `#[ignore]`-Sonden und
Test-Helfer (`stage2_rust_core.txt`, round5 31->15; heute 14 `#[test]`). Rueckbau-Gegenstand hier: **nichts im Produktionscode**, nur ggf. Doc-Verweise auf
geloeschte Sonden. Der Anker-Loeser ist `round5_anchor.rs` (eingefroren laut `PREREG_r5_solver_split.md`); die Datei liegt **nicht** im Baum (`ls engine/src`, `git ls-files | grep round5`: nur `round5.rs`) -- Widerspruch zum Prereg-Text, ungeklaert.
Verwandte Messsonden (Python): `tools/probes/round5_enumeration_probe.py` (+`tools/tests/test_round5_enumeration_probe.py`, nutzt PyO3
`round5_enumeration_compare_from_json`), `tools/probes/round5_tiling_choice_regret.py` (**untracked**, `git status ?? `, nutzt dieselbe PyO3-Funktion und
`end_scoring_from_state_json`). Diese beiden PyO3-Einstiege duerfen daher **nicht** gestrichen werden; `tiling_enumeration.rs` ist lebend (Spec-Feld
`round5_tiling_enumeration`, `search_config.rs:515`; `tiling_resolve.rs:491`, `tiling_step.rs:70`).

### 4b. examples/ und benches/ (Zaehlbasis: `git log --oneline --since=2026-10-01 -- <Datei>`, Einheit Commit; 0 Aufrufer in `tools/`, `tools/tests`, `.claude/skills` fuer `cargo run --example`)
| Datei | Z. | Commits seit 2026-10-01 | Kopplung (gelesen) | Urteil |
|---|---:|---:|---|---|
| `rotation_divergence_910002_probe.rs` | 286 | **13** (Review bestaetigt) | **einziger Volltreffer-Literal `SearchConfig { ... }` (Z.80, Felder bis 114)**; reisst bei jedem neuen Feld; letzter Commit `4d8aa7aa` (Stoerer-Rueckbau, 5 Zeilen) | Loeschen (Prereg `PREREG_agent_encapsulation.md` ENTSCHIEDEN; Befund dort). 8 Preregs nennen den Dateinamen nur im Text |
| `self_play_throughput_probe.rs` | 350 | 0 | `run_self_play_with_net_labels`, `play_one_game`, `net_batcher`, **`scoring_scatter_max`, `set_game_shaping_weight`, `game_weight_from_seed` (Z.190-192)** -- haengt am Shaping-Scatter | Loeschen; **muss VOR/MIT dem Shaping-Scatter-Rueckbau fallen**, sonst bricht `cargo test --release` |
| `golden_game_loop_capture.rs` | 134 | 0 | `run_*`-Einstiege (Z.86-87), `PREREG_unified_game_loop` ENTSCHIEDEN | Loeschen |
| `ort_cuda_batch_probe.rs` | 228 | 0 | `required-features=["ort_cuda_probe"]` (Cargo.toml:49-51), im Hook **nicht** kompiliert | Loeschen allein harmlos; `net_ort.rs`/`ort`-Abhaengigkeit/Feature sind separat (Review sagt "verdrahtet" `net.rs:717-745`, ungeprueft) |
| `planes_parity.rs` | 53 | 0 | `features::state_to_planes_direct`, `serialize::json_to_state`; Kommentar-Verweise `neural_net.py:235`, `features.rs:1845`, `lib.rs:2827` | Loeschen + drei Kommentare nachziehen; ob `feature_contract_v1` (features.rs:~4365) Planes abdeckt: **ungeprueft** |
| `profile_clones.rs` | 94 | 0 | Feature `clone_profiling` (Cargo.toml:40), `profiling.rs`, `net_batcher.rs:347`, `lib.rs:615-628` | Loeschen mit `benches/clone_cost.rs`; Feature/`profiling.rs`-Teil separat (anderer Kartierer) |
| `entity_tract_smoke.rs` | 133 | 3 (letzter 2026-11-22) | nur tract-Laden, keine Engine-Signatur; Ergebnisse in `docs/measured_runtimes.md:90-91` | Loeschen moeglich; `tools/probes/entity_tract_smoke_export.py` ist die Python-Gegenseite |
| `solver_input_cost_probe.rs` | 156 | 1 (2026-12-14) | `features::state_to_features_direct(_no_solver)`, `tiling_solver::best_first_step_exact`; `PREREG_entity_net_tiling.md` OFFEN | behalten bis S4 entschieden |
| `benches/clone_cost.rs` | 53 | 0 (Datei 2026-07-05) | `[[bench]]` Cargo.toml:51-53, `criterion` dev-dep; `docs/measured_runtimes.md:277` nennt `cargo bench --bench clone_cost` | Loeschen + `[[bench]]`/`criterion` aus Cargo.toml; **Lock-Datei `Cargo.lock` aendert sich** |
Ob `cargo test --release` Benches kompiliert (Hook-Kommentar `tools/hooks/pre-push:172` behauptet ja, Review-Agent zweifelt): **ungeprueft, nicht
gebaut**. Pre-push-Hook triggert ein volles Pruefen schon bei Aenderungen unter `engine/examples/`, `engine/benches/`, `engine/Cargo.toml` (`pre-push:177`).

---------------------------------------------------------------------------------------------------

## 5. Abhaengigkeiten zwischen den Einheiten

```
hv3 (plate_builder_v3, heuristic_v3, Hv3)  --haelt-->  column_build::{cell_cost, cell_value, special_cost, scarcity_surcharge}
                                                      provocation::{opponent_demand_acute, floor_line_growth, disruption_score}
                                                      plate_builder::{*_weighted, target_index_generic}
Vorzugskette (builder_drafting_preference) --ruft-->  provocation::preference_move  ->  column_build? NEIN (Kette: provocation, plate_builder)
                                                      plate_builder::{drafting,dome}_preference -> active_builder -> column_build::{is_active, preference_*}
                                                                                                   -> provocation::disruption_preference
tiling_solver::preference_tiling_step(_for_column) <-- column_build::preference_tiling_step, provocation::preference_column
validation::generate_valid_moves --ruft--> provocation::prune_moves
net_mcts/denial.rs (Stoerfenster-Zaehler) --ruft--> provocation::{opponent_demand_acute, disruption_score}
shaping::apply_* --ruft--> scoring::{scoring_progress_alpha, unlock_progress_beta, expected_plate_points*}   (alle hinter Default-0-Knoepfen)
net_mcts K4/K6 --ruft--> scoring::unlock_progress_beta
tiling_solver ownership tiling --ruft--> scoring::{marginal_plate_points, scoring_progress_per_criterion}
examples/self_play_throughput_probe --ruft--> shaping Scatter (Compile-Abhaengigkeit!)
examples/rotation_divergence_910002_probe --haengt an--> SearchConfig-Felder (jeder neue Knopf bricht sie)
```

## 6. Empfohlene Reihenfolge (jeder Schritt allein gruen und bitgleich pruefbar)
0. **Nutzer-Entscheide vorab:** (a) hv3 bleibt oder geht; (b) LOESCHVERBOT in `PREREG_opponent_disruption(_v2).md` / `PREREG_provocation.md` aufheben (Disruption-Code);
   (c) `MOSAIC_PLATTENBAU` (Plattenbauer, 11 Preregs) mit oder getrennt von Spaltenbau/Provocation; (d) Python-Feld `"preference"` im Root-Report.
1. **Examples/Bench loeschen** (`self_play_throughput_probe`, `rotation_divergence_910002_probe`, `golden_game_loop_capture`, `planes_parity`, `profile_clones`, `clone_cost`, ggf. `entity_tract_smoke`,
   `ort_cuda_batch_probe`) -- BEVOR Shaping/Scatter/SearchConfig-Felder fallen. Danach `cargo test --release --no-run` (CLAUDE.md Teil 3).
2. **Provocation-Beschneidung + Vorzugsmodus** (`prune_moves`, `Modus`, `preference_column/move/_for_column`, `tiling_solver::preference_tiling_step(_for_column)` samt Hook 1938-1943, Test in `self_play/tests.rs:2182`).
   Anker-Drift Pflicht (Hook `validation.rs:269`).
3. **Spaltenbauer** (`MOSAIC_SPALTENBAU*`, `column_build` auf die ~300-Zeilen-Reste kuerzen, `special_active`/`jackpot_active` auf AUS-Zweig festschreiben, `SpaltenbauerLegacy`,
   `column_build_trace`-Feld + `trace_line`-Haken in `game_loop.rs`, `self_play.rs`/`arena.rs` `set_game_seed`-Aufrufe fuer column_build-Teil).
4. **Disruption + Vorzugskette** (`disruption_*`, `builder_drafting_preference` und die drei Aufrufstellen, `DraftingDecision::preference`, `preference_hits`), erst nach Nutzer-Entscheid 0b und
   erst wenn klar ist, ob `net_mcts/denial.rs` (Stoerfenster-Zaehlmodus) mitgeht (anderer Kartierer).
5. **Shaping-Aufteilung:** zuerst Seed-/Hash-Funktionen und `sigmoid`/Floor/Long-Row in ein neutrales Modul **bitgleich** verschieben (Seitenwahl-Hashes!), dann Plate-/Scoring-/Ownership-Shaping, Scatter, Hooks in `node.rs`/`leaf_eval.rs`;
   Cargo-Feature `plate_shaping`. Dann `scoring.rs`-Schwestern (`_alpha`, `_per_criterion`, `expected_plate_points*`, `ATOMS_*`, `CORNER_POINTS`), `unlock_progress_beta` **erst nach** K4/K6 (net_mcts).
6. **PyO3-Reste:** `scoring_shaping_e_json`, `ownership_ek_plate_points_json` (0 Python-Aufrufer) streichen; `plate_completability_json`, `round5_enumeration_compare_from_json`,
   `end_scoring_from_state_json` **bleiben**.
7. **Rest-Dateien umbenennen/umziehen** (`column_build.rs`, `provocation.rs` -> reiner Vorrats-/Vollendbarkeits-Block), Doc-Kommentare in `lib.rs:2287-2335`, `features.rs:731`, `feature_formula.rs:7-10`.

## 7. Pro Schritt nachzuziehen
- `engine/src/knob_registry.rs`: Eintraege auf `Tot` (Muster `:242`) oder streichen (`registered_non_dead_knobs_exist_in_code`); Pin-Test `mandated_statuses_are_recorded` aendern;
  Kopfkommentar "nur noch Warn-Stub" praezisieren.
- `python tools/generate_knob_docs.py` (schreibt `docs/knobs.md`; `check_conventions.py` Regel 6 und pre-commit pruefen sonst), danach `docs/knobs.md` Zeilen 82-93 / 262-282.
- Prereg-Koepfe (Zeile 1, <~600 Zeichen) und `python tools/generate_prereg_index.py`: `PREREG_provocation.md` (§21 "in Produktion" ist ueberholt), `PREREG_opponent_disruption.md`,
  `_v2.md`, `PREREG_scoring_plate_injection.md`, `PREREG_ownership_consumer.md`, `PREREG_shaping_scale_per_round.md`, `PREREG_asymmetric_curriculum.md` (Arm S), `PREREG_special_tile_yield.md`
  (K6), `PREREG_round_estimate_leaf_term.md` (K4); Rueckwaerts-Grep nach den Funktions- und Knopfnamen ueber `evaluations/`, `docs/`.
- Python: `retired_arms.py` (Muster `RETIRED_SELF_PLAY_ENV`) nur falls ein Lauf ein Rezept mit dem Knopf erben koennte -- 0 Setzer gefunden, daher optional; `tools/probes/single_pass_target_quality_probe.py` (Feld `preference`).
- Pro Schritt: SHA-256/Partienvergleich nach CLAUDE.md "Default aus heisst bitgleich" (Muster Commit `4d8aa7aa`: 13 echte Self-Play-Faelle bitgleich, `cargo test` 1.018 gruen, Anker-Drift 1.763 Schritte GRUEN) und
  `cargo test --release --no-run` + Python-DLL-PATH (CLAUDE.md Teil 3).
- Test-Review-Dokumente `docs/test_review_2026-12-19/*` enthalten Zeilenangaben; nach dem Rueckbau veraltet (Nachtrag, kein Muss).

## 8. Ungeprueft / Annahmen
- Alle Zeilenzahlen toter Bereiche (Abschnitte 1-3) sind aus `fn`-Startzeilen geschaetzt, nicht per Werkzeug gemessen.
- Ob irgendeine nicht versionierte Kette/Skript/Notiz `MOSAIC_PLATTENBAU`, `MOSAIC_SPALTENBAU*`, `MOSAIC_OWNERSHIP_*`, `MOSAIC_WERTUNG_*` setzt: ungeprueft (nur getrackte Dateien).
- Ob `hv3` fuer eine kuenftige Messung gebraucht wird: Nutzer-Entscheid; die 150 von 152 Spec-Treffer `hv1` sind gezaehlt, die 2 Specs ohne Feld wurden nicht einzeln gelesen.
- Ob `cargo test --release` Benches kompiliert, ob `net_ort.rs` verdrahtet ist, ob `feature_contract_v1` Planes abdeckt: nicht geprueft (siehe 4b).
- `round5_anchor.rs`-Widerspruch (Prereg nennt die Datei, Baum hat sie nicht): nicht aufgeloest.
- Nichts kompiliert/gelaufen; ob die Rueckbau-Schnitte kompilieren, ist offen. Die Test-Module in `net_mcts/tests.rs` (`use crate::shaping::*`, Z.3) tragen
  die Shaping-/Denial-/Value-Shrink-Tests; sie fallen mit den Shaping-Funktionen (Review: 25 + 23 + 5 + 10) und gehoeren dem net_mcts-Kartierer.
- `docs/test_review_2026-12-19`-Zahlen (23/27, 18/24, 21/35, 8 Examples) wurden nur stichprobenartig gegengeprueft: `column_build` 4 `#[test]`, `provocation` 6, `scoring` 14, `round5` 14, `plate_builder` 5, `plate_builder_v3` 2 (grep `#[test]` am 2026-12-20).
