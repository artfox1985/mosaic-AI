<!-- STATUS: ENTSCHIEDEN | Frage: Wie spielt das g2-Netz ohne Traeger-Maske gegen g2-b01, an der Policy-Epoche 7 (g2-b25) und an Epoche 2 (g2-b28)? | Beleg: GESCHLOSSEN auf Nutzer-Anweisung 2026-12-14; g2-b25 schadet (gepoolt -2,19 Punkte je Partie, z -3,00), g2-b28 ohne nachgewiesenen Unterschied (z +1,70); in g2 blieb die Maske (par.3, par.4); ab g3 ohne Maske (Nutzer 2026-12-10, `PREREG_entity_g3_window.md` par.13.2; Nachtrag im Schluss). -->
# Ohne Traeger-Maske: g2-b25 und g2-b28 gegen g2-b01

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.5b (Absaetze zu g2-b25, Arena g2-b25 gegen g2-b01, Arena g2-b28 gegen g2-b01) (Nutzer: *"die stammdatei ist viel zu gross"*); der Text ist woertlich verschoben, angepasst sind nur
Ueberschriften und Querverweise. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen
`PREREG_entity_search_generations.md`; Verweise auf Absaetze, die im Fenster geblieben sind, lauten "g2-Fenster
par.X" (`PREREG_entity_g2_window.md`). Kopplung mit g2-b10, Schranke Rueckrichtung, g2-b10 und g2-b26 stehen in `PREREG_entity_g2_value_head_retrain.md`.

## par.1 g2-b25: Auftrag und Umsetzung

