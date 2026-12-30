# Arbeitsanweisung: Gegenprobe zum Zufallsknoten der Bonusplaettchen (zweite Maschine)

Quelle: `evaluations/PREREG_bonus_chip_chance_node.md`. Frage: Verliert der Zufallsknoten, weil die Suche je Ausgang zu flach wird, oder steckt ein Baufehler dahinter? Verbindung:
`docs/additional_machine.md` Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Kein Commit, kein Push, kein Wheel-Bau, `player_profiles.json` nicht anfassen. Bei jeder Abweichung: anhalten,
nichts reparieren, melden. Das Ergebnis wird dort NICHT gedeutet.

## 1. Umfang

Keine Arena: 120 Stellungen, je mit und ohne Zufallsknoten, mit normaler und achtfacher Suche. Nur Prozessor. Netze und Wheel liegen von der Arena t182 / t183 schon im Klon, es wird nichts
Neues uebertragen. Wie lange es dort dauert, ist nicht gemessen; der Lauf zeigt seinen Fortschritt.

## 2. Vorbereitung (PowerShell, im Klon)

```
git fetch \\HAUPTMASCHINE\mosaic-AI main
git merge --ff-only FETCH_HEAD
Get-FileHash data/remote_chip_chance/mosaic_rust-2.0.1-cp314-cp314-win_amd64.whl, models/alphazero_g4-b20s2_leafeu.onnx | Format-List Hash, Path
```

Soll: Wheel `C23C577B8FE903E4...`, Netz `64BC8C7A143DB1BD...`. Der entpackte Ordner `data/remote_chip_chance/site` ist derselbe wie bei der Arena.

## 3. Start

Frisches Terminal, ohne Pipe und ohne Umleitung. `--workers` nach `docs/additional_machine.md` Abschnitt 0a, bei der Arena waren es 14.

```
$env:MOSAIC_ENTITY_NATIVE = "1"; $env:PYTHONPATH = (Resolve-Path data/remote_chip_chance/site).Path
python -X utf8 -c "import mosaic_rust; print(mosaic_rust.__file__)"
python -X utf8 -u tools/probes/chip_chance_bias_probe.py --games 16 --positions 120 --seeds 6 --deep-seeds 2 --workers 14 --out evaluations/artifacts/chip_chance_bias_probe.json
```

Die zweite Zeile muss auf `data\remote_chip_chance\site` zeigen. Zuerst kommt eine Weile nur `Stellungen, ... brauchbar`, danach alle 100 Suchen eine Zeile, am Ende die Zeilen `x1` und `x8`.
Der Lauf hat keinen Zwischenstand: nach einem Abbruch beginnt er von vorn. Laptop: am Netzteil, Standby und Ruhezustand aus.

## 4. Ruecktransport

Die Hauptmaschine holt selbst ab: `evaluations\artifacts\chip_chance_bias_probe.json`, danach als LETZTES der Bericht `evaluations\artifacts\report_g4_chip_bias.md` mit Pruefsumme der
JSON-Datei, Prozessen, Wanduhr, Nebenlast und jeder Abweichung. Keine Deutung.
