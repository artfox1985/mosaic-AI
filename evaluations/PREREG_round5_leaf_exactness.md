<!-- STATUS: ENTSCHIEDEN | Frage: Lohnt es, am Ende des Draftings in Runde 5 den ausgerechneten Endstand statt des Netzwerts zu nehmen? | Beleg: ja, aber nicht in den gemessenen Stufen der GUI, sondern erst in der geplanten siebten Stufe (Nutzer, par.9). Arena-Gewinn (par.7): Margin +0,34 Punkte je Partie, z 2,4, 800 Partien, 80 Bloecke. Das Netz nennt dort in 10,9 Prozent der Endstellen den falschen Sieger (par.5b). Kosten rund +3 % Rechenzeit (par.6). -->
<!-- OFFEN: keine -->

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

## par.5 Erste Messung (2026-12-30), Bezugsgroesse falsch, siehe par.5a

Artefakt `evaluations/artifacts/round5_leaf_exactness.json`: 300 Partien, 1.200 Endstellen, 1.739 Paare. 2.547 s, 8 Prozesse, daneben nur das Training auf der Karte.
Mittel mit 95-%-Intervall ueber Partien.

| Groesse | Einheit | Wert |
| --- | --- | --- |
| Fehler des Netzes, Betrag | Skala des Suchwerts (0 bis 1), je Endstelle | 0,107 [0,097; 0,118], Median 0,051 |
| Versatz des Netzes | dieselbe | +0,009 [-0,004; +0,021] |
| falscher Sieger | Anteil der Endstellen | 10,9 % [9,0; 13,0] |
| Rueckstand der LEGEWAHL des Bestands (Deckel mal zehn), nicht der Fehler des Blattwerts | Skala des Suchwerts | 0,007 [0,004; 0,011] |
| dasselbe | Punkte beider Seiten zusammen | 0,47 [0,31; 0,65] |
| Budget des Loesers gerissen | Anteil der Endstellen | 1,6 % |
| Paare falsch geordnet | Anteil der Paare einer Partie | 15,2 % [13,4; 17,0] |
| Preis falsch geordneter Paare | je Paar, Skala des Suchwerts / Punkte | 0,015 / 0,88 |

- **Leseregel par.4 Nr. 1:** wird erst mit der Wiederholung (par.5a) angewandt. Nutzer-Entscheid 2026-12-30: *"Bauen und Arena"*.
- **Einschraenkung:** gemessen ist das Netz auf der Stellung VOR dem Legen. Der Champion legt im Suchblatt heute schon das eigene Brett fertig (`tiling_leaf_round5` 1) und fragt das Netz danach.
  Sein Fehler im Baum ist also kleiner als 0,107; um wie viel, ist nicht gemessen.
- Die Sonde las die Antwort von `apply_action_states_json_batch` zuerst falsch (Stellung liegt unter `state`); vor dem Hauptlauf behoben, keine Zahl stammt von davor.

## par.5a Berichtigung: der Blattwert des Loesers ist nicht der Endstand (2026-12-30, vor der Arena)

Gefunden beim Bau des Schalters. par.5 hat `round5::player_total_exact` als Wahrheit genommen. Ihm fehlen drei Dinge, gelesen am Code:

- Die Strafe fuer Reihen ohne Platz bucht das Spiel zweimal: beim Uebergang ins Legen (`check_phase_transition`) und noch einmal danach (`execute_end_tiling`). Der Loeser rechnet sie nur
  auf dem Brett VOR dem Legen; eine Reihe, die erst durch das Legen einer anderen ihren Platz verliert, kostet bei ihm nichts.
- Bonusplaettchen setzt er im Blatt nur gierig ein (`legal_steps(.., false)`), der Champion zaehlt alle Moeglichkeiten auf.
- Die Untergrenze von 0 Punkten kennt er nicht.

