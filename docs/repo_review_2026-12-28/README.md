# Repo-Review 2026-12-28: Rückbau und Aufräumen

Auftrag: weitere Rückbau-Kandidaten suchen und das Repo verschlanken.

**Umgesetzt nach Freigabe (2026-12-28):** beide Fehler unter "Zuerst" behoben, die `tools/`-Liste und die 25 Dateien
in `docs/test_review_2026-12-19/` gelöscht. Offen sind Rust und Python-Kern unter A, alle B-Posten und der Platz auf
der Platte. Die Abschnitte darunter beschreiben den Stand vor der Umsetzung.

Vier Agenten (Sonnet) haben je einen Bereich gelesen: `detail_rust.md`, `detail_python.md`, `detail_tools.md`,
`detail_hygiene.md`. Ausgeführt wurde nichts (kein Test, kein Build), weil Training und Messungen liefen. "Ohne
Aufrufer" ist überall ein Befund aus der Textsuche. Zeilenzahlen mit "ca." sind Schätzungen der Agenten.

## Was nachgeprüft ist und was nicht

Selbst nachgeprüft:

- `tools/`-Löschliste: alle Pfade vorhanden, Zeilen gezählt, Codezeilen-Treffer auf ihre Namen außerhalb der Liste
  gesichtet (Suche ohne `docs/`, `evaluations/`, `models/`, `archive/`, `dist/`). Kein Import und kein Aufruf aus
  einem bleibenden Werkzeug, mit zwei Ausnahmen bei Ketten (unten). Die 20 dabei nachgeschlagenen Preregs sind in
  Zeile 1 ENTSCHIEDEN oder UEBERHOLT.
- Rust: `features_for_layout` und `split_planes_flat_batch` nur in Tests, `root_child_stats` ohne Aufrufer, die
  unter A genannten Bindungen ohne Aufruf in `*.py`, das verwaiste `#[ignore]`.
- Python: `_dome_grids_from_dome`, `is_compressed`, `--depth` ohne Nutzer; `train.py:909-914` bricht beim alten
  `final_margin`-Knopf ab.
- 15 Manifeste mit absoluten Pfaden, nicht ignoriert. Verweise auf `docs/test_review_2026-12-19/`.

Nicht nachgeprüft: alle Einstufungen B und C, die Hüllen-Helfer in `envelope.rs`, die Größen der unversionierten
Ordner, die Zahlen zu Specs und Rezepten.

## Zuerst: zwei Fehler, kein Rückbau

1. **Ein Test läuft nicht mit.** `engine/src/self_play/tests.rs:1675-1710`: `#[ignore]` und Kommentar eines
   entfernten Hybrid-Tests hängen am Test `pcr_decide_full_extremes_are_deterministic_over_many_draws`. Fix: den
   Block entfernen (ca. 36 Zeilen).
2. **Absolute Pfade mit Nutzernamen in unversionierten Dateien.** 15 Dateien `models/manifest_train_{csmoke*,
   g4masktest*,g4smoke*,lpsmoke*}.json` (100 Fundstellen) sind nicht ignoriert; ein `git add models` nähme sie in das
   öffentliche Repo mit. Fix: Ignore-Regel. Die vier g4-b04/b05-Manifeste sind sauber.

## A: ohne Entscheid rückbaubar

| Bereich | Umfang | Hinweis |
| --- | --- | --- |
| `tools/` | 93 von 391 versionierten Dateien, 17.226 Zeilen | Liste: `delete_list_tools.txt`; kein Engine-Eingriff |
| `docs/test_review_2026-12-19/` | 25 von 26 Dateien, ca. 490 KB | `dead_arm_removal_plan.md` bleibt (Code und Preregs zeigen darauf) |
| Rust | ca. 400-500 Zeilen | Bindungen ohne Python-Aufrufer (`ai_debug_log` samt `search_log_text`, `reset_search_spec`, `ping`, weitere), Test-only-Helfer, Hüllen-Helfer |
| Python-Kern | ca. 300-350 Zeilen | Arm E2 `final_margin` (Cache-Feld), Arm E4 Angebots-Block (an Rust gekoppelt), drei unbenutzte Stellen |

