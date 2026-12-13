# Arbeitsanweisung: Netz-Tiling S2, Schritt 1 (Sims-Stufe der Minisuche) auf der zweiten Maschine

Vom Koordinator am 2026-12-13 geschrieben. **Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist
`evaluations/PREREG_entity_net_tiling.md` par.4i-a (g2-b23 Nr. 1 und "Gemeinsam fuer beide Arme"), par.4i-e (S2
eingespielt mit Merge `e1008d37`, Spec-Feld `tiling_search_sims`); bei Widerspruch gilt die Prereg.

Regeln wie in den frueheren Anweisungen: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne
Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Auf dem S1-Netz g2-b16sN (Spec traegt `tiling_policy` 1) wird die Sims-Stufe der S2-Minisuche gewaehlt. Beide Seiten
spielen DASSELBE ONNX (`alphazero_g2-b16sN_leafeu.onnx`), die Specs unterscheiden sich nur in `tiling_search_sims`:

| Kennung | Sims | Seite | Tag Seed 1 / Seed 2 |
|---|---|---|---|
| g2-b103sN | 32 | A (Referenz) | , |
| g2-b101sN | 8 | B | t70 / t71 |
| g2-b102sN | 16 | B | t72 / t73 |

Arena GESPIEGELT (Stammdatei par.7a): H1 des SPRT heisst "Referenz (32) besser". 400 Sims, c_puct 1,5, Block 5, SPRT
p0 0,5 gegen p1 0,65, Deckel 200 Paare, `--log-games`. Arena-Seeds 20261361 (Seed 1) und 20261362 (Seed 2).
**Aufteilung:** wer welchen Seed spielt, entscheidet der Nutzer in der Freigabe; die Kette nimmt `-Seed 1` oder `-Seed 2`.
Zusammen sind es vier Arenen (zwei Stufen, zwei Seeds).

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer). Vorspulen nur per
   `git merge --ff-only <commit>` aus der Freigabe; vorher `git status --short` lesen und mit dem Ergebnis melden.
   Kette (`tools/chains/entity_g3_s2_sims_stage.ps1`) und Specs `models/g2-b101sN.spec.json` bis
   `models/g2-b103sN.spec.json` (N = 1, 2) kommen ueber Git.
2. **Wheel NEU bauen und installieren (Pflicht).** Das Spec-Feld `tiling_search_sims` kam mit `e1008d37` (2026-12-11);
   ein aelteres Wheel lehnt die Spec mit "unbekanntes Feld" ab. Auf der zweiten Maschine war das Wheel zuletzt vom
   2026-12-08 (`tools/chains/entity_g2_b16_report.md:19`). Aus `engine/`, ohne Pipe:
   ```
   python -m maturin build --release
   python -m pip install --force-reinstall --no-deps target/wheels/mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   ```
   Danach in der Meldung Datum der `.pyd` und SHA256 nennen. Der Bau ist Last: nicht neben einer Arena.
3. **Modelle:** `models/alphazero_g2-b16s1_leafeu.onnx` und `..._s2_...` wurden auf der zweiten Maschine trainiert
   (`entity_g2_b16_report.md:148`) und liegen dort vermutlich noch (UNGEPRUEFT). Pruefsummen gegen
   `data/g3_s2_sims_stage_remote_transfer.sha256` (4 Zeilen, Format `sha256 *pfad`, je ONNX und `.ref.txt`) vergleichen.
   Stimmt es nicht oder fehlt eine Datei: anhalten und melden, die Dateien kommen dann aus der Freigabe.
4. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1 selbst;
   die Specs tragen die Knoepfe vollstaendig, eine Umgebungsvariable wuerde sie ueberdecken).
5. **Ein CPU-Auftrag zur Zeit:** die Kette bricht ab, wenn eine andere Arena laeuft. Neben einem Training ist sie
   erlaubt; die Laufzeiten gelten dann als GEBREMST und werden so gemeldet.

## 3. Befehle

Smoke (3 Paare, gleiche Bauform):
```
pwsh -NoProfile -File tools/chains/entity_g3_s2_sims_stage.ps1 -Seed 1 -Smoke
```
Pruefen und melden: im Artefakt `evaluations/artifacts/smoke_s2_sims_g2-b101s1_vs_g2-b103s1_s20261361.json` steht in
jeder Partie eine Zeile `[tiling_s2]` mit `s2=8` auf der einen und `s2=32` auf der anderen Seite; je Partie
`laufzeit`/Wanduhr. Fehlt die Zeile oder bricht die Partie ab: anhalten.

Lauf (je Seed, beide Stufen nacheinander):
```
pwsh -NoProfile -File tools/chains/entity_g3_s2_sims_stage.ps1 -Seed <N>
```
Standard 14 Threads (wie die Arenen der zweiten Maschine bisher, z.B. `entity_g2_b16_remote.md:85`); anderer Wert per
`-Threads`, dann im Bericht nennen. Status: `logs/g3_s2_sims_stage_s<N>.status`. Wiederanlauf: fertige Artefakte
werden uebersprungen, eine angefangene Arena setzt per `--resume` nach dem letzten fertigen Block fort.

## 4. Was zurueckgemeldet wird

- Je Arena: Ende (SPRT-Entscheid H0/H1 oder Deckel), gespielte Paare, Siege A:B, gepaarte Margin mit Block-KI,
  Block-z, `laufzeit` aus dem Artefakt (GEBREMST ja/nein).
- Die Artefakte `evaluations/artifacts/s2_sims_t70_*` bis `s2_sims_t73_*` (je Arena plus `_rounds`, `_columns`,
  `_plate_points`, `_tiling`) und das Smoke-Artefakt bleiben im Klon; der Koordinator kopiert sie aus der Freigabe.
- Ausgewertet wird auf der Hauptmaschine nach par.4i-a: kein Seed auf H1 gegen B, gepoolter Block-z > -1,96, Margin-KI
  nicht ganz unter -3; die kleinste bestehende Stufe traegt g2-b23.
