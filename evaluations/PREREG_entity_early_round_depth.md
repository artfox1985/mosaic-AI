<!-- STATUS: OFFEN | Frage: Gewinnt der Champion g4-b20, wenn er in Runde 1 und 2 viermal so tief sucht, und lohnt sich daraus eine Erzeugungsklasse fuer g5 anstelle des Ausflugs? | Beleg: registriert 2026-12-27 VOR dem Lauf (par.4); Vorwissen: 16-fach in Runde 1 +3,78 Punkte je Partie, doppelt ueberall kein Gewinn (par.2). -->
<!-- OFFEN: Wheel mit round_sims_factor bauen und pruefen; Arenen t170 und t171; Verdikt nach par.4 -->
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
