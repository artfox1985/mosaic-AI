<!-- STATUS: OFFEN | Frage: Wie weit liegt der Netzwert am Ende des Draftings in Runde 5 vom ausgerechneten Endstand weg, und lohnt es, dort den Loeser statt des Netzes zu fragen? | Beleg: Messung vorbereitet, nicht gelaufen. Vorhandene Endspiel-Daten sprechen fuer einen kleinen Gewinn (par.2). -->
<!-- OFFEN: Probelauf und Hauptlauf der Sonde (par.3); Entscheid ueber den Bau nach par.4 -->

# Vorregistrierung: Runde 5, Endstand statt Netzwert am Ende des Suchbaums

## par.1 Anlass

Endet das Drafting der Runde 5 im Suchbaum, folgen nur noch Legen und Endwertung, kein Zufall. Die Suche fragt dort trotzdem das Netz
(`engine/src/net_mcts/node.rs`, `make_node`). Der Runde-5-Loeser hat die passende Rechnung schon (`engine/src/round5.rs`, `leaf_value`: beide Bretter fertig
gelegt plus Endwertung). Fund des Fachreviews 2026-12-29. Nutzer 2026-12-30: *"ok bereit das für die messung vor"*.

**Nicht verwechseln** mit `PREREG_r5_exact_endgame.md`: dort ging es um die letzten Halbzuege IM Drafting, hier geht es um den Uebergang vom Drafting ins Tiling.
Das Drafting bleibt ganz bei Netz und Gumbel-Suche. Der Entscheid dort (kein Einbau) betrifft diese Frage nicht (Klarstellung Nutzer 2026-12-30).

**Teilloesung im Bestand:** `tiling_leaf_round5` legt nur das eigene Brett fertig und fragt dann das Netz: +0,52 Punkte je Partie, SE 0,18, 80 Bloecke, Netz
g3-b20 (`PREREG_entity_net_tiling.md`, H2-ERGEBNIS). Die Begruendung dort, ein exakter Margin-Endstand existiere am Blatt nicht, traegt nicht: das Tiling
haengt nicht vom Gegner ab, beide Seiten lassen sich getrennt rechnen.

**"Exakt" gilt mit Einschraenkung:** exakt ist der Wert eines fertigen Bretts. Ob der Loeser das beste Legen findet, haengt an seinem Schrittbudget.

## par.2 Was vorhandene Daten schon sagen

Ausgelesen aus `evaluations/artifacts/r5_exact_endgame_20261228_champion.json` (39 Partien, Einheit Drafting-Entscheidung, Netzzug mit 400 Sims und der GUI-Spec,
also MIT der Teilloesung):

| offene Halbzuege | Entscheidungen | davon mit Verlust | Verlustsumme in Punkten |
| --- | --- | --- | --- |
| 1-3 | 55 | 1 | 8 |
| 4-6 | 116 | 13 | 41 |
| 7-10 | 83 | 19 | 52 |

Kurz vor dem Ende verliert die Suche fast nichts. Ueber alle geloesten Entscheidungen sind es 2,6 Punkte je Partie fuer beide Seiten zusammen; ein besserer
Blattwert kann davon nur einen Teil holen (HERLEITUNG). Fruehere Entscheidungen der Runde 5 sind dort nicht enthalten. Erwartung also: kleiner Gewinn.

## par.3 Messung

- **Werkzeug:** `tools/probes/round5_leaf_exactness_probe.py`, installiertes Wheel, kein Neubau. Netz und Spec: `models/frozen_champions/g4-b20s2`.
- **Stellungen:** 300 Partien aus der g4-Validierung (nicht im Training des Champions), je Partie die erste Drafting-Stellung der Runde 5. Von dort vier Verlaeufe bis zum
  Ende des Draftings, Zuege aus dem Prior des Champions gezogen. Gleiche Endstellen einer Partie zaehlen einmal.
- **Netzwert:** wie im Suchblatt, beide Perspektiven gemittelt. **Endstand:** Marge des Loesers, auf dieselbe Skala gebracht (sigmoid(0,25 * Marge), Gleichstand
  +-1 nach Startspielerstein, Konvention des Wertziels).
- **Groessen**, Mittel mit 95-%-Intervall ueber Partien: (a) Versatz und Betrag des Fehlers, Anteil falscher Sieger, Einheit Endstelle; (b) Anteil falsch geordneter
  Paare von Endstellen derselben Partie und ihr Preis, Einheit Paar, denn die Suche braucht die Ordnung, nicht den Betrag; (c) Grenze des Loesers: was der
  zehnfache Deckel noch findet, Einheit Endstelle, Punkte beider Seiten zusammen, und wie oft das Budget reisst.
- **Ablauf:** Probelauf `--games 6 --workers 2` prueft nur das Werkzeug und zaehlt nicht, danach der Hauptlauf mit 300 Partien und 6 Prozessen. Laufzeit steht im
  Artefakt; der Probelauf liefert die Schaetzung.
- **Grenze:** Prior-Verlaeufe sind nicht genau die Blaetter der Suche, die Suche besucht gute Zuege oefter.
- **Sechs Standard-Kennzahlen:** entfallen, es werden keine Partien gespielt.

## par.4 Leseregel (vor dem Lauf)

1. **Kein Bau**, wenn der Loeser selbst zu ungenau ist: mittlerer Fehler des Loesers (c, Skala des Suchwerts) nicht kleiner als der mittlere Fehler des
   Netzes (a), Vergleich der Intervallgrenzen.
2. Sonst **Bericht mit (b) und Nutzer-Entscheid.** Es gibt bewusst keine Schwelle in Punkten: die Messung sagt, wie falsch der Blattwert ist, nicht was er
   in der Arena bringt.
3. **Bei Bau:** Spec-Feld, aus heisst bitgleich, Anker-Invarianz, Kosten je Zug, dann gepaarte Arena gegen dieselbe Spec ohne das Feld. Umfang vorher festlegen; Massstab ist
   die Teilloesung mit +0,52 Punkten.
