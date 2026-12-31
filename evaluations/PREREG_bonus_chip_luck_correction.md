<!-- STATUS: ENTSCHIEDEN | Frage: Kann die Suche mit unbekannten Bonusplaettchen ehrlich umgehen, ohne sich auf viele Ausgaenge zu verteilen? | Beleg: das Netz versteht Wahrscheinlichkeiten statt einer Farbe ohne Training (par.5b); die Suche damit ist gebaut und getestet, kostet aber rund ein Viertel mehr Rechenzeit je Partie, wenn eine Seite sie nutzt (par.6). Arena mit ST: kein Rueckschritt, +0,55, z 1,1, 800 Partien (par.6b); ohne ST ebenso, +0,29, z 0,5, 800 Partien, ohne messbare Mehrkosten (par.6d). Uebernommen, der Zufallsknoten wird ausgebaut (Nutzer 2026-12-31, par.8). -->
<!-- OFFEN: keine -->

# Vorregistrierung: Glueckskorrektur beim Aufdecken eines Bonusplaettchens

**Angelegt 2026-12-30.** Nutzer: *"Vielleicht ist der zufallsknoten ein Overkill für den bonuschip. Gibt es auch eine einfachere Variante mit zb Wahrscheinlichkeiten"*; Bauauftrag *"Ja mach das"*.

## par.1 Massstab

Nutzer 2026-12-30: *"Es muss nicht unbedingt besser spielen. Aber es ist zumindest ehrlicher"*. Der Wert eines aufdeckenden Zugs soll nicht davon abhaengen, welches Plaettchen die Suche geraten hat. Die Arena schuetzt nur
vor einem Rueckschritt.

**Lage davor:** 20 Plaettchen, je Runde 4 auf die Fabriken; zu Beginn der Runden 1 bis 5 sind also 20, 16, 12, 8 und 4 unbekannt (`dome.rs::build_bonus_chip_pool`, `state.rs`). Das Netz sieht die Zahl der verdeckten je Art
(`chip_memory.rs`). Die Suche raet an der Wurzel eine Verteilung und plant damit. Der Zufallsknoten (`PREREG_bonus_chip_chance_node.md`) behebt das vollstaendig, legt aber je Farbsatz einen eigenen Teilbaum an und verlor
in der Arena klar (dort par.4d); ob die geringere Tiefe der Grund ist, ist offen.

## par.2 Bauform (erste Fassung, abgeloest durch par.6)

`engine/src/net_mcts/chip_luck.rs`, Spec-Feld je Seite `chip_luck_correction` (0 oder 1, fehlt = aus), ohne Env-Knopf. Nicht zusammen mit `chip_chance` oder `implicit_minimax_alpha` ungleich 0.

- Es bleibt bei einem Teilbaum mit dem geratenen Plaettchen. Wird ein aufdeckender Zug angelegt, bewertet das Netz einmal auch alle anderen moeglichen Farbsaetze (hoechstens 9 weitere, in einem Stapel).
- **Korrektur = nach Haeufigkeit gewichteter Durchschnitt minus Wert des geratenen Plaettchens.** Sie geht bei jedem Durchgang ab diesem Zug nach oben in den Wert ein, auch in P(Sieg).
- Mehrere Plaettchen auf einmal: je Fabrik einzeln, die uebrigen bleiben geraten. Jede Einzelkorrektur ist ueber die Verteilungen gemittelt 0.
- Ist nur noch ein Farbsatz moeglich, entfaellt sie. Wird der Knoten bei Teilbaum-Wiederverwendung zur Wurzel, wird sie wieder herausgenommen: dann liegt das Plaettchen wirklich offen.

**Grenzen:** (1) Die Folgezuege werden mit dem geratenen Plaettchen geplant; korrigiert wird die Bewertung, nicht der Plan. (2) Die Korrektur stammt aus der ersten Netzbewertung und waechst nicht mit der Suche mit.
(3) Korrigierte Werte koennen knapp ausserhalb von 0 bis 1 liegen, sie werden nicht gekappt, denn das wuerde den Durchschnitt verschieben. (4) Die Margin-Momente der Wurzel (Record-Felder `root_margin_mean`,
`root_margin_sq_mean`) bleiben unkorrigiert; vor einem Einsatz im Self-Play ist das zu klaeren.

## par.3 Pruefungen vor der Arena

