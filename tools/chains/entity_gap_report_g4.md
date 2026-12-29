# Lagebericht g4: Marke 2000 erreicht, naechster Hebel (2026-12-27)

**Abstand zu 2000:** die Marke ist erreicht. Champion g4-b20s2 (Suchform S ohne ST, ohne Huelle) steht bei 2211
[2141; 2294], also 211 Leiter-Elo UEBER 2000, auch die untere Grenze liegt 141 darueber. Eine neue Marke ist nicht gesetzt.
**Groesster Posten:** der Aufbau in Runde 1 bis 3. Der Champion steht nach Runde 3 bei 23,2 bis 26,2 Punkten (je 400
Bretter), der einzige Aussenbezug (Claude, 10 Bretter auf 5 Seeds) bei 34,9; ein Punkt Vorsprung nach Runde 3 geht mit
+0,82 bis +0,86 Punkten Endmarge einher.
**Hebel dafuer:** vierfache Suche in Runde 1 und 2 (`round_sims_factor` [4, 4, 1, 1]), vorregistriert in
`PREREG_entity_early_round_depth.md`, Arenen t170 / t171 stehen aus. Vorwissen im Spiel: 16-fach nur in Runde 1 brachte
+3,78 Punkte je Partie (z +6,1). Traegt die Dosis, wird daraus eine Erzeugungsklasse fuer g5 anstelle des Ausflugs.

Ablauf `/mosaic-generation-gap-report`. Reine Lese- und Auswertearbeit, kein Messlauf, kein Build. Nichts hiervon ist
registriert; verbindlich wird ein Plan erst ueber `/mosaic-prereg`. Vorbericht: `tools/chains/entity_gap_report_g3.md`.

## 0. Pruefstand

- **Selbst gerechnet** aus den Arena-Artefakten unter `evaluations/artifacts/`: Rundenzerlegung (`*_rounds.json`, Summary
  von t166), Spalten und Reihen (`*_columns.json`), Plattenpunkte (`*_plate_points.json`), Log-Lesung mit
  `tools/probes/arena_game_log_mechanisms.py` (`report`) und `tools/probes/arena_start_stone_and_floor_anatomy.py` an t164
  und t168. Das sind JSON-Parser von Sekunden.
- **Selbst gelesen:** `PREREG_entity_g4_experiment_plan.md` Zeile 1 und 2, par.12c (Z.1613-1641), par.12s und 12t
  (Z.2256-2346); `PREREG_entity_round1_search_depth.md` ganz; `PREREG_claude_play_interface.md` Z.1813-1968;
  `PREREG_entity_early_round_depth.md` ganz; `PREREG_entity_g4_lambda_sweep.md` par.8; `PREREG_adaptive_sims.md` par.6;
  `PREREG_difficulty_levels.md` Z.1322-1341; `PREREG_entity_generation_cost.md` Z.626-643;
  `PREREG_entity_input_sight_gaps.md` Z.268-283; `docs/engine_manual.md` Z.84-220.
- **Agenten-Behauptungen** (drei Lese-Agenten: g4-Prereg ab Z.981, Hebelbestand ueber den Index, Laufzeiten) sind als
  "(Agent)" markiert und nicht einzeln nachgelesen.
- **Nebenlast:** waehrend der Auswertung liefen das Training g4-b04s2 und eine Arena der Kaltstart-Zellen.
- Einheit, wo nicht anders gesagt: Punkte je Partie, gepaarte Arena, 200 Paare = 400 Partien je Seed, 400 Sims, 40 Bloecke
  zu 5 Paaren. Startstand jeder Seite 5 Punkte (`docs/engine_manual.md` Z.52).

## 1. Abstand

| Kante | Margin (SE, z) | Siege | Fundstelle |
|---|---|---|---|
| g4-b20s2 gegen g3-b31s1, Champion-1 (t164) | +20,41 (0,76; 26,7) | 348:52 | g4-Prereg Z.2291, `g4_promotion_t164_*` |
| g4-b20s2 gegen Anker hv1_anchor_seg2 @150 (t165) | +38,22 (2,30; 16,6), 5 Bloecke | 50:0 | Z.2292 |
| g4-b20s2 gegen eingefrorene Tessa v35-b16 (t166) | +28,46 (0,83; 34,5) | 379:21 | Z.2293, `g4_promotion_t166_*_summary.json` |
| Huelle 0 gegen 0,5 am selben Netz (t167 / t168) | +2,47 (0,85; 2,9) / +2,76 (0,92; 3,0) | 219:181 / 222:178 | Z.2294-2296 |
| Champion mit einem Sechzehntel der Sims gegen Tessa live (t169) | +15,74 (Brettebene, Blockwert nicht gerechnet) | 325:75 | `level_nosearch_t169_*`, Register Z.166 |

- **Leiter (Segment 2, Anker 1000):** g4-b20s2-env00 2211 [2141; 2294] aus 1.250 Partien gegen 4 Gegner, g3-b31s1_S 1895
  [1825; 1972], g3-b18s2 1886 [1825; 1947], Tessa 1672 [1621; 1729] (g4-Prereg Z.2299-2300). Der Schritt von Champion-1
  auf den Champion sind 316 Elo bei +20,41 Punkten, also rund 15 Elo je Punkt; nahe am Gleichstand (441:359 bei +2,62)
  sind es rund 14 (HERLEITUNG).
- **Befund Nr. 1: Tessa taugt nicht mehr als Massstab.** 379 von 400 Partien sind 94,75 %, die Anker-Kante ist
  gesaettigt (50:0). Eine volle Kante gegen `tessa_live` gibt es fuer den Champion nicht (nur t169 mit einem Sechzehntel
  der Sims); sie wuerde wenig tragen. Die Elo-Zahl von g5 haengt an den Kanten gegen g4-b20s2 und g3-b31s1.
- **Transitivitaet (Agent, g4-Prereg Z.1675-1676 und Z.2201-2202):** was ein Schritt gegen den Vorgaenger gewinnt, kommt
  gegen Tessa nur zum Teil an: g4-b01 gegen g3-b31 direkt +12,11, ueber Tessa +4,37 (Verhaeltnis 0,36); halbe Huelle direkt
  +3,72, ueber Tessa +2,35 (0,63).

