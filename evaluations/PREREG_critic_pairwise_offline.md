<!-- STATUS: ENTSCHIEDEN | Frage: Lernt der Kritiker des Entity-Netzes aus Geschwister-Rollouts, Folgestellungen zu ORDNEN, und hilft dabei ein Paar-Verlust ueber reine Regression hinaus? | Beleg: Kein Lernen (par.7): auf zurueckgehaltenen Stellungen sinkt tau mit Regression um 0,035 (SE 0,015) und mit Paar-Verlust um 0,051 (SE 0,015) gegen die Basis 0,130; kein Trainingsarm. -->
# Kritiker: Paar-Verlust auf Geschwister-Daten, offline

## par.1 Frage

Nutzer 2026-11-28 auf die Frage, ob sich ein besserer Kritiker lohnt: *"wir brauchen keine
bremsen"*, danach *"ja, mitschreiben einbauen"* und, nach M2 der Rollouts zur Spielzeit,
*"Erst Kritiker-Pruefung"*. Der Kritiker ordnet die Top-3 einer Stellung kaum besser als Zufall
(Kendall-tau 0,065, SE 0,015, `PREREG_coupled_sibling_rollouts.md` par.8.3, Einheit je Stellung).
Ein Kritiker, der ordnen kann, waere die Voraussetzung fuer jede Vorausschau ohne Rollouts
(die Wertkopf-Probe kostete rund -18 bis -19 Punkte, `PREREG_critic_excursions.md` par.1).

Frage: Steigt die Ordnungsguete des Kritikers auf zurueckgehaltenen Stellungen, wenn er auf
Geschwister-Rollouts nachtrainiert wird, und bringt ein Paar-Verlust dabei mehr als die
Regression auf die Rollout-Mittel allein? Offline, BEVOR ein Trainingsarm gebaut wird.

## par.2 Daten (geprueft 2026-11-28)

Geschwister-Logs aus `PREREG_play_time_rollouts.md` par.3, alle mit u4374 (`ppo_k2_cont/ppo_u04374.pth`)
erzeugt, K = 8 Welten je Kandidat, Top-3 der Policy; Folgestellung je Kandidat aus Welt 0:

| Datei | Kandidaten | Stellungen | Partien gegen |
| --- | --- | --- | --- |
| `accept_a_siblings.npz` (Rauchlauf) | 4.368 | 1.596 | das eigene Netz |
| `m2_siblings_seed20266604.npz` | 16.927 | 6.118 | Tessa |
| `m2_siblings_seed20266605.npz` | 8.408 | 3.036 | Tessa |

Die Rollouts selbst spielen in allen drei beide Seiten mit u4374 argmax.

- **Ziel je Kandidat:** Mittel ueber die K Welten von (eigene minus fremde UNGEKLEMMTE Endpunkte),
  Sicht des Ziehenden an der Wurzel, Einheit Punkte. Die geklemmte Margin (`margin`) weicht in
  rund 20 % der Welten ab (Seed 20266605); der Kritiker sagt ungeklemmte Punkte voraus
  (`ppo_train.py:739-742`), darum das ungeklemmte Ziel.
- **Vorhersage je Kandidat:** Punkte-Kopf minus Gegner-Kopf der Folgestellung (wie
  `nosearch_match.lookahead_value`, kind margin, beta 1), mal 100, Vorzeichen gedreht, wenn in
  der Folgestellung der Gegner zieht (`same_mover` falsch).
- **Ausgeschlossen:** Kandidaten mit Partieende (`done`), danach Stellungen mit weniger als zwei
  Kandidaten.
- **Aufteilung:** Test = `m2_siblings_seed20266605.npz` (eigene Partien, eigener Seed, nicht
  mit dem Training verkettet). Training = die beiden anderen Dateien.

## par.3 Arme

Alle ab u4374, alle Parameter, Adam lr 2e-5 (PPO-Lernrate, `ppo_train.py:67`), Minibatch 256
Stellungen, 3 Epochen ueber die Trainings-Stellungen, Seed 20266606, gleiche Reihenfolge der
Minibatches in allen Armen.

- **B (Basis):** u4374 unveraendert.
- **M (Regression, Kontrolle):** Punkte-Kopf auf die mittleren eigenen Endpunkte des in der
  Folgestellung Ziehenden mal 0,01, Gegner-Kopf auf die des anderen, Verlust wie im PPO
  (`pm.scalar_value_loss`). Das entspricht den Wert-Zeilen des R2-Lehrers
  (`PREREG_coupled_sibling_rollouts.md` par.3 R2 (b)).
- **P (Regression plus Paar-Verlust):** wie M, plus je Paar (i, j) einer Stellung die
  binaere Kreuzentropie zwischen sigma((v_i - v_j) / T) und dem weichen Ziel
  sigma((y_i - y_j) / T), T = 5 Punkte, Gewicht 1,0 je Stellung (gemittelt ueber ihre Paare).

## par.4 Messgroessen (Test-Stellungen)

