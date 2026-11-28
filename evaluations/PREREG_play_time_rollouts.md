<!-- STATUS: OFFEN | Frage: Macht ein Spieler, der an jeder eigenen Entscheidung die Top-3 der Policy mit gekoppelten Rollouts (K Welten, argmax beider Seiten) auf der GPU vergleicht, das Entity-Netz zur Spielzeit staerker, und wo liegt er dann gegen Tessa @400? | Beleg: vorregistriert 2026-11-28 vor Bau und Lauf; gebaut, Engine-Tests und Anker-Drift gruen (par.8), Abnahme (a)-(c) offen; Leseregeln par.5. -->
# Rollouts zur Spielzeit

## par.1 Frage und Abgrenzung

Nutzer 2026-11-28: *"warum bleiben die rollouts draussen? waehrend dem spielen haben wir zeit. das
training frisst nur"*; danach *"ja, rollouts vorregistrieren und bauen. dann schauen wir vor t und
g wo wir gegen tessa liegen"*. Die Leitidee der Entity-Linie ("Suche raus, GPU-lastig") meint die
CPU-MCTS mit Batch 1-2; gekoppelte Rollouts lassen sich auf der GPU buendeln und fallen nicht
darunter. Diese Prereg steht VOR `PREREG_tessa_pool_and_targeted_teacher.md` (T und G warten).

Frage: Waehlt das Netz an jeder eigenen Entscheidung (Drafting und Tiling) unter seinen Top-3
den Zug mit dem besten mittleren Endstand aus gekoppelten Rollouts, ist es dann staerker als
dasselbe Netz mit argmax, und wo liegt es gegen Tessa @400?

## par.2 Grundlage (geprueft 2026-11-28)

- R1 (`PREREG_coupled_sibling_rollouts.md` par.8.3, N = 2.000 Stellungen aus dem Selbstspiel u3349,
  Einheit Endstand-Margin in Punkten aus Sicht des Ziehenden): an 56,6 % der Stellungen weicht der
  Rollout-Sieger (Top-3, K = 8) vom argmax ab; an diesen liegt er mit FRISCHEN Welten +4,31 Punkte
  vorn (SE 0,32, n 1.132), im Drafting +4,49 (n 1.065), im Tiling +1,51 (SE 0,88, n 67).
  Gemessen in Partien, in denen beide Seiten die Policy spielen; kein Staerke-Mass gegen andere
  Gegner, und die Effekte je Entscheid summieren sich nicht.
- Kosten: 0,031 s je Rollout (Restpartie, gebuendelt, R1-Wanduhr 2.050,1 s fuer 66.112).
- Zur Spielzeit schadete bisher alles, was den Kritiker befragt (Top-3-Wertkopf-Probe rund -18 bis
  -19 Punkte, `PREREG_coupled_sibling_rollouts.md` par.8.5). Die Rollouts fragen den Kritiker
  NICHT; sie spielen bis zum Ende.

## par.3 Spieler und Bau

- **Spieler A mit Rollouts** (`tools/ppo/nosearch_match.py --rollouts-a`): an jeder Entscheidung
  von A mit mindestens 2 legalen IDs und Klon-faehigem Zustand die Top-k der Policy (k = 3, bei
  weniger legalen IDs alle); je Kandidat K = 8 Welten, Welt w fuer alle Kandidaten mit demselben
  Seed (gekoppelt); im Klon zuerst der Kandidat, dann beide Seiten argmax mit dem Netz von A bis
  zum Ende. Wahl: hoechstes Mittel der geklemmten Margin aus Sicht von A; Gleichstand mit dem
  argmax = argmax. Wo kein Klon geht (Stapelzug, Chip-Stufe, Startsetzung), spielt A argmax.
- **Information:** der Klon determinisiert das Verdeckte aus Sicht von A (`GameSlot::clone_world`,
  dieselbe Funktion wie Tessas Suchwurzel; `docs/architecture_reference.md`). Im Rollout spielt
  auch der Gegner mit A's Netz auf der ausgewuerfelten Welt; das ist ein Modell des Gegners, kein
  Wissen ueber ihn.
- **Welt-Seeds:** `rollout_teacher.world_seed(Arena-Seed, 0, Entscheidungszaehler, w)`.
- **Bau:**
  - `rollout_teacher.run_rollouts` bekommt eine optionale Quell-Umgebung (Klon direkt aus der
    Spiel-Umgebung, ohne Park-Slot).
  - Engine: `BatchEnv.clear_tessa_seats(indices)`, damit ein Klon aus einer Partie mit Tessa-Sitz
    im Rollout von A's Netz weitergespielt wird (`clone_world` uebernimmt `tessa_seats`,
    batch_env.rs:1130; `step_subset` lehnt Tessa-Partien ab). Nach dem Engine-Bau: Tests und
    Anker-Drift (`/mosaic-anchor-invariance`).
