<!-- STATUS: ENTSCHIEDEN | Frage: Ist das Entity-Netz fuer seine Aufgabe passend gross, oder traegt es ungenutzte Kapazitaet (Stufe 1, ohne Training)? | Beleg: Rumpf und Fusion ohne Hinweis auf ueberschuessige Breite (Regel 2 nicht zutreffend); tot ist nur ein Teil der versteckten Wertkopf-Schicht (par.1, ERGEBNIS 2026-12-04). Folgesonde je Rolle: keine Regel trifft zu, keine Rolle kommt mit halber Breite aus (par.2); Nutzungskarte als Zuordnung nicht belastbar (par.3). -->
# Auslastungssonde des Entity-Netzes (Stufe 1)

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.5b (Absatz "Auslastungssonde des Entity-Netzes") (Nutzer: *"die stammdatei ist viel zu gross"*); der Text ist woertlich verschoben, angepasst sind nur
Ueberschriften und Querverweise. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen
`PREREG_entity_search_generations.md`; Verweise auf Absaetze, die im Fenster geblieben sind, lauten "g2-Fenster
par.X" (`PREREG_entity_g2_window.md`). Die rollenbezogene Auslastungssonde (Folgesonde) und g2-b30 bleiben im Fenster par.5b. (Stand 2026-12-08: die
rollenbezogene Sonde und die Nutzungskarte stehen jetzt hier in par.2 und par.3, g2-b30 in `PREREG_entity_g2_actor_critic.md`.)

## par.1 Auslastungssonde des Entity-Netzes

