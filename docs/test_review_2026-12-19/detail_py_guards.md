# Review Python-Guards (tools/tests, 31 Dateien): Relevanz, Redundanz, Wert

Stand 2026-12-19, rein statisch gelesen (Quelltext, `ls`, `grep`, Prereg-Koepfe); **nichts ausgefuehrt, nichts geaendert**. REGEL 0: Pruefstellen stehen in der Begruendungsspalte; 'Annahme' / 'ungeprueft' sind ausdruecklich markiert.

**Zaehlung:** 'n Tests' = Methoden `def test_*` je Datei (Regex `^\s+def test_`, Skript `scratchpad/gen_py_guards.py`; Grundmenge 31 Dateien in `tools/tests/`; Einheit Testmethode, `subTest` zaehlt nicht). Zum Vergleich: der Pre-commit-Kommentar (`tools/hooks/pre-commit:22`) nennt 1118 Tests / 85 s fuer das GANZE tools/tests (Stand 2026-12-08, ungeprueft aktuell); diese 31 Dateien tragen davon 316 Methoden.

## Summen

- Ausgangslage: **316 Testmethoden** in 31 Dateien.
- **KEEP (bleibt unveraendert): 148**
- **REDUCE (Fall bleibt, in Tabellen-/Nachbartest zusammengelegt): 60**
- **DELETE (ersatzlos: toter Test/Arm, Konstanten-/Zeilen-Pin, Tautologie, Duplikat): 108**
- Soll-n nach Aufraeumen: **149** = 148 KEEP + 1 NEUER Test ('alle `models/*.recipe.json` gegen den echten Parser'). Die 60 REDUCE-Faelle gehen als subTest-Zeilen in vorhandene Tests auf oder sind von einem Nachbartest ueberdeckt; wo dafuer ein neuer Tabellentest noetig ist (recipe_config Lade-Ablehnungen, export_partial_load Abbruchfaelle, silent_skip Regex-Tabellen, ggf. 2-3 weitere), kommen **hoechstens ~6** dazu: Bandbreite **149-155** statt 316 (ungefaehre Schaetzung der Zusammenlegungen, nicht gemessen).
- Datei-Urteile: alle 31 Dateien behalten mindestens ein reales Invariant (Urteil je Datei 'REDUCE', keine komplett DELETE). Zwei Dateien sind als Ganzes Rueckbau-Kandidaten, abhaengig von Nutzer-Entscheiden: `test_file_row_weight.py` (Knopf `--file-weight-share`, `PREREG_entity_net_tiling.md:1241-1244`) und `test_g3_training_knobs.py` (Faktor C/E 'kein Effekt', `PREREG_entity_g3_experiment_plan.md` Zeile 1). Bei Rueckbau beider Knoepfe sinkt Soll-n um weitere 13 (3 + 10).

## Tabelle je Datei

