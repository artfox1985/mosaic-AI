# Arbeitsanweisung: Stellungs-Sonden auf der zweiten Maschine (Ausflug-Zugwahl, Basislinie)

Geschrieben am 2026-12-23 (Nutzer: *"die maschine ist wieder lokal da. schreib die anweisung"*). Quellen:
`evaluations/PREREG_excursion_move_choice.md` und `evaluations/PREREG_foreign_position_baseline.md`; bei Widerspruch
gelten die Preregs. Verbindung: `docs/additional_machine.md` Abschnitt 0, **Weg A** (Freigaben im Heimnetz,
Platzhalter HAUPTMASCHINE / ZWEITMASCHINE). Der Code kommt aus der Freigabe der Hauptmaschine, nicht ueber GitHub.

**Freigabe des Nutzers liegt vor** (2026-12-23: *"ja ist bestätigt und freigegeben"*). **Gestartet wird, sobald ein freies
Fenster auf dieser Maschine da ist:** nach dem Ende des Vergleichskorpus (`data/compare_g4_nost`), nicht
dazwischen (der ganze Korpus soll mit einem Wheel entstehen). Ueber das Fenster entscheidet die Sitzung, die die
g4-Kette fuehrt: hier laufen davor
Seed 2 der g4-Erzeugung (`tools/chains/entity_g4_generation_s2_remote.md`), die Thread-Skalierung (dort Abschnitt 6)
und der Vergleichskorpus (dort Abschnitt 7). Die Sonden laufen NICHT neben einem dieser Laeufe: ihre Laufzeit soll
hier exklusiv gemessen werden, weil sie auf der Hauptmaschine nur gebremst vorliegt.

## 1. Worum es geht

Zwei reine CPU-Sonden, keine GPU, kein Training, keine Partie-Erzeugung. Ergebnis ist je ein JSON-Artefakt.

| Lauf | Sonde | Umfang | Laufzeit auf der Hauptmaschine (GEBREMST, 4 Threads neben einer Arena) |
| --- | --- | --- | --- |
| A | `tools/probes/excursion_move_choice.py` | 1.000 Ausflug-Abzweigstellen, 5 Regeln je Stelle | Rauchtest 50 Stellen 619 s, also 12,4 s je Stelle |
| B | `tools/probes/foreign_position_baseline.py` | 7 Stufen zu je 2.000 Stellungen, 2 Netze | Rauchtest 210 Stellungen 594 s, also 2,8 s je Stellung |

Lineare Hochrechnung dieser gebremsten Werte (HERLEITUNG, keine Planungsgroesse): A rund 3,4 h, B rund 11 h. Hier
haengt die Dauer an den Kernen dieser Maschine; beide Sonden schreiben ihre Wanduhr ins Artefakt.

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer), aus der Freigabe der
   Hauptmaschine vorspulen: `git merge --ff-only <commit>`; vorher `git status --short` lesen. Bricht das Vorspulen an
   lokal geaenderten oder ungetrackten Dateien ab: nichts zuruecksetzen, nichts stashen, anhalten, melden.
2. **Wheel: dieselbe Datei wie auf der Hauptmaschine.** Sie enthaelt die beiden neuen Einstiege
   `apply_action_states_json_batch` und `net_glance_states_json_batch` (Engine-Stand `033b4753`). Nicht selbst bauen,
   sondern kopieren und installieren. **Erst nach dem Ende aller Laeufe der g4-Kette auf dieser Maschine** (Seed 2,
   Thread-Skalierung, Vergleichskorpus): die laufen auf dem dort installierten Wheel, und ein Tausch mitten darin
   aendert ihre Grundlage.

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\engine\target\wheels wheel_probes mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl /Z
   Get-FileHash wheel_probes\mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   python -m pip install --force-reinstall --no-deps wheel_probes\mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   python -c "import json,mosaic_rust as m;print(json.loads(m.engine_config_json())['contract_hash'], hasattr(m,'net_glance_states_json_batch'), hasattr(m,'apply_action_states_json_batch'))"
   ```

   Soll: 9.475.134 Byte, sha256 `b83369b946d9f9dbbd6c12fe4abb3c250767fedd7b0cf8f7c0ab2c10fde7e793`; die letzte Zeile
   muss `a1741081e1b02a96 True True` ausgeben. Das Wheel ist fuer Python 3.14 (cp314); laeuft dort eine andere
   Version: anhalten, melden. Liegt in `engine\target\wheels` der Hauptmaschine bis dahin eine andere Datei (anderer
   Hash): anhalten, melden, nicht installieren.
3. **Netze** (nicht im Repo), in den Ordner `models` des Klons:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models models alphazero_g3-b31s1_moments_leafeu.onnx alphazero_g2-b87s1_leafeu.onnx /Z
   Get-FileHash models\alphazero_g3-b31s1_moments_leafeu.onnx, models\alphazero_g2-b87s1_leafeu.onnx
   ```

   Soll: `alphazero_g3-b31s1_moments_leafeu.onnx` 9.643.274 Byte, sha256
   `8a26f44feb34d00a980b4b5987a1880f0609564c7b7fa580552e46f72ece477e`; `alphazero_g2-b87s1_leafeu.onnx` 9.721.415 Byte,
   sha256 `54315f08c63781dbde751bbc36382ec0718317a4a1cae07529d3f0d122c41783`. Die Specs
   (`models/g3-b31s1_st_onepass.spec.json`, `models/g3-b31s1_st.spec.json`, `models/g2-b90s1.spec.json`) kommen mit
   dem Commit.
