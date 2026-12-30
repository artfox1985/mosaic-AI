<!-- STATUS: ENTSCHIEDEN | Frage: Ab welchem Halbzug laesst sich Runde 5 exakt loesen, und wie viele Punkte verschenkt das Champion-Netz dort? | Beleg: Kein Einbau (Nutzer 2026-12-28, par.5). Gemessen (par.4): bis 7 offene Halbzuege fast immer loesbar; Netzverlust 2,6 Pkt je Partie, beide Seiten zusammen (n=39, Median 0). -->
<!-- OFFEN: keine -->

# Vorregistrierung: Runde 5, exaktes Endspiel

## par.1 Anlass

Nutzer 2026-12-28: *"eigentlich ist fast alles bekannt. nur die positionen von 4 bonuschips sind offen. da laesst
sich kein loeser finden?"*, dann *"Ja, miss das"*.

`PREREG_r5_net_vs_solver.md` hat das Netz gegen Loeser mit 200 bzw. 400 Knoten gespielt; beide kommen meist nicht
bis zum Rundenende (dort par.6b). Ein Loeser, der bis zum Ende rechnet, ist damit nicht gemessen.

## par.2 Messung (vorab)

* **Werkzeug:** `tools/probes/r5_exact_endgame_probe.py`, installiertes Wheel, kein Neubau. Loeser =
  `r5_net_solver` 1, `r5_solver_iterative` 1, Zufallsknoten an, **ohne Zwischenspeicher**.
* **Exakt** heisst: der Loeser kehrt mit weniger Knoten als dem Budget zurueck (dann lief jeder Pfad bis zum
  Rundenende). Budget 200.000 Knoten je Stellung (vor dem Lauf kalibriert: rund 0,3 ms je Knoten gebremst; die
  Pilotlaeufe mit 5.000 und 60.000 Knoten pruefen nur das Werkzeug und zaehlen nicht).
* **Grundmenge:** Drafting-Entscheidungen in Runde 5 mit mindestens zwei Zuegen aus 40 Partien der Arena t164
  (Champion `g4-b20s2` gegen `g3-b31s1`), Partien per festem Seed gezogen, Stellungen beider Spieler. Je Partie
  rueckwaerts vom Rundenende, bis zwei Entscheidungen in Folge nicht exakt loesbar sind.
* **Netzzug:** Suche des Champions wie in Runde 5 der Arenen (`r5_net_solver` 0, 400 Sims), ein Suchseed.
* **Verlust je Entscheidung:** exakter Wert der Stellung minus exakter Wert des Netzzugs (erwartete Endpunkte-Marge
  aus Sicht des Ziehenden, Chip-Ausgaenge gewichtet wie im Loeser). Er muss >= 0 sein.
* **Berichtet:** Anteil exakt loesbarer Stellungen und Knoten je Zahl offener Halbzuege; Anteil Entscheidungen mit
  Verlust > 0; Punkte-Verlust je Partie und Seite; Faelle, in denen der Netzzug das Vorzeichen der Marge dreht.
  Keine Schwelle: die Folge ist ein Nutzer-Entscheid.
* **Grenze:** nur der Teil der Runde, der exakt loesbar ist; der Loeser ohne Zwischenspeicher ist eine Untergrenze
  dafuer.

## par.3 Verlauf und Abweichungen (2026-12-28)

**Werkzeugpruefung (Pilotlaeufe, zaehlen nicht, 3 Partien, 5.000 bzw. 60.000 Knoten).** Ein erster Lauf wurde auf
Nutzer-Hinweis abgebrochen (*"die maschine ist voll"*), ohne Ergebnis.

**Erster voller Lauf ungueltig** (`evaluations/artifacts/r5_exact_endgame_20261228.json`, nicht verwenden): bei 3
Stellungen negativer Verlust, bei 9 wich das Maximum ueber alle Zuege vom Loeserwert ab. Drei Ursachen:

1. Das Skript spielte das Rundenende ueber `ai_step_net_json` aus; das legt nur auf Rundenpunkte, der Blattwert des
   Loesers auf Rundenpunkte plus Wertungsplatten. Behoben: rundenbeendende Zuege bewertet der Loeser selbst.
2. Die Zugliste der Oberflaeche (`valid_moves`) fuehrt "Pass" nicht. Behoben ueber `can_pass`.
3. **Engine-Fehler:** leert ein Zug zwei Manufakturen zugleich, rechnete der Loeser mit den wahren verdeckten Chips
   weiter (`newly_revealed` seit `efeca361`, 2026-08-10; Review 2026-12-28 Nr. 4). Beispiel Partie #86, 9 offene
   Halbzuege: Wurzelwert 38 statt 36.

**Abweichung von par.2 (Wheel):** statt des installierten Wheels ein privates, nicht installiertes aus dem Stand
`a8cd021b` plus der Korrektur in `engine/src/round5.rs` (jetzt in Commit `d9e80110`; SHA-256 der Datei beim Bau
`f3ad4f52896ca4fca23fde18e16a255fe5e52b748c3075559dd756920051980c`, Erweiterung `1c23abd79ffc24aa2b510779708ad45acceed9ce72423c2387c7b270d9184409`). Davor
`cargo test --release --lib round5`: 22 bestanden, auch `two_simultaneous_reveals_branch_over_all_ordered_pairs`.
An der Beispielstellung stimmt das vollstaendige Expectimax ohne Abschneiden in allen 5 Wurzelzuegen mit
Alpha-Beta ueberein.

