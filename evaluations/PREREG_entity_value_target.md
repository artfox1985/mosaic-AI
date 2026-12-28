<!-- STATUS: ENTSCHIEDEN | Frage: Welches Wertziel traegt den besseren Wertkopf der Entity-Linie: lambda je Runde oder eine Margin-Verteilung mit E[u] als Suchwert? | Beleg: Margin-Verteilung mit E[u]: lam03a1 (lambda 0,3, q 1/4, A1-Bloecke nachtrainiert) schlaegt g1 gespiegelt, Margin +7,35 je Partie, Block-z +2,14, und wird Erzeuger von g2 (par.10.37); Weg dorthin par.10.26-10.36. Folgearbeiten M4-M6 und Wiedervorlagen im Fahrplan der Stammdatei par.6c (Abschluss 2026-12-02). -->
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
**Bau M1c (2026-12-01, Agent):** Partiegrenzen ohne Cache-Neubau aus der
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

**lambda-Variation auf mixsub4 (registriert 2026-12-02, VOR dem Lauf; Nutzer: *"Ja, beides einplanen"*):**
lambda = 0,5 von mixflat war gesetzt, nicht gemessen. Arme `lam03` und `lam07`: wie mixsub4, lambda 0,3 bzw. 0,7
in allen Runden, 2 Seeds; Rezept `models/entity_margin_lamvar.recipe.json`, Kette
`tools/chains/entity_margin_lamvar.ps1`. **Regel:** ein Arm loest mixsub4 ab, wenn sein bestes
Epochen-Checkpoint gegen mixsub4 ep2 in keiner Runde signifikant schlechter und in mindestens einer
signifikant besser ist (Brier oder U-Brier, Datei-Bootstrap wie par.10.28); berichtet wird auch die
Kalibrierungs-Steigung je Runde und die Epoche des Brier-Minimums. Reihenfolge der Nacht (Nutzer: A1/A2
sind die aussichtsreichsten): Sweep Teil 1 (0,1, 0,5), dann A1/A2, dann Sweep Teil 2 (0,05, 1,0), dann
lambda-Variation.

**Notiert, nicht geplant: Temperatur je Runde (2026-12-01).** Nachtraegliche Kalibrierung
`softmax(logits / T_r)` mit 5 auf zurueckgehaltenen Daten angepassten Zahlen T_r. Wuerde die gemessene
fruehe Ueberzuversicht kaschieren (E[u]-Steigung mixflat ep1 R1 0,63, R5 1,04; par.10.28), behebt aber
nicht die Ursache. Nutzer: *"du kannst sie notieren, aber das waer wieder handcrafted. von dem wollen wir
ja weg"*. Damit keine Rueckfallebene; Kalibrierung soll aus dem Training selbst kommen (Beimischung,
Stichprobe, Gewichte je Runde).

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
  kleines Gewicht; die gelernten exp(-s_r) je Epoche ins Manifest. Achtung par.10.31: ein kleineres Gewicht
  frueher Runden machte den geteilten Kopf dort ueberzuversichtlicher; Pflicht-Pruefgroesse daher die
  Kalibrierungs-Steigung je Runde. **Vorbehalt:** die Form gewichtet nach
  Rauschen, nicht nach Ueberanpassung; ob beides zusammenfaellt, zeigt der Vergleich der gelernten
  Gewichte mit dem Train-Val-Abstand je Runde. **Zeitpunkt:** erst NACH M1c und auf der dann besten Form
  (mixflat, M1c oder deren Kombination), eine Aenderung je Arm. **Arm:** 2 Seeds, Kaltstart, sonst Rezept
  der Basisform. **Regel:** wie der Arm "selbstregelnd": uebernommen, wenn er gegen die Basisform UND gegen
  den Kopfgewicht-Arm weder im Policy-Fehler noch im Brier oder U-Brier einer Runde signifikant schlechter
  und in mindestens einer Runde signifikant besser ist; offline nur Vorauswahl, Uebernahme in die Linie
  per gespiegelter Arena (Stammdatei par.7a).
- **Bau selbstregelnd (2026-12-01, Agent):** `engine/py/loss_weighting.py`, Flag
  `--loss-weighting {fixed,uncertainty_heads,uncertainty_heads_rounds}` (Default fixed, bitgleich: Unit-Test
  gegen die Handformel und einmaliger Vergleich mit dem train.py-Stand vor dem Bau, Parameter nach 3 Adam-Schritten
  torch.equal). Entscheide: (1) EINE Form fuer alle Koepfe, exp(-s) L + s/2. Fuer Kreuzentropie ist das die
  Kendall-Form (Softmax mit Temperatur), fuer MSE die Kendall-Gauss-Form bis auf eine Verschiebung von s um ln 2;
  Gleichgewicht exp(-s) = 1/(2L). Die Kurzform exp(-s) L + s haette 1/L, also doppeltes Gewicht gegen die feste
  Policy. (2) Start s = -ln(Handgewicht) (Wert 0,2, Punkte und Gegnerpunkte 0,5): erster Schritt = Bestand, der
  Arm unterscheidet sich nur durch das Lernen von s; Start 0 waere ein Sprung auf Gewicht 1. (3) Eigene
  Adam-Gruppe ohne weight decay, gleiche LR und gleicher Cosine-Plan wie das Netz (Muster E2). (4) Je Runde:
  ABWEICHUNG vom Wortlaut oben, Rundenterme mit dem Batch-Anteil pi_r = W_r/W gewichtet, je Zeile
  exp(-(s_v + s_r)) l + (s_v + s_r)/2. Nur so ist s_r = 0 gleich dem Kopfgewicht allein (die unbeschwerte Summe
  waere rund fuenfmal so gross) und die Rundenmischung bleibt (par.10.31); Gleichgewicht je Runde
  exp(-(s_v + s_r)) = 1/(2 L_r), unabhaengig vom Anteil. s_v und s_r sind nur als Summe bestimmt; berichtet wird
  das wirksame Gewicht je Runde. Gegnerpunkte nur mit Kopf. Je Epoche `epoch_history[].loss_weights` (exp(-s),
  bei Runden `value_by_round`) und `loss_log_vars`. Val-Verluste und `val_combined` bleiben auf den Handgewichten
  (Auswahl laeuft ohnehin nach Brier). Rezept `models/entity_margin_selfreg.recipe.json` (Klassen selfregheads,
  selfregrounds auf mixsub4), Kette `tools/chains/entity_margin_selfreg.ps1`.
- **Fester Arm A1 "Rundenbloecke als Blattwert": abgekoppelte Ausgabebloecke je Runde (registriert
  2026-12-01, VOR dem Bau; Nutzer: *"4 trainierte aux Koepfe fuer margin, jeder nur trainiert auf Runde
  1,2, 3 oder 4. Sie beeinflussen den Rumpf nicht"*, praezisiert *"Ich haette nicht den ganzen Rumpf
  abgeschirmt in Runde 1-4. Einfach den value weight rundenbasiert gewichtet"*; Bedingung gestrichen,
  *"Ja, beide als feste Arme aufnehmen"*).** Gedanke: trennen, was der Rumpf lernt (rundengewichteter
  Wertverlust), von dem, was das Blatt liest. **Form:** der Margin-Kopf bekommt vier zusaetzliche
  Ausgabebloecke fuer R1-R4 (je 111 Bereiche), gerechnet auf den vom Rumpf ABGEKOPPELTEN Features
  (stop-gradient am Kopfeingang); Block r wird nur auf Zeilen der Runde r mit vollem Gewicht trainiert und
  gibt keinen Gradienten in den Rumpf. Der bisherige Ausgang bleibt am Rumpf. In der Suche liest ein
  Blatt in Runde r = 1..4 den Block r, in R5 den bisherigen Ausgang (nativer Pfad: Runde aus dem Zustand,
  mit M2 zu bauen).
