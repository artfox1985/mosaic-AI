<!-- STATUS: ENTSCHIEDEN | Frage: Ist ein gewaehlter Strafzug des Champions (Strafleiste oder Startspielerstein, obwohl ein billigerer Steinzug erlaubt war) im Ausgang schlechter als der beste billigere Steinzug? | Beleg: NEIN, in Runde 5 (par.7) und Runde 2 bis 4 (par.8f) ist der gespielte Zug besser: R2 bis R4 Leiste +1,92 Punkte Margin je Stellung (z 4,32; 1.262 Stellungen), Startspielerstein +3,39 (z 5,00; 781). Kein Hebel gegen gewaehlte Strafzuege. Ueberlauf aus dem Sonnenbereich bleibt ohne Nachweis (-0,18, z -0,17). Erzwungener Teil nur beschrieben (par.9). -->
<!-- OFFEN: keine -->
# Zwillings-Sonde: gewaehlter Strafzug gegen den besten billigeren Zug (Runde 5)

## par.0 Herkunft

Nutzer 2026-12-28: *"dann lass dass mit einer sonde bzw. einem subagenten machen"*, auf den Vorschlag eines Wertvergleichs
"gewaehlter Strafzug gegen besten straffreien Zug". Vorlauf: `tools/chains/entity_gap_report_g4.md` Abschnitt 2.3 Nr. 2
(Posten "Strafen am Rundenende") und die Zwangsanteil-Sonde `tools/probes/arena_forced_floor_share.py`.

## par.1 Was schon gemessen ist

Zwangsanteil-Sonde am Champion g4-b20s2 ohne Huelle, t164 / t168, 394 / 396 vollstaendig nachgespielte Bretter, Einheit
Punkte je Brett (Artefakt `evaluations/artifacts/arena_forced_floor_share_g4_champion.json`):

- Leistenkosten aus Steinzuegen 5,71 / 6,23; davon am Zug erzwungen 2,10 / 2,64; gewaehlt bei erlaubtem straffreiem Steinzug
  3,37 / 3,41. Obergrenze des am Zug Vermeidbaren 3,52 / 3,54 (SE 0,13), davon in Runde 5 1,12 / 1,09.
- Startspielerstein in Runde 5: 0,52 Nahmen je Brett, davon 0,35 / 0,31 mit einem erlaubten Steinzug ohne ihn und ohne
  Mehrkosten auf der Leiste.
- Der gewaehlte Teil ist bei allen vier gemessenen Seiten gleich gross (3,3 bis 3,7), der erzwungene trennt die Staerken.

Diese Sonde schaut einen Halbzug voraus. Sie sagt nicht, ob der billigere Zug BESSER gewesen waere.

## par.2 Frage und warum nur Runde 5

Ist der gespielte Strafzug im tatsaechlichen Ausgang schlechter als der beste billigere Steinzug? Die Suchwerte des Champions
koennen das nicht beantworten: die Suche hat den gespielten Zug gewaehlt, ihr Wert fuer ihn liegt per Konstruktion vorn.
Gemessen wird darum der AUSGANG beider Fortsetzungen.

Nur Runde 5, weil dort das Rundenende das Partieende ist: die Endpunkte sind exakt, die Ausspielung ist kurz, und kein
Netzwert geht in das Ergebnis ein. Fuer Runde 2 bis 4 gilt das Ergebnis NICHT (dort hat eine volle Reihe einen Folgewert, und
eine Ausspielung bis zum Partieende waere rund zehnmal so teuer und deutlich verrauschter; HERLEITUNG).

## par.3 Aufbau

Sonde `tools/probes/floor_choice_twin_probe.py` (Bau durch Subagent, Abnahme durch den Koordinator).

- **Stellungen:** Steinzuege des Champions (`g4-b20s2-env00`) in Runde 5 aus den vollstaendig nachgespielten Partien von t164
  (`g4_promotion_t164_*_fixed200.json`) und t168 (`g4_s6_t168_*_fixed200.json`). Zwei Klassen:
  - `floor`: der gespielte Zug hat Leistenkosten ueber 0, und ein erlaubter Steinzug kostet weniger. Kandidaten sind die
    Steinzuege mit den kleinsten Leistenkosten, die den Startspielerstein nicht nehmen (ausser der gespielte Zug nimmt ihn auch).
  - `start_stone`: der gespielte Zug nimmt den Startspielerstein, und ein erlaubter Steinzug ohne ihn kostet auf der Leiste
    nicht mehr. Kandidaten sind genau diese Zuege.
- **Alternative:** unter den Kandidaten der Zug mit dem hoechsten Suchwert einer Champion-Suche auf der Stellung (Modell und
  Spec aus `models/frozen_champions/g4-b20s2/`).
- **Ausspielung:** je Stellung K = 4 Welten (festgelegt vor dem Lauf; der erste Entwurf nannte 2, die Abnahme zeigte je
  Stellung Unterschiede von mehreren Punkten zwischen den Armen, par.3a). Je Welt werden die verdeckten Bonuschips der
  Fabriken neu verteilt, fuer beide Arme gleich; dann der Zug des Arms, dann spielt die Champion-Suche fuer BEIDE Seiten bis
  zum Partieende. `PyGame.resample_hidden` reicht dafuer nicht: es mischt Beutel, Chip-Vorrat und Stapel-Praefix, nicht die
  Chips auf den Fabriken (`engine/src/py.rs` Z.358-385). Die Sonde verteilt sie selbst (`draw_world`, Aufteilung wie
  `engine/src/net_mcts/determinize.rs` Z.134-157).
