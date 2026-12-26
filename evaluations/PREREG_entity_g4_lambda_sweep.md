<!-- STATUS: OFFEN | Frage: Welches Mischgewicht lambda zwischen Partieausgang und Suchwert im Wertziel traegt in g4, gleichmaessig oder je Runde verschieden? | Beleg: vier Punkte bestaetigt 2026-12-23 (par.2), Bezug seit 2026-12-25 g4-b19 mit Linien-Teilen (par.5), nichts gelaufen; Knopf gebaut. Offline in g2 wollten fruehe Runden weniger Ausgang als R5, in der Arena war kein gleichmaessiger Punkt unterscheidbar (par.1). -->
<!-- OFFEN: Trainings und Arenen der Zellen g4-b10 bis g4-b13 auf der zweiten Maschine fahren und auswerten (par.7) -->

# Lambda-Sweep g4, gleichmaessig und je Runde (registriert 2026-12-23, VOR den Laeufen)

## par.1 Anlass und Stand der Kenntnis

Nutzer 2026-12-23: *"wobei er eigentlich nicht in den faktorplan gehört. wir machen einen eigenen sweep. auch mit
rundenabhängigem lambda"*. lambda ist das Gewicht des Partieausgangs im Wertziel, 1 - lambda das des Suchwerts der Wurzel;
heute 0,3 in allen Runden (`models/entity_g3_train.recipe.json`, `value_target_lambda_by_round`).

- **Arena, gleichmaessig (g2):** kein Punkt aus 0,15 / 0,5 / 0,7 / 1,0 von 0,3 unterscheidbar; 0,15 gepoolt z -1,71
  (`PREREG_entity_g2_lambda_sweep.md` par.4).
- **Offline, je Runde (g2):** mehr Ausgang schadet in R2 (schwaecher in R1) mehr als in R5, 0,15 hilft in R2 mehr als in R5;
  0,001 bis 0,003 Brier nahe Epoche 2 bei einer Arena-Schwelle von rund 0,006 (`PREREG_entity_g3_window.md` par.11 B).
- **Neu gegenueber g2:** 52.000 statt 26.000 Partien, parametrischer Hauptkopf, staerkere Suche als Zielquelle. Ob das
  Optimum gewandert ist, ist nicht gemessen.

## par.2 Punkte (ENTSCHIEDEN, Nutzer 2026-12-23: *"ja passt so."*)

Zwei Achsen: frueh (R1/R2) und spaet (R4/R5), R3 bleibt 0,3. Mit g4-b01 ergibt das ein volles 2x2, dazu ein gleichmaessiger
Punkt am offenen Rand. Die Stufen 0,15 / 0,3 / 0,5 sind die gemessenen Punkte des g2-Sweeps.

| Zelle | R1 | R2 | R3 | R4 | R5 | Frage |
| --- | --- | --- | --- | --- | --- | --- |
| g4-b01 | 0,3 | 0,3 | 0,3 | 0,3 | 0,3 | Bezug, trainiert und abgenommen (`PREREG_entity_g4_experiment_plan.md` par.12a) |
| g4-b10 | 0,15 | 0,15 | 0,3 | 0,3 | 0,3 | frueh weniger Ausgang |
| g4-b11 | 0,3 | 0,3 | 0,3 | 0,5 | 0,5 | spaet mehr Ausgang |
| g4-b12 | 0,15 | 0,15 | 0,3 | 0,5 | 0,5 | beides |
| g4-b13 | 0,15 | 0,15 | 0,15 | 0,15 | 0,15 | gleichmaessig weniger |

Je 2 Seeds, 8 Trainings zusaetzlich. Fenster, Warmstart, Epochen und Kette wie g4-b01
(`PREREG_entity_g4_experiment_plan.md` par.12), einziger Unterschied `value_target_lambda_by_round`. lambda steht nicht im
Cache-Schluessel, alle Zellen lesen denselben Cache.

## par.3 Leseregel (vor dem Lauf)

Entscheidend ist die gepaarte Arena je Zelle gegen g4-b01: 200 Paare @400 je Seed, Blockgroesse 5, gepoolt 80 Bloecke, Margin
je Partie, dieselbe Spec beidseitig (Suchform S ohne ST). z >= 2 traegt, z <= -2 verliert, sonst "kein Unterschied
nachgewiesen", dann bleibt 0,3. Die Achsen werden zusaetzlich als Haupteffekte gelesen (Bericht). Vier Vergleiche gegen
einen Bezug: ein einzelnes z knapp ueber 2 ist kein sicherer Gewinn und wird vor der Uebernahme mit frischen Arena-Seeds
wiederholt. Bericht ohne Verdikt: Brier je Runde gegen den reinen Ausgang, `policy_val_loss`, die sechs Standard-Kennzahlen.

