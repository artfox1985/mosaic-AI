<!-- STATUS: ENTSCHIEDEN | Frage: Ist das Entity-Netz fuer seine Aufgabe passend gross, oder traegt es ungenutzte Kapazitaet (Stufe 1, ohne Training)? | Beleg: Rumpf und Fusion ohne Hinweis auf ueberschuessige Breite (Regel 2 nicht zutreffend); tot ist nur ein Teil der versteckten Wertkopf-Schicht (par.1, ERGEBNIS 2026-12-04). -->
# Auslastungssonde des Entity-Netzes (Stufe 1)

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.5b (Absatz "Auslastungssonde des Entity-Netzes") (Nutzer: *"die stammdatei ist viel zu gross"*); der Text ist woertlich verschoben, angepasst sind nur
Ueberschriften und Querverweise. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen
`PREREG_entity_search_generations.md`; Verweise auf Absaetze, die im Fenster geblieben sind, lauten "g2-Fenster
par.X" (`PREREG_entity_g2_window.md`). Die rollenbezogene Auslastungssonde (Folgesonde) und g2-b30 bleiben im Fenster par.5b.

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

