# Rückbau-Kandidaten im Python-Kern (Stand 2026-12-28, nur gelesen)

Umfang: Wurzel-`*.py`, `engine/py/*.py`. Nichts geändert, nichts ausgeführt außer Suchen und `git log/show/ls-files/grep`.
Setzer-Suche: `models/*.recipe.json` (47 Dateien, davon 26 Trainingsrezepte), `tools/chains`, `tools`, Tests.
Abweichung vom Auftrag: für Env- und Encoder-Belege habe ich einzelne `models/manifest_train_*` gelesen.
Zeilenzahlen sind durchweg **Schätzungen**. Kein Test und kein Lauf bestätigt die Aussagen (nur Lesung).

Stufen: A = nach Lesung sicher tot, B = Nutzer-Entscheid nötig, C = unsicher.

Aus `docs/test_review_2026-12-19/dead_arm_removal_plan.md` (12 Schritte erledigt) wird nichts erneut gemeldet.
Ast W ist ebenfalls schon raus (Commits `d208914a`, `196942f4`). hv3 ist zurückgebaut (E2 umgekehrt).

## A: nach Lesung sicher tot

### A1. E2, Cache-Feld `final_margin` (Schätzung 80-120 Zeilen)
- Stellen: `train.py:909-914` (bricht ab, wenn der Knopf `MOSAIC_CACHE_FINAL_MARGIN` gesetzt ist),
  `engine/py/file_cache_key.py:59-79, 654-657`, `engine/py/corpus_build.py:168-171, 530-535, 766, 826-852`,
  `engine/py/corpus_cache_io.py:63-66, 239-251, 351`, `engine/py/corpus_dataset.py:770-775, 1124-1125, 1176, 1191, 1490-1492, 1553-1554`,
  `tools/checkpoint_val_eval.py:917` (bricht bei `ds.final_margin` ab).
- Kein weiterer Verbraucher von `ds.final_margin` im Training (Grep über getrackte `.py`).
- Verdikt: `PREREG_v34_window.md` par.10b/10c, E2 "trägt nicht" (z -0,36); kein "bleibt" gefunden.
- Nicht mit weg: `final_margin_of_step` (`corpus_dataset.py:442`), wird vom Margin-Bootstrap genutzt (`corpus_build.py:464`).
- Tests nachziehen: `tools/tests/test_window_key_covers_data_knobs.py:51,72`, `test_asymmetric_policy_masks.py`.
- Risiko: Cache-Schlüssel. Der Anhang erscheint nur bei gesetztem Knopf, Default-Schlüssel bleiben gleich (vorher belegen).

### A2. E4, Angebots-Bedarfs-Block, Python-Seite (Schätzung rund 180 Zeilen)
- `engine/py/supply_demand_features.py` (114 Zeilen), `config.py:50-59` und der Summand in `config.py:104`,
  `engine/py/file_cache_key.py:102-115, 662-664`, Anhänge- und Breitenlogik in `engine/py/neural_net.py`
  (`append_supply_demand`, `is_solver_free_width` mit Basis 936), Breiten-Erweiterung in `train.py`.
- Verdikt: `PREREG_v34_window.md` par.10b/10c, E4 "trägt nicht" (z +0,96); kein "bleibt" gefunden.
- Setzer: nur `manifest_train_v34-b03`; kein Rezept. Ein E4-`.pth` liegt nach Dateinamen nicht in `models/`.
- Risiko: **gekoppelt an Rust** (`engine/src/supply_demand.rs`, `features.rs`; Breite 936/966/1235). Python und Rust im selben Zug,
  danach Anker-Prüfung. `test_chip_memory_features.py:232-253` prüft Breite 966 (= E4 plus Chips) und muss mit.
  Vertragshash laut `config.py:53-54` unberührt (Basis bleibt 888).

### A3. Unbenutzte Symbole
| Stelle | Beleg | Zeilen (Schätzung) |
|---|---|---|
| `engine/py/neural_net.py:1689` `_dome_grids_from_dome` | einziger weiterer Treffer im Baum ist ein Kommentar `engine/src/scoring.rs:303` | ~45 |
| `corpus_io.py:41` `is_compressed` | kein Aufrufer (git grep über den Baum ohne dist/archive) | ~6 |
| `engine/py/entity_row_info.py:34` `PER_PLAYER_CHANNELS` | nur die Definition | 1 |
| `self_play.py:597-598` `--depth` | Hilfetext "ignoriert", kein Setzer gefunden | 2-3 |

