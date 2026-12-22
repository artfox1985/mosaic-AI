# Rueckbau-Karte Schritt 10, Rest: `conjunction_head`, `MOSAIC_MOON_TARGET_SOURCE=played`, `MOSAIC_MASK_DICE_TRIGGER`

Stand 2026-12-21. Nur gelesen (Grep, Read), kein Lauf, keine Aenderung an Code, Tests, Rezepten oder Preregs.
Plan: `docs/test_review_2026-12-19/dead_arm_removal_plan.md`, Schritt 10 (Zeile 162-166). Jede Fundstelle ist
`datei:zeile` mit Lesebefund; was nicht gelesen wurde, steht als UNGEPRUEFT da oder im letzten Abschnitt.

Kurzbefund vorab:

- Der Plan sagt "ca. 10 Dateien" fuer `conjunction_head`. Gezaehlt (Grep ueber Wurzel-*.py, `engine/py`, `tools`,
  Einheit: Dateien mit mindestens einem Treffer von `conjunction_head`): **40 versionierte Dateien**
  (2 in `engine/py`, 8 in `tools/`, 14 in `tools/probes/`, 15 in `tools/tests/`, `train.py`), plus die untracked
  fremde Datei `tmp_fw_train_head.py` (2 Treffer). Das ist ein Parameter-Durchreich-Umbau, kein Zehn-Dateien-Schnitt.
- Alle drei Knoepfe sind im Default **schluessel-neutral**: ihr Marker wird nur angehaengt, wenn der Knopf gesetzt ist
  (Belege je Abschnitt). Ein Entfernen aendert damit den Schluessel bei Default nicht, belegt ist das aber nur durch
  Lesen; der Lauf-Beleg (Schluessel-Matrix vorher/nachher) steht aus (Abschnitt 6).
- **Kein Rezept, keine Spec, keine Kette setzt einen der drei Knoepfe auf einen Nicht-Default-Wert**
  (Grep `models/*.recipe.json`, `*.spec.json`, `*_env.json`, `tools/chains/*`, `*.ps1/*.sh/*.bat`, `.claude/`:
  0 Treffer fuer `conjunction`, `REACH_TARGET`, `MOON_TARGET`, `MASK_DICE_TRIGGER`; Ausnahme: zwei Daten-JSON
  `tools/chains/entity_g2_*_env.json` tragen `"moon_target_source": "label"` und `MOSAIC_MOON_TARGET_SOURCE: label`,
  also den Default, nicht `played`).
- Die laufende g4-Erzeugung (`self_play.py`) liest **keine** der zu aendernden Dateien (Abschnitt 5). Die Dateien,
  die ein kuenftiger g4-Cache-Bau und das g4-Training lesen, sind dagegen fast alle betroffen.

---

## 1. `conjunction_head` (samt `engine/py/reach_target.py`, `MOSAIC_REACH_TARGET_K1`)

### 1.1 Wer setzt es je auf True?

- Parameter-Defaults: `corpus_dataset.py:573` (`window_cache_key(..., conjunction_head=False, ...)`),
  `corpus_dataset.py:1165` (`MosaicDataset.__init__(..., conjunction_head=False, ...)`). `file_cache_key.py:550`
  (`per_file_cache_key`): Pflichtparameter ohne Default (`conjunction_head: bool`).
- `MosaicDataset` weist True ab: `corpus_dataset.py:1232-1235` (`raise ValueError("conjunction_head=True: ...
  seit K7 (2026-11-30) entfernt ...")`, danach `self.conjunction_head = False`). Kommentar `1227-1231`: der Parameter
  bleibe nur, "weil er im Material des Fenster-Schluessels steht". Beleg K7:
  `evaluations/PREREG_entity_search_generations.md:1193` ("Cache-Schluessel unveraendert (Material unangetastet)").
- Alle Aufrufer geben literal `False`: `train.py:1512`, `train.py:1586`, `tools/build_cache_incremental.py:298`,
  `:391`, `tools/build_cache_parallel.py:303`, `:340`, `tools/build_cache_serial.py:55`, `tools/stamp_cache_key.py:93`,
  `tools/window_train_split.py:95`, 13 Sonden (Liste 1.5), 15 Tests (Liste 1.6). Aufrufer, die es aus einem Rezept/Manifest
  holen, nehmen `recipe.get("conjunction_head", False)`: `tools/checkpoint_val_eval.py:299` (und `:896`, `:911`),
  `tools/probes/averaged_target_gap.py:98,107`, `entity_capacity_probe.py:283,291`, `net_search_divergence.py:487,499`,
  `entity_role_ablation_probe.py:1435`. Quelle des Rezepts bei `checkpoint_val_eval`: `BUILTIN_RECIPE_V35`
  (`:108-113`, dort `"conjunction_head": False`) bzw. Manifest-`cli_args` (`:248`, `cli.get(k, v)`).
- **Einzige Stelle, an der ein True ueberhaupt in die Schluesselrechnung gelangen kann:**
  `tools/migrate_cache_key_to_names.py:58` (`--conjunction-head`, `store_true`) und `:74-75` (reicht es an
  `window_cache_key` durch; `window_cache_key` weist True NICHT ab, nur `MosaicDataset`). Zweck des Werkzeugs
  (Kopf `:2-12`): Alt-Caches vom 2026-12-03 umpraegen, "Alle davor gebauten Caches"; ein Pre-K7-Cache mit
  `--conjunction-head` waere der einzige Fall. UNGEPRUEFT, ob je einer existiert; `docs/tools_index.md:65` fuehrt das
  Werkzeug (Datum 2026-12-03).
- Rezepte/Specs/Ketten: `models/*.recipe.json` (41 Dateien per Glob, 0 Treffer), `*.spec.json`, `tools/chains/*`
  (0 Treffer). Das alte CLI-Flag `--conjunction-head` gibt es in `train.py` nicht mehr (Grep `conjunction` in
  `train.py`: nur die beiden `conjunction_head=False` bei 1512/1586). Historische Befehle mit `--conjunction-head`
  stehen nur in Preregs (z.B. `PREREG_frozen_trunk_head.md:110`, `PREREG_lr_schedule.md:60`,
  `PREREG_ownership_corpus.md:492-494,609`, `PREREG_ownership_weight_new_window.md:70`).

### 1.2 Cache-Schluessel: wie genau, und aendert er sich beim Entfernen?

- Fenster-Schluessel: `corpus_dataset.py:794-804`: `if conjunction_head:` haengt `"+conj_v2"` an, darin
  verschachtelt `if reach_target_k1_active():` `f"+reachk1_r{REACH_K1_MIN_ROUND}_v1"` und darin
  `if reach_buffer_mode():` `f"+reachbuf_cap{REACH_BUF_CAP}_v1"`.
