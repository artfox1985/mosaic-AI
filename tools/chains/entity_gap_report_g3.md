# Lagebericht g3, zweite Fassung: Abstand zu Elo 2000 und naechster Hebel (2026-12-20)

**Abstand zu 2000:** Champion g3-b18s2 steht bei 1885 [1825; 1947], also 115 Leiter-Elo oder rund 7 bis 8 Punkte je
Partie. Der Erzeuger g3-b30 liegt hergeleitet bei 1930 bis 1960 (Abstand 40 bis 70), gemessen aber nur VOR dem
Loeser-Fix "Weg A"; ob er den Champion auf dem heutigen Wheel schlaegt, ist offen.
**Groesster Posten:** die Runden 2 und 3. g3-b18s2 holt dort gegen Tessa +0,22 und -0,10 Punkte je Partie (n 400
Partien, |z| unter 1), obwohl beide Runden zusammen 27 % der Margin-Varianz tragen. R1, R4, R5 und die Endwertung
liefern zusammen +13,1.
**Hebel dafuer:** Arm S (`two_pass_symmetric` 1) an g3-b30. Im Spiel belegt am g2-Netz (+5,33, z 9,4) und seit
2026-12-20 am g3-b30 (+5,66, z 8,9, Gewinn in R4 und R5); gilt nach Nutzer-Entscheid fuer ALLE g4-Partien und die Arena-Specs.

Ablauf `/mosaic-generation-gap-report`. Reine Lese- und Auswertearbeit, kein Messlauf, kein Build. Nichts hiervon ist
registriert; verbindlich wird ein Plan erst ueber `/mosaic-prereg` in `PREREG_entity_g4_experiment_plan.md`. Die erste
Fassung (Stand 2026-12-16, Bezug g3-b08 und Tessa als Champion) steht in Commit `77949826`; was aus ihr wurde, steht
in Abschnitt 5.

## 0. Pruefstand

- **Selbst gerechnet** aus den Arena-Artefakten unter `evaluations/artifacts/`: Margin auf Blockebene (5 Paare je
  Block, `per_pair_scores`), Rundenzerlegung (`*_rounds.json`), Spalten (`*_columns.json`), Plattenpunkte
  (`*_plate_points.json`), Log-Lesung (`tools/probes/arena_game_log_mechanisms.py`,
  `tools/probes/arena_start_stone_and_floor_anatomy.py`).
- **Aus Preregs gelesen**, tragende Stellen selbst nachgeschlagen: `PREREG_entity_net_tiling.md` (t104/t105 Z.2490-2503,
  Fragenliste F1 bis F8 Z.2526-2574, Weg A und Bruecke Z.2900-2916 und Z.3103-3116),
  `PREREG_entity_g4_experiment_plan.md` (Kopf, par.11d Z.741-758), `PREREG_entity_aux_heads.md` par.7.8 Z.229-237,
  `PREREG_adaptive_sims.md` Kopf, `docs/measured_runtimes.md` Z.661 und Z.666.
- **Agenten-Behauptungen** (drei Lese-Agenten, nicht einzeln nachgelesen) sind im Text als "(Agent)" markiert.
- **Elo-Register:** `evaluations/elo_history.csv` Zeilen 117 bis 126 gelesen; `tools/elo_tracker.py report` NICHT neu
  gefahren (ein Training lief). Die Elo-Zahlen mit Intervall stammen aus dem Kopf der g4-Prereg (par.11c).
- **Nebenlast:** waehrend der Auswertung lief das Training g3-b31 (`logs/g3_b31.status`); die Auswerteskripte sind
  JSON-Parser von wenigen Sekunden.
- Einheit, wo nicht anders gesagt: Punkte je Partie, gepaarte Arena, 200 Paare = 400 Partien je Seed, 400 Sims
  beidseits, 40 Bloecke.

## 1. Abstand

| Kante | Margin (SE, z) | Siege | Fundstelle |
|---|---|---|---|
| g3-b06 gegen Tessa (t78 / t79) | +11,81 (0,87; 13,6) / +11,86 (0,81; 14,6) | 303:91 / 296:96 | `g3_b06_tessa_t78_*`, `_t79_*` |
| g3-b18 gegen g3-b06 (t81 / t82) | +0,95 (0,95; 1,0) / +1,85 (0,79; 2,3) | 211:183 / 224:168 | `g3_b18_t81_*`, `_t82_*` |
| g3-b18s2 gegen Tessa (t97) | +13,21 (0,83; 15,9) | 303:94 | `g3_b18_tessa_t97_*` |
| g3-b30 mit ST gegen g3-b18 (t104 / t105) | +5,96 (0,76; 7,8) / +3,52 (1,01; 3,5) | 246:144 / 230:159 | `g3_b30st_t104_*`, `_t105_*` |
| g3-b30 gegen eingefrorene Oktober-Tessa (t106 / t107) | +15,94 (1,33; 12,0) / +16,84 (1,03; 16,4) | 325 / 329 von 400 | `g3_b30_frozen_tessa_t10{6,7}_*_summary.json` |
| Tessa auf Weg-A-Wheel gegen Tessa davor (Bruecke) | +5,81 (1,15; 5,0) | 244 von 400 | Netz-Tiling-Prereg Z.3103-3111 |
| Oktober- gegen prewega-Tessa | -0,65 (1,16; -0,56) | 206 von 400 | ebd. Z.3168-3178 (Agent) |

