# Lagebericht g3: Abstand zu Elo 2000 und naechster Hebel (2026-12-15)

**Abstand zu 2000:** Champion Tessa 1671 [1619; 1726], also 329 Leiter-Elo. Bester Entity-Stand g3-b08 steht NICHT im
Register; ueber die Kette g2-b87 gerechnet rund 1866, Abstand rund 135 Elo oder 8 bis 9 Punkte je Partie (HERLEITUNG).
**Groesster Posten:** das Mittelspiel R2 bis R4: g3-b01 holt dort gegen Tessa +0,90 / -0,21 Punkte je Partie (n 50 / 90
Partien, kein Vorsprung nachweisbar), waehrend R1 und R5 zusammen +6,5 / +6,6 liefern.
**Hebel dafuer:** Arm S (`two_pass_symmetric` 1), im Spiel belegt mit +5,33 (z 9,4) am Netz g2-b87, Gewinn in R3 bis R5;
an g3-b08 und unter Netz-Tiling ungemessen.

**MOMENTAUFNAHME, Stand 2026-12-16 (Vermerk 2026-12-20).** Seither ueberholt, nachgelesen im Kopf von
`evaluations/PREREG_entity_g4_experiment_plan.md`: Champion ist g3-b18s2 (Elo 1885 [1825; 1947] gegen Tessa 1672,
par.11c), der Abstand zu 2000 also rund 115 statt 329; der Kopf-Ast ist gemessen (g3-b18 gegen g3-b06 +1,40, z 2,27,
par.9a-3); das g4-Fenster ist vorregistriert (52.000, Erzeuger g3-b30 bedingt, par.11d). Die drei Kopfzeilen, die
Rangliste (3.3) und der Versuchsplan (Abschnitt 6) geben den Stand VOR diesen Ergebnissen wieder und sind nicht
nachgezogen; massgeblich fuer g4 ist die Prereg. Unberuehrt davon bleiben die Log-Lesung (2.4) und die Herleitungen
zu J1, J3 und J6, soweit sie nicht inzwischen gemessen sind (nicht geprueft).

Ablauf `/mosaic-generation-gap-report`. Reine Lese- und Auswertearbeit, kein Messlauf, kein Build. Nichts hiervon ist
registriert; der Versuchsplan (Abschnitt 6) wird erst ueber `/mosaic-prereg` in `PREREG_entity_g4_experiment_plan.md`
verbindlich. Vorbericht: `tools/chains/entity_gap_report_g2.md` (2026-12-10).

## 0. Pruefstand

- **Selbst nachgerechnet in dieser Sitzung** (aus den Artefakten unter `evaluations/artifacts/`): die Tessa-Marken in
  Abschnitt 1 (Margin und Block-SE aus `per_pair_scores`), alle Rundensalden, Kennzahlen und Plattenpunkte in
  Abschnitt 2, die Siegzahlen der Plan-T-Arenen (aus `plan_t_factorial_summary_s12.json`).
- **Im Register gelesen** (`python tools/elo_tracker.py report`, in dieser Sitzung gelaufen): Tessa und g2-b87.
- **An der Prereg-Stelle gelesen, nicht nachgerechnet:** alles mit Fundstelle in Abschnitt 3 und 5.
- **HERLEITUNG:** jede Elo-Zahl fuer g3, Abschnitt 4, erwarteter Nutzen, Fallzahlen und Kostensummen.
- **Stoerung:** der Elo-Bericht lief rund zwei Minuten neben der Arena t76 (S4+ST gegen g3-b01, Start 08:45). Das
  ST-Budget ist ein Knotenbudget, keine Wanduhr (`engine/src/tiling_enumeration.rs:138`, `nodes_used`), die Partien
  sind also nicht beruehrt; die Laufzeit von t76 ist GEBREMST zu markieren.

## 1. Abstand

**Champion:** Tessa = `v35-b16_brierbest`, Elo **1671 [1619; 1726]**, Leitersegment 2, 3.190 Partien im Register
(Elo-Bericht dieser Sitzung; die 1660 des Vorberichts stammten aus dem nicht konvergierten Fit,
`tools/elo_tracker.py:392-398`). 2000 liegt 329 Leiter-Elo darueber. Die Entity-Linie hat keinen Champion.

**Im Register:** g2-b87s1 1710 [1648; 1772], g2-b87s2 1702 [1640; 1764] (je 800 Partien). Kein g3-Stand ist
eingetragen; `evaluations/elo_history.csv` endet bei g2-b87 (2026-12-11).

**Tessa-Marke von g3: nur die Tor-Arenen von g3-b01, frueh gestoppt** (`gate_g3-b01s1_vs_tessa_live_s20268713.json`,
`gate_g3-b01s2_vs_tessa_live_s20268723.json`; @400, nativ, zwei Paesse, SPRT p0 0,5 / p1 0,65; Einheit Punkte je Partie,
g3-b01 minus Tessa; Bloecke zu 5 Paaren):

| | Partien | Siege | Margin | SE | Bloecke | z |
|---|---|---|---|---|---|---|
| g3-b01s1 | 50 | 37 : 13 | +9,50 | 2,71 | 5 | 3,51 |
| g3-b01s2 | 90 | 58 : 32 | +6,16 | 1,00 | 9 | 6,17 |
| g2-b87s1, dieselben ersten 25 Paare | 50 | 28 : 22 | +3,80 | 2,82 | 5 | 1,35 |
| g2-b87s2, dieselben ersten 45 Paare | 90 | 47 : 43 | +0,04 | 1,99 | 9 | 0,02 |

- Die Margin am Stoppunkt ist nach oben verzerrt (Stopp beim Ueberqueren der Schranke,
  `PREREG_entity_g3_experiment_plan.md` par.11). Als Zahl taugt sie nicht, als Tor schon.
- Gepaart auf denselben Seeds liegt g3-b01 +5,7 / +6,1 ueber g2-b87; direkt gemessen sind +5,00 (SE 0,45, 160 Bloecke,
  Plan T Zelle b01). Die Kette traegt hier also, anders als bei g2-b87 gegen g2-b28 im Vorbericht (HERLEITUNG, n klein).
- **Regel "Tessa geschlagen"** (Block-z der Siegquote ab +1,96 bei mindestens 400 Partien,
  `PREREG_entity_search_generations.md` par.7): fuer g3 formal NICHT gemessen, weil keine Arena 400 Partien hat.
- **Befund Nr. 1: fuer die beste Zelle g3-b08 gibt es keine Arena gegen `tessa_live`.** Vorgesehen ist sie als
  Abschluss von Plan T (g3-Plan par.6 und par.13a, "beste Zelle b08 mit bester Plan-S-Spec"), Start nur auf Wort des
  Nutzers. Kosten rund 3.200 s je Seed (g2-b87 gegen Tessa, 8,0 s je Partie, Vorbericht Abschnitt 6).

**Generationsschritt, direkt gepaart gegen den Erzeuger g2-b87** (Plan T, je Zelle 1.600 Partien, 160 Bloecke;
`plan_t_factorial_summary_s12.json`):