## 2. Zerlegung

### 2.1 Rundensaldo des Champions g4-b20s2 ohne Huelle (Punkte je Brett und Runde, Champion minus Gegner, z in Klammern)

| Gegner | R1 | R2 | R3 | R4 | R5 | Summe Runden | Endwertung |
|---|---|---|---|---|---|---|---|
| eingefrorene Tessa (t166) | +1,15 (5,5) | +2,93 (8,4) | +3,96 (10,5) | +8,19 (14,2) | +6,13 (11,5) | +22,36 | +6,12 |
| g3-b31s1 (t164) | +1,53 (9,6) | +4,09 (13,9) | +4,88 (12,8) | +5,75 (11,2) | +0,49 (0,9) | +16,75 | +3,66 |
| sich selbst mit Huelle 0,5 (t168) | +0,76 (5,9) | +1,23 (3,7) | +0,02 (0,1) | +0,29 (0,6) | -0,15 (-0,3) | +2,15 | +0,61 |
| Anteil an der Margin-Varianz (t164) | 0,01 | 0,12 | 0,22 | 0,21 | 0,23 | | 0,25 |

Eigener Rundensaldo des Champions (t164 / t168 / t166): R1 1,51 / 1,21 / 0,22; R2 7,00 / 5,89 / 5,93; R3 12,66 / 11,09 /
12,15; R4 18,62 / 17,07 / 18,41; R5 21,29 / 21,02 / 20,68. Mit dem Startstand 5 ergibt das nach Runde 3 26,2 / 23,2 / 23,3.

Gegen den Vorbericht hat sich das Bild gedreht: R2 und R3 waren bei g3-b18 gegen Tessa ohne Ertrag (+0,22 und -0,10),
jetzt +2,93 und +3,96. Gegen Champion-1 liegt der Gewinn in R1 bis R4, in R5 ist keiner nachweisbar.

### 2.2 Die sechs Standard-Kennzahlen (Mittel je Brett, Champion / Gegner)

| Kennzahl | gegen g3-b31s1 (t164) | gegen sich mit Huelle 0,5 (t168) | gegen eingefrorene Tessa (t166) |
|---|---|---|---|
| Reihen: Zeilenfuellung; lange Reihen vollendet | 19,65 / 17,92; 3,15 / 2,95 | 18,92 / 18,85; 3,00 / 2,96 | vollgemachte Musterreihen 17,95 / 15,79 |
| Spalten: volle; ab 4; ab 3 | 1,48 / 1,05; 2,50 / 2,27; 3,61 / 3,22 | 1,33 / 1,30; 2,37 / 2,37; 3,42 / 3,42 | 1,52 / 0,69; 2,52 / 2,19; 3,55 / 3,13 |
| Strafleiste: Rundenstrafen laut Log; `strafleiste_gesamt` | 12,29 / 14,53; 7,08 / 9,72 | 12,27 / 13,82; 7,41 / 8,68 | alle Strafpunkte 13,41 / 13,99 |
| Endwertung (Plattenpunkte gesamt) | 11,98 / 8,32 | 11,51 / 10,90 | 11,82 / 5,70 |
| Eigene Punkte | 78,06 / 57,64 | 72,80 / 70,03 | 74,21 / 45,74 |
| Margin | +20,41 | +2,76 | +28,46 |

Punkte je Wertungsplatte stehen in der g4-Prereg Z.2319-2328 (gegen Champion-1 traegt die Vertikale mit +4,29 am meisten).
Das Kriterium Spezialfelder ist negativ, weil es -3 je leerem Spezialfeld zahlt (`docs/engine_manual.md` Z.219): Champion
-7,84 (t164, n 170 Bretter mit dem Kriterium), Tessa -10,77, Claude -8,5. Die Reihen-Zielverteilung je Musterreihe ist
nicht erhoben.

### 2.3 Die drei groessten Posten

Gegen Tessa und Champion-1 gibt es keinen Rueckstand mehr. Posten heisst darum: wo bleiben nach den vorliegenden Messungen
noch Punkte liegen.

1. **Aufbau in Runde 1 bis 3.**
   - Aussenbezug: Claude gewann 3:0 gezaehlte Paare gegen g4-b01 und stand nach Runde 3 bei 34,9 Punkten (10 Bretter, 5
     Seeds), g4-b01 in der Arena bei 20,8 bis 22,2 (1.600 Bretter), Abstand 13,4 (SE 2,4). Davon Legepunkte +7,9, Strafen
     +2,8, bezahlte Stapelzuege +1,7, Spezialpunkte +1,1 (`PREREG_claude_play_interface.md` Z.1908-1921).
   - Der Champion steht nach Runde 3 bei 23,2 (gegen sich selbst) bis 26,2 (gegen Champion-1). Zum Aussenbezug fehlen also
     noch rund 9 bis 12 Punkte (HERLEITUNG: andere Gegner, andere Seeds, das Netz spielte gegen Claude mit ST).
   - Zusammenhang, kein Eingriff: je Punkt Vorsprung nach Runde 3 +0,82 / +0,86 Endmarge (n 800 Bretter je Arena, ebd.
     Z.1929).
   - Eingriff: 16-fache Suche in Runde 1 gewinnt +3,78 (z +6,1, 800 Partien), gut ein Viertel in R1, die Haelfte in R2 und
     R3 ueber hoehere Legepunkte bei gleicher Steinzahl (`PREREG_entity_round1_search_depth.md` par.7).
   - **Vorbehalt:** am Partieende ist der Abstand klein. Claude 79,4 Punkte, Champion 72,8 (gegen sich) bis 78,1 (gegen
     Champion-1); das Netz holt in R4 und in der Endwertung auf (11,5 bis 12,0 gegen Claudes 5,6). Der Posten ist ein
     Rueckstand im Verlauf, als Endrueckstand ist er nicht belegt.