**Auslastungssonde des Entity-Netzes (Nutzer 2026-12-04: *"die auslastungssonde als diagnos kannst der subsitzung fuer
akteur/kritiker geben"*; registriert VOR dem Lauf; Werkzeug gebaut 2026-12-04; ERGEBNIS 2026-12-04 am Ende des Absatzes):**
- **Frage:** ist das Entity-Netz fuer seine Aufgabe passend gross, oder traegt es ungenutzte Kapazitaet? Nutzniesser:
  die Folgefragen "zwei Tuerme mit halber Breite" (g2-b30) und "kleinere Netze je Runde". Die Groesse ist gesetzt,
  nicht gemessen: d_model 48, 2 Bloecke, 4 Koepfe = 2.864.201 Parameter als Abgleich zu Tessa
  (`PREREG_entity_attention_architecture.md:332-333`). In den Dateikoerpern der Entity-Preregs (Grep nach Auslastung,
  totem Anteil, effektivem Rang) und in `PREREG_capacity_sim_frontier.md` (2D-Linie, Frontier geparkt) steht kein
  Auslastungstest des Entity-Netzes. Vorhanden ist `MosaicEntityNet.analyze_capacity` (`engine/py/neural_net.py`):
  nur Flach-Zweig und Fusion, ohne Rumpf, Rang und Runden; train.py Schritt 5b liest dort `eff_rank`, den die
  Entity-Fassung nicht liefert (HERLEITUNG: der Schritt endet fuer Entity-Netze in "uebersprungen").
- **Werkzeug:** `tools/probes/entity_capacity_probe.py` (synthetischer Test `tools/tests/test_entity_capacity_probe.py`,
  gruen auf CPU mit winzigem Netz). Umgebung und Val-Datensatz wie `checkpoint_val_eval.py` (Umgebung
  `tools/chains/entity_g2_tessa_val_eval_env.json`, Val-Liste `data/window_entity_g1_k12_val.txt`, 150 Dateien;
  Abbruch ohne Cache).
- **Messung (Stufe 1, ohne Training):** (a) Parameter je Baugruppe am Checkpoint (Einbettung plus Position, Block 1,
  Block 2, Abschluss-LN, Flach-Zweig, Fusion, Policy-, Wert-, Punkte-, Gegnerpunkte-Kopf, Rundenbloecke). (b) Je
  Schicht und Runde R1-R5 und gesamt: tote Einheiten (nur ReLU; in keiner Stichprobe > 1e-6), nahezu konstante
  Einheiten (Standardabweichung <= 1e-3 mal Median der Schicht), Teilnahmequote PR = (Summe lambda)^2 / Summe
  lambda^2 der Kovarianz, Zahl der Hauptkomponenten fuer 90 und 99 % Varianz (`n_pc_90`, `n_pc_99`), dazu der
  Entropie-Rang von `analyze_capacity` (`eff_rank_sv`). Schichten: Rumpf-Eingang, Ausgang beider Bloecke,
  Abschluss-LN, FFN-Mitte (Grundmenge Token: Zeilen x 36), abgeflachter Rumpf-Ausgang (36 x 48 = 1.728 Einheiten),
  Flach-Zweig, Fusion 1 und 2, versteckte Schicht der Koepfe und Rundenbloecke (Grundmenge Zeilen). Je Runde
  hoechstens 4.000 Val-Zeilen, gleichverteilt gezogen mit Seed 20261204, dieselben Zeilen fuer alle Netze.
- **Netze:** `alphazero_g2-b25s{1,2}_p_ep2.pth` (Wert-bester Stand, Rumpf von g2-b28) und `_p_ep7.pth` (Policy-bester
  Stand, Rumpf von g2-b25), dazu der Erzeuger `alphazero_g1-b58.pth` als Bezug. Alle liegen lokal (Dateiliste
  `models/`, 2026-12-04).
- **Leseregel (Diagnose, beide Seeds muessen dieselbe Aussage tragen, sonst "nicht entschieden"):**
  1. **Tote Kapazitaet:** eine ReLU-Schicht mit mehr als 20 % toten Einheiten (gesamt) an beiden Epochen.
  2. **Halbe Breite traegt die Varianz:** `n_pc_99` hoechstens 50 % der Einheiten in Rumpf (Blockausgaenge,
     Abschluss-LN, abgeflachter Ausgang) UND Fusion, an beiden Epochen. Liegt ein Teil darueber, gilt fuer ihn
     "kein Hinweis auf ueberschuessige Breite".
  3. **Rundenspezifisch schmaler:** je Schicht liegt `n_pc_99_frac` in JEDER Runde R1-R5 um mindestens 0,10 unter
     dem Wert gesamt (die Runden nutzen verschiedene Unterraeume). Eine einzelne Runde darunter wird berichtet, traegt
     aber keine Aussage.
  4. Epoche 2 gegen Epoche 7 und gegen g1-b58: Richtung von PR und `n_pc_99` je Schicht wird berichtet, ohne Verdikt
     (Hinweis, ob der spaete Rumpf schmaler oder breiter wird).
- **Grenzen (vor dem Lauf festgehalten):** Varianz ist nicht Funktion. Kleine Varianzrichtungen koennen die
  Entscheidung tragen (Policy-Logits haengen an Differenzen), Rang und tote Einheiten sind eine Diagnose und KEIN
  Beleg, dass ein halbes Netz gleich stark spielt; das kann nur ein Groessen-Arm in der Arena zeigen, und der ist
  nicht Teil dieses Auftrags (Nutzer-Entscheid). `n_pc_99` waechst mit der Stichprobe und ist zwischen Schichten
  verschiedener Grundmenge (Token gegen Zeilen) nicht direkt vergleichbar; verglichen wird nur dieselbe Schicht
  zwischen Netzen und Runden. Die Schwellen 20 % und 50 % sind gesetzt, nicht hergeleitet.
- **Lauf:** Phase 2 nach Freigabe, VOR den Arenen von g2-b30, nicht parallel dazu; GPU, wenn frei, sonst CPU.
  UNGEPRUEFT bis zum Lauf: dass der Val-Cache unter dieser Umgebung gefunden wird; Dauer (rund 20.000 Zeilen je
  Netz, fuenf Netze; ungemessen).
- **ERGEBNIS 2026-12-04 (Artefakt `evaluations/artifacts/entity_capacity_probe.json`; GPU, exklusiv nach Freigabe
  der Koordinator-Sitzung; Wanduhr 76,3 s, CPU 432 s, 6 Torch-Threads, rund 14 s je Netz):** **Rumpf und Fusion
  zeigen keinen Hinweis auf ueberschuessige Breite; tot ist nur ein Teil der versteckten Wertkopf-Schicht.**
  Val: Cache `.cache_eb9c542319c1.h5` (Namensschluessel bestaetigt), 150 Dateien, 302.995 Zeilen, gezogen je Runde
  R1-R5 je 4.000 (n = 20.000 Zeilen je Netz; Token-Schichten n = 720.000 Token). Die Konsole meldete einen
  abweichenden MOSAIC_*-Fingerabdruck (`MOSAIC_VAL_POOL`, `MOSAIC_DATA_EXCLUDE` gegen den Cache-Eintrag);
  HERLEITUNG, ungeprueft: beide waehlen Dateien aus, die Val-Liste ist hier explizit, die Zeilen aendern sich nicht.
  - **Parameter (gemessen am Checkpoint, Einheit Gleitkomma-Parameter):** g2-b25 gesamt 2.255.696, davon Fusion
    1.411.072 (63 %), Flach-Zweig 457.216 (20 %), Policy-Kopf 237.983, Wert-/Punkte-/Gegnerpunkte-Kopf 40.047 /
    32.897 / 32.897, Token-Rumpf (Einbettung plus Position 5.568, zwei Bloecke je 18.960, LN 96) zusammen 43.584
    (1,9 %). g1-b58 2.415.884 (zusaetzlich Rundenbloecke 160.188). Die oben aus der Architektur-Prereg zitierte Zahl
    2.864.201 stimmt mit keinem der fuenf Checkpoints ueberein; sie stammt vom kalten Arm fs_entity am 2026-11-22
    (Beschreibung in den Trainings-Manifesten, `train.py:4121`). UNGEPRUEFT, woran der Unterschied liegt (Vermutung:
    andere Eingangsbreite des Flach-Zweigs oder der Fusion damals).
  - **Regel 1 (tote Kapazitaet):** zutreffend nur fuer `value_head.relu` (64 Einheiten): tot s1 28 % / 30 %, s2 33 %
    / 23 % (Epoche 2 / 7), beide Seeds gleich. Dort auch PR 1,8-1,9 und `n_pc_90` = 2. Rumpf-FFN, Flach-Zweig und
    Fusion: 0 tote Einheiten (eine in s2 Epoche 2, Block-2-FFN). Policy-Kopf 12-15 %, Punkte-Koepfe 12-23 % (nicht
    an beiden Epochen ueber 20 %). Bezug g1-b58: Wertkopf 28 %, Rundenbloecke 25-45 %.
  - **Regel 2 (halbe Breite):** NICHT zutreffend. `n_pc_99_frac` an Epoche 2 / 7, beide Seeds gleich auf zwei
    Stellen: Block 1 0,79 / 0,83, Block 2 0,69 / 0,81, LN 0,79 / 0,85, abgeflachter Ausgang 0,41 / 0,58, Fusion 1
    0,91 / 0,94, Fusion 2 0,68 / 0,73. Unter 0,5 liegt nur der abgeflachte Ausgang an Epoche 2 (die Regel verlangt
    beide Epochen); der Flach-Zweig (nicht Teil der Regel) liegt bei 0,93-0,94.
  - **Regel 3 (rundenspezifisch schmaler):** in keiner Schicht in allen fuenf Runden. Einzelne Runden darunter
    (ohne Aussage): R1 fast ueberall, im abgeflachten Ausgang R1-R2 (Epoche 2) bzw. R1-R3 (Epoche 7), in den
    Punkte-Koepfen zusaetzlich R5. Im Wertkopf faellt `n_pc_99_frac` von R1 0,53 auf R5 0,05-0,06.
  - **Punkt 4 (Richtung, ohne Verdikt):** Epoche 7 ist in jeder Rumpf- und Fusionsschicht breiter als Epoche 2
    (abgeflachter Ausgang PR 150 auf 263, `n_pc_99` 703 auf 997; LN PR 12,5 auf 22,0; Fusion 1 PR 37-39 auf 60-63),
    nur Fusion 2 bleibt bei PR rund 17. g1-b58 liegt nahe Epoche 2 (abgeflachter Ausgang PR 119, `n_pc_99` 630).
  - **Lesart (HERLEITUNG, kein Beleg):** die Breite des Rumpfs und der Fusion wird genutzt und waechst mit dem
    Training; die Leseregel gibt keinen Anlass fuer "halbe Breite". Ungenutzt ist ein Drittel der 64 Einheiten
    im Wertkopf, dessen Varianz im Wesentlichen zweidimensional ist. Dass s1 und s2 an derselben Epoche bis auf die
    zweite Stelle gleiche Werte tragen, spricht fuer gemeinsamen Ausgangspunkt (beide aus g1-b58), nicht fuer zwei
    unabhaengige Messungen. Der Parameterhaushalt sitzt zu 83 % in Flach-Zweig und Fusion, nicht im
    Attention-Rumpf. Grenzen wie oben: kein Beleg ueber Spielstaerke eines kleineren Netzes.

## par.2 Rollenbezogene Auslastungssonde (Folgesonde)

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*), woertlich, samt "Festlegungen beim
Bau", "ERGEBNIS" und "Laufzeit". Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen `PREREG_entity_search_generations.md`;
Absatzverweise ohne Dateinamen ("par.5b", "par.9", "Absatz oben", "Absatz ... unten") meinen das g2-Fenster
`PREREG_entity_g2_window.md`, soweit der Absatz nicht in dieser Datei steht.

