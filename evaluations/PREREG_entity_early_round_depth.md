<!-- STATUS: ENTSCHIEDEN | Frage: Gewinnt der Champion g4-b20, wenn er in Runde 1 und 2 viermal so tief sucht, und lohnt sich daraus eine Erzeugungsklasse fuer g5 anstelle des Ausflugs? | Beleg: TRAEGT 2026-12-28, +4,41 Punkte je Partie, z +7,8, 80 Bloecke; die Klasse kommt ins g5-Rezept, eine solche Partie kostet das 2,2-Fache (par.7). Ob ein Netz daraus mehr lernt, zeigt erst ein Training. -->
<!-- OFFEN: keine -->
# Vierfache Suche in Runde 1 und 2: Klasse fuer die g5-Erzeugung?

## par.1 Anlass

Nutzer 2026-12-27: *"statt der ausflugsklasse eine andere klasse mit runde 1 und 2 mit erhöhter sim anzahl?"*; auf den Vorschlag, die Dosis
vorher am Champion zu messen: *"machen wir so."* Die Ausflug-Klasse entfaellt ab g5 (`PREREG_entity_g4_experiment_plan.md` par.12i).

## par.2 Vorwissen

- **16-fach nur in Runde 1** (g4-b01 gegen sich selbst): +3,78 Punkte je Partie, z +6,1, 80 Bloecke; die Haelfte faellt in Runde 2 und 3 an
  (`PREREG_entity_round1_search_depth.md` par.7).
- **Doppelt in allen Runden** (g3-b20 mit ST gegen g3-b18, gepaart gegen denselben Lauf mit einfachem Budget): -0,06 Punkte je Partie, SE 0,98,
  80 Bloecke, kein Gewinn (`PREREG_entity_net_tiling.md`, Arm H1, t95/t96). Darum wurde 2026-12-26 ein Test mit 800 Schritten in Runde 1
  verworfen (Nutzer 2026-12-27: *"weil es bereits einen test mit überall 800 sims gab"*).
- Folgerung: zwischen 2-fach und 16-fach ist nichts gemessen, ein Nullbefund bei 4-fach ist gut moeglich. Mehr Tiefe in Runde 2 ist einzeln
  nicht gemessen; dieser Lauf misst nur Runde 1 und 2 zusammen.

## par.3 Aufbau

Gepaarte Arena, dasselbe Netz auf beiden Seiten, einziger Unterschied `round_sims_factor`: Seite A [4, 4, 1, 1], Seite B ohne das Feld.
- Netze g4-b20s1 (t170, Arena-Seed 20261514) und g4-b20s2 (t171, Arena-Seed 20261515); je 200 Paare, Block 5, feste Laenge, gepoolt 80 Bloecke.
- Form beider Seiten: Champion (S ohne ST, ohne Huelle, Budgets je Knotenart 565/64/96/200/400, Runde 5 400); Specs
  `S_envelope00_early4.spec.json` und `S_envelope00.spec.json` unter `evaluations/artifacts/g4_s4_specs/`.
- **Bau:** Spec-Feld `round_sims_factor` (`engine/src/net_mcts/round_sims_factor.rs`), vier ganze Zahlen 1 bis 64, multipliziert das Budget der
  Knotenart; fehlt es, Bestand. Noetig, weil `round_net_sims` und `node_kind_net_sims` sich ausschliessen. Die Startsetzung gehoert zu Runde 1
  und wird mitvervierfacht (wie in `PREREG_entity_round1_search_depth.md` par.2). Runde 5 und der PCR-Billigzweig bleiben.
- Vor dem Lauf: Rust-Tests, Anker-Invarianz, und Champion gegen sich selbst ohne das Feld auf altem und neuem Wheel Zug fuer Zug gleich.
- Kette `tools/chains/entity_g4_cell_arena.ps1 -Cell early4 -Seed 1|2 -EngineDir <Ordner>`.

## par.4 Leseregel (vor dem Lauf)

Entscheidend ist die Margin je Partie, (a_score - b_score) / 2 je Paar, SE ueber Bloecke, gepoolt.

| Margin | Folge |
| --- | --- |
| z >= 3 | klar: die Klasse kommt ins g5-Rezept, Anteil nach den gemessenen Kosten festzulegen |
| 2 <= z < 3 | knapp: Nutzer-Entscheid |
| z < 2 | keine Klasse; die Rechenzeit geht in gewoehnliche Partien |

Mitberichtet: fertige Musterreihen und Rundensaldo je Runde, die sechs Standard-Kennzahlen, Sekunden je Partie.

## par.5 Grenzen

- Ein Gewinn zeigt, dass die Partien besser gespielt sind, nicht dass ein Netz daraus mehr lernt; das zeigt erst ein Training.
- Beide Seiten teilen Netz und Blattwert. Was der Wertkopf ueber die Eroeffnung falsch sieht, behebt Tiefe nicht.
- HERLEITUNG der Kosten aus den Wurzel-Simulationen je Partie (`PREREG_adaptive_sims.md` par.6: R1 5.900, R2 6.100, Summe rund 27.700): vierfach
  in beiden Runden rund +130 Prozent je Seite.

## par.6 Bau und Pruefung (2026-12-28)

Bau: Commit `d9e80110`; Wheel SHA-256 `8e90bd53...`, Erweiterung `bda091bf...`, eigener Engine-Ordner, nicht installiert.
- Rust-Tests: 598 gruen, 0 rot, 8 uebersprungen.
- Champion auf altem und neuem Wheel: GLEICH, 20 Partien (die ersten 10 Paare von t168) Feld fuer Feld
  (`early4_wheel_champion_bytecheck_20261228.json`).
