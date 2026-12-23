<!-- STATUS: ENTSCHIEDEN | Frage: Tragen die vier Rundenkoepfe (Rundenbloecke R1 bis R4) besser, wenn sie das Ergebnis IHRER Runde lernen und die Naht zum Rest der Partie im Ziel liegt, statt wie heute die Rest-Margin bis zum Partie-Ende? | Beleg: A1 TRAEGT im Spiel, +1,52 Punkte (z +2,28, Arena t5, par.9.1). Derivate am gemeinsamen Netz gegen g2-b28 (par.10): fuenf gelaufen, keines traegt. Zielquelle d, g2-b87, TRAEGT gepoolt ueber drei Seeds: +1,62 Punkte (z 3,34, 120 Bloecke; Seeds +0,13 / +2,55 / +2,17) und ist nach der Nutzer-Regel die neue Blockform (par.11, par.12); Bau und Referenz der g3-Linie laufen in Form d (par.13). -->
# Entity-Linie: die vier Rundenkoepfe lernen das Rundenergebnis

## par.0 Herkunft und Abgrenzung

Ausgelagert am 2026-12-06 aus `PREREG_entity_shared_base_towers.md` par.12 (Nutzer: *"mach mir eine eigen prereg
fuer die 4 hilfskoepfe, dann koennen wir es sauber dokumentieren"*). Lesung des Koordinators, vom Nutzer nicht
eigens bestaetigt: gemeint sind die vier Rundenbloecke R1 bis R4 (A1), nicht die Hilfskoepfe `points` und
`opp_points`; deren Ort ist in `PREREG_entity_aux_heads.md` registriert (g2-b59, g2-b60, g2-b61).

Nicht Gegenstand dieser Datei: die laufenden A1-Staende mit Partie-Ende-Ziel (g2-b53, g2-b55, g2-b56, g2-b57,
Tuerme-Prereg par.10) und das Form-Ziel des HAUPTKOPFS (g2-b49 mit den Quellen `a` bis `c`, Tuerme-Prereg
par.5d). Die Quelle `b` und das Cache-Feld teilen sich g2-b49 und g2-b62 (par.7).

## par.1 Ausgangslage (geprueft 2026-12-06)

- Es gibt vier Rundenbloecke, R1 bis R4 (`MARGIN_ROUND_BLOCKS = 4`, `engine/src/entity_infer.rs:127`). In der
  Inferenz ERSETZT der Block seiner Runde den Hauptkopf (`engine/src/entity_infer.rs:1999-2002`); der Hauptkopf
  spielt nur Runde 5.
- Die Bloecke lernen heute dasselbe Ziel wie der Hauptkopf, die Rest-Margin bis zum PARTIE-ENDE
  (`engine/py/margin_dist.py:39-41`; so registriert in `PREREG_entity_value_target.md`, Arm A1: "dieselbe
  Kreuzentropie ... wie der Hauptausgang"), nur auf den Zeilen ihrer Runde. Nachtrainiert werden sie auf
  eingefrorenem Rumpf (`tools/probes/round_block_probe.py`).
- Eine fruehere Notiz zu einem Rundenergebnis-Ziel der Wert-Bloecke wurde per Stichwortsuche in `evaluations/`,
  `docs/`, `archive/` NICHT gefunden (eine leere Suche ist kein Abwesenheitsbeleg).

## par.1b A1 gegen ohne A1: was gemessen ist (nachgelesen 2026-12-06)

Gemessen ist A1 bisher nur OFFLINE und gepaart: Block r minus Hauptausgang DESSELBEN Netzes auf denselben Zeilen.
Grundmenge jeweils die Pruefhaelfte des Tessa-Val-Satzes (75 von 150 Dateien), Zeilen R1 bis R4, n = 28.520 /
33.715 / 32.918 / 31.765 Zustaende; Einheit Brier je Zustand, Zeile "fruehstopp_je_block", Datei-Bootstrap;
* = 95-Prozent-Intervall ganz unter 0 (A1 besser).

| Runde | g1-Linie lam03 s1 | g1-Linie lam03 s2 | Tuerme g2-b41 s1 | Tuerme g2-b41 s2 |
|---|---|---|---|---|
| R1 | -0,00171 | -0,00378 * | -0,0010 * | -0,0008 * |
| R2 | -0,00030 | -0,00157 * | -0,0000 | -0,0003 |
| R3 | -0,00072 | -0,00111 | -0,0001 | -0,0005 |
| R4 | -0,00015 | -0,00034 | -0,0002 | -0,0003 |

- **Quellen:** g1-Linie `PREREG_entity_value_target.md` par.10.36 (Tabelle dort; dazu E[u]-Steigung in R1 von
  0,609 auf 0,854 und von 0,611 auf 0,935); Tuerme `evaluations/artifacts/round_block_posttrain_g2-b41s{1,2}.json`
  (Feld `result_check_half.fruehstopp_je_block`, Intervalle R1: [-0,0018; -0,0003] und [-0,0014; -0,0003]).
- **Lesung:** alle sechzehn Punktschaetzer sind negativ, signifikant ist A1 in Runde 1 (drei von vier Laeufen)
  und einmal in Runde 2. Die Wirkung sitzt vorn und ist klein; an den Tuermen ist sie etwa halb so gross wie an
  der g1-Linie.
- **Bis 2026-12-07 nicht gemessen (jetzt: Arena t5, par.9.1): A1 allein in einer Arena.** Die Arena lam03a1 gegen g1 (Margin +7,35 je Partie, Block-z
  +2,14, `PREREG_entity_value_target.md` Zeile-1-Kopf und par.10.37) vergleicht das neue Wertziel SAMT A1 gegen
  g1, sie trennt A1 nicht ab; eine Arena desselben Netzes mit und ohne Bloecke wurde per Stichwortsuche in
  dieser Prereg und der Stammdatei nicht gefunden (leere Suche, kein Abwesenheitsbeleg). Die Arenen w1 bis w5 der
  Tuerme liefen ohne A1 auf beiden Seiten.
- **REGISTRIERT 2026-12-06, VOR dem Lauf (Nutzer auf den Vorschlag des Koordinators: *"ja registrieren"*): Arena
  A1 gegen ohne A1.** Seite A = g2-b38sN Epoche 2 OHNE Bloecke (der Hauptkopf liest alle Runden, Export wie in
  der Arena w5), Seite B = g2-b53sN (derselbe Stand plus A1, Tuerme-Prereg par.10); beide Seiten haben damit
  dieselbe Basis, denselben Policy-Turm und denselben Hauptkopf, der Unterschied sind allein die Bloecke in
  R1 bis R4. Bauform wie Tuerme-Prereg par.9: @400, feste Laenge, 200 Paare je Seed, Seeds 1 und 2, Blockgroesse
  5, Spec von g2-b28sN auf beiden Seiten, nativ, `--log-games`. **Entscheidungsmetrik:** gepoolte Margin B minus A
  ueber 80 Bloecke auf Block-Ebene; z >= 2 = A1 traegt im Spiel, z <= -2 = A1 schadet, dazwischen = nicht
  entschieden. Mitberichtet: je Runde (die Bloecke wirken nur in R1 bis R4, ein Effekt allein in R5 waere ein
  Warnzeichen) und die sechs Standard-Kennzahlen. Der Lauf haengt an g2-b53 (A1 noch nicht gelaufen, zweite
  Maschine ab 2026-12-07); der Tag `t<N>` wird beim Start vergeben. UNGEPRUEFT: ob
  `tools/chains/entity_g2_towers_a1_arena.ps1` eine Seite ohne A1 annimmt (sie verlangt die Paritaet "bestanden").
  Die Arena ist zugleich der Bezug, gegen den ein Rundenergebnis-Arm (par.3) seinen Mehrwert zeigen muesste.

## par.2 Nutzer-Linie (2026-12-06)

- Der Nutzer hatte die Bloecke als Koepfe verstanden, die auf die Rundenergebnisse lernen: *"deshalb haben wir sie
  ja eingefuehrt. weil sie dann wirklich auf die rundenergbnisse trainieren koennen."*
- Fuer die laufenden Arme entschieden: *"Partie-Ende lassen. ich denk sonst wird es knackig mit der nahtstelle
  zwischen den runden."*
- Auf den Vorschlag des Koordinators, die Naht ins Ziel zu legen (par.3): *"ja trag es ein."*
- Zur Naht der vierten Quelle (par.4): *"die frage geb ich an dich. bei der naht brauch ich eine empfehlung von
  deiner seite"*.

## par.3 Arm g2-b62: Rundenergebnis plus Lehrer am Start der Folgerunde (ENTWURF, nicht gebaut)

**UEBERHOLT, NIE GEBAUT (Nutzer 2026-12-11: *"ja, beides"*, auf den Vorschlag des Koordinators):** die Frage von
g2-b62 (Quelle `b` je Rundenblock, Lehrer am ersten Zustand der Folgerunde) ist am gemeinsamen Netz als g2-b73
(mu 0,5, t10, gepoolt +0,40, z 0,56) und g2-b74 (mu 0,8, t11, -0,51, z -0,85) gemessen, keiner traegt (par.10);
die Blockform ist Quelle `d` geworden, g2-b87 (par.12). Das "Ja, bleibt" vom 2026-12-07 (par.9.1) ist damit
erledigt; die Tuerme-Fassung war schon am 2026-12-08 zurueckgestellt. Die Kennung g2-b62 bleibt vergeben.

- **Bauform (PLAN):** Block r gaebe weiter die ganze Rest-Margin aus (Blattwert und Suche unveraendert), wuerde
  sie aber gegen `mu * Form(echtes Ende) + (1 - mu) * Form(Quelle)` lernen. Quelle = beobachtetes Ergebnis der
  Runde r plus die Wert-Verteilung eines festen Lehrers am ersten Zustand der Runde r+1, um das Rundenergebnis
  verschoben. Das ist die Quelle `b` von g2-b49, angewandt JE RUNDENBLOCK statt am Hauptkopf.
- **Rueckwaerts gebaut:** Runde 5 (Hauptkopf) lernt gegen das echte Ende, Block 4 gegen Rundenergebnis 4 plus den
  Runde-5-Wert, und so fort.
- **Die Naht liegt damit im ZIEL, nicht im Spiel:** kein neuer Blattwert, keine Faltung in der Suche.

## par.4 Vierte Zielquelle `d`: die Rundenverteilung des Blocks (g2-b87, registriert, gebaut und gemessen in par.11)

- **Nutzer (2026-12-06, nach der Erklaerung der Quellen `a` bis `c`):** *"und eine vierte quelle waere sozusagen
  der rundenmargin aus den rundenbloecken. wobei der rundenmargin dann aller voraussicht nach ein weiches ziel oder
  eine verteilung ist. wobei die verteilung dann nicht mehr so eng ist, da sie ja wirklich nur die margins aus der
  jeweiligen runde beruecksichtigt. aber unsicherheit kommt hinzu, also runde 1 am breitestent"*.
- **Lesung des Koordinators (BESTAETIGT, Nutzer 2026-12-08: *"ja die lesung stimmt, registriere d als b87"*):** die Rundenbloecke lernen die Margin
  IHRER Runde als Verteilung; die Quelle `d` setzt die Rest-Margin aus dieser Rundenverteilung zusammen statt aus
  dem einen beobachteten Rundenergebnis (Quelle `b`). Der Rundenanteil ist dann eine vorhergesagte Verteilung,
  das Ziel also von selbst weich; seine Breite waechst mit der Zahl der noch offenen Runden und ist in Runde 1 am
  groessten.
- **Dazu gemessen (Tuerme-Prereg par.5d, bei g2-b47 ausgezaehlt):** die Streuung der Rest-Margin je Runde betraegt
  20,39 / 19,63 / 18,02 / 14,93 / 9,38 Punkte fuer R1 bis R5, faellt also in dieselbe Richtung. Das ist die
  Streuung der REST-Margin, nicht die der einzelnen Rundenmargin; die ist nicht ausgezaehlt.

## par.5 Die Naht: Empfehlung des Koordinators (Herleitung, nichts davon gemessen)

- **Empfehlung:** der Rest kommt vom Lehrer am ersten Zustand der Folgerunde, wie bei Quelle `b`. Quelle `d` waere
  dann: Rundenverteilung des Blocks r am aktuellen Zustand, gefaltet mit der Lehrer-Verteilung am tatsaechlich
  erreichten Start der Runde r+1.
- **Gruende:** (1) jeder Block wird nur dort gefragt, wo er trainiert ist (Zeilen seiner Runde), kein Block muss
  von einem fremden Zustand aus vorhersagen; (2) es wird genau EINE Faltung gebraucht statt bis zu vier, die
  Annahme "Rundenergebnis und Rest unabhaengig" geht also nur einmal ein und nur in die FORM, die Lage bleibt
  Erwartung des Blocks plus Erwartung des Lehrers; (3) die Naht bleibt im Ziel, Blattwert und Suche sind
  unveraendert wie bei g2-b62; (4) der Bau waere das Cache-Feld von g2-b62 plus eine Faltung.
- **Nicht empfohlen:** jeder Block sagt alle noch offenen Runden vorher. Die Bloecke muessten auf Zeilen fremder
  Runden lernen. Der zweite Grund des Koordinators (die Rundenergebnisse seien abhaengig, "wer vorne liegt,
  gewinnt eher auch die naechste Runde") war eine ungemessene Vermutung; der Nutzer hat ihr widersprochen (*"da
  wuerd ich insbesondere in runde 1 und 2 (evtl. sogar 3) nicht darauf wetten"*), und die Vorab-Auszaehlung
  unten gibt ihm recht.
- **Vorab-Auszaehlung (2026-12-06, ad hoc, KEIN Artefakt):** n = 800 Partien, Grundmenge die zwei Arenen w5
  (`evaluations/artifacts/value_swap_w5_s{1,2}_*_fixed200.json`, Tuerme-Netze @200, OHNE A1), Einheit
  Pearson-Korrelation je Partie aus Sicht einer festen Seite; Rundensaldo aus `arena_round_breakdown.parse_game`
  (Bilanz Rundensalden plus Endwertung = Endstand in 800 von 800). Rundenmargin r gegen den ganzen Rest danach:
  R1 -0,094, R2 -0,010, R3 -0,040, R4 -0,036. Rundenmargin gegen die Folgerunde allein: R1 -0,003, R2 +0,019,
  R3 -0,006, R4 -0,153. Stand nach R4 gegen Margin R5 -0,198; Margin R5 gegen Endwertung +0,218. Streuung der
  Rundenmargin 3,32 / 6,13 / 8,59 / 10,28 / 10,59 Punkte (R1 bis R5), der Endwertung 7,87. Der Standardfehler
  einer Korrelation waere bei unabhaengigen Partien rund 0,035 (Partien sind gepaart, also eher groesser).
  Lesung: bis Runde 3 kein Zusammenhang, keine Fuehrung, die sich fortsetzt; zwischen R4 und R5 ein NEGATIVER
  Zusammenhang, zwischen R5 und Endwertung ein positiver. Fuer die eine Faltung der Empfehlung ist der Fehler in
  der Breite klein (R4: Streuung 17,5 mit Kovarianz gegen 17,8 ohne, aus den Zahlen oben gerechnet). Grenzen: es
  ist die Korrelation UEBER Partien, nicht bedingt auf den Zustand, und nicht der Val-Satz; die Auszaehlung dort
  (Reihenfolge unten) bleibt offen.
- **Verworfen fuer jetzt (nicht registriert):** die Naht in der Suche (Block sagt nur das Rundenergebnis, das Blatt
  faltet es mit einem Rest-Kopf; neuer Blattwert, die Korrelation beider Teile bliebe unberuecksichtigt) und die
  Bloecke als reines Hilfssignal fuer den Hauptkopf (Bauform A2).
- **Reihenfolge (PLAN):** `d` waere eine zweite Stufe NACH g2-b62, weil sie Bloecke braucht, die das
  Rundenergebnis als eigene Verteilung ausgeben; in der Form von par.3 gibt der Block die ganze Rest-Margin aus.
  Vor dem Bau waere billig auszuzaehlen: die Korrelation zwischen Rundenergebnis r und Rest-Margin ab r+1 je
  Partie im Val-Satz; sie sagt, wie viel Breite die eine Faltung falsch setzt.

## par.6 Vor dem Bau festzulegen (OFFEN)

- Der Lehrer und mu: ENTSCHIEDEN fuer das Programm am gemeinsamen Netz (Nutzer 2026-12-08, par.10): Lehrer
  g2-b28sN, mu 0,5 (g2-b73) und 0,8 (g2-b74). (Frueherer Vorschlag: der Stand selbst vor A1, oder g2-b25sN
  Epoche 2 wie bei g2-b49.)
- Der Stand, auf dem der Arm sitzt (Vorschlag: der bessere aus g2-b53, g2-b55, g2-b57).
- Ob das Rundenergebnis die Rundenstrafe enthaelt (Vorschlag: ja).
- Die Perspektive am Rundenwechsel: die Margin wird aus Sicht desselben Spielers verschoben, der Startspieler kann
  wechseln.
- ~~Ob die Lesung der Quelle `d` (par.4) stimmt, und ob sie eine eigene Kennung bekommt.~~ ENTSCHIEDEN
  2026-12-08: Lesung bestaetigt, Kennung g2-b87 (par.11).
- **ENTSCHIEDEN (Nutzer 2026-12-08), Ausgang des Lehrers:** auf den Befund, dass ein A1-Stand als Lehrer in R2 bis
  R4 seinen Hauptkopf liefern wuerde und nicht die Rundenbloecke: *"macht dann nicht soviel sinn schaetz ich.
  sollten schon die rundenbloecke sein"*. Ein Lehrer mit Rundenbloecken liefert die Verteilung aus dem Block, so
  wie der Stand im Spiel am Blatt liest; ein Lehrer ohne Bloecke (g2-b25sN) bleibt beim Hauptkopf. Gebaut im
  Worktree (Schalter `--margin-form-teacher-output` / `--block-form-teacher-output` / `-BlockFormTeacherOutput`,
  Werte `main` und `round_blocks`, Standard `main`), nicht in `main` uebernommen, kein Lauf auf echten Daten.
  **Uebergang R4 nach R5:** R5 hat keinen Block (`engine/py/neural_net.py:2235-2243`, Angabe des Bau-Subagenten),
  Lehrer ist dort der Hauptkopf des Lehrers; fuer Zeilen in R1 bis R3 ist es der Block der Folgerunde. Ein Lehrer
  ohne Bloecke bricht bei `round_blocks` ab.
- **Perspektive am Rundenwechsel, BEFUND 2026-12-08 (Angabe des Bau-Subagenten, vom Koordinator NICHT
  nachgezaehlt):** die vorhandene Quelle `next_round` (g2-b49 `b`) uebernahm die Lehrer-Verteilung ohne
  Seitenwechsel; an 8 zufaelligen Dateien des g2-Fensters (80 Partien) ist bei 6.459 von 12.826 Zeilen mit
  Folgerunde (50,4 Prozent; Grundmenge Zeilen mit Folgerunde, Einheit Record-Zeilen) am ersten Zustand der
  Folgerunde der andere Spieler am Zug. Korrektur im selben Bau (Vorzeichen aus den zwei Endmargins, erst spiegeln,
  dann verschieben). Mit der alten Quelle ist kein Training gelaufen.

## par.7 Bau (PLAN)

Je Zeile das Rundenergebnis und der Verweis auf den ersten Zustand der Folgerunde, dazu die Lehrer-Ausgabe dort
als Cache-Feld. Dasselbe Feld braucht g2-b49 `b`; beide wuerden zusammen gebaut. Das Feld ist ein Cache-Feld,
kein Record-Feld, es braucht also keine neue Erzeugung (ungeprueft, ob der Val-Cache denselben Schluessel
mitfuehren muss).

## par.8 Entscheidungsmetrik (vor dem Lauf)

Wie Tuerme-Prereg par.10: Arena MIT A1 gegen g2-b28sN, Seite A = g2-b28, zwei Seeds, gepoolte Margin ueber 80
Bloecke auf Block-Ebene, z >= 2 traegt, z <= -2 verliert; je Runde gelesen und mit den sechs Standard-Kennzahlen.
Dazu offline der Brier je Runde des Blattwerts gegen denselben Stand mit Partie-Ende-Bloecken (gepaart auf dem
Tessa-Val-Satz).

## par.9 Ergebnisse

### par.9.1 Arena t5: A1 gegen ohne A1 (2026-12-07): A1 TRAEGT im Spiel, knapp

*Nachtrag 2026-12-10, Seed-Anteil (`PREREG_arena_seed_variance.md` par.3): mit einer Streuung zwischen Trainings-Seeds von tau^2 0,34 (Bauform gegen g2-b28) faellt z von +2,28 auf +1,94, mit 0,07 (alle Arenen ohne w4) auf +2,20. Das registrierte Urteil gilt weiter, die Regel vom 2026-12-23 wirkt nicht rueckwirkend (ebd. par.6).*

Registrierung par.1b. Seite A = g2-b38sN Epoche 2 ohne Bloecke, Seite B = g2-b53sN (derselbe Stand plus A1),
Spec von g2-b28sN auf beiden Seiten, @400, c_puct 1,5, je Seed 200 Paare fester Laenge = 40 Bloecke zu 5 Paaren,
nativ, 14 Threads, `sequential`. Zahlen aus der Ausgabe von
`python -X utf8 tools/probes/towers_arena_block_summary.py t5 g2-b53 --base g2-b38 --base-suffix _ep2`
(Artefakte `evaluations/artifacts/towers_a1_t5_s{1,2}_*`). Grundmenge Partien der Arena, Einheit Punkte Margin je
Partie B minus A, SE und z auf Block-Ebene.

| | n Bloecke | Margin B-A | SE | z |
| --- | --- | --- | --- | --- |
| Seed 1 | 40 | +1,88 | 0,79 | +2,38 |
| Seed 2 | 40 | +1,17 | 1,08 | +1,08 |
| gepoolt | 80 | **+1,52** | 0,67 | **+2,28** |

- **Verdikt nach der vorab festgelegten Metrik (z >= 2): A1 traegt im Spiel.** Die Seeds stimmen im Vorzeichen
  ueberein, einzeln entscheidet nur Seed 1. Der Abstand zur Schwelle ist klein (z 2,28).
- **Je Runde (Netto-Punkte B minus A, z in Klammern):** Seed 1 R1 +0,59 (3,88), R2 +0,17 (0,60), R3 -0,32 (-0,90),
  R4 +0,55 (0,88), R5 +0,53 (1,10); Seed 2 R1 +0,25 (1,62), R2 -0,06 (-0,16), R3 +0,02 (0,04), R4 +0,65 (1,36),
  R5 +0,32 (0,61). Einzeln signifikant ist nur Runde 1 von Seed 1; das passt zur Offline-Lesung (par.1b: Wirkung
  vorn). Kein Effekt allein in R5 (das registrierte Warnzeichen tritt nicht auf).
- **Standard-Kennzahlen, Seite A / Seite B je Partie (Seed 1; Seed 2):** eigene Punkte 51,81 / 53,69; 51,11 / 52,28.
  Volle Spalten 0,80 / 0,84; 0,83 / 0,94. Spalten >= 4: 2,33 / 2,33; 2,29 / 2,32. Spalten >= 3: 3,35 / 3,33;
  3,27 / 3,25. Maximale Spaltenhoehe 5,56 / 5,61; 5,60 / 5,66. Volle Zeilen 0,13 / 0,13; 0,09 / 0,07.
  Zeilenfuellung (Summe) 17,93 / 17,86; 17,66 / 17,79. Strafleiste gesamt 9,88 / 9,13; 9,85 / 9,53. Spezialfelder
  belegt 1,25 / 1,30; 1,33 / 1,28. Plattenpunkte A minus B -0,36 [-1,10; 0,37]; +0,01 [-0,71; 0,73]. Posten
  B minus A ueber alle Runden: Strafleiste -0,76 (z -1,97) und -0,32 (z -0,82), vertikal +0,12 (0,23) und +0,97
  (2,23), horizontal +0,07 und +0,28, Spezialpunkte +0,12 und -0,10. Der Gewinn kommt also nicht aus den Platten,
  sondern aus weniger Strafleiste (Seed 1) und vertikalen Punkten (Seed 2); die Reihen- und Spaltenauslastung ist
  praktisch gleich.
- **Vorstufe K8a, VOR dem Lesen der Arena gelaufen** (`tools/probes/value_tower_move_divergence.py`, A = g2-b38sN
  Epoche 2, B = g2-b53sN, Spec g2-b28sN, n 500 Drafting-Stellungen je Seed (100 je Runde), Grundmenge Stellungen des
  Tessa-Val-Satzes, Einheit Anteil der Stellungen mit verschiedenem gewaehltem Zug; Artefakte
  `evaluations/artifacts/value_move_divergence_t5_s{1,2}.json`):

  | | R1 | R2 | R3 | R4 | R5 | gesamt (SE) |
  | --- | --- | --- | --- | --- | --- | --- |
  | Seed 1, A gegen B | 0,28 | 0,24 | 0,16 | 0,15 | 0,00 | 0,166 (0,017) |
  | Seed 1, A gegen A (zweiter Such-Seed) | 0,31 | 0,24 | 0,24 | 0,22 | 0,04 | 0,210 (0,018) |
  | Seed 2, A gegen B | 0,17 | 0,22 | 0,17 | 0,07 | 0,00 | 0,126 (0,015) |
  | Seed 2, A gegen A (zweiter Such-Seed) | 0,30 | 0,30 | 0,29 | 0,17 | 0,11 | 0,234 (0,019) |

  Der Anteil A gegen B liegt UNTER dem Wert A gegen A. Das ist kein Widerspruch: A und B suchen mit DEMSELBEN
  Such-Seed, der Vergleich A gegen A mit einem ZWEITEN; der zweite ist hier also kein Boden, sondern die
  Streuung durch den Seed. Lesbar ist: die Bloecke aendern bei gleichem Seed den Zug an 13 bis 17 Prozent der
  Stellungen, in R5 nie (dort wirken sie nicht), und ein Seed-Wechsel aendert mehr Zuege als A1. Mittlere
  Betragsdifferenz des Wurzelwerts A-B 0,0173 / 0,0179 gegen A-A 0,0088 / 0,0074. **Lesart (Koordinator):** K8a
  haette aus diesen Zahlen einen kleinen Abstand vorhergesagt, und die Arena findet einen kleinen (+1,52). Mehr
  traegt ein Punkt nicht; die Richtung liefert K8a nicht.
- **Laufzeit:** Arena 5.292,1 s (Seed 1, 13,23 s je Partie) und 4.729,3 s (Seed 2, 11,82 s je Partie), 14 Threads,
  GEBREMST (GPU-Training g2-b44 daneben; t3 allein 4.088,8 s). K8a 853,8 s und 678,7 s, 6 Prozesse, GEBREMST
  (GPU-Training, zeitweise `cargo test` einer Parallelsitzung).
- **Folge fuer den Plan:** die Bedingung "traegt A1 im Spiel nicht, dann g2-b62 und die vierte Zielquelle zur
  Zurueckstellung vorlegen" (Tuerme-Prereg par.10) ist NICHT eingetreten. t5 ist damit der Bezug, gegen den ein
  Rundenergebnis-Arm (par.3) seinen Mehrwert zeigen muesste: +1,52 Punkte je Partie.
- **ENTSCHIEDEN (Nutzer 2026-12-07):** auf die Frage "Bleibt g2-b62 (Rundenergebnis-Ziel) damit im Plan?" die
  Antwort *"Ja, bleibt"*. g2-b62 bleibt an seiner Stelle in der registrierten Reihenfolge (Tuerme-Prereg par.10,
  Schritt 7, zusammen mit g2-b49); am Stand "ENTWURF, nicht gebaut" aendert das nichts.

## par.10 Programm: Rundenkopf-Derivate am GEMEINSAMEN Netz (registriert 2026-12-08, VOR Bau und Lauf)

- **Nutzer 2026-12-08:** *"ich denk das nachtrainieren der rundenkoepfe ist ein guter weg (mit all den derivaten)"*,
  zur zu kurzen Liste des Koordinators *"wir haben ein paar mehr derivate fuer die rundenkoepfe. die verschwinden
  nicht einfach"*, dann *"ja pruef das und registrier es und stell alle zwei tuerme aeste zurueck. gib mir dann auch
  gleich eine auftragskette fuer die zweitmaschine"*. Die Tuerme-Aeste sind zurueckgestellt
  (`PREREG_entity_shared_base_towers.md` par.13); die Tuerme-Fassung von g2-b62 ebenso.
- **Grundform:** das gemeinsame Netz g2-b25sN Epoche 2, dieselbe Basis wie g2-b28sN. Jeder Arm ist A1 wie bei
  g2-b28 (`tools/chains/entity_g2_b28_remote.ps1:36`: Rezept `models/entity_g2_b25.recipe.json`, Klasse `base`,
  4 Epochen, Lernrate des Rezepts, kein `--train-manifest`, kein `--seed`) plus genau der Schalter des Derivats. Der
  Stand unterscheidet sich von g2-b28sN damit NUR in den Rundenbloecken R1 bis R4; Hauptkopf, Rumpf und Policy sind
  dieselben.
- **Bestand, auf dem das steht (alles an Tuerme-Staenden auf 128 kalt gemessen, Tuerme-Prereg par.10):** freie
  Logits mit hartem Ziel g2-b53 -5,67 gegen g2-b28; parametrisch `logistic` g2-b55 -3,31, gegen den Bezug gleicher
  Lernrate g2-b54 +3,64 (z +3,6, Differenz zweier Arenen); weiches Form-Ziel g2-b57 -4,97; `logistic2` g2-b56 ohne
  Lauf zurueckgestellt. Am gemeinsamen Netz ist bisher nur die Grundform gemessen (g2-b28 selbst).
- **Arme (je 2 Seeds; g2-b72 bis g2-b77 und t9 bis t14 vor der Vergabe gegriffen, ohne Treffer; naechste freie
  g2-b78, Tag t15):**

  | Kennung | Derivat | Schalter von `round_block_probe.py` | Tag | Bau |
  | --- | --- | --- | --- | --- |
  | g2-b72 | weiches Form-Ziel je Block, freie Logits | `--block-target soft_form --block-form-sigma-by-round 5.10,4.91,4.51,3.73` | t9 | keiner |
  | g2-b73 | Lehrer-Ziel der Folgerunde, mu 0,5 | `--block-target teacher_next_round --block-form-teacher models/alphazero_g2-b28sN.pth --block-form-teacher-mu 0.5 --block-form-teacher-output round_blocks` | t10 | keiner |
  | g2-b74 | dasselbe, mu 0,8 | wie g2-b73 mit `0.8` | t11 | keiner |
  | g2-b75 | parametrischer Kopf `logistic` je Block | `--block-head logistic` | t12 | Export und Paritaet |
  | g2-b76 | parametrischer Kopf `logistic2` je Block | `--block-head logistic2` | t13 | Export und Paritaet |
  | g2-b77 | weiches Ziel plus `logistic` | beide Schalter | t14 | Export und Paritaet |

  Die vierte Zielquelle `d` (par.4) ist seit 2026-12-08 als g2-b87 registriert (par.11).
- **Festlegungen, und woher sie kommen:** die Breiten des weichen Ziels sind die ersten vier Werte von
  `margin_form_sigma_by_round` aus `models/entity_g2_b52.recipe.json:47` (Bauform von g2-b52 / g2-b57). Lehrer und
  mu von g2-b73 / g2-b74 sind BESTAETIGT (Nutzer 2026-12-08, auf "Lehrer g2-b28 mit mu 0,5 und 0,8 fuer g2-b73
  und g2-b74 bestaetigen?": *"Ja, so"*; par.6): Lehrer
  g2-b28sN mit Ausgang Rundenbloecke (Ausgang entschieden am 2026-12-08, par.6), mu 0,5 und 0,8 wie bei g2-b49
  vorgesehen. Der Lehrer hat denselben Rumpf wie der Schueler.
- **Entscheidungsmetrik (vor dem Lauf):** Arena wie Tuerme-Prereg par.10, Seite A = g2-b28sN, Seite B = Kandidat,
  je Seed 200 Paare fester Laenge @400, Blockgroesse 5, nativ, `sequential`, Spec von g2-b28sN auf beiden Seiten;
  gepoolte Margin B minus A ueber 80 Bloecke, z >= 2 traegt, z <= -2 verliert; je Runde gelesen, mit den sechs
  Standard-Kennzahlen. Offline dazu `slope_p` / `slope_eu` und Brier je Runde gegen g2-b28sN auf dem Tessa-Val-Satz
  (Kriterium "robust", `PREREG_entity_value_metric_validation.md` par.7d). Ein Arm, der traegt, wird Grundform fuer
  die Kombinationen; g2-b77 laeuft nur, wenn g2-b72 oder g2-b75 nicht verliert.
- **Ausfuehrbarkeit (Stand 2026-12-08):** A1-Training, native Inferenz und Arena-Kette tragen das gemeinsame Netz
  ohne Umbau (die Arena-Kette hat dafuer einen eigenen Zweig, `tools/chains/entity_g2_towers_a1_arena.ps1:52-60`).
  Export und Paritaet kannten die parametrischen Bloecke am gemeinsamen Netz nicht; der Umbau ist GEBAUT
  (`export_onnx.py`: `write_round_block_param_metadata`, Blockform aus dem Checkpoint vor dem Laden;
  `tools/probes/entity_native_margin_parity.py`: Bau ueber `build_model_from_checkpoint_with_round_blocks`; Test
  `test_single_net_export_carries_block_form` in `tools/tests/test_round_block_forms.py`) und an EINEM echten Stand
  abgenommen: g2-b75s1 (`--block-head logistic`), Kette `entity_g2_single_net_block_arm.ps1` mit Exit 0, Export
  schreibt `mosaic.round_block_param=logistic`, native Inferenz meldet `rundenbloecke=true bloecke=logistic`,
  Paritaet BESTANDEN (n = 600 Zustaende, Grundmenge 465 Drafting / 135 Tiling, Einheit groesste absolute
  Abweichung nativ gegen torch; groesster Wert 3,1e-05 in den Policy-Logits, Wert-Ausgaenge unter 5e-06;
  `evaluations/artifacts/entity_native_margin_parity_g2-b75s1.json`). A1 von g2-b75s1: bester Stand je Block
  Epoche 4 / 4 / 3 / 4, Laufzeit 3.292 s GEBREMST (`round_block_posttrain_g2-b75s1.json`). Das ist die Abnahme des
  Werkzeugs, KEIN Ergebnis des Arms (das liefert die Arena t12). UNGEPRUEFT bleiben: ein echter Lauf mit
  Lehrer-Ziel, ein Lauf mit `logistic2`, und alles auf der zweiten Maschine.
- **Kette und Anweisung:** `tools/chains/entity_g2_single_net_block_arm.ps1` (A1, Export, Paritaet, Spec),
  `tools/chains/entity_g2_block_arms_remote.md` (Auftragskette der zweiten Maschine, Teil 1: g2-b72 bis g2-b74,
  Teil 2 in Abschnitt 7: g2-b75 bis g2-b77).
- *Nachtrag 2026-12-10, Seed-Anteil (`PREREG_arena_seed_variance.md` par.3): z -2,41 wird mit tau^2 0,34 zu -2,08, mit 0,07 zu -2,33; das Urteil haelt. Das registrierte Urteil gilt weiter, die Regel vom 2026-12-23 wirkt nicht rueckwirkend (ebd. par.6).*
- **ERGEBNIS g2-b72 / Arena t9 (2026-12-08, zweite Maschine, laut Bericht exklusiv, 14 Threads): VERLIERT.** Gepoolt
  Margin B minus A -1,69 Punkte je Partie (SE 0,70, z -2,41; n = 80 Bloecke zu 5 Paaren, Grundmenge 400 Partien
  je Seed @400). Je Seed: s1 -3,31 (SE 0,99, z -3,34), s2 -0,06 (SE 0,93, z -0,07); die Seeds sind uneinig, den
  Verlust traegt Seed 1. Je Runde (Netto-Punkte B minus A, s1 / s2): R1 -0,53 (z -4,10) / -0,55 (z -4,98), R2 -0,92
  (z -3,33) / -0,36 (z -1,20), R3 -1,06 (z -2,61) / -0,64 (z -1,44), R4 -0,55 / +0,37, R5 -0,35 / +0,98 (z +1,79).
  Runde 1 kostet in beiden Seeds. Kennzahlen je Seite (A / B, Mittel je Partie; s1, dann s2): eigene Punkte
  59,12 / 55,80 und 56,27 / 56,21; volle Spalten 1,00 / 0,92 und 0,99 / 1,00; Spalten >= 4 2,46 / 2,32 und
  2,33 / 2,33; Spalten >= 3 3,38 / 3,29 und 3,28 / 3,29; Zeilenfuellung (Summe) 18,36 / 17,96 und 18,06 / 18,14;
  volle Zeilen 0,13 / 0,07 und 0,09 / 0,11; Strafleiste gesamt 8,79 / 8,62 und 9,08 / 9,27; Plattenpunkte A minus
  B -0,10 [-0,82; 0,62] und -0,13 [-0,91; 0,65] (nicht je Kriterium aufgeschluesselt gelesen; liegt in
  `towers_a1_t9_s{1,2}_plate_points.json`). Komponenten s1 gesamt: horizontal -1,77 (z -4,24), vertikal -0,94
  (z -2,47). Vom Koordinator nachgerechnet mit `tools/probes/towers_arena_block_summary.py t9 g2-b72` an den
  geholten Artefakten `towers_a1_t9_s{1,2}_*`. Laufzeit 2.256,9 / 2.285,5 s, 5,64 / 5,71 s je Partie. Bau: A1
  573,4 / 572,0 s, bester Stand je Block s1 4 / 4 / 3 / 4, s2 4 / 4 / 4 / 4, Paritaet bestanden (Bericht der
  Verbindungssitzung, `tools/chains/entity_g2_block_arms_report.md`). ABWEICHUNG: das Wheel der zweiten Maschine
  steht auf Engine-Commit `f93cfbe4` statt `b7189a85`; Gleichheitspruefung GLEICH und Anker-Drift GRUEN dafuer laut
  Verbindungssitzung (`arena_load_bytecheck_second_machine_f93cfbe4.json`,
  `anchor_drift_second_machine_f93cfbe4.json`), vom Koordinator nicht nachgeprueft. FOLGE: g2-b72 erfuellt die
  Bedingung fuer g2-b77 nicht; sie haengt an g2-b75 (t12). Offline-Groessen (`slope_p`, Brier je Runde gegen
  g2-b28) fuer g2-b72 sind nicht gelesen.
- **ERGEBNIS g2-b73 / Arena t10 (2026-12-08, zweite Maschine, laut Bericht ohne Nebenlast, 14 Threads, Wheel
  `f93cfbe4` wie bei t9): OFFEN.** Gepoolt Margin B minus A +0,40 Punkte je Partie (SE 0,72, z +0,56; n = 80
  Bloecke zu 5 Paaren, Grundmenge 400 Partien je Seed @400). Je Seed: s1 -0,33 (SE 0,98, z -0,34), s2 +1,14
  (SE 1,05, z +1,08). Je Runde (Netto-Punkte B minus A, s1 / s2): R1 -0,19 (z -1,54) / -0,20 (z -1,44), R2 +0,08 /
  +0,93 (z +3,34), R3 -1,43 (z -3,52) / -0,36, R4 -0,30 / +0,92 (z +1,86), R5 +0,85 / -0,22. Kein Rundenbefund
  steht in beiden Seeds; R1 ist in beiden leicht negativ, schwaecher als bei g2-b72. Kennzahlen je Seite (A / B,
  Mittel je Partie; s1, dann s2): eigene Punkte 57,15 / 56,82 und 56,35 / 57,49; volle Spalten 1,00 / 0,97 und
  1,05 / 1,03; Spalten >= 4 2,34 / 2,31 und 2,35 / 2,34; Spalten >= 3 3,32 / 3,27 und 3,24 / 3,31;
  Zeilenfuellung (Summe) 18,17 / 17,96 und 18,11 / 18,09; Strafleiste gesamt 8,86 / 8,78 und 9,13 / 8,63;
  Plattenpunkte A minus B -0,66 [-1,38; 0,06] und -0,07 [-0,79; 0,66] (nicht je Kriterium gelesen). Vom
  Koordinator nachgerechnet mit `towers_arena_block_summary.py t10 g2-b73` an den geholten Artefakten. Laufzeit
  2.253,8 / 2.336,7 s. Bau (Bericht der Verbindungssitzung): Lehrer `g2-b28sN`, mu 0,5, Quelle `next_round`,
  Ausgang `round_blocks`, kein Abbruch; bester Stand je Block 4 / 4 / 3 / 4 in beiden Seeds; A1 567,7 / 562,1 s;
  Paritaet bestanden. Damit ist der Lehrer-Pfad an den Bloecken einmal echt gelaufen. FOLGE: g2-b73 traegt nicht
  und verliert nicht; keine Grundform. t11 (mu 0,8) folgt.
- **ERGEBNISSE t11 bis t13 (2026-12-08, zweite Maschine, Wheel `f93cfbe4` wie t9; vom Koordinator nachgerechnet am
  selben Tag mit `python -X utf8 tools/probes/towers_arena_block_summary.py <Tag> <Arm>` an den geholten Artefakten
  `evaluations/artifacts/towers_a1_t1{1,2,3}_s{1,2}_*`).** Gemeinsam: je Seed 200 Paare = 40 Bloecke zu 5 Paaren,
  Grundmenge 400 Partien je Seed @400, Einheit Punkte Margin je Partie B minus A, SE und z auf Block-Ebene; je Runde
  Netto-Punkte B minus A, Kennzahlen als Mittel je Partie und Seite (A = g2-b28sN / B = Kandidat). Nebenlast und
  Bau-Angaben nur laut Bericht der Verbindungssitzung, nicht nachgeprueft.
  - **g2-b74 / t11 (Lehrer-Ziel der Folgerunde, mu 0,8): OFFEN.** Gepoolt -0,51 (SE 0,60, z -0,85; 80 Bloecke); s1
    -0,65 (SE 0,75, z -0,86), s2 -0,37 (SE 0,93, z -0,39). Je Runde s1 / s2: R1 -0,05 / -0,35 (z -3,12), R2 -0,21 /
    +0,73 (z +2,68), R3 +0,03 / -1,10 (z -2,49), R4 +0,56 / +0,05, R5 -1,01 (z -1,82) / +0,17; kein Rundenbefund
    steht in beiden Seeds. Eigene Punkte 57,78 / 57,13 und 56,81 / 56,44; volle Spalten 1,02 / 0,97 und 1,06 / 1,00;
    Spalten >= 4 2,32 / 2,29 und 2,34 / 2,32; Spalten >= 3 3,42 / 3,35 und 3,30 / 3,30; Zeilenfuellung (Summe)
    18,17 / 17,95 und 18,05 / 18,07; Strafleiste gesamt 9,05 / 8,95 und 8,53 / 9,26; Plattenpunkte A minus B -0,03
    [-0,68; 0,62] und -0,13 [-0,78; 0,52]. Posten s1: Spezialpunkte -0,49 (z -2,72). Laufzeit 2.239,2 / 2.276,1 s,
    5,60 / 5,69 s je Partie. FOLGE: wie g2-b73 keine Grundform; mu 0,5 und 0,8 unterscheiden sich nicht erkennbar
    (Nebeneinander zweier Arenen, nicht gepaart).
  - **g2-b75 / t12 (parametrischer Kopf `logistic`): OFFEN, nahe an der Verlustschwelle.** Gepoolt -1,05 (SE 0,58,
    z -1,79); s1 -0,39 (SE 0,78, z -0,50), s2 -1,70 (SE 0,87, z -1,97). Je Runde s1 / s2: R1 -0,12 / -0,18, R2
    -0,17 / -0,31, R3 -0,10 / -0,15, R4 -0,09 / -0,45, R5 +0,44 / +0,18: R1 bis R4 in beiden Seeds negativ, keine
    Runde einzeln signifikant. Eigene Punkte 57,82 / 57,43 und 57,29 / 55,59; volle Spalten 1,00 / 0,98 und 1,06 /
    0,98; Spalten >= 4 2,37 / 2,35 und 2,33 / 2,29; Spalten >= 3 3,36 / 3,33 und 3,30 / 3,22; Zeilenfuellung 18,23 /
    17,93 und 18,21 / 17,99; Strafleiste gesamt 9,06 / 8,38 und 9,53 / 8,76 (B in beiden Seeds niedriger);
    Plattenpunkte A minus B +0,35 [-0,35; 1,05] und +0,78 [0,05; 1,51]. Posten s2: horizontal -0,92 (z -2,11).
    Laufzeit 6.258,6 / 4.995,3 s, 15,65 / 12,49 s je Partie gegen rund 5,6 bis 5,7 s in t11 und t13: AUFFAELLIG,
    Ursache ungeprueft (die Verbindungssitzung vermutet Fremdlast, weil t13 mit ebenfalls parametrischem Block
    normal lief; Herleitung).
  - *Nachtrag 2026-12-10, Seed-Anteil (`PREREG_arena_seed_variance.md` par.3): z -2,11 wird mit tau^2 0,34 zu -1,67, mit 0,07 zu -1,99. Das registrierte Urteil gilt weiter, die Regel vom 2026-12-23 wirkt nicht rueckwirkend (ebd. par.6).*
  - **g2-b76 / t13 (parametrischer Kopf `logistic2`): VERLIERT.** Gepoolt -1,13 (SE 0,53, z -2,11); s1 -1,69
    (SE 0,78, z -2,18), s2 -0,56 (SE 0,73, z -0,76); gleiche Richtung, den Verlust traegt Seed 1. Je Runde s1 / s2:
    R1 +0,02 / -0,24 (z -1,85), R2 -0,75 (z -2,74) / -0,10, R3 -1,48 (z -3,19) / -1,02 (z -2,45), R4 0,00 / +0,41,
    R5 +0,58 / +0,36: Runde 3 kostet in BEIDEN Seeds signifikant. Eigene Punkte 58,66 / 56,96 und 56,93 / 56,37;
    volle Spalten 1,06 / 0,98 und 1,03 / 1,02; Spalten >= 4 2,41 / 2,26 und 2,33 / 2,25; Spalten >= 3 3,33 / 3,20
    und 3,34 / 3,24; Zeilenfuellung 18,32 / 17,82 und 18,22 / 17,92; Strafleiste gesamt 9,17 / 8,35 und 9,56 / 8,58
    (B niedriger, wie bei g2-b75); Plattenpunkte A minus B +0,07 [-0,70; 0,83] und -0,03 [-0,77; 0,71]. Posten s1:
    horizontal -1,60 (z -3,66), vertikal -1,73 (z -4,00). Laufzeit 2.278,2 / 2.294,8 s, 5,70 / 5,74 s je Partie.
  - **Gemeinsame Lesung der parametrischen Koepfe (g2-b75, g2-b76):** beide spielen mit weniger Strafleiste und
    weniger Brettpunkten als g2-b28 (Zeilenfuellung und Spalten >= 3 in allen vier Laeufen unter Seite A); sie
    bauen vorsichtiger und verlieren dabei mehr, als sie an der Strafleiste sparen. Plattenpunkte nicht je
    Kriterium gelesen (liegt in `towers_a1_t1{1,2,3}_s{1,2}_plate_points.json`); Offline-Groessen (`slope_p`, Brier
    je Runde gegen g2-b28) fuer g2-b74 bis g2-b76 nicht gelesen.
  - **BILANZ des Programms vor t17:** sechs Varianten registriert, fuenf gelaufen: zwei verlieren (g2-b72, g2-b76),
    drei offen (g2-b73 +0,40, g2-b74 -0,51, g2-b75 -1,05), keine traegt; g2-b77 geschlossen. Keine Grundform fuer
    Kombinationen. Offen war nur noch g2-b87 / t17; NACHTRAG: t17 ist gelaufen, g2-b87 TRAEGT gepoolt (+1,34,
    z 2,39), getragen von Seed 2 allein (par.11).
- **g2-b77 / t14: GESCHLOSSEN OHNE LAUF (Nutzer 2026-12-08: *"Ja, g2-b77 schließen"*).** Nichts gebaut, nichts
  gelaufen. Grund: beide Bausteine der Kombination sind negativ. g2-b72 (weiches Ziel) VERLIERT (t9, oben); g2-b75
  (`logistic`) steht in t12 bei gepoolt -1,05 Punkten (SE 0,58, z -1,79, 80 Bloecke; beim Entscheid nur laut
  Bericht der Verbindungssitzung, danach nachgerechnet, Eintrag oben). Die registrierte Bedingung
  ("g2-b77 laeuft nur, wenn g2-b72 oder g2-b75 nicht verliert") waere ueber g2-b75 formal erfuellt gewesen; der
  Schluss ist ein Nutzer-Entscheid, kein Ergebnis der Regel. Kennung g2-b77 und Tag t14 bleiben vergeben.
- **Schon gemessen und deshalb NICHT Teil des Programms** (`PREREG_entity_value_target.md` par.10.29 bis 10.31):
  weniger Stellungen je Partie (q = 1/4 und 1/16, auch je Runde gestaffelt) und die lambda-Mischung; q = 1/4 und
  lambda 0,3 stehen im Rezept von g2-b25.

## par.11 g2-b87: Zielquelle `d` am gemeinsamen Netz (registriert 2026-12-08, VOR dem Bau)

Nutzer 2026-12-08, ueber die Kalibrierungs-Sitzung: *"gib das dem koordinator weiter. wir sollten uns hier nach dem
kalibrierungsrun b73 oder b74 im detail runde 1 ansehen. das sollte recht flott gehen"*; dann auf die vorgelegte
Lesung: *"ja die lesung stimmt, registriere d als b87"*.

- **Frage:** tragen die Rundenbloecke besser, wenn ihr Ziel fuer die Rest-Margin aus der VORHERGESAGTEN Verteilung
  des Rundenergebnisses zusammengesetzt wird statt aus dem einen beobachteten Rundenergebnis (Quelle `b`,
  g2-b73 / g2-b74)? Anlass: Runde 1 ist bei g2-b72 und g2-b73 in beiden Seeds negativ (par.10, t9: -0,53 / -0,55;
  t10: -0,19 / -0,20 Punkte), und der Blatt-Fit der Stauchung loest Runde 1 nicht auf (Zwischenstand g2-b28s1:
  n = 286 Blaetter in R1, Steigung 0,81, Intervall 0,17 bis 1,44; Angabe der Kalibrierungs-Sitzung, nicht
  nachgeprueft), weil das Ziel dort die ganze Restpartie traegt.
- **Bestaetigte Lesung (par.4, par.5):** (1) jeder Block lernt die Margin SEINER Runde als Verteilung; (2) das
  Ziel fuer die Rest-Margin ist die Rundenverteilung des Blocks am aktuellen Zustand, gefaltet mit der Verteilung
  des Lehrers am tatsaechlich erreichten Start der Folgerunde (EINE Faltung, nicht alle offenen Runden aus
  Bloecken); (3) das Ziel ist von selbst weich, in Runde 1 am breitesten; (4) Blattwert und Suche bleiben
  unveraendert, die Naht liegt nur im Trainingsziel.
- **Aufbau in zwei Stufen, je 2 Seeds, auf `g2-b25sN_p_ep2` wie g2-b28 und g2-b72 bis g2-b77:**
  - Stufe 1: Bloecke R1 bis R4, die das Rundenergebnis ihrer Runde als Verteilung ausgeben (Ziel: beobachtete
    Rundenmargin; Ausgangsbereich und Zahl der Bereiche werden beim Bau aus der ausgezaehlten Verteilung der
    Rundenmargin festgelegt und hier nachgetragen, bevor trainiert wird). Diese Bloecke spielen nicht.
  - Stufe 2: Bloecke in der Bauform von g2-b28 (Rest-Margin, 111 Bereiche), Ziel = Faltung aus Stufe-1-Verteilung
    und Lehrer `g2-b28sN` (Ausgang Rundenbloecke, Quelle Folgerunde, wie g2-b73); fuer R4 ist der Lehrer der
    Hauptkopf in R5. **mu = 0,0** (GEAENDERT 2026-12-08 vor dem Bau, Nutzer: *"starte mit mu = 0. sonst haben
    wir wieder handgecraftete terme"*): das Ziel ist die reine Faltung, ohne Beimischung der Form des echten
    Partie-Endes. Zuerst registriert war mu 0,5 wie bei g2-b73. Hinweis fuer den Vergleich: g2-b73 mischt mit
    mu 0,5 (Ziel = mu mal Form des Partie-Endes plus (1 - mu) mal verschobene Lehrer-Form,
    `tools/round_block_forms.py:27-33`, gelesen von der Kalibrierungs-Sitzung); g2-b87 gegen g2-b73 unterscheidet
    sich damit in ZWEI Dingen, Quelle des Rundenanteils und mu. Ein weiterer mu-Wert nur auf Nutzer-Entscheid.
- **Entscheidungsmetrik (vor dem Lauf):** Arena t17 wie par.10: Seite A = g2-b28sN, Seite B = g2-b87sN, je Seed
  200 Paare fester Laenge @400, Blockgroesse 5, nativ, `sequential`, Spec von g2-b28sN; gepoolte Margin B minus A
  ueber 80 Bloecke, z >= 2 traegt, z <= -2 verliert. Pflicht-Lesepunkt: Margin in Runde 1 je Seed, verglichen mit
  g2-b73 (t10). Offline dazu Brier je Runde der Bloecke gegen g2-b28sN und g2-b73sN auf dem Tessa-Val-Satz.
- **Vor dem Bau billig auszuzaehlen (aus par.5 uebernommen, weiter offen):** Korrelation zwischen Rundenergebnis r
  und Rest-Margin ab r+1 je Partie im Val-Satz; sie sagt, wie viel Breite die eine Faltung falsch setzt.
- **AUSZAEHLUNG (2026-12-08, `tools/probes/round_margin_distribution_count.py`, Artefakt
  `evaluations/artifacts/round_margin_distribution_count.json`, Laufzeit 14,2 s GEBREMST):** Grundmenge
  Tessa-Val-Satz, 150 Dateien, 302.995 Zeilen, 1.500 Partien; Einheit Punkte. Definition wie im Bestand von
  `teacher_next_round` (`engine/py/margin_form_teacher.py:90-123`, Angabe des Subagenten): Ziel der Stufe 1 ist der
  REST DER RUNDE AB DER ZEILE, shift_i = s mal round(m_now_j) minus round(m_now_i), j = erster Record der
  Folgerunde, s = Vorzeichen am Spielerwechsel. Teleskop-Probe laut Artefakt in 1.500 von 1.500 Partien
  (`telescoping_games_ok`, vom Koordinator am Artefakt gelesen). Rest der Runde ab der Zeile, n Zeilen R1 bis R4
  57.147 / 67.540 / 65.846 / 63.659: Streuung 2,30 / 5,64 / 8,16 / 10,63, min / max -11 / 11, -24 / 24, -36 / 36,
  -39 / 39; ausserhalb von [-30, 30]: 0 / 0 / 0,014 % / 0,41 % (Bericht des Subagenten; am Artefakt vom
  Koordinator gelesen sind die Partie-Werte R1 bis R3: Streuung 2,96 / 5,92 / 7,84). Korrelation Rundenergebnis
  gegen Rest ab der Folgerunde je Partie (n = 1.500): R1 -0,057, R2 -0,011, R3 -0,015, R4 +0,053; Streuung der
  Summe mit Kovarianz gegen bei Unabhaengigkeit 20,74 / 20,91, 20,70 / 20,76, 19,90 / 20,00, 18,40 / 17,96. Die eine
  Faltung setzt die Breite also nur in R4 um rund 2,5 Prozent zu schmal. Die Vorab-Auszaehlung in par.5 (andere
  Grundmenge, Arenen w5) hatte fuer R4 -0,036; der Unterschied ist nicht untersucht.
- **FESTLEGUNG VOR DEM TRAINING (Koordinator, 2026-12-08): Grenze b = 30, also 61 Klassen (-30..30, ganze
  Punkte), fuer alle vier Bloecke gleich.** Geklemmt wuerden 0 / 0 / 0,014 % / 0,41 % der Ziele. Gruende: eine
  Bauform ohne Rundenschalter; Grenzen je Runde waeren an den Raendern einer Stichprobe von 1.500 Partien
  festgezurrt. Fruehstopp der Stufe 1 auf der Kreuzentropie dieses Ziels je Block (Auswahlhaelfte), Stufe 2 auf
  Brier wie der Bestand.
- **Bau: GEBAUT am 2026-12-08, kein echter Lauf.** `tools/round_block_forms.py` (`round_margin_targets`,
  `make_round_blocks_round_margin`, `round_margin_block_loss`, `round_margin_checkpoint` ohne `model_state` und mit
  `playable: False`, `convolve_round_with_rest`, `round_dist_convolved_target`), `tools/probes/round_block_probe.py`
  (`--block-target round_margin` / `round_dist_convolved`, `--block-round-margin-bound`,
  `--block-round-dist-source`), Kette `tools/chains/entity_g2_b87.ps1` (nur Trockenlauf). Stufe-1-Datei
  `models/round_margin_blocks_g2-b87s<Seed>_r.pth` (nicht exportierbar). Vom Koordinator geprueft: Faltung an
  einer Handrechnung mit Randklemmung (Ergebnis 0,12 / 0,38 / 0,50 wie erwartet), `test_round_dist_convolved`
  16 Tests OK (selbst gelaufen). Laut Subagent dazu OK: `test_round_block_forms` 24, `test_round_block_probe` 23,
  `test_entity_towers_net` 33 [Test im Test-Review 2026-12-19 entfernt], `test_towers_value_arms` 62 (danach auf 34 gekuerzt). UNGEPRUEFT: ein Lauf auf echten Daten (Laufzeit und
  Speicher der Faltung je Batch, Stufe-1-Stand mit echten Gewichten laden); die Lehrer-Tabelle
  `data/.teacher_form_*.pt` liegt auf der Hauptmaschine nicht und wird beim ersten Lauf neu gerechnet. Die Kette
  bricht ab, wenn Zieldateien schon liegen (kein Neustart ohne Aufraeumen).
- **KORREKTUR DES VERLUSTS VOR DEM ERSTEN LAUF (Koordinator, 2026-12-08; dem Nutzer gemeldet, Widerspruch
  moeglich):** der erste Bau haengte das gefaltete Ziel in den Bestandsverlust (`margin_round_block_loss` mit
  `form_teacher`). Der zerlegt in einen Seiten-Term gegen s = lambda mal y plus (1 - lambda) mal p_root und einen
  Form-Term, in dem das Ziel auf die EINGETRETENE Seite beschnitten wird (`engine/py/margin_dist.py`, ca. Zeile
  250 bis 283, vom Koordinator gelesen; Hinweis der Kalibrierungs-Sitzung). Bei mu = 0 truege die Faltung damit
  nur die Form innerhalb der eingetretenen Seite, die Seite lernte weiter gegen das harte Ergebnis mit
  p_root-Beimischung. Das widerspricht der bestaetigten Lesung (Ziel = die Faltung) und dem Entscheid mu = 0
  (*"sonst haben wir wieder handgecraftete terme"*). FESTLEGUNG: Stufe 2 von g2-b87 lernt mit schlichter
  Kreuzentropie ueber alle 111 Bereiche gegen die gefaltete Verteilung, ohne Seiten-Zerlegung und ohne
  Beimischung. Die beschnittene Variante bleibt als Schalter erhalten, ist aber KEIN registrierter Arm. Der
  gestartete Lauf (Seed 1, Stufe 1) wurde nach rund einer Minute abgebrochen, bevor er etwas schrieb (geprueft:
  keine Dateien `g2-b87` unter `models/` und `evaluations/artifacts/`). Stufe 1 ist vom Befund nicht betroffen
  (eigene Kreuzentropie auf dem Rundenrest).
- **Dazu gemessen von der Kalibrierungs-Sitzung (nicht nachgeprueft; `tools/probes/round_block_near_target_probe.py`,
  `evaluations/artifacts/round_block_near_target_g2-b28s1_games.json`, n = 400 Partien von g2-b28s1 in Arena-Form,
  15.651 Stellungen in R1, Einheit Stellung, Block Partie):** bei g2-b73 korreliert der beschnittene Lehrer-Anteil
  mit dem echten Partie-Ende zu 0,951 / 0,954 / 0,959 / 0,961 (R1 bis R4), der unbeschnittene nur zu 0,287 /
  0,393 / 0,576 / 0,729. Die Bloecke von g2-b73s1 und g2-b28s1 sind dort in keiner Runde ueber die Intervalle
  hinaus zu unterscheiden. Lesart: g2-b73 / g2-b74 pruefen das nahe Ziel nur in der Form, nicht in der Seite; t10
  (OFFEN) ist damit kein Urteil ueber ein Rundenergebnis-Ziel, das auch die Seite traegt.
- **Lesepunkt NAHT R4 / R5 (Nutzer 2026-12-08: *"ich sag nicht das es schlecht ist, nur will ich
  sensibilisieren"*, zur Mischung aus weichem Ziel in R1 bis R4 und hartem Ziel des Hauptkopfs in R5):** bei
  g2-b87 und jedem Arm, dessen Bloecke Form oder Ziel vom Hauptkopf abweichen, werden die Margin in Runde 4 und
  Runde 5 je Seed getrennt gegen g2-b28 gelesen; offline dazu Steigung und Breite der Verteilung von Block R4
  gegen den Hauptkopf in R5 auf dem Tessa-Val-Satz.
- **OFFLINE-ERGEBNIS g2-b87 (2026-12-08, beide Seeds gebaut, Paritaet bestanden; Arena t17 steht aus):** Bloecke mit
  Fruehstopp auf der Pruefhaelfte des Tessa-Val-Satzes (75 Dateien; n je Runde 28.520 / 33.715 / 32.918 / 31.765,
  Einheit Zustand), je Zelle Brier / Steigung (1 = kalibriert, unter 1 = zu scharf), Quelle
  `evaluations/artifacts/round_block_posttrain_<Arm>sN.json`, Feld `result_check_half.fruehstopp_je_block`:

  | Arm | R1 | R2 | R3 | R4 |
  |---|---|---|---|---|
  | g2-b28s1 | 0,2419 / 0,840 | 0,2336 / 0,710 | 0,2101 / 0,844 | 0,1669 / 0,929 |
  | g2-b73s1 | 0,2417 / 0,779 | 0,2334 / 0,716 | 0,2101 / 0,839 | 0,1664 / 0,933 |
  | g2-b87s1 | 0,2415 / 0,778 | 0,2321 / 0,782 | 0,2093 / 0,906 | 0,1672 / 1,023 |
  | g2-b28s2 | 0,2417 / 0,903 | 0,2322 / 0,736 | 0,2097 / 0,848 | 0,1683 / 0,926 |
  | g2-b73s2 | 0,2414 / 0,808 | 0,2321 / 0,744 | 0,2092 / 0,852 | 0,1678 / 0,933 |
  | g2-b87s2 | 0,2411 / 0,817 | 0,2306 / 0,806 | 0,2086 / 0,918 | 0,1687 / 1,026 |

  Lesung: in R2 und R3 hat g2-b87 in beiden Seeds den kleinsten Brier und die hoechste Steigung; gegen den eigenen
  Hauptausgang (gepaart, Intervall ohne Null) traegt R2 in beiden Seeds (-0,0017 / -0,0027), R3 nur in Seed 1
  (-0,0017; Seed 2 -0,0019 mit Null im Intervall). R4: Steigung 1,02 / 1,03 (kalibriert statt zu scharf), Brier
  nicht besser als der Hauptausgang (+0,0005 / +0,0007, nicht signifikant) und in beiden Seeds der hoechste der
  drei Arme. R1 wie die anderen Arme. Der Vergleich ZWISCHEN den Armen ist ein Nebeneinander von Punktwerten, NICHT
  gepaart gerechnet. Pflicht-Lesepunkt Naht R4/R5 steht damit offline als Warnzeichen (R4 nicht besser), entschieden
  wird in der Arena. Gewaehlte Epochen Stufe 2: s1 R1 4 / R2 2 / R3 1 / R4 4, s2 3 / 2 / 3 / 4. Laufzeit je Seed
  Stufe 1 2.683 s (s1), Stufe 2 3.833 s / 3.905 s, 6 Threads, GEBREMST (GPU geteilt mit zwei bis drei Laeufen).
- **ZUGVERGLEICH K8a zu t17, registriert 2026-12-08 VOR dem Lauf (Nutzer auf den Vorschlag des Koordinators:
  *"ja schreib sie in den arbeitsauftrag fuer die zweitmaschine"*):** Diagnose OHNE Verdikt ueber den Arm; sie soll
  erklaeren, was die Arena zeigt. `tools/probes/value_tower_move_divergence.py`, A = g2-b28sN, B = g2-b87sN, Spec
  g2-b28sN, je Seed 500 Drafting-Stellungen des Tessa-Val-Satzes (100 je Runde; Grundmenge Stellungen, Einheit Anteil
  der Stellungen mit verschiedenem gewaehltem Zug, Standardfehler mit Partie als Block), @400, Artefakte
  `evaluations/artifacts/value_move_divergence_t17_s{1,2}.json`. Bezug im selben Artefakt: A gegen A mit zweitem
  Such-Seed. Lesung (Festlegung des Koordinators): liegt der Anteil A gegen B in beiden Seeds nicht ueber dem Anteil
  A gegen A, waehlt g2-b87 nicht haeufiger andere Zuege als ein Seed-Wechsel, und eine offene Arena t17 ist damit
  erklaert; Vergleichswert ist t5 (Bloecke ja gegen nein: 0,166 / 0,126 gegen 0,210 / 0,234, par.9.1). Die Richtung
  eines Unterschieds liefert K8a nicht. Auftrag: `tools/chains/entity_g2_b87_arena_remote.md` Abschnitt 4b; die
  Sonde ist auf der zweiten Maschine mit g2-b28sN als Seite A in t6 und t7 gelaufen (Aufrufe in
  `tools/chains/entity_g2_b65_remote.md:122-123`, `entity_g2_b68_remote.md:73-74`; t8 wurde laut Verbindungssitzung
  vor der Sonde abgebrochen, nicht nachgeprueft), dort mit 14 Threads, so auch hier; mit einem gemeinsamen Netz auf
  BEIDEN Seiten noch nicht (ungeprueft).
- **ERGEBNIS g2-b87 / Arena t17 (2026-12-08, zweite Maschine; vom Koordinator nachgerechnet mit
  `python -X utf8 tools/probes/towers_arena_block_summary.py t17 g2-b87` auf den hierher geholten Artefakten
  `evaluations/artifacts/towers_a1_t17_s{1,2}_*`): TRAEGT nach der registrierten Regel, aber nur ueber Seed 2.**
  Grundmenge je Seed 400 Partien (200 Paare, 40 Bloecke zu 5 Paaren), Einheit Punkte Margin B minus A je Partie.
  Gepoolt (80 Bloecke) **+1,34 (SE 0,56, z 2,39)**; s1 +0,13 (SE 0,83, z 0,16), s2 +2,55 (SE 0,71, z 3,58). Die
  Seeds liegen 2,42 Punkte auseinander (SE der Differenz 1,09, z 2,2; Herleitung des Koordinators aus den beiden
  Seed-Werten, nicht gepaart): das gepoolte Ergebnis ist das Mittel aus einem Null-Seed und einem starken Seed.
  - **Je Runde s1 / s2:** R1 +0,30 (z 2,14) / +0,16 (z 1,14), R2 +0,52 (z 1,69) / +2,27 (z 8,42), R3 +0,53
    (z 1,62) / +0,05, R4 -0,21 / +0,18, R5 -0,70 (z -1,23) / -0,51 (z -0,98). Der Gewinn von Seed 2 sitzt fast
    ganz in Runde 2.
  - **Pflicht-Lesepunkt Runde 1:** in beiden Seeds positiv (+0,30 / +0,16), gegen -0,19 / -0,20 bei g2-b73 (t10)
    und -0,53 / -0,55 bei g2-b72 (t9); einzeln signifikant nur in Seed 1. Nebeneinander zweier Arenen, nicht
    gepaart.
  - **Pflicht-Lesepunkt Naht R4 / R5:** R4 ohne Richtung (-0,21 / +0,18), R5 in beiden Seeds negativ (-0,70 /
    -0,51), keine der beiden Runden einzeln signifikant. In R5 spielt auf beiden Seiten der Hauptkopf, K8a zeigt
    dort auf gleichen Stellungen 0 abweichende Zuege (unten); der R5-Rueckstand kann also nur aus den Stellungen
    kommen, mit denen g2-b87 in die Runde geht (Herleitung, nicht gemessen). Das Offline-Warnzeichen (R4-Brier
    nicht besser) findet in der Arena keine signifikante Entsprechung, ist aber nicht ausgeraeumt.
  - **Posten:** s1 Spezialpunkte -0,62 (z -3,39), vertikal -0,59; s2 horizontal +1,49 (z 4,23), vertikal +0,76
    (z 1,82).
  - **Standard-Kennzahlen, je Seed A / B (s1 und s2):** eigene Punkte 57,63 / 57,77 und 55,87 / 58,42; volle
    Spalten 1,03 / 0,90 und 1,05 / 0,97; Spalten >= 4 2,38 / 2,29 und 2,29 / 2,35; Spalten >= 3 3,28 / 3,31 und
    3,35 / 3,37; Zeilenfuellung (Summe) 18,23 / 18,16 und 18,02 / 18,23; Spezialfelder 1,53 / 1,33 und 1,41 /
    1,40; Strafleiste gesamt 9,37 / 8,98 und 9,05 / 9,10; Plattenpunkte A minus B +0,30 [-0,36; 0,96] und -0,39
    [-1,06; 0,29]. Volle Spalten liegen in beiden Seeds UNTER g2-b28, der Gewinn von Seed 2 kommt aus den Zeilen.
    Plattenpunkte je Kriterium nicht gelesen (`towers_a1_t17_s{1,2}_plate_points.json`).
  - **Laufzeit:** 2.287,0 / 2.330,0 s, 5,72 / 5,83 s je Partie, 14 Threads (Nebenlast laut Bericht der zweiten
    Maschine keine, nicht nachgeprueft).
- **ERGEBNIS ZUGVERGLEICH K8a zu t17 (2026-12-08, vom Koordinator an den Artefakten
  `evaluations/artifacts/value_move_divergence_t17_s{1,2}.json` gelesen):** je Seed 500 Drafting-Stellungen (100 je
  Runde), Einheit Anteil der Stellungen mit verschiedenem gewaehltem Zug, in Klammern Standardfehler.

  | | s1 A gegen B | s1 A gegen A | s2 A gegen B | s2 A gegen A |
  |---|---|---|---|---|
  | R1 | 0,280 (0,045) | 0,270 (0,045) | 0,390 (0,049) | 0,160 (0,037) |
  | R2 | 0,360 (0,048) | 0,290 (0,046) | 0,330 (0,047) | 0,240 (0,043) |
  | R3 | 0,220 (0,042) | 0,220 (0,042) | 0,230 (0,042) | 0,210 (0,041) |
  | R4 | 0,280 (0,045) | 0,120 (0,033) | 0,230 (0,042) | 0,150 (0,036) |
  | R5 | 0,000 | 0,100 (0,030) | 0,000 | 0,080 (0,027) |
  | gesamt | 0,228 (0,019) | 0,200 (0,018) | 0,236 (0,019) | 0,168 (0,017) |

  Betragsdifferenz des Wurzelwerts gesamt A-B 0,0190 / 0,0219 gegen A-A 0,0064 / 0,0068 (rund dreifach). Lesung
  nach der Festlegung oben: A gegen B liegt in beiden Seeds UEBER A gegen A, in Seed 1 aber nur um 0,028 bei
  Standardfehlern von je 0,019 (nicht vom Rauschboden zu trennen), in Seed 2 um 0,068. Der Fall "nicht ueber dem
  Rauschboden" liegt also nicht vor, und die Arena ist auch nicht offen. Das Muster passt zur Arena: in Seed 2, der
  den Gewinn traegt, waehlt g2-b87 klar haeufiger andere Zuege (am staerksten R1), in Seed 1 kaum. Die Wurzelwerte
  verschieben sich in beiden Seeds gleich stark; nur in Seed 2 kippt das oft genug den Zug. R5: 0 abweichende Zuege
  bei gleichem Such-Seed, also derselbe Hauptkopf auf beiden Seiten, wie gebaut. Laufzeit 577,8 / 580,7 s, 1,16 s
  je Stellung, 14 Threads; das Artefakt traegt `gebremst: true` bei `nebenlast` "keine, zweite Maschine": das
  Feld wird aus JEDEM nichtleeren Text gesetzt (`tools/probes/value_tower_move_divergence.py:570`), es ist hier also
  kein Beleg fuer Nebenlast.
- **VERDIKT UND GRENZE (Koordinator):** nach der vor dem Lauf registrierten Metrik TRAEGT g2-b87 (z 2,39), als
  erstes Derivat des Programms. Belastbar ist das nur eingeschraenkt: ein Seed traegt allein, der andere ist null,
  und z 2,39 liegt knapp ueber der Schwelle. Ob der Seed-Unterschied am Arm oder am Seed des Grundnetzes liegt, ist
  aus zwei Seeds nicht zu trennen. FOLGE: dritter Seed, registriert in par.12 (Nutzer 2026-12-08).
- **Kennungen:** g2-b87 und t17 am 2026-12-08 gegriffen (`evaluations/`, `docs/`, `tools/`, `models/`), Treffer nur
  der Vermerk "naechste freie" in STATUS. Naechste freie danach: g2-b88, t18 (t18 seit par.12 vergeben).
- **Runde 1 von g2-b73 / g2-b74 im Detail:** macht die Kalibrierungs-Sitzung nach ihrem Lauf; Ergebnis hierher.

## par.12 Dritter Seed fuer g2-b87 (registriert 2026-12-08, VOR Bau und Lauf)

Nutzer 2026-12-08 auf das Ergebnis von t17: *"wenn b87 in seed 3 gepoolt traegt wird das die neue form fuer die
rundenbloecke. die frage ist gegen wenn b87s3 spielt. b28s1 oder s2?"*; auf den Vorschlag des Koordinators
(g2-b25s3, g2-b28s3, g2-b87s3, Arena t18): *"ja mach das."*

- **Warum ein eigener Gegner:** der Seed von g2-b87sN haengt an drei Stellen an Seed N: Rumpf `g2-b25sN_p_ep2`,
  Lehrer `g2-b28sN`, Spec von g2-b28sN (`tools/chains/entity_g2_b87.ps1:32-40`). Das Block-Training selbst bekommt
  keinen `--seed` (Kopfkommentar der Kette, Zeile 3). Ein "dritter Seed" auf dem Rumpf von Seed 1 oder 2 waere
  deshalb keiner; gegen g2-b28s1 oder g2-b28s2 zu spielen vermischte Rumpf-Seed und Blockform.
- **Bau, drei Schritte, alle NEU, nichts davon gelaufen:**
  1. `g2-b25s3_p`: derselbe Aufruf wie Seed 1 und 2, nur `--seed 3` und Name
     (`python -X utf8 -u train.py --recipe models/entity_g2_b25.recipe.json --class base --name g2-b25s3_p --seed 3`,
     Vorbild `tools/chains/entity_g2_b25_remote.md` Abschnitt 2), volle 8 Epochen wie die anderen Seeds; gebraucht
     wird der Stand der Epoche 2. Gemessene Laufzeit der Seeds 1 / 2: 2.607,6 / 4.069,8 s Wanduhr, 16 Threads
     (`models/manifest_train_g2-b25s{1,2}_p_*.json`, Feld `laufzeit`; welche Nebenlast damals lief, nicht nachgelesen).
  2. `g2-b28s3`: A1 auf `g2-b25s3_p_ep2`, Export `eu`, Paritaet, ueber
     `tools/chains/entity_g2_b28_remote.ps1 -Seed 3 -NoArena -NoOffline` (Schalter `-NoOffline` 2026-12-08 ergaenzt:
     der Offline-Vergleich der Kette braucht ein g2-b01s3, das es nicht gibt). Spec = Kopie von
     `models/g2-b25s1.spec.json` (byte-gleich mit der von Seed 2 und mit `g2-b28s1.spec.json`, per `diff` geprueft).
  3. `g2-b87s3`: `tools/chains/entity_g2_b87.ps1 -Seed 3` (Stufe 1 und 2 wie Seed 1 und 2, b = 30, mu 0).
  Festgelegt bleibt Epoche 2 als Rumpfstand, OHNE Blick auf die `epoch_history` von Seed 3 (so sind Seed 1 und 2
  gebaut, `entity_g2_b28_remote.ps1`, Parameter `-Epoch` Standard 2).
- **Arena t18:** Seite A = g2-b28s3, Seite B = g2-b87s3, 200 Paare fester Laenge @400, Blockgroesse 5, nativ, 14
  Threads, `sequential`, Arena-Seed 20263101 (`tools/chains/entity_g2_towers_a1_arena.ps1`, Seed-Pruefung auf 3
  erweitert). Danach der Zugvergleich K8a wie in par.11 (Artefakt `value_move_divergence_t18_s3.json`).
- **Entscheidungsmetrik (vor dem Lauf, Nutzer-Regel):** Margin B minus A gepoolt ueber ALLE DREI Seeds, 120 Bloecke
  (t17 Seed 1 und 2, t18 Seed 3), `python -X utf8 tools/probes/towers_arena_block_summary.py t17 g2-b87 --extra
  t18:3`. z >= 2: g2-b87 wird die neue Form der Rundenbloecke. Sonst: kein Formwechsel aus dieser Messung; was dann
  folgt, ist nicht registriert (Nutzer-Entscheid).
- **Wie hoch die Latte liegt (Herleitung des Koordinators aus t17, unter der Annahme gleicher Block-Streuung in
  Seed 3; keine Messung):** die 80 Bloecke aus t17 tragen bereits +1,34 bei SE 0,56. Mit 120 Bloecken faellt der
  Standardfehler auf rund 0,46; z >= 2 verlangt dann ein gepooltes Mittel von rund +0,91, und das ist schon
  erreicht, wenn Seed 3 allein bei rund +0,1 Punkten liegt. Ein Seed 3 OHNE Effekt besteht die Regel also knapp;
  nur ein klar negativer Seed 3 kippt sie. Pflicht-Lesepunkte deshalb zusaetzlich, ohne eigenes Verdikt: Margin
  und z von Seed 3 ALLEIN, Runde 1, Runde 2 (traegt Seed 2), Naht R4 / R5, volle Spalten gegen g2-b28s3.
- **Kennungen:** t18, g2-b25s3, g2-b28s3, g2-b87s3 am 2026-12-08 gegriffen (`evaluations/`, `docs/`, `tools/`,
  `models/`): keine Treffer ausser dem Vermerk "naechste freie". Naechste freie danach: g2-b88, t19.
- **Auftrag:** `tools/chains/entity_g2_b87_seed3_remote.md` (zweite Maschine).
- **ERGEBNIS dritter Seed / Arena t18 (2026-12-10, zweite Maschine; vom Koordinator nachgerechnet mit
  `python -X utf8 tools/probes/towers_arena_block_summary.py t17 g2-b87 --extra t18:3` auf den geholten
  Artefakten `towers_a1_t18_s3_*`): g2-b87 TRAEGT gepoolt ueber drei Seeds, und Seed 3 traegt auch allein.**
  Einheit Punkte Margin B minus A je Partie, Grundmenge je Seed 400 Partien (200 Paare, 40 Bloecke).
  - **Gepoolt, 120 Bloecke (t17 Seed 1 und 2, t18 Seed 3): +1,62 (SE 0,48, z 3,34).** Je Seed: s1 +0,13 (z 0,16),
    s2 +2,55 (z 3,58), s3 **+2,17 (SE 0,92, z 2,34)**. Die niedrige Latte aus der Herleitung oben hat keine Rolle
    gespielt: Seed 3 liegt allein ueber z 2. Zwei von drei Seeds tragen, einer ist null, keiner negativ.
  - **Seed 3 je Runde:** R1 +0,67 (z 5,82), R2 +1,10 (z 3,25), R3 +0,01, R4 +1,00 (z 1,96), R5 -0,31 (z -0,59).
    Pflicht-Lesepunkte: Runde 1 ist in allen drei Seeds positiv (+0,30 / +0,16 / +0,67); Runde 2 traegt in Seed 2
    und Seed 3 (+2,27 / +1,10), in Seed 1 nicht signifikant (+0,52); Naht: R4 in Seed 3 an der Schwelle positiv,
    R5 in allen drei Seeds negativ (-0,70 / -0,51 / -0,31), in keinem einzeln signifikant.
  - **Posten Seed 3:** horizontal +0,65 (z 1,61), vertikal +0,70 (z 1,64), Spezialpunkte -0,13, Strafleiste -0,48
    (z -1,39).
  - **Standard-Kennzahlen Seed 3, A / B:** eigene Punkte 56,33 / 58,49; volle Spalten 0,97 / 0,99; Spalten >= 4
    2,35 / 2,30; Spalten >= 3 3,42 / 3,35; Zeilenfuellung (Summe) 18,28 / 18,18; Spezialfelder 1,50 / 1,35;
    Strafleiste gesamt 9,43 / 8,95; Plattenpunkte A minus B +0,30 [-0,39; 0,99]. Der Punktegewinn von rund 2
    zeigt sich in KEINER der Auslastungsgroessen (Spalten und Zeilen gleich oder knapp darunter, Strafleiste
    etwas niedriger); woher er kommt, ist mit diesen Groessen nicht erklaert. Plattenpunkte je Kriterium nicht
    gelesen.
  - **Laufzeit:** 2.270,8 s, 5,68 s je Partie, 14 Threads, Nebenlast laut Bericht keine.
  - **Zugvergleich K8a zu t18** (`value_move_divergence_t18_s3.json`, 500 Stellungen, 14 Threads, 562,8 s,
    `gebremst` false): A gegen B gesamt 0,210 (SE 0,019) gegen A gegen A 0,194 (SE 0,018); je Runde A/B gegen A/A:
    R1 0,300 / 0,190, R2 0,270 / 0,200, R3 0,230 / 0,300, R4 0,250 / 0,160, R5 0,000 / 0,120. Betragsdifferenz des
    Wurzelwerts 0,0183 gegen 0,0070. Wie in Seed 1 gesamt nicht vom Rauschboden zu trennen, obwohl die Arena in
    Seed 3 traegt: K8a auf 500 Val-Stellungen sagt die Arena hier NICHT voraus (in Seed 2 passte es, par.11).
  - **Abweichung im Bau (Bericht `tools/chains/entity_g2_b87_seed3_report.md` Abschnitt 2, nicht nachgeprueft):**
    das Manifest von g2-b25s3 traegt `engine_config.num_actions` 451 statt 415 und einen anderen
    `contract_hash`, weil das Wheel der zweiten Maschine inzwischen den neueren Engine-Vertrag traegt (Seed 1 und
    2 wurden am 2026-12-03 mit dem aelteren trainiert). Laut Bericht ist das Netz nicht betroffen (Policy-Kopf
    415, Cache `ff513b06368d` mit 415 Spalten, Specs ohne `tiling_policy`); ungeprueft bleibt dort, ob der
    Vertragswechsel sonst Merkmale aendert. Seed 3 ist also nicht in JEDER Hinsicht wie Seed 1 und 2 gebaut; da
    beide Seiten von t18 auf demselben g2-b25s3 stehen, trifft das den Vergleich A gegen B nicht.
  - *Nachtrag 2026-12-10, Seed-Anteil (`PREREG_arena_seed_variance.md` par.3): gepoolt ueber drei Seeds z +3,34 wird mit tau^2 0,34 zu +2,74, mit 0,69 (alle 26 Arenen) zu +2,37; t17 allein (+2,39) faellt mit 0,34 auf +1,92. Die Bedingung der Nutzer-Regel (gepoolt traegt) bleibt in allen drei Lesungen erfuellt. Das registrierte Urteil gilt weiter, die Regel vom 2026-12-23 wirkt nicht rueckwirkend (ebd. par.6).*
  - **VERDIKT nach der Nutzer-Regel (oben):** die Bedingung ist erfuellt, g2-b87 (Zielquelle `d`, zwei Stufen,
    mu 0) ist die neue Form der Rundenbloecke. Was das im Bau heisst (welche Kette kuenftige A1-Laeufe nehmen, ob
    g2-b28 als Referenz der Arenen durch g2-b87 ersetzt wird), ist nicht registriert und braucht einen
    Nutzer-Entscheid.

## par.13 Folgen fuer Bau und Referenz: in der Linie umgesetzt, Prereg geschlossen (2026-12-15, Nutzer: "ja registrier das so")

Die beiden in par.12 offen gelassenen Folgen sind durch die g3-Linie entschieden worden; hier nur nachgetragen:

1. **Bau:** alle g3-Ketten (`tools/chains/entity_g3_plan_t.ps1`, `entity_g3_b11.ps1`, `entity_g3_b14.ps1`,
   `entity_g3_b19.ps1`) bauen die Rundenbloecke ueber `tools/chains/g3_block_stages.ps1` in Form d: A1 (Lehrer),
   Stufe 1 `round_margin` (Rest-Margin der Runde), Stufe 2 `round_dist_convolved` (Faltung der Rundenverteilung mit
   der Verteilung ab der Folgerunde vom A1-Lehrer), mu 0, Export leaf eu (Kettenkopf `g3_block_stages.ps1:1-8`,
   Docstring `tools/probes/round_block_probe.py:163-182`, 2026-12-15 gelesen).
2. **Referenz:** g2-b87 war Erzeuger der g3-Erzeugung und Bezug der Plan-T-Arenen (`PREREG_entity_g3_experiment_plan.md`
   par.13a, gepoolt gegen g2-b87); die Bezuege danach (g3-b01, g3-b06) sind selbst Form-d-Netze. g2-b28 dient
   nicht mehr als Arena-Referenz.

Damit ist die Frage dieser Prereg beantwortet (Form d traegt, par.12) und ihre Folge umgesetzt. Eine staerkere
Gewichtung der Rundenmarge in den fruehen Runden ist als kleinerer, nicht registrierter Kandidat in
`PREREG_entity_net_tiling.md` erwaehnt.


## Nachtrag 2026-12-17 (Audit Prereg gegen Code)

Die Kette `tools/chains/entity_g3_b19.ps1` (par.13) ist nicht mehr im Baum; die Stufen bauen `entity_g3_b20.ps1` und die uebrigen g3-Ketten ueber `tools/chains/g3_block_stages.ps1`.
