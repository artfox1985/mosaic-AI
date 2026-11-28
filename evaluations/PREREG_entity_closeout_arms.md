<!-- STATUS: UEBERHOLT | Frage: Traegt einer der letzten offenen Hebel der Entity-Linie gegen Tessa @400 mehr als reines PPO bei gleicher Wanduhr? | Beleg: Projekt am 2026-11-28 beendet (Nutzer), Phase 1 abgebrochen; Arm C bei Update 4549 von 4874 angehalten, kein Arm gegen Tessa gemessen (par.9). -->
# Abschluss der Entity-Linie: die letzten Arme

## par.1 Auftrag

Nutzer 2026-11-28: *"So wie ich es momentan seh kommen wir mit dem vorhandenen Ansatz nicht
wirklich weiter und du tappst zuviel im dunkeln. Lass uns noch die vielversprechendsten Punkte
angehen und dann den gesamten Projektausflug schliessen."* Danach: *"Wir koennen die offenen Punkte
die wir jetzt noch haben gerne alle abarbeiten. Wenn etwas traegt ist es gut. Wenn nicht - hacken
drunter."*

Diese Prereg fasst alle offenen Hebel unter EIN Protokoll. Sie ersetzt
`PREREG_tessa_pool_and_targeted_teacher.md` (Arme T und G) und fuehrt die Bausteine 1a-1e aus
`PREREG_base_and_specialist.md` par.4 aus. Stufe 0 dort (Panel) laeuft als beschreibende Diagnose
mit (par.4 unten).

## par.2 Ausgangslage (geprueft 2026-11-28)

- Stand u4374 (`evaluations/artifacts/ppo_k2_cont/ppo_u04374.pth`), gegen u3874 +0,98 Punkte je
  Partie (SE 0,52, `PREREG_ppo_entity_training.md` par.9.14). Gegen Tessa @400 ohne Suche zuletzt
  u3874 -7,8 Punkte (par.9.13), mit Rollouts u4374 -8,2 (`PREREG_play_time_rollouts.md` par.8.3).
- Rezept `models/ppo_entity.recipe.json`: Margin-Belohnung, Potential (Platten, faellige Strafe,
  Huelle 0,25), 512 Partien je Update, lr 2e-5 konstant (`ppo_train.py:67`, kein Plan-Schalter),
  GAE-lambda 0,95 (`:72`), Selbstspiel-Anteil 0,5 (`:94`, Default).
- Referenzkosten reines PPO: 43,09 s je Update (`docs/measured_runtimes.md`, R2-Kontrollarm).

## par.3 Gemeinsames Protokoll

- **Start:** jeder Arm ab u4374, Rezept unveraendert bis auf den Arm-Knopf, Trainings-Seed des
  Rezepts.
- **Budget = gleiche Wanduhr:** 500 Updates zu 43,09 s = 21.545 s. Arme mit teureren Updates
  bekommen floor(21.545 / s je Update im Rauchlauf), abgerundet auf ein Vielfaches von 25
  (Checkpoint-Takt). Das Budget wird vor dem Lauf hier eingetragen (par.6).
- **Messung jedes Arms:** sein Endstand ohne Suche gegen Tessa @400 (`nosearch_match.py --b-tessa`,
  Spec `v35-b16_brierbest.spec.json`, c_puct 1,5), **100 Paare = 200 Partien, FESTER Umfang, kein
  SPRT**, Seed 20266910 fuer ALLE Arme (gepaarte Partien ueber die Seeds), 40 Umgebungen,
  Blockgroesse 5, `--log-games`, sechs Standard-Kennzahlen. Einheit Punkte: eigene minus fremde
  Punkte je Partie.
- **Vergleich:** Arm minus Kontrollarm C je Paar (gleicher Seed), Mittel mit Block-SE ueber die
  20 Bloecke. Nicht Arm gegen Arm (Nutzer 2026-11-28: Selbstvergleiche messen die eigene Familie).
- Laeufe nacheinander, exklusiv; Messungen nie neben einem Training oder Build.

## par.4 Arme