g2-b25 (Nutzer 2026-12-03: *"ich wuerd dann einen ast anwerfen mit mehr epochen und ohne maskierung damit wir wissen wo
das minimum lt. policy ist. mit dem koennen wir dann die arena anwerfen"*): startet nur, wenn die Tessa-Auswertung
der Policy-Kurve die Leseregel "Maske faellt" erfuellt. Rezept wie g2-b01 (8 Epochen, lr_t_max 12, Warmstart g1-b58,
Epochen-Checkpoints, 2 Seeds), nur ohne `MOSAIC_CARRIER_MANIFEST`; A1 als Standardschritt auf dem Arena-Checkpoint.
Gewaehlt wird die Epoche mit der kleinsten Policy-Val auf dem g2-Val-Split (nicht die Brier-beste); mitberichtet
Brier je Epoche, weil der Wertkopf bei g2-b01 sein Minimum frueher hatte (s1 Epoche 2, s2 Epoche 1, `PREREG_entity_g2_dose_curve.md` par.7b). Arena wie
bei g2-b01: Tor gegen g1-b58 und Fortschrittsmarke gegen Tessa (g2-Fenster par.9). Fuer das Paket der zweiten Maschine (g2-Fenster par.5b; seit 2026-12-08 `PREREG_entity_g2_input_package.md`)
heisst "Maske faellt": die Arme trainieren ohne Traeger-Manifest.
Umsetzung (2026-12-03, vorbereitet fuer die zweite Maschine, `tools/chains/entity_g2_b25_remote.md`): Rezept
`models/entity_g2_b25.recipe.json` = g2-b01-Rezept mit dem Manifest `pdose2000` (alle Fenster-Dateien tragen Policy,
inhaltlich keine Maske, wie g2-b20); so wird der Trainings-Monolith von g2-b20 wiederverwendet. Folgekette
`tools/chains/entity_g2_b25_followup.ps1` waehlt die Policy-val-beste Epoche aus dem Manifest, dann A1, Export,
Paritaet, Tessa (Seeds 20262513/20262523) und Tor (20262514/20262524).

## par.2 Umgebung von A1 und ERGEBNIS g2-b25

**Umgebung von A1 und b26 auf g2-b25 (Nutzer-Hinweis 2026-12-03):** `round_block_probe.py` nimmt die Umgebung aus dem
Trainings-Manifest des Checkpoints. Das von g2-b25 traegt das Traeger-Manifest pdose2000 und bricht gegen das Rezept
von g2-b01 ab (`recipe_settings`, Vergleich der Rezept-Umgebung mit dem Manifest); mit dem b25-Rezept fehlte der
Tessa-Val-Cache (der Traeger-Satz steht im Fenster-Schluessel, `corpus_dataset.py`, `+carriers:`). A1 und b26 laufen
darum mit `--train-manifest` auf das Manifest von g2-b01 desselben Seeds. Das ist dieselbe Wertaufgabe: das
Traeger-Manifest setzt nur das Policy-Gewicht (`corpus_dataset.py`, `pol_w = 0.0` fuer Nicht-Traeger), A1 und b26
trainieren nur Wert; die Manifeste von g2-b01 und g2-b20 (gleiche Umgebung wie g2-b25) unterscheiden sich in der
Umgebung nur im Traeger-Manifest (geprueft an den s1-Manifesten). Folgen: vorhandene Caches (Monolith 6efe3bdace3a,
Tessa-Val 2867d7ca9ff7), das Artefakt nennt das b01-Manifest als `train_manifest`.
**Berichtigung (2026-12-03, aus `round_block_posttrain_g2-b25s{1,2}.json`):** die Loesung mit dem b01-Manifest ist
auf der zweiten Maschine NICHT gelaufen. A1 lief in beiden Seeds mit dem eigenen b25-Manifest (`train_manifest`)
und dem Rezept `entity_g2_b25`, der Val-Cache `.cache_fc527bedb0b2.h5` wurde dabei neu gebaut. Die Grundmengen
stimmen mit A1 von g2-b01s1 ueberein (Feld `n`: 4.916.099 Trainingszeilen, Pruefhaelfte R1-R4 126.918 Zeilen,
75 Dateien); die Umgebung unterscheidet sich nur im Traeger-Manifest (Feld `env`). g2-b26 nimmt dieselbe
Umgebung (`tools/chains/entity_g2_b26_remote.ps1`, berichtigt).

**ERGEBNIS g2-b25 (2026-12-03, zweite Maschine, Artefakte von dort uebernommen):**
- **Epochen** (g2-Val-Split, 40 Dateien, `manifest_train_g2-b25s{1,2}_p_*.json`): s1 Policy-Minimum Epoche 7
  (1,2761), Brier-Minimum Epoche 1 (0,18434); s2 Policy-Minimum Epoche 7 (1,2770), Brier-Minimum Epoche 1 (0,183985,
  Epoche 2 0,183993). **Beide Seeds Fall 1 der Schranke (Kopplung):** g2-b26 laeuft auf `_p_ep7` beider Seeds.
- **Nachtrag Epochenverlauf gegen g2-b01 (2026-12-03, gelesen aus `manifest_train_g2-b{01,25}s{1,2}_p_*.json`,
  `epoch_history`, g2-Val-Split 40 Dateien; Policy-Val-Verlust / `value_val_brier`, s1 und s2):** g2-b01 am
  Arena-Stand (Brier-beste Epoche: s1 Ep. 2, s2 Ep. 1) 1,3379 / 0,18325 und 1,3493 / 0,18372; g2-b25 Ep. 2 1,2972 /
  0,18474 und 1,2982 / 0,18399; Ep. 4 1,2816 / 0,18819 und 1,2817 / 0,18665; Ep. 7 (Arena-Stand) 1,2761 / 0,19217 und
  1,2770 / 0,19018. Der Arena-Stand von b25 hat also die bessere Policy (-0,062 / -0,072) und den schlechteren Wert
  (Brier +0,0089 / +0,0065); von Epoche 2 auf 7 gewinnt die Policy noch 0,021, von 4 auf 7 nur 0,005. Ohne Maske
  steigt der Brier schneller als mit (Ep. 7: g2-b01 0,18585 / 0,18578), der Wert-Trainingsverlust faellt schneller
  (3,946 / 3,945 gegen 4,036 / 4,035), `value_val_loss` steigt schneller (4,361 / 4,357 gegen 4,263 / 4,262).
  Lesart (HERLEITUNG): b25 tauscht Policy gegen Wert, und die Auswahl nach Policy-Minimum liegt weit hinter dem
  Brier-Minimum; das passt zum Tor-Bild (mehr Platten, mehr Strafleiste, Summe null). Folge: lambda-Sweep ohne Maske
  (`PREREG_entity_g2_lambda_sweep.md` par.1, Absatz "Umstellung des Sweeps").
- **A1** auf Epoche 7 (Pruefhaelfte Tessa-Val, 75 Dateien, Brier je Zustand, Bloecke minus Hauptkopf, Fruehstopp je
  Block, negativ = Block besser): s1 R1 -0,0010 [-0,0024; +0,0004], R2 -0,0051 [-0,0077; -0,0023], R3 -0,0045
  [-0,0061; -0,0029], R4 -0,0019 [-0,0030; -0,0009]; s2 R1 -0,0017 [-0,0032; -0,0001], R2 -0,0060 [-0,0087; -0,0035],
  R3 -0,0044 [-0,0062; -0,0029], R4 -0,0028 [-0,0039; -0,0016]. Keine Runde schlechter: abgenommen. Deutlich
  groesser als bei g2-b01 (HERLEITUNG: der Hauptkopf steht in Epoche 7 weit hinter seinem Brier-Minimum; Runde 5
  liest ihn unveraendert, genau das ist die Luecke, die g2-b26 schliessen soll). Paritaet beider Exporte bestanden.
- **Tor gegen g1-b58** (gespiegelt, A = g1-b58, @400, Blockgroesse 5; Margin = b25 minus g1-b58, Punkte je
  Partie, Block-SE ueber Bloecke a 5 Paare): s1 (Seed 20262514) SPRT H0 nach 80 Paaren (LLR -4,19), Siege 73:87,
  Sweeps 18:25, McNemar p 0,36, Block-z fuer b25 +1,20 (16 Bloecke), **Margin +0,58** (SE 1,17, z +0,50). s2 (Seed
  20262524) Deckel 200 Paare, LLR -3,03 (H0), Siege 205:195, Sweeps 51:46, McNemar p 0,69, Block-z -0,52 (40
  Bloecke), **Margin -0,26** (SE 0,84, z -0,30). Gepoolt (56 Bloecke): Siegquote b25 50,4 %, Block-z +0,18, Margin
  -0,02 (SE 0,69). **Lesart: in beiden Seeds nicht unterlegen, kein Hinweis auf Ueberlegenheit.** Neben g2-b01
  (gepoolt +2,16 [+0,39; +3,91], g2-Fenster par.9) nur als Hinweis lesbar (andere Arena-Seeds, kein gepaarter Vergleich).
- **Fortschrittsmarke gegen Tessa** (A = g2-b25, Deckel 50 Paare; Margin Tessa minus b25): s1 H0 nach 50 Paaren
  (LLR -3,61), Siege 42:58, Margin +1,11 (SE 2,59, 10 Bloecke); s2 H0 nach 20 Paaren (LLR -3,30), Siege 11:29,
  McNemar p 0,012, Margin +10,12 (SE 3,68, 4 Bloecke). g2-b01 lag bei 3,20 und 0,55 hinter Tessa.
- **Sechs Kennzahlen, Tor** (je Partie, A = g1-b58 / B = g2-b25; s1 n = 160, s2 n = 400 Bretter je Seite;
  Differenzen A minus B mit 95-%-KI ueber die Paare; `arena_columns_gate_g2-b25s*`, `plate_points_gate_g2-b25s*`):
  1. Reihen: Fuellung 18,02 / 17,89 und 18,10 / 17,81; volle Zeilen 0,08 / 0,10 und 0,06 / 0,12.
  2. Spalten: voll 0,93 / 0,96 und 0,92 / 1,00; max. Hoehe 5,64 / 5,69 und 5,64 / 5,68; >= 4: 2,38 / 2,25 und
     2,37 / 2,27; >= 3: 3,31 / 3,29 und 3,38 / 3,19.
  3. Strafleiste: 8,97 / 10,19 (-1,23 [-2,51; +0,06]) und 8,52 / 10,48 (**-1,96 [-2,76; -1,17]**).
  4. Plattenpunkte: 6,52 / 7,60 (-1,08 [-2,37; +0,20]) und 8,55 / 9,57 (**-1,02 [-1,80; -0,24]**); groesster Posten
     s1 Mehrfarbige Felder 4,38 / 5,72 (n 58 Bretter mit aktivem Kriterium), s2 Vertikale Reihen 7,04 / 8,66 (n 160).
  5. Eigene Punkte: 53,85 / 54,43 und 55,95 / 55,70.
  6. Margin: -0,58 / +0,58 und +0,26 / -0,26.
  Bild: b25 holt mehr auf den Platten und verliert mehr an der Strafleiste, in s2 beides signifikant, in der
  Summe null. Gegen Tessa dieselbe Strafleisten-Luecke (b25 11,66 / 7,41 und 10,12 / 6,55).
- **Laufzeit:** Training 2.608 s (s1) und 4.070 s (s2, parallel zu den Arenen von s1), A1 858 s und 526 s; Arenen
  s1 1.317 s (Tessa) und 1.601 s (Tor) unter Nebenlast (GPU-Training s2, ab 18:32 A1 s2, im Artefakt markiert,
  keine Planungsgroesse), s2 311 s und 2.253 s. Alle 700 Partien vollstaendig (`completed`), kein 0:0.

## par.3 Arena g2-b25 gegen g2-b01

**Arena g2-b25 gegen g2-b01 (Nutzer 2026-12-03, auf der zweiten Maschine vorbereitet; registriert VOR dem Lauf):**
Anlass: gegen g1-b58 liegt b25 gepoolt bei -0,02, b01 bei +2,16; die Differenz (z etwa -1,9, HERLEITUNG aus zwei
Toren mit verschiedenen Arena-Seeds) ist nur ein Hinweis. Die Frage "bringt der Wegfall der Traeger-Maske (samt
8 Epochen, Policy-Epoche 7) etwas in der Arena?" braucht das gepaarte Paar.
- Bauform wie die 2x2-Arenen: je Seed A = g2-b01sN (A1-Netz), B = g2-b25sN (A1-Netz), eigene Specs, gespiegelt, @400,
  c_puct 1,5, Blockgroesse 5, Basis-Seed 20263101 (damit gleiche Startbedingung je Paarnummer wie in den Arenen
  b10/b01 und b26/b25, geprueft dort), `MOSAIC_ENTITY_NATIVE=1`.
