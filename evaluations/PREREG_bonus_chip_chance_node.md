<!-- STATUS: ENTSCHIEDEN | Frage: Plant die Suche beim Aufdecken eines Bonusplaettchens mit der Unsicherheit statt mit einer geratenen Verteilung, und was kostet das? | Beleg: bei gleich vielen Suchschritten ein klarer Rueckschritt, -6,87 je Partie, z -12,0 (par.4d); bei gleicher Suchtiefe nur noch -0,80, z -1,3 (par.5b), dafuer braucht er das 2- bis 4-Fache an Suche. Die geteilte Suche erklaert den Verlust, der Knoten bleibt aus. Nachfolger: Wahrscheinlichkeiten im Netzeingang (PREREG_bonus_chip_luck_correction.md). -->
<!-- OFFEN: keine -->

# Vorregistrierung: Zufallsknoten beim Aufdecken eines Bonusplaettchens

**Angelegt 2026-12-29.** Bauauftrag des Nutzers *"Ja, bauen"*, auf die Frage nach dem Bau unabhaengig vom Ergebnis der
Vorpruefung (`PREREG_bonus_chip_chance_node_precheck.md`), zuerst als abschaltbare Option.

## par.1 Massstab

Nutzer: *"solang die suche weiss dass es unsicher ist und dementsprechend agiert ist es ok"*, und *"ich erwart mir keine
staerke, aber korrekter waere es zumindest so"*. Geprueft wird also, dass kein Zug davon abhaengt, welche Verteilung der
Plaettchen die Suche geraten hat. Ein Staerkegewinn ist keine Bedingung.

## par.2 Bauform

`engine/src/net_mcts/chip_chance.rs`, Spec-Feld je Seite `chip_chance` (0 oder 1, fehlt = aus), ohne Env-Knopf.

- Deckt ein Zug mindestens ein Plaettchen auf, fuehrt seine Kante auf einen Zufallsknoten ohne Netzaufruf, an der Wurzel wie
  in der Tiefe.
- Jeder Besuch zieht die Farben aus allen noch verdeckten Plaettchen (Vorrat und Fabriken), ohne Zuruecklegen bis zum vollen
  Umlauf; deckt ein Zug mehrere auf, wird je Besuch unabhaengig gezogen. Gleiche Farben teilen sich einen Ausgang.
- Wert = Besuchsmittelwert der Ausgaenge. Keine Obergrenze fuer Ausgaenge: sie waere wieder falsche Gewissheit.
- Sind alle verdeckten Plaettchen farbgleich, ist der Ausgang sicher und die Kante bleibt gewoehnlich.

Nicht erfasst: das Nachfuellen zur naechsten Runde. Der Baum endet am Ende des Draftings.

## par.3 Preis, den die Bauform hat (Herleitung, ungemessen)

Das Sim-Budget unter einem aufdeckenden Zug verteilt sich auf mehrere Ausgaenge, die Suche sieht dort weniger tief. Dazu
kommt je neuer Kante eine Zustandskopie fuer die Frage, ob der Zug aufdeckt.

## par.4 Pruefungen, in dieser Reihenfolge

1. **Unabhaengigkeit** (`tree_does_not_depend_on_the_guessed_chips`): andere Verteilung des Verdeckten, gleicher Such-Seed,
   Baum bitgleich. Das ist der Massstab aus par.1.
2. **Buchfuehrung** (`outcomes_partition_visits_and_keep_the_hidden_multiset`, `draws_follow_the_hidden_shares`).
3. **Default aus heisst bitgleich:** Zuege des Champions ohne das Feld vor und nach dem Bau gleich; Anker-Invarianz.
4. **Vorpruefungs-Sonde mit Feld an:** im Arm `chip` muss der Zugwechsel 0 sein, nicht nur klein.
5. **Kosten je Zug**, exklusiv gemessen.
6. **Gepaarte Arena** Champion mit gegen ohne Feld, nur als Schutz vor einem Rueckschritt. Umfang und Schwelle werden vor
   dem Start hier festgelegt. Default in der Champion-Spec bleibt bis dahin aus.

### par.4a Pruefung (2026-12-30)