**Korrektur an der Agentenliste für `tools/`:** `selfplay_thread_scaling.ps1` und `entity_g4_compare_generation.ps1`
ruft die g5-Vorlage `entity_g4_generation_s2_remote.md` noch auf. Beide sind von A nach B verschoben (95 minus 2).

Beim Löschen unter `tools/`: Sonde und ihr Test im selben Commit (der Pre-push fährt alle `tools/tests`), danach
`docs/tools_index.md` neu erzeugen und `tools/size_baseline.json` austragen.

Rust und Python-Kern brauchen Build, Tests, Anker-Prüfung und einen Patch-Bump. Das erst, wenn kein Lauf aktiv ist.
In `engine/src/net_mcts*` liegen uncommittete Änderungen einer anderen Arbeit.

## B: braucht deinen Entscheid

Nach Größe, die Spalte Empfehlung ist meine Einschätzung.

| Posten | Umfang | Empfehlung |
| --- | --- | --- |
| ORT-CUDA-Pfad (`net_ort.rs`, Beispiel, Feature) | ca. 1.300 Z. | zurückbauen, Prereg ist geschlossen (Abschlussabschnitte vorher lesen) |
| Verschränkung mehrerer Partien (`net_batcher.rs`) | ca. 1.100 Z. | Verdikt nachlesen, berührt Self-Play- und Arena-Schleife |
| Python-Zwilling des Merkmalsbauers (`neural_net.py`) | ca. 700-750 Z. | zurückbauen und Default auf den Rust-Weg drehen; ändert Cache-Schlüssel |
| Diagnose-Bindungen (`self_play/diagnostics.rs`) | ca. 650 Z. | zurückbauen |
| Stufe-3-Arena (`stage3.rs`, `arena.py`) | ca. 830 Z. | zurückbauen |
| Blatt-Terme mit negativem Verdikt | ca. 500-700 Z. | gesondert, die meisten sind Pflichtfelder der Specs |
| Trainings-Arme (Kendall, `margin_form_sigma`, `moon`, weitere) | einige hundert Z. | je Arm Verdikt lesen |
| S3 Chip-Stufe | ca. 480 Z. | bleibt (Prereg: "bei Bedarf") |
| Trajektorien-Bootstrap | ca. 424 Z. | dein Entscheid: b03 trug gegen den Champion, ein Vorsprung vor dem Rollout-Standard (b02) ist nicht belegt (`PREREG_v35_window.md` par.13b) |
| `chip_policy.rs`, Hybrid-Arena, Blatt-Variante B, `round_transition_resample.rs` | je ca. 300-450 Z. | je Verdikt lesen |
| `tools/` Einstufung B | 74 Dateien | Bündel in `detail_tools.md` Abschnitt 7; Ketten-Berichte nach `archive/` verschieben statt löschen |
| `models/*.spec.json` und `*.recipe.json` ohne Verweis | 106 Specs, 24 Rezepte | behalten: unter 1 MB, Laden über den Namen erfasst die Suche nicht |

## Platz auf der Platte (unversioniert, Größen vom Agenten)

| Ordner | Größe | Was geht |
| --- | --- | --- |
| `data/` | ca. 35 GiB | nicht aufgeschlüsselt; Sache des Generationswechsels mit restic-Beleg |
| `evaluations/artifacts/` | ca. 14,4 GB, davon `.npz` 9,1 GB | größter Hebel, vorher Verbraucher prüfen |
| `models/` | ca. 7,9 GiB | Epochen-Gewichte 1,3 GB, Smoke-Namen 0,7 GB; nur nach Rücksprache |
| `engine/target/` | ca. 2,4 GB | neu baubar; `wheels/` vorher ansehen |
| `logs/` | ca. 643 MB | 638 MB in vier `.npy` |
| `dist/`, `build/`, `engine/dist_wave3b/` | ca. 330 MB und mehr | Build-Ausgaben; die drei versionierten Dateien in `dist/` sind Quellen und bleiben |

`tmp_fw_train_head.py` im Wurzelordner ist eine alte, unversionierte Kopie von `train.py`. Ihr Urheber ist hier
unbekannt, deshalb nicht angefasst.

## Vorschlag zur Reihenfolge

1. Die zwei Fehler oben.
2. `tools/` A und die alten Review-Dateien: größter Gewinn, ohne Build.
3. Rust und Python A, sobald die Maschine frei ist.
4. B-Posten einzeln entscheiden.