- **Kennzahl:** D = Margin des Ziehenden nach dem gespielten Zug minus Margin nach der Alternative, gemittelt ueber die Welten.
  Einheit Punkte je Stellung, Mittel ueber alle Stellungen der Klasse. Standardfehler ueber PARTIE-PAARE (gleicher
  `game_seed`; Verhaeltnisschaetzer, Paare ohne Stellung zaehlen mit 0): die zwei Partien eines Paars teilen Ziehung und
  Auslage, und Stellungen einer Partie sind nicht unabhaengig. Der erste Entwurf nannte die einzelne Partie als Einheit; das
  ist vor dem Lauf auf das Paar geaendert. Grundmenge: Stellungen der Klasse. Dazu je Klasse Stellungen je Brett, eigene Punkte und Gegnerpunkte
  getrennt, mittlere Leistenkosten des gespielten Zugs, Anteil mit D unter 0; `floor` zusaetzlich getrennt nach direktem Zug
  auf die Leiste und Ueberlauf eines Reihenzugs (beschreibend).
- **Standard-Kennzahlen:** eigene Punkte, Margin und Strafleiste werden berichtet. Reihen-, Spaltenauslastung und Punkte je
  Wertungsplatte entfallen: verglichen wird nur das Ende von Runde 5 derselben Partie, das Brett ist bis dahin identisch.

## par.3a Abnahme der Sonde (2026-12-28, vor dem Lauf)

Vom Koordinator geprueft, je mit Prüfstelle:

- **Modell und Spec wie in den Arenen:** `model.onnx` des eingefrorenen Champions ist byte-gleich zum Modell von t168
  (SHA-256 `64bc8c7a...`), die Spec ist feldgleich zu `evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json`; t164 nennt
  den eingefrorenen Pfad selbst. Sims 400 und c_puct 1,5 stehen so in beiden Artefakten (`sims_a`, `c_puct_a`); Runde 5
  spielt mit `r5_net_sims` 400 (`champion_gui_spec.py::arena_sims`). Native Inferenz ist an (Zeile `[entity_infer] nativer
  Pfad aktiv` je Prozess).
- **Zug-Zuordnung:** der Schluessel (Fabrikindex, Farbe, Reihe) der Sonde entspricht
  `engine/src/self_play/action_dict.rs::factory_index` (Z.8-20). In 12 von 12 Probe-Stellungen kam die Wahl ueber Q zustande.
- **Chip-Welten:** an zwei Stellungen mit 4 verdeckten Chips je 40 Ziehungen: gleiche Chips, gleiche Fabriken, Bretter und
  aufgedeckte Chips unveraendert, 19 verschiedene Lagen. In 30 Partien von t168 lagen bei 18 von 24 Stellungen noch alle 4
  Chips verdeckt.
- **Gespielter Zug:** in 12 von 12 Probe-Stellungen stehen die Logzeilen des nachgespielten Zugs woertlich im Arena-Log.
- **Probelauf** (12 Stellungen aus t168, 2 Welten, 4 Prozesse): 48 Ausspielungen, Endstaende 28 bis 101 Punkte je Seite,
  kein Fehler. Gesehen wurden dabei D = 0,00 (8 Stellungen `floor`) und -0,25 (4 Stellungen `start_stone`), je Stellung
  zwischen -9 und +6. Das ist keine Messung; die Leseregel stand vorher fest.

Der Subagent hat zusaetzlich 4 Stellungen mit einer Welt gesehen (`floor` -0,33, `start_stone` -9, eine Stellung).

## par.4 Leseregel (vor dem Lauf festgelegt)

Je Klasse (`floor`, `start_stone`) getrennt, gepoolt ueber beide Arenen, z auf Ebene der Partie-Paare:

- **z <= -2:** der gespielte Zug ist schlechter. Das ist ein echter, am Zug vermeidbarer Verlust; seine Groesse je Brett ist
  D mal Stellungen je Brett. Ab 0,3 Punkten je Brett ist das ein Kandidat fuer einen Hebel (Suche oder Wertkopf am Ende von
  Runde 5), darunter wird es als Befund ohne Hebel gefuehrt.
- **z >= +2:** der gespielte Zug ist besser. Die gewaehlte Strafe ist in Runde 5 ein lohnender Tausch; die Idee, sie zu
  vermeiden, ist fuer Runde 5 widerlegt.
- **|z| < 2:** kein Unterschied nachgewiesen. Berichtet wird das 95-%-Intervall von D und daraus die groesste mit den Daten
  vertraegliche Einbusse je Brett (untere Grenze mal Stellungen je Brett).

Keine Mehrfachkorrektur ueber die zwei Klassen; die Unterteilung von `floor` in direkt und Ueberlauf ist beschreibend und
traegt kein Urteil.

## par.5 Grenzen

- Beide Seiten spielen in der Ausspielung mit dem Champion. In t164 war der echte Gegner Champion-1; die Fortsetzung weicht dort
  also vom gespielten Gegner ab.