- **Rust-Tests:** `cargo test --release --lib`, 574 gruen, 1 rot (naechster Punkt), 6 ausgelassen; darunter die drei Tests des Zufallsknotens.
- **Default aus = gleiche Partien:** die Netz-Paritaet (3 Partien, 8 Simulationen, Champion g4-b20s2) wich ab, weil ihre Pruefsumme das am selben Tag ausgebaute Record-Feld
  `moon_order_target` mitzaehlte. Gegenprobe: der Stand `414ba3f6` ergibt OHNE dieses Feld `93fd232744b4f7c7`, der neue Stand ebenso. Vergleichsdatei darum neu erzeugt.
- **Anker:** Drift gegen `hv1_engine2` ROT ab Schritt 0 allein durch dasselbe Feld; mit nur diesem Feld ausgenommen GRUEN (1.755 Schritte). Konservierung `hv1_anchor_seg2` GRUEN
  (1.763 Schritte). Wheel-SHA-256 `e2b8bec05f63d4de`, es enthaelt auch den ausgeschalteten Karten-Sammler; nicht installiert.

### par.4b Arena gegen Rueckschritt (vor dem Start festgelegt, 2026-12-30)

- **Aufbau:** Netz g4-b20s1 und g4-b20s2 je gegen sich selbst; Seite A `models/g4-b20_chip1.spec.json`, Seite B `models/g4-b20s2_leafeu.spec.json`, einziger Unterschied `chip_chance` 1.
  Je 200 Paare, feste Laenge, Block 5, @400, Tags t182 / t183, Seeds 20261526 / 20261527. Laeuft auf der zweiten Maschine (`tools/chains/entity_g4_chip_remote.md`).
- **Groesse:** Margin je Partie, A minus B, gepoolt ueber 80 Bloecke. Erwartete SE rund 0,64 Punkte (HERLEITUNG aus der Block-SD 5,70 im g5-Plan).
- **Leseregel:** z <= -2 heisst Rueckschritt, der Knoten bleibt aus. Sonst ist kein Rueckschritt nachgewiesen, das Einschalten entscheidet der Nutzer zusammen mit den Kosten je Zug.
  Ein Verlust unter rund 1,3 Punkten je Partie waere so nicht zu sehen; das wird mitberichtet.
- **Vorgezogen (Nutzer 2026-12-30: *"gib mir was für die zweitmaschine"*)** vor Kosten und Vorpruefung; die Reihenfolge oben aendert am Urteil nichts.
- Berichtet werden auch die sechs Standard-Kennzahlen je Seite.

### par.4c Kosten (2026-12-30)

- **Aufbau:** dieselben 10 Partien (5 Paare, g4-b20s1 gegen sich selbst, @400, Seed 20261525, 10 Threads, HAUPTMASCHINE, daneben nur das Training auf der Karte), dreimal nacheinander.
  Seite A mit Zufallsknoten in neuer und alter Fassung, dann beide Seiten ohne.

| Lauf | Wanduhr | CPU-Sekunden |
| --- | --- | --- |
| Zufallsknoten, neue Fassung | 127,6 s | 489,5 |
| Zufallsknoten, alte Fassung | 127,4 s | 498,0 |
| ohne Zufallsknoten | 136,3 s | 517,4 |

- **Kein messbarer Mehraufwand.** Mit und ohne Knoten entstehen andere Partien, 10 Partien trennen darum nur grosse Unterschiede; ein Mehraufwand von einigen Prozent waere hier nicht zu sehen.
- Die 717,9 s des ersten Referenzlaufs kamen von der Nebenlast, nicht vom Knoten.
- **Neue Fassung** (kopierfreie Vorfrage, Kopie des Zustands erst bei Bedarf): dieselben 10 Partien Zug fuer Zug, rund 2 Prozent weniger CPU-Zeit, also im Rauschen. Sie bleibt, weil sie
  weniger tut und denselben Baum liefert.
- Tests 581 gruen; Anker am selben Wheel (SHA-256 `99cbad70d40f7052`): Drift gegen `hv1_engine2` GRUEN (1.755 Schritte, ohne das ausgebaute Feld `moon_order_target`), Konservierung
  `hv1_anchor_seg2` GRUEN (1.763 Schritte).

### par.4d Arena gegen Rueckschritt: ROT (2026-12-30)