2. **Strafen am Rundenende, vor allem in R4 und R5.** Der Champion zahlt je Brett 12,3 Strafpunkte, davon 6,4 in R4 und R5
   (t164: 2,97 und 3,46). 81 / 87 % der Strafleisten-Steine aus Zuegen fallen in der Mond-Phase an, 55 / 64 % in den letzten
   zwei eigenen Zuegen der Runde (t164 / t168, R2 bis R5). Eine Runde mit Strafe ab 8 Punkten hat er auf 28 / 33 % der
   Bretter; dort liegt seine Margin um 7,1 / 10,9 Punkte tiefer (15,26 gegen 22,37; -4,52 gegen +6,35). Gegen Tessa zahlt er
   in R5 mehr (+0,79, z 2,9). Beschreibend, Selektion nicht ausgeschlossen.
   **Nachtrag 2026-12-28, Zerlegung und Zwangsanteil** (Sonde `tools/probes/arena_forced_floor_share.py`, Artefakt
   `evaluations/artifacts/arena_forced_floor_share_g4_champion.json`; Champion in t164 / t168, 394 / 396 vollstaendig
   nachgespielte Bretter von je 400, Einheit Punkte je Brett; Laufzeit 529 s mit 4 Prozessen, GEBREMST neben Training und Arena):
   - Die 12,3 Strafpunkte sind 5,2 / 4,9 Startspielerstein (2 Punkte je Runde, einer von beiden muss ihn nehmen) und
     7,0 / 7,4 Leiste. Von der Leiste kommen 5,71 / 6,23 aus Steinzuegen (SE 0,21), der Rest 1,3 / 1,2 faellt ausserhalb
     der Steinzuege an (Ursache nicht geprueft, vermutlich geraeumte Reihen).
   - **Am Zug erzwungen** (kein erlaubter Steinzug kostet weniger): 2,10 / 2,64 Punkte, also 36 / 43 % der Kosten aus
     Steinzuegen; davon 0,48 / 0,59 in Stellungen, in denen noch eine Platte oder ein Chip erlaubt war. 94 bis 97 % dieser
     Zuege sind unter den letzten zwei eigenen Steinzuegen der Runde, alle im Mondbereich.
   - **Am Zug vermeidbar, Obergrenze bei einem Halbzug Vorausschau:** 3,52 / 3,54 Punkte (SE 0,13). Fast alles davon
     (3,37 / 3,41) sind Zuege, zu denen ein straffreier Steinzug erlaubt war: 2,50 / 2,24 als Ueberlauf eines Reihenzugs
     (der die Reihe voll macht), 0,87 / 1,17 direkt auf die Leiste.
   - **Der erzwungene Teil trennt die Staerken, der gewaehlte nicht.** Erzwungen samt Ausweichzug: Champion 2,10 / 2,64,
     Champion-1 4,39, dieselbe Suche mit Huelle 0,5 3,59. Gewaehlt bei straffreier Alternative: 3,37 / 3,41 gegen 3,33 und
     3,66. Lesart (HERLEITUNG): der gewaehlte Teil ist eher ein Tausch (ein Strafpunkt fuer eine volle Reihe) als ein
     Fehler; ein gemeinsamer blinder Fleck aller vier Seiten ist damit nicht ausgeschlossen (alle spielen im selben
     Weltmodell). Ob ein gewaehlter Strafzug schlechter war als der beste straffreie, misst die Sonde nicht.
   - Startspielerstein: 2,60 / 2,42 Nahmen je Brett, davon 2,03 / 1,82 mit einem erlaubten Steinzug ohne ihn und ohne
     Mehrkosten auf der Leiste. In R5, wo er nur kostet: 0,52 Nahmen, 0,35 / 0,31 davon so vermeidbar.
   - **Grenze:** ein Halbzug Vorausschau. "Vermeidbar" heisst nur, dass es am Zug eine billigere Nahme gab, nicht, dass
     sie besser war.
   - **Nachtrag 2026-12-28, Wertvergleich in Runde 5** (`evaluations/PREREG_floor_choice_twin_probe.md` par.7; 751
     Stellungen aus t164 und t168, je 4 Welten mit neu verteilten Chips, beide Fortsetzungen bis zum Partieende
     ausgespielt, Einheit Punkte Margin je Stellung, Fehler ueber 400 Partie-Paare): der gewaehlte Strafzug ist BESSER
     als der beste billigere Steinzug. Leiste +0,97 (SE 0,31, z 3,10; 540 Stellungen), Startspielerstein +1,77 (SE 0,60,
     z 2,96; 211 Stellungen). Die Lesart "Tausch, nicht Fehler" ist damit fuer Runde 5 gemessen; der dort als vermeidbar
     gezaehlte Teil (1,1 Punkte je Brett) ist kein Verlust. Runde 2 bis 4: Nachtrag 2026-12-29 unten. Nachtraeglicher Hinweis ohne
     Urteil: Ueberlauf-Zuege der Sonnenphase in Runde 5 zeigen in die andere Richtung (-1,05, z -1,56, 176 Stellungen).
   - **Nachtrag 2026-12-28, Herkunft des erzwungenen Teils** (beschreibend, `PREREG_floor_choice_twin_probe.md` par.9;
     t164 / t168, alle Runden, Punkte je Brett-Runde): keine Nullsumme (in 65 % der Partie-Runden zahlt keine Seite
     erzwungen, Korrelation der Seiten -0,03 / -0,07). Wer den letzten Steinzug der Runde macht, zahlt rund doppelt
     (Champion 0,55 gegen 0,30 und 0,69 gegen 0,37). Der Vorsprung des Champions sitzt in Runde 2 und 3 (gegen Champion-1
     0,70 gegen 1,60 und 0,47 gegen 1,46) und kommt aus der Haeufigkeit (0,87 erzwungene Zuege je Brett gegen 1,53). Die
     Enge ist drei eigene Zuege vor dem Rundenende schon sichtbar (4,5 freie Zuege gegen rund 10 in Runden ohne Zwang).
   - **Nachtrag 2026-12-29, Wertvergleich in Runde 2 bis 4** (dieselbe Prereg, par.8f; 2.043 Stellungen aus t164 und t168, je
     eine Welt, Punkte Margin je Stellung): auch dort ist der gewaehlte Strafzug BESSER. Leiste +1,92 (SE 0,45, z 4,32; 1.262
     Stellungen), Startspielerstein +3,39 (SE 0,68, z 5,00; 781). Ueberlauf aus dem Sonnenbereich: kein Unterschied
     nachgewiesen (-0,18, SE 1,05; 247). Der gewaehlte Teil ist damit in R2 bis R5 kein Hebel.
   - **Chips in R5 (im Code nachgesehen):** der Vorrat ist in R5 leer (16 nach dem Aufbau von R1, `engine/src/state.rs`
     Z.1020; 0 am Ende von drei nachgespielten Partien). Die Suche mischt die verdeckten Fabrik-Chips nur untereinander
     (`engine/src/net_mcts/determinize.rs` Z.134-157) und kennt in R5 damit, WELCHE Chips noch liegen, nicht wo. Sie zieht
     EINE Lage je Zugsuche und mittelt nicht ueber die hoechstens 24; mehrere Welten haben bei gleicher Rechenzeit verloren
     (Ast W, -3,69).