| Stand | Siege | Siegquote | Margin (SE) | Elo-Abstand (HERLEITUNG aus der Quote) |
|---|---|---|---|---|
| g3-b01 (26.000, Rezept wie g2) | 975 : 625 | 0,609 | +5,00 (0,45) | +77 |
| g3-b08 (52.000, Form-Ziel, Chip, Weight Decay) | 1.145 : 455 | 0,716 | +10,12 (0,41) | +160 (Seed 1 +169, Seed 2 +151) |

**In Elo (HERLEITUNG, Kette aus zwei Kanten, kein Registereintrag):** g2-b87 rund 1706 plus 160 ergibt fuer g3-b08
rund **1866**; die Unsicherheit ist mindestens die von g2-b87 (plus/minus 62) und die der Kette. g3-b01 kaeme so auf
1783, direkt gegen Tessa auf 1801 (0,679 aus 140 Partien, nach oben verzerrt). Abstand von g3-b08 zu 2000 damit rund
**135 Elo**, bei 15 bis 16 Elo je Punkt Margin (160 Elo auf 10,12 Punkte, 77 auf 5,00) rund 8 bis 9 Punkte je Partie.

## 2. Zerlegung

### 2.1 g3-b01 gegen Tessa (einzige direkte Messung; n = 50 / 90 Partien, frueh gestoppt)

Quelle: `gate_g3-b01sN_vs_tessa_live_*_rounds.json`, `_columns.json`, `_plate_points.json`. Grundmenge Bretter je
Modell und Runde, gepaart in der Partie; Einheit Punkte je Brett und Runde; Vorzeichen hier g3-b01 minus Tessa (die
Artefakte fuehren Tessa minus g3-b01).

| | R1 | R2 | R3 | R4 | R5 | Summe Runden | Endwertung (Platten) | Endstand |
|---|---|---|---|---|---|---|---|---|
| Seed 1 (z) | +1,88 (6,0) | +0,90 (0,7) | -0,38 (0,4) | +0,38 (0,4) | +4,62 (4,3) | +7,40 | +2,10 [+0,25; +3,95] | +9,50 |
| Seed 2 (z) | +2,27 (10,6) | -0,64 (1,2) | -0,18 (0,3) | +0,61 (0,7) | +4,29 (3,2) | +6,34 | -0,19 [-1,55; +1,17] | +6,16 |
| zum Vergleich g2-b87 s1 / s2, 400 Partien | +1,50 / +1,36 | -0,18 / -0,12 | -0,72 / -2,24 | -0,27 / -1,32 | +2,70 / +2,85 | +3,03 / +0,53 | | +3,76 / +0,84 |

**Die drei groessten Posten:**
1. **Runde 5, Vorsprung +4,62 / +4,29.** Darin Tiling-Punkte +1,68 / +3,26, Spezialpunkte +1,30 / +1,86 (z 2,1 / 6,9).
2. **Runde 1, Vorsprung +1,88 / +2,27.** Tessa zahlt in R1 +1,30 / +1,12 mehr Strafe (z 5,2 / 8,2); g3-b01 holt dazu
   +0,44 / +0,79 Tiling-Punkte.
3. **Runden 2 bis 4, kein Vorsprung: +0,90 / -0,21** (keine Runde mit |z| ueber 1,2). Das ist der groesste Posten OHNE
   Ertrag: drei von fuenf Runden tragen nichts zum Endstand bei. In R3 liegt `floor_tiles` bei g3-b01 um +1,06 / +1,60
   hoeher als bei Tessa (z 3,6 / 3,7; Slot-Strafpunkte, 2.4), die Rundenstrafe um +1,22 / +1,24 (z 3,5 / 2,4).

Einen Rueckstands-Posten gegen Tessa gibt es bei g3-b01 nicht mehr. Im Vorbericht lag g2-b28 in R2 bis R4 noch
-1,93 / -2,44 zurueck.

### 2.2 g3-b08 gegen den Erzeuger g2-b87 (vier Arenen zu 400 Partien, feste Laenge)

Quelle: `plan_t_t41_p2_g3-b08s1_s2026135{1,2}_*.json`, `plan_t_t49_p2_g3-b08s2_s2026135{3,4}_*.json`; Vorzeichen g3-b08
minus g2-b87. Zum Vergleich die Zelle b01 (`plan_t_t34_*`, `plan_t_t42_*`), Mittel ueber je vier Arenen.

| Netto je Runde | R1 | R2 | R3 | R4 | R5 | Summe Runden | Platten | Endstand |
|---|---|---|---|---|---|---|---|---|
| g3-b08, vier Arenen | +0,48 / +0,39 / +0,22 / +0,34 | +0,86 / +1,78 / +0,12 / +0,15 | +1,20 / +1,56 / +1,76 / +2,71 | +3,17 / +3,85 / +3,01 / +3,03 | +2,28 / +1,55 / +1,72 / +1,64 | | | |
| g3-b08, Mittel | +0,36 | +0,73 | +1,81 | +3,27 | +1,80 | +7,96 | +2,17 | +10,12 |
| g3-b01, Mittel | +0,64 | +0,10 | +0,64 | +1,12 | +1,51 | +4,01 | rund +1,0 | +5,00 |
| b08 minus b01 (indirekt, gleicher Gegner, gleiche Seeds) | -0,28 | +0,63 | +1,17 | +2,15 | +0,29 | +3,95 | rund +1,2 | +5,12 |

Der Schritt von b01 auf b08 sitzt zu drei Vierteln in R3 und R4, also genau im Posten 3 aus 2.1. Ob b08 damit auch
GEGEN TESSA im Mittelspiel vorn liegt, ist nicht gemessen (Befund Nr. 1). In R2 von Seed 2 gewinnt b08 nichts
(+0,12 / +0,15) und hat +0,70 / +0,63 mehr `floor_tiles` (Slot-Strafpunkte, 2.4) als der Erzeuger (z 3,1 / 4,3).

### 2.3 Die sechs Standard-Kennzahlen, Mittel je Brett

