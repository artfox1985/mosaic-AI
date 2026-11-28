<!-- STATUS: ENTSCHIEDEN | Frage: Macht ein Spieler, der an jeder eigenen Entscheidung die Top-3 der Policy mit gekoppelten Rollouts (K Welten, argmax beider Seiten) auf der GPU vergleicht, das Entity-Netz zur Spielzeit staerker, und wo liegt er dann gegen Tessa @400? | Beleg: gegen das Netz allein +41 Punkte (Rauchlauf, par.8.2), gegen Tessa kein Gewinn: M2 beide Seeds an der unteren SPRT-Schranke, gepoolt -8,2 Punkte (SE 3,3) gegen -7,8 ohne Rollouts (par.8.3). Der Gewinn ist Ausnutzung des eigenen Gegnermodells. -->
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

- **Aenderung vor M1 (Nutzer-Entscheid 2026-11-28, nach dem Rauchlauf par.8.2):** *"Gleich M2
  gegen Tessa"*. M1 entfaellt vorerst; M2 laeuft ohne vorheriges positives M1, im Format oben,
  Seeds 20266604 und 20266605, 40 Umgebungen (wie par.9.13), `--rollout-sibling-log` je Seed.
  Kette `tools/chains/play_time_rollouts_m2.ps1`. Die Leseregel fuer M2 bleibt unveraendert.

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
nicht ROT).

### par.8.2 Abnahme (a)-(c) (2026-11-28)

Kandidat `ppo_k2_cont/ppo_u04374.pth` (par.4), B derselbe Stand argmax, Artefakte in
`evaluations/artifacts/play_time_rollouts/`.

- **(b) k = 1 gleich argmax:** 10 Paare = 20 Partien, Seed 20266601, einmal ohne Rollouts, einmal
  `--rollouts-a --rollout-top-k 1`: alle 20 Partie-Logs und Endstaende gleich (6.642 Logzeilen).
  Einschraenkung: mit k = 1 hat keine Entscheidung zwei Kandidaten, es lief also KEIN Rollout; der
  Test belegt, dass Probe-Klon und Umgebung B die Spielpartie nicht stoeren, nicht den
  Rollout-Pfad selbst (den deckt `clone_world_leaves_original_untouched`, batch_env.rs).
- **(a) Rauchlauf k = 3, K = 8:** 10 Paare = 20 Partien, Seed 20266602, keine Fehler, 0
  abgeschnitten. A mit Rollouts 20:0, Punkte 84,70 gegen 43,65, Margin +41,05 je Partie
  (Block-SE 0,75 ueber nur 2 Bloecke). Rauchlauf, keine Messung: n 20 Partien, KEIN M1.
  Entscheide von A: 1.596 mit Rollouts, davon 540 (33,8 %) abweichend vom argmax, 287 ohne Klon
  (Stapelzug, Chip-Stufe, Startsetzung); 34.944 Rollouts.
  Kennzahlen je Partie und Seite (A / B): Strafpunkte 7,3 / 20,9, Ueberlauf-Ereignisse 4,2 / 6,8,
  Wertungsplatten 17,1 / 8,15, volle Spalten 1,35 / 0,40, Spalten >= 4 2,80 / 2,25, Tiling-Punkte
  Runde 4+5 41,7 / 29,7, Nahmen Reihe 5 / 6 5,35 und 3,4 / 5,0 und 3,1. B faellt gegen sein Niveau
  im Fortschrittsmatch (67,2 Punkte, `PREREG_ppo_entity_training.md` par.9.14) um rund 24 Punkte:
  die Rollouts maximieren die Margin, also auch die Stoerung (B mehr Strafpunkte).
  **Leck-Pruefung:** `clone_world` (batch_env.rs:1144) determinisiert das Verdeckte aus Sicht des
  Ziehenden mit `determinize_hidden_information_for`, derselben Funktion wie Tessas Suchwurzel;
  `clone_from_env` (batch_env.rs:1744) nutzt sie unveraendert. Ein Leck ist damit nicht
  gefunden, aber auch nicht ausgeschlossen: M2 gegen Tessa ist die Gegenprobe ausserhalb des
  eigenen Weltmodells. Geschwister-Daten: 4.368 Kandidaten (`accept_a_siblings.npz`).
- **(c) Wanduhr:** 1.300,6 s fuer 20 Partien bei 20 Umgebungen (65,0 s je Partie), 0,037 s je
  Rollout (R1: 0,031), 1.747 Rollouts je Partie von A.

