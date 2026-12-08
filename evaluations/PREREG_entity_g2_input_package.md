<!-- STATUS: ENTSCHIEDEN | Frage: Schaden schlecht skalierte Eingaenge (g2-b13, Skalierung im Netz-Graphen), und hilft ein Chip-Gedaechtnis im Netzeingang (g2-b14 gegen den Zwilling g2-b29 auf dem Teilfenster)? | Beleg: g2-b13 offline neutral, in g2 nicht uebernommen, Standard ab g3; g2-b14 verliert gegen g2-b29 gepoolt -2,07 Punkte je Partie (z -2,63, 80 Bloecke) und wird in g3 als eigener Ast wiederholt (par.2). -->
# Entity-Linie g2: Paket der zweiten Maschine (g2-b13 Eingangsskalierung, g2-b14 Chip-Gedaechtnis, Zwilling g2-b29)

## par.0 Herkunft

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*): die Absaetze "Paket fuer die zweite
Maschine" (mit "Bau- und Pruefdurchgang", "Warmstart-Fund", "Anweisung fuer die zweite Maschine", "g2-b13 und die
Auswahlregel"), "g2-b14 auf dem Teilfenster" (mit "Stand g2-b13", Bauform Weg B) und "ERGEBNIS Paket der zweiten
Maschine: g2-b13, g2-b14 mit Zwilling g2-b29". Der Text ist woertlich verschoben; neu sind nur dieser Vorspann und
die Ueberschriften. Werkzeuge und Ketten verweisen auf diese Absaetze unter "PREREG_entity_g2_window.md par.5b"; die
Absatznamen sind unveraendert und gelten hier. Die Zeilen g2-b13, g2-b14 und g2-b29 der Armtabelle bleiben im
g2-Fenster und verweisen hierher. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen `PREREG_entity_search_generations.md`;
Absatzverweise ohne Dateinamen ("par.5b", "par.9", "Absatz oben", "Absatz ... unten") meinen das g2-Fenster
`PREREG_entity_g2_window.md`, soweit der Absatz nicht in dieser Datei steht.

## par.1 Paket, Bau und Teilfenster (registriert 2026-12-03)