| Kennzahl | g3-b01 / Tessa, Seed 1 (n 50) | g3-b01 / Tessa, Seed 2 (n 90) | g3-b08 / g2-b87, vier Arenen (n 400 je Seite) |
|---|---|---|---|
| Reihen: Fuellung (Summe) / volle Reihen | 18,54 / 17,84; 0,18 / 0,14 | 18,67 / 17,64; 0,12 / 0,06 | 18,87 bis 19,06 / 17,77 bis 17,95; 0,18 bis 0,25 / 0,10 bis 0,14 |
| Reihen: lange Reihen begonnen / vollendet | 3,90 / 4,56; 3,00 / 3,16 | 3,94 / 4,74; 3,08 / 3,32 | 4,08 bis 4,12 / 4,05 bis 4,15; 3,05 bis 3,10 / 3,02 bis 3,09 |
| Spalten: volle / max. Hoehe / >= 4 / >= 3 | 0,94 / 0,84; 5,62 / 5,60; 2,50 / 2,30; 3,48 / 3,28 | 0,99 / 1,12; 5,60 / 5,83; 2,41 / 2,32; 3,48 / 3,17 | 1,10 bis 1,15 / 0,88 bis 0,94; 5,74 bis 5,76 / 5,61 bis 5,67; 2,44 bis 2,50 / 2,25 bis 2,34; 3,48 bis 3,56 / 3,17 bis 3,33 |
| Strafleiste gesamt (`total_floor`) | 10,02 / 8,82 | 9,64 / 7,02 | Seed 1: 8,53 / 9,25 und 8,21 / 9,43; Seed 2: 9,37 / 8,82 und 9,10 / 8,59 |
| Strafe in Punkten (`penalty_log`, mit Startspieler-Marker) | -13,94 / -14,90 | -13,49 / -13,18 | -13,18 bis -14,72 / -13,36 bis -14,46 |
| Eigene Punkte | 65,82 / 56,32 | 62,66 / 56,50 | 64,96 bis 68,04 / 55,37 bis 56,53 |
| Margin | +9,50 | +6,16 | +9,09 bis +11,51 (je Arena) |

**Punkte je Wertungsplatte** (gepaart, Punkte je Partie mit aktivem Kriterium, KI 95 %):
- g3-b01 minus Tessa: nur Horizontale Reihen in Seed 2 mit KI ohne 0 (+0,53 [+0,03; +1,03]); Mehrfarbige Felder
  +2,23 [-0,20; +4,66] / +0,89 [-1,14; +2,93], Spezialfelder -0,75 [-3,35; +1,85] / -1,22 [-2,46; +0,02], Vertikale
  +3,00 [-0,49; +6,49] / -0,70 [-2,73; +1,33]. Bei n 12 bis 40 Partien je Kriterium nicht aufloesbar.
- g3-b08 minus g2-b87 (vier Arenen): Vertikale Reihen +1,97 / +1,51 / +1,92 / +1,09, Spezialfelder +1,10 / +1,61 /
  +1,31 / +1,80, Eckplatten +0,69 / +1,17 / +0,36 / +0,76; Platten gesamt +1,83 bis +2,37 (alle KI ohne 0).

**Lesart (HERLEITUNG):**
- Spalten: g3-b08 baut +0,21 volle Spalten mehr als sein Erzeuger und holt die meisten Plattenpunkte ueber Vertikale
  Reihen. Gegen Tessa ist g3-b01 bei den vollen Spalten nicht vorn (0,94 / 0,99 gegen 0,84 / 1,12). Gemessen am
  Leitstern ist g3-b08 der erste Entity-Stand mit einem Spaltenfortschritt gegen seinen Vorgaenger.
- Strafleiste: rund 9 Einheiten `total_floor` und 13 bis 15 Strafpunkte je Brett sind der groesste negative Posten im
  absoluten Punktestand (rund ein Fuenftel der eigenen Punkte). In Punkten zahlt g3-b01 nicht mehr als Tessa, es
  legt aber mehr Steine ab und zahlt sie in R3 statt in R1.

**Fehlt:** die Verteilung der Zugziele je Reihe (wie im Vorbericht nicht neu gerechnet). Die Einheit von
`total_floor` ist nicht geprueft (Abschnitt 9).

### 2.4 Lesung der Partielogs (Nachtrag 2026-12-15, auf den Einwand "die Ideen sind mager")

Selbst gerechnet aus den `games`-Logs der Arenen, Skripte `tools/probes/arena_game_log_mechanisms.py` und
`tools/probes/arena_start_stone_and_floor_anatomy.py` (reine Log-Parser). Gegenprobe: Summen Tiling, Spezial und
Strafe je Brett treffen die Werte der `_plate_points.json` (60,55 gegen 60,47 / 60,64; 6,66; 13,30). Grundmenge:
g3-b08 gegen g2-b87 je Seed 800 Partien, g2-b87 gegen Tessa je Seed 400 Partien; Einheit Punkte je Brett bzw. je
Partie, wo nicht anders gesagt. Alles BESCHREIBEND, keine Kausalaussage.

1. **Die Strafe ist zu gut einem Drittel der Preis des Startsteins.** g3-b08s1: Strafe 13,30 je Brett = 6,89 aus den
   Slots der Strafleiste (-1 / -2 / -3 / -4, `docs/engine_manual.md:183`) + rund 4,9 aus 2,47 Startsteinen zu -2
   (ebd. `:185`) + rund 1,5 Rest (Herkunft nicht zugeordnet). 4,48 Steine je Brett und Partie; je Brett-Runde 0 Steine
   in 46 %, 1 in 32 %, 2 in 14 %, 3 und mehr in 8,4 %.
2. **Der Startstein der Vorrunde geht mit einem grossen Vorteil in der Folgerunde einher.** Saldo-Differenz der
   Folgerunde (Fokus minus Gegner), je nachdem, wer den Stein nahm; Unterschied der beiden Faelle:

   | Stein genommen in | g3-b08s1 | g3-b08s2 | g2-b87s1 gegen Tessa | g2-b87s2 gegen Tessa |
   |---|---|---|---|---|
   | R1 | +1,74 | +0,99 | +1,32 | +1,10 |
   | R2 | +2,34 | +2,85 | +2,11 | +2,91 |
   | R3 | +4,23 | +4,80 | +5,27 | +3,46 |
   | R4 | +2,59 | +3,26 | +1,25 | +2,96 |

   SE je Fall 0,3 bis 0,75. Der Unterschied ist der Schwung zwischen "ich beginne" und "der Gegner beginnt"; dagegen
   stehen 2 Punkte Kosten. Nach dieser Rechnung lohnt der Stein in R1 nicht, in R3 deutlich. VORBEHALT: wer den Stein
   nimmt, ist nicht zufaellig (Selektion), die Zahl ist keine Wirkung. Verhalten: Tessa nimmt den R1-Stein in 69 bis
   78 % der Partien, die Entity-Staende in 22 bis 31 %; g3-b08 nimmt den R3-Stein in 57 % gegen 43 % beim Erzeuger,
   und R4 ist seine staerkste Runde (+3,0 bis +3,9).
3. **Runden mit Strafe ab 8 Punkten** treffen 38 bis 44 % der Bretter mindestens einmal (R4 13 bis 17 %, R5 17 bis
   22 % der Bretter) und tragen 33 bis 37 % aller Strafpunkte. Mit einer solchen Runde liegt die Margin von g3-b08 bei
   +6,2 / +6,0, ohne bei +13,4 / +12,4. Beide Seiten haben sie etwa gleich oft; g3-b08s2 oefter als sein Erzeuger
   (0,44 gegen 0,40).
4. **Wie die Steine fallen** (R2 bis R5, aus den Zugzeilen): 60 bis 62 % als Ueberlauf eines Reihenzugs, 38 bis 40 %
   als direkter Strafleisten-Zug; 83 bis 85 % in der Mond-Phase; 55 bis 60 % in den letzten zwei eigenen Zuegen der
   Runde (bei 6,4 Zuegen je Brett und Runde).
