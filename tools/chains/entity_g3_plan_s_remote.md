# Arbeitsanweisung: g3 Plan S Seed 2 auf der zweiten Maschine

Vom Koordinator am 2026-12-13 geschrieben (Nutzer: *"ja mach das"* auf die Frage, die Anweisung fuer Plan S Seed 2
zu schreiben). **Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist
`evaluations/PREREG_entity_g3_experiment_plan.md` (par.5 Plan S, par.6 Leseregeln, par.8 Nr. 8, Fahrplan par.10.3
Phase 2: Hauptmaschine Seed 1, zweite Maschine Seed 2); bei Widerspruch gilt die Prereg.

Regeln wie in den frueheren Anweisungen: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne
Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Sieben gepaarte Arenen auf dem Erzeuger g2-b87s2: Seite A der gestauchte Erzeuger g2-b90s2, Seite B je eine Spec
g2-b94s2 bis g2-b100s2 (S2 bis S8, Tags t27 bis t33, Arena-Seed 20261342, 200 Paare fest). Die Kette
`tools/chains/entity_g3_plan_s.ps1` ist dieselbe, die auf der Hauptmaschine Seed 1 spielt (Tabelle der Laeufe im
Kopf des Skripts). Vorher der Tree-Reuse-Smoke (5 Paare), wie auf der Hauptmaschine.

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer). Vorspulen nur per
   `git merge --ff-only <commit>` aus der Freigabe; vorher `git status --short` lesen und mit dem Ergebnis melden.
   Kette und alle Specs (`models/g2-b90s2.spec.json`, `models/g2-b94s2.spec.json` bis `models/g2-b100s2.spec.json`)
   kommen ueber Git.
2. **Kein Wheel-Bau.**
3. **Dateien aus der Freigabe kopieren, Pruefsummen vergleichen:** `data/g3_plan_s_s2_remote_transfer.sha256`
   (2 Zeilen, Format `sha256 *pfad`): `models/alphazero_g2-b87s2_leafp.onnx` und die `.ref.txt` dazu. Abweichung:
   anhalten.
4. **Liegt schon drueben (pruefen):** `models/alphazero_g2-b87s2_leafeu.onnx`. Fehlt es: melden.
5. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1
   selbst). Wichtig, weil die Spec von Seite A die Felder `single_pass_other_val` und `tree_reuse` nicht traegt und
   dann die Umgebung gilt.
6. **Ein CPU-Auftrag zur Zeit:** Plan S und die Tor-Arenen g3-b01 (`tools/chains/entity_g3_b01_gate_remote.md`)
   laufen NACHEINANDER, nie gleichzeitig (die Kette bricht ab, wenn eine andere Arena laeuft). Neben einem Training
   (g3-b05, g3-b07) ist Plan S erlaubt; die Laufzeiten gelten dann als GEBREMST.

## 3. Befehle

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_s.ps1 -Seed 2 -Smoke
```

Pruefen und melden: im Artefakt `evaluations/artifacts/smoke_plan_s_reuse_g2-b97s2_s20261342.json` steht in jeder
der 10 Partien eine Zeile `[tree_reuse]`, und nur die Seite g2-b97s2 hat `searches` > 0. Auf der Hauptmaschine
(Seed 1): 10/10, Treffer 451 von 695 Suchen. Weicht das ab: anhalten.

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_s.ps1 -Seed 2
```

Status: `logs/g3_plan_s_s2.status`. Im Log muss bei S2, S4, S6, S8 auf Seite B `blatt=P` stehen, bei S3, S5, S7
`blatt=Eu` (Zeile `[entity_infer] nativer Pfad aktiv`). Fertige Artefakte ueberspringt die Kette beim Neustart.

## 4. Was zurueckgemeldet wird

- Je Lauf: Ergebniszeile (Siege A:B, gepaarte Differenz), `laufzeit` aus dem Artefakt (GEBREMST ja/nein).
- Die Artefakte `evaluations/artifacts/plan_s_t27_*` bis `plan_s_t33_*` (je Arena plus `_rounds`, `_columns`,
  `_plate_points`) und das Smoke-Artefakt bleiben im Klon; der Koordinator kopiert sie aus der Freigabe.
- Ausgewertet wird auf der Hauptmaschine nach par.6 (Haupteffekte ueber beide Seeds, Block-Ebene).
