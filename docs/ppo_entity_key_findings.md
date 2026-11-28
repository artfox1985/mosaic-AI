# PPO auf dem Entity-Netz: Kernbefunde und abgebrochene Schritte

Stand 2026-11-28, Projektende. Diese Datei ist die Startmitgift fuer ein neues Projekt, in dem das
Entity-Netz mit PPO die Elo-Basis 1000 sein soll. Jede Zahl nennt ihre Quelle (Prereg und Absatz);
Lesestellen sind `evaluations/PREREG_*.md`. Was hergeleitet und nicht gemessen ist, steht als
`[HERLEITUNG]` dabei.

Kurzbegriffe, einmal erklaert:

- **Tessa**: der letzte Champion der alten Linie (`v35-b16`), ein AlphaZero-Netz MIT Suche, 400
  Simulationen je Zug (`@400`).
- **Entity-Netz**: Netz mit Attention ueber die 36 Brettzellen statt Faltungen.
- **ohne Suche / argmax**: das Netz waehlt direkt seinen wahrscheinlichsten Zug, ein Netzaufruf je Zug.
- **uNNNN**: PPO-Schnappschuss nach NNNN Updates (ein Update = 512 Partien).
- **SE**: Standardfehler auf Block-Ebene (Bloecke zu 5 Paaren). "> 2 SE" heisst hier "belegt".

---

## 1. Ausgangslage fuer das neue Projekt

Das neue Projekt startet **von null**: kein Startnetz, keine Checkpoints, keine Korpora aus diesem
Projekt (Nutzer 2026-11-28). Mitgenommen werden nur Befunde, kein Gewicht. Die Elo-Basis 1000 ist
das Entity-Netz mit PPO, wie es dort neu trainiert wird.

**Wichtigster Vorbehalt dazu:** in diesem Projekt ist PPO NIE von null gestartet. Jeder Lauf begann
mit `entity-g1`, einem Netz, das vorher ueberwacht auf Tessa-Partien angelernt war (2.2). Alle
Zahlen in Abschnitt 2 gelten fuer diesen Start. Ob PPO von null dasselbe Niveau erreicht, und in
welcher Zeit, ist ungemessen. Insbesondere die Lernrate (konstant 2e-5) und der KL-Anker sind auf
den Feinschliff eines angelernten Netzes zugeschnitten, nicht auf einen Kaltstart `[HERLEITUNG]`.

Das Rezept des Endstands als Ausgangspunkt (`models/ppo_entity.recipe.json`, ohne das Startnetz):
512 Partien je Update, Belohnung Margin mit beta 1,0 (eigene minus Gegnerpunkte), Potential aus
Platten, faelliger Strafe und Huelle 0,25, KL-Anker nach 25 Updates auf 0, Temperatur 0,4 im
Drafting und 1,0 im Tiling, GAE-lambda 0,95, Selbstspiel-Anteil 0,5.

Zur Groessenordnung (alte Leiter, Anker Heuristik @150 = 1000): u3349 ohne Suche gewann gegen die
Heuristik @150 94 von 100 Partien, +33,3 Punkte je Partie, `[HERLEITUNG]` rund 1.480 Elo
(Spanne rund 1.370-1.770; `PREREG_critic_excursions.md` par.3a). Tessa steht dort bei 1.660
(`evaluations/STATUS.md` Abschnitt 2). Die Heuristik taugt also auch im neuen Projekt als frueher,
fremder Messpunkt, solange das Netz noch schwach ist.

---

## 2. Kernbefunde

### 2.1 Infrastruktur: der GPU-Pfad lohnt sich

- `BatchEnv` (Rust, alle Phasen ueber Aktions-IDs) ist paritaetisch zur Engine: 14.598
  Zustandsvergleiche ohne Abweichung, 14.498 Legalitaetsmasken ohne Abweichung (100 Partien,
  par.9.1).
- Durchsatz ohne Suche, Netz auf cuda: 143.628 Partien je Stunde; mit Suche @400 rund 146 Partien
  je Stunde, `[HERLEITUNG]` Faktor rund 1.000 (par.9.1).
- 512 statt 256 Partien je Update: gleiche Staerke bei gleicher Partienzahl (Block-z +1,34), aber
  22 % weniger Wanduhr, weil der Netzaufruf groessere Stapel bekommt (par.9.3).

### 2.2 Wie das alte Startnetz entstand (im neuen Projekt entfaellt das)

- Hier war das Startnetz `entity-g1` Epoche 12, ueberwacht auf Tessa-Partien angelernt (Fenster
  plus 4.000 Tessa-Partien @400). Ohne Suche spielte Epoche 12 klar besser als der Brier-beste
  Checkpoint (`_brierbest` 891:1.109; par.2a). Lehre, die auch ohne Startnetz gilt: die beste
  Validierungszahl ist ohne Suche nicht der beste Spieler.
