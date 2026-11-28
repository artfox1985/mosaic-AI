<!-- STATUS: UEBERHOLT | Frage: Macht (T) ein kleiner Anteil Tessa-Partien im PPO-Pool oder (G) ein auf Ueberlauf-Stellungen gezielter Rollout-Lehrer das suchfreie Netz staerker als reines PPO bei gleicher Wanduhr? | Beleg: nie gelaufen; Arme T und G gehen unveraendert als Arme T und G in `PREREG_entity_closeout_arms.md` auf (2026-11-28, gemeinsames Protokoll gegen Tessa statt gegen den Kontrollarm direkt). -->
# Tessa im Pool (T) und gezielter Rollout-Lehrer (G)

## par.1 Frage

Nach der P3-Diagnose 2 (`PREREG_ppo_entity_training.md` par.9.13) liegt das suchfreie Netz
(K2 u3874) gegen Tessa @400 noch rund -7,8 Punkte je Partie zurueck (50 Paare, beschreibend). Das
Tiling ist eingeholt; der Rest sitzt in der Strafleiste (+7,8 Strafpunkte, aus Ueberlaeufen und
direkten Nahmen) und in den Wertungsplatten (rund -5, weniger volle Spalten). Zwei Wege, beide
ohne Suche zur Spielzeit (Nutzer 2026-11-28: "ich wuerd beides machen"):

- **T:** ein kleiner Anteil der PPO-Partien je Update gegen Tessa, damit der Lerner dort Signal
  bekommt, wo er gegen sie verliert.
- **G:** der Rollout-Lehrer aus `PREREG_coupled_sibling_rollouts.md` nur an Stellungen mit
  Ueberlaufgefahr statt an zufaelligen.

## par.2 Grundlage (geprueft 2026-11-28)

- **T, warum jetzt:** P4 (Tessa im Pool) wurde 2026-11-24 nicht gestartet: 1 Sieg von 51 je Update
  im Rauchlauf, damals unter Sieg/Niederlage-Belohnung fast kein Signal, und 241,3 / 315,3 s je
  Update (`PREREG_ppo_entity_training.md` Z. 415-427, par.9.11). Seitdem gilt die Margin-Belohnung
  (`models/ppo_entity.recipe.json`, `reward: margin`), die auch bei einer Niederlage nach
  Punkteabstand abstuft, und der Abstand ist von rund -20 auf rund -8 Punkte geschrumpft. Der Bau
  liegt in `ppo_train.py` (`--tessa-games`, Z. 108-113, eigene BatchEnv mit `load_tessa`).
  Ob `--tessa-games` mit `--reward margin` schon einmal gelaufen ist, ist `[UNGEPRUEFT]`.
- **G, warum gezielt:** R2 (`PREREG_coupled_sibling_rollouts.md` par.8.5, je 2.000 Partien) zeigt
  als klarsten Effekt des Lehrers weniger Strafpunkte: -0,85 (SE 0,20) gegen K1 und -0,68 (SE
  0,20) gegen K2, also genau den groessten Posten gegen Tessa. Getragen hat die Stufe nicht, weil
  die Zeit (Faktor 2,66) in reinem PPO mindestens gleich viel bringt; gelehrt wurde an zufaelligen
  0,25 % der Lern-Entscheide, davon wurden 13,5 % Lehr-Zeilen.
- **Lernrate:** konstant 2e-5 (`ppo_train.py:67`, Default, nicht im Rezept). Nicht Teil dieser
  Prereg; ein Abklingen ist ein eigener Knopf, falls das Fortschrittsmatch flach ist.

## par.3 Arme und Ablauf

- **Startstand:** der Endstand des Weitertrainings `ppo_k2_cont/ppo_u04374.pth`, wenn das
  Fortschrittsmatch u4374 gegen u3874 nicht unter -2 SE liegt; sonst u3874. Rezept
  `models/ppo_entity.recipe.json`, Seed 1.
- **Arm T:** `--tessa-games 26` (rund 5 % von 512), sonst Rezept. Die Dosis ist gesetzt, nicht
  getunt; nach dem Rauchlauf (par.4) darf sie HIER vor dem Lauf geaendert werden, wenn die Kosten
  je Update das Budget sprengen.
- **Arm G:** Rollout-Lehrer wie R2 (K 8, Top-3, Gewicht 1,0, Wert-Zeilen an), aber geparkt werden
  nur Drafting-Stellungen, an denen der argmax-Zug der Policy einen Ueberlauf erzeugt (mehr Steine,
  als die Zielreihe Platz hat, oder direkt auf die Strafleiste). Wahrscheinlichkeit p innerhalb
  dieser Menge nach dem Rauchlauf so gesetzt, dass rund 100 Stellungen je Update geparkt werden
  (R2: rund 113 je Update), damit die Kosten je Update etwa wie R2 bleiben.
