# Arbeitsanweisung: Entdeckungs-Messung auf der zweiten Maschine

Quelle: `evaluations/PREREG_route_discovery.md`; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md`
Abschnitt 0, Weg A (Freigabe, Platzhalter HAUPTMASCHINE). Reine CPU-Sonde: keine GPU, keine Partie-Erzeugung, kein Commit,
kein Push. Vier Laeufe nacheinander; beim Tempo vom 2026-12-25 (16 Prozesse) rund 45 h (HERLEITUNG), deshalb zuerst Abschnitt 1a.

## 1. Vorbedingungen (bei jeder Abweichung: anhalten, melden)

1. **Git-Stand:** `git status --short` lesen, dann aus der Freigabe der Hauptmaschine auf den Commit vorspulen, der diese
   Anweisung enthaelt: `git fetch \\HAUPTMASCHINE\mosaic-AI main`, danach `git merge --ff-only FETCH_HEAD`. Nichts zuruecksetzen,
   nichts stashen.
2. **Wheel 2.0.0**, dasselbe wie bei der Weg-C-Neuerzeugung, nicht neu bauen:

   ```
   python -c "import json,mosaic_rust as m;print(m.version(), json.loads(m.engine_config_json())['contract_hash'], hasattr(m,'net_glance_states_json_batch'))"
   ```

   Soll: `2.0.0 a1741081e1b02a96 True`.
3. **Netze und Eingabe-Partien** (57 Dateien, 67.964.749 Byte):

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models models alphazero_g4-b01s1_leafeu.onnx alphazero_g4-b01s2_leafeu.onnx /Z
   robocopy \\HAUPTMASCHINE\mosaic-AI\data data window_entity_g4_val.txt route_discovery_inputs.csv /Z
   Import-Csv data\route_discovery_inputs.csv | ForEach-Object { if (-not (Test-Path "data\$($_.Name)")) { Copy-Item "\\HAUPTMASCHINE\mosaic-AI\data\$($_.Name)" data } }
   Import-Csv data\route_discovery_inputs.csv | Where-Object { (Get-FileHash "data\$($_.Name)").Hash -ne $_.Hash }
   Get-FileHash models\alphazero_g4-b01s1_leafeu.onnx, models\alphazero_g4-b01s2_leafeu.onnx, data\route_discovery_inputs.csv
   ```

   Die vierte Zeile gibt NICHTS aus. Soll-Hashes: s1 `2f5db4cf74f745837b72f9789e90ab21ed016bbad5dc7837c225da90136b4b60`, s2
   `fd148dc073f8f22aa1b5e17fe9cfc142f8bf30f8a88c1cbf4a760e433efa417a`, Liste `68d383753393a70a556f14a686f6db0311b6d8432ced4726b6b96ed337adfda1`.
4. Keine `MOSAIC_*`-Variablen in der Shell, keine andere Last.

## 1a. Aenderung 2026-12-25, waehrend `move` schon laeuft

1. **Laufenden `move` anhalten** (Strg+C), auf den Commit vorspulen, der diesen Abschnitt enthaelt (Abschnitt 1 Nr. 1), dann fortsetzen.
   Die Rohzeilen bleiben gueltig, Auswahl und Rechnung von `move` sind unveraendert. Ohne diesen Stand kann `plan` abbrechen.
2. **Beste Prozesszahl suchen:** denselben `move`-Befehl nacheinander mit `--workers 4`, `6`, `8` und `10` je etwa 8 Minuten laufen lassen
   und mit Strg+C beenden. Verglichen wird "gespielt" je Minute, gezaehlt ab der ersten Fortschrittszeile. 16 Prozesse schafften rund
   2,2 je Minute. Nichts geht verloren, jeder Start setzt fort. Mit der schnellsten Zahl alle Laeufe fahren.
3. **Eingaben fuer `replay`** (150 Dateien, 164.032.988 Byte) nach `data\`:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\data data "selfplay_v35-b16-policy-s400-k12_*.pkl" route_discovery_replay_inputs.csv /Z
   Import-Csv data\route_discovery_replay_inputs.csv | Where-Object { (Get-FileHash "data\$($_.Name)").Hash -ne $_.Hash }
   (Get-ChildItem data -Filter selfplay_v35-b16-policy-s400-k12_*.pkl).Count
   Get-FileHash data\route_discovery_replay_inputs.csv
   ```

   Zeile 2 gibt NICHTS aus, Zeile 3 `150`, Zeile 4 `9cb793f83a5779587e4ac7d6dfcac069fae6e06e8f2de67f3b88961cc1cf18c9`. Eine andere Zahl aendert die Auswahl: anhalten, melden.

## 2. Laeufe

Im Terminal aus dem Klon, ohne Pipe, ohne Umleitung, nacheinander:

```
python -X utf8 -u tools/probes/route_discovery.py --mode move --positions 2000 --workers <n> --out evaluations/artifacts/route_discovery_move.json
python -X utf8 -u tools/probes/route_discovery.py --mode plan --positions 2000 --workers <n> --out evaluations/artifacts/route_discovery_plan.json
python -X utf8 -u tools/probes/route_chain_discovery.py --mode chain --positions 1000 --workers <n> --out evaluations/artifacts/route_discovery_chain.json
python -X utf8 -u tools/probes/route_chain_discovery.py --mode replay --positions 1500 --workers <n> --out evaluations/artifacts/route_discovery_replay.json
```

- `<n>` ist die schnellste Prozesszahl aus Abschnitt 1a; das Ergebnis haengt nicht davon ab. `replay` waehlt vor dem Start erst
  Runden aus (Zeilen `Auswahl ...`), das dauert einige Minuten.
- Beim Start muss `[entity_infer] nativer Pfad aktiv` erscheinen. Fortschritt etwa alle 20 s: `x/<Ziel> gespielt`.
- **Nach einem Abbruch** denselben Befehl noch einmal starten: er setzt an den Rohzeilen (`.rows.jsonl`) fort. Bei einem
  Python-Fehler nicht neu starten, sondern melden.

## 3. Rueckgabe

Bericht nach allen vier Laeufen als LETZTES nach `data\report_route_discovery.md` (Zeichen zum Abholen): je Lauf die letzte Ausgabezeile, `workers`, Abbrueche und
Abweichungen, dazu `Get-FileHash` der acht Dateien `evaluations\artifacts\route_discovery_*`. Ergebnisse nicht deuten: das Verdikt faellt
auf der Hauptmaschine.
