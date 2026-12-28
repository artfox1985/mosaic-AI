# Repo-Hygiene-Review (nur lesend), 2026-12-28

Geändert, gelöscht, verschoben wurde nichts. Kein python, cargo, git gc.
Einstufung: **A** sicher entbehrlich, **B** Nutzer-Entscheid, **C** unsicher.
Größen: gemessen, wenn nicht anders markiert. "Referenz" heißt: voller Dateiname per `git grep -F` in versionierten Dateien
(ohne die Datei selbst). Namensbasiertes Laden (`models/<name>.spec.json`) erfasst das NICHT.
Achtung: während des Reviews hat parallel jemand gearbeitet (neue Commits bis 859b9e7a, gestagte und geänderte Dateien).

## 0. Bestand

- Index gesamt 48,5 MB; Objektdatenbank `size-pack` 53,98 MiB, lose 5,29 MiB (`git count-objects -vH`).
- Dateien / MB je Ordner: models 529 / 15,1; tools 390 / 4,5 (Code, nicht Teil dieses Reviews); evaluations 328 / 9,2;
  engine 160 / 5,5; docs 60 / 11,5; Wurzel 27 / 0,7; .claude 9; static 8; archive 7 / 1,7; dist 3.

## Dringend: Pfad- und Namensleck droht

**15 unversionierte `models/manifest_train_*.json`** enthalten absolute Pfade mit dem Nutzernamen (5 bis 8 Treffer je Datei,
Scratchpad-Pfade). Sie werden NICHT ignoriert (Negation `!/models/manifest_train_*.json`), ein `git add models` nimmt sie mit.
Betroffen: `csmoke_{before,after,after2}`, `g4masktest_{mask,new,old1,old2}`, `g4smoke_p`, `lpsmoke_base` (2x),
`lpsmoke_off`, `lpsmoke_on`, `lpsmoke2_on`, `lpsmoke3_{off,on}`. Alles Smoke- oder Testläufe.
Einstufung **B** (Löschen in models/ nur nach Rücksprache). Zusätzlich sinnvoll: Ignore-Regel für Smoke-Manifeste
(z.B. `/models/manifest_train_*smoke*`, `*masktest*`) und/oder Prüfung im pre-commit-Hook.

## (a) und (b) models/

### a1. Trainingsmanifeste (versioniert)
- 293 Dateien, 4,8 MB (Summe Bytes). `.gitignore`-Kommentar nennt noch "41 Dateien = 192 KB" (veraltet).
- Konsumenten: `tools/brier_best_checkpoint.py:71`, `tools/build_train_val_brier_file_sets.py:91`, `tools/cache_doctor.py`,
  Ketten `entity_g4_train/absorption/sims_preview/generation_probe` (feste Dateinamen).
- Test-Manifeste darunter: 5 Treffer auf smoke/test/refactor/probe (4x `refactor_gate_20260827_*`, 1x `valpooltest_20260825_*`).
  Diese 5: **B**. Rest: **B** im Sinne von "behalten" (Nutzer-Entscheid 2026-08-17, Protokoll der Läufe).

### a2. Specs (175 versioniert, ohne die 3 in frozen_champions)
- Zusammen mit den Rezepten 942 KB auf Platte: Gewinn durch Löschen ist gering, es geht nur um Übersicht.
- **96 der 175 sind byte-identisch** (gleicher Blob), eine zweite Gruppe 16.
- Referenzen: 28 aus Code/Ketten/Berichten in tools, 41 nur aus docs/evaluations, **106 gar nicht**.
  Von den 106: 42 haben lokal noch ein ONNX (`models/alphazero_<name>*.onnx`), 64 nicht.
- Ladewege nach Namen: `champion_gui_spec.py:91`, `server.py:232ff`, Ketten (`models/$ref.spec.json`, Test-Path).
- Elo-Register `evaluations/elo_history.csv` nennt in `knobs` u.a. `models/g1-b58`, `g2-b01/25/26/28/41/87`, `g4-b01/02/08/15/18/19/20`,
  `v34-b01_brierbest`, `v35-b16_brierbest`, `k3v_off`. Diese behalten.