- Die Alternative waehlt dieselbe Suche, die den gespielten Zug vorgezogen hat. Sieht sie einen besseren billigeren Zug nicht,
  unterschaetzt die Sonde den vermeidbaren Verlust.
- Ein gemeinsamer Fehler von Suche und Netz in der FORTSETZUNG wirkt auf beide Arme und kuerzt sich weg
  (CLAUDE.md "Symmetrische Defekte sieht keine Arena"); gemessen wird nur der Fehler am einen Zug.
- Je Welt werden die verdeckten Chips neu verteilt, dazu Beutel und unbekannter Stapel-Teil neu gemischt. Der Such-Seed
  haengt am Welt-Seed (`derive_search_seed`, `engine/src/py.rs` Z.1260) und ist fuer beide Arme gleich; nach dem ersten Zug
  laufen die Suchen trotzdem auseinander.
- Die Alternative spielt die erste Mond-Reihenfolge ihrer Nahme, der gespielte Zug die von der Suche gewaehlte. Das
  benachteiligt die Alternative eher (HERLEITUNG).
- Die Fortsetzung laeuft ueber den Einstieg der Oberflaeche (`ai_step_net_json`), nicht ueber die Arena-Schleife. Zwei
  bekannte Unterschiede: die Zusatzknoten einer Seite sind nach dem Laden des Zustands aus, bis sie selbst einmal gezogen hat
  (`engine/src/py.rs` Z.1238-1243), und das Tiling liest die Huellen-Knoepfe aus der Umgebung (Z.1388); dort sind sie 0 wie
  in der Champion-Spec. Beides trifft beide Arme gleich. Dass der Einstieg der Arena Zug fuer Zug gleicht, ist nicht geprueft.

## par.6 Kosten und Maschine

Stellungen in Runde 5 (Zaehllauf des Subagenten, nur Nachspielen): t164 277 `floor` (41 direkt, 236 Ueberlauf) und 107
`start_stone` aus 394 Brettern; t168 263 (67 / 196) und 104 aus 396 Brettern; eine Stellung verworfen. Zusammen 751
Stellungen, mit K = 4 und zwei Armen 6.008 Ausspielungen.

Gemessen im Probelauf neben anderer Last (GEBREMST): 2,8 s je Ausspielung, 1,3 s je Auswahl-Suche, 4 Prozesse. Daraus rund
5 CPU-Stunden (HERLEITUNG).

Die Suche ist sim-budgetiert, der Runde-5-Loeser ist in der Champion-Spec aus (`r5_net_solver` 0); im Spielpfad steht keine
Wanduhr. Die Sonde laeuft neben einer Offline-Sonde einer anderen Sitzung, ihre Laufzeit wird als GEBREMST gefuehrt.

## par.7 Ergebnis (2026-12-28)

Lauf: `tools/probes/floor_choice_twin_probe.py`, Artefakt `evaluations/artifacts/floor_choice_twin_probe_g4_champion_r5.json`.
751 Stellungen des Champions in Runde 5 aus 790 vollstaendig nachgespielten Brettern (t164 394, t168 396; 400 Partie-Paare),
je Stellung 4 Welten und 2 Arme: 6.008 Ausspielungen, kein Fehler, alle 751 gespielten Zuege woertlich im Log bestaetigt.
Wheel `mosaic_rust` 2.0.0, native Inferenz an. Laufzeit 4.532 s Wanduhr mit 6 Prozessen, 25.158 CPU-Sekunden, 4,16 s je
Ausspielung, GEBREMST (andere Sonde daneben).

### par.7a Verdikt nach par.4

D = Margin nach dem gespielten Zug minus Margin nach der Alternative, Punkte je Stellung, Mittel ueber die Stellungen der
Klasse, Standardfehler ueber 400 Partie-Paare.

| Klasse | Stellungen | je Brett | D | SE | z | 95-%-Intervall | eigene Punkte | Gegnerpunkte |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `floor` | 540 | 0,684 | +0,97 | 0,31 | +3,10 | +0,36 bis +1,59 | +0,65 | -0,32 |
| `start_stone` | 211 | 0,267 | +1,77 | 0,60 | +2,96 | +0,60 bis +2,94 | +1,28 | -0,49 |

**Beide Klassen: z >= +2, der gespielte Zug ist besser.** Die gewaehlte Strafe ist in Runde 5 ein lohnender Tausch; die Idee,
sie zu vermeiden, ist fuer Runde 5 widerlegt. In Punkten je Brett bringt die Wahl des Champions gegenueber dem Ausweichen
+0,66 (Leiste, Intervall +0,24 bis +1,08) und +0,47 (Startspielerstein, +0,16 bis +0,79).

Absolutes Niveau der Ausspielungen (eigene / Gegnerpunkte): `floor` 74,7 / 62,7 nach dem gespielten Zug, 74,1 / 63,0 nach der
Alternative; `start_stone` 75,9 / 64,2 und 74,6 / 64,7. Mittlere Leistenkosten des gespielten Zugs in `floor`: 1,64 Punkte.

### par.7b Beschreibend (traegt kein Urteil)