**Abweichung von par.2 (Netzkonfiguration):** par.2 nennt `g4-b20s2`; Champion ist `g4-b20s2_leafeu` (dasselbe
ONNX, die Spec bewertet Grenzknoten am Rundenende anders). Die Netzzuege der geloesten Stellungen wurden deshalb
ein zweites Mal mit der Champion-Spec bestimmt (`--reuse`, `--net-spec`), Suchseeds unveraendert. **Massgeblich ist
dieser zweite Wert.**

## par.4 Ergebnis (2026-12-28)

Artefakte: `r5_exact_endgame_20261228_b.json` (Loesbarkeit und exakte Werte, freie Maschine),
`r5_exact_endgame_20261228_champion.json` (Netzzuege mit Champion-Spec). 39 Partien (#261 nicht nachspielbar),
332 untersuchte Entscheidungen beider Spieler, 254 exakt geloest. Gegenprobe (Maximum ueber alle Zuege gleich
Loeserwert, Stellungen mit hoechstens 5 Zuegen): 168 Stellungen, groesster Abstand 0; kein negativer Verlust.

| offene Halbzuege | exakt / untersucht | Knoten an der Wurzel, Median der geloesten | Entscheidungen mit Verlust (Champion-Spec) | Verlustsumme Pkt |
| --- | --- | --- | --- | --- |
| 1-5 | 132/132 | 0 bis 340 | 7 | 33,5 |
| 6 | 39/39 | 1.287 | 7 | 15,5 |
| 7 | 38/39 | 10.513 | 6 | 17 |
| 8 | 31/39 | 37.382 | 9 | 19 |
| 9 | 11/38 | 125.069 | 3 | 13 |
| 10 | 3/31 | 134.968 | 1 | 3 |
| 11-12 | 0/14 | - | - | - |

Die Anteile ab 8 offenen Halbzuegen sind nach oben verzerrt (eine Partie wird nach zwei Fehlschlaegen nicht weiter
rueckwaerts untersucht), die Knoten-Mediane nach unten (nur geloeste).

**Netzverlust (Champion-Spec):** 33 von 254 Entscheidungen mit Verlust, im Mittel 3,1 Pkt, zusammen 101. Je Partie,
beide Seiten zusammen: Mittel 2,59 (SE 0,71, n=39), Median 0, Maximum 23, 19 Partien mit Verlust > 0. **Ausgang
gekippt:** 1 von 254 (#33, 8 offen: Marge +1 gegen 0). Mit der Spec aus par.2: 31 Entscheidungen, 95 Pkt, Mittel
2,44 je Partie; gepaart je Partie +0,15 (SE 0,32), 8 Stellungen mit anderem Verlust.

Die Verluste sind je Entscheidung auf dem aufgezeichneten Partieverlauf gemessen; ihre Summe je Partie ist keine
Ausspielung (nach einem exakten Zug waeren die Folgestellungen andere).

**Laufzeiten:** Lauf 1 3.821 s (95,5 s je Partie, 1 Thread, freie Maschine), Nachlauf 397 s (gebremst). Median je
Knoten an den 78 nicht geloesten Stellungen 0,185 ms. **Hergeleitet** daraus: reines Loesen im Median rund 0,25 s
bei 6, 2 s bei 7, 7 s bei 8 offenen Halbzuegen. Netzzug mit 400 Sims (gebremst gemessen): Median 0,01 bis 0,16 s.

**Sechs Standard-Kennzahlen:** entfallen, es wurden keine Partien gespielt.

## par.5 Folge: kein Einbau (Nutzer 2026-12-28)

Zum Vorschlag, nur die letzten 6 Halbzuege exakt zu rechnen: *"das klingt irgendwie nach einer kruecke"*, danach zum offenen
Punkt: *"ich denk die entscheidung ist hier gefallen"*. Die Suche in Runde 5 bleibt wie sie ist. Es kam kein Knopf dazu;
die Sonde bleibt als Messwerkzeug, die Loeser-Korrektur aus par.3 bleibt als Fehlerbehebung.

Stand der Abwaegung:

Ein exaktes Rechnen ab hoechstens 6 offenen Halbzuegen holte auf diesen Stellungen 49 der 101 Punkte (rund 0,6 Pkt
je Seite und Partie), ab hoechstens 7 66 Punkte, bei deutlich laengerer Rechenzeit. Der Loeser maximiert die
erwartete Marge, nicht die Siegwahrscheinlichkeit. Ein Elo-Effekt ist nicht gemessen; bei 1 von 254 gekippten
Ausgaengen ist in einer Arena kein aufloesbarer Unterschied zu erwarten (Herleitung, nicht gemessen). Voraussetzung
waere ein Wheel mit der Korrektur aus par.3.

**Nachtrag 2026-12-30:** der Blattwert des Loesers ist nicht ganz der echte Endstand (`PREREG_round5_leaf_exactness.md` par.5a). Nachgemessen an 1.200 Endstellen (par.5b dort): im Mittel 0,03 Punkte
Abweichung, 0,7 Prozent der Stellungen betroffen. Die Zahlen aus par.4 bleiben im Rahmen dieser Abweichung gueltig.