Siege sind entschiedene Partien; die Siegzahlen im Register zaehlen anders (Zeilen 117 bis 121), der Unterschied ist
nicht aufgeklaert.

- **Champion:** g3-b18s2, Elo 1885 [1825; 1947] aus 850 Partien; Tessa 1672 [1619; 1731] (g4-Prereg par.11c, Agent).
  Abstand zu 2000: 115. Umrechnung: +13,21 Punkte bei 76 % Siegen sind rund 200 Elo, also rund 15 Elo je Punkt
  (HERLEITUNG); 115 Elo sind rund 7 bis 8 Punkte.
- **g3-b30 (HERLEITUNG, zwei Wege):** ueber die eingefrorene Tessa 654 von 800 = 81,75 %, das sind +260 Elo, also rund
  1932; ueber g3-b18 gepoolt 60,8 % (Remis halb), das sind +76, also rund 1961. Im Register steht g3-b30 nur gegen
  `v35-b16_frozen` (Zeilen 124, 125), nicht gegen g3-b18.
- **Was g3-b30 ist** (Netz-Tiling-Prereg, Agent): das Rezept von g3-b18 ohne die 92 Loeser-Eingaben, dafuer mit 16
  Reihen-Info-Kanaelen je Zelle (`--entity-row-info`), Fenster 52.000, zwei Seeds; gespielt mit ST
  (`tiling_leaf_enumeration` 1, `models/g3-b30s1_st.spec.json`, selbst verglichen: einziger Unterschied zur
  Champion-Spec). Vorgaenger ohne Reihen-Info: g3-b20, -7,74 gegen g3-b18, mit ST -5,23.

**Befund Nr. 1: die Rangfolge Champion gegen Erzeuger ist auf dem heutigen Wheel nicht gemessen.** t104/t105 liefen
absichtlich VOR Weg A (Netz-Tiling-Prereg Z.2909-2915). Weg A korrigiert die Loeser-Vorschau im Drafting, die in
20,7 % der Zustaende zu niedrig war (n 151.058, Agent). g3-b18 liest diese Vorschau, g3-b30 nicht. Bei Tessa brachte
derselbe Fix +5,81, und zwar ueber volle Spalten (1,11 gegen 0,79) und vertikale Reihen (8,24 gegen 5,85), also ueber
genau die Groessen, in denen g3-b30 vor g3-b18 liegt (Abschnitt 2.2). Dass der Champion nach dem Fix anders spielt,
ist belegt (Paritaets-Hash geaendert, Z.2906-2908); wie stark er ist, nicht. HERLEITUNG: gewinnt g3-b18 aehnlich wie
Tessa, liegen beide gleichauf. Dagegen spricht, dass g3-b18 mit der fehlerhaften Vorschau TRAINIERT wurde. Messung:
Abschnitt 7 Nr. 1.

## 2. Zerlegung

### 2.1 Champion g3-b18s2 gegen Tessa (t97, n 400 Partien, Punkte je Brett und Runde, b18 minus Tessa)

| | R1 | R2 | R3 | R4 | R5 | Summe Runden | Endwertung |
|---|---|---|---|---|---|---|---|
| Rundensaldo | +1,84 (z 13,3) | +0,22 (0,7) | -0,10 (-0,2) | +2,60 (4,8) | +5,73 (15,8) | +10,28 | +2,94 |
| Tiling-Punkte | +0,47 | +0,04 | +0,83 | +2,32 | +4,46 | +8,12 | |
| Rundenstrafe (positiv = b18 zahlt mehr) | -1,10 | +0,45 | +0,81 | +0,21 | +0,09 | +0,45 | |
| Startstein genommen | -0,52 | -0,07 | -0,12 | -0,07 | -0,17 | -0,95 | |
| Anteil an der Margin-Varianz | 0,01 | 0,09 | 0,18 | 0,27 | 0,23 | | 0,23 |

Die drei groessten Posten:
1. **R2 und R3 ohne Ertrag:** +0,12 zusammen bei 27 % der Varianz. In R3 holt b18 zwar +0,83 Tiling-Punkte, zahlt aber
   +0,81 Strafe mehr (z 4,1). Runden mit Strafe ab 8 Punkten treffen b18 in R3 auf 10,2 % der Bretter, Tessa auf
   1,8 % (n 400 Bretter je Seite); in R4 und R5 liegen beide gleich (15,8 / 20,7 % gegen 17,0 / 18,2 %).
2. **R5:** +5,73, der groesste Ertrag; hier ist nichts offen ausser dem Loeser in den Specs (Netz-Tiling F8).
3. **Endwertung:** +2,94. Volle Spalten 1,07 gegen 0,96, also kaum Vorsprung; der Gewinn kommt aus mehrfarbigen
   Feldern (7,12 gegen 4,16, n 136 Partien mit dem Kriterium) und vertikalen Reihen (8,21 gegen 6,42, n 168).

### 2.2 Erzeuger g3-b30 gegen Champion g3-b18 (t104 / t105, VOR Weg A, b30 minus b18)

| | R1 | R2 | R3 | R4 | R5 | Summe Runden | Endwertung |
|---|---|---|---|---|---|---|---|
| Rundensaldo s1 | -0,38 (z -3,2) | +0,70 | +1,44 | +1,55 | +0,90 | +4,20 | +1,76 |
| Rundensaldo s2 | -1,19 (z -7,8) | +0,92 | +0,07 | +1,39 | +1,23 | +2,42 | +1,10 |
| Startstein genommen s1 / s2 | +0,11 / +0,58 | | | | | | |

