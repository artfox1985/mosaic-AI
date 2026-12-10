# Arbeitsanweisung: g2-b16 (Netz-Tiling S1) auf der zweiten Maschine

Auftrag des Koordinators vom 2026-12-10 (Nutzer: *"ja selbes netz ist gut, aber kannst nicht b87 als referenz
nehmen"*, dann *"schreib dann den arbeitsauftrag fuer die zweitmaschine"*). Registriert in
`evaluations/PREREG_entity_net_tiling.md` par.4i-e, Absatz "Training g2-b16 NEU"; bei Widerspruch gilt die Prereg.
Alles hier ist NEU und UNGELAUFEN: Werkzeug und Kette liefen nur in Einheitentests, nie auf echten Daten.

Regeln wie in den frueheren Anweisungen: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit, kein Push; Wheel NICHT neu bauen; waehrend
Training und Arena keine andere Last. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei
jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

S1 heisst: das Netz waehlt im Tiling (Runde 1-4) die Zelle selbst, statt sie der S0-Aufzaehlung zu ueberlassen.
g2-b87 hat dafuer keine Ausgaenge (Policy-Breite 415, die Zell-IDs sind 415-450). g2-b16sN ist deshalb g2-b87sN mit
auf 451 aufgefuelltem Policy-Kopf, bei dem NUR die 36 Zellzeilen lernen; Rumpf, Wertkopf, Rundenbloecke und die
Policy-Zeilen 0-414 bleiben bitgleich. Damit spielt g2-b16 mit S0 Zug fuer Zug wie g2-b87 mit S0, und die
Abnahme-Arena misst nur die Tiling-Wahl: g2-b87 mit S0 (Seite A) gegen g2-b16 mit S1 (Seite B), je Seed.

## 2. Vorbedingungen

1. **Reihenfolge:** dieser Auftrag stellt den Klon auf Policy-Breite 451 (`config.py` `NUM_ACTIONS`). Erst
   beginnen, wenn auf dieser Maschine KEINE Kette mehr laeuft oder ansteht, die auf dem 415er-Stand trainiert oder
   Caches baut (laufende Trainings importieren `config.py` frisch). Insbesondere erst NACH
   `tools/chains/entity_g2_b87_tessa_remote.md` (Tessa-Arenen und Lauf gegen g1-b58): der verlangt einen
   unveraenderten Git-Stand. Vorher den heutigen Commit notieren: `git rev-parse HEAD` (erwartet `be26f1c`).
2. **Git-Stand:** `git fetch` aus der Freigabe der Hauptmaschine (nur lesen), dann den Zweig `net-tiling-g2` auf
   Commit `e7cf9949` LOSGELOEST auschecken, kein `git pull`, kein Merge in den lokalen Stand:

   ```
   git checkout --detach e7cf9949
   git rev-parse --short HEAD
   ```

   Erwartet `e7cf994`. `e7cf9949` enthaelt main bis `68a7bac3`. Nichts stashen.

   **Erwartete Blocker** (am 2026-12-10 von der Verbindungssitzung am Klon dieser Maschine geprueft, Stand
   `be26f1c`). Sie werden VOR dem `git checkout` aufgeloest, jeder Schritt NUR nach Freigabe des Nutzers:

   a. `evaluations/arena_trends.csv` ist lokal geaendert (am 2026-12-10 +43 eigene Arena-Zeilen seit 2026-12-03,
      keine davon in `e7cf9949`; bis zum Start kommen die Zeilen der Tessa- und g1-b58-Laeufe dazu, denn
      `tools/paired_gating.py` haengt je Arena eine Zeile an, `tools/arena_trends.py`). Erst als unversionierte Kopie sichern, dann nur diese Datei auf den Git-Stand:

      ```
      Copy-Item evaluations/arena_trends.csv evaluations/arena_trends.zweitmaschine_vor_b16.csv
      (Get-FileHash evaluations/arena_trends.csv).Hash; (Get-FileHash evaluations/arena_trends.zweitmaschine_vor_b16.csv).Hash
      git checkout -- evaluations/arena_trends.csv
      ```

      Die beiden Hashes muessen gleich sein, sonst NICHT weitermachen. Die Kopie wird nicht geloescht.
      Schritt a ist vom Nutzer am 2026-12-10 freigegeben ("Ja, freigegeben", in der Verbindungssitzung); b und c
      brauchen weiter die Freigabe vor Ort.
   b. `tools/probes/round_block_probe.py` ist lokal geaendert (Korrektur 6a) und dabei bytegleich zu `e7cf9949`
      (`git hash-object` gegen `git rev-parse e7cf9949:tools/probes/round_block_probe.py` pruefen). Nur wenn gleich:
      `git checkout -- tools/probes/round_block_probe.py`; der Wechsel bringt denselben Inhalt zurueck.
   c. Zehn unversionierte Dateien sind in `e7cf9949` versioniert und bytegleich: die sechs
      `models/manifest_train_g2-b45*_2026120*.json`, `tools/chains/entity_g2_b45_extra_local.ps1`,
      `tools/chains/entity_g2_b71_report.md`, `tools/chains/entity_g2_b87_arena_report.md`,
      `tools/chains/entity_g2_block_arms_report.md`. Je Datei `git hash-object` gegen `git rev-parse e7cf9949:<pfad>`;
      bytegleiche entfernen (wie beim letzten Vorspulen), abweichende NICHT anfassen, melden.

   Meldet `git checkout` danach weitere Blocker: anhalten und melden. Nach Abschluss dieses Auftrags (Abschnitt 6)
   geht der Klon auf `68a7bac3` zurueck, nicht auf den notierten Commit.
3. **Wheel bleibt `f93cfbe4`.** Es traegt den S1-Rust-Teil (Commit `049e44dc` ist Vorfahr, geprueft); die
   Engine-Aenderungen zwischen `f93cfbe4` und `e7cf9949` betreffen nur S2 (`tiling_search.rs`, Tiling-Zweig in
   `self_play.rs`), das hier aus bleibt. Ob das Python dieses Stands mit dem alten Wheel ohne Fehler zusammenlaeuft,
   ist UNGEPRUEFT: faellt etwas auf, anhalten und melden.
4. Lokal muessen liegen (nichts davon neu bauen; fehlt etwas, melden): `models/alphazero_g2-b87s1.pth`,
   `models/alphazero_g2-b87s2.pth`, `models/g2-b87s1.spec.json`, `models/g2-b87s2.spec.json`,
   `models/alphazero_g2-b87s{1,2}_leafeu.onnx` samt `evaluations/artifacts/entity_native_margin_parity_g2-b87s{1,2}.json`
   (aus t17), das Basis-Manifest von g2-b25sN (das Werkzeug findet es ueber den Checkpoint),
   `models/entity_g2_b25.recipe.json`, `data/window_entity_g2_train.txt` samt der dort genannten Fenster-Dateien.
5. Es darf noch NICHTS mit `g2-b16` im Namen unter `models/` oder `evaluations/artifacts/` liegen und kein Artefakt
   `towers_a1_t19_*`. Liegt etwas: nicht ueberschreiben, melden.
6. In der Shell duerfen keine `MOSAIC_*`-Variablen gesetzt sein (`Get-ChildItem Env:MOSAIC_*`). Den Knopf
   `MOSAIC_TILING_CELL_POLICY` setzt das Werkzeug selbst.

## 3. g2-b16sN bauen, je Seed 1 und 2

```
& .\tools\chains\entity_g2_b16.ps1 -Seed 1 -DryRun
& .\tools\chains\entity_g2_b16.ps1 -Seed 1
```

Danach dasselbe mit `-Seed 2`. Die Kette macht:
1. **Monolith mit Tiling-Knopf:** fehlt er, baut das Werkzeug ihn ueber `tools/build_cache_incremental.py`
   (Datei-Bloecke plus Zusammenfuegen). Die Datei-Bloecke werden fuer alle Dateien der Trainingsliste NEU gebaut,
   weil der Knopf im Block-Schluessel steht; die alten Bloecke bleiben liegen und werden nicht benutzt. Der Bau
   laeuft nur beim ersten Seed, Seed 2 findet den Monolithen. Dauer nicht gemessen.
2. **Training der Zellzeilen** (`tools/probes/tiling_cell_rows_train.py`, 2 Epochen, Hold-out 10 Prozent der
   Dateien als Val-Menge, feste Ziehung), Wahl der Epoche mit dem hoechsten Offline-Treffer gegen S0, Einfrier-
   Pruefung vor dem Speichern (bricht ohne Speichern ab, wenn ein anderer Tensor als die Zellzeilen abweicht).
3. Export mit Blatt `eu`, native Paritaet, Spec `models/g2-b16sN.spec.json` = b87-Spec plus `"tiling_policy": 1`.

Pruefungen, sonst anhalten und melden:
1. Im Werkzeug-Log: Zell-Zeilen im Monolithen > 0; Lade-Pruefung ohne fehlende oder abweichende Schluessel (die
   Rundenbloecke von g2-b87 muessen mitgeladen sein).
2. `evaluations/artifacts/tiling_cell_rows_g2-b16sN.json`: `freeze_check` bestanden; `train_cache` nennt Datei und
   Fenster-Schluessel (Schluessel in den Bericht, er muss vom 415er-Monolithen verschieden sein).
3. `evaluations/artifacts/entity_native_margin_parity_g2-b16sN.json` traegt `bestanden: true`.

## 4. Gleichheits-Pruefung vor der Arena, je Seed

g2-b16 mit S0 muss Zug fuer Zug wie g2-b87 mit S0 spielen. Beide Netze mit der b87-Spec (also S0, ohne
`tiling_policy`):

```
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b87s1_leafeu.onnx --model-b models/alphazero_g2-b16s1_leafeu.onnx --spec models/g2-b87s1.spec.json --threads 14 --out evaluations/artifacts/value_move_divergence_b87_b16_s0_s1.json
```

Fuer Seed 2 entsprechend (`..._s2.json`). Erwartet: Anteil verschiedener Zuege A gegen B genau 0 in allen Runden
(der Kontrollarm A gegen A mit zweitem Such-Seed darf abweichen, er ist der Rauschboden). Ist A gegen B nicht 0:
KEINE Arena, anhalten, melden. In t17 lief dieses Werkzeug rund 580 s.

## 5. Abnahme-Arena t19, je Seed

```
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t19 -A g2-b87s1 -B g2-b16s1 -Seed 1 -DryRun
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t19 -A g2-b87s1 -B g2-b16s1 -Seed 1
python -X utf8 tools/probes/tiling_s0_from_arena.py evaluations/artifacts/towers_a1_t19_s1_g2-b87s1_vs_g2-b16s1_s20263101_fixed200.json --out evaluations/artifacts/towers_a1_t19_s1_tiling.json
```

Danach Seed 2 entsprechend. Bauform der Kette: 200 Paare fester Laenge @400, Blockgroesse 5, `--h1 0.65`, nativ,
14 Threads, je Seite die eigene Spec (der DryRun muss "Specs ... VERSCHIEDEN" zeigen: A ohne, B mit
`tiling_policy`), danach Runden-, Spalten- und Plattenauswertung. In t17 rund 2.300 s je Seed. Abbruch: derselbe
Befehl mit `-Resume`.

Pruefung der Tiling-Auswertung: die Zeile `[tiling_s1]` steht in allen Partien; Seite B traegt `s1=1` und
S1-Entscheide > 0, Seite A `s1=0`. Fehlt die Zeile oder hat B keine S1-Entscheide, spielte S1 nicht: melden.

KEIN Verdikt schreiben: entschieden wird nach der Regel "nicht deutlich schlechter" (Stammdatei par.9b R3) vom
Koordinator.

## 6. Danach

Den Klon auf `68a7bac3` zurueckstellen (`git checkout --detach 68a7bac3`, erwartet `68a7bac`), damit spaetere
Laeufe wieder auf dem 415er-Stand liegen (`config.py` Zeile 85 dort `NUM_ACTIONS = 415`). NICHT auf den in
Abschnitt 2 notierten Commit `be26f1c`: die Dateien aus 2.2 c sind in `e7cf9949` versioniert, in `be26f1cb` nicht,
und git wuerde sie beim Zurueckgehen loeschen; `68a7bac3` versioniert sie, und `be26f1cb` ist sein Vorfahr. Die
Kopie `evaluations/arena_trends.zweitmaschine_vor_b16.csv` bleibt liegen; ob die 43 Zeilen zurueck in
`arena_trends.csv` gehen, entscheidet der Nutzer. Die Zeilen, die t19 an `arena_trends.csv` anhaengt, blockieren den
Rueckweg nicht (die Datei ist zwischen `68a7bac3` und `e7cf9949` unveraendert, geprueft); sie bleiben als lokale
Aenderung stehen. Der Monolith und die Datei-Bloecke mit Knopf bleiben liegen.

## 7. Bericht

Kurz, deutsch, in `tools/chains/entity_g2_b16_report.md` im lokalen Klon (nicht committen) und als Nachricht:
1. Git-Stand vorher und nachher, Wheel-Hash.
2. Je Seed: Monolith-Datei und Fenster-Schluessel, Zahl der Zell-Zeilen (Training, Val), Bauzeit des Caches,
   `epoch_history` mit Treffer je Epoche, gewaehlte Epoche, Offline-Treffer je Runde 1-4 und gesamt mit n und
   Zufallsboden, `freeze_check`, Paritaet, Laufzeiten (`laufzeit`-Bloecke).
3. Gleichheits-Pruefung je Seed: Anteil verschiedener Zuege A gegen B und Kontrollarm.
4. Arena t19 je Seed: Paare, Siege, Punkte und Margin je Seite, LLR, Block-SE; die sechs Standard-Kennzahlen aus den
   Auswertungen der Kette; Tiling-Punkte je Runde, Chips eingesetzt und gehalten, Anteil der S1-Entscheide mit
   anderer Zelle als S0 je Runde (`towers_a1_t19_sN_tiling.json`); Wanduhr je Partie.
5. Jede Abweichung von dieser Anweisung, jede Nebenlast.