- **Feste 200 Paare je Seed ohne SPRT-Stopp** (Lehre aus der fruehgestoppten s1-Arena b26/b25: ein Stopp auf H0
  verzerrt die Margin). Entscheidungsmetrik: Margin B minus A (Punkte je Partie), Block-SE aus 40 Bloecken je Seed,
  gepoolt ueber beide Seeds (80 Bloecke).
- Lesart: gepoolt z >= 2: b25 traegt (Maske faellt auch in der Arena); z <= -2: b25 schadet, die Maske bleibt;
  |z| < 2: kein Arena-Unterschied nachgewiesen, die Rezeptfrage entscheidet dann der Offline-Befund plus die
  Kosten. Dazu die sechs Kennzahlen, besonders Strafleiste und Plattenpunkte (Muster aus Tor und 2x2).

**ERGEBNIS Arena g2-b25 gegen g2-b01 (2026-12-04, zweite Maschine, Artefakte von dort uebernommen, Hashes gleich):**
- **Entscheidungsmetrik** (Grundmenge Paare der Arena, Einheit Punkte je Partie, B minus A = b25 minus b01, Block-SE
  aus Bloecken zu 5 Paaren, aus `per_pair_scores` gerechnet): s1 200 Paare, **-1,78, SE 0,97 (40 Bloecke), z -1,84**,
  KI [-3,67; +0,11], Siege b01 218 : 182 b25 (`paired_g2-b01s1_vs_g2-b25s1_s20263101_fixed200.json`); s2 200 Paare,
  **-2,60, SE 1,10 (40 Bloecke), z -2,36**, KI [-4,75; -0,44], Siege 224 : 176
  (`paired_g2-b01s2_vs_g2-b25s2_s20263101.json`); **gepoolt 400 Paare, -2,19, SE 0,73 (80 Bloecke), z -3,00**,
  KI [-3,62; -0,76]. Block-z der Siegquote von b01 (`tools/gating_block_z.py`): s1 +1,76, s2 +2,50, gepoolt +3,01.
