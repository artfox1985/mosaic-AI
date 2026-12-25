<!-- STATUS: OFFEN | Frage: Gibt es Zuege, Zugketten oder ganze Runden-Plaene, die Suche und Prior von g4-b01 verwerfen, die aber besser ausgehen, als das Netz glaubt, sodass die g5-Erzeugung mehr Entdeckung braucht? | Beleg: vorregistriert 2026-12-25, vier Teile (move, plan, chain, replay) gebaut und im Probelauf gelaufen (par.5); der Hauptlauf auf der zweiten Maschine laeuft, kein Ergebnis gelesen. -->
<!-- OFFEN: Hauptlauf move, plan, chain, replay auf der zweiten Maschine (tools/chains/route_discovery_remote.md); Auswertung nach par.4 -->

# Entdeckung: uebersieht das Netz Zuege oder ganze Routen?

## par.1 Anlass

Nutzer 2026-12-25: *"Wie stellen wir sicher dass das netz auch zuege ausprobiert die laut seinem prior nichts bringen? Ziel waere es
nicht nur Vielseitigkeit sondern auch Entdeckung zu foerdern."* und auf den Vorschlag dieser Messung: *"Ja, vorregistrieren"*.
Verbraucher: das Erzeugungsrezept g5.

Heute (gelesen 2026-12-25): die Suche fixiert an der Wurzel hoechstens 16 Kandidaten (`gumbel_top_m_for_budget`,
`engine/src/net_mcts/gumbel.rs`), im Self-Play mit Gumbel-Zufall gezogen; Weg C erzwingt hoechstens einen Abweichzug je Partie. Danach
spielt dasselbe Netz normal weiter. Einen Plan ueber mehrere Zuege haelt nichts durch.

Bilanz der Nachbarn:
- `PREREG_prior_blind_spot.md`: 1,21 % verpasste beste Zuege (n 930 Stellungen, Runde 1-4, Netz v21); Schiedsrichter war eine
  tiefere Suche, nicht der Partieausgang.
- `PREREG_entity_deviation_excursion_benefit.md` par.10: unbesuchte Abweichzuege kosten im Mittel 4,10 Punkte (n 8.604 Stellen).
  Das ist ein Mittelwert und sagt nichts ueber seltene gute Zuege.
- `PREREG_tiling_choice_exploration.md`: dieselbe Frage fuer das Legen, WIDERLEGT.

## par.2 Was gemessen wird

An einer Stellung aus echten Partien werden Zweige gespielt und die Partie danach von Netz A auf beiden Seiten beendet. Der
Ausgang sagt, was der Zweig wert war.

- **Grundmenge:** Haupt-Entscheide des Nehmens (ein Steinzug ist legal), Runde 1 bis 4, aus den 57 Policy-Dateien von
  `data/window_entity_g4_val.txt` (g4-b01 hat sie nicht im Training gesehen; Stellungen vom Erzeuger g3-b31). Hoechstens 8 Stellungen
  je Partie. **Einheit:** Stellung.
- **Netz A (waehlt und spielt):** g4-b01s1 mit seiner Spec. **Netz B (liest nur):** g4-b01s2. Grund wie in
  `PREREG_tiling_choice_exploration.md` par.3: der Gewaehlte ist am waehlenden Netz ueberschaetzt.
- **Zwei Mischungen je Stellung** (Beutel, Chip-Vorrat, unbekannter Stapelteil), alle Zweige sehen dieselben.

**Teil `move`, einzelner Zug** (Stellungen mit mehr als 16 legalen Zuegen):
- **F:** der Zug der Suche (Basis 400 Sims, Zuteilung je Knotenart aus der Spec, ohne Wurzelrauschen).
- **verworfen:** Stein- oder Plattenzug, den diese Suche nie besucht hat und dessen Netz-ID kein besuchter Zug traegt.
- **Zb:** der verworfene mit dem besten Wert von Netz A nach dem Zug. **Zr:** ein verworfener, gleichverteilt gezogen.

**Teil `plan`, eine Runde lang ein fremdes Ziel** (erster Entscheid eines Spielers in der Runde):
- **F:** normales Weiterspielen.
- **P:** der Spieler haelt eine Zielspalte die ganze Runde durch. Baubar ist eine Spalte mit mindestens zwei offenen Zellen und
  passenden Steinzuegen in mindestens zwei Reihen. Die Spalte, auf deren passende Zuege der Prior am meisten Masse legt, ist die
  eigene des Netzes und ausgeschlossen; aus den uebrigen wird gleichverteilt gezogen. Gespielt wird der passende Steinzug mit dem
  besten Netzwert; liegt er mehr als 0,15 Siegchance unter dem besten Steinzug oder passt keiner, spielt das Netz normal. Beim
  Legen gewinnt der Abschluss mit den meisten Zellen in der Zielspalte, bei Gleichstand der Netzwert.