### A4. Veraltete Verweise (Kleinzeug, außerhalb bzw. am Rand des Python-Kerns)
- `engine/py/neural_net.py:126` und `docs/measured_runtimes.md:283` nennen `tools/probes/feature_parity_rust_python.py`;
  die Datei ist seit `d55382ee` (2026-11-30) gelöscht.
- `tools/chains/entity_g4_train.ps1:153` setzt `MOSAIC_CACHE_ROOT_MARGIN_MOMENTS`; `docs/knobs.md:237` führt den Knopf als "tot".
  Nicht anfassen, solange diese Kette läuft (nicht geprüft, ob das laufende Training sie ist).

## B: Nutzer-Entscheid nötig

### B1. Python-Zwilling des Merkmalsbauers (größter Posten, Schätzung 700-750 Zeilen)
- `engine/py/neural_net.py:248-835` (`state_to_tensor_python`, `_state_to_tensor_python_full`, `_tiling_projection_values`)
  und `:919-1055` (`_board_channels`, `state_to_planes_python`), dazu teilweise die Geometrie-Masken `:846-880`
  (ob `_GEOM` sonst noch gebraucht wird: ungeprüft).
- Stand: alle 26 Trainingsrezepte setzen `MOSAIC_FEATURES_FROM_RUST=1`, `tools/checkpoint_val_eval.py:100` ebenso.
  Der **Default ist aber der Zwilling** (`neural_net.py:134`, Weiche `:177-189` und `:952-961`). Werkzeuge ohne den Knopf
  (`tools/platt_fit.py`, `tools/r4b_zone_probe.py`, `tools/r5_value_calibration.py`, `tools/chance_node_pretest.py`) rechnen also mit ihm.
- Er kann nur Formel 1 (`engine/py/feature_formula.py:71-74`).
- Gegenstand des Entscheids: `PREREG_rust_data_layer.md` par.8 sagt "bleibt Test-Orakel". Das Paritätswerkzeug ist inzwischen
  gelöscht (A4); die drei Tests, die beide Bauer aufrufen (`test_chip_memory_features.py:241`, `test_margin_booked_features.py:415`,
  `test_pending_stage_features.py:219`), prüfen das Anhängen der Blöcke (gelesen nur beim ersten), nicht Zwilling gegen Rust.
  Die Begründung für das "bleibt" scheint damit hinfällig (Herleitung).
- Risiko: **Cache-Schlüssel** (`file_cache_key.py:19-43` kodiert den Knopf; der effektive Wert muss gleich kodiert bleiben) und
  Bitgleichheit auf Alt-Records (par.9a: Kanal 76 weicht ab).

### B2. Verlust- und Ziel-Arme in `train.py` mit abgeschlossenem Verdikt
| Arm | Stellen | Setzer | Verdikt | Zeilen (Schätzung) |
|---|---|---|---|---|
| `--loss-weighting` (Kendall) | `engine/py/loss_weighting.py` (139), `train.py:179, 3609ff` | nur totes Rezept `entity_g2_b35` | `PREREG_entity_aux_heads.md` Z.27-32 "nicht getragen" (verweist auf `entity_value_target` par.10.32); Plan Schritt 9 ließ es bewusst stehen | 200+ |
| `--margin-form-sigma(-by-round)` | `train.py:941-975, 3540ff` | nur tote Rezepte b35, b52 | `PREREG_entity_shared_base_towers.md` par.5d: weiches Form-Ziel trägt nicht; "bleibt als Voraussetzung für b49" (b49 wird heute vom Türme-Wächter abgewiesen, Grund also entfallen, Herleitung) | ~80 |
| `--margin-form-teacher*` | `engine/py/margin_form_teacher.py` (310), `train.py:976ff, 999, 2145-2152, 3579ff`, `train_losses.py:196` | kein Rezept setzt den Lehrer selbst; die g3-b10-Kette existiert nicht mehr | Verdikt zum Arm nicht gesondert gelesen. **Achtung:** das Modul wird von `tools/probes/round_block_*.py` und `tools/round_block_forms.py` importiert | Train-Anteil ~100, Modul bleibt wohl |
| `--margin-round-blocks` | `train.py:3626ff` und Zweige 502, 558, 1115, 1419, 1753, 2271, 2636, 3011; `train_losses.py:455, 519, 623` | kein Rezept; `tools/probes/round_block_probe.py:250` setzt `"leaf"` als Modell-Override | `PREREG_entity_value_target.md` par.4k: A2 ("feed") trägt nicht; A1 formal bestanden, nicht zuordenbar | feed-Zweig ~30, gesamt ~150 |
| `--moon-head`, `--moon-loss-weight` | `train.py:1698-1800, 3437ff, 3462ff` | keiner | `PREREG_moon_stack_order.md` ENTSCHIEDEN (Mond läuft über Aktionen); laut `entity_search_generations.md` Z.1189 nur noch für alte Mondkopf-Netze | ~80 (Laden alter Netze muss bleiben) |