- Block-Schluessel: `file_cache_key.py:662-667`: dieselbe Verschachtelung mit `"|conj_v2"`, `"|reachk1_r..._v1"`,
  `"|reachbuf_cap..._v1"`. Die Namen kommen ueber `neural_net` (`file_cache_key.py:625-628`:
  `_nn.REACH_K1_MIN_ROUND`, `_nn.REACH_BUF_CAP`, `_nn.reach_target_k1_active`, `_nn.reach_buffer_mode`).
- **Befund (gelesen): bei `conjunction_head=False` wird in beiden Schluesseln NICHTS angehaengt** (auch die
  verschachtelten `reach*`-Marker haengen unter dem `if conjunction_head`). Entfernen von Zweig, Parameter und
  `reach_target`-Import laesst das Schluesselmaterial bei False **Zeichen fuer Zeichen gleich**. Der Docstring
  `file_cache_key.py:601-604` nennt "Konjunktions-/Reachability-Ziele" noch als Bestandteil; bei False ist das
  Doku, nicht Material.
- Standing-Pin: `tools/tests/test_window_cache_key_planes_ablation.py:60` (`KEY_WITH_SWITCH_OFF = "484772bf96fb"`,
  Default-Aufruf `window_cache_key("data", FILES)` = flat, Variante default, `conjunction_head=False`) deckt den
  Fenster-Schluessel fuer genau diese eine Konfiguration. **Fuer den Block-Schluessel gibt es keinen
  Literal-Pin** (Grep `[0-9a-f]{12}` in `tools/tests/test_block_key_file_size.py`: keiner; das Test-Verzeichnis hat
  nur `FOREIGN_KEY` in `test_name_path_cache_key_guard.py:39`, irrelevant).
- Der Wert `MOSAIC_REACH_TARGET_K1` wirkt nur ueber diese verschachtelten Marker (Leser:
  `reach_target.py:30`, `:43`); da `conjunction_head` nie True ist, ist er im Baum wirkungslos.

### 1.3 `engine/py/reach_target.py` (104 Zeilen, gelesen)

- Inhalt: Konstanten `REACH_K1_MIN_ROUND = 3`, `REACH_ATOMS`, `REACH_BUF_CAP = 12`; Funktionen
  `reach_target_k1_active()` (`:28-30`), `reach_buffer_mode()` (`:33-43`), `reach_columns()` (`:46-70`),
  `reach_buffer_columns()` (`:73-104`); die beiden letzten rufen `mosaic_rust.plate_completability_json`.
- Konsumenten (Grep ueber Wurzel-*.py, `engine/py`, `tools`): nur `corpus_dataset.py:40-41`
  (Import der vier Namen, Kommentar `:38-39`: "nur noch fuer das Material des Fenster-Schluessels"),
  `neural_net.py:46-47` (Re-Export mit `# noqa: F401`), und ueber `_nn` `file_cache_key.py:625-628`.
  **`reach_columns` und `reach_buffer_columns` haben keinen Aufrufer** ausser ihrer Definition (Grep: keine weiteren
  Treffer in `tools/`, `engine/py`, Wurzel). Nebenbefund: Rest-Erwaehnungen nur in Docstrings
  (`tools/stamp_cache_key.py:23`) und `tools/size_baseline.json:7` (`"engine/py/reach_target.py": 4652`, Einheit Bytes).
- `lib.rs:2225` `plate_completability_json` bleibt lebendig: andere Python-Nutzer sind
  `tools/probes/reachability_count_gap.py:80`, `tools/probes/triangle_hull_coverage_probe.py:255`
  (`column_build_structural_probe.py:21` nennt es im Docstring). Der Rust-Export wird durch das Loeschen also nicht verwaist.
  Die Rust-Karte `removal_map_rust_core.md:60,110` nennt `reach_target.py` als einen von vier Python-Nutzern; danach bleiben
  die Sonden-Nutzer (Zaehlung dort, hier nur die zwei Sonden-Aufrufstellen belegt).
- Manifest-Feld: `train_manifest.py:90` schreibt `"reach_target_k1": os.environ.get("MOSAIC_REACH_TARGET_K1")` in den
  `policy_carriers`-Block (Kommentar `:87-89`). Leser des Feldes: keiner gefunden (Grep `reach_target` ueber `tools`:
  nur `size_baseline.json`, `stamp_cache_key.py:23`). Alle historischen `models/manifest_train_*.json` tragen das Feld
  (Beispiele `manifest_train_g1-b01_...:228`, Wert `null`); Entfernen aendert neue Manifeste um ein Feld.
- Ketten/Rezepte: keine (Abschnitt Kurzbefund).

### 1.4 `engine/py` und `train.py`, die mit zu aendern sind

- `corpus_dataset.py`: `38-41` (Import), `573` (Parameter), `785-804` (Kommentar + Zweig), `1123` (Text der
  Fehlermeldung nennt `--conjunction-head`), `1165` (Parameter), `1227-1235` (Abweisung + Attribut),
  `1278` (Durchreichen an `window_cache_key`). Kopfkommentar `38-39` gehoert mit raus.
- `file_cache_key.py`: `550` (Parameter), `601-604` (Docstring), `625-628` (4 Zuweisungen), `662-667` (Zweig).
- `neural_net.py:46-47` (Re-Export). Kein weiterer Treffer in `neural_net.py` fuer `reach_target`/`REACH_`
  (Grep mit Datei-Filter); die Kommentare `1572`, `1804`, `1974` nennen "Konjunktion" nur in Prosa.
- `train.py:1512`, `:1586` (je `conjunction_head=False` im `MosaicDataset(...)`-Aufruf). `train.py` ist
  Ausfuehrungsdatei (CLAUDE.md): der Rueckbau verkleinert sie, kein Wachstum.
- `train_manifest.py:90` (siehe 1.3).
- Attribut `self.conjunction_head` (`corpus_dataset.py:1235`): Leser nicht gefunden (die Treffer-Listen in `tools`/`engine/py`
  zeigen nur Keyword-Uebergaben). UNGEPRUEFT: Zugriffe ausserhalb der durchsuchten Ordner.

### 1.5 Werkzeuge und Sonden (jede Stelle ein `conjunction_head=...` oder `recipe.get(...)`)