1. `first_value_does_not_depend_on_the_guess`: der korrigierte erste Wert ist fuer jedes geratene Plaettchen derselbe, ohne Korrektur ist er es nachweislich nicht.
2. `tree_values_carry_the_correction_upwards`: Buchfuehrung im echten Baum. `becoming_the_root_removes_the_correction`, `conflicting_spec_fields_are_rejected`.
3. Feld aus heisst gleiche Partien: 10 Partien Zug fuer Zug wie vor dem Bau; Anker-Invarianz.
4. Kosten: dieselben 10 Partien mit und ohne Feld, exklusiv.

**Ergebnis (2026-12-30), Wheel SHA-256 `289da18657f51973`:** Nr. 1 bis 3 GRUEN. Rust-Tests 591 gruen, 6 ausgelassen; 10 Partien ohne das Feld Zug fuer Zug wie mit dem Wheel davor (Seed 20261525); Drift `hv1_engine2` GRUEN (1.755
Schritte, ohne das ausgebaute Feld `moon_order_target`), Konservierung `hv1_anchor_seg2` GRUEN (1.763 Schritte). Nr. 4 offen.

## par.4 Arena gegen Rueckschritt (vor dem Start festgelegt)

- **Aufbau:** wie beim Zufallsknoten (dort par.4b), damit beide Zahlen vergleichbar sind: Netz g4-b20s1 und g4-b20s2 je gegen sich selbst; Seite A `models/g4-b20_chipprob1.spec.json`, Seite B
  `models/g4-b20_r5exact0.spec.json`, einziger Unterschied `chip_probabilities` 1 (par.6). Je 200 Paare, feste Laenge, Block 5, Tags t194 / t195, Seeds 20261538 / 20261539, Zelle `chipprob` in
  `tools/chains/entity_g4_cell_arena.ps1`.
- **Groesse:** Margin je Partie, A minus B, gepoolt ueber 80 Bloecke. Dazu die sechs Standard-Kennzahlen je Seite.
- **Leseregel:** z <= -2 heisst Rueckschritt, das Feld bleibt aus. Sonst Uebernahme in die Suchform vorgeschlagen (par.1), zusammen mit den Kosten; ein Verlust unter rund 1,3 Punkten je Partie waere nicht zu sehen und wird
  mitberichtet. Den Einbau in die Champion-Form entscheidet der Nutzer.
- **Folge fuer den Zufallsknoten:** wird das Feld uebernommen, wird `chip_chance` samt `chip_chance_sims_factor` ausgebaut.

## par.5 Ausbaustufe: Folgezuege mit Wahrscheinlichkeiten planen (Idee, 2026-12-30; Bau in par.6)

Nutzer: *"Kannst das planen der folgezüge nicht auch mit einer Wahrscheinlichkeit abdecken? Bei den rundenblöcken haben wir etwas ähnliches gemacht durch nachtraining"*. Das behebt Grenze (1) aus par.2.

- **Eingang:** ein im Baum aufgedecktes Plaettchen steht nicht als geratene Farbe im Netz, sondern als Anteil je Farbe (heute 0 oder 1, dann etwa 0,4 Rot), auch in der Hand. Es zaehlt im Block der verdeckten Plaettchen
  weiter mit. Neue Eingaenge braucht es nicht.
- **Lernen ohne neue Partien:** bei einem Teil der vorhandenen Trainingszeilen wird die Farbe offener Plaettchen durch die Anteile ersetzt, Ziel bleibt der echte Ausgang. Ueber viele Partien lernt der Wert so den
  Durchschnitt, die Policy die Zuege, die im Schnitt passen.
- **Unterschied zu den Rundenbloecken:** dort blieb der Rumpf eingefroren, trainiert wurden nur zusaetzliche Wertkoepfe. Hier muss auch die Policy die Anteile verstehen, also gehoert es ins Training des ganzen Netzes.
- **Suche:** die Zuege im Drafting haengen nicht an der Farbe (`bonus_chip` zaehlt die Fabrik). Erst beim Legen zaehlt sie; am Ende des Draftings braucht das ST-Blatt also weiter eine geratene Farbe samt Korrektur (par.2).
- **Grenze:** im Spiel sieht der naechste Spieler die Farbe und reagiert darauf. Geratene Farbe heisst "zu frueh gewusst", Anteile heissen "nie gewusst". Der gelernte Wert enthaelt die Reaktion, weil die Partien sie enthalten,
  die Zugwahl im Baum nicht. Ganz genau ist nur der Zufallsknoten.
