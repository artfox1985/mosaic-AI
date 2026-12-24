# Arbeitsanweisung: g4-b01 und g3-b31 gegen die eingefrorene Tessa (zweite Maschine)

Geschrieben am 2026-12-24 (Nutzer: *"hast du was für die zweitmaschine?"*). Quelle:
`evaluations/PREREG_entity_g4_experiment_plan.md` par.12d; bei Widerspruch gilt die Prereg. Verbindung:
`docs/additional_machine.md` Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Reine CPU-Arbeit, keine GPU.

## 1. Umfang

Vier Laeufe nacheinander zu je 400 Partien: g4-b01s1 (t132), g4-b01s2 (t133), g3-b31s1 (t134), g3-b31s2 (t135). Der
Vorlaeufer derselben Bauform (t107, g3-b30s2) dauerte auf dieser Maschine 4.790 s mit 16 Prozessen; vier Laeufe waeren
danach rund 5,3 h (HERLEITUNG, andere Netze und Specs). Bricht die Zeit ab: t132 und t133 zaehlen auch allein.

## 2. Vorbereitung

1. **Git-Stand:** `git status --short` lesen, dann aus der Freigabe der Hauptmaschine den Commit holen, der diese Datei
   enthaelt: `git fetch \\HAUPTMASCHINE\mosaic-AI main` und `git merge --ff-only FETCH_HEAD`. Bricht das Vorspulen an
   lokalen Aenderungen ab: nichts zuruecksetzen, nichts stashen, anhalten, melden.
2. **Netze**, in den Ordner `models`:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models models alphazero_g4-b01s1_leafeu.onnx alphazero_g4-b01s2_leafeu.onnx alphazero_g3-b31s1_moments_leafeu.onnx alphazero_g3-b31s2_moments_leafeu.onnx /Z
   Get-FileHash models\alphazero_g4-b01s1_leafeu.onnx, models\alphazero_g4-b01s2_leafeu.onnx, models\alphazero_g3-b31s1_moments_leafeu.onnx, models\alphazero_g3-b31s2_moments_leafeu.onnx
   ```

   Soll (sha256):
   - g4-b01s1 `2f5db4cf74f745837b72f9789e90ab21ed016bbad5dc7837c225da90136b4b60`
   - g4-b01s2 `fd148dc073f8f22aa1b5e17fe9cfc142f8bf30f8a88c1cbf4a760e433efa417a`
   - g3-b31s1 `8a26f44feb34d00a980b4b5987a1880f0609564c7b7fa580552e46f72ece477e`
   - g3-b31s2 `3a2d1cfe520302ff09ef6a250b0f0ec54653baf4390f061e0e7029f7e403984a`
3. **Eingefrorene Tessa:** Netz und Wheel liegen nicht im Repo.

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models\frozen_champions\v35-b16 models\frozen_champions\v35-b16 model.onnx mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl /Z
   Get-FileHash models\frozen_champions\v35-b16\model.onnx, models\frozen_champions\v35-b16\mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   ```

   Soll: `model.onnx` `68f2e058511c7ffd75806bd2fa646f87c4d43699e3372378dcb569fa39e2b018`, Wheel
   `cd8995bf71c6bb54b8c9e461e19b3093dafae9d49091543ca83ca15fc235db21`.
4. **Eigene Umgebung der Tessa** (nur ihr altes Wheel; NICHT in die normale Umgebung installieren). Fehlt der Ordner
   `models\frozen_champions\v35-b16\venv`:

   ```
   python -m venv models\frozen_champions\v35-b16\venv
   models\frozen_champions\v35-b16\venv\Scripts\python.exe -m pip install --no-index --no-deps models\frozen_champions\v35-b16\mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   ```
5. **Normale Umgebung:** das Wheel der Stellungs-Sonden bleibt installiert (sha256 `b83369b9...fde7e793`). Pruefung:
   `python -c "import json,mosaic_rust as m;print(json.loads(m.engine_config_json())['contract_hash'], hasattr(m,'net_glance_states_json_batch'))"`
   gibt `a1741081e1b02a96 True`. Sonst: anhalten, melden.
6. Keine `MOSAIC_*`-Variablen in der Shell, keine andere Last, Netzbetrieb.

## 3. Start

Im Terminal, aus dem Klon, ohne Pipe, ohne Umleitung:

```
pwsh -NoProfile -File tools/chains/entity_g4_frozen_tessa.ps1 -Smoke
pwsh -NoProfile -File tools/chains/entity_g4_frozen_tessa.ps1 -Workers 16
```

Die erste Zeile spielt 2 Partien und muss zeigen: "Golden-Selbsttest gruen: 10 Sonden, 0 Abweichungen", "externe
Platzierung/Startsetzung: AN" und "[entity_infer] nativer Pfad aktiv". Die Warnung zu `--force-cross-era` ist erwartet
(Tessa traegt einen aelteren Netzvertrag). Fehlt eine der drei Zeilen: anhalten, melden. Status:
`logs/entity_g4_frozen_tessa.status`.

**Abbruch:** denselben Befehl noch einmal starten; fertige Laeufe werden uebersprungen, ein angebrochener beginnt neu.

## 4. Ruecktransport

```
Get-FileHash evaluations\artifacts\g4_frozen_tessa_t13*.json | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv evaluations\artifacts\hashes_g4_frozen_tessa.csv -NoTypeInformation
```

Danach als LETZTES den Bericht `evaluations\artifacts\report_g4_frozen_tessa.md`: Siege und Laufzeit je Lauf (letzte
Zeile), Prozesszahl, Nebenlast oder Akkubetrieb, jede Abweichung. Die Hauptmaschine holt selbst ab und wertet aus.
Nichts committen, nichts pushen, `player_profiles.json` nicht anfassen.