3. **Bezahlte Stapelzuege.** 2,86 / 3,17 Punkte je Brett (t164 / t168); Champion-1 zahlte 5,81, dieselbe Suche mit Huelle
   0,5 4,09. Claude kam mit 1,9 je Partie aus (ebd. Z.1866). Je bezahltem Zug in R2 und R3 liegt die Endmarge um 1,3 bis 2,1
   tiefer (Zusammenhang, ebd. Z.1933-1934).

Beobachtet, kein Posten: Linien-Teile kosteten in R5 -1,22 (z -3,1, Ursache nicht gemessen,
`PREREG_entity_line_parts_value_head.md` Z.179-183); g4-b20 holte in R5 gegen g4-b19 +0,67 / +1,88 je Seed (selbst gerechnet, t138 / t139), und
ohne Huelle ist R5 am Champion nicht nachweisbar schwaecher (-0,19, z -0,5; Z.2331).

### 2.4 Log-Lesung (beschreibend)

- **Startstein und Folgerunde** (Unterschied des Folgerunden-Saldos, je nachdem, wer den Stein nahm; t164 / t168): R1 +0,63
  / +1,25, R2 +2,12 / +3,20, R3 +3,39 / +5,28, R4 +2,27 / +2,83. Gegen 2 Punkte Kosten lohnt er in R1 weiter nicht, ab R2
  schon. Der Champion nimmt ihn in R1 in 58 / 45 % der Partien. Vorbehalt Selektion.
- **Sitz:** Startspieler von R1 +1,1 (t164) und +0,6 (t168) Margin, kleiner als im Vorbericht (+2,5 bis +3,5).
- **Volle Reihen, die am Ende von R1 nicht gelegt werden:** 0,17 / 0,18 je Brett beim Champion. Ob das Regelzwang ist
  (Platte fehlt) oder Wahl, habe ich nicht geprueft.

## 3. Hebel nach Beleg

### 3.1 Bestand

| Hebel | Klasse | Zahl | Fundstelle |
|---|---|---|---|
| Vierfache Suche in R1 und R2, als Suchknopf und als Erzeugungsklasse | im Spiel belegt nur fuer 16-fach in R1 an g4-b01; 4-fach am Champion registriert, nicht gelaufen | +3,78 (z +6,1) | `PREREG_entity_early_round_depth.md`, `PREREG_entity_round1_search_depth.md` par.7 |
| Mehr Partien im g5-Fenster | nur offline | halbes Fenster: Policy-Verlust +0,024, Brier +0,003 (unter der Arena-Schwelle 0,006) | g4-Prereg par.12f (Agent) |
| Huelle 0 auch im g5-Erzeuger | als Suchknopf im Spiel belegt (+3,72 und +2,62), als Korpus ungemessen | | g4-Prereg Z.2286-2301, Z.2332 |
| Rumpftiefe 4 statt 2 Schichten, Kaltstart (g4-b05 gegen g4-b04) | laeuft, kein Ergebnis | | g4-Prereg par.12t |
| lambda 0,7 in R4 und R5 | im Spiel gemessen, kein Nachweis: spaet 0,5 statt 0,3 +0,81 (z +1,5) | | `PREREG_entity_g4_lambda_sweep.md` par.8 |
| Sims zwischen den Runden umschichten (R4 sparen, R1 staerken) | ungemessen, ohne Umbau moeglich | Herleitung dort +0,5 | `PREREG_adaptive_sims.md` par.6 |
| Adaptive Sims je Entscheid | ungemessen, nicht gebaut | | `PREREG_adaptive_sims.md` Zeile 1 und 2 |
| Kartierung der Abweichung Suche gegen Prior | Diagnose, nur Pilot | | `PREREG_search_prior_divergence_map.md` (Agent) |
| Stapelwahl in zwei Schritten | ungemessen, nicht gebaut; trifft grob 0,16 % der Drafting-Entscheide | | `PREREG_entity_input_sight_gaps.md` Z.274-283 |
| T2 Wertziele der Kindstellungen | ungemessen, nicht gebaut | | g4-Prereg par.3 (Agent) |
| ST beim Spielen an einem g4-Netz | kein Beleg gefunden (die GUI-Form spielt mit ST, die Arena-Form ohne) | | g4-Prereg Z.2258-2260 |

In g4 gemessen und uebernommen: Grundzelle (+12,11), Korpus ohne ST (+2,73; +1,98), Linien-Teile (+1,67), Huelle halb und
ganz weg (+3,72; +1,66 und +2,62). Negativ oder erledigt: Ausflug (+0,12, z +0,18, entfaellt ab g5), umgebauter Weg C
(+0,45, z +0,6), 8 statt 4 Epochen (+0,89, z +1,3), lambda 0,15 und je Runde (alle |z| unter 1,3), Ast W mit mehreren
Welten (-3,69, z -5,3; Agent), c_scale (kein Kandidat, g4-Prereg Z.2279-2284), T3 und T4, doppeltes Budget in allen Runden
an g3-b20 (-0,06, SE 0,98), weniger Sims (100 gegen 400: -10,25, z -12,0). Netzbreite wird nicht vorgeschlagen.

### 3.2 Der Hebel fuer den groessten Posten

- **Posten:** Stand nach Runde 3 rund 9 bis 12 Punkte unter dem Aussenbezug (Champion 400 Bretter je Arena, Claude 10
  Bretter; Punkte je Brett), bei einem Varianzanteil von R1 bis R3 von 0,35 an der Margin (t164).