Quelle: `evaluations/artifacts/report_g4_chip.md` und die Artefakte `g4_chip_t182_*`, `g4_chip_t183_*`. 800 Partien = 400 Paare in 80 Bloecken, @400, Margin = Punkte mit Knoten minus Punkte ohne, je Partie.

| Tag | Netz | Siege mit : ohne | Margin (SE) | z | Wanduhr |
| --- | --- | --- | --- | --- | --- |
| t182 | g4-b20s1 | 133 : 267 | -5,94 (0,65) | -9,1 | 3.128 s, 14 Threads, GEBREMST |
| t183 | g4-b20s2 | 118 : 282 | -7,79 (0,93) | -8,4 | 3.242 s, 14 Threads, GEBREMST |
| gepoolt | beide | 251 : 549 | -6,87 (0,57) | -12,0 | |

**Verdikt nach der Leseregel (par.4b): Rueckschritt, der Knoten bleibt aus.** Die sechs Standard-Kennzahlen je Seite stehen im Bericht. Der Rueckstand entsteht in jeder Runde (Rundensaldo 1 bis 5, t182:
0,39 / 0,80 / 1,60 / 1,85 / 0,97; t183: 0,49 / 1,18 / 2,29 / 1,22 / 1,70 Punkte zugunsten ohne Knoten), vor allem als Tiling-Punkte (-4,28 und -4,54) und vollgemachte Musterreihen (-0,59 und -0,44 je Brett).
Beide Seiten nehmen gleich viele Bonusplaettchen (10,0 je Brett).

### par.4e Gegenprobe zur Ursache: keine der beiden Erklaerungen belegt (2026-12-30, ZWEITMASCHINE)

`tools/probes/chip_chance_bias_probe.py`, Bericht `report_g4_chip_bias.md`, 1.920 Suchen, 889 s mit 14 Prozessen. 120 Stellungen aus 16 Partien von g4-b20s2, in denen ein aufdeckender Steinzug moeglich ist.
Vorhersage vorab: ein Abstand im Suchwert, der bei achtfacher Suche schwindet (zu wenig Suche) oder bleibt (Baufehler).

| Mit minus ohne Knoten, Mittel (SE) | normale Suche | achtfache Suche |
| --- | --- | --- |
| Vorsprung des besten aufdeckenden Zugs im Suchwert, n 102 Stellungen | -0,0016 (0,0028) | +0,0010 (0,0034) |
| Anteil gewaehlter aufdeckender Zuege, n 120 Stellungen | +5,0 Punkte (3,2) | -7,1 Punkte (2,7) |

- **Den Abstand gibt es nicht**, schon bei normaler Suche. Die Vorhersage greift also nicht, und die Sonde trennt die beiden Erklaerungen nicht.
- **Die Zugwahl ist in sich stimmig:** mit Knoten waehlt die Suche in 41 von 612 Laeufen gegen ihren eigenen Suchwert (Vergleich je Zugart ueber den meistbesuchten Zug), ohne Knoten in 56 von 612.
- **Hinweis, NACHTRAEGLICH gerechnet:** misst man die Wahl bei normaler Suche am Suchwert der achtfachen Suche, verliert die Seite mit Knoten je Stellung mehr: +0,0041 (SE 0,0017) mit der Suche ohne Knoten
  als Massstab, +0,0015 (SE 0,0011) mit der Suche mit Knoten. Das passt zu "bei normaler Suche zu flach", ist aber schwach und haengt am Massstab.
- **Groessenordnung (HERLEITUNG):** ein paar Tausendstel je Entscheid erklaeren einen Rueckstand von 19 Prozentpunkten Siegquote hoechstens zum Teil. Es fehlt also etwas, das diese Sonde nicht sieht.
- **Ausgeschlossen durch Lesen:** die Suche ohne Knoten kennt die verdeckten Plaettchen nicht, sie werden vor jeder Suche gemischt (`determinize.rs`, `determinize_hidden_information_for_body`).
- **Grenze:** untersucht wurden nur Entscheide, an denen selbst ein Aufdecken moeglich war, mit einem Netz. Der Knoten wirkt auch tiefer im Baum aller anderen Entscheide.
- **Naechste Sonde (Vorschlag, nicht gebaut):** alle Entscheide ganzer Partien, getrennt nach Art (Steinzug mit und ohne Aufdecken, Mondreihenfolge, Kuppelplatte, Bonusplaettchen); je Entscheid die Wahl mit und
  ohne Knoten, bewertet durch dieselbe tiefe Suche ohne Knoten ueber mehrere geratene Verteilungen.

