<!-- STATUS: OFFEN | Frage: Welches Wertziel traegt den besseren Wertkopf der Entity-Linie: lambda je Runde oder eine Margin-Verteilung mit E[u] als Suchwert? | Beleg: Margin-Kopf kommt in jedem Fall, offen ist die Form (par.4j). M1 nicht bestanden (par.10.26, 10.27). M1b traegt: mixflat (lambda 0,5) Epoche 1 besteht die M1-Regel, R4/R5 besser (par.10.28). M1c traegt knapp (sub4), schlaegt mixflat nicht, kostet R5 (par.10.29). Naechst: Kombination mixflat x sub4; Gewicht je Runde selbstregelnd, bedingt abgekoppelte Bloecke je Runde vorregistriert (par.4k). -->
# Entity-Linie: Wertziel (lambda je Runde, Ast M Margin-Verteilung)

## par.0 Herkunft und Zaehlweise

Ausgelagert am 2026-12-01 aus `PREREG_entity_search_generations.md` (Stammdatei der
Entity-Linie), Text unveraendert verschoben. **Die Absatznummern sind die der Stammdatei
und linienweit eindeutig**: ein `par.X`, das hier nicht steht, steht in der Stammdatei oder
in einer Schwester-Prereg; der Wegweiser ist Stammdatei par.4a. Verweise im Baum auf
`PREREG_entity_search_generations.md par.X` loesen ueber diesen Wegweiser auf.
Messkonvention ("SPRT wie Tor 1"): Stammdatei par.7a.

**Durchsicht 2026-12-01 (V2 ENTSCHIEDEN 2026-12-01: die M3-Arena laeuft MIT Fruehstopp, aber gespiegelt (Referenz g1 als Seite A), Stammdatei par.7a; V3 und E1 sind Hinweise; Stammdatei
par.9b):** (E1) die KIs in par.4e und in der M1-Regel laufen nur ueber die Val-Dateien, die
zwei Trainings-Seeds sind fest gepoolt; die Streuung ueber Trainings-Seeds steckt nicht in der
KI, "signifikant" heisst dort "auf diesen zwei Seeds". (V3) Uebernahmeregel Ast M: bei den
bisher gemessenen Block-SE der Margin von 0,87 bis 1,46 Punkten (Stammdatei par.10.17,
Suchknoepfe par.10.18/10.20, Netz-Tiling par.10.21) liegt die 95-%-KI erst ab einer
beobachteten Margin von rund -4,7 bis -5,9 ganz unter -3 (HERLEITUNG: -3 - 1,96 x SE); ein um
3 Punkte schwaecheres Netz wird also meist uebernommen. (V2) dafuer fester Umfang statt
Verbesserungs-SPRT.

## par.4e Analyse lambda je Runde (registriert 2026-12-01, VOR den Laeufen)

Nutzer 2026-12-01: *"lambda je Runde ... dann bau das als analyse ein"*. Frage: traegt ein
rundenabhaengiges Mischgewicht zwischen Partieausgang und Suchwert `root_q` im Wertziel einen
besseren Wertkopf als das feste lambda 0,7 des g1-Rezepts? Anlass ist die Brier-Tabelle je Runde
(par.10.16, `PREREG_v35_window.md` par.11d): der Suchwert ist in fruehen Runden kaum besser als
Raten, in spaeten deutlich.

**Bau (Python, keine Engine):** `train.py --value-target-lambda-by-round` (fuenf Werte R1..R5,
kommagetrennt, je in [0,1], Rezept-Schluessel `value_target_lambda_by_round`), ueberschreibt den
Skalar; je Zeile `lam = lams[rounds - 1]`, gemischt nur wo `root_q_mask` 1 ist
(`corpus_dataset.py` `apply_value_target_lambda_by_round`). Ohne Flag bitgleicher Bestand
(Unit-Test `tools/tests/test_value_target_lambda_by_round.py`: fuenfmal derselbe Wert ist
bitgleich zum Skalar-Zweig). Steht im Manifest (`cli_args`). Dazu `--save-epoch-models`
(`alphazero_<name>_ep<k>.pth` je Epoche), damit Epoche 1 auch dann auswertbar bleibt, wenn sie
weder `_best` noch `_brierbest` ist. lambda steht NICHT im Cache-Schluessel
(`window_cache_key`, corpus_dataset.py:441-443, Parameter nur Variante, Encoder,
conjunction_head, moon_target_source; gemischt wird erst nach dem Laden, train.py
`apply_value_target_lambda*`-Aufrufe): alle Arme lesen den g1-Monolithen
`data/.cache_12336db4c86e.h5`.

**Arme** (lambda je Runde R1 / R2 / R3 / R4 / R5; lambda = Gewicht des Partieausgangs):

| Arm | R1 | R2 | R3 | R4 | R5 | Lesart |
| --- | --- | --- | --- | --- | --- | --- |
| A | 0,7 | 0,7 | 0,7 | 0,7 | 0,7 | Basis = g1-Rezept (Skalar 0,7, kein Flag) |
| B | 1,0 | 1,0 | 1,0 | 1,0 | 1,0 | nur Ausgang |
| C | 0,0 | 0,0 | 0,0 | 0,0 | 0,0 | nur Suchwert, wo root_q da ist |
| D | 0,3 | 0,4 | 0,6 | 0,8 | 0,9 | frueh Suche |
| E | 0,9 | 0,8 | 0,6 | 0,4 | 0,3 | frueh Ausgang |

**Lauf:** je Arm Kaltstart nach `models/entity_g1_k12.recipe.json` (Daten, Cache, Val-Satz,
Netzform, lr 5e-5 cosine), aber `--epochs 2 --lr-t-max 12` (Lernratenverlauf der ersten zwei
Epochen gleich dem g1-Lauf; g1 hatte das Brier-Minimum in Epoche 1, par.10.9), Seeds 1 und 2,
`--save-epoch-models`, ohne Modell-Snapshot. Rezeptdatei `models/entity_lambda_by_round.recipe.json`,
Klassen A-E. Trainings nacheinander auf der GPU. Kontrolle: Arm A Seed 1 ist der Anfang des
g1-Laufs; sein Val-Brier nach Epoche 1 wird gegen das g1-Manifest (0,19779) gehalten
(gleich bis auf GPU-Nichtdeterminismus, sonst Befund vor der Auswertung).

**Entscheidungsmetrik:** Brier des Wertkopfs je Runde R1..R5 gegen den REINEN Partieausgang
`wdl_outcome` (0/1, nicht lambda-gemischt), Grundmenge alle Zeilen des Tessa-Val-Satzes
`data/window_entity_g1_k12_val.txt` (150 Dateien) mit `wdl_outcome >= 0` und `value_weights > 0`,
Einheit mittlerer quadratischer Fehler je Zustand; Werkzeug `tools/checkpoint_val_eval.py`
(Block `round_brier`), ausgewertet an den Checkpoints `_ep1` und `_ep2`. Gepaarte Differenz
Arm X minus Arm A je Runde und Epoche, Seeds gepoolt (Summe der Quadratfehler beider Seeds durch
Summe der Zeilen), Perzentil-Bootstrap mit der DATEI als Block (1.000 Ziehungen, dieselben
Ziehungen fuer alle Arme).

**Regel:** ein Profil gilt in einer Epoche als besser, wenn die 95-%-CI der Differenz in
mindestens zwei der Runden 2, 3, 4 ganz unter 0 liegt und in keiner Runde R1..R5 ganz ueber 0.
Verdikt je Arm: "besser", wenn die Regel in Epoche 1 oder Epoche 2 erfuellt ist und in der
anderen Epoche keine Runde signifikant schlechter ist; "schlechter", wenn in einer Epoche mindestens
zwei der Runden 2-4 signifikant schlechter sind; sonst "nicht unterscheidbar". Vier Arme mal zwei
Epochen sind acht Vergleiche ohne Mehrfachkorrektur: das ist eine VORAUSWAHL.

**Nicht Teil:** eine Wertaenderung wird erst durch Arena-Gating zum Rezept (Brier ist keine
Spielstaerke; `feedback_arena_when_resolution_too_low`). Ein "besser" hier heisst nur: dieses
Profil verdient eine Arena. Laufzeiten sind neben CPU-Last des Koordinators gemessen (Arenen,
Engine-Build) und dort so markiert.

**Ergebnis (2026-12-01, Agent).** Zehn Laeufe `entity-lam<A..E>-s<1|2>` (Manifeste
`models/manifest_train_entity-lam*`), alle auf dem Monolithen 12336db4c86e (Schluessel in jedem
Lauf bestaetigt). Kontrolle erfuellt: Arm A Seed 1 trifft den g1-Lauf BITGLEICH (Val-Brier
Epoche 1 0,19778790325297682, Epoche 2 0,1979120929968369, beide = g1-Manifest). Auswertung
`evaluations/artifacts/entity_lambda_by_round_eval.json` (20 Checkpoints `_ep1`/`_ep2`) und
`entity_lambda_by_round_analysis.json` (`tools/lambda_by_round_analysis.py`). Brier = mittlerer
quadratischer Fehler je Zustand gegen den reinen Ausgang; Grundmenge Tessa-Val-Satz, 150 Dateien,
n je Runde R1-R5 = 57.147 / 67.540 / 65.846 / 63.659 / 48.803 Zustaende je Seed (gepoolt mal 2);
Differenz Arm minus A, Seeds gepoolt, 95-%-CI Datei-Bootstrap (1.000 Ziehungen, Seed 20261201);
**fett** = CI ganz unter 0 (besser), *kursiv* = ganz ueber 0 (schlechter).