- **Hebel:** `round_sims_factor` [4, 4, 1, 1]. Mechanismus nach der Messung an g4-b01: tiefere Suche macht in R1 mehr kurze
  Reihen fertig (+0,48 je Brett, z +16,6), und die Steine aus R1 werden in R2 und R3 Nachbarn
  (`PREREG_entity_round1_search_depth.md` Z.70-86; die Lesart ist dort als Herleitung markiert).
- **Klasse:** im Spiel belegt fuer 16-fach in R1. Fuer 4-fach, fuer R2 und fuer den Champion ohne Huelle ungemessen; als
  Trainingshebel (Klasse im g5-Korpus) ungemessen.
- **Erwartung als Suchknopf (HERLEITUNG):** 0 bis +3, Mitte +1,5. Rechenweg: +3,78 auf vier Verdopplungen sind 0,95 je
  Verdopplung, vierfach in R1 also rund +1,9; R2 kommt dazu. Dagegen: die Huelle hat in denselben Runden schon gewonnen (R1
  +0,77, R2 +1,15 am Champion), und doppeltes Budget ueberall trug an g3-b20 nichts. Die Prereg haelt einen Nullbefund fuer
  gut moeglich (par.2).
- **Erwartung als Erzeugungsklasse (HERLEITUNG):** hoechstens der Suchknopf-Gewinn, eher die Haelfte, also 0 bis +1,5.
- **Messung:** t170 / t171, Champion gegen sich selbst, je 200 Paare an g4-b20s1 und s2, gepoolt 80 Bloecke. Widerlegt nach
  der Leseregel dort bei z unter 2; dann geht die Rechenzeit in gewoehnliche Partien.
- **Kosten:** rund +130 % Wurzel-Sims je Seite (Herleitung dort par.5); eine Arena mit einer tiefen Seite also grob 6.500
  bis 7.500 s statt rund 4.100 s.
- **Sichtbarkeit:** als Suchknopf ja, wenn er ueber rund 1,5 liegt. Als Trainingshebel liegt die Erwartung UNTER dem, was
  eine Zelle mit 2 Seeds aufloest (Abschnitt 6); ein Erfolg waere dort nur ueber den Plan mit 4 gegen 4 Zellen nachweisbar.

Zweiter Posten (Strafen am Rundenende): kein Bestandshebel, Idee N4. Dritter Posten (Stapelzuege): die Huelle hat sie
gesenkt; offen ist die Stapelwahl in zwei Schritten, die den Posten nach ihrer eigenen Herleitung kaum trifft.

### 3.3 Neue Ideen (VORSCHLAG, keine Befunde)

Abgleich gegen den Bestand ueber den Index, die drei Lese-Agenten und Greps; "nicht gefunden" ist kein Abwesenheitsbeleg.

| Idee | Mechanismus | Test, Widerlegung | Art | Nutzen (Rechenweg, HERLEITUNG) | Kosten | Sichtbar |
|---|---|---|---|---|---|---|
| N1 Wert-Residuum nach tiefer R1 (Posten 1) | Die tiefe Suche teilt den Blattwert; ob der Wertkopf den besseren Aufbau ERKENNT, zeigt die Arena nicht (`PREREG_entity_round1_search_depth.md` par.5). t130 / t131 liefern 800 Partien, in denen eine Seite nachweislich besser eroeffnet hat | Wertkopf zu Beginn von R2 auf beide Bretter anwenden, Vorhersage gegen den tatsaechlichen Rest der Partie (+2,77 nach R1) halten. Widerlegt, wenn die Vorhersage den Unterschied bis auf 0,5 Punkte trifft; dann ist es ein reiner Suchfehler | Diagnose; entscheidet zwischen Policy-Ziel (Tiefe) und Wertziel | kein eigener Gewinn; lenkt den Hebel aus 3.2 | Replay und Inferenz, Stunden, keine Arena | ja |
| N2 Startsetzung getrennt von R1 (Posten 1) | Die Startsetzung nimmt den Faktor von Runde 1 (`engine/src/net_mcts/round_sims_factor.rs` Z.5), gemessen ist bisher nur beides zusammen. Sie umfasst wenige Entscheide je Partie | Arena nur mit tiefer Startsetzung gegen Bestand. Widerlegt unter +1,0. Gegenhinweis: in der 2D-Linie waren Handregel und Suche bei der Startkuppel gleichwertig (Index, Agent) | Suchknopf; braucht ein eigenes Feld | 0 bis +1; laege der Gewinn hier, waere er fast kostenlos | kleiner Bau, 2 Arenen | grenzwertig |
| N3 Claudes Zuege in R1 als Pruefsatz (Posten 1) | 10 geloggte Partien mit einer Eroeffnung, die nach R3 13 Punkte mehr hat | Uebereinstimmung der Suchwahl mit Claudes Zug bei 400 und 6.400 Sims und des Priors. Naehert sich die tiefe Suche Claudes Zuegen nicht, ist es ein Wertfehler | Diagnose | keiner direkt | Minuten bis eine Stunde | nur beschreibend (rund 60 bis 80 Entscheide, Schaetzung) |
| N4 Vollstaendige Suche bis zur Rundengrenze in der Mond-Phase (Posten 2) | Die Reihenfolge der Mond-Stapel ist oeffentlich (`docs/engine_manual.md` Z.115), in R5 gibt es keine Platten mehr. **Korrektur 2026-12-27 (Nutzer): das ist KEIN Spiel mit vollstaendiger Information.** Auf jeder kleinen Fabrik liegt ein verdeckter Bonuschip, der erst aufgedeckt wird, wenn die Fabrik leer ist (ebd. Z.49-51); die Aufdeckungen fallen gerade in die letzten Zuege. Moeglich ist darum nur ein Erwartungswert ueber die Chip-Lagen, und genau das ist der vorhandene Runde-5-Loeser (Expectiminimax mit Zufallsknoten an den Aufdeckstellen, `docs/architecture_reference.md` Z.43-46), der gegen das Netz verlor. In den letzten zwei eigenen Zuegen fallen 55 bis 64 % der Strafsteine an | Sonde auf geloggten Stellungen mit hoechstens 6 Restzuegen: gewaehlter Zug gegen den besten der vollstaendigen Aufzaehlung, Netzwert an der Rundengrenze. Widerlegt unter 0,2 Punkten Bedauern je Brett-Runde. Gegenhinweis: der R5-Loeser mit statischem Blatt verlor gegen das Netz (`PREREG_r5_net_vs_solver.md`, Index) | Suchknopf (MCTS-Solver, Winands u. a. 2008) | 0 bis +0,5 nach der Korrektur (vorher +0,3 bis +1,0), weil der Vorteil gegenueber dem Netz nur dort bleibt, wo kein Chip mehr verdeckt ist; wie oft das in den letzten zwei Zuegen so ist, ist ungemessen. Alter Rechenweg: 10,9 Strafpunkte in R2 bis R5, davon rund 60 % in den letzten zwei Zuegen, angenommen 5 bis 15 % vermeidbar | Sonde Stunden; Bau mittel | Sonde ja, Arena grenzwertig |
| N5 Abweichung Suche gegen Prior nach Phase (Posten 2) | Wenn die Suche in der Mond-Phase haeufiger vom Prior abweicht, lohnt Budget dort mehr als in der Sonnen-Phase | Auswertung der registrierten Kartierung nach Phase, kein eigener Lauf. Widerlegt, wenn die Phasen sich nicht trennen | Diagnose fuer adaptive Sims | keiner direkt | Auswertung | ja |
| N6 Zwillings-Sonde Stapelzug (Posten 3) | Ob ein bezahlter Stapelzug ein Fehler ist oder nur schlechte Auslagen anzeigt, trennt der Zusammenhang nicht | An geloggten Stellungen beide Fortsetzungen (Stapelzug, beste offene Platte) mit gleichen Seeds ausspielen. Widerlegt, wenn beide innerhalb 0,5 liegen | Diagnose | Obergrenze 2,9 bis 3,2 Punkte je Brett, realistisch unter 1 | Sonden-Skript, Stunden CPU | als Sonde ja |
| N7 Mehr Sims am Stapel-Knoten (Posten 3) | Der Stapel-Entscheid bekommt 200 statt 565 Sims (Champion-Spec, `node_kind_net_sims`); dass das nichts kostet, ist an einem g1-Netz mit 230 Partien gemessen (Vorbericht Z.214) | erst nach N6; Arena 565 gegen 200 am Stapel-Knoten | Suchknopf, Feld vorhanden | hoechstens +0,5 | 2 Arenen | nein |