- Der Vorsprung sitzt in R2 bis R5 beim Tiling und in der Endwertung bei den Spalten: volle Spalten 1,37 / 1,24 gegen
  0,98 / 0,94, vertikale Reihen 10,90 / 10,88 gegen 6,73 / 7,38 (n 158 / 146 Partien mit dem Kriterium).
- **R1 verliert g3-b30, und Seed 2 deutlich:** g3-b30s2 nimmt den R1-Startstein in 316 von 400 Partien (79 %), s1 in
  221 (55 %); die Rundenstrafe in R1 liegt bei s2 um +1,17 hoeher (z 12,1). Der Vorteil in der Folgerunde ist klein
  (+0,46, SE rund 0,9; s1 +0,71). Das ist ein Leck von rund 1 Punkt in einem der zwei Erzeuger-Seeds.

### 2.3 Die sechs Standard-Kennzahlen, Mittel je Brett

| Kennzahl | b18s2 / Tessa (t97) | b30s1 / b18s1 (t104) | b30s2 / b18s2 (t105) |
|---|---|---|---|
| Reihen: Fuellung gesamt; lange Reihen vollendet | 19,14 / 17,73; 3,06 / 3,17 | 18,77 / 18,18; 3,10 / 3,13 | 18,57 / 18,50; 3,03 / 2,99 |
| Spalten: volle; ab 4; ab 3 | 1,07 / 0,96; 2,47 / 2,30; 3,63 / 3,24 | 1,37 / 0,98; 2,37 / 2,39; 3,31 / 3,37 | 1,24 / 0,94; 2,37 / 2,37; 3,36 / 3,48 |
| Strafleiste: Rundenstrafen laut Log; `strafleiste_gesamt` | 13,44 / 12,98; 9,38 / 7,03 | 14,24 / 13,30; 9,01 / 8,52 | 14,31 / 14,10; 8,71 / 9,70 |
| Endwertung (Plattenpunkte gesamt) | 9,98 / 7,04 | 12,70 / 10,93 | 10,46 / 9,36 |
| Eigene Punkte | 67,29 / 54,08 | 68,96 / 63,00 | 65,59 / 62,08 |
| Margin | +13,21 | +5,96 | +3,52 |

Punkte je Kriterium stehen in den `_plate_points.json`; das Kriterium "Spezialfelder" ist dort im Mittel NEGATIV
(-7,8 bis -9,6), die Regel dahinter habe ich nicht nachgelesen. Die Reihen-Zielverteilung je Musterreihe ist nicht
erhoben. `strafleiste_gesamt` sind ueberwiegend Slot-Strafpunkte, keine Steine (geprueft in der ersten Fassung an
4.000 Brett-Runden: 3.570 Treffer als Strafpunkte, 2.773 als Steinzahl).

### 2.4 Log-Lesung (beschreibend, keine Kausalaussage)

- **Startstein und Folgerunde** (Unterschied des Folgerunden-Saldos, je nachdem, wer den Stein nahm; SE je Fall 0,4
  bis 0,9): t97 R1 +1,29, R2 +1,27, R3 +3,50, R4 +3,26; t104 +0,71 / +2,71 / +2,88 / +2,16; t105 +0,46 / +2,63 /
  +4,00 / +2,62. Gegen 2 Punkte Kosten lohnt der Stein in R1 in keiner der sieben gelesenen Arenen, in R3 in allen.
  Vorbehalt Selektion.
- **Wer den R1-Stein nimmt, haengt am Netz, nicht an der Stellung:** Tessa 76 % gegen b18s2; b18 ohne Punktekoepfe
  72 % statt 28 % mit Verlust -1,02 in R1 (`PREREG_entity_aux_heads.md` Z.229-237); b30s2 79 %, b30s1 55 %.
- **Runden mit Strafe ab 8:** 37 bis 48 % der Bretter mindestens einmal; wo der Fokus eine hat, liegt seine Margin um
  6 bis 7 Punkte tiefer (t97 +10,0 gegen +16,0; t104 +1,8 gegen +9,1; t105 0,0 gegen +6,0).
- **Sitz:** Startspieler von R1 +2,5 bis +3,5 Margin (je 200 Partien je Sitz).

## 3. Hebel nach Beleg

### 3.1 Bestand