### par.8.3 M2 gegen Tessa @400 (2026-11-28)

A = u4374 mit Rollouts (Top-3, K 8), B = Tessa @400, c_puct 1,5. SPRT p0 0,5 / p1 0,65,
alpha = beta = 0,05, Blockgroesse 5, 40 Umgebungen. Einheit Punkte: eigene minus fremde Punkte je
Partie, Block-SE. Artefakte `m2_u04374_rollouts_vs_tessa_seed*.json` plus `_metrics.json`,
Geschwister-Daten `m2_siblings_seed*.npz`.

| | Seed 20266604 | Seed 20266605 | gepoolt |
| --- | --- | --- | --- |
| Paare / Partien | 25 / 50 | 15 / 30 | 40 / 80 |
| Partien A : B | 17:33 | 7:23 | 24:56 |
| SPRT | untere Schranke (LLR -3,14) | untere Schranke (LLR -2,95) | |
| **Punkte-Differenz je Partie** | -3,9 (SE 1,67, 5 Bloecke) | -15,4 (SE 7,30, 3 Bloecke) | **-8,21 (SE 3,34, 8 Bloecke)** |
| Punkte A / B | 49,28 / 53,18 | 39,80 / 55,20 | |
| Strafpunkte A - B | +2,58 (0,86) | +4,57 (1,32) | |
| Ueberlauf-Ereignisse A - B | +2,52 (0,24) | +2,83 (0,58) | |
| Nahmen direkt auf die Strafleiste A / B | 2,62 / 1,00 | 2,70 / 0,83 | |
| Wertungsplatten A - B | -1,96 (1,19) | -3,93 (2,43) | |
| volle Spalten A / B | 0,30 / 1,18 | 0,50 / 1,03 | |
| Spalten >= 4 / Zeilen >= 4 A - B | 0,00 / +0,22 | -0,53 / -0,43 | |
| Tiling-Punkte Runde 4+5 A - B | +2,94 (1,43) | -4,73 (2,60) | |
| Nahmen Reihe 5 / 6 A - B | -3,20 / -2,72 | -2,43 / -1,27 | |

Gepoolt ueber die Bloecke beider Seeds; ein Block in Seed 2 liegt bei -30,0 Punkten, daher die
grosse SE dort. Rollout-Statistik von A: Seed 1 6.118 Entscheide mit Rollouts, 2.846 (46,5 %)
abweichend, 1.003 ohne Klon, 135.416 Rollouts; Seed 2 3.036 / 1.403 (46,2 %) / 513 / 67.264.

**Lesart nach par.5:** untere Schranke in beiden Seeds = noch nicht auf p1; keine volle Arena.
Beschreibend gegen `PREREG_ppo_entity_training.md` par.9.13 (u3874 ohne Rollouts -7,8 Punkte,
100 Partien): kein erkennbarer Gewinn, der Unterschied liegt weit innerhalb der SE. Die rund
+1 Punkt aus dem Weitertraining (par.9.14) sind darin enthalten.

**Deutung (Herleitung, nicht gemessen):** gegen das eigene argmax-Netz +41 Punkte (par.8.2),
gegen Tessa nichts. Die Rollouts modellieren den Gegner als das eigene Netz; gewaehlt wird, was
gegen DIESEN Gegner am besten ist, vor allem die Stoerung (B hatte im Rauchlauf 20,9
Strafpunkte). Tessa faellt darauf nicht herein: A ueberlaeuft selbst mehr (+2,5 Ereignisse je
Partie), nimmt kaum noch in die Reihen 5 und 6 und vollendet weniger Spalten. Gleiches Muster wie
die Gegner-Spezifitaet des Minimax-Knopfs (CLAUDE.md, Standard-Kennzahlen). Nebenbefund zur
Leck-Frage aus par.8.2: ein Informationsleck im Klon haette auch gegen Tessa geholfen; das
Ergebnis spricht gegen ein Leck in der Groessenordnung des Rauchlaufs.

**Folge:** Rollouts zur Spielzeit in dieser Form (eigenes Netz als Gegnermodell) heben die
Staerke gegen Tessa nicht. `PREREG_tessa_pool_and_targeted_teacher.md` (T und G) ist damit frei.
Die Geschwister-Daten (4.368 + M2) bleiben fuer die Offline-Pruefung des Kritikers.

**Laufzeit:** Seed 1 5.006,7 s (100,1 s je Partie), Seed 2 2.562,8 s (85,4 s je Partie), 40
Umgebungen, exklusiv; `laufzeit` im Artefakt.