- **Lesart: z <= -2, g2-b25 schadet, die Traeger-Maske bleibt.** Geprueft ist damit "ohne Maske an der Policy-Epoche
  7", an der der Brier um 0,007 bis 0,009 ueber dem von g2-b01 liegt (Nachtrag "Epochenverlauf gegen g2-b01"). Ob
  der Wegfall der Maske ALLEIN schadet, trennt erst g2-b28 gegen g2-b01 (Absatz unten). Dass der Brier-Anstieg die
  Ursache ist, ist eine HERLEITUNG (passt zum Bild der beiden Koepfe, nicht gemessen).
- **Laenge:** s1 lief zuerst mit SPRT und stoppte nach 50 Paaren auf H1 "b01 besser" (LLR +3,20, Margin -3,38, SE
  1,00; `paired_g2-b01s1_vs_g2-b25s1_s20263101.json`); das Nachspiel auf feste 200 Paare traegt die ersten 50 Paare
  bitgleich, die 150 Paare danach allein liegen bei -1,25 (SE 1,24, z -1,01). s2 lief ohne `--fixed-length` bis zum
  Deckel 200 Paare ohne SPRT-Entscheid (LLR +2,43), ist also ungestoppt.
- **Nebenlast s1:** das Artefakt des Nachspiels vermerkt ab 00:09 ein GPU-Training (rund 11 Kerne) parallel
  (`laufzeit.unter_nebenlast`). Der Replay aller 400 Partien divergiert nicht (`arena_columns_*`, Verdikt GRUEN), die
  ersten 50 Paare sind bitgleich zum Lauf ohne Nebenlast; fuer die Paare danach ist Kontamination damit nicht
  ausgeschlossen. s2 traegt den Vermerk nicht und zeigt fuer sich dasselbe Bild.
