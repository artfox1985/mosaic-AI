# Arbeitsanweisung: g4-b05 (4 Schichten) gegen den Champion g4-b20 (zweite Maschine)

Quelle: `evaluations/PREREG_entity_g4_experiment_plan.md` par.12w; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md`
Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Kein Commit, kein Push, `player_profiles.json` nicht anfassen. Bei jeder Abweichung:
anhalten, nichts reparieren, melden.

## 1. Umfang und Reihenfolge

Zwei Arenen zu 400 Partien, nur CPU, kein Training. Aufwand rund 2 Stunden (HERLEITUNG aus rund 3.400 s je Arena mit 10 Threads auf dieser Maschine
und dem tieferen Netz auf einer Seite); neben einem Training laenger.

**Erst starten, wenn g4-b21 fertig ist** (beide `logs/g4_b21_*.status` je Seed, Training und Arena, beginnen mit `fertig`), auch der `git merge` kommt erst danach.
Danach darf g4-b22 (`tools/chains/entity_g4_b22_remote.md`) gleichzeitig starten: das Training nutzt die Grafikkarte, und die Arenen von g4-b22 warten von
selbst, bis diese hier fertig sind. Laeuft schon eine Arena von g4-b22, diese erst zu Ende laufen lassen.

## 2. Vorbereitung

1. **Git-Stand:** `git status --short` lesen; `evaluations/arena_trends.csv` darf lokal geaendert sein und bleibt so. Dann

   ```
   git fetch \\HAUPTMASCHINE\mosaic-AI main
   git merge --ff-only FETCH_HEAD
   ```

2. **Netze holen**, 4 Dateien, je per sha256 geprueft:

   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part fetch -FileTable data/g4_b05_champion_remote_transfer.sha256 -Source \\HAUPTMASCHINE\mosaic-AI
   ```

   Soll: letzte Zeile `=== 4 Dateien, ... Abweichung 0`.
3. **Wheel**, nicht neu bauen:

   ```
   python -c "import json,mosaic_rust as m;print(m.version(), json.loads(m.engine_config_json())['contract_hash'])"
   ```

   Soll: `2.0.0 a1741081e1b02a96`.

## 3. Probelauf

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell b05ch -Seed 1 -Threads 10 -DryRun
```

Erwartet: eine Zeile `DRY-RUN Tag t176`, `--name-a g4-b05s1-env00 --name-b g4-b20s1-env00`, `--seed 20261520`, kein `FEHLER`.

## 4. Start

Ein Terminal, aus dem Klon, ohne Pipe und ohne Umleitung; der zweite Befehl startet nach dem ersten:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell b05ch -Seed 1 -Threads 10
```

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell b05ch -Seed 2 -Threads 10 -WaitFor logs/g4_b05ch_arena_s1.status
```

**In den ersten Zeilen pruefen:** `nativer Pfad aktiv` erscheint fuer beide Netze, einmal mit `Bloecke=4`, einmal mit `Bloecke=2`. Sonst anhalten, melden.

Status: `logs/g4_b05ch_arena_s<N>.status`. Nach einem Abbruch liegt der Zwischenstand als `*.partial.json` neben dem Ziel; dann denselben Befehl mit
`-Resume` starten und es im Bericht vermerken.

## 5. Ruecktransport

Die Hauptmaschine holt selbst ab. Erst die Pruefsummen:

```
Get-FileHash evaluations\artifacts\g4_b05ch_* | Select-Object Hash, Path | Export-Csv evaluations\artifacts\hashes_g4_b05ch.csv -NoTypeInformation
```

Als LETZTES den Bericht `evaluations\artifacts\report_g4_b05ch.md` schreiben: je Seed Siege, Wanduhr, Threads, Nebenlast oder Akkubetrieb, jede Abweichung.