| Hebel | Klasse | Zahl | Fundstelle |
|---|---|---|---|
| Fenster 26.000 auf 52.000 | im Spiel belegt | +4,36 (z 9,0) | g3-Plan par.13a (Agent) |
| Kopf-Ast (parametrischer Wertkopf, Rundenbloecke d) | im Spiel belegt | +1,40 (z 2,27) | t81 / t82 |
| Reihen-Info auf dem Zell-Token, ohne Loeser-Eingaben | im Spiel belegt, vor Weg A | +9,97 gegen g3-b20 (z 10,5) | Netz-Tiling Z.2494-2498 |
| ST (Maximum ueber Abschluesse am Grenzknoten) | im Spiel belegt | +2,5 an g3-b20 (-7,74 auf -5,23) | Netz-Tiling (Agent) |
| ST auch in Runde 5 (H2) | im Spiel belegt, klein | +0,52 (z 2,93) | Netz-Tiling (Agent) |
| Punktekoepfe `points` / `opp_points` | im Spiel belegt | ohne sie -1,83 (z -3,02) | aux_heads par.7.8 |
| Weg A (Loeser-Vorschau ohne veraltete Reihen-Sperre) | im Spiel belegt an Tessa | +5,81 (z 5,0) | Netz-Tiling Z.3103-3111 |
| Arm S | im Spiel belegt an g2-b87 und g3-b30 | +5,33 (z 9,4); am g3-b30 +5,66 (80 Bloecke gepoolt, SE 0,63, z 8,9), Kostenfaktor 1,02 | g3-Plan par.12b; `PREREG_entity_net_tiling.md` par.4i-h-12 |
| Merkmalsformel 2 (g3-b31 gegen g3-b30) | im Spiel gemessen 2026-12-20: -0,44 Punkte je Partie (80 Bloecke gepoolt, SE 0,51, z -0,86), kein Nachweis; fuer g4 als Korrektheits-Entscheid FEST (Nutzer) | | `PREREG_entity_net_tiling.md` par.4i-h-13 |
| c_scale nach Diagnostik 5c (Median 3,72 ueber Schwelle 3) | ungemessen | Werkzeug nennt 0,269 | g4-Prereg par.11c (Agent) |
| T6 Rumpftiefe 4 statt 2 | ungemessen, Knopf vorhanden | | g4-Prereg par.3 und par.8 (Agent) |
| T2 `root_child_q`, T3 TD-Bootstrap, T5 weicheres Ziel | ungemessen, nicht gebaut | | g4-Prereg par.3 (Agent) |
| T4 Zielsicherheit der Policy | ungemessen, GEBAUT | `train.py:192`, `engine/py/policy_certainty.py` | selbst gegreppt |
| Exploration im Tiling (F4), Maximum-Verzerrung an ST-Blaettern (F5) | F4 in Runde 5 offline gemessen 2026-12-20: Wertkopf von g3-b30 verliert 1,65 / 1,81 Punkte je Stellung gegen den Bestabschluss (n 1.929), der Bestand 0,05; im Spiel waehlt in Runde 5 aber der Bestand. R1 bis R4 und F5 ungemessen; R1 bis R4 wird in g4 nicht gemessen (Nutzer 2026-12-20), Wiedervorlage bei der Planung der naechsten Generation | | g4-Prereg par.7 Nr. 9; Netz-Tiling Z.2542-2560 |
| Adaptive Sims je Entscheid | ungemessen, nicht gebaut | | `PREREG_adaptive_sims.md` Kopf |
| Ast W (mehrere Welten), Punkte-Utility, M4 | ungemessen | | search_knobs (Agent) |
| Nutzen von Weg C und Ausflug in der Erzeugung | ungemessen, Nebenwirkung -3,73 fuer die abweichende Seite | | deviation_excursion_benefit (Agent) |

Negativ und erledigt: Loeser-Lernziel-Kopf (g3-b19, g3-b29), DAgger (g3-b25 bis b28), D3-Modul (-8,44), doppeltes
Suchbudget an g3-b20 (H1, -0,06), Sims je Runde 50 / 150 / 700 / 700 (-2,98), Form-Ziel und Weight Decay (Plan T,
unter 0,6). Netzgroesse wird nicht vorgeschlagen.

### 3.2 Der Hebel fuer den groessten Posten

- **Posten:** R2 und R3 gegen Tessa +0,22 und -0,10 (t97, n 400 Partien, Punkte je Brett und Runde), bei 27 % der
  Margin-Varianz.
- **Hebel:** Arm S. Was er tut (`engine/src/net_mcts/search_config.rs:310-322`, `net_mcts/node.rs:733`): das Blatt
  rechnet wie im Bestand zwei Vorwaertspaesse (Stellung aus Sicht des Ziehenden und aus Sicht des Gegners), mittelt
  die zwei Werte aber nullsummen-konsistent, `mover = (V_mover + 1 - V_other) / 2`, `other = 1 - mover`. Im Bestand
  (Z) bleiben beide Werte roh nebeneinander stehen und muessen sich nicht zu 1 addieren. Der Gewinn an g2-b87 fiel in
  R3 bis R5 an (erste Fassung, g3-Plan par.12b). Gemessen am 2026-12-14 (g3-Plan par.12b Stufe 2, Z.933-944):
  Netz g2-b87sN auf beiden Seiten, S gegen Z, 200 Paare je Seed, +5,78 / +4,88. Lesart der Prereg (dort als
  beschreibend markiert, Z.969-971): der Nutzen des zweiten Passes kommt aus der zweiten Sicht, und der gemeinsame
  Optimismus beider Rohwerte kostet; die Mittelung nimmt ihn heraus.
- **Klasse:** im Spiel belegt an g2-b87, an g3 ungemessen. Erwartung +1 bis +4 an g3-b30 (HERLEITUNG: die g3-Netze
  haben den parametrischen Wertkopf, der Versatz, den S behebt, kann kleiner sein; untere Marke E+ mit +1,59).
- **Messung:** g3-b30 mit ST und S gegen g3-b30 mit ST, 200 Paare je Seed, zwei Seeds; widerlegt unter +1,0. Kosten
  je Arena rund 1,3 bis 1,45 mal 3.590 s (Kostentor ST mit S 1,45, `docs/measured_runtimes.md`, Agent).
- **Dringlichkeit:** die g4-Erzeugung setzt S fuer die Haelfte der 40.000 Partien (g4-Prereg par.4c, par.11d). Eine
  Arena an einem g3-Netz gibt es dafuer nicht.

