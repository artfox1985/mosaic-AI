<!-- STATUS: OFFEN | Frage: Kennt der Rumpf von g4-b01 schon, welche Spalten und Reihen fertig werden (Lesekopf auf eingefrorenem Rumpf)? | Beleg: registriert 2026-12-24 vor dem Lauf; Vortest zum Spalten/Reihen-Wertkopf, Leseregel par.4. -->
<!-- OFFEN: Lesekopf-Sonde laufen lassen; Verdikt nach par.4 -->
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
