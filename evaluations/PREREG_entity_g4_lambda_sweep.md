<!-- STATUS: ENTSCHIEDEN | Frage: Welches Mischgewicht lambda zwischen Partieausgang und Suchwert im Wertziel traegt in g4, gleichmaessig oder je Runde verschieden? | Beleg: 0,3 bleibt in allen Runden; keiner der fuenf Punkte ist von 0,3 unterscheidbar (par.8), auch 0,7 in Runde 4 und 5 nicht: -0,20 Punkte je Partie, SE 0,61, z -0,3, 80 Bloecke (par.10). -->
<!-- OFFEN: keine -->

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

## par.8 ERGEBNIS (2026-12-27): kein Punkt traegt, 0,3 bleibt

Artefakte `evaluations/artifacts/g4_b1{0,1,2,3}_t155` bis `t162_*`, von der zweiten Maschine gelesen, SHA-256 aller 40 Dateien gleich der Quelle. Je Zelle 400
Paare = 800 Partien = 80 Bloecke; Margin in Punkten je Partie, Zelle minus g4-b19, SE ueber Bloecke.

| Zelle (R1/R2, R3, R4/R5) | Siege | Seed 1 (z) | Seed 2 (z) | gepoolt | SE | z |
| --- | --- | --- | --- | --- | --- | --- |
| g4-b10 (0,15 / 0,3 / 0,3) | 386:414 | +0,49 (+0,5) | -2,07 (-2,6) | -0,79 | 0,66 | -1,20 |
| g4-b11 (0,3 / 0,3 / 0,5) | 408:392 | +1,11 (+1,5) | -0,21 (-0,2) | +0,45 | 0,58 | +0,78 |
| g4-b12 (0,15 / 0,3 / 0,5) | 409:391 | +0,77 (+0,9) | +0,00 (0,0) | +0,38 | 0,61 | +0,63 |
| g4-b13 (0,15 ueberall) | 392:408 | +0,14 (+0,2) | -1,55 (-1,8) | -0,71 | 0,61 | -1,17 |

**Verdikt nach par.3: kein Unterschied nachgewiesen, 0,3 bleibt.** Haupteffekte (Bericht, 2x2 mit dem Bezug als 0): spaet 0,5 statt 0,3 +0,81 (SE 0,53,
z +1,5); frueh 0,15 statt 0,3 -0,43 (SE 0,53, z -0,8). Alles, was weniger Ausgang gibt, liegt der Richtung nach unten, spaet mehr nach oben.

**Trainingswerte** (`epoch_history`, Epoche 4, eigener Val-Split, Seed 1 / Seed 2): `policy_val_loss` in allen fuenf Zellen 1,0953 bis 1,0959 / 1,0958 bis
1,0962, Brier gegen den Ausgang 0,1771 bis 0,1772 / 0,1767 bis 0,1768. Offline ist lambda in diesem Bereich also nicht zu sehen. Der in par.3
genannte Brier je Runde ist NICHT ausgewertet.

**Sechs Kennzahlen** (Zelle minus Bezug): die Niveaus der Seiten liegen in jeder Arena dicht beieinander: volle Spalten 1,26 bis 1,34 gegen 1,25 bis
1,35, Spalten >= 4 2,36 bis 2,43 gegen 2,33 bis 2,44, volle Reihen 0,18 bis 0,24 gegen 0,19 bis 0,24, lange Reihen vollendet 2,96 bis 3,05 gegen 2,95 bis 3,03; eigene
Punkte 68,9 bis 71,6 gegen 68,5 bis 71,8. Strafleiste +0,20 / -0,13 / -0,24 / +0,33 (b10 bis b13, |z| hoechstens 1,2). Wertungsplatten zusammen +0,14 / -0,10 /
-0,29 / -0,60 (nur b13 mit z -2,3). Einzelne Kriterien ueber |z| 2 (b10 Mehrfarbige +0,63, b12 Eckplatten -0,56 und Spezialfelder +0,54, b13
Mehrfarbige -0,75) sind bei 32 Vergleichen ohne Korrektur Hinweise, kein Befund.

**Laufzeit** (zweite Maschine, 10 Threads): 3.314 bis 3.428 s je Arena, t162 2.159 s (Grund der kuerzeren Zeit nicht geprueft); Trainingsketten 4.848 bis 7.948 s.

**Offene Frage, Nutzer 2026-12-27:** *"es scheint so als machen wir noch einen run mit 0.7 in den späteren runden"*. Dafuer spricht die Richtung des spaeten
Haupteffekts und der groessere Kontrast; dagegen, dass 0,7 in g2 offline in jeder Runde schlechter war (`PREREG_entity_g2_lambda_sweep.md` par.3).

## par.9 Zusatzpunkt g4-b21: 0,7 in Runde 4 und 5 (registriert 2026-12-27, VOR dem Lauf, NACH par.8)