| Datei | n Tests | Urteil | Soll-n | weg: DELETE / REDUCE | Begruendung mit Pruefstelle |
|---|---:|---|---:|---|---|
| `test_recipe_config.py` | 72 | REDUCE | 36 | 1 / 35 | Getesteter Code `tools/recipe_config.py` lebt und wird von self_play.py, train.py, tools/paired_gating.py, selfplay_manifest.py, train_manifest.py, tools/round_block_forms.py importiert (grep `recipe_config`, 8 Treffer inkl. tmp_fw_train_head.py). Tragende Grundlage jedes Messlaufs (Manifest, Rezept-Waechter): Invariante KEEP. Aber die 72 Methoden pruefen meist EINEN Ablehnungspfad je Methode; die 9 Lade-Ablehnungen und die Typ-/Env-/Kommandozeilen-Ablehnungen gehen in je einen Tabellentest mit subTest (Vorbild `test_wrong_type_aborts`, Z.400). `test_v34_recipe_expects_kl_only...` (Z.265) pinnt die Klassenliste von `models/v34.recipe.json` (Daten-Pin, Generation v34 abgeschlossen); die Mechanik deckt `test_class_extends_and_overrides...` synthetisch. |
| `test_self_play_recipe.py` | 34 | REDUCE | 10 (+1 neu) | 25 / 0 | Die weg-Liste sind Daten-/Zeilen-Pins oder Duplikate: (a) `test_v34_draft_mirrors_the_v33...` ueberspringt sich IMMER (skipTest Z.143; `tools/night_v33_generate.sh`, `tools/night_v33_b03_b04.sh` fehlen laut `ls`) = toter Test; (b) `test_v34_*` pinnen Seeds, Modellnamen und env von `models/v34.recipe.json` (Generation abgeschlossen); (c) `TiebreakSideClasses` (10 Methoden) pinnt Klassen/Seeds/Spielzahlen von `models/v35_probes2.recipe.json`; `PREREG_asymmetric_selfplay.md` Zeile 1 = ENTSCHIEDEN, 'nicht mehr verfolgt (Projektabschluss 2026-10-09)'; (d) `DomeDiceClass`/`AsymmetricClassesGuard` haben dieselbe Form und wiederholen `recipe_config.check_engine_config` (test_recipe_config); (e) von `RetiredArmsGuard` pinnen 4 von 5 die Abwesenheit zurueckgebauter Flags/Variablen, nur `test_env_guard` prueft `retired_arms.py` (lebt, 57 Zeilen); (f) `WithoutRecipeUnchanged` wiederholt `test_recipe_config.test_without_recipe_it_is_a_plain_parse` (Z.315); `...old_fields_plus_null_recipe...` pinnt die exakte Manifest-Schluesselmenge (Z.525), bricht bei jedem additiven Feld. Bleibt: `test_every_worker_variable_is_reserved`, `test_env_guard`, `test_with_recipe_block`, Ordering x3 (Rezept-env vor Imports/OnceLock; Waechter vor Manifest/Chunk; Worker-env vor Engine-Import). NEU (+1): ein Test, der JEDES `models/*.recipe.json` (43 Dateien laut `ls`) mit tool self_play/train gegen den echten Parser prueft, statt je Arm ein Daten-Pin. |
| `test_train_recipe.py` | 21 | REDUCE | 6 | 15 / 0 | `G2B31AndTowerRecipes` (2) und `G2B35Recipe` (6) pinnen Klassen von `models/entity_g2_b25/b35/towers.recipe.json`; die Arm-Linie ist per `PREREG_entity_shared_base_towers.md` Zeile 1 'NEIN, GESCHLOSSEN (Nutzer 2026-12-08)'; `test_chain_maps_arms_to_existing_classes` (skipUnless, Z.270) ueberspringt sich IMMER, weil `tools/chains/entity_g2_b35.ps1` fehlt (ls). `test_class_overrides_common`/`test_unknown_key_aborts`/`test_self_play_recipe_is_refused`/`WithoutRecipeUnchanged` wiederholen test_recipe_config (Z.192, 271, 349, 315). `test_without_recipe` pinnt die Manifest-Schluesselmenge (Z.327-332), `test_single_extra_parser_step` zaehlt Aufrufe (Zeilenform). Bleibt: `test_arm_recipe_reproduces_the_v33_command_line` (echter train-Parser, synthetisches Rezept im Test), `test_moon_target_source_env_is_reserved`, `test_with_recipe_block`, Ordering: env vor Imports, Ueberschreib-Waechter vor Datenaufbau (Code-Review #23), atomares Checkpoint-Schreiben (ohne die feste Zaehlung `== 5`, Z.370). |
| `test_paired_gating_recipe.py` | 7 | REDUCE | 3 | 3 / 1 | tools/paired_gating.py ist das Gating-Werkzeug (aktiv). Bleibt: Klasse+common erreichen den echten Parser; gruener Waechter schreibt Rezept ins Artefakt; Waechter bricht VOR dem ersten Block ab (Verhaltenstest mit Fake-Engine, Z.135-146). Weg: Duplikate von test_recipe_config (Z.271, 315); `...old_fields_plus_null_recipe...` pinnt die exakte Feldmenge `OLD_RESULT_KEYS` (Z.33-40). `test_main_writes...` ist durch `test_with_recipe_block_and_green_guard` ueberdeckt (nur die `main()`-Verdrahtung kommt dazu). |
| `test_selfplay_manifest_flags.py` | 8 | REDUCE | 5 | 3 / 0 | Kern bleibt (Quelltext-Invarianten mit echter Fehlerklasse): jedes argparse-Flag steht im Manifest oder in EXCEPTIONS; `test_generation_knobs_reach_the_worker_environment` (Manifest darf nichts behaupten, was der Worker nicht setzt); Spec-Block-Inhalt/sha256 und unlesbare Spec. Weg: `test_worker_sets_environment_before_importing_the_engine` ist vakuos (Schleife Z.128-136 vergleicht je env dasselbe `export_at < import_at`) und doppelt `test_self_play_recipe.test_new_knobs_reach_the_worker_before_the_engine_import` (Z.563); `test_manifest_writes_the_block` pinnt eine Codezeile (Z.181); `test_no_spec_means_no_block` trivial. |
| `test_train_manifest_flags.py` | 13 | REDUCE | 2 | 11 / 0 | 2 von 13 sind ein echtes Invariant (jedes train.py-Flag landet im Manifest oder ist namentlich ausgenommen; Fehlerklasse Audit 2026-09-06; Z.86-97). Die uebrigen 11 sind woertliche Quelltext-Snippet-Pins (z.B. `assertIn('if loss_weighting != "fixed":\n _cli_args[...]', text)`, Z.106-204) auf einzelne Arme (Tuerme, g2-b35..b38, g2-b82/83, par.4k): reine Zeilenform, brechen bei jeder Umformatierung und pruefen kein Verhalten. Ihr Schutzziel 'Manifest bitgleich zum Bestand' gehoert in einen Verhaltenstest. `test_exception_targets_exist` liest den Grund-Text per Regex (Z.99-104), tautologisch. |
| `test_spec_env.py` | 16 | REDUCE | 9 | 4 / 3 | Wertvollster Waechter der Gruppe: `every_known_field_is_decided`/`mapping_invents_no_fields`/`exceptions_are_real_fields`/`env_names_exist_in_the_knob_registry`/`no_ab_spec_carries_an_unmapped_field` halten die Spec-Feld->Env-Abbildung gegen `KNOWN_FIELDS` in `engine/src/net_mcts/search_config.rs` (existiert, 3 Treffer `KNOWN_FIELDS`) und gegen `models/*.spec.json`; Fehlerklasse 'zwoelf Felder hinterher' war real (Dateikopf). Weg: `every_exception_carries_a_reason` (len>10, tautologisch, Z.79), `the_five_fields_from_par8h` (Daten-Pin, durch every_known_field_is_decided ueberdeckt), triviale EnvText-/Leerfall-Tests; Lesbarkeits-Check und Zwei-Quellen-Faelle in den jeweils verwandten Test. |
| `test_spec_add_field.py` | 4 | REDUCE | 3 | 1 / 0 | `tools/spec_add_field.py` lebt (docs/tools_index.md:89; check_conventions.py:918-1046 nennt ihn als Handgriff), aber selten genutzt. Bleibt: Einfuegeposition, nie ueberschreiben, `--check` schreibt nicht (drei Sicherheitszusagen eines Schreibwerkzeugs auf `models/*.spec.json`). Randfall 'ohne heuristik_variante hinten' ist Zeilenform. |
| `test_g3_training_knobs.py` | 16 | REDUCE | 10 | 4 / 2 | Faktor C (`--margin-form-search-mu`, `MOSAIC_CACHE_ROOT_MARGIN_MOMENTS`) und Faktor E (`--weight-decay`) leben in train.py (Z.410-455, 1055, 1355-1357); `docs/knobs.md:300` fuehrt den Cache-Knopf 'aktiv/OFFEN'. ABER `PREREG_entity_g3_experiment_plan.md` Zeile 1: 'C/E kein Effekt'; nach CLAUDE.md 'Rueckbau gehoert zum Verdikt' stehen Rueckbau oder 'bleibt'-Begruendung aus (Prereg noch OFFEN, Nutzer-Entscheid ungeprueft). Wird zurueckgebaut, geht die GANZE Datei (Soll-n 0). Bis dahin bleiben die echten Mathe-/Verhaltenstests (AdamW-Gruppen, entkoppelter Verfall, Glocke, Mischziel, Cache-Schluessel beider Ebenen). Weg: Text-Pin der Adam-Zweige (Z.52-59), Dubletten, triviale Fehlerpfade. |
| `test_g2_record_fields_tolerated.py` | 2 | REDUCE | 1 | 1 / 0 | Der verbleibende Test `test_cache_identical_with_and_without_new_fields` sichert eine WIEDERKEHRENDE Fehlerklasse (jedes neue Record-Feld muss den Cache byte-gleich lassen; Auftrag aus PREREG_entity_g2_window.md par.7). Braucht das Wheel (setUpClass, bewusst hart: 'ohne Wheel kein Beleg'). `test_engine_writes_tiling_choice` prueft die Engine statt den Leser (Sanity-Selbstzweck). |
| `test_lr_start_fraction.py` | 17 | REDUCE | 7 | 6 / 4 | `--lr-schedule-start-epoch` lebt in train.py (Z.1055; Folgearm-Knopf Z.1355 ff.; in `models/entity_g3_train.recipe.json` erwaehnt, Einsatz in aktuellen Rezepten ungeprueft). 17 Methoden fuer einen LR-Versatz sind ueberdimensioniert: Kern = Fehlerfunktion, LR je Schritt gegen den durchgehenden Lauf (Gleichheitspruefung Z.135-147), Epochenzaehlung, Teilepoche im Loop. Weg: Text-Pin `assertIn(...src)` (Z.195), Parser-Default-Test (Dublette von test_train_recipe), `plan_end_check` (Dublette von Error). Kopplung: importiert `test_towers_followup_arms` und `test_train_recipe.fresh_parser` (fragile Querverweise zwischen Testdateien). |
| `test_file_row_weight.py` | 9 | REDUCE | 3 | 6 / 0 | `--file-weight-share` ist ein Rueckbau-Kandidat: `PREREG_entity_net_tiling.md` Z.1241-1244 'zurueckbauen oder als bleibt begruenden' (Nutzer-Entscheid offen), 3f 'NICHT GETRAGEN' (Z.1229), Prereg-Kopf: 'Runde 1 und volles Fenster (3f) negativ'. Einsatz nur in untracked `tmp_fw_train_head.py` und `data/tmp_fw_recipe.json`. Empfehlung: bei Rueckbau die ganze Datei loeschen (Soll-n 0). Bis zum Entscheid 3 Tests (Faktor, Zeile-zu-Datei-Zuordnung, Abbruch bei Abweichung). |
| `test_window_key_covers_data_knobs.py` | 4 | REDUCE | 3 | 0 / 1 | Quelltext-Pin MIT echter Fehlerklasse (v29: `MOSAIC_SPECIAL_PLANES_OFF` fehlte im Fensterschluessel, b03 ueberschrieb b02; Dateikopf): jeder datenveraendernde Knopf der kuratierten Liste steht im Material von `window_cache_key` und (BOTH_KEYS) im Block-Schluessel. KEEP 3. `test_key_material_is_a_single_expression` (Z.151-165) ist ein Wachhund ueber den Wachhund (Zeichenkette `cache_key_material = (`). |
| `test_window_cache_key_planes_ablation.py` | 4 | REDUCE | 3 | 1 / 0 | Haelt den zentralen Stolperdraht `KEY_WITH_SWITCH_OFF = "484772bf96fb"` (Z.60) fuer den Default-Fensterschluessel plus die Original-Falle (Schalter an != aus). KEEP 3. `test_legacy_mode_...` rechnet den ALTEN Volle-Pfade-Schluessel (`LEGACY_FULL_PATH_KEY`, Literal) nur fuer das Migrationswerkzeug nach; die Migration lief 2026-12-03 (Commit 085e6626), `tools/migrate_cache_key_to_names.py` ist Einmalwerkzeug. |
| `test_cache_key_feature_formula_version.py` | 3 | REDUCE | 2 | 1 / 0 | Beide Kern-Tests (Formelversion und `MOSAIC_FEATURES_FROM_RUST` aendern BEIDE Schluessel) schuetzen die Fehlerklasse 'Knopf nur in einem Schluessel' (PREREG_rust_data_layer.md par.9/9a, Dateikopf). `test_marker_is_in_the_window_material` prueft Materialtext (Lesbarkeit), keine Funktion. |
| `test_cache_key_knobs_are_env_coupled.py` | 5 | REDUCE | 3 | 1 / 1 | Schuetzt die Fehlerklasse 'Sachwert als Default eines Cache-Schluessel-Knopfs' (Vorfall 2026-09-16, 1,15 GB ueberschrieben). Bleibt: `test_no_new_knob_with_a_concrete_default`, `test_env_coupling_actually_works` (Verhalten), Chip-Fall. Weg: `legacy_list_only_shrinks` ist `len(...) <= 3` bei 3 Eintraegen (Konstanten-Pin); `moon_target_source_asks_the_environment` ist durch `no_new_knob...` + `env_coupling_actually_works` ueberdeckt. |
| `test_cache_key_path_form.py` | 7 | REDUCE | 2 | 3 / 2 | Seit 2026-12-03 geht nur der DATEINAME in den Schluessel (Dateikopf, 'NACHTRAG 2026-12-03'): die Pfadform-Falle existiert nicht mehr. Bleibt: `merger_stamp_equals_consumer_key` und `three_path_forms_give_one_key` (nimmt Helfer-/CWD-Faelle auf). Weg: `consumers_compute_absolute_paths` pinnt zwei Glob-Zeilen in train.py/window_train_split.py (Zeilenform, durch die Normalisierung obsolet), `both_mergers_route_through_the_helper` zaehlt `window_cache_key(`-Vorkommen im Quelltext, `legacy_full_path...` ist Migrationsrest. |
| `test_cache_overwrite_guard.py` | 4 | REDUCE | 3 | 1 / 0 | `build_cache_parallel.merge` Ueberschreib-Schutz (Vorfall v29-b04 ueberschrieb b03). Bleibt: fremder Datensatz bricht ab und laesst die Datei unangetastet; eigener Cache darf ersetzt werden; ungestempelter wird ersetzt. Weg: Teil-Zusammenbau ohne Schluessel (Randpfad). |
| `test_cache_doctor.py` | 6 | REDUCE | 5 | 1 / 0 | `tools/cache_doctor.py` lebt (test_name_path_cache_key_guard verweist darauf; tools/cache_doctor.py im ls). 5 Diagnose-Falschauskuenfte (HEX_RE, VAL-Cache, laufendes Training, Widerspruch, Listen-Eindeutigkeit) sind echte Regressionen eines Pruefwerkzeugs: KEEP. Weg: `test_size_reads_as_a_german_number` (Z.247) ist Kosmetik (Dezimalkomma). |
| `test_name_path_cache_key_guard.py` | 3 | REDUCE | 2 | 1 / 0 | Kern-Waechter: der Namenspfad des Fenster-Caches prueft Name gegen eingepraegten Schluessel (Luecke 2026-09-16, `.cache_35c6...` trug `41bf...`); Gegenprobe, damit es kein Ladeverbot ist. KEEP 2. Weg: Alt-Cache ohne Schluesselattribut (vor 2026-08-28 gebaut) ist Randfall; dasselbe Verhalten steht im `--cache-file`-Pfad. |
| `test_chip_memory_cache_keys.py` | 5 | REDUCE | 2 | 3 / 0 | Wiederholt den Default-Stolperdraht `484772bf96fb` (Literal ein zweites Mal, Z.29; Original test_window_cache_key_planes_ablation.py:60) und pinnt `INPUT_SIZE == 888` (Konstanten-Pin; `config.py:94` ist eine Summe mehrerer Env-Deltas). Bleibt: Knopf bewegt beide Schluessel + Breite; Knopf ohne config-Reload ist harter Fehler. `e4_alone` prueft nur, dass nichts wirft. |
| `test_supply_demand_cache_keys.py` | 3 | REDUCE | 1 | 2 / 0 | Fast wortgleiche Kopie von test_chip_memory_cache_keys (gleiche Vorlage; dritte Kopie des Literals `484772bf96fb`, Z.27). 'Knopf bewegt beide Schluessel' ist im Chip-Test 1x abgedeckt; `_supply_demand_key` steht in der Liste test_window_key_covers_data_knobs.py:55 ('_supply_demand_key'). Empfehlung: beide Dateien in EINE Datei mit 2 Knoepfen zusammenlegen (Soll gesamt 3); hier bleibt 1. |
| `test_trajectory_variant_cache_keys.py` | 5 | REDUCE | 3 | 2 / 0 | Bleibt: Stolperdraht der Bestandsschluessel (`LEGACY_KEYS`, ueberwiegend Hashliterale zu abgeschlossenen v35-Armen b03..b06; auf `stock` kuerzen), Marker je Variante in BEIDEN Schluesseln, TD-lambda nur abseits des Defaults. ACHTUNG: `PREREG_v35_window.md` Zeile 1 nennt 'b11-b15 ... ohne Hebel'; die Knoepfe (MOSAIC_BOOTSTRAP_TRAJ_*) stehen noch in docs/knobs.md:157-160 ('diagnose'). Wird der Arm zurueckgebaut, entfaellt `VARIANTS` und der Test schrumpft auf 1. Weg: `stock_material_has_no_variant_marker` (durch Hash-Gleichheit ueberdeckt), `neural_net_reads_the_stock_value` (Konstanten-Pin 0.5, skippt bei gesetztem Env). |
| `test_block_key_file_size.py` | 3 | REDUCE | 2 | 1 / 0 | Code-Review #23b: Dateigroesse im Block-Schluessel; `_block_path` liest sie von der Platte. 2 echte Verhaltenstests bleiben; der Eingabevalidierungs-Test (Z.31-36) prueft Typfehler, nicht die Fehlerklasse. |
| `test_corpus_io_atomic.py` | 4 | REDUCE | 3 | 1 / 0 | Bytegleichheit gegen den Alt-Schreiber (Reproduzierbarkeit der Korpora), keine liegen gebliebene Temp-Datei, Fehler laesst Ziel unangetastet: 3 echte Invarianten (Code-Review #23). Der unkomprimierte Pfad ist eine Parametervariante desselben Mechanismus. |
| `test_no_raw_corpus_readers.py` | 5 | REDUCE | 3 | 2 / 0 | Quelltext-Pin MIT Fehlerklasse (56 rohe `pickle.load`-Stellen starben an gzip-Korpora, par.8h Fund 1): `no_raw_pickle_load_outside_the_allowlist` (AST), `no_tool_relies_on_the_current_directory`, `every_corpus_io_importer_has_an_absolute_anchor`. Weg: Allowlist hat 1 Eintrag (`corpus_io.py`); `len(reason) > 20` (Z.85) ist tautologisch, 'Eintrag existiert' prueft das Modul selbst. |
| `test_silent_skip_rule.py` | 12 | REDUCE | 4 | 0 / 8 | Regel 5 des Konventions-Linters existiert (`tools/check_conventions.py:529, 539, 548`: SILENT_SKIP_TRIGGER/RETURN, TEST_MODULE_START). Die Regex-Spezifikation ist legitim (Anlassfall 2026-09-20: ein Rust-Test lief monatelang leer), aber 12 Methoden fuer drei Regexe sind Beispiel-Tabellen: je Regex EIN Tabellentest (Anlassfall, Rueckgabeformen +/-, Trigger, Modulerkennung) = 4. |
| `test_pre_push_logtext.py` | 7 | REDUCE | 3 | 3 / 1 | Prueft `tools/hooks/pre-push` (LOGTEXT_LINE_PAT Z.42, LOGTEXT_ONLY Z.34): schuetzt, dass die Logtext-Herabstufung nicht echtes Verhalten (Match-Arme, json!-Schluessel) durchlaesst (Code-Review #19). Bleibt: 2 Muster-Tests (positiv/negativ) und `verdict_is_only_set_after_the_loop` (Befund 2: letzte Ref gewann). Weg: Shell-Textpins `grep -vE "$LOGTEXT_LINE_PAT"` und Initialisierung vor der Schleife (Zeilenform); Muster zusammengelegt. |
| `test_policy_width_415_to_451.py` | 7 | REDUCE | 4 | 3 / 0 | `train.widen_policy_head_rows` (train.py:928, Aufruf Z.2267) lebt; die Warmstart-Verbreiterung ist generisch (Nullzeilen, alte Logits exakt gleich), der Test ist nur auf 415->451 benannt. `config_is_451` pinnt eine Konstante (`config.py:109 NUM_ACTIONS_BASE = 451`, 467 bei MOSAIC_CHIP_POLICY). Die zwei Tuerme-Faelle haengen an der geschlossenen Arm-Linie (`PREREG_entity_shared_base_towers.md` Zeile 1 NEIN) -- ANNAHME, ungeprueft: der Tuerme-Export wird nicht mehr gebraucht; wird `tools/export_towers_onnx.py` fuer das aktuelle Entity-Netz benutzt, bleibt `test_towers_export...`. Empfehlung: Datei in `test_policy_width_widening` umbenennen. |
| `test_export_partial_load.py` | 7 | REDUCE | 4 | 1 / 2 | `export_onnx.load_state_checked` verhindert, dass ein unvollstaendig geladener Kopf still zufaellig exportiert wird (Code-Review #18): echte Fehlerklasse. Drei Abbruchfaelle (Shape/fehlend/ueberzaehlig) in EINEN Tabellentest, plus exakter Lauf, `allow_partial` und die Fangstelle im Auto-Export (Text-Pin mit Begruendung, Z.77-82). Weg: `test_export_default_is_strict` pinnt den Signatur-Default per `inspect` (Konstante). |
| `test_widen_flat_input_weight.py` | 3 | REDUCE | 2 | 1 / 0 | `train.widen_flat_input_weight` (train.py:873, Aufruf Z.2246) lebt. Der Funktionserhaltungs-Beweis (alter Vektor == neuer Vektor nach Verbreiterung, Z.40-46) ist ein echtes Korrektheits-Invariant; die Verweigerung beim Wechsel des Buchungsblocks bleibt. Weg: Plain-Anhaengen-Fall (Teilmenge des ersten). |

## Quelltext-Pins (`tools/tests/source_parser.py`, Regex/`assertIn` auf Quelltext), gesondert

**Echtes Invariant (KEEP, auch wenn textbasiert):**
- `test_window_key_covers_data_knobs.py` Tests 1-3: kuratierte Knopfliste muss im Material von `window_cache_key`/Block-Schluessel stehen (Fehlerklasse v29).
- `test_selfplay_manifest_flags.py` (`every_flag...`, `generation_knobs_reach_the_worker_environment`) und `test_train_manifest_flags.py` (`every_flag...`, `exceptions_still_exist`): argparse-Flag gegen Manifest-Schluessel (Fehlerklasse 'stiller Default im Manifest', Audit 2026-09-06).
- `test_no_raw_corpus_readers.py` (AST): keine rohen `pickle.load`.
- `test_self_play_recipe.Ordering` / `test_train_recipe.Ordering`: Rezept-env VOR Imports (OnceLock-Fehlerklasse), Waechter vor Manifest/Chunk, Ueberschreib-Waechter vor Datenaufbau.
- `test_spec_env.py` (liest `KNOWN_FIELDS` aus Rust): Abbildung gegen Vertrag.

**Nur Zeilenform (DELETE):** die 10 Snippet-Pins in `test_train_manifest_flags.py` (Z.106-204), `test_default_keeps_the_adam_branches_in_the_source` (g3, Z.52-59), `test_train_refuses_fraction_with_snapshots` (lr_start, Z.195), `test_train_sets_the_reserved_variable_itself`, `test_single_extra_parser_step`, `test_manifest_writes_the_block`, `test_option_default_is_none_and_train_py_guards_every_call`, `test_consumers_compute_absolute_paths`, `test_both_mergers_route_through_the_helper`, `test_key_material_is_a_single_expression` (zusammengelegt), Shell-Textpins in `test_pre_push_logtext.py`. Sie brechen bei jeder Umformatierung, ohne eine Verhaltensregel zu verteidigen.

## Querbefunde

1. **Tote Tests, die sich selbst ueberspringen:** `test_v34_draft_mirrors_the_v33_generation_flag_by_flag` (test_self_play_recipe.py:140-143; `tools/night_v33_generate.sh` und `tools/night_v33_b03_b04.sh` fehlen laut `ls`) und `test_chain_maps_arms_to_existing_classes` (test_train_recipe.py:270; `tools/chains/entity_g2_b35.ps1` fehlt laut `ls`). Beide zaehlen im Pre-push als 'gruen/uebersprungen', ohne etwas zu pruefen.
2. **Daten-Pins auf abgeschlossene Generationen/Arme:** v34-Rezept (Seeds/Modellnamen), `v35_probes2`-Klassen, g2-b25/b35/towers-Rezepte (Tuerme: `PREREG_entity_shared_base_towers.md` Zeile 1 NEIN/GESCHLOSSEN), `LEGACY_KEYS` b03-b06 (Hashliterale). Jede Aufraeumung (Generationswechsel loescht Ketten/Rezepte) macht diese Tests rot, ohne Codefehler. Ersatz: EIN generischer Test ueber alle `models/*.recipe.json` (43 Dateien laut `ls models/*.recipe.json | wc -l`).
3. **Dreifach gepflegtes Literal:** `KEY_WITH_SWITCH_OFF = "484772bf96fb"` steht in test_window_cache_key_planes_ablation.py:60, test_chip_memory_cache_keys.py:29 und test_supply_demand_cache_keys.py:27; jede NUM_ACTIONS-/INPUT_SIZE-Aenderung (laut Dateikopf planes_ablation bereits mehrfach bewegt) erzwingt drei Stellen. Eine Stelle genuegt.
4. **Cache-Schluessel-Familie (11 Dateien, 46 Methoden):** die Invariante 'jeder datenveraendernde Knopf steht in BEIDEN Schluesseln' hat drei Wachen: statische Liste (`test_window_key_covers_data_knobs`), je-Knopf-Verhaltenstests (chip/supply/trajectory/planes/formula) und Env-Kopplung. Die statische Liste plus 2-3 Mechanismus-Tests genuegen; die je-Knopf-Kopien sind Vorlage-Klone.
5. **Rezept-/Manifest-Familie (6 Dateien, 155 Methoden):** dieselbe Dreier-Struktur (`WithoutRecipeUnchanged`, `ManifestCarriesRecipe`, `RecipeRejects`) wird je Werkzeug wiederholt, obwohl die Mechanik zentral in `tools/recipe_config.py` liegt und dort getestet wird.
6. **Rueckbau-Regel (CLAUDE.md 'Rueckbau gehoert zum Verdikt'):** Tests von Knoepfen, deren Prereg negativ ist, zeigen fehlenden Rueckbau an: `--file-weight-share` (3f NICHT GETRAGEN, `PREREG_entity_net_tiling.md:1229`), Faktor C/E (g3-Plan 'kein Effekt'), Bootstrap-Varianten b11-b15 ('ohne Hebel', `PREREG_v35_window.md` Zeile 1), Tuerme-Arm (NEIN). Dass die Knoepfe im Code noch stehen, ist belegt (train.py:410, 928, 1355; docs/knobs.md:157-160, 300); ob ein Rueckbau-Entscheid vorliegt, ist ungeprueft / Nutzer-Entscheid.
7. **Nicht geprueft (Annahme):** ob die Tests aktuell gruen sind (nichts ausgefuehrt); ob `--lr-schedule-start-epoch` in laufenden Rezepten benutzt wird; ob `export_towers_onnx.py` fuer das aktuelle Entity-Netz noch gebraucht wird.

## Test-Namen, die konkret wegkoennen

`[D]` = ersatzlos, `[M]` = in Nachbar-/Tabellentest zusammenlegen (Fall bleibt abgedeckt).

**test_recipe_config.py**  (1 D, 35 M)
- [D] `test_v34_recipe_expects_kl_only_in_the_excursion_class`
- [M] `test_wrong_version_aborts`
- [M] `test_missing_tool_aborts`
- [M] `test_unknown_section_aborts_with_suggestion`
- [M] `test_duplicate_key_aborts`
- [M] `test_env_name_without_prefix_is_rejected_on_load`
- [M] `test_env_bool_is_rejected_on_load`
- [M] `test_env_variable_in_argument_section_points_to_env`
- [M] `test_reserved_dest_in_recipe_is_rejected`
- [M] `test_empty_classes_section_is_rejected`
- [M] `test_class_value_beats_common_value`
- [M] `test_class_meta_keys_are_not_arguments`
- [M] `test_no_class_chosen_although_classes_exist`
- [M] `test_class_chosen_but_recipe_has_none`
- [M] `test_class_expectation_is_not_an_argument`
- [M] `test_flag_spelling_suggests_the_dest`
- [M] `test_all_problems_are_reported_at_once`
- [M] `test_required_flag_is_satisfied_by_the_recipe`
- [M] `test_equals_form_is_detected`
- [M] `test_flag_outside_the_recipe_is_not_an_override`
- [M] `test_path_is_loaded_when_given_as_text`
- [M] `test_tool_mismatch_aborts`
- [M] `test_store_true_from_recipe`
- [M] `test_shared_dest_store_false_from_recipe`
- [M] `test_null_where_the_default_is_none`
- [M] `test_class_on_the_command_line_must_be_the_applied_one`
- [M] `test_matching_command_line_is_accepted`
- [M] `test_only_mosaic_names`
- [M] `test_bool_and_list_values_are_rejected`
- [M] `test_same_value_is_no_conflict`
- [M] `test_without_recipe_nothing_happens`
- [M] `test_class_without_recipe_aborts`
- [M] `test_plain_dict_is_hashed_from_the_file`
- [M] `test_env_snapshot_is_sorted_and_filtered`
- [M] `test_match_is_empty`
- [M] `test_bool_is_not_a_number`

**test_self_play_recipe.py**  (25 D, 0 M)
- [D] `test_v34_draft_fits_the_parser_for_every_class`
- [D] `test_explicit_flag_is_recorded_as_override`
- [D] `test_v34_draft_mirrors_the_v33_generation_flag_by_flag`
- [D] `test_v34_env_matches_the_v33_chain`
- [D] `test_unknown_key_aborts`
- [D] `test_env_that_the_tool_sets_itself_is_rejected`
- [D] `test_class_sets_the_flags`
- [D] `test_guard_per_class`
- [D] `test_env_variables_are_reserved_for_the_flags`
- [D] `test_excursion_combination_is_rejected_before_any_run`
- [D] `test_classes_set_the_flags`
- [D] `test_guard_expects_both_knobs`
- [D] `test_probe_classes_par7b_par8b`
- [D] `test_s400_m2_b_class_par8c`
- [D] `test_dice_v2_classes_par5d3`
- [D] `test_guard_of_the_dice_v2_classes`
- [D] `test_guard_of_the_probe_classes`
- [D] `test_guards_run_before_any_run`
- [D] `test_flags_are_gone`
- [D] `test_recipe_with_removed_key_is_rejected`
- [D] `test_worker_no_longer_sets_the_variables`
- [D] `test_guard_runs_before_any_run`
- [D] `test_parse_equals_plain_parse_args`
- [D] `test_new_knobs_only_touch_the_environment_when_given`
- [D] `test_without_recipe_old_fields_plus_null_recipe_and_env`

**test_train_recipe.py**  (15 D, 0 M)
- [D] `test_class_overrides_common`
- [D] `test_unknown_key_aborts`
- [D] `test_self_play_recipe_is_refused`
- [D] `test_train_sets_the_reserved_variable_itself`
- [D] `test_tower_classes_parse_with_role_weights`
- [D] `test_tower_classes_pass_role_weight_check`
- [D] `test_phase1_is_b25_with_value_weight_zero`
- [D] `test_phase2_classes_freeze_policy_and_points`
- [D] `test_env_equals_b25`
- [D] `test_followup_classes_change_exactly_their_point`
- [D] `test_chain_maps_arms_to_existing_classes`
- [D] `test_width_classes_are_phase2_row_plus_cold_width`
- [D] `test_parse_equals_plain_parse_args`
- [D] `test_without_recipe`
- [D] `test_single_extra_parser_step`

**test_paired_gating_recipe.py**  (3 D, 1 M)
- [D] `test_unknown_key_aborts`
- [D] `test_without_recipe_parse_unchanged`
- [D] `test_without_recipe_old_fields_plus_null_recipe_and_env`
- [M] `test_main_writes_recipe_into_the_artifact`

**test_selfplay_manifest_flags.py**  (3 D, 0 M)
- [D] `test_worker_sets_environment_before_importing_the_engine`
- [D] `test_no_spec_means_no_block`
- [D] `test_manifest_writes_the_block`

**test_train_manifest_flags.py**  (11 D, 0 M)
- [D] `test_exception_targets_exist`
- [D] `test_loss_weighting_written_when_set`
- [D] `test_margin_round_blocks_written_when_set`
- [D] `test_role_weights_written_when_set`
- [D] `test_towers_written_when_set`
- [D] `test_towers_value_width_and_init_written`
- [D] `test_towers_value_head_hidden_written_only_when_set`
- [D] `test_followup_knobs_written_only_when_set`
- [D] `test_lr_schedule_start_epoch_written_only_when_set`
- [D] `test_margin_form_teacher_scope_written_only_when_full`
- [D] `test_opp_points_head_with_towers_adds_no_new_manifest_key`

**test_spec_env.py**  (4 D, 3 M)
- [D] `test_every_exception_carries_a_reason`
- [D] `test_the_five_fields_from_par8h_are_mapped`
- [D] `test_a_scalar_becomes_its_text`
- [D] `test_missing_fields_are_left_alone`
- [M] `test_known_fields_is_readable`
- [M] `test_deliberate_exception_is_reported_apart`
- [M] `test_spec_wins_by_default`

**test_spec_add_field.py**  (1 D, 0 M)
- [D] `test_field_without_variant_goes_last`

**test_g3_training_knobs.py**  (4 D, 2 M)
- [D] `test_default_keeps_the_adam_branches_in_the_source`
- [D] `test_on_without_aux_group`
- [D] `test_mean_moves_with_the_mean_not_with_the_variance_scale`
- [D] `test_field_missing_is_an_error`
- [M] `test_unset_is_none`
- [M] `test_valid`

**test_g2_record_fields_tolerated.py**  (1 D, 0 M)
- [D] `test_engine_writes_tiling_choice`

**test_lr_start_fraction.py**  (6 D, 4 M)
- [D] `test_zero_is_plain_cosine`
- [D] `test_partial_batches_whole_is_all`
- [D] `test_default_runs_whole_epoch`
- [D] `test_parser_takes_fraction_and_recipe`
- [D] `test_train_refuses_fraction_with_snapshots`
- [D] `test_plan_end_check_counts_rest_epoch_as_first`
- [M] `test_knob_value_int_for_whole`
- [M] `test_float_whole_equals_int`
- [M] `test_first_partial_epoch_lr_is_plan_epoch_lr`
- [M] `test_partial_batches_use_snapshot_rounding`

**test_file_row_weight.py**  (6 D, 0 M)
- [D] `test_undefined_cases_raise`
- [D] `test_spec_parsing`
- [D] `test_config_error_default_off_is_none`
- [D] `test_zero_weights_stay_zero`
- [D] `test_default_off_changes_nothing`
- [D] `test_option_default_is_none_and_train_py_guards_every_call`

**test_window_key_covers_data_knobs.py**  (0 D, 1 M)
- [M] `test_key_material_is_a_single_expression`

**test_window_cache_key_planes_ablation.py**  (1 D, 0 M)
- [D] `test_legacy_mode_still_reproduces_the_old_key`

**test_cache_key_feature_formula_version.py**  (1 D, 0 M)
- [D] `test_marker_is_in_the_window_material`

**test_cache_key_knobs_are_env_coupled.py**  (1 D, 1 M)
- [D] `test_legacy_list_only_shrinks`
- [M] `test_moon_target_source_asks_the_environment`

**test_cache_key_path_form.py**  (3 D, 2 M)
- [D] `test_both_mergers_route_through_the_helper`
- [D] `test_legacy_full_path_key_still_distinguishes_forms`
- [D] `test_consumers_compute_absolute_paths`
- [M] `test_helper_normalizes_relative_and_absolute_input`
- [M] `test_helper_key_is_independent_of_the_working_directory`

**test_cache_overwrite_guard.py**  (1 D, 0 M)
- [D] `test_no_window_key_means_no_guard`

**test_cache_doctor.py**  (1 D, 0 M)
- [D] `test_size_reads_as_a_german_number`

**test_name_path_cache_key_guard.py**  (1 D, 0 M)
- [D] `test_unstamped_old_cache_aborts`

**test_chip_memory_cache_keys.py**  (3 D, 0 M)
- [D] `test_default_is_888_and_keeps_the_legacy_window_key`
- [D] `test_knob_off_leaves_the_block_key_without_marker`
- [D] `test_e4_alone_keeps_its_key_unchanged_by_the_chip_patch`

**test_supply_demand_cache_keys.py**  (2 D, 0 M)
- [D] `test_default_is_888_and_keeps_the_legacy_window_key`
- [D] `test_knob_without_config_reload_is_a_hard_error`

**test_trajectory_variant_cache_keys.py**  (2 D, 0 M)
- [D] `test_stock_material_has_no_variant_marker`
- [D] `test_neural_net_reads_the_stock_value_without_knob`

**test_block_key_file_size.py**  (1 D, 0 M)
- [D] `test_size_is_required_and_checked`

**test_corpus_io_atomic.py**  (1 D, 0 M)
- [D] `test_uncompressed_path_is_atomic_too`

**test_no_raw_corpus_readers.py**  (2 D, 0 M)
- [D] `test_the_allowlist_entries_still_exist`
- [D] `test_every_allowlist_entry_carries_a_reason`

**test_silent_skip_rule.py**  (0 D, 8 M)
- [M] `test_trigger_matches`
- [M] `test_plain_return_on_its_own_line`
- [M] `test_return_ok_unit`
- [M] `test_let_else_form`
- [M] `test_a_return_with_a_value_is_not_a_skip`
- [M] `test_ordinary_line_is_no_trigger`
- [M] `test_does_not_trip_on_a_similar_name`
- [M] `test_does_not_trip_on_production_code`

**test_pre_push_logtext.py**  (3 D, 1 M)
- [D] `test_code_does_not_count`
- [D] `test_verdict_is_initialised_before_the_loop`
- [D] `test_patterns_are_used_in_the_filter`
- [M] `test_pure_string_continuation_counts`

**test_policy_width_415_to_451.py**  (3 D, 0 M)
- [D] `test_towers_net`
- [D] `test_config_is_451`
- [D] `test_towers_export_builds_415_and_451`

**test_export_partial_load.py**  (1 D, 2 M)
- [D] `test_export_default_is_strict`
- [M] `test_missing_key_aborts`
- [M] `test_unexpected_key_aborts`

**test_widen_flat_input_weight.py**  (1 D, 0 M)
- [D] `test_without_booked_block_appends`