**Rangliste nach erwartetem Nutzen je Kosten (steht auf Herleitungen):**
1. Vierfache Suche in R1 und R2 als Suchknopf (0 bis +3; registriert, zwei Arenen).
2. Mehr Partien im g5-Fenster (ohne ST kostet eine Partie weniger als die Haelfte; Nutzen nur offline belegt).
3. N1 (billig, entscheidet, ob Tiefe als Trainingsziel ueberhaupt der richtige Weg ist).
4. Vierfache Suche als Erzeugungsklasse (0 bis +1,5, teuer, in einer Zelle nicht aufloesbar).
5. N4 als Sonde, N6 als Sonde.
6. Rumpftiefe (wartet auf t142 / t143), lambda 0,7 spaet, N2.

**Luecke im Ideenvorrat:** fuer die Strafen am Rundenende gibt es keinen Hebel mit Beleg. Nach der Zwangsanteil-Sonde
(Abschnitt 2.3 Nr. 2) liegt die Obergrenze des am Zug Vermeidbaren bei 3,5 Punkten je Brett, und dieser Teil ist bei
schwaecheren Seiten gleich gross; der Teil, der die Staerken trennt, entsteht vor dem Zug. Der Wertvergleich
"gewaehlter Strafzug gegen besten billigeren Zug" ist fuer Runde 5 gefahren (`PREREG_floor_choice_twin_probe.md` par.7): der
gewaehlte Zug ist besser (Leiste z 3,10, Startspielerstein z 2,96). Runde 2 bis 4 (par.8f, 2026-12-29) ergibt
dasselbe (z 4,32 und 5,00). An gewaehlten Strafzuegen ist in Runde 2 bis 5 also nichts zu holen; offen bleibt der erzwungene Teil.

## 4. Prognose (HERLEITUNG, keine Messung)

- **Schritte der Linie im Register:** g1-b58 1614, g2-b87 1702 bis 1710, g3-b18 1886 (Vorbericht Z.237), g3-b31 1895,
  g4-b20 2211. Von Champion-1 auf den Champion +316 Elo.
- **Woraus der Schritt besteht** (gespiegelte Arenen, nicht addierbar): Grundzelle gegen den Erzeuger +12,11, Korpus ohne ST
  +2,73 bzw. +1,98, Linien-Teile +1,67, Huelle +3,72 und +2,62; direkt gemessen +20,41. Rund 6 der 20 Punkte sind ein
  Suchknopf, den eine neue Generation nicht noch einmal bekommt.
- **Erwartung fuer g5 gegen den Champion:** +5 bis +12 Punkte aus Erzeugung und Training (untere Marke der reine
  Generationsschritt g2 auf g3 mit +5,00, obere der Schritt der g4-Grundzelle), rund 70 bis 180 Elo, also grob 2280 bis
  2390, dazu die Unschaerfe der Leiter von rund 75. In der g4-Grundzelle steckten Erstwirkungen (S in der Erzeugung,
  Zwischenstufen-Block, Tessa aus dem Fenster); ich erwarte darum eher die untere Haelfte.
- **Dosis:** das halbe Fenster war offline schlechter, eine Arena dazu gibt es nicht. Ohne ST kostet eine Partie rund 3,0
  bis 3,1 s (16 Threads, zweite Maschine) gegen rund 7,0 bis 7,5 s mit ST (10 Threads) (Agent, Manifeste unter `data/`);
  dieselbe Rechenzeit gibt also gut doppelt so viele Partien.
- **Reicht die Schleife?** Fuer 2000 ja, in g4. Fuer eine naechste Marke fehlt die Marke selbst (Abschnitt 8).

## 5. Rueckblick auf den Vorbericht g3 (2026-12-20)

