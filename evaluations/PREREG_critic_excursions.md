<!-- STATUS: ENTSCHIEDEN | Frage: Lernt der Margin-Kritiker durch Ausfluege (Zufallszuege mit Spur-Schnitt), Folgestellungen zu ordnen, ohne dass das Netz an Staerke verliert? | Beleg: Kritiker besser (Probe -16,9 statt -19,3, 3,1 SE), aber u4149 gegen u3349 -1,07 Punkte (SE 0,51, z -2,1): Ausfluege fliegen nach par.5 aus dem Rezept, Nutzer-Entscheid ueber den Kritiker offen (par.8.2). -->
# Prereg: Ausfluege fuer den Margin-Kritiker

Angelegt 2026-11-26, VOR dem Rauchtest und dem Langlauf. Zweck: die Voraussetzung fuer jeden
Such-Lehrer schaffen (`PREREG_disagreement_search_teacher.md` par.5: ueber S1 entscheidet die
Wertkopf-Probe NACH dem Ausflugs-Lauf).

## par.0 Nutzer-Vorgaben

- 2026-11-26: "wir haben nach M sowieso noch die ausfluege geplant. das sollte dem kritiker helfen"
- 2026-11-26: "die frage ist ob er ein staerkerer spieler ist. nicht unbedingt ob er die meisten
  punkte macht" (Massstab fuer die Staerke-Messung, par.5).

## par.1 Frage

Der Margin-Kritiker aus Stufe M ordnet Folgestellungen nicht: die Wertkopf-Probe (Top-3 der Policy,
Wahl nach Kritiker-Wert der Folgestellung) verliert an u3349 -19,3 Punkte (SE 0,56, 1.000 Paare;
`PREREG_disagreement_search_teacher.md` par.8.3). Die Vermutung `[HERGELEITET]`: der Kritiker kennt
nur Stellungen, die die eigene Policy erzeugt. Lernt er mit Ausfluegen (zufaellige legale Zuege an
Lern-Entscheiden, nur fuer das Value-Ziel), die Folgestellungen besser zu ordnen, und kostet das
Staerke?

## par.2 Gepruefte Fakten (2026-11-26)

- Ausfluege sind gebaut (P4, `PREREG_ppo_entity_training.md` par.5): `--excursion-prob` in
  `tools/ppo/ppo_train.py`, je Lern-Entscheid mit dieser Wahrscheinlichkeit ein gleichverteilt
  zufaelliger legaler Zug (`api.random_legal_actions`); der Entscheid geht nicht in den
  Policy-Verlust (`pol_all = ~exc_arr`). P4 ist nie als Lauf gestartet (par.5 dort: NICHT
  GESTARTET), es gibt also keine gemessene Wirkung.
- Bekannte Verzerrung aus P4, dort hingenommen: GAE der Entscheide VOR einem Ausflug enthaelt
  dessen Folgen. Fuer diese Prereg ist der Kritiker der Messgegenstand; deshalb NEU gebaut
  (2026-11-26) `--excursion-trace-cut`: `pm.compute_gae(..., cut)` setzt die Spur an jedem Ausflug
  auf null (der Entscheid davor stuetzt sich auf den Wert der Ausflugsstellung), und der
  Ausflugs-Entscheid selbst geht nicht in den Value-Verlust (sein Return gehoert zum Zufallszug).
  Gilt fuer beide Koepfe (eigen und Gegner). Test `test_cut_stops_trace_before_excursion`
  (`tools/tests/test_ppo_math.py`), 15 von 15 gruen. Ohne den Schalter bleibt das Verhalten wie
  vorher (Value-Maske ueberall wahr).
- Value-Diagnose je Update steht im Manifest: `explained_variance`, `..._after_excursion`,
  `..._opp`, `excursion_share`.

## par.3 Aufbau

- **Start:** `evaluations/artifacts/ppo_m/ppo_u03349.pth` (Gewichte, Optimizer, Pool), Rezept wie
  M-Langlauf (`tools/chains/ppo_m_long.ps1`: `--reward margin --margin-beta 1.0 --potential-round
  penalty --potential-hull-w 0.25`, 512 Partien je Update, KL-Abklingen 25, Pool alle 5), dazu
  `--excursion-prob 0.05 --excursion-trace-cut`, kein Kritiker-Aufwaermen (beide Koepfe sind
  trainiert). 0,05 ist von P4 uebernommen, gesetzt, nicht getunt.