- **Sechs Kennzahlen** (je Partie, n = 400 Bretter je Seite und Seed, A = b01 / B = b25;
  `arena_columns_b01_vs_b25sN_*.json`, `plate_points_b01_vs_b25sN_*.json`, Differenzen A minus B mit 95-%-KI ueber
  die Paare): Reihenfuellung s1 18,14 / 17,59, s2 18,22 / 17,56; volle Zeilen 0,075 / 0,080 und 0,080 / 0,113; lange
  Reihen vollendet 3,19 / 2,97 und 3,24 / 2,96. Spalten voll 0,905 / 0,915 und 1,013 / 0,890; max. Hoehe 5,64 / 5,62
  und 5,70 / 5,64; >= 4: 2,37 / 2,27 und 2,40 / 2,24; >= 3: 3,38 / 3,21 und 3,40 / 3,15. Strafleiste 9,15 / 10,17
  (A minus B **-1,02 [-1,78; -0,25]**) und 9,15 / 10,04 (**-0,90 [-1,73; -0,06]**). Plattenpunkte A minus B
  -0,29 [-1,00; +0,42] und +0,06 [-0,71; +0,83]; je Kriterium in beiden Seeds alle KI ueber null (groesste Posten
  Vertikale Reihen -0,63 / +0,57, Spezialfelder -0,30 / -0,44, Eckplatten +0,22 / +0,37). Eigene Punkte 55,12 / 53,34
  und 55,71 / 53,11; Margin +1,78 / -1,78 und +2,60 / -2,60.
- **Wo die Punkte liegen:** nicht auf den Platten, sondern beim Legen und an der Strafleiste. Tiling-Punkte A minus B
  **+2,84 [+1,53; +4,14]** (s1) und **+2,35 [+0,94; +3,75]** (s2); Kuppel-Boni +0,28 [-0,13; +0,69] und
  **+0,64 [+0,21; +1,07]**.
- Laufzeit (Wanduhr, 14 Threads): s1 gestoppt 580 s (5,79 s je Partie), s1 Nachspiel 2.988 s (7,47 s je Partie, unter
  Nebenlast, keine Planungsgroesse), s2 2.314 s (5,79 s je Partie).

## par.4 Arena g2-b28 gegen g2-b01