**Ergaenzung am selben Tag** (Teil `move` lief schon, gelesen waren davon nur Laufzeiten, keine Ausgaenge). Nutzer: *"es kann auch sein
dass nur einzelne zugketten gut sind"* und *"Ja, aufnehmen. es kann auch sein dass sich das netz schon vorhandene spiele ansieht und dort
gute zugketten kopiert und dann in seinem spiel weiterverwendet."* Sonde `tools/probes/route_chain_discovery.py`.

**Teil `chain`, ausgewuerfelte Ketten** (volle Entscheide mit mehr als 16 legalen Zuegen, eigene Auswahl):
- 16 Ketten aus je drei eigenen Haupt-Entscheiden. Jeder Zug wird gleichverteilt gezogen aus allen Stein- und Plattenzuegen, die laut
  Netz A hoechstens 0,15 Siegchance unter dem besten liegen; der Prior bleibt aussen vor. Die Runde laeuft mit 30 Sims zu Ende.
- **Cb:** die Kette mit dem besten Wert von Netz A am Beginn der naechsten Runde. **Cr:** eine der 16, zufaellig gezogen.
- Beide spielen dann gegen F mit zwei NEUEN Mischungen; die Mischung der Auswahl kommt nicht wieder vor.

**Teil `replay`, Ketten aus vorhandenen Partien** (erster Entscheid eines Spielers in Runde 1 bis 4):
- Quellen: die 57 Policy-Dateien von oben (eigene Linie) und 150 Tessa-Dateien (`v35-b16-policy-s400-k12`; die Vorfahren von g4-b01
  hatten sie im g1- und g2-Fenster, das g4-Fenster hat sie nicht). Abwechselnd gezogen, solange beide Quellen reichen.
- Genommen wird je Quelle das Fuenftel der Runden, in denen der Spieler laut Netz A am meisten Siegchance gewann, mit mindestens drei
  erkannten Steinzuegen. Der Gewinn enthaelt auch Glueck; darum wird mit neuen Mischungen geprueft.
- **K:** die Steinzuege des Spielers in ihrer Reihenfolge; Platten und Chips setzt das Netz. Ist ein Zug nicht mehr legal, weil der
  Gegner anders antwortet, gilt dieselbe Farbe in dieselbe Reihe aus anderer Quelle, sonst spielt das Netz.

Die Fortsetzungen laufen mit 100 Sims (Grund und Grenze wie `PREREG_tiling_choice_exploration.md` par.6).

## par.3 Messgroessen (je Zweig Zb, Zr, P, Cb, Cr, K gegen F)

- **D, breiter Fehler:** (Ausgang Zweig minus Ausgang F) minus (Siegwahrscheinlichkeit Zweig minus F laut Netz B). In `move` liest
  B die Stellung direkt nach dem Zug, in `plan`, `chain` und `replay` den ersten Entscheid der naechsten Runde. D > 0: besser, als das Netz glaubt.
- **W, Wiederholung (Perlen):** gewinnt der Zweig in der einen Mischung gegen F, zaehlt die Differenz der ANDEREN Mischung (beide
  Richtungen). Waere der Zweig ueberall schlechter und nur durch Glueck vorn, laege W unter 0. W > 0 heisst: es gibt Stellungen, in
  denen der verworfene Weg wirklich besser ist.
- CI: Datei-Bootstrap, 1.000 Ziehungen, 95 %.
- Berichtet: Ausgang und Margin Zweig minus F (Preis der Entdeckung), alles je Runde, Anteil der Gewinne, fuer P die Zahl der
  Planzuege und die gefuellten Zellen der Zielspalte gegen F, fuer Cb, Cr und K die gehaltenen, angepassten und gebrochenen
  Kettenzuege, K zusaetzlich je Quelle und nur fuer Stellungen ohne gebrochenen Zug.

## par.4 Leseregel (Setzung des Koordinators VOR dem Lauf, Schwellen nicht gemessen), je Zweig

- **BELEGT_BREIT:** D >= 0,02 und CI ganz ueber 0.
- **BELEGT_PERLEN** (nur wenn nicht breit): W >= 0,05 und CI ganz ueber 0.
- **WIDERLEGT:** obere CI-Grenze von D unter 0,03 UND obere CI-Grenze von W unter 0,05.
- **Sonst unentschieden:** keine Aenderung in g5, keine weitere Messung ohne Nutzer-Wort.

