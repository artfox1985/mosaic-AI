# Arbeitsanweisung: Legen durchrechnen (ST) mit gegen ohne, Netz g4-b20 (zweite Maschine)

Quelle: `evaluations/PREREG_tiling_leaf_g4.md`; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md` Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Kein Commit, kein Push, kein
Wheel-Bau, nichts loeschen, `player_profiles.json` nicht anfassen. Bei jeder Abweichung: anhalten, nichts reparieren, melden. Das Ergebnis wird dort NICHT gedeutet.

## 1. Umfang

Nur Prozessor: zwei Arenen zu je 400 Partien nacheinander. Dauer, HERLEITUNG aus t182 / t183 (rund 3.200 s je Arena): zusammen etwa zwei Stunden. Laptop: am Netzteil, Standby und Ruhezustand aus.
Netze und Wheel liegen dort schon; geholt wird nur der Stand des Repos.

## 2. Erst den laufenden Tiefen-Test zu Ende bringen

Solange `logs/g4_chipdepth_arena_s2.status` nicht mit `fertig` beginnt: nichts holen, nichts starten. Danach zuerst Pruefsummen und Bericht des Tiefen-Tests schreiben (`entity_g4_chip_depth_remote.md` Abschnitt 6).
Endet er mit `FEHLER`: melden, diesen Auftrag trotzdem ausfuehren.

## 3. Vorbereitung (PowerShell, im Klon)

```
git fetch \\HAUPTMASCHINE\mosaic-AI main
git merge --ff-only FETCH_HEAD
Get-FileHash data/remote_chip_depth/mosaic_rust-2.0.1-cp314-cp314-win_amd64.whl, models/alphazero_g4-b20s1_leafeu.onnx, models/alphazero_g4-b20s2_leafeu.onnx | Select-Object Hash, Path
```

Soll, Anfang der Pruefsummen: Wheel `E0443033A66E8265`, Netz Seed 1 `D86DFF12D4FA034A`, Netz Seed 2 `64BC8C7A143DB1BD`. Der Vergleichslauf mit diesem Wheel ist dort schon bestanden (`data/remote_chip_depth/check.json`)
und wird nicht wiederholt.

## 4. Arenen

Frisches Terminal ohne `MOSAIC_*`-Variablen, ohne Pipe und ohne Umleitung, beide Zeilen nacheinander:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell st -Seed 1 -Threads 14 -EngineDir data/remote_chip_depth/site
powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_cell_arena.ps1 -Cell st -Seed 2 -Threads 14 -EngineDir data/remote_chip_depth/site
```

In den ersten Zeilen pruefen: `Engine:` zeigt auf `data\remote_chip_depth\site`, Namen `g4-b20s1-st1 gegen g4-b20s1-env00`, Tag t198. Nach einer Unterbrechung denselben Befehl mit `-Resume` starten.

## 5. Ruecktransport

Die Hauptmaschine holt selbst ab. Erst die Pruefsummen, dann als LETZTES den Bericht `evaluations\artifacts\report_g4_st.md`: Pruefsummen aus Abschnitt 3, Wanduhr je Arena, Fortsetzungen, Nebenlast, jede
Abweichung; dazu die sechs Standard-Kennzahlen je Seite. Keine Deutung.

```
Get-FileHash evaluations\artifacts\g4_st_t19*.json | Select-Object Hash, Path | Export-Csv evaluations\artifacts\hashes_g4_st.csv -NoTypeInformation
```