- **Rauchtest:** 40 Updates (u03350-u03389), Ordner `evaluations/artifacts/ppo_exc_smoke`,
  Checkpoints alle 10; danach (1) u03389 gegen u03349 ohne Suche und (2) die Wertkopf-Probe an
  u03389 (Top-3, Margin-Wert), je 200 Paare, Blockgroesse 5, Seed 20266001 (vorher gegrept,
  unbenutzt), Logs, Standard-Kennzahlen. Kette `tools/chains/ppo_exc_smoke.ps1`.
- **Langlauf:** 800 Updates (u03350-u04149) ab u03349, Ordner `evaluations/artifacts/ppo_exc`,
  Checkpoints alle 25; Messpunkte u03549/u03749/u03949/u04149 gegen u03349 ohne Suche und die
  Wertkopf-Probe an u04149, je 1.000 Paare, Blockgroesse 5, Seed 20266101 (vorher gegrept,
  unbenutzt), Logs, Standard-Kennzahlen. Kette `tools/chains/ppo_exc_long.ps1`, Start im
  Terminal-Tab (Hintergrundaufgaben enden nach rund 2 h).

## par.3a Heuristik-Baseline (Nutzer 2026-11-26, vor dem Langlauf)

Nutzer: "du kannst vor dem langlauf u3349 mal fuer 50 games gegen die heuristik spielen lassen.
dann haben wir eine baseline auf das 1000er elo niveau", danach "du kannst 50 paare machen".
Beschreibend, keine Leseregel, keine Kante fuer die Elo-Leiter.

- **Bau:** `BatchEnv.load_heuristic(spec, sims=150, c=0.3)` (`engine/src/batch_env.rs`, netzlose
  `TessaSide`): Startsetzung, Drafting und Tiling ueber dieselben drei Funktionen, mit denen das
  Anker-Artefakt im Referee entscheidet (`choose_start_placement_with_variant`,
  `heuristic_arena_choose_action` plus `apply_drafting`, `resolve_tiling_step_with_variant` ohne
  Netz mit `EnvelopeTilingParams::OFF`); Sims 150 und c 0,3 wie `tools/anchor_arena.py`.
  `nosearch_match.py --b-heuristic --b-spec models/frozen_heuristics/hv4_anchor/spec.json`.
  Tests: `heuristic_side_finishes_and_is_deterministic` gruen, Tessa-Gleichheitstest weiter gruen.
- **Grenze:** gespielt wird die LEBENDE Heuristik im aktuellen Wheel, nicht das Artefakt-Wheel.
  Anker-Drift-Pruefung nach dem Neubau gruen (1.763 Schritte Feld fuer Feld gleich,
  `evaluations/artifacts/anchor_v2_drift_live_wheel_20261126.json`); der Suchstrom zaehlt nur die
  eigenen Entscheidungen (wie bei Tessa), das aendert den Zufallsstrom, nicht die Spielweise.
- **Ergebnis** (`evaluations/artifacts/ppo_m/heuristic_baseline_u3349{,_metrics}.json`): u3349
  ohne Suche gegen die Heuristik@150, 50 Paare, also 100 Partien (50 je Sitzverteilung),
  Blockgroesse 5, Seed 20266201, argmax: **94 Siege, 6 Niederlagen** (Anteil 0,94, Block-z
  +19,9), Punkte 77,34 gegen 44,07 (**+33,3**, SE 2,18). Volle Spalten 1,52 gegen 0,06, Platten
  12,74 gegen 4,17 (Vertikal 11,96 gegen 0,44), Strafpunkte 10,38 gegen 13,55, H 0,769 gegen
  0,332. Wanduhr 43,4 s.
- **Elo-Lesart `[HERGELEITET]`, nicht gemessen:** logistisch aus dem Anteil 0,94 rund +480 Elo
  ueber dem Anker, also rund 1.480; mit dem Block-SE des Anteils (0,024) liegt die Spanne +-2 SE
  zwischen rund +370 und rund +770. Tessa steht bei 1.660 (Leiter, mit Suche). Fuer eine
  Leiterposition brauchte es eine Kante ueber das Artefakt-Wheel und mehr Partien.