Zweiter Posten (R5): kein offener Hebel ausser der Frage, wer in R5 entscheidet (F8). Dritter Posten (Endwertung,
Spalten): Reihen-Info und Weg A haben beide die vollen Spalten bewegt; offen ist, ob sie sich addieren (Abschnitt 7
Nr. 1 und g3-b31).

### 3.2a Gefundene Hebel, die im Spielbetrieb nicht eingeschaltet sind (Nachtrag 2026-12-20, Nutzer-Frage)

Abgleich der gemessenen Arme gegen die Specs, die tatsaechlich spielen: `models/frozen_champions/g3-b18s2/spec.json`
und die Arena-Specs unter `evaluations/artifacts/g3_b18_tessa_specs/` und `g3_b30st_specs/` (selbst gelesen). Nach
`two_pass_symmetric` habe ich alle Spec-Dateien unter `models/` und in den 22 Spec-Ordnern der Artefakte durchsucht.

| Hebel | Gemessen | Stand im Betrieb |
|---|---|---|
| Arm S, Mittelung der zwei Paesse | +5,33 (z 9,36) an g2-b87, 2026-12-14 (g3-Plan par.12b) | EINGESCHALTET 2026-12-20: Arena am g3-b30 (t108/t109, `PREREG_entity_net_tiling.md` par.4i-h-12) +5,66 je Partie, z 8,9; Nutzer "S ueberall", `models/g3-b30sN_st.spec.json` tragen das Feld, alle g4-Partien und Arena-Specs mit S. Bis dahin in KEINER g3-Arena-Spec; beim Champion g3-b18s2 weiter nicht; das Feld steht nur in den g2-Specs des Arm-Vergleichs, zwei Kosten-Specs und dem Proberezept der g4-Erzeugung. Die Prereg uebergab das Verdikt dem Nutzer (Z.975), danach wurde nur die Erzeugung besprochen (g4-Prereg par.4a) |
| Einpass in der ERZEUGUNG | Einpass verliert -1,28 gegen zwei Paesse (z -2,84, Plan S par.12) | die g3-Erzeugung lief mit Einpass (g4-Prereg par.4a), fuer g4 ist die Haelfte weiter Einpass vorgesehen (Kostengrund) |
| ST auch in Runde 5 (H2) | +0,52 (z 2,93), Kostenfaktor 1,00 (Agent) | fehlte in der Arena-Spec `p2_g3-b30s2.spec.json` von t105; seit 2026-12-20 Standard der ST-Specs (Nutzer; `models/g3-b30sN_st.spec.json` tragen das Feld) |
| Ein Pass mit 1,8-fachen Sims (E+) | +1,59 (z 2,52) bei gleicher Rechenzeit | nicht eingeschaltet; von S ueberholt |
| Policy und Wert aus zwei Netzen (g2-b30) | +1,31 (z 2,25) gegen g2-b28 (Index, Agent) | nicht eingeschaltet; nativer Pfad dafuer nicht gebaut (erste Fassung, nicht erneut geprueft) |
| Weg A | +5,81 an Tessa | im Wheel aktiv, aber der Champion ist seither nicht neu gemessen (Befund Nr. 1) |

Gebaut, aber nie gelaufen: Zielsicherheit der Policy (T4), lambda je Runde (T1, nur offline), Ast W mit g3-b15
(search_knobs, Agent). Eingeschaltet und geprueft sind dagegen: Kopf-Ast, Punktekoepfe, Rundenbloecke d, Sims je
Knotenart, S0, beim Erzeuger zusaetzlich Reihen-Info und ST. Nicht abgeglichen habe ich die Trainingsrezepte gegen
aeltere Befunde (2D-Linie) und die GUI.

### 3.3 Neue Ideen (VORSCHLAG, keine Befunde)

Die Logs zeigen weiter kein Leck ueber rund 1 Punkt. Bei 115 Elo Abstand (7 bis 8 Punkte) zaehlt ein Punkt aber
anders als bei 329; deshalb stehen die zwei gefundenen Lecks hier mit ihrer Obergrenze. Abgleich gegen den Bestand
ueber die drei Lese-Agenten und den Index; "nicht gefunden" ist kein Abwesenheitsbeleg.