| Aussage | Ergebnis |
|---|---|
| g4 gegen seinen Erzeuger +3 bis +6, g4 bei rund 1975 bis 2050 | zu niedrig: Grundzelle +12,11 (z +18,6), Champion 2211 |
| "Die Marke 2000 faellt in g4 oder knapp danach" | bestaetigt, in g4 |
| Arm S an g3-b30, erwartet +1 bis +4 | war schon dort mit +5,66 ueberholt; in g4 fest |
| Groesster Posten R2 und R3 ohne Ertrag, "ausser S kein Hebel" | Posten aufgeloest (+2,93 und +3,96 gegen Tessa); getragen hat der Abbau der Huelle (R2 +1,15 bis +1,59), der NICHT in meiner Liste stand. Wie im Bericht davor (Reihen-Info, Weg A) kam der wirksame Hebel von ausserhalb der Liste |
| N1 R3-Strafrunden, hoechstens +0,8 | nicht als Schnitt gebaut; R3-Runden mit Strafe ab 8 liegen beim Champion bei 4,8 / 5,8 % der Bretter (g3-b18: 10,2 %) |
| N2 Preis des R1-Startsteins | Sonde nicht gebaut; der Befund steht unveraendert (2.4) |
| N4 Sparform am Hauptentscheid | nicht gelaufen; t163 zeigt, dass weniger Sims deutlich kosten (-10,25 bei einem Viertel) |
| c_scale als Faktor | geschlossen, kein Kandidat |
| Ast W als Faktor | gemessen, negativ (-3,69) |
| Plan T4 und S4 mit je drei Faktoren | nicht so gefahren: der Nutzer hat Einzelaeste gegen eine Grundzelle entschieden (g4-Prereg par.12) |
| Befund Nr. 1, g3-b18 gegen g3-b30 auf dem heutigen Wheel | nicht gemessen; g3-b31 ist Champion-1 (g4-Prereg Z.2262) |

## 6. Versuchsplan g5 (VORSCHLAG)

Fest, weil gemessen oder entschieden: Erzeugung ohne ST und mit S, keine Ausflug-Klasse, Weg C mit
`MOSAIC_DEVIATE_MIN_LEGAL` 3, Linien-Teile in jeder Zelle, lambda 0,3, 4 Epochen, Warmstart vom Champion (Agent,
g4-Prereg Z.1933-1937, Z.2141-2144; `PREREG_entity_generation_cost.md` Z.639).

**Planungsgroessen, in g4 gemessen:** Block-SD 4,6 bis 6,8 (aus SE 0,73 bis 1,07 bei 40 Bloecken), im Mittel der 11
Trainingszellen 5,70. **Seed-Streuung nachgemessen (2026-12-27, `PREREG_arena_seed_variance.md` par.7,** 11 Trainingszellen
mit beiden Seeds, 8.800 Partien, Einheit Punkte Margin je Partie): tau^2 0,82 nach Momenten (tau 0,91), Likelihood 0,96 mit
Intervall [0,09; 3,74]; Summe z_d^2 24,6 bei 11 erwartet (Nennwert p 0,010). Nicht robust: ohne g4-b08 tau^2 0,45 und p 0,117,
und die Zellen teilen sich Bezugsnetze. Suchknoepfe am selben Netz streuen nicht (k = 4, tau^2 0, obere Grenze 1,80). Die grobe
Schaetzung der ersten Fassung (tau 0,7 ueber 14 Zellen samt Suchknoepfen) lag also in der Spanne. Folge: eine Trainingszelle mit
2 Seeds hat SE 0,64 auf Blockebene und 0,8 bis 0,9 mit Seed-Anteil; z 2 erreicht ein Effekt ab rund 1,6 bis 1,8 Punkten, z 3 ab
rund 2,4 bis 2,7 (HERLEITUNG aus tau^2 0,45 bis 0,82). Die "knappen" Verdikte von g4 laegen mit Seed-Anteil bei z 1,8 bis 1,9
(Linien-Teile, +1,67) und 2,0 (g4-b20, +1,98); der Korpus ohne ST am alten Wertkopf (g4-b08, +2,73) haelt mit z 3,1 bis 3,3. Die
Regel "knapp" (ebd. par.6) bleibt, die registrierten Urteile auch. Bei gleicher Partienzahl braechten 4 Seeds zu 100 Paaren SE
0,78 statt 0,91, kosten aber doppelt so viele Trainings (Ausgabe der Sonde).

**Plan T5, Training und Erzeugung: bis zu 4 Faktoren, 8 Zellen in Aufloesung IV, je 2 Seeds (16 Trainings, 16 Arenen).**

| Faktor | Stufen | Stand |
|---|---|---|
| Tiefe Klasse im Korpus | gewoehnliche Partien / ein Teil mit `round_sims_factor` [4, 4, 1, 1], per Zeilenmaske bei gleicher Zeilenzahl (wie g4-b15 / b16) | nur wenn t170 / t171 tragen; vor der Erzeugung festlegen |
| Fenstergroesse | g5-Korpus / g5-Korpus plus der g4-Korpus ohne ST | Dosis offline belegt, Arena fehlt |
| Rumpftiefe | 2 / 4 Schichten | nur wenn t142 / t143 tragen; Warmstart der neuen Schichten offen |
| lambda spaet | 0,3 / 0,7 in R4 und R5 | Nutzer-Entscheid offen; kann vorab als Einzelpunkt auf dem g4-Fenster laufen |

- Bezug jeder Zelle: die Grundzelle, gepaart, 200 Paare je Seed. Ein Haupteffekt vergleicht 4 gegen 4 Zellen; Plan T erreichte
  in dieser Form SE 0,48 (Vorbericht Z.284), sichtbar also ab rund 1,0 auf Blockebene. Mit Seed-Anteil (8 Seed-Ziehungen je
  Seite, tau^2 0,45 bis 0,82) waeren es SE 0,59 bis 0,66 und rund 1,2 bis 1,3 (HERLEITUNG, Zellen als unabhaengig gerechnet).
- Fallen zwei Faktoren weg, wird es ein vollstaendiger Plan mit 4 Zellen. Einzelaeste gegen die Grundzelle (Form von g4)
  kosten bei vier Faktoren 10 statt 16 Trainings, loesen aber je Ast nur ab rund 1,7 auf.