- Einstufung: 64 ohne Referenz UND ohne Modell **B** (stärkste Kandidaten, aber `docs/closeout_deletion_inventory.md:51`
  führt "Specs und Rezepte bleiben"); 42 ohne Referenz mit Modell **C**; Rest behalten.
- Nebenbefund (Register, nicht Löschthema): `elo_history.csv` nennt Specs, die nicht versioniert sind
  (`models/v33_gating*.spec.json`, `v32-b01_brierbest`, `v30_generation`, `evaluations/artifacts/g3_*_specs/*`,
  `level_nosearch_specs/*`, `frozen_champions/v21..v31`, `frozen_heuristics/*`). Ein Klon kann diese Kanten nicht nachstellen.

### a3. Rezepte (47 versioniert)
- 23 mit Code-Referenz, 24 ohne (davon 3 ganz ohne Referenz: `entity_g2_b46`, `entity_g2_b49`, `entity_g3_sims_information`).
- Ohne Code-Referenz u.a.: `entity_g2_b13/b14/b31/b35/b42-b46/b49/b51/b65/b87_fit/dose/towers/tessa`, `entity_g2_b28_*`,
  `entity_g3_einpass_smoke`, `entity_g4_st_smoke`, `v35`, `v35_probes2`.
- Regel im Repo: Rezepte werden mit der Generation versioniert. **B**; die 3 referenzlosen und 2 Smoke-Rezepte zuerst.

### a4. Binär und Sonstiges
- `models/engine_test.onnx`, 8,7 MB: Test-Fixture (`engine/src/net.rs`, `net_ort.rs`, Tests, Example). **Behalten**.
  Er ist versioniert, obwohl ignoriert (bewusst per force). Kein Nutzerpfad darin (grep -a: 0).
- `models/frozen_champions/{g3-b31s1,g4-b20s2,v35-b16}/`: 12 Dateien, davon je golden_probe.json ~0,54 MB. Regelgerecht.
  Ob `g3-b31s1` und `v35-b16` noch gebraucht werden: **B** (v35-b16 steht in `models/play_engines.json`).
- `models/play_engines.json`: versioniert, aktiv (`play_engine.py`). `models/champion.txt` (`g4-b20s2_leafeu`) ist dagegen
  ignoriert, also nicht im Klon: **C**, prüfen ob gewollt.

### a5. Große Blobs in der Historie (nur Nennung, Historie wird nicht umgeschrieben)
13 Blobs über 2 MB, unkomprimiert 82 MB: 7 jsonl-Stände `arena_compact/arena_kompakt.jsonl` (31,8 MB),
4 JSON (31,4 MB: `evaluations/artifacts/probe_sibling_succ_k1_w1.0.json` 11,5, drei `frozen_v*_oracle_labels*.json`),
`docs/GUI_manual_2026-09-21.pptx` 10,0 MB, `engine_test.onnx` 8,7 MB.

## (a) Weitere versionierte Dateien

| Posten | n / Größe | Referenzen | Stufe |
| --- | --- | --- | --- |
| `docs/GUI_manual_2026-09-21.pptx` | 1 / 10,0 MB (87 % von docs) | 0 | **A**: im Arbeitsbaum schon gelöscht (" D", nicht gestagt), nur noch Commit nötig; vermutlich Absicht, bitte bestätigen |
| `dist/` (3 Dateien) | 0,01 MB | `tools/build_release.py:41,80`, `server.py:649`, `spec_env.py:36` | **Behalten**: das sind Build-QUELLEN (PyInstaller-Spec, Einstieg, README_GAME), per `.gitignore`-Negation gewollt. Schöner wäre ein Ordner wie `packaging/` (Umbau, **B**) |
| `evaluations/artifacts/` 6 Dateien trotz Ignore | 2 Specs `g4_s4_specs/`, 4 Sonden-JSON | Specs 6 bzw. 3, JSON je 1 bis 2 | **Behalten** (Belege), Kette `entity_g4_cell_arena.ps1` braucht die Specs |
| `player_profiles.json` | 1 | server | behalten; in HEAD git-crypt-verschlüsselt (geprüft) |
| `tools/probes`, Code | nicht Teil dieses Auftrags | | |
| `.claude/` | 9 (launch.json, 8 Skills) | aktiv | behalten |
| `static/` | 8 | `debug.html` über Route `/debug` (`server.py:919`) | behalten |
| `archive/` | 7 / 1,7 MB (`history.md` 1,68) | history 86, `elo_history_pre_phantomfix.csv` in `elo_tracker.py` | behalten; `tessa_explained.html` (1 Ref, Nachfolger `docs/sumsi_explained.html`) **B** |