- Cache-Bau: `tools/build_cache_incremental.py:119` (liest `kwargs["conjunction_head"]`, reicht an
  `per_file_cache_key`), `:298` (kwargs), `:391` (an `window_key_for_entries`), `:403` (Artefakt-Feld
  `"conjunction_head": False`, Kommentar "K7: Kopf entfernt; Feld bleibt"). `:181-182`: `MosaicDataset(..., **kwargs)`.
  `tools/build_cache_parallel.py:58` (`MosaicDataset(..., **kwargs)`), `:235-236` (`window_key_for_entries(...,
  conjunction_head)` Pflichtparameter), `:258`, `:303`, `:340`, `:361` (Artefakt-Feld). `tools/build_cache_serial.py:55`.
  **Wichtig:** der Parameter reist als `**kwargs` in `MosaicDataset`; wird er dort entfernt, muss er in
  `build_cache_incremental.py:298` und `build_cache_parallel.py:303` im selben Schritt aus dem dict (sonst TypeError).
- `tools/stamp_cache_key.py:93` (Docstring `:21` nennt `--conjunction-head`), `tools/window_train_split.py:95`,
  `tools/migrate_cache_key_to_names.py:58,74-75`, `tools/checkpoint_val_eval.py:109,299,896,911`,
  `tools/cache_doctor.py:268` (liest `ca.get("conjunction_head")` aus alten Manifesten, tolerant: `None` bleibt `None`).
- Sonden (je Datei:Zeile): `averaged_target_gap.py:98,107`; `booked_paired_ubrier.py:118,125`;
  `deviation_novelty.py:264,269,271`; `entity_capacity_probe.py:283,291`; `entity_role_ablation_probe.py:1435`;
  `loader_throughput_probe.py:213`; `net_search_divergence.py:487,499`; `probe_val_data.py:115,120`;
  `round_block_near_target_probe.py:419`; `round_block_probe.py:1163,1310,1319`;
  `round_margin_distribution_count.py:150,160`; `sparse_policies_check.py:58`; `tiling_cell_rows_train.py:585`;
  `value_residual_report.py:526,533`.

### 1.6 Betroffene Tests (`tools/tests`)

- `test_asymmetric_policy_masks.py:52-53`, `test_block_key_file_size.py:20,31`,
  `test_cache_key_feature_formula_version.py:42,44`, `test_cache_key_knobs_are_env_coupled.py:59,101,135`
  (Eintrag `"conjunction_head"` in `ALTBESTAND_MIT_SACHDEFAULT` `:59-61`: der Test zaehlt Sachwert-Defaults
  der Keyword-only-Parameter von `window_cache_key`, Zeile `:66-86`; faellt der Parameter, faellt der Eintrag),
  `test_cache_key_path_form.py:45`, `test_chip_memory_cache_keys.py:36`, `test_chip_policy_target.py:181,184`,
  `test_chip_stage_features.py:134,137`, `test_feature_formula.py:33,34`, `test_margin_booked_features.py:285`,
  `test_margin_dist_head.py:111,112`, `test_no_solver_inputs.py:131,133` (Quelltext-String eines Unterprozesses),
  `test_pending_stage_features.py:309`, `test_tiling_cell_policy.py:282,284`,
  `test_trajectory_variant_cache_keys.py:85,101`.
- Test, der die Abweisung True prueft: keiner gefunden (Grep `conjunction_head.*True` in `tools`: 0 Treffer ausser
  den Kommentaren/CLI-Optionen oben).

### 1.7 Registry, knobs.md, Preregs

- Registry: `engine/src/knob_registry.rs:77` `MOSAIC_REACH_TARGET_K1`, `status: Aktiv`, Default "0 (aus)", Zweck nennt
  `reach_target.py`, `reach_target_k1_active`. Lesestellen (Python-Scan-Menge `engine/src/*.rs`, Wurzel-*.py,
  `engine/py/**.py`, ohne `tools/`; Marker `environ.get(`, `environ[`, `getenv(`): `reach_target.py:30,43` und
  `train_manifest.py:90`. Ohne diese drei Zeilen steht der Eintrag stale (`registered_non_dead_knobs_exist_in_code`,
  `knob_registry.rs:408-422`) und muss `Tot` werden. Bleibt `train_manifest.py:90` stehen, bleibt der Knopf formal
  lebendig, obwohl `reach_target.py` weg ist: dann Zweck-Text anpassen statt `Tot`.
- `docs/knobs.md:29` (Liste "ENTSCHIEDEN"), `:143` (Tabellenzeile). Die Datei ist generiert
  (`tools/generate_knob_docs.py` parst die `.rs` direkt, Kopf von `knobs.md`); `tools/check_conventions.py` Regel 6
  (`:572-592`) prueft Gleichstand von `knobs.md` und Registry.
- Prereg-Verweise: `PREREG_reachability_target.md` (Kopf: ENTSCHIEDEN, NICHT-ERFOLG), `PREREG_implementation_review_targeted.md:28`,
  `evaluations/review/code_review_2026-09-11_python_training.md`; fuer `conjunction_head`: `PREREG_cache_build_time.md:205,375`,
  `PREREG_entity_value_target.md:40`, `PREREG_heuristic_v2_long_rows.md:464,529`, `PREREG_plate_head.md:960-1107`
  (UEBERHOLT), `PREREG_r5_solver_split.md:214`, `PREREG_special_tile_yield.md:266`, `PREREG_v29_window.md:883`,
  `PREREG_entity_search_generations.md` par.10.6 (K7, `:1183-1198`). `tools/size_baseline.json:7` Eintrag loeschen.

---

## 2. `MOSAIC_MOON_TARGET_SOURCE=played` samt `moon_target_from_policy` und Cache-Key-Anteil

### 2.1 Werte, Default, Setzer

- Werte: `"label"` (Default) und `"played"`; ungueltige Werte zaehlen als `"label"`:
  `file_cache_key.py:39-40` (`v = (os.environ.get("MOSAIC_MOON_TARGET_SOURCE") or "label").strip().lower()`;
  `return v if v in ("label", "played") else "label"`).
- CLI: `train.py:3428-3438` (`--moon-target-source`, `choices=["label", "played"]`, `default="label"`).
  Funktionsparameter `train.py:820` (`moon_target_source="label"`), Durchreichen `3722`.
- Env-Setzer: `train.py:3701` (`os.environ["MOSAIC_MOON_TARGET_SOURCE"] = args.moon_target_source`, Kommentar
  `3698-3700`: ohne dies wuerde ein b04-Lauf die Bloecke von b03 wiederverwenden). Reservierung: `train.py:25-29`
  (`RECIPE_RESERVED_ENV = {"MOSAIC_MOON_TARGET_SOURCE": "moon_target_source"}`); die Reservierung verbietet das Setzen
  im Rezept-`env` (Test `tools/tests/test_train_recipe.py:94-106`).
- Manifest: `train.py:1327` (`"moon_target_source": moon_target_source` in `cli_args`), Resume-Fingerabdruck
  `train.py:2275` (nur wenn ungleich `"label"`: `:2270-2277`), Datenaufbau `train.py:1513`, `:1587`.
