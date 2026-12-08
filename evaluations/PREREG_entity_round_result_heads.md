<!-- STATUS: OFFEN | Frage: Tragen die vier Rundenkoepfe (Rundenbloecke R1 bis R4) besser, wenn sie das Ergebnis IHRER Runde lernen und die Naht zum Rest der Partie im Ziel liegt, statt wie heute die Rest-Margin bis zum Partie-Ende? | Beleg: A1 TRAEGT im Spiel, gepoolt +1,52 Punkte Margin (z +2,28, 80 Bloecke, Arena t5, par.9.1). Seit 2026-12-08 laufen die Derivate der Rundenbloecke am GEMEINSAMEN Netz (par.10): g2-b72 weiches Ziel, g2-b73 / g2-b74 Lehrer-Ziel der Folgerunde (Lehrer g2-b28, mu 0,5 / 0,8), g2-b75 bis g2-b77 parametrisch (Export-Umbau gebaut, an g2-b75s1 abgenommen), je gegen g2-b28; noch keine Arena gelaufen. Tuerme-Fassung g2-b62 zurueckgestellt; Zielquelle d nicht gebaut (par.4). -->
# Entity-Linie: die vier Rundenkoepfe lernen das Rundenergebnis

## par.0 Herkunft und Abgrenzung

Ausgelagert am 2026-12-06 aus `PREREG_entity_shared_base_towers.md` par.12 (Nutzer: *"mach mir eine eigen prereg
fuer die 4 hilfskoepfe, dann koennen wir es sauber dokumentieren"*). Lesung des Koordinators, vom Nutzer nicht
eigens bestaetigt: gemeint sind die vier Rundenbloecke R1 bis R4 (A1), nicht die Hilfskoepfe `points` und
`opp_points`; deren Ort ist in `PREREG_entity_tower_aux_heads.md` registriert (g2-b59, g2-b60, g2-b61).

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

- **Bauform (PLAN):** Block r gaebe weiter die ganze Rest-Margin aus (Blattwert und Suche unveraendert), wuerde
  sie aber gegen `mu * Form(echtes Ende) + (1 - mu) * Form(Quelle)` lernen. Quelle = beobachtetes Ergebnis der
  Runde r plus die Wert-Verteilung eines festen Lehrers am ersten Zustand der Runde r+1, um das Rundenergebnis
  verschoben. Das ist die Quelle `b` von g2-b49, angewandt JE RUNDENBLOCK statt am Hauptkopf.
- **Rueckwaerts gebaut:** Runde 5 (Hauptkopf) lernt gegen das echte Ende, Block 4 gegen Rundenergebnis 4 plus den
  Runde-5-Wert, und so fort.
- **Die Naht liegt damit im ZIEL, nicht im Spiel:** kein neuer Blattwert, keine Faltung in der Suche.

## par.4 Vierte Zielquelle `d`: die Rundenverteilung des Blocks (keine Kennung, nicht gebaut)

- **Nutzer (2026-12-06, nach der Erklaerung der Quellen `a` bis `c`):** *"und eine vierte quelle waere sozusagen
  der rundenmargin aus den rundenbloecken. wobei der rundenmargin dann aller voraussicht nach ein weiches ziel oder
  eine verteilung ist. wobei die verteilung dann nicht mehr so eng ist, da sie ja wirklich nur die margins aus der
  jeweiligen runde beruecksichtigt. aber unsicherheit kommt hinzu, also runde 1 am breitestent"*.
- **Lesung des Koordinators (vom Nutzer weder bestaetigt noch verworfen):** die Rundenbloecke lernen die Margin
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
- Ob die Lesung der Quelle `d` (par.4) stimmt, und ob sie eine eigene Kennung bekommt.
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

  Die vierte Zielquelle `d` (par.4) bekommt keine Kennung, solange sie nicht gebaut ist.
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
- **Schon gemessen und deshalb NICHT Teil des Programms** (`PREREG_entity_value_target.md` par.10.29 bis 10.31):
  weniger Stellungen je Partie (q = 1/4 und 1/16, auch je Runde gestaffelt) und die lambda-Mischung; q = 1/4 und
  lambda 0,3 stehen im Rezept von g2-b25.