| Arm | Knopf | Bau |
| --- | --- | --- |
| **C** Kontrolle | reines Rezept | keiner |
| **L** kuerzerer Horizont | `--gae-lambda 0.8` (Herleitung `PREREG_base_and_specialist.md` par.4, 1d) | keiner |
| **T** Tessa im Pool | `--tessa-games 26` (rund 5 % von 512) | keiner; Rauchlauf fuer Kosten |
| **D** abklingende Lernrate | lr von 2e-5 cosinus auf 2e-6 ueber das Budget | Schalter `--lr-schedule` |
| **S** Stil-Gegner (1a) | in 50 % der Pool-Partien weicht der Gegner im Drafting bei knappen Zuegen ab: unter den Top-3 der Policy (Gegner-Temperatur) alle mit p >= 0,5 p1; Wahl nach einem je Partie festen Reihenvorzug (lange oder kurze Musterreihen, Strafleiste zuletzt). Quelle und Steinzahl entfallen: die Quelle ist eine Sonnen-/Mond-Manufaktur-Kodierung (`self_play.rs:333`), die Steinzahl steht nicht in der ID; beides waere Regel-Auslegung | `--style-opponent-frac 0.5` |
| **O** Lernen auf Gegnerzuegen (1c) | Zuege der Pool-Schnappschuesse gehen ins Update, Verhaltens-logp des Schnappschusses als Referenz im PPO-Verhaeltnis (abgeschnitten wie der PPO-Clip), Vorteile mit dem aktuellen Kritiker | in `ppo_train.py` |
| **G** gezielter Lehrer | Rollout-Lehrer wie R2 (K 8, Top-3), nur an Drafting-Stellungen, deren argmax-Zug ueberlaeuft (mehr Steine als freie Plaetze oder direkt Strafleiste); rund 100 geparkte Stellungen je Update | Ueberlauf-Pruefung |
| **B** Stil-Eingabe (1b) | je Partie beta aus {0, 0,5, 1, 1,5} und Huellengewicht aus {0, 0,25, 0,5}, beide als zwei Zusatzspalten der Flach-Eingabe (null-initialisiert wie `tools/ppo/widen_flat_input.py`); gemessen mit beta 1, Huelle 0,25 | Eingabe und Belohnung je Partie |

Beschreibend, ohne Leseregel, laufen mit: **Panel** aus `PREREG_base_and_specialist.md` par.3
(Stufe 0) und **Potential-Gegentest** 1e (ordnet die Potential-Differenz der Folgestellungen die
Top-3 so gut wie der Kritiker, Basis-tau 0,130?).

Bekannte Einschraenkungen, vor dem Lauf hingenommen: O nutzt keine echte V-trace-Spurkorrektur
(Vorteile mit dem aktuellen Kritiker auf der Gegner-Trajektorie); G spielt seine Rollouts mit dem
eigenen Netz als Gegnermodell, das gegen Tessa nichts trug (`PREREG_play_time_rollouts.md` par.8.3);
T kostet je Update mehr und bekommt dafuer weniger Updates.

## par.5 Leseregeln (vor den Laeufen festgelegt)

- **Traegt:** Arm minus C gegen Tessa > +2 SE (gepaart, par.3). Dann wandert der Knopf ins
  Rezept-Kandidaten-Buendel.
- **Haken drunter:** innerhalb +-2 SE oder darunter. Der Arm wird abgelegt.
- **Schlusslauf:** tragen ein oder mehrere Arme, laeuft EIN kombinierter Lauf ab u4374 mit allen
  tragenden Knoepfen (Budget wie oben) und danach die P3-Diagnose im Format von
  `PREREG_ppo_entity_training.md` par.9.12 (SPRT, zwei frische Seeds). Traegt keiner, bekommt der
  beste Stand (C-Endstand oder u4374) die P3-Diagnose. Ihr Ergebnis ist die Schlusszahl der Linie.
- **Danach Abschluss:** alle offenen Entity-Preregs auf ENTSCHIEDEN oder UEBERHOLT, Index, STATUS,
  Abschlussbilanz (was belegt, was widerlegt, was eine spaetere Linie anders machen muesste).

## par.6 Reihenfolge und Budgets

- Phase 1, ohne Bau: C, L, T (Budget T nach dem Rauchlauf), je mit seiner Tessa-Messung.
- Phase 2, nach dem Bau (Python-Bau waehrend Phase 1, Engine-Bau nur zwischen zwei Laeufen): D, S,
  O, G, B, dann Panel und 1e.