- Was das Anlernen vermutlich mitgab `[HERLEITUNG]`: Drafting-Grundwissen und einen Tessa-Stil.
  Was es nicht gab: Tiling-Ziele (2.4) und Stilvielfalt (2.9). Von null fehlt das erste, das zweite
  bleibt ein Problem.
- Das Entity-Netz schlug ueberwacht trainiert @400 ein gleich grosses 2D-Netz (474:326 Partien,
  Block-z +6,05; `PREREG_entity_attention_architecture.md` par.11).

### 2.3 PPO lernt schnell und ohne Zusammenbruch

- P1: nach 300 Updates gegen das Startnetz 85,6 % Siege, +22,9 Punkte je Partie (par.9.2).
- P2: bis u949 steigend, gegen den P1-Endstand 71,1 %, +12,6 Punkte; der Zuwachs je 51.200
  Partien faellt von rund +3 auf 0 (par.9.5).
- Entropie faellt von 0,575 auf rund 0,41 und bleibt stehen, der Waechter bei 0,30 hat nie
  angeschlagen (par.9.2, par.9.5).
- **Der KL-Anker loest sich voellig:** KL zum Startnetz rund 2,1 nats je Entscheidung nach 300
  Updates (par.9.2), rund 4,8 im Weitertraining um u4210-4239 (`PREREG_base_and_specialist.md`
  par.2). PPO ueberschreibt die Tessa-Nachahmung.

### 2.4 Tiling ueber die Policy funktioniert

- Das Startnetz hatte fuer Tiling-Zuege nie ein Ziel. PPO lernt das Tiling trotzdem in Richtung des
  netzlosen Loesers: Uebereinstimmung 42,8 % (Startnetz) auf 67,6 % (u299) (par.9.4).
- Ab u549 schlaegt das gelernte Tiling den Loeser: u949 holt in Runde 4-5 +2,90 Punkte je Partie
  mehr (95-%-Intervall rund +2,5 bis +3,3), bei sinkender Uebereinstimmung (61,4 %) (par.9.5).
- Gegen Tessa ist das Tiling eingeholt: Runde 2-5 von rund -8,7 (u949, par.9.6) auf +1,2 (u3874,
  par.9.13).

### 2.5 Belohnung: Punkte und Margin statt Sieg

- Mit Sieg-Belohnung war der Wertkopf die Schwachstelle (Punktekopf in Runde 5 Korrelation 0,59;
  par.9.8).
- Belohnung eigene Punkte ungeklemmt plus Potential: der Kritiker erklaert 0,90-0,96 der Varianz
  der Returns (par.9.8 bis 9.10).
- Potential-Arme im Rauchtest (40 Updates, 200 Paare, nicht signifikant): "Strafe sofort + Huelle
  0,25" am besten (+1,48 Punkte), die **Rundenprojektion der Engine schadet** (-4,46 Punkte, 4,4
  SE, hoechste Strafleiste) (par.9.8). Achtung: das ist ein Vergleich innerhalb der eigenen
  Familie, keine Staerke-Aussage gegen Tessa.
- P5-Langlauf mit Punkte-Belohnung: u1749 gegen u949 +6,25 Punkte (13 SE) (par.9.9); P5b danach
  nur noch +2,01, Zuwachs in der ersten Haelfte (par.9.10).
- **Margin-Belohnung (eigene minus Gegnerpunkte) traegt:** u3349 gegen u2549 +4,16 Punkte (8 SE)
  (`PREREG_disagreement_search_teacher.md` par.8.3). Seitdem im Rezept.

### 2.6 Der Kritiker kann Folgestellungen nicht ordnen

Das ist der wichtigste offene Befund der Linie.

- 1-Zug-Vorausschau ueber den Wertkopf schadet, auch unter den Top-3 der Policy: 34,1 % Siege,
  -10,5 Punkte (par.9.7).
- Ausfluege (Zufallszuege mit Spur-Schnitt) machen den Kritiker messbar besser (Probe -16,9 statt
  -19,3, 3,1 SE), kosten aber Staerke: -1,07 Punkte (z -2,1) (`PREREG_critic_excursions.md`
  par.8.2).
- Offline-Nachtraining auf Geschwister-Rollouts: kein Lernen auf zurueckgehaltenen Stellungen,
  Rangkorrelation tau Basis 0,130, danach 0,095 (Regression) bzw. 0,079 (Paar-Verlust)
  (`PREREG_critic_pairwise_offline.md` par.7).
