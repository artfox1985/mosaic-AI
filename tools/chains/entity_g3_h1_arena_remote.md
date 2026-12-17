# Arbeitsanweisung: Arm H1 (mehr Suche im Drafting) auf der zweiten Maschine

**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle: `evaluations/PREREG_entity_net_tiling.md`
par.4i-h-5, Abschnitt "Die drei Hebel schon in g3" (Nutzer 2026-12-17: *"das schauen wir uns in dieser generation
bereits an. nicht erst spaeter"*). Kette: `tools/chains/entity_g3_b20_arena.ps1` mit `-ST -DoubleSims`. Verbindung und
Regeln wie in `tools/chains/entity_g3_b20_arena_remote.md`: die Freigabe der HAUPTMASCHINE wird NUR gelesen, gerechnet
und geschrieben wird im lokalen Arbeitsordner der ZWEITMASCHINE; `player_profiles.json` nie anfassen; kein Commit; kein
`git pull`. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch und jeder
Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Dieselbe Arena wie t91/t92 (g3-b20sN mit ST gegen g3-b18sN, 200 Paare fester Laenge, Block 5, nativ, zwei Paesse roh,
GLEICHE Arena-Seeds), nur sucht Seite B mit doppeltem Budget. Weil die Spec die Drafting-Sims der Runden 1-4 absolut je
Knotenart festlegt (`node_kind_net_sims` hat Vorrang vor `--sims`, `engine/src/net_mcts/sim_budget.rs`
`round_adjusted_base_sims`), verdoppelt die Kette in der Spec-Kopie von Seite B `node_kind_net_sims` (main 565 -> 1130,
rotation 64 -> 128, moon_order 96 -> 192, stack_sub 200 -> 400, slot_only 400 -> 800) und `r5_net_sims` (400 -> 800) und
setzt `--sims-a 400 --sims-b 800`. Seite A bleibt unveraendert.

| Lauf | Befehl | Tag | Arena-Seed | Status-Datei |
| --- | --- | --- | --- | --- |
| H1 Seed 1 | `-Seed 1 -ST -DoubleSims` | t95 | 20261433 (wie t91) | `logs/g3_b20st2x_arena_s1.status` |
| H1 Seed 2 | `-Seed 2 -ST -DoubleSims` | t96 | 20261434 (wie t92) | `logs/g3_b20st2x_arena_s2.status` |

Tags t95/t96 am 2026-12-17 im Arbeitsbaum, in `evaluations/artifacts`, `logs` und der Git-Historie unter `tools/` frei
(gegrept).

## 2. Vorbedingungen

1. **Stand holen** (kein `git pull`): im Klon `git status --short` lesen und melden, dann den Commit, der DIESE Anweisung
   enthaelt (Hash nennt der Nutzer), aus der Freigabe holen und nur vorspulen: `git merge --ff-only <commit>`. Danach:

   ```
   Select-String -Path tools/chains/entity_g3_b20_arena.ps1 -Pattern "DoubleSims" -Quiet
   ```

   Gefordert: `True`. Sonst anhalten und melden.

   **Verweigert `git merge --ff-only`** (zum Beispiel, weil lokale Aenderungen im Klon eine Datei des Commit-Bereichs
   beruehren, etwa `tools/probes/arena_round_breakdown.py`): anhalten und melden. Lokale Aenderungen NICHT verwerfen,
   nicht stashen, nicht zuruecksetzen.
2. **Engine geaendert, Wheel neu bauen (ERWARTETER Fall):** `git diff --stat <Stand vor dem Vorspulen> HEAD -- engine`
   lesen. Nach letztem Stand des Klons (Commit `cc0871d`) ist seither `engine/` geaendert (unter anderem `b80fb60c`,
   `net_mcts.rs` in Untermodule zerlegt); die Ausgabe ist also NICHT leer, und das ist kein Fehler. Dann Wheel neu bauen
   und Anker-Drift wiederholen wie in `entity_g3_b20_arena_remote.md` Abschnitt 2, Schritte 2 und 3; ROT = anhalten und
   melden. Kosten: Anker-Drift rund 23 s (`docs/measured_runtimes.md`, auf der HAUPTMASCHINE gemessen), dazu der Build
   (`maturin build --release`, auf dieser Maschine ungemessen, Minuten). Nur wenn die Ausgabe wider Erwarten leer ist,
   bleibt das Wheel der Laeufe t89-t92.
3. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1 selbst).
4. **Ein CPU-Auftrag zur Zeit:** nicht neben DAgger-Erzeugung oder einer anderen Arena.