- **Vorpruefung (billig, ohne Training):** an Stellungen mit frisch aufgedecktem Plaettchen das heutige Netz mit Anteilen fragen und mit dem gewichteten Durchschnitt ueber alle Farben vergleichen, Wert und Policy. Stimmt
  beides schon nahe ueberein, reicht der Eingang ohne Training; sonst zeigt der Abstand, wie viel zu lernen ist.

### par.5a Vorpruefung (vor dem Start festgelegt, 2026-12-30; Nutzer: *"Ja mach das"*)

- **Sonde:** `tools/probes/chip_probability_input_probe.py`. Grundmenge: Drafting-Entscheide des g4-Val-Fensters mit mindestens einem offenen Plaettchen, hoechstens 100 je Runde und eine je Partie und Runde; Netze g4-b20s1 und
  g4-b20s2, ohne Suche. Zwei Arme: das Plaettchen liegt offen (`open`), der Ziehende hat es eben genommen (`hand`).
- **Groesse:** Abstand der Antwort auf den Eingang mit Wahrscheinlichkeiten vom gewichteten Durchschnitt der Einzelantworten, geteilt durch den mittleren Abstand einer geratenen Farbe von demselben Durchschnitt. Wert
  (`value_eu`) und Policy (Gesamtvariation ueber die gueltigen Zuege), 95-%-Bootstrap ueber Partien.
- **Leseregel:** liegt die obere Grenze in beiden Armen fuer Wert und Policy unter einem Drittel, reicht der Eingang ohne Training. Sonst kommt er in ein Training nach g4-b25. Die Schwelle ist gesetzt, nicht gemessen; die
  Verhaeltnisse werden mitberichtet.
- **Gegenprobe:** der Netzwert der unveraenderten Stellung gleicht dem Einzelblick der Engine (Abweichung unter 0,001), sonst zaehlt der Lauf nicht.

### par.5b Ergebnis: der Eingang reicht ohne Training (2026-12-30)

`evaluations/artifacts/chip_probability_input_probe.json`, 487 Stellungen aus 263 Partien, je mit beiden Netzen (n = Stellung mal Netz). 94 s mit 4 Threads, GEBREMST (Training und Rust-Bau daneben). Gegenprobe GRUEN,
groesste Abweichung 0,000002.

| Arm | n | Wert: Abstand mit Wahrscheinlichkeiten / geratene Farbe | Verhaeltnis (95 %) | Zugwahl: ebenso | Verhaeltnis (95 %) |
| --- | --- | --- | --- | --- | --- |
| Plaettchen liegt offen | 974 | 0,0014 / 0,0062 | 0,22 (0,20 bis 0,23) | 0,009 / 0,039 | 0,24 (0,22 bis 0,25) |
| eben genommen | 724 | 0,0002 / 0,0028 | 0,08 (0,07 bis 0,08) | 0,0004 / 0,0050 | 0,09 (0,08 bis 0,09) |

- **Nach der Leseregel (unter einem Drittel) reicht der Eingang ohne Training.** Je Runde liegt nur die Zugwahl in Runde 1 bei offenem Plaettchen knapp an der Schwelle (0,30, Intervall 0,26 bis 0,34); alle anderen Runden darunter.
- **Groessenordnung:** eine geratene Farbe verschiebt den Wert im Mittel um 0,006 und die Zugwahl um 4 Prozent der Wahrscheinlichkeit. Der Fehler ist also schon heute klein.
- **Grenzen:** Massstab ist der Durchschnitt der Netzantworten, nicht das wahre Spiel. Geprueft wurde EIN unbekanntes Plaettchen; im Baum koennen es mehrere sein.
- **Folge fuer den Bau (HERLEITUNG):** nach dem Aufdecken bekommt jeder Knoten darunter den gewichteten Eingang. Das kostet keinen zusaetzlichen Netzaufruf, nur Eingangsrechnung; Plan UND Wert sind dann bereinigt. Die
  Glueckskorrektur bliebe nur fuer das Draftingende noetig, wo die Farbe beim Legen zaehlt.

## par.6 Suche mit Wahrscheinlichkeiten (geschrieben 2026-12-30)