5. **Wo die Partie entschieden wird** (Anteil an der Varianz der Margin): R1 1 %, R2 7 bis 10 %, R3 14 bis 17 %, R4 26
   bis 28 %, R5 24 bis 27 %, Endwertung 21 bis 25 %. In den Niederlagen von g3-b08 (n 207 / 229, Margin -12,6 / -12,9)
   fehlen Tiling -5,8 / -4,5, Endwertung -3,3 / -3,3, Strafe -2,0 / -4,0.
6. **Woher die +10 von g3-b08 kommen:** Tiling +6,3 / +7,5, Endwertung +2,1 / +2,2, Spezial +0,8, Strafe +1,1 / -1,1.
   Der Fortschritt ist breit ueber die Platzierungsqualitaet verteilt, kein einzelnes Verhalten erklaert ihn.
7. **Sitz:** als Startspieler von R1 liegt die Margin des Fokus um +2,0 bis +3,7 hoeher (vier Arenen, je 400 bzw. 200
   Partien je Sitz); gepaarte Arenen mitteln das heraus.
8. **Stil gegen Tessa:** die Entity-Staende tragen nach R2 / R3 mehr angefangene Steine weiter (5,3 bis 5,5 / 4,5 bis
   4,8 gegen 4,2 bis 4,5 / 2,9 bis 3,3), zahlen weniger fuer Stapelzuege (2,5 gegen 3,6 bis 3,8 Punkte) und lassen
   bei Partieende weniger Steine in den Reihen liegen (3,1 bis 3,5 gegen 4,1 bis 4,3).

**Einheit `floor_per_round` / `total_floor`:** geprueft an 4.000 Brett-Runden (t41, Seed 20261351): der Wert ist in
3.570 Faellen gleich den Slot-Strafpunkten des Logs, in 2.773 gleich der Steinzahl. Er ist also ueberwiegend
STRAFPUNKTE aus den Slots, nicht Steine; die 430 Abweichungen sind nicht aufgeklaert. Wo dieser Bericht und der
Vorbericht `floor_tiles` oder "Strafleiste gesamt" als Steine lesen, ist das falsch beschriftet.

## 3. Hebel nach Beleg, den Posten zugeordnet

### 3.1 Bestand

**Im Spiel belegt (Arena, Punkte je Partie):**

| Hebel | Zahl | Wo er wirkt | Fundstelle | Vorbehalt |
|---|---|---|---|---|
| Fenster 52.000 statt 26.000 (Plan T Faktor A) | +4,36, z 9,0, beide Seeds | R3 +1,17, R4 +1,79; Spezialfelder +1,21, Vertikale +1,06, Strafleiste -0,46 | `PREREG_entity_g3_experiment_plan.md` par.13a | "mehr Daten plus mehr Schritte" (par.13); schon in g3-b08 enthalten |
| Arm S, `two_pass_symmetric` 1 | +5,33, z 9,4, 80 Bloecke | R3 +1,38 / +1,11, R4 +1,28 / +2,30, R5 +1,49 / +0,40; Tiling +3,21 / +3,35, Strafe +1,82 / +0,63 | ebd. par.12b Stufe 2 | am Netz g2-b87 mit Loeser-Eingaben und S0-Tiling; nicht an g3-b08, nicht unter ST |
| Kopf-Ast (parametrischer Hauptkopf, Lehrerstufe, Bloecke `d`) | +2,14, z 3,0, 80 Bloecke | R2 bis R4; R5 -0,71 / -0,55 | `PREREG_entity_g3_window.md` par.15.8 | auf dem 26.000er-Bezug, drei Trainingsstufen |
| E+ (Einpass, Sims mal 1,8) | +1,59, z 2,5 | R4 / R5, Strafleiste | g3-Plan par.12b | ersetzt S nicht |
| Einpass in der Suche | -1,28, z -2,84 (VERLIERT) | R2 -1,52, R3 -0,78 | ebd. par.12 | die g3-Erzeugung lief mit Einpass |
| S4-Eingang ohne ST | -6,65, z -9,4 (EINBRUCH) | R2 bis R4 | `PREREG_entity_net_tiling.md` par.4i-f | Hauptarm S4+ST laeuft (t76 / t77) |

**Im Spiel OHNE nachgewiesene Wirkung:** Form-Ziel aus der Suche (+0,55, z 1,13), Weight Decay (+0,28), Chip-
Gedaechtnis (-0,06; aus Korrektheitsgruenden gesetzt), Tree Reuse (+0,26, z 0,57), Huellenprofil neu (-0,66),
Blattwert P(Sieg) (Sieganteil -0,0175; Margin -1,51), Z-d (-1,95) (g3-Plan par.12, par.12b, par.13a).

**Nur offline:** Attention-Ablation (Rumpf traegt Policy +0,19 nats, Wert haengt am Flach-Zweig,
`PREREG_entity_g4_experiment_plan.md` par.6a); lambda je Runde (0,001 bis 0,003 Brier, unter der Arena-Schwelle, ebd.
par.3 T1).

**Ungemessen:** S an g3-b08; S unter ST (Arm 2S); ST allein auf g3-b01; SR5-Arena; Kopf-Ast auf 52.000; T2
(`root_child_q`), T3 (TD-Bootstrap), T4 (Zielsicherheit, Knopf gebaut), T5; adaptive Sims; Huellen-Abbau;
entrauschte Policy-Ziele; ein Korpus aus S-Partien (g4-Entwurf par.3, par.4, par.4a).

### 3.2 Der Hebel fuer den groessten Posten

- **Posten:** R2 bis R4 gegen Tessa +0,90 / -0,21 Punkte je Partie (g3-b01, n 50 / 90 Partien, Grundmenge Bretter je
  Runde, Einheit Punkte je Brett und Runde), dazu in R3 +1,06 / +1,60 mehr Slot-Strafpunkte (`floor_tiles`, 2.4).
- **Hebel: Arm S in der Spec von g3-b08** (und, falls er haelt, in der g4-Erzeugung). Mechanismus: der zweite Pass
  bewertet das Blatt aus der Sicht des Gegners; in der Bestandsform Z kommt dabei ein Optimismus-Bonus dazu, der die
  Zugwahl an 49 % der Wurzeln aendert und an liegengelassene Steine gebunden ist (g3-Plan par.12b Stufe 1). S mittelt
  beide Paesse nullsummen-konsistent und laesst den Bonus weg. Dass genau das die Strafleiste und das Mittelspiel
  trifft, ist HERLEITUNG aus den Kennzahlen von S (Strafe +1,82 / +0,63, Netto R3 / R4 positiv in beiden Seeds).
- **Beleg-Klasse:** im Spiel belegt, aber an einem anderen Netz. **Erwartete Groesse an g3-b08 (HERLEITUNG): +2 bis
  +5 Punkte je Partie.** Obergrenze ist der gemessene Wert; die Untergrenze nimmt an, dass das Fenster 52.000 einen
  Teil desselben Gewinns schon geholt hat (beide wirken in R3 / R4 und an der Strafleiste) und dass ST den
  Tiling-Anteil (rund 60 % des S-Vorsprungs) ersetzt (g4-Entwurf par.9, Erwartung von Nutzer und Koordinator).