**Arena g2-b28 gegen g2-b01 (Nutzer 2026-12-03: *"registrier auch die arena b25 epoche 2 gegen b01"*; registriert VOR
dem Lauf, nichts gebaut):** Anlass ist der Nachtrag "Epochenverlauf gegen g2-b01" im Ergebnis von g2-b25: die Arena
g2-b25 gegen g2-b01 vermengt den Wegfall der Maske mit der Auswahl der Policy-Epoche 7, an der der Brier um 0,007 bis
0,009 ueber dem von g2-b01 liegt. In Epoche 2 hat g2-b25 schon rund zwei Drittel des Policy-Gewinns (Policy-Val
1,2972 / 1,2982 gegen 1,3379 / 1,3493 am Arena-Stand von g2-b01) bei fast gleichem Brier (0,18474 / 0,18399 gegen
0,18325 / 0,18372; g2-Val-Split, 40 Dateien).
- **Netz:** `alphazero_g2-b25sN_p_ep2.pth` plus A1 wie bei g2-b25 (gleiche Umgebung, gleiche Abnahme: keine Runde
  schlechter als der Hauptkopf, Paritaet des Exports). Eigene Nummer **g2-b28** (Vergabe des Koordinators), weil es
  ein eigener gemessener Stand ist. Kein Rumpf-Training.
- **Bauform wie g2-b25 gegen g2-b01:** je Seed A = g2-b01sN (A1-Netz), B = g2-b28sN, eigene Specs, gespiegelt, @400,
  c_puct 1,5, Blockgroesse 5, Basis-Seed 20263101, `MOSAIC_ENTITY_NATIVE=1`, feste 200 Paare je Seed ohne SPRT-Stopp.
- **Entscheidungsmetrik:** Margin B minus A (Punkte je Partie), Block-SE aus 40 Bloecken je Seed, gepoolt ueber beide
  Seeds (80 Bloecke). Lesart: gepoolt z >= 2: die Maske faellt auch in der Arena, Arena-Stand ohne Maske ist die
  fruehe Epoche; z <= -2: mehr Policy-Material schadet selbst ohne Wertverlust; |z| < 2: kein Arena-Unterschied
  nachgewiesen. Zweite Lesung, weil gleiche Paarnummern und gleiche Seite A: Margin g2-b28 minus g2-b25 je
  gemeinsamem Block aus den beiden Arenen gegen g2-b01 (Epoche 2 gegen Epoche 7 ohne Maske); nur als Hinweis, kein
  direktes Paar.
- Dazu die sechs Kennzahlen, besonders Strafleiste und Plattenpunkte: bleibt das Muster "mehr Platten, mehr
  Strafleiste" auch in Epoche 2, haengt es an der Policy ohne Maske und nicht am ueberpassten Wert.
- Reihenfolge: nach der Arena g2-b25 gegen g2-b01; unabhaengig vom lambda-Sweep.
- Geprueft 2026-12-04: die `_p_ep2`-Checkpoints liegen auf der zweiten Maschine (alle 16 Epochen-Checkpoints beider
  Seeds gelistet); der Ersatz g2-b20sN entfaellt. Beide `_p_ep2` sind auf die Hauptmaschine kopiert (SHA256 gleich)
  und dienen dort als Bezugspunkt der Auswahlregel des lambda-Sweeps.

**ERGEBNIS Arena g2-b28 gegen g2-b01 (2026-12-04, zweite Maschine, Artefakte von dort uebernommen, Hashes gleich):**
- **Entscheidungsmetrik** (Grundmenge Paare der Arena, Einheit Punkte je Partie, B minus A = b28 minus b01, Block-SE
  aus Bloecken zu 5 Paaren, aus `per_pair_scores` gerechnet): s1 200 Paare, **+0,85, SE 0,87 (40 Bloecke), z +0,97**,
  KI [-0,86; +2,55], Siege b01 189 : 211 b28 (`paired_g2-b01s1_vs_g2-b28s1_s20263101_fixed200.json`); s2 200 Paare,
  **+1,19, SE 0,83 (40 Bloecke), z +1,43**, KI [-0,44; +2,81], Siege 188 : 212
  (`paired_g2-b01s2_vs_g2-b28s2_s20263101_fixed200.json`); **gepoolt 400 Paare, +1,02, SE 0,60 (80 Bloecke),
  z +1,70**, KI [-0,16; +2,19]. Block-z der Siegquote von b01 (`tools/gating_block_z.py`): s1 -1,19, s2 -1,43,
  gepoolt -1,85.