| Teilmenge | Stellungen | D | SE | z |
| --- | --- | --- | --- | --- |
| `floor`, direkt auf die Leiste | 108 | +0,72 | 0,32 | +2,25 |
| `floor`, Ueberlauf eines Reihenzugs | 432 | +1,03 | 0,38 | +2,68 |
| `floor`, t164 | 277 | +0,36 | 0,46 | +0,77 |
| `floor`, t168 | 263 | +1,62 | 0,41 | +3,95 |
| `start_stone`, t164 | 107 | +1,66 | 0,81 | +2,04 |
| `start_stone`, t168 | 104 | +1,88 | 0,88 | +2,15 |
| `floor`, Alternative ohne Mond-Reihenfolge | 414 | +1,36 | 0,32 | +4,28 |
| `start_stone`, Alternative ohne Mond-Reihenfolge | 178 | +2,04 | 0,67 | +3,07 |

- Die Grenze aus par.5 (die Alternative spielt die erste Mond-Reihenfolge) erklaert das Ergebnis nicht: wo die Alternative
  keine Reihenfolge zu waehlen hat, ist D groesser, nicht kleiner.
- Die zwei Arenen unterscheiden sich bei `floor` (+0,36 gegen +1,62, Differenz 1,26 bei SE 0,62). In t164 stammen mehr
  Stellungen aus der Sonnenphase (105 von 277 gegen 71 von 263, par.7c); je Phase zeigen beide Arenen in dieselbe Richtung.
- Die Auswahl-Suche waehlte in 486 von 540 (`floor`) und 179 von 211 (`start_stone`) Stellungen erneut den gespielten Zug.
  Mittlerer Suchwert Q: gespielt 0,712 gegen Alternative 0,693 (`floor`), 0,726 gegen 0,703 (`start_stone`).
- Streuung: Standardabweichung von D ueber die Stellungen 7,3 (`floor`) und 8,6 (`start_stone`); ueber die 4 Welten einer
  Stellung im Mittel 1,8 und 2,2. In 51 % bzw. 35 % der Stellungen ist das Ergebnis in allen 4 Welten gleich.
- Nachtraegliche Pruefung auf einen Auswahl-Fehler (die Alternative ist das hoechste Q unter den Kandidaten, auch bei
  wenigen Besuchen): wo es nur EINEN Kandidaten gab, also nichts auszuwaehlen war, ist D groesser, nicht kleiner (`floor`
  73 Stellungen +2,76, SE 0,64, z 4,29; `start_stone` 12 Stellungen +4,29, z 2,64). Nach Besuchen der Alternative geteilt:
  ab 40 Besuchen `floor` +0,58 (390 Stellungen, z 1,63) und `start_stone` +1,01 (137, z 1,41), darunter +1,98 (150, z 3,17)
  und +3,17 (74, z 3,11). Wenige Besuche heissen also, dass die Suche die Alternative frueh verworfen hat, und dort ist sie
  auch im Ausgang klar schlechter.
- Verdeckte Chips je Stellung in `floor`: 4 in 363, 3 in 114, 2 in 43, 1 in 18, 0 in 2 Stellungen. Die Chips werden also
  erst spaet aufgedeckt.

### par.7c Hinweis ohne Urteil: Ueberlauf in der Sonnenphase

Nachtraeglich nach der Quelle des gespielten Zugs geteilt (NICHT vorregistriert):

| `floor` nach Quelle | Stellungen | D | SE | z |
| --- | --- | --- | --- | --- |
| Mondbereich | 364 | +1,95 | 0,32 | +6,10 |
| Sonnenbereich (alles Ueberlauf) | 176 | -1,05 | 0,67 | -1,56 |

Der Vorteil des gespielten Zugs kommt aus der Mondphase. Fuer die 176 Ueberlauf-Zuege der Sonnenphase (0,22 je Brett) zeigt D
in die andere Richtung, ohne Nachweis; das Intervall -2,36 bis +0,26 entspricht -0,53 bis +0,06 Punkten je Brett. In beiden
Arenen gleich gerichtet (t164 -1,38, t168 -0,56). Hier wirkt die Grenze der Mond-Reihenfolge zugunsten des gespielten Zugs,
der wahre Wert kann also tiefer liegen. Das ist ein Hinweis fuer eine eigene Messung, kein Befund.

### par.7d Was daraus folgt

- Der Posten "Strafen am Rundenende" hat in Runde 5 keinen am Zug vermeidbaren Anteil aus gewaehlten Strafen: von den 1,1
  Punkten je Brett, die die Zwangsanteil-Sonde als Obergrenze nannte (par.1), ist im Mittel nichts zu holen; der Champion
  gewinnt durch diese Wahl.
- Der Startspielerstein in Runde 5 ist kein Fehler, obwohl er dort nur kostet: die Alternative ohne ihn ist im Mittel 1,77
  Punkte schlechter.
- In diesem Lauf nicht gemessen: Runde 2 bis 4 (Ergebnis in par.8f), und der erzwungene Teil, der vor dem Zug entsteht (par.9).
- Die Grenzen aus par.5 gelten weiter. Insbesondere spielt in beiden Armen dieselbe Suche weiter; ein Fehler, den Suche und
  Netz in der Fortsetzung gemeinsam machen, ist so nicht sichtbar.

### par.7e Sonde

