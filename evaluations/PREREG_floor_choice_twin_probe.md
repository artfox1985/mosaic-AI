<!-- STATUS: ENTSCHIEDEN | Frage: Ist ein gewaehlter Strafzug des Champions in Runde 5 (Strafleiste oder Startspielerstein, obwohl ein billigerer Steinzug erlaubt war) im Ausgang schlechter als der beste billigere Steinzug? | Beleg: NEIN, der gespielte Zug ist besser (par.7): Leiste +0,97 Punkte Margin je Stellung (z 3,10; 540 Stellungen), Startspielerstein +1,77 (z 2,96; 211). Gewaehlte Strafen in Runde 5 zu vermeiden ist nach par.4 widerlegt. Nur Hinweis: Ueberlauf in der Sonnenphase -1,05 (z -1,56, par.7c). -->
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
- Nicht gemessen: Runde 2 bis 4 (par.2), und der erzwungene Teil, der vor dem Zug entsteht.
- Die Grenzen aus par.5 gelten weiter. Insbesondere spielt in beiden Armen dieselbe Suche weiter; ein Fehler, den Suche und
  Netz in der Fortsetzung gemeinsam machen, ist so nicht sichtbar.

### par.7e Sonde

`tools/probes/floor_choice_twin_probe.py` bleibt als Werkzeug (keine Ausfuehrungsdatei beruehrt, kein Knopf gebaut). Mit
`--rounds` laesst sie sich auf andere Runden richten; dort endet die Ausspielung aber erst am Partieende und das Ergebnis
haengt an der Fortsetzung ueber mehrere Runden (nicht getestet).