- **Lesart: |z| < 2, kein Arena-Unterschied nachgewiesen.** Der Wegfall der Maske allein, an Epoche 2 ohne
  Wertverlust, schadet in der Arena nicht nachweisbar und traegt nicht nachweisbar; das Vorzeichen ist in beiden Seeds
  positiv. "KI enthaelt 0" ist kein Nachweis von Gleichheit: das KI laesst bis rund +2,2 Punkte zugunsten von b28 und
  bis rund -0,2 zugunsten von b01 zu. Der Verlust von g2-b25 (gepoolt -2,19, z -3,00) haengt damit an der spaeten
  Epoche und nicht an der Maske allein (HERLEITUNG aus zwei Arenen gegen dieselbe Seite A, siehe zweite Lesung).
- **Zweite Lesung (Hinweis, kein direktes Paar):** Margin b28 minus b25 je gemeinsamem Block aus den beiden Arenen
  gegen g2-b01 (Einheit Punkte je Partie; alle 400 Partien je Seed stimmen in `game_seed`, `scoring_tile_ids`,
  Startspieler, Paar und Orientierung mit der Arena g2-b25 ueberein): s1 +2,63, SE 1,49, z +1,76; s2 +3,78, SE 1,36,
  z +2,79; gepoolt **+3,20, SE 1,00 (80 Bloecke), z +3,19**, KI [+1,24; +5,17]. Epoche 2 spielt ohne Maske besser
  als Epoche 7.
- **Bauform gegen die Vorregistrierung geprueft** (Artefakt-Felder): gespiegelt (je Paar beide Orientierungen), @400
  beide Seiten, c_puct 1,5, 40 Bloecke zu 5 Paaren, Basis-Seed 20263101, `fixed_length` true, `MOSAIC_ENTITY_NATIVE=1`,
  400 von 400 Partien beendet. Specs: `g2-b28sN.spec.json` hashgleich zu `g2-b25sN.spec.json`. Mitgeschriebener SPRT
  (H1 = b01 gewinnt 0,65): erste Grenze auf H0 nach 80 (s1) und 60 Paaren (s2), am Ende H0 (LLR -7,79 / -7,77).
  Replay aller 400 Partien je Seed ohne Divergenz (`arena_columns_b28sN_s20263101.json`, Verdikt GRUEN). Kein
  Nebenlast-Vermerk in den Artefakten; ob nebenher etwas lief, ist von hier aus UNGEPRUEFT.
- **A1-Abnahme und Offline** (`round_block_posttrain_g2-b28sN.json`, Pruefhaelfte 75 Dateien, 126.918 Zeilen R1-R4):
  Basis `alphazero_g2-b25sN_p_ep2.pth`, in keiner Runde R1-R4 ist der Block schlechter als der Hauptkopf (kein
  Brier-KI ganz ueber 0), s1 R1 signifikant besser. Paritaet des Exports bestanden (max. Abweichung 2,7e-05 bei
  Toleranz 1e-03). Tessa-Val-Satz, 150 Dateien, gepaart mit Datei-Bootstrap (`b28sN_vs_b01_pairs_all.json`, Differenz
  Referenz minus Kandidat, positiv = b28 besser): Policy-Val +0,069 / +0,076 (beide signifikant), Brier R1-R4
  +0,0003 [-0,0005; +0,0010] / -0,0000 [-0,0012; +0,0011], in keiner Runde schlechter als g2-b01, s2 R5 besser
  (+0,0036 [+0,0014; +0,0056]). Gegen g2-b25 (`b28sN_vs_b25_pairs_all.json`): Policy-Val -0,039 / -0,042 schlechter,
  Brier R3 und R4 in beiden Seeds signifikant besser (+0,0064 / +0,0065 und +0,0066 / +0,0049).