## par.4 Was NICHT Teil dieser Prereg ist

- Tessa im Pool oder Tessa-Partien (Nutzer: keine, bis die Kennwerte aehnlich sind).
- Tuning der Ausflugsrate. Traegt 0,05 nicht, ist das ein eigener Entscheid.
- Jede Suche; S1-S3 bleiben in `PREREG_disagreement_search_teacher.md`.

## par.5 Leseregeln (vor den Ergebnissen festgelegt)

- **Rauchtest-Tor:** kein Abbruch, 0 abgeschnittene Partien, Ausflugsanteil im Manifest zwischen
  0,045 und 0,055, u03389 gegen u03349 nicht unter -2 SE in Punkten. Sonst kein Langlauf, Befund an
  den Nutzer.
- **Kritiker (Hauptfrage):** Wertkopf-Probe an u04149, Punkte-Differenz mit gegen ohne Vorausschau.
  (a) Ueber -2 SE = die Bedingung fuer S1 ist erfuellt (`PREREG_disagreement_search_teacher.md`
  par.5). (b) Liegt sie um mehr als 2 kombinierte SE ueber der Probe an u3349 (-19,3, SE 0,56) =
  die Ausfluege verbessern den Kritiker, auch wenn (a) verfehlt wird. (c) Sonst kein Befund fuer
  die Ausfluege; S1 faellt dann nach der Regel dort aus, Entscheid ueber das Weitere beim Nutzer.
- **Staerke:** u04149 gegen u03349 in Punkten (Massstab Staerke, par.0). Ueber +2 SE = staerker;
  |z| unter 2 = gleich stark, die Ausfluege kosten nichts; unter -2 SE = sie kosten Staerke
  (Folge fuer das Rezept im naechsten Punkt).
- **Bleiben die Ausfluege im Rezept?** (Nutzer 2026-11-26 "ja, schreib das so rein", vor dem
  Ergebnis des Langlaufs festgelegt):
  - (a) oder (b) erfuellt und Staerke nicht unter -2 SE: die Ausfluege BLEIBEN im Rezept.
  - (c) und Staerke gleich (|z| unter 2): die Ausfluege FLIEGEN RAUS. Laufzeit kosten sie nicht,
    aber 5 % der Lern-Entscheide fehlen der Policy, und ein Knopf ohne belegten Nutzen bleibt
    nicht im Rezept ("hat nicht geschadet" ist kein Grund).
  - Staerke unter -2 SE: sie fliegen in jedem Fall raus, auch bei (a)/(b); der Nutzer entscheidet
    dann, ob der bessere Kritiker den Verlust wert ist.
  - Kein grundsaetzliches Verwerfen: bleibt der Kritiker in R2 von
    `PREREG_coupled_sibling_rollouts.md` schlecht, koennen Ausfluege dort als eigener Arm mit
    eigener Leseregel wieder getestet werden, nicht als stiller Rest im Rezept.
- **Beschreibend:** erklaerte Varianz gesamt, nach Ausfluegen und Gegnerkopf je 100 Updates; die
  sechs Standard-Kennzahlen, H, Plattenpunkte je Kriterium an jedem Messpunkt.

## par.6 Kosten

Gemessen am M-Langlauf (`docs/measured_runtimes.md`): 43,2 s je Update, Messpunkt 148-159 s,
Probe 356 s. Daraus `[HERGELEITET]`: Rauchtest rund 30 min Training plus 3 min Messung; Langlauf
rund 9,6 h plus 16 min Messung. Ausfluege selbst kosten keine Netzauswertung extra.

## par.7 Offene Nutzer-Entscheide

Keine vor dem Start.

## par.8 Ergebnisse

### par.8.1 Rauchtest: Tor bestanden (2026-11-26)

`tools/chains/ppo_exc_smoke.ps1`, 40 Updates u03350-u03389 (21:23-21:51), Artefakte
`evaluations/artifacts/ppo_exc_smoke/`. Laufzeit Training (Manifest): Wanduhr 1.700,4 s, CPU
8.713,9 s, threads 0, 0,083 s je Partie (42,5 s je Update).

- **Tor (par.5):** kein Abbruch, 0 abgeschnittene Partien in allen 40 Updates, Ausflugsanteil je
  Update 0,0493-0,0507 (Grundmenge Lern-Entscheide), u3389 gegen u3349 ohne Suche (200 Paare, 400
  Partien je Seite, Seed 20266001) -0,37 Punkte je Partie (SE 1,27), Siege 0,500. **Bestanden.**