- **Wer setzt `played`?** Niemand im Baum: Grep ueber `models/*.recipe.json`, `*.spec.json`, `tools/chains/*`
  (`.ps1`, `.json`, `.md`), Skripte (`*.sh/*.bat`), `.claude/`: 0 Treffer fuer `moon-target-source`/`played`; die Daten-JSON
  `tools/chains/entity_g2_tessa_val_eval_env.json:9,48` und `entity_g2_train_val_brier_env.json:10,16` tragen `label`.
  Das g4-Rezept `models/entity_g4_generation.recipe.json` und alle `models/*g4*` enthalten keinen Treffer
  (Grep `MOON_TARGET`, ohne Gross-/Kleinschreibung). Historischer `played`-Lauf: Arm v29-b04
  (`PREREG_moon_stack_order.md` par.12.1; Prereg-Kopf: "b04 traegt nicht, b05 (Gewicht 0) besser").
  Test-Fixturen mit dem String `played` sind reine Daten: `tools/tests/test_cache_doctor.py:149,153,172,188`,
  `test_cache_overwrite_guard.py:42`.

### 2.2 `moon_target_from_policy` und Verbraucher

- Definition `corpus_dataset.py:310-349`; Import `corpus_build.py:48`; einziger Aufruf `corpus_build.py:608-609`
  (`if moon_target_source == "played": moon_order = moon_target_from_policy(step) else: ... step.get("moon_order_target")`,
  Kontext `:605-617`). Kein Test ruft `moon_target_from_policy` (Grep `tools/tests`: 0 Treffer). Docs: `docs/generation_naming.md:306`,
  `docs/pitfalls.md:393,422`.
- Durchreichen als Parameter: `corpus_dataset.py:573-574` (`window_cache_key(..., moon_target_source=None, ...)`;
  `None` heisst "frag die Umgebung", `:606-625`), `:1166` (`MosaicDataset`), `:1274-1279`, `:1316` (an
  `build_record_arrays`), `corpus_build.py:79` (`build_record_arrays(files, *, ..., moon_target_source, ...)`).
- Der Mond-Kopf selbst und `moon_loss_weight` bleiben (nicht Teil des Rueckbaus): `train_losses.py:343-378`,
  `train.py:3439ff`.

### 2.3 Cache-Key-Anteil exakt

- Fenster-Schluessel: `corpus_dataset.py:745-746`: `if moon_target_source != "label": cache_key_material +=
  f"+moontarget_{moon_target_source}_v1"` (also `"+moontarget_played_v1"`).
- Block-Schluessel: `file_cache_key.py:682-684`: `_mts = _moon_target_source_key()`; `if _mts != "label": material +=
  f"|moontarget_{_mts}_v1"`. Kommentar `:680-681`: "nur ANHAENGEN, wenn vom Bestand abweichend".
- **Befund (gelesen): bei Default `label` wird nichts angehaengt**; Entfernen von Parameter, Env-Leser und Marker
  aendert den Schluessel bei `label` nicht. Der Standing-Pin `test_window_cache_key_planes_ablation.py:60`
  (`"484772bf96fb"`) deckt den Fenster-Schluessel (Default, Umgebung ohne die Variable). Block-Schluessel:
  kein Pin (siehe 1.2).
- Fingerabdruck: `corpus_dataset.py:1005-1010` (`mosaic_env_fingerprint`, alle `MOSAIC_*`-Variablen) nennt `played`
  im Docstring; `verify_cache_file` meldet einen abweichenden Fingerabdruck nur als WARNUNG
  (`corpus_dataset.py:1131-1151`, "Warnung mit Diff, kein Abbruch"). Neue Laeufe tragen die Variable nicht mehr
  (`train.py:3701` faellt), ein alter Cache zeigt dann `MOSAIC_MOON_TARGET_SOURCE: Cache='label' jetzt=<nicht gesetzt>`
  als Warnzeile; kein Abbruch.
- `tools/cache_doctor.py`: `:269` (liest `ca.get("moon_target_source")` aus Manifesten), `:414-419` (vergleicht den Wert
  mit dem Fingerabdruck-Knopf, ueberspringt bei `None`: tolerant), `:564`, `:760` (Textausgaben). Neue Manifeste ohne das Feld
  laufen in den `None`-Zweig. UNGEPRUEFT: ob das Werkzeug die alte Zuordnung noch fuer Alt-Caches braucht.

### 2.4 Tools, Sonden, Tests (zu aendernde Stellen)

- Keyword-Durchreichen `moon_target_source=...`: `checkpoint_val_eval.py:103` (Env-Dict `BUILTIN_ENV_V35`),
  `:110` (Rezept-Dict), `:897`, `:912`; `probes/averaged_target_gap.py:99,108`; `booked_paired_ubrier.py:119,126`;
  `entity_capacity_probe.py:284,292`; `entity_role_ablation_probe.py:1436`; `loader_throughput_probe.py:214`;
  `net_search_divergence.py:488,500`; `round_block_near_target_probe.py:420`; `round_block_probe.py:806,1164,1311,1320`;
  `round_margin_distribution_count.py:151,161`; `sparse_policies_check.py:59`; `tiling_cell_rows_train.py:586`;
  `value_residual_report.py:527,534`; `probe_val_data.py:41` (setzt die Variable auf `label`).
- **Fallstrick Manifest-Schluessel:** die Sonden lesen `recipe["moon_target_source"]` (Subscript, KeyError wenn der
  Schluessel fehlt): `averaged_target_gap.py:99,108`, `entity_capacity_probe.py:284,292`,
  `entity_role_ablation_probe.py:1436`, `net_search_divergence.py:488,500`, `checkpoint_val_eval.py:897,912`. Bei
  `checkpoint_val_eval` ist das abgesichert (`:248`: `{k: cli.get(k, v) for k, v in BUILTIN_RECIPE_V35.items()}`,
  der Schluessel kommt aus `BUILTIN_RECIPE_V35:110`). Bei den anderen vier Sonden ist die Herkunft des `recipe`-Dicts
  UNGEPRUEFT; wird `--moon-target-source` aus `train.py` entfernt, fehlt der Schluessel in `cli_args` ALLER NEUEN
  Manifeste (`train.py:1327`), und Sonden, die `recipe` direkt aus einem neuen Manifest bauen, brechen. Vorher pruefen
  oder auf Konstante `"label"` umstellen.
- Weitere Leser des Manifest-Schluessels: `cache_doctor.py:269,414` (tolerant, s.o.). Daten-JSON
  `tools/chains/entity_g2_*_env.json` bleibt als historische Daten (nicht editieren, keine Wirkung).
