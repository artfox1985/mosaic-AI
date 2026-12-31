<!-- STATUS: UEBERHOLT | Frage: Aendert die gezogene Welt der verdeckten Bonusplaettchen den Zug des Champions oft und teuer genug, dass ein Zufallsknoten beim Aufdecken Spielstaerke verspricht? | Beleg: kein Ergebnis des Hauptlaufs vorhanden; der Zufallsknoten wurde direkt in der Arena gemessen, hat verloren und ist ausgebaut (PREREG_bonus_chip_chance_node.md par.4d, par.5b; PREREG_bonus_chip_luck_correction.md par.8). -->
<!-- OFFEN: keine -->

# Vorregistrierung: Vorpruefung Zufallsknoten fuer Bonusplaettchen

**Angelegt 2026-12-29, vor jeder Messung.** Nutzer auf den Vorschlag dieser Vorpruefung: *"Ja, vorbereiten"*; Freigabe des Hauptlaufs nach sauberem Probelauf: *"Ja, starten"*.

## par.1 Warum

Die Netzsuche zieht je Zugsuche EINE Verteilung der verdeckten Bonusplaettchen und rechnet danach, als waere sie
bekannt (`engine/src/net_mcts/determinize.rs`, `determinize_hidden_information_for`). Das echte Plaettchen
kennt sie nicht, sie haelt aber die geratene Verteilung fuer sicher: Raeumt ein Zug eine Fabrik leer, plant sie fest mit dem
geratenen Plaettchen. Der Fehler ist also falsche Gewissheit, kein verbotenes Wissen. Fuer das blinde Ziehen vom Kuppelstapel gibt es statt dessen
Zufallsknoten (`stack_chance` 1, `engine/src/net_mcts/chance.rs`), fuer die Plaettchen nur im Runde-5-Loeser
(`docs/knobs.md`, `MOSAIC_R5_CHANCE_NODES`), der in der Champion-Spec aus ist (`r5_net_solver` 0).

Mehrere Welten zu mitteln ist als Ausweg gemessen und schadet (`PREREG_ismcts_determinizations.md`). Der Zufallsknoten beim
Aufdecken steht seit 2026-08-10 als Zielbild in `PREREG_chance_nodes.md` (Architektur-Festlegung). Vor dem Bau ist die Frage,
wie viel ueberhaupt an der Plaettchen-Welt haengt.

## par.2 Grundmenge

Drafting-Entscheide aus Partien Champion gegen Champion (`models/frozen_champions/g4-b20s2`, Netz und Spec, @400) mit mehr
als einem gueltigen Zug und mindestens einem unaufgedeckten Plaettchen auf den Fabriken. Je Partie und Runde bis zu 2
zufaellig gewaehlte Entscheide. Hauptlauf: 40 Partien, also hoechstens 400 Stellungen. Wie viele Entscheide insgesamt in
diese Grundmenge fallen, zaehlt die Sonde mit (`decisions`).

## par.3 Messung

`tools/probes/chip_world_flip_probe.py`. Je Stellung eine Referenzsuche, dazu je Arm 8 weitere:

- **`chip`:** gleicher Such-Seed, nur die verdeckten Plaettchen sind anders verteilt. Die Wurzel mischt mit derselben
  Zufallsfolge aus anderer Eingangsreihenfolge, das ergibt eine andere Plaettchen-Welt. Stapelwelt und Wurzelrauschen
  bleiben gleich.
- **`seed`:** gleiche Stellung, anderer Such-Seed: Plaettchen, Stapel und Rauschen zusammen. Vergleichsmassstab.

**Gegenproben, beide muessen 0 ergeben, sonst zaehlt der Lauf nicht:** (a) dieselbe Suche zweimal; (b) Stellungen ohne
unaufgedecktes Fabrik-Plaettchen, nur der Vorrat gemischt (er kommt erst in der naechsten Runde ins Spiel).

## par.4 Kennzahlen (n = Stellungen, 95-%-Bootstrap ueber PARTIEN)

- **Zugwechsel:** Anteil der 8 Suchen, deren gewaehlter Zug von der Referenz abweicht. Mondstapel-Reihenfolgen derselben
  Nahme zaehlen als ein Zug.
- **Kosten:** Abstand des gewaehlten Zugs zum haeufigsten Zug der uebrigen Suchen, bewertet nur in den uebrigen Suchen;
  Einheit Gewinnerwartung [0, 1] (`mcts_q`), gemittelt ueber alle Suchen der Stellung. Suchen, in denen einer der beiden Zuege
  nirgends Besuche hat, zaehlen gesondert (`unrated`), nicht als 0.

Verzerrung: der haeufigste Zug ist in denselben Suchen ausgewaehlt, in denen er bewertet wird; die Kosten sind also eher zu
hoch. Und sie messen mit den Werten der heutigen Suche, die selbst eine Welt fuer bekannt haelt: ein Fehler, der in JEDER
Welt gleich auftritt (Fabrik leeren wirkt immer zu gut, weil die Suche danach mit Kenntnis plant), ist hier unsichtbar.

Die sechs Standard-Kennzahlen entfallen: es werden Stellungen durchsucht, keine Partien verglichen.

## par.5 Leseregel (vorab)

Massgeblich sind die Kosten im Arm `chip`, alle Runden zusammen. Schwelle 0,005 wie in
`PREREG_deep_search_disagreement_precheck.md`.

1. **Obere Intervallgrenze unter 0,005:** kein Staerkehebel zu erwarten. Der Zufallsknoten bleibt eine Korrektheitsfrage (die
   Suche soll eine geratene Verteilung nicht fuer sicher halten); ob er deswegen gebaut wird, entscheidet der Nutzer.
2. **Untere Grenze ab 0,005:** Bau vorschlagen, mit eigener Prereg (Kosten je Zug, gepaarte Arena).
3. **Dazwischen:** unentschieden; einmal auf 80 Partien verlaengern (neue Seeds), dann gilt Regel 1 oder 2, sonst wie Regel 1.

Nur beschreibend: Zugwechsel je Arm und Runde, Verhaeltnis `chip` zu `seed`.

**Einschaetzung des Nutzers, 2026-12-29, vor jeder Messung:** *"ich erwart mir keine staerke, aber korrekter waere es
zumindest so"*. Damit ist Korrektheit als Grund fuer den Bau benannt; Regel 1 ist also kein Argument GEGEN den Bau. Der
Bauauftrag kam am selben Tag, ebenfalls vor jeder Messung (*"Ja, bauen"*, `PREREG_bonus_chip_chance_node.md`): die Leseregel
entscheidet also nicht mehr ueber den Bau, sie beschreibt den erwartbaren Unterschied. Die Schwellen bleiben unveraendert.

**Massstab fuer den Bau (Nutzer, 2026-12-29):** *"solang die suche weiss dass es unsicher ist und dementsprechend agiert ist
es ok"*. Raten ist also erlaubt, falsche Gewissheit nicht: Am Aufdecken muss die Suche ueber die moeglichen Plaettchen mitteln,
und ihre Zuege davor duerfen nicht davon abhaengen, welches Plaettchen kommt. Ein Bau wird daran geprueft, nicht an der
Spielstaerke.

## par.6 Was die Messung nicht sagt

Sie misst Unruhe durch die Plaettchen-Welt, nicht die Spielstaerke eines Zufallsknotens (siehe Verzerrung in par.4). Ein
kleiner Wert ist kein Beleg, dass die heutige Behandlung richtig ist.