- **Fester Arm A2 "Hauptkopf stuetzt sich auf die Rundenbloecke" (registriert 2026-12-01, VOR dem Bau;
  Nutzer: *"die lernen dann wirklich gut die margins ihrer runden und der echte value head kann sich
  darauf stuetzen"*).** **Form:** dieselben vier abgekoppelten Bloecke wie A1; zusaetzlich bekommt der
  Hauptausgang die vier Rundenverteilungen (abgekoppelt, ohne Gradient zurueck in die Bloecke) als weitere
  Eingabe und bildet daraus seine Vorhersage. Die Bloecke sind Lieferanten, nicht Ersatz: die Suche liest
  in allen Runden den Hauptausgang. Frage: hilft eine Rundenvorhersage als Zwischenschritt dem Hauptkopf?
- **Gemeinsam fuer A1 und A2:** gefuehrt als Erweiterung des bestehenden Margin-Kopfs (Regel "keine neuen
  Koepfe" erlaubt das Weiterentwickeln; rechnerisch ein eigener Parametersatz). **Basis:** die Form, die
  nach mixsub4 und mixqr vorne liegt (Beimischung, ggf. Stichprobe; die abgekoppelten Bloecke lernen das
  Zielrauschen sonst genauso auswendig), Hauptausgang mit dem Kopfgewicht wie die Basis; **Stichprobe der
  Bloecke (Nutzer 2026-12-01, Frage *"ob das mixsub kontraproduktiv ist da es dann weniger stellungen fuer
  jeden kopf gibt"*, Antwort *"Ja, halte das so fest"*):** jeder Block r uebernimmt das q seiner Runde aus der
  Basisform (nach par.10.31 mixsub4: gleichmaessig 1/4; mixqr traegt nicht). Begruendung (Herleitung): die wirksame Stichprobe
  eines Blocks ist die Partienzahl, Stellungen einer Partie in derselben Runde sind noch staerker
  korreliert als ueber die Partie; bei q = 1/4 und 4 Epochen sieht ein Block rund 68 Prozent seiner
  Stellungen mindestens einmal; sub16 war in R1/R2 gegen den vollen Rest-Arm nicht schlechter (par.10.29).
  Pruefgroesse: Brier-Verlauf je Block ueber die Epochen; je Arm 2 Seeds,
  Kaltstart, eine Aenderung je Arm (A1 und A2 je gegen die Basis, NICHT auf "selbstregelnd je Runde"
  gestapelt). Berichtet auch: Brier/U-Brier der Bloecke selbst je Runde gegen den Hauptausgang derselben
  Runde. **Regel:** uebernommen, wenn der Arm gegen die Basis in keiner Runde und im Policy-Fehler nicht
  signifikant schlechter und in mindestens einer Runde im Brier oder U-Brier signifikant besser ist;
  gemessen wird der Wert, den die Suche liest (A1: Bloecke in R1-R4, A2: Hauptausgang). Bestehen mehrere
  Arme der par.4k-Reihe, entscheidet der Vergleich untereinander, Kombination danach als eigener Arm.
  Offline nur Vorauswahl, Uebernahme per gespiegelter Arena (Stammdatei par.7a).
  **Bau A1/A2 (2026-12-02, Agent):** Flag `--margin-round-blocks {none,leaf,feed}`
  (Default none, bitgleich: einmaliger Vergleich mit dem train.py/neural_net.py/margin_dist.py-Stand vor
  dem Bau, Mini-Entity-Netz, 3 Adam-Schritte, Margin-Kopf mit Beimischung, Stichprobe und Wertgewicht
  sowie WDL-Kopf, alle Parameter, Ausgaenge und Verluste gleich). Nur mit `--value-head margin`,
  `--loss-weighting fixed` und Kaltstart, sonst Abbruch vor dem Datenaufbau; Zusammenspiel mit
  "selbstregelnd" nicht gebaut. Entscheide: (1) je Block ein eigener Parametersatz in der Bauform des
  Hauptausgangs (Linear 512 -> 64, ReLU, Linear -> 111); ein geteilter Block mit Rundenauswahl koppelte die
  Runden wieder (par.10.31). Die Bloecke werden zuletzt angelegt: bei A1 starten Rumpf und alle Koepfe
  wie die Basis desselben Seeds, und weil die Bloecke auf `shared.detach()` rechnen, bleiben Rumpf und
  Hauptausgang im Training bitgleich zur Basis (Unit-Test). (2) Block r: dieselbe Kreuzentropie, Maske,
  Beimischung und Stichprobe wie der Hauptausgang, Mittel ueber die Zeilen der Runde r, Gewicht
  value_weight je Block (`margin_dist.margin_round_block_loss`). (3) A1 waehlt den Block im Graphen ueber
  die Runde im Flachvektor (Index 0, `round_number / 6`, features.rs:1299; train.py prueft vor dem Lauf
  Gleichheit mit dem Feld `rounds`); `value`/`value_p`/`value_eu` sind damit der Wert der Suche,
  `margin_logits` bleibt der Hauptausgang, Zusatzausgaenge hinten: `margin_round_logits` (beide Arme),
  `margin_leaf_logits`, `value_p_main`, `value_eu_main` (A1). A2: Hauptausgang-Eingang 512 + 4 x 111
  (Softmax der Bloecke, abgekoppelt). (4) `epoch_history[].round_block_loss` und `round_blocks_val`
  (Val-Brier je Runde Block gegen Hauptausgang, Maske wie `value_val_brier`); `checkpoint_val_eval.py`
  liefert den Suchwert als p_win/value_p/value_eu, dazu `value_*_main` und `value_*_block`. Der native
  Rust-Pfad ist nicht angefasst (M2). Rezept `models/entity_margin_rblocks.recipe.json` (Klassen
  rblocksleaf, rblocksfeed auf mixsub4), Kette `tools/chains/entity_margin_rblocks.ps1`.
- **Ergaenzungen zu A1 (registriert 2026-12-02, Nutzer: *"Ja, eintragen"*; vor dem ersten A1-Ergebnis:
  die Kette `tools/chains/entity_margin_rblocks.ps1` liegt im Baum, das juengste Trainings-Manifest ist
  `entity-marginselfregrounds-s2`, per `ls` nachgesehen; ob der A1-Lauf schon gestartet ist, ist NICHT
  geprueft).** Die Regel von A1/A2 oben bleibt unveraendert; alles hier ist Zusatz.
  (1) **Naht an der Rundengrenze (Pflicht-Pruefgroesse vor M3 mit A1).** In A1 liest die Suche in R1-R4
  je einen eigenen Block und in R5 den Hauptausgang. Sind benachbarte Auslesungen verschieden kalibriert,
  bekommt ein Baum, der ueber die Rundengrenze reicht, einen systematischen Zug zum oder gegen den
  Rundenwechsel (HERLEITUNG; wie tief die Suche ueber Rundengrenzen reicht, ist nicht am Code
  nachgesehen). Groesse: je Partie und Rundengrenze r -> r+1 (r = 1..4) der Sprung
  E[u](erster Zustand der Runde r+1) minus E[u](letzter Zustand der Runde r), beide aus Sicht desselben
  Spielers, einmal mit den A1-Auslesungen (Block r, Block r+1 bzw. Hauptausgang in R5) und einmal nur mit
  dem Hauptausgang desselben Netzes; berichtet je Grenze Mittel und Standardabweichung des Sprungs und
  die gepaarte Differenz A1 minus Hauptausgang mit Datei-Bootstrap. Grundmenge: Partien des
  Tessa-Val-Satzes mit beiden Zustaenden, n = Partien je Grenze, Einheit Nutzen (Wertebereich von u).
  Lesart: ein mittlerer Sprung, dessen CI bei A1 ganz neben dem des Hauptausgangs liegt, ist eine Naht;
  dann A1 nicht ohne Nutzer-Entscheid in die Arena.
  **Berichtigt am selben Tag (Nutzer 2026-12-02: *"ich denk die nahtstelle muss vom endergebnis beeinfluss
  werden"*):** der mittlere Sprung allein ist fast blind. Ueber beide Spielersichten gemittelt heben sich
  Gewinner und Verlierer auf, und zwischen den beiden Zustaenden liegt echte Information (Rundenwertung,
  neue Auslage), ein Sprung je Partie ist also erlaubt. Eine Naht zeigt sich erst gegen das ENDERGEBNIS:
  massgeblich ist deshalb die Kalibrierung beider Seiten der Grenze gegen u_real derselben Partie.
  Groessen je Grenze r -> r+1: (a) Steigung und Achsenabschnitt der Regression u_real auf E[u] (wie
  par.4l) links (letzte Zustaende der Runde r, Block r) und rechts (erste Zustaende der Runde r+1, Block
  r+1 bzw. Hauptausgang), dazu die Differenz der Steigungen mit Datei-Bootstrap; (b) der mittlere Sprung
  getrennt nach dem Endergebnis (spaeterer Sieger, spaeterer Verlierer), A1-Auslesung gegen Hauptausgang
  gepaart; (c) als Gegenprobe ohne Endergebnis der Koeffizient der Regression Sprung auf E[u] links (bei
  einem in sich stimmigen Wert 0; negativ heisst: links zu scharf gegenueber rechts). **Naht** = die
  Steigungsdifferenz in (a) ist bei A1 an mindestens einer Grenze signifikant groesser als beim
  Hauptausgang desselben Netzes. Der unbedingte mittlere Sprung wird nur noch mitberichtet.
  **Herabgestuft (Nutzer 2026-12-02: *"wobei die naht nicht das problem sein sollte. nach rundenende hab
  ich bereits echte punkte als ende fuer runde x + startpunkte fuer runde x+1"*):** beim Rest-Kopf ist
  der verbuchte Stand m_now an der Grenze auf beiden Seiten derselbe echte Wert (E[u] = Summe p_k
  u(m_now + k), par.4l); auseinanderlaufen kann nur der geschaetzte REST. Die Naht-Groessen sind damit
  KEINE Pflicht-Pruefgroesse und kein Tor vor M3 mehr, sondern eine Zeile im A1-Bericht (sie fallen aus
  den vorhandenen Dumps `value_eu`, `margin_now`, `margin_eff_final`). Verbleibender Rest der Sorge
  (HERLEITUNG): ein Blatt VOR dem Tiling der Runde r liest Block r, dessen Rest die noch nicht verbuchten
  Tiling-Punkte der Runde enthaelt; ein Blatt nach dem Rundenwechsel liest Block r+1 mit verbuchtem Stand.
  Zeigt Groesse (a) dort einen deutlichen Unterschied, wird er berichtet und bei der Lesart der
  M3-Arena herangezogen. Eingrenzung (Nutzer 2026-12-02: *"hast du passen beruecksichtigt?"*; Regel
  gelesen `docs/engine_manual.md:86-88`, `:90-92`, `:117-119`, `:134-136`): das Rundenende ist keine freie
  Wahl. Gepasst wird nur ohne legalen Zug, dann zieht der Gegner mehrfach; die Runde endet erst, wenn die
  grosse Fabrik leer ist, alle 4 Chips genommen und beide Platten gelegt sind. Kein Zug kann die Runde
  hinauszoegern oder vorziehen; verschieden ist nur, wie viele Halbzuege ein Kandidat bis zum Rundenende
  braucht (z.B. Mondzug ueber mehrere Stapel gegen Sonnenzug). Eine Naht koennte also hoechstens Zuege
  nach ihrer Restlaenge verschieden bewerten, nicht eine Verzoegerungs-Strategie belohnen.
  **Am Code nachgesehen (2026-12-02): die Naht gibt es in der Suche der Linie nicht.** Ein Baumknoten ist
  terminal, sobald die Phase nicht mehr Drafting ist (`net_mcts.rs:4538`); der Baum endet also am Ende
  des Draftings DERSELBEN Runde und ueberschreitet keine Rundengrenze. Die beiden Wege, die ein Blatt
  hinter den Rundenwechsel legen wuerden, sind aus: `ROUND_TRANSITION_SAMPLING = false`
  (`net_mcts.rs:184`) und Variante B mit Default 0 (`ROUND_TRANSITION_LEAF_DEFAULT`, `net_mcts.rs:728`;
  die Linien-Spec `models/entity_line_tiling_s0.spec.json` setzt das Feld nicht). Alle Blaetter einer
  Suche in Runde r liest damit Block r. Die Naht-Groessen ENTFALLEN aus dem A1-Bericht; sie werden erst
  wieder noetig, wenn Variante B fuer die Linie eingeschaltet wird. Der erzwungene Pass: `Action::Pass`
  ist die einzige Aktion, wenn sonst nichts legal ist (`game.rs:1055-1057`), wird im Baum wie jede Kante
  ueber `apply_drafting` angewandt (`net_mcts.rs:6978-6979`; Spielerwechsel und Phasenpruefung,
  `game.rs:1371-1397`) und hat in `net_mcts.rs` keine Sonderbehandlung (Treffer fuer `Action::Pass` nur
  in Tests); ein Pass-Knoten ist ein gewoehnlicher Knoten mit einem Kind. Nicht gefunden: die Stelle,
  an der die Aktionsliste eines Knotens gebaut wird.
  (2) **Vorab-Sonde auf eingefrorenem Rumpf (`A1-probe`, Diagnose, ersetzt den Kaltstart-Arm NICHT).**
  Weil die Bloecke keinen Gradienten in den Rumpf geben, werden sie nachtraeglich auf den eingefrorenen
  Checkpoints mixsub4 ep2 (Seeds 1 und 2) trainiert: gleiche Zielform und gleiches q wie die Basis, nur
  die Blockparameter lernen. Benannter Nutzniesser: der Vergleich Block gegen Hauptausgang derselben
  Runde ist dann auf DEMSELBEN Rumpf gepaart; die bisherigen Abstaende (rund 0,001 bis 0,002 Brier)
  liegen in der Groesse der Seed-Streuung (par.10.31: mixsub4 s2 minus s1, R2 +0,00245). Gemessen: Brier,
  U-Brier und E[u]-Steigung je Runde R1-R4, Block minus Hauptausgang, Datei-Bootstrap. Vorhersage vor dem
  Lauf (HERLEITUNG): die E[u]-Steigung in R1 steigt ueber 0,63; bleibt sie dort, sitzt die fruehe
  Ueberzuversicht im Rumpf und nicht im geteilten Kopf, und A1 wie A2 verlieren ihre Begruendung.
  (3) **Fruehstopp je Block (Variante der Sonde, eigene Zeile im Bericht).** Jeder Block endet an seinem
  eigenen Brier-Minimum. Dafuer wird der Val-Satz dateiweise in eine Auswahl- und eine Pruefhaelfte
  geteilt (75 und 75 Dateien, feste Zuordnung per Seed 20261201 wie par.4l); gewaehlt wird auf der
  Auswahlhaelfte, berichtet NUR auf der Pruefhaelfte. Ohne diese Teilung keine Aussage.
  (4) **Baukontrolle des Kaltstart-Arms.** Die Bloecke beruehren den Rumpf nicht; Brier und Policy-Fehler
  des HAUPTAUSGANGS im A1-Lauf muessen deshalb dem Basislauf gleichen Seeds gleichen (bitgleich, wenn die
  Bloecke nach dem Bestand initialisiert werden, sonst innerhalb der Seed-Streuung). Eine Abweichung
  darueber heisst: die Abkopplung leckt oder die Initialisierung verschiebt den Zufallsstrom; Befund vor
  der Auswertung.
  (6) **Tiling liest dieselbe Auslesung (Bauhinweis fuer M2, 2026-12-02; Nutzer: *"wir bauen das tiling
  sowieso um auf netz+minisuche"*).** Die Netz-Wahl im Tiling bewertet Abschluesse heute ueber den
  Ausgang `value` (Netz-Tiling par.10.21, `value_select_win_prob`), die geplante Minisuche (par.4i S2)
  ebenso. Mit A1 muss das Tiling in Runde r = 1..4 denselben Block r lesen wie das Drafting, sonst
  bewerten Drafting und Tiling derselben Runde mit verschiedenen Auslesungen. Ob die Bloecke
  Tiling-Zustaende ihrer Runde im Training sehen, ist vor dem Bau am Datenpfad nachzusehen (UNGEPRUEFT).
  (5) **Erwartung fuer A2 (HERLEITUNG, keine Regel):** die Bloecke rechnen auf denselben abgekoppelten
  Features wie der Hauptkopf und liefern ihm keine neue Information; A2 kann nur gewinnen, wenn die
  Bloecke in ihrer Runde besser sind als der Hauptausgang (die schon registrierte Kennzahl). Bei A2
  zusaetzlich zu berichten: Policy-Fehler und Brier R5 gegen die Basis, weil ein Hauptkopf, der sich auf
  die Bloecke stuetzt, dem Rumpf weniger Wert-Gradienten gibt.
  **Bau A1-probe und Naht-Werkzeug (2026-12-02, Agent; nur Unit-Tests, kein Lauf auf
  echten Daten):** (2)+(3) `tools/probes/round_block_probe.py`: Bloecke ueber
  `build_model_from_checkpoint(..., model_overrides={"margin_round_blocks": "leaf"})` (neuer optionaler
  Parameter, Default None = Bestand), alles andere eingefroren (requires_grad aus, eval-Modus, nach dem
  Lauf torch.equal geprueft). Rezeptwerte aus `models/entity_margin_m1bc.recipe.json` Klasse mixsub4,
  gegen `cli_args`/`mosaic_env` des Trainings-Manifests abgeglichen (Abweichung = Abbruch); Verlust
  `margin_round_block_loss` mit Beimischung und Stichprobe (Masken-Seed = Trainings-Seed des Checkpoints,
  je Epoche neu), Adam, Cosine, Batch 256 ueber ALLE Trainingszeilen wie train.py. Entscheide: (i)
  Rumpf-Features `shared` (Forward-Hook an `model.fusion`) einmal gerechnet und gecacht, Training float16
  nur fuer Zeilen R1-R4 mit gueltigem Ziel und value_weights > 0, Val float32: der eingefrorene Rumpf ist
  im eval-Modus je Zeile deterministisch, die Stichprobe waehlt nur aus dem Cache (HERLEITUNG: dieselbe
  Rumpfrechnung wie "je Epoche die gezogenen 25 Prozent vorwaerts" ueber 4 Epochen, aber sequentiell
  gelesen). Abweichung zum Kaltstart-Arm: die Bloecke sehen eval-Features statt BatchNorm mit
  Batch-Statistik. (ii) Haelften wie `tools/eu_offline_metric.py` (sortierte Namen,
  default_rng(20261201).permutation, perm[F//2:] = Haelfte 1); hier festgelegt: Haelfte 0 = Auswahl,
  Haelfte 1 = Pruefung. (iii) Fruehstopp-Kandidaten sind die Epochen 1..E. Bericht je Runde R1-R4 Brier,
  U-Brier, E[u]-Steigung fuer Block und Hauptausgang, Differenz mit Datei-Bootstrap (75 Pruefdateien,
  1000 Ziehungen, Seed 20261201), Zeilen "ohne_fruehstopp" und "fruehstopp_je_block"; optional
  `--dump-dir` im Dump-Format von checkpoint_val_eval. (1) `tools/round_seam_metric.py` rechnet aus den
  vorhandenen Dumps (keine neuen Dump-Felder: Partie per `reconstruct_game_index` plus Dateiwechsel,
  Spieler = Vorzeichen von M*, das zugleich spaeteren Sieger und Verlierer trennt), Groessen (a)-(c),
  Verdikt nach dem Wortlaut (Differenz mit Vorzeichen), die Betragsvariante |d| nur mitberichtet. Nach dem
  Eintrag "Am Code nachgesehen" oben derzeit NICHT Teil des A1-Berichts, Werkzeug auf Vorrat fuer
  Variante B. Befund aus dem Unit-Test (synthetisch, 60 Seeds x 4 Grenzen = 240 Grenzen): unter der
  Nullhypothese meldet eine einzelne Grenze in 4,2 Prozent eine Naht; die Regel "an mindestens einer von
  vier Grenzen" hat ohne Mehrfachkorrektur entsprechend mehr Fehlalarme (HERLEITUNG, rund 15 Prozent bei
  unabhaengigen Grenzen). Tests `tools/tests/test_round_block_probe.py`, `test_round_seam_metric.py`.
- **Pflichtpunkte fuer M2 aus A1 und S0 (2026-12-02, Nutzer: *"beruecksichtigen die agenten auch die
  zuweisung der entsprechenden koepfe im tiling?"*):** S0 bewertet die Abschluesse ueber
  `value_select_win_prob` (self_play.rs:2857) mit demselben `net.eval` wie die Suche und liest `value`
  (Runde 1-4, self_play.rs:3058). A1 waehlt den Block im Graphen ueber die Runde im Flachvektor; die
  S0-Endzustaende einer Runde r tragen round_number r (HERLEITUNG aus dem Ablauf, nicht am Code geprueft),
  alle von S0 verglichenen Abschluesse liegen in derselben Runde, also keine Naht innerhalb der S0-Wahl.
  Gebaut und getestet ist das nur im ONNX-Pfad. M2 muss deshalb (a) die Rundenbloecke im NATIVEN
  Entity-Pfad (`MOSAIC_ENTITY_NATIVE=1`, Linienpfad) fuer Suche UND S0 abbilden und (b) S0 dieselbe Groesse
  lesen lassen wie das Suchblatt (E[u] nach par.4j statt der Umrechnung von `value` in P(Sieg)).
- **Bau M2 (2026-12-02, Agent):** Margin-Kopf im nativen Entity-Pfad
  (`MOSAIC_ENTITY_NATIVE=1`). **Exportformat:** dem Bestand gefolgt, die Gewichte kommen weiter aus
  derselben ONNX-Datei, keine neuen Exportfelder. Die Puffer `margin_k_range`, `margin_residual`,
  `margin_leaf_mode` sind im ONNX zu Initializern gefaltet (am Graphen von mixsub4, rblocksleaf und
  marginend geprueft): `x = Add(k[1,111], Mul(m_now, r))` mit r = 1 (Rest) bzw. 0 (End), `value =
  2 Where(c, value_p, value_eu) - 1` mit Bool-Bedingung c (true = P). **Gebaut:**
  `engine/src/entity_infer.rs`: Bool-Initializer werden gelesen statt als Fehler gewertet (:602, in
  `OnnxWeights::load`), Graph-Fakten des Kopfs (:616, :729), `MarginHead::from_weights` (:829) mit
  Pruefungen (Ausgang `margin_logits`, K = Breite von `value_head.2`, r in {0, 1}, A1 nur mit
  `margin_leaf_logits`; A2/feed wird abgelehnt), Rechnung nach `Mosaic2DNet._margin_value`:
  m_now und Runde aus dem Flachvektor (:887, :894, Rundung zur geraden Zahl wie ONNX `Round`), V_P und
  V_EU (:901), A1-Auslesung (`margin_forward`, :1199: Zeilen der Runde r = 1..4 laufen durch Block r,
  sonst Hauptausgang), `value` = 2 V - 1 nach dem eingebackenen Blattwert (:993). Neue Felder
  `EntityOutput::margin` (`MarginValues`: value_p, value_eu, value_p_main, value_eu_main, round_block,
  :526). `engine/src/net.rs`: `native_outputs_for` (:941), Lade-Selbstpruefung bei Netzen mit Bloecken
  um zwei Eingabebloecke mit Runden 1..5 erweitert (:1013), Testhilfe `tract_named_outputs_for_test`
  (:1483). `engine/src/lib.rs:792` neue Python-Funktion `entity_native_eval_json`. `self_play.rs:2846`
  nur Dokumentation. **S0 (Punkt (b) oben):** am Code gibt es keine Umrechnung von `value` in P(Sieg):
  `value_select_win_prob` liest `(value + 1) / 2` (self_play.rs:2857 vor dem Bau), und das ist beim
  Margin-Kopf genau V nach dem eingebackenen Blattwert, inklusive des Blocks der Runde, also dieselbe
  Groesse wie das Suchblatt (`value_to_win_prob`, net_mcts.rs:3814, vor Kalibrierung und Blend); in tract
  waehlt der Graph, nativ jetzt `margin_forward`. Deshalb keine Codeaenderung an S0, nur der Test unten.
  **Befund dazu (wichtig fuer M3):** alle bisherigen Margin-Netze sind mit Blattwert P trainiert und
  exportiert (`margin_leaf_mode: "p"` in den Manifesten von mixsub4-s1 und rblocksleaf-s1, in den Rezepten
  m1bc, rblocks, vwsweep; Bool-Bedingung true in allen drei geprueften ONNX). Suche UND S0 lesen bei
  diesen Netzen also P(x > 0), nicht E[u]; der Standard nach dem Grundsatzentscheid (b) braucht ein
  Artefakt mit Blattwert eu (Training mit `--margin-leaf-mode eu` oder ein Export, der den Puffer
  ueberschreibt; `export_onnx.py` wird von train.py importiert und blieb waehrend der laufenden Kette
  unangetastet). **Koordinator nachgeprueft (2026-12-02):** der Blattwert ist ein reiner Auslese-Puffer
  (`neural_net.py:2185`, `torch.where(self.margin_leaf_mode == 0, v_p, v_eu)`); der Trainingsverlust
  haengt nicht davon ab, nur die Brier-Auswahl der Checkpoints und die Val-Ausgabe (train.py:1044). Ein
  E[u]-Artefakt braucht also KEIN neues Training: Puffer beim Export auf eu stellen. Die Offline-Werte fuer
  E[u] (U-Brier, par.4l) sind auf denselben Netzen schon gemessen. Nach dem Grundsatzentscheid (b) ist eu
  fuer M3 gesetzt; offen ist nur der Bau des Export-Schalters (nach Ende der Kette). **Tests (ausgefuehrt):** voller `cargo test --release` (inkl.
  examples/benches) 940 gruen, 0 rot, 27 ignoriert; die beiden Test-Umgebungsvariablen des Dumps sind in
  `knob_registry.rs` registriert, `docs/knobs.md` neu generiert. Wheel-DATEI gebaut
  (`engine/target/wheels/`), NICHT installiert. entity_infer 10 von 10 gruen, davon 4 mit `--ignored` (Modelle aus models/,
  nicht getrackt): `margin_native_matches_tract_on_real_nets` (mixsub4-s1, rblocksleaf-s1, marginend-s1;
  synthetische Zeilen mit Runden 0..6 plus Spielzustaende R1-R5; nativ gegen gleichnamige
  tract-Ausgaenge, Toleranz 1e-3 wie die Lade-Selbstpruefung; gemessene max. Abweichung value 1,9e-6,
  value_p/value_eu unter 1e-6, value_*_main 5,4e-7), `s0_reads_the_round_block_of_the_leaf`
  (rblocksleaf: Block r in R1-R4, Hauptausgang in R5, S0-Wert = Blatt-V auf 1e-6, mindestens ein Block
  weicht vom Hauptausgang ab), `margin_values_match_hand_computation`, `margin_now_and_flat_readers_by_model_width`.
  **WDL bitgleich:** `dump_native_outputs_for_bit_comparison` (g1k_brierbest, 64 Zeilen, Batch 1 und 8,
  f32-Bits) vor und nach dem Bau gelaufen, Dateien byte-gleich. **NICHT ausgefuehrt:** Paritaet gegen
  PyTorch auf den Checkpoints mixsub4-s1_ep2, rblocksleaf-s1_ep3 und g1k_brierbest
  (`tools/probes/entity_native_margin_parity.py`, braucht das neue Wheel), Anker-Invarianz nach dem
  Wheel-Einbau, Arena.
  **Nachgeholt (Koordinator, 2026-12-02, nach Ende der Trainingskette):** Wheel neu gebaut (M2 plus Rust-Teil
  Ast C, `PREREG_entity_search_generations.md` par.4m) und installiert. Paritaet nativ gegen PyTorch
  (`entity_native_margin_parity.py`, 600 Korpus-Zustaende, 465 Drafting / 135 Tiling; die Runde je Zustand
  schreibt das Werkzeug nicht mit, die Rundenabdeckung der Bloecke belegt nur der Rust-Test oben): BESTANDEN
  fuer mixsub4-s1_ep2 (max. Abweichung value 2,6e-6), rblocksleaf-s1_ep3 (3,1e-6, value_*_main unter 1,6e-6)
  und g1k_brierbest (WDL, 2,1e-6), Artefakt `entity_native_margin_parity.json`. Anker-Invarianz hv4_anchor:
  Drift GRUEN (`anchor_drift_live_wheel_20261202.json`, neue Record-Felder additiv ignoriert) und
  Konservierung GRUEN (`anchor_conservation_20261202.json`), je 1.763 Schritte Feld fuer Feld gleich.
  Export-Schalter fuer den Blattwert gebaut: `export_onnx.py --margin-leaf-mode eu` stellt den Puffer um und
  schreibt `alphazero_<version>_leafeu.onnx` (an mixsub4-s1_ep2 geprueft: value = 2 value_eu - 1 exakt).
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
gebaut). Code: Kopf `--value-head margin` mit `--margin-target rest|end` und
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
**Kombination M1b x M1c (registriert 2026-12-01, VOR dem Lauf; Nutzer: *"Ja, starten"*):** Arm `mixsub4` =
lambda 0,5 in allen Runden (mixflat) plus q = 1/4 (sub4), sonst Rezept M1c (4 Epochen, lr_t_max 12), 2
Seeds; Rezept `models/entity_margin_m1bc.recipe.json`, Kette `tools/chains/entity_margin_m1bc.ps1`.
**Regel:** die Kombination traegt, wenn ihr bestes Epochen-Checkpoint (gepoolter Brier R1-R5) gegen mixflat
ep1 in keiner Runde signifikant schlechter und in mindestens einer signifikant besser ist (Brier oder
U-Brier, Datei-Bootstrap wie par.10.28); sonst bleibt mixflat ep1 die Kandidatenform fuer M3. Dazu die
M1-Regel gegen g1 und die Kalibrierungs-Steigung je Runde.
**q je Runde (registriert 2026-12-01, VOR dem Lauf; Nutzer: *"mach ein q je Runde, in R5 q = 1. im sinne
von runde 1 und 2 sub4, runde 3 sub2, runde 4 q=1 und runde 5 q=1"*):** Grund: par.10.29, die Stichprobe
hilft frueh und kostet R5. **Form:** `--margin-value-subsample-q-by-round 0.25,0.25,0.5,1,1`, gezogen je
Gruppe (Partie, Runde), sonst wie M1c (deterministisch aus Gruppe, Epoche, Seed; keine Hochskalierung);
`margin_dist.value_subsample_mask_by_round`, Test `test_subsample_by_round`; ohne Flag bitgleich. Gebaut
waehrend der laufenden mixsub4-Kette (deren Seed 2 liest den neuen train.py-Stand, Verhalten ohne das
neue Flag unveraendert). **Arm `mixqr`:** Beimischung lambda 0,5 (mixflat) plus q je Runde, 4 Epochen,
lr_t_max 12, 2 Seeds; Rezept `models/entity_margin_mixqr.recipe.json`, Kette
`tools/chains/entity_margin_mixqr.ps1`, Start nach der mixsub4-Kette. **Regel:** wie die Kombination:
traegt, wenn das beste Epochen-Checkpoint gegen mixflat ep1 in keiner Runde signifikant schlechter und in
mindestens einer signifikant besser ist; zusaetzlich berichtet gegen mixsub4.
**Zusatz-Kennzahl (Nutzer 2026-12-01: *"das sollte dem brierbest in epoche 1 entgegen wirken"*):** je Arm
die Epoche des Brier-Minimums (gepoolt R1-R5) und der Brier-Verlauf ueber die Epochen, je Runde. Stand
vorher (par.10.28/10.29): rest und mixflat Minimum in Epoche 1 (von 2), sub4 und sub16 in Epoche 2 (von 4).
Erwartung (Annahme): bei mixqr wandert das Minimum spaeter und der Anstieg danach ist flacher, vor allem
in R1/R2.

### par.10.30 Ast M: Kombination mixsub4 traegt, bestes Checkpoint bisher, Minimum in Epoche 2 (2026-12-01; Koordinator)

**Laeufe:** Arm `mixsub4` (lambda 0,5 plus q = 1/4), 2 Seeds, 4 Epochen, Kette
`tools/chains/entity_margin_m1bc.ps1`, Manifeste `models/manifest_train_entity-marginmixsub4*`.
**Auswertung:** `checkpoint_val_eval.py --margin-fields` (CPU, 8 Threads, neben dem mixqr-Training,
Laufzeit gebremst), Artefakte `entity_margin_mixsub4_eval_eu.json`, `_analysis.json`, `_eu_metric.json`;
Vergleich gegen mixflat ep1 mit eigenem Skript auf den Artefakt-Summen (Bootstrap-Seed 20261201, 1000
Ziehungen, Block Val-Datei). Grundmenge, n, Einheit wie par.10.28.

Gepoolter Brier R1-R5 je Epoche: 0,19736 / **0,19603** / 0,19696 / 0,19894 (mixflat ep1 0,19654, rest ep1
0,19753). Bestes Checkpoint ep2 gegen mixflat ep1: R1 +0,00012, R2 +0,00006, R3 -0,00048, R4 -0,00062,
R5 -0,00190 [-0,00316; -0,00075] (+).

- **Regel der Kombination:** keine Runde schlechter, R5 signifikant besser: **die Kombination traegt.**
- **M1-Regel gegen g1 (ep2):** R1 +0,00127, R2 +0,00096 (beide nicht signifikant), R4 -0,00437 (+), R5
  -0,00564 (+): besteht. Kandidatenform fuer M3 ist damit mixsub4 ep2 statt mixflat ep1.
- **Brier-Minimum:** Epoche 2 von 4 (mixflat: Epoche 1 von 2). Kalibrierung (Platt-Steigung gepoolt) ep1
  0,935, ep2 0,872, ep3 0,822, ep4 0,746 (g1 0,889).
- **U-Brier (roh E[u]) ep2 gegen g1:** R1 +0,00242 (*), R4 -0,00307 (+), R5 -0,00388 (+), gepoolt -0,00057
  (n.s.); Steigung R1 0,63 wie mixflat. Die Stichprobe aendert die fruehe Kalibrierung des E[u] nicht.

**Lesart (Herleitung):** der Gewinn gegen mixflat liegt in R5, nicht in R1/R2: die laengere Laufzeit (4
Epochen) nutzt R5 aus, waehrend die Stichprobe das fruehe Auswendiglernen bis Epoche 2 aufhaelt. mixqr
(laeuft) prueft, ob q = 1 in R4/R5 das noch verbessert.

### par.10.31 Ast M: q je Runde (mixqr) traegt nicht, fruehe Runden deutlich schlechter (2026-12-01; Koordinator)

**Laeufe:** Arm `mixqr` (lambda 0,5 plus q je Runde 0,25/0,25/0,5/1/1), 2 Seeds, 4 Epochen, Kette
`tools/chains/entity_margin_mixqr.ps1`; Anteil gezaehlter Wertzeilen Epoche 1: 59,2 Prozent (Trainingslog).
**Auswertung:** `checkpoint_val_eval.py --margin-fields` (GPU), Artefakte `entity_margin_mixqr_eval_eu.json`,
`_analysis.json`, `_eu_metric.json`; Vergleich mit eigenem Skript wie par.10.30. Grundmenge, n, Einheit wie
par.10.28.

Gepoolter Brier je Epoche: **0,19766** / 0,19947 / 0,20525 / 0,20923 (mixsub4 ep2 0,19603, mixflat ep1
0,19654). Bestes Checkpoint ep1 gegen mixflat ep1: R1 +0,00382 (*), R2 +0,00305 (*), R3 +0,00140 (*), R4
+0,00007, R5 -0,00372 (+); gegen mixsub4 ep2: R1 +0,00370 (*), R2 +0,00298 (*), R3 +0,00188 (*), R5 -0,00182 (+).

- **Regel:** R1-R3 signifikant schlechter als mixflat: **traegt nicht.** Bester Arm bleibt mixsub4 ep2.
- **Brier-Minimum in Epoche 1**, danach steiler Anstieg in R1-R4; R5 dagegen ep2 -0,01077 gegen g1, der
  beste R5-Wert aller Arme.
- **Kalibrierung:** Platt-Steigung gepoolt ep1 0,827 (mixsub4 ep2 0,872); E[u]-Steigung R1 ep1 0,51
  (mixsub4 ep2 0,63). Der Kopf ist frueh UEBERZUVERSICHTLICHER als ohne q je Runde.

**Lesart (Herleitung, nicht gemessen):** ein q je Runde ist zugleich ein Gewicht je Runde, weil der Nenner
des Wertverlusts die maskierte Gewichtssumme ist. Der Anteil von R1+R2 an den gezaehlten Wertzeilen sinkt
von rund 38 auf rund 16 Prozent (Rundenanteile aus der Zaehlsonde, Grundmenge 3,84 Mio. Zeilen, NICHT exakt
das Trainingsfenster); der geteilte Kopf wird auf die scharfen, fast entschiedenen Verteilungen von R4/R5
abgestimmt und traegt diese Schaerfe in die fruehen Runden. Die gleichmaessige Stichprobe (mixsub4) laesst die
Rundenmischung unveraendert. Ein Baufehler ist NICHT ausgeschlossen: die Gleichwertigkeit von q je Runde mit
fuenfmal 0,25 und dem skalaren q = 0,25 ist im Training nicht geprueft (nur Unit-Test der Anteile).
**Rueckwirkung auf par.4k (Konsumenten):** "selbstregelnd je Runde" senkt nach Erwartung genau das
Gewicht von R1 und koennte denselben Effekt erzeugen; Pruefgroesse dort ausdruecklich die
Kalibrierungs-Steigung je Runde. A1/A2: die Bloecke uebernehmen das q der Basisform, die jetzt mixsub4 ist
(gleichmaessig 1/4), nicht q je Runde.
**Pruefung Baufehler (2026-12-01, Nutzer: *"pruef das noch"*):** (a) Maskenebene, GEPRUEFT:
`tools/probes/subsample_mask_equivalence_probe.py` auf dem Trainings-Monolithen (3.609.480 Zeilen, 18.500
Partien, 3.535.511 Wertzeilen; Seeds 1/2 x Epochen 0-3), Artefakt `subsample_mask_equivalence.json`.
Skalar q = 0,25 und q je Runde 5 x 0,25 ziehen je Runde 0,2499-0,2503 bzw. 0,2500 der Wertzeilen, die
Rundenmischung des Verlusts ist identisch (R1-R5 0,160/0,224/0,225/0,221/0,170, gleich wie ohne Stichprobe).
mixqr zieht exakt 0,25/0,25/0,5/1/1 und verschiebt die Mischung auf 0,067/0,094/0,188/0,369/0,283: R1+R2
fallen von 38,4 auf 16,1 Prozent (bestaetigt die Herleitung oben, jetzt auf dem Trainingsfenster selbst).
(b) Trainingsebene, GEPRUEFT: Pruefarm `mixq4r` (wie mixsub4, Stichprobe ueber den Pfad q je Runde mit 5 x
0,25), Seed 1, Rezept `models/entity_margin_mixq4r_check.recipe.json`, Artefakt `entity_margin_mixq4r_eval.json`
(CPU neben dem selfreg-Training). Gepoolter Brier je Epoche mixq4r s1 0,19805 / 0,19622 / 0,19711 / 0,19722
gegen mixsub4 s1 0,19761 / 0,19566 / 0,19799 / 0,19873; Minimum bei beiden in Epoche 2. Differenz ep2 je
Runde R1 +0,00072, R2 +0,00159 (*), R3 +0,00017, R4 +0,00067, R5 -0,00063; zum Vergleich die Seed-Streuung
mixsub4 s2 minus s1 in ep2: R1 +0,00122, R2 +0,00245, R3 +0,00142, R4 -0,00086, R5 -0,00096. Die Abweichungen
liegen in der Groesse der Seed-Streuung (andere Ziehungen wirken wie ein anderer Seed). **Kein Baufehler:**
der Einbruch von mixqr kommt aus den Werten 0,25/0,25/0,5/1/1, nicht aus dem Pfad.

### par.10.32 Ast M: selbstregelnde Gewichte (je Kopf, je Runde) tragen nicht (2026-12-02; Koordinator)

**Laeufe:** Arme `selfregheads` und `selfregrounds` (Basis mixsub4, `--loss-weighting uncertainty_heads` bzw.
`uncertainty_heads_rounds`), je 2 Seeds, 4 Epochen, Kette `tools/chains/entity_margin_selfreg.ps1`.
**Gelernte Gewichte (Manifeste, epoch_history, Seed 1; Seed 2 gleich auf 3 Stellen):** Wert 0,120 / 0,121 /
0,122 / 0,123 (Start 0,2), Punkte und Gegnerpunkte 1,01 / 2,02 / 3,88 / 7,03 (Start 0,5) je Epoche 1-4. Je
Runde (selfregrounds) R1-R5 nach Epoche 4: 0,115 / 0,118 / 0,121 / 0,126 / 0,137. Die Methode treibt das
Gewicht gegen 1/(2 L); der Punkte-Kopf (MSE, L rund 0,07) laeuft damit gegen die Kreuzentropie des
Margin-Kopfs (L rund 4,2) weg, wie beim Bau hergeleitet.
**Auswertung:** `checkpoint_val_eval.py --margin-fields` (CPU, 8 Threads neben dem rblocks-Training,
Laufzeit gebremst), Artefakt `entity_margin_selfreg_eval_eu.json`; Vergleich mit eigenem Skript gegen
mixsub4 ep2 (Bootstrap wie par.10.30). Policy-Fehler = `policy_val_loss` (Kreuzentropie auf dem
Tessa-Val-Satz, Mittel der Seeds, ohne Bootstrap).

| Arm, bestes Checkpoint | Brier gepoolt | R1 | R2 | R3 | R4 | R5 | Policy |
|---|---|---|---|---|---|---|---|
| mixsub4 ep2 (Basis) | 0,19603 | | | | | | 1,3852 |
| selfregheads ep2 | 0,19728 | +0,00032 | +0,00028 | +0,00009 | +0,00223 * | +0,00394 * | 1,3917 |
| selfregrounds ep2 | 0,19787 | +0,00174 * | +0,00122 * | +0,00020 | +0,00225 * | +0,00448 * | 1,3915 |

- **Regel par.4k:** beide Arme in R4/R5 signifikant schlechter als die Basis, selfregrounds auch in R1/R2;
  Policy-Fehler je Epoche durchweg hoeher (Epoche 4: 1,3600 und 1,3612 gegen mixsub4 1,3407). **Beide tragen
  nicht**, das Handgewicht bleibt.
- **Je Runde:** die gelernte Staffelung ist schwach (R1 0,115 bis R5 0,137) und richtet sich nach dem
  Restverlust; in R1/R2 wird der Kopf damit schlechter, wie in par.10.31 befuerchtet.

**Lesart (Herleitung):** die Unsicherheits-Gewichtung vergleicht Verlustbetraege verschiedener Einheiten
(Kreuzentropie ueber 111 Bereiche gegen MSE auf skalierten Punkten); das Gleichgewicht ist damit eine
Einheitenfrage, kein Optimum. GradNorm (Ausweichform in par.4k) waere einheitenfrei, ist aber nicht
registriert; der Sweep (laeuft nach A1/A2) beantwortet die Gewichtsfrage direkt.

### par.10.33 Ast M: Rundenbloecke A1/A2 und A1-Sonde (2026-12-02; Koordinator)

**Sonde A1-probe (par.4k (2)+(3)):** `tools/probes/round_block_probe.py` auf mixsub4 ep2, Seeds 1 und 2,
GPU, 4 Epochen, Kette `tools/chains/entity_round_block_probe.ps1`; Artefakte
`round_block_probe_mixsub4_s{1,2}.json` (Laufzeit 697 s Wanduhr je Seed, Seed 1). Pruefungen gruen
(Rumpf unveraendert, Runde aus dem Flachvektor = Runde des Datensatzes auf allen Zeilen). Grundmenge:
Pruefhaelfte (75 von 150 Val-Dateien), Zeilen R1-R4 mit endlichem M* und value_weights > 0, n = 28.520 /
33.715 / 32.918 / 31.765 Zustaende R1-R4; Einheit: Block minus Hauptausgang desselben Checkpoints
(gepaart), Datei-Bootstrap 1000 Ziehungen, * = CI ganz auf einer Seite. Zeile "fruehstopp_je_block"
(Wahl auf der Auswahlhaelfte; beste Epoche R1/R2/R3/R4 = 4/3/1/1 Seed 1, 4/4/1/1 Seed 2):

| Runde | E[u]-Steigung Haupt -> Block (s1 / s2) | dBrier s1 / s2 | dU-Brier s1 / s2 |
|---|---|---|---|
| R1 | 0,595 -> 1,006 * / 0,606 -> 0,973 * | -0,00189 / -0,00375 * | -0,00239 / -0,00368 * |
| R2 | 0,704 -> 0,715 / 0,655 -> 0,681 * | -0,00021 / -0,00170 * | -0,00029 / -0,00134 * |
| R3 | 0,794 -> 0,845 * / 0,785 -> 0,826 * | -0,00092 / -0,00107 | -0,00076 / -0,00100 * |
| R4 | 0,910 -> 0,919 * / 0,915 -> 0,920 * | +0,00019 / -0,00005 | +0,00007 / -0,00003 |

- **Vorhersage (par.4k (2)) bestaetigt:** die R1-Steigung steigt von rund 0,6 auf rund 1,0. Die fruehe
  Ueberzuversicht sitzt im geteilten Kopf, nicht im Rumpf; A1 und A2 behalten ihre Begruendung. Die
  Hauptausgangs-Steigung 0,60 (statt 0,63 in par.10.30) ist die andere Grundmenge (Pruefhaelfte statt
  ganzer Val-Satz), keine Abweichung.
- Der R1-Block erreicht sein Minimum erst in der letzten Epoche (beide Seeds); R3/R4 schon in Epoche 1.
  Ohne Fruehstopp sind R3/R4 leicht schlechter als mit (Steigung flacher als der Hauptausgang).

**Kaltstart-Arme (par.4k):** `rblocksleaf` (A1) und `rblocksfeed` (A2), Rezept
`models/entity_margin_rblocks.recipe.json` (Basis mixsub4), je 2 Seeds, 4 Epochen, Kette
`tools/chains/entity_margin_rblocks.ps1`. Auswertung `checkpoint_val_eval.py --margin-fields` (CPU, 8
Threads neben der Sonde auf der GPU, Laufzeit 1502 s, gebremst), Artefakte
`entity_margin_rblocks_eval_eu.json`, `entity_margin_rblocks_eu_metric.json`. Gemessen ist der Wert, den die
Suche liest (A1: Block der Runde in R1-R4, Hauptausgang in R5; A2: Hauptausgang). Grundmenge ganzer
Tessa-Val-Satz (150 Dateien), Seeds gepoolt, Differenz gegen mixsub4 ep2, Datei-Bootstrap 1000 Ziehungen
Seed 20261201; * = signifikant schlechter, + = signifikant besser.

**Baukontrolle (par.4k (4)):** NICHT bitgleich. Der Hauptausgang von A1 ep2 korreliert mit mixsub4 ep2
gleichen Seeds zu 0,946 / 0,949 (V_P, Seed 1 / 2), A2 zu 0,932 / 0,930; die Erzeugung der Bloecke
verschiebt also den Zufallsstrom (Herleitung: Bloecke werden zuletzt erzeugt, ziehen aber vor Mischung und
Stichprobe aus demselben Generator; nicht am Code geprueft). Brier des A1-Hauptausgangs ep2 minus Basis je
Runde: Seed 1 +0,0018 / +0,0020 / +0,0001 / -0,0002 / -0,0016, Seed 2 -0,0011 / +0,0007 / -0,0005 / -0,0002
/ +0,0003; Seed-Streuung der Basis (mixsub4 s2 minus s1) +0,0012 / +0,0025 / +0,0014 / -0,0009 / -0,0010.
Damit innerhalb der Seed-Streuung: Kontrolle nach dem Wortlaut bestanden, aber die Arm-Vergleiche gegen
mixsub4 sind effektiv Vergleiche ueber verschiedene Zufallsstroeme, nicht gepaart.

| Arm, Checkpoint | Brier gepoolt | dBrier R1 | R2 | R3 | R4 | R5 | Policy |
|---|---|---|---|---|---|---|---|
| mixsub4 ep2 (Basis) | 0,19603 | | | | | | 1,3852 |
| A1 rblocksleaf ep2 | 0,19571 | | | | | | 1,3858 |
| A1 rblocksleaf ep3 (bestes) | 0,19548 | -0,00113 | +0,00067 | -0,00083 | +0,00067 | -0,00278 + | 1,3539 |
| A2 rblocksfeed ep2 (bestes) | 0,19641 | +0,00043 | -0,00015 | +0,00026 | +0,00189 * | -0,00074 | 1,3874 |

dU-Brier gegen die Basis (eigenes Skript, Definition wie `eu_offline_metric.py`, Basis-Werte damit
identisch): A1 ep3 -0,00170 / +0,00057 / -0,00016 / +0,00035 / -0,00225 + (R1-R5); A1 ep4 -0,00302 + /
+0,00132 / +0,00185 * / +0,00190 * / -0,00238 +; A2 ep2 +0,00043 / +0,00018 / +0,00038 / +0,00114 * /
-0,00036.

- **A2 traegt nicht:** am besten Checkpoint R4 in Brier und U-Brier signifikant schlechter, Policy +0,0022.
- **A1 besteht die Regel par.4k nach dem Wortlaut** (ep3: keine Runde schlechter, R5 besser in Brier und
  U-Brier). **Der tragende Punkt ist aber nicht den Bloecken zuzurechnen:** R5 liest in A1 den
  Hauptausgang, den die Bloecke nicht beruehren; der Vorsprung dort ist Epochen- und Zufallsstrom-Effekt
  (A1 ep3 gegen Basis ep2, nicht gepaart). In den Blockrunden R1-R4 ist kein Unterschied signifikant.
- **Zielkonflikt der Epochen:** im Kaltstart wird der R1-Block mit jeder Epoche besser (U-Brier R1 gegen
  Basis ep2/ep3/ep4: +0,00007 / -0,00170 / -0,00302 +), waehrend R3/R4 ab Epoche 3 schlechter werden; das
  beste Checkpoint des Rumpfs (ep2) und das beste des R1-Blocks (ep4) fallen auseinander. Die Sonde (Rumpf
  ep2 eingefroren, Bloecke je eigenes Minimum) loest genau diesen Konflikt und ist gepaart; als Arm ist
  diese Form NICHT registriert (par.4k (2): Diagnose, ersetzt den Kaltstart-Arm nicht). Nutzer-Entscheid.

### par.10.34 Ast M: Sweep des Wertgewichts, 0,2 bleibt (2026-12-02; Koordinator)

**Laeufe:** Arme `vw01` (VALUE_WEIGHT 0,1) und `vw05` (0,5), Rezept `models/entity_margin_vwsweep.recipe.json`
(Basis mixsub4, sonst unveraendert, Punkte-Gewicht 0,5), je 2 Seeds, 4 Epochen (statt der 2 aus par.4k, wie
alle Ast-M-Arme seit M1b), Kette `tools/chains/entity_margin_vwsweep.ps1`. Auswertung
`checkpoint_val_eval.py --margin-fields` (CPU, 8 Threads neben dem Training von Teil 2, gebremst), Artefakt
`entity_margin_vwsweep1_eval_eu.json`; Vergleich wie par.10.33 (Seeds gepoolt, gegen mixsub4 ep2 = Gewicht
0,2, Datei-Bootstrap 1000 Ziehungen, * schlechter, + besser). Policy = `policy_val_loss`, Mittel der Seeds.

| Gewicht | Brier gepoolt ep1 / ep2 / ep3 / ep4 | Policy ep1 / ep2 / ep3 / ep4 |
|---|---|---|
| 0,1 (vw01) | 0,19946 / 0,19686 / 0,19650 / 0,19700 | 1,4527 / 1,3804 / 1,3508 / 1,3338 |
| 0,2 (mixsub4, par.10.30) | ep2 0,19603 | 1,4586 / 1,3852 / 1,3560 / 1,3407 |
| 0,5 (vw05) | 0,19587 / 0,19720 / 0,20322 / 0,20886 | 1,4840 / 1,4091 / 1,3828 / 1,3700 |

Je Runde am besten Brier-Checkpoint, gegen mixsub4 ep2 (dBrier; dU-Brier in Klammern):
- vw01 ep3: R1 -0,00053 (-0,00006) | R2 +0,00004 (+0,00031) | R3 +0,00064 (+0,00069) | R4 +0,00112
  (+0,00076) | R5 +0,00111 * (+0,00090 *).
- vw05 ep1: R1 -0,00167 + (-0,00148 +) | R2 -0,00123 (-0,00105) | R3 +0,00053 (+0,00012) | R4 +0,00051
  (+0,00040) | R5 +0,00127 (+0,00151 *).

**Zwischenbefund:** der Policy-Fehler faellt mit kleinerem Wertgewicht in jeder Epoche (0,1 unter 0,2 unter
0,5); der Wertkopf lernt mit 0,5 frueher (bestes Checkpoint ep1, R1 besser) und ueberanpasst danach schnell
(ep4 0,20886), mit 0,1 spaeter und ohne 0,2 zu erreichen. Beide Punkte sind in R5 schlechter als 0,2. Die
Wahl nach der Regel par.4k (Minima von Policy-Fehler und Brier) folgt nach Teil 2 (0,05, 1,0).

**Teil 2 (0,05 und 1,0):** Arme `vw005`, `vw10`, gleiches Rezept, Kette `tools/chains/entity_margin_vwsweep2.ps1`,
Artefakt `entity_margin_vwsweep2_eval_eu.json` (CPU neben dem Training der lambda-Arme, gebremst).

| Gewicht | Brier gepoolt ep1 / ep2 / ep3 / ep4 | Policy ep1 / ep2 / ep3 / ep4 |
|---|---|---|
| 0,05 (vw005) | 0,20404 / 0,19927 / 0,19780 / 0,19766 | 1,4491 / 1,3776 / 1,3474 / 1,3314 |
| 1,0 (vw10) | 0,19614 / 0,20091 / 0,21273 / 0,21667 | 1,5318 / 1,4596 / 1,4343 / 1,4219 |

- vw005 ep4: R1 +0,00094 (+0,00090) | R2 +0,00062 (+0,00082) | R3 +0,00048 (+0,00125) | R4 +0,00256 *
  (+0,00218 *) | R5 +0,00414 * (+0,00386 *).
- vw10 ep1: R1 -0,00158 + (-0,00144 +) | R2 -0,00016 (-0,00013) | R3 +0,00109 (+0,00046) | R4 +0,00107
  (+0,00082) | R5 -0,00011 (+0,00053).

**Ganze Reihe, je Gewicht am besten Brier-Checkpoint (das Checkpoint, das die Linie nehmen wuerde):**

| Gewicht | 0,05 | 0,1 | 0,2 | 0,5 | 1,0 |
|---|---|---|---|---|---|
| Checkpoint | ep4 | ep3 | ep2 | ep1 | ep1 |
| Brier gepoolt | 0,19766 | 0,19650 | 0,19603 | 0,19587 | 0,19614 |
| Policy | 1,3314 | 1,3508 | 1,3852 | 1,4840 | 1,5318 |
| Runden signifikant schlechter als 0,2 (Brier/U-Brier) | R4, R5 | R5 | Basis | R5 (nur U-Brier) | keine |

**Wahl nach par.4k:** die Minima liegen an entgegengesetzten Enden (Policy-Fehler faellt monoton mit dem
Gewicht in jeder Epoche, Brier gepoolt am niedrigsten bei 0,5, praktisch flach zwischen 0,2 und 1,0).
Damit gilt der Pareto-Teil der Regel. Lesart, weil fuer den Policy-Fehler kein Bootstrap vorliegt und die
Signifikanz des Briers nur gegen den Bestand 0,2 gemessen ist (Messgroessen par.4k: "gepaart gegen den
Bestand"): ein Punkt loest 0,2 ab, wenn er gegen 0,2 in keiner Runde signifikant schlechter ist und den
Policy-Fehler nicht verschlechtert. 0,05 und 0,1 sind in R5 (0,05 auch R4) signifikant schlechter; 0,5 in
R5 (U-Brier) und mit deutlich hoeherem Policy-Fehler; 1,0 ist in keiner Runde schlechter und in R1 besser,
hat aber am Brier-besten Checkpoint (ep1) einen um 0,147 hoeheren Policy-Fehler (Vorrang Policy). **0,2
bleibt.** Die Policy-Vorteile der kleinen Gewichte sind bei gleicher Epoche klein (0,1 gegen 0,2: -0,005
bis -0,007, rund 0,4 Prozent; ohne CI), und sie werden mit R5 bezahlt.
**Nebenbefund:** hohe Gewichte bringen in Epoche 1 einen signifikant besseren R1-Wert (0,5 und 1,0); das ist
dieselbe Richtung wie die Rundenbloecke (par.10.33): R1 braucht mehr Wertlernen, als der geteilte Kopf bei
0,2 bekommt, der Rest des Kopfs verkraftet es nicht. Die Bloecke loesen das ohne Policy-Kosten.

### par.10.35 Ast M: lambda 0,3 loest mixsub4 ab (2026-12-02; Koordinator)

**Laeufe:** Arme `lam03` und `lam07` (wie mixsub4, lambda 0,3 bzw. 0,7 in allen Runden), je 2 Seeds, 4 Epochen,
Kette `tools/chains/entity_margin_lamvar.ps1`. Auswertung `checkpoint_val_eval.py --margin-fields` auf der GPU
(Maschine sonst frei; mixsub4 ep2 im selben Lauf liefert gepoolt 0,19603 wie die CPU-Auswertungen), Artefakte
`entity_margin_lamvar_eval_eu.json`, `entity_margin_lamvar_eu_metric.json`. Vergleich wie par.10.33 (Seeds
gepoolt, gegen mixsub4 ep2, Datei-Bootstrap 1000 Ziehungen, * schlechter, + besser).

| Arm | Brier gepoolt ep1 / ep2 / ep3 / ep4 | Policy ep1 / ep2 / ep3 / ep4 |
|---|---|---|
| lam03 | 0,19735 / **0,19559** / 0,19614 / 0,19739 | 1,4582 / 1,3845 / 1,3553 / 1,3392 |
| mixsub4 (lambda 0,5) | ep2 0,19603 | 1,4586 / 1,3852 / 1,3560 / 1,3407 |
| lam07 | 0,19722 / 0,19621 / 0,19788 / 0,20078 | 1,4583 / 1,3855 / 1,3564 / 1,3403 |

Je Runde am besten Checkpoint (beide ep2), dBrier (dU-Brier):
- lam03: R1 -0,00058 + (-0,00041) | R2 -0,00043 (-0,00030) | R3 -0,00061 (-0,00050) | R4 -0,00014 (-0,00026) |
  R5 -0,00046 (-0,00031).
- lam07: R1 +0,00034 (+0,00036) | R2 +0,00042 (+0,00050) | R3 -0,00020 (+0,00010) | R4 +0,00069 (+0,00046) |
  R5 -0,00052 (-0,00036 +).

Kalibrierungs-Steigung von E[u] (u_real auf E[u], par.4l) R1-R5: lam03 0,653 / 0,761 / 0,838 / 0,927 / 1,033;
mixsub4 0,633 / 0,749 / 0,825 / 0,922 / 1,028; lam07 0,625 / 0,739 / 0,816 / 0,908 / 1,021. Brier-Minimum bei
allen drei in Epoche 2.

- **Regel (par.4j, lambda-Variation):** lam03 ep2 ist in keiner Runde signifikant schlechter und in R1 (Brier)
  signifikant besser. **lam03 loest mixsub4 als Basis ab**; neues bestes Checkpoint (gepoolt 0,19559),
  Policy-Fehler gleich (-0,0008). lam07 loest nicht ab (keine Runde besser im Brier).
- Die Abstaende sind klein, die CIs aber eng: Vermutung (HERLEITUNG, nicht geprueft), dass die Laeufe bei
  gleichem Seed denselben Zufallsstrom haben (lambda aendert nur das Ziel) und der Vergleich damit faktisch
  gepaart ist, anders als bei A1/A2 (par.10.33).
- **Rand der Reihe:** Brier, U-Brier und Steigung verbessern sich monoton von 0,7 ueber 0,5 nach 0,3; das
  Optimum kann unter 0,3 liegen. lambda 0,3 ist damit VORLAEUFIG; ein Punkt darunter (z.B. 0,1) ist nicht
  registriert (Nutzer-Entscheid). Folgen fuer schon registrierte Laeufe: A1-Sonde, Sweep und A1/A2 stehen
  auf der Basis lambda 0,5; ihre Befunde sind Vergleiche gegen diese Basis.
- **ENTSCHIEDEN (Nutzer 2026-12-02: *"ich wuerd es fuer die generation mit lambda 0.3 dann mal lassen
  und mich langsam ins self play begeben"*):** lam03 ist das Wertziel des Erzeugers fuer diese
  Generation; keine weiteren Offline-Arme zu Ast M vor dem Self-Play, kein Punkt unter 0,3. lambda
  bleibt vorlaeufig und wird beim g2-Training auf den g2-Daten nachgeprueft. Fahrplan: Stammdatei par.6c.

### par.10.36 Ast M: A1 nachtrainiert auf lam03 ep2 (registriert 2026-12-02, VOR dem Lauf; Nutzer: *"A1 nachtrainiert auf lam03"*)

**Frage:** traegt die Form der A1-Sonde (par.10.33: Rumpf und Hauptausgang eingefroren, vier Rundenbloecke
R1-R4 lernen, jeder Block behaelt den Stand seines Auswahl-Minimums) als Arm auf der neuen Basis lam03 ep2
(par.10.35)? Sie loest den Epochen-Zielkonflikt des Kaltstarts (Rumpf am besten in ep2, R1-Block in ep4) und
ist gepaart: der Hauptausgang IST lam03 ep2, R5 liest ihn unveraendert, der Policy-Kopf ist eingefroren.

**Lauf:** `tools/probes/round_block_probe.py` mit `--recipe models/entity_margin_lamvar.recipe.json
--recipe-class lam03` (Abgleich gegen das Trainings-Manifest des Checkpoints wie bisher, Abweichung =
Abbruch), Checkpoints `models/alphazero_entity-marginlam03-s{1,2}_ep2.pth`, 4 Epochen, Seed = Trainings-Seed,
GPU, Kette `tools/chains/entity_round_block_posttrain_lam03.ps1`. Neu: `--save-checkpoint` speichert das
Netz im Stand "fruehstopp_je_block" als `models/alphazero_entity-marginlam03a1-s{1,2}.pth` (Version
`entity-marginlam03a1-s{1,2}`, Puffer `margin_round_mode` = leaf; der Suchwert ist damit der A1-Wert).
Artefakte `evaluations/artifacts/round_block_posttrain_lam03_s{1,2}.json`.

**Messgroessen und Grundmenge (wie par.10.33):** Pruefhaelfte des Tessa-Val-Satzes (75 von 150 Dateien,
Seed 20261201), Zeilen R1-R4 mit endlichem M* und value_weights > 0; Einheit je Zustand; Block minus
Hauptausgang desselben Netzes = Suchwert A1 minus Suchwert lam03 ep2 auf denselben Zeilen; Datei-Bootstrap
1000 Ziehungen, Seed 20261201. Zeile "fruehstopp_je_block" ist massgeblich (Auswahl auf der anderen Haelfte).

**Regel (vor dem Lauf festgelegt):** A1 nachtrainiert loest lam03 ep2 als Basis fuer M3 ab, wenn (a) in
BEIDEN Seeds keine Runde R1-R4 in Brier oder U-Brier signifikant schlechter ist und (b) R1 im Brier in
mindestens einem Seed signifikant besser ist und im anderen dasselbe Vorzeichen hat. R5 und Policy sind per
Bau gleich und werden nicht gemessen; die Pruefung "Rumpf unveraendert" muss gruen sein, sonst ist der Lauf
ungueltig. Mitberichtet: E[u]-Steigung je Runde und die beste Epoche je Block. Nicht Teil der Regel:
Paritaet nativ gegen PyTorch auf dem gespeicherten Checkpoint (M2-Werkzeug), danach CPU.

**Ergebnis (2026-12-02, Koordinator):** Laeufe Seed 1 und 2, Wanduhr 514 / 501 s (GPU, Maschine sonst frei),
Pruefung "Rumpf unveraendert" in beiden gruen. Artefakte `round_block_posttrain_lam03_s{1,2}.json`, Checkpoints
`models/alphazero_entity-marginlam03a1-s{1,2}.pth`. Grundmenge Pruefhaelfte, n = 28.520 / 33.715 / 32.918 /
31.765 Zustaende R1-R4; Einheit Suchwert A1 minus lam03 ep2 je Zustand (gepaart), Datei-Bootstrap 1000 Ziehungen;
* = CI ganz unter 0 (A1 besser). Zeile "fruehstopp_je_block", beste Epoche R1/R2/R3/R4 = 4/3/1/3 (s1), 4/4/1/1 (s2):

| Runde | dBrier s1 | dBrier s2 | dU-Brier s1 | dU-Brier s2 | E[u]-Steigung Haupt -> A1 (s1 / s2) |
|---|---|---|---|---|---|
| R1 | -0,00171 | -0,00378 * | -0,00188 | -0,00382 * | 0,609 -> 0,854 / 0,611 -> 0,935 |
| R2 | -0,00030 | -0,00157 * | -0,00026 | -0,00130 * | 0,705 -> 0,714 / 0,668 -> 0,693 |
| R3 | -0,00072 | -0,00111 | -0,00057 | -0,00106 * | 0,804 -> 0,853 / 0,795 -> 0,842 |
| R4 | -0,00015 | -0,00034 | -0,00011 | -0,00030 | 0,916 -> 0,906 / 0,916 -> 0,924 |

- **Regel bestanden:** (a) in keinem Seed ist eine Runde in Brier oder U-Brier signifikant schlechter (alle
  Punktschaetzer negativ); (b) R1 im Brier in Seed 2 signifikant besser, in Seed 1 gleiches Vorzeichen (CI
  -0,00401 bis +0,00059). **Kandidat fuer M3 ist `entity-marginlam03a1`** (Fahrplan Stammdatei par.6c Nr. 1).
- Der R1-Block hat sein Minimum in beiden Seeds in der LETZTEN Epoche (4 von 4) erreicht; mehr Epochen koennten
  R1 weiter verbessern (nicht gemessen). Fuer M3 bleibt der Stand wie registriert.
- Ohne Fruehstopp (letzte Epoche) waeren R3/R4 schlechter als mit (Punktschaetzer um 0 bis positiv); der
  Fruehstopp je Block traegt also, wie in der Sonde (par.10.33).
- Gleiche Groessenordnung wie die Sonde auf mixsub4 (R1 -0,00189 / -0,00375), d.h. die Blockwirkung addiert sich
  zur lambda-Verbesserung (par.10.35) und wird von ihr nicht aufgezehrt.
- **Paritaet nativ gegen PyTorch (Fahrplan par.6c Nr. 2): BESTANDEN** (2026-12-02, `entity_native_margin_parity.py`,
  Artefakt `entity_native_margin_parity_lam03a1.json`, 34,3 s, installiertes Wheel unveraendert seit der Anker-Pruefung
  vom selben Tag). Grundmenge 600 Korpus-Zustaende (465 Drafting, 135 Tiling), Einheit Absolutabweichung je
  Ausgabewert, Toleranz 1e-3: max. Abweichung `value` 2,1e-6 (s1) / 1,9e-6 (s2), `value_p`/`value_eu` und
  `value_*_main` unter 1,1e-6, Policy unter 3,1e-5. Gelesener Block = Runde des Zustands auf allen Zeilen
  (`block_falsch` 0; Zeilen je Block R1-R4 152 / 123 / 125 / 127, Hauptausgang 73). Berichtigung zu par.4j
  "Nachgeholt": das Werkzeug schreibt die Runde je Zustand zwar nicht in `zustaende.runden`, prueft aber den Block je
  Zeile aus dem Flachvektor (`entity_native_margin_parity.py:116-120`). Tiling: das Netz-Tiling S0 liest den Ausgang
  `value` ueber den K7-Namensleser (Netz-Tiling par.10.21), also den A1-Wert; die 135 Tiling-Zustaende sind in der
  Paritaet enthalten.

### par.10.37 Ast M, Stufe M3: gespiegelte Arena lam03a1 gegen g1 (registriert 2026-12-02, VOR dem Lauf; Nutzer: *"Ja, vorbereiten"*)

**Aufbau (Stammdatei par.7a, Fahrplan par.6c Nr. 3):** Seite A = Referenz g1 = `alphazero_entity-g1k_brierbest.onnx`
(WDL) mit der Linien-Spec `models/entity_line_tiling_s0_k6.spec.json` (Strafleisten-Korrektur aus dem Env-Default
0,3). Seite B = Kandidat `entity-marginlam03a1` mit Blattwert E[u] (`export_onnx.py --margin-leaf-mode eu`, Datei
`alphazero_entity-marginlam03a1-s<k>_leafeu.onnx`; Grundsatzentscheid par.4j (b): E[u] ist der Standard) und
`models/entity_line_tiling_s0_k6_margin.spec.json` = Linien-Spec plus `floor_shaping_w` 0 (keine Doppelzaehlung
der offenen Strafe, par.4j). Beide @400, c_puct 1,5, `MOSAIC_ENTITY_NATIVE=1`, Blockgroesse 5, Deckel 200 Paare je
Seed, SPRT p0 0,50 gegen p1 0,65 (alpha = beta = 0,05), Seeds 20261871 und 20261872, `--log-games`, Kette
`tools/chains/entity_m3_arena.ps1 -CandidateSeed <k>`.

**Vorpruefung (2026-12-02):** der E[u]-Export gibt unter `value` 2 E[u] - 1 aus (ONNX-Lauf, beide Seeds); der native
Pfad meldet `blatt=Eu` und weicht auf 200 Korpus-Zustaenden hoechstens 2,6e-6 von tract ab (max |value - (2
value_eu - 1)| 3e-8, dagegen bis 0,15 von 2 value_p - 1, d.h. der Blattwert ist tatsaechlich umgestellt).

**Regel (Uebernahmeregel par.4j, gespiegelt nach Stammdatei par.7a):** Ast M in der Form lam03a1/E[u] wird
Erzeuger von g2, AUSSER (a) ein Seed endet auf H1 (Referenz deutlich besser), oder (b) der gepoolte Block-z der
Siegquote ist <= -1,96, oder (c) die gepaarte Margin-KI (Block-Ebene, gepoolt) liegt ganz unter -3 Punkten je
Partie. In diesen Faellen Nutzer-Entscheid; nach par.4j (c) wird dann die Form nachgebessert, nicht der Ast
verworfen. Ende am Deckel ohne SPRT-Entscheid zaehlt wie H0. Bericht: die sechs Standard-Kennzahlen je Seite
(`tools/probes/` Spaltenauswertung wie K6b, Plattenpunkte je Kriterium), dazu die Kennzahlen der Runde 1
eigens (Fahrplan par.6c, Wiedervorlage A1).

**Offen vor dem Start (Nutzer):** welcher Seed des Kandidaten (s1 oder s2) spielt. Lage: im Kaltstart hat lam03
s1 den besseren gepoolten Val-Brier (Abstand zur Referenz des Laufs +0,00263 gegen +0,00176), s2 den leicht
besseren Policy-Fehler (+0,0700 gegen +0,0661, `entity_margin_lamvar_eval_eu.json`); das Nachtraining der Bloecke
brachte s2 mehr (R1 -0,00378 gegen -0,00171, par.10.36). Die Huelle (`envelope_search_c` 1,0) bleibt auf BEIDEN
Seiten wie in der Linien-Spec; ob sie mit dem Rest-Kopf doppelt zaehlt, ist nicht geprueft (par.4j "die Huelle
entsprechend pruefen", Abbau nach Suchknoepfe par.4f).

**Ergebnis M3 (2026-12-02, Koordinator), Kandidat Seed 2 (Nutzer: *"M3 mit seed 2"*):** Artefakte
`paired_m3_g1k_vs_lam03a1s2_s2026187{1,2}.json`, Wanduhr 1.036 / 518 s (8,6 s je Partie, 10 Threads, Maschine sonst
frei). Beide Seeds enden auf H0 (Referenz g1 NICHT deutlich besser): Seed 1 nach 60 Paaren 54:66 (LLR -3,27),
Seed 2 nach 30 Paaren 21:39 (LLR -3,40). Gepoolt (18 Bloecke zu 5 Paaren, Einheit Punkte je Partie, B minus A):
Margin **+7,35, KI [+3,72; +10,98]** (Seed 1 +6,05 SE 2,20; Seed 2 +9,95 SE 3,44), Siegquote des Kandidaten 58,3 %,
Block-z **+2,14**. **Regel: keiner der Ausschlussfaelle (a)-(c) -> Ast M in der Form lam03a1/E[u] wird Erzeuger von
g2.** Der Kandidat ist darueber hinaus signifikant besser als g1 (nicht Teil der Regel).

Sechs Standard-Kennzahlen (`arena_column_probe.py`, `plate_points_from_arena.py --block 5`, Artefakte
`arena_columns_paired_m3_*` und `plate_points_paired_m3_*`; je Modell, Seed 1 / Seed 2, n = 120 / 60 Partien):

| Kennzahl | g1 | lam03a1/E[u] |
|---|---|---|
| eigene Punkte | 47,5 / 44,4 | 53,5 / 54,4 |
| Margin | -6,05 / -9,95 | +6,05 / +9,95 |
| volle Spalten je Partie | 0,68 / 0,73 | 0,96 / 1,03 |
| Spalten >= 4, lange Reihen | 2,24 / 2,20; 3,12 / 3,25 | 2,36 / 2,43; 3,15 / 3,10 |
| Strafpunkte je Partie | 9,40 / 9,32 | 12,98 / 12,25 |
| Platzierungspunkte (gepaart, Kandidat minus g1) | | +5,29 KI [+2,44; +8,14] / +7,67 [+4,34; +11,00] |
| Plattenpunkte (gepaart) | | +3,31 [+1,78; +4,83] / +2,77 [+1,03; +4,50] |

Je Kriterium (gepaart, Kandidat minus g1) tragen vor allem Vertikale Reihen (+3,64 KI [+1,96; +5,31] / +5,69 [+2,27;
+9,10]) und in Seed 1 Spezialfelder (+2,67 [+0,84; +4,51]). Der Kandidat nimmt rund 3,6 / 2,9 Strafpunkte je Partie
MEHR (gepaart signifikant); erwartete Richtung bei Strafleisten-Korrektur 0 (die offene Strafe steckt im Rest-Kopf),
und er holt sie ueber Platzierung und Platten mehrfach zurueck. Wanderung der Reihenauslastung: lange Reihen gleich.

Lesart und Grenzen: gemessen ist das PAKET (Margin-Kopf, lambda 0,3 mit q 1/4, A1-Bloecke, Blattwert E[u],
Strafleisten-Korrektur 0) gegen g1 (WDL, Linien-Spec); welcher Teil wie viel bringt, sagt diese Arena nicht.
Gepoolte Schaetzer nach SPRT-Fruehstopp sind nicht unverzerrt; beide Seeds zeigen dieselbe Richtung. Kennzahlen der
Runde 1 eigens (Wiedervorlage A1): nicht ausgewertet, die vorhandenen Werkzeuge schluesseln nicht nach Runde auf.


### par.11 Abschluss (2026-12-02, Nutzer: *"1 und 2 schliessen"*)

Die Frage dieser Prereg ist beantwortet (par.10.37). Offene Folgearbeiten, verschoben in den Fahrplan der Stammdatei
`PREREG_entity_search_generations.md` par.6c ("Bewusst NICHT vor dem Self-Play" und "Wiedervorlagen fuer das
g2-Training"): M4 (Blattwert P(Sieg) gegen E[u], nach dem Start der Erzeugung, Nutzer-Entscheid), M5 (Beimischung
als zerlegte Kreuzentropie gegen `root_win_p` statt `root_q`, sobald `root_win_p` P(Sieg) ist), M6 (Abbau der
Punkte-Koepfe), lambda auf den g2-Daten (0,3 gegen 0,5), A1-Bloecke auf dem g2-Checkpoint, die zwei Kopf-Tests
(Epochen entkoppeln, kleinerer Kopf). Ergebnisse dazu kommen in eine neue Prereg, nicht mehr hierher.

## Rueckbau 2026-12-28

Entfernt aus `train.py`: die selbstregelnden Verlustgewichte (`--loss-weighting`,
`engine/py/loss_weighting.py`), `--margin-form-sigma` und `--margin-form-sigma-by-round` sowie
`--margin-round-blocks`. Die Arme `selfregheads` und `selfregrounds` sowie Trainingskommandos mit diesen
Optionen sind aus dem Baum nicht mehr fahrbar. Es bleiben alle `--margin-form-teacher*` (das Champion-Rezept
traegt die Schluessel) und der Block-Weg des Champions ueber `tools/probes/round_block_probe.py`.
