# Arbeitsanweisung: g5-Erzeugung auf der zweiten Maschine

Quelle: `evaluations/PREREG_entity_g5_plan.md` par.2, par.3, par.5; bei Widerspruch gilt die Prereg. Verbindung und Platzhalter HAUPTMASCHINE / ZWEITMASCHINE:
`docs/additional_machine.md` Abschnitt 0. **Abschnitt 3 (Erzeugung) startet nur auf ausdrueckliches Wort des Nutzers;** Abschnitt 2 (Probe) braucht es nicht.

## 1. Vorbereitung

1. Git-Stand: den Commit mit dieser Anweisung vorspulen (`git merge --ff-only <commit>`, vorher `git status --short` lesen). Bricht es ab: nichts zuruecksetzen,
   melden.
2. Netze, Wheel und Referenz-Partien aus der Freigabe holen:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models models alphazero_g4-b20s1_moments_leafeu.onnx alphazero_g4-b20s2_moments_leafeu.onnx /Z
   robocopy \\HAUPTMASCHINE\mosaic-AI\data\wheel_g5 data\wheel_g5 /Z
   robocopy \\HAUPTMASCHINE\mosaic-AI\data\probe_g5_chunk data\probe_g5_chunk_main /Z
   Get-FileHash models\alphazero_g4-b20s*_moments_leafeu.onnx, data\wheel_g5\*.whl
   ```

   Soll sha256: s1 `0c95c805bcb4563d8fd2338b257b0d7f2857b9f084b9e5a4674eca2f4156e734`, s2 `22f4482dce74739e3500ef9dd4d0627b23d4211f3e8502b394a1d30d1ce2377c`,
   Wheel `7b27e43b5f0a22826c6e74fd84e6ed5aabfbdc66fce43ae4d9e0744a0d2e2feb`.
3. Wheel installieren (Python 3.14; laeuft gerade etwas mit dem alten Wheel, erst dessen Ende abwarten):

   ```
   python -m pip install --force-reinstall --no-deps data\wheel_g5\mosaic_rust-2.0.0-cp314-cp314-win_amd64.whl
   ```

4. Keine `MOSAIC_*`-Variablen in der Shell, keine andere Last, mindestens 100 GB frei.

## 2. Probe-Chunks und Vergleich mit der Hauptmaschine (Pflicht)

Drei Klassen zu 50 Partien, mit der Thread-Zahl der spaeteren Erzeugung:

```
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g5_generation.ps1 -Classes "probe-s1-policy,probe-s1-dice,probe-s1-early4" -Name probe -Threads 16
```

Danach je Klasse der Vergleich Partie fuer Partie:

```
python -X utf8 -u tools/probes/selfplay_bitcheck.py --a-dir data/probe_g5_chunk_main --a-prefix g4-b20s1-policy-probe --b-dir data/probe_g5_chunk --b-prefix g4-b20s1-policy-probe --out evaluations/artifacts/g5_bitcheck_policy.json
python -X utf8 -u tools/probes/selfplay_bitcheck.py --a-dir data/probe_g5_chunk_main --a-prefix g4-b20s1-dice-v2-r1-probe --b-dir data/probe_g5_chunk --b-prefix g4-b20s1-dice-v2-r1-probe --out evaluations/artifacts/g5_bitcheck_dice.json
python -X utf8 -u tools/probes/selfplay_bitcheck.py --a-dir data/probe_g5_chunk_main --a-prefix g4-b20s1-early4-probe --b-dir data/probe_g5_chunk --b-prefix g4-b20s1-early4-probe --out evaluations/artifacts/g5_bitcheck_early4.json
```

Alle drei `gleich: true`: weiter. Sonst nicht erzeugen, Artefakte melden.

## 3. Erzeugung (nur auf Wort des Nutzers)

Aufteilung nach Klassen, damit beide Maschinen aehnlich lange laufen (HERLEITUNG, vor dem Start mit den Zahlen aus Abschnitt 2 nachrechnen):

| Maschine | Klassen | Partien | Dauer |
| --- | --- | --- | --- |
| Hauptmaschine | `s1-policy`, `s1-dice`, `s1-early4` | 25.000 | vor dem Start aus dem Probelauf der Karte rechnen (`PREREG_gpu_selfplay_collector.md` par.10) |
| zweite Maschine | `s2-policy`, `s2-dice`, `s2-early4` | 25.000 | rund 27 h (HERLEITUNG, Plan par.3) |

```
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g5_generation.ps1 -Classes "s2-policy,s2-dice,s2-early4" -Name second -Threads 16 -DryRun
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g5_generation.ps1 -Classes "s2-policy,s2-dice,s2-early4" -Name second -Threads 16
```

Im Terminal starten, nicht als Hintergrundaufgabe einer Claude-Sitzung. Der Trockenlauf muss ohne `WARNUNG` durchgehen. Stand: `logs\g5_generation_second.status`.

**Abbruch:** nicht neu starten, sondern fortsetzen: angebrochene Klasse zuerst nennen, dahinter die noch offenen, dazu
`-ResumeGames <Rest> -ResumeSeed <Seed>`. Den Seed nennt `python selfplay_seed_log.py <version> --data-dir data` (Protokoll `data/seedlog_<version>.jsonl`);
nicht aus der Zahl der Dateien rechnen, die Kette bricht bei einem anderen Wert ab. Im Zweifel anhalten, melden.

## 4. Abgabe

Erwartet: `g4-b20s2-policy` 1.800 Dateien, `g4-b20s2-dice-v2-r1` 200, `g4-b20s2-early4` 500. `s1-early4` NICHT auf der zweiten Maschine: der Probelauf der Grafikkarte spielt den
ersten Teil dieser Klasse auf der Hauptmaschine, ein zweiter Start ab demselben Seed gaebe doppelte Partien.

```
Get-ChildItem data\selfplay_g4-b20s*.pkl | Get-FileHash | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv data\hashes_g5_second.csv -NoTypeInformation
```

Bericht: Dateizahlen, `laufzeit` je Manifest, die drei Vergleichsergebnisse, jede Abweichung. Die Hauptmaschine holt selbst ab. Nichts committen, nichts loeschen.
