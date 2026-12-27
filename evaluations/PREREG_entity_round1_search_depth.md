<!-- STATUS: ENTSCHIEDEN | Frage: Macht eine 16-fach tiefere Suche in Runde 1 bei g4-b01 mehr Reihen fertig, und gewinnt sie damit Punkte? | Beleg: JA, beides (par.7): +0,48 fertige Musterreihen in Runde 1 (z +16,6) und +3,78 Punkte je Partie (z +6,1, 80 Bloecke, 800 Partien), beide Seeds einzeln ueber z +4. Rund die Haelfte des Gewinns faellt erst in Runde 2 und 3 an. Der Wertkopf erkennt den besseren Aufbau: +2,52 vorhergesagt gegen +2,77 tatsaechlich (par.9). -->
<!-- OFFEN: keine -->
# Tiefere Suche in Runde 1: ist die punktarme Eroeffnung ein Suchfehler?

## par.1 Anlass

`PREREG_entity_g4_experiment_plan.md` par.12c: g4-b01 legt in Runde 1 2,2 bis 2,3 Steine und steht nach Runde 3 bei 20,8 bis 22,2 Punkten
(1.600 Arena-Bretter), Claude bei 3,5 Steinen und 34,9 Punkten (10 Bretter, 5 Seeds). Das sind Zusammenhaenge. Nutzer 2026-12-24 zum Vorschlag,
das fuer g5 vorzumerken: *"warum erst g5?"*, danach *"Ja, jetzt"*. Die Antwort soll vor der g5-Erzeugung vorliegen.

## par.2 Aufbau

Gepaarte Arena, **dasselbe Netz auf beiden Seiten**, einziger Unterschied die Sims in Runde 1:
- **A (`deepR1`):** `round_net_sims` [6400, 400, 400, 400]. **B (`uniform`):** [400, 400, 400, 400].
- Sonst die Arena-Spec von g4-b01 (Form S ohne ST). Specs: `evaluations/artifacts/r1_depth_specs/{deep_r1,uniform}.spec.json`, erzeugt aus
  `models/g4-b01s1.spec.json`.
- **Abweichung von der Arena-Form:** `node_kind_net_sims` (565/64/96/200/400) und `round_net_sims` schliessen sich aus
  (`engine/src/net_mcts/search_config.rs`, Spec-Leser). BEIDE Seiten spielen darum einheitlich 400 je Knotenart; `pcr_cheap_node_kinds` entfaellt
  mit. Die Niveaus sind deshalb nicht direkt mit t120 bis t123 vergleichbar, die Differenz A minus B ist sauber.
- **Startsetzung:** sie nimmt den Rundenwert von Runde 1 (`sim_budget.rs` `start_placement_base_sims`), ist bei A also auch 16-fach. Gemessen wird
  "Startsetzung plus Runde 1".
- Umfang: 200 Paare je Netz-Seed (g4-b01s1 t130, Arena-Seed 20261490; g4-b01s2 t131, Arena-Seed 20261491), Block 5, gepoolt 80 Bloecke, feste
  Laenge. Kette `tools/chains/entity_round1_search_depth.ps1`.

## par.3 Messgroessen (A minus B, Mittel und SE ueber Bloecke)

1. **Runde 1** (`tools/probes/arena_round_breakdown.py`, Einheit je Brett): im Drafting vollgemachte Musterreihen (Hauptgroesse), gelegte Steine,
   Rundenstrafe, Kosten gezogener Kuppelplatten, Rundensaldo.
2. **Margin je Partie** ((a_score - b_score) / 2 je Paar, wie in par.12 des g4-Plans).
3. Die sechs Standard-Kennzahlen je Seite, dazu der Rundensaldo R2 bis R5: haelt der Unterschied?

## par.4 Leseregel (vor dem Hauptlauf festgelegt)

"Mehr" heisst z >= 2 auf 80 Bloecken; Margin 2 <= |z| < 3 heisst "knapp".