- Konservierung `hv1_anchor_seg2` GRUEN, 1.763 Schritte (`anchor_seg2_conservation_20261228.json`): die Leiter ist nicht beruehrt.
- Drift gegen `hv1_wega` **ROT**: 1 von 10 Partien, erste andere Aktion in Runde 5 (`anchor_wega_drift_early4_20261228.json`). In der
  Stellung liegt Rot auf zwei Manufakturen mit verdecktem Chip, ein Zug deckt also beide auf (Review 2026-12-28 Nr. 4). Gegenprobe: derselbe
  Stand mit dem alten `round5.rs` ist GRUEN, 1.756 Schritte (`anchor_wega_drift_early4_without_round5_fix_20261228.json`); die
  Korrektur ist damit die einzige Ursache. Fuer die Arenen hier ohne Folge, beide Seiten spielen mit `r5_net_solver` 0.
  Nachtrag 2026-12-28 (Nutzer: *"Ja, neu einfrieren"*): neue Drift-Referenz `models/frozen_heuristics/hv1_engine2` (Wheel 2.0.0, SHA-256
  `7b27e43b...`, samt Rueckbau der Huelle und Strafleiste im Runde-5-Durchzaehlen), Drift und Konservierung GRUEN
  (`anchor_engine2_drift_20261228.json`, `anchor_engine2_conservation_20261228.json`). `hv1_wega` und die Leiter bleiben unveraendert.

## par.7 Ergebnis und Verdikt (2026-12-28)

**Margin +4,41 Punkte je Partie, SE 0,56, z +7,8** (Grundmenge 800 Partien, 80 Bloecke je 5 Paare, Einheit (a_score - b_score) / 2 je Paar), Siege 493 : 307.

| Lauf | Netz | Margin | SE | z | Siege | Punkte A / B |
| --- | --- | --- | --- | --- | --- | --- |
| t170 | g4-b20s1 | +3,75 | 0,84 | +4,5 | 236 : 164 | 73,6 / 69,8 |
| t171 | g4-b20s2 | +5,07 | 0,75 | +6,8 | 257 : 143 | 74,1 / 69,1 |

**Verdikt nach par.4 (z >= 3): die Klasse "Runde 1 und 2 vierfach" kommt ins g5-Rezept.**

Je Runde, vierfach minus einfach, Mittel je Brett ueber beide Laeufe (800 Bretter je Seite):

| Groesse | R1 | R2 | R3 | R4 | R5 |
| --- | --- | --- | --- | --- | --- |
| Rundensaldo (Punkte) | +1,11 (SE 0,10) | +2,01 (0,20) | +0,75 (0,34) | +0,45 (0,39) | -0,11 (0,40) |
| fertige Musterreihen (Anzahl) | +0,28 (0,03) | +0,07 (0,04) | -0,14 (0,04) | +0,07 (0,04) | +0,03 (0,04) |
| Rundenstrafe (Punkte) | -0,28 (0,08) | -0,69 (0,15) | -0,30 (0,14) | +0,42 (0,17) | -0,02 (0,17) |
| Kosten gezogener Kuppelplatten (Punkte) | -0,31 (0,06) | -0,87 (0,12) | -0,21 (0,09) | +0,02 (0,04) | 0 |

Der Gewinn faellt in den beiden tief gesuchten Runden an (+3,12) und wird danach nicht zurueckgezahlt. Runde 2 traegt den groesseren Teil; was davon aus
der Tiefe in Runde 2 und was aus dem besseren Stand nach Runde 1 kommt, trennt der Lauf nicht.

**Sechs Standard-Kennzahlen, vierfach / einfach, je Brett:**
1. Reihen: lange Reihen vollendet t170 2,98 / 3,03, t171 3,02 / 2,98; Zellen auf dem Brett 19,1 / 18,7 und 19,2 / 18,6.
2. Spalten: volle Spalten 1,28 / 1,33 und 1,34 / 1,29; Spalten ab Hoehe 4 2,43 / 2,38 und 2,43 / 2,38. Kein einheitlicher Unterschied.
3. Strafleiste: 7,9 / 8,4 und 7,5 / 8,2 Punkte; gepoolt -0,59 je Partie, z -1,9.
4. Wertungsplatten: gesamt +0,20, z +0,9; einzeln ueber |z| 2 nur Aeussere Felder (+0,26, z +2,3, 137 Paare), bei acht Platten ohne Aussage.
5. Eigene Punkte: siehe Tabelle, rund 74 gegen 69,5.
6. Margin: +4,41 je Partie.

**Kosten, exklusiv gemessen** (`early4_cost_{single,early4}_20261228.json`: g4-b20s2 gegen sich selbst, beide Seiten gleiche Tiefe, je 40 Partien,
14 Threads, dasselbe Wheel): einfach 7,6 s je Partie, vierfach 16,9 s, also das **2,23-Fache** (CPU-Zeit 2,18-fach; Herleitung in par.5 war 2,3).
In der Erzeugung nicht gemessen; dort weicht der Faktor ab, wenn ein Teil der Zuege billig gesucht wird.

**Anteil im g5-Rezept, VORSCHLAG, kein Entscheid:** die Rechenzeit der entfallenen Ausflug-Klasse. In g4 waren das 14.000 von 40.000 Partien;
bei 2,2-fachen Kosten je Partie rund 6.000 Partien (HERLEITUNG, Annahme gleicher Kosten einer Ausflug- und einer gewoehnlichen Partie).

Laufzeit der Arenen 4.485 s und 4.431 s (t170 GEBREMST durch eine Sonde daneben, bei t171 Nebenlast nicht erfasst).