`tools/probes/floor_choice_twin_probe.py` bleibt als Werkzeug (keine Ausfuehrungsdatei beruehrt, kein Knopf gebaut). Mit
`--rounds` laesst sie sich auf andere Runden richten; dort endet die Ausspielung aber erst am Partieende und das Ergebnis
haengt an der Fortsetzung ueber mehrere Runden (nicht getestet).

## par.8 Erweiterung auf Runde 2 bis 4 (vorregistriert 2026-12-28, vor dem Lauf)

Nutzer 2026-12-28, auf "offen bleiben Runde 2 bis 4 und der erzwungene Teil": *"miss das auch"*. Der erzwungene Teil hat eine
eigene, beschreibende Sonde (`tools/probes/forced_floor_origin_probe.py`); dieser Absatz betrifft nur Runde 2 bis 4.

### par.8a Was anders ist als in Runde 5

- **Die Ausspielung laeuft ueber mehrere Runden bis zum Partieende.** Die Endpunkte sind weiter exakt, aber die Fortsetzung
  ist lang: gemessen im Probelauf 63 / 51 / 28 s je Ausspielung ab Runde 2 / 3 / 4 (GEBREMST), gegen 4 s in Runde 5.
- **Eine Welt je Stellung (K = 1).** Bei festem Rechenaufwand tragen mehr Stellungen mehr als mehr Welten je Stellung. Die
  Welt (Beutel, Chips, unbekannter Stapel-Teil) ist fuer beide Arme dieselbe.
- **Rang der Kandidaten nach Besuchen, dann Q** (`--rank visits`). In Runde 2 bis 4 gibt es mehr Kandidaten (bis 64 im
  Probelauf); die Suche verteilt ihre Besuche in Stufen, und ein Q aus 8 Besuchen ist verrauscht. Gewaehlt wird darum der
  billigere Zug, den die Suche selbst am laengsten im Rennen hielt.
- **Die Alternative waehlt ihre Stapel-Reihenfolge.** Laesst ihre Nahme Steine auf einer kleinen Fabrik zurueck, bekommt jede
  erlaubte Reihenfolge eine Suche des danach Ziehenden, genommen wird die fuer den Nehmenden beste (`choose_stack_order`). In
  Runde 5 spielte die Alternative noch die erste Variante (par.5).
- **Reihenfolge und Protokoll:** die Stellungen laufen in Zufallsreihenfolge (fester Seed), jede fertige Stellung steht sofort
  im Zeilenprotokoll neben dem Artefakt; ein abgebrochener Lauf laesst sich fortsetzen (`--resume`).

### par.8b Umfang und Kosten

Zaehllauf (nur Nachspielen): t164 621 `floor` (172 direkt, 449 Ueberlauf) und 399 `start_stone` aus 394 Brettern; t168 641
(215 / 426) und 382 aus 396 Brettern; eine Stellung verworfen. Zusammen 2.043 Stellungen, 4.086 Ausspielungen. Geplant sind
ALLE; ausgewertet wird am Ende. Muss der Lauf vorher enden, wird der erreichte Teil als Zufallsstichprobe ausgewertet und
so benannt.

Kosten (HERLEITUNG aus dem Probelauf unter Last): rund 55 CPU-Stunden, mit 6 Prozessen rund 9 Stunden. Erwartete Schaerfe
(HERLEITUNG): die Probe-Stellungen streuen mit rund 16 Punkten, das gaebe einen Standardfehler um 0,45 (`floor`) und 0,6
(`start_stone`) Punkte je Stellung. Eine Einbusse von 0,3 Punkten je Brett (Schwelle aus par.4) waere damit NICHT
nachweisbar; aufgeloest wird nur ein Unterschied ab rund einem Punkt je Stellung.

### par.8c Leseregel

Wie par.4, je Klasse (`floor`, `start_stone`) gepoolt ueber Runde 2 bis 4 und beide Arenen, z ueber Partie-Paare:
z <= -2 der gespielte Zug ist schlechter; z >= +2 er ist besser; dazwischen kein Unterschied nachgewiesen, mit 95-%-Intervall.

Zusaetzlich vorregistriert, weil Runde 5 den Hinweis gab (par.7c): `floor` aus dem SONNENBEREICH (`floor_sun`). z <= -2
bestaetigt, dass diese Zuege verlieren; z >= +2 widerlegt den Hinweis; dazwischen bleibt er offen.

Beschreibend, ohne Urteil: je Runde, direkt gegen Ueberlauf, Mondbereich, je Arena.

Standard-Kennzahlen: eigene Punkte, Gegnerpunkte und Margin je Arm stehen im Artefakt. Reihen-, Spaltenauslastung und Punkte je
Wertungsplatte werden NICHT erfasst: die Sonde haelt je Ausspielung nur den Endstand fest, nicht das Brett.

### par.8d Vor dem Lauf gesehen

Probelauf 1 (18 Stellungen aus t168, Rang noch nach Q, Alternative mit erster Stapel-Reihenfolge): D im Mittel +10,4 Punkte,
Einzelwerte -20 bis +36, kein Fehler, Endstaende 33 bis 97 Punkte. Der grosse Mittelwert bei 18 Stellungen ist kein Befund;
er war der Anlass, die zwei Benachteiligungen der Alternative (Rang nach verrauschtem Q, erste Stapel-Reihenfolge) vor dem
Lauf abzustellen. Gegenprobe an den Runde-5-Daten: par.7b, letzter Punkt vor der Chip-Verteilung.