**Rollenbezogene Auslastungssonde (Nutzer 2026-12-04: *"ja, plane die rollenbezogene sonde nach den b30 arenen
ein"*; registriert VOR dem Bau und VOR dem Lauf, DIAGNOSE):**
- **Frage:** braucht die Policy im Akteur-Turm bzw. der Wert im Kritiker-Turm von g2-b30 nur einen Teil der Breite
  von Rumpf und Fusion, und nutzen beide Koepfe dieselben oder verschiedene Einheiten? Die Auslastungssonde (`PREREG_entity_capacity_probe.md`)
  misst nur die Varianz der Aktivierungen, nicht, welcher Kopf sie verwendet.
- **Netze:** Akteur `alphazero_g2-b25s{1,2}.pth` (Policy-Epoche 7 mit A1), Kritiker `alphazero_g2-b28s{1,2}.pth`
  (Epoche 2 mit A1); an JEDEM Netz beide Rollen, damit "Rolle" und "Netzstand" getrennt lesbar sind.
- **Daten:** Tessa-Val-Satz (`data/window_entity_g1_k12_val.txt`, 150 Dateien), Auswahl- und Pruefhaelfte wie bei
  A1 (Seed 20261201, je 75 Dateien); je Runde R1-R5 gleich viele Zeilen, Ziehung mit festem Seed, dieselben Zeilen
  fuer alle Netze. Die Zeilenzahl je Runde wird beim Bau festgelegt und VOR dem Lauf hier nachgetragen.
- **Verfahren (geplant, nicht gebaut):** je Schicht (Rumpf-Bloecke, abgeflachter Ausgang, Flach-Zweig, Fusion 1 und
  2) bekommt jede Einheit auf der Auswahlhaelfte je Rolle eine Wichtigkeit (Betrag von Gradient mal zentrierter
  Aktivierung; Policy: Kreuzentropie gegen das Policy-Ziel, Wert: Verlust des Wert-Hauptkopfs). Auf der Pruefhaelfte
  werden die 25 / 50 / 75 % unwichtigsten Einheiten der Schicht auf ihren Mittelwert gesetzt (ohne Nachtraining) und
  gemessen: Policy-Verlust und KL zum unveraenderten Policy-Ausgang, Brier des Wert-Hauptkopfs, alles je Runde.
  Dazu die Kreuzprobe (Rangfolge der einen Rolle, Schaden der anderen) und die Ueberlappung der wichtigsten 50 %
  beider Rangfolgen je Schicht (Jaccard; bei Unabhaengigkeit 1/3).
- **Leseregel (beide Seeds muessen dieselbe Aussage tragen, sonst "nicht entschieden"; Schwellen GESETZT, nicht
  hergeleitet):**
  1. **Rolle kommt mit halber Breite aus:** bei 50 % Ablation nach eigener Rangfolge in Rumpf UND Fusion steigt der
     Policy-Verlust um hoechstens 0,005 (Einheit wie `policy_val_loss`) bzw. der Brier R3-R5 um hoechstens 0,002,
     gepaart auf der Pruefhaelfte mit Datei-Bootstrap.
  2. **Rollen nutzen getrennte Einheiten:** Jaccard der oberen Haelften hoechstens 0,25 in Rumpf UND Fusion, UND die
     Kreuzprobe schadet der jeweils anderen Rolle bei 50 % staerker als deren eigene Rangfolge.
  3. Runden werden einzeln berichtet; eine Aussage "Runde r braucht weniger" verlangt Regel 1 in dieser Runde bei
     beiden Seeds.
- **Festlegungen beim Bau (2026-12-04, VOR dem Lauf; Bericht des Subagenten, Code vom Koordinator noch nicht
  gegengelesen, nichts ausgefuehrt):** eigenes Werkzeug `tools/probes/entity_role_ablation_probe.py` statt Erweiterung
  der ersten Sonde (importiert deren Abgriffe). 4.000 Zeilen je Runde UND Haelfte (20.000 Auswahl, 20.000 Pruefung),
  Ziehungs-Seeds 20261205 / 20261206. Abgriffe `trunk.block{i}.out`, `trunk.flat`, `flat_branch.relu`,
  `fusion.relu1`, `fusion.relu2`; "Rumpf und Fusion gemeinsam" = alle Block-Ausgaenge plus Fusion 1 und 2, OHNE
  abgeflachten Ausgang und OHNE Flach-Zweig. Einheit bei Token-Schichten: der Kanal (in allen 36 Token stillgelegt).
  Policy-Verlust gepoolt wie `policy_val_loss_pooled`, nur Zeilen mit Policy-Gewicht; Wert-Rolle = Verlust des
  Hauptkopfs mit lambda 0,3, ohne die Trainings-Unterstichprobe. Stufe je Netz: "erfuellt", wenn die obere KI-Grenze
  unter der Schwelle liegt, "verfehlt", wenn die untere darueber liegt, sonst "unklar"; ueber die Seeds nur bei
  gleichem Urteil eine Aussage.
- **Grenzen (vor dem Lauf):** Mittelwert-Ablation ohne Nachtraining ueberschaetzt den Schaden gegenueber einem
  schmaler TRAINIERTEN Netz und sagt nichts ueber Spielstaerke; besteht eine Rolle Regel 1, ist das ein Hinweis fuer
  einen Groessen-Arm, kein Ersatz dafuer (Nutzer-Entscheid). Eine Wichtigkeit erster Ordnung uebersieht Einheiten,
  die nur gemeinsam tragen.
- **Lauf:** exklusiv, GPU, in einem Fenster ohne Arena: fruehestens zwischen den g2-b30-Ketten von Seed 1 und Seed 2
  (Nutzer 2026-12-04: *"wann machst du die umfangreichere sonde fuers netz?"*), sonst nach beiden; Werkzeug als Erweiterung von
  `tools/probes/entity_capacity_probe.py`, mit `laufzeit`-Block und Fortschrittszeilen. UNGEPRUEFT bis zum Bau: ob
  sich die Schichten des Entity-Netzes ohne Eingriff in `train.py` per Hook abgreifen und ueberschreiben lassen.
- **ERGEBNIS (2026-12-05, `evaluations/artifacts/entity_role_ablation_probe.json`; 4 Netze: g2-b25s1/s2 als Akteur,
  g2-b28s1/s2 als Kritiker; je Netz 20.000 Zeilen Auswahl und 20.000 Pruefung, 4.000 je Runde und Haelfte, Policy-Rolle
  14.476 bzw. 14.597 Zeilen mit Gewicht; KI 95 % per Datei-Bootstrap): KEINE Regel trifft zu.**
  - **Regel 1 (halbe Breite reicht), Policy: nicht zutreffend, weit verfehlt.** 50 % Ablation nach eigener Rangfolge
    in Rumpf und Fusion: Policy-Verlust +0,307 [0,296; 0,317] / +0,316 [0,306; 0,326] (Akteur) und +0,289 [0,279;
    0,299] / +0,299 [0,288; 0,309] (Kritiker) gegen die Schwelle 0,005, in jeder Runde verfehlt.
  - **Regel 1, Wert:** Brier R3-R5 +0,0061 [0,0021; 0,0100] / +0,0062 [0,0012; 0,0115] (Akteur: verfehlt / unklar =
    nicht entschieden) und +0,0066 [0,0040; 0,0091] / +0,0077 [0,0049; 0,0104] (Kritiker: nicht zutreffend) gegen
    die Schwelle 0,002. Der Schaden beim Wert ist klein gegen den bei der Policy, liegt aber ueber der Schwelle.
  - **Regel 2 (getrennte Einheiten): nicht zutreffend.** Jaccard der oberen Haelften im Rumpf 0,41 bis 0,71 (Bloecke
    0 und 1, alle vier Netze; Unabhaengigkeit waere 1/3), also UEBERLAPPEND; in der Fusion 0,16 bis 0,22 (erste
    Schicht) und 0,27 bis 0,34 (zweite). Die Rollen teilen sich den Rumpf und trennen sich erst in der Fusion.
  - **Nutzungskarte (Diagnose ohne Verdikt):** die Traegermenge (90 % der Wichtigkeit) umfasst fuer jeden
    Verbraucher 70 bis 88 % der Breite jeder Schicht (g2-b25s1: Rumpf-Bloecke 81 bis 88 % fuer alle acht
    Verbraucher; erste Fusionsschicht Policy 86 %, Wert 71 %, points 70 %, opp_points 70 %). Die Gegenprobe per
    Ablation bestaetigt die Karte nur vereinzelt (je Netz 1 bis 2 von 6 Schichten, g2-b28s1 keine): die Klassen der
    Karte sagen den Ablationsschaden meist nicht richtig voraus. Die Karte ist damit auf diesen Netzen als
    Zuordnung "welche Einheit gehoert wem" NICHT belastbar; belastbar ist nur die Groessenaussage, dass kein
    Verbraucher mit einem kleinen Teil der Breite auskommt.
  - **Lesung (HERLEITUNG):** kein Hinweis, dass eine Rolle mit halber Breite auskaeme; ein schmalerer Akteur-Turm ist
    aus dieser Sonde nicht zu begruenden. Der geteilte Rumpf stuetzt die Bauform von g2-b35 (eine Basis, Trennung
    erst in den Tuermen). Die Sonde sagt nichts ueber ein schmaler TRAINIERTES Netz (Grenze oben); die Breiten-Arme
    g2-b36 bis g2-b38 und g2-b11 bleiben die eigentliche Antwort fuer den Wert-Turm.
  - **Laufzeit:** 685,2 s Wanduhr, 171,3 s je Netz, CUDA, GEBREMST (daneben Training g2-b35s1_p1).

## par.3 Nutzungskarte der Breite (Erweiterung der rollenbezogenen Sonde)

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b, woertlich, mit par.2.

**Nutzungskarte der Breite (Erweiterung der rollenbezogenen Sonde; Nutzer 2026-12-04: *"Modifiziere die
auslastungssonde, um zu messen wofuer die breite genutzt wird. Koennen wir in Zukunft sicher brauchen"*; registriert
VOR dem Bau und VOR dem Lauf, DIAGNOSE OHNE VERDIKT, die Leseregel der rollenbezogenen Sonde bleibt unveraendert):**
- **Frage:** welcher Anteil der Einheiten je Schicht traegt welchen Verbraucher, und in welcher Runde und Phase?
  Die rollenbezogene Sonde beantwortet nur "halbe Breite?" und "getrennt?" fuer Policy und Wert; die Karte soll fuer
  jedes Entity-Netz (gemeinsam und Tuerme, g2-b35 ff.) wiederverwendbar sagen, WOFUER die Breite steht.
  Nutzniesser: die Breiten-Arme g2-b36 bis g2-b38 (`PREREG_entity_shared_base_towers.md` par.5b) und jede spaetere
  Groessenfrage.
- **Verbraucher:** Policy, Wert-Hauptkopf, `points`, `opp_points` (falls vorhanden), Rundenbloecke (falls vorhanden,
  je Block die Zeilen seiner Runde). Wichtigkeit je Einheit und Verbraucher wie in der rollenbezogenen Sonde
  (|Gradient mal zentrierte Aktivierung| auf der Auswahlhaelfte), zusaetzlich aufgeteilt je Runde R1-R5 und, soweit
  die Daten die Phase tragen, je Phase (Drafting, Tiling).
- **Groessen je Schicht (Schwellen GESETZT, nicht hergeleitet):** (a) Traegermenge je Verbraucher = kleinste Menge von
  Einheiten, die 90 % seiner Wichtigkeit in der Schicht traegt, als Anteil der Breite; dazu die effektive
  Einheitenzahl (Teilnahmequote des Wichtigkeitsvektors). (b) Klassen je Einheit nach Zugehoerigkeit zu den
  Traegermengen: von keinem getragen, genau ein Verbraucher (je Verbraucher), mehrere (je Kombination); Anteil der
  Breite je Klasse. (c) Ueberlappung je Verbraucherpaar (Jaccard der Traegermengen, Rangkorrelation). (d) Je
  Verbraucher die Traegermenge je Runde und Phase, Jaccard zwischen den Runden, Anteil der Einheiten, die nur in
  einer Runde tragen.
- **Gegenprobe auf der Pruefhaelfte:** jede Klasse aus (b) mit mindestens 2 % der Breite wird per Mittelwert
  stillgelegt und der Schaden je Verbraucher gemessen (gepaart, Datei-Bootstrap wie in der rollenbezogenen Sonde).
  Die Karte gilt fuer eine Schicht als bestaetigt, wenn das Stilllegen der Klasse "nur Verbraucher X" X staerker
  schadet als jedem anderen Verbraucher (in seiner eigenen Einheit, relativ zum Schaden bei Stilllegen der ganzen
  Traegermenge); sonst steht im Artefakt "Karte nicht bestaetigt", und die Anteile werden nicht zitiert.
- **Grenzen (vor dem Lauf):** wie bei der rollenbezogenen Sonde (erste Ordnung, kein Nachtraining, keine Aussage
  ueber Spielstaerke). Die 90-%-Schwelle bestimmt die Anteile mit; verglichen wird dieselbe Schicht zwischen Netzen,
  Runden und Verbrauchern, nicht der absolute Anteil. Beim Tuerme-Netz liest der Wert die Basis abgeklemmt: ein
  Gradient des Werts in die Basis existiert im Training nicht, die Karte misst dort, was der Wert-Turm LIEST, nicht
  was er formt.
- **Bau und Lauf:** in `tools/probes/entity_role_ablation_probe.py` (dort liegt die Gradienten-Maschinerie), Lauf im
  selben Fenster wie die rollenbezogene Sonde. BAU GESCHRIEBEN 2026-12-04, NICHTS AUSGEFUEHRT (weder Sonde noch
  Tests; Bericht des Subagenten, vom Koordinator gegengelesen sind nur `compute_grouped_importance` und
  `carrier_set`). Karte unter dem Artefakt-Schluessel `usage_map`, abschaltbar mit `--no-usage-map`; die Ausgaben
  der Regeln 1-3 bleiben laut Bericht unveraendert (ungeprueft bis zum Testlauf).
- **Festlegungen beim Bau (VOR dem Lauf):**
  1. **Phase** aus dem Sicht-One-Hot P.7 des Flachvektors (Spalten 758-763, Indextabelle aus
     `tools/probes/value_residual_report.py`): Drafting, Tiling, sonstige. Fehlt das Bit oder ist es nicht eindeutig,
     meldet die Sonde "nicht verfuegbar" und teilt nicht auf. UNGEPRUEFT, ob der Tessa-Val-Cache P.7 traegt. Die
     Policy hat im Tiling keine Zeilen mit Gewicht, dort gibt es keine Traegermenge.
  2. **Verluste:** `points` und `opp_points` wie im Training (`train.py`, HL-Gauss-Kreuzentropie bzw. Quadratfehler,
     Gewichte wie dort), Rundenbloecke mit der zerlegten Kreuzentropie auf den Zeilen ihrer Runde; ohne die
     Trainings-Unterstichprobe.
  3. **Rundenbloecke:** das Netz rechnet sie auf abgeklemmten Features, ihre Wichtigkeit vor dem Lesepunkt waere
     sonst null. Die Sonde rechnet sie auf dem abgegriffenen Lesepunkt neu (Fusion, beim Tuerme-Netz Wert-Fusion),
     prueft die Gleichheit mit dem Netzausgang und bricht sonst ab. Auch hier misst die Karte, was die Bloecke LESEN.
  4. **Traegermenge:** absteigend, Gleichstand nach Index; genau 90 % zaehlt als erreicht; Summe 0 heisst keine
     Traegermenge. Keine Mindestzeilenzahl je Runde oder Phase.
  5. **Gegenprobe:** stillgelegt werden jede Klasse ab 2 % der Breite (auch "von keinem getragen") und je Verbraucher
     seine ganze Traegermenge (Nenner des relativen Schadens). Das Urteil vergleicht PUNKTSCHAETZER, nicht KI-Grenzen;
     ohne Klasse "nur X" ab 2 % oder bei nicht positivem Nenner lautet es "Karte nicht bestaetigt".
  6. **Tuerme-Netz:** additiver Schalter `detach_value_base` (Standard an, kein Puffer, nicht im Checkpoint) in
     `engine/py/entity_towers_net.py`; die Sonde schaltet ihn nur fuer die Wichtigkeit der Karte aus. Im Rollenteil
     bleibt die Wert-Wichtigkeit in der Basis null; die Wert-Fusion erscheint dort als Einzelschicht. Ein Lauf auf
     einem Tuerme-Netz braucht `--checkpoints`, `--net-roles` und `--net-seeds` (Standard sind g2-b25 / g2-b28).
  7. Karte ueber alle Ablationsschichten, auch den abgeflachten Rumpf-Ausgang und den Flach-Zweig. Im Artefakt stehen
     die Gesamt-Wichtigkeitsvektoren und die Indizes der Traegermengen, je Runde und Phase nur die Anteile.

## par.4 Wiedervorlage g4: Beitrag des Attention-Rumpfs gegen den Flach-Zweig (2026-12-10)

Offen nach par.1 bis par.3: wie viel der Rumpf (1,9 Prozent der Parameter) gegenueber Flach-Zweig und Fusion zur
Vorhersage beitraegt. Als Kandidat fuer g4 vorgemerkt (Nutzer 2026-12-10: *"mach das"*), Bauform-Vorschlag in
`PREREG_entity_g3_window.md` par.14. Registriert und gelaufen als `PREREG_entity_g4_experiment_plan.md` par.6a
(2026-12-13, an g2-b87): der Rumpf traegt, vor allem die Policy; der Flach-Zweig traegt mehr, vor allem den Wert.