- Tests: `test_cache_key_knobs_are_env_coupled.py:5,23,84-93` (`sig.parameters["moon_target_source"].default is None`),
  `:95-120` (`test_env_coupling_actually_works`: setzt `MOSAIC_MOON_TARGET_SOURCE=played` und verlangt, dass ein
  Aufrufer, der den Knopf "vergisst", denselben Schluessel bekommt wie der, der ihn nennt, und dass `played` sich vom Bestand
  unterscheidet: **dieser Test verliert mit `played` sein Pruefobjekt**; der Schwestertest `:122ff`
  (`MOSAIC_CHIP_MEMORY_FEATURES`, "Weg (a)", ohne Parameter) deckt dieselbe Eigenschaft fuer einen env-gekoppelten Knopf, so
  dass `:87-120` entfallen oder auf einen verbleibenden Knopf umgestellt werden kann: Entscheid), `test_train_recipe.py:10-11,94-106`
  (`RECIPE_RESERVED_ENV` waere danach leer; Test anpassen oder streichen),
  `test_window_key_covers_data_knobs.py:51,74` (Eintraege `moon_target_source` in `DATA_KNOBS` und `BOTH_KEYS`;
  der Test prueft per Textsuche in `window_cache_key`, dass jeder Eintrag vorkommt: faellt der Parameter, MUESSEN beide
  Eintraege raus, sonst rot), `test_cache_key_feature_formula_version.py:48`, `test_feature_formula.py:37`,
  `test_cache_key_path_form.py:54` (Namen in den `NEUTRAL`-Listen, die Variablen vor der Schluesselrechnung entfernen;
  harmlos, koennen mit), `test_cache_doctor.py:149,153,172,188` und `test_cache_overwrite_guard.py:42` (Fixture-Daten,
  Lesebefund: `played` ist dort nur ein Beispielwert im Fingerabdruck-String; kein Eingriff noetig).

### 2.5 Registry, knobs.md, Preregs

- Registry: `engine/src/knob_registry.rs:167` (`MOSAIC_MOON_TARGET_SOURCE`, `status: Aktiv`, Default "label (Bestand)",
  Zweck nennt `corpus_dataset.moon_target_from_policy`). Lesestellen in der Scan-Menge: `file_cache_key.py:39` (Leser)
  und `train.py:3701` (Setter, zaehlt ueber den Marker `environ[`, gelesen `knob_registry.rs:266` und Test
  `:468-473`, der das ausdruecklich mitzaehlt); zusaetzlich `tmp_fw_train_head.py:4305` (untracked Wurzel-*.py, wird vom
  Registry-Scan MIT erfasst: `knob_registry.rs:339` `collect(&root, "py", false, ...)`). Nach dem Rueckbau: `Tot`
  setzen (Gegenrichtungs-Test umgeht `Tot` per Definition, `:413`), Begruendung "entfernt 2026-12-..", `played` nie
  gebaut-und-getragen (Verweis `PREREG_moon_stack_order.md` par.12.9).
- `docs/knobs.md:120` (Liste), `:227` (Tabellenzeile, lang). Regenerieren (`tools/generate_knob_docs.py`).
- Prereg-Verweise: `PREREG_moon_stack_order.md` (6 Treffer, Kopf ENTSCHIEDEN), `PREREG_entity_net_tiling.md`,
  `PREREG_entity_value_target.md`, `PREREG_minimal_strength_core.md` (2), `PREREG_round_transition_search_sampling.md` (3),
  `PREREG_rust_data_layer.md`, `evaluations/exploiter_build_plan.md`, `evaluations/v29_program_agent_plan.md` (2).
  Die Rust-Karte `removal_map_rust_net_mcts.md:106` hielt fest: "Nicht Teil des Rueckbaus, lebt: MOSAIC_MOON_TARGET_SOURCE ...";
  das gilt fuer den Rust-Teil (Mond-Kopf, `NodeKindSims.moon_order`); die hier betrachtete Trainingsseite `played` ist ein
  anderer Gegenstand. `docs/test_review_2026-12-19/detail_py_arms.md:115` nennt `moon_target_from_policy` unter "keine Anweisung,
  nur Beobachtung".

---

## 3. `MOSAIC_MASK_DICE_TRIGGER`

### 3.1 Lesestellen, Default, Setzer

- Einziger Leser: `file_cache_key.py:186-195` (`_mask_dice_trigger_key()`: `os.environ.get("MOSAIC_MASK_DICE_TRIGGER") == "1"`,
  exakt "1", nichts sonst). Default: ungesetzt = aus.
- Verbraucher der Funktion: `file_cache_key.py:733-734` (Block-Marker), `corpus_dataset.py:920,923-924` (Fenster-Marker),
  `corpus_dataset.py:1247,1250` (`mask_dice_trigger = _mask_dice_trigger_key()` in `MosaicDataset.__init__`), `:1321`
  (Durchreichen), `corpus_build.py:82` (Parameter `mask_dice_trigger` von `build_record_arrays`), `:757-760`
  (`if asymmetric_policy_masked(step, mask_dice_trigger): pol_w = 0.0`), `corpus_build.py:43` (Import),
  `corpus_dataset.py:473-487` (`asymmetric_policy_masked`: **nach Entfernen der S-Maske besteht die Funktion nur noch aus
  `if mask_dice_trigger and step.get("dice_trigger") is True: return True; return False`**, gelesen).
- Sonde: `tools/probes/target_audit.py:161` (Docstring), `:433` (Import `_mask_dice_trigger_key`), `:438`,
  `:440-441` (`asym(step)` ruft `cd.asymmetric_policy_masked`), `:778` (Artefaktfeld `"mask_dice_trigger"`). Wo `asym`
  weiter benutzt wird: UNGEPRUEFT.
- Setzer: keiner. Grep `MASK_DICE_TRIGGER` ueber `models/*.recipe.json`, `*.spec.json`, `tools/chains/*`, `*.ps1/*.sh`,
  `.claude/`, `tools/hooks`: 0 Treffer; Wurzel-*.py (`self_play.py`, `train.py`, `train_manifest.py`): 0 Treffer fuer den Knopf
  (`self_play.py:765` nennt nur das Record-Feld `dice_trigger` in einer Meldung). Der Rust-Code liest den Knopf nicht
  (Grep `engine/src`: nur `knob_registry.rs:171`). Das Record-Feld `dice_trigger` wird von der Rust-Erzeugung geschrieben und
  bleibt unberuehrt (anderer Gegenstand; der Rueckbau betrifft nur die Trainings-Maske).
- Test-Notiz im Baum: `tools/tests/test_asymmetric_policy_masks.py:8-9` ("hat keine Tests mehr (Stufe 2 des Test-Reviews,
  2026-12-20)"). `detail_py_arms.md:26` fuehrt ihn "default aus (docs/knobs.md:302), in keinem Rezept".

