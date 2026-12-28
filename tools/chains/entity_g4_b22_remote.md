# Arbeitsanweisung: g4-b22, Bootstrap-Ziel im Hauptkopf (zweite Maschine)

Quelle: `evaluations/PREREG_entity_g4_experiment_plan.md` par.12v; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md`
Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Kein Commit, kein Push, `player_profiles.json` nicht anfassen. Bei jeder Abweichung:
anhalten, nichts reparieren, melden. **Erst starten, wenn g4-b21 fertig ist** (beide `logs/g4_b21_*.status` beginnen mit `fertig`, Bericht
geschrieben); auch der `git merge` unten kommt erst danach.

## 1. Umfang

Zwei Trainings (Zelle g4-b22, 2 Seeds, Grafikkarte) und zwei Arenen zu 400 Partien gegen g4-b19 (CPU). Beide Teile laufen nebeneinander, jede
Arena wartet auf ihr Training. Gemessen an g4-b10 bis g4-b13 auf dieser Maschine: Training 4.848 bis 7.948 s, Arena rund 3.400 s je Seed (10 Threads);
daraus zusammen rund 3,6 bis 5,4 Stunden (HERLEITUNG).

## 2. Vorbereitung

1. **Git-Stand:** `git status --short` lesen; `evaluations/arena_trends.csv` darf lokal geaendert sein und bleibt so. Dann

   ```
   git fetch \\HAUPTMASCHINE\mosaic-AI main
   git merge --ff-only FETCH_HEAD
   ```

2. **Dateien:** die meisten Eingaben liegen vom Sweep noch dort; der Befehl prueft 5.218 Dateien per sha256 und holt nur, was fehlt
   (neu: `models/alphazero_g4-b19s1.pth`, `..s2.pth` als Lehrer, `S_envelope00.spec.json`):

   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part fetch -FileTable data/g4_b22_remote_transfer.sha256 -Source \\HAUPTMASCHINE\mosaic-AI
   ```

   Soll: letzte Zeile `Abweichung 0`.
3. **Wheel**, nicht neu bauen:

   ```
   python -c "import json,mosaic_rust as m;print(m.version(), json.loads(m.engine_config_json())['contract_hash'])"
   ```

   Soll: `2.0.0 a1741081e1b02a96`.
4. `python -c "import torch;print(torch.__version__, torch.cuda.is_available())"` muss `True` zeigen; die Version in den Bericht.
5. Keine `MOSAIC_*`-Variablen in der Shell, keine andere Last, Netzbetrieb, Ruhezustand aus.

## 3. Trockenlauf

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part train -Only b22 -DryRun
```

Erwartet: zweimal g4-b22 mit `Cache fehlt: False`; die Rumpf-Zeile endet auf `--margin-form-teacher g4-b19s1` bzw. `g4-b19s2`. Keine Zeile mit
`WARNUNG` oder `FEHLER`, keine andere Zelle.

## 4. Start

Zwei Terminals, aus dem Klon, ohne Pipe, ohne Umleitung:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part train -Only b22
```

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part arena -Only b22 -Threads 10
```

10 Threads wie im Sweep; eine andere Zahl steht dann im Bericht.

**Vor der ersten Epoche von g4-b22s1 pruefen:** der Cache-Schluessel `f7f09a74f516` wird bestaetigt, 9.880.549 Zustaende, und die Zeile
`Lehrer g4-b19s1 (Ausgang round_blocks), Quelle 'next_round', mu 0` erscheint mit einem Anteil Zeilen mit Quelle um 0,83. Fehlt sie: anhalten, melden.
Die Meldung `ONNX-Export uebersprungen` am Ende des Rumpfs ist erwartet; exportiert wird nach den Rundenbloecken. Bricht der Lauf mit
Speichermangel ab: anhalten, nichts verkleinern.

Status: `logs/g4_b22_s<N>_train.status` und `logs/g4_b22_arena_s<N>.status`. **Nach einem Abbruch** nicht einfach neu starten: die Kette
verweigert vorhandene Zieldateien. Stand melden.

## 5. Ruecktransport

Die Hauptmaschine holt selbst ab. Erst die Pruefsummen:

```
Get-FileHash models\*g4-b22s*, evaluations\artifacts\*g4*b22* | Select-Object Hash, Path | Export-Csv evaluations\artifacts\hashes_g4_b22.csv -NoTypeInformation
```

Als LETZTES den Bericht `evaluations\artifacts\report_g4_b22.md` schreiben: je Seed Wanduhr von Training und Arena, gewaehlte Epoche,
Paritaet bestanden ja/nein, Threads, Torch-Version, Nebenlast oder Akkubetrieb, jede Abweichung.