Risiko durchweg: Trainings-Bitgleichheit ohne Knopf (SHA-256 nach einer Epoche belegen), Laden alter Checkpoints.

### B3. Nachtrainings-Knöpfe ohne Setzer (g2-b81 bis b85)
`--epoch-snapshots`, `--first-epoch-snapshots`, `--lr-schedule-start-epoch` (`train.py:3552-3578`).
`first_epoch_snapshots` nur in den toten Rezepten b42/b46. Gebaut für `PREREG_entity_brier_minimum_teacher.md`/`entity_g2_window.md` par.5b;
ein Verdikt, das den Rückbau deckt, habe ich nicht gelesen. ~80 Zeilen.

### B4. S3 des Netz-Tilings (Chip-Stufe), Schätzung 480+ Zeilen
`engine/py/chip_policy_target.py` (222), `chip_stage_features.py` (119), `chip_stage_target.py` (141), `config.py:87-92, 115-121`.
Kein Setzer für `MOSAIC_CHIP_POLICY` / `MOSAIC_CHIP_STAGE_FEATURES`.
`PREREG_entity_net_tiling.md` par.4i-h-7: "wird GEBAUT, aber nicht gelaufen ... bei Bedarf" (Nutzer 2026-12-17). Das ist ein "bleibt";
nur der Nutzer kann es aufheben. Ebenso `MOSAIC_TILING_CELL_POLICY` (nur `tools/probes/tiling_cell_rows_train.py`; S1/S2 "nur auf eigenes Wort").

### B5. Trajektorien-Bootstrap
`engine/py/trajectory_bootstrap.py` (424) samt Zweigen in `corpus_build.py`/`corpus_dataset.py`. Kein Rezept setzt die BOOTSTRAP-Knöpfe.
Aber `PREREG_v35_window.md`: b03 trägt gegen v34 (positiv, später überholt). Manifeste belegen Nutzung. Nicht ohne Entscheid.

### B6. Zehn tote Türme-Rezepte und danach schlankere Wächter
`models/entity_g2_b35, b42, b43, b44, b45, b46, b49, b51, b52, b65.recipe.json` setzen Optionen, die `engine/py/retired_towers.py`
abweist (nach Lesung, nicht ausgeführt). E3 (Türme zurückbauen) ist entschieden; die Rezepte sind Chronik und Modellmetadaten, daher B.
`entity_g2_towers.recipe.json` (setzt `value_weight` usw.): vermutlich ebenfalls Alt, ungeprüft.

### B7. Kleinere Knöpfe
- `self_play.py:558` `--rtv` plus `record_rtv` (`engine/src/self_play/game_loop.rs:677`) und `value_target_variant` "default"/"nortv_r1":
  Task #85 negativ (laut Hilfetext), kein Rezept, alle Trainingsrezepte nutzen `nortv`. Rust-Kopplung. ~60.
- `MOSAIC_SPECIAL_PLANES_OFF`: nur der Test `test_window_cache_key_planes_ablation.py` setzt ihn; `PREREG_special_tile_yield` ENTSCHIEDEN. ~20-30, Cache-Schlüssel.
- `MOSAIC_BOOTSTRAP_COHERENCE` (`corpus_dataset.py:80-115`, `corpus_build.py:104-141`): kein Setzer. **Nicht** tot laut
  `PREREG_heuristic_v2_long_rows.md` par.3b.3/3b.3a: Arm K ist als "eigener, später Arm" vorgesehen und nie gefahren. ~60-80.
- `retired_arms.py` (57): Wächter gegen Alt-Env-Knöpfe (`selfplay_knobs.py:350`, `corpus_dataset.py:811,1128`, `file_cache_key.py:682`,
  `tools/probes/target_audit.py:431`). Kein Rezept und keine Kette setzt die Namen. Schutz, **Empfehlung: behalten**.
- `train.py:3327-3345, 3364` `--hidden`, `--no-early-stop`, `--extra-data-dir`, `--train-file-limit`, `--exclude-round5`, `--no-epoch-checkpoint`:
  kein Setzer. Allgemeine Werkzeugknöpfe bzw. Verdikte nicht einzeln geprüft. Zusammen ~80.