Nutzer 2026-12-27: *"Ja, vorbereiten"*. lambda je Runde `0.3,0.3,0.3,0.7,0.7`, sonst alles wie g4-b10 bis g4-b13 (Fenster, Cache, Linien-Teile, 4 Epochen,
Warmstart, zweite Maschine), Bezug g4-b19, 2 Seeds.

| Zelle | Tags (s1 / s2) | Arena-Seeds (s1 / s2) |
| --- | --- | --- |
| g4-b21 | t172 / t173 | 20261516 / 20261517 |

**Frage:** traegt ein groesserer Schritt in der Richtung, die in par.8 oben lag (spaet mehr Ausgang, Haupteffekt +0,81, z +1,5)? Der Punkt ist
nach Ansicht der Ergebnisse aus par.8 gewaehlt; entschieden wird darum NUR an den neuen Partien dieser Zelle, nicht gepoolt mit g4-b11 oder g4-b12.

**Leseregel (vor dem Lauf):** Margin je Partie, Zelle minus g4-b19, gepoolt 80 Bloecke.

- z >= 3: 0,7 in Runde 4 und 5 geht ins Trainingsrezept von g5.
- 2 <= z < 3: "knapp" (`PREREG_arena_seed_variance.md` par.6), der Nutzer entscheidet; ein dritter Seed nur nach Rueckfrage.
- z < 2: 0,3 bleibt in allen Runden, der Sweep ist abgeschlossen, kein weiterer lambda-Punkt in g4.

**Bericht ohne Verdikt:** die Reihe 0,3 / 0,5 / 0,7 in Runde 4 und 5 bei 0,3 in den uebrigen Runden (g4-b19, g4-b11, g4-b21), `policy_val_loss` und Brier je
Epoche, die sechs Standard-Kennzahlen.

**Grenzen:** mit SE rund 0,6 aus dem Blockrauschen (par.8: 0,58 bis 0,66) wird z = 3 erst ab rund 1,8 Punkten erreicht, mit Seed-Anteil ab 2,4 bis 2,7
(`PREREG_arena_seed_variance.md` par.7); ein kleinerer echter Gewinn bliebe unentdeckt. In g2 war 0,7 offline in jeder Runde
schlechter (`PREREG_entity_g2_lambda_sweep.md` par.3).

**Ablauf:** Rezeptklasse `b21` in `models/entity_g4_train_late.recipe.json`, `tools/chains/entity_g4_lambda_sweep.ps1` (fertige Zellen werden
uebersprungen), Anweisung `tools/chains/entity_g4_lambda_sweep_remote.md`. Aufwand aus par.8: Training 4.848 bis 7.948 s, Arena rund 3.400 s je Seed.

## par.10 ERGEBNIS g4-b21 (2026-12-28): 0,7 in Runde 4 und 5 traegt nicht, 0,3 bleibt

Artefakte `g4_b21_t172_*`, `g4_b21_t173_*`, Bericht der zweiten Maschine `report_g4_lambda_b21.md`; SHA-256 aller 22 geholten Dateien gleich der Quelle.

| Lauf | Siege | Margin je Partie | SE | z | Punkte Zelle / g4-b19 |
| --- | --- | --- | --- | --- | --- |
| t172 (Seed 1) | 197:203 | -0,31 | 0,80 | -0,4 | 69,4 / 69,7 |
| t173 (Seed 2) | 195:205 | -0,08 | 0,93 | -0,1 | 70,2 / 70,3 |
| gepoolt, 800 Partien, 80 Bloecke | 392:408 | **-0,20** | 0,61 | **-0,3** | |

**Verdikt nach par.9 (z < 2): 0,3 bleibt in allen Runden, der Sweep ist abgeschlossen.** Reihe in Runde 4 und 5 bei 0,3 sonst: 0,3 Bezug, 0,5 +0,45 (z +0,8),
0,7 -0,20 (z -0,3). Die Richtung aus par.8 (spaet mehr Ausgang) hat sich an den neuen Partien nicht bestaetigt.

**Trainingswerte** (Epoche 4, Seed 1 / 2): `policy_val_loss` 1,0956 / 1,0967, Brier 0,1773 / 0,1769, praktisch wie g4-b19 (par.8).
**Sechs Kennzahlen** (Zelle / Bezug, Seed 1 und 2): lange Reihen vollendet 2,94 / 3,00 und 3,02 / 2,99; volle Reihen 0,19 / 0,23 und 0,23 / 0,20; volle Spalten
1,25 / 1,28 und 1,30 / 1,30, Spalten >= 4 2,39 / 2,39 und 2,38 / 2,40; Strafleiste 9,18 / 8,40 und 8,82 / 8,42 Punkte; Wertungsplatten zusammen -0,03,
je Kriterium zwischen -0,28 (Vertikale) und +0,33 (Mehrfarbige); eigene Punkte und Margin in der Tabelle.
**Laufzeit** (zweite Maschine, 10 Threads): Training 6.432 und 8.146 s, Arena 3.266 s (GEBREMST) und 2.134 s.