**Pflichtvermerk:** die Offline-Effekte liegen unter der Arena-Schwelle; "nicht unterscheidbar" ist der wahrscheinlichste
Ausgang und widerlegt den Hebel nicht.

## par.4 Reihenfolge

**Stand 2026-12-24:** g4-b02 gewinnt nicht nachweisbar (+0,89 Punkte je Partie, z +1,3, `PREREG_entity_g4_experiment_plan.md`
par.12b); der Sweep laeuft damit auf der Grundzelle g4-b01 mit 4 Epochen.

Nach g4-b01 und g4-b02. Gewinnt der Lernplan g4-b02, haengt das beste lambda moeglicherweise an der Epochenzahl; ob der Sweep
dann im neuen Rezept laeuft, wird vor seinem Start festgelegt.

## par.5 AENDERUNG 2026-12-25, VOR jedem Lauf: Bezug g4-b19 statt g4-b01

Nutzer 2026-12-25: Linien-Teile ins Grundrezept, *"ab dieser generation wo es bereits sinn macht"* (`PREREG_entity_g4_experiment_plan.md`
par.12g). Alle vier Zellen tragen darum die Linien-Teile, und ueberall, wo par.2 bis par.4 g4-b01 als Bezug nennen, gilt g4-b19: gleiche
lambda (0,3 in allen Runden), 4 Epochen, trainiert und abgenommen (`PREREG_entity_line_parts_value_head.md` par.10). Punkte und Leseregel
bleiben. Es kostet kein zusaetzliches Training.

**Grenze:** die Ziele der Linien-Teile sind erreichte Legepunkte und haengen nicht an lambda. Ein Teil des Wertlernens bleibt also in
allen Zellen gleich, der Effekt von lambda kann dadurch kleiner ausfallen als ohne Teile (HERLEITUNG, nicht gemessen).

## par.6 Ort: zweite Maschine (Nutzer 2026-12-26)

*"Lambda lassen wir auf der zweitmaschine laufen."* Start nach den Laeufen gegen die eingefrorene Tessa (t146 bis t149). Dort fehlen der
Fenster-Cache `data/.cache_g4_52k.h5` und `data/line_parts_g4_52k` (nachgesehen 2026-12-26); beide stehen auf der Hauptmaschine bereit. Gebaut wird erst
nach dem Training g4-b20, weil die Kette dieselben Skripte benutzt. **Berichtigt 2026-12-27:** Trainings auf 52.000 Partien liefen dort schon
(g3-b06 und g3-b08, 2026-12-13, Rumpf 2.789 bis 3.224 s, `docs/measured_runtimes.md`); das vorgesehene Kurztraining entfaellt.

**Grenze:** der Bezug g4-b19 ist auf der Hauptmaschine trainiert, die Zellen auf der zweiten. Ob beide bei gleichem Seed dasselbe Netz liefern,
ist nicht geprueft.

## par.7 Bau und Festlegung der Laeufe (2026-12-27, VOR dem ersten Lauf)

Rezeptklassen `b10` bis `b13` in `models/entity_g4_train_late.recipe.json` (Fenster, Cache, Linien-Teile und 4 Epochen wie g4-b19, einziger Unterschied
`value_target_lambda_by_round`), Ablauf `tools/chains/entity_g4_lambda_sweep.ps1`, Anweisung `tools/chains/entity_g4_lambda_sweep_remote.md`.

| Zelle | Tags (s1 / s2) | Arena-Seeds (s1 / s2) |
| --- | --- | --- |
| g4-b10 | t155 / t156 | 20261502 / 20261503 |
| g4-b11 | t157 / t158 | 20261504 / 20261505 |
| g4-b12 | t159 / t160 | 20261506 / 20261507 |
| g4-b13 | t161 / t162 | 20261508 / 20261509 |

Arenen wie alle Netz-gegen-Netz-Arenen dieser Generation: beide Seiten Suchform S ohne ST, volle Huelle, @400, 200 Paare je Seed, Block 5. Leseregel par.3 mit
Bezug g4-b19 (par.5). Die Blockstufen lesen lambda aus derselben Rezeptklasse
(`tools/probes/round_block_probe.py`, `prepare_margin_side_mix`), eine Zelle aendert also nicht nur den Rumpf.