| Idee | Mechanismus | Test, Widerlegung | Art | Nutzen (Rechenweg, HERLEITUNG) | Kosten | Sichtbar |
|---|---|---|---|---|---|---|
| N1 R3-Strafrunden der Entity-Netze | 2.1 Nr. 1: Strafe ab 8 in R3 auf 10,2 % der Bretter gegen 1,8 % bei Tessa; b30 und b18 untereinander 7,5 bis 9,8 %. Die Entity-Netze tragen nach R2 mehr angefangene Steine weiter (erste Fassung 2.4 Nr. 8: 5,3 bis 5,5 gegen 4,2 bis 4,5) | Log-Schnitt ohne Lauf: Zustand der Musterreihen zu Beginn von R3 in Partien mit und ohne Strafrunde, getrennt nach Seite; widerlegt, wenn die Reihenbelegung sie nicht trennt | Diagnose, danach Wertziel oder Suchknopf | hoechstens +0,8: 8 Prozentpunkte mal rund 10 Punkte; gleich dem Strafunterschied R3 (+0,81) | Skript, Minuten | Diagnose ja, als Arena-Effekt grenzwertig |
| N2 Preis des R1-Startsteins | 2.2 und 2.4: der R1-Stein kostet 2 Punkte, bringt +0,5 bis +1,3 in R2, und wie oft ein Netz ihn nimmt, schwankt zwischen 21 und 79 % je nach Kopf und Seed | Sonde wie J3 der ersten Fassung, nur fuer R1: beide Fortsetzungen mit gleichen Seeds ausspielen, Margin gegen Q-Differenz; widerlegt, wenn beide innerhalb 0,5 liegen | Diagnose; bei Befund Seed-Wahl oder Wertziel | hoechstens +1,2 in einem Seed (R1-Saldo b30s2 -1,19), im Mittel rund +0,5 | Sonden-Skript, Stunden | als Sonde ja |
| N3 Erzeuger-Seed nach R1-Verhalten gewichten | g3-b30s2 verliert R1 um -1,19, s1 um -0,38; die Erzeugung nimmt beide Seeds zu gleichen Teilen (par.11d) | keine eigene Messung: folgt aus N2; ohne N2 kein Grund, vom 50:50 abzuweichen | Erzeugung | unbekannt; die schwaechere R1 des einen Seeds geht als Policy-Ziel in das g4-Fenster ein | keine | nein |
| N4 Sparform der Sims je Knotenart (J6 der ersten Fassung) | search_knobs par.10.20: Rotation 64, Mondreihenfolge 96, Stapel 200 Sims kosteten nichts, 41 % mehr Hauptsuche brachte nichts (g1-Netz, 230 Partien, +0,34) | Arena Sparform (Hauptentscheid 400 statt 565, Teilentscheide wie jetzt) gegen die heutige Spec an g3-b30 mit ST, Aequivalenz: Margin ueber -1,0 | Suchknopf, Wanduhr | rund -26 % Wurzel-Sims in R1 bis R4 (4.550 statt 6.150 je Runde und Seite); die Champion- und Erzeuger-Spec traegt das Profil 565 / 64 / 96 / 200 schon (`models/frozen_champions/g3-b18s2/spec.json`), gespart wuerde nur am Hauptentscheid; ST-Knoten nicht enthalten, Wanduhr-Anteil ungemessen | Spec-Feld vorhanden, 2 Arenen | ja (Aequivalenz) |

Bezug zu `PREREG_adaptive_sims.md`: dort ist die selbstverteilende Form registriert, nicht gebaut; N4 ist die feste
Zuteilung je Knotenart mit dem Ziel Wanduhr statt Staerke.

**Zurueckgezogen aus der ersten Fassung:** Fenster 104.000 (das g4-Fenster ist mit 52.000 vorregistriert), Ensemble
zweier Seed-Netze (0 bis +1,5 bei doppelter Inferenz), adaptive Sims als Staerkehebel, Kalibrierung am unteren Rand
(unter der Sichtbarkeit).

**Rangliste nach erwartetem Nutzen je Kosten (steht auf Herleitungen):**
1. Arm S an g3-b30 (erwartet +1 bis +4; gemessen 2026-12-20 +5,66, z 8,9; fuer g4 fest).
2. Merkmalsformel 2 (g3-b31 gemessen: kein Nachweis, z -0,86; fuer g4 fest als Korrektheits-Entscheid).
3. T6 Rumpftiefe (Nutzen offen, Nutzer-Schwerpunkt; Vorarbeit natives Lesen von mehr als 2 Schichten).
4. c_scale (Diagnostik ueber der Schwelle, kein Bau).
5. N1 und N2 (zusammen hoechstens rund +2, billig, erst Diagnose).
6. T2 und T4 (Nutzen offen, T4 gebaut).

Ausser der Reihe: N4 (Wanduhr).

**Luecke im Ideenvorrat:** fuer R2 und R3 gibt es ausser S keinen Hebel mit Beleg; N1 ist eine Diagnose, kein Hebel.

## 4. Prognose (HERLEITUNG, keine Messung)

- Schritte der Linie im Register: g1-b58 1614, g2-b87 1702 bis 1710, g3-b18 1885 (erste Fassung Abschnitt 1,
  g4-Prereg par.11c). g2 auf g3: +175, davon steckt das doppelte Fenster (+4,36 Punkte, rund 65 Elo) mit drin.
- Der reine Generationsschritt bei gleichem Fenster war g3-b01 gegen g2-b87: +5,00 Punkte (Plan T), rund 75 Elo.
- g4 hat dasselbe Fenster wie g3 (52.000), also keinen Dosisgewinn. Erwartung fuer g4 gegen seinen Erzeuger: +3 bis +6
  Punkte, rund 45 bis 90 Elo, plus was Plan T4 traegt.
- **Reicht das?** Haelt der Vorsprung von g3-b30 (1930 bis 1960), liegt g4 bei rund 1975 bis 2050: die Marke 2000
  faellt in g4 oder knapp danach. Haelt er nicht (g3-b30 gleichauf mit dem Champion, rund 1885 bis 1900), liegt g4 bei
  rund 1930 bis 1990 und die Marke faellt in g5. Die Spannweite haengt an Abschnitt 7 Nr. 1.
- Elo ueber 1700 kommt aus der Kette der Promotions-Kanten; die Anker-Kante ist gesaettigt (50:0). Kanten von
  Spielern mit Loeser-Eingaben vor und nach Weg A werden nicht gemischt (Netz-Tiling Z.2914-2915); die Elo-Zahl eines
  g4-Netzes ohne Loeser-Eingaben haengt deshalb an `v35-b16_frozen`, nicht am lebenden Champion.

## 5. Rueckblick auf die erste Fassung (2026-12-16) und den Vorbericht g2