- **Kennzahlen u3389 / u3349:** Strafpunkte 11,07 / 11,70, volle Spalten 1,05 / 1,18 (-0,13, SE
  0,07), Plattenpunkte 9,62 / 10,15, H 0,709 / 0,736. Keine davon ueber 2 SE.
- **Kritiker (Manifest, je Update vor dem Lernschritt):** erklaerte Varianz gesamt 0,949-0,954,
  nur Entscheide direkt nach einem Ausflug 0,944-0,949, Gegnerkopf 0,935-0,943.
- **Wertkopf-Probe u3389** (Top-3, Margin-Wert, 200 Paare): Siege 0,233 (Block-z -11,1), Punkte
  53,26 gegen 69,66 (-16,4; SE 1,29); volle Spalten 0,50 gegen 1,16, Platten 6,26 gegen 9,39,
  Strafpunkte 14,29 gegen 11,32. Nach 40 Updates nicht von der Probe an u3349 (-19,3, SE 0,56)
  zu unterscheiden (Differenz +2,9, kombinierte SE 1,41, also 2,1 SE; bei 200 Paaren und ohne
  Vorregistrierung fuer den Rauchtest nur beschreibend).
- **Einordnung `[HERGELEITET]`, nicht gemessen:** schon VOR den Ausfluegen erklaert der Kritiker
  die Returns direkt nach einem Zufallszug fast so gut wie insgesamt (0,946 gegen 0,954). Die
  Stellungen nach einem Ausflug sind fuer ihn also im Mittel nicht fremd. Die Probe verlangt aber
  mehr: die Ordnung zwischen drei Kandidaten derselben Stellung, deren Wertunterschied klein
  gegen den Fehler je Stellung ist. Das spricht dafuer, dass die Ausfluege allein die Probe nicht
  heben; der Langlauf entscheidet.

### par.8.2 Langlauf: Kritiker besser, Staerke knapp unter -2 SE, Ausfluege fliegen raus (2026-11-27)

`tools/chains/ppo_exc_long.ps1`, 800 Updates u03350-u04149 (2026-11-26 21:58 bis 2026-11-27 07:36
inklusive Messung), Artefakte `evaluations/artifacts/ppo_exc/`. Laufzeit Training (Manifest):
Wanduhr 33.667,8 s, CPU 170.206,9 s, threads 0, 0,0822 s je Partie (42,1 s je Update), 409.600
Partien (800 x 512). Messpunkte 144-148 s, Probe 366 s. 0 abgeschnittene Paare in allen Messungen.

**Staerke** (Grundmenge Partien je Seite, je 1.000 Paare = 2.000 Partien je Seite, Seed 20266101,
Blockgroesse 5; Einheit Punkte je Partie, Differenz A minus B, Block-SE):

| Messpunkt gegen u3349 | Punkte A / B | Differenz (SE) | z | Siege A | Block-z Siege |
|---|---|---|---|---|---|
| u3549 | 66,65 / 68,89 | -2,24 (0,52) | -4,3 | 0,450 | -4,27 |
| u3749 | 66,15 / 68,83 | -2,69 (0,49) | -5,5 | 0,461 | -3,38 |
| u3949 | 66,63 / 68,08 | -1,45 (0,53) | -2,7 | 0,467 | -2,96 |
| u4149 | 66,50 / 67,57 | -1,07 (0,51) | -2,1 | 0,482 | -1,75 |

Nach der Regel (par.5, Massstab Punkte): u4149 liegt **unter -2 SE (z -2,10)**, die Ausfluege
kosten Staerke. Der Abstand ist knapp; die Siegquote allein laege mit Block-z -1,75 innerhalb
+-2, ist aber nicht der vorregistrierte Massstab. Die Kurve faellt in den ersten 400 Updates
(-2,69 an u3749) und holt danach auf; ob sie bei laengerem Lauf auf null kaeme, ist nicht gemessen.

