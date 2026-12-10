# g2-b28 gegen Tessa: Bericht der Zweitmaschine

Stand 2026-12-10, Arena 03:33 bis 05:20 auf der Zweitmaschine. Nutzerauftrag: "kannst du b28 gegen tessa messen?",
2 Seeds, 200 Paare fest. Reine Messung, kein Verdikt nach einer Prereg (fuer diesen Vergleich ist keine
registriert); die Lesung unten nutzt dieselbe Faustregel wie die Tuerme-Arenen (|z| >= 2).

## 1. Aufbau

- Seite A: `g2-b28s1` bzw. `g2-b28s2` (`models/alphazero_g2-b28sN_leafeu.onnx`, Spec `models/g2-b28sN.spec.json`).
- Seite B: `tessa_live` = `models/alphazero_v35-b16_brierbest.onnx`, Spec `models/v35-b16_brierbest.spec.json`.
- `tools/paired_gating.py`, 400 Sims je Seite, c_puct 1,5, Block 5, `--max-pairs 200 --fixed-length` (SPRT nur
  mitgeschrieben), `MOSAIC_ENTITY_NATIVE=1`, 14 Threads, Seeds 20262813 (Seed 1) und 20262823 (Seed 2),
  nacheinander. Waehrend des Laufs rechnete sonst nichts (Fremdsitzungen vorher als fertig gemeldet und geprueft);
  Laufzeiten daher NICHT gebremst.
- Artefakte (`evaluations/artifacts/`):
  `paired_g2-b28sN_vs_tessa_live_s<seed>_fixed200.json`, dazu `arena_columns_tessa_*`, `plate_points_tessa_*`,
  `arena_rounds_tessa_*` (gleiche Seed-Kennung).

## 2. Ergebnis

Margin = Endstand g2-b28 minus Tessa, Punkte je Partie, Mittel ueber Bloecke zu 5 Paaren (n = 40 Bloecke je Seed).
Positiv heisst: g2-b28 besser.

| Seed | Siege b28 : Tessa (400 Partien) | Margin je Partie | SE | z | wanduhr_s | s je Partie |
|---|---|---|---|---|---|---|
| 1 | 223 : 177 | +2,59 | 1,05 | +2,46 | 3198,1 | 8,00 |
| 2 | 222 : 178 | +2,79 | 0,95 | +2,93 | 3191,9 | 7,98 |
| gepoolt (80 Bloecke) | 445 : 355 | **+2,69** | **0,71** | **+3,81** | 6390,0 | |

**g2-b28 schlaegt Tessa in beiden Seeds, gepoolt z +3,81.** Siegquote 445/800 = 0,556. Der exakte
Paar-Vorzeichentest aus `paired_gating.py` (`report_mcnemar_p`) liegt bei p 0,030 (Seed 1) und 0,043 (Seed 2). Einheiten-Hinweis:
`plate_points_from_arena.py` meldet unter `marge` die doppelte Zahl (+5,59 in Seed 2), unter `punkte` dieselbe
Zahl wie hier (+2,59 / +2,79).

## 3. Wo der Vorsprung entsteht (je Runde)

Aus `tools/probes/arena_round_breakdown.py`, dort B minus A = Tessa minus b28; hier VORZEICHEN UMGEDREHT, also
b28 minus Tessa, Punkte je Brett, z in Klammern.

| Rundensaldo | R1 | R2 | R3 | R4 | R5 | Endwertung | Endstand |
|---|---|---|---|---|---|---|---|
| Seed 1 | +0,88 (5,9) | -0,39 (1,1) | -0,91 (3,2) | -0,63 (1,1) | **+3,36 (7,3)** | +0,27 (0,7) | +2,58 (2,5) |
| Seed 2 | +0,84 (7,0) | -1,03 (3,7) | -1,14 (3,3) | -0,27 (0,5) | **+3,77 (7,8)** | +0,61 (1,5) | +2,79 (2,9) |

- **Runde 5 traegt alles**: b28 legt dort mehr Steine (+0,47 / +0,45 je Brett, z 8,7 / 9,3), holt mehr
  Tiling-Punkte (+2,23 / +2,63) und mehr Spezialpunkte (+1,20 / +1,32).