| Epoche | Arm | R1 | R2 | R3 | R4 | R5 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | A (Brier) | 0,24200 | 0,22842 | 0,21125 | 0,17542 | 0,11251 |
| 1 | B - A | +0,0003 [-0,0003, +0,0009] | +0,0004 [-0,0003, +0,0010] | *+0,0008 [+0,0001, +0,0015]* | *+0,0010 [+0,0001, +0,0020]* | *+0,0012 [+0,0002, +0,0023]* |
| 1 | C - A | *+0,0015 [+0,0003, +0,0026]* | +0,0008 [-0,0004, +0,0021] | -0,0004 [-0,0014, +0,0006] | -0,0006 [-0,0019, +0,0008] | -0,0007 [-0,0020, +0,0007] |
| 1 | D - A | *+0,0007 [+0,0001, +0,0014]* | -0,0001 [-0,0006, +0,0005] | +0,0001 [-0,0005, +0,0007] | +0,0002 [-0,0004, +0,0010] | -0,0002 [-0,0011, +0,0009] |
| 1 | E - A | +0,0001 [-0,0004, +0,0005] | +0,0001 [-0,0003, +0,0006] | -0,0004 [-0,0010, +0,0002] | **-0,0013 [-0,0020, -0,0005]** | -0,0009 [-0,0017, +0,0000] |
| 2 | A (Brier) | 0,24035 | 0,22641 | 0,21103 | 0,17942 | 0,11407 |
| 2 | B - A | *+0,0009 [+0,0002, +0,0017]* | *+0,0013 [+0,0004, +0,0021]* | *+0,0038 [+0,0026, +0,0051]* | *+0,0087 [+0,0071, +0,0104]* | *+0,0095 [+0,0075, +0,0115]* |
| 2 | C - A | +0,0010 [-0,0003, +0,0023] | +0,0003 [-0,0011, +0,0018] | **-0,0022 [-0,0036, -0,0008]** | **-0,0053 [-0,0074, -0,0033]** | **-0,0044 [-0,0062, -0,0028]** |
| 2 | D - A | -0,0000 [-0,0007, +0,0007] | -0,0005 [-0,0012, +0,0002] | -0,0001 [-0,0009, +0,0008] | *+0,0025 [+0,0013, +0,0037]* | *+0,0046 [+0,0033, +0,0058]* |
| 2 | E - A | -0,0003 [-0,0007, +0,0001] | -0,0001 [-0,0007, +0,0005] | **-0,0009 [-0,0018, -0,0001]** | **-0,0036 [-0,0049, -0,0023]** | **-0,0031 [-0,0045, -0,0017]** |

**Verdikt nach der Regel:** **E (frueh Ausgang, 0,9/0,8/0,6/0,4/0,3) besser** (Epoche 2: R3 und R4
signifikant besser, keine Runde schlechter; Epoche 1 ohne schlechtere Runde). **B (nur Ausgang)
schlechter** (Epoche 2: R2-R4 signifikant schlechter). **C (nur Suchwert) nicht unterscheidbar**:
Epoche 2 erfuellt die Regel (R3-R5 besser), aber Epoche 1 hat R1 signifikant schlechter, das
schliesst "besser" nach der Regel aus. **D (frueh Suche) nicht unterscheidbar** (Epoche 1 R1, Epoche 2
R4/R5 schlechter, je nur eine der Runden 2-4).

Lesart (HERLEITUNG, nicht Teil der Regel): spaete Runden gewinnen durch MEHR Suchwert im Ziel
(B, D schlechter in R4/R5; C, E besser), fruehe Runden durch mehr Ausgang (C, D in R1 schlechter).
Der Gewinn zeigt sich vor allem in Epoche 2: Arm A wird von Epoche 1 nach 2 in R4/R5 schlechter
(0,1754 auf 0,1794, 0,1125 auf 0,1141), C und E nicht; der Suchwert daempft also offenbar die
Ueberanpassung des Wertkopfs in spaeten Runden. Der beste Einzelwert je Runde R3-R5 liegt bei C
Epoche 2 (0,2088 / 0,1741 / 0,1097). Naechster Schritt laut Regel: E (und als Grenzfall C) per
Arena gegen A; das ist NICHT gelaufen.

**Laufzeiten (neben CPU-Last des Koordinators, Engine-Build und Arenen; nicht als Planungsgroesse
verwenden):** je Lauf (2 Epochen, 3.609.480 Trainingszustaende, GPU, 6 Threads) 492-940 s Wanduhr,
Median 684 s (n = 10 Laeufe); Auswertung 20 Checkpoints 450 s (0,15 s je Val-Datei und
Checkpoint), Nachrechnung unter 1 s.

## par.4j Ast M: Wertkopf als Margin-Verteilung, P(Sieg) daraus als Suchwert (registriert 2026-12-01, nicht gebaut)

Nutzer 2026-12-01: *"margin ist wie sieg nur mit mehr daten"*, dann *"ja, trag ast m ein. dann haben
wir das beste aus beiden welten"*. Idee: das Vorzeichen der Margin ist der Sieg, ihre Hoehe ist
zusaetzliche Information je Partie; genau daran fehlt es dem Wertkopf (par.10.16, par.10.17).

**Vorgeschichte (gelesen 2026-12-01):** Margin als alleiniges Wertziel (tanh-Aera bis 2026-08)
ueberkonfident, Platt B 1,93, Arena zielinvariant; v35-b04 (`PREREG_v35_window.md` par.14) weiche
Margin `sigmoid(Margin/20)` ins Ziel gemischt: Tor gegen v34-b01 bestanden, aber kein Hebel ueber
b02 und schlechtester Val-Brier der Reihe; E2 (`PREREG_v34_window.md` par.10b) Margen-Schwellen nur
als ZUSATZausgaenge, Suche las weiter den alten Kopf: 395:405. HERLEITUNG zum Scheitern: in
Regressionsform ist der Mittelwert der Margin nicht P(Sieg), grosse Siege dominieren den Fehler.

**Neu an Ast M:** der Wertkopf sagt die VERTEILUNG der Endmargin ueber Bereiche voraus
(Kreuzentropie), die Suche liest als Blattwert P(Margin > 0) aus dieser Verteilung (Gleichstand nach
der Regel des Spiels zuordnen, vorher im Handbuch pruefen). Jede Partie lehrt die ganze Verteilung,
der Suchwert bleibt eine kalibrierte Siegwahrscheinlichkeit. Vorhanden: `train.py
--margin-thresholds` (E2-Bauform; pruefen, ob sie als Verteilung taugt oder ein Kopf mit Bereichen
neu noetig ist), fehlend: der Weg von diesem Ausgang zum Blattwert der Suche (K7-Namensleser in
`net.rs`).