- Ursache laut Messung: aus derselben Stellung streut das Ergebnis ueber 8 Welten um 12,7 Punkte,
  der Abstand bester zu zweitbester Kandidat liegt im Median bei 4,5 Punkten (n 6.073 Stellungen;
  `PREREG_entity_search_hybrid.md` par.2).

### 2.7 Lehrer und Rollouts: das Signal ist echt, aber teuer oder selbstbezogen

- Gekoppelte Geschwister-Rollouts als Lehrer im Training: gegen gleiche Updates +1,53 Punkte
  (SE 0,46), gegen gleiche Wanduhr -0,86 (SE 0,52), Zeitfaktor 2,66. Lohnt nicht
  (`PREREG_coupled_sibling_rollouts.md` par.8.5).
- Rollouts zur Spielzeit: gegen das eigene Netz +41 Punkte (n 20), gegen Tessa kein Gewinn
  (-8,2 statt -7,8 Punkte, 80 Partien) (`PREREG_play_time_rollouts.md` par.8.2/8.3). Der Gewinn ist
  Ausnutzung des eigenen Gegnermodells.

### 2.8 Der Rest-Rueckstand auf Tessa

Stand u3874 ohne Suche gegen Tessa @400 (50 Paare, par.9.13):

| Posten | Netz minus Tessa |
| --- | --- |
| Strafpunkte | +7,8 (Ueberlaeufe +3,2 Ereignisse je Partie) |
| Wertungsplatten | -5,0 (weniger volle Spalten, -0,75) |
| Tiling Runde 2-5 | +1,2 (eingeholt) |

Muster dahinter: Tessa nimmt mehr Steine in die langen Musterreihen 5 und 6 (7,0 und 5,0 je Partie
gegen 4,8 und 3,2), das Netz mehr in die kurzen Reihen 2 und 3. u4374 entfernt sich davon weiter
(par.9.14).

### 2.9 Die Grundlehre: Selbstvergleich misst die Familie

Fast jeder Fortschritt war gegen eigene Vorstaende gemessen. Gegen Tessa blieb der Abstand trotz
gut +40 Punkten Selbstfortschritt bestehen. Die Rollouts zur Spielzeit (+41 gegen sich selbst, 0
gegen Tessa) sind der schaerfste Beleg. Nutzer-Satz dazu: *"wir lernen das eigene netz zu besiegen
aber nicht unbedingt spielverstaendnis um sich auf andere Spielweisen anzupassen"*
(`PREREG_base_and_specialist.md` par.1).

Fuer ein neues Projekt heisst das: von Anfang an einen festen, fremden Gegner als Messlatte
mitfuehren (Heuristik-Anker, Tessa) und Rezept-Entscheide nur gegen ihn treffen.

---

## 3. Abgebrochene Schritte, die vielversprechend waren

Keiner davon ist gemessen. Die Reihenfolge entspricht ungefaehr meiner Einschaetzung des Nutzens
`[HERLEITUNG]`.

### 3.1 Entity-Netz IN der Suche, mit Gewinn-Kopf (`PREREG_entity_search_hybrid.md`)

- Idee: das PPO-Netz als Prior und Blattwert in die MCTS. Der vorhandene WDL-Kopf wird zweiter
  Kritiker auf das Partie-Ergebnis (kein neuer Kopf), die Belohnung bleibt am Punkte-Kritiker.
- Befund dazu: im PPO-Modus bekommt der WDL-Kopf **keinen** Verlust, waehrend die Suche genau ihn
  liest (par.2). Ein PPO-Netz ohne mittrainierten WDL-Kopf in die Suche zu stecken, waere also
  mit verstimmtem Blattwert.
- Ziel des WDL-Kopfs: lambda-Ertrag mit dem Ergebnis als einziger Belohnung und eigenem
  Bootstrap, lambda 0,95. `[HERLEITUNG]` 0,95^18,8 = 0,38 eine Runde weiter, also ein weicher
  Horizont von gut einer Runde (par.4, A1).
- Plan: A1 mittrainieren, A2 ONNX-Export und Ladeprobe, A3 @400 gegen Tessa @400 mit Kontrollarm
  ohne A1, A4 Potential-Gewichte gegen den Wurzelwert der Suche regressieren.

### 3.2 Potential-Gewichte je Runde (`PREREG_entity_search_hybrid.md` par.6.1)

- Offline beantwortet: je Runde angepasste Gewichte sagen die Rest-Margin besser voraus, -6,6 %
  MSE mit den Rezept-Termen, -19,5 % mit der Rundenprojektion (n 75.127 Entscheide aus 400 Partien).
  Der Gewinn sitzt in den spaeten Runden.
- Gebaut, nie gelaufen: `ppo_train.py --potential-round-weights` (Arm W, nur die Variante mit
  Rundenprojektion, Nutzer-Wahl).