Bauauftrag Nutzer 2026-12-30: *"Ja mach die Variante mit den Wahrscheinlichkeiten."* Ein Spec-Feld `chip_probabilities` ersetzt `chip_luck_correction` (par.2), das nie in einer Arena stand.

- **Waehrend des Draftings** (`engine/src/net_mcts/chip_probability.rs`): die Suche merkt sich an der Wurzel, welche Plaettchen unbekannt sind. Deckt sie eines davon auf, steht im Netzeingang der Durchschnitt ueber alle an der
  Wurzel unbekannten: im Farbfeld der Fabrik, in der Hand und im Zaehler der verdeckten Arten. Weil die Farben dort linear eingehen, ist das genau der Durchschnitt der Eingaenge ueber alle Verteilungen, auch bei mehreren
  unbekannten Plaettchen. Kein zusaetzlicher Netzaufruf.
- **Am Draftingende** (`engine/src/net_mcts/chip_draft_end.rs`): beim Legen zaehlt die echte Farbe. Jeder Besuch einer Endstellung bewertet eine andere Verteilung: die n unbekannten Plaettchen (4 bis 20) ruecken je
  Besuch einen Platz weiter. Nach n Besuchen lag jedes genau einmal an jedem Platz, der Knotenwert ist dann der Durchschnitt; danach wiederholt sich die Reihe ohne neue Netzaufrufe. Nur einmal besuchte
  Endstellungen kosten nichts extra. Womit ein Knoten beginnt, haengt an seiner Nummer, damit nicht alle denselben Irrtum teilen.
- **Erste Fassung verworfen:** sie rechnete den ganzen Durchschnitt schon beim Anlegen jeder Endstellung und zog ihn beim Zurueckrechnen als Zuschlag nach. 10 Partien mit dem Feld auf einer Seite brauchten 209 statt
  146 s (728 statt 566 CPU-s, 10 Threads, Seed 20261525, Training auf der Karte).
- **Warum nicht die Korrektur aus par.2:** sie tauscht nur gegen noch verdeckte Plaettchen. Am Ende von Runde 5 liegt keines mehr verdeckt, dort haette sie nichts ausgeglichen (HERLEITUNG aus dem Code).
- **Teilbaum-Wiederverwendung:** wurde seit der letzten Suche ein Plaettchen wirklich aufgedeckt, beginnt die Suche frisch. Der alte Baum rechnet noch mit Wahrscheinlichkeiten, obwohl die Farbe jetzt feststeht.
- **Grenzen:** (1) im Baum reagiert der naechste Spieler nicht auf die Farbe, die er im Spiel saehe (par.5). (2) Am Draftingende traegt ein selten besuchter Knoten noch das Rauschen weniger
  Verteilungen, und ueber die Verschiebungen gemittelt ist das Zusammenspiel mehrerer Plaettchen nur naeherungsweise. Die Margin-Momente der Wurzel sind jetzt mit erfasst; Grenze (4) aus par.2 entfaellt.

**Pruefungen vor der Arena** (`engine/src/net_mcts/chip_probability_tests.rs`):

1. `input_is_the_average_over_all_distributions`: jede Stelle des Eingangs gleicht dem Durchschnitt ueber alle Verschiebungen, fuer beide Blicke.
2. `drafting_nodes_do_not_depend_on_the_guess`: der Wert haengt nicht vom Raten ab, ohne Feld nachweislich schon.
3. `draft_end_visits_average_over_the_distributions`: nach n Besuchen ist der Knotenwert der Durchschnitt ueber alle Verschiebungen. `tree_redraws_chips_only_at_draft_ends`, `revealed_chip_ends_tree_reuse`.
4. Feld aus heisst gleiche Partien: 10 Partien Zug fuer Zug wie vor dem Bau; Anker-Invarianz.
5. Kosten: dieselben 10 Partien mit und ohne Feld, exklusiv auf dem Prozessor.

**Ergebnis (2026-12-30), Wheel SHA-256 `428c0473016f9351`:** Nr. 1 bis 4 GRUEN. Rust-Tests 593 gruen, 6 ausgelassen; ohne das Feld 10 Partien Zug fuer Zug wie vor dem Bau (Seed 20261525, Zufallsknoten-Zelle); Drift
`hv1_engine2` GRUEN (1.755 Schritte, ohne `moon_order_target`), Konservierung `hv1_anchor_seg2` GRUEN.
Das Wheel enthaelt ausser diesem Bau auch angefangene Aenderungen am Karten-Sammler (`gpu_collector.rs`, `sharded_heap.rs`, hinter einem Cargo-Feature, das hier aus ist); die Partien oben belegen, dass sie nichts aendern.

