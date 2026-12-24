<!-- STATUS: OFFEN | Frage: Sind die noch kommenden Legepunkte je Spalte und je Reihe schon aus dem Rumpf von g4-b01 lesbar (Lesekopf auf eingefrorenem Rumpf), bevor ein Wertkopf mit solchen Teilausgaengen gebaut wird? | Beleg: noch keiner; Design par.2-4, Leseregel par.4. -->
<!-- OFFEN: Sonde laufen lassen; Verdikt nach par.4; Gegenprobe par.5 zum Vortest -->
<!-- DASHBOARD: teile=spalten -->

# Prereg: Lesekopf-Vortest fuer Punkte je Spalte und Reihe

## par.1 Anlass

Nutzer-Entscheid 2026-12-24 ("Erst Punkte pruefen"). Der Entwurf des Spalten/Reihen-Wertkopfs zerlegt die erwartete
Rest-Marge in 24 Teile (noch kommende Legepunkte je Spalte und je Reihe, eigen und Gegner) plus Rest; Stufe 1 fuehrt die
Teile als lineare Ausgaenge derselben letzten Schicht. `PREREG_entity_line_completion_probe.md` par.7 hat gezeigt, dass
der Rumpf "Linie wird voll" schon linear lesbar traegt. Das beantwortet nicht, ob er auch die PUNKTE je Linie traegt:
die meisten Lauf-Punkte entstehen unterwegs, nicht aus vollen Linien (par.8 dort). Sind auch die Punkte schon linear
lesbar, lehrt Stufe 1 den Rumpf wenig Neues.

## par.2 Daten und Ziele

- Netze, Rumpfvektor, Saetze, Zustaende wie im Vortest: g4-b01 s1 und s2, Eingang von `value_head` (Breite 512), alle
  Records der Runden 1 bis 4; Lesekopf-Training auf g3-Val (jede 10. Datei nur Epochenwahl), Pruefung auf g4-Val. Die
  Rumpfvektoren des Vortests werden wiederverwendet (`logs/line_completion_probe_parts`), es wird kein Netz neu
  ausgewertet.
- Ziel je Zustand und Linie (24: eigene Spalten, eigene Reihen, Gegner Spalten, Gegner Reihen): die Legepunkte, die
  diese Linie von diesem Zustand bis zum Partieende noch einbringt. Zuordnung wie `placement_points`
  (`tools/probes/line_completion_probe.py`): ein senkrechter Lauf v > 1 zaehlt v zur Spalte des gelegten Steins, ein
  waagrechter h > 1 zaehlt h zu seiner Rasterzeile. Einzelsteine und Spezialfliesen gehoeren nicht zu den 24 Zielen.
- Alle 24 Linien je Zustand zaehlen (auch volle: ihr Ziel ist 0). Abnahme der Ziele: die Zuordnung zu den Zeilen der
  Rumpfvektoren wird an den gespeicherten Fuellstaenden und Runden des Vortests geprueft, sonst Abbruch.

## par.3 Vergleich

Fehlermass: mittlerer quadratischer Fehler in Punkten zum Quadrat je Linien-Beobachtung.

1. Zaehltabelle A: Mittel je Zelle Runde x Linienblock x Fuellstand (die Tabelle des Vortests).
2. Zaehltabelle B (Massstab der Leseregel): Mittel je Zelle Runde x Linie (24) x Fuellstand. Sie kennt auch, WELCHE
   Linie es ist; ein Lesekopf hat das ueber seinen Achsenabschnitt je Ausgang ohnehin.
3. Linearer Lesekopf und Lesekopf mit Zwischenschicht 256, Training wie im gueltigen Lauf des Vortests (bis zum
   Stillstand, 15 Epochen Geduld, Lernrate 3e-3, Batch 1.024), Verlust: quadratischer Fehler auf je Linie
   standardisierten Zielen.

Gewinn = Fehler Tabelle B minus Fehler Lesekopf, 95-%-Intervall aus dem Datei-Bootstrap (1.000 Ziehungen). Dazu
berichtet: Anteil des Fehlers von Tabelle B, den der Lesekopf entfernt; Aufschluesselung nach Runde und Linienblock.

## par.4 Leseregel (vorab)

Wie im Vortest, je Netz, beide Seeds muessen uebereinstimmen:

- **"Rumpf kennt es"**: Gewinn linear mit Intervall ueber 0 UND Zugewinn der Zwischenschicht hoechstens ein Viertel des
  linearen Gewinns. Folge fuer den Bau: Stufe 1 in der bestellten Form (Teile linear aus derselben Schicht, mit eigenem
  Verlust) bringt dem Rumpf kaum neues Lernsignal; der Bau wird in dieser Form nicht empfohlen.
- **"im Rumpf, aber nicht linear lesbar"**: Gewinn der Zwischenschicht ueber 0, die lineare Bedingung nicht erfuellt.
  Folge: ein Teil-Ziel mit linearem Ausgang wuerde den Rumpf umformen; der Bau ist damit begruendbar.
- **"Rumpf kennt es nicht"**: beide Gewinne nicht ueber 0. Folge: die Teil-Ziele waeren neues Lernsignal; der Bau ist
  begruendbar.

Die Regel sagt nichts ueber Spielstaerke; die misst nur die Arena.

## par.5 Gegenprobe zum Vortest

Die Zaehltabelle des Vortests (Tabelle A) kennt die Linie nicht; die zwei linken Spalten und die zwei obersten Reihen
werden aber viel oefter voll als die uebrigen (`docs/domain_knowledge.md` Abschnitt 7). Ein Teil des dort gemessenen
Gewinns kann also bloss "welche Linie" sein. Darum wird im selben Lauf das Ziel "voll am Partieende" noch einmal
gerechnet, linearer Lesekopf gegen Tabelle B. Bleibt der Gewinn mit Intervall ueber 0, steht das Verdikt des Vortests;
sonst wird es dort berichtigt.

## par.6 Grenzen

- "Lesbar" heisst vorhersagbar aus dem Rumpfvektor, nicht "vom Wertkopf oder der Suche genutzt".
- Ziele sind erreichte Punkte dieser Partien (Self-Play mit Erkundungszuegen), nicht erreichbare.
- Beide Seeds sehen dieselben Daten; Uebereinstimmung ist keine unabhaengige Bestaetigung der Datenlage.