- **Messung:** gepaarte Arena g3-b08 mit S-Spec gegen g3-b08 mit Z-Spec, je Seed 200 Paare @400, Block 5, gepoolt 80
  Bloecke; als Faktor A von Plan S4 (Abschnitt 6) enthalten. **Widerlegt**, wenn die gepoolte Margin unter +1,0 liegt
  oder z unter 2 bleibt. Die Frage gegen Tessa beantwortet erst die Abschluss-Arena (Befund Nr. 1) mit der
  Gewinner-Spec.
- **Zweitgroesster Posten (R5-Vorsprung halten):** SR5 Schritt 1 liegt an der Schwelle (+0,20, nie schlechter,
  `PREREG_entity_net_tiling.md` Kopf); der Kopf-Ast gibt in R5 ab (-0,71 / -0,55), die Naht R4 / R5 ist zu beobachten.
- **Drittgroesster Posten (Strafleiste, 13 bis 15 Punkte je Brett):** S und E+ sind die einzigen belegten Hebel
  (Strafe +1,82 / +0,63 und +2,06 / +1,39); `floor_shaping_w` bleibt 0.

### 3.3 Neue Ideen (VORSCHLAG, keine Befunde; Neufassung 2026-12-15 nach der Lesung der Partielogs)

Die erste Fassung dieses Abschnitts kam aus den Mitteltabellen und aus dem Standardrepertoire und war entsprechend
duenn (Nutzer: *"deine ideen schauen eher mager aus"*). Diese Fassung steht auf Abschnitt 2.4. Jede Nutzenzahl ist
HERLEITUNG mit Rechenweg. Abgleich gegen den Bestand: Subagent plus eigene Nachlese der genannten Stellen; "nicht
gefunden" ist kein Abwesenheitsbeleg. Sichtbar heisst: ueber rund 0,9 bis 1,0 Punkten (Abschnitt 6).

**Vorab der ehrliche Hauptbefund:** die Logs zeigen KEIN einzelnes Verhaltensleck ueber rund 1 Punkt. Der Fortschritt
von g3-b08 ist breit verteilte Platzierungsqualitaet (2.4 Nr. 6), und was bisher trug, waren allgemeine Hebel (mehr
Daten, bessere Blattbewertung). Die grossen Ideen sind deshalb allgemeine, die verhaltensnahen sind klein und stehen
mit ihrer Obergrenze da.

**A. Allgemeine Hebel (zielen auf R3 / R4 / R5 und die Endwertung, zusammen rund 85 bis 90 % der Margin-Varianz)**

| Idee | Mechanismus | Herkunft | Billigster Test, Widerlegung | Art | Erwarteter Nutzen (Rechenweg) | Kosten | Sichtbar |
|---|---|---|---|---|---|---|---|
| J1 Dritter Dosispunkt: Fenster 104.000 = 52.000 neue Partien plus die 52.000 des g3-Fensters | 26.000 -> 52.000 brachte +4,36 (z 9,0), der groesste Trainingseffekt der Linie; die Kurve hat zwei Punkte, ueber die Kruemmung ist nichts bekannt | Dosiskurve der eigenen Linie. In g3-Fenster-, g4- und Dosis-Prereg kein Fenster ueber 52.000 gefunden (grep) | ein Zellenpaar 52.000 gegen 104.000 in Plan T4 (Faktor), oder vorab offline die Policy-Kreuzentropie auf dem Val-Satz; widerlegt bei Margin unter +1,0 | Training | +1 bis +4: log-linear waere es noch einmal +4,4; abgezogen, weil die zweite Haelfte von einem rund 10 Punkte schwaecheren Erzeuger stammt | KEINE zusaetzliche Erzeugung; Training doppelt so lang (52.000er-Zelle rund 7.000 s, also rund 14.000 s) | ja |
| J2 Blattwert als Mittel der zwei Seed-Netze (g3-b08s1 und s2) | zwei Netze mitteln die Fehler, die nur eines von beiden an einer Stellung macht; gemeinsame Fehler (gleiche Daten, gleiches Rezept) bleiben | Ensemble-Praxis. Nicht gefunden; g2-b30 (+1,31) war Policy und Wert aus zwei Staenden, kein Mittel (Agent) | Arena Ensemble gegen g3-b08s1, 200 Paare je Seed; widerlegt unter +1,0 | Suchknopf, spaeter Erzeugung | HERABGESTUFT 2026-12-16: 0 bis +1,5, gegen gleiche Rechenzeit in Sims moeglicherweise 0. Die fruehere Spanne +1 bis +3 trug nicht: S gewinnt durch den Wegfall des Optimismus-Bonus (g3-Plan par.12b), nicht durch Mitteln; der faire Vergleich ist E+ (+1,59 fuer 1,8-fache Sims), und das Ensemble kostet rund doppelte Netzaufrufe. Vorab-Test statt Arena: Brier des gemittelten Werts gegen jedes Einzelnetz auf dem Val-Satz (Minuten, kein Bau); unter rund 0,006 Gewinn ist die Idee erledigt (`PREREG_entity_value_metric_validation.md` par.8.4) | ONNX mit zwei Netzen (Muster g2-b30), Mittelung im Blatt; rund doppelte Inferenz in Arena, Erzeugung und Spiel; ein Champion waere dann zwei Netze | eher nein |
| J3 Kausaler Wert des Startsteins je Runde, gegen das Q des Netzes gestellt | 2.4 Nr. 2: der Stein der Vorrunde geht mit +3,5 bis +5,3 Schwung in R4 einher, bei 2 Punkten Kosten; R4 traegt die meiste Varianz. Der Wert des Tempos faellt jenseits der Rundengrenze an, also genau dort, wo das Blatt der Drafting-Suche sitzt. Ob das Netz ihn richtig bepreist, ist offen | eigene Lesung der Logs | Sonde ohne Arena: an Stellungen, an denen der Stein noch liegt, beide Fortsetzungen (grosse Fabrik jetzt gegen bester anderer Zug) mit gleichen Seeds zu Ende spielen (Ausflug-Maschinerie der Erzeugung), Margin-Unterschied je Runde gegen die Q-Differenz der Suche. Widerlegt, wenn beide innerhalb von 0,5 Punkten liegen: dann bepreist das Netz das Tempo richtig, und die Tabelle in 2.4 ist Selektion | Diagnose; bei Befund Suchknopf oder Wertziel | 0 bis +1,5: bei g3-b08 gehen 57 % der R3-Steine an den Fokus; je 10 Prozentpunkte mehr rund +0,2 bis +0,3 (Schwung 4,2 bis 5,3 minus 2 Kosten, mal 0,1). Gross nur, wenn die Fehlbewertung auch R2 und R4 trifft | Sonden-Skript; rund 2 mal 400 Fortsetzungen je Runde, Stunden; kein Training | als Arena-Effekt grenzwertig, als Sonde klar entscheidbar |