- **Runden 2 bis 4 gewinnt Tessa** (zusammen 1,93 / 2,44 Punkte je Brett). Tessa zieht in R2/R3 oefter in die
  Reihen 4 bis 6 (+0,41 / +0,56 Zuege je Brett in R2), b28 zieht oefter direkt auf die Strafleiste (Summe
  ueber alle Runden +0,50 / +0,62 Zuege je Brett).
- **Runde 1 gewinnt b28** (+0,88 / +0,84), fast ganz ueber die Rundenstrafe: Tessa nimmt den
  Startspielerstein oefter (+0,34 je Brett in beiden Seeds).

## 4. Standard-Kennzahlen (je Seite, Mittel je Brett, n = 400 Bretter je Seite und Seed)

| Kennzahl | b28 s1 | Tessa s1 | b28 s2 | Tessa s2 |
|---|---|---|---|---|
| Punkte (eigenes Niveau) | 59,49 | 56,91 | 59,65 | 56,85 |
| Margin zum Gegner | +2,59 | -2,59 | +2,79 | -2,79 |
| volle Spalten | 0,95 | 1,04 | 1,00 | 0,98 |
| max. Spaltenhoehe | 5,67 | 5,75 | 5,67 | 5,68 |
| Spalten >= 4 / >= 3 | 2,41 / 3,40 | 2,35 / 3,27 | 2,31 / 3,38 | 2,33 / 3,24 |
| volle Reihen | 0,13 | 0,05 | 0,14 | 0,07 |
| Reihenfuellung (Summe) | 18,30 | 17,80 | 18,23 | 17,94 |
| Strafleiste gesamt (Steine) | 9,11 | 7,21 | 9,62 | 7,13 |

b28 bedient die Strafleiste deutlich staerker (rund +2 Steine je Partie) und gewinnt trotzdem, ueber
Reihenfuellung und Runde 5.

**Wertungsplatten**, gepaart b28 minus Tessa, Punkte je Partie mit aktivem Kriterium, 95-%-KI
(`plate_points_from_arena.py`, Seed 1 / Seed 2):

| Kriterium | Seed 1 | Seed 2 |
|---|---|---|
| Mehrfarbige Felder | **+2,24 [1,43; 3,05]** | **+1,86 [0,91; 2,82]** |
| Horizontale Reihen | +0,27 [0,08; 0,47] | +0,25 [0,03; 0,48] |
| Diagonale Reihen | +0,22 [-0,21; 0,66] | +0,27 [-0,29; 0,83] |
| Farbenreiche Reihen | +0,00 [-0,19; 0,19] | +0,05 [-0,13; 0,24] |
| Aeussere Felder | +0,05 [-0,27; 0,36] | -0,12 [-0,43; 0,19] |
| Vertikale Reihen | -0,55 [-1,62; 0,52] | +0,28 [-0,85; 1,41] |
| Spezialfelder | -0,64 [-1,38; 0,10] | -0,53 [-1,29; 0,23] |
| Eckplatten | -0,69 [-1,36; -0,03] | -0,44 [-1,10; 0,23] |
| Plattenpunkte gesamt | +0,27 [-0,47; 1,01] | +0,62 [-0,20; 1,43] |

Die Endwertung allein ist kein klarer Vorteil; der einzige grosse Plattenposten ist "Mehrfarbige Felder".

## 5. Offen / nicht gemacht

- Kein Eintrag in `tools/elo_tracker.py` (nicht beauftragt); die Befehlszeile dafuer druckt `paired_gating.py`.
- Die Laufzeit (8,0 s je Partie) liegt ueber den Tuerme-Arenen b28 gegen b28-Kandidaten (5,7 bis 6,0 s je Partie,
  `entity_g2_stage2_stage3_report.md`). Ursache nicht geprueft (Vermutung: groesseres Tessa-Netz).
- Seed-Kennungen 20262813/20262823 nur im lokalen Baum als frei geprueft, nicht auf der Hauptmaschine.