Probelauf 2 (10 Stellungen aus t164, Rang nach Besuchen, 6 Prozesse, 189 s, kein Fehler, Zeilenprotokoll geschrieben):
`floor` -7, -5, 0, +35, +54; `start_stone` +3, +3, -25, -2, +4. In diesem Lauf griff die Reihenfolge-Wahl noch nicht, weil
`valid_moves` je Nahme nur EINE Stapel-Reihenfolge nennt; die Sonde zaehlt die Umordnungen seitdem selbst auf. Geprueft an 38
Stellungen aus t164 (14 Partien): 4 mit Wahl (3 bzw. 6 Reihenfolgen), jede per Suche entschieden und auf einer Kopie
ausfuehrbar, 3,8 bis 6,7 s je Stellung; 34 ohne Wahl.

### par.8e Der Lauf geht an die zweite Maschine (Nutzer 2026-12-28)

Arbeitsanweisung: `tools/chains/floor_choice_twin_r234_remote.md`; Dateiliste mit Pruefsummen:
`data/floor_choice_twin_r234_remote_transfer.sha256` (Champion-Netz, beide Arena-Artefakte, Vergleichsreferenz).

- **Vergleichslauf vor dem Start (Pflicht):** die zweite Maschine spielt dieselben 10 Stellungen aus t164 und vergleicht sie
  Zeile fuer Zeile mit der Referenz der Hauptmaschine (`--check-against`, alles ausser den Zeitfeldern;
  `evaluations/artifacts/floor_choice_twin_probe_r234_reference.json.rows.jsonl`). Bei einer Abweichung startet der Lauf nicht.
- **Wheel:** auf der Hauptmaschine geben der Bau vom 2026-12-28 (installiert) und das eingefrorene Champion-Wheel dieselben
  10 Zeilen (Vergleich GRUEN, 0 Abweichungen); beide heissen 2.0.0, ihre Binaerdateien sind verschieden. Der Runde-5-Lauf
  (par.7) lief vor dem Bau vom 2026-12-28; mit welcher Binaerdatei, ist nicht festgehalten.
- **Lauf zu Lauf:** 9 der 10 Referenz-Zeilen (die ohne Reihenfolge-Wahl) sind gleich wie im Probelauf 2; die zehnte hat jetzt
  eine per Suche gewaehlte Reihenfolge (Differenz +24 statt -2).
- Referenzlauf: 432 s mit 6 Prozessen, 1.758 CPU-Sekunden, kein Fehler, GEBREMST (starke Nebenlast, keine Planungsgroesse).
- Ein vorzeitig beendeter Lauf ist eine Zufallsstichprobe nur INNERHALB der gerade laufenden Arena: t164 wird zuerst ganz
  ausgespielt, dann t168 (Einschraenkung zu par.8b).

### par.8f Ergebnis Runde 2 bis 4 (2026-12-29)

Artefakt `evaluations/artifacts/floor_choice_twin_probe_g4_champion_r234.json` (Zeilenprotokoll daneben), gerechnet auf der
zweiten Maschine. Abnahme: Pruefsummen beider Seiten gleich; Vergleichslauf GRUEN (10 Zeilen, 0 Abweichungen); 2.043 von 2.043
geplanten Stellungen, keine doppelt, 4.086 Ausspielungen, 0 Fehler, 0 Fortsetzungen; alle gespielten Zuege im Log bestaetigt;
Bretter 394 / 396 und Stellungen je Klasse wie in par.8b. Mittel, Standardfehler und z der drei Urteilsklassen sind aus dem
Zeilenprotokoll unabhaengig nachgerechnet und gleich.

**Verdikt nach par.8c.** D = Margin nach dem gespielten Zug minus Margin nach der Alternative, Punkte je Stellung,
Standardfehler ueber 400 Partie-Paare:

| Klasse | Stellungen | je Brett | D | SE | z | 95-%-Intervall | eigene Punkte | Gegnerpunkte |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `floor` | 1.262 | 1,60 | +1,92 | 0,45 | +4,32 | +1,05 bis +2,80 | +2,03 | +0,10 |
| `start_stone` | 781 | 0,99 | +3,39 | 0,68 | +5,00 | +2,06 bis +4,71 | +2,61 | -0,77 |
| `floor_sun` | 247 | 0,31 | -0,18 | 1,05 | -0,17 | -2,23 bis +1,88 | +0,58 | +0,76 |

- **`floor` und `start_stone`: z >= +2, der gespielte Zug ist besser.** Die Idee, gewaehlte Strafen zu vermeiden, ist damit auch
  fuer Runde 2 bis 4 widerlegt.
- **`floor_sun`: kein Unterschied nachgewiesen, der Hinweis aus par.7c bleibt offen.** Groesste vertraegliche Einbusse: untere
  Grenze mal Stellungen je Brett = rund 0,7 Punkte je Brett.

**Beschreibend, ohne Urteil:**