- Zweig `value_head` "tanh"/"wdl" und 2D-Netz-Training (`Mosaic2DNet`-Conv-Zweig, `train.py` um 1775): alle Trainingsrezepte sind `entity`/`margin`,
  `PREREG_entity_attention_architecture` entschieden für Entity. **Aber:** Tessa `v35-b16` ist 2d/wdl (eingefroren, eigenes Wheel;
  `difficulty_levels.py`), `export_onnx.py` und Werkzeuge müssen ihr `.pth` laden können, und `Mosaic2DNet` ist Basisklasse des Entity-Netzes.
  Nur der Trainingsweg wäre abtrennbar. Umfang nicht vermessen.

## C: unsicher

- Datenformat "flat" (`corpus_dataset.py:511, 1052`, `corpus_build.py:178`, `choices` in `tools/build_cache_*.py`,
  `window_train_split.py:54`, `stamp_cache_key.py:60` mit Default "flat"). `train.py` und Ketten nutzen nur "2d" (auch für entity).
  Aufrufer ohne `encoder=` bekämen "flat": nicht vollständig geprüft. Cache-Schlüssel hängt Material nur bei "2d" an (`file_cache_key.py:614`).
  **"2d" als Datenformat ist lebendig und darf nicht weg.**
- `server.py:1338-1346` `/api/champion`: `static/js` ruft `/ai/config`, kein Aufrufer gefunden (~10 Zeilen). `/api/teacher/config`
  (um `server.py:2303`): nur Tests rufen es. Externe Nutzer und Release-Paket nicht auszuschließen.
- Diagnose-Env ohne Setzer: `MOSAIC_CACHE_F32`, `MOSAIC_CACHE_NOPACK`, `MOSAIC_PLANES_LAZY`, `MOSAIC_PLANES_H5_DIR`
  (`corpus_dataset.py:250-270`). Speicher-Notausgänge; Verdikte nicht geprüft.
- `head_warmstart.py` (69): greift nur beim Laden eines Checkpoints ohne Gegnerpunkte-Kopf; ob noch solche gebraucht werden: ungeprüft.
- `self_play.py` `--pcr-full-prob`, `--pcr-cheap-sims` (599-615; `PREREG_pcr_mild.md`: Wandzeit-Kriterium verfehlt, aber PCR-Billigzweig
  wird in neueren Preregs weiter erwähnt), `--action-temp` (653; v25 par.14, Netz-Staffel, Verdikt nicht gelesen),
  `--excursion-profile`, `--deviate-candidates`, `--seed-positions` (Seeding-Prereg ENTSCHIEDEN, Folgearme offen).
- Türme-Checkpoint-Wächter in `retired_towers.py`: lokal kein Türme-`.pth` mehr (nur nach Dateinamen geprüft, Backups ungeprüft).
  Billiger Schutz, eher behalten.

## Behalten (geprüft, kein Kandidat)
- `--heuristik-variante` (`self_play.py:532`): Golden Probes eingefrorener Artefakte.
- `engine/py/coded_states.py`, `batch_prefetch.py`: lebend (Importeure vorhanden).
- Jedes Modul in `engine/py` und in der Wurzel hat mindestens einen Nicht-Test-Importeur oder Aufrufer.
- `guided_status`/`guided_step`, die server.py-Funktionen mit nur einem Treffer: Flask-Routen bzw. Hooks (`server.py:89-90, 114-115`).
- `config.LEGACY_INPUT_SIZE`: nur ein Test nutzt es (ließe sich mit A2 oder B-Arbeiten mitnehmen).
- `config.POINTS_DIST_BINS`/`SIGMA` und die `points_dist_bins`-Zweige in `neural_net.py`: laut `train.py:1691-1693` ist der Trainingsweg
  entfernt. Der Modellcode (`neural_net.py:1782, 2124-2135, 2252, 2365`, ~60 Zeilen) baut nur noch Alt-Checkpoints nach:
  **zusätzlicher C-Kandidat**, falls kein solcher Checkpoint mehr geladen werden muss (ungeprüft).

## Fremdes im Arbeitsbaum (nur Hinweis)
- `tmp_fw_train_head.py` (ungetrackt, rund 4.400 Zeilen, Kopie von `train.py` mit altem D3-Code). Gehört vermutlich einer anderen Sitzung.
  Nicht angefasst; vor einem Commit klären.
- `spec_env.py`, `champion_gui_spec.py`: uncommittet, laut Auftrag in Arbeit, nicht bewertet.
- Offene Notiz aus dem Rückbauplan, nicht nachgeprüft: `tools/check_g3_blocks.py` liest ein entferntes Feld.