**B. Verhaltensnahe Hebel, mit Obergrenze**

| Idee | Mechanismus | Test, Widerlegung | Erwarteter Nutzen (Rechenweg) | Kosten | Sichtbar |
|---|---|---|---|---|---|
| J4 Trifft die Runden-Vorhersage den unteren Rand? Kalibrierung der Rundenbloecke im untersten Zehntel (Runden mit Strafe ab 8) | 2.4 Nr. 3: solche Runden kosten 6 bis 7 Punkte Margin, wo sie auftreten. Unterschaetzt das Blatt ihre Wahrscheinlichkeit, geht die Suche zu oft hinein | offline auf dem Val-Satz: vorhergesagte gegen eingetretene Haeufigkeit; widerlegt bei Abweichung unter 2 Prozentpunkten | hoechstens +0,3 bis +0,7: ein Zehntel bzw. ein Viertel weniger solcher Runden mal 6,7 Punkte mal 0,4 Haeufigkeit | Skript, Minuten; ein Hebel erst danach | nein (auch bei Erfolg nicht) |

**C. Wanduhr statt Staerke (Nutzer 2026-12-16: *"eher weniger wanduhr bei gleicher staerke"*)**

J6 Sims an den Teilentscheiden KUERZEN, ohne sie dem Hauptentscheid zuzuschlagen. Beleg im Bestand
(`PREREG_entity_search_knobs.md` par.10.20, Arm R2, g1-Netz mit Tessa-Spec, 230 Partien): Rotation 64,
Mondreihenfolge 96, Stapel-Teilknoten 200 Sims statt 400, dafuer Hauptentscheid 565, ergab Margin +0,34 (Block-SE
1,44, z rund +0,2), also weder Verlust durch die gekuerzten Teilentscheide noch Gewinn durch 41 % mehr Hauptsuche.
Das Spec-Feld `node_kind_net_sims` ist gebaut (Commit `4bcb8e4a`). Ungemessen ist die Sparform: Hauptentscheid bei
400 lassen. Ersparnis (HERLEITUNG aus den Entscheid-Zahlen in par.10.20, je Runde und Seite 9,7 Haupt / 2,0 Rotation
/ 2,3 Mond / 1,6 Stapel): 4.550 statt 6.240 Wurzel-Sims je Runde, also rund -27 % in R1 bis R4 und rund -23 % je
Partie mit R5; Wanduhr folgt den Sims nicht eins zu eins. Test: Arena Sparform gegen gleichmaessig @400 an g3-b08,
200 Paare je Seed, mit Zaehlerzeile `[node_sims]`; angenommen, wenn die Margin ueber -1,0 bleibt (Aequivalenz, nicht
Gewinn). Nutzen: bei 52.000 Partien und 4,4 bis 4,9 s je Partie rund 15 Stunden Erzeugung je Generation (HERLEITUNG),
dazu jede Arena. Kein Bau, kein Training. GEGENBELEG fuer die Runden-Form: Sims in R1 / R2 zu kuerzen (50 / 150 /
700 / 700) kostete -2,98 (par.10.18), obwohl R1 nur 1 % der Margin-Varianz traegt (2.4 Nr. 5): fruehe Suche baut
die Struktur, an der spaetere Runden haengen. Gespart wird also an der Knotenart, nicht an der Runde.

**Zurueckgezogen aus der ersten Fassung, mit Grund:**
- Tiefere Suche ueber die letzten Drafting-Zuege (I5): Obergrenze nach 2.4 Nr. 3 rund +0,7, dafuer ein Engine-Bau.
- Teilung "erzwungen / freiwillig" (I4): ersetzt durch 2.4 Nr. 1 und Nr. 4; die Frage war falsch gestellt, weil die
  Mehrheit der Steine als Ueberlauf faellt und ein Drittel der Strafe der Startstein ist.
- Reanalyse des Altbestands (I2): bleibt als schwacher Kandidat, Nutzen +0,5 bis +2; in der 2D-Linie negativ
  (`PREREG_reanalyze_label_depth.md` Kopf).
- Adaptive Sims, beide Formen (mittleres Profil je Runde I3; mehr Hauptsuche in der Mond-Phase von R3 bis R5):
  zurueckgezogen 2026-12-16 (Nutzer: erwartet davon nicht viel). Die Belege sprechen dagegen: 1,8-fache Sims UEBERALL
  brachten nur +1,59 (Arm E+), ein Umverteilen bei gleichem Budget liegt darunter; das extreme Runden-Profil verlor
  -2,98 (`PREREG_entity_search_knobs.md:276-281`). Dass 83 bis 85 % der Strafleisten-Steine in der Mond-Phase fallen
  (2.4 Nr. 4), sagt nur, WANN sie fallen, nicht dass dort Suchtiefe fehlt.
- Policy-Surprise-Weighting: zweimal ohne Wirkung (`PREREG_policy_surprise_weighting.md` Kopf), nicht vorgeschlagen.

**Rangliste nach erwartetem Nutzen je Kosten (steht auf Herleitungen):**
1. S an g3-b08 (Bestand; kein Bau, 2 Arenen, +2 bis +5).
2. J1 Fenster 104.000 aus Bestand plus Neuerzeugung (+1 bis +4, keine Erzeugungskosten).
3. Kopf-Ast auf 52.000 (Bestand; +2,14 auf 26.000 belegt, drei Trainingsstufen).
4. J3 Startstein-Sonde (billig, entscheidet eine Frage, die R4 betrifft).
5. ST und SR5 (Bestand; Pflicht fuer das Netz-Tiling, Nutzen offen).
6. J4 Kalibrierung am unteren Rand (hoechstens +0,7, nur als Beifang).
7. J2 Ensemble zweier Seed-Netze (herabgestuft: 0 bis +1,5 bei doppelter Inferenz; erst der Brier-Vorab-Test).

Ausser der Reihe, weil kein Staerkehebel: J6 Sparform der Sims je Knotenart (rund -23 % Wurzel-Sims je Partie, kein
Bau, 2 Arenen); lohnt vor der naechsten Erzeugung.

**Folge fuer Abschnitt 6:** J1 gehoert als Faktor in Plan T4 (statt T1 lambda je Runde, das unter der Sichtbarkeit
liegt). J2 ist kein Kandidat fuer Plan S4. Vorschlag, die Tabellen in Abschnitt 6 sind nicht umgeschrieben.

**Luecken im Ideenvorrat:** kein Hebel zielt direkt auf die Spalten-Vollendung gegen Tessa, und keiner auf die
Endwertung, obwohl sie 21 bis 25 % der Margin-Varianz traegt und g3-b01 dort gegen Tessa nicht vorn liegt.

## 4. Prognose (HERLEITUNG, keine Messung)

