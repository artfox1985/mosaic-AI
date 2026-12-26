# Arbeitsanweisung: g4-b19 mit halber und voller Huelle gegen die eingefrorene Tessa (zweite Maschine)

Quelle: `evaluations/PREREG_entity_g4_experiment_plan.md` par.12n; bei Widerspruch gilt die Prereg. Verbindung:
`docs/additional_machine.md` Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Reine CPU-Arbeit, keine GPU, kein Commit, kein Push.

## 1. Umfang

Vier Laeufe nacheinander zu je 400 Partien, die Kette haelt die Reihenfolge ein: t146 und t147 (halbe Huelle, g4-b19s1 und s2), dann t148
und t149 (volle Huelle). Dieselbe Bauform dauerte hier am 2026-12-24 je Lauf 5.118 bis 5.599 s mit 16 Prozessen, zusammen also rund 6 h
(HERLEITUNG). Wird die Maschine frueher gebraucht: t146 und t147 zaehlen auch allein.

## 2. Vorbereitung (bei jeder Abweichung: anhalten, melden)

1. **Git-Stand.** Lokal geaendert ist `tools/probes/route_chain_discovery.py` (die Zaehler-Korrektur der Entdeckungs-Messung). Dieselbe
   Korrektur steht jetzt im Stand der Hauptmaschine, die lokale Fassung wuerde das Vorspulen aber blockieren. Erst als Datei sichern, dann
   NUR diese eine Datei zuruecknehmen:

   ```
   git status --short
   git diff --output=logs/route_chain_discovery_local.patch -- tools/probes/route_chain_discovery.py
   git checkout -- tools/probes/route_chain_discovery.py
   git fetch \\HAUPTMASCHINE\mosaic-AI main
   git merge --ff-only FETCH_HEAD
   ```

   Vor der dritten Zeile pruefen, dass die Sicherung nicht leer ist und nur die Zeilen um `placed` enthaelt. `evaluations/arena_trends.csv`
   ist ebenfalls lokal geaendert und bleibt, wie sie ist. Nichts anderes zuruecksetzen, nichts stashen.
2. **Netze:**

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models models alphazero_g4-b19s1_leafeu.onnx alphazero_g4-b19s2_leafeu.onnx /Z
   Get-FileHash models\alphazero_g4-b19s1_leafeu.onnx, models\alphazero_g4-b19s2_leafeu.onnx
   ```

   Soll (sha256): s1 `7e291346899be1e9ffffcd40775a8ebbb669ef1d9e61510ea7a82680d6ef60f8`, s2
   `c76a017482e985eafd8ae745493b019d58875e246fcc4ef25104284d23ce4c45`.
3. **Eingefrorene Tessa** samt eigener Umgebung liegt seit dem 2026-12-24 hier (`models\frozen_champions\v35-b16`). Pruefen:

   ```
   Get-FileHash models\frozen_champions\v35-b16\model.onnx
   Test-Path models\frozen_champions\v35-b16\venv\Scripts\python.exe
   ```

   Soll: `68f2e058511c7ffd75806bd2fa646f87c4d43699e3372378dcb569fa39e2b018` und `True`. Fehlt etwas: Abschnitt 2 Nr. 3 und 4 in
   `entity_g4_frozen_tessa_remote.md`.
4. **Normale Umgebung**, Wheel nicht neu bauen:

   ```
   python -c "import json,mosaic_rust as m;print(m.version(), json.loads(m.engine_config_json())['contract_hash'], hasattr(m,'net_glance_states_json_batch'))"
   ```

   Soll: `2.0.0 a1741081e1b02a96 True`.
5. Keine `MOSAIC_*`-Variablen in der Shell, keine andere Last, Netzbetrieb, Ruhezustand aus.

## 3. Start

Im Terminal, aus dem Klon, ohne Pipe, ohne Umleitung:

```
pwsh -NoProfile -File tools/chains/entity_g4_frozen_tessa.ps1 -Set envelope -Smoke
pwsh -NoProfile -File tools/chains/entity_g4_frozen_tessa.ps1 -Set envelope -Workers 16
```

Die erste Zeile spielt 2 Partien und muss zeigen: "Golden-Selbsttest gruen: 10 Sonden, 0 Abweichungen", "externe Platzierung/Startsetzung:
AN" und "[entity_infer] nativer Pfad aktiv". Die Warnung zu `--force-cross-era` ist erwartet. Fehlt eine der drei Zeilen: anhalten,
melden. Ausgaenge des Rauchtests zaehlen nicht. Status: `logs/entity_g4_frozen_tessa_envelope.status`.

**Abbruch:** denselben Befehl noch einmal starten; fertige Laeufe werden uebersprungen, ein angebrochener beginnt neu.

## 4. Ruecktransport

```
Get-FileHash evaluations\artifacts\g4_frozen_tessa_t14*.json | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv evaluations\artifacts\hashes_g4_frozen_tessa_envelope.csv -NoTypeInformation
```

Danach als LETZTES den Bericht `evaluations\artifacts\report_g4_frozen_tessa_envelope.md`: Laufzeit je Lauf, Prozesszahl, Nebenlast oder
Akkubetrieb, jede Abweichung. Die Hauptmaschine holt selbst ab und wertet aus. `player_profiles.json` nicht anfassen.
