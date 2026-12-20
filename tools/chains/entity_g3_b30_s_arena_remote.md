# Arbeitsanweisung: Arena S am g3-b30, Seed 2 (t109) auf der zweiten Maschine

Vom Koordinator am 2026-12-20 geschrieben (Nutzer: "ja, t109 auf die zweitmaschine"). Quelle ist
`evaluations/PREREG_entity_net_tiling.md` par.4i-h-12; bei Widerspruch gilt die Prereg. Die Hauptmaschine spielt t108
(Seed 1) mit derselben Kette.

Regeln wie in den frueheren `_remote.md`: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit. Lauf im Terminal-Tab, ohne Pipe, ohne
Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

g3-b30s2 mit ST und S (Seite B, `two_pass_symmetric` 1) gegen g3-b30s2 mit ST (Seite A), dasselbe Netz auf beiden
Seiten, 200 Paare fester Laenge @400, c_puct 1,5, Block 5, Arena-Seed 20261434, Tag t109, nativ, `--board-calls
sequential`. Seite A = Spec von t105 plus `tiling_leaf_round5` 1 (H2); die Kette prueft das gegen
`evaluations/artifacts/g3_b30st_specs/p2_g3-b30s2.spec.json`. Danach vier Begleitartefakte (`_rounds`, `_columns`,
`_plate_points`, `_chips`).

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer). Vorspulen nur per
   `git merge --ff-only <commit>` aus der Freigabe; vorher `git status --short` lesen und mit dem Ergebnis melden.
   Kette `tools/chains/entity_g3_b30_s_arena.ps1` und `models/g3-b30s2.spec.json` kommen ueber Git.
2. **Kein Wheel-Bau.** Das installierte Wheel muss die Spec-Felder `tiling_leaf_round5` und `two_pass_symmetric`
   kennen. Ein aelteres Wheel lehnt ein unbekanntes Feld beim Laden der Spec ab ("unbekanntes Feld"); dann anhalten
   und melden, nicht bauen.
3. **Dateien aus der Freigabe kopieren, Pruefsummen vergleichen:** `data/g3_b30s_t109_remote_transfer.sha256`
   (3 Zeilen, Format `sha256 *pfad`): `models/alphazero_g3-b30s2_leafeu.onnx`, dessen `.ref.txt` und
   `evaluations/artifacts/g3_b30st_specs/p2_g3-b30s2.spec.json` (liegt unter `artifacts/`, also nicht in Git; liegt
   drueben vielleicht schon von t105, trotzdem pruefen). Abweichung: anhalten.
4. **Liegt drueben NICHT vorher:** `evaluations/artifacts/g3_b30s_t109_p2_g3-b30s2_S_vs_g3-b30s2_s20261434_fixed200.json`
   (sonst bricht die Kette mit "liegt schon" ab).
5. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1
   selbst).
6. **Ein CPU-Auftrag zur Zeit:** die Kette bricht ab, wenn eine andere Arena, Erzeugung oder ein Training laeuft.

## 3. Befehle

Trockenlauf (zeigt den Arena-Befehl, schreibt nichts):

```
pwsh -NoProfile -File tools/chains/entity_g3_b30_s_arena.ps1 -Seed 2 -DryRun
```

Dann der Lauf (Threads nach Kernzahl der Maschine; Hauptmaschine 14):

```
pwsh -NoProfile -File tools/chains/entity_g3_b30_s_arena.ps1 -Seed 2 -Threads <n>
```

Status: `logs/g3_b30s_arena_s2.status` ("laeuft ...", am Ende "fertig ... Tag t109 wanduhr_s ..."). Im Log muss beim
Start `[entity_infer] nativer Pfad aktiv` mit `flach=828` und `blatt=Eu` stehen.

## 4. Was zurueckgemeldet wird

- Die Statuszeile am Ende und die letzte Blockzeile der Arena.
- In die Freigabe (oder per Nutzer) die fuenf Artefakte unter `evaluations/artifacts/`:
  `g3_b30s_t109_p2_g3-b30s2_S_vs_g3-b30s2_s20261434_fixed200.json` und
  `g3_b30s_t109_p2_g3-b30s2_S_s20261434_{rounds,columns,plate_points,chips}.json`, dazu die beiden Seitenspecs
  `evaluations/artifacts/g3_b30s_specs/p2_g3-b30s2.spec.json` und `p2_g3-b30s2_S.spec.json`.
- Threads und Wanduhr (steht im Artefakt, `laufzeit`); lief daneben etwas anderes, als GEBREMST melden.
