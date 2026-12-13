# Arbeitsanweisung: g3 Plan-T-Arenen Trainings-Seed 2 auf der zweiten Maschine

Vom Koordinator am 2026-12-13 geschrieben. **Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist
`evaluations/PREREG_entity_g3_experiment_plan.md` (par.3 "Arena je Lauf", par.6 Leseregeln, par.10.3 Phase 3/4: je
Maschine ein Trainings-Seed, hier Seed 2; par.12); bei
Widerspruch gilt die Prereg. (par.12 enthaelt den Plan-S-Befund zum Einpass; welche Pass-Einstellung die Plan-T-Arenen spielen, ist NICHT entschieden, siehe Abschnitt 3.) Bauform wie `tools/chains/entity_g3_plan_s_remote.md`.

Regeln wie dort: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben wird im lokalen Klon;
`player_profiles.json` nie anfassen; kein Commit. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit
Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Je Zelle g3-b01 bis g3-b08 zwei Arenen (Arena-Seeds 20261353 und 20261354, je 200 Paare fester Laenge @400, Block 5):
Seite A = Erzeuger g2-b87s2, Seite B = g3-bXXs2, beide Seiten mit derselben Pass-Einstellung (`-Passes`), nativ. Tags der Zellen
(Seed 2): b01 t42, b02 t43, b03 t44, b04 t45, b05 t46, b06 t47, b07 t48, b08 t49. Die Kette
`tools/chains/entity_g3_plan_t_arena.ps1` ist dieselbe, die auf der Hauptmaschine Seed 1 spielt (Tabelle im Kopf des
Skripts). Je Arena entstehen drei Begleitartefakte (`_rounds`, `_columns`, `_plate_points`).

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer). Vorspulen nur per
   `git merge --ff-only <commit>` aus der Freigabe; vorher `git status --short` lesen und mit dem Ergebnis melden.
   Kette und Specs (`models/g3-b01s2.spec.json` bis `g3-b08s2.spec.json`, `models/g2-b87s2.spec.json`) kommen ueber
   Git; b06 und b08 sind fertig trainiert (alle acht Zellen liegen drueben).
2. **Kein Wheel-Bau.**
3. **Dateien aus der Freigabe kopieren, Pruefsummen vergleichen:** `data/g3_plan_t_arena_s2_remote_transfer.sha256`
   (6 Zeilen, Format `sha256 *pfad`): ONNX und `.ref.txt` von `g3-b01s2`, `g3-b02s2`, `g3-b04s2` (diese drei wurden
   auf der Hauptmaschine trainiert; b01s2 liegt seit der Tor-Arena schon drueben, trotzdem pruefen). Abweichung:
   anhalten.
4. **Liegt drueben (pruefen, nicht kopieren):** `models/alphazero_g2-b87s2_leafeu.onnx` (Seite A) und die selbst
   trainierten `models/alphazero_g3-bXXs2_leafeu.onnx` samt `models/g3-bXXs2.spec.json` fuer b03, b05, b06, b07, b08.
   Fehlt eine Datei einer angeforderten Zelle, bricht die Kette mit Code 2 ab; dann `-Cells` auf die vorhandenen
   Zellen einschraenken. Die Pruefsummen der drueben trainierten ONNX meldet
   die zweite Maschine zurueck (der Koordinator hat keine Vergleichswerte).
5. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1
   selbst). Die Pass-Einstellung kommt nicht aus der Umgebung, sondern aus `-Passes` (Abschnitt 3).
6. **Ein CPU-Auftrag zur Zeit:** die Kette bricht ab, wenn eine andere Arena laeuft. Neben einem GPU-Training ist die
   Kette erlaubt; die Laufzeiten gelten dann als GEBREMST und werden so gemeldet.

## 3. Pass-Einstellung (WIRD VOM NUTZER FESTGELEGT)

`-Passes 1|2` ist Pflichtparameter ohne Default: 1 = Einpass, 2 = zwei Paesse, fuer BEIDE Seiten gleich. Die Kette
schreibt je Seite eine Spec-Variante `evaluations/artifacts/plan_t_specs/p<Passes>_<name>.spec.json` (Kopie der
Spec plus Feld `single_pass_other_val` 1 bzw. 0); die Pass-Einstellung steht in den Artefaktnamen (`_p1_`, `_p2_`).
**Entschieden 2026-12-13 (Nutzer): P = 2, zwei Paesse.** Gestartet wird trotzdem erst auf sein Wort, auch der Smoke.
Im Folgenden steht `<P>` fuer diesen Wert (2).

## 4. Befehle

Smoke zuerst (5 Paare, Zelle b01, Arena-Seed 20261353):

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t_arena.ps1 -Seed 2 -Passes <P> -Cells b01 -Smoke
```

Pruefen und melden: Artefakt `evaluations/artifacts/smoke_plan_t_p<P>_g3-b01s2_vs_g2-b87s2_s20261353.json` entsteht,
`done_pairs` 5, im Log beide Seiten `[entity_infer] nativer Pfad aktiv` mit `blatt=Eu`, im Artefakt `spec_a` und
`spec_b` zeigen auf die Varianten `p<P>_...` (Feld `single_pass_other_val` 1 bei P = 1, 0 bei P = 2). Weicht etwas ab: anhalten. Danach die Hauptlaeufe, je nach Stand der
Zellen:

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t_arena.ps1 -Seed 2 -Passes <P>
```

(ohne `-Cells` = alle acht Zellen). Status: `logs/g3_plan_t_arena_s2.status`.
Fertige Artefakte ueberspringt die Kette beim Neustart (Wiederanlauf nach Abbruch: derselbe Befehl).

## 5. Was zurueckgemeldet wird

- Je Arena: Ergebniszeile (Siege A:B, gepaarte Differenz), `laufzeit` aus dem Artefakt (GEBREMST ja/nein).
- Die Artefakte `evaluations/artifacts/plan_t_t42_p<P>_*` bis `plan_t_t49_p<P>_*` (je Arena plus `_rounds`, `_columns`,
  `_plate_points`) und das Smoke-Artefakt bleiben im Klon; der Koordinator kopiert sie aus der Freigabe.
- Ausgewertet wird auf der Hauptmaschine nach par.6 (Haupteffekte ueber beide Seeds, Block-Ebene).