**Kosten (Nr. 5):** 10 Partien, 10 Threads, Feld auf Seite A, Prozessor exklusiv, Training auf der Karte: 176,0 gegen 136,3 s, 660,5 gegen 517,4 CPU-s, also +28 Prozent CPU je Partie; auf beiden Seiten waere es
rund das Doppelte (HERLEITUNG). n = 10 je Arm, die Partien selbst sind verschieden. Ursache ist vermutlich das Tiling-Blatt an mehrfach besuchten Endstellungen (nicht gemessen); eine Beschleunigung, die gleiche
Endstellungen nur einmal rechnet, aenderte keinen Zug und kann nach der Arena kommen.

### par.6a Woher die Mehrkosten kommen (2026-12-30, aus den Logs von t194)

Grundmenge: 400 Partien t194, `[tiling_st]`-Zaehler je Seite; Einheit Sekunden Thread-Wanduhr je Partie; GEBREMST durch das Training auf der Karte.

- **Fast alles entsteht am durchgerechneten Legen (ST) am Draftingende:** 17,2 s mit gegen 7,5 s ohne das Feld, also +9,7 s; davon Runde 3 und 4 zusammen +8,3 s. Es werden 2,1-mal so viele Endstellungen aufgezaehlt
  (856 gegen 409 je Partie) und in Runde 3 und 4 2,6-mal so viele fertige Bretter bewertet (23.500 gegen 9.000).
- **Anteil:** die ganze Partie kostet 63,4 CPU-s, ohne den Mehraufwand waeren es rund 53,7 (HERLEITUNG): rund +18 Prozent mit dem Feld auf einer Seite, rund +36 Prozent auf beiden. Die 10 Partien aus par.6 sagten +28 Prozent
  auf einer Seite; n = 400 ist die bessere Grundlage.
- **Ohne ST entfaellt der teure Teil** (HERLEITUNG, nicht gemessen): die g5-Erzeugung ist ohne ST entschieden (`PREREG_entity_generation_cost.md`). Dort kostet jede neue Verteilung nur eine gewoehnliche Netzbewertung statt im
  Mittel Dutzender.
- **Hebel 1, ohne ST:** am Draftingende den Durchschnitt in den Netzeingang schreiben wie waehrend des Draftings, statt je Besuch neu zu ziehen. Dann kein zusaetzlicher Netzaufruf. Aendert Zuege.
- **Hebel 2, mit ST:** gleiche Endstellungen je Suche nur einmal bewerten. In der Erzeugung g3 kehrten 46,3 Prozent der Aufzaehlungen wieder (`PREREG_entity_generation_cost.md` par.2b Nr. 3b); fuer diese Suchform ungemessen, ebenso, ob
  der Schluessel alles traegt, was der Netzeingang braucht. Aendert bei vollstaendigem Schluessel keinen Zug und hilft auch der Suche ohne das Feld.
- **Hebel 3, mit ST:** neue Verteilungen erst mit wachsender Besuchszahl ziehen, wie `stack_outcome_growth` am Kuppelstapel. Aendert Zuege.

### par.6b ERGEBNIS t194 / t195: kein Rueckschritt (2026-12-30), aber gemessen MIT ST

Grundmenge 800 Partien (je Seed 200 Paare, 40 Bloecke), Einheit Punkte je Partie, Seite A mit `chip_probabilities` 1 minus Seite B ohne.

| | Siege A : B | Margin A - B | SE (Block) | z |
| --- | --- | --- | --- | --- |
| t194, g4-b20s1 | 204 : 196 | +0,52 | 0,73 | +0,7 |
| t195, g4-b20s2 | 208 : 192 | +0,58 | 0,70 | +0,8 |
| gepoolt, 80 Bloecke | 412 : 388 | +0,55 | 0,50 | +1,1 |

Nach der Leseregel (par.4) kein Rueckschritt; ein Verlust unter rund 1 Punkt je Partie waere nicht zu sehen. Kein Gewinn nachgewiesen.