- **Geschwister-Daten fuer den Kritiker** (Nutzer 2026-11-28, "ja, mitschreiben einbauen"):
  `--rollout-sibling-log` schreibt je Kandidat die Folgestellung in Welt 0 (Planes und Flach als
  float16, Sicht des dort Ziehenden, Flags "gleicher Ziehender" und "Partieende"), Rang, ID, Phase,
  Runde und die Werte aller K Welten (geklemmte Margin, eigene und fremde ungeklemmte Endstaende).
  Zweck: offline pruefen, ob ein Paar-Verlust auf Geschwister-Differenzen den Kritiker ordnen
  lehrt (Kendall-tau gegen die Rollout-Ordnung, R1: 0,065), BEVOR dafuer ein Trainingsarm gebaut
  wird. Die Folgestellung ist die einer ausgewuerfelten Welt; das Verdeckte darin gehoert zur
  Welt, nicht zur echten Partie. Bei SPRT-Stopp enthaelt die Datei auch Stellungen verworfener
  Paare.
- **Abnahme vor der Messung:** (a) Rauchlauf 10 Paare gegen das Netz, keine Fehler; (b) mit k = 1
  waehlt der Spieler Zug fuer Zug dasselbe wie argmax (Gleichheit der Partie-Logs mit dem Lauf
  ohne Rollouts, gleicher Seed); (c) gemessene Wanduhr je Partie.

## par.4 Messungen

- Kandidat: der staerkste suchfreie Stand bei Messbeginn (Endstand des Weitertrainings
  `ppo_k2_cont/ppo_u04374.pth`, wenn sein Fortschrittsmatch gegen u3874 nicht unter -2 SE liegt,
  sonst u3874).
- **M1, Rollouts gegen das Netz allein:** A = Kandidat mit Rollouts, B = derselbe Kandidat argmax,
  200 Paare (Nutzer: Arenen mit Rechenlast hoechstens 200), Blockgroesse 5, Logs, sechs
  Standard-Kennzahlen, Arena-Seed vor dem Lauf gegrept.
- **M2, gegen Tessa:** A = Kandidat mit Rollouts, B = Tessa (`alphazero_v35-b16_brierbest.onnx`,
  Spec `v35-b16_brierbest.spec.json`, 400 Sims, c_puct 1,5), Format wie
  `PREREG_ppo_entity_training.md` par.9.12: SPRT p0 0,5 / p1 0,65, alpha = beta = 0,05, Deckel
  200 Paare je Seed, zwei frische Seeds, Logs, Kennzahlen.

## par.5 Leseregeln (vor den Ergebnissen festgelegt)

- **M1:** Punkte-Differenz (eigene minus fremde Punkte je Partie, Block-SE) ueber +2 SE = die
  Rollouts machen das Netz zur Spielzeit staerker; zwischen -2 und +2 SE = kein Nachweis; unter
  -2 SE = sie schaden. M2 laeuft nur nach einem positiven M1.
- **M2:** wie die P3-Diagnose (`PREREG_ppo_entity_training.md` par.5/par.6): obere Schranke oder
  offen in einem Seed = die volle Arena ist faellig (Umfang Nutzer-Entscheid); untere Schranke in
  beiden Seeds = noch nicht auf p1. Beschreibend: Punkte gegen par.9.13 (-7,8 ohne Rollouts).
- Beschreibend: Wanduhr je Partie, Anteil der Entscheide mit Rollouts, Anteil Abweichung vom
  argmax.

## par.6 Kosten (`[HERGELEITET]`, nicht gemessen)

Rund 35 eigene Entscheide je Partie (Schaetzung) x 24 Rollouts x 0,031 s = rund 26 s je Partie
fuer A; M1 mit 400 Partien rund 3 h, M2 je Seed bis 400 Partien plus Tessas Suche, mit Fruehstopp
weniger.

## par.7 Offene Nutzer-Entscheide

- Umfang der vollen Arena nach einem offenen oder oberen M2.

## par.8 Ergebnisse

### par.8.1 Bau (2026-11-28)

`BatchEnv.clear_tessa_seats`, `run_rollouts(src_env=, clear_tessa=, capture=)` und
`nosearch_match.py --rollouts-a` / `--rollout-sibling-log` gebaut. Wheel neu gebaut;
`cargo test --release` 895 bestanden, 0 fehlgeschlagen, 23 ignoriert (291,3 s Testzeit);
Anker-Drift gegen `hv4_anchor` GRUEN, 1.763 Schritte Feld fuer Feld gleich
(`evaluations/artifacts/anchor_v2_drift_live_wheel_20261128.json`; additiv `tiled_max_row`,
nicht ROT). Abnahme (a)-(c) aus par.3 steht noch aus.