- Kosten (Agent, `evaluations/artifacts/g4_b*_chain_laufzeit.json`, meist GEBREMST): Trainingskette je Seed 7.800 bis
  8.300 s auf dem 52k-Fenster, 13.200 bis 14.900 s auf dem groesseren Korpus von g4-b20; 16 Trainings also grob 35 bis 65
  GPU-Stunden. Arena 3.900 bis 4.400 s je Seed mit 14 Threads; auf der zweiten Maschine 3.300 bis 3.400 s mit 10 Threads
  (`PREREG_entity_g4_lambda_sweep.md` Z.116).

**Plan S5, Suche am fertigen Champion: 3 Faktoren vollstaendig, 8 Zellen mit je 2 Seeds (16 Arenen).**

| Faktor | Stufen | Stand |
|---|---|---|
| Tiefe frueh | Bestand / `round_sims_factor` [4, 4, 1, 1] | Feld gebaut, Wheel und Anker-Pruefung stehen aus; die Zelle "nur tief" ist t170 / t171 |
| Sparen spaet | Bestand / halbe Hauptentscheide in R4 | ungemessen; finanziert die fruehe Tiefe (`PREREG_adaptive_sims.md` par.6) |
| ST beim Spielen | aus / an | an g4-Netzen kein Beleg gefunden; Kostenfaktor mit S rund 1,8 in der Erzeugung (7,58 gegen 4,24 s, Agent) |

- Kosten: 16 Arenen zu 4.100 bis 7.500 s, zusammen grob 20 bis 30 Stunden CPU (HERLEITUNG).
- Der Plan zeigt, ob fruehe Tiefe und spaetes Sparen sich budgetgleich verrechnen lassen; t170 / t171 allein zeigen das nicht.

Ueberzaehlig, naechste Generation: adaptive Sims je Entscheid, T2, Stapelwahl in zwei Schritten (aendert Records und
Paritaets-Fixture; Nutzen unter der Sichtbarkeit, als Korrektheits-Entscheid zu fuehren), N4 als Bau.

## 7. Offene Messungen (benannt, nicht gefahren)

1. t170 / t171, vierfache Suche in R1 und R2 am Champion (registriert; Wheel-Bau und Anker-Pruefung davor).
2. t142 / t143, g4-b05 gegen g4-b04 (laeuft).
3. (ERLEDIGT 2026-12-27) N1, Wert-Residuum an t130 / t131: der Wertkopf erkennt den Aufbau (`PREREG_entity_round1_search_depth.md` par.9).
4. (ERLEDIGT 2026-12-27, `PREREG_arena_seed_variance.md` par.7) Seed-Streuung an den g4-Zellen nachgemessen. Offen bleibt
   der direkte Abstand zweier g4-Seeds desselben Rezepts (Seed-Duell wie ebd. par.5, eine Arena).
5. N4 und N6 als Sonden.
6. Brier je Runde im lambda-Sweep ist nicht ausgewertet (`PREREG_entity_g4_lambda_sweep.md` Z.107-108).

## 8. Offene Nutzer-Entscheide

- **Neue Marke nach 2000**, und woran sie haengt (Leiter-Elo ueber die Champion-Kette, oder ein Aussenbezug).
- (ENTSCHIEDEN 2026-12-27: ohne, g4-Prereg par.12u) Huelle im g5-Erzeuger. Empfehlung war: 0 wie der Champion, weil der Erzeuger sonst anders spielt als das,
  was die Arena misst; die Wirkung auf den Korpus bleibt ungemessen.
- Partienzahl des g5-Fensters und Start der g5-Erzeugung (eigenes Nutzer-Wort, `PREREG_entity_generation_cost.md` Z.639).
- Zusatzpunkt lambda 0,7 in R4 und R5 (`PREREG_entity_g4_lambda_sweep.md` Zeile 2).
- Stapelwahl in zwei Schritten mit g5 oder spaeter (g4-Prereg Zeile 2).
- Freigabe der Kartierung (`PREREG_search_prior_divergence_map.md`, Agent).
- Planform fuer g5: Faktorplan oder Einzelaeste.

## 9. Veraltete Stellen

- `PREREG_entity_g4_experiment_plan.md` Zeile 2 fuehrt "danach Lagebericht (Nutzer-Entscheid offen)"; mit diesem Bericht
  bedient.
- Ebd. Z.2337-2339 (par.12t) verweist auf "par.12b/12i" und "par.12i Punkt 4"; der Kaltstart-Plan steht in par.12k Nr. 4
  (Agent; die Verweise selbst gelesen).
- Ebd. Z.1479 und die Zelltabelle Z.1463-1477: Stand 2026-12-25, ohne g4-b19, g4-b20 und die Kaltstart-Zellen auf dem neuen
  Korpus; Z.1800 und Z.2012 nennen g4-b19 und g4-b08 als Champion-Kandidaten; Z.2159 "geht an den Nutzer" ist entschieden
  (alle Agent).
- Ebd. Z.1681 (g4-b01 2094) und Z.2300 stammen aus verschiedenen Fits (Tessa 1662 gegen 1672, g3-b31 1926 gegen 1895, Agent).
- `PREREG_adaptive_sims.md` par.6 schlaegt die 4-fach-Arena an g4-b01 mit `round_net_sims` vor; registriert ist sie
  inzwischen am Champion mit `round_sims_factor`.
- Skill `/mosaic-generation-gap-report`: die Marke 2000 ist erreicht; die Tessa-Marke kommt nicht mehr aus
  `paired_*_vs_tessa_live_*`, sondern aus der Referee-Kante gegen die eingefrorene Tessa; Planungsgroesse Block-SD 5,7 gegen
  gemessen 4,6 bis 6,8; "Dosiskurve g2" hat in g4 nur den Offline-Punkt par.12f als Nachfolger.
- `tools/probes/arena_game_log_mechanisms.py` und `arena_start_stone_and_floor_anatomy.py`: die Standardlaeufe ohne
  Argumente zeigen noch auf g2- und g3-Arenen.

## Pruefung

Ob dieser Bericht trug, entscheidet die naechste gepaarte Arena: t170 / t171 fuer den Hebel, und die Kante des ersten
g5-Netzes gegen g4-b20s2 fuer die Prognose, nicht seine Plausibilitaet.