- **Kennzahlen A / B:** eigene Punkte 75,1 / 74,5; Strafpunkte 7,46 / 7,66 (z -0,8); volle Spalten 1,36 / 1,33; Spalten ab 4 Feldern 2,42 / 2,43, ab 3 Feldern 3,47 / 3,48; volle Zeilen 0,26 / 0,27; lange Reihen vollendet 3,05 / 3,03;
  Wertungsplatten zusammen +0,09 (z +0,4), einzeln nur Farbenreiche Reihen auffaellig (-0,17, z -2,0, n 145 Paare; bei acht Kriterien durch Zufall zu erwarten).
- **Laufzeit:** 7.102 s und 6.999 s, 25.353 und 25.204 CPU-s, 14 Threads, GEBREMST durch das Training auf der Karte.
- **Grenze:** beide Seiten rechneten am Draftingende das Legen durch (ST), eine Form, die weder die Erzeugung ab g5 noch die GUI spielt. Die Bezugs-Spec war aus der Zelle `chip` geerbt. Ohne ST arbeitet das
  Draftingende anders (par.6a); vor der Uebernahme steht darum eine Arena ohne ST.
- **Ausbau von ST: hinfaellig, ST traegt am g4-b20** (+1,51, z 3,2; `PREREG_tiling_leaf_g4.md` par.5, 2026-12-31). Bis dahin galt: Vorschlag 2026-12-30: ST ganz ausbauen, in Runde 5 rechnet der eigene Loeser (Nutzer: *"nur kommt in runde 5 ein eigener löser, nicht mehr st."*). Dann erinnerte der Nutzer an die
  frueheren Messungen. Alle Arenen mit ST auf nur EINER Seite (Suche ueber die Logzeilen von 245 Arena-Artefakten, 14 Treffer): direkt am selben Netz nur t112/t113 (g3-b31, -0,44, SE 0,56). Ueber einen dritten Gegner,
  ungepaart: g3-b20 +2,5 (SE rund 1,0; t89/t90 gegen t91/t92), g3-b14 +0,46 (SE 1,03). ST half also dem Netz ohne Reihen-Info; seit die Musterreihen auf den Zellen stehen (ab g3-b30), ist kein Gewinn mehr gemessen
  (Zusammenhang: HERLEITUNG). An einem g4-Netz ist ST nie gegen "ohne ST" gemessen.
- Faellt ST weg, geht der Durchschnitt auch am Draftingende direkt in den Netzeingang (par.6a, Hebel 1); Hebel 2 und 3 sind dann gegenstandslos.

### par.6c Durchschnitt auch am Draftingende (geschrieben 2026-12-30, VOR Bau und Messung)

Hebel 1 aus par.6a. Rechnet die Suche das Legen nicht selbst durch (kein ST, kein Runde-5-Loeser), bekommt das Netz auch an der Endstellung den Durchschnitt; der wiederholte Netzaufruf je Besuch entfaellt. Sonst bleibt
`chip_draft_end.rs` zustaendig, die Form aus t194/t195 aendert sich nicht.

- **Eine Stelle mehr als im Drafting:** "Reihe mit Plaettchen abschliessbar" haengt nicht linear an den Farben. Eingesetzt wird der Anteil der Verteilungen, in denen es geht; so ist der Eingang weiter an jeder Stelle der
  genaue Durchschnitt (Test `input_is_the_average_over_all_distributions`, jetzt auch an Endstellungen).
- **Vorpruefung:** die Netzantwort auf den Durchschnitt muss naeher als ein Drittel des Fehlers einer geratenen Verteilung am Durchschnitt der Antworten liegen (Leseregel par.5a; Test
  `draft_end_average_input_matches_average_answer`, Netz des Champions, Endstellungen aus zufaellig weitergespielten Partien). Faellt sie durch, keine Arena.
- **Vor der Arena:** Rust-Tests; ohne das Feld 10 Partien Zug fuer Zug gleich, ebenso mit dem Feld und ST; beide Anker; Kosten an den 10 Startstellungen.
- **Arena:** Zelle `chipavg`, g4-b20 Seed 1 und 2 gegen sich selbst, beide Seiten ohne ST, Seite A mit `chip_probabilities` 1; Tags t200/t201, Arena-Seeds 20261544/20261545, je 200 Paare, Blockgroesse 5.
- **Leseregel wie par.6b:** gepoolt z <= -2 ist ein Rueckschritt, das Feld bleibt aus; sonst Vorschlag Uebernahme, der Nutzer entscheidet. Dazu die sechs Standard-Kennzahlen und die Laufzeit.