Dazu hat die "Loeser-Luecke" in par.5 die Legewahl des Bestands bewertet (`round5_best_outcome`), nicht den Blattwert. **Der Fehler des Loesers ist dort also nicht gemessen.** Betroffen ist auch
jede andere Messung, die den Blattwert des Runde-5-Loesers als exakt nimmt (`tools/probes/r5_exact_endgame_probe.py`); wie viel es ausmacht, sagt die Wiederholung (`solver_error_*`).

**Wiederholung:** dieselben 300 Partien, Zuege und Seeds, Wahrheit ist die Aufzaehlung mit zehnfachem Deckel samt aller Strafen; der Loeserwert wird daneben gegen sie gemessen.
Artefakt `evaluations/artifacts/round5_leaf_exactness_true_score.json`. Die Leseregel par.4 gilt unveraendert, mit dem ausgerechneten Endstand an der Stelle des Loesers.

### par.5b Ergebnis der Wiederholung (2026-12-30)

Artefakt `evaluations/artifacts/round5_leaf_exactness_true_score.json`: 300 Partien, 1.200 Endstellen, 1.738 Paare, 0 Loeserausfaelle. Mittel mit 95-%-Intervall ueber Partien.

| Groesse | Einheit | Wert |
| --- | --- | --- |
| Fehler des Netzes, Betrag | Skala des Suchwerts (0 bis 1), je Endstelle | 0,107 [0,097; 0,118], Median 0,051 |
| falscher Sieger | Anteil der Endstellen | 10,9 % [9,0; 13,0] |
| Fehler des Loeser-Blattwerts | Punkte, je Endstelle | 0,031 [0,009; 0,058] |
| dasselbe | Skala des Suchwerts | 0,0008 [0,0002; 0,0018] |
| Loeserwert ueberhaupt falsch | Anteil der Endstellen | 0,7 % [0,3; 1,2] |
| Aufzaehlung mit normalem gegen zehnfachen Deckel | Punkte beider Seiten zusammen | 0,18 [0,08; 0,32]; Deckel erreicht bei 11,4 % |
| Paare falsch geordnet, Preis je Paar | Anteil / Punkte | 15,2 % / 0,89 |

- **Leseregel par.4 Nr. 1: bestanden**, der ausgerechnete Endstand ist weit genauer als das Netz. Was das Einschalten bringt, sagt die Arena (par.7).
- **Die Berichtigung aus par.5a aendert die Netzzahlen aus par.5 nicht** (0,107 und 10,9 % wie zuvor): die drei fehlenden Dinge im Loeserwert treffen kaum eine Stellung. Messungen,
  die ihn als Wahrheit nehmen (`PREREG_r5_exact_endgame.md`), behalten damit ihr Ergebnis im Rahmen dieser Abweichung.
- 1 Endstelle mit Stand unter 0 (dort klemmt das Spiel, die Rechnung nicht). Laufzeit 2.595 s, 18.836 CPU-s, 8 Prozesse, GEBREMST.

## par.6 Schalter und Arena (festgelegt 2026-12-30, vor dem Start)

- **Bau:** Spec-Feld `round5_exact_leaf` (0 oder 1, fehlt = aus), Baustein `engine/src/net_mcts/round5_exact_leaf.rs`. Der Grenzknoten der Runde 5 bekommt sigmoid(0,25 * Marge). Beide Bretter
  werden mit derselben Aufzaehlung und Wahl fertig gelegt wie im Spielzug und mit den Funktionen des Spiels abgerechnet (NICHT mit dem Blattwert des Loesers, par.5a). Ein Test spielt zwoelf
  echte Runde-5-Endstellen zu Ende und verlangt denselben Punktestand. Gleichstand an den Halter des Startspielersteins. Die Zustands-Korrekturen des Blatts entfallen dort. Gilt nur mit `tiling_leaf_round5` 1. Keine Wanduhr im Pfad:
  die Aufzaehlung ist ueber Schritte gedeckelt.