Folgen, jeweils als eigener vorregistrierter Arm, nie direkt eingeschaltet:
- **Zb belegt:** Plaetze der Wurzelauswahl fuer Zuege reservieren, die der Prior ablehnt.
- **Zr belegt, Zb nicht:** der Wertkopf erkennt die guten Zuege nicht; Weg C zieht dann ohne seine Auswahl nach Netzwert.
- **P belegt:** Partien, in denen eine Seite eine fremde Zielspalte eine Runde lang haelt, als Klasse der Erzeugung.
- **Cb belegt:** die Suche uebersieht Kombinationen; Partien, in denen eine so gefundene und gepruefte Kette ganz ausgespielt wird, als
  Klasse der Erzeugung.
- **Cr belegt, Cb nicht:** der Wertkopf erkennt gute Ketten auch am Rundenende nicht; Ketten dann ohne Auswahl nach Netzwert.
- **K belegt:** gute Ketten liegen schon in den Partien; ein Trainings-Arm gewichtet die Zugziele solcher Runden hoeher (keine neuen
  Partien noetig).
- **Alles widerlegt:** kein Entdeckungs-Knopf fuer g5 aus dieser Frage.

**Weiterer Verbraucher (2026-12-25):** Zb und Zr sind zugleich die Vorstufe von `PREREG_opponent_reply_breadth.md` par.3 (breiterer Gegner im
Suchbaum); an der Leseregel hier aendert das nichts.

Sechs Zweige mit je zwei Belegwegen: ein einzelner knapper Beleg kann Zufall sein und wird als solcher benannt.

**Was die Messung NICHT sagt:** ob ein Netz, das mit mehr Entdeckung trainiert, staerker spielt; ob andere Plaene als Zielspalten
(Reihen, Wertungsplatten, Platten legen) oder Plaene ueber mehrere Runden tragen; was beide Seeds und das Weiterspielen mit 100 Sims
gemeinsam nicht koennen. Ein fremder Plan, den das Netz danach nicht zu Ende spielen kann, sieht hier schlechter aus, als er ist.

## par.5 Umfang, Probelauf, Kosten

**Gespielte Stellungen: `move` 2.000, `plan` 2.000, `chain` 1.000, `replay` 1.500**, Auswahl-Seed 20261225, auf der zweiten Maschine
(`tools/chains/route_discovery_remote.md`).

Probelauf 2026-12-25 auf der Hauptmaschine, eigener Auswahl-Seed 777, 3 Dateien, neben einem Training, also GEBREMST; Ausgaenge nicht
gelesen, die Stellungen zaehlen nicht zum Hauptlauf:
- `move`: 19 Stellungen gesehen, 12 gespielt (7 ohne verworfenen Zug), 883,8 Prozess-Sekunden, also 74 s je Stellung.
- `plan`: 11 gesehen, 8 gespielt (3 ohne fremde baubare Spalte), 449,9 Prozess-Sekunden, also 56 s je Stellung. P spielte 2 bis 6
  Planzuege je Runde.
- `chain`: 4 gespielt, 121 s je Stellung; `replay`: 6 gespielt, 31 s je Stellung (vor der Anpassung an gleiche Absicht).
- Fehlersuche an 50 weiteren Stellungen (10 Sims, alle drei Kettenteile): kein Abbruch. Von 310 Zuegen in `replay` 171 gehalten, 35
  angepasst, 104 gebrochen. Behoben ist dabei auch ein Abbruch in `plan` (offene Drehung einer Platte), der im ersten Probelauf nicht
  aufgetreten war.

**Kosten, berichtigt:** die erste Schaetzung (4,5 h fuer `move` und `plan`) war falsch. Auf der zweiten Maschine kamen mit 16 Prozessen
38 gespielte Stellungen in 17 Minuten zusammen, also rund 15 h fuer `move`. Mehr Prozesse bremsen sich gegenseitig: auf der
Hauptmaschine neben einem Training 0,059 / 0,113 / 0,278 s je Schritt bei 1 / 4 / 8 Prozessen, also rund 17 / 35 / 29 Schritte je
Sekunde. Die beste Prozesszahl wird auf der zweiten Maschine gesucht. HERLEITUNG aus dem Kostenverhaeltnis des Probelaufs: bei
unveraendertem Tempo rund 45 h fuer alle vier Teile.

## par.6 Stand

2026-12-25: vorregistriert, Sonden `tools/probes/route_discovery.py` und `tools/probes/route_chain_discovery.py` samt Tests gebaut. Kein Engine-Umbau, kein neues Wheel.
