<!-- STATUS: ENTSCHIEDEN | Frage: Kennt der Rumpf von g4-b01 schon, welche Spalten und Reihen fertig werden (Lesekopf auf eingefrorenem Rumpf)? | Beleg: BERICHTIGT (par.9): NICHT ueber das Zaehlen hinaus. Der Gewinn aus par.7 (Log-Verlust 0,253 auf 0,178) entstand gegen eine Tabelle, die die Linie nicht kennt; gegen die Tabelle aus Runde, Linie und Fuellstand (0,172) ist der lineare Lesekopf nicht besser (3,87 Mio. Linien-Beobachtungen, g4-Val). -->
<!-- OFFEN: keine -->
<!-- DASHBOARD: teile=spalten -->

# Vortest: liest ein Lesekopf Spalten- und Reihenabschluesse aus dem Rumpf?

Registriert 2026-12-24, VOR dem Lauf. Nutzer 2026-12-24 auf die Frage, ob vor dem Bau eines Wertkopfs mit Ausgaengen
je Spalte und Reihe erst geprueft werden soll, ob der Rumpf die Abschluesse schon kennt: *"Erst Vortest"*.

## par.1 Frage und Nutzniesser

Idee des Nutzers: eine "Gedankenstuetze" im Netz, etwa "diese Spalte wird mit 60 % in Runde 3 fertig, mit 70 % in
Runde 4". Bevor ein Ausgang dafuer gebaut wird: steckt diese Information schon im Rumpf? Nutzniesser ist der Entwurf des
Spalten/Reihen-Wertkopfs (Folgeauftrag der g4-Koordination): kennt der Rumpf die Abschluesse, bringt ein Ausgang, der
nur mitlernt, wenig; kennt er sie nicht, ist er begruendet.

## par.2 Grundmenge, Merkmal, Ziele

- Netze `g4-b01s1`, `g4-b01s2`, eingefroren. Merkmal je Zustand: der Rumpfvektor, den der Wertkopf und die
  Rundenbloecke lesen (Eingang von `value_head`, `engine/py/neural_net.py` `shared`).
- Zustaende: alle Records der Runden 1 bis 4, Sicht des Spielers am Zug. Lesekopf-Training auf
  `data/window_entity_g3_val.txt` (100 Dateien; 10 davon, jede zehnte der sortierten Liste, nur fuer die Epochenwahl),
  Pruefung auf `data/window_entity_g4_val.txt` (100 Dateien). Beide Saetze hat das Netz nicht trainiert.
- Linien: 6 Spalten und 6 Reihen, eigenes Brett und Gegner (24 Linien). Voll = `col_fill` bzw. `row_fill` gleich 6
  (`engine/src/scoring.rs` `player_scoring_features`, in den Records als `score_geo`).
- Ziele je Linie, nur fuer Linien, die im Zustand noch nicht voll sind:
  `full_final` (voll am Partieende) und `full_next` (voll am Ende der FOLGERUNDE; in Runde 4 dasselbe wie am Partieende).

## par.3 Drei Vorhersagen

1. **Zaehltabelle (Vergleich):** Haeufigkeit aus dem Trainingssatz je (Ziel, Runde, Linienart Spalte/Reihe, Seite,
   aktueller Fuellstand 0 bis 5). Das ist, was man ohne Netz weiss.
2. **Linearer Lesekopf** auf dem Rumpfvektor (eine lineare Schicht, 48 Ausgaenge, logistischer Verlust).
3. **Kleiner Lesekopf mit einer Zwischenschicht** (256, ReLU) auf dem Rumpfvektor: zeigt, was nichtlinear noch im
   Rumpf steckt.

Masse auf g4-Val: Log-Verlust (Hauptgroesse, je Linien-Beobachtung), AUC, Eichung in Zehnteln. Unsicherheit:
Bootstrap ueber Val-Dateien (1.000 Ziehungen, Seed 20261224). Gewinn G = Log-Verlust der Zaehltabelle minus Log-Verlust
des Lesekopfs.

## par.4 Leseregel (je Ziel, beide Netz-Seeds muessen uebereinstimmen)

- **"Rumpf kennt es"**: G des linearen Lesekopfs hat ein 95-%-Intervall ganz ueber 0, UND der Lesekopf mit
  Zwischenschicht gewinnt gegenueber dem linearen hoechstens ein Viertel von dessen G dazu.
- **"im Rumpf, aber nicht linear lesbar"**: G des Lesekopfs mit Zwischenschicht ueber 0 (Intervall), und sein Zugewinn
  gegenueber dem linearen ist groesser als ein Viertel von dessen G (oder der lineare liegt nicht ueber 0).