**Margin-Utility und Gleichstand (Nutzer 2026-12-01):** *"1/(1+EXP(-0.5*x))-0,5 schaut recht
vernuenftig aus. positiv wenn du gewinnst, negativ wenn du verlierst. und gibt noch einen
merkbaren gradienten mit margin > 5 und < 10. beruecksichtigen musst ein moegliches tie in den
punkten. dann gewinnt der mit dem startspielerstein."* Gleichstand-Regel geprueft:
`docs/engine_manual.md:217-219`, `game.rs:736-753` (`determine_winner`: bei Punktgleichheit
`first_player_next_round`, weil `holds_first_player_marker` bei jeder Rundenwertung geloescht wird).
Werte u(x) = 1/(1+exp(-0,5 x)) - 0,5 (Steigung relativ zu x = 0): x = 1: 0,12 (94 %); 3: 0,32 (60 %);
5: 0,42 (28 %); 7: 0,47 (11 %); 10: 0,49 (2,6 %); 15: 0,50 (0,2 %). Gleichstand eingebaut ueber die
EFFEKTIVE Margin x_eff = Margin + 0,5 * t mit t = +1, wenn der Spieler einen Gleichstand gewinnen
wuerde (haelt den Startspielerstein nach Runde 5), sonst -1; weil die Punkte ganzzahlig sind, hat
x_eff immer das Vorzeichen des Siegs, ein Gleichstand ergibt u = +-0,06. (Fuer den Margin-Kopf ersetzt durch die Code-Konvention M* = +/-1 bei Gleichstand, Nutzer-Entscheid 2026-12-01, par.10.27.) Verwendung: (a) als
Zielgroesse von Ast M (die Verteilung wird ueber x_eff gelernt, dann ist P(Sieg) = P(x_eff > 0) ohne
Sonderfall, obwohl der Stein erst in Runde 5 vergeben wird); (b) als Form der Margin-Utility in Ast
S (par.4c) statt `atan((x - x0)/b)` mit b = 20 (deutlich steiler: u ist bei 10 Punkten praktisch
gesaettigt); (c) als Margin-Zielgroesse der Arena-Auswertung neben dem Sieg.
Klarstellung (Nutzer 2026-12-01: *"der sieg ist auch schon ab +1 punkt sicher. der faktor der zum
schluss nochmal das spiel drehen kann sind die wertungsplatten"*): fuer die ENDmargin zaehlt nur das
Vorzeichen; die Steigung von u ueber +1 hinaus ist ein Puffer fuer eine Margin VOR der Endwertung,
die die Wertungsplatten noch drehen koennen. In Ast M steckt dieser Puffer in der gelernten
Verteilung der Endmargin selbst (P(Sieg) = P(x_eff > 0)); u ist dort nur die Form, mit der ein
Margin-Anteil in der Suche (Ast S) eine noch offene Stellung bewertet.

**Nachmessung an den Spieler-Logs (2026-12-01, Koordinator; Nutzer: *"ob er genau richtig ist kannst
einfach ueber die spieler logs ansehen"*):** 740 Partien aus den vier Entity-Arenen mit Logs
(par.10.9 beide, par.10.17, par.10.18), Margin VOR der Endwertung = Endmargin (`scores_unclamped`)
minus Differenz der Endwertung (`plate_points_from_arena.evaluate`, Feld `platten`), Einheit Punkte
je Partie aus Sicht von Brett 0. Betrag der Endwertungs-Differenz: Median 6, P75 9, P90 14, P95 16,
Maximum 25. Die Endwertung dreht 83 von 740 Partien (11,2 Prozent). P(Fuehrender gewinnt) je
Vorsprung vor der Endwertung (Bins zu 3 Punkten, n): 0-2: 0,57 (72); 3-5: 0,76 (92); 6-8: 0,80
(90); 9-11: 0,91 (88); 12-14: 0,96 (73); 15-17: 0,985 (67); ab 18: 1,00 (241). Logistische
Anpassung P = 1/(1+exp(-k m)) per Maximum-Likelihood: **k = 0,245** (logL -202,8 gegen -250,7 bei
k = 0,5). Die vorgeschlagene Steigung 0,5 ist damit rund doppelt so steil wie gemessen: sie haelt
+5 fuer zu 92 Prozent sicher, gemessen sind es rund 76 Prozent. Einschraenkungen: gemessen am
spaetesten Punkt (nach dem Tiling in Runde 5); frueher im Spiel ist die Unsicherheit groesser, die
passende Steigung also noch flacher und rundenabhaengig. Die Kurve haengt an den Spielern (fast nur
g1-Paarungen, 40 Partien gegen Tessa). Gerade deshalb ist die gelernte Verteilung (Ast M) der
sauberere Weg; fuer eine feste Form in Ast S waere k um 0,25 (spaet) der gemessene Ausgangspunkt.

**Menschliche Partien (Nutzer: *"du sollst dir die menschlichen spieler logs ansehen"*):**
`static/log/game_*.log` und `static/log/elo/*.log`, Partien mit zwei Endwertungs-Zeilen
(`analyze_game_log.PATTERNS["FINAL_SCORE"]`), nach Dateiname entdoppelt: 48 Partien (38 gegen die
fruehere KI bis 2026-09-20, 10 gegen Tessa), Mensch auf Brett 0. Endwertungs-Differenz Mensch minus
KI: gegen die fruehere KI im Mittel +12,4, Betrag Median 14, P90 28, Maximum 31, gedreht 12 von 38;
gegen Tessa im Mittel +0,9, Betrag Median 7, P90 14, Maximum 14, gedreht 1 von 10. Vorsprung vor der
Endwertung haelt (alle 48): 1-5 Punkte 4 von 12, 6-10 8 von 12, 11-15 4 von 7, 16-20 3 von 3, ab 21
11 von 11. Lesart: wie weit die Wertungsplatten drehen, haengt am Gegner; ein plattenbewusster
Mensch holte gegen die fruehere KI im Mittel 12 Punkte in der Endwertung, und erst ab rund 16-20
Punkten Vorsprung war die Partie sicher. Die Steigung 0,5 (sicher ab rund 10) ist damit auch
gegenueber den menschlichen Partien zu steil; n ist klein (48).

**ENTSCHIEDEN (Nutzer 2026-12-01: *"gut, dann lernt das ast m. dann setz k auf die 0,25"*):** feste
Form u(x) = 1/(1+exp(-0,25 x_eff)) - 0,5 mit x_eff wie oben (Gleichstand ueber den
Startspielerstein, +-0,5). Gilt fuer die feste Margin-Utility (Ast S, par.4c) und die Margin-Groesse
der Arena-Auswertung. Ast M lernt die Unsicherheit durch die Wertungsplatten selbst (Verteilung der
Endmargin) und braucht k nicht.

**Option E[u] in Ast M (Nutzer 2026-12-01: *"nimm die E[u]-variante als option in ast m auf"*):**
statt P(x_eff > 0) liest die Suche als Blattwert den Erwartungswert E[u(x_eff)] = Summe ueber die
Bereiche b von p_b * u(x_b) aus der gelernten Verteilung (u die feste Form oben, x_b die Mitte des
Bereichs, Rueckskalierung auf [0,1] fuer die Suche: 0,5 + E[u]). Vereint Sieg (Vorzeichen) und
Puffer (Hoehe) in EINEM Wert, ohne Mischgewicht c und ohne die getrennten Punkte-Koepfe; fuer
k gegen unendlich wird daraus wieder P(Sieg). Messung erst, wenn Ast M mit P(x_eff > 0) steht:
dasselbe Netz, Blattwert E[u] gegen P(Sieg), gepaarte Arena.

**Suchwert im Ziel von Ast M (Nutzer 2026-12-01: *"wenn wir den margin kopf uebernehmen muessen wir
so oder so schauen ob ein beimischen von root_q ueberhaupt zielfuehrend ist. also zuerst generelle
frage, dann profil abschaetzen"*):** das lambda-Ergebnis aus par.4e (Profil E besser, Brier je
Runde) gilt fuer den WDL-Kopf; fuer Ast M wird es NICHT uebernommen. Reihenfolge: (1) generelle
Frage, Ast M ohne gegen mit Beimischung eines Suchwerts (gleichmaessig; Form der Beimischung vorher
festlegen, weil die Suche heute nur eine Siegwahrscheinlichkeit bzw. E[u] liefert, keine
Margin-Verteilung), Brier je Runde gegen den reinen Ausgang; (2) nur wenn die Beimischung traegt,
ein Profil je Runde abschaetzen (Richtung aus par.4e als Ausgangspunkt: frueh Ausgang, spaet
Suche). Keine Arena fuer Profil E auf dem WDL-Kopf. Der Abbau der Koepfe points/opp_points wird
nach Ast M gemessen (Ast-M-Netz mit gegen ohne die beiden Koepfe, Brier je Runde und Arena; heute
dienen sie Ast S, der Margin-Schaetzung der Glueckskorrektur und als Hilfsziel des Rumpfs, nur
letzteres ersetzt E[u] nicht gesichert).

**Rest-Margin und Krueckenabbau (Nutzer 2026-12-01: *"verbucht heisst was die engine anzeigt unter
punktestand. strafleiste laesst sich gut schaetzen und wird dann am rundenende mit den echten
punkten zb. gegengerechnet"*, dann *"ja notier das so. weg mit den kruecken"*):** im Entwurf als
Variante gefuehrt: der Kopf schaetzt nur den offenen Rest der Margin; verbucht ist ausschliesslich
die Differenz der angezeigten Punktestaende (`players[].score`), alles andere (offene Strafleiste,
Tiling-Punkte der Runde, Kuenftiges, Endwertung) ist Rest. Folge: die Strafleisten-Korrektur im
Suchblatt (`MOSAIC_FLOOR_SHAPING_W` 0,3) zaehlt die offene Strafe dann doppelt; mit Ast M soll sie
auf 0 (Messung als Arm H2 von Ast H, dort mit dem Ast-M-Netz). Leitlinie der Linie (Nutzer): von
Hand gesetzte Terme im Blattwert (Strafleiste, Huelle) werden abgebaut, sobald ein gelernter Kopf
dasselbe abdeckt; Abbau nach Arena, Regel wie bei Ast M (nicht deutlich schlechter).

**Bauentwurf freigegeben (Nutzer 2026-12-01: *"ja mach mal so"*):** Stufen M0-M6 nach dem Entwurf
(Agent, nur gelesen; drei tragende Punkte vom Koordinator geprueft: `determine_winner` vergleicht den
GEKLEMMTEN Stand, `board.rs:329-331`; die Suche liest `value` als (v+1)/2, `net_mcts.rs:3722-3725`;
`entity_infer.rs:753-758` lehnt heute mehr als 2 Wertausgaenge ab). Festlegungen: Rest-Margin-Kopf
(Endmargin-Kopf nur als Kontrollarm in M1); Zielgroesse M* aus den geklemmten `scores`, Gleichstand
nach `winner` auf +-1; Bereiche Breite 1 Punkt, Rand vorlaeufig +-50 (offen), endgueltig nach der
Zaehlung in M0; Netz gibt unter dem Namen `value` 2 V - 1 aus (V1: V = P(M* >= 1), V2: V = 0,5 +
E[u]), dazu `margin_logits`; Suchwert-Beimischung in Form "zerlegte Kreuzentropie" (Seite gegen
root_q gemischt, Hoehe aus dem echten Ausgang) erst in M5. Zusaetzlich VOR M3: Spec-Feld je Seite
fuer die Strafleisten-Korrektur (heute prozessweiter Env-Knopf), damit die Ast-M-Seite ohne
Doppelzaehlung (0) gegen g1 (0,3) laufen kann; die Huelle entsprechend pruefen.

**Uebernahmeregel Ast M (ENTSCHIEDEN, Nutzer 2026-12-01: *"wuerd ich generell gerne implementieren
solang es nicht deutlich schlechter spielt. wird ja besser ueber die generationen"*):** Ast M
(Margin-Verteilung, Blattwert E[u] bzw. P(x_eff > 0)) wird zum Standard der Linie, wenn die Arena
gegen das gleich trainierte WDL-Netz NICHT deutlich schlechter ist: uebernommen, ausser der gepoolte
Block-z der Siegquote ist <= -1,96 ODER die gepaarte Margin-KI (Block-Ebene) liegt ganz unter -3
Punkten je Partie. Bewusste Abweichung von der sonstigen Regel "nur ein Gewinn uebernimmt" (vgl.
par.4c): Begruendung des Nutzers ist die Generationen-Wette (mehr Information je Partie zahlt sich
ueber die Generationen aus), nicht ein Gewinn in Generation 1. Zwischen P(x_eff > 0) und E[u]
entscheidet dieselbe Arena-Paarung nach derselben Regel; bei Gleichstand E[u].

**Grundsatzentscheid Ast M (ENTSCHIEDEN, Nutzer 2026-12-01: *"Der margin Kopf sollte meiner Meinung
nach in jedem Fall kommen. Die Frage ist nur in welcher Form. Wenn ich Informationen (=Punkte) in
den Runden sammle sollten Sie nicht wieder binaer verschluesselt werden (=Sieg/Niederlage)"*):**
Der Margin-Kopf kommt. M1 und M3 entscheiden ab hier nicht mehr OB, sondern WELCHE FORM. Folgen:
(a) "M1 nicht bestanden" heisst nicht mehr "nicht weiterbauen", sondern: Form aendern (Klasse
rest/end, Bins, Verlustgewicht par.4k) und erneut pruefen. (b) Blattwert der Suche ist
STANDARDMAESSIG E[u] (0,5 + E[u]), weil P(x_eff > 0) die gesammelte Punkteinformation am Blatt
wieder auf Sieg/Niederlage zusammenfaltet; P(x_eff > 0) laeuft nur noch als Vergleichsarm in M4.
Abgrenzung (Herleitung, nicht gemessen): im TRAININGSZIEL bleibt die Information in beiden
Varianten erhalten (der Kopf lernt die ganze Verteilung), der Unterschied liegt allein im
Suchwert. (c) Faellt die M3-Arena "deutlich schlechter" aus (Uebernahmeregel oben), wird die Form
nachgebessert, nicht der Ast verworfen; WDL bleibt bis dahin Standard der Linie.

**Messung:** (1) offline auf dem g1-Fenster, Kaltstart nach g1-Rezept: Brier je Runde von P(Sieg)
aus der Verteilung gegen g1 (`checkpoint_val_eval.py`, Block `round_brier`, gegen den reinen
Ausgang, Tessa-Val-Satz), besonders R4-R5, wo g1 am weitesten hinter Tessa liegt; (2) Arena
Ast-M-Netz gegen g1 @400, gepaart, Blockgroesse 5, SPRT, sechs Kennzahlen. Wechselwirkung mit Ast S
(Margin-Anteil im Blatt) und mit der Glueckskorrektur (Margin-Schaetzung) benennen; Reihenfolge nach
Netz-Tiling S0 und nach dem Ergebnis von lambda je Runde (par.4e), weil beide dasselbe Wertziel
betreffen.

**M1-Regel (registriert 2026-12-01, VOR den M1-Laeufen; Agent, Auftrag Koordinator).** Laeufe:
Rezept `models/entity_margin_m1.recipe.json` (g1-Rezept, Kaltstart, `--epochs 2 --lr-t-max 12
--save-epoch-models` wie par.4e, Kopf `--value-head margin`, kein Suchwert im Ziel), Klassen `rest`
(Kopf sagt den offenen Rest M* - m_now voraus, primaer) und `end` (Kopf sagt M* voraus, x_k = k,
Kontrolle), je Seeds 1 und 2, Namen `entity-margin<rest|end>-s<seed>`. Metrik: Brier des Ausgangs
`value` (= 2 V_P - 1, Blattwert p) je Runde R1-R5 gegen den reinen Ausgang, Grundmenge alle Zeilen
des Tessa-Val-Satzes (150 Dateien) mit `wdl_outcome >= 0` und `value_weights > 0`, Einheit mittlerer
quadratischer Fehler je Zustand; Seeds gepoolt (Summe der Quadratfehler / Summe der Zeilen), an
`_ep1` und `_ep2`; Werkzeuge `tools/checkpoint_val_eval.py` (Block `round_brier`, Dumps fuer die
Kalibrierung) und `tools/margin_m1_analysis.py`; Referenz g1 = `models/alphazero_entity-g1k_brierbest.pth`
fuer beide Epochen; Differenz Arm minus g1, 95-%-CI Perzentil-Bootstrap mit der Val-Datei als Block
(1.000 Ziehungen, Seed 20261201). **Regel:** je Epoche gilt fuer den Rest-Arm "erfuellt", wenn in
keiner Runde R1-R5 die CI ganz ueber 0 liegt UND (in mindestens einer der Runden R3-R5 die CI ganz
unter 0 liegt ODER alle fuenf CIs 0 einschliessen). **M1 bestanden**, wenn eine der beiden Epochen
erfuellt; Lesart "besser", wenn dabei eine Runde R3-R5 signifikant besser ist, sonst "nicht
unterscheidbar" (dann entscheidet M3 nach der Uebernahmeregel). Sonst "nicht bestanden": Befund
berichten, nicht weiterbauen. Zwei Epochen ohne Mehrfachkorrektur sind eine VORAUSWAHL (wie
par.4e). Nur berichtet, nicht Teil der Regel: Rest-Arm gegen Arm A aus par.4e in derselben Epoche
(gleiches Budget; A Seed 1 Epoche 1 ist bitgleich der Anfang des g1-Laufs), End-Arm gegen g1 und A,
Kalibrierung (Platt a/b gesamt und je Runde, Zuverlaessigkeit in 10 Klassen, ECE) von V_P gegen g1.

**M1b: Suchwert-Beimischung als erste neue Form (registriert 2026-12-01, VOR den Laeufen; Nutzer:
*"Ausserdem haben wir noch unsere lambda Mischung im petto"*).** Grund: in par.4e daempfte der Suchwert
im Ziel die Ueberanpassung des WDL-Kopfs (A verschlechtert sich von Epoche 1 nach 2 in R4/R5, C und E
nicht); M1 zeigt beim Margin-Kopf genau dieses Muster, staerker (par.10.26). Die Beimischung ruckt
damit von M5 vor; die Reihenfolge des Nutzers (erst generelle Frage, dann Profil) bleibt.
**Form "zerlegte Kreuzentropie" (festgelegt vor dem Bau):** die Kreuzentropie ueber die 111 Bereiche
zerfaellt exakt in (i) die binaere Kreuzentropie von V_P = P(x_eff > 0) gegen den Ausgang und (ii) die
bedingte Kreuzentropie der Form INNERHALB der realisierten Seite. Beigemischt wird nur in (i): Ziel
lambda_r * y + (1 - lambda_r) * root_q (y = 1 bei Sieg, root_q = Wurzel-Siegwahrscheinlichkeit der
Suche aus dem Record); (ii) bleibt am echten Ende. Zeilen ohne root_q: lambda = 1. Bei lambda = 1
ueberall ist der Verlust gleich dem M1-Verlust (Kontrolle per Unit-Test).
**Arme (Klasse rest, Seeds 1 und 2, sonst Rezept M1):** `mixflat` lambda = 0,5 in allen Runden
(generelle Frage) und `mixE` lambda = 0,9/0,8/0,6/0,4/0,3 fuer R1-R5 (Profil E aus par.4e, Richtung als
Ausgangspunkt). **Messung:** Brier je Runde nach der M1-Regel gegen g1 UND gegen den M1-Rest-Arm
derselben Epoche, dazu U-Brier nach par.4l, Kalibrierungs-Steigung. **Regel:** die Beimischung traegt,
wenn `mixflat` gegen den M1-Rest-Arm in keiner Runde signifikant schlechter und in mindestens einer
signifikant besser ist (Brier oder U-Brier, je Epoche); nur dann wird `mixE` als Profil gelesen.
Besteht ein Mischarm die M1-Regel gegen g1, ist er die Kandidatenform fuer M3. Vorauswahl ohne
Mehrfachkorrektur, wie M1.

**M1c: Wertverlust auf einer Stichprobe der Zustaende je Partie (registriert 2026-12-01, VOR dem Bau;
Nutzer: *"Ja Takte es ein."*).** Grund (Herleitung): der Wertkopf bekommt je Partie im Kern EIN Ergebnis,
das an alle Zustaende der Partie geheftet ist; seine wirksame Stichprobe ist die Partienzahl, nicht die
Zustandszahl. Das Auswendiglernen (Brier-Minimum in Epoche 1 bei 19 von 20 Kaltstarts, par.4e; M1
Epoche 2, par.10.26) passt dazu. Literatur, in dieser Sitzung nicht nachgeschlagen: AlphaGo (2016) nahm
fuer das Wertnetz aus diesem Grund nur einen Zustand je Partie. **Form:** der Wertverlust (Margin-Kopf)
zaehlt je Partie nur einen Anteil q der Zustaende, deterministisch gezogen aus (game_id, Epoche, Seed),
in jeder Epoche neu; Policy und alle anderen Koepfe sehen weiter alle Zustaende; die Wertgewichte der
gezogenen Zeilen werden NICHT hochskaliert (der Effekt soll Entkorrelation sein, nicht ein anderes
Gewicht; das Gewicht ist Sache von par.4k). Zeilen ohne bekannten Ausgang bleiben wie bisher draussen.
**Arme (Klasse rest, ohne Beimischung, Seeds 1 und 2, sonst Rezept M1, aber 4 Epochen mit
Epochen-Checkpoints bei unveraendertem lr_t_max 12, weil der Kopf je Epoche weniger Zeilen sieht):**
`sub4` q = 1/4 und `sub16` q = 1/16. Vor dem Lauf misst der Bau die Zahl der Partien und die Zustaende je
Partie im g1-Fenster (n, Grundmenge, Einheit ins Artefakt); faellt bei q = 1/16 der Median unter einen
Zustand je Partie, wird q vor dem Lauf auf "mindestens ein Zustand je Partie" umgestellt und das hier
nachgetragen. **Messung und Regel:** wie M1 (Brier je Runde gegen g1, Datei-Bootstrap), dazu U-Brier
(par.4l) und Kalibrierungs-Steigung; Vergleich zusaetzlich gegen den M1-Rest-Arm in Epoche 1 und 2. Ein
Arm traegt, wenn sein bestes Epochen-Checkpoint gegen den besten M1-Rest-Checkpoint in keiner Runde
signifikant schlechter und in mindestens einer signifikant besser ist. Kombination mit M1b erst, wenn
beide einzeln gemessen sind (eine Aenderung je Arm). Vorauswahl ohne Mehrfachkorrektur, wie M1.
**Bau M1c (2026-12-01, Agent, nicht committet):** Partiegrenzen ohne Cache-Neubau aus der
Zeilenreihenfolge rekonstruiert (`margin_dist.reconstruct_game_index`: neue Partie, wo `rounds` faellt
oder abs(M*) wechselt; der Monolith legt Zeilen ungemischt in Datei- und Record-Reihenfolge ab, Code
gelesen `corpus_dataset.py:1607`, `build_cache_parallel.py` merge). Eine seltene Verschmelzung zweier
Partien ist fuer die Entkorrelation harmlos; gemessen wird sie vor dem Lauf mit
`tools/probes/game_boundary_heuristic_probe.py` gegen die echte game_id (Val-Liste). Nenner des
Wertverlusts = maskierte Gewichtssumme (Koordinator-Entscheid): der Wertterm bleibt je Batch ein Mittel
ueber die gezogenen Zeilen und behaelt seine Groesse neben der Policy, im Einklang mit "kein anderes
Gewicht". Flag `--margin-value-subsample-q` (Default 1 = bitgleich). Hinweis: train.py wurde
waehrend der laufenden M1b-Kette geaendert; die Folgelaeufe lesen den neuen Stand, das Verhalten bei
q = 1 ist per Unit-Test bitgleich.

## par.4k Verlustgewichte der Koepfe (registriert 2026-12-01, VOR jedem Lauf; nach M1)

Nutzer 2026-12-01: *"woher wissen wir eigentlich ob das value weight und point weight richtig gewaehlt
sind?"*, *"ist aber erst dann relevant wenn er nicht schon ueberangepasst ist oder?"*, *"sprich
eigentlich ist das value weight ein klassisches optimierungsproblem"*, *"nimm das selbstregelnde
verfahren als arm mit auf"*.

**Ausgangslage (gelesen):** `VALUE_WEIGHT` 0,2 und `POINTS_WEIGHT` 0,5 (`config.py:108-120`; 0,2 seit
2026-07-17 wegen Ueberanpassung des Wertkopfs eines v8-Netzes). Einzige Messung
`PREREG_task_d_weights.md` (2026-08-10, 2D-Netz v21, WDL): value_weight 0,4 nicht besser (208:192), 0,8
schlechter (92:108), points_weight 0,25 SPRT H0; gilt fuer die 2D/WDL-Aera. Fuer das Entity-Netz und den
Margin-Kopf (Kreuzentropie ueber 111 Bereiche, andere Groessenordnung als ueber 2 Klassen) ungemessen.

**Vorbedingung (aus M1, vor dem Lauf zu lesen):** Verlauf des Val-Briers ueber die Epochen, Abstand
Train- zu Val-Verlust des Margin-Kopfs, Policy-Fehler gegen g1. Ist der Kopf schon in Epoche 1
ueberangepasst, ist mehr Gewicht keine Antwort (dann Daten, Dosispruefung im g2-Fenster); der Sweep
laeuft dann nur auf der kleinen Seite des Gewichts.

**Arme (offline, Kaltstart nach dem M1-Rezept, 2 Epochen, 2 Seeds):**
- **Sweep:** Gewicht des Margin-Kopfs 0,05 / 0,1 / 0,2 / 0,5 / 1,0 (Punkte-Gewicht fest 0,5).
- **Selbstregelnd (Nutzer-Auftrag):** Gewichte je Kopf werden im Training gelernt statt gesetzt, Bauform
  Unsicherheits-Gewichtung (Kendall, Gal, Cipolla 2018: je Kopf ein lernbarer Log-Varianz-Parameter s_i,
  Verlust Summe exp(-s_i) L_i + s_i; fuer Kreuzentropie-Koepfe die entsprechende Form); Alternative
  GradNorm (Chen et al. 2018) nur, wenn die Unsicherheits-Form instabil ist. Gilt fuer Wert-, Punkte- und
  Gegnerpunkte-Kopf; die Policy bleibt Bezugsgroesse mit Gewicht 1. Die gelernten Gewichte werden je
  Epoche ins Manifest geschrieben.
- **Selbstregelnd je Runde (registriert 2026-12-01, VOR dem Bau; Nutzer: *"Macht es evtl auch Sinn
  waehrend dem Training rundenbasiert das value weight zu (auto)tunen?"*, *"Ja mach das"*).** Grund
  (Herleitung aus par.10.26/10.28, nicht gemessen): R1/R2 sind schon in Epoche 1 ueberangepasst, R5
  verbessert sich noch in Epoche 2; ein einziges Gewicht ist ein Kompromiss. **Form:** zusaetzlich zum
  Kopfgewicht des Arms "selbstregelnd" je Runde r = 1..5 ein lernbarer Parameter s_r, Wertverlust
  Summe_r exp(-s_r) L_r + s_r, L_r = Mittel des Wertverlusts ueber die Zeilen der Runde r im Batch (Runden
  ohne Zeile im Batch tragen nichts bei); s_r startet bei 0 (bitgleich zum Kopfgewicht allein im ersten
  Schritt). Erwartete Richtung (Annahme, Pruefgroesse): hoher Restverlust in R1 -> grosses s_R1 ->
  kleines Gewicht; die gelernten exp(-s_r) je Epoche ins Manifest. **Vorbehalt:** die Form gewichtet nach
  Rauschen, nicht nach Ueberanpassung; ob beides zusammenfaellt, zeigt der Vergleich der gelernten
  Gewichte mit dem Train-Val-Abstand je Runde. **Zeitpunkt:** erst NACH M1c und auf der dann besten Form
  (mixflat, M1c oder deren Kombination), eine Aenderung je Arm. **Arm:** 2 Seeds, Kaltstart, sonst Rezept
  der Basisform. **Regel:** wie der Arm "selbstregelnd": uebernommen, wenn er gegen die Basisform UND gegen
  den Kopfgewicht-Arm weder im Policy-Fehler noch im Brier oder U-Brier einer Runde signifikant schlechter
  und in mindestens einer Runde signifikant besser ist; offline nur Vorauswahl, Uebernahme in die Linie
  per gespiegelter Arena (Stammdatei par.7a).
- **Bedingter Folgearm: abgekoppelte Ausgabebloecke je Runde (registriert 2026-12-01, VOR dem Bau;
  Nutzer: *"4 trainierte aux Koepfe fuer margin, jeder nur trainiert auf Runde 1,2, 3 oder 4. Sie
  beeinflussen den Rumpf nicht"*, praezisiert *"Ich haette nicht den ganzen Rumpf abgeschirmt in Runde
  1-4. Einfach den value weight rundenbasiert gewichtet"*, *"Ja trag das ein"*).** Gedanke: trennen, was
  der Rumpf lernt (rundengewichteter Wertverlust, Arm davor), von dem, was das Blatt liest. **Form:** der
  Margin-Kopf bekommt vier zusaetzliche Ausgabebloecke fuer R1-R4 (je 111 Bereiche), gerechnet auf den
  vom Rumpf ABGEKOPPELTEN Features (stop-gradient am Kopfeingang); Block r wird nur auf Zeilen der Runde r
  mit vollem Gewicht trainiert und gibt keinen Gradienten in den Rumpf. Der bisherige Ausgang bleibt am
  Rumpf und traegt den rundengewichteten Verlust. In der Suche liest ein Blatt in Runde r = 1..4 den Block
  r, in R5 den bisherigen Ausgang (nativer Pfad: Runde aus dem Zustand, mit M2 zu bauen). Gefuehrt als
  Erweiterung des bestehenden Margin-Kopfs (Regel "keine neuen Koepfe" erlaubt das Weiterentwickeln;
  rechnerisch ein eigener Parametersatz). **Ausloeser (sonst entfaellt der Arm):** im Arm "selbstregelnd je
  Runde" sind die gelernten Gewichte exp(-s_r) fuer R1-R4 klein UND der Brier in mindestens einer von R1-R4
  signifikant schlechter als in der Basisform. **Basis:** dieselbe Form wie der Arm davor (Beimischung,
  ggf. Stichprobe; die abgekoppelten Bloecke lernen das Zielrauschen sonst genauso auswendig). **Arm:** 2
  Seeds, Kaltstart. **Regel:** uebernommen, wenn er gegen den Arm "selbstregelnd je Runde" in R1-R4 im
  Brier oder U-Brier signifikant besser und in keiner Runde und im Policy-Fehler nicht signifikant
  schlechter ist; offline nur Vorauswahl, Uebernahme per gespiegelter Arena (Stammdatei par.7a).
**Messgroessen:** auf dem festen Tessa-Val-Satz getrennt Policy-Fehler (Policy-Val) und Brier je Runde
gegen den reinen Ausgang, gepaart gegen den Bestand (0,2) mit Datei-Bootstrap, Seeds gepoolt.
**Wahl (Regel):** liegen die Minima von Policy-Fehler und Brier im selben Gewichtsbereich, dieser
Bereich; sonst der Punkt auf der Pareto-Front, an dem keiner der beiden Fehler signifikant schlechter ist
als sein eigenes Bestes, bei Konflikt Vorrang fuer den Policy-Fehler (Projektgedaechtnis: Policy-Metriken
sagten die Arena besser voraus als Wertmetriken; UNGEPRUEFT fuer das Entity-Netz). Der selbstregelnde Arm
wird uebernommen, wenn er gegen den besten Sweep-Punkt in keiner der beiden Groessen signifikant
schlechter ist (dann entfaellt das Handgewicht). Offline ist nur Vorauswahl; vor Uebernahme in die Linie
eine gespiegelte Arena nach Stammdatei par.7a.

## par.4l Offline-Metrik fuer E[u] (registriert 2026-12-01, VOR jeder Rechnung damit)

**Anlass (Nutzer 2026-12-01: *"Dann ueberleg dir eine offline Metrik fuer E[u]"*):** der Brier misst nur
V_P = P(x_eff > 0). Nach dem Grundsatzentscheid (par.4j) ist E[u] der Suchwert; fuer ihn gab es bisher
keine Offline-Groesse. Benannter Nutzniesser: die Formwahl nach M1 (par.10.26) und die Wahl zwischen
P und E[u] vor M3/M4.

**Definitionen.** u(x) = 1/(1 + exp(-0,25 x)) - 0,5, x_eff = M*, Gleichstand als M* = +/-1 zugunsten
des Startspielersteins (Code-Konvention, Nutzer-Entscheid par.10.27). Realisierter Nutzen je Zustand u_real = u(x_eff des echten Endes, Sicht des
Ziehers); vorhergesagt E[u] = Summe p_k u(m_now + k) beim Rest-Arm bzw. Summe p_k u(k) beim End-Arm.

**Primaere Groesse U-Brier** = mittlerer quadratischer Fehler (E[u] - u_real)^2 je Runde R1-R5.
Eigenschaft (Herleitung): fuer u = Stufenfunktion +/-0,5 ist U-Brier exakt der heutige Brier von V_P;
die Groesse VERALLGEMEINERT also die bisherige Metrik, statt sie zu ersetzen. Der quadratische Fehler
ist eine strikt proper Bewertung fuer den Erwartungswert: ein Netz senkt ihn nur, indem sein E[u] naeher
am wahren bedingten Erwartungsnutzen liegt.

**Referenz fuer WDL-Netze (g1, Arm A):** ein WDL-Netz hat kein E[u]. Es bekommt sein BESTES E[u] aus
p: pro Runde eine isotone Regression u_real auf p, kreuzangepasst ueber Val-Dateien (2 Haelften, Fit auf
der einen, Bewertung auf der anderen, Dateizuordnung fest per Seed 20261201). So misst die Differenz
Margin-Arm minus g1 genau die Information UEBER die Siegwahrscheinlichkeit hinaus, die der Margin-Kopf
traegt; kein Arm wird durch eine schlechte Abbildung benachteiligt. Dieselbe kreuzangepasste Abbildung
auch fuer V_P der Margin-Arme berichten (Kontrolle: traegt E[u] mehr als das eigene V_P?).

**Zusaetzlich berichtet:** (1) Skill je Runde gegen die Konstante (mittleres u_real der Runde); (2)
Kalibrierung: Steigung der Regression u_real auf E[u] (1 = kalibriert, < 1 = zu scharf), 10
Zuverlaessigkeitsklassen, ECE-Analogon; (3) nur zwischen Margin-Formen: RPS (Ranked Probability Score)
der ganzen Verteilung gegen den realisierten Rest, er belohnt Treffer NAHE am echten Wert und ist damit
die Verteilungsgroesse, die "Punkte nicht binaer verschluesseln" am direktesten misst; dazu NLL.

**Grundmenge und Statistik wie M1:** Tessa-Val-Satz (150 Dateien), Zeilen mit `wdl_outcome >= 0` und
`value_weights > 0`, Seeds gepoolt, 95-%-CI Perzentil-Bootstrap mit der Val-Datei als Block (1.000
Ziehungen, Seed 20261201). Einheit U-Brier: quadratischer Nutzenfehler je Zustand, Wertebereich von u
(-0,5, 0,5).

**Grenzen (vorab benannt):** (a) u_real traegt das Glueck der restlichen Partie; das trifft alle Arme
gleich, der Vergleich ist gepaart. (b) Tessa-Partien, nicht Partien der Entity-Linie: Offline ist
VORAUSWAHL, ueber die Uebernahme entscheidet die Arena (Stammdatei par.7a). (c) Die Suche braucht vor
allem die richtige REIHENFOLGE der Geschwister; die Metrik misst den Fehler je Zustand, nicht das
Ranking unter Geschwistern. Ein Geschwister-Ranking ist auf Val-Records nicht messbar (je Zustand nur
ein gespielter Zug).

**Regel fuer die Formwahl (ENTSCHEIDET nichts allein):** eine Margin-Form gilt offline als tragfaehig,
wenn ihr U-Brier in keiner Runde R1-R5 signifikant schlechter ist als g1 mit kreuzangepasstem E[u] aus
p. Unter tragfaehigen Formen gewinnt die mit dem niedrigsten gepoolten U-Brier R1-R5; Gleichstand
(CIs ueberlappen) entscheidet der RPS. Erste Anwendung: die acht M1-Checkpoints (par.10.26) nachrechnen,
BEVOR eine neue Form trainiert wird.

**Bau:** `tools/checkpoint_val_eval.py --dump-predictions` schreibt zusaetzlich `value_eu`, `margin_eff_final`,
`margin_now` und (Margin-Netze) die Verteilung als float16; neues Werkzeug `tools/eu_offline_metric.py`
rechnet aus den Dumps. Nicht gebaut.

## par.10 Ergebnis

### par.10.22 Ast M: M0 Daten und Cache (2026-12-01; Agent, Zahlen vom Koordinator am Artefakt geprueft)

Werkzeug `tools/probes/margin_dist_count.py`, Artefakt `evaluations/artifacts/margin_dist_count_g1.json`
(292,4 s, 6 Arbeiter, ohne Fremdlast). Grundmenge: Records mit bekanntem Ausgang und value_weights > 0
im g1-Fenster (2.000 Dateien Train- plus Val-Liste), n = 3.838.506 von 3.912.475 Records; Einheit Punkte
je Zustand, Sicht des Ziehers. Kontrollen: Vorzeichen(M*) ungleich Sieger 0; player ungleich
current_player 0.

| Runde | n | M* P0,5/P5/P50/P95/P99,5 | Rest P0,5/P5/P50/P95/P99,5 | Gleichstand | ungeklemmt anderer Sieger | Anteil abs(Rest) > 50 |
| --- | --- | --- | --- | --- | --- | --- |
| R1 | 622.494 | -54/-33/1/34/54 | -53/-33/0/34/54 | 0,0196 | 0,0224 | 0,0153 |
| R2 | 861.171 | -54/-33/1/33/54 | -53/-33/0/34/54 | 0,0197 | 0,0226 | 0,0153 |
| R3 | 862.058 | -53/-33/1/33/53 | -51/-32/0/33/52 | 0,0197 | 0,0227 | 0,0112 |
| R4 | 844.311 | -53/-33/1/33/53 | -47/-30/0/30/47 | 0,0197 | 0,0223 | 0,0064 |
| R5 | 648.472 | -53/-33/1/34/54 | -39/-24/0/24/38 | 0,0194 | 0,0222 | 0,0010 |

Rand **R = 55** (111 Bereiche): kleinste runde Zahl ueber dem groessten Betrag von P0,5..P99,5 des Rests
(54 in R1/R2); mit 50 laegen in R1/R2 1,5 Prozent der Zustaende im Rand. Rund 2,2 Prozent der Zustaende
haetten mit der ungeklemmten Margin einen anderen Sieger: die geklemmte Quelle fuer M* ist noetig.
Cache-Schluessel ohne Knopf unveraendert (Train 12336db4c86e, Val d2519008a1c3); mit
`MOSAIC_CACHE_MARGIN_DIST=1` Train d4872bcafb95 (gebaut, 1.850 Bloecke plus Merge, 1.243,8 s, 6 Arbeiter;
TEILWEISE NEBEN BUILD-LAST gemessen, ca. 14:57-15:00, keine Planungsgroesse), Val 838a7663841f (noch nicht
gebaut). Code (nicht committet): Kopf `--value-head margin` mit `--margin-target rest|end` und
`--margin-leaf-mode p|eu`, 17 Unit-Tests. M1-Ergebnis: par.10.26.

### par.10.26 Ast M: M1 nicht bestanden, Form muss sich aendern (2026-12-01; Koordinator)

Laeufe: vier Kaltstarts nach `models/entity_margin_m1.recipe.json` (Kette `tools/chains/entity_margin_m1.ps1`,
Train-Monolith d4872bcafb95), je 2 Epochen. Auswertung `tools/checkpoint_val_eval.py` (409,1 s Wanduhr, GPU,
Artefakt `evaluations/artifacts/entity_margin_m1_eval.json`, Dumps `entity_margin_m1_preds/`) und
`tools/margin_m1_analysis.py` (Artefakt `entity_margin_m1_analysis.json`). Grundmenge: Tessa-Val-Satz
(150 Dateien), Zeilen mit `wdl_outcome >= 0` und `value_weights > 0`, n = 302.995 Zeilen je Checkpoint
(Seeds gepoolt 605.990); Einheit Brier = mittlerer quadratischer Fehler je Zustand von p = V_P gegen den
reinen Ausgang; Differenz Arm minus g1 (`alphazero_entity-g1k_brierbest.pth`), 95-%-CI Bootstrap ueber
Val-Dateien.

| Arm, Epoche | R1 | R2 | R3 | R4 | R5 |
| --- | --- | --- | --- | --- | --- |
| g1 (absolut) | 0,24241 | 0,22910 | 0,21099 | 0,17569 | 0,11323 |
| rest ep1 | +0,00284 [+0,00100, +0,00441] | +0,00277 [+0,00012, +0,00544] | +0,00005 [-0,00328, +0,00340] | -0,00356 [-0,00674, -0,00071] | -0,00420 [-0,00713, -0,00127] |
| rest ep2 | +0,00916 [+0,00624, +0,01189] | +0,01359 [+0,01000, +0,01703] | +0,00839 [+0,00439, +0,01223] | +0,00241 [-0,00136, +0,00599] | -0,00683 [-0,00962, -0,00401] |
| end ep1 | +0,00509 [+0,00317, +0,00686] | +0,00502 [+0,00263, +0,00741] | +0,00230 [-0,00050, +0,00531] | -0,00195 [-0,00440, +0,00078] | -0,00168 [-0,00418, +0,00082] |
| end ep2 | +0,01422 | +0,01860 | +0,01076 | +0,00508 | -0,00210 [-0,00505, +0,00094] |
| A ep1 (par.4e, nur berichtet) | -0,00041 | -0,00068 | +0,00027 | -0,00027 | -0,00072 (alle CIs schliessen 0 ein) |

**Verdikt nach der M1-Regel: nicht bestanden** (beide Epochen: eine Runde signifikant schlechter, R1/R2).
Lesart "besser in R3-R5" ist dabei erfuellt (rest ep1 R4 und R5, rest ep2 R5). Nach dem Grundsatzentscheid
(par.4j) heisst das NICHT Abbruch, sondern: andere Form.

Nebenbefunde: (1) Rest schlaegt End in jeder Runde und Epoche, Klasse `rest` bleibt primaer. (2)
Kalibrierung (Platt a, ECE; a < 1 = zu scharf): g1 0,889/0,0207, rest ep1 0,849/0,0275, rest ep2
0,659/0,0615, end ep2 0,603/0,0731. Der Margin-Kopf ist ueberzuversichtlich, in Epoche 2 stark; die
Zuverlaessigkeitsklassen von rest ep1 liegen unter p = 0,5 zu tief (p 0,15 -> Siegquote 0,198; p 0,25 ->
0,308). (3) Epoche 2 verschlechtert R1-R4 deutlich, R5 verbessert sich weiter: dasselbe Auswendiglern-Muster
wie beim WDL-Kopf (Afterburner, par.4e), hier staerker. Das ist das Ueberanpassungssignal, auf das par.4k
wartet. Herleitung, nicht gemessen: frueh ist der Rest breit und verrauscht, eine 111-Bereiche-
Kreuzentropie gegen einen einzelnen Ganzzahl-Treffer belohnt dort scharfe Verteilungen, die nicht
generalisieren; spaet ist der Rest schmal und der Kopf profitiert von der Zusatzinformation.
Nutzer 2026-12-01: *"In r1 und r2 wird sich bei der margin nicht viel tun. Liegt in der Natur des
spiels"*. Gedeckt durch M0 (par.10.22): die Rest-Verteilung ist in R1 und R2 gleich breit (P5/P95
-33/34 in beiden, R5 -24/24). Folgerung (Herleitung): in R1/R2 soll der Kopf nahe an der Prior-
Verteilung bleiben und sie nur leicht verschieben; die Verschlechterung dort ist Ueberzuversicht
(Rauschen), keine fehlende Information. Eine neue Form zielt deshalb auf Regularisierung, die das
Netz selbst regelt (Verlustgewicht/selbstregelnder Arm par.4k, frueher Stopp), nicht auf eine
handgesetzte Rundenbreite (Nutzer: "weg mit den kruecken"). Die M1-Regel bleibt unveraendert.
Offen (CPU, noch nicht gelaufen): Cache-Gegenprobe `margin_dist_count.py --cache-check`.

### par.10.27 U-Brier (par.4l) auf den M1-Checkpoints: keine Form tragfaehig, Information da, Kalibrierung nicht (2026-12-01; Agent, Verdikt vom Koordinator am Artefakt geprueft)

Werkzeuge `tools/checkpoint_val_eval.py --margin-fields` (Artefakt `evaluations/artifacts/entity_margin_m1_eval_eu.json`,
401,8 s Wanduhr, GPU, Dumps `entity_margin_m1_preds_eu/`) und `tools/eu_offline_metric.py` (Artefakt
`entity_margin_m1_eu_metric.json`, 31,0 s). Grundmenge wie M1: 302.995 Zeilen je Checkpoint, Seeds gepoolt;
Einheit U-Brier = quadratischer Nutzenfehler je Zustand. g1 bekommt sein E[u] per kreuzangepasster
isotoner Abbildung aus p.

| U-Brier, Arm minus g1 | R1 | R2 | R3 | R4 | R5 | R1-5 |
| --- | --- | --- | --- | --- | --- | --- |
| g1 (absolut) | 0,16831 | 0,15747 | 0,14167 | 0,11163 | 0,05878 | 0,13055 |
| rest ep1 | +0,00386 [+0,00212, +0,00543] | +0,00336 [+0,00096, +0,00576] | +0,00102 (CI schliesst 0 ein) | -0,00229 [-0,00468, -0,00003] | -0,00243 [-0,00406, -0,00084] | +0,00083 [-0,00065, +0,00230] |
| rest ep2 | +0,00968 | +0,01295 | +0,00868 | +0,00216 (0 eingeschlossen) | -0,00499 [-0,00663, -0,00338] | +0,00625 |
| end ep1 | +0,00585 | +0,00528 | +0,00242 (0 eingeschlossen) | -0,00132 (0 eingeschlossen) | -0,00124 (0 eingeschlossen) | +0,00233 |

**Verdikt nach par.4l: keine Margin-Form offline tragfaehig** (jede in R1/R2 signifikant schlechter;
`rule_par4l` im Artefakt). Gleiches Muster wie der Brier (par.10.26).

**Tragender Nebenbefund:** das rohe E[u] ist schlechter als das isoton nachkalibrierte EIGENE V_P
(rest ep1 +0,00159 [+0,00058, +0,00248], gepoolt), und dieses isotone V_P ist gegen g1 in R4/R5
signifikant besser (-0,00302 / -0,00316) und gepoolt nicht schlechter (-0,00076 [-0,00180, +0,00033]).
Kalibrierungs-Steigung von E[u] (OLS u_real auf E[u], 1 = kalibriert): rest ep1 R1 0,577, R2 0,717,
R3 0,804, R4 0,914, R5 1,029; g1 (isoton) 0,935-0,998. Lesart (Herleitung): die Information steckt im
Kopf, sie ist in fruehen Runden stark ueberzuversichtlich ausgegeben. Damit zielen M1b (Beimischung)
und M1c (Entkorrelation) auf das richtige Problem; eine gelernte Kalibrierung (z.B. Temperatur je
Runde, am Val-Satz angepasst) waere ein dritter Weg, nicht registriert.

**Abweichung Gleichstand:** par.4j schreibt x_eff = M* +/- 0,5, der Code setzt bei Gleichstand M* = +/-1
(`corpus_dataset.effective_margin_of_step`, `margin_dist.margin_target_bins`, `neural_net._margin_value`);
gerechnet wurde nach dem Code. Betroffen 21.252 Zeilen mit abs(M*) = 1 (Gleichstaende und echte +/-1
ungetrennt). ENTSCHIEDEN (Nutzer 2026-12-01: *"Code lassen"*): fuer den Margin-Kopf (Ast M) gilt die
Code-Konvention, Gleichstand = M* +/-1 zugunsten des Startspielersteins, weil das ganzzahlige Raster
+/-0,5 nicht darstellen kann; das Vorzeichen bleibt das des Siegs.


### par.10.28 Ast M: M1b traegt, mixflat Epoche 1 besteht die M1-Regel (2026-12-01; Koordinator)

**Laeufe:** vier Kaltstarts nach par.4j/M1b (Klasse rest, Seeds 1 und 2, sonst Rezept M1, 2 Epochen),
Kette `tools/chains/entity_margin_m1b.ps1`, Manifeste `models/manifest_train_entity-marginmix*`.
**Auswertung:** `tools/checkpoint_val_eval.py --margin-fields` auf g1, M1-Rest und beiden Mischarmen
(je Epoche 1 und 2), Artefakt `evaluations/artifacts/entity_margin_m1b_eval_eu.json` (966 s Wanduhr,
CPU mit 8 Threads neben dem M1c-Training auf der GPU, Laufzeit damit gebremst); Nachrechnung
`tools/margin_m1_analysis.py` (`entity_margin_m1b_analysis.json`) und `tools/eu_offline_metric.py`
(`entity_margin_m1b_eu_metric.json`). Beide Werkzeuge kennen dafuer die Arme mixflat/mixE/sub4/sub16 und
den Vergleich gegen den M1-Rest-Arm derselben Epoche (Erweiterung 2026-12-01, Tests gruen).
**Grundmenge, n, Einheit:** Tessa-Val-Satz `data/window_entity_g1_k12_val.txt`, 150 Dateien, Zeilen mit
wdl_outcome >= 0 und value_weights > 0, je Runde; Seeds einer Gruppe gepoolt (Summe/Summe); Einheit
mittlerer quadratischer Fehler je Zustand; CI = Perzentil-Bootstrap, Block = Val-Datei, 1000 Ziehungen.

Brier (V_P gegen den Ausgang), Differenz Arm minus g1, Epoche 1 (`*` = CI ganz ueber 0, `+` = ganz unter 0):

| Arm | R1 | R2 | R3 | R4 | R5 |
|---|---|---|---|---|---|
| rest (M1) | +0,00284 * | +0,00277 * | +0,00005 | -0,00356 + | -0,00420 + |
| mixflat (lambda 0,5) | +0,00115 | +0,00090 | -0,00127 | -0,00375 + | -0,00375 + |
| mixE (0,9/0,8/0,6/0,4/0,3) | +0,00183 * | +0,00145 | -0,00074 | -0,00344 + | -0,00340 + |

- **M1b-Regel:** mixflat gegen den M1-Rest-Arm in Epoche 1 in keiner Runde signifikant schlechter,
  signifikant besser in R1-R3 (-0,00169 [-0,00259; -0,00074], -0,00187, -0,00132); in Epoche 2 in allen
  fuenf Runden besser. **Die Beimischung traegt.**
- **mixE als Profil gelesen:** gegen den Rest-Arm in Epoche 1 besser in R1/R2, aber in R5 signifikant
  schlechter (+0,00080 [+0,00009; +0,00148]); gegen g1 in R1 signifikant schlechter. Das Profil E schlaegt
  die flache Mischung nicht: in keiner Runde ist mixE besser als mixflat (nur abgelesen, kein eigener
  Bootstrap-Vergleich mixE gegen mixflat).
- **M1-Regel gegen g1:** **mixflat Epoche 1 besteht** (keine Runde schlechter, R4/R5 besser). Nach der
  Regel ist mixflat ep1 die Kandidatenform fuer M3. Epoche 2 besteht bei keinem Arm (R1/R2 schlechter),
  die Ueberanpassung bleibt, ist aber gegen den Rest-Arm stark gedaempft (R2 Epoche 2: +0,00373 statt
  +0,01359 gegen g1).
- **Kalibrierung (Platt-Steigung, gepoolt, Epoche 1):** mixflat 0,891, mixE 0,887, rest 0,849, g1 0,889.
- **U-Brier (par.4l), roh E[u] gegen g1 (isotonisch kreuzangepasst):** mixflat ep1 R1 +0,00233 *, R2
  +0,00181, R3 -0,00013, R4 -0,00248 +, R5 -0,00220 +, gepoolt -0,00006 [-0,00153; +0,00138]. Nach der
  par.4l-Regel weiter "keine Form offline tragfaehig", allein wegen R1. Die isotonische Abbildung des
  EIGENEN V_P von mixflat ep1 ist dagegen in keiner Runde schlechter als g1 und in R4, R5 und gepoolt
  signifikant besser (gepoolt -0,00113). Kalibrierungs-Steigung des rohen E[u] je Runde: 0,63 / 0,75 /
  0,83 / 0,93 / 1,04 (M1-Rest: 0,58 / 0,72 / 0,80 / 0,91 / 1,03).

**Lesart (Herleitung, nicht gemessen):** die Beimischung behebt die Ueberzuversicht im binaeren Teil
(V_P, Brier), aber kaum in der Form des E[u] frueher Runden; Teil (ii) der Kreuzentropie haengt weiter am
echten Ende. Genau dort setzt M1c an (Entkorrelation statt Zielmischung). **Naechster Schritt nach
par.4j:** M1c messen (laeuft), dann Kombination M1b x M1c als eine weitere Aenderung; M3 mit
mixflat-Form erst, wenn die Kombination gemessen ist oder M1c nicht traegt.
**Pruefsonden vor M1c (2026-12-01):** Zustaende je Partie im g1-Trainingsfenster Median 199 (P5 144,
P95 213), n = 18.500 Partien, `entity_states_per_game_g1.json`; bei q = 1/16 Median 12,4 Zustaende je
Partie, keine Umstellung. Partiegrenzen-Rekonstruktion gegen die echte game_id (Val-Liste): 1.499 von
1.499 Grenzen, 0 falsch (`game_boundary_heuristic_val.json`). Margin-Caches zeilengleich zur
Nachrechnung, 0 Abweichungen (`margin_dist_cache_check.json`).

### par.10.29 Ast M: M1c traegt knapp (sub4), schlaegt mixflat aber nicht; Stichprobe kostet R5 (2026-12-01; Koordinator)

**Laeufe:** vier Kaltstarts nach par.4j/M1c (Klasse rest, ohne Beimischung, Seeds 1 und 2, 4 Epochen,
lr_t_max 12), Kette `tools/chains/entity_margin_m1c.ps1`, Manifeste `models/manifest_train_entity-marginsub*`
(Wanduhr 940-1256 s je Lauf, GPU). **Auswertung:** `checkpoint_val_eval.py --margin-fields` auf g1,
M1-Rest ep1/ep2, mixflat ep1 und allen M1c-Epochen (23 Checkpoints, GPU), Artefakte
`entity_margin_m1c_eval_eu.json`, `entity_margin_m1c_analysis.json`, `entity_margin_m1c_eu_metric.json`.
Grundmenge, n, Einheit und Bootstrap wie par.10.28. Bestes Epochen-Checkpoint je Arm nach gepooltem Brier
R1-R5 (Seeds gepoolt): rest ep1 0,19753, mixflat ep1 0,19654, sub4 ep2 0,19750, sub16 ep2 0,19706.

Brier, bestes Checkpoint gegen den besten M1-Rest (ep1), Differenz (`*` CI ganz ueber 0, `+` ganz unter 0):

| Arm | R1 | R2 | R3 | R4 | R5 |
|---|---|---|---|---|---|
| sub4 ep2 | +0,00085 | +0,00057 | -0,00050 | -0,00001 | -0,00125 + |
| sub16 ep2 | -0,00184 + | -0,00202 + | -0,00199 | +0,00070 | +0,00386 * |

- **M1c-Regel:** sub4 traegt formal (keine Runde schlechter, R5 besser, CI [-0,00250; -0,00008]); sub16
  traegt nicht (R5 signifikant schlechter). Nachrechnung mit eigenem Skript auf den Artefakt-Summen
  (Bootstrap-Seed 20261201, 1000 Ziehungen, Block Val-Datei), nicht im Werkzeug.
- **Gegen g1 (M1-Regel):** sub16 ep2 in allen Runden nicht unterscheidbar (besteht als "nicht
  unterscheidbar"); sub4 ep2 in R1/R2 signifikant schlechter (+0,00369, +0,00334), besteht nicht.
- **Gegen mixflat ep1:** kein M1c-Checkpoint besser; sub16 ep2 in R1-R4 gleichauf, R5 schlechter (+0,00340
  [+0,00167; +0,00523]); sub4 ep1 in R4/R5 schlechter. **mixflat ep1 bleibt die beste Form.**
- **Muster:** die Stichprobe wirkt gegen das fruehe Auswendiglernen (sub16 bis Epoche 2 in R1/R2 ohne
  Abstand zu g1, Platt-Steigung ep1 0,989 / ep2 0,911 gegen rest ep1 0,849), aber R5 lernt langsamer (sub16
  ep1 R5 +0,01095 gegen g1). Kalibrierungs-Steigung des rohen E[u] in R1: sub16 ep2 0,67, mixflat ep1 0,63,
  sub4 ep2 0,56. U-Brier nach par.4l: weiter keine Form tragfaehig (roher E[u] in R1 ueber g1).

**Lesart (Herleitung, nicht gemessen):** R5-Zustaende tragen ein fast entschiedenes, rauscharmes Ziel;
dort kostet die Stichprobe nur Beispiele, ohne zu entkorrelieren, was sich lohnt. Das passt zur
rundengewichteten Form in par.4k: frueh weniger, spaet voll. Ein q je Runde (klein in R1/R2, 1 in R5) ist
eine naheliegende Form, NICHT registriert. **Naechster Schritt nach par.4j:** Kombination M1b x M1c als
eine Aenderung, mixflat plus sub4 (der tragende M1c-Arm), 2 Seeds, 4 Epochen; Messung gegen mixflat ep1.
