<!-- STATUS: OFFEN | Frage: Tragen die vier Rundenkoepfe (Rundenbloecke R1 bis R4) besser, wenn sie das Ergebnis IHRER Runde lernen und die Naht zum Rest der Partie im Ziel liegt, statt wie heute die Rest-Margin bis zum Partie-Ende? | Beleg: nichts gebaut, nichts gemessen. Registriert: Arm g2-b62 (Rundenergebnis plus Lehrer am Start der Folgerunde, par.3) und die vierte Zielquelle d (Rundenverteilung des Blocks, par.4, ohne Kennung); Naht-Empfehlung par.5; offene Festlegungen par.6. A1 gegen ohne A1: offline nur in Runde 1 signifikant, Arena g2-b53 gegen g2-b38 registriert, nicht gelaufen (par.1b). -->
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
- **NICHT gemessen: A1 allein in einer Arena.** Die Arena lam03a1 gegen g1 (Margin +7,35 je Partie, Block-z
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

- Der Lehrer (Vorschlag: der Stand selbst vor A1, oder g2-b25sN Epoche 2 wie bei g2-b49).
- mu (bei g2-b49 sind 0,5 und 0,8 vorgesehen).
- Der Stand, auf dem der Arm sitzt (Vorschlag: der bessere aus g2-b53, g2-b55, g2-b57).
- Ob das Rundenergebnis die Rundenstrafe enthaelt (Vorschlag: ja).
- Die Perspektive am Rundenwechsel: die Margin wird aus Sicht desselben Spielers verschoben, der Startspieler kann
  wechseln.
- Ob die Lesung der Quelle `d` (par.4) stimmt, und ob sie eine eigene Kennung bekommt.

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

Keine.