## par.5 Test bei gleicher Suchtiefe (vor dem Start festgelegt, 2026-12-30)

Nutzer: *"kann ja nicht sein dass die korrekte (und teurerer in der wanduhr) variante schlechter spielt als unsere jetzige ausführung"*, dann *"dann mach den test so dass die suchtiefen gleichwertig sind.
sonst vergleichst unterschiedliche ausgangslagen"*. Ersetzt die in par.4e vorgeschlagene Sonde.

**Frage.** Verliert der Zufallsknoten nur, weil sich dieselbe Suche auf die moeglichen Plaettchen verteilt und dadurch kuerzer vorausschaut, oder auch bei gleicher Voraussicht?

**Tiefe.** `mean_depth` der Analyse (`engine/src/net_mcts/depth_report.rs`): Zuege voraus im Mittel der Simulationen. Ein Zufallsknoten zaehlt nicht als Zug; `max_depth` zaehlt ihn mit und waere hier falsch.

**Teil 1, Stellungen** (`tools/probes/chip_chance_depth_probe.py`): alle Entscheidarten ganzer Partien, je Runde eine Auswahl. Je Stellung wird die Suche mit Knoten so weit verlaengert (Leiter 1 bis 16-fach), bis sie
so tief kommt wie die ohne. Verglichen wird die Wahl ohne Knoten mit der bei gleich vielen Simulationen und der bei gleicher Tiefe. Wo sie abweichen, bewertet dieselbe vierfache Suche die Stellungen nach den Zuegen,
einmal ohne und einmal mit Knoten, weil jede der beiden ihre eigene Seite bevorzugen koennte. Kontrolle: ohne verdecktes Plaettchen muessen beide Suchen bitgleich sein.

**Teil 2, Arena** (Zelle `chipdepth`, Tags t192 / t193, Seeds 20261536 / 20261537): wie t182 / t183, je 200 Paare, Block 5, aber Seite A sucht je Runde um den in Teil 1 gemessenen Faktor laenger
(`chip_chance_sims_factor`). Der Faktor gilt nur, solange auf den Fabriken noch ein verdecktes Plaettchen liegt, sonst suchte Seite A dort tiefer als Seite B.

**Leseregel, Margin A minus B, gepoolt ueber 80 Bloecke** (SE in par.4d: 0,57). Bezug: -6,87 bei gleich vielen Simulationen.

- z <= -2: der Knoten verliert auch bei gleicher Tiefe. Zu wenig Suche ist dann hoechstens ein Teil der Ursache; der Knoten bleibt aus, gesucht wird ein Fehler in Bau oder Bauart.
- -2 < z < 2: kein Rueckstand mehr nachgewiesen, das Rechenbudget erklaert den Verlust. Dann lohnt eine Bauart, die sich die Tiefe nicht aufteilt.
- z >= 2: der Knoten spielt bei gleicher Tiefe besser.

**Grenzen.** Die Tiefe ist im Mittel je Runde angeglichen, nicht je Zug (das leistet nur Teil 1); der Faktor stammt von g4-b20s2 und gilt fuer beide Netze. Seite A rechnet laenger: das Ergebnis sagt, ob der Knoten
richtig arbeitet, nicht, ob er sich lohnt. Die Startplatte bekommt den Faktor der Runde 1, ihre Tiefe ist nicht eigens gemessen.

### par.5a Pruefung vor dem Start (2026-12-30)

Wheel SHA-256 `e0443033a66e8265`, es enthaelt auch den Ausbau der Altteile der Suche (`PREREG_net_search_design_review.md` par.4). Anweisung: `tools/chains/entity_g4_chip_depth_remote.md`.