| Fertige Reihen in R1 | Margin | Lesart | Folge |
| --- | --- | --- | --- |
| mehr | mehr | die Eroeffnung ist ein Suchfehler, den Tiefe behebt | Vorschlag eines Trainings-Arms in g4 (tiefere Ziele in Runde 1), Nutzer-Entscheid |
| mehr | nicht mehr | das Netz kann schneller eroeffnen, es bringt aber nichts nachweisbar | kein Arm auf fertige Reihen in Runde 1 |
| nicht mehr | mehr | Tiefe in Runde 1 hilft, aber nicht ueber fertige Reihen | Kosten je Punkt gegen gewoehnliche Partien halten, die Reihen-These faellt |
| nicht mehr | nicht mehr | Tiefe aendert nichts nachweisbar | par.5 |

Margin z <= -2 wird als eigener Befund berichtet (tiefere Suche verliert).

## par.5 Was der Lauf nicht zeigt

- Netz und tiefe Suche teilen denselben Blattwert. Haelt der Wert die punktarme Eroeffnung faelschlich fuer gut, bestaetigt die tiefe Suche das.
  "Aendert nichts" unterscheidet also nicht zwischen "die Eroeffnung ist richtig" und "der Wert irrt"; dafuer braucht es einen Eingriff von aussen
  (z. B. Partien, in denen Runde 1 von einem anderen Spieler kommt). Hier nicht registriert.
- Beide Seiten ziehen aus derselben Auslage: was A in Runde 1 nimmt, fehlt B. Die Differenz je Brett kann den Unterschied darum vergroessern;
  Niveaus beider Seiten werden mitberichtet.
- 16-fach ist ein starker Kontrast, keine Empfehlung fuer die Erzeugung.

## par.6 Stand

2026-12-24: Rauchtest 5 Paare (Seed 20269901, 267 s, 10 Threads, GEBREMST durch GPU-Training und Dateikopie), Mechanik laeuft durch;
`arena_round_breakdown.py` bricht bei EINEM Block beim Drucken ab (keine SE), bei 40 Bloecken nicht. Die Partien des Rauchtests zaehlen nicht.

## par.7 Ergebnis (2026-12-24)

Artefakte `evaluations/artifacts/r1_depth_t13{0,1}_g4-b01s{1,2}_s2026149{0,1}_{fixed200,rounds,columns,plate_points}.json`. A = 6.400 Sims in
Runde 1, B = 400, sonst gleich. Margin = (a_score - b_score) / 2 je Paar, SE ueber Bloecke zu 5 Paaren.

| Lauf | Siege A:B | Punkte A / B | Margin je Partie | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- | --- |
| t130, Seed 1 | 238:162 | 71,01 / 67,36 | +3,66 | 0,91 | +4,04 | 40 |
| t131, Seed 2 | 240:160 | 72,95 / 69,06 | +3,90 | 0,85 | +4,58 | 40 |
| gepoolt | 478:322 | 71,98 / 68,21 | **+3,78** | 0,62 | **+6,11** | 80 |

**Runde 1** (Mittel je Brett, 800 Bretter je Seite, A / B, A minus B): fertige Musterreihen 2,54 / 2,06, **+0,48 (z +16,6)**; gelegte Steine
2,48 / 1,98, +0,51 (z +16,8); Rundenstrafe 1,24 / 1,22, kein Unterschied; Kosten gezogener Kuppelplatten 0,80 / 1,12, -0,32 (z -3,4);
Rundensaldo 1,18 / 0,17, +1,01 (z +9,7). Drafting-Zuege in Reihe 1 bis 3 +0,42 (z +11,7), in Reihe 4 bis 6 -0,17 (z -3,7).

**Verdikt nach par.4: mehr Reihen UND mehr Margin.** Die Eroeffnung ist zum Teil ein Suchfehler, den Tiefe behebt. Folge laut Regel: Vorschlag
eines Trainings-Arms, Nutzer-Entscheid.

**Wo die Punkte anfallen** (Rundensaldo A minus B je Brett, z):

| R1 | R2 | R3 | R4 | R5 | Endwertung | Summe |
| --- | --- | --- | --- | --- | --- | --- |
| +1,01 (+9,7) | +1,14 (+5,6) | +0,72 (+2,4) | +0,07 (+0,2) | +0,16 (+0,4) | +0,67 (+2,7) | +3,78 |

