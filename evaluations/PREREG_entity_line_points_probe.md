<!-- STATUS: ENTSCHIEDEN | Frage: Sind die noch kommenden Legepunkte je Spalte und je Reihe schon aus dem Rumpf von g4-b01 lesbar (Lesekopf auf eingefrorenem Rumpf)? | Beleg: nach dem Buchstaben "Rumpf kennt es", der Betrag ist aber klein (par.7): der lineare Lesekopf entfernt 5 % des Fehlers der Zaehltabelle aus Runde, Linie und Fuellstand (8,60 auf 8,14 Punkte^2, 3,88 Mio. Beobachtungen, g4-Val). Die Gegenprobe par.5 haelt NICHT: "voll am Partieende" liest der Rumpf nicht besser als diese Tabelle (par.8). Der Vortest traegt weder fuer noch gegen den Bau. -->
<!-- OFFEN: keine -->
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

## par.7 Ergebnis (Lauf 2026-12-24)

Sonde `tools/probes/line_points_probe.py`, Artefakt `evaluations/artifacts/line_points_probe_g4-b01.json`. Laufzeit
257 s Wanduhr, 4 Threads, GEBREMST (GPU-Training der Kette g4-b15/b16 lief daneben). Abnahme der Ziele bestanden
(Fuellstaende, Runden und Dateien aller Zeilen gleich denen des Vortests).

**Grundmenge, gezaehlt:** Pruefung g4-Val, 161.657 Zustaende der Runden 1 bis 4 aus 100 Dateien, 3.879.768
Linien-Beobachtungen (Zustand mal 24 Linien); Training g3-Val, 164.569 Zustaende. Ziel im Mittel 3,91 Punkte je Linie,
Varianz 18,74.

| Netz | Fehler Tabelle A | Tabelle B | linear | Zwischenschicht | Gewinn linear gegen B [95 %] | Anteil entfernt |
| --- | --- | --- | --- | --- | --- | --- |
| s1 | 14,62 | 8,60 | 8,14 | 8,22 | +0,46 [+0,39; +0,53] | 5,4 % |
| s2 | 14,62 | 8,60 | 8,13 | 8,18 | +0,47 [+0,40; +0,54] | 5,4 % |

Einheit: Punkte zum Quadrat je Linien-Beobachtung; Intervall aus dem Datei-Bootstrap.

**Leseregel par.4: "Rumpf kennt es"**, beide Seeds (Gewinn linear ueber 0, die Zwischenschicht bringt nichts dazu,
sie liegt sogar leicht darunter: -0,09 / -0,05).

**Was die Regel nicht traegt (Mangel der Regel, erst am Ergebnis sichtbar):** sie fragt nur, ob der Gewinn ueber 0
liegt, nicht wie gross er ist. Gemessen ist:

- Die Zaehltabelle B allein erklaert 54 % der Streuung (18,74 auf 8,60); welche Linie es ist, traegt davon den
  groessten Teil (Tabelle A ohne Linie: 14,62).
- Der Rumpf legt linear lesbar nur 5 % darauf. Nach Block (s1): eigene Spalten 10 %, Gegner-Spalten 6 %, eigene
  Reihen 2 %, Gegner-Reihen -2 %. Nach Runde: 2,5 % / 5,7 % / 8,2 % / 4,9 %.
- Es bleibt ein Fehler von 8,1 Punkten zum Quadrat (rund 2,9 Punkte je Linie). Ob das Zufall der restlichen Partie ist
  oder Wissen, das dem Rumpf fehlt, kann ein Lesekopf auf dem eingefrorenen Rumpf nicht trennen: dafuer braeuchte es
  eine Obergrenze aus einem Netz, das auf diese Ziele trainiert wurde, also den Versuch selbst.
- Die Lesekoepfe sind nach 2 bzw. 1 Epoche am besten (Rueckhalt), danach passen sie sich nur noch an g3-Val an.

**Folgerung:** die in par.4 vorab notierte Folge "Bau in dieser Form nicht empfohlen" ist mit diesem Betrag nicht
gedeckt. Der Vortest zeigt, dass im Rumpf wenig ueber das Zaehlen hinaus linear lesbar ist; er zeigt nicht, ob mehr zu
holen waere. Er traegt weder fuer noch gegen den Bau.

## par.8 Gegenprobe zum Vortest: haelt nicht

Ziel "voll am Partieende", 3.870.457 Beobachtungen (Zustand mal offene Linie), Log-Verlust in nat:

| Netz | Tabelle A (Vortest) | Tabelle B (kennt die Linie) | linearer Lesekopf | Gewinn linear gegen B [95 %] |
| --- | --- | --- | --- | --- |
| s1 | 0,2525 | 0,1717 | 0,1778 | -0,0061 [-0,0079; -0,0044] |
| s2 | 0,2525 | 0,1717 | 0,1768 | -0,0051 [-0,0068; -0,0033] |

Der im Vortest gemessene Gewinn war fast ganz "welche Linie": eine Zaehltabelle, die die Linie kennt, ist so gut wie
der lineare Lesekopf, sogar knapp besser. Der Lesekopf mit Zwischenschicht lag im Vortest bei 0,1693 / 0,1694, also
knapp unter Tabelle B (Intervall dafuer nicht gerechnet). Das Verdikt "Rumpf kennt es" in
`PREREG_entity_line_completion_probe.md` par.7 ist damit berichtigt (dort par.9).
