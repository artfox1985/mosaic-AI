# Arbeitsauftrag zweite Maschine: Arena t17, g2-b87 gegen g2-b28

Auftrag der Hauptsitzung vom 2026-12-08 (Nutzer: *"schreib einen arbeitsauftrag fuer die zweitmaschine, die hat
bald nichts mehr zu tun"*). Registriert in `evaluations/PREREG_entity_round_result_heads.md` par.11 (Zielquelle
`d`, Arena t17). Laeuft NACH Teil 2 von `tools/chains/entity_g2_block_arms_remote.md` (t13 fertig, Bericht
geschrieben). g2-b77 / t14 bleibt NICHT freigegeben und gehoert nicht zu diesem Auftrag.

**Diese Anweisung aus der Freigabe der Hauptmaschine lesen** (`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim
Nutzer), nicht aus dem lokalen Klon: sie ist dort in keinem Commit bis `128f8a61` enthalten. Die Freigabe wird NUR
gelesen; gerechnet und geschrieben wird ausschliesslich im lokalen Klon. Kein Commit, kein Push, kein Bau.

## 1. Worum es geht

g2-b87sN ist das gemeinsame Netz g2-b25sN Epoche 2 mit nachtrainierten Rundenbloecken, wie g2-b28sN, nur mit
einem anderen Ziel fuer die Bloecke (Rundenrest als Verteilung, gefaltet mit dem Lehrer g2-b28sN am Start der
Folgerunde). Beide Seeds sind auf der Hauptmaschine fertig gebaut, exportiert und auf native Paritaet geprueft
(bestanden, `entity_native_margin_parity_g2-b87sN.json`). Hier wird NICHTS gebaut und nichts trainiert: nur die
Arena gegen g2-b28sN.

## 2. Vorbedingungen

- **Git-Stand nicht aendern.** Der Klon bleibt auf dem Stand von Teil 2 (`0946d3cb` bis hoechstens `128f8a61`);
  die Arena-Kette `tools/chains/entity_g2_towers_a1_arena.ps1` und `tools/probes/towers_arena_block_summary.py`
  liegen dort schon (t9 bis t13 liefen damit). Pruefen, beide Zeilen muessen `0` drucken:

  ```
  git merge-base --is-ancestor 0946d3cb HEAD; $LASTEXITCODE
  git merge-base --is-ancestor HEAD 128f8a61; $LASTEXITCODE
  ```

- **Wheel NICHT neu bauen.** Es bleibt auf Engine-Commit `f93cfbe`, fuer den die Gleichheitspruefung
  (`arena_load_bytecheck_second_machine_f93cfbe4.json`, GLEICH) und die Anker-Drift
  (`anchor_drift_second_machine_f93cfbe4.json`, GRUEN) gelten. Ist das Wheel doch neu gebaut worden: nicht starten,
  melden.
- Keine andere Rechenlast waehrend der Arena.

## 3. Dateien aus der Freigabe holen

Gleicher relativer Pfad, nur lesen, danach `Get-FileHash` (SHA256) gegen die Quelle; liegt eine Zieldatei lokal
schon, NICHT ueberschreiben, sondern melden. Je Seed N (1 und 2):

| Datei | Zweck |
| --- | --- |
| `models/alphazero_g2-b87sN.pth` | Stand (wird von der Arena nicht geladen, gehoert zum Satz) |
| `models/alphazero_g2-b87sN_leafeu.onnx` | Seite B der Arena |
| `models/alphazero_g2-b87sN_leafeu.onnx.ref.txt` | gehoert zum ONNX |
| `models/g2-b87sN.spec.json` | Spec; NICHT in git, muss bytegleich zu `models/g2-b28sN.spec.json` sein (pruefen) |
| `evaluations/artifacts/entity_native_margin_parity_g2-b87sN.json` | Paritaets-Beleg (`bestanden` true) |
| `evaluations/artifacts/round_block_posttrain_g2-b87sN.json` | Bau-Beleg Stufe 2 |

Der Gegner (g2-b28sN: ONNX, Spec, Paritaets-Beleg) liegt seit Teil 1 lokal. Die Paritaet wird hier NICHT neu
gerechnet: das Paritaets-Werkzeug des lokalen Git-Stands kennt die neue Blockform des Checkpoints nicht
(UNGEPRUEFT, deshalb gar nicht erst versuchen). Die Bloecke von g2-b87 haben im Export dieselbe Form wie die von
g2-b28 (freier Kopf, 111 Bereiche), die native Inferenz nimmt also denselben Pfad. Geprueft am 2026-12-08 auf der
Hauptmaschine per `onnx.load`: die ONNX-Dateien von g2-b87sN und g2-b28sN tragen beide KEINE `metadata_props`
(also kein `mosaic.round_block_param`), und die Margin-Ausgaenge haben dieselben Formen (`margin_logits` [batch,
111], `margin_round_logits` [batch, 4, 111], `margin_leaf_logits` [batch, 111]). Auf DIESER Maschine mit dem Wheel
`f93cfbe` ist die native Paritaet von g2-b87 nicht gemessen; der Beleg ist die gleiche Graphform wie g2-b28, das
hier in t9 bis t13 nativ lief.

Die Kette erkennt g2-b87 als gemeinsames Netz, weil neben dem ONNX keine `.sources.json` liegt und
`entity_native_margin_parity_g2-b87sN.json` mit `bestanden` true vorhanden ist
(`tools/chains/entity_g2_towers_a1_arena.ps1` Zeilen 54-59). Deshalb KEINE `.sources.json` zu g2-b87 anlegen oder
holen.

## 4. Arena t17

Je Seed nacheinander, im Terminal-Tab, ohne Pipe und ohne Umleitung; nichts daneben. Kandidat ist Seite B (Margin B
minus A). Vorher jeweils mit `-DryRun`; die Kette muss fuer BEIDE Seiten melden "ist ein gemeinsames Netz".
Vorgaben der Kette nicht aendern (200 Paare, @400, Blockgroesse 5, nativ, 14 Threads, `sequential`).

```
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t17 -A g2-b28s1 -B g2-b87s1 -Seed 1 -DryRun
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t17 -A g2-b28s1 -B g2-b87s1 -Seed 1
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t17 -A g2-b28s2 -B g2-b87s2 -Seed 2 -DryRun
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t17 -A g2-b28s2 -B g2-b87s2 -Seed 2
python -X utf8 tools/probes/towers_arena_block_summary.py t17 g2-b87
```

Bricht die Kette beim Laden einer Seite ab (zum Beispiel, weil sie die Seite nicht als gemeinsames Netz erkennt):
Meldung woertlich festhalten, nicht improvisieren, anhalten.

## 4b. Zugvergleich K8a nach der Arena (ergaenzt 2026-12-08, Nutzer: *"ja schreib sie in den arbeitsauftrag fuer die zweitmaschine"*)

NACH beiden Arenen, nichts daneben, im Terminal-Tab, ohne Pipe und ohne Umleitung. Die Sonde sucht auf einer festen
Stichprobe von Drafting-Stellungen des Tessa-Val-Satzes (100 je Runde, 500 je Seed) einmal mit g2-b28sN und einmal
mit g2-b87sN, gleicher Such-Seed, und zaehlt, wie oft der gewaehlte Zug verschieden ist; dazu als Bezug g2-b28sN
gegen sich selbst mit einem zweiten Such-Seed. Sie ist auf dieser Maschine mit g2-b28sN als Seite A schon gelaufen
(t6, t7; t8 wurde vor der K8a abgebrochen); Git-Stand und Wheel bleiben unveraendert. Frage: waehlt g2-b87
ueberhaupt andere Zuege als g2-b28?

```
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s1_leafeu.onnx --model-b models/alphazero_g2-b87s1_leafeu.onnx --spec models/g2-b28s1.spec.json --threads 14 --nebenlast "keine, zweite Maschine" --out evaluations/artifacts/value_move_divergence_t17_s1.json
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s2_leafeu.onnx --model-b models/alphazero_g2-b87s2_leafeu.onnx --spec models/g2-b28s2.spec.json --threads 14 --nebenlast "keine, zweite Maschine" --out evaluations/artifacts/value_move_divergence_t17_s2.json
```

`--threads 14` wie bei t6 und t7 (Artefakte dort: `laufzeit.threads` 14; der Default der Sonde ist 6,
`value_tower_move_divergence.py` Zeile 411), damit die Laufzeiten vergleichbar bleiben. Bekannter Schoenheitsfehler:
die Sonde setzt `laufzeit.gebremst` true, sobald `--nebenlast` irgendeinen Text traegt (Zeile 570), auch bei
"keine"; massgeblich ist der Text im Feld `nebenlast`, nicht `gebremst`.

Lief doch etwas daneben, das in `--nebenlast` wahrheitsgemaess eintragen. Bricht die Sonde ab: Meldung woertlich
festhalten, nicht reparieren; der Rest des Auftrags ist davon nicht betroffen.

## 5. Bericht

In eine NEUE Datei `tools/chains/entity_g2_b87_arena_report.md` (den Bericht der Block-Arme nicht anfassen):

- die Hash-Pruefung aus Abschnitt 3 (gleich ja / nein je Datei), Spec bytegleich zu g2-b28sN ja / nein;
- die Ausgabe von `towers_arena_block_summary.py` woertlich (gepoolte Margin, SE, z, je Seed, je Runde);
- Siege und Punkte je Seite und Seed, Laufzeit je Seed mit Threads und Sekunden je Partie, Nebenlast ja / nein
  (eine Laufzeit unter Nebenlast als GEBREMST markieren);
- Pflicht-Lesepunkte der Registrierung: die Margin in Runde 1 und an der Naht Runde 4 / Runde 5 je Seed
  (aus den `rounds`-Artefakten der Kette), dazu Spalten und Plattenpunkte aus den `columns`- und
  `plate_points`-Artefakten, wie in den Berichten zu t9 bis t13;
- aus Abschnitt 4b je Seed: Anteil verschiedener Zuege A gegen B und A gegen A (zweiter Such-Seed), je Runde und
  gesamt mit Standardfehler, mittlere Betragsdifferenz des Wurzelwerts, Laufzeit (wie in den Berichten zu t6 und t7).

Lesung (steht fest, nicht hier entscheiden): gepoolt ueber beide Seeds, 80 Bloecke; z >= 2 traegt, z <= -2
verliert, dazwischen OFFEN.

## 6. Danach

Die Ergebnis-Dateien bleiben lokal liegen; geholt werden unter `evaluations/artifacts/` alles mit
`towers_a1_t17_`, `value_move_divergence_t17_` und der Bericht aus Abschnitt 5.

Danach geht es in dieser Reihenfolge weiter, ohne Rueckfrage:

1. **Arena t17 und K8a (Abschnitte 4 und 4b) mit dem jetzigen Git-Stand** (`0946d3cb` bis hoechstens `128f8a61`),
   Bericht geschrieben. Erst wenn das fertig ist, weiter mit Schritt 2.
2. **Git-Stand auf `01c7e0b5` anheben.** Wie beim letzten Mal: `git fetch` aus der Freigabe der Hauptmaschine (nur
   lesen), dann gezielt vorspulen, kein `git pull`:

   ```
   git merge --ff-only 01c7e0b5
   git rev-parse --short HEAD
   ```

   Erwartet: `01c7e0b`. Die lokal geaenderten Dateien (`evaluations/arena_trends.csv`,
   `models/entity_g2_generation.recipe.json`, `tools/checkpoint_val_eval.py`) bleiben stehen; keine davon aendert
   sich bis `01c7e0b5`, der Fast-Forward geht ohne Konflikt. Scheitert er: nichts zuruecksetzen, nichts stashen,
   Meldung woertlich festhalten, anhalten. **Wheel NICHT neu bauen**, auch wenn `git log -1 -- engine/src` danach
   einen neueren Engine-Commit zeigt (es bleibt `f93cfbe`).
3. **`tools/chains/entity_g2_stage2_stage3_remote.md`** aus der Freigabe der Hauptmaschine lesen und abarbeiten
   (Stufe 2, Stufe 3, Arenen t15 / t16).
4. **`tools/chains/entity_g2_b07_remote.md`** aus der Freigabe lesen und abarbeiten (g2-b07, nur Training).

Danach STOPP. Kein weiterer Arm ohne neue Anweisung der Hauptsitzung.