Nur gut ein Viertel faellt in Runde 1 selbst an, die Haelfte in Runde 2 und 3. Dort legt A nicht mehr Steine (R2 -0,06, z -1,4; R3 +0,06,
z +1,3), bekommt je Stein aber mehr: Legepunkte R2 +0,94 (waagrecht +0,76, z +8,7; senkrecht +0,51, z +3,4), R3 +0,95 (+0,46 / +0,52).
LESART (Herleitung): der Gewinn ist ueberwiegend Vorbereitung, die Steine aus Runde 1 werden Nachbarn. Das passt zur These des Nutzers vom selben
Tag, dass es am Aufbau ueber die Rundengrenzen haengt. Was es NICHT zeigt: ob der Wertkopf den Aufbau richtig bewertet (par.5).

**Sechs Kennzahlen** (Mittel der Seeds je Brett, A / B): Reihen: Zeilenfuellung 19,19 / 18,63, volle Zeilen 0,24 / 0,16, lange Reihen vollendet
2,99 / 2,99. Spalten: volle 1,34 / 1,28, Hoehe 5,86 / 5,83, Spalten >= 3 3,54 / 3,35, >= 4 2,42 / 2,36. Strafleiste 8,68 / 8,23 (+0,46, z +1,5).
Wertungsplatten zusammen +0,67 (z +2,7); je Kriterium (133 bis 161 Paar-Partien) Vertikale +0,74 (z +2,2), Horizontale +0,28 (z +2,2), Aeussere
+0,22 (z +2,0), Ecken +0,28 (z +1,4), Diagonale +0,16, Farbenreiche +0,07, Spezialfelder +0,03, Mehrfarbige -0,06; bei acht Kriterien ohne
Korrektur sind z-Werte um 2 Hinweise. Punkte und Margin oben.

**Kosten:** 21,2 / 21,8 s je Partie bei 14 Threads, GEBREMST (Training und Sonden daneben), gegen 10,3 bis 11,8 s der gewoehnlichen Arena t122/t123,
also rund 11 s mehr je Partie, wenn EINE Seite tief sucht. HERLEITUNG: tiefe Runde 1 auf beiden Seiten einer Erzeugung kostete rund 22 s je Partie
zusaetzlich, fuer 5.000 Partien rund 30 Stunden, fuer 52.000 rund 13 Tage. Ein Arm ginge nur auf einem kleinen Teil der Partien oder mit weniger als
16-facher Tiefe; wie viel eine kleinere Stufe bringt, ist nicht gemessen.

## par.8 Nachfrage: erkennt der Wertkopf den besseren Aufbau? (registriert 2026-12-27, VOR der Auswertung)

Nutzer 2026-12-27 zum Vorschlag aus dem Lagebericht g4 (`tools/chains/entity_gap_report_g4.md`, N1): *"dann mach das"*. par.5 liess offen, ob der Wert
den Aufbau richtig bewertet. In t130/t131 hat Seite A nachweislich besser eroeffnet; ab Runde 2 spielen beide Seiten gleich.

**Messung:** Sonde `tools/probes/r1_build_value_residual.py`, kein neuer Lauf, keine neue Partie. Jede Partie wird bis zum Beginn von Runde 2 nachgespielt, das
Netz bewertet die Stellung OHNE Suche (Mittel der Margin-Verteilung `margin_leaf_logits`, dazu `value_p`), verglichen mit dem tatsaechlichen Rest der
Partie. Residuum = tatsaechlicher Rest minus Vorhersage, Punkte je Partie, Sicht der Seite A, SE ueber Bloecke. Zweite Groesse: Steigung des Residuums auf
den Unterschied der in Runde 1 gelegten Steine, Punktestand-Abstand als Kontrolle, Standardfehler nach Bloecken gebuendelt.

- **Hauptmenge:** t130/t131, Netz g4-b01s1 / s2, 800 Partien, 80 Bloecke.
- **Zweite Menge (heutiges Netz):** t138/t139 und t167/t168, bewertet mit g4-b20s1 / s2, 1.600 Partien, 160 Bloecke; dort zaehlt nur die Steigung.

