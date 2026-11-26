<!-- STATUS: OFFEN | Frage: Lernt der Margin-Kritiker durch Ausfluege (Zufallszuege mit Spur-Schnitt), Folgestellungen zu ordnen, ohne dass das Netz an Staerke verliert? | Beleg: vorregistriert 2026-11-26 vor Rauchtest und Langlauf; Start ab M-Endstand u3349 (PREREG_disagreement_search_teacher.md par.8.3); Leseregeln par.5. -->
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

Noch keine.
