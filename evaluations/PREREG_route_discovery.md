<!-- STATUS: ENTSCHIEDEN | Frage: Gibt es Zuege, Zugketten oder ganze Runden-Plaene, die Suche und Prior von g4-b01 verwerfen, die aber besser ausgehen, als das Netz glaubt, sodass die g5-Erzeugung mehr Entdeckung braucht? | Beleg: KEIN Entdeckungs-Knopf fuer g5: fuenf der sechs Zweige widerlegt (Zb, Zr, P, Cb, Cr), Nachspielen vorhandener Ketten (K) unentschieden, W +0,018 [-0,047; +0,090]; jeder Zweig spielt schlechter als die Suche (par.7). -->
<!-- OFFEN: keine -->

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

## par.7 ERGEBNIS (2026-12-26): fuenf Zweige widerlegt, das Nachspielen unentschieden

Hauptlauf auf der zweiten Maschine, 2026-12-25 15:14 bis 2026-12-26 15:46. Grundmenge und Einheit wie par.2 (Stellungen; Runde 1 bis 4).
D, W, Sieg und Netz B in Siegchance je Partie, Zweig minus F, CI 95 % aus dem Datei-Bootstrap der Sonde (57 Dateien, bei K 206). n(W) zaehlt
Stellung mal Mischung, in der der Zweig vorn lag. Die Mittelwerte sind aus den Rohzeilen mit eigenem Code nachgerechnet, gleich; die CI
weichen nur im Rahmen der Ziehung ab.

| Zweig | n | D (Fehler des Netzes) | W (Wiederholung), n(W) | Sieg gegen F | Netz B sagt | Margin | Verdikt par.4 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Zb, verworfener Zug, bester Netzwert | 2.000 | -0,074 [-0,093; -0,054] | -0,029 [-0,096; +0,030], 565 | -0,108 | -0,034 | -5,03 | WIDERLEGT |
| Zr, verworfener Zug, Zufall | 2.000 | -0,060 [-0,079; -0,042] | -0,054 [-0,120; +0,007], 495 | -0,135 | -0,075 | -6,50 | WIDERLEGT |
| P, fremde Zielspalte eine Runde | 2.000 | -0,025 [-0,041; -0,010] | -0,086 [-0,159; -0,012], 441 | -0,174 | -0,149 | -9,21 | WIDERLEGT |
| Cb, beste von 16 Ketten | 1.000 | -0,011 [-0,037; +0,015] | -0,039 [-0,107; +0,031], 293 | -0,081 | -0,071 | -4,17 | WIDERLEGT |
| Cr, zufaellige Kette | 1.000 | -0,026 [-0,046; -0,006] | -0,218 [-0,307; -0,126], 177 | -0,212 | -0,186 | -11,10 | WIDERLEGT |
| K, Kette aus vorhandener Partie | 1.500 | -0,014 [-0,037; +0,012] | +0,018 [-0,047; +0,090], 514 | -0,073 | -0,059 | -3,62 | UNENTSCHIEDEN |

Die CI der Tabelle sind die der Sonde, die Aufteilungen unten stammen aus der Nachrechnung (2.000 Ziehungen).

- **K** verfehlt "widerlegt" nur an der oberen Grenze von W. Je Quelle (n je 750): eigene Partien W +0,057 [-0,044; +0,154], Sieg -0,052,
  Margin -1,71; Tessa W -0,025 [-0,120; +0,074], Sieg -0,095, Margin -5,53. Nur Stellungen ohne gebrochenen Zug (n 152): W -0,140
  [-0,395; +0,109], D -0,045 [-0,118; +0,028], Sieg -0,123, Margin -3,11. Kein Anzeichen, dass die Kette ganz gehalten besser waere. Kettenzuege
  gehalten / angepasst / gebrochen: 10.593 / 1.963 / 5.229.
- **Je Runde** liegt kein CI von D oder W irgendeines Zweigs ganz ueber 0 (24 Runden-Zweig-Paare).
- **P** hielt den Plan wirklich: 3,6 Planzuege je Runde, 2,95 gefuellte Zellen der Zielspalte am Ende gegen 1,50 bei F.
- **Zb** ist in 1.265 von 2.000 Stellungen eine Kuppelplatte, die Suche waehlt in 1.772 einen Steinzug; nur Steinzuege (n 735): D -0,063
  [-0,091; -0,035], W -0,049 [-0,161; +0,057].
- **Richtung des Netzfehlers:** D ist bei Zb und Zr klar NEGATIV. Netz B haelt verworfene Zuege fuer besser, als sie ausgehen, nicht fuer
  schlechter.

**Folgen nach par.4:** kein Entdeckungs-Knopf fuer g5 aus dieser Frage. K: keine Aenderung, keine weitere Messung ohne Nutzer-Wort. Die
Vorstufe von `PREREG_opponent_reply_breadth.md` par.3 ist damit entschieden (Zb UND Zr widerlegt).

**Grenzen:** par.4, letzter Absatz. Dazu: gespielt wurde mit `envelope_search_c` 1,0 (Spec von g4-b01); die halbe Huelle ist staerker
(`PREREG_entity_g4_experiment_plan.md` par.12m), hier aber nicht gemessen.

**Fehler in `replay`, auf der zweiten Maschine behoben:** `state_json_to_exact_json` setzt den Zaehler der in der Runde gelegten Platten auf 0,
sobald `can_place_dome` wahr ist (`engine/src/serialize.rs`, Kategorie 3). Bei Records ohne exakte Felder (Tessa) bot das Spiel dadurch
eine dritte Platte an. Korrektur in `exact_state_json`: Zaehler aus `tokens_used`. Geprueft auf der Hauptmaschine an 8.156 Records mit
exakten Feldern (4 Dateien g3-b31): Zaehler und `tokens_used` sind in jedem gleich. Zwei verfaelschte Stellungen wurden neu gerechnet;
`move`, `plan` und `chain` nutzen nur Records mit exakten Feldern. Ob andere Sonden, die Tessa-Records ueber die Bruecke laden,
betroffen sind, ist UNGEPRUEFT.

Artefakte `evaluations/artifacts/route_discovery_{move,plan,chain,replay}.json` samt `.rows.jsonl`. Laufzeit in Prozess-Sekunden 119.391 /
68.821 / 116.294 / 48.588; vier Prozesse sind dort am schnellsten.