- Budgets (eingetragen vor dem jeweiligen Lauf): C 500, L 500, D 500; T, S, O, G, B nach Rauchlauf.
- **Rauchlaeufe 2026-11-28** (je 2 Updates ab u4374, scratchpad, nur Funktion und Kosten):
  - T `--tessa-games 26`: 173,4 und 199,7 s je Update (Mittel 186,6), Tessa-Partien 6/26 und
    13/26 Siege -> Budget floor(21.545 / 186,6) = 115, abgerundet **100 Updates**.
  - D `--lr-schedule cosine`: lr 2e-5 -> 2e-6, 45,7 / 44,3 s -> **500**.
  - S `--style-opponent-frac 0.5`: 133 / 134 Stil-Partien, 643 / 625 knappe Drafting-Entscheide,
    davon 369 / 335 abweichend; 45,2 / 44,2 s -> **500**.
  - O `--learn-opponent-moves`: 22.832 / 24.443 zusaetzliche Gegner-Entscheide (Lern-Entscheide
    95.697 / 95.370 statt rund 72.000), 53,9 / 54,0 s -> floor(21.545 / 54,0) = 398, abgerundet
    **375**. approx_kl 0,158 / 0,124 statt rund 0,012: die Kennzahl misst bei den Gegnerzeilen den
    Abstand zum Schnappschuss (Referenz ist dessen Verhaltens-logp), kein Mass der Schrittweite.
- Kette Phase 1: `tools/chains/entity_closeout_phase1.ps1` (C, L, T, D, S, O), Ausgabe
  `evaluations/artifacts/closeout/<Arm>/`.
- Kette Phase 1 gestartet 2026-11-28 13:39 (Terminal-Tab), Reihenfolge C, L, T, D, S, O.
- **Wanduhr von Arm C gebremst** 2026-11-28 rund 15:25-15:32 (Updates um 4510-4520): daneben lief
  EIN CPU-Auftrag (`potential_weight_fit.py`, 2 Threads, 94 s Hauptlauf plus zwei Rauchlaeufe zu
  5 s), erlaubt nach `docs/working_rules.md` (Auslastung). Ergebnisse unberuehrt (Budget in
  Updates), nur die s je Update dieser Zeilen.
- **Bau fuer Phase 2, waehrend Phase 1 geschrieben (nicht kompiliert, nicht gelaufen):**
  - G: `BatchEnv.drafting_overflow(indices, ids)` (`engine/src/batch_env.rs`, Zug auf einer Kopie,
    Ueberlauf = mehr Steine in `broken_tiles` des Ziehenden; der Startspieler-Marker ist ein eigenes
    Feld) und `ppo_train.py --rollout-teacher-overflow-only`. Engine-Bau, Tests und Anker-Drift
    erst nach Phase 1.
  - B: `tools/ppo/add_style_inputs.py` (zwei Null-Spalten an `flat_branch.0.weight`, PPO-Zustand
    entfernt), `ppo_train.py --style-inputs` (beta und Huelle je Partie, Potential linear im
    Huellengewicht kombiniert), `nosearch_match.py --a-style 1.0,0.25`. Abweichung vom Protokoll,
    vor dem Lauf hingenommen: B startet ohne `--resume` (frischer Optimierer, Pool nur Startnetz,
    KL-Anker auf das verbreiterte u4374), weil die Pool-Schnappschuesse der Linie die alte Breite
    haben.
  - 1e: Potential beider Seiten je Kandidat im Geschwister-Log (`rollout_teacher.run_rollouts`,
    Felder `pot_own`, `pot_opp`; alpha 1,0, faellige Strafe, Huelle 0,25 wie das Rezept).
  - Panel: `tools/probes/panel_skill_decomposition.py` (additives Modell, Block-Bootstrap, Reste,
    Kritiker je Netz und Gegner); Probelauf auf den Abnahme-Artefakten funktioniert.

## par.7 Kosten (`[HERGELEITET]`, nicht gemessen)

Acht Trainingsarme zu rund 6 h plus je rund 30 min Tessa-Messung (rund 9 s je Partie bei 40
Umgebungen, `PREREG_ppo_entity_training.md` par.9.13), Panel rund 2,5 h, Schlusslauf rund 6,5 h
plus P3: zusammen rund 3 Tage Maschinenzeit.

## par.8 Ergebnisse

(noch keine)

## par.9 Projektende (2026-11-28)

Nutzer 2026-11-28: *"Wir beenden das projekt nun."* Die Linie wird nicht weiter verfolgt; die Datei bleibt als Protokoll liegen. Stand beim Abbruch: Phase 1 lief, Arm C (Kontrolle, reines Rezept) bei Update 4549 von 4874 angehalten, Checkpoints bis `ppo_u04549.pth` in `artifacts/closeout/C/`. Die Arme L, T, D, S und O sind nie gestartet, gegen Tessa wurde aus dieser Kette nichts gemessen. Gebaut, aber nie gelaufen: `BatchEnv.drafting_overflow` (Arm G, kompiliert per `cargo check`, nicht im Wheel), Stil-Eingabe (`tools/ppo/add_style_inputs.py`, `--a-style`), Potentiale in den Geschwister-Logs.