- **"Rumpf kennt es nicht"**: bei keinem der beiden Lesekoepfe liegt das Intervall von G ueber 0.
- Zwei Ziele, also zwei Aussagen; die Schwelle "ein Viertel" ist eine Setzung.

Folge fuer den Bau (Vorschlag): bei "kennt es" bekommt der Spalten/Reihen-Kopf keinen Rueckenwind aus diesem Test;
bei "kennt es nicht" ist ein Abschluss-Ausgang die naheliegende Form der Gedankenstuetze.

## par.5 Grenzen

- Ein Lesekopf zeigt, was im Rumpf STEHT, nicht, was ein mittrainierter Ausgang dem Rumpf beibringen koennte; es gibt
  keine bekannte Obergrenze fuer G.
- Die Ziele sind "so oft schafft es der Erzeuger" (g3-b31 bzw. g2-b90), nicht "erreichbar".
- Ob die Suche oder der Wertkopf das Wissen NUTZT, misst dieser Test nicht.
- Training (g3-Val, Erzeuger g2-b90) und Pruefung (g4-Val, Erzeuger g3-b31) stammen von verschiedenen Spielern; das
  trifft Zaehltabelle und Lesekoepfe gleich.

## par.6 Beigabe (Beschreibung, kein Verdikt)

Aus denselben Records: Anteil der Endpunkte je Quelle (waagrechte Laeufe, senkrechte Laeufe, Einzelsteine,
Spezialfelder, Rest = Endwertung der Platten minus Strafen und Stapelzuege), Mittel je Spieler und Partie auf g4-Val;
dazu der Anteil der Linien, die am Partieende voll sind.

## par.7 Ergebnis (Lauf 2026-12-24)

Sonde `tools/probes/line_completion_probe.py`, Artefakt `evaluations/artifacts/line_completion_probe_g4-b01.json`.
Laufzeit: Rumpfvektoren und Ziele 568 s Wanduhr im ersten Lauf (4 Threads, GPU), Auswertung des gueltigen Laufs 201 s;
beides GEBREMST (CPU-Arena und GPU-Arbeiten daneben).

**Abweichung vom ersten Lauf (Mangel der Sonde, kein Befund):** der erste Lauf trainierte die Lesekoepfe fest 30 Epochen.
Der lineare Lesekopf war damit nicht ausgelernt (beste Epoche = letzte, Log-Verlust 0,392 und damit schlechter als die
Zaehltabelle); die Leseregel haette daraus "nicht linear lesbar" gemacht. Gueltig ist der zweite Lauf auf denselben
Rumpfvektoren: Training bis zum Stillstand auf den Rueckhalte-Dateien (15 Epochen ohne Verbesserung, Lernrate 3e-3,
Batch 1.024); der lineare Lesekopf endet in Epoche 53 (s1) bzw. 44 (s2). Ziele, Vergleich und Leseregel unveraendert.
Das Artefakt des ersten Laufs liegt als `line_completion_probe_g4-b01_run1_undertrained.json` daneben.

**Grundmenge, gezaehlt:** Pruefung auf g4-Val, 161.657 Zustaende der Runden 1 bis 4 aus 100 Dateien, 3.870.457
Linien-Beobachtungen (Zustand mal offene Linie); Training auf g3-Val, 164.569 Zustaende. Rumpfbreite 512. Anteil
"voll am Partieende" unter den offenen Linien 10,8 %, "voll am Ende der Folgerunde" 3,7 %.

| Ziel | Netz | Log-Verlust Tabelle | linear | Zwischenschicht | Gewinn linear [95 %] | Zugewinn Zwischenschicht | AUC Tab. / lin. / Zw. |
| --- | --- | --- | --- | --- | --- | --- | --- |
| voll am Partieende | s1 | 0,2525 | 0,1778 | 0,1693 | +0,0747 [+0,0705; +0,0786] | +0,0086 | 0,860 / 0,950 / 0,953 |
| voll am Partieende | s2 | 0,2525 | 0,1768 | 0,1694 | +0,0757 [+0,0715; +0,0797] | +0,0074 | 0,860 / 0,951 / 0,953 |
| voll Ende Folgerunde | s1 | 0,0824 | 0,0816 | 0,0688 | +0,0008 [-0,0010; +0,0025] | +0,0128 | 0,958 / 0,972 / 0,975 |
| voll Ende Folgerunde | s2 | 0,0824 | 0,0811 | 0,0688 | +0,0013 [-0,0004; +0,0030] | +0,0123 | 0,958 / 0,972 / 0,975 |

Einheit: nat je Linien-Beobachtung; Intervall aus dem Datei-Bootstrap.

**Leseregel par.4:**