## (c) Dokumente in docs/ und evaluations/

Ref = Zahl versionierter Dateien, die den Dateinamen nennen.

**B, abgeschlossene Listen und Pläne (Kandidaten zum Entfernen oder nach archive/):**
- `docs/pre_entity_selfplay_deletion_list.md` (0 Ref) und `pre_entity_selfplay_exclude.txt` (1): Entwurf 2026-12-22, "wartet auf Freigabe".
  Erst klären, ob noch offen.
- `docs/closeout_deletion_inventory.md` (3): Löschinventar zum Projektabschluss, Protokoll "ausgeführt" in Abschnitt 5.
- `docs/external_relaunch_plan_2026-09-16.md` (2), `docs/ppo_entity_key_findings.md` (1, Startmitgift für ein neues Projekt),
  `docs/audit_entity_prereg_vs_code.md` (5), `docs/DESIGN_conventions_as_checks.md` (10, Code verweist), `docs/solver_inputs_inventory.md` (7, Code verweist).
- `evaluations/cleanup_proposal_*.md` (4 Dateien, 1 bis 2 Ref, v25/v26-Stand).
- `evaluations/handover_value_head_program_20261207.md` (1; alte Übergabe, verweist auf das gelöschte STATUS.md).
- `evaluations/night_run_2026083x/0901/0902.md` (2 bis 8 Ref; 0902 ist 156 KB).
- `evaluations/asymmetric_selfplay_build_plan.md`, `exploiter_build_plan.md`, `v29_program_agent_plan.md`, `research_value_head_alternatives_DRAFT.md`,
  `watchlist_v20_interim_review.md` (alle noch referenziert, teils aus Code-Kommentaren: erst Zitate nachziehen).
- `evaluations/dome_split_diagnosis.md`, `dome_split_diagnosis_withintree.md` (0 Ref, 2026-08-13): **A/B**.
- `evaluations/game_analysis/` 39 Dateien, 271 KB; doppelte Namensschemata (`game_analysis_<seed>_champion.md` und `game_<datum>_seed<seed>...`): **B**.
  Referenzen je Datei nicht geprüft.

