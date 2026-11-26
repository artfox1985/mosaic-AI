<!-- STATUS: OFFEN | Frage: Lernt der Margin-Kritiker durch Ausfluege (Zufallszuege mit Spur-Schnitt), Folgestellungen zu ordnen, ohne dass das Netz an Staerke verliert? | Beleg: Rauchtest-Tor bestanden (Ausflugsanteil 0,050, u3389 gegen u3349 -0,37 Punkte, SE 1,27; Probe -16,4), par.8.1. Langlauf 800 Updates ab u3349 folgt; Leseregeln par.5. -->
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
  |z| unter 2 = gleich stark, die Ausfluege kosten nichts; unter -2 SE = sie kosten Staerke, dann
  Nutzer-Entscheid trotz (a)/(b).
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