| Schritt | Gegner | Margin | Siegquote | Elo-Schritt |
|---|---|---|---|---|
| g1 -> g2 (g2-b28, 26.000) | g1-b58 | +4,33 [+3,20; +5,46] | 482 : 318 | rund +72 (Vorbericht) |
| g2 -> g3, gleiches Rezept (g3-b01, 26.000) | g2-b87 | +5,00 (SE 0,45) | 975 : 625 | rund +77 |
| g2 -> g3, beste Zelle (g3-b08, 52.000) | g2-b87 | +10,12 (SE 0,41) | 1.145 : 455 | rund +160 |

- **Die Schleife schrumpft bisher nicht:** der Schritt mit unveraendertem Rezept ist von g1 -> g2 auf g2 -> g3 gleich
  geblieben (+72, +77), und das doppelte Fenster hat ihn verdoppelt.
- **Dosiskurve im Spiel:** 26.000 -> 52.000 bringt +4,36 Punkte (z 9,0). Das ist der erste Punkt der Kurve Staerke
  gegen Datenmenge, der in der Arena statt offline gemessen ist; die offene Frage des Vorberichts ("g3-b02 traegt im
  Spiel") ist damit bejaht. Ein dritter Punkt (104.000) fehlt, ueber die Kruemmung ist nichts bekannt.
- **Rechnung:** von rund 1866 fehlen rund 135 Elo. Bei +77 je Generation zwei Generationen, bei +160 eine. Spannweite
  **eine bis drei Generationen ab g3**, die drei fuer den Fall, dass der Umstieg auf das Netz-Tiling einen Schritt
  kostet. Der Vorbericht rechnete mit 4 bis 8 Generationen ab g2.
- **Was die Rechnung kippen wuerde:** (a) die Kette g2-b87 -> g3-b08 traegt gegen Tessa nicht (Befund Nr. 1; im
  Vorbericht trug sie fuer g2-b87 nicht); (b) S4 mit ST bleibt deutlich unter der heutigen Linie (ohne ST -6,65);
  (c) Tessa saettigt als Messlatte (Siegquoten 0,68 bis 0,74 am Stoppunkt), spaeter misst nur noch die Kante gegen den
  Vorgaenger, und das KI der Leiter waechst mit jeder Kante; (d) 15 bis 16 Elo je Punkt gilt in dieser Gegend und
  wird mit steigendem Niveau kleiner oder groesser, ungemessen.

## 5. Rueckblick auf den Vorbericht (2026-12-10)

| Aussage dort | Ergebnis |
|---|---|
| "Bis 2000 fehlen rund 300 Elo; 4 bis 8 Generationen ab g2, eher am oberen Ende" | Zu vorsichtig: g3-b08 liegt +160 ueber dem Erzeuger, rechnerisch fehlen rund 135. Die Annahme "Schritte schrumpfen" hat sich fuer g2 -> g3 nicht bestaetigt. |
| "Was die Rechnung kippen wuerde: g3-b02 traegt im Spiel nicht" | Nicht eingetreten: Fenster 52.000 traegt +4,36 (z 9,0). |
| Posten 2 (R2 bis R4, -1,9 bis -2,4) mit Stauchung und Versatz als Hebel | Der Posten ist bei g3-b01 auf +0,9 / -0,2 geschlossen, aber nicht ueber diese Hebel: Stauchung ohne Effekt, Einpass (der den Versatz beheben sollte) VERLIERT -1,28. |
| Plan S, Faktoren Stauchung, Einpass, Tree Reuse, Huellenprofil | Kein Faktor traegt (g3-Plan par.12). Der groesste Suchhebel der Linie (S, +5,33) stand in keinem Plan und kam aus der Nachfrage, was der zweite Pass tut. |
| Plan T, Faktoren Fenster, Form-Ziel, Chip-Gedaechtnis, Weight Decay | Nur das Fenster traegt. |
| Posten 3 (Strafleiste): "kein registrierter Hebel zielt darauf" | S und E+ senken die Strafe messbar; ein eigener Strafleisten-Hebel fehlt weiter. |
| "g2-b28 baut nicht mehr Spalten als Tessa" | g3-b08 baut +0,21 volle Spalten mehr als g2-b87; gegen Tessa ungemessen. |
| Transitivitaet traegt nicht (g2-b87 gegen g2-b28 gegen Tessa) | Fuer g3-b01 traegt sie auf den gepaarten Seeds (+5,7 / +6,1 gegen direkt +5,00). |
| Lehre "Fortschrittsmarken mit fester Laenge spielen" | Nicht umgesetzt: die Tessa-Marken von g3 sind wieder frueh gestoppt (50 und 90 Partien). |

## 6. Versuchsplan g4 (Vorschlag, NICHT registriert)

Budget hoechstens 16 Laeufe, Mindestaufloesung IV, ein Lauf = Zelle mit 2 Seeds. Vorschlag: zwei Plaene zu je 8
Zellen, 2^(4-1) mit Generator D = ABC (Haupteffekte frei, Zweifach-Wechselwirkungen paarweise vermengt).

**Fest, kein Faktor:** Fenster 52.000 (Nutzer 2026-12-14), Chip-Gedaechtnis (Nutzer 2026-12-14), Eingangsskalierung,
Erzeuger aus der Zelle g3-b08, Bauform des Netz-Tilings nach dem Ergebnis von t76 / t77 (Nutzer).

**Plan S4: Suchknoepfe auf g3-b08, VOR der g4-Erzeugung (8 Zellen, je 2 Netz-Seeds, je 200 Paare)**

| Faktor | Stufen | Stand |
|---|---|---|
| A Arm S | `two_pass_symmetric` 0 / 1 | gebaut; +5,33 an g2-b87 |
| B ST | `tiling_leaf_enumeration` 0 / 1 | gebaut; Kostenfaktor 1,06, mit S 1,45 (`PREREG_entity_net_tiling.md` par.4i-f) |
| C Drafting-Sims | 400 / 720 (E+-Budgets) | Spec; +1,59 an g2-b87 im Einpass |
| D Huelle | `envelope_search_c` 1,0 / 0,5 | Spec-Feld vorhanden; ohne Huelle -8,57 am g1-Erzeuger (Vorbericht) |

Plan S4 beantwortet die Erzeugungs-Spec von g4 (S ja oder nein, mit oder ohne ST, Sims) in einem Zug und liefert die
Wechselwirkung S x ST, die der g4-Entwurf par.9 als Ueberlappung erwartet, allerdings vermengt mit C x D. Wer S x ST
sauber will, nimmt D heraus und spielt 2^3 voll.

**Plan T4: Trainingshebel auf dem g4-Fenster (8 Zellen, je 2 Trainings-Seeds = 16 Trainings)**

| Faktor | Stufen | Stand |
|---|---|---|
| A Kopf-Ast | aus / an | belegt +2,14 auf 26.000; ersetzt den Kontrast aus g4-Entwurf par.9 Nr. 2; kostet drei Stufen statt einer |
| B T2 Wertziele der Wurzelkinder (`root_child_q`) | aus / an | Verlust NICHT gebaut; Feld in den Records vorhanden (g4-Entwurf par.3) |
| C T4 Policy-Verlust nach Zielsicherheit | aus / an | Knopf gebaut (`train.py:192`, `engine/py/policy_certainty.py`) |
| D T1 lambda je Runde | einheitlich / R1, R2 kleiner | gebaut; offline unter der Arena-Schwelle, auch bei Erfolg moeglicherweise nicht nachweisbar |

**In die naechste Generation (ueberzaehlig oder nicht baureif):** T3 (TD-Bootstrap, Horizont und Lehrer offen), T5
(vermengungsgefaehrdet mit T4), adaptive Sims, entrauschte Policy-Ziele, Tree Reuse in der Erzeugung, die neuen Ideen
aus 3.3, soweit sie nicht oben stehen.

**Fallzahl:**
- Gemessen in g3: Haupteffekt Plan T mit Seed-Anteil SE 0,48 (`se_registriert`, g3-Plan par.13a), also sichtbar ab
  rund **1,0 Punkten** (z 2); Plan S SE 0,45 (g3-Plan par.12), sichtbar ab rund **0,9 Punkten**.
- Planungsgroessen neu gelesen: Block-SD der Margin in den b08-Arenen 5,1 (aus SE 0,41 ueber 160 Bloecke), in den
  Tessa-Arenen von g2 6,3; Seed-Streuung tau^2 0,34 (`PREREG_arena_seed_variance.md` Kopf, k = 26).
- Die belegten Hebel der Linie liegen bei 1,6 bis 5,3 Punkten und sind in beiden Plaenen sichtbar; T1 und alles, was
  nur offline um 0,001 bis 0,003 Brier bewegt, liegt darunter.

**Kosten (gemessene Planungsgroessen, Summen HERLEITUNG):**
- Arena Entity gegen Entity, 400 Partien, 14 Threads, exklusiv: 2.876 bis 3.482 s (t58, t59, t74, t75). Mit S und ST
  je Partie Faktor 1,45 (Kostentor, n 20 Partien). Plan S4: 16 Arenen, rund 13 bis 20 Stunden.
- Training einer 52.000er-Zelle: Kette 6.925 bis 6.988 s (g3-b04, Hauptmaschine, GPU allein,
  `docs/measured_runtimes.md:655`); 16 Trainings rund 31 Stunden, die vier Kopf-Ast-Zellen mehr (auf 26.000 kosteten
  die zwei Zusatzstufen 10.752 s fuer beide Seeds, GEBREMST; auf 52.000 ungemessen). Arenen Plan T4: 32 Stueck, rund
  26 bis 31 Stunden (g3: 52.127 s und 64.677 s je 16 Arenen, teils GEBREMST).
- Erzeugung: Einpass 3,24 s, S 4,36 s je Partie bei 10 Threads (g4-Entwurf par.4b ERGEBNIS, n 100 je Arm); 52.000
  neue Partien rund 47 bzw. 63 Stunden auf einer Maschine.

## 7. Offene Messungen (benannt, nicht gefahren)

1. g3-b08 gegen `tessa_live`, feste Laenge, 200 Paare je Seed (Befund Nr. 1); mit der Spec, die Plan S4 Faktor A
   bzw. der Nutzer festlegt. Erst sie macht aus den 1866 eine Messung und erlaubt die Zerlegung des besten Stands
   gegen Tessa.
2. Die g3-Arenen ins Elo-Register (Plan T gegen g2-b87, Tor-Arenen gegen Tessa); bis dahin gibt es fuer g3 keine
   Leiter-Zahl.
3. Hauptarm S4+ST gegen g3-b01 (t76 / t77) laeuft; danach Arm (2S).
4. Bestaetigungs-Arena des g4-Pakets (g4-Entwurf par.9), sofern sie nicht in Plan S4 und Plan T4 aufgeht.

## 8. Offene Nutzer-Entscheide (aus den Prereg-Koepfen)

1. Promotion oder Weiterlauf nach bestandenem Tor g3-b01 (`PREREG_entity_g3_window.md` Zeile 2).
2. Abschluss b08 gegen `tessa_live` und mit welcher Spec (g3-Plan Zeile 2).
3. Verdikt zu den Pass-Armen S / E+ / Z-d und zur Form der g4-Erzeugung, HALT H1 (g3-Plan Kopf, g4-Entwurf par.4a).
4. Folge des Kopf-Asts (g3-b11) fuer g4 (`PREREG_entity_g3_window.md` Zeile 2).
5. Netz-Tiling: Folge von S4+ST fuer g4, SR5-Arena, ST-Arena (`PREREG_entity_net_tiling.md` Zeile 2).
6. Planform g4: Faktorzahl, Auswahl, Vorarbeiten, Messgroesse "stabil", Huellen-Abbau (g4-Entwurf par.7).
7. Seed-Anteil in der Arena-Regel (`PREREG_arena_seed_variance.md` Zeile 2).

## 9. Veraltete oder unklare Stellen (nur gelistet, nichts nachgezogen)

- `PREREG_entity_g4_experiment_plan.md` Kopf ("nichts gebaut ausser lambda je Runde") und par.3 Zeile T4 ("NICHT
  gebaut"): der Knopf ist gebaut (`train.py:192`, `:1197`; Commit `286ea8bb`).
- Ebd. par.1, Zeile "Self-Play mit Netz-Tiling S4 | S1 bis S4 in g3 gebaut und abgenommen": S1 ist schwaecher als S0,
  S2-Arena und S3 sind zurueckgestellt, S4 ohne ST bricht ein (`PREREG_entity_net_tiling.md` Kopf, par.4i-f).
- Ebd. par.9, Tabelle ("g3-b14 im Training") und Voraussetzungen ("g3-b14 ausgewertet (S4-Eingang traegt in g3)"):
  g3-b14 ist ausgewertet, Befund EINBRUCH.
- `tools/plate_points_from_arena.py`, Einheitentext zu `boden`: nennt "Strafpunkte je Partie" und
  `engine/src/round_end.rs:426-428`; an der Stelle steht heute die Linienzaehlung. `_columns.json` fuehrt dieselbe
  Zahl als `strafleiste_gesamt`, der Vorbericht las sie als Steine. Geprueft in 2.4: ueberwiegend Slot-Strafpunkte; auch die Beschriftung `floor_tiles` in `tools/probes/arena_round_breakdown.py` ("Steine auf der Strafleiste") passt nicht.
- `.claude/skills/mosaic-generation-gap-report/SKILL.md`: Planungsgroessen "Block-SD rund 5,7" und "tau rund 0,6
  (k = 10)"; gemessen 5,1 bis 6,3 und tau^2 0,34 bei k = 26.
- `tools/chains/entity_gap_report_g2.md` Abschnitt 1: Tessa 1660 (nicht konvergierter Fit), heute 1671.
- `evaluations/elo_history.csv`: keine g3-Kante (Abschnitt 7 Nr. 2).

## Pruefung

Ob dieser Bericht trug, entscheidet nur die naechste gepaarte Arena gegen Tessa
(`PREREG_entity_search_generations.md` par.7), nicht seine Plausibilitaet.