4. **Eingabe-Partien in einen eigenen Ordner** `data\position_probes` (nicht nach `data\`: die Sonden lesen ganze
   Muster, fremde oder alte Dateien im selben Ordner wuerden mitgezogen). 2.804 Dateien, 3.072.457.711 Byte:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\data data\position_probes "selfplay_g3-b31s1-excursion_*.pkl" "selfplay_g3-b31s1-policy_*.pkl" "selfplay_g2-b90s1-*.pkl" "selfplay_g1-b58-g3-*.pkl" "selfplay_v35-b16-policy-s400-k12_*.pkl" position_probes_inputs.csv /Z
   Get-FileHash data\position_probes\position_probes_inputs.csv
   Import-Csv data\position_probes\position_probes_inputs.csv | Where-Object { (Get-FileHash (Join-Path data\position_probes $_.Name)).Hash -ne $_.Hash }
   (Get-ChildItem data\position_probes -Filter *.pkl).Count
   ```

   Soll: Hash der Liste `173dc58587ea6ab95e292b0b3e2dfae02654c23dcdcebe1fcde29af70eed0691`, die dritte Zeile gibt
   NICHTS aus, die vierte `2804`. Sonst: anhalten, melden.
5. **Keine `MOSAIC_*`-Variablen in der Shell** (die Sonden brechen sonst ab; `MOSAIC_ENTITY_NATIVE` setzen sie
   selbst), **keine andere Last** auf der Maschine.

## 3. Lauf A: Ausflug-Zugwahl

Im Terminal (nicht als Hintergrundaufgabe einer Claude-Sitzung), aus dem Klon, ohne Pipe, ohne Umleitung:

```
python -X utf8 -u tools/probes/excursion_move_choice.py --data-dir data/position_probes --threads 0 --out evaluations/artifacts/excursion_move_choice_remote.json
```

Beim Start muss die Zeile `[entity_infer] nativer Pfad aktiv: ...` erscheinen; fehlt sie: anhalten, melden. Die
Sonde zeigt ihren Fortschritt je Block (`[Referenz] x/y`). Der Endstand steht in der letzten Zeile
(`fertig: ... Stellen, ... s`). Bricht sie ab: nicht neu starten, Ausgabe melden.

## 4. Lauf B: Basislinie

Erst nach Lauf A, gleiche Bedingungen:

```
python -X utf8 -u tools/probes/foreign_position_baseline.py --data-dir data/position_probes --threads 0 --out evaluations/artifacts/foreign_position_baseline_remote.json
```

Die Sonde liest die Stufen F0 (g3-b31s1-policy), F1 (g2-b90s1), F2 (g1-b58-g3), F3 (Tessa, ueber die Bruecke mit
nachgetragenen Knoten-Schaltern), F0B, P1 und P3, je 2.000 Stellungen, und fragt beide Netze. Sie schreibt KEIN
Verdikt; die Leseregel par.6 (bestaetigt 2026-12-23) wertet die Hauptmaschine aus.

## 5. Ruecktransport und Bericht

Auf dieser Maschine die Hashliste schreiben:

```
Get-FileHash evaluations\artifacts\excursion_move_choice_remote.json, evaluations\artifacts\foreign_position_baseline_remote.json | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv evaluations\artifacts\hashes_position_probes_remote.csv -NoTypeInformation
```

Die Hauptmaschine holt selbst ab (Schreibzugriff von hier gibt es nicht) und vergleicht:

```
robocopy \\ZWEITMASCHINE\mosaic-AI\evaluations\artifacts evaluations\artifacts excursion_move_choice_remote.json foreign_position_baseline_remote.json hashes_position_probes_remote.csv /Z
Import-Csv evaluations\artifacts\hashes_position_probes_remote.csv | Where-Object { (Get-FileHash (Join-Path evaluations\artifacts $_.Name)).Hash -ne $_.Hash }
```

Die zweite Zeile muss leer bleiben. Bericht: Startzeile `[entity_infer] ...`, Prozessor und Kernzahl, Netzbetrieb
oder Akku, je Lauf die letzte Zeile und der Block `laufzeit` aus dem Artefakt, jede Abweichung aus Abschnitt 2.
Nichts committen, nichts pushen, `player_profiles.json` nicht anfassen. Ausgewertet und registriert wird auf der
Hauptmaschine.