- **Kontrollarm C:** reines PPO ab demselben Startstand, so lange wie der laengere der beiden Arme
  in Wanduhr. Verglichen wird jeder Arm mit dem C-Checkpoint gleicher Wanduhr: Updatezahl =
  Wanduhr Arm / Wanduhr je C-Update (aus dem C-Manifest), abgerundet auf volle 25 (Checkpoints alle
  25). Ein C-Lauf bedient damit beide Arme.
- **Laenge:** je Arm rund 6 h Wanduhr, als feste Updatezahl aus dem Rauchlauf festgelegt und hier
  eingetragen, bevor der Arm startet.
- **Messung:** jeder Arm gegen seinen C-Checkpoint ohne Suche, 1.000 Paare, Blockgroesse 5, Logs,
  sechs Standard-Kennzahlen, Arena-Seed vor dem Lauf gegrept. Danach der staerkste Stand in der
  P3-Diagnose gegen Tessa (Format `PREREG_ppo_entity_training.md` par.9.12).

## par.4 Bau und Abnahme vor dem Lauf

- **T:** Rauchlauf 2 Updates mit `--tessa-games 26` und dem Rezept: Tessa-Partien enden ohne
  Abbruch, Margin-Belohnung fuer Tessa-Partien gesetzt (Manifest `vs_pool.tessa`), Wanduhr je
  Update gemessen.
- **G:** Ueberlauf-Pruefung je Kandidat. Ein Weg ohne Engine-Aenderung ist nicht bekannt:
  `batch_env.rs` und `batch_env_api.py` haben keine Ueberlauf-Hilfe (Grep 2026-11-28). Vor dem Bau
  gezielt suchen; eine Engine-Hilfsfunktion braucht Build, Tests und die Anker-Drift-Pruefung
  (CLAUDE.md). Abnahme: an 200 Stellungen stimmt die Vorhersage "Ueberlauf ja/nein" mit dem Zug in
  einem Klon ueberein (Strafleiste vorher/nachher). Rauchlauf 2 Updates: geparkte Stellungen je
  Update, Anteil Lehr-Zeilen, Wanduhr.
- Builds und Rauchlaeufe nur, wenn kein Messlauf laeuft.

## par.5 Leseregeln (vor den Ergebnissen festgelegt)

Je Arm, Staerke in Punkten je Partie (eigene minus fremde Punkte), Block-SE:

- gegen C bei gleicher Wanduhr ueber +2 SE = der Arm traegt; er geht ins Rezept (T: die Dosis,
  G: der Lehrer mit dem Filter).
- zwischen -2 und +2 SE = kein Gewinn; nicht ins Rezept.
- unter -2 SE = schadet.
- Tragen beide, geht der staerkere ins Rezept; ob beide zusammen laufen, ist ein eigener Arm.
- Beschreibend: Strafpunkte, Ueberlaeufe, volle Spalten, Reihenauslastung (Reihen 5/6) gegen C;
  bei T zusaetzlich Siege und Punkte gegen Tessa je Update aus dem Manifest.

## par.6 Kosten (`[HERGELEITET]`, nicht gemessen)

- T: P4-Rauchlauf mit 51 Tessa-Partien 241-315 s je Update; Engpass laut P4 Tessas Suche auf der
  CPU. Mit 26 Partien vermutlich weniger, aber nicht halb so viel, wenn die Schrittlatenz
  dominiert. In 6 h also grob 70-130 Updates.
- G: wie R2 rund 115 s je Update, wenn rund 100 Stellungen geparkt werden; in 6 h rund 190 Updates.
- C: 43 s je Update (gemessen in K1, `PREREG_coupled_sibling_rollouts.md` par.8.5); 6 h rund 500
  Updates.
- Gesamt rund 18 h plus Messungen, sequenziell (exklusiv).

## par.7 Offene Nutzer-Entscheide

- Reihenfolge T vor G oder umgekehrt; Vorschlag T zuerst (kein Engine-Bau, Bau liegt vor).

## par.8 Ergebnisse

(noch keine)

## par.9 Ueberholt (2026-11-28)

Nutzer: alle offenen Punkte unter einem Protokoll abarbeiten und danach die Linie schliessen. T und G
laufen als Arme von `PREREG_entity_closeout_arms.md`; dort wird jeder Arm gegen Tessa gemessen und
gepaart mit dem Kontrollarm verglichen, nicht Arm gegen Kontrollarm direkt.