| Teilmenge | Stellungen | D | SE | z |
| --- | --- | --- | --- | --- |
| `floor` R2 / R3 / R4 | 327 / 425 / 510 | +2,40 / +2,39 / +1,23 | 1,10 / 0,81 / 0,57 | +2,19 / +2,96 / +2,14 |
| `start_stone` R2 / R3 / R4 | 230 / 284 / 267 | +3,32 / +3,88 / +2,92 | 1,52 / 1,08 / 0,91 | +2,18 / +3,58 / +3,20 |
| `floor` direkt / Ueberlauf | 387 / 875 | +1,84 / +1,96 | 0,80 / 0,55 | +2,31 / +3,56 |
| `floor` Mondbereich | 1.015 | +2,44 | 0,50 | +4,86 |
| `floor` t164 / t168 | 621 / 641 | +2,48 / +1,39 | 0,68 / 0,57 | +3,62 / +2,42 |
| `start_stone` t164 / t168 | 399 / 382 | +2,90 / +3,90 | 0,96 / 0,95 | +3,00 / +4,12 |
| `floor_sun` t164 / t168 | 133 / 114 | +1,32 / -1,92 | 1,47 / 1,48 | +0,90 / -1,30 |

- Absolutes Niveau (eigene / Gegnerpunkte): `floor` 73,5 / 66,5 nach dem gespielten Zug, 71,5 / 66,4 nach der Alternative;
  `start_stone` 75,4 / 67,0 und 72,8 / 67,8.
- Nachtraegliche Pruefung auf eine benachteiligte Alternative: wo die Alternative mindestens 40 Besuche hatte, bleibt der
  gespielte Zug vorn (`floor` +1,60, z 3,29, 1.110 Stellungen; `start_stone` +2,68, z 3,69, 652). Dasselbe gilt, wo sie keine
  Stapel-Reihenfolge zu waehlen hatte (+2,02, z 4,31 und +4,22, z 5,12) und wo es nur einen Kandidaten gab (+2,47, z 2,77,
  332 Stellungen und +7,06, z 2,28, 53).
- Nachtraeglich: wo die Auswahl-Suche NICHT erneut den gespielten Zug waehlte, ist kein Vorteil nachgewiesen (`floor` +0,91,
  z 0,76, 175 Stellungen; `start_stone` -1,08, z -0,63, 115).
- Streuung von D ueber die Stellungen 16,5 (`floor`) und 18,9 (`start_stone`) Punkte, die Vorab-Rechnung nahm rund 16 an.

**Grenzen.** Jede Stellung ist EINE Abweichung; Werte je Brett duerfen nicht zu einem Gesamtgewinn addiert werden, weil
mehrere Stellungen aus derselben Partie stammen und die Ausspielungen sich ueberdecken. In beiden Armen spielt dieselbe Suche
weiter (par.5): ein gemeinsamer Fehler von Suche und Netz bleibt unsichtbar. Reihen, Spalten und Punkte je Wertungsplatte sind
nicht erfasst (par.8c).

**Folge.** Kein Bau: gewaehlte Strafzuege sind in den Runden 2 bis 5 im Mittel kein Fehler, den man abstellen sollte. Runde 1 ist
nicht gemessen. Die Sonde bleibt als Werkzeug (par.7e).

Laufzeit: 37.232 s Wanduhr, 489.800 CPU-Sekunden, 16 Prozesse, GEBREMST (andere Programme offen).

## par.9 Herkunft der erzwungenen Strafzuege (beschreibend, 2026-12-28)

Keine Vorregistrierung und kein Urteil: die Sonde `tools/probes/forced_floor_origin_probe.py` spielt nur nach und zaehlt
(kein Netz, keine Suche). Artefakt `evaluations/artifacts/forced_floor_origin_g4_champion.json`, t164 und t168, 394 / 396
vollstaendig nachgespielte Partien, alle Runden, beide Seiten; Selbstpruefung gegen `arena_forced_floor_share.py` ohne
Abweichung. Laufzeit 965 s mit 3 Prozessen, 2.791 CPU-Sekunden, GEBREMST. "Erzwungen" heisst: kein erlaubter Steinzug kostet
weniger (Klassen `forced` und `only_other_move`). Einheit, wo nicht anders gesagt: Punkte je Brett-Runde (eine Seite in einer
Runde). Zahlenpaare: t164 / t168.

Regel dahinter (`docs/engine_manual.md`, Abschnitt Drafting, Z.130-136): die Runde endet erst, wenn die grosse Fabrik ganz
leer ist; jeden Stein muss also jemand nehmen.

### par.9a Keine Nullsumme

Die Vermutung "uebrige Steine muss jemand nehmen, die Staerke entscheidet nur, wer" traegt nicht:

- In 65 % der Partie-Runden hat KEINE Seite erzwungene Kosten, in 31 / 32 % genau eine, in 4 / 3 % beide.
- Die erzwungenen Kosten der beiden Seiten haengen ueber die Partie-Runden kaum zusammen (Korrelation -0,03 / -0,07).
- Summe beider Seiten je Partie-Runde 1,30 / 1,25 Punkte.

### par.9b Wo der Champion besser ist

Erzwungene Kosten je Brett: Champion 2,10 / 2,64, Champion-1 4,39, dieselbe Suche mit Huelle 0,5 3,59. Differenz je Partie
(Champion minus Gegner, Fehler ueber 200 Partie-Paare): -2,28 (SE 0,30) gegen Champion-1, -0,92 (SE 0,30) gegen die Huelle.