1. **Kendall-tau** zwischen Vorhersage und Rollout-Mittel je Stellung, Mittel und SE ueber die
   Stellungen; gepaarte Differenzen P - B, M - B, P - M mit SE ueber die Stellungen.
2. **Top-1-Treffer:** Anteil der Stellungen, in denen der beste Kandidat des Kritikers der beste
   des Rollout-Mittels ist.
3. **Rauschdecke:** tau zwischen dem Mittel der Welten 0-3 und dem der Welten 4-7 (Halbierung),
   als Mass, wie gut eine Ordnung aus K = 8 Welten ueberhaupt reproduzierbar ist.
4. **Beschreibend:** mittlerer absoluter Fehler der Vorhersage gegen das Rollout-Mittel (Punkte),
   je Arm; Policy-Abstand (mittlere KL der Policy auf den Test-Wurzeln ist NICHT loggbar, die
   Wurzeln liegen nicht im Log; entfaellt).

## par.5 Leseregeln (vor dem Lauf festgelegt)

- **P traegt:** tau(P) - tau(B) > 2 SE UND tau(P) - tau(M) > 2 SE. Dann ist ein Trainingsarm mit
  Paar-Verlust auf Geschwister-Rollouts eine eigene Vorregistrierung wert.
- **Regression reicht:** tau(M) - tau(B) > 2 SE und P - M innerhalb +-2 SE. Dann traegt das
  Wert-Ziel aus Rollouts, der Paar-Verlust nicht; R2 (b) hatte dieses Ziel schon (ohne Nutzen
  im Training, par.8.5 dort).
- **Kein Lernen:** weder P noch M > B + 2 SE. Dann laesst sich aus diesen Daten keine Ordnung
  lernen; die Rauschdecke sagt, ob es an K = 8 liegt.
- Der Unterschied Test (gegen Tessa) gegen Training (zum Teil gegen das eigene Netz) wird
  hingenommen; die Folgestellungen stammen in allen Dateien aus Rollouts mit u4374.

## par.6 Kosten (`[HERGELEITET]`)

Rund 21.000 Trainings-Kandidaten, 3 Epochen, zwei Arme: Minuten auf der GPU.

## par.7 Ergebnisse (2026-11-28)

Lauf `tools/probes/critic_pairwise_offline_probe.py` mit den Vorgaben aus par.3, Artefakt
`evaluations/artifacts/critic_pairwise_offline/result.json`. Nach den Ausschluessen: Training
7.660 Stellungen (21.178 Kandidaten), Test 3.011 Stellungen (8.350 Kandidaten). Einheit tau: je
Stellung, Mittel und SE ueber die Test-Stellungen (n 2.883 mit definiertem tau in allen Armen).

| Arm | Test-tau | Top-1-Treffer | MAE (Punkte) | Trainings-tau |
| --- | --- | --- | --- | --- |
| B (Basis u4374) | 0,130 (SE 0,014) | 43,0 % | 13,30 | 0,126 |
| M (Regression) | 0,095 (SE 0,014) | 42,8 % | 12,18 | 0,129 |
| P (Regression plus Paar-Verlust) | 0,079 (SE 0,014) | 41,4 % | 12,79 | 0,192 |

Gepaart ueber die Test-Stellungen: M - B -0,035 (SE 0,015), P - B -0,051 (SE 0,015),
P - M -0,017 (SE 0,011). Rauschdecke (Welten 0-3 gegen 4-7, n 2.849): tau 0,377 (SE 0,014).

**Lesart nach par.5: Kein Lernen.** Weder P noch M liegen ueber B + 2 SE; beide liegen sogar
darunter (M -2,4 SE, P -3,5 SE). Kein Trainingsarm mit Paar-Verlust.

**Beschreibend:** P lernt die Ordnung der TRAININGS-Stellungen (tau 0,126 -> 0,192), auf dem
Test sinkt sie; M senkt den absoluten Fehler (MAE -1,1 Punkte) und verschlechtert dabei die
Ordnung. Das Gelernte uebertraegt sich nicht auf Stellungen aus anderen Partien. Die Rauschdecke
von 0,377 liegt deutlich ueber der Basis: die Rollout-Ordnung ist bei K = 8 reproduzierbar, es
fehlt nicht am Rauschen des Ziels allein. Die Basis von 0,130 liegt ueber R1 (0,065,
`PREREG_coupled_sibling_rollouts.md` par.8.3); anderes Netz (u4374 statt u3349) und Folgestellung
aus Welt 0 statt aus der echten Partie, also nicht vergleichbar.

**Grenzen (nicht gemessen):** kleine Datenmenge (7.660 Stellungen aus rund 100 Partien), eine
Lernrate, drei Epochen. Ein Kritiker, der auf weit mehr Geschwister-Daten lernt, ist damit nicht
ausgeschlossen, aber diese Pruefung gibt keinen Anlass, ihn zu bauen.

**Laufzeit:** 41,3 s Wanduhr (cpu 41,2 s, 6 Threads, Netz cuda); `laufzeit` im Artefakt.