**Kritiker:** Wertkopf-Probe an u4149 (Top-3, Margin-Wert, 1.000 Paare): Punkte 52,06 gegen 69,00,
**-16,94 (SE 0,51)**, Siege 0,228. (a) verfehlt (weit unter -2 SE). (b) erfuellt: gegen die Probe
an u3349 (-19,3, SE 0,56) +2,36, kombinierte SE 0,76, **3,1 SE**. Die Ausfluege verbessern den
Kritiker messbar, die Probe bleibt aber stark negativ.

**Rezept-Folge (par.5, "Staerke unter -2 SE"):** die Ausfluege **fliegen raus**, obwohl (b)
erfuellt ist. Ob der bessere Kritiker den Verlust wert ist, entscheidet der Nutzer. Folgen nach
bestehenden Regeln: Startstand fuer R2 in `PREREG_coupled_sibling_rollouts.md` ist u3349 (par.3
R2 dort); S1 in `PREREG_disagreement_search_teacher.md` faellt aus (Bedingung (a) verfehlt).

**Standard-Kennzahlen u4149 / u3349** (Differenz, Block-SE; Grundmenge 2.000 Partien je Seite):

1. Reihen: Reihen >= 4 Felder 2,95 / 2,53 (+0,41, SE 0,02); volle Reihen 0,046 / 0,071.
2. Spalten: volle Spalten **0,50 / 1,27 (-0,77, SE 0,03)**, Spalten >= 4 2,81 / 2,41 (+0,40),
   maximale Spaltenhoehe 5,19 / 5,67. Ueber die Messpunkte monoton: volle Spalten -0,40, -0,48,
   -0,63, -0,77. Die Ausflugs-Linie verlagert sich von vollendeten Spalten zu Teilspalten.
3. Strafleiste: Strafpunkte 12,78 / 11,55 (+1,23, SE 0,21), Ueberlaeufe 4,95 / 4,55 (+0,40).
4. Platten je Kriterium (Mittel ueber Seiten mit aktivem Kriterium), u4149 / u3349: Vertikale
   Reihen 4,81 / 9,91, Eckplatten 5,03 / 8,32, Mehrfarbige Felder 5,85 / 5,97, Aeussere Felder
   9,41 / 10,12, Spezialfelder -8,03 / -9,81, Farbenreiche Reihen 0,41 / 0,35, Horizontale Reihen
   0,14 / 0,18, Diagonale 0,00 / 0,00. Plattenpunkte gesamt 6,94 / 9,75 (-2,81, SE 0,21).
5. Eigene Punkte: 66,50 / 67,57.
6. Margin: -2,14 (SE 1,02) aus Sicht u4149.

H (Huelle Reihe-6-Paar) 0,621 / 0,747 (-0,126, SE 0,005), monoton fallend ueber die Messpunkte.

**Kritiker-Diagnose je 100 Updates** (Manifest `value_diag`, Mittel je Update vor dem Lernschritt;
Grundmenge Lern-Entscheide des Updates):

| Updates | EV gesamt | EV nach Ausflug | EV Gegnerkopf | Ausflugsanteil | Lern-Margin |
|---|---|---|---|---|---|
| 3350-3449 | 0,9516 | 0,9476 | 0,9361 | 0,0499 | -3,83 |
| 3550-3649 | 0,9533 | 0,9497 | 0,9361 | 0,0500 | -3,38 |
| 3750-3849 | 0,9546 | 0,9507 | 0,9377 | 0,0501 | -3,02 |
| 3950-4049 | 0,9543 | 0,9509 | 0,9388 | 0,0500 | -3,11 |
| 4050-4149 | 0,9553 | 0,9517 | 0,9394 | 0,0500 | -3,06 |

Die erklaerte Varianz steigt nur in der dritten Stelle; der Probe-Gewinn (+2,4 Punkte) zeigt sich
dort kaum. Lern-Margin ist gegen den Pool gemessen, nicht gegen u3349.

**Einordnung `[HERGELEITET]`, nicht gemessen:** der Staerke-Verlust geht mit dem Verlust an
vollendeten Spalten und Vertikal-/Eckplatten einher (-5,1 und -3,3 Punkte je Seite mit aktivem
Kriterium), also genau dem Spaltenbau, den Ausfluege mit 5 % Zufallszuegen haeufiger zerstoeren.
Die Vermutung: der Kritiker lernt, Spaltenplaene als unsicher zu bewerten, und die Policy folgt.
Prueft man das, dann mit eigener Vorregistrierung, nicht hier.