| Aussage | Ergebnis |
|---|---|
| g3-b08 hergeleitet rund 1866 | bestaetigt in der Groesse: g3-b06 1880 / 1847, g3-b18s2 1885; g3-b08 selbst wurde nie gegen Tessa gemessen (obsolet, g3-Plan par.13b) |
| Kopf-Ast auf 52.000, erwartet nach +2,14 auf 26.000 | bestaetigt, kleiner: +1,40 (z 2,27) |
| Hebel S an g3-b08, 2 Arenen | nicht gemessen, steht weiter oben |
| "Kein Hebel zielt auf die Spalten-Vollendung" | widerlegt: Reihen-Info (volle Spalten 0,98 auf 1,37) und Weg A (0,79 auf 1,11 bei Tessa) haben genau dort getragen; beide standen nicht in meiner Liste |
| "Netz-Tiling ohne Loeser kostet 6 bis 8 Punkte" (g3-b14, g3-b20) | ueberholt durch g3-b30, mit dem Vorbehalt aus Befund Nr. 1 |
| J3 Startstein-Sonde | nicht gebaut; die aux_heads-Arena stuetzt den Verdacht fuer R1 (72 % statt 28 %, -1,02) |
| J1 Fenster 104.000 | gegen die Vorregistrierung des g4-Fensters gefallen |
| Versuchsplan der ersten Fassung (S4 mit S, ST, Sims, Huelle; T4 mit Kopf-Ast, T2, T4, T1) | ueberholt: Kopf-Ast und ST sind gesetzt, Sims-Faktor vom Nutzer nicht erwartet |

## 6. Versuchsplan g4 (VORSCHLAG)

Fest, weil gemessen oder entschieden: Fenster 52.000 nach par.11d, Erzeuger g3-b30 mit S0 und ST, Reihen-Info, keine
Loeser-Eingaben, Kopf-Ast, Punktekoepfe mit Gewicht 0,5, Chip-Gedaechtnis. Merkmalsformel 2 ist fest (Nutzer 2026-12-20,
g4-Prereg par.7 Nr. 10).

**Stand 2026-12-20 nach den Nutzer-Entscheiden des Tages** (g4-Prereg par.7 Nr. 6 bis 8): lambda je Runde und Ast W
laufen mit (*"nimm das fuer g4 mit"*), T4 ist gestrichen (*"t4 kann raus"*) und das Thema Zielrauschen fuer g4
geschlossen. Die Planform selbst (Faktorzahl) ist weiter Vorschlag.

**Plan T4, Training: 3 Faktoren vollstaendig, 8 Zellen mit je 2 Seeds (16 Trainings, 16 Arenen).**

| Faktor | Stufen | Stand |
|---|---|---|
| T6 Rumpftiefe | 2 / 4 Schichten | Knopf vorhanden; natives Lesen von mehr als 2 Schichten UNGEPRUEFT, Warmstart der neuen Schichten offen |
| T2 `root_child_q` als Zusatzziel | aus / an | Verlust nicht gebaut, Daten vorhanden |
| T1 lambda je Runde | einheitlich / kleiner in R1 und R2 | gebaut (`--value-target-lambda-by-round`); offline 0,001 bis 0,003 Brier, unter der Sichtbarkeit des Plans, laeuft auf Nutzer-Wort mit |

Gestrichen: T4 Zielsicherheit (Vorpruefung -7,2 Prozent bei alpha 1, Zusammenhang nicht monoton) und alles zum
Zielrauschen (das Mittel zweier Suchen nimmt 9,0 Prozent aus der Luecke Suche gegen Netz, n 14.407).

- Bezug jeder Zelle: die Grundzelle (alle aus), gepaart, 200 Paare je Seed.
- Genauigkeit eines Haupteffekts: 4 gegen 4 Zellen mal 2 Seeds; Plan T erreichte in derselben Form SE 0,48, sichtbar
  also ab rund 1,0 Punkt. Block-SD in den g3-Arenen 4,8 bis 6,4 (selbst gerechnet), nicht 5,7 fest.
- Formel 2 ist kein vierter Faktor mehr: sie ist fuer g4 fest (g4-Prereg par.7 Nr. 10).
- Kosten (HERLEITUNG): Rumpf einer 52.000er-Zelle 2.800 bis 3.450 s je Seed ohne Nebenlast (measured_runtimes
  Z.657-658, Agent), die Kette rund das Dreifache; 16 Trainings also grob 35 bis 45 GPU-Stunden, mit 4 Schichten mehr.

**Plan S4, Suche am Erzeuger g3-b30 mit ST und S: 3 Faktoren vollstaendig, 8 Zellen mit je 2 Seeds** (bis 2026-12-20
vier Faktoren als 2^(4-1); der Pass-Modus ist entschieden, siehe unten).

| Faktor | Stufen | Stand |
|---|---|---|
| ~~Pass-Modus~~ | kein Faktor mehr: S ist fest | Arena S am g3-b30 +5,66, z 8,9; Nutzer "S ueberall" (g4-Prereg par.4c NACHTRAG) |
| c_scale (Gewicht der Suchwerte gegen den Prior in der Gumbel-Wurzel) | 1,0 / Wert des Kalibrierwerkzeugs (0,269) | KORREKTUR 2026-12-20: KEIN Spec-Feld, nur `MOSAIC_GUMBEL_C_SCALE`, prozessglobal (`engine/src/net_mcts/gumbel.rs:57-75`); je Seite erst nach Umzug in `SearchConfig`, sonst nur armweise gegen einen gemeinsamen Gegner. Vorgeschichte an der 2D-Linie negativ: 0,3 senkte die Punkte beider Seiten um 13 Prozent (ebd. Z.35-46), 0,5 holte die Spalten nicht zurueck (`PREREG_gumbel_c_scale_arm.md`, Index). Im Plan nur, weil Diagnostik 5c mit 3,72 ueber der Schwelle 3 liegt |
| Sims je Knotenart | heutiges Profil (Hauptentscheid 565) / Sparform (Hauptentscheid 400, N4) | Spec-Feld vorhanden |
| Ast W, mehrere Welten bei knappen Zuegen | aus / `world_check` 2 | gebaut, nie gelaufen; Spec `models/g3-b15sN.spec.json` muss auf die Erzeuger-Spec umziehen, Zusammenspiel mit ST UNGEPRUEFT |