- **Sechs Kennzahlen** (je Partie, n = 400 Bretter je Seite und Seed, A = b01 / B = b28;
  `arena_columns_b28sN_s20263101.json`, `plate_points_b28sN_s20263101.json`, Differenzen A minus B mit 95-%-KI ueber
  200 Paare): Reihenfuellung s1 17,87 / 18,20 (**-0,33 [-0,55; -0,11]**), s2 17,85 / 18,05 (-0,20 [-0,41; +0,01]);
  volle Zeilen 0,115 / 0,135 und 0,098 / 0,118; lange Reihen vollendet 3,04 / 3,11 und 3,14 / 3,15. Spalten voll
  0,918 / 0,935 (-0,02 [-0,11; +0,08]) und 0,883 / 1,013 (**-0,13 [-0,23; -0,04]**); max. Hoehe 5,64 / 5,63 und
  5,62 / 5,70; >= 4: 2,29 / 2,36 und 2,35 / 2,37; >= 3: 3,32 / 3,42 und 3,32 / 3,30. Strafleiste 8,88 / 9,34
  (-0,46 [-1,20; +0,27]) und 8,47 / 9,20 (-0,73 [-1,46; +0,01]). Plattenpunkte 7,45 / 7,82 (-0,38 [-1,12; +0,37]) und
  7,07 / 7,73 (-0,66 [-1,33; +0,01]); je Kriterium (nur Paare mit aktivem Kriterium, 61-89 Paare) enthalten alle KI
  die Null bis auf Horizontale Reihen s2 (-0,28 [-0,56; -0,00]). Eigene Punkte 55,74 / 56,58 und 55,28 / 56,47;
  Margin -0,85 / +0,85 und -1,19 / +1,19.
- **Wo die Punkte liegen:** Tiling-Punkte A minus B **-1,47 [-2,79; -0,15]** (s1) und -0,94 [-2,21; +0,33] (s2);
  Kuppel-Boni -0,36 [-0,74; +0,02] und **-0,60 [-0,97; -0,22]**; Rundenstrafen aus dem Log (inkl.
  Startspieler-Marker, A minus B, negativ gezaehlt) **+1,01 [+0,11; +1,92]** und **+1,61 [+0,77; +2,44]**, b28 zahlt
  also mehr Strafe. Zur registrierten Frage "mehr Platten, mehr Strafleiste auch in Epoche 2?": die Richtung ist in
  beiden Seeds dieselbe wie bei g2-b25 (b28 mehr Plattenpunkte und mehr Strafleiste), `total_floor` und
  Plattenpunkte sind aber in keinem Seed signifikant; anders als g2-b25 verliert b28 beim Legen nicht, sondern liegt
  dort vorn.
- Laufzeit (Wanduhr, 14 Threads): s1 2.330 s (5,82 s je Partie), s2 2.342 s (5,86 s je Partie).
- **Rezeptfrage zurueckgestellt** (Nutzer 2026-12-04: *"ich kann derzeit noch nicht entscheiden ob die maske faellt.
  die datenlage ist nicht signifikant."*): die Maske bleibt bis auf Weiteres, kein Entscheid aus dieser Arena.

## Schluss (2026-12-14)

Vom Nutzer am 2026-12-14 geschlossen ("kannst schliessen"). Die Maske bleibt bis auf Weiteres (par.3, par.4). Kein weiterer Bau unter dieser Prereg.

**Nachtrag 2026-12-17 (Nutzer: "Prereg nachziehen", nach dem Abgleich `docs/audit_entity_prereg_vs_code.md` Befund 1):**
"bis auf Weiteres" galt fuer g2. Fuer g3 hatte der Nutzer schon am 2026-12-10 entschieden: alle 52.000 Partien mit
voller Suche und Policy-Ziel, keine Maske (`PREREG_entity_g3_window.md` par.13.2, Zitat dort). Umgesetzt im g3-Rezept
`models/entity_g3_train.recipe.json` (Beschreibung: "KEIN Traeger-Manifest (jede Datei traegt Policy, keine Maske)").
Alle g3-Netze, darunter der Champion-Kandidat g3-b18s2, sind ohne Maske trainiert. Die Rezeptfrage ist damit fuer die
Linie ab g3 entschieden; offen bleibt sie nur fuer einen kuenftigen Korpus, der wieder masken-pflichtige Dateien
(Schwarm, `value_only`) enthaelt.