- **Voll am Partieende: "Rumpf kennt es"**, beide Seeds. Der lineare Gewinn liegt klar ueber 0, die Zwischenschicht
  bringt 10 bis 12 % davon dazu (Schwelle ein Viertel). Der Gewinn ist frueh am groessten: Runde 1 +0,125, Runde 2
  +0,089, Runde 3 +0,060, Runde 4 +0,034 (s1). Eichung des linearen Lesekopfs: im mittleren Bereich etwas zu
  vorsichtig (sagt 0,25, es treten 0,36 ein; sagt 0,45, es treten 0,54 ein), ab 0,65 passend.
- **Voll am Ende der Folgerunde: "im Rumpf, aber nicht linear lesbar"**, beide Seeds, bei kleinem Betrag: der lineare
  Lesekopf liegt gleichauf mit der Zaehltabelle, die Zwischenschicht holt +0,013. In Runde 1 bis 3 ist die Zaehltabelle
  kaum zu schlagen (Log-Verlust 0,001 / 0,029 / 0,089), weil eine Linie dort fast nie in der Folgerunde voll wird; in
  Runde 4, wo beide Ziele zusammenfallen, gewinnt der lineare Lesekopf +0,032.

**Lesart:** der Rumpf weiss schon ab Runde 1 deutlich mehr darueber, welche Spalten und Reihen fertig werden, als Runde
und Fuellstand hergeben, und zwar linear lesbar. Die "Gedankenstuetze" als Ausgang, der nur mitlernt, haette wenig Neues
zu lehren. Offen bleibt (par.5): ob Wertkopf und Suche dieses Wissen nutzen, und ob "erreicht" hier "erreichbar"
unterschaetzt.

## par.8 Beigabe: woher die Punkte kommen

Mittel je Spieler und Partie, 2.000 Spieler-Partien je Satz; die Zerlegung ging in allen Partien ohne Abweichung vom
gebuchten Punktestand auf (0 Schritte).

| Quelle | g4-Val Punkte | Anteil | g3-Val Punkte | Anteil |
| --- | --- | --- | --- | --- |
| senkrechte Laeufe (Spalten) | 28,8 | 46 % | 24,7 | 47 % |
| waagrechte Laeufe (Reihen) | 25,8 | 41 % | 22,7 | 43 % |
| Spezialfelder | 6,2 | 10 % | 5,4 | 10 % |
| Einzelsteine ohne Nachbarn | 4,3 | 7 % | 4,7 | 9 % |
| Rest (Plattenwertung minus Strafen und Stapelzuege) | -7,1 | -11 % | -10,1 | -19 % |
| Endstand | 62,9 | | 52,5 | |

Der Rest zaehlt ab den 5 Startpunkten (Endstand = 5 + Summe der Zeilen). Am Partieende sind 11,1 % der Linien voll
(g3-Val 7,8 %): die Lauf-Punkte entstehen ueberwiegend unterwegs, nicht aus fertigen Linien.

## par.9 Berichtigung (2026-12-24): das Verdikt aus par.7 haelt nicht

Die Zaehltabelle aus par.3 kennt Runde, Linienblock und Fuellstand, aber nicht, WELCHE Linie es ist. Voll werden fast
nur die zwei linken Spalten und die zwei obersten Reihen (`docs/domain_knowledge.md` Abschnitt 7), und ein Lesekopf
kennt die Linie ueber seinen Achsenabschnitt je Ausgang. Die Gegenprobe (`PREREG_entity_line_points_probe.md` par.5
und par.8) rechnet dasselbe Ziel gegen eine Tabelle aus Runde, Linie und Fuellstand:

- "voll am Partieende": Tabelle mit Linie 0,1717, linearer Lesekopf 0,1778 (s1) / 0,1768 (s2); Gewinn -0,0061
  [-0,0079; -0,0044] / -0,0051 [-0,0068; -0,0033] nat je Beobachtung, 3.870.457 Beobachtungen.
- Der Lesekopf mit Zwischenschicht (0,1693 / 0,1694) liegt knapp unter dieser Tabelle; ein Intervall dafuer ist nicht
  gerechnet.

**Berichtigtes Verdikt:** der Rumpf traegt "Linie wird voll" nicht linear lesbar ueber das hinaus, was Runde, Linie und
Fuellstand hergeben. Die Lesart in par.7 ("weiss schon ab Runde 1 deutlich mehr") und der Satz, eine Gedankenstuetze
haette wenig Neues zu lehren, sind zurueckgenommen. Fuer "voll am Ende der Folgerunde" ist die Gegenprobe nicht
gerechnet; das Verdikt dort stand ohnehin bei "kaum ueber das Zaehlen hinaus". par.8 (Punktquellen) bleibt gueltig.