### 3.2 Cache-Key-Anteil

- Fenster: `corpus_dataset.py:923-924` `+maskdicetrigger_v1`; Block: `file_cache_key.py:733-734` `|maskdicetrigger_v1`;
  beide nur bei gesetztem Knopf. **Bei Default wird nichts angehaengt**: Entfernen laesst den Schluessel unveraendert
  (gelesen; Standing-Pin wie oben nur fuer den Fenster-Schluessel). Der Test `test_window_key_covers_data_knobs.py:58,81`
  traegt `_mask_dice_trigger_key` in `DATA_KNOBS` und `BOTH_KEYS`: beide Zeilen muessen im selben Zug raus, sonst rot.

### 3.3 Betroffene Tests und Preregs

- `tools/tests/test_asymmetric_policy_masks.py`: `:8-9` (Docstring), `:23` (`DICE_ENV`), `:69` und `:103`, `:105` (das
  `_Env(**{EPS_ENV: ..., DICE_ENV: None})`-Muster; Leser-Test `:62-76` prueft die S-Maske `MOSAIC_AGGR_OWN_Q_EPS`).
  Nach dem Rueckbau bleibt `DICE_ENV` ohne Verbraucher.
- `tools/tests/test_window_key_covers_data_knobs.py:58,81`.
- Prereg: `PREREG_asymmetric_selfplay.md` (Kopf ENTSCHIEDEN "nicht mehr verfolgt"; F2 `:143`: "Ausloeser-Record: behalten mit
  Policy- und Wertziel, markiert als dice_trigger"), `evaluations/asymmetric_selfplay_build_plan.md` (1 Treffer),
  `docs/test_review_2026-12-19/detail_py_arms.md:26,115`.

### 3.4 Registry und Tot-Pruefung (wie `registered_non_dead_knobs_exist_in_code`)

- `knob_registry.rs:171`: `MOSAIC_MASK_DICE_TRIGGER`, `status: Diagnose`, Default "aus (nur =1)", Zweck nennt
  `corpus_dataset.py asymmetric_policy_masked`, `file_cache_key.py _mask_dice_trigger_key`, "Der Rust-Code liest den Knopf
  nicht, er ist hier nur registriert".
- Einzige Lesestelle in der Scan-Menge: `file_cache_key.py:195`. Faellt sie, stuende der Eintrag stale
  (`knob_registry.rs:408-422`) und der Cargo-Test `registered_non_dead_knobs_exist_in_code` wuerde rot. Also im selben
  Zug `status: KnobStatus::Tot` mit "entfernt 2026-12-..; Verdikt PREREG_asymmetric_selfplay.md par.9" (Vorbild:
  `knob_registry.rs:210` `MOSAIC_AGGR_OWN_Q_EPS`, `:169` `MOSAIC_CACHE_ROOT_MARGIN_MOMENTS`).
  Nicht mit Rust verwechseln: eine Rust-Aenderung (Registry) braucht Wheel-Bau fuer `knob_registry_json()`,
  `docs/knobs.md` wird aber aus der `.rs`-Datei direkt generiert (kein Wheel noetig).
- `docs/knobs.md:77` (Liste), `:231` (Tabellenzeile).
- Auch bei `Tot`-Setzen gilt: eine gesetzte Variable wird dann still ignoriert. Muster `retired_arms.py` erzwingt dagegen einen
  harten Abbruch (`require_aggr_own_q_eps_unset`). **Dieses Muster NICHT in `retired_arms.py` erweitern** (Abschnitt 5: die
  Datei importiert die laufende Erzeugung); falls ein Waechter gewuenscht ist, in `engine/py/retired_towers.py` (Muster
  `RETIRED_*_OPTIONS`, importiert nur `neural_net`/`train`-Seite) oder als neuer Baustein. Entscheid offen: da der Knopf nie
  in einem Rezept stand, ist "still ignoriert" fuer ihn vertretbar (Annahme).

---

## 4. Uebersicht: Registry- und Tot-Pruefung der drei Knoepfe (Scan-Menge: `engine/src/*.rs`, Wurzel-*.py, `engine/py/**.py`)

| Knopf | Registry-Zeile (`knob_registry.rs`) | Status heute | Lesestellen heute (Scan-Menge) | Nach Rueckbau |
| --- | --- | --- | --- | --- |
| `MOSAIC_REACH_TARGET_K1` | `:77` | Aktiv | `reach_target.py:30`, `:43`; `train_manifest.py:90` | `Tot`, wenn auch `train_manifest.py:90` faellt; sonst Zweck-Text neu |
| `MOSAIC_MOON_TARGET_SOURCE` | `:167` | Aktiv | `file_cache_key.py:39`; `train.py:3701` (Setter, `environ[` zaehlt); `tmp_fw_train_head.py:4305` (untracked) | `Tot` |
| `MOSAIC_MASK_DICE_TRIGGER` | `:171` | Diagnose | `file_cache_key.py:195` | `Tot` |

Gelesen: Scan-Funktion `knob_registry.rs:335-344`, Marker `:253-266`, Extraktor `:291-321`, Tests `:382-422`.
`knobs.md` Kopfzeile "Stand: 134 Knoepfe (67 aktiv, 61 diagnose, 6 tot, 0 geplant)" aendert sich durch die Regeneration.
Hinweis: die Registry-Aenderung ist eine Rust-Quelltext-Aenderung; der Test laeuft erst mit `cargo test --release`
(CPU-Last, nicht waehrend der Erzeugung). Der Wert fuer den Python-Teil (`check_conventions` Regel 6) laesst sich ohne Wheel
nach `python tools/generate_knob_docs.py` pruefen.

---

## 5. Beruehrt der Rueckbau Dateien, die die laufende g4-Erzeugung oder ihr Cache-Bau LIEST oder IMPORTIERT?

Stand der Erzeugung: `logs/g4_generation_s1.status` = "laeuft s1-policy seit 2026-12-21T09:26:24" (gelesen). Kette:
`tools/chains/entity_g4_generation.ps1` startet `self_play.py --recipe models/entity_g4_generation.recipe.json --class ...`
(`:50-54`).

**Von der laufenden Erzeugung gelesen/importiert (gelesen: Import-Zeilen und Kette):** `self_play.py`
(Importe `:21-27`, `:45` `tools.recipe_config`, `:91-94` `config`, `selfplay_manifest`, `corpus_io`, `selfplay_knobs`,
`:108-114` torch/`mosaic_rust`, `:123` `selfplay_worker`), `selfplay_knobs.py` (Importe `:21-28`: `config`,
**`retired_arms`**), `selfplay_worker.py` (`:15-22`: `selfplay_knobs`), `selfplay_manifest.py`
(`:17-22`: `config`, `tools.recipe_config`), `corpus_io.py`, `config.py`, `retired_arms.py` (Wurzel),
`tools/recipe_config.py` (nur Standardbibliothek), `models/entity_g4_generation.recipe.json`, die g3-b31sN-Specs,
Modelle. `self_play.py` und seine Importe ziehen **weder** `engine/py/corpus_dataset.py` noch `file_cache_key.py`,
`corpus_build.py`, `neural_net.py`, `reach_target.py`, `train.py`, `train_manifest.py`. Die Arbeiter-Prozesse
(`selfplay_worker`) laden beim Start nur die genannten Module nach (Annahme: Windows-`spawn`; belegt ist dafuer nur der
Kommentar `train.py:18-20` fuer den Training-DataLoader).

**Antwort Teil 1:** keine der fuer die drei Knoepfe zu aendernden Dateien steht in dieser Liste. Die einzige
Beruehrung waere eine Erweiterung von `retired_arms.py` (Waechter wie in 3.4): **unterlassen**, solange die Erzeugung laeuft.
Auch nicht anfassen: `config.py`, `selfplay_*.py`, `corpus_io.py`, `tools/recipe_config.py`, `self_play.py`,
`models/entity_g4_generation.recipe.json`.

**Von einem kuenftigen g4-Cache-Bau und vom g4-Training gelesen (alle diese sind Zieldateien des Rueckbaus):**
`engine/py/corpus_dataset.py`, `corpus_build.py`, `file_cache_key.py`, `neural_net.py` (Import `reach_target`),
`reach_target.py`, `corpus_cache_io.py` (nicht zu aendern), `tools/build_cache_incremental.py`, `build_cache_parallel.py`
(`mp.Pool` `:310`, `MosaicDataset(..., **kwargs)` `:58`), `build_cache_serial.py`, `train.py`, `train_manifest.py`,
`tools/window_train_split.py`, `tools/checkpoint_val_eval.py` (importiert `build_cache_incremental._block_path`, `:295`),
`tools/cache_doctor.py` (liest nur Manifeste/Caches). Fakt zum Stand: ein g4-Cache-Bau-Skript existiert nicht in `tools/chains`
(Glob `*g4*`: nur Erzeugung, Probe, Sims-Vorschau, Absorption, Bitcheck, Zweitmaschinen-Anleitung); `PREREG_entity_g4_experiment_plan.md:578-579`
nennt "Cache-Bau und Training stehen aus", `:1277-1278` erlaubt den Cache-Bau als Nebenlast neben der Erzeugung. Ob gerade ein
Cache-Bau laeuft: NICHT geprueft (keine Prozessliste gelesen).

**Folgerung (Annahme, nicht gelaufen):** `build_cache_incremental.py`/`build_cache_parallel.py` bauen `kwargs` im Elternprozess
(`:297-298`, `:302-303`) und reichen es als `**kwargs` an `MosaicDataset` in den Pool-Arbeitern. Aendert man `MosaicDataset`
(Parameter weg) waehrend ein solcher Bau laeuft, rufen frisch gestartete Arbeiter (laden das Modul neu von der Platte) mit dem
im Elternprozess noch alten `conjunction_head=False` das neue `MosaicDataset` auf: TypeError. Darum die Cache-Bau-Dateien in
EINEM Zug und NUR, wenn kein Cache-Bau lebt.

---

## 6. Vorschlag zur Reihenfolge der Edits (Schreibarbeit jetzt moeglich, Verifikation erst nach der Erzeugung)

CLAUDE.md: Dateien lesen/schreiben ist keine Nebenlast, Tests/Python-Laeufe/`cargo` sind es (Wanduhr-/ungemessene Bauform).
Bei laufender Erzeugung darum: Edits ja (ausser den in Abschnitt 5 genannten Dateien), jeder Lauf/Test/Commit-Hook erst
danach. Commit nicht waehrend der Erzeugung (Hook scannt das Repo, "Grenzfall").

0. **Vorher-Matrix (nach Erzeugungsende, vor dem ersten Edit):** ein Wegwerf-Skript im Scratchpad (nicht im Repo) rechnet
   `window_cache_key` und `per_file_cache_key` ueber eine feste Matrix (encoder flat/2d, `value_target_variant`
   default/nortv, Umgebung ohne und mit je einem anderen datenveraendernden Knopf, z.B. `MOSAIC_CHIP_MEMORY_FEATURES`)
   und speichert `.key`, `.material`. Nach den Edits dasselbe Skript, Vergleich Byte fuer Byte. Das ist der Lauf-Beleg
   fuer "Cache-Key-Gleichheit" des Plans; der Pin `KEY_WITH_SWITCH_OFF` deckt nur eine Zelle. Dazu `python train.py`
   Default-Bitgleich (SHA-256 des `state_dict` nach 1 Epoche mit festem Seed; Vorbild Schritt 9/E7 im Plan) fuer die
   `train.py`-Aenderung. Kosten nicht gemessen (UNGEPRUEFT).
1. **`MOSAIC_MASK_DICE_TRIGGER` zuerst** (kleinster Radius, keine Test-Fixtur, kein Parameter in Sonden/Aufrufern):
   `corpus_build.py` (43, 82, 757-760) -> `corpus_dataset.py` (473-487 loeschen, 915-924 nur den Marker-Teil, 1247-1250,
   1321) -> `file_cache_key.py` (186-195, 733-734) -> `tools/probes/target_audit.py` (161, 433-441, 778) ->
   `test_window_key_covers_data_knobs.py:58,81`, `test_asymmetric_policy_masks.py` (8-9, 23, 69, 103, 105) ->
   `knob_registry.rs:171` auf `Tot` -> `generate_knob_docs.py` -> Prereg-Vermerk. Die `require_aggr_own_q_eps_unset`-Aufrufe
   in `corpus_dataset.py:921-922,1248-1249` und `file_cache_key.py:731-732` gehoeren zur S-Maske und BLEIBEN.
2. **`MOSAIC_MOON_TARGET_SOURCE=played`** (mittel; 13 Sonden, `train.py`, 8 Tests): zuerst die **Leser des Manifest-Schluessels**
   absichern (die vier Sonden mit `recipe["moon_target_source"]`, Abschnitt 2.4), dann `corpus_build.py` (48, 79, 605-617),
   `corpus_dataset.py` (310-349 loeschen, 573-574 Parameter, 606-625, 736-746, 1166, 1274-1279, 1316, Docstring 1005-1006),
   `file_cache_key.py` (18-40, 682-684), `train.py` (28 + Reservierung, 820, 1327, 1513, 1587, 2275, 3428-3438, 3701, 3722), dann die
   Sonden-Durchreichen, dann Tests (`test_cache_key_knobs_are_env_coupled.py` Entscheid, `test_train_recipe.py:94-106`,
   `test_window_key_covers_data_knobs.py:51,74`), Registry `:167` `Tot`, Docs.
   `--moon-target-source` verschwindet damit aus `cli_args` neuer Manifeste (im Vergleich gegen die Referenz ein erwarteter
   Unterschied: 45 `cli_args`-Schluessel im Plan-Beleg Schritt 9/E7, danach 44).
3. **`conjunction_head` + `reach_target.py` zuletzt** (groesster Radius, 40 Dateien): in EINEM Fenster, da der
   Parameter durch `build_cache_*` per `**kwargs` laeuft. Reihenfolge innerhalb: Aufrufer zuerst entlasten (Sonden, Tests,
   `train.py`, `build_cache_*`, `stamp`, `window_train_split`, `checkpoint_val_eval`), dann `corpus_dataset.py`/`file_cache_key.py`
   (Parameter, Zweige, Import), dann `neural_net.py:46-47`, `reach_target.py` loeschen, `tools/size_baseline.json:7`,
   `train_manifest.py:90`, Registry `:77`. Alternativ in zwei Commits: (a) alle Aufrufer UND `MosaicDataset`/`window_cache_key`/
   `per_file_cache_key` ohne Parameter, (b) `reach_target.py` samt Re-Export und `train_manifest`-Feld. Zu entscheiden:
   `tools/migrate_cache_key_to_names.py` (einziger True-Pfad) loeschen statt editieren (Einmal-Werkzeug vom 2026-12-03;
   `docs/tools_index.md:65`, `docs/pitfalls.md:522` nennen es; Entscheid Nutzer, da Loeschen).
4. Danach: `python tools/generate_knob_docs.py`, `python tools/generate_prereg_index.py` (falls ein Kopf bewegt wird),
   `python tools/check_conventions.py`; Vermerke in `PREREG_moon_stack_order.md`, `PREREG_reachability_target.md`,
   `PREREG_asymmetric_selfplay.md`; Rueckwaerts-Pruefung (CLAUDE.md Teil 5) ueber `evaluations/`, `docs/`, Code fuer die Namen.
   Erst nach Erzeugungsende: Python-Suite (Vorbild Schritt 10/E7: 748 Tests, rund 105 s, nicht aus dem Dateisystem
   gemessen, Plan-Angabe), `cargo test --release` fuer die Registry (mit Python-DLL im PATH), Wheel-Bau nur fuer die
   Registry-JSON noetig (kein Verhalten); Anker-Invarianz (`/mosaic-anchor-invariance`) nur, wenn ein Wheel neu gebaut wird.

Nicht Teil dieses Schnitts, aber beim Greppen aufgefallen: `tmp_fw_train_head.py` (untracked, fremd) haelt alte Kopien von
`conjunction_head=False` (`:1842,:1916`), `MOSAIC_MOON_TARGET_SOURCE` (`:28`, `:4305`) und traegt damit den Registry-Scan
fuer `MOSAIC_MOON_TARGET_SOURCE` mit; nicht anfassen.

---

## 7. Was ich NICHT geprueft habe

- Keine Ausfuehrung: kein Test, kein `cargo`, keine Schluessel-Matrix, kein Bitgleich-Lauf, keine Prozessliste. Alle
  "Schluessel unveraendert"-Aussagen sind Lesebefunde der `if`-Zweige (`corpus_dataset.py:745,794`, `file_cache_key.py:662,682,733`),
  gestuetzt nur durch den einen Pin `KEY_WITH_SWITCH_OFF` (nicht neu gelaufen).
- Ob zur Stunde ein g4-Cache-Bau oder ein Training laeuft: nicht gelesen (nur `logs/g4_generation_s1.status`).
- Transitive Importe von `tools/recipe_config.py`, `selfplay_*` ueber die direkten Importzeilen hinaus (nur Importzeilen per Grep,
  keine vollstaendigen Dateien gelesen); ob eine weitere Wurzel-/`engine/py`-Datei zur Laufzeit der Erzeugung nachgeladen wird:
  UNGEPRUEFT.
- Dass `mp.Pool` unter Windows `spawn` benutzt und frische Arbeiter die Module neu von der Platte laden: Annahme
  (Standardverhalten), `build_cache_*` nicht auf `set_start_method` durchsucht.
- Herkunft des `recipe`-Dicts bei `averaged_target_gap.py`, `entity_capacity_probe.py`, `entity_role_ablation_probe.py`,
  `net_search_divergence.py`, `booked_paired_ubrier.py`, `value_residual_report.py` u.a.: nur die Aufrufzeilen gesehen.
- Sonden-Rumpf (`target_audit.py`: wo `asym` benutzt wird; `deviation_novelty.py:271` Dict), `tools/cache_doctor.py` ueber die
  gelesenen Zeilen hinaus, `tools/stamp_cache_key.py` und `window_train_split.py` ausser der Aufrufzeile.
- Ob `tools/size_baseline.json` bei einem nicht mehr vorhandenen Eintrag meckert (nur Struktur der Pruefung gelesen,
  `check_conventions.py:167-179`); `tools/generate_knob_docs.py` Verhalten bei `Tot`-Zeilen (nicht gelesen).
- Ob `docs/tools_index.md`, `docs/audit_entity_prereg_vs_code.md`, `docs/working_rules.md` weitere Nennungen enthalten
  (nur `docs/*.md` per Grep auf die Namen; Treffer oben vollstaendig fuer diese Muster, aber andere Schreibweisen nicht).
- Archiv-/Verlaufs-Dateien (`archive/`, `dist/`, `logs/`, `evaluations/artifacts`, `models/manifest_*`) bewusst nicht
  durchsucht, ausser dass die Manifeste das Feld `reach_target_k1` (Wert `null`) und `cli_args.moon_target_source` tragen
  (Stichprobe `manifest_train_g1-b01_...:228`, nicht gezaehlt).
- Preregs: nur Kopf (Zeile 1-2) von sechs Preregs und die genannten Treffer gelesen, keine Rueckwaerts-Pruefung der
  Konsumenten der Zahlen; Vermerk-Stellen (Paragraphen) nicht festgelegt.
- Rust-Seite: `engine/src` nur per Grep auf die drei Namen (Treffer ausschliesslich `knob_registry.rs:77,167,171`);
  `lib.rs:2225` nur als Export gesehen, Lebensdauer `column_is_completable` nicht neu bewertet.
- Annahme (markiert): "still ignoriert" reicht fuer `MOSAIC_MASK_DICE_TRIGGER` nach `Tot`, weil nie in einem Rezept.