- Fest dazu: ST auch in Runde 5 (H2, +0,52, Kostenfaktor 1,00; seit 2026-12-20 Standard der ST-Specs).
- Der Faktor Pass-Modus ist entfallen: die Arena S am g3-b30 hat entschieden, S ist in jeder Zelle fest, der Plan hat
  drei Faktoren vollstaendig.
- Kosten: 16 Arenen zu rund 3.590 s (t105), mit S nach dem Kostentor am g3-b30 Faktor 1,02: rund 16 Stunden (HERLEITUNG), auf zwei Maschinen
  die Haelfte.
- **Reihenfolge:** die Zelle "S an, sonst Grundform" ist mit t108/t109 gelaufen.

Ueberzaehlig, naechste Generation: T3, Exploration im Tiling (F4), Punkte-Utility, adaptive Sims. T5 (weicheres
Policy-Ziel) faellt mit dem Thema Zielrauschen (Lesart des Koordinators).

## 7. Offene Messungen (benannt, nicht gefahren)

1. **g3-b18 auf dem Weg-A-Wheel gegen g3-b30 mit ST**, 200 Paare je Seed. Klaert, wer heute der staerkste Spieler
   ist, und ob die Loeser-Eingaben nach dem Fix noch etwas ueber die Reihen-Info hinaus tragen. Zwei Arenen.
2. **S an g3-b30** vor der Erzeugung (Abschnitt 3.2).
3. **g3-b31 gegen g3-b30** (Formel 2): gelaufen 2026-12-20 (t110/t111), kein Nachweis; Formel 2 fuer g4 fest.
4. **Probe-Chunk je Erzeuger-Spec** mit gemessener Wanduhr (par.11d Nr. 5). Im Smoke kostete ST im Self-Play Faktor
   1,52 (2,46 auf 3,73 s je Partie, 20 Partien, exklusiv, measured_runtimes Z.661), am Netz g3-b14.
5. **N1 und N2** als Log-Schnitt bzw. Sonde.

## 8. Offene Nutzer-Entscheide (aus den Preregs)

- Chip-Abschliessbarkeits-Merkmal mit veralteter Reihen-Sperre: vor dem ersten g4-Training, moeglichst vor der
  Erzeugung (g4-Prereg par.11d Nr. 3).
- Partienzahl und Seeds je Art; der S-Split ist ueberholt, S gilt fuer alle Partien (g4-Prereg par.11d Nr. 4).
- c_scale-Familie nach 5c 3,72 (g4-Prereg Zeile 2).
- Die Bruecken-Kante steht als Knoten `v35-b16_wega` im Register (Zeile 123); ob die Kanten t104 / t105
  hineingehoeren, ist nicht entschieden (sie liegen vor der Fix-Grenze).
- Faktorzahl und Auswahl fuer Plan T4 und S4 (g4-Prereg par.7).

## 9. Veraltete Stellen

- `PREREG_entity_g4_experiment_plan.md` Kopf: "ENTWURF, nichts gebaut ausser lambda je Runde" und "Bestaetigungs-Arena
  geplant (par.9)" neben vollzogener Promotion und gemessener par.9a.
- Ebd. par.3: T4 "NICHT gebaut", im Baum steht `engine/py/policy_certainty.py` und `train.py:192`. Nachgezogen 2026-12-20.
- Ebd. Zeile 2: fuehrt den Altbestand als offen, par.11d nennt ihn entschieden (Z.741-748).
- Ebd. par.5: Plan T4 nennt T1 bis T4, T6 steht nur in par.3.
- `PREREG_entity_net_tiling.md` Kopf: fuehrt "S4 bricht in g3 ein" vor dem g3-b30-Befund.
- `PREREG_entity_g3_experiment_plan.md` Zeile 2: "Lagebericht g3 ... vor dem g4-Self-Play" ist mit diesem Bericht
  bedient.
- `tools/probes/arena_round_breakdown.py`: `floor_tiles` heisst "Steine auf der Strafleiste", der Wert sind
  ueberwiegend Slot-Strafpunkte. `tools/plate_points_from_arena.py`: Einheitentext zitiert `round_end.rs:426-428`.
- Skill `/mosaic-generation-gap-report`: Planungsgroesse Block-SD 5,7; gemessen 4,8 bis 6,4.
- Das Register zaehlt fuer t78 bis t97 andere Siegzahlen als die entschiedenen Partien der Artefakte (z.B. 307:93
  gegen 303:91); vermutlich Remis halb gezaehlt, ungeprueft.

## Pruefung

Ob dieser Bericht trug, entscheidet die naechste gepaarte Arena gegen `v35-b16_frozen` bzw. gegen den Champion, nicht
seine Plausibilitaet.