- Vorbehalt: das ist Varianzsenkung, keine Staerke. Die Rundenprojektion verlor als Potential im
  Rauchtest, aber nur gegen die eigene Familie (2.5).

### 3.3 Basis plus Spezialist (`PREREG_base_and_specialist.md`)

- Idee: eine stilunabhaengige Basis (Punkte machen, Gegner stoeren), darauf Spezialisten, die die
  Basis nicht ueberschreiben (eingefrorener Rumpf oder dauerhafter KL-Anker). Antwort auf 2.3
  (Anker loest sich) und 2.9 (Familie).
- Stufe 0 vorregistriert, nie gelaufen: Panel aus vier Netzen, Tessa, HV4, HV3; additives Modell
  Punkte = mu + s_X - d_Y, s = Punkte machen, d = Gegner druecken, Reste als Stil-Abhaengigkeit.
  Auswertung gebaut: `tools/probes/panel_skill_decomposition.py`.

### 3.4 Die Abschluss-Arme (`PREREG_entity_closeout_arms.md` par.4)

Alle ab u4374, gleiche Wanduhr, Messung gegen Tessa mit Kontrollarm C. C lief bis u4549 und wurde
abgebrochen; kein Arm ist gemessen.

| Arm | Knopf | Begruendung | Stand |
| --- | --- | --- | --- |
| **L** kuerzerer Horizont | GAE-lambda 0,8 statt 0,95 | das Potential liefert die Zugwirkung dicht, das Rauschen sitzt in der Zukunft (2.6) | kein Bau noetig |
| **D** abklingende Lernrate | cosinus 2e-5 auf 2e-6 | lr ist konstant, die Kurve flacht ab (par.9.14) | gebaut, Rauchlauf ok |
| **S** Stil-Gegner | Gegner waehlt bei knappen Zuegen nach festem Reihenvorzug je Partie | Vielfalt im Pool, gegen 2.9 | gebaut, Rauchlauf ok |
| **O** Lernen auf Gegnerzuegen | Pool-Zuege gehen ins Update, mit Verhaltens-logp | rund 23.000 Entscheide je Update werden verworfen | gebaut, Rauchlauf ok, ohne echte V-trace-Korrektur |
| **T** Tessa im Pool | 26 von 512 Partien gegen Tessa | direkter fremder Gegner | kein Bau, Rauchlauf 186,6 s je Update |
| **G** gezielter Lehrer | Rollout-Lehrer nur an Ueberlauf-Stellungen | Strafleiste ist der groesste Posten (2.8) | gebaut (`BatchEnv.drafting_overflow`), nie im Wheel |
| **B** Stil-Eingabe | beta und Huellengewicht je Partie als zwei Eingabespalten | ein Netz lernt die Stil-Familie, Spezialist = feste Einstellung | gebaut, nie gelaufen |

Dazu der **Potential-Gegentest** (1e): ordnet die Potential-Differenz allein die Top-3 so gut wie
der Kritiker (tau 0,130)? Die Logfelder dafuer sind gebaut.

### 3.5 Kleinere offene Punkte

- WDL-Kopf-Verstimmung auf u4374 nie gemessen (Brier und Kalibrierung; `PREREG_entity_search_hybrid.md`
  par.4).
- Ob der KL-Anker beim Fortsetzen das urspruengliche Startnetz oder den fortgesetzten Stand meint:
  `[UNGEPRUEFT]` (`PREREG_base_and_specialist.md` par.2).
- Wertungsplatten: das Netz verschenkt Mehrfarbige Felder und Runde-1-Punkte gegenueber dem Loeser
  (par.9.5). Gegen Tessa fehlen rund 5 Plattenpunkte.

---

## 4. Was ich in einem neuen Projekt anders machen wuerde `[HERLEITUNG]`

0. **Kaltstart frueh pruefen:** ein kurzer Lauf von null gegen die Heuristik @150 zeigt, ob PPO
   ueberhaupt ohne Anlernen anspringt; Lernrate und Entropie-Waechter dafuer neu waehlen, nicht
   aus diesem Rezept uebernehmen.
1. **Fremde Messlatte ab Tag 1:** jede Rezeptentscheidung gegen einen festen fremden Gegner,
   nie nur gegen den eigenen Vorstand.
2. **WDL-Kopf von Anfang an mittrainieren**, falls die Suche je wiederkommen soll.
3. **Pool mit fremden Stilen** (Heuristiken, Tessa, Stil-Gegner) statt nur eigener Schnappschuesse.
4. **Den Anker nicht loslassen** oder die Basis bewusst einfrieren, wenn Spezialisierung gewollt ist.
5. **Weniger, dafuer gegen den fremden Gegner gemessene Arme** statt vieler Selbstvergleiche: das
   alte Projekt hatte am Ende 150 Preregs.