- **Arena:** Netz g4-b20s1 und g4-b20s2 je gegen sich selbst, Seite A `models/g4-b20_r5exact1.spec.json`, Seite B `models/g4-b20s2_leafeu.spec.json`, einziger Unterschied das Feld. Je 200 Paare,
  feste Laenge, Block 5, @400, Tags t186 / t187, Seeds 20261530 / 20261531 (`entity_g4_cell_arena.ps1 -Cell r5exact`).
- **Groesse:** Margin je Partie, A minus B, gepoolt ueber 80 Bloecke. Bezugsgroesse ist die Teilloesung mit +0,52 Punkten (SE 0,18).
- **Leseregel:** z >= 2 Gewinn, Vorschlag zum Einschalten; z <= -2 Verlust, Schalter wird ausgebaut; dazwischen kein Nachweis, dann entscheidet der Nutzer nach Korrektheit und Kosten.
- **Kosten:** CPU-Sekunden je Partie mit und ohne Schalter an denselben 10 Startstellungen wie in `PREREG_bonus_chip_chance_node.md` par.4c.
- Berichtet werden auch die sechs Standard-Kennzahlen je Seite.
- **Beim Einschalten zu beachten:** `difficulty_levels.py` nimmt den schwaecheren Stufen `tiling_leaf_round5` weg; das neue Feld muss dort mit in die Liste, sonst lehnt die Engine die Spec ab.

### Kosten und Bitgleichheit des Schalters (2026-12-30, vor der Arena)

- **Aus = Bestand:** 582 Tests und beide Anker gruen; 10 Netzpartien ohne das Feld Zug fuer Zug gleich zum Stand davor (Logzeilen `tiling_st` ausgenommen, sie tragen Zeitangaben).
- **Kosten:** 10 Partien, g4-b20s1 gegen sich selbst @400, 10 Threads, Seed 20261525, Training auf der Karte daneben: ohne 522 CPU-s, mit Schalter auf beiden Seiten 538 CPU-s (+3 %), je ein Lauf.
  Die Partien sind nicht dieselben, der Unterschied ist als Groessenordnung zu lesen.

## par.7 Ergebnis der Arenen (2026-12-30)

Seite A rechnet am Ende des Draftings der Runde 5 den Endstand aus, Seite B ist die Champion-Spec. Je Netz 200 Paare (400 Partien), gleiche Gewichte auf beiden Seiten, @400.
Artefakte `evaluations/artifacts/g4_r5exact_t18{6,7}_p2_*`, zusammen `g4_r5exact_t186_t187_pooled_rounds.json`.

| Groesse | t186 (g4-b20s1) | t187 (g4-b20s2) | zusammen (80 Bloecke) |
| --- | --- | --- | --- |
| Margin je Partie, A minus B, Punkte | +0,10 (z 0,5) | +0,58 (z 2,9) | **+0,34 (SE 0,14, z 2,4)**, 95-%-Intervall +0,06 bis +0,62 |
| Siege A zu B | 215 zu 185 | 215 zu 185 | 430 zu 370 |
| Paare, die A bzw. B beide gewinnt | 18 zu 3 | 17 zu 2 | 35 zu 5 (360 geteilt), Vorzeichentest p = 1,4e-6 |

- **Leseregel par.6: z >= 2, also Gewinn; Vorschlag zum Einschalten.** Entscheid beim Nutzer. Die Teilloesung (`tiling_leaf_round5`) brachte +0,52; der neue Schalter kommt darauf obendrauf.
- **Siege** waren nicht die festgelegte Groesse, der Nachweis dort ist nachtraeglich gelesen. Das Muster passt zur Bauform (Herleitung): der neue Blattwert ist sigmoid(0,25 * Marge) und
  unterscheidet knappe Partien scharf, einen hohen Vorsprung kaum.
- **Runden 1 bis 4 sind auf beiden Seiten gleich** (alle Unterschiede 0), wie erwartet: der Schalter greift nur in Runde 5.

Sechs Standard-Kennzahlen, Mittel je Brett, A / B, 800 Partien (z ueber 80 Bloecke, wo gerechnet):