| Runde | Champion (t164) | Champion-1 | Differenz je Partie | Champion (t168) | Huelle 0,5 | Differenz je Partie |
| --- | --- | --- | --- | --- | --- | --- |
| R2 | 0,70 | 1,60 | -0,90 (SE 0,17) | 0,72 | 1,28 | -0,54 (SE 0,15) |
| R3 | 0,47 | 1,46 | -0,99 (SE 0,16) | 0,74 | 1,03 | -0,29 (SE 0,16) |
| R4 | 0,51 | 0,74 | -0,23 (SE 0,12) | 0,71 | 0,64 | +0,07 (SE 0,14) |
| R5 | 0,41 | 0,58 | -0,16 (SE 0,11) | 0,46 | 0,63 | -0,15 (SE 0,13) |

Der Vorsprung sitzt in Runde 2 und 3. Er kommt aus der HAEUFIGKEIT: erzwungene Zuege je Brett 0,87 / 1,01 beim Champion gegen
1,53 (Champion-1) und 1,30 (Huelle); die Kosten je erzwungenem Zug liegen naeher beieinander (2,40 / 2,61 gegen 2,87 / 2,77).
In Runde 1 kommt der Fall praktisch nicht vor (3 bis 4 Zuege je Arena und Seite).

### par.9c Tempo

Wer den letzten Steinzug der Runde macht, zahlt rund doppelt, bei allen vier Seiten:

| Seite | letzter Steinzug der Runde: ja | nein |
| --- | --- | --- |
| Champion (t164) | 0,55 (SE 0,05) | 0,30 (SE 0,04) |
| Champion (t168) | 0,69 (SE 0,06) | 0,37 (SE 0,04) |
| Champion-1 | 1,08 (SE 0,08) | 0,67 (SE 0,06) |
| Huelle 0,5 | 0,91 (SE 0,06) | 0,52 (SE 0,05) |

44 / 43 % der erzwungenen Zuege des Champions SIND der letzte Steinzug der Runde, 68 % der letzte eigene. Den letzten
Steinzug macht der Champion in 49 % der Brett-Runden; er weicht der Rolle also nicht aus, er zahlt in beiden Zellen weniger.
Wer den ERSTEN Steinzug macht, zahlt kaum anders (Champion 0,47 gegen 0,36 und 0,54 gegen 0,52).

### par.9d Vorlauf

"Freier Zug" = erlaubter Steinzug ohne Zuwachs auf der Leiste (der Startspielerstein zaehlt nicht mit). Champion, t164 / t168:

| eigene Steinzuege vor dem erzwungenen Zug | freie Zuege im Mittel | erlaubte Steinzuege | Anteil ohne freien Zug | spaeter erzwungene Farbe hatte ein freies Ziel |
| --- | --- | --- | --- | --- |
| 1 | 2,24 / 2,34 | 5,3 / 5,4 | 15 % | 42 / 47 % |
| 2 | 6,39 / 6,66 | 11,4 / 11,8 | 4 % | 65 / 67 % |
| 3 | 15,28 / 15,76 | 23,4 / 24,2 | 0 / 1 % | 83 / 86 % |

Vergleich am drittletzten eigenen Steinzug der Runde: Brett-Runden, die erzwungen enden, haben dort 4,48 freie von 8,7
erlaubten Zuegen; Brett-Runden ohne Zwang 9,74 / 10,35 von 14,8 / 15,5. Am vorletzten: 1,68 / 1,50 gegen 4,98 / 5,08. Die
Enge ist also schon drei eigene Zuege vor dem Rundenende sichtbar (rund halb so viele freie Zuege), nicht erst am Zug davor.
Die schwaecheren Seiten zeigen dasselbe Profil (ein Zug davor 2,36 / 2,19 freie Zuege); sie geraten nur oefter hinein.

### par.9e Was erzwungen wird

Je erzwungenem Zug des Champions: 1,94 / 1,98 Steine genommen, 1,27 / 1,35 davon auf der Leiste, 2,40 / 2,61 Punkte. 69 % gehen
direkt auf die Leiste, der Rest ist Ueberlauf. 17 / 20 % kosten 4 Punkte oder mehr. Der Startspielerstein ist in 3 / 2 % dabei.

### par.9f Lesung und Grenzen

- Die Zwangslage ist kein Verteilungsproblem zwischen den Seiten (par.9a) und entsteht nicht erst am Zug davor (par.9d). Sie
  haengt am Tempo (par.9c) und daran, wie viele freie Ziele die eigenen Reihen in den letzten drei Zuegen noch bieten.
- Ob ein FRUEHERER Zug des Champions die Zwangslage haette vermeiden koennen und im Ausgang besser gewesen waere, misst diese
  Sonde nicht. Das waere eine Zwillings-Messung am Zug VOR dem erzwungenen, mit einer Kontrollgruppe gleich spaeter Zuege ohne
  folgenden Zwang (nicht gebaut, nicht vorregistriert).
- "Erzwungen" und "frei" gelten relativ zu den Zuegen, die die Engine als erlaubt nennt (`valid_moves`); Mond-Nahmen stehen
  dort nur in der Form "alle obersten Steine der Farbe".
- Der Vergleich "endet erzwungen gegen nicht" ist ein Zusammenhang, keine Ursache: am letzten eigenen Zug ist die erzwungene
  Runde per Definition eng.
