# Arbeitsanweisung: Policy-Klasse mit umgebautem Weg C (zweite Maschine)

Geschrieben am 2026-12-24 (Nutzer: *"Ja, so erzeugen"*, *"Ja, nur Neuziehen"*, *"Ja, neue Seeds"*). Quelle:
`evaluations/PREREG_entity_g4_experiment_plan.md` par.12e; bei Widerspruch gilt die Prereg. Verbindung:
`docs/additional_machine.md` Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Reine CPU-Arbeit, keine GPU.

## 1. Umfang

14.400 Partien des Erzeugers g3-b31s1 (Suchform S ohne ST), Basis-Seed 20420000, Ausgabe `data\compare_g4_nost_redraw`.
Wie die Klasse `policy` des Vergleichskorpus, Unterschiede sind `MOSAIC_DEVIATE_MIN_LEGAL` 3 und eigene Seeds; beides
steht im Rezept `models/entity_g4_redraw_generation.recipe.json`, nichts davon wird von Hand gesetzt. Dauer rund 12 h (HERLEITUNG aus
2,99 s je Partie, Lauf 3 des Vergleichskorpus auf dieser Maschine mit 16 Threads).

## 2. Vorbereitung

1. **Die Tessa-Arenen muessen fertig sein:** `logs\entity_g4_frozen_tessa.status` beginnt mit `fertig` und der Bericht
   `evaluations\artifacts\report_g4_frozen_tessa.md` liegt. Erst danach das Wheel tauschen, denn t132 bis t135 gehoeren
   zum alten Wheel.
2. **Git-Stand:** `git status --short` lesen, dann `git fetch \\HAUPTMASCHINE\mosaic-AI main` und
   `git merge --ff-only FETCH_HEAD`. Bricht das Vorspulen an lokalen Aenderungen ab: nichts zuruecksetzen, nichts
   stashen, anhalten, melden.
3. **Neues Wheel 2.0.0**, kopieren statt selbst bauen:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\engine\target\wheels wheel_g4 mosaic_rust-2.0.0-cp314-cp314-win_amd64.whl /Z
   Get-FileHash wheel_g4\mosaic_rust-2.0.0-cp314-cp314-win_amd64.whl
   python -m pip install --force-reinstall --no-deps wheel_g4\mosaic_rust-2.0.0-cp314-cp314-win_amd64.whl
   python -c "import json,mosaic_rust as m;d=json.loads(m.engine_config_json());print(d['contract_hash'], d['deviate_min_legal'])"
   ```

   Soll: 9.463.160 Byte, sha256 `87eb02096b339c030b2bf7318473d5d8f0c7d1bfe7cc38ee705b96d7f2399911`; die letzte Zeile gibt
   `a1741081e1b02a96 0`. Sonst: anhalten, melden.
4. **Netz:** `models\alphazero_g3-b31s1_moments_leafeu.onnx` liegt noch von den Arenen; `Get-FileHash` gibt
   `8a26f44feb34d00a980b4b5987a1880f0609564c7b7fa580552e46f72ece477e`.
5. Keine `MOSAIC_*`-Variablen in der Shell, keine andere Last, Netzbetrieb, mindestens 100 GB frei.

## 3. Start

Im Terminal (nicht als Hintergrundaufgabe einer Claude-Sitzung), aus dem Klon, ohne Pipe, ohne Umleitung:

```
pwsh -NoProfile -File tools/chains/entity_g4_redraw_generation.ps1 -Threads 16 -DryRun
pwsh -NoProfile -File tools/chains/entity_g4_redraw_generation.ps1 -Threads 16
```

Der Trockenlauf muss ohne `WARNUNG` durchgehen. Beim Start muss `[entity_infer] nativer Pfad aktiv` erscheinen; fehlt die
Zeile: anhalten, melden. `-Threads` und `-Chunk` darf der Koordinator dieser Maschine anpassen
(`docs/additional_machine.md` Abschnitt 0a). Beide Werte gehoeren in
den Bericht. Status: `logs\g4_redraw_generation.status`.

**Abbruch:** nicht neu starten, sondern den Rest nachziehen:
`pwsh -NoProfile -File tools/chains/entity_g4_redraw_generation.ps1 -Threads 16 -ResumeGames <Rest> -ResumeSeed <20420000 + Zahl der fertigen Chunks>`
(5 Dateien je Chunk zu 50 Partien). Im Zweifel: anhalten, melden.

**Fertig** ist der Lauf, wenn die Statusdatei `fertig` traegt; erwartet sind 1.440 Dateien
`selfplay_g3-b31s1-policy-nost-redraw_*.pkl`. Eine andere Zahl oder eine Zeile "nur x/y Partien komplett": melden.

## 4. Ruecktransport

```
Get-FileHash data\compare_g4_nost_redraw\selfplay_*.pkl | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv data\compare_g4_nost_redraw\hashes_g4_redraw.csv -NoTypeInformation
```

Danach als LETZTES den Bericht `data\report_g4_redraw.md`: Dateizahl, `laufzeit`-Block des Manifests, Threads, Chunk,
Nebenlast oder Akkubetrieb, Fortsetzungen, jede Abweichung. Die Hauptmaschine holt selbst ab und wertet aus. Nichts
committen, nichts pushen, `player_profiles.json` nicht anfassen.