| Kennzahl | A / B |
| --- | --- |
| Reihen: im Drafting der Runde 5 vollgemacht | 2,92 / 2,88 (z 1,9) |
| Lange Reihen je Partie, t186 / t187 | 3,04 / 3,06 und 3,06 / 3,07 |
| Volle Spalten, t186 / t187 | 1,303 / 1,295 und 1,398 / 1,378 |
| Spalten mit mindestens 4, t186 / t187 | 2,42 / 2,40 und 2,35 / 2,34 |
| Strafleiste, Punkte je Partie | 7,87 / 7,58 (z 3,3): A nimmt mehr Strafe in Kauf |
| Legepunkte der Runde 5 | 21,31 / 20,90 (z 4,0) |
| Endwertung (Wertungsplatten) | +0,20 (z 2,8) |
| Eigene Punkte | 73,16 / 72,82 |

Punkte je Wertungsplatte (nur Bretter mit dem Kriterium): Diagonale 0,32 / 0,25 (278); Ecken 10,19 / 10,16 (346); farbenreiche Reihen 0,17 / 0,17 (306); waagrecht 0,75 / 0,72 (276);
mehrfarbige Felder 7,00 / 6,81 (282); Spezialfelder -8,29 / -8,32 (314); senkrecht 10,85 / 10,70 (342); aeussere Felder 10,51 / 10,48 (256).

Laufzeit: 5.377 s und 5.584 s (21.060 und 21.452 CPU-s), 14 Threads, GEBREMST durch das Training auf der Karte.

## par.8 Nutzer-Entscheid: eingeschaltet (2026-12-30)

**In der GUI am selben Tag zurueckgenommen, siehe par.9.**

*"schalte den runde 5 endstand ein"*. `round5_exact_leaf` 1 steht in der GUI-Spec des Champions `models/g4-b20s2_leafeu.spec.json`; die Stufen mit wenig Suche bekommen ihn nicht
(`difficulty_levels.py`, `FULL_LEVEL_FIELDS`), weil ihre Einstufung ohne ihn gemessen ist. Unveraendert bleiben die Erzeugungs-Specs (sie tragen auch `tiling_leaf_round5` nicht), die Arena-Form
`S_envelope00.spec.json` und das eingefrorene Artefakt des Champions.

**Engine der GUI:** `models/play_engines.json` nennt fuer den Champion jetzt das Wheel 2.0.1 (`84335df38c059c19`), denn 2.0.0 kennt das Feld nicht. Geprueft: 10 Partien g4-b20s2 gegen sich selbst @400 ohne das
Feld, Seed 20261535, in 2.0.0 und 2.0.1 Zug fuer Zug gleich. Einziger Unterschied in der GUI: 2.0.1 liest dort auch `round5_tiling_enumeration`. Die Stufen Mittel und Experte bekommen auch dieses Feld nicht
und spielen damit wie gemessen; die Stufe Meister bekommt beide. Das Release-Paket ist damit noch nicht gebaut.

Die Champion-Spec vor dem Einschalten liegt als `models/g4-b20_r5exact0.spec.json`; die Zellen `chip` und `r5exact` und die Sonde `chip_chance_bias_probe.py` zeigen darauf, damit sie wiederholbar bleiben.
Aeltere Texte, die als Seite B die Champion-Spec nennen, meinen diesen Stand.

## par.9 In der GUI wieder aus (Nutzer 2026-12-30)

*"runde 5 endstand sowie st spielt nicht in der gui, dann passen die elo zahlen exakt."* Die Champion-Spec der GUI ist wieder genau die gemessene, Wheel 2.0.0 (`PREREG_difficulty_levels.md` par.29). Der Schalter bleibt
in der Engine und kommt in die geplante siebte Stufe, die dem aktuellen Champion folgt. Gewinn in Elo, zur Einordnung: 430 von 800 Partien, rund +26 [+16; +37], Intervall aus 400 Paaren, Netz gegen sich selbst.
`models/g4-b20_r5exact0.spec.json` bleibt die Bezugs-Spec der Arenen t182/t183 und t186/t187 (mit ST, ohne Endstand).