## 3. Dateien, Pruefsummen

Keine neuen Netze: die Laeufe benutzen dieselben vier ONNX und vier Specs wie t89-t92, die nach diesen Laeufen schon im
Arbeitsordner liegen. Pruefsummen und Pruefbefehl stehen in `entity_g3_b20_arena_remote.md` Abschnitt 3 (berechnet auf
der HAUPTMASCHINE am 2026-12-16); vor dem Start dort vergleichen, Abweichung = anhalten.

## 4. Laeufe

Erst je Seed ein Trockenlauf (schreibt nichts), Befehlszeile lesen: `--sims-a 400 --sims-b 800` und Tag t95 bzw. t96
muessen darin stehen.

```
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 1 -ST -DoubleSims -DryRun
```

Dann je Lauf ein eigener Terminal-Tab, NACHEINANDER, ohne Pipe, ohne Umleitung, mit Waechter auf die Status-Datei:

```
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 1 -ST -DoubleSims
```

```
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 2 -ST -DoubleSims
```

Nach dem Start von Seed 1 die Spec-Kopie `evaluations/artifacts/g3_b20st2x_specs/p2_g3-b20s1.spec.json` oeffnen und
melden: `node_kind_net_sims` und `r5_net_sims` muessen die doppelten Werte aus Abschnitt 1 tragen,
`tiling_leaf_enumeration` 1.

## 5. Rueckweg

Die Artefakte bleiben auf der ZWEITMASCHINE; die HAUPTMASCHINE liest sie ueber die Freigabe (nur Lesen). Je Lauf
(`<N>` Seed, `<tag>`/`<seed>` aus Abschnitt 1):

- `evaluations/artifacts/g3_b20st2x_<tag>_p2_g3-b20s<N>_vs_g3-b18s<N>_s<seed>_fixed200.json` (enthaelt `laufzeit`)
- `evaluations/artifacts/g3_b20st2x_<tag>_p2_g3-b20s<N>_s<seed>_rounds.json`, `_columns.json`, `_plate_points.json`,
  `_chips.json`
- Spec-Kopien `evaluations/artifacts/g3_b20st2x_specs/` und Status-Datei `logs/g3_b20st2x_arena_s<N>.status`

Vorher schreibt die ZWEITMASCHINE eine Pruefsummenliste aller dieser Dateien in den Arbeitsordner:

```
Get-FileHash evaluations/artifacts/g3_b20st2x_* , evaluations/artifacts/g3_b20st2x_specs/* | ForEach-Object { "$($_.Hash.ToLower())  $((Resolve-Path -Relative $_.Path))" } | Set-Content evaluations/artifacts/g3_b20st2x.sha256
```

Die HAUPTMASCHINE vergleicht nach dem Kopieren gegen diese Liste. Zurueckzumelden je Lauf: Ergebniszeile, `laufzeit`,
GEBREMST ja/nein.

## 6. Leseregel (festgelegt vor dem Lauf, Auswertung auf der HAUPTMASCHINE)

Gepaart je Block gegen t91/t92 (gleiche Arena-Seeds, gleiche Seite A): je Block Margin(H1) minus Margin(ST@400), Mittel
und SE ueber die gepoolten 80 Bloecke beider Seeds. Mindestens +2,0 Punkte je Partie und z >= 2 = das Suchbudget ist ein
Hebel; darunter traegt das Budget allein nicht. Der gepoolte Wert -5,23 von t91/t92 dient nur als Bezug, nicht als
Gegenwert ohne Paarung.

## 7. Laufzeit (HERLEITUNG, keine Messung)

t91/t92 brauchten auf dieser Maschine 2.614 / 2.580 s (6,53 / 6,45 s je Partie, 16 Threads). Seite B sucht doppelt, Seite
A gleich: grob das 1,5-fache, also rund 4.000 s je Seed, beide Seeds rund 2,2 h. Gemessen wird im Lauf (`laufzeit`).