**Pruefung vor der Arena (2026-12-31), Wheel 2.1.0, SHA-256 `cd55d5a64dd0d803`:** 595 Rust-Tests gruen, 6 ausgelassen. Vorpruefung BESTANDEN: Abstand 0,00038 gegen 0,00451 bei geratener Verteilung, Verhaeltnis 0,084
(8 Endstellungen; Grenze 1/3). Je 10 Partien (Seed 20261525) gegen Wheel `dc501d013c1b152d`: ohne das Feld 10 von 10 Zug fuer Zug gleich, mit Feld und ST ebenfalls 10 von 10; ohne ST mit Feld 0 von 10 gleich, das Feld
wirkt also. Drift `hv1_engine2` GRUEN (1.755 Schritte, ohne `moon_order_target`), Konservierung `hv1_anchor_seg2` GRUEN (1.763 Schritte). Kosten ohne ST: 396,3 CPU-s mit Feld auf einer Seite gegen 398,5 ohne (je
10 Partien, 8 Threads, GEBREMST durch ein Training auf der Karte; die Partien sind verschieden, der Unterschied ist als Groessenordnung zu lesen). Zum Vergleich mit ST: 624,0 gegen 503,1.

**Zwischenstand Seed 1 (2026-12-31, KEIN Verdikt):** t200, 400 Partien, 40 Bloecke: 198:202, Margin -0,46 Punkte je Partie, SE 0,79, z -0,6. 3.490 s Wanduhr, 15.935 CPU-s, 14 Threads, GEBREMST (Training auf der Karte).

### par.6d ERGEBNIS t200 / t201, ohne ST (2026-12-31): kein Rueckschritt nachgewiesen

Grundmenge 800 Partien (je Seed 200 Paare, 40 Bloecke), Einheit Punkte je Partie, Seite A mit `chip_probabilities` 1 minus Seite B ohne, Wheel `cd55d5a64dd0d803`.

| | Siege A : B | Margin A - B | SE (Block) | z |
| --- | --- | --- | --- | --- |
| t200, g4-b20s1 | 198 : 202 | -0,46 | 0,79 | -0,6 |
| t201, g4-b20s2 | 213 : 187 | +1,04 | 0,77 | +1,3 |
| gepoolt, 80 Bloecke | **411 : 389** | **+0,29** | 0,56 | **+0,5** |

**Nach der Leseregel (par.6c): Vorschlag Uebernahme, Nutzer-Entscheid.** Das 95-%-Intervall reicht von rund -0,8 bis +1,4; ein Gewinn ist nicht nachgewiesen. Mit ST war das Bild gleich (par.6b, +0,55, z 1,1).

- **Kennzahlen A / B (Seed 1; Seed 2):** eigene Punkte 72,59 / 73,05; 73,43 / 72,40. Strafleiste 7,70 / 7,77; 7,52 / 8,13 (gepoolt -0,34, z -1,4). Volle Spalten 1,30 / 1,32; 1,32 / 1,31. Spalten >= 4: 2,39 / 2,36;
  2,39 / 2,40. Spalten >= 3: 3,40 / 3,43; 3,45 / 3,47. Volle Reihen 0,233 / 0,287; 0,217 / 0,217. Fuellung 18,83 / 19,00; 18,96 / 18,98. Lange Reihen vollendet 3,05 / 3,02; 3,02 / 3,07.
- **Wertungsplatten** zusammen -0,30 (z -1,2); einzeln nur Eckplatten auffaellig (-0,41, z -2,1, n 157 Paare; bei acht Kriterien durch Zufall zu erwarten).
- **Laufzeit:** 3.490 s (GEBREMST, Training auf der Karte) und 2.701 s (Karte frei), 15.935 und 12.651 CPU-s, 14 Threads.

## par.7 Kombination mit dem Zufallsknoten (Idee, nichts gebaut, 2026-12-30)

**Nach dem Tiefen-Test (2026-12-30):** der Zufallsknoten bringt auch mit zwei- bis vierfacher Suche keinen Gewinn (`PREREG_bonus_chip_chance_node.md` par.5b: -0,80, z -1,3). Empfehlung: diese Kombination nicht bauen.

Nutzer: *"Vielleicht lassen sich die zufallsknoten und meine Idee auch sinnvoll kombinieren. Um das beste aus beiden Welten zu bekommen."*

