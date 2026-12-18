# Arbeitsanweisung: Arm H2 (ST auch in Runde 5), Seed 2 (t103) auf der zweiten Maschine

**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt** (Nutzer 2026-12-18: *"ja, t103 auf die zweitmaschine"*).
Quelle: `evaluations/PREREG_entity_net_tiling.md` par.4i-h-5, Hebel 2 (Bau, Kosten, Arena). Kette:
`tools/chains/entity_g3_b20_arena.ps1` mit `-ST -R5`. Verbindung und Regeln wie in
`tools/chains/entity_g3_b20_arena_remote.md`: die Freigabe der HAUPTMASCHINE wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Arbeitsordner der ZWEITMASCHINE; `player_profiles.json` nie anfassen; kein Commit; kein `git pull`. Alle
Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts
reparieren, Log melden.

## 1. Worum es geht

Dieselbe Arena wie t91/t92 (g3-b20sN mit ST gegen g3-b18sN, 200 Paare fester Laenge, Block 5, nativ, zwei Paesse roh,
GLEICHE Arena-Seeds, beide Seiten @400), nur traegt die Spec-Kopie von Seite B zusaetzlich `tiling_leaf_round5` 1: ST
bewertet auch die Blaetter in Runde 5 (Abschluss mit dem hoechsten eigenen Endstand, Netzwert darauf). Seite A bleibt
unveraendert. Seed 1 (t102) laeuft auf der HAUPTMASCHINE; hier NUR Seed 2.

| Lauf | Befehl | Tag | Arena-Seed | Status-Datei |
| --- | --- | --- | --- | --- |
| H2 Seed 2 | `-Seed 2 -ST -R5` | t103 | 20261434 (wie t92) | `logs/g3_b20str5_arena_s2.status` |

Tags t102/t103 am 2026-12-18 im Arbeitsbaum, in allen Zweigen, `evaluations/artifacts` und `logs` frei (gegrept).

## 2. Vorbedingungen

1. **Stand holen** (kein `git pull`): im Klon `git status --short` lesen und melden, dann den Commit, der DIESE Anweisung
   enthaelt (Hash nennt der Nutzer), aus der Freigabe holen und nur vorspulen: `git merge --ff-only <commit>`. Danach:

   ```
   Select-String -Path tools/chains/entity_g3_b20_arena.ps1 -Pattern "tiling_leaf_round5" -Quiet
   ```

   Gefordert: `True`. Sonst anhalten und melden. **Verweigert `git merge --ff-only`:** anhalten und melden; lokale
   Aenderungen NICHT verwerfen, nicht stashen, nicht zuruecksetzen.
2. **Engine geaendert, Wheel neu bauen (ERWARTETER Fall):** seit H1/H3 sind S3 (`28125d79`) und H2 (`2c65626d`) in
   `engine/` dazugekommen; `git diff --stat <Stand vor dem Vorspulen> HEAD -- engine` ist also NICHT leer. Wheel neu
   bauen und Anker-Drift wiederholen wie in `entity_g3_b20_arena_remote.md` Abschnitt 2, Schritte 2 und 3; ROT = anhalten
   und melden. Auf der HAUPTMASCHINE ist dasselbe Wheel geprueft: Anker hv4 Drift und Konservierung GRUEN, je 1.763
   Schritte; ST ohne R5-Knopf spielt dort Feld fuer Feld wie vorher. Ohne neues Wheel lehnt die Engine die Spec ab
   (unbekanntes Feld `tiling_leaf_round5`).
3. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1 selbst).
4. **Ein CPU-Auftrag zur Zeit:** nicht neben einer anderen Arena oder Erzeugung.

## 3. Dateien, Pruefsummen

Keine neuen Netze: dieselben ONNX und Specs wie t89-t92 (`alphazero_g3-b18s2_leafeu.onnx`, `alphazero_g3-b20s2_leafeu.onnx`,
`g3-b18s2.spec.json`, `g3-b20s2.spec.json`), die nach diesen Laeufen schon im Arbeitsordner liegen. Pruefsummen und
Pruefbefehl in `entity_g3_b20_arena_remote.md` Abschnitt 3; vor dem Start vergleichen, Abweichung = anhalten.

## 4. Lauf

Erst ein Trockenlauf (schreibt nichts); in der Befehlszeile muessen Tag t103, `--seed 20261434`, `--sims 400` und das
Spec-Verzeichnis `g3_b20str5_specs` stehen:

```
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 2 -ST -R5 -DryRun
```

Dann im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter auf die Status-Datei:

```
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 2 -ST -R5
```

Nach dem Start die Spec-Kopie `evaluations/artifacts/g3_b20str5_specs/p2_g3-b20s2.spec.json` oeffnen und melden:
`tiling_leaf_enumeration` 1 und `tiling_leaf_round5` 1, `single_pass_other_val` 0.

## 5. Rueckweg

Die Artefakte bleiben auf der ZWEITMASCHINE; die HAUPTMASCHINE liest sie ueber die Freigabe (nur Lesen):

- `evaluations/artifacts/g3_b20str5_t103_p2_g3-b20s2_vs_g3-b18s2_s20261434_fixed200.json` (enthaelt `laufzeit`)
- `evaluations/artifacts/g3_b20str5_t103_p2_g3-b20s2_s20261434_rounds.json`, `_columns.json`, `_plate_points.json`,
  `_chips.json`
- Spec-Kopien `evaluations/artifacts/g3_b20str5_specs/` und Status-Datei `logs/g3_b20str5_arena_s2.status`

Vorher eine Pruefsummenliste aller dieser Dateien in den Arbeitsordner schreiben:

```
Get-FileHash evaluations/artifacts/g3_b20str5_* , evaluations/artifacts/g3_b20str5_specs/* | ForEach-Object { "$($_.Hash.ToLower())  $((Resolve-Path -Relative $_.Path))" } | Set-Content evaluations/artifacts/g3_b20str5_t103.sha256
```

Zurueckzumelden: Ergebniszeile, `laufzeit`, GEBREMST ja/nein.

## 6. Leseregel (festgelegt vor dem Lauf, Auswertung auf der HAUPTMASCHINE)

Gepaart je Block gegen t91/t92 (gleiche Arena-Seeds, gleiche Seite A), zusammen mit t102: je Block Margin(H2) minus
Margin(ST@400), gepoolt 80 Bloecke. Mindestens +2,0 Punkte je Partie und z >= 2 = ST in Runde 5 ist ein Hebel.

## 7. Laufzeit (HERLEITUNG, keine Messung)

t92 brauchte auf dieser Maschine 2.580 s (6,45 s je Partie, 16 Threads); H2 kostet auf der HAUPTMASCHINE gemessen keinen
Aufschlag (Faktor 1,00, par.4i-h-5). Also rund 45 min plus Build.