**B, alte Messartefakte im Wurzelbereich von evaluations/** (Seeds, Regex, `frozen_referee_match_*`, `paired_gating_result_*`, `platt_fit_*`, zusammen rund 0,5 MB):
- 0 Ref: `frozen_referee_match_{v24-b07,v25-b01,v26-b01,v2huelle_generator,v30-b02_brierbest,v31-b01_brierbest}.json`,
  `distillation_seeds_nn.txt`, `paired_gating_result_v22-b05_vs_v21_2d_brierbest.json`, `platt_fit_..._frozenv1.json`.
- 1 bis 2 Ref: die übrigen. Ob `tools/` sie nach Muster (Glob) liest: ungeprüft.
- `platt_fit_..._frozenv3.json` wird von `server.py` genannt: behalten.

**Behalten:** alle `PREREG_*.md` und Index, `RESEARCH_*`, `EXTERNAL_REVIEW`, `DOSSIER`, `TASK_NUMBER_REGISTRY` (check_conventions),
`elo_history.csv`, `arena_trends.csv`, `evaluations/fixtures/` (120 KB), `evaluations/review/` (Code verweist u.a. auf die 09-26-Verifikation).
`evaluations/review/code_review_2026-09-11_*` (7 Dateien, abgearbeitet?): **C**, Abarbeitungsstand ungeprüft.

**Diagramme:** `docs/{game_flow,net_search,selfplay_training,value_target}.svg` haben 0 Treffer auf den Dateinamen
(Quelle `docs/diagrams.txt`, Generator `render_diagrams.py`); README bettet sie nicht ein. **C**: entweder verlinken oder erzeugbar lassen.
`docs/entity_search_walkthrough.html` (Werkzeug `tools/search_trace_export.py` verweist) behalten.
`docs/bonus_chips_colors.csv`, `dome_colors.csv`: Code verweist, behalten.

## (d) docs/test_review_2026-12-19/

- 26 versionierte Dateien, 579 KB.
- Externe Verweise (21 Dateien) gehen fast nur auf `dead_arm_removal_plan.md` (Code-Kommentare und Preregs). Dazu 1 Verweis auf
  `removal_map_rust_net_mcts.md`.
- Die 7 `detail_*.md`, 3 weitere `removal_map_*.md` und 13 `stage2_*/stage3_*.txt` haben **0 externe Verweise** (23 Dateien, ~490 KB).
- Empfehlung: diese 23 Dateien **A** (git hält die alte Fassung; README.md nennt die detail_*-Dateien und wäre anzupassen),
  `removal_map_rust_net_mcts.md` und README **B**, `dead_arm_removal_plan.md` **behalten**.
- Nicht geprüft: ob der Rückbauplan vollständig umgesetzt ist (Schritt 10 "offene Entscheide" steht noch im Text).

## (e) Git-Stand: untracked

| Datei | Empfehlung |
| --- | --- |
| `engine/src/net_mcts/round_sims_factor.rs` | versionieren zusammen mit den Änderungen an net_mcts (laufende Arbeit; ohne sie baut ein Klon vermutlich nicht, ungeprüft) |
| `tools/probes/floor_choice_twin_probe.py`, `evaluations/PREREG_floor_choice_twin_probe.md` | versionieren (laufende Arbeit) |
| `models/g4-b04s1, g4-b05s1, g4-b05s2 .spec.json` | versionieren, wenn die Arme zählen (Muster der anderen) |
| `models/manifest_train_g4-b04s*, g4-b05s*` (4) | versionieren; kein Treffer des Namens-Prüfmusters |
| 15 Smoke-Manifeste | nicht versionieren, siehe oben |
| `tmp_fw_train_head.py` (280 KB, 4.364 Zeilen, 2026-12-17) | alte Kopie von `train.py` (Kopfzeile "# train.py"; train.py heute 3.752 Zeilen): **A** nach kurzer Bestätigung |

`.gitignore`-Altlasten (**A**, rein kosmetisch): `data/altmess_90files/` (durch `/data/` abgedeckt, Ordner fehlt), `venv_measure714/744`
(fehlen), `!/models/levels/` (Ordner fehlt), `!evaluations/arena_compact.jsonl` (nicht mehr versioniert),
`/player_profiles.json.corrupt` (durch `player_profiles.json.*` abgedeckt), der Golden-Probe-pkl-Absatz und die lange Wheel-Erzählung.

## (f) Regel "keine absoluten Pfade, kein Nutzername"

Prüfbefehl aus CLAUDE.md über `git ls-files`:
- Treffer: **nur `CLAUDE.md`** (1, das ist der Befehl selbst). Die gelöschte pptx konnte nicht gelesen werden; als Binärdatei
  überspringt `-I` sie ohnehin (Metadaten in der Historie ungeprüft).
- Erweiterte Suche (`Users/`-Pfade, GitHub-Login) außerhalb des Prüfmusters: `archive/history.md` (2 Zeilen, Profilname),
  `evaluations/watchlist_v20_interim_review.md` (2 Zeilen, Profilname), `docs/DESIGN_conventions_as_checks.md` (1, öffentlicher
  Remote-Name, unkritisch). `player_profiles.json` matcht nur im entschlüsselten Arbeitsbaum. **B**: Profilnamen ersetzen.
- `D:`-Laufwerkspfade: 0 versionierte Treffer.
- Unversioniert: 15 Manifeste (siehe oben), zusammen mit `CLAUDE.md` 101 Treffer in 16 Dateien.

## Unversionierter Ballast (Platte)

| Ort | Größe (gemessen) | Inhalt | Stufe |
| --- | --- | --- | --- |
| `data/` | **35 GiB** | Aufschlüsselung NICHT gemessen (nur eine Summe) | **B** (nur mit restic-Beleg und Freigabe) |
| `evaluations/artifacts/` | **14,4 GB**, 3.510 Dateien | `.npz` 202 Dateien 9,1 GB, `.json` 3.187 / 5,2 GB, .pth/.onnx 0,12 GB | npz **B** (größter Einzelhebel: `entity_margin_*_preds_eu/`, allein die 10 größten Ordner ~9 GB, Vorhersage-Dumps, aus Modellen neu erzeugbar: Annahme, ungeprüft); JSON sind Belege, **B** |
| `models/` | **7,9 GiB** | Wurzel 1.599 Dateien 7,0 GB: .pth 606 / 4,9 GB, .onnx 227 / 2,1 GB | **B**, nur Liste |
| davon `_ep<N>.pth` | 142 / 1,29 GB | Zwischenepochen | **B** (erster Kandidat) |
| davon Name mit smoke/masktest/probe/test | 118 Dateien / ~0,72 GB | Testläufe (Muster-Treffer, Einzelprüfung nötig; schließt engine_test.onnx ein) | **B** |
| davon `_leafeu.onnx` / `_best.*` | 86 / 0,82 GB; 22 / 0,20 GB | Exporte | C |
| nach Generation | g3 4,0 GB, g4 2,4 GB, sonstige 0,38, g2 0,19, v35 0,07, g1 0,02 | Champion g4-b20s2: 10 Dateien 75 MB | **B**, g3 größter Posten |
| `models/{frozen_heuristics, second_machine, frozen_champions, play_engines}` | 398 / 344 / 202 / 28 MB | frozen: behalten; `second_machine` (g2-b65-Kopien, 36 Dateien) **B** | |
| `engine/target/` | **2,4 GB**, 5.845 Dateien | debug, release, maturin, wheels, venv_leafsample | **A** (baubar); `wheels/` vorher ansehen (**C**) |
| `engine/dist_wave3b/` | 1 Wheel `mosaic_rust-0.1.0` | alt | **A** |
| `logs/` | **643 MB**, 234 Dateien | davon 4 `.npy` (`g4-b01s1/2_g3val/g4val`) 638 MB; Namen nirgends in tools referenziert | npy **A/B** |
| `dist/` | **304 MB**, 319 Dateien | Release-Bau `Mosaic-AI/` 91 MB, Zip 43 MB, Tutorial-Video 106 MB, `tutorial_video_src` 54 MB, Stimm-Ordner 10 MB | Bau und Zip **A** (reproduzierbar, wenn veröffentlicht: ungeprüft); Video, Quellen, Stimmproben **B** (nur lokal, nicht in git) |
| `build/` | 25 MB | PyInstaller-Zwischenstand | **A** |
| `__pycache__/` (Wurzel und Unterordner) | < 1 MB an der Wurzel | | **A** |
| `player_profiles.json.bak` | 16 KB | Klartext-Kopie der Profile, ignoriert | **B** |
| `git-crypt-key` | < 1 KB | bewusst ungetrackt | behalten |

## Vorschlag Reihenfolge

1. Sofort: Smoke-Manifeste entschärfen (Leck-Gefahr).
2. pptx-Löschung committen; `tmp_fw_train_head.py` entfernen.
3. 23 Zwischendateien im Test-Review entfernen, README anpassen.
4. Nutzer-Entscheid Platte: npz-Dumps, `_ep`-Gewichte, Smoke-Modelle, logs-npy, engine/target.
5. Optional: alte Specs/Rezepte und Doku-Altpläne (kleiner Gewinn, erst Zitate greppen).