- **Warum es passt:** die Wahrscheinlichkeiten (par.6) kosten keine Suchtiefe, aber niemand reagiert im Baum auf die Farbe. Der Zufallsknoten (`chip_chance.rs`) bildet die Reaktion ab, verteilt die Suche aber auf bis zu 10 Farbsaetze.
- **Bauform:** ein aufdeckender Zug beginnt als EIN Knoten mit Wahrscheinlichkeiten. Erst wenn die Suche ihn oft genug besucht, wird er in die echten Farbsaetze aufgeteilt; weitere Besuche ziehen einen Farbsatz nach seiner
  Haeufigkeit. Selten besuchte Zuege bleiben ungeteilt und behalten ihre Tiefe.
- **Schwelle ohne Handwert (Vorschlag):** aufteilen, sobald der Zug so viele Besuche hat, wie Farbsaetze moeglich sind. Frueh in der Partie (viele Farbsaetze) geschieht das selten, spaet (wenige) oft.
- **Zu klaeren:** was mit den Besuchen vor der Aufteilung geschieht. Sie stammen aus einem Baum ohne Reaktion; Vorschlag: sie zaehlen beim Zug weiter, die neuen Teilbaeume beginnen leer.
- **Entscheid Nutzer 2026-12-30:** *"Ja bauen"*, sobald beide folgenden Ergebnisse vorliegen und nichts dagegen spricht.
- **Vorher zu wissen:** (1) ob par.6 ohne Rueckschritt spielt (t194/t195); (2) ob der Zufallsknoten bei gleicher Suchtiefe mithaelt (`PREREG_bonus_chip_chance_node.md` par.5). Verliert er auch dann, liegt es nicht an der
  Tiefe, und die Kombination erbt den Fehler.

### par.7a Uebertragung auf den Kuppelstapel (Idee, nichts gebaut, 2026-12-30)

Nutzer: *"die kombi aus wahrscheinlichkeiten und zufallsknoten ist eventuell auch für den kuppelstapel interessant"*. Geprueft am Code (`net_mcts/chance.rs::stack_chance_step`, `features.rs`):

- **Schon da:** der Zufallsknoten (`stack_chance`, in der Champion-Form an) fuer Ziehen und Aufhoeren. Auch die Wahrscheinlichkeits-Haelfte: solange gezogene Platten verdeckt sind, sieht das Netz Anzahl, Typ und
  welche Designs noch moeglich sind, nicht die geratene Platte.
- **Unterschied zu den Plaettchen:** nach dem Aufdecken haengen die Zuege selbst von den Platten ab (Platte und Slot). Ein gemeinsamer Knoten mit gemitteltem Eingang hat darum keine gueltige Zugliste; der Teil aus par.6
  ist nicht uebertragbar.
- **Uebertragbar ist das Aufteilen nach Besuchen (par.7).** Heute legt jeder Besuch des Aufhoerens sofort eine zufaellige Ziehung an, bis hoechstens 8 (`STACK_STOP_OUTCOME_CAP`, ein Handwert). Vorschlag: selten
  besucht bleibt es beim Netzwert der noch verdeckten Stellung, mit den Besuchen waechst die Zahl der Ziehungen.
- **Zeitpunkt:** nach der Kombination fuer die Plaettchen und nach g4-b26, das die Stapelwahl umbaut (`PREREG_shared_factory_weights.md` par.8a, par.10).

## par.8 Entscheid (Nutzer 2026-12-31)

*"Durchschnitt bonusplättchen ja. Zufallsknoten bonusplättchen ausbauen."*

- **`chip_probabilities` 1** kommt in die Suchform der g5-Erzeugung und des naechsten Champions. Der amtierende Champion behaelt seine gemessene Form, damit seine Elo-Zahl gilt.
- **`chip_chance` und `chip_chance_sims_factor`** werden aus Engine, Werkzeugen und Tests ausgebaut. Die Kombination aus par.7 entfaellt damit.
- **Ausgebaut am 2026-12-31.** `chip_chance` laedt nur noch mit 0 (`net_mcts/removed_search_fields.rs`); `models/g4-b20_chip1.spec.json` bleibt als Beleg der Arenen t182/t183 und braucht deren Wheel. Sonden, Anweisungen fuer die
  zweite Maschine und Arena-Zellen `chip` und `chipdepth` stehen in der Git-Historie. Rust-Tests 588 gruen, Python-Tests 873 gruen.
