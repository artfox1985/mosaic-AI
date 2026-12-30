<!-- STATUS: OFFEN | Frage: Plant die Suche beim Aufdecken eines Bonusplaettchens mit der Unsicherheit statt mit einer geratenen Verteilung, und was kostet das? | Beleg: gebaut und getestet, Default aus = gleiche Partien (par.4a); kein messbarer Mehraufwand (par.4c); Arena offen; Massstab ist Korrektheit, nicht Spielstaerke (par.1). -->
<!-- OFFEN: Arena gegen Rueckschritt auf der zweiten Maschine (par.4b); Einschalten, Nutzer-Entscheid nach der Arena -->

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