- Rust-Tests 587 gruen, 6 ausgelassen; Anker: Drift gegen `hv1_engine2` GRUEN (1.755 Schritte, ohne das ausgebaute Feld `moon_order_target`), Konservierung `hv1_anchor_seg2` GRUEN (1.763 Schritte).
- Partien Zug fuer Zug wie mit dem Wheel davor, je 10: g4-b20s1 mit gegen ohne Knoten (Seed 20261525), g4-b20s2 beidseits ohne Knoten (Seed 20261535).
- Probelauf der Sonde mit 2 Partien (12 Stellungen, nur Werkzeugpruefung): Kontrolle GRUEN, Leiter reicht. Gemessene Faktoren 2 bis 4; bei zwei Stellungen je Runde ist das keine Messung, nur ein Anhalt fuer die Dauer.
- **Beim Lesen des Suchpfads** (Anlegen, Ziehen, Rueckrechnung, Zugwahl am Zufallsknoten) fand sich kein Fehler. Das ersetzt die Messung nicht.

### par.5b ERGEBNIS (2026-12-30): das Rechenbudget erklaert den Verlust

Artefakte `chip_chance_depth_probe.json`, `g4_chipdepth_t192_*`, `g4_chipdepth_t193_*` (ZWEITMASCHINE, 14 Threads; Pruefsummen nach dem Kopieren gleich). Beide Seiten spielten MIT ST.

**Teil 1**, 300 Stellungen aus 30 Partien, 60 je Runde. Suchfaktor fuer gleiche Tiefe, Runde 1 bis 5: 3 / 4 / 2 / 3 / 2. Ohne laengere Suche schaut die Seite mit Knoten 0,5 bis 1,1 Zuege weniger weit voraus (Runde 1: 3,72 gegen
4,70). In 30 von 300 Stellungen reichte auch die 16-fache Suche nicht. Verlust der Wahl mit Knoten je Stellung, bewertet ohne / mit Knoten: bei gleich vielen Schritten +0,0010 / 0,0000 (beide Intervalle enthalten 0), bei
gleicher Tiefe -0,0011 / -0,0016 (das zweite Intervall liegt unter 0, also zugunsten des Knotens). Dort sucht er allerdings laenger.

**Teil 2**, Margin A minus B, Einheit Punkte je Partie, A mit Knoten und laengerer Suche:

| Tag | Netz | Siege mit : ohne | Margin (SE) | z | Wanduhr |
| --- | --- | --- | --- | --- | --- |
| t192 | g4-b20s1 | 187 : 213 | -0,57 (1,00) | -0,6 | 6.754 s |
| t193 | g4-b20s2 | 189 : 211 | -1,04 (0,73) | -1,4 | 6.386 s |
| gepoolt, 800 Partien, 80 Bloecke | beide | 376 : 424 | **-0,80 (0,62)** | **-1,3** | |

**Verdikt nach der Leseregel (-2 < z < 2):** kein Rueckstand mehr nachgewiesen, das Rechenbudget erklaert den Verlust aus par.4d. Ein kleiner Nachteil bis rund 2 Punkte ist damit nicht ausgeschlossen, ein Gewinn trotz zwei- bis
vierfacher Suche aber auch nicht zu sehen. Die Bauart, die sich die Tiefe nicht aufteilt, ist `chip_probabilities`.

Sechs Kennzahlen, Seite mit / ohne Knoten (t192; t193): eigene Punkte 71,4 / 71,9; 73,9 / 74,9. Strafleiste 8,08 / 8,04; 8,25 / 7,44. Volle Spalten 1,28 / 1,25; 1,32 / 1,35, Spalten >= 4 2,39 / 2,46; 2,40 / 2,42. Volle Reihen
0,25 / 0,25; 0,24 / 0,24, Reihenfuellung 18,9 / 19,0; 19,0 / 19,1. Wertungsplatten gepoolt -0,26 (z -1,1), am deutlichsten Eckplatten -0,56 (z -2,5, n 158 Paare, eine von acht Pruefungen). Margin wie Tabelle.

**Empfehlung, Nutzer-Entscheid:** `chip_chance` samt `chip_chance_sims_factor` ausbauen, die Kombination aus `PREREG_bonus_chip_luck_correction.md` par.7 nicht bauen. Der Zufallsknoten am Kuppelstapel (`stack_chance`) bleibt, er hat
wenige Ausgaenge.