**Paket fuer die zweite Maschine (Nutzer 2026-12-03: *"passt b14 auch in das paket?"*, *"da es sowieso einen cache
neubau gibt koennen wir b13 evtl dazunehmen?"*, *"dann hat die zweite maschine ein schoenes paket"*):** g2-b13, g2-b14
und S1 (g2-b16) teilen sich EINEN Bau- und Pruefdurchgang (ein Wheel, eine Lib-Suite, eine Anker-Invarianz,
Paritaets-Fixture), laufen aber als getrennte Arme mit je eigenem Paar (eigener Cache fuer b14 und S1, b13 auf dem
Cache von g2-b01); S2/S3 (g2-b23/b24) folgen dort
als Kette. Reihenfolge auf der zweiten Maschine: b13 und b14 auf NUM_ACTIONS 415 (Cache und Training), erst danach der
Python-Teil von S1 (NUM_ACTIONS 451) und der S1-Cache; so aendert jeder Arm gegen g2-b01 genau eine Sache. Hier gebaut
wird erst nach dem Ende der Dosis-Kette (laufende Trainings importieren die Python-Module frisch).
- Stand g2-b14: Rust- und Python-Teil gebaut (Stammdatei, "Bau Ast C"); Teilfenster und Zwilling siehe unten.
- **Bau- und Pruefdurchgang (2026-12-03, Stand Commit c6275b1f plus Warmstart-Fix):** Lib-Suite 976 gruen, 0 rot,
  28 ignoriert; `cargo test --release --no-run` gruen; Wheel gebaut und installiert. Ein Lauf der Lib-Suite unter
  Nebenlast (Feldpruefung ueber 2.000 Pickles parallel) war in `self_play::opponent_net_tests::role_swap_gives_the_same_game`
  rot (Seed 21) und allein wie im lastfreien Gesamtlauf gruen: Lastabhaengigkeit, kein Befund der Aenderungen.
  **Anker-Invarianz** gegen `hv4_anchor` in beiden Modi GRUEN, 1.763 Schritte Feld fuer Feld
  (`anchor_v2_drift_live_wheel_20261203.json`, `anchor_v2_conservation_20261203.json`); neu sind nur additive
  Record-Felder. **Paritaet eines 920er-Netzes** (Testnetz: A1-Netz g2-b01s1 mit verbreiterter erster Schicht und
  zufaelligen Chip-Gewichten, n = 600 Zustaende aus `selfplay_g1-b58-policy_*`): nativ gegen PyTorch max. 3,8e-5,
  bestanden (`entity_native_margin_parity_chiptest920.json`); Kurz-Arena desselben Netzes in der nativen Suche
  (4 Partien, 20 Sims) vollstaendig. Die Paritaets-Fixture der Engine ist Teil der Lib-Suite. S1 ruht im Wheel
  hinter dem Tor "Policy-Breite >= 451"; sein Python-Teil folgt nach den Trainings von b13, b14 und b29.
- **Warmstart-Fund (2026-12-03, behoben):** `train.py` haengte bei verbreitertem Eingang die Nullspalten HINTEN an.
  g1-b58 hat 890 = 888 + Buchungs-Block, g2-b14 920 = 888 + 30 Chip-Werte + Buchungs-Block; die Buchungs-Gewichte
  waeren auf die ersten zwei Chip-Werte gefallen und die Buchung haette Null bekommen. Jetzt
  `train.widen_flat_input_weight`: die neuen Spalten kommen vor den Buchungs-Block (Test
  `tools/tests/test_widen_flat_input_weight.py`, gleiche Ausgabe vor und nach dem Verbreitern).
- **Anweisung fuer die zweite Maschine:** `tools/chains/entity_g2_package_remote.md` mit den Ketten
  `entity_g2_b13_followup.ps1` und `entity_g2_b14_followup.ps1`.
- **g2-b13 und die Auswahlregel (Nutzer 2026-12-03 *"Ja, anpassen"*):** A1-Stand nach der Regel wie registriert
  (Tessa-Val-Satz, Bezugspunkt g2-b01sN an seiner Brier-besten Epoche, s1 Epoche 2, s2 Epoche 1). b13 hat keine
  Arena; "nichts gewonnen" bricht die Kette deshalb nicht ab, nur "keine Epoche besteht" (berichtet).

**g2-b14 auf dem Teilfenster (Nutzer 2026-12-03: "Teilfenster + Kontrolle"; registriert VOR jedem Lauf):** Die
Chip-Felder (`hidden_bonus_chip_kinds`, `spent_bonus_chips`) tragen erst Records ab 3d3e0fcf. Im g2-Fenster fehlen sie
in 600 Dateien (Tessa-Sockel `v35-b16-policy-s400-k12` 200, v34-b01-Schwarm 400; Stichprobe je Klasse), im
Tessa-Val-Satz in allen geprueften 75 von 150 Dateien; der Record-Export bricht dort bewusst ab.
- **Teilfenster:** `data/window_entity_g2_chipmem.txt`, 2.000 Dateien = g2-Fenster ohne diese drei Klassen, gebaut mit
  `tools/build_window_entity_g2_chipmem.py`; Feldpruefung jeder Datei: alle 2.000 tragen das Feld. Val-Split
  val_frac 0,02 = dieselben 40 Dateien wie g2-b01 (nachgerechnet).
- **Paar:** g2-b14 (Klasse `chipmem`, Knopf an, Eingang 920) gegen den Zwilling **g2-b29** (Klasse `twin`, Knopf aus),
  Rezept `models/entity_g2_b14.recipe.json` (sonst wie g2-b01: Traeger-Maske, Warmstart g1-b58, 8 Epochen), je
  2 Seeds. Das Paar aendert genau den Eingang; gegen g2-b01 waere zusaetzlich das Fenster anders.
- **Abnahme:** Val und A1 auf den 40 g2-Val-Dateien (Pruefhaelfte = 20 Dateien, duenn). **Epochen nach der
  Auswahlregel des Arena-Stands** (Absatz oben; fuer b13/b14 uebernommen, Nutzer 2026-12-03 *"Ja, anpassen"*):
  g2-b29 ist Bezugspunkt und geht mit seiner Brier-besten Epoche; g2-b14 waehlt per `tools/select_arena_epoch.py`.
  Zwei Abweichungen von der Regel, beide erzwungen: der Wert wird auf den 40 g2-Val-Dateien gepaart statt auf dem
  Tessa-Val-Satz (der traegt die Chip-Felder nicht), und Kandidat (920) und Bezugspunkt (890) werden je in ihrer
  Umgebung ausgewertet. Besteht keine Epoche, faellt g2-b14 heraus (berichtet); "nichts gewonnen" heisst A1 und
  Offline ja, Arena nein. Die Lesart "Uebernahme steht fest" (par.4m) gilt fuer b14 damit nur, wenn die Regel einen
  Arena-Stand liefert (HERLEITUNG: die neuere, vom Nutzer fuer b14 uebernommene Regel geht vor). Grenze: bei 40
  Dateien sind die KIs breit; ihre Breite steht im Artefakt `arena_epoch_g2-b14sN.json` und wird nach Punkt 7 der
  Regel von Hand gelesen (das Werkzeug prueft nur die Seite des KI). Offline: Brier und U-Brier je Runde, Policy-Val, gepaart b29 gegen b14 mit Datei-Bootstrap
  (`dose_curve_pairs.py` ueber zwei Artefakte, je Arm in seiner Umgebung ausgewertet). Arena nach Stammdatei
  par.4m: gespiegelt, A = g2-b29sN, B = g2-b14sN, 400 Sims, Blockgroesse 5, **feste 200 Paare ohne SPRT-Stopp**
  (`--fixed-length`, SPRT nur mitgeschrieben; Nutzer 2026-12-03 *"ja feste 200"*, Leitwert `docs/working_rules.md`:
  Vergleich zweier Arme derselben Generation), Seed 20261401 + 10 x Seed, sechs Kennzahlen, dazu Chip-Komplettierungen und ungenutzte Chips am Ende. Lesart wie
  par.4m (Uebernahme steht fest; nur "signifikant schlechter" geht als Befund an den Nutzer).
- Stand g2-b13: gelaufen, Ergebnis unten ("ERGEBNIS Paket"). **Bauform ENTSCHIEDEN: Skalierung im Netz-Graphen** (Nutzer 2026-12-03: *"Ja, Weg B"*). Anlass:
  die Kanaele 77/78 liegen im Cache roh als uint8 (`corpus_dataset.py:223-247` `_pack_planes`, geprueft), Werte wie 1/6
  sind dort nicht speicherbar. Das Netz teilt deshalb selbst am Anfang des `forward` (Buchung x 100/12, Kanal 77 /6,
  Kanal 78 /3); Merkmalsbau und Caches bleiben unveraendert, **g2-b13 trainiert auf dem Cache von g2-b01** und aendert
  gegen g2-b01 nur das Netz. Kennung `mosaic.input_rescale` in den ONNX-`metadata_props`; gebraucht nur vom nativen
  Rust-Pfad, der das Netz selbst nachrechnet (`entity_infer.rs`). m_now liest weiter die rohen Buchungswerte mit /100.

## par.2 ERGEBNIS

**ERGEBNIS Paket der zweiten Maschine: g2-b13, g2-b14 mit Zwilling g2-b29 (registriert 2026-12-07).** Gerechnet auf der
zweiten Maschine (2026-12-04 bis 2026-12-07), Bericht `tools/chains/entity_g2_package_report.md` (Agenten-Befund; die
Zahlen unten sind vom Koordinator am Artefakt nachgelesen bzw. nachgerechnet, der Rest des Berichts nicht).
- **g2-b13 (Eingangsskalierung, Weg B) gegen g2-b01: offline NEUTRAL.** Artefakte
  `evaluations/artifacts/b13s{1,2}_vs_b01_pairs_all.json`; n 150 Tessa-Val-Dateien, Datei-Bootstrap mit 1.000
  Ziehungen, diff = Referenz minus Kandidat (positiv = g2-b13 besser), Einheit Kreuzentropie je Policy-Zeile bzw.
  Brier je Zustand:

  | Seed | Policy-Val | Brier R5 | Brier R1-4 |
  | --- | --- | --- | --- |
  | 1 | +0,0000 [-0,0004; +0,0003] n.s. | -0,0002 [-0,0007; +0,0003] n.s. | -0,0002, n.s. |
  | 2 | +0,0125 [+0,0109; +0,0143] signifikant | +0,0030 [+0,0012; +0,0046] signifikant | -0,0001, n.s. |

  Seed 1 vergleicht Epoche 2 gegen Epoche 2 und zeigt null. Seed 2 vergleicht laut Bericht g2-b13 Epoche 3 gegen
  g2-b01 Epoche 1 (Epochenangabe nicht am Artefakt nachgelesen); der Vorsprung dort kann am spaeteren Stand liegen.
  Eine Arena hat g2-b13 nicht (offline entscheidbar, par.5b). Antwort auf die registrierte Frage "schaden schlecht
  skalierte Eingaenge?": nicht messbar.
- **ENTSCHIEDEN (Nutzer 2026-12-07, auf den Vorschlag "neutral, fuer g3 vorgemerkt, in g2 nicht uebernommen": *"ja
  trag es so ein"*, dazu *"ich wuerd es auch gleich in g3 prereg PREREG_entity_g3_window uebernehmen"*):** in g2
  aendert sich nichts (g2-b28 bleibt Bezug, alle laufenden Aeste sitzen auf unskalierten Eingaengen); fuer g3 ist die
  Skalierung Standard (`PREREG_entity_g3_window.md` par.8).
- **Warmstart unskaliert -> skaliert: GEPRUEFT, erlaubt.** `train.py:1757-1776` (`input_rescale_load_error`): none ->
  v1 laedt, nur der Marker-Buffer kommt neu, die Gewichte bleiben; v1 -> none bricht ab. Genau so ist g2-b13
  entstanden (`cli_args` beider Manifeste `models/manifest_train_g2-b13s{1,2}_p_*.json`: `load` g1-b58,
  `input_rescale_v1` true; g2-b01 mit demselben `load` ohne Flag). Der neutrale Befund schliesst die Umstellung beim
  Warmstart also schon ein. `--resume` geht nur in derselben Fassung (`train.py:1779-1794`). UNGEPRUEFT: ob das
  Tuerme-Netz das Flag durchreicht (`entity_towers_net.py:397` ruft `rescale_inputs`, der Konstruktor ist nicht
  nachgelesen).
- **g2-b14 (Chip-Gedaechtnis) gegen den Zwilling g2-b29: VERLIERT in der Arena.** Artefakte
  `paired_g2-b29s{1,2}_vs_g2-b14s{1,2}_s202614{11,21}.json`, A = g2-b29, B = g2-b14, 200 Paare je Seed, @400. Siege A:B
  232:168 (Seed 1) und 204:196 (Seed 2). Margin je Partie A minus B, nachgerechnet auf Block-Ebene (40 Bloecke zu 5
  Paaren je Seed): Seed 1 +2,43 (SE 1,07, z 2,27), Seed 2 +1,72 (SE 1,17, z 1,47), gepoolt +2,07 (SE 0,79, z 2,63,
  80 Bloecke); Punkte A : B 57,34 : 54,91 und 55,31 : 53,60. Offline uneinheitlich (Bericht Abschnitt 4, nicht
  nachgelesen). Die sechs Standard-Kennzahlen stehen im Bericht Abschnitt 5b (nicht nachgelesen). Laufzeit Arena
  3.733,4 s (Seed 1, zwei Segmente, GEBREMST) und 2.320,2 s (Seed 2), 14 Threads, zweite Maschine (Angabe des Berichts).
- **g2-b14 wird in g3 als eigener Ast wiederholt (Nutzer 2026-12-07 laut Bericht Abschnitt 7, vom Koordinator nicht
  selbst gehoert):** auf Daten des Erzeugers g1-b58 (Lehrer ohne Chip-Block) ist die Frage "hilft das Gedaechtnis"
  nicht beantwortbar.
- **Nicht uebernommen:** `models/entity_g2_b13.recipe.json` und `models/entity_g2_b14.recipe.json` der zweiten Maschine
  sind nicht bytegleich mit hier (Angabe der Verbindungssitzung; ob nur Zeilenenden, ungeprueft).