**Leseregel:** mittleres Residuum der Hauptmenge z >= 2: der Wertkopf unterschaetzt den besseren Aufbau, der Hebel ist (auch) das Wertziel. Sonst: keine
Unterschaetzung nachgewiesen, genannt wird die obere Grenze (Mittel plus 2 SE); ist die Vorhersage selbst mit z >= 2 positiv, erkennt das Netz den Vorteil
wenigstens zum Teil, und der Fehler in Runde 1 liegt eher in Suche und Prior. Steigung der zweiten Menge z >= 2: ein gelegter Stein aus Runde 1 ist beim
heutigen Netz unterbewertet. Erwartete Aufloesung: SE rund 0,6 Punkte wie bei der Margin in par.7, also sieht der Test nur Fehler ab rund 1,2 Punkten.

**Grenzen:** das Residuum sieht nur, was sich in Punkten auszahlt, wenn beide Seiten mit diesem Netz weiterspielen. Die Steigung ist ein Zusammenhang, kein
Eingriff. Rauchtest vor der Registrierung: 32 Partien, nur Nachspielbarkeit und Gleichheit mit dem Engine-Wert (hoechstens 1,4e-6), Ergebnisse nicht angesehen.

## par.9 Ergebnis der Nachfrage (2026-12-27): der Wertkopf erkennt den Aufbau

Artefakte `evaluations/artifacts/r1_build_value_residual_g4-b01.json` und `_g4-b20.json`; 2.400 von 2.400 Partien nachgespielt, groesste Abweichung zum
Engine-Wert 2,9e-6. Punkte je Partie, Sicht der Seite A, SE ueber Bloecke.

| Groesse, Hauptmenge t130/t131 (800 Partien, 80 Bloecke) | Mittel | SE | z |
| --- | --- | --- | --- |
| Vorsprung zu Beginn von Runde 2 (Punktestand) | +1,01 | 0,10 | +9,8 |
| Rest der Partie, vom Netz vorhergesagt | +2,52 | 0,19 | +13,0 |
| Rest der Partie, tatsaechlich | +2,77 | 0,61 | +4,5 |
| **Residuum** | **+0,24** | 0,60 | **+0,4** |

**Verdikt nach par.8: keine Unterschaetzung nachgewiesen, obere Grenze 1,4 Punkte; die Vorhersage selbst ist klar positiv.** Das Netz sieht den Vorteil
aus Runde 1, sobald die Steine liegen. Der Fehler in Runde 1 liegt damit eher in Suche und Prior als im Wertziel: tiefere Suche ist der passende Hebel
(`PREREG_entity_early_round_depth.md`). Siegwahrscheinlichkeit: 57,3 % vorhergesagt gegen 59,8 % (Differenz 2,5 Prozentpunkte, SE 1,7).

**Steigung je zusaetzlich gelegtem Stein aus Runde 1** (Punktestand als Kontrolle): Hauptmenge vorhergesagt +3,45, tatsaechlich +4,46, Residuum +1,00 (SE 0,85,
z +1,2). **Zweite Menge** (t138, t139, t167, t168, Netz g4-b20, 1.600 Partien, 160 Bloecke): vorhergesagt +3,75, tatsaechlich +3,32, Residuum -0,43 (SE 0,53,
z -0,8). Ein Stein aus Runde 1 ist beim heutigen Netz also nicht nachweisbar unterbewertet.

Das mittlere Residuum der zweiten Menge (+1,57, z +3,3) ist kein Gegenbeleg: dort spielt Seite A auch nach Runde 1 staerker (Netz oder Suchform), das
kann die Stellung nicht zeigen; par.8 liest dort darum nur die Steigung.

**Nicht gezeigt:** ob das Netz Eroeffnungen richtig bewertet, die weder es selbst noch seine tiefe Suche spielt (etwa die von Claude, 34,9 Punkte nach Runde 3).
Die sechs Standard-Kennzahlen entfallen, es gibt keine neue Partie; die der Hauptmenge stehen in par.7. Laufzeit im Artefakt, GEBREMST (Training daneben).
