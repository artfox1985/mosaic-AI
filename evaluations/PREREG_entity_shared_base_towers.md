<!-- STATUS: ENTSCHIEDEN | Frage: Traegt ein Entity-Netz mit geteilter Basis und zwei getrennten Tuermen fuer Policy und Wert besser als das gemeinsame Netz? | Beleg: NEIN, GESCHLOSSEN (Nutzer 2026-12-08, par.14): kein Tuerme-Stand schlaegt das gemeinsame Netz g2-b28. Mit A1 verlieren alle Staende auf eingefrorener Basis (-1,52 bis -6,95, par.10), die offene Basis g2-b68 blieb offen bei +0,87 (z +1,21, t7); dazu rund 1,45-fache Arena-Kosten (par.13). Aeste zurueckgestellt, nicht gestrichen (par.13); Rundenkopf-Derivate laufen am gemeinsamen Netz (`PREREG_entity_round_result_heads.md` par.10). -->
# Vorregistrierung: zwei Tuerme auf geteilter Basis (Entity-Linie, Arm g2-b35)

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.5b (Nutzer: *"mach eine eigene prereg daraus. die
stammdatei ist viel zu gross"*). Die Armtabelle der Generation g2 bleibt dort und verweist hierher.

## par.1 Anlass und Frage

- Policy und Wert wollen verschiedene Trainingslaengen: im lambda-Sweep ohne Maske liegt das Policy-Minimum in allen
  10 Laeufen bei Epoche 7, der Wert ist bei Epoche 1 bis 2 am besten und verfaellt danach (`PREREG_entity_g2_window.md`
  par.5b "ERGEBNIS lambda-Sweep ohne Maske").
- Kein Knopf am gemeinsamen Netz hat das aufgeloest: lambda bremst den Verfall nur; das Wertkopf-Nachtraining auf
  eingefrorenem Rumpf (g2-b10, g2-b26) blieb ohne Arena-Signal; kein Sweep-Punkt war in der Arena von g2-b28
  unterscheidbar (ebenda, "ERGEBNIS Arenen der Sweep-Punkte").
- Der Wertkopf lernt die Trainingspartien auswendig (ebenda, "Train/Val-Brier-Test").
- Nutzer 2026-12-04: *"momentan sieht es meiner einschaetzung nach wirklich nach zwei tuermen aus damit wir den wert
  kopf in den griff bekommen"*, dann *"wir haben mehr moeglichkeiten policy und value getrennt voneinander zu
  optimieren. waere meiner einschaetzung nach der saubere weg"*.
- **Frage:** traegt ein Netz mit geteilter Basis und zwei getrennten Tuermen (Policy, Wert) besser als das gemeinsame
  Netz, offline je Turm und in der Arena?

## par.2 Verwandte Stuecke (bleiben in `PREREG_entity_g2_window.md` par.5b)

- **g2-b30** (zwei fertige, gemeinsam trainierte Netze zusammengesetzt): nur eine untere Schranke, Lesegrenze dort.
  Ein Ergebnis von g2-b30 entscheidet diese Prereg nicht.
- **g2-b31** (Wert-Unterstichprobe auf Partie-Ebene): prueft das Auswendiglernen direkt am gemeinsamen Netz. Traegt
  die Partie-Maske dort (Lesung 1 und 2), uebernimmt sie der Wert-Turm von g2-b35. **ERGEBNIS 2026-12-05: keine
  Lesung erfuellt** (`PREREG_entity_g2_window.md`, Absatz "g2-b31", ERGEBNIS; seit 2026-12-08 `PREREG_entity_g2_lambda_sweep.md` par.7); der Wert-Turm laeuft mit der
  Zeilen-Maske (`phase2_row`), `phase2_game` wird nicht gefahren (Klasse am 2026-12-17 gestrichen).
- **Rollenbezogene Auslastungssonde:** sagt, ob Policy und Wert verschiedene Einheiten nutzen und ob eine Rolle mit
  halber Breite auskommt; Hinweis fuer die Breite der Tuerme, kein Ersatz fuer diesen Arm.

## par.3 Bauform von g2-b35

**g2-b35: geteilte Basis mit `points`, Policy-Turm, Wert-Turm (Nutzer 2026-12-04: *"mach auch gleich b35 wo points
im gemeinsamen rumpf sitzen, opp_points koennen dort dann raus"*, dann *"wir haben eine geteilte schicht (S1) als
basis, dann den ersten turm fuer die policy (S2) und als zweiten turm eine schicht fuer den Wert (S3). in die geteilte
schicht kommen die points"*; frueher am Tag zu `points`: *"das ist nur damit gelernt wird wie punkte gemacht
werden"*; registriert VOR dem Bau, Bauform seit 2026-12-04 in allen drei Punkten entschieden):**
- **Herkunft der Bauform (Nutzer 2026-12-04: *"naja das hast du mir so gezeigt, als grafik"*):** der Entwurf stammt
  aus der Skizze des Koordinators vom selben Tag (Chat, "Zwei Tuerme auf gemeinsamem Sockel"): Block 1 geteilt, mit
  Points am geteilten Block (Nutzer: *"points wuerde in block 1 kommen"*), Block 2a fuer die Policy, Block 2b fuer
  den Wert samt Margin R1-R4; Block 1 bekam dort Gradienten von BEIDEN Tuermen, das Abklemmen war als Zusatz
  genannt. g2-b35 IST dieser Entwurf. **Die Skizze war gegenueber dem echten Netz vereinfacht:** sie zeigte nur die
  zwei Attention-Bloecke und liess Flach-Zweig und Fusion weg, in denen laut Auslastungssonde 83 % der Parameter
  sitzen. Deshalb ist der Schnitt (offener Punkt 1) nicht aus der Skizze ablesbar, und der Vorschlag des
  Koordinators zum Gradientenfluss (offener Punkt 2, nur `points`) weicht von der Skizze ab.
- **Abgrenzung:** g2-b32 bis g2-b34 sind zwei GANZE Netze (jeder Turm mit eigenem Token-Rumpf, Flach-Zweig und
  Fusion, doppelte Inferenz). g2-b35 ist EIN Netz: S1 wird einmal gerechnet, nur S2 und S3 sind getrennt.
- **Heutiger Aufbau, auf den S1/S2/S3 abgebildet werden muss (gelesen `engine/py/neural_net.py`):** Token-Rumpf
  (`EntityCellTrunk`, :2333, Einbettung, zwei Attention-Bloecke, LN) und Flach-Zweig (`flat_branch`, :1862) laufen
  nebeneinander, werden verkettet und gehen durch die Fusion (`fusion`, :1868, zwei Schichten zu 512); ALLE Koepfe
  sitzen auf dem Fusions-Ausgang. Parameter laut Auslastungssonde (dort gemessen, hier nicht nachgerechnet): Fusion
  63 %, Flach-Zweig 20 %, Token-Rumpf 1,9 %.
- **Fest (Nutzer):** S1 geteilt und traegt den `points`-Kopf; S2 traegt die Policy; S3 traegt den Wert (Margin-Kopf,
  dazu die A1-Rundenbloecke, HERLEITUNG aus dem Bestand); `opp_points` entfaellt. Die Engine verlangt den Ausgang
  nicht zwingend (`opp_head_index` ist `Option`, `engine/src/net.rs:272`); welche Knoepfe ihn lesen (Treffer in
  `net_mcts.rs`, `shaping.rs`, `self_play.rs`), ist VOR dem Bau zu pruefen, ebenso ob die Specs der Linie ihn nutzen.
- **Die drei Bauform-Punkte (alle vom Nutzer entschieden, 2026-12-04):**
  1. **Schnitt: ENTSCHIEDEN (Nutzer 2026-12-04: *"dein vorschlag"*).** S1 = Token-Rumpf plus Flach-Zweig (alles vor
     der Fusion), `points`-Kopf auf der Verkettung; S2 und S3 = je eine eigene Fusion mit ihren Koepfen. Die Fusion
     ist der groesste Block und der, in dem laut Sonde die Breite waechst; teilt man sie, bleibt fuer die Tuerme
     wenig Eigenes.
  2. **Welche Verluste erreichen S1?** (a) nur `points` (Tuerme mit abgeschnittenem Gradienten): S1 lernt, wie
     Punkte entstehen, und kann danach eingefroren werden; S2 und S3 sind dann voellig unabhaengig trainierbar
     (eigene Epochenzahl, eigenes Rezept), Policy zieht den Wert nicht mehr mit. Risiko: eine Basis, die nur an
     Punkten lernt, traegt vielleicht nicht alles, was die Policy braucht. (b) alle drei Verluste: mehr Signal fuer
     S1, aber die Kopplung ueber die Epochen bleibt in abgeschwaechter Form. (c) `points` und Policy
     erreichen S1, der Wert-Turm liest S1 mit abgeschnittenem Gradienten: die Seite, die lange trainiert werden will
     und nicht ueberanpasst, formt die Basis; die Seite, die auswendig lernt, kann nichts in die Basis schreiben und
     wird danach auf der fertigen, eingefrorenen Basis kurz trainiert (eigene Epochenzahl, eigene Maske). Risiko:
     der Wert bekommt Merkmale, die nicht fuer ihn geformt sind (HERLEITUNG, ungemessen). Frueherer Vorschlag des
     Koordinators war (a); Empfehlung seit der Rueckfrage des Nutzers vom 2026-12-04 ist (c), mit dem Oeffnen des
     Wert-Gradienten (b, mit Partie-Maske) als Rueckfall, wenn der Wert-Turm offline gegen g2-b25sN Epoche 2
     "schlechter" ist.
     **ENTSCHIEDEN (Nutzer 2026-12-04: *"points + Policy"*): Variante (c).** Der Rueckfall (b) ist Vorschlag des
     Koordinators und braucht, falls er eintritt, einen eigenen Nutzer-Entscheid.
  3. **Start: ENTSCHIEDEN (Nutzer 2026-12-04: *"warmstart aus g1-b58 ist ok"*).** Warmstart aus g1-b58: S1 uebernimmt Token-Rumpf und Flach-Zweig, S2 und S3 starten als zwei
     Kopien seiner Fusion mit den jeweiligen Koepfen (das Netz rechnet beim Start dasselbe wie g1-b58), der
     `points`-Kopf auf S1 startet neu. Kaltstart waere eine andere, teurere Frage.

## par.4 Entscheidungsmetrik

- **Entscheidungsmetrik (vor dem Lauf, gilt fuer jede Bauform):** Stufe 1 offline wie bei den Tuermen: Policy gegen
  g2-b25sN Epoche 7, Brier R3-R5 gegen g2-b25sN Epoche 2 (Tessa-Val-Satz, gepaart, je Runde berichtet), dazu der
  Verlauf ueber die Epochen. Stufe 2 Arena nur, wenn mindestens ein Turm "besser" und der andere nicht "schlechter"
  ist (Definitionen in par.6): gegen g2-b28sN (g2-b34 als zweiter Gegner entfaellt mit der Streichung, par.6); feste
  200 Paare, je Runde ausgewertet. Mitberichtet: Inferenzkosten je Blatt gegen das Einzelnetz.

## par.5 Bau und Reihenfolge

- **Vorhandene Bausteine (2026-12-04 geschrieben, NICHT kompiliert, getestet oder gegengelesen):** einzeln
  abschaltbare Verluste in `train.py` (`--policy-weight`, `--opp-points-weight`, dazu `--value-weight`,
  `--points-weight`), Partie-Maske (`--margin-value-subsample-unit game`, am 2026-12-17 zurueckgebaut, `PREREG_entity_g2_lambda_sweep.md` par.7), native Inferenz fuer das zusammengesetzte
  Netz von g2-b30 (deckt die Bauform von g2-b35 NICHT ab).
- **Reihenfolge:** die Entscheide par.3 liegen vor; Bau, dann g2-b31 vor dem Wert-Turm (wegen der Maske).
- **BAU GESCHRIEBEN 2026-12-04 (Subagent; NICHT ausgefuehrt, kein Test gelaufen, vom Koordinator nur `forward`
  und das Rezept gegengelesen):** Netzklasse `MosaicEntityTowersNet` (`engine/py/entity_towers_net.py:53`): S3
  liest `base.detach()` (:121), `points` liest `base` (:126), Policy ueber `fusion` (:120); Einfrieren
  `freeze_base_and_policy` (:177), eingefrorene Module bleiben im eval-Modus (:202). Warmstart
  `load_towers_from_joint` (:272). Training: `train.py` mit `--entity-architecture joint|towers` und
  `--towers-phase 1|2`; Rezept `models/entity_g2_b35.recipe.json` (Klassen `phase1`, `phase2_row`, `phase2_game`; `phase2_game` am 2026-12-17 gestrichen);
  Kette `tools/chains/entity_g2_b35.ps1` (Schritte train1, eval1, train2, eval2); Export
  `tools/export_towers_onnx.py`; Paritaet `tools/probes/towers_parity.py`; Tests
  `tools/tests/test_entity_towers_net.py` [Test im Test-Review 2026-12-19 entfernt]. Versionen `g2-b35sN_p1`, `_p2row`, `_p2game`.
  - **Kopf-Zuordnung (Bericht des Subagenten):** S1 = Token-Rumpf, Flach-Zweig, `points` (samt `points_dist`);
    S2 = `fusion`, `policy_head`; S3 = `value_fusion`, `value_head` (Margin), `margin_round_heads`. `opp_points`
    entfaellt. **OFFEN: Mondkopf** (keinem Turm zugeordnet, der Konstruktor lehnt ihn ab, :69).
  - **`opp_points` in der Engine (Bericht des Subagenten, vom Koordinator NICHT nachgelesen):** Pflicht-Ausgaenge
    sind policy, value, points; der Ausgang ist optional, und alle Leser sind bei Gewicht 0 aus; die Spec von
    g2-b28s1 setzt die betreffenden Gewichte auf 0. Ob tract das ONNX laedt, ist UNGEPRUEFT.
  - **Freigabe der Laeufe ENTSCHIEDEN 2026-12-04 (Nutzer):** g2-b35 (Phase 1 und 2) und die Folgearme (g2-b36 bis
    g2-b39, g2-b11, g2-b12) taktet der Koordinator selbststaendig ein, ohne auf weitere Entscheide zu warten
    ("alles vorregistriert und sollte auch ohne meine Entscheide fahrbar sein"). Die Wahl der Basis-Epoche fuer
    Phase 2 trifft der Koordinator nach der registrierten Regel und traegt sie mit Zahlen hier ein. Was ein Arm vor
    dem Lauf noch an Festlegung braucht (Startwert und Leseregel der selbstregelnden Gewichte), wird VOR dem Lauf
    hier nachgetragen, nicht danach.
  - **Phase-2-Epochenzahl ENTSCHIEDEN 2026-12-04:** der Nutzer hat sie dem Koordinator ueberlassen ("Epochen nach
    deinem Ermessen"). Festgelegt: 8 Epochen mit Epochen-Checkpoints, gelesen wird JE EPOCHE. Die 8 sind damit eine
    Obergrenze des Verlaufs, kein Arbeitspunkt; Begruendung: gleiche Laenge wie g2-b25, dessen Brier-Minimum im
    Trainings-Val bei Epoche 1 liegt (`epoch_history` im Manifest von g2-b25s1, Seed 1, eigener Val-Split, ein
    Lauf), so dass ein Minimum des Wert-Turms innerhalb des Fensters sichtbar wird. Liegt das Minimum bei Epoche 8,
    ist der Lauf zu kurz und wird so berichtet, nicht still verlaengert.
  - **ERGEBNIS Phase 1 und WAHL DER BASIS-EPOCHE 2026-12-05 (Koordinator):** Stufe 1, Policy, gegen g2-b25sN
    Epoche 7. Grundmenge Tessa-Val-Satz, 150 Dateien, n = 220.061 Policy-Zeilen; Einheit `policy_val_loss` gepoolt;
    Differenz = Bezug minus Turm (positiv: Turm besser), KI 95 % aus dem Datei-Bootstrap. Artefakte
    `evaluations/artifacts/towers_val_eval_g2-b35s{1,2}_p1.json`.

    | Epoche | Seed 1 (Bezug 1,2771) | Diff, KI | Seed 2 (Bezug 1,2770) | Diff, KI |
    |---|---|---|---|---|
    | 4 | 1,2818 | -0,0047 [-0,0062; -0,0033] | 1,2823 | -0,0053 [-0,0068; -0,0039] |
    | 5 | 1,2759 | +0,0012 [-0,0003; +0,0028] | 1,2733 | +0,0037 [+0,0024; +0,0050] |
    | 6 | 1,2702 | +0,0068 [+0,0053; +0,0082] | 1,2719 | +0,0051 [+0,0037; +0,0067] |
    | 7 | 1,2702 | +0,0068 [+0,0054; +0,0083] | 1,2684 | +0,0086 [+0,0071; +0,0101] |
    | 8 | 1,2694 | +0,0077 [+0,0061; +0,0092] | 1,2676 | +0,0094 [+0,0079; +0,0110] |

    Epochen 1 bis 3 liegen in beiden Seeds unter dem Bezug (Epoche 1: -0,0600 und -0,0584). **Lesung nach par.6
    Punkt 1: der Policy-Turm ist BESSER** (KI ohne Null in beiden Seeds, an der besten Epoche 8 und schon ab Epoche
    6). **Basis-Epoche fuer Phase 2: Epoche 8 in beiden Seeds** (kleinste `policy_val_loss` auf dem Tessa-Val-Satz).
    AUSLEGUNG des Koordinators: die Regel nennt den Val-Satz nicht; gelesen wird der Satz der registrierten
    Auswertung. Im Trainings-Val (eigener Split, `epoch_history` der Manifeste) liegt das Minimum in beiden Seeds bei
    Epoche 6 (1,2703 und 1,2704, Epoche 8: 1,2751 und 1,2728); die zwei Saetze widersprechen sich also in der Lage
    des Minimums, nicht im Vorzeichen gegen den Bezug. Das Minimum am Fensterrand heisst: Phase 1 ist fuer die
    Policy moeglicherweise zu kurz (nicht verlaengert, so berichtet). Der Wert-Brier faellt in Phase 1 von Epoche zu
    Epoche (Seed 1, alle Runden, Epoche 8: -0,0095 [-0,0123; -0,0068] gegen g2-b25s1 Epoche 7), erwartet bei
    ruhendem Wert-Turm auf bewegter Basis; ihn zu heilen ist Aufgabe von Phase 2. Laufzeiten: Training 3.823,3 s
    (Seed 1, GEBREMST neben Sonde und Builds) und 2.859,7 s (Seed 2, daneben nur die Auswertung von Seed 1);
    Auswertung 239,0 s (Seed 1, GEBREMST neben dem Training) und 123,6 s (Seed 2, exklusiv). Export und Paritaet
    auf trainiertem Stand: `towers_parity.py` BESTANDEN fuer g2-b35s1_p1_best (n = 120 Zustaende, tract und nativ
    gegen Torch, `evaluations/artifacts/towers_parity_g2-b35s1_p1_best.json`); der Auto-Export von Seed 1 war
    ausgefallen (Importfehler, weil der Exporter waehrend des Laufs geaendert wurde) und ist von Hand nachgeholt.
  - **ERGEBNIS Phase 2 (Zeilen-Maske, Basis Epoche 8) 2026-12-05:** Stufe 1, Wert, gegen g2-b25sN Epoche 2.
    Grundmenge Tessa-Val-Satz, 150 Dateien, n = 302.995 Wert-Zeilen (R3 65.846, R4 63.659, R5 48.803); Einheit
    Brier je Runde; Differenz = Bezug minus Turm (positiv: Turm besser), KI 95 % aus dem Datei-Bootstrap. Artefakte
    `evaluations/artifacts/towers_val_eval_g2-b35s{1,2}_p2row.json`.

    | Epoche | Seed | R3 | R4 | R5 |
    |---|---|---|---|---|
    | 1 | 1 | -0,0031 [-0,0056; -0,0007] | -0,0043 [-0,0069; -0,0014] | -0,0071 [-0,0094; -0,0048] |
    | 1 | 2 | -0,0019 [-0,0045; +0,0008] | -0,0027 [-0,0057; +0,0001] | -0,0048 [-0,0073; -0,0023] |
    | 2 | 1 | -0,0074 [-0,0103; -0,0048] | -0,0081 [-0,0113; -0,0049] | -0,0091 [-0,0121; -0,0060] |
    | 2 | 2 | -0,0074 [-0,0104; -0,0044] | -0,0072 [-0,0110; -0,0037] | -0,0053 [-0,0082; -0,0024] |
    | 8 | 1 | -0,0215 [-0,0262; -0,0168] | -0,0233 [-0,0289; -0,0184] | -0,0200 [-0,0250; -0,0153] |
    | 8 | 2 | -0,0201 [-0,0249; -0,0157] | -0,0243 [-0,0298; -0,0192] | -0,0195 [-0,0251; -0,0144] |

    Bezug absolut: Seed 1 R3 0,2046, R4 0,1645, R5 0,0967; Seed 2 0,2056, 0,1661, 0,0971. Bester Stand ist in
    beiden Seeds Epoche 1 (Fensterrand: ob ein Stand VOR dem Ende der ersten Epoche besser waere, ist nicht
    gemessen); ab Epoche 2 ist der Turm in beiden Seeds in allen drei Runden signifikant schlechter, der Verfall
    bis Epoche 8 betraegt 0,013 bis 0,022 Brier je Runde (Differenz der Tabellenzeilen 8 und 1). Im
    Trainings-Val (eigener Split) steigt der Brier ebenfalls monoton, 0,1854 auf 0,1997 (Seed 1) und 0,1859 auf
    0,2002 (Seed 2). R1 und R2 an Epoche 1: ohne Unterschied (alle vier KI mit Null).
    **Lesung nach par.6 Punkt 2, am besten Stand (Epoche 1):** NICHT "besser" (keine Runde signifikant besser).
    "Schlechter" verlangt in BEIDEN Seeds mindestens zwei von drei Runden signifikant schlechter: Seed 1 erfuellt
    das (3 von 3), Seed 2 nicht (1 von 3; R4 verfehlt die Null um 0,0001). Nach dem Wortlaut ist der Wert-Turm also
    weder besser noch schlechter, knapp. Zusammen mit dem Policy-Turm ("besser") traegt Stufe 1 damit die Arena
    nach par.4 Stufe 2 (g2-b35sN Phase 2 Epoche 1 gegen g2-b28sN). Der Koordinator haelt fest, dass die Arena an
    einem Rundungsabstand haengt und das Vorzeichen in allen sechs Zellen negativ ist.
    Laufzeiten Training 2.062,1 s und 2.033,7 s (8 Epochen, 6 Threads, cuda, ohne Nebenlast), Auswertung 122,2 s
    und 121,6 s.
  - **STUFE 2, FESTLEGUNG VOR DEM LAUF 2026-12-05 (Koordinator): g2-b41 = g2-b35sN Phase 2 Epoche 1 plus A1.**
    Der Gegner g2-b28sN traegt die A1-Rundenbloecke (g2-b25sN Epoche 2 plus A1) und spielt mit dem Blatt `eu`; ohne
    A1 auf der Tuerme-Seite waere die Arena um genau diesen Schritt vermengt. Darum bekommt der Arena-Stand eine
    eigene Kennung: `g2-b41sN` = `g2-b35sN_p2row_ep1` nach `tools/probes/round_block_probe.py` (Rezept
    `models/entity_g2_b35.recipe.json`, Klasse `phase2_row`, Trainingsliste `data/window_entity_g2_train.txt`, Val
    Tessa-Val-Satz, sonst die Voreinstellungen wie bei g2-b28), Export `tools/export_towers_onnx.py
    --margin-leaf-mode eu`, Paritaet `tools/probes/towers_parity.py --leaf eu`, Spec = Kopie von
    `models/g2-b28sN.spec.json`. Arena je Seed: A = g2-b28sN, B = g2-b41sN, feste 200 Paare, @400, c_puct 1,5,
    Blockgroesse 5, h1 0,65, Basis-Seed 20263101, tract auf beiden Seiten, `--board-calls parallel`.
    Entscheidungsmetrik wie par.6 Stufe 2: gepoolte Margin B minus A ueber 80 Bloecke, z >= 2 traegt, z <= -2
    verliert; je Runde und mit den sechs Standard-Kennzahlen berichtet. Die Arenen laufen auf der CPU neben den
    Trainings der Breiten-Arme, ihre Laufzeiten sind GEBREMST. UNGEPRUEFT vor dem Lauf: ob die A1-Sonde einen
    Tuerme-Stand der Phase 2 annimmt (der Pfad ist geschrieben, `round_block_probe.py:295`, nie ausgefuehrt).
  - **ERGEBNIS STUFE 2 und VERDIKT 2026-12-05: g2-b41 VERLIERT gegen g2-b28.** Je Seed 200 Paare, 400 Partien, 40
    Bloecke zu 5 Paaren, @400, tract beide Seiten; A = g2-b28sN, B = g2-b41sN; Margin in Punkten B minus A, Mittel
    ueber Blockmittel. Artefakte `evaluations/artifacts/paired_g2-b28s{1,2}_vs_g2-b41s{1,2}_s20263101_fixed200.json`,
    `arena_round_breakdown_b41_s{1,2}.json`, `arena_round_breakdown_b41_vs_b28_pooled.json`.

    | | Siege B : A | Endstand B minus A | z | eigene Punkte B / A |
    |---|---|---|---|---|
    | Seed 1 | 177 : 223 | -2,66 | -2,50 | 54,16 / 56,83 |
    | Seed 2 | 185 : 215 | -1,34 | -1,16 | 55,11 / 56,45 |
    | gepoolt, 80 Bloecke | 362 : 438 | -2,00 | -2,55 | |

    Nach der Leseregel (z <= -2 verliert) ist das Verdikt VERLIERT. Die Seeds sind im Vorzeichen einig, im Betrag
    nicht; Seed 2 allein waere unentschieden. A1 trug auf der Tuerme-Seite kaum (nur R1 signifikant, -0,0010 und
    -0,0008 Brier gegen den Hauptausgang, `round_block_posttrain_g2-b41s{1,2}.json`).
    **Je Runde, gepoolt (B minus A, z):** Rundensaldo R1 -0,42 (-4,93), R2 -0,36 (-1,76), R3 -0,23 (-0,78), R4
    -0,84 (-2,58), R5 +0,27 (+0,73), Summe -1,58 (-2,48); Endwertung der Platten -0,42 (-1,49).
    **Die sechs Standard-Kennzahlen (gepoolt, sofern nicht anders gesagt):** (1) Reihen: Drafting-Zuege in Reihe 4-6
    -0,49 je Partie (z -4,64), in Reihe 1-3 -0,16 (-1,84), direkt auf die Strafleiste +0,20 (+2,85); im Drafting
    vollgemachte Musterreihen -0,11 (-1,45). (2) Spalten, je Seed als Partie-Mittel ohne Block-Statistik: volle
    Spalten 0,89 gegen 1,03 (Seed 1) und 0,88 gegen 1,06 (Seed 2), Teilspalten >= 4 2,33 gegen 2,37 und 2,30 gegen
    2,34, maximale Hoehe 5,62 gegen 5,70 in beiden Seeds; vertikaler Tiling-Anteil -1,28 (-3,20). (3) Strafleiste:
    Rundenstrafe -0,92 (-2,45), die Tuerme kassieren also WENIGER; Steine auf der Strafleiste +0,03 (+0,09);
    Startspielerstein -0,47 je Partie (-5,92). (4) Punkte je Wertungsplatte: Endwertung -0,42 (-1,49); je Kriterium
    in `plate_points_b41_g2-b28s{1,2}_s20263101.json` (Seed 1, g2-b28 minus g2-b41: Vertikale Reihen +1,43 KI
    [+0,09; +2,78], Spezialfelder -0,74 [-1,46; -0,02], uebrige mit Null im KI; Seed 2: Vertikale Reihen +2,07 [+0,89; +3,24], Spezialfelder -1,38 [-2,05; -0,71], Mehrfarbige Felder +1,21 [+0,10; +2,33], uebrige mit Null im KI).
    (5) Eigene Punkte: Tabelle. (6) Margin: Tabelle. Dazu: Kosten gezogener Kuppelplatten +0,70 (+4,40),
    Spezial-Punkte -0,39 (-2,34), Tiling-Punkte -1,66 (-3,02).
    **Lesung:** die Tuerme verlieren im Legen (vor allem vertikal und in R4) und zahlen mehr fuer Kuppelplatten,
    sparen dafuer Strafe und lassen den Startspielerstein liegen. Welcher Turm das verursacht, trennt die Arena
    nicht (bessere Policy und schwaecherer Wert spielen zusammen); der offline schwaechere Wert-Turm ist die
    naheliegende Ursache (HERLEITUNG). Folgearme par.5c.
    Laufzeiten: 9.174,7 s und 9.047,9 s (22,9 und 22,6 s je Partie, 14 Threads, parallel), GEBREMST neben den
    Trainings der Breiten-Arme; A1 1.068 s und 2.237 s, GEBREMST.
  - **Festlegungen des Subagenten, nicht vom Nutzer entschieden:** Phase 2 mit 8 Epochen (wie g2-b25, siehe den
    Entscheid darueber); Phase 1
    mit Wertgewicht 0 (S3 ruht bis auf die BatchNorm-Laufstatistik der Wert-Fusion, HERLEITUNG); `--weight-average`
    in Phase 2 verboten. Bezuege der Offline-Auswertung: Phase 1 gegen g2-b25sN Epoche 7, Phase 2 gegen g2-b25sN
    Epoche 2, auf `data/window_entity_g1_k12_val.txt`.
  - **Bekannte Grenzen:** Arenen nur ueber tract auf beiden Seiten (die native Inferenz ist fuer diese Bauform
    nicht gebaut); A1 (`round_block_probe.py`) bricht bei Masken-Einheit `game` ab; `export_onnx.py` kann einen
    Tuerme-Checkpoint nicht laden (dafuer `export_towers_onnx.py`). Kosten laut Subagent (HERLEITUNG, ungemessen):
    rund 3,73 statt 2,24 Mio. Parameter, Inferenz rund +38 %.
- **Native Inferenz fuer das Tuerme-Netz: GESCHRIEBEN 2026-12-04 (Subagent; NICHT kompiliert, kein Test
  gelaufen, vom Koordinator nicht gegengelesen; Nutzer: *"kuemmere dich um die Inferenz in der arena. Das ist noch
  optimierbar"*):** `engine/src/entity_infer.rs` (`onnx_is_towers`, `towers_forward`: Basis einmal, dann beide
  Fusionen, `points` von der Verkettung, Breite der Wert-Fusion aus den Tensorformen), Weiche in
  `engine/src/net.rs`; `tools/probes/towers_parity.py` prueft jetzt "nativ gleich PyTorch" statt "native lehnt ab".
  Der gemeinsame Code des Einzelnetz-Pfads ist dabei umgestellt (Zerlegung `shared_features` in `base_features`
  plus Fusion, zusaetzlicher Parameter in `margin_forward`): der Bitvergleich des Einzelnetzes gegen den alten
  Stand und die Anker-Invarianz stehen AUS und sind Bedingung, bevor irgendein Lauf das neue Wheel benutzt. Damit
  ist die Grenze "Arenen nur ueber tract" oben nur noch bis zu dieser Abnahme gueltig; die Angabe
  `"inferenzpfad": "nur tract"` in `tools/export_towers_onnx.py` ist nachzuziehen.
- **Urspruenglicher Bauplan (zum Vergleich):** neue Netzklasse und Laden aus dem Checkpoint, Trainingspfad mit Verlusten je Teil,
  Export, Paritaet; Inferenz zuerst ueber tract (liest jedes ONNX mit den ueblichen Ausgangsnamen, UNGEPRUEFT fuer
  ein Netz ohne `opp_points`), ein nativer Pfad waere eine weitere Engine-Aenderung.

**Abnahme des Baus, 2026-12-04 abends (ausgefuehrt, Maschine frei):** `python -m unittest` ueber
test_entity_towers_net [Test im Test-Review 2026-12-19 entfernt], test_train_manifest_flags, test_train_recipe, test_margin_dist_head, dazu die beiden
Sonden-Tests: 133 von 133 gruen (im Export-Test fehlte `dynamo=False`, berichtigt). `cargo test --release`: 983
bestanden, 0 fehlgeschlagen, darin die neuen Tuerme-Tests der nativen Inferenz. Wheel neu gebaut; Bitvergleich des
Einzelnetz-Pfads alt gegen neu BITGLEICH (g2-b28s1, g2-b25s1, g1-b58, je 64 Zustaende,
`tools/probes/native_bit_snapshot.py`); Anker-Invarianz Drift-Modus GRUEN (1.763 Schritte). Damit ist die Bedingung
aus dem Absatz "Native Inferenz fuer das Tuerme-Netz" fuer den BESTANDSPFAD erfuellt. NICHT geprueft, weil es noch
keinen trainierten Tuerme-Stand gibt: `towers_parity.py` (PyTorch gegen tract und nativ), Export, tract-Laden.

## par.5b Breite des Wert-Turms: g2-b36, g2-b37, g2-b38 (registriert 2026-12-04, VOR dem Bau)

Nutzer 2026-12-04: *"Wuerde ein kleinerer Kopf nicht in die selbe kerbe des generalisierens schlagen und das
auswendig lernen minimieren?"*, auf den Vorschlag des Koordinators hin: *"Ja mach das"*.

- **Frage:** bremst ein schmalerer Wert-Turm das Auswendiglernen der Trainingspartien, ohne dass der Wert das
  verliert, was er lernen soll? Im gemeinsamen Netz war das nicht pruefbar, weil die Fusion (63 % der Parameter laut
  Auslastungssonde) Policy und Wert gemeinsam dient; bei g2-b35 hat der Wert eine eigene Fusion.
- **Arme (alle Phase 2 auf der eingefrorenen Basis von `g2-b35sN_p1`, je 2 Seeds, Rezept sonst wie `phase2_row`):**

| Arm | Wert-Fusion | Start von S3 |
|---|---|---|
| g2-b35 `_p2row` (Bezug) | 512 / 512 | Kopie der Fusion von g1-b58 (warm) |
| g2-b36 | 512 / 512 | KALT (Kontrolle fuer den Start) |
| g2-b37 | 256 / 256 | kalt |
| g2-b38 | 128 / 128 | kalt |

- **Warum die Kontrolle g2-b36:** ein schmaler Turm kann nicht als Kopie der Fusion von g1-b58 starten. Ohne
  g2-b36 waeren Breite und Start vermengt. g2-b36 gegen `_p2row` misst den Start, g2-b37/b38 gegen g2-b36 die
  Breite. Der Wertkopf und die A1-Rundenbloecke starten in allen drei Armen ebenfalls kalt (ihre Eingangsbreite
  haengt an der Fusion; fuer g2-b36 HERLEITUNG, beim Bau festzulegen und hier nachzutragen).
- **Entscheidungsmetrik (vor dem Lauf):** (1) Brier R3-R5 auf dem Tessa-Val-Satz je Epoche, gepaart mit
  Datei-Bootstrap, je Runde berichtet; "besser"/"schlechter" nach par.6, Bezug g2-b36 an derselben Epoche und am
  jeweils besten Stand. (2) Verfall: Differenz Brier Epoche 8 minus bester Stand, je Arm. (3) Train/Val-Luecke nach
  dem Verfahren des Train/Val-Brier-Tests (`PREREG_entity_g2_lambda_sweep.md`). Die Hypothese ist gestuetzt, wenn
  ein schmaler Arm in beiden Seeds die Luecke und den Verfall gegen g2-b36 verkleinert und am besten Stand nicht
  "schlechter" ist. Arena nur fuer einen Arm, der das erfuellt, nach par.4 Stufe 2.
- **Verhaeltnis zu g2-b31:** die Partie-Maske greift an, wie oft dieselbe Partie gesehen wird; die Breite daran,
  wie viel sich der Turm merken kann. Beides kann zugleich tragen; die Kombination ist ein eigener Arm und hier
  NICHT registriert.
- **Epochenzahl:** 8 wie `phase2_row` (vom Nutzer am 2026-12-04 dem Koordinator ueberlassen, par.5); ob ein kalt
  gestarteter Turm mehr braucht, zeigt der Verlauf (kein Minimum bis Epoche 8 = Lauf zu kurz, wird dann berichtet,
  nicht still verlaengert).
- **BAU GESCHRIEBEN 2026-12-04 (Subagent; NICHT ausgefuehrt, kein Test gelaufen, vom Koordinator nicht
  gegengelesen):** Flags `--towers-value-width` (ungesetzt = 512) und `--towers-value-init copy|cold` in `train.py`;
  die Breite steht im Checkpoint und wird beim Laden daraus gelesen (`engine/py/entity_towers_net.py`,
  `towers_value_width_from_checkpoint`). Rezeptklassen `phase2_cold512` (g2-b36), `phase2_w256` (g2-b37),
  `phase2_w128` (g2-b38) in `models/entity_g2_b35.recipe.json`; Kette `tools/chains/entity_g2_b35.ps1` mit
  `-Arm b35|b36|b37|b38`, Versionen `g2-b3XsN`.
  - **Festlegung Kaltstart (alle drei Arme, auch g2-b36):** `cold` verwirft Wert-Fusion, Wertkopf, Rundenbloecke
    und die BatchNorm-Statistik der Wert-Fusion aus dem Phase-1-Stand; S1, S2 und der `points`-Kopf kommen aus
    `g2-b35sN_p1` an der gewaehlten Epoche.
  - **Parameter der Wert-Seite (HERLEITUNG des Subagenten, ungemessen):** 512: 1,45 Mio.; 256: 0,66 Mio.;
    128: 0,32 Mio.
  - **Luecke in der Kette:** `eval2` vergleicht gegen g2-b25sN Epoche 2; der gepaarte Vergleich gegen g2-b36,
    den die Entscheidungsmetrik oben verlangt, laeuft ausserhalb der Kette und ist noch zu bauen oder von Hand zu
    fahren.
  - **Rundenbloecke (A1):** in Phase 2 nicht mittrainiert (`train.py` verbietet `--margin-round-blocks` zusammen
    mit `--load`, Bericht des Subagenten); A1 bleibt ein Nachtrainings-Schritt wie bei den anderen Armen.
  - **Neu als Pflicht in Phase 2:** der `points`-Kopf muss aus dem geladenen Stand kommen (auch bei `copy`).
  - UNGEPRUEFT: ob tract ein Netz mit schmalem Wert-Turm laedt.

**ERGEBNIS g2-b36, g2-b37, g2-b38 (2026-12-05; Koordinator): der schmale Turm verfaellt weniger, wird aber am
besten Stand nicht besser. Hypothese fuer g2-b38 (128) GESTUETZT, fuer g2-b37 (256) nach Wortlaut nicht.**
- **Laeufe:** Reihe `tools/chains/entity_g2_b35_phase2_series.ps1 -BaseEpoch 8`, je Arm 2 Seeds, 8 Epochen;
  Auswertung `tools/chains/entity_g2_b36_width_readout.ps1` (901 s auf der GPU, 22 Aufrufe von
  `checkpoint_val_eval.py`). Artefakte `towers_width_pairs_s{1,2}_ep{1,2,8}.json` (Teil A) und
  `train_val_brier_towers_<version>_{val,train}.json` (Teil B), dazu `towers_val_eval_g2-b3{6,7,8}s{1,2}.json`.
- **Teil A, gepaart gegen g2-b36sN an derselben Epoche** (Tessa-Val-Satz, 150 Dateien, 302.995 Wert-Zeilen; Brier
  je Zustand, Bezug minus Arm, positiv = Arm besser; `*` = KI 95 Prozent aus 1000 Datei-Ziehungen ohne Null), je
  Zelle R3 / R4 / R5:

| Arm | Seed | Epoche 1 | Epoche 2 | Epoche 8 |
|---|---|---|---|---|
| g2-b35 `_p2row` (warm) | 1 | +0,0002 / +0,0004 / +0,0007 | -0,0009 / +0,0009 / +0,0002 | +0,0002 / +0,0008 / +0,0013 |
| g2-b35 `_p2row` (warm) | 2 | +0,0003 / +0,0005 / +0,0017* | -0,0014 / -0,0004 / +0,0011 | -0,0004 / +0,0012 / +0,0013 |
| g2-b37 (256) | 1 | -0,0005 / -0,0015* / -0,0022* | -0,0006 / +0,0006 / +0,0009 | +0,0027 / +0,0002 / +0,0023 |
| g2-b37 (256) | 2 | -0,0017* / -0,0008 / -0,0026* | +0,0007 / +0,0012 / -0,0005 | +0,0026 / +0,0064* / +0,0043* |
| g2-b38 (128) | 1 | -0,0000 / -0,0015 / -0,0038* | +0,0021 / +0,0034* / +0,0013 | +0,0074* / +0,0073* / +0,0076* |
| g2-b38 (128) | 2 | -0,0007 / -0,0020* / -0,0035* | +0,0028* / +0,0018 / +0,0000 | +0,0041 / +0,0116* / +0,0094* |

- **Bester Stand gegen besten Stand** (R3-R5 gemittelt, gegen g2-b25sN Epoche 2 gelesen): g2-b36 und g2-b37
  Epoche 1, g2-b38 Epoche 2 in beiden Seeds. g2-b38 Epoche 2 gegen g2-b36 Epoche 1: Seed 1 -0,0011 / -0,0010 /
  -0,0002, Seed 2 -0,0011 / -0,0017 / +0,0002, keine Runde signifikant: nicht "schlechter". In R1 / R2 dabei Seed 1
  -0,0019* / -0,0025*, Seed 2 -0,0010 / -0,0016. g2-b37 Epoche 1 gegen g2-b36 Epoche 1: in beiden Seeds zwei von
  drei Runden signifikant schlechter (Tabelle), also "schlechter" nach par.6 Punkt 2.
- **Verfall** (Brier Epoche 8 minus bester Stand, je Lauf gegen g2-b25sN Epoche 2 gelesen, R3 / R4 / R5): g2-b36
  0,0184 / 0,0195 / 0,0135 (Seed 1) und 0,0176 / 0,0223 / 0,0143 (Seed 2); g2-b37 0,0152 / 0,0178 / 0,0090 und
  0,0132 / 0,0151 / 0,0074; g2-b38 0,0099 / 0,0111 / 0,0057 und 0,0124 / 0,0090 / 0,0051. Monoton mit der Breite,
  in beiden Seeds, bei 128 rund die Haelfte von 512.
- **Teil B, Train/Val-Luecke** (40 Val-Dateien der Laeufe, 82.413 Zustaende, gegen 40 Trainingsdateien, 82.584
  Zustaende; Brier ueber alle Runden, Val / Train / Luecke; ohne KI auf der Luecke):

| Arm | Seed | Epoche 1 | Epoche 2 | Epoche 8 |
|---|---|---|---|---|
| g2-b35 `_p2row` | 1 | 0,1854 / 0,1824 / +0,0031 | 0,1890 / 0,1741 / +0,0149 | 0,1997 / 0,1514 / +0,0483 |
| g2-b36 | 1 | 0,1856 / 0,1856 / -0,0000 | 0,1894 / 0,1742 / +0,0153 | 0,1998 / 0,1520 / +0,0478 |
| g2-b37 | 1 | 0,1848 / 0,1866 / -0,0018 | 0,1870 / 0,1797 / +0,0074 | 0,1990 / 0,1618 / +0,0372 |
| g2-b38 | 1 | 0,1862 / 0,1882 / -0,0020 | 0,1864 / 0,1825 / +0,0039 | 0,1996 / 0,1705 / +0,0291 |
| g2-b35 `_p2row` | 2 | 0,1859 / 0,1812 / +0,0046 | 0,1886 / 0,1737 / +0,0150 | 0,2002 / 0,1519 / +0,0483 |
| g2-b36 | 2 | 0,1873 / 0,1846 / +0,0027 | 0,1924 / 0,1758 / +0,0166 | 0,2043 / 0,1535 / +0,0508 |
| g2-b37 | 2 | 0,1876 / 0,1873 / +0,0004 | 0,1894 / 0,1785 / +0,0109 | 0,2004 / 0,1598 / +0,0406 |
| g2-b38 | 2 | 0,1861 / 0,1880 / -0,0019 | 0,1869 / 0,1827 / +0,0042 | 0,1987 / 0,1692 / +0,0295 |

- **Lesung nach der Regel oben:** g2-b38 verkleinert in beiden Seeds Luecke (0,029 gegen 0,048 / 0,051) und
  Verfall und ist am besten Stand nicht "schlechter": gestuetzt. g2-b37 verkleinert beides ebenfalls, ist aber an
  Epoche 1 "schlechter" als g2-b36. Der Start (g2-b36 gegen `_p2row`) aendert nichts: 17 von 18 Zellen ohne
  Signifikanz.
- **Was NICHT erreicht ist:** das Niveau. Auf dem eigenen Val-Split endet jeder Arm an Epoche 8 bei 0,199 bis
  0,204, und der Val-Brier an Epoche 1 ist ueber alle Breiten gleich (0,185 bis 0,188). Der schmale Turm lernt die
  Trainingspartien LANGSAMER auswendig (Train-Brier Epoche 8: 0,152 / 0,160 / 0,170), er generalisiert nicht
  besser. Gegen g2-b25sN Epoche 2 bleibt jeder Arm an jedem Stand in R3-R5 im Minus.
- **Arena:** nach der Regel waere g2-b38 zugelassen. Nicht angesetzt (Abwaegung des Koordinators): am besten Stand
  ist g2-b38 von g2-b36 und damit von g2-b35 `_p2row` Epoche 1 nicht unterscheidbar, und dieser Stand hat als
  g2-b41 verloren. Der Gewinn der Breite liegt im Halten ueber die Epochen; er zaehlt in den Armen, in denen der
  Turm laenger lernen muss (g2-b44, g2-b46).
- **ENTSCHIEDEN (Nutzer 2026-12-05: *"Ja, auf 128."*):** die Folgearme aus par.5c und par.5d laufen mit Wert-Fusion
  128, kalt gestartet (Klasse `phase2_w128` als Grundform), Basis g2-b35sN_p1 Epoche 8. Bezug fuer den gepaarten
  Vergleich ist g2-b38sN (an derselben Epoche und am besten Stand, Epoche 2) statt g2-b35sN `_p2row`; der zweite
  Bezug g2-b25sN Epoche 2 bleibt. Wo par.5c und par.5d "wie g2-b35 `_p2row`" und "Wert-Fusion 512 warm" sagen,
  gilt ab hier 128 kalt. AUSNAHME g2-b48: die Reihe lief beim Entscheid schon mit 512 warm und wird so gelesen
  (Bezug g2-b35sN `_p2row`); ob sie auf 128 wiederholt wird, haengt an ihrem Ergebnis und wird dann eingetragen.

**g2-b11 in der Tuerme-Bauform: kleinerer Wertkopf (Nutzer 2026-12-04: *"Ich denk wir haben auch noch einen ast
registriert fuer einen kleineren value head. Nummer kannst dann weiter verwenden fuer den vergleich in der 2 tuerme
Architektur"*; registriert VOR Bau und Lauf):**
- **Herkunft:** g2-b11 war als "kleinerer Kopf 512 -> 32 -> 111" am gemeinsamen Netz registriert
  (`PREREG_entity_search_generations.md` par.6c Punkt 2, g2-Fenster Armtabelle) und ist nie gebaut oder gelaufen. Die
  Nummer bleibt, die Bauform wechselt auf das Tuerme-Netz; am gemeinsamen Netz laeuft g2-b11 nicht mehr.
- **Arm:** Phase 2 auf `g2-b35sN_p1`, Wert-Fusion 512, versteckte Schicht des Wert-Hauptkopfs 32 statt 64 (Ausgang
  111 unveraendert), Wert-Seite kalt gestartet. Abgrenzung zu g2-b36 bis g2-b38: dort aendert sich die Breite der
  Wert-FUSION, hier die des KOPFS darauf. Anlass bleibt der Befund der Auslastungssonde (rund ein Drittel der 64
  Einheiten im Wertkopf tot, `PREREG_entity_capacity_probe.md` par.1 Regel 1).
- **Bezug und Leseregel:** wie par.5b, gepaart gegen g2-b36 (512 kalt, Kopf 64; einzige Aenderung ist die
  Kopfbreite), 2 Seeds, dieselben Definitionen "besser" / "schlechter". Ist g2-b11 am besten Stand in beiden Seeds
  nicht "schlechter", war der Kopf zu gross; verkleinert er zusaetzlich Train/Val-Luecke und Verfall, stuetzt das die
  Lesart "Kapazitaet des Wert-Wegs treibt das Auswendiglernen".
- **Festlegung des Koordinators (kein Nutzer-Wortlaut):** Kaltstart und Bezug g2-b36 statt `_p2row`, weil ein
  schmalerer Kopf die Gewichte aus g1-b58 nicht uebernehmen kann und der Vergleich sonst warm gegen kalt mischte.
- **Bau:** ein Knopf fuer die Kopfbreite im Tuerme-Netz fehlt in `train.py` (Grep nach `value_hidden` dort ohne
  Treffer, 2026-12-04; `engine/py/entity_towers_net.py` kennt den Parameter `value_hidden`). Nicht gebaut. Die
  Rundenbloecke haben dieselbe versteckte Breite und werden in Phase 2 nicht mittrainiert (oben); ob sie beim spaeteren
  A1-Schritt 32 oder 64 bekommen, wird beim Bau festgelegt und hier nachgetragen.

**Hilfskoepfe an der geteilten Basis: g2-b12 (ohne `points`) und g2-b39 (mit `opp_points`) (Nutzer 2026-12-04:
*"Auch dafuer gibt es bereits eine registrierte b Nummer. Ich wuerd zusaetzlich noch den opp Kopf als Untersuchung in
einem extra ast registrieren. Er dockt auch an geteilten block an, wie der point head. Hintergedanke ist dass das netz
lernt wie die gegnerpunkte funktionieren. Aber nur im Training."*; registriert VOR Bau und Lauf):**
- **Ausgangslage (gelesen 2026-12-04):** `points` und `opp_points` sind im Netz parallele Koepfe, die der Wertkopf
  nicht liest (`engine/py/neural_net.py:2142-2197`); die Suche liest sie nur bei `MOSAIC_POINTS_UTILITY_W` > 0
  (Standard 0, `engine/src/net_mcts.rs:283`, `:3948`) oder `score_utility_c` != 0 (`net_mcts.rs:4184`; Spec
  `models/g2-b28s1.spec.json` setzt 0,0). Im Spiel der g2-Arenen sind beide ungenutzt, sie wirken nur ueber den
  Gradienten im Training. UNGEPRUEFT: ob Anzeige, Server oder Auswertungswerkzeuge die Prognosen lesen.
- **g2-b12, Herkunft:** registriert als "Abbau der Punkte-Koepfe (M6), tragen die Punkte-Koepfe noch?"
  (`PREREG_entity_value_target.md` Schluss, g2-Fenster Armtabelle), nie gebaut oder gelaufen. Die Nummer bleibt, die
  Bauform wechselt auf das Tuerme-Netz. **Arm:** g2-b35 mit `points`-Gewicht 0 in Phase 1 (die Basis lernt nur an
  der Policy), Phase 2 unveraendert wie `_p2row`. Frage: braucht die geteilte Basis den `points`-Kopf?
- **g2-b39 (neue Nummer; Grep nach g2-b39 ueber `evaluations/`, `docs/`, `tools/`, `models/` ohne Treffer):** g2-b35,
  dazu ein `opp_points`-Kopf an der geteilten Basis, gleiche Andockstelle und Bauform wie `points`; er traegt in
  Phase 1 Verlust in die Basis und ist in Phase 2 mit der Basis eingefroren. NUR IM TRAINING: der Export schreibt
  keinen Ausgang `opp_points`, die Inferenz rechnet den Kopf nicht, die Suche liest ihn nicht. Frage: wird die Basis
  besser, wenn sie auch die Gegnerpunkte vorhersagen muss? Verlustgewicht und Ziel wie im gemeinsamen Rezept von
  g2-b25 (Wert beim Bau aus dem Rezept lesen und hier nachtragen; ungeprueft).
- **Bezug und Leseregel (beide Arme, je 2 Seeds, gepaart gegen g2-b35sN auf dem Val-Satz mit Datei-Bootstrap,
  Definitionen "besser" / "schlechter" wie par.6):** gelesen werden (1) `policy_val_loss` am Policy-besten Stand der
  Phase 1 und (2) Brier R3-R5 des Wert-Turms am besten Stand der Phase 2 (`_p2row`), dazu je Runde berichtet.
  - g2-b12: in keinem der beiden Masse "schlechter" bei beiden Seeds = `points` traegt nicht und kann aus der Basis
    entfallen (Nutzer-Entscheid, kein Automatismus); in einem Mass "schlechter" bei beiden Seeds = `points` bleibt.
  - g2-b39: in mindestens einem Mass "besser" und in keinem "schlechter", bei beiden Seeds = `opp_points` wird
    Kandidat fuer die Basis (Nutzer-Entscheid); sonst bleibt g2-b35 ohne den Kopf.
  - Ungleiche Aussage der Seeds = "nicht entschieden". Eine Arena gibt es fuer diese Arme nur auf eigene Anweisung.
- **Bau:** nichts gebaut. g2-b12 braucht nur einen Rezept-Eintrag (`points_weight` 0 in Phase 1; ungeprueft, ob
  Phase 2 dann am Pflichtpunkt "`points`-Kopf muss aus dem geladenen Stand kommen" haengt). g2-b39 braucht den Kopf in
  `engine/py/entity_towers_net.py`, das Verlustgewicht in Phase 1 und einen Export ohne den Ausgang.
- **Reihenfolge:** beide NACH g2-b35 (sie aendern genau einen Punkt gegen dessen Phase 1).
- **Verlustgewichte der Hilfskoepfe werden selbst eingestellt (Nutzer 2026-12-04: *"Das verlustgewicht des point und
  opp heads werden wir autotunen. Keine handgesetzten Werte wo auch immer moeglich."*).** Das ersetzt den Satz oben
  "Verlustgewicht ... wie im gemeinsamen Rezept von g2-b25" und gilt fuer `points` in g2-b35 wie fuer `opp_points` in
  g2-b39. **Methode ENTSCHIEDEN (Nutzer 2026-12-04: *"Wir probieren es zunaechst mit kendall und danach mit
  gradientennormen."*): zuerst die Unsicherheits-Gewichtung, danach das Angleichen der Gradientennormen.**
  Praezisierung des Grundsatzes (Nutzer, selber Tag): *"handgesetzt ist ok wenn es eine Messung bzw. Einen sweep dazu
  gab"*; ein Gewicht aus einem Sweep ist also zulaessig. Vorgeschichte: vorhanden ist nur die Unsicherheits-Gewichtung
  (`engine/py/loss_weighting.py`, `--loss-weighting uncertainty_heads`), und die hat am gemeinsamen Netz NICHT
  getragen (`PREREG_entity_value_target.md` par.10.32: Punkte-Gewicht lief von 0,5 auf 7,03 in 4 Epochen, Wert-Brier
  R4/R5 und Policy schlechter; Lesart dort: die Methode vergleicht Verlustbetraege verschiedener Einheiten). Dort als
  einheitenfreie Ausweichform genannt, aber nicht gebaut: Angleichen der Gradientennormen an der geteilten Basis.
  Nichts gebaut. Beim Bau zu klaeren und VOR dem Lauf hier nachzutragen: `train.py` laesst die selbstregelnden
  Gewichte bisher nur ohne abweichende Rollengewichte zu (`train.py:520`), Phase 1 hat aber Wertgewicht 0; der
  Startwert des gelernten Gewichts (bisher aus dem Handgewicht); woran "traegt" gelesen wird (Vorschlag des
  Koordinators: dieselben zwei Masse wie bei g2-b12 / g2-b39, dazu der Verlauf des gelernten Gewichts je Epoche, damit
  ein Weglaufen wie in par.10.32 sichtbar wird). Die Gradientennormen folgen nach dem Kendall-Ergebnis.
- **BAU 2026-12-05 (Subagent, reines Python; vom Koordinator gegengelesen ist das Diff von `train.py`, der Rest ist
  BERICHT des Subagenten).** Tests laut Bericht 964 gruen, Konventions-Check gruen; der pre-commit-Haken faehrt die
  Reihe beim Commit erneut. Gradientennormen NICHT gebaut.
  - **g2-b11:** Knopf `--towers-value-head-hidden` (None = 64 = Bestand; nur mit `--towers-value-init cold`),
    Rezeptklasse `phase2_b11` (wie `phase2_cold512`, dazu 32), Ketten-Arm `-Arm b11` (nur `train2`/`eval2`, Basis
    `g2-b35sN_p1_ep<BaseEpoch>`, Version `g2-b11sN`). **Festlegung Rundenbloecke:** sie bleiben bei 64 versteckten
    Einheiten, nur der Hauptkopf hat 32 (Zustand des Baus ohne Eingriff; in Phase 2 gibt es keine Rundenbloecke, die
    Frage stellt sich erst bei einem spaeteren A1-Schritt und wird dort mitberichtet).
  - **g2-b39:** `opp_points`-Kopf an der Basis (skalar mit Tanh wie `points`, startet in Phase 1 neu, ohne Kopie aus
    g1-b58), in Phase 2 mit der Basis eingefroren und Pflicht im geladenen Stand; der Export laesst den Ausgang weg.
    Rezeptklassen `phase1_b39` (Kendall), `phase1_b39_fixed` (Handgewicht, nicht in der Kette), `phase2_row_b39`;
    Kette `-Arm b39` mit eigener Phase 1 (`g2-b39sN_p1`) und Phase 2 (`g2-b39sN_p2row`).
  - **g2-b12:** Rezeptklasse `phase1_b12` (`points_weight` 0), Kette `-Arm b12` (`g2-b12sN_p1`, Phase 2
    `phase2_row`). Der Pflichtpunkt ist kein Hindernis: bei Gewicht 0 bleibt der Kopf auf seiner Initialisierung und
    steht im Checkpoint (Test `PointsWeightZero`, Bericht). UNGEPRUEFT: dass Suche, Anzeige und Server den
    untrainierten `points`-Ausgang nicht lesen.
  - **Kendall in Phase 1:** die Sperre `role_weights_error` (`train.py`, `towers_phase1_self_weighting`) hat genau
    eine Ausnahme: Tuerme Phase 1, `uncertainty_heads`, Policy 1, Wert 0, Points > 0, kein eigenes
    Gegnerpunkte-Gewicht; das s fuer den Wert entfaellt. Gelernte Gewichte je Epoche in `epoch_history[].loss_weights`.
- **FESTLEGUNG des Koordinators VOR dem Lauf (2026-12-05, im Rahmen der Freigabe par.5; der Nutzer kann sie
  streichen):**
  - **Neuer Arm g2-b40 = g2-b35 Phase 1 mit Kendall fuer `points`, ohne `opp_points`** (Rezeptklasse
    `phase1_kendall`, Phase 2 `phase2_row`). Grund: g2-b35 laeuft seit 2026-12-05 00:06 mit festem Punktegewicht 0,5
    (Kendall war da nicht gebaut). Liefe g2-b39 mit Kendall gegen dieses g2-b35, aenderten sich zwei Dinge zugleich.
    Paarungen: g2-b40 gegen g2-b35 (traegt Kendall?), g2-b39 gegen g2-b40 (traegt der `opp_points`-Kopf, beide mit
    Kendall?), g2-b12 gegen g2-b35 (braucht die Basis `points`?, beide ohne Kendall). Die Kette kennt g2-b40 noch
    nicht (Bau offen).
  - **Startwert der gelernten Gewichte: 0,5** (s0 = ln 2, Bestand von `loss_weighting.py`). Damit gleicht der erste
    Schritt dem Lauf mit Handgewicht (Test `TowersSelfWeighting.test_first_step_equals_hand_weights`, Bericht), der
    Arm unterscheidet sich nur dadurch, dass s lernt. 0,5 ist das Gewicht des laufenden g2-b35 und damit der Bezug,
    kein neuer Handwert.
  - **Leseregel "Kendall traegt" (g2-b40 gegen g2-b35, je Seed, dieselben zwei Masse wie oben):** `policy_val_loss`
    am Policy-besten Phase-1-Stand und Brier R3-R5 am besten Stand der Phase 2, gepaart mit Datei-Bootstrap auf dem
    Tessa-Val-Satz, je Runde berichtet. Traegt: in beiden Seeds in keinem Mass schlechter und in mindestens einem
    besser. Verliert: in beiden Seeds in mindestens einem Mass schlechter und in keinem besser. Sonst nicht
    entschieden. Dazu wird der Verlauf des gelernten Gewichts je Epoche berichtet, neben 1/(2 x Punkteverlust)
    derselben Epoche (Gleichgewicht der Methode); ein Gewicht, das dorthin laeuft (am gemeinsamen Netz rund 7,
    par.10.32; fuer die Tuerme UNGEMESSEN), ist erwartetes Verhalten und kein Abbruchgrund.

## par.5c Folgearme am Wert-Turm: g2-b42 bis g2-b46 (registriert 2026-12-05, VOR dem Bau)

Nutzer 2026-12-05, nach dem Ergebnis der Phase 2 und der Arena von Seed 1: *"Ich finde dennoch dass die zwei
Tuerme die bessere Architektur sind. Jetzt gilt es zu modifizieren und optimieren. Bei den tuermen kannst es besser
seperieren und gezielt operieren"*; auf die Vorschlaege des Koordinators hin: *"Trag die punkte 2 bis 4 ein. Ich
denk kleinere lernrate nur fuer den Wert kopf ist ein guter Schritt. Bei punkt 4 kannst beide betrachten."*

- **Anlass (gemessen, par.5):** der Policy-Turm ist besser als das gemeinsame Netz, der Wert-Turm nicht; sein bester
  Stand ist Epoche 1, danach Verfall um 0,013 bis 0,022 Brier je Runde. Der Start (warm oder kalt) aendert daran in
  Seed 1 nichts (g2-b36, ein Seed, nicht gepaart gelesen).
- **Arme (je 2 Seeds, Zeilen-Maske, Wert-Fusion 512 warm wie g2-b35 `_p2row`, sofern nicht anders gesagt):**

| Arm | Aenderung gegen g2-b35 `_p2row` | Phase 1 | Bau |
|---|---|---|---|
| g2-b42 | Lernrate der Phase 2 kleiner: 1,5e-05 (`a`) und 5e-06 (`b`) statt 5e-05; dazu Zwischenstaende INNERHALB der ersten Epoche (bei 1/4, 1/2, 3/4) | g2-b35sN_p1 Epoche 8 | Rezeptklassen; Knopf fuer Zwischenstaende fehlt in `train.py` (kein solcher Parameter, geprueft per grep 2026-12-05) |
| g2-b43 | fruehere Basis: Phase-1-Epoche 6 (`a`, Minimum des Trainings-Val) und Epoche 4 (`b`) statt 8 | g2-b35sN_p1, vorhandene Checkpoints | keiner (`-BaseEpoch`), nur Versionsname |
| g2-b44 | der Wert darf an die Basis: `base.detach()` wird durch einen gedaempften Gradienten ersetzt (Faktor 0,1 als `a`, 0,01 als `b`), Basis in Phase 2 NICHT eingefroren, Policy-Turm eingefroren | g2-b35sN_p1 Epoche 8 | Netzklasse und `train.py` |
| g2-b45 | eigener oberster Rumpf-Block fuer den Wert: der letzte Entity-Block wird fuer S3 dupliziert (Start als Kopie) und in Phase 2 mittrainiert; Basis und Policy-Turm bleiben eingefroren | g2-b35sN_p1 Epoche 8 | Netzklasse, Export, native Inferenz |

- **g2-b45 AUF DER URFORM, vor dem ersten Lauf (Nutzer 2026-12-08: *"wieder auf die urform."*).** Die Klasse
  `phase2_b45` (`models/entity_g2_b45.recipe.json`) stand seit dem Breiten-Entscheid auf 128 kalt; sie ist jetzt
  `phase2_row` plus Wert-Block mit Lernrate 1,5e-05, also der Bezug g2-b65 plus genau ein Punkt (Wert-Fusion 512
  warm, Basis und Policy-Turm eingefroren, `lr_t_max` 12). Geprueft: der Wert-Block ist nicht an den Kaltstart
  gebunden (`train.py` `towers_config_error`: die Bedingung "nur mit cold" gilt fuer `--towers-value-head-param` und
  `--towers-value-head-hidden`, nicht fuer `--towers-value-block`; Test
  `tools/tests/test_towers_value_arms.py:455`), die Kopie des letzten Entity-Blocks kommt bei jeder Startart aus
  `--load` (`train.py:2952-2955`). Test der Rezeptklassen angepasst und gruen (48 Tests); Trockenlauf der Kette
  `-Arm b45 -DryRun` druckt je Seed einen Trainingsbefehl mit `--load g2-b35sN_p1_ep8`. NICHT gelaufen: ein echter
  Trainingsstart mit 512 warm plus Wert-Block.
  - **Gelesen wird (vor dem Lauf):** gepaart gegen g2-b65sN derselben Maschine, je Seed am Stand mit dem kleinsten
    zeilengewichteten Brier R3 bis R5 (Tessa-Val-Satz, wie bei g2-b44); `policy_val_loss` entfaellt als Sorge, weil
    Basis und Policy-Turm eingefroren bleiben. Das Spielurteil braucht A1 und eine Arena gegen g2-b28sN; beides
    setzt die native Inferenz des Wert-Blocks voraus (im Bau, Nutzer 2026-12-08: *"lass es bauen"*) und wird mit
    eigener Kennung und eigenem Arena-Tag registriert, sobald der Bau abgenommen ist. UNGEPRUEFT: ob A1
    (`tools/probes/round_block_probe.py`) einen Stand mit Wert-Block laedt.
  - **Ort:** zweite Maschine, Anweisung `tools/chains/entity_g2_b45_remote.md`.
  - **BESTAETIGT nach t7 (Nutzer 2026-12-08, auf die Frage, ob nach dem Ergebnis der offenen Basis zuerst ein Arm
    auf der offenen Basis laufen soll): *"g2-b45 wie geplant"*.** g2-b45 bleibt auf der eingefrorenen Basis mit
    Bezug g2-b65 und laeuft als naechster Auftrag der zweiten Maschine.
  - **Grundform der uebrigen Arme (Nutzer 2026-12-08, auf den Vorschlag, die offenen Arme nur noch auf der offenen
    Basis zu fahren): *"schauen wir mal was b45 bringt. je nachdem passen wir dann die anderen an."*** Bis das
    Ergebnis von g2-b45 liegt, wird an der Grundform der Hilfskopf-Arme, von g2-b49 / g2-b62 und von g2-b63 /
    g2-b64 nichts umgestellt und nichts gestrichen.
  - **g2-b45 NACH A1: g2-b71 / t8 (registriert 2026-12-08, VOR A1 und Arena; Nutzer: *"schau sie dir an und
    schreib dann die anweisung fuer a1 und arena"*).** Training beider Seeds ist auf der zweiten Maschine gelaufen
    (Bericht `tools/chains/entity_g2_b45_report.md`; nach dem Rueckweg am selben Tag an
    `evaluations/artifacts/towers_val_eval_g2-b45s{1,2}.json` nachgelesen, Standwahl und Werte stimmen): bester Stand nach Brier R3 bis R5 (n 178.308 Val-Zeilen, Tessa-Val-Satz)
    Seed 1 Epoche 2 mit 0,16605, Seed 2 Epoche 1 mit 0,16555; Bezug g2-b65sN 0,16479 / 0,16530, g2-b45 liegt also
    offline auf beiden Seeds HINTER dem Bezug (+0,00126 / +0,00025) und kippt schneller (Epoche 8: 0,18279 /
    0,18234 gegen 0,17178 / 0,17158). Der Bezug g2-b65 hat nach A1 als g2-b67 die Arena t6 verloren (par.10).
    Erwartung fuer t8 daher: kein Gewinn gegen g2-b28 (HERLEITUNG aus diesen zwei Befunden, keine Messung).
    Bauform: Quellen `g2-b45s1_ep2` und `g2-b45s2_ep1`, A1 wie g2-b67 / g2-b68 (`-BlockLr 0.00005`, 4 Epochen),
    Kennung g2-b71sN, K8a und Arena gegen g2-b28sN mit Tag t8 (200 Paare @400 je Seed, Blockgroesse 5, nativ,
    `sequential`), Lesung wie par.10: gepoolte Margin B minus A auf Block-Ebene, z >= 2 traegt. Kennungen g2-b71
    und t8 vor der Vergabe gegriffen, ohne Treffer; naechste freie g2-b72, Tag t9. Anweisung
    `tools/chains/entity_g2_b71_remote.md`. Vorbedingung dort: Engine-Commit `f93cfbe4` (native Inferenz des
    Wert-Blocks), Wheel-Neubau, Gleichheitspruefung der Arena. GEPRUEFT 2026-12-08 auf der Hauptmaschine: Export
    und `tools/probes/towers_parity.py --leaf eu` eines echten g2-b45-Standes (g2-b45e1s1 Epoche 2, ohne A1)
    bestehen, n = 120 Zustaende, groesste Abweichung nativ gegen torch 5,7e-05 (Policy-Logits), Wert-Block nativ
    erkannt (`wert_block=ffn96`). UNGEPRUEFT: A1 auf einem Stand mit Wert-Block.
    **Zusatzlaeufe der zweiten Maschine (Nutzer-Auftrag dort, NICHT registriert, Angabe des Berichts):**
    `g2-b45e1sN` (Zwischenstaende in Epoche 1; Epochenstaende ziffernweise gleich g2-b45sN, Minimum liegt nicht
    innerhalb von Epoche 1) und `g2-b45lr5sN` (Lernrate 5e-05; bester Stand 0,16701 / 0,16600, schlechter als
    1,5e-05). Sie gehen in keine Arena.
- **g2-b44, Bauform GEAENDERT vor dem ersten Lauf (Nutzer 2026-12-06: *"Mach eine eigene kleinere lernrate fuer
  b44"*).** Anlass: der Optimierer ist Adam (`train.py:3060`), und in Phase 2 ist der Wert-Verlust der einzige
  Gradient der Basis; ein konstanter Faktor auf diesem Gradienten wird von Adam bis auf eps ausgeglichen
  (HERLEITUNG, nicht gemessen), die Stufen 0,1 und 0,01 waeren praktisch gleich und ungedaempft. Neue Bauform:
  der Wert-Gradient laeuft UNGEDAEMPFT in die Basis (Faktor 1,0), die Basis-Parameter bekommen eine eigene
  Parametergruppe mit kleinerer Lernrate: 0,1 mal (`a`) bzw. 0,01 mal (`b`) die Lernrate des Wert-Turms, gleicher
  Cosine-Plan. Sonst wie in der Tabelle (Basis nicht eingefroren, Policy-Turm eingefroren, Grundform 128 kalt nach
  par.7); Entscheidungsmetrik unveraendert. PLAN: der Knopf wuerde gebaut, sobald die laufende Trainingskette
  (g2-b43, g2-b42) `train.py` nicht mehr liest; die am 2026-12-06 gebauten Rezeptklassen `phase2_b44a/b` mit
  Gradientenfaktor laufen NICHT.
- **Die Zahlen in der Tabelle sind Sweep-Punkte, keine Arbeitspunkte:** je Arm zwei Stufen, damit eine Richtung
  lesbar wird; gewaehlt als grobe Dekaden unter dem Bestand (Lernrate, Gradientenfaktor) bzw. an den zwei
  vorhandenen Marken der Phase 1 (Basis-Epoche). Kein Wert davon ist gemessen.
- **Entscheidungsmetrik (vor dem Lauf, alle vier Arme):** Stufe 1 wie par.4, Bezug fuer den gepaarten Vergleich ist
  g2-b35sN `_p2row`: (1) Brier R3-R5 auf dem Tessa-Val-Satz am jeweils besten Stand, gepaart mit Datei-Bootstrap,
  "besser" / "schlechter" nach par.6 Punkt 2; (2) Verfall = Brier Epoche 8 minus bester Stand; (3) zusaetzlich
  gegen g2-b25sN Epoche 2, denn das Ziel ist, das gemeinsame Netz zu erreichen, nicht nur den Turm-Bestand zu
  schlagen. Bei g2-b43 und g2-b44 aendert sich die Policy-Seite mit (andere Basis-Epoche bzw. bewegte Basis):
  dort wird `policy_val_loss` gegen g2-b25sN Epoche 7 mitgelesen, und ein Arm, dessen Policy dabei "schlechter"
  wird, traegt nicht, auch wenn der Wert gewinnt. Bei g2-b44 muss der Policy-Turm nach Phase 2 neu gegen die
  bewegte Basis geprueft werden (er ist eingefroren, seine Eingabe nicht).
- **Arena:** nur fuer einen Arm, der in beiden Seeds gegen g2-b35 "besser" und gegen g2-b25sN Epoche 2 nicht
  "schlechter" ist; dann wie g2-b41 (A1, Blatt eu, gegen g2-b28sN, feste 200 Paare), eigene Kennung.
- **K8a als ZUSATZGROESSE, kein Tor (eingetragen 2026-12-06, VOR dem ersten gelesenen Arm; gilt fuer par.5c, fuer
  g2-b49 in par.5d und fuer g2-b51 in par.5e).** Werkzeug `tools/probes/value_tower_move_divergence.py`
  (`PREREG_entity_value_metric_validation.md` par.6). Je Arm und Seed wird der beste Stand nach (1) gegen die
  Grundform g2-b38sN Epoche 2 gemessen: Anteil der Stellungen mit verschiedenem gewaehltem Zug, n 500 (100 je Runde
  aus dem Tessa-Val-Satz), @400 mit der Spec des W1-Laufs (`models/g2-b28sN.spec.json`, Feld `konfiguration.spec` im Artefakt), dazu der Rauschboden (derselbe Stand, zweiter Such-Seed).
  - K8a entscheidet NICHTS: weder die Arena-Zulassung noch "besser" / "schlechter". Sie hat keine Richtung (welcher
    Turm die besseren Zuege macht, sagt erst K8b, nicht gebaut) und ist erst an EINEM Paar gegen die Arena gehalten
    (W1). Nutzer-Entscheid 2026-12-06: *"Zusatzgroesse bis wir sie verifiziert haben"*; ueber eine Torfunktion wird
    erst nach der Validierung (`PREREG_entity_value_metric_validation.md`) neu entschieden.
  - Berichtet wird je Arm: Abweichung gesamt und je Runde, Rauschboden, und ob die Abweichung um mehr als 2 SE ueber
    dem Rauschboden liegt. Zweck ist die Reihe (Brier-Abstand, K8a, wo vorhanden Arena-Margin) fuer die Validierung
    der Kennzahl, nicht die Wahl des Arms.
  - Bei g2-b43, g2-b44 und g2-b46 bewegt sich die Policy-Seite mit; dort mischt K8a Policy- und Wert-Wirkung und
    wird so beschriftet. Bei g2-b45 und g2-b51 fehlt die native Inferenz der neuen Bauteile; K8a laeuft dort mit
    tract oder entfaellt mit Begruendung im Bericht.
  - Kosten (gemessen, gebremst neben GPU-Training): 1.051 s je 500 Stellungen samt Rauschboden; dazu Export und
    Paritaet des Stands.
- **Reihenfolge (Koordinator):** g2-b43 zuerst (kein Bau), dann g2-b42 (kleiner Bau, mit jedem anderen Arm
  kombinierbar), dann g2-b45, dann g2-b44. Nach den Breiten-Armen (par.5b), auf deren Ergebnis die Breite der
  Wert-Fusion hier ggf. nachgezogen wird (dann hier eintragen, nicht still aendern).
- **g2-b46, Wert einfrieren, Policy weiterlernen (registriert 2026-12-05, VOR dem Bau).** Nutzer: *"Gibt es eine
  Moeglichkeit den Wert Kopf nach dem minimum einzufrieren und die policy dann weiter lernen zu lassen (und der
  Wert Kopf zieht mit diesem eingefroren Wert an der policy). Aber prinzipiell bin ich bei dir der Wert Kopf lernt
  zu schnell und generalisiert nicht."*; auf die drei Spielarten des Koordinators hin: *"Ja registrier das. Dann
  haben wir ein umfassendes value head Programm mit Messwerten"*.
  - **Bauform:** Tuerme-Netz wie g2-b35 (geteilte Basis S1 mit `points`, Policy-Turm S2, Wert-Turm S3), aber die
    Reihenfolge ist umgekehrt. Abschnitt A: ALLE Teile lernen gemeinsam ab g1-b58, der Wert-Gradient laeuft in die
    Basis (kein `detach`), Gewichte und Maske wie g2-b25. Abschnitt B ab der Einfrier-Epoche E: die Parameter von S3
    (Wert-Fusion, Wertkopf) sind fest, Policy und Basis lernen weiter bis Epoche 8.
  - **Stufen (je 2 Seeds):** `a` = in Abschnitt B bleibt der Wert-Verlust AN, sein Gradient laeuft durch den festen
    Turm in die Basis (Variante des Nutzers). `b` = der Wert-Verlust ist in Abschnitt B AUS (Kontrolle: was der
    feste Turm auf wandernder Basis verliert; Vorbefund par.5, Phase 1 von g2-b35: -0,0095 Brier bis Epoche 8,
    Seed 1). `c` = Rueckfall, nur wenn bei `a` der Brier R3-R5 in beiden Seeds von E bis Epoche 8 signifikant
    steigt: statt des Partieausgangs ist das Wert-Ziel in Abschnitt B die eigene Ausgabe des Netzes am Stand E.
  - **Einfrier-Epoche E, nicht von Hand:** Abschnitt A laeuft 3 Epochen mit Epochen-Checkpoints; E ist je Seed die
    Epoche mit dem kleinsten mittleren Brier R3-R5 auf dem Tessa-Val-Satz. Liegt sie bei Epoche 1, gilt die
    Fensterrand-Anmerkung von g2-b35 (Zwischenstaende wie g2-b42, sobald der Knopf gebaut ist).
  - **Entscheidungsmetrik (vor dem Lauf):** am Endstand (Epoche 8, bzw. Policy-bester Stand ab E): (1) Brier R3-R5
    gegen g2-b25sN Epoche 2 und gepaart gegen g2-b35sN `_p2row` Epoche 1, "besser" / "schlechter" nach par.6
    Punkt 2; (2) `policy_val_loss` gegen g2-b25sN Epoche 7 und gegen g2-b35sN_p1 Epoche 8; (3) Halten: Brier am
    Endstand minus Brier am Stand E, je Runde. Der Arm traegt, wenn in beiden Seeds der Wert gegen g2-b25sN Epoche
    2 nicht "schlechter" und die Policy gegen g2-b25sN Epoche 7 "besser" ist; `a` gegen `b` misst, ob der
    laufende Verlust den Wert haelt. Arena wie im Absatz darueber.
  - **Bau:** Schalter in `train.py` (Parameter von S3 fest bei laufendem oder abgeschaltetem Wert-Verlust, Start
    aus einem Checkpoint), eine gemeinsame Phase der Tuerme-Klasse ohne `detach` (ueberschneidet sich mit g2-b44),
    Rezeptklassen, Kette. Export und Inferenz unveraendert (HERLEITUNG: dieselbe Bauform wie g2-b35).
  - **Reihenfolge:** nach g2-b43 und g2-b42, zusammen mit dem Bau von g2-b44 (gemeinsamer Code).
- **Nicht registriert:** Kombinationen der Arme untereinander oder mit der Partie-Maske.
- **Kennungen:** g2-b41 ist der Arena-Stand (par.5); g2-b42 bis g2-b46 waren am 2026-12-05 frei (grep ueber
  `evaluations/`, `docs/`, `models/`, `tools/chains/`).

- **ERGEBNIS g2-b43 (registriert 2026-12-06): die fruehere Basis traegt NICHT.** Beide Stufen, je 2 Seeds, Wert-Turm
  128 kalt, Phase 2 ueber 8 Epochen auf der Basis aus Phase-1-Epoche 6 (`a`) bzw. 4 (`b`). Grundmenge Tessa-Val-Satz
  (150 Dateien, 302.995 Zeilen), Einheit Brier der Siegwahrscheinlichkeit je Runde bzw. `policy_val_loss` (gepoolt);
  Differenz = Bezug minus Arm (positiv: Arm besser), KI 95 % gepaart aus dem Datei-Bootstrap. Artefakte
  `towers_val_eval_g2-b43{a,b}s{1,2}.json`, `towers_b43_pairs_s{1,2}.json` (Bezug g2-b35sN_p2row Epoche 1),
  `towers_b43_policyref_s{1,2}.json` (Bezug g2-b25sN Epoche 7).
  - **Bester Stand** (Mittel der Rundenwerte R3 bis R5; Seed 1 / Seed 2): g2-b43a 0,1606 / 0,1610, g2-b43b
    0,1611 / 0,1604, je an Epoche 2; Grundform g2-b38 0,1613 / 0,1611 (Epoche 2); g2-b35 0,1601 / 0,1594 (Epoche 1).
  - **(1) gepaart gegen g2-b35sN_p2row Epoche 1, je Arm an Epoche 2, R3 / R4 / R5:**

    | Arm | Seed 1 | Seed 2 |
    | --- | --- | --- |
    | g2-b43a | -0,0001 / -0,0008 / -0,0004 | -0,0013 / -0,0021 / -0,0015 |
    | g2-b43b | -0,0009 / -0,0016 / -0,0003 | -0,0007 / -0,0017 / -0,0006 |
    | g2-b38 (Grundform, zum Vergleich) | -0,0013 / -0,0014 / -0,0009 | -0,0014 / -0,0022 (sig.) / -0,0015 |

    Bei g2-b43a und g2-b43b schliesst jedes der zwoelf KI die 0 ein. Lesung nach par.6 Punkt 2: weder "besser" noch
    "schlechter"; die Vorzeichen sind durchgehend negativ.
  - **(2) Verfall** Epoche 8 minus bester Stand: g2-b43a +0,0085 / +0,0070, g2-b43b +0,0072 / +0,0072; Grundform
    +0,0089 / +0,0088; g2-b35 +0,0168 / +0,0182. Der kleinere Verfall kommt also von der Breite 128, nicht von der
    Basis-Epoche.
  - **(3) gegen g2-b25sN Epoche 2** (`towers_val_eval_g2-b43*`, alle Runden zusammen, bester Stand): der Arm bleibt
    in beiden Stufen und Seeds signifikant schlechter (g2-b43a Epoche 2: -0,0042 [-0,0057; -0,0028] /
    -0,0037 [-0,0054; -0,0021]).
  - **Policy gegen g2-b25sN Epoche 7:** g2-b43a +0,0068 [+0,0053; +0,0082] / +0,0051 [+0,0037; +0,0067] (besser als
    das gemeinsame Netz, aber gegen den Turm auf Basis-Epoche 8 um 0,0009 / 0,0043 zurueck, in Seed 2 signifikant);
    g2-b43b -0,0047 [-0,0062; -0,0033] / -0,0053 [-0,0068; -0,0039], also "schlechter".
  - **Verdikt:** g2-b43b traegt nicht (Policy schlechter); g2-b43a traegt nicht (Wert nicht "besser", Policy gegen
    den Turm-Bestand nicht besser). Keine Arena fuer g2-b43. Die Basis-Epoche ist am Wert-Turm kein Hebel.
  - **Nicht gemessen:** K8a fuer g2-b43 (Leseregel oben) steht aus; Laufzeiten der Trainings im Manifest, GEBREMST
    (K8a-Laeufe und W4-Arena daneben).

**g2-b44: GRUNDFORM UMGESTELLT auf die Urform (Nutzer 2026-12-07, VOR dem ersten Lauf: *"Stell g2-b44 auf die
Urform um."*).**
- **Anlass:** die Arena t3 (par.10, "ERGEBNIS g2-b53"): die Grundform 128 kalt plus A1 verliert gegen g2-b28 mit
  -5,67 (z -8,64), die Urform g2-b41 (Wert-Fusion 512 warm, `_p2row` Epoche 1, plus A1) mit -2,00 (z -2,55).
- **Dazu schon gemessen und bisher nur als Kennzahl-Pruefung gelesen (Arena W4, OHNE A1,
  `value_swap_w4_s{1,2}_g2-b35sN_p2row_ep1_vs_g2-b38sN_ep2_s20263101_fixed200.json`, 2026-12-06; nachgerechnet
  2026-12-07 auf Block-Ebene, Einheit Margin je Partie, 128 kalt minus Urform):** Seed 1 -5,40 (SE 1,07, z -5,03),
  Seed 2 +0,48 (SE 0,96, z +0,49), gepoolt -2,46 (SE 0,79, z -3,12, 80 Bloecke). Die Seeds stimmen nicht ueberein;
  gepoolt lag die Grundform 128 kalt schon OHNE A1 hinter der Urform, obwohl sie im Brier vorn war. Dieser Befund
  haette am 2026-12-06 zur Frage nach der Grundform fuehren muessen und ist damals nur als "ein Brier-Abstand von
  0,001 sagt die Margin nicht vorher" verbucht worden (par.5e).
- **Bau:** `models/entity_g2_b44.recipe.json`, Klassen `phase2_b44a` / `phase2_b44b` ohne `towers_value_width` und
  `towers_value_init` (damit 512 warm wie `phase2_row`); Test `test_towers_value_arms.py` angepasst (46 gruen).
  `train.py` laesst die offene Basis mit warmem Start zu (keine Sperre in der Pruefung ab `train.py:647`); ein
  echter Trainingsstart ist NICHT gelaufen.
- **Bezug ist damit g2-b35sN `_p2row`** (Basis eingefroren, 512 warm, Lernrate 5e-05; mit A1 = g2-b41).
- **LERNRATE ENTSCHIEDEN, Bezug g2-b65 REGISTRIERT (Nutzer 2026-12-07, VOR dem Lauf: *"Ja registrier es so."*).**
  g2-b44 bleibt bei Stufe `a` (Wert-Turm 1,5e-05, Basis mit dem 0,1- bzw. 0,01-fachen). Grund des Nutzers gegen
  5e-05: *"dann haben wir das minimum wieder irgendwo in Epoche 1"* (der Bezug g2-b35 `_p2row` ist der Stand von
  Epoche 1). Damit sich gegen den Bezug nur EIN Punkt aendert, wird der Bezug nachgezogen:
  **g2-b65sN = Urform (Wert-Fusion 512 warm), Basis eingefroren, Wert-Turm 1,5e-05, Seeds 1 und 2**, sonst wie
  `phase2_row`. g2-b44 minus g2-b65 = die offene Basis allein. Nebenlesung: liegt das Brier-Minimum der Urform mit
  1,5e-05 spaeter als Epoche 1? UNGEMESSEN, ob das fruehe Minimum an der Lernrate oder am warmen Start haengt;
  bleibt es in Epoche 1, ist das der Befund. g2-b42a taugt nicht als Bezug (128 kalt). Kosten: reine Phase 2,
  gemessen 34 min je Seed allein (g2-b38-Bauform; fuer die 512er Breite nicht eigens gemessen).
- **GEBAUT 2026-12-07 (Bau und Trockenlauf, KEIN Trainingsstart):**
  - Rezept `models/entity_g2_b65.recipe.json`, Klasse `phase2_b65`: Felder von `phase2_row` plus `lr` 1,5e-05,
    sonst nichts (keine Breiten- und keine Start-Angabe, also 512 warm; keine Zwischenstaende in Epoche 1).
    Cosine-Plan wie Stufe `a` von g2-b42: `phase2_b42a` setzt nur `lr`, `lr_t_max` 12 kommt aus `common`
    (`models/entity_g2_b42.recipe.json`), hier genauso.
  - `models/entity_g2_b44.recipe.json`: `phase2_b44a` / `phase2_b44b` tragen `lr` 1,5e-05 FEST im Rezept. Nicht
    ueber `-LrStage`, weil die Lernrate entschieden ist (kein Sweep) und ein vergessener Schalter sonst einen Lauf
    mit 5e-05 erzeugte; `-LrStage` bleibt fuer b44 und b65 verboten.
  - Kette `tools/chains/entity_g2_value_arms.ps1`: Arm `b65` (Versionen g2-b65s1 / g2-b65s2, Basis
    g2-b35sN_p1_ep8, Val-Auswertung gegen g2-b25sN Epoche 2; keine Policy-Auswertung gegen Epoche 7, die laeuft
    nur fuer b44 und b46).
  - Test `tools/tests/test_towers_value_arms.py` (48 gruen): `phase2_b65` aendert gegen `phase2_row` genau `lr`;
    b44a / b44b aendern gegen `phase2_row` genau `lr` und die zwei Basis-Knoepfe, gegen `phase2_b65` genau die
    zwei Basis-Knoepfe; der Trockenlauf druckt je Arm zwei Trainingsbefehle. Breite, Start und Lernrate stehen im
    Rezept, nicht auf der Kommandozeile.
  - Durch LESEN geprueft, nicht durch einen Lauf: `towers_config_error` koppelt die offene Basis nicht an den
    Start des Wert-Turms (`train.py:647-659`; `cold` verlangen nur der parametrische Kopf `train.py:667` und die
    Kopfbreite `train.py:673`); die Breitenpruefung des Ladewegs (`train.py:2217`) ist dieselbe wie beim gelaufenen
    `_p2row`; eingefroren wird mit `freeze_base=False` (`train.py:3048-3051`). Ein echter Start mit offener Basis
    und warmem 512er Kopf ist UNGEPRUEFT.
- **Folge fuer den parametrischen Kopf:** `--towers-value-head-param` gibt es nur mit kaltem Start
  (`train.py:625`); auf der Urform (warm) laeuft er nicht ohne Bau oder einen kalten 512er Start (g2-b36).

**Zusatz zu g2-b44: wiegt lambda die fehlende Wert-Rueckwirkung auf die Basis schwerer? g2-b63 und g2-b64
(registriert 2026-12-07, VOR Bau und Lauf).**
- **Anlass (Nutzer 2026-12-07):** *"kollidiert unser lambda wert nicht mit der ganzen value head Thematik. Wenn da
  policy mit Wert gemischt wird ist ja mehr oder weniger klar dass die Basis einen gradienten vom Wert Turm
  braucht"*; auf den Vorschlag des Koordinators, das an g2-b44 mitzupruefen: *"Ja trag es ein."*
- **Am Code nachgesehen:** lambda mischt NICHT Policy mit Wert, sondern zwei Wert-Ziele: mit `side_mix` wird die
  Kreuzentropie zerlegt, die Siegseite gegen den Suchwert `root_q` gemischt, die Form bleibt am echten Ende
  (`engine/py/margin_dist.py:19-21`); alle Tuerme-Rezepte tragen `value_target_lambda_by_round` 0,3 je Runde
  (`models/entity_g2_b42.recipe.json`, `common`). 1,0 ist der reine Ausgang (lambda-Sweep, g2-b27). Das Ziel
  landet nur im Wert-Turm.
- **Vermutung des Koordinators (Herleitung, NICHT gemessen):** `root_q` stammt aus der Suche eines Erzeugers mit
  gemeinsamem Rumpf; der Wert-Turm soll ihn zu 70 Prozent nachbilden, auf einer Basis, die nur an Policy und
  `points` gelernt hat. Fehlen ihr Merkmale, die der Erzeuger fuer seinen Wert hatte, wiegt das bei kleinem lambda
  schwerer als bei einem reinen Partie-Ende-Ziel. Dafuer spricht nur, dass g2-b28 (gemeinsamer Rumpf, gleiches
  lambda) jeden Tuerme-Stand schlaegt; das ist kein Beleg fuer lambda als Ursache.
- **Zwei neue Arme, je 2 Seeds, ein 2x2 mit den vorhandenen** (Kennungen g2-b63, g2-b64 vor der Vergabe
  gegriffen, ohne Treffer):

  | | lambda 0,3 (Bestand) | lambda 1,0 je Runde |
  | --- | --- | --- |
  | Basis eingefroren (Urform, Phase 2 wie g2-b35 `_p2row`) | g2-b65 (neu, 1,5e-05) | g2-b63 (neu) |
  | Wert an die Basis (wie g2-b44, Urform) | g2-b44 | g2-b64 (neu) |

  (Tabelle am 2026-12-07 mit g2-b44 auf die Urform umgestellt; vorher stand g2-b42a als eingefrorener Bezug.
  Die Lernrate aller vier Felder ist 1,5e-05 am Wert-Turm; das eingefrorene Feld mit lambda 0,3 ist g2-b65.)

  g2-b63 und g2-b64 aendern gegen ihren Nachbarn in der Zeile genau einen Punkt, das lambda; die Stufe von
  g2-b44 (Lernraten der Basis) ist dieselbe, die fuer g2-b44 gefahren wird.
- **Gelesen wird die WECHSELWIRKUNG, nicht der Haupteffekt:** (g2-b44 minus g2-b42a) gegen (g2-b64 minus g2-b63).
  Die Vermutung sagt: die offene Basis hilft bei lambda 0,3 MEHR als bei lambda 1,0. Mass offline: Brier R3-R5
  des Wert-Turms am besten Stand und Brier je Runde, gepaart auf dem Tessa-Val-Satz mit Datei-Bootstrap; der Brier
  misst gegen das echte Ende und ist damit ueber beide lambda vergleichbar. Dazu `policy_val_loss` der Arme mit
  offener Basis gegen g2-b35sN (par.10, "REIHENFOLGE"). Die Nacht vom 2026-12-06/07 hat gezeigt, dass ein
  Brier-Gleichstand die Arena nicht vorhersagt (g2-b52 / g2-b57); entscheiden kann deshalb nur die Arena nach
  par.9 (mit A1, gegen g2-b28sN). Die Arenen werden erst registriert, wenn die Offline-Lesung liegt.
- **Bau:** fuer g2-b63 nur eine Rezeptklasse (lambda je Runde 1,0). UNGEPRUEFT: ob der Cache-Schluessel das lambda
  traegt oder das Ziel zur Laufzeit gemischt wird, also ob ein neuer Cache noetig ist; vor dem Lauf nachzulesen.
- **GEPRUEFT 2026-12-08 (Nutzer: *"dann pruef das."*): fuer g2-b63 ist KEIN neuer Cache noetig.** Mit dem Kopf
  `margin` (Rezept `models/entity_g2_b65.recipe.json`, `common`) wird das lambda je Runde zur Laufzeit angelegt:
  `train.py:2649-2650` ruft `prepare_margin_side_mix`, das aus `rounds` und `root_q` des geladenen Datensatzes das
  Feld `margin_side_mix` baut und die Zielfelder unberuehrt laesst (`engine/py/corpus_dataset.py:2491-2523`); der
  Fenster-Schluessel hat keinen lambda-Parameter (`corpus_dataset.py:490-492`), `engine/py/file_cache_key.py` nennt
  `value_target_lambda` nicht (Grep, 0 Treffer). Der Val-Satz geht denselben Weg (`train.py:2684-2687`).
  Ungeprueft: ein Trockenlauf der Klasse; die Rezeptklasse fuer g2-b63 ist noch nicht angelegt.
- **Reihenfolge:** g2-b44 zuerst (par.10); g2-b63 kann parallel dazu laufen, g2-b64 nach dem ersten Blick auf
  g2-b44.

## par.5d Das ZIEL des Wert-Turms: g2-b47, g2-b48, g2-b49 (registriert 2026-12-05, VOR dem Bau)

Nutzer 2026-12-05: *"Ich denk ein Problem ist wirklich die notwendige vorhersage von runde 1 und 2 auf den
spielausgang. Die zwei runden tragen nicht wirklich viel zur margin bei. Und dann ist es fuer den wertkopf
anscheinend sehr leicht auf die Spiele zu trainieren aber nicht zu generalisieren. [...] Vielleicht braucht es eine
andere regressionsmethode"*; auf die Vorschlaege des Koordinators hin: *"Ja beide. Form ziel aus der Suche koennen
wir vorregistrieren. Laesst sich das dann bei Bedarf auch mit den weichen Zielen kombinieren?"*

- **Stand des Ziels (geprueft 2026-12-05):** der Wertkopf ist ein Verteilungskopf, ein Bereich je ganzem Punkt
  Rest-Margin, Ziel EIN Bereich (hart), Verlust Kreuzentropie (`engine/py/margin_dist.py:27-37`). Mit der
  Beimischung (`value_target_lambda_by_round` 0,3 in allen Runden, `models/entity_g2_b35.recipe.json`) zerfaellt der
  Verlust in SEITE (Sieg oder Niederlage, Ziel 0,3 echtes Ende plus 0,7 Wurzel-Suchwert) und FORM (Hoehe der Margin
  innerhalb der Seite, zu 100 Prozent am echten Ende; `margin_dist.py:103-143`). Alle Zeilen einer Partie teilen
  dieselbe Endmargin; die Form ist damit der Teil des Ziels, der je Partie konstant und hart ist.
- **Arme (je 2 Seeds, sonst wie g2-b35 `_p2row`: Basis g2-b35sN_p1 Epoche 8, nur S3 lernt, 8 Epochen):**

| Arm | Aenderung gegen g2-b35 `_p2row` | Bau |
|---|---|---|
| g2-b47 | WEICHES Form-Ziel: die Zielmasse der Form wird als Glocke ueber die Nachbarbereiche verteilt (Gauss-CDF-Differenzen ueber die Bereichskanten wie beim points-Kopf, `train.py:263-270`), abgeschnitten und renormiert auf die realisierte SEITE, damit keine Masse ueber die Sieg-Grenze laeuft; Seiten-Term unveraendert. Breite 1,0 Punkte (`a`) und 3,0 Punkte (`b`), dazu je Runde das 0,1-fache (`c`) und 0,25-fache (`d`) der Runden-Streuung (Absatz unten) | `margin_dist.py` (Kreuzentropie gegen eine Zielverteilung statt gegen einen Index), Rezeptklassen; Kopf, Export, Blattwert unveraendert (HERLEITUNG) |
| g2-b48 | Runden 1 und 2 duenner: Stichprobenquote je Runde 0,0625 / 0,0625 / 0,25 / 0,25 / 0,25 (`a`) und 0,015625 / 0,015625 / 0,25 / 0,25 / 0,25 (`b`) statt gleichmaessig 0,25 | keiner (`margin_value_subsample_q_by_round`, `train.py:1755-1766`; ob der Pfad mit `towers_phase` 2 laeuft, ist UNGEPRUEFT), Rezeptklassen |
| g2-b49 | FORM-Ziel aus einer zweiten Quelle statt allein vom Partie-Ende, als Mischung mu * Form(echtes Ende) + (1 - mu) * Form(Quelle). Quellen: `a` = Wert-Verteilung eines festen Lehrers (g2-b25sN Epoche 2) am SELBEN Zustand; `b` = dieselbe am ersten Zustand der FOLGENDEN Runde, um die bis dahin verbuchte Margin verschoben; `c` = Form aus der Suche selbst | `a`, `b`: Lehrer-Ausgaben als Cache-Feld, Mischung im Verlust (baut auf dem Pfad von g2-b47 auf); `c`: neues Record-Feld im Self-Play, s.u. |

- **g2-b47 Stufen `c` und `d`: Glockenbreite je RUNDE (registriert 2026-12-05, VOR Bau und Lauf).** Nutzer:
  *"Vielleicht laesst sich diese bekannte groessere Varianz rundenabhaengig in den value head integrieren"*, auf den
  Vorschlag des Koordinators hin: *"Ja, ergaenzen"*.
  - **Anlass (gemessen, kleine Stichprobe):** der Kopf selbst ist in fruehen Runden breiter; an der Probe des
    Such-Felds (4 Partien, 593 Suchschritte, g2-b35s1 Phase 2 Epoche 1 bei 50 Sims,
    `data/probe_margin_moments/moments_native1/`) betraegt die mittlere Streuung der Margin an der Wurzel in R1 bis
    R5 19,2 / 18,3 / 17,0 / 14,4 / 10,8 Punkte (n = 132 / 147 / 119 / 115 / 80 Schritte). Das Ziel ist dagegen in
    jeder Runde ein einzelner 1-Punkt-Bereich, relativ zur Unsicherheit in R1 also fast doppelt so scharf wie in R5.
  - **Form:** wie `a` / `b` (Glocke auf die realisierte Seite beschnitten), aber Breite = f mal sigma_r, mit
    f = 0,1 (`c`) und f = 0,25 (`d`). sigma_r ist die bedingte Streuung der Runde r: Wurzel aus dem mittleren
    quadratischen Abstand der echten Endmargin vom Verteilungsmittel E[x] des Bezugsnetzes g2-b25sN Epoche 2,
    je Runde auf dem Tessa-Val-Satz, Mittel der zwei Seeds. Die fuenf Werte werden VOR dem Training ausgezaehlt und
    hier eingetragen; die Probe oben ist nur der Anlass, kein Eichwert.
  - **Warum ein Anteil und nicht die volle Streuung (Herleitung):** eine Glocke von der Breite der Unsicherheit
    selbst liesse den Kopf eine zu breite Verteilung lernen und verschoebe den Blattwert E[u], der aus der ganzen
    Verteilung gerechnet wird. Pflicht-Kennzahl deshalb zusaetzlich: gelernte Streuung je Runde gegen g2-b38sN.
  - **Abgrenzung:** kein Gewicht je Runde im Verlust. Das ist zweimal negativ gemessen (`mixqr` par.10.31,
    `selfregrounds` par.10.32 in `PREREG_entity_value_target.md`); hier aendert sich nur die Form des Ziels, die
    Rundenmischung des Verlusts bleibt.
  - **Bau:** der von `a` / `b` plus eine Breite je Runde als Rezeptparameter (fuenf Werte).
  - **sigma_r AUSGEZAEHLT (2026-12-05, vor Bau und Lauf):** R1 bis R5 **20,39 / 19,63 / 18,02 / 14,93 / 9,38
    Punkte** (Mittel der zwei Seeds; Seed 1 20,38 / 19,63 / 18,01 / 14,92 / 9,39, Seed 2 20,39 / 19,63 / 18,03 /
    14,95 / 9,37). Grundmenge Tessa-Val-Satz, Zeilen mit Wertgewicht und endlichem M* (n = 57.147 / 67.540 /
    65.846 / 63.659 / 48.803), Netz g2-b25sN Epoche 2 (`models/alphazero_g2-b25sN_p_ep2.pth`), Sonde
    `tools/probes/margin_round_spread.py`, Artefakt `margin_round_spread_g2-b25_ep2_tessa.json`. Daraus die
    Glockenbreiten je Runde: `c` (0,1-fach) **2,04 / 1,96 / 1,80 / 1,49 / 0,94**, `d` (0,25-fach) **5,10 / 4,91 /
    4,51 / 3,73 / 2,35** Punkte. Die feste Stufe `b` (3,0) liegt damit zwischen `c` und `d`.
  - **Nebenbefund derselben Auszaehlung:** die unbedingte Streuung von M* ist in jeder Runde rund 20,8 Punkte
    (20,75 / 20,84 / 20,74 / 20,73 / 20,86); in R1 nimmt das Netz davon also fast nichts weg (20,39 gegen 20,75),
    in R5 mehr als die Haelfte. Die gelernte Streuung des Netzes selbst (Mittel der Standardabweichung seiner
    Verteilung) liegt bei 19,4 / 17,9 / 15,8 / 13,1 / 9,4 (Seed 1) und 18,9 / 18,0 / 16,0 / 13,2 / 9,5 (Seed 2),
    in R1 bis R4 also etwas UNTER sigma_r (zu schmal), in R5 gleich.
- **STAND 2026-12-05, g2-b47 GEBAUT (vor dem Lauf):** Verlust `engine/py/margin_dist.py` (`soft_form_target`,
  Parameter `form_sigma` in `margin_dist_decomposed_ce` und den drei Verlustfunktionen); ohne den Knopf laeuft der
  alte Rechenweg. Knoepfe `--margin-form-sigma` und `--margin-form-sigma-by-round` in `train.py` (schliessen sich
  aus, nur mit Margin-Kopf und Suchwert-Beimischung; stehen im Manifest, im Resume-Abdruck und im Checkpoint).
  Rezeptklassen `phase2_b47a` bis `phase2_b47d` = `phase2_w128` (g2-b38) plus Breite; Kette `-Arm b47a..b47d`,
  Versionen g2-b47asN bis g2-b47dsN. Tests `tools/tests/test_margin_form_soft.py` (17) [Test im Test-Review 2026-12-19 entfernt], damals gruen, volle Suite gruen
  (Bericht des Bau-Agenten: 989 Tests; vom Koordinator nachgefahren: die 49 Tests der drei betroffenen Dateien
  und die Zielverteilung von Hand an drei Zeilen).
  - **Bauform genau:** Glocke um die MITTE des Zielbereichs, ueber die Bereichskanten integriert, auf die Seite
    des Zielbereichs beschnitten, renormiert. Der Seiten-Term ist unveraendert. Training UND Validierungsverlust
    nutzen das weiche Ziel; der Brier haengt nicht daran.
  - **Zwei Eigenheiten der Bauform (gemeldet, nicht geaendert):** (1) die aeussersten Bereiche sind offen und
    sammeln den Schwanz der Glocke; liegt ein Ziel wenige Breiten vor dem Rand (Rest-Margin nahe -55 oder +55),
    traegt der Randbereich mehr Masse als der Zielbereich. Wie viele Zeilen das trifft, ist NICHT ausgezaehlt.
    (2) Der Bereich x = 0 zaehlt zur Verlustseite (`margin_side_positive`), bekommt also bei einer Niederlage
    Glockenmasse, bei einem Sieg nicht.
  - **Werkzeuge, die weiter das harte Form-Ziel rechnen:** `tools/checkpoint_val_eval.py` (sein Wertverlust;
    Brier unberuehrt), `tools/probes/entity_role_ablation_probe.py`; `tools/probes/round_block_probe.py` meldet
    ein Rezept mit dem Knopf als Problem. Die Form-Kennzahl der Auswertung (gelernte Streuung je Runde gegen
    g2-b38sN) kommt aus `tools/probes/margin_round_spread.py` auf Dumps (`net_std`).
  - **Nicht geprueft vor dem Lauf:** der Pfad mit `towers_phase` 2 auf echten Daten; das zeigt der erste Lauf.
- **Die Zahlen sind Sweep-Punkte, keine Arbeitspunkte:** je Arm zwei Stufen fuer eine Richtung. Breite bei g2-b47:
  eine Bereichsbreite und drei (der points-Kopf steht auf 0,75 Bereichsbreiten, `config.py:157`). Quoten bei g2-b48:
  ein Viertel und ein Sechzehntel des Bestands; 0 laesst der Knopf nicht zu (`train.py:1763`). mu bei g2-b49 wird
  beim Bau als Sweep festgelegt und hier eingetragen. Kein Wert ist gemessen.
- **VORBEFUND zu g2-b48, gegen die Hypothese (par.10.31 in `PREREG_entity_value_target.md`, Arm `mixqr`,
  gemeinsames Netz g1, 2 Seeds):** q je Runde 0,25/0,25/0,5/1/1 senkte den Anteil von R1+R2 am Wertverlust von
  38,4 auf 16,1 Prozent; Folge: R1 bis R3 signifikant SCHLECHTER (+0,0038 / +0,0031 / +0,0014 Brier gegen mixflat),
  nur R5 besser, Minimum frueher (Epoche 1), Kopf frueh ueberzuversichtlicher. Unterschied hier: keine Runde bekommt
  MEHR Zeilen (R3 bis R5 bleiben bei 0,25), der Turm ist abgeklemmt. Ob das den Befund dreht, ist offen; die
  Kalibrierungs-Steigung je Runde ist deshalb Pflicht-Kennzahl.
- **Datenlage zu g2-b49 `c` (geprueft 2026-12-05):** die Records tragen von der Suche nur den Skalar `root_q`
  (`engine/src/lib.rs:1488`, `engine/py/corpus_dataset.py:1659`); ein Feld mit der Margin-Verteilung der Wurzel
  habe ich per grep in `engine/src/` nicht gefunden (kein Abwesenheitsbeleg). `c` braucht also ein neues Record-Feld
  und wirkt erst auf einem Korpus, der NACH dem Bau erzeugt wurde (fruehestens g3). `a` und `b` sind auf dem
  Bestand rechenbar und der Vorlauf dazu. Ob das Feld vor der g3-Erzeugung gebaut wird, ist ein Nutzer-Entscheid.
- **BAUFORM des Record-Felds fuer `c` (Nutzer 2026-12-05: *"Ja bau es und notier den arm fuer g3."*; festgelegt
  VOR dem Bau):** die Suche fuehrt heute schon einen zweiten Blattwert bis zur Wurzel mit (`value_p`, Zeile
  `[value, value_p]`, `engine/src/net.rs:1205-1257`; Knotenfeld `win_p_leaf` / `win_p_sum`,
  `engine/src/net_mcts.rs:3596-3605`, Backprop `net_mcts.rs:5726`; Record-Feld `root_win_p`,
  `engine/src/self_play.rs:3996`). Das Form-Feld folgt genau diesem Weg mit ZWEI weiteren Blattwerten: `value_m1` =
  E[x] und `value_m2` = E[x^2] der Margin-Verteilung des Blatts (x = Endmargin in Punkten aus Sicht des Ziehenden,
  dieselbe Verteilung, die `value_p` liest). Zeile `[value, value_p, value_m1, value_m2]`; an der Wurzel das
  Besuchsmittel, im Record `root_margin_mean` und `root_margin_sq_mean`. Perspektive: E[x] wechselt das Vorzeichen,
  E[x^2] nicht. Reine Buchhaltung: keine Zugwahl, kein Policy-Ziel; ein Netz OHNE die zwei Ausgaenge (jedes
  Bestandsnetz) behaelt Suche und Records bitgleich, die Felder fehlen dann.
  - **Warum zwei Momente statt der ganzen Verteilung (Abwaegung des Koordinators):** die ganze Verteilung braeuchte
    je Blatt K Werte im Auswertungs-Cache, eine Verschiebung je Blatt um die verbuchte Margin und einen eigenen
    Pfad fuer Endknoten; die Momente gehen den vorhandenen Weg von `value_p` ohne neue Bauform. Verloren gehen
    Schiefe und Mehrgipfligkeit. Das Ziel in g3 ist dann eine Glocke mit Mittel und Streuung AUS DER SUCHE, auf
    die Bereiche gelegt wie bei g2-b47 und auf die Seite beschnitten; damit ist `c` von Haus aus die Kombination
    mit dem weichen Ziel.
  - **Zwei Teile:** (1) Rust (Leser, Suche, Records, native Inferenz), jetzt; (2) Python (Export der zwei Ausgaenge,
    Cache-Feld im Korpus-Leser) und der Wheel-Einbau erst NACH der laufenden Phase-2-Reihe, weil sie `train.py`,
    `engine/py/` und das Wheel bei jedem Schritt neu laedt. Danach Anker-Invarianz. Die Paritaets-Fixture
    bleibt unberuehrt: die zwei Felder stehen wie `root_win_p` in `NET_PARITY_EXCLUDED_FIELDS`
    (`engine/src/self_play.rs`), der Hash laeuft nicht ueber sie.
  - **STAND 2026-12-05, Teil 1 (Rust) GEBAUT:** Leser `net.rs` (`CoreOutputs::value_moments`,
    `interleave_value_p_moments`, `value_moments_of`; die zwei Ausgaenge nur als Paar und nur mit `value_p`, sonst
    Ladefehler), ORT-Pfad `net_ort.rs`, Suche `net_mcts.rs` (`margin_leaf`, `margin_m1_sum`, `margin_m2_sum`,
    `margin_n`, `take_last_root_margin`), Records `self_play.rs` (`set_root_margin_fields`), native Inferenz
    `entity_infer.rs` (`margin_moments`, Schalter ist der Ausgangsname im ONNX). Das Wurzelmittel teilt durch die
    Besuche MIT Beitrag (`margin_n`), nicht durch alle: Rundenuebergang, DFS-Blatt und Runde-5-Loeser tragen nichts
    bei; ist der Zaehler 0, fehlen die Felder. Wheel neu gebaut und installiert; Anker-Drift GRUEN
    (1.763 Schritte, `anchor_drift_live_wheel_20261205_margin_moments.json`; Konservierung nicht gefahren).
  - **STAND 2026-12-05, Teil 2 (Export) GEBAUT und Ende zu Ende geprueft:** Schalter `--margin-moments` (Default
    aus) in `export_onnx.py`, `tools/export_towers_onnx.py`, `tools/export_actor_critic_onnx.py`; Rechnung in
    `engine/py/neural_net.py` `_margin_value` (dieselben p_k und x_k wie `value_p`, bei A1 die Blatt-Logits).
    Ohne Schalter ist der Export bitgleich: SHA256 von drei Exporten vor und nach dem Bau gleich
    (`data/probe_margin_moments/export_check/`), zwei davon gleich den liegenden `models/*_leafeu.onnx`.
    Paritaet `towers_parity.py --moments` auf g2-b35s1 Phase 2 Epoche 1 bestanden (n = 120 Zustaende, Momente
    relativ bis 3,3e-5). Probe `tools/probes/margin_moments_record_probe.py` (4 Partien, 50 Sims, native Inferenz,
    Artefakt `margin_moments_record_probe.json`): von 828 Schritten tragen 593 `root_q`, dieselben 593 beide neuen
    Felder; Varianz in keinem Schritt negativ; Korrelation `root_margin_mean` gegen `root_win_p - 0,5` 0,979;
    Gegenprobe mit einem Export ohne Schalter: 0 von 832 Schritten tragen die Felder. NICHT gefahren: ein
    Self-Play ueber tract (dort nur Paritaet und Laden). NICHT gebaut: das Cache-Feld im Korpus-Leser
    (`engine/py/corpus_dataset.py`); es gehoert zum Bau des g3-Arms.
  - **Bedingung fuer g3:** das ERZEUGER-Netz der g3-Partien muss mit den zwei Ausgaengen exportiert sein, sonst
    traegt der Korpus das Feld nicht (`PREREG_entity_g3_window.md` par.6).
- **Zeilen OHNE Suchwert (geprueft 2026-12-05):** die Beimischung des Suchwerts in die Seite greift nur, wo der
  Record ein `root_q` traegt; sonst ist lambda 1,0, das Seiten-Ziel also der reine Ausgang
  (`engine/py/corpus_dataset.py:2512-2514`). Auf dem Tessa-Val-Satz tragen 67,8 Prozent der 302.995 Wert-Zeilen
  ein `root_q` (`val_cache.root_q_frac` in `towers_val_eval_g2-b38s2.json`); rund ein Drittel der Zeilen hat damit
  ein hartes Ziel in Seite UND Form. Welche Zeilen das sind (Tiling, Einzelzuege), ist NICHT ausgezaehlt, und der
  Anteil im Trainingsfenster ebenso wenig.
- **Kombinierbarkeit (Herleitung):** weiches Ziel und Form-Ziel sind beides Zielverteilungen ueber dieselben
  Bereiche; ihre Mischung ist wieder eine Verteilung, der Verlust bleibt eine Kreuzentropie. Der Bau von g2-b47
  (Verlust gegen eine Verteilung) ist die Voraussetzung fuer g2-b49; die Kombination ist ein Rezept-Schalter, kein
  eigener Bau. Registriert ist sie NICHT als Arm; sie folgt nur, wenn beide Einzelarme gelesen sind.
- **Entscheidungsmetrik (vor dem Lauf):** wie par.5c: (1) Brier R3-R5 auf dem Tessa-Val-Satz am besten Stand,
  gepaart gegen g2-b35sN `_p2row`, "besser" / "schlechter" nach par.6 Punkt 2; (2) Verfall = Brier Epoche 8 minus
  bester Stand; (3) gegen g2-b25sN Epoche 2. Zusaetzlich berichtet: Brier R1 und R2, Kalibrierungs-Steigung je
  Runde, Epoche des Minimums. Ein Arm traegt nur, wenn R1 und R2 dabei in keinem der beiden Seeds signifikant
  schlechter werden (die Suche liest den Wert auch in Runde 1 und 2). Bei g2-b47 und g2-b49 aendert sich die FORM,
  der Brier misst die SEITE: dort wird zusaetzlich eine Form-Kennzahl berichtet (E[u]-Metrik bzw. U-Brier aus
  `checkpoint_val_eval.py --margin-fields`; ob die Tuerme-Auswertung sie liefert, ist UNGEPRUEFT, sonst ergaenzen).
- **Arena:** wie par.5c, eigene Kennung.
- **Reihenfolge (Koordinator):** g2-b48 zuerst (kein Bau, sobald die Breiten-Arme durch sind), dann g2-b47 (kleiner
  Bau), g2-b49 `a` / `b` nach g2-b47. Neben den Armen aus par.5c, nicht statt ihrer.
- **Kennungen:** g2-b47 bis g2-b50 waren am 2026-12-05 frei (`git grep` ueber `evaluations/`, `docs/`, `models/`,
  `tools/`).

- **ERGEBNIS g2-b48 (registriert 2026-12-05): die Hypothese traegt NICHT; Runden 1 und 2 duenner macht R1 und R2
  am besten Stand schlechter und den Verfall in R3 bis R5 nicht kleiner.** Vier Laeufe (Stufen `a` / `b`, Seeds
  1 / 2), Breite 512 warm, Basis-Epoche 8; Quoten im Manifest bestaetigt (`models/manifest_train_g2-b48*`).
  Grundmenge ueberall der Tessa-Val-Satz (150 Dateien, 302.995 Wert-Zeilen; R1 57.147, R2 67.540, R3 65.846,
  R4 63.659, R5 48.803), Einheit Brier je Zeile, gepaart Bezug g2-b35sN `_p2row` minus Arm an DERSELBEN Epoche
  (positiv = Arm besser), `*` = CI des Datei-Bootstraps (1000 Ziehungen) ohne 0. Artefakte
  `towers_b48_pairs_s{1,2}_ep{1,2,8}.json`, Kette `tools/chains/entity_g2_b48_readout.ps1`.

  | Seed | Epoche | Stufe | R1 | R2 | R3 | R4 | R5 |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | 1 | 1 | `a` | -0,0056* | -0,0026* | -0,0006 | -0,0001 | +0,0011 |
  | 1 | 1 | `b` | -0,0089* | -0,0065* | -0,0011 | -0,0003 | +0,0012 |
  | 1 | 2 | `a` | -0,0002 | +0,0008 | -0,0014 | +0,0004 | +0,0023* |
  | 1 | 2 | `b` | -0,0039* | -0,0029* | -0,0020 | +0,0002 | +0,0023* |
  | 1 | 8 | `a` | +0,0013 | +0,0066* | -0,0030 | -0,0022 | -0,0024 |
  | 1 | 8 | `b` | -0,0001 | +0,0050* | -0,0036 | -0,0042* | -0,0034 |
  | 2 | 1 | `a` | -0,0038* | -0,0012 | +0,0005 | +0,0011 | +0,0007 |
  | 2 | 1 | `b` | -0,0042* | -0,0030* | +0,0001 | +0,0012 | +0,0007 |
  | 2 | 2 | `a` | -0,0025* | -0,0002 | +0,0003 | -0,0008 | -0,0002 |
  | 2 | 2 | `b` | -0,0111* | -0,0062* | -0,0022 | -0,0008 | -0,0002 |
  | 2 | 8 | `a` | +0,0008 | +0,0056* | -0,0050* | -0,0050* | -0,0017 |
  | 2 | 8 | `b` | -0,0016 | +0,0036* | -0,0071* | -0,0058* | -0,0024 |

  - **(1) Bester Stand R3-R5:** das Minimum liegt in R3 bis R5 bei Bezug und beiden Stufen in beiden Seeds an
    Epoche 1 (`towers_val_eval_g2-b48{a,b}s{1,2}.json`), der Vergleich an Epoche 1 ist also bester Stand gegen
    besten Stand: keine Runde signifikant, weder "besser" noch "schlechter".
  - **(2) Verfall R3 / R4 / R5 (Epoche 8 minus Minimum):** Bezug 0,0183 / 0,0191 / 0,0129 (Seed 1) und 0,0182 /
    0,0216 / 0,0147 (Seed 2); `a` 0,0208 / 0,0212 / 0,0164 und 0,0237 / 0,0278 / 0,0171; `b` 0,0208 / 0,0230 /
    0,0175 und 0,0254 / 0,0286 / 0,0178. In allen zwoelf Zellen groesser als der Bezug. An Epoche 8 gepaart: Seed 2
    in R3 und R4 bei beiden Stufen signifikant schlechter, Seed 1 nur `b` in R4; die Regel "schlechter" (beide
    Seeds, 2 von 3 Runden) ist damit NICHT erfuellt, "besser" nirgends.
  - **(3) Gegen g2-b25sN Epoche 2:** alle Punktdifferenzen R3-R5 am besten Stand negativ (ungepaart, aus den
    Einzelartefakten): `a` -0,0037 / -0,0044 / -0,0060 (Seed 1), -0,0014 / -0,0016 / -0,0041 (Seed 2); `b`
    als Summe Bezug plus Paar-Differenz (Herleitung, nicht eigens gerechnet) etwa -0,0042 / -0,0046 / -0,0059 und
    -0,0018 / -0,0015 / -0,0041.
  - **R1 und R2 (Trag-Bedingung):** am besten Stand ist R1 in beiden Seeds bei beiden Stufen signifikant
    schlechter, R2 bei `b` in beiden Seeds und bei `a` in Seed 1. Die Bedingung "R1 und R2 in keinem Seed
    signifikant schlechter" ist VERLETZT. Bis Epoche 8 holt R1 auf (kein Unterschied) und R2 ist dann besser
    (+0,0036 bis +0,0066, alle vier signifikant), weil die duennen Runden spaeter verfallen: Minimum R1 an
    Epoche 6 bis 8, R2 an Epoche 1 oder 2, Verfall R2 0,0032 bis 0,0056 gegen 0,0137 / 0,0122 beim Bezug.
  - **Kalibrierungs-Steigung je Runde (Pflicht-Kennzahl):** OLS Ausgang auf P(Sieg), 1 = kalibriert, unter 1 =
    zu scharf; Sonde `tools/probes/win_prob_calibration_slope.py` auf den Dumps derselben 18 Checkpoints, Artefakt
    `towers_b48_calibration_slope.json` (Brier der Sonde gleich dem des Auswertungswerkzeugs, geprueft an
    g2-b48bs2 Epoche 8). Epoche 1, R1 / R2 / R3 / R4 / R5: Bezug 0,870 / 0,855 / 0,870 / 0,943 / 1,029 (Seed 1),
    0,862 / 0,857 / 0,871 / 0,932 / 1,031 (Seed 2); `a` 0,685 / 0,830 / 0,872 / 0,933 / 1,025 und 0,771 / 0,854 /
    0,889 / 0,936 / 1,026; `b` 0,539 / 0,742 / 0,865 / 0,934 / 1,026 und 0,668 / 0,793 / 0,880 / 0,934 / 1,025.
    Je duenner, desto SCHAERFER ist R1 an Epoche 1 (gepaart -0,185* / -0,091* bei `a`, -0,331* / -0,193* bei
    `b`); R3 bis R5 unveraendert. An Epoche 8 kehrt es sich um: R1 0,877 / 0,889 (`a`) und 1,097 / 1,058 (`b`)
    gegen 0,679 / 0,725 beim Bezug, dafuer R3 bis R5 um 0,015 bis 0,042 schaerfer als der Bezug (10 von 12 Zellen
    signifikant).
  - **Train/Val-Luecke (40 Val- gegen 40 Trainingsdateien, Verfahren `PREREG_entity_g2_lambda_sweep.md` par.5,
    Artefakte `train_val_brier_towers_g2-b48{a,b}s{1,2}_{val,train}.json`), Epoche 8:** alle Runden 0,0483 /
    0,0483 (Bezug), 0,0475 / 0,0464 (`a`), 0,0439 / 0,0456 (`b`). Der kleine Rueckgang kommt aus R1 (Luecke dort
    0,0069 / 0,0033 beim Bezug, -0,0011 bis -0,0025 bei den Stufen); in R3 bleibt sie gleich (0,0885 / 0,0856
    gegen 0,0929 / 0,0894 und 0,0866 / 0,0941), in R5 WAECHST sie (0,0189 / 0,0258 gegen 0,0327 / 0,0334 und
    0,0302 / 0,0326).
  - **Lesart (Herleitung):** die fruehen Runden ziehen den Turm nicht zum Auswendiglernen der spaeten; nimmt man
    ihre Zeilen weg, lernt er R3 bis R5 eher SCHNELLER auswendig (groesserer Verfall, groessere Luecke in R5,
    schaerfere Steigung). Das deckt sich mit dem Vorbefund `mixqr`. Die Zeilen aus R1 und R2 wirken auf dem
    abgeklemmten Turm eher als Bremse denn als Last.
  - **Folge (Koordinator):** g2-b48 wird NICHT auf Breite 128 wiederholt und bekommt keine Arena; beide Stufen
    zeigen in dieselbe Richtung, die staerkere staerker. Die Quote je Runde bleibt gleichmaessig 0,25.
  - **Laufzeit:** siehe `docs/measured_runtimes.md` (Training 2.049,9 bis 2.085,1 s je Lauf, Auswertung 574 s).

- **ERGEBNIS g2-b47 (registriert 2026-12-06): das weiche Form-Ziel traegt NICHT nach der Entscheidungsmetrik; am
  besten Stand ist keine Stufe besser als der Bezug, der Turm erreicht sein Minimum nur frueher.** Acht Laeufe
  (Stufen `a` bis `d`, Seeds 1 / 2), Breite 128 kalt, Basis-Epoche 8; Knoepfe im Manifest bestaetigt
  (`margin_form_sigma` 1,0 / 3,0; `margin_form_sigma_by_round` 2,04 / 1,96 / 1,80 / 1,49 / 0,94 und 5,10 / 4,91 /
  4,51 / 3,73 / 2,35). Bezug ist g2-b38sN (dasselbe Rezept ohne den Knopf), nicht g2-b35sN `_p2row` wie im Text
  der Metrik oben: die Folgearme laufen nach dem Nutzer-Entscheid vom 2026-12-05 auf Breite 128 kalt. Grundmenge
  der Tessa-Val-Satz (150 Dateien, 302.995 Wert-Zeilen), Einheit Brier je Zeile, gepaart Bezug minus Arm (positiv =
  Arm besser), `*` = CI des Datei-Bootstraps (1000 Ziehungen) ohne 0. Artefakte
  `towers_b47_pairs_s{1,2}_ep{1,2,8}.json`, `towers_val_eval_g2-b47{a..d}s{1,2}.json`,
  `towers_b47_best_state_pairs.json`, Kette `tools/chains/entity_g2_b47_readout.ps1`.

  | Seed | Epoche | Stufe | R1 | R2 | R3 | R4 | R5 |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | 1 | 1 | `a` | -0,0002 | +0,0001 | +0,0006 | +0,0008* | +0,0018* |
  | 1 | 1 | `b` | +0,0004 | +0,0009 | +0,0006 | +0,0010 | +0,0027* |
  | 1 | 1 | `c` | -0,0001 | +0,0004 | +0,0006 | +0,0007 | +0,0020* |
  | 1 | 1 | `d` | +0,0005 | +0,0010* | +0,0008 | +0,0012* | +0,0028* |
  | 1 | 2 | `a` | -0,0000 | +0,0002 | -0,0001 | -0,0009 | +0,0007 |
  | 1 | 2 | `b` | +0,0012* | +0,0007 | -0,0009 | -0,0014* | +0,0009 |
  | 1 | 2 | `c` | -0,0002 | +0,0003 | -0,0005 | -0,0010 | +0,0010 |
  | 1 | 2 | `d` | +0,0009* | +0,0008 | -0,0006 | -0,0012 | +0,0004 |
  | 1 | 8 | `a` | +0,0003 | -0,0004 | +0,0008 | -0,0017 | -0,0014 |
  | 1 | 8 | `b` | +0,0014 | +0,0019 | +0,0014 | -0,0004 | -0,0003 |
  | 1 | 8 | `c` | +0,0010 | +0,0008 | +0,0001 | -0,0012 | +0,0002 |
  | 1 | 8 | `d` | +0,0013 | +0,0024 | +0,0014 | -0,0008 | -0,0014 |
  | 2 | 1 | `a` | +0,0003 | -0,0003 | -0,0004 | +0,0002 | +0,0016* |
  | 2 | 1 | `b` | +0,0005 | +0,0003 | +0,0001 | +0,0012* | +0,0020* |
  | 2 | 1 | `c` | +0,0002 | -0,0000 | +0,0001 | +0,0007 | +0,0017* |
  | 2 | 1 | `d` | +0,0005 | +0,0004 | +0,0003 | +0,0010* | +0,0026* |
  | 2 | 2 | `a` | -0,0001 | -0,0006 | -0,0016* | -0,0004 | +0,0007 |
  | 2 | 2 | `b` | +0,0002 | -0,0002 | -0,0015* | -0,0003 | +0,0002 |
  | 2 | 2 | `c` | +0,0002 | +0,0001 | -0,0005 | -0,0000 | +0,0009 |
  | 2 | 2 | `d` | +0,0006 | -0,0003 | -0,0006 | -0,0001 | +0,0013* |
  | 2 | 8 | `a` | -0,0008 | -0,0006 | +0,0009 | +0,0016 | -0,0020 |
  | 2 | 8 | `b` | -0,0007 | +0,0017 | +0,0021 | -0,0008 | -0,0034* |
  | 2 | 8 | `c` | -0,0004 | -0,0002 | +0,0019 | +0,0007 | -0,0017 |
  | 2 | 8 | `d` | +0,0003 | +0,0033* | +0,0030* | -0,0004 | -0,0012 |

  - **(1) Bester Stand R3-R5:** das Minimum liegt beim Bezug in R3 an Epoche 1, in R4 an Epoche 2, in R5 an
    Epoche 3; bei allen acht Laeufen in R3 und R4 an Epoche 1, in R5 an Epoche 2. Bester Stand gegen besten Stand
    je Runde, gepaart (`towers_b47_best_state_pairs.json`: Arm Epoche 1 gegen Bezug Epoche 1 fuer R3, Arm Epoche 1
    gegen Bezug Epoche 2 fuer R4, Arm Epoche 2 gegen Bezug Epoche 3 fuer R5): in KEINER der 24 Zellen signifikant
    (R3 -0,0004 bis +0,0008, R4 -0,0001 bis +0,0009, R5 -0,0000 bis +0,0011). Weder "besser" noch "schlechter".
    Die signifikanten Vorteile der Tabelle an Epoche 1 (R5 in allen acht Laeufen, R4 bei `d` in beiden Seeds)
    sind ein Vorsprung in der ZEIT: an Epoche 2 sind sie weg, der Bezug holt sie mit einer Epoche Verzug ein.
  - **(2) Verfall R3 / R4 / R5 (Epoche 8 minus Minimum, Einheit 0,0001):** Bezug 110 / 111 / 58 (Seed 1) und 128 /
    90 / 54 (Seed 2); Stufen 102 bis 115 / 121 bis 132 / 65 bis 78 und 101 bis 115 / 73 bis 107 / 76 bis 87. In R5
    in allen acht Laeufen groesser als der Bezug, in R4 in Seed 1 groesser, in R3 gleich bis etwas kleiner. An
    Epoche 8 gepaart ohne Muster (2 von 24 Zellen R3-R5 signifikant, eine in jede Richtung). Nicht kleiner.
  - **(3) Gegen g2-b25sN Epoche 2:** NICHT eigens gerechnet. Der Bezug g2-b38 liegt am besten Stand unter g2-b25
    Epoche 2 (par.5b); die Stufen liegen innerhalb von 0,0011 am Bezug.
  - **R1 und R2 (Trag-Bedingung):** an Epoche 1 in keinem Lauf signifikant schlechter; `d` in Seed 1 in R2
    signifikant besser. Bedingung erfuellt.
  - **Kalibrierungs-Steigung je Runde** (`towers_b47_calibration_slope.json`, Sonde wie bei g2-b48; 1 =
    kalibriert, unter 1 = zu scharf), Epoche 1, R1 / R2 / R3 / R4 / R5: Bezug 0,809 / 0,847 / 0,899 / 0,949 /
    1,033 (Seed 1) und 0,848 / 0,855 / 0,901 / 0,947 / 1,041 (Seed 2); `d` 0,875* / 0,888* / 0,913* / 0,958* /
    1,031 und 0,883* / 0,884* / 0,916* / 0,958* / 1,038*; `b` 0,853* / 0,868* / 0,901 / 0,953 / 1,036* und 0,872 /
    0,870* / 0,901 / 0,954* / 1,041; `a` und `c` am Bezug (Abstand hoechstens 0,03, uneinheitlich). Die BREITEN
    Stufen sind in R1 bis R4 etwas weniger scharf, um 0,01 bis 0,07. An Epoche 8 bleibt davon ein Rest in R1 und
    R2 (`d` 0,779* / 0,725* gegen 0,701 / 0,666 in Seed 1; 0,803 / 0,727* gegen 0,787 / 0,664 in Seed 2); R3 bis R5
    verfallen wie beim Bezug (0,71 bis 0,75 in R3).
  - **Form-Kennzahl: gelernte Streuung je Runde** (`towers_b47_round_spread.json`, `net_std` in Punkten gegen den
    Fehler `sigma`): Epoche 1 beim Bezug 20,0 / 18,7 / 17,0 / 14,3 / 10,7 (Seed 1) gegen sigma 20,4 / 19,7 / 18,2 /
    15,4 / 10,4; Stufen innerhalb von 0,8 Punkten daran (`d` am breitesten: 20,7 / 19,3 / 17,3 / 14,4 / 10,4).
    An Epoche 8 schrumpft die Streuung bei Bezug UND Stufen gleich (R3 14,0 gegen sigma 19,0 beim Bezug; Stufen
    13,9 bis 14,8): das weiche Ziel haelt die Verteilung NICHT breit, der Kopf wird ueber die Epochen genauso zu
    schmal. Seed 2 gleich.
  - **Train/Val-Luecke, Epoche 8** (40 Val- gegen 40 Trainingsdateien, Artefakte
    `train_val_brier_towers_g2-b47{a..d}s{1,2}_{val,train}.json`): alle Runden 0,0291 / 0,0295 (Bezug), Stufen
    0,0252 bis 0,0281 und 0,0259 bis 0,0285; R3 0,0544 / 0,0595 gegen 0,0517 bis 0,0553 und 0,0532 bis 0,0567; in
    R5 groesser bei `b` und `d` (0,0091 / 0,0117 und 0,0107 / 0,0115 gegen 0,0051 / 0,0029). Praktisch unveraendert.
  - **Lesart (Herleitung):** das harte Ziel ist nicht die Ursache des Verfalls. Ein um 1 bis 5 Punkte verschmiertes
    Ziel gibt dem Turm einen schnelleren Start in den spaeten Runden und macht ihn in den fruehen eine Spur
    weniger scharf, aendert aber weder den besten Stand noch das Auswendiglernen danach. Die Breiten sind klein
    gegen die Streuung der Rest-Margin (9 bis 20 Punkte); ob ein viel breiteres Ziel anders wirkt, ist nicht
    gemessen.
  - **Folge (Koordinator):** keine Arena fuer g2-b47, keine weitere Stufe. Der Bau bleibt als Voraussetzung fuer
    g2-b49 liegen; Stufe `d` (0,25-fache Runden-Streuung) ist die einzige mit einem durchgehenden, wenn auch
    kleinen Effekt und waere der Wert, falls das weiche Ziel spaeter mit einem anderen Arm kombiniert wird.
  - **Laufzeit:** siehe `docs/measured_runtimes.md`.

## par.5e Parametrischer Wertkopf: g2-b51 (registriert 2026-12-05, VOR dem Bau)

Nutzer 2026-12-05: *"was haelts allgemein von der idee von zwei gekoppelten wahrscheinlichkeiten fuer den value
head: einer fuer die unsicherheit an sich (vorschau von 4 runden, und die ganzen zufallselemente) und der andere
fuer die restmargin. [...] ich bin nicht vollkommen ueberzeugt von den 111 ausgaengen, das ist wieder diskretisiert
und datenvernichtend."*; auf den Bauvorschlag des Koordinators hin: *"ja mach das."*

- **Stand (geprueft 2026-12-05):** der Wertkopf endet in einer linearen Schicht mit einem freien Logit je Bereich
  (111 Bereiche, `engine/py/entity_towers_net.py:188-193`, `config.py:174-175`); Siegwahrscheinlichkeit und
  Blattwert werden aus der Softmax dieser Logits gerechnet (`engine/py/neural_net.py` `_margin_value`). Das Ziel
  ist ganzzahlig und der Bereich einen Punkt breit: im ZIEL geht nur jenseits von -55 / +55 etwas verloren. Was
  fehlt, ist die Nachbarschaft: 111 unabhaengige Ausgaenge gegen einen harten Zielpunkt je Partie.
- **Anlass (gemessen, par.5d "sigma_r AUSGEZAEHLT"):** die Streuung der Endmargin um das Netz-Mittel faellt von
  20,39 Punkten in R1 auf 9,38 in R5, bei unbedingt rund 20,8. Der unerklaerte Varianzanteil (Herleitung:
  Quotient quadriert) ist damit 97 / 89 / 75 / 52 / 20 Prozent in R1 bis R5. Die Unsicherheit ist also vor allem
  EINE Zahl je Zustand, die mit der Runde faellt.
- **Hypothese:** ein Kopf, der nur Lage und Streuung der Rest-Margin ausgibt, kann keine partiespezifische Form
  auswendig lernen; Verfall und Train/Val-Luecke werden kleiner. Gegenrisiko: die wahre Verteilung ist schief
  oder mehrgipflig (vor allem R5), dann wird der beste Stand schlechter. Beides ist offen.
- **Bauform (ein Kopf, kein neuer):** die letzte Schicht des Wertkopfs gibt statt 111 Logits wenige Parameter aus;
  daraus werden die 111 Logits GERECHNET, als diskretisierte Logistik ueber die Bereichskanten:
  logit_k = log(F(k + 0,5) - F(k - 0,5)), F die logistische Verteilungsfunktion mit Lage mu und Skala s in
  Rest-Margin-Punkten, unterster und oberster Bereich offen (Schwanz zaehlt zum Randbereich), Differenz nach unten
  begrenzt gegen log(0). Alles dahinter bleibt, wie es ist: Verlust (zerlegte Kreuzentropie, `margin_dist.py`),
  Seiten-Beimischung, Stichprobe, Blattwert, Export, Suche (HERLEITUNG: der Ausgang `margin_logits` behaelt Form
  und Bedeutung; zu pruefen mit der Paritaet ueber tract, weil der Graph neue Operatoren traegt).
  - **Warum Logistik und nicht Gauss (Abwaegung des Koordinators):** geschlossene Verteilungsfunktion aus der
    Sigmoide (im Export sicher vorhanden), schwerere Schwaenze. Ungemessen, welche Familie besser passt.
  - **Start:** mu = 0, s so, dass die Streuung der unbedingten entspricht (20,8 Punkte, par.5d; Logistik:
    s = Streuung mal Wurzel 3 durch pi, also rund 11,5). Kein Sweep-Wert, nur der Startpunkt.
- **Stufen (je 2 Seeds; sonst wie g2-b38: Basis g2-b35sN_p1 Epoche 8, Wert-Fusion 128 kalt, nur S3 lernt,
  8 Epochen, hartes Form-Ziel):**

| Stufe | Parameter des Kopfs | Form |
|---|---|---|
| `a` | 2: Lage, Skala | symmetrische Logistik |
| `b` | 3: Lage, Skala links, Skala rechts | zweiteilige Logistik (eigene Skala je Seite des Gipfels, stetig am Gipfel), traegt Schiefe |

- **Abgrenzung:** kein zweiter Kopf fuer die Unsicherheit. Die Skala IST die Unsicherheit, und die
  Siegwahrscheinlichkeit folgt aus Lage und Skala; zwei getrennte Koepfe koennten sich widersprechen. Kein
  Regressionsverlust im engen Sinn: der Verlust bleibt die Kreuzentropie ueber die Bereiche.
- **Literaturpruefung (2026-12-05, Recherche-Agent, vom Koordinator NICHT an den Quellen nachgelesen; der Agent
  hat die Volltexte von Seitzer, Farebrother, Imani und Wu gelesen, die uebrigen nur als Abstract):**
  - **"Gelernte Streuung bremst das Mittel": gestuetzt.** Seitzer et al. 2022 (arxiv 2203.09168): der Gradient
    des Mittels ist der Fehler geteilt durch die vorhergesagte Varianz, Zustaende mit hoher Varianz werden faktisch
    unterabgetastet; Abhilfe dort beta-NLL (Verlust mit Varianz hoch beta gewichtet, Startwert 0,5). Gegenlesart
    (Kendall und Gal 2017, ueber Seitzer): bei echtem Rauschen ist das Herabgewichten erwuenscht.
  - **BERICHTIGUNG des Koordinators dazu:** die Kreuzentropie einer diskretisierten Logistik gegen einen
    harten Zielpunkt IST die (diskretisierte) Likelihood mit gelernter Streuung. g2-b51 erbt dieses Risiko also,
    anders als im Chat zunaechst dargestellt: in R1 und R2 (grosse Skala) bekommt die Lage weniger Gradient.
    Pflicht-Kennzahl deshalb: Brier und Steigung in R1 / R2 gegen g2-b38sN; ein beta-gewichteter Verlust ist als
    Abhilfe bekannt, hier NICHT als Stufe registriert.
  - **"Klassifikation schlaegt Regression": nur teilweise.** Es gewinnt das GEGLAETTETE Ziel, nicht die
    Klassifikation an sich. Farebrother et al. 2024 (arxiv 2403.03950): HL-Gauss schlaegt MSE, C51 und Two-Hot;
    empfohlen Glockenbreite 0,75 Bereichsbreiten; der Vorteil waechst mit dem Rauschen im Ziel. Imani und White
    2018 (arxiv 1806.04613): das harte Ein-Bereich-Ziel ist SCHLECHTER als der quadratische Fehler, die Glocke
    besser. Das harte Ziel unseres Kopfs ist damit die schwache Variante; g2-b47 Stufe `a` (1,0 Punkte) liegt
    nahe an der empfohlenen Breite.
  - **Vorbilder:** diskretisierte Logistik als Ausgang: Salimans et al. 2017 (PixelCNN++, nur Abstract gelesen).
    KataGo (Wu 2019, arxiv 1902.10565) nutzt KEINEN parametrischen Kopf, sondern eine freie Verteilung ueber rund
    842 Punktestaende mit zwei Verlusten (Dichte gegen den harten Endstand und quadratischer Fehler der
    kumulierten Verteilung) und leitet Mittel und Streuung als Hilfsgroessen daraus ab. Der Verlust auf der
    KUMULIERTEN Verteilung traegt dort die Nachbarschaft; als Arm hier nicht registriert.
- **Kombination mit dem weichen Ziel (g2-b47):** technisch frei, weil nur der Verlust-Eingang betroffen ist;
  NICHT als Arm registriert, erst wenn g2-b47 und g2-b51 einzeln gelesen sind.
- **Entscheidungsmetrik (vor dem Lauf):** wie par.5d: (1) Brier R3-R5 auf dem Tessa-Val-Satz am besten Stand,
  gepaart gegen g2-b38sN, "besser" / "schlechter" nach par.6 Punkt 2; (2) Verfall = Brier Epoche 8 minus bester
  Stand; (3) gegen g2-b25sN Epoche 2. Trag-Bedingung R1 / R2 wie par.5d. Zusaetzlich berichtet:
  Kalibrierungs-Steigung je Runde (`tools/probes/win_prob_calibration_slope.py`), Train/Val-Luecke, gelernte
  Streuung je Runde gegen sigma_r (`tools/probes/margin_round_spread.py`), und die Verteilungs-NLL je Runde
  (`margin_nll` im Dump von `checkpoint_val_eval.py`) gegen g2-b38sN als Mass dafuer, was die engere Form an
  Passung kostet.
- **Arena:** wie par.5c, eigene Kennung; nur wenn der Arm offline traegt. Die Rundenbloecke A1 lesen heute die
  111 Logits; ob und wie sie mit dem parametrischen Kopf zusammengehen, ist UNGEPRUEFT und vor einer Arena zu
  klaeren.
- **Bau:** Schalter fuer die Kopfform im Netz (Default = freie Logits, Bestand bitgleich, alte Checkpoints
  ladbar), im Checkpoint vermerkt; Rezeptklassen, Kettenarme `b51a` / `b51b`; Tests (Summe 1, Randbereiche,
  Gradient endlich bei sehr kleiner und sehr grosser Skala, Export-Paritaet). Erst NACH der laufenden
  g2-b47-Reihe, weil sie die Netz-Dateien bei jedem Schritt neu laedt.
- **Kennung:** g2-b51 war am 2026-12-05 frei (`git grep` ueber `evaluations/`, `docs/`, `models/`, `tools/`;
  `g1-b51` ist eine andere Generation).
- **AENDERUNG vor dem ersten Lauf (Nutzer 2026-12-06: *"Zieh g2-b51 vor, dann b52"*; *"Lass g2 b42b noch laufen,
  dann koennen wir die Stufe festlegen"*).** Anlass: g2-b42a (Lernrate 1,5e-05) verfaellt nicht mehr, der beste
  Stand liegt in Epoche 6 / 7 statt 2 (Erstblick, par.5c); und die W4-Arena zeigt, dass ein Brier-Abstand von 0,001
  bis 0,002 nichts ueber das Spiel sagt (`PREREG_entity_value_metric_validation.md` par.8.4). Nutzer dazu: *"Bin
  noch immer kein Fan der harten Ziele und der diskreten 111 ausgaenge"*.
  - **Reihenfolge:** nach g2-b42 kommt g2-b51, dann g2-b52; g2-b44, g2-b45, g2-b46 und g2-b49 danach.
  - **Lernrate:** g2-b51 laeuft NICHT mit 5e-05, sondern mit der Stufe aus g2-b42 (1,5e-05 oder 5e-06). Die Stufe
    legt der Nutzer fest, sobald g2-b42b gelesen ist; sie wird hier VOR dem Lauf eingetragen. Vorschlag des
    Koordinators, vor dem Lesen von g2-b42b festgehalten: die Stufe mit dem niedrigeren Brier R3-R5 an Epoche 8 im
    Mittel der zwei Seeds; liegen beide naeher als 0,0005 beieinander, Stufe `a`.
  - **Bezug:** gepaart gegen g2-b42 derselben Stufe und desselben Seeds am besten Stand, zusaetzlich gegen g2-b38sN
    Epoche 2; sonst die Entscheidungsmetrik oben.
  - **Arena (Festlegung des Koordinators, Abweichung von "nur wenn der Arm offline traegt"):** g2-b51 und g2-b52
    bekommen je eine Wert-Tausch-Arena gegen g2-b42 derselben Stufe am jeweils besten Stand (Bauform
    `PREREG_entity_value_metric_validation.md` par.2: feste 200 Paare je Seed, @400, Blatt eu ohne A1), AUCH wenn
    der Brier weder "besser" noch "schlechter" sagt. Grund: par.8.4. Nur ein Arm, der nach Brier in beiden Seeds
    "schlechter" ist, bekommt keine. Inferenz NATIV: die Arena von g2-b51 wartet auf die native Inferenz des
    parametrischen Kopfs und laeuft nicht mit tract (Nutzer 2026-12-06: *"Arena fuer b51 braucht nicht laufen auf
    tract. Das kostet nur unnoetig zeit"*).
    Gelesen wird die gepoolte Margin auf Block-Ebene UND die Einigkeit der Seeds; ein gepooltes Verdikt bei
    uneinigen Seeds gilt als nicht entschieden.
- **Arena fuer g2-b42 (Nutzer 2026-12-06: *"Ja gehoert in die Arena. Frage ist nur ob b42a oder b42b."*).**
  Wert-Tausch-Arena der gewaehlten Stufe am besten Stand gegen g2-b38sN Epoche 2, beide Seeds, Bauform wie oben.
  Die Stufe wird festgelegt, sobald g2-b42b gelesen ist. Frage der Arena: spielt ein Turm mit gleichem Brier, aber
  ohne Verfall, anders als die Grundform?
- **ERGEBNIS Arena g2-b42a (registriert 2026-12-06, Tag w5): VERLOREN gegen die Grundform, Seeds einig im
  Vorzeichen.** A = g2-b38sN Epoche 2, B = g2-b42asN am besten Stand (Seed 1 Epoche 6, Seed 2 Epoche 7); je Seed
  200 Paare = 400 Partien, 40 Bloecke, @400, Blatt eu ohne A1, NATIV, `--board-calls sequential`, Spec
  `models/g2-b28sN.spec.json`. Wert-Tausch-Pruefung und Paritaet je Seed bestanden. Artefakte
  `evaluations/artifacts/value_swap_w5_s{1,2}_*.json`. Laufzeit 5.233,3 und 4.922,3 s Wanduhr (13,1 und 12,3 s je
  Partie, 14 Threads, `cpu_s` 23.612 und 22.158), GEBREMST (GPU-Training g2-b51a daneben, dazu drei Commits).
  - **Brier der beiden Seiten (R3-R5, Tessa-Val-Satz, n = 178.308 Zeilen, zeilengewichtet,
    `towers_val_eval_g2-b{38,42a}s{1,2}.json`):** A 0,1666 / 0,1665, B 0,1667 / 0,1676. Abstand 0,0001 und 0,0011.
  - **Margin B minus A, Punkte je Partie, aus den Blockmitteln (`per_pair_scores`):**

    | | Bloecke | Margin | SE | z | Siege A : B | eigene Punkte A / B |
    | --- | --- | --- | --- | --- | --- | --- |
    | Seed 1 | 40 | -1,93 | 1,01 | -1,91 | 218 : 182 | 52,88 / 50,95 |
    | Seed 2 | 40 | -3,85 | 0,99 | -3,89 | 233 : 167 | 53,51 / 49,65 |
    | gepoolt | 80 | **-2,89** | 0,71 | -4,06 | 451 : 349 | |

  - **Lesung:** die kleine Lernrate nimmt den Verfall weg, der Turm spielt am besten Stand aber schwaecher als die
    Grundform an Epoche 2, bei praktisch gleichem Brier. Der fehlende Verfall ist damit kein Staerke-Beleg. Fuer
    `PREREG_entity_value_metric_validation.md` ist das ein weiteres Paar, bei dem ein Brier-Abstand um 0,001 die
    Margin nicht vorhersagt (dort par.8.4, W4).
  - **Je Runde** (Rundensaldo B minus A, Punkte je Brett, z ueber 40 Bloecke; `_rounds.json`), Seed 1; Seed 2:
    R1 +0,06 (z +0,5); -0,44 (z -4,1). R2 +0,06 (z +0,2); -1,10 (z -2,8). R3 -0,83 (z -1,9); -1,28 (z -3,5).
    R4 -0,34 (z -0,6); -0,23 (z -0,5). R5 -0,15 (z -0,3); +0,02 (z +0,0). Summe -1,20 (z -1,4); -3,04 (z -3,7).
    Beschreibend; in beiden Seeds gleich ist nur das Vorzeichen in R3.
  - **Die sechs Standard-Kennzahlen (Seed 1; Seed 2), B minus A, wo nicht anders gesagt:**
    - Reihen: vollgemachte Musterreihen -0,42 (z -3,5); -0,32 (z -2,7). Drafting-Zuege in Reihe 1-3 -0,53
      (z -6,6); -0,37 (z -2,8), in Reihe 4-6 -0,11 (z -0,8); -0,23 (z -1,6), direkt auf die Strafleiste -0,20
      (z -2,5); +0,12 (z +1,2). Gelegte Steine im Tiling -0,37 (z -2,8); -0,27 (z -2,9).
    - Spalten (`_columns.json`, n = 400 Bretter je Seite, A / B): volle Spalten 0,83 / 0,76; 0,90 / 0,75. Groesste
      Spaltenhoehe 5,57 / 5,55; 5,62 / 5,49. Spalten mit mindestens 4 Steinen 2,31 / 2,29; 2,35 / 2,29, mit
      mindestens 3 Steinen 3,39 / 3,30; 3,33 / 3,26.
    - Strafleiste: Strafpunkte je Partie A / B 10,21 / 9,24; 10,06 / 10,06. Steine B minus A -0,96 (z -2,6); 0,00
      (z 0,0). Rundenstrafe -1,02 Punkte (z -2,2); +0,29 (z +0,7). B verliert also NICHT ueber die Strafleiste.
    - Wertungsplatten (`_plate_points.json`): Endwertung A / B 7,32 / 6,59; 7,29 / 6,47 (gepaart A minus B +0,73,
      KI +0,03 bis +1,42; +0,82, KI +0,05 bis +1,58). Je Kriterium A minus B ist in keinem Kriterium in BEIDEN
      Seeds nachweisbar; einzeln: Horizontale Reihen Seed 1 (+0,24, KI +0,01 bis +0,46, 70 Paare), Diagonale Reihen
      (+0,54, KI +0,10 bis +0,98, 84 Paare) und Aeussere Felder (+0,38, KI +0,08 bis +0,69, 89 Paare) Seed 2.
      Vertikale Reihen +0,98 (KI -0,09 bis +2,04); +1,09 (KI -0,18 bis +2,36), 61 Paare, nicht nachweisbar.
    - Eigene Punkte: Tabelle oben. Tiling-Punkte B minus A -2,56 (z -3,1); -1,88 (z -2,3), davon vertikal -0,65
      (z -1,2); -0,94 (z -1,6). Spezial-Punkte -0,39 (z -1,8); -0,89 (z -4,2).
    - Margin: Tabelle oben.
  - **Nicht gemessen:** g2-b42a an einer frueheren Epoche (2 bis 4), g2-b42b, und die Stufe `a` in Verbindung mit
    einem anderen Ziel (g2-b51, g2-b52); das Ergebnis gilt fuer den besten Stand dieses einen Arms.
- **Stufe der Lernrate: `a` (1,5e-05), angewandt nach der vorab festgehaltenen Regel (2026-12-06, VOR dem Lauf von
  g2-b51).** Brier R3-R5 an Epoche 8 (Mittel der Rundenwerte, Tessa-Val-Satz, `towers_val_eval_g2-b42{a,b}s{1,2}.json`,
  ungepaart): g2-b42a 0,1619 / 0,1624 (Mittel 0,1622), g2-b42b 0,1631 / 0,1636 (Mittel 0,1634). Abstand 0,0012, ueber
  der Schwelle 0,0005: Stufe `a`. g2-b42b faellt bis Epoche 8 noch in jedem Schritt und ist in 8 Epochen nicht
  angekommen; g2-b42a ist ab Epoche 4 flach (bester Stand Epoche 6 / 7: 0,1614 / 0,1621). Vom Nutzer
  bestaetigt (2026-12-06, nach dem Start von g2-b51a: *"Stufe a passt"*); sie gilt damit fuer g2-b51 und g2-b52.
- **Bau der Arme (2026-12-06):** Kette `tools/chains/entity_g2_value_arms.ps1` mit `-LrStage a|b` (Pflicht fuer
  `b51a`, `b51b`, `b52`; die Lernrate kommt aus `models/entity_g2_b42.recipe.json` und geht als `--lr` an
  `train.py`), neuer Arm `b52` mit Rezept `models/entity_g2_b52.recipe.json` (Klasse = Kopie von `phase2_b47d`),
  Schalter `-DryRun`. Der Knopf fuer g2-b44 ist gebaut (`--towers-value-base-lr-scale`, eigene Adam-Gruppe fuer
  die Basis; Rezeptklassen `phase2_b44a/b` ersetzt). Tests `tools/tests/test_towers_value_arms.py` 46 gruen.
  **g2-b44 laeuft mit Stufe `a` (Nutzer-Entscheid 2026-12-06, VOR dem Lauf):** auf die Frage, ob der Wert-Turm in
  g2-b44 statt 5e-05 ebenfalls die Stufe aus g2-b42 bekommt, *"ja"*. Wert-Turm 1,5e-05, Basis 0,1 mal (`a`) bzw.
  0,01 mal (`b`) davon, also 1,5e-06 bzw. 1,5e-07. PLAN: die Kette wuerde `-LrStage` dafuer auch bei b44a/b44b
  zulassen; der Umbau wartet, bis die laufende Kette (g2-b51) die Datei nicht mehr neu liest.
  UNGEPRUEFT: ein echter Trainingsstart mit zwei Gruppen.
- **g2-b52, weiches Form-Ziel MIT kleiner Lernrate (registriert 2026-12-06, VOR dem Bau).** Nutzer: *"b47 alleine
  traegt nicht. Ob es mit der verringerten lernrate zusammen besser in der arena ist wissen wir nicht."*
  - **Bauform:** wie g2-b47 Stufe `d` (Glockenbreite 0,25-fache Runden-Streuung; die einzige Stufe mit
    durchgehendem Vorzeichen, par.5d Folge), freie 111 Logits, Wert-Fusion 128 kalt, Basis g2-b35sN_p1 Epoche 8,
    8 Epochen, je 2 Seeds; einzige Aenderung gegen g2-b47d ist die Lernrate der Phase 2 (Stufe aus g2-b42).
  - **Bezug, Metrik, Arena:** wie g2-b51 oben (gepaart gegen g2-b42 derselben Stufe; Arena auch ohne
    Brier-Vorsprung).
  - **Bau:** Rezeptklasse und Kettenarm; kein neuer Code erwartet (UNGEPRUEFT, beide Knoepfe liegen einzeln vor).
    Erst wenn die laufende Kette g2-b42 die Kettendatei nicht mehr liest.
  - **Nicht registriert:** die Kombination parametrischer Kopf plus weiches Ziel; erst nach g2-b51 und g2-b52.
  - **Kennung:** g2-b52 war am 2026-12-06 frei (`git grep` ueber `evaluations/`, `docs/`, `models/`, `tools/`).

## par.6 Gestrichen: zwei ganze Netze (g2-b32, g2-b33, g2-b34)

Der Absatz steht als Beleg. Weiter gueltig sind daraus nur die Definitionen "besser" und "schlechter" je Turm
(Stufe 1), auf die par.4 verweist ("Definitionen im Absatz der Tuerme" meint diesen Abschnitt).

**GESTRICHEN (Nutzer 2026-12-04: *"Ja, streichen"*): g2-b32, g2-b33 und g2-b34 werden nicht gebaut und nicht gefahren. Der Koordinator hatte den Auftrag als "zwei ganze Netze" gelesen; gemeint war der Bau mit geteilter Basis, also g2-b35. Die Kennungen bleiben vergeben. Der Absatz unten steht nur noch als Beleg; die Definitionen "besser" und "schlechter" je Turm darin gelten fuer g2-b35 weiter.**

**Zwei eigens trainierte Tuerme: g2-b32 (Akteur), g2-b33 (Kritiker), g2-b34 (beide zusammen) (Nutzer 2026-12-04:
*"registriere einen eigenen arm fuer zwei eigens trainierte tuerme. spielt dann vermutlich mit b31 zusammen. und wir
haben mehr moeglichkeiten policy und value getrennt voneinander zu optimieren. waere meiner einschaetzung nach der
saubere weg"*; registriert VOR dem Bau und VOR jedem Lauf):**
- **Anlass:** Policy und Wert wollen verschiedene Trainingslaengen (Policy-Minimum in allen 10 Sweep-Laeufen Epoche 7,
  Wert-Minimum Epoche 1 bis 2), und kein Knopf am gemeinsamen Netz hat das aufgeloest (lambda-Sweep, g2-b10/g2-b26).
  g2-b30 setzt zwei gemeinsam trainierte Netze zusammen und ist deshalb nur eine untere Schranke (Lesegrenze dort).
- **Vorbefund, der dagegen spricht (gelesen im Sitzungsgedaechtnis, Eintrag vom 2026-07-15; die dort genannte Quelle
  `evaluations/stage2_investigation.md` liegt nicht mehr im Baum, die Zahlen sind also NICHT an der Primaerquelle
  geprueft):** auf dem damaligen flachen Netz (Kaltstart,
  tanh-Wert, MC-Ziel) war ein Rumpf, der nur den Wertverlust sah, SCHLECHTER als der gemeinsam trainierte (Val-R2
  0,19 gegen 0,27-0,34). Andere Architektur, anderes Ziel, Kaltstart; uebertragbar ist das nicht, aber es ist der
  Grund, warum der Kritiker hier zuerst offline gegen sein gemeinsam trainiertes Gegenstueck antreten muss.
- **Tuerme (Festlegungen des Koordinators, vom Nutzer zu bestaetigen):** beide in voller Breite des Entity-Netzes,
  beide mit Warmstart von g1-b58 wie g2-b25 (kein Kaltstart), Fenster, Cache, lr und 8 Epochen wie g2-b25.
  "Eigens trainiert" heisst: der Rumpf sieht nur den Verlust seiner Rolle.
  - **g2-b32 Akteur:** Policy-Verlust wie g2-b25; Wert, `points`, `opp_points` mit Gewicht 0. Epoche nach
    `policy_val_loss`.
  - **g2-b33 Kritiker:** Wert (Margin-Kopf, lambda 0,3), `points`, `opp_points` wie g2-b25; Policy mit Gewicht 0.
    Wert-Maske: die Partie-Maske von g2-b31, falls dort Lesung 1 und 2 erfuellt sind, sonst die Zeilen-Maske wie
    bisher. Deshalb laeuft g2-b33 NACH g2-b31. Epoche nach dem Brier R3-R5 auf dem Tessa-Val-Satz; danach A1.
  - **g2-b34:** `policy` von g2-b32sN, alle anderen Ausgaenge von g2-b33sN (mit A1), Export und Paritaet wie g2-b30.
- **Stufe 1, offline, je Turm gegen sein gemeinsam trainiertes Gegenstueck (Tessa-Val-Satz, 150 Dateien, gepaart
  mit Datei-Bootstrap, je Seed, je Runde berichtet):**
  1. Akteur: `policy_val_loss` von g2-b32 an seiner besten Epoche gegen g2-b25sN Epoche 7. "Besser": KI ohne Null
     in beiden Seeds. Die Policy steht bisher nur gepoolt zur Verfuegung (`policy_val_loss_pooled`); je Runde wird
     sie berichtet, sobald das Auswertewerkzeug sie ausgibt (Bau, mit dem Knopf zusammen).
  2. Kritiker: Brier R3-R5 von g2-b33 an seiner besten Epoche gegen g2-b25sN Epoche 2 (der Stand von g2-b28), R1 und
     R2 mitberichtet. "Besser": in beiden Seeds in mindestens zwei der drei Runden signifikant besser, in keiner
     schlechter. "Schlechter": in beiden Seeds in mindestens zwei der drei Runden signifikant schlechter.
  3. Dazu der Verlauf: haelt der Kritiker seinen Brier ueber die Epochen (Anstieg Minimum bis Epoche 8 gegen den von
     g2-b25), und wo liegt das Policy-Minimum des Akteurs.
- **Stufe 2, Arena, nur wenn Stufe 1 sie traegt:** ist mindestens ein Turm "besser" und der andere nicht
  "schlechter", wird g2-b34 gebaut und spielt je Seed zwei gespiegelte Arenen in der Bauform von g2-b30 (feste 200
  Paare, @400, c_puct 1,5, Blockgroesse 5, Basis-Seed 20263101, tract auf beiden Seiten): (1) A = g2-b28sN, (2) A =
  g2-b30sN. Entscheidungsmetrik: gepoolte Margin B minus A ueber 80 Bloecke, z >= 2 traegt, z <= -2 verliert;
  ausgewertet je Runde (`tools/probes/arena_round_breakdown.py`) und mit den sechs Standard-Kennzahlen.
  Ist kein Turm "besser", gibt es keine Arena: getrenntes Training bringt dann je Turm nichts ueber g2-b30 hinaus.
  Ist der Kritiker "schlechter" und der Akteur "besser", wird statt g2-b33 der Kritiker von g2-b30 (g2-b28sN)
  eingesetzt und das im Artefakt vermerkt.
- **Lesung:** traegt g2-b34 gegen g2-b28, sind zwei Tuerme der Kandidat fuer den g3-Erzeuger (Nutzer-Entscheid, dazu
  der Fortschritts-Lauf gegen g1-b58 und die Kostenfrage der doppelten Inferenz). Traegt es gegen g2-b30, aber nicht
  gegen g2-b28, hilft das getrennte Training, reicht aber nicht. Die Breite je Turm ist eine Folgefrage nach der
  rollenbezogenen Auslastungssonde.
- **Kosten (HERLEITUNG):** vier Trainings zu je rund 3.000-3.150 s (Sweep-Laeufe), zwei A1 zu je rund 650-700 s; je
  Arena rund 10.000 s (hochgerechnet aus den ersten 4 Bloecken der laufenden g2-b30-Arena, rund 255 s je Block,
  KEINE Planungsgroesse, bis die Arena fertig ist), also bis zu vier Arenen.
- **Bau:** Knopf fuer die Verlustgewichte in `train.py` (Policy-Gewicht neu; ob `--value-weight 0` und
  `--points-weight 0` heute schon sauber wirken, ist UNGEPRUEFT), Eintrag in Manifest und Resume-Fingerabdruck,
  Rezeptklassen, Test, dass der stillgelegte Verlust keinen Gradienten in den Rumpf schickt. Keine Engine-Aenderung.
  Reihenfolge: g2-b31, dann g2-b32 und g2-b33, dann g2-b34. Bau und Lauf erst auf Anweisung des Nutzers.

## par.7 Richtung nach dem Arena-Ergebnis von g2-b41 (Nutzer-Entscheid 2026-12-05)

Nutzer 2026-12-05 abends, auf die Frage nach dem Erzeuger von g3: *"ich wuerd gerne bei den zwei tuermen bleiben. ich denk wir bekommen das soweit hin"*.
Die Tuerme bleiben die Bauform, auf die g2 hinarbeitet, obwohl g2-b41 die Arena gegen g2-b28 verloren hat (par.5).
Die Wert-Arme (par.5c bis par.5e) laufen weiter, ihre Lesung haengt an
`PREREG_entity_value_metric_validation.md`. Eine Erzeuger-Abschaetzung fuer g3 ist damit nicht getroffen.
Praezisiert am selben Abend (Nutzer, auf die Frage, ob g2-b30 als Messlatte dazugehoert): *"nein ist nicht wirklich relevant. ziel fuer g2 waere es eine konfiguration/ast zu finden der besser ist als g1-b58."* Messlatte der Generation ist damit der Erzeuger g1-b58, nicht g2-b28 oder g2-b30; der Fortschritts-Lauf gegen g1-b58 ist fuer keinen Arm mit fester Laenge gespielt.
Die Arenen gegen g2-b28 bleiben als Vergleich innerhalb der Generation gueltig, entscheiden aber nicht ueber das Ziel.

## par.8 Stand der Aeste nach dem Lernraten-Fund von g2-b42 (Nutzer 2026-12-06)

Alle bis hierher registrierten Wert-Aeste sind mit Lernrate 5e-05 gemessen, keiner ist gegen die kleine Lernrate
(1,5e-05) gegengeprueft. Der Nutzer hat auf dieser Grundlage festgelegt, was keine Wiedervorlage bekommt
(*"gut dann halte das so fest. b48 und b43 machen wir mal zu. da gibt es bessere kandidaten"*):

- **Abgeschlossen, keine Wiedervorlage:** g2-b41 (Arena der Urform g2-b35 gegen g2-b28, verloren; par.5), der
  lambda-Sweep g2-b08/b17/b18/b27 (`PREREG_entity_g2_lambda_sweep.md`; geht in den Tuermen auf, die Frage nach dem
  Mischziel lebt in g2-b49 weiter) und g2-b31 (Partie-Maske, `PREREG_entity_g2_window.md` Absatz "g2-b31", seit 2026-12-08 `PREREG_entity_g2_lambda_sweep.md` par.7;
  schlechter schon an Epoche 1 und 2, also vor dem Verfall).
- **Zugemacht durch Nutzer-Entscheid, UNGEPRUEFT gegen die kleine Lernrate:** g2-b43 (fruehere Basis, par.5c) und
  g2-b48 (Runden 1 und 2 duenner, par.5d). Kein Lauf mit kleiner Lernrate, keine Arena, kein K8a-Nachtrag.
- **Offen wegen der Lernrate:** die Breiten g2-b36/g2-b37 (par.5b; Breite und Lernrate bremsen denselben Verfall,
  die Grundform 128 kalt bleibt nach Nutzer-Entscheid) und g2-b47, das als g2-b52 mit kleiner Lernrate laeuft
  (par.5e).

## par.9 AENDERUNG der Arena-Bauform fuer Aeste: gespielt wird MIT A1 (Nutzer 2026-12-06)

- **Anlass:** die Wert-Tausch-Arena spielt ohne A1, die Suche liest dann in allen fuenf Runden den Hauptkopf. Im
  fertigen Arm ersetzt in den Runden 1 bis 4 der Rundenblock den Hauptkopf (`MARGIN_ROUND_BLOCKS = 4`,
  `engine/src/entity_infer.rs:127`; Block statt Hauptausgang `entity_infer.rs:1999-2002`), der Hauptkopf spielt
  nur Runde 5. Nutzer: *"ich denk mir der vergleich hinkt allgemein wenn nur der hauptkopf verglichen wird wenn der
  dann 'nur' in runde 5 zum zug kommt"*, dann *"das gilt allgemein. weiche ziele wie auch parametrisch sollten mit
  a1 spielen."*
- **Neue Bauform (gilt fuer alle Aeste, auch g2-b47/g2-b52 und g2-b51):** jede Arena, die ueber einen Ast
  entscheidet, spielt beide Seiten am besten Stand NACH A1 (`tools/probes/round_block_probe.py`, Export mit A1,
  Paritaet), sonst wie bisher (feste 200 Paare je Seed, @400, Blatt eu, nativ, Blockgroesse 5, beide Seeds).
  Das ersetzt in par.5e die Saetze "je eine Wert-Tausch-Arena gegen g2-b42" fuer g2-b51 und g2-b52.
- **Was die bisherigen Arenen ohne A1 noch sagen:** sie beantworten die Frage von
  `PREREG_entity_value_metric_validation.md` (sagt der Brier des Hauptkopfs die Staerke DESSELBEN Kopfs voraus?),
  nicht die Frage, welcher Ast der bessere Kandidat ist. Das gilt fuer w5 (g2-b42a gegen g2-b38, par.5e): der
  Anteil der Runde 5 war dort in beiden Seeds null (-0,15 und +0,02 Punkte je Brett). w6 (g2-b51a gegen g2-b42a,
  ohne A1, gestartet vor diesem Entscheid) ist auf Nutzer-Anweisung ABGEBROCHEN (*"w6 kannst abbrechen"*), Seed 1 bei 75 von
  200 Paaren (Zwischenstand 87:63 Siege fuer g2-b51a, gepaarte Differenz +0,320, Intervall -0,021 bis +0,661, nicht
  signifikant; Teilartefakt `value_swap_w6_s1_*.partial.json`). Kein Ergebnis, keine Lesung.
- **ANNAHME, nicht gemessen:** ein besserer Wert-Turm gibt bessere Rundenbloecke. Bei g2-b41 trug A1 auf der
  Tuerme-Seite kaum (par.5, Breite 512).
- **PLAN:** eine Kette wuerde A1, Export, Paritaet und Arena fuer einen Tuerme-Stand zusammenfassen; die Kennung
  des Stands nach A1 ist vor dem ersten Lauf festzulegen (g2-b41 hatte eine eigene Nummer bekommen). Erste Paarung
  waere g2-b38sN Epoche 2 gegen g2-b42asN am besten Stand, beide nach A1.
- **Nutzer zur Rolle der Rundenkoepfe (2026-12-06):** *"deshalb haben wir sie ja eingefuehrt. weil sie dann wirklich
  auf die rundenergbnisse trainieren koennen. dann kannst auf jeden rundenkopf sauber rundenbasiert ein
  parametrischen kopf setzen"*. Heute bleiben die A1-Rundenbloecke bei g2-b51 freie Logits (par.5e); ein
  parametrischer Kopf JE Rundenblock ist damit als Richtung benannt, aber NICHT registriert und nicht gebaut.

## par.10 Staende nach A1: g2-b53 bis g2-b57, und Nachtprogramm 2026-12-06/07 (registriert VOR Bau und Lauf)

- **Nutzer 2026-12-06:** *"der parametrische kopf und die weichen ziele sollen auch in die rundenbloecke kommen"*
  und, zu den Kennungen, *"ja es sind neue nummern, aber du kannst die vorhandenen ohne a1 kopf entsprechend
  schliessen bzw. auf obsolet setzen"*.
- **Folge fuer die Staende ohne A1:** g2-b38, g2-b42, g2-b51 und g2-b52 sind als ARENA-Kandidaten obsolet; sie
  bleiben die Wert-Tuerme, auf denen die Staende nach A1 sitzen, und ihre Offline-Lesungen bleiben gueltig. Eine
  Arena ohne A1 wird fuer keinen Ast mehr angesetzt (par.9).
- **Neue Kennungen (je 2 Seeds; vor der Vergabe gegriffen, g2-b53 ff. waren frei):**

  | Kennung | Stand, auf dem A1 sitzt | Rundenbloecke (Runden 1 bis 4) | Bau |
  | --- | --- | --- | --- |
  | g2-b53 | g2-b38sN Epoche 2 (Grundform 128 kalt, 5e-05) | freie Logits, hartes Ziel (A1 wie bisher) | nur Kette |
  | g2-b54 | g2-b42asN am besten Stand (Epoche 6 / 7; 1,5e-05) | freie Logits, hartes Ziel | nur Kette |
  | g2-b55 | g2-b51asN Epoche 3 (parametrisch `logistic`) | parametrischer Kopf `logistic` JE Block | A1-Werkzeug, Export, native Inferenz |
  | g2-b56 | g2-b51bsN am besten Stand (parametrisch `logistic2`) | parametrischer Kopf `logistic2` JE Block | wie g2-b55 |
  | g2-b57 | g2-b52sN am besten Stand (weiches Form-Ziel, Stufe d, 1,5e-05) | freie Logits, WEICHES Form-Ziel je Block (Breite der jeweiligen Runde) | A1-Werkzeug |

- **Entscheidungsmetrik (vor dem Lauf):** Arena nach par.9, gepoolte Margin ueber beide Seeds auf Block-Ebene
  (80 Bloecke), z >= 2 traegt, z <= -2 verliert; je Runde und mit den sechs Standard-Kennzahlen berichtet.
  Paarungen: g2-b54 gegen g2-b53 (traegt die kleine Lernrate MIT A1?), dann g2-b55, g2-b56 und g2-b57 je gegen
  g2-b53 (Grundform nach A1). Offline dazu: Brier je Runde des Blattwerts nach A1 auf dem Tessa-Val-Satz, gepaart
  gegen g2-b53. Der Stand, der g2-b53 schlaegt, geht in den Fortschritts-Lauf gegen g1-b58 (Messlatte der
  Generation, par.7).
- **Nachtprogramm (PLAN; die Maschine wird am Vormittag des 2026-12-07 abgestellt):**
  1. GPU: g2-b51b laeuft zu Ende (2 Seeds, Val-Auswertung). CPU: Ketten fuer A1 und A1-Arena wuerden gebaut
     (keine Datei, die das Training neu liest).
  2. GPU: A1 fuer g2-b53 und g2-b54, beide Seeds. CPU: danach Arena g2-b54 gegen g2-b53, Seeds nacheinander.
  3. Waehrend dieser Arena: Bau der parametrischen und der weichen Rundenbloecke (Python und Rust, Tests), OHNE
     Wheel-Bau. GPU: Training g2-b52, sobald kein Bau mehr Dateien anfasst, die das Training liest.
  4. Nach der Arena: Wheel-Bau, Anker-Invarianz, dann A1 fuer g2-b55 / g2-b56 und, wenn g2-b52 liegt, g2-b57;
     Arenen gegen g2-b53, soweit die Nacht reicht. Was am Morgen nicht fertig ist, laeuft ab dem Nachmittag auf
     beiden Maschinen weiter; Arenen sind ueber ihr Teilartefakt fortsetzbar.
- **AENDERUNG der Paarungen (Nutzer 2026-12-06, VOR dem ersten Lauf):** *"Gegen g2-b28. g2-b53 kannst registrieren
  fuer den lauf auf der zweiten maschine. dann laesst sich sauber trennen was der parametrische kopf bzw. die
  weichen ziele bringen."* Und zur Rangfolge: *"die wichtigsten sachen die ich haben moechte bis morgen sind: b51
  mit a1 und weiche ziele mit a1."*
  - **Gegner der Arenen ist g2-b28sN** (gemeinsames Netz, g2-b25sN Epoche 2 plus A1; staerkster Stand von g2:
    gegen g1-b58 gepoolt +4,33 Punkte, z +7,51; g2-b41 gegen g1-b58 +2,72, z +4,56, gegen g2-b28 -2,00, z -2,55;
    je 80 Bloecke). Seite A = g2-b28sN, Seite B = Kandidat, jede Seite mit ihrer Spec, Entscheidungsmetrik wie oben.
  - **Diese Nacht, in dieser Reihenfolge:** g2-b55 (g2-b51a mit parametrischen Bloecken) gegen g2-b28, dann
    g2-b57 (g2-b52 mit weichen Bloecken) gegen g2-b28. g2-b56 danach.
  - **g2-b53 (Grundform nach A1) laeuft ab dem 2026-12-07 auf der zweiten Maschine**, ebenfalls gegen g2-b28; die
    Differenz g2-b55 bzw. g2-b57 gegen g2-b53 trennt, was der parametrische Kopf und das weiche Ziel selbst
    bringen. g2-b54 war zurueckgestellt (FREIGEGEBEN am selben Tag, siehe "REIHENFOLGE" unten): A1 nimmt die Lernrate des Rezepts (`round_block_probe.py:556`), bei
    g2-b54 also 1,5e-05 auch fuer die Bloecke; eine Arena gegen g2-b53 vermengte Turm- und Block-Lernrate.
  - Die Paarungen "gegen g2-b53" im Absatz Entscheidungsmetrik und die Punkte 2 und 4 des Nachtprogramms sind
    damit ersetzt.

- **REIHENFOLGE ab dem 2026-12-07 und g2-b54 FREIGEGEBEN (Vorschlag des Koordinators, Nutzer 2026-12-06: *"ja mach
  wie du es vorgeschlagen hast."*; VOR den Laeufen):**
  - **g2-b54 kommt aus der Zurueckstellung** (g2-b42asN am besten Stand plus A1, freie Logits, hartes Ziel). Grund:
    g2-b55 und g2-b57 sitzen auf Staenden mit Lernrate 1,5e-05, g2-b53 auf 5e-05; die Differenz gegen g2-b53
    vermengte Kopf bzw. Ziel mit der Lernrate. g2-b54 ist der Bezug mit GLEICHER Turm-Lernrate: g2-b55 gegen
    g2-b54 = der parametrische Kopf allein, g2-b57 gegen g2-b54 = das weiche Ziel allein, g2-b54 gegen g2-b53 = die
    Lernrate MIT A1. Der Zurueckstellungs-Grund ist behoben: die Bloecke bekommen wie bei g2-b55 die Lernrate
    5e-05 ueber `--block-lr` (`tools/chains/entity_g2_towers_a1.ps1 -BlockLr`), nicht die des Rezepts. Arena wie
    die anderen gegen g2-b28sN; die Trennung wird als Differenz der Arena-Margins gelesen (kein direktes Duell).
  - **Die Arena A1 gegen ohne A1** (g2-b53 gegen g2-b38 Epoche 2, `PREREG_entity_round_result_heads.md` par.1b)
    laeuft direkt nach g2-b53. Traegt A1 im Spiel nicht (z < 2), werden g2-b56, g2-b62 und die vierte Zielquelle
    dem Nutzer zur Zurueckstellung vorgelegt, bevor ihr Cache-Feld gebaut wird. **ERGEBNIS 2026-12-07 (Arena t5):
    A1 traegt, gepoolt +1,52 Punkte Margin (z +2,28, 80 Bloecke); die Bedingung ist nicht eingetreten**
    (`PREREG_entity_round_result_heads.md` par.9.1).
  - **g2-b44 vor g2-b45**; der Bau von g2-b45 laeuft waehrend des Trainings von g2-b44. **Zusatz zur
    Entscheidungsmetrik von g2-b44 (vor dem Lauf):** bei g2-b44 bewegt sich die Basis, der Policy-Turm ist
    eingefroren (Armtabelle par.5c); `policy_val_loss` des fertigen Standes wird deshalb gepaart gegen g2-b35sN
    gelesen, und ein Stand, dessen Policy "schlechter" ist, traegt nicht, auch wenn der Wert gewinnt (wie par.5c
    bei den Hilfskoepfen). Eine Arena fuer g2-b44 ist noch NICHT registriert.
  - **g2-b56 erst nach dem Ergebnis von g2-b55:** verliert g2-b55 gegen g2-b28 mit z <= -2, wird g2-b56 dem Nutzer
    zur Streichung vorgelegt (kein Automatismus).
  - **Danach** die Hilfskopf-Arme (`PREREG_entity_aux_heads.md` par.5) auf der dann gueltigen Grundform, und
    g2-b49 / g2-b62. g2-b46 ist in dieser Reihenfolge nicht eingeordnet (nicht nachgelesen).
  - **Verteilung (PLAN):** zweite Maschine g2-b53, Arena A1 gegen ohne A1, g2-b44, g2-b45; erste Maschine der Rest
    von g2-b55 / g2-b57, g2-b54, Bau g2-b45, dann g2-b56.

- **ERGEBNIS g2-b55 (2026-12-07, Koordinator): VERLIERT gegen g2-b28.** A1 auf g2-b51asN Epoche 3 mit Bloecken
  `logistic`, Block-Lernrate 5e-05 (Festlegung des Koordinators, `--block-lr`), 4 Epochen; Paritaet nativ gegen
  PyTorch in beiden Seeds bestanden (`towers_parity_g2-b55s{1,2}_leafeu.json`, Kopf- und Blockform nativ erkannt).
  - **A1 offline** (`round_block_posttrain_g2-b55s{1,2}.json`, Pruefhaelfte, n = 28.520 / 33.715 / 32.918 / 31.765
    Zustaende R1-R4, Brier je Zustand, Block minus Hauptausgang, Zeile "fruehstopp_je_block"): Seed 1 -0,0010
    [-0,0016; -0,0003] / -0,0001 / +0,0001 / -0,0001; Seed 2 -0,0008 [-0,0015; +0,0000] / +0,0001 / +0,0001 /
    -0,0002 [-0,0004; -0,0000]. Gleiche Groessenordnung wie die freien Bloecke an g2-b41 (R1 -0,0010 / -0,0008).
  - **Arena t1** (`towers_a1_t1_s{1,2}_g2-b28s{N}_vs_g2-b55s{N}_s20263101_fixed200.json`; @400, nativ, je Seed 200
    Paare = 400 Partien = 40 Bloecke; Einheit Margin je Partie, Kandidat minus g2-b28, Block-Ebene): Seed 1 -3,68
    (SE 1,13, z -3,26), Seed 2 -2,94 (SE 0,85, z -3,46), **gepoolt -3,31 (SE 0,70, z -4,71, 80 Bloecke)**. Nach
    der Regel (z <= -2) verliert g2-b55. Zum Vergleich: g2-b41 gegen g2-b28 -2,00 (z -2,55).
  - **Je Runde** (Rundensaldo je Brett, Kandidat minus g2-b28, 40 Bloecke je Seed; Seed 1 / Seed 2): R1 -0,53
    (z -3,21) / -0,35 (z -2,13); R2 -0,61 (z -2,35) / +0,24 (z +1,00); R3 -0,21 / +0,18; R4 -0,16 (z -0,22) / -1,44
    (z -2,65); R5 -1,22 (z -2,39) / -1,14 (z -2,15). In beiden Seeds gleich gerichtet und fuer sich ueber z 2:
    Runde 1 und Runde 5; in Runde 5 spielt der Hauptkopf, kein Block.
  - **Sechs Kennzahlen (je Brett, g2-b28 / g2-b55, Seed 1; Seed 2), aus `towers_a1_t1_s{N}_columns.json`,
    `_rounds.json`, `_plate_points.json`:** Reihen: Fuellung 17,97 / 17,81; 18,01 / 17,91, volle Zeilen 0,11 /
    0,05; 0,14 / 0,07. Spalten: volle 0,93 / 0,84; 1,04 / 0,82, max. Hoehe 5,67 / 5,56; 5,71 / 5,58, Teilspalten
    >= 4 2,31 / 2,36; 2,32 / 2,33, >= 3 3,35 / 3,34; 3,23 / 3,35; vertikale Tiling-Punkte Kandidat minus g2-b28
    -1,66 (z -3,22); -1,65 (z -3,78). Strafleiste: gesamt 8,64 / 9,47; 8,85 / 9,59 (Differenz der Steine +0,83,
    z 1,63; +0,74, z 1,41). Platten: Endwertung g2-b28 minus g2-b55 +0,96 [0,21; 1,71]; +0,42 [-0,26; 1,10];
    Spezialpunkte Kandidat minus g2-b28 -0,89 (z -3,97); -0,92 (z -5,05), belegte Spezialfelder 1,41 / 1,18;
    1,49 / 1,18. Eigene Punkte 56,62 / 52,94; 56,60 / 53,66. Margin siehe oben.
  - **Lesung:** der Stand mit parametrischem Kopf UND parametrischen Bloecken spielt schlechter als das gemeinsame
    Netz, vor allem bei vertikalen Punkten und Spezialfeldern. Was davon der Kopfform, den Bloecken oder der
    kleinen Lernrate gehoert, trennt diese Arena NICHT; dafuer fehlen g2-b53 und g2-b54. g2-b56 wird dem Nutzer
    nach der registrierten Reihenfolge zur Streichung vorgelegt. **ENTSCHIEDEN (Nutzer 2026-12-07): g2-b56 ZURUECKGESTELLT**, *"dann b56 zurueckstellen. wird dann eh wieder aufgewaermt, aber b56 macht in der form keinen sinn"*. Grund: der Ast sitzt auf der Grundform 128 kalt; die Frage einfache gegen zweiteilige Logistik stellt sich auf der Urform neu (Warmstart-Bau des parametrischen Kopfs, par.5c), und ob Rundenbloecke im Spiel tragen, liest erst die Arena t5. Kein Lauf, keine Lesung.
  - **Laufzeit:** Arena 4.625,1 / 4.661,3 s (11,56 / 11,65 s je Partie, 14 Threads, GEBREMST: A1 bzw. Training
    g2-b52 daneben); A1 2.067,8 / 2.741,1 s (Seed 2 GEBREMST neben der Arena).

- **STAND g2-b52 (2026-12-07, Vorstufe von g2-b57; nur offline, UNGEPAART):** Phase 2 mit weichem Form-Ziel
  (Stufe d) und Lernrate 1,5e-05, 8 Epochen, beide Seeds. `towers_val_eval_g2-b52s{1,2}.json`, Grundmenge
  Tessa-Val-Satz, Zeilen R3-R5 (n = 178.308), Einheit Brier je Zustand. Bester Stand in beiden Seeds Epoche 3:
  Mittel der drei Rundenwerte 0,1613 / 0,1619, zeilengewichtet 0,1665 / 0,1673 (Seed 1: Epoche 2 mit 0,1614 /
  0,1664 praktisch gleich). Zum Vergleich zeilengewichtet: g2-b38 0,1666 / 0,1665, g2-b51a Epoche 3 0,1647 /
  0,1645, g2-b25 Epoche 2 0,1608 / 0,1618. Danach steigt der Brier wieder (Epoche 8: 0,1698 / 0,1703), der Verfall
  ist also auch mit der kleinen Lernrate da, nur flacher. Ein gepaarter Test gegen g2-b38 steht aus; ohne ihn ist
  "gleichauf mit der Grundform" eine Lesung, kein Befund. g2-b57 sitzt auf `g2-b52sN_ep3`.

- **ERGEBNIS g2-b57 (2026-12-07, Koordinator): VERLIERT gegen g2-b28, deutlicher als g2-b55.** A1 auf g2-b52sN
  Epoche 3 mit freien Bloecken und WEICHEM Form-Ziel je Block (Breiten R1-R4 5,10 / 4,91 / 4,51 / 3,73 aus dem
  Rezept), Block-Lernrate 5e-05, Paritaet in beiden Seeds bestanden.
  - **Arena t2** (`towers_a1_t2_s{1,2}_g2-b28s{N}_vs_g2-b57s{N}_s20263101_fixed200.json`; Bauform und Einheit wie
    t1): Seed 1 -5,79 (SE 1,08, z -5,35), Seed 2 -4,14 (SE 0,92, z -4,50), **gepoolt -4,97 (SE 0,71, z -6,97,
    80 Bloecke)**.
  - **Je Runde** (Rundensaldo je Brett, Kandidat minus g2-b28; Seed 1 / Seed 2): R1 -0,66 (z -5,69) / -0,74
    (z -4,92); R2 -1,08 (z -2,97) / -0,74 (z -2,57); R3 -0,82 (z -2,21) / -0,17; R4 -0,07 / -1,11 (z -2,16); R5 -1,34
    (z -2,29) / -0,64 (z -1,21). In beiden Seeds ueber z 2: Runde 1 und Runde 2, also zwei Blockrunden.
  - **Sechs Kennzahlen (je Brett, g2-b28 / g2-b57, Seed 1; Seed 2):** Reihen: Fuellung 18,35 / 17,61; 17,88 / 17,99,
    volle Zeilen 0,14 / 0,08; 0,09 / 0,09. Spalten: volle 1,02 / 0,78; 0,99 / 0,81, max. Hoehe 5,69 / 5,52; 5,68 /
    5,59, Teilspalten >= 4 2,40 / 2,23; 2,30 / 2,34, >= 3 3,40 / 3,28; 3,25 / 3,32; vertikale Tiling-Punkte Kandidat
    minus g2-b28 -2,53 (z -4,70); -1,21 (z -2,61), horizontale -1,94 (z -4,61); -0,22. Strafleiste: gesamt 9,09 /
    8,83; 9,09 / 10,04 (Differenz der Steine -0,26; +0,96, z 2,14). Platten: Endwertung g2-b28 minus g2-b57 +1,84
    [1,05; 2,64]; +0,74 [-0,01; 1,48]; Spezialpunkte -1,38 (z -9,11); -0,72 (z -3,52), belegte Spezialfelder 1,51 /
    1,15; 1,41 / 1,28. Eigene Punkte 58,12 / 52,33; 56,19 / 52,04.
  - **Lesung:** das weiche Form-Ziel (am Hauptkopf UND je Block) verliert in der Arena klar, obwohl g2-b52 offline
    mit der Grundform gleichauf lag. Der Rueckstand in Runde 1 und 2 faellt in die Runden, in denen die Bloecke
    lesen; ob das weiche Ziel der Bloecke oder der Rumpf darunter der Grund ist, trennt die Arena nicht.
  - **Laufzeit:** Arena 4.569,8 / 4.324,3 s (11,42 / 10,81 s je Partie, 14 Threads, GEBREMST: A1-Laeufe auf der GPU
    daneben); A1 791,9 / 1.294,4 s (Seed 2 GEBREMST neben der Arena).
- **A1 OFFLINE fuer die Bezugsstaende und g2-b57 (2026-12-07; `round_block_posttrain_<Version>.json`, Pruefhaelfte,
  n = 28.520 / 33.715 / 32.918 / 31.765 Zustaende R1-R4, Brier je Zustand, Block minus Hauptausgang, Zeile
  "fruehstopp_je_block"; * = Intervall ganz unter 0), alle Paritaeten bestanden:**

  | Stand | R1 | R2 | R3 | R4 |
  | --- | --- | --- | --- | --- |
  | g2-b53 s1 / s2 (Grundform, freie Bloecke) | -0,0016 * / -0,0011 * | -0,0009 * / -0,0014 * | -0,0001 / -0,0005 | +0,0002 / +0,0004 |
  | g2-b54 s1 / s2 (1,5e-05, freie Bloecke, Block-Lernrate 5e-05) | -0,0022 * / -0,0017 * | -0,0020 * / -0,0023 * | +0,0001 / -0,0007 * | +0,0003 / +0,0002 |
  | g2-b57 s1 / s2 (weiches Ziel je Block) | -0,0011 * / -0,0009 * | -0,0004 / -0,0006 * | -0,0001 / -0,0001 | +0,0003 / -0,0000 |

  An der Grundform und am Stand mit kleiner Lernrate bringen die Bloecke offline mehr als an g2-b55 und g2-b57
  (Runde 1 und 2 in allen vier Laeufen signifikant). A1-Laufzeit 1.123,8 bis 1.271,5 s je Lauf (GEBREMST neben der
  Arena t2). Die Arenen t3 (g2-b53) und t4 (g2-b54) gegen g2-b28 laufen aus
  `tools/chains/entity_g2_a1_arena_b53_b54_queue.ps1`.

- **FUER g3 VORGEMERKT: weiches Ziel PLUS parametrischer Kopf (Nutzer 2026-12-07: *"warte die urform ab, weiches
  Ziel plus parametrischen Kopf kannst als ast in g3 registrieren"*; VOR jedem Bau, keine g2-Kennung, g2-b66
  bleibt frei).**
  - **Frage:** addieren sich die zwei Achsen? Gemessen sind drei der vier Felder, je mit A1 gegen g2-b28, 80
    Bloecke, alle auf der Grundform 128 kalt: frei / hart g2-b54 -6,95; frei / weich g2-b57 -4,97; parametrisch /
    hart g2-b55 -3,31. Gegen den Bezug gleicher Lernrate (g2-b54, ungepaart): Kopf allein +3,64 (z +3,6), Ziel
    allein +1,98 (z +1,9). Das vierte Feld, parametrisch / weich, ist nie gelaufen.
  - **Reihenfolge:** erst die Urform-Laeufe g2-b65 / g2-b44 (par.5c). Der Ast gehoert auf die Grundform, die dann
    traegt, nicht auf 128 kalt; die Kennung wird in g3 vergeben.
  - **Vorbehalt (Herleitung, nicht gemessen):** der parametrische Kopf gibt nur eine glatte logistische Kurve aus
    und glaettet damit selbst; der Zusatznutzen des weichen Ziels koennte deshalb kleiner sein als die Summe.
  - **Bau, Stand der Pruefung:** bei den Bloecken sind `--block-head` und `--block-target` getrennte Schalter
    (`tools/probes/round_block_probe.py:126-131`), in den Abbruch-Pruefungen (`:816-836`) steht keine Sperre der
    Kombination; ein Lauf damit hat nie stattgefunden. UNGEPRUEFT fuer den Hauptkopf (`train.py`). Der
    parametrische Hauptkopf laeuft nur mit kaltem Start (`train.py:625`), auf einer warmen Urform also nicht ohne
    Bau.
  - **Metrik:** wie par.9 (Arena mit A1 gegen den dann gueltigen Bezug, Bloecke zu 5 Paaren, z >= 2 traegt);
    gelesen wird die WECHSELWIRKUNG gegen die drei Einzelfelder auf derselben Grundform, nicht der Stand allein.

- **URFORM-STAENDE NACH A1: g2-b67 und g2-b68, Arenen t6 und t7 gegen g2-b28 (registriert 2026-12-07, VOR Lauf;
  Nutzer zu "A1 und die Arena gegen g2-b28 fuer die neuen Staende": *"kannst schon eintakten"*).**
  - **Kennungen (je 2 Seeds; g2-b67, g2-b68, t6, t7 vor der Vergabe gegriffen, ohne Treffer; naechste freie g2-b69, t8):**

    | Kennung | Stand, auf dem A1 sitzt | Rundenbloecke | Arena |
    | --- | --- | --- | --- |
    | g2-b67 | g2-b65sN am besten Stand (Urform 512 warm, Basis eingefroren, 1,5e-05) | freie Logits, hartes Ziel, Block-Lernrate 5e-05 | t6: g2-b28sN gegen g2-b67sN |
    | g2-b68 | die bessere Stufe von g2-b44 (a oder b) am besten Stand (Urform, Basis offen, 1,5e-05) | wie g2-b67 | t7: g2-b28sN gegen g2-b68sN |

  - **"Bester Stand" (vor dem Lauf):** je Seed die Epoche mit dem kleinsten zeilengewichteten Brier R3-R5 auf dem
    Tessa-Val-Satz (`evaluations/artifacts/towers_val_eval_<Version>.json`), wie bei g2-b54. **"Bessere Stufe":**
    die Stufe von g2-b44, deren bester Stand im Mittel beider Seeds den kleineren Brier R3-R5 hat; bei einem
    Abstand unter 0,001 die Stufe mit der kleineren `policy_val_loss`. Nur EINE Stufe geht in die Arena.
  - **A1 (Kette `tools/chains/entity_g2_towers_a1.ps1`, Muster):**
    `& .\tools\chains\entity_g2_towers_a1.ps1 -Source g2-b65s<N>_ep<E> -Version g2-b67s<N> -Recipe models/entity_g2_b65.recipe.json -RecipeClass phase2_b65 -Seed <N> -BlockLr 0.00005`
    und fuer g2-b68 mit `-Source g2-b44<a|b>s<N>_ep<E>`, `-Recipe models/entity_g2_b44.recipe.json`,
    `-RecipeClass phase2_b44<a|b>`. `-BlockLr` ist Pflicht, sonst erben die Bloecke die 1,5e-05 des Rezepts (wie bei
    g2-b54). Vorher `-DryRun`. UNGEPRUEFT: A1 auf einem Stand mit offener Basis (der Rumpf weicht dort vom
    Phase-1-Stand ab; A1 friert ihn ein, die Paritaetspruefung der Kette ist das Tor).
  - **Arena:** `& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag <t6|t7> -A g2-b28s<N> -B <g2-b67|g2-b68>s<N> -Seed <N>`,
    Aufbau wie t1 bis t4 (200 Paare je Seed, @400, Blockgroesse 5, nativ). Auswertung
    `python -X utf8 tools/probes/towers_arena_block_summary.py <Tag> <Kennung>`.
  - **Entscheidungsmetrik (vor dem Lauf):** wie oben, gepoolte Margin B minus A ueber 80 Bloecke, z >= 2 traegt,
    z <= -2 verliert, je Runde und mit den sechs Standard-Kennzahlen. Dazu ungepaart als Differenz der
    Arena-Margins: g2-b68 minus g2-b67 = die offene Basis im Spiel; g2-b67 minus g2-b41 (-2,00) = 1,5e-05 statt
    5e-05 auf der Urform. Offline dazu die Kalibrierungs-Sichtung (`PREREG_entity_value_metric_validation.md`
    par.7b) und das Kriterium "robust" (par.7d dort).
  - **Verhaeltnis zur Offline-Regel von par.5c (ENTSCHIEDEN, Nutzer 2026-12-07):** *"ja, arena t7 soll trotzdem
    laufen, arena entscheidet (zumindest solang bis unsere eigene kennzahl in g3 die richtigen records bekommt)"*.
    Die Lesung nach par.5c (schlechtere `policy_val_loss` bei offener Basis) wird berichtet, haelt die Arena t7
    aber nicht auf; ueber den Ast entscheidet die Arena. Befristung: bis die eigene Kennzahl auf Records mit
    vollem Zustand steht (g3; `PREREG_entity_value_metric_validation.md` par.6, K8b).
  - **Vorstufe der eigenen Kennzahl laeuft schon mit (Nutzer 2026-12-07):** *"denk daran die vorstufe bereits
    als kennzahl zu verwenden"*. Gemeint ist K8a (vom Nutzer am selben Tag bestaetigt: *"Ja, K8a"*), die Zugabweichung
    (`tools/probes/value_tower_move_divergence.py`, Kennzahl-Prereg par.6), weil K8b die Records braucht, die
    es erst in g3 gibt. PLAN: je Kandidat und Seed wuerde K8a VOR der zugehoerigen Arena laufen, A = g2-b28sN
    (der Arena-Gegner), B = der Kandidat, dazu der Rauschboden A gegen A; n 500 Drafting-Stellungen (100 je
    Runde), Grundmenge Stellungen des Tessa-Val-Satzes, Einheit Anteil der Stellungen mit verschiedenem
    gewaehltem Zug, @400, Spec `models/g2-b28sN.spec.json`. Vor dem Arena-Ergebnis wird der Ueberschuss ueber den
    Rauschboden je Runde eingetragen, danach neben die Arena-Margin gestellt (auch fuer t5 nachholbar, solange
    das Ergebnis nicht gelesen ist). K8a bleibt ZUSATZGROESSE ohne Richtung, sie entscheidet nichts. GEPRUEFT 2026-12-07: das Werkzeug nimmt EINE Spec fuer beide Seiten (`--spec`,
    value_tower_move_divergence.py:403, Aufruf :252); das passt, weil die Spec eines A1-Kandidaten bytegleich zu der
    von g2-b28 ist (SHA256 von `models/g2-b53sN.spec.json` gleich `models/g2-b28sN.spec.json`, beide Seeds; fuer
    g2-b67 / g2-b68 vor dem Lauf zu wiederholen). UNGEPRUEFT:
    ob das Werkzeug Staende mit Rundenbloecken (A1) laedt und ob A und B verschiedene Basen haben duerfen (bisher
    nur Paare mit bitgleicher Basis gemessen). Kosten je Lauf rund 950 bis 1.060 s, GEBREMST gemessen
    (Kennzahl-Prereg par.6); zaehlt als CPU-Lauf, also nicht neben einer Arena.
  - *Nachtrag 2026-12-10, Seed-Anteil (`PREREG_arena_seed_variance.md` par.3): z -2,44 wird mit tau^2 0,34 zu -2,03, mit 0,07 zu -2,33; das Urteil haelt knapp. Das registrierte Urteil gilt weiter, die Regel vom 2026-12-23 wirkt nicht rueckwirkend (ebd. par.6).*
  - **ERGEBNIS t6 (2026-12-07, gerechnet auf der ZWEITMASCHINE): g2-b67 VERLIERT gegen g2-b28.**
    Auswertung `tools/probes/towers_arena_block_summary.py t6 g2-b67` auf der Hauptmaschine, Artefakte
    `evaluations/artifacts/towers_a1_t6_s{1,2}_*`. Margin je Partie B minus A, Grundmenge Arena-Partien, Einheit
    Punkte, SE ueber Bloecke zu 5 Paaren:

    | Seed | n | Margin | SE | z | Punkte A : B |
    | --- | --- | --- | --- | --- | --- |
    | 1 | 200 Paare, 40 Bloecke | -2,03 | 0,90 | -2,26 | 57,39 : 55,36 |
    | 2 | 200 Paare, 40 Bloecke | -1,00 | 0,87 | -1,16 | 57,01 : 56,00 |
    | gepoolt | 80 Bloecke | **-1,52** | 0,62 | **-2,44** | |

    - **Gueltigkeit der fremden Maschine:** Gleichheitspruefung GLEICH, n 20 Partien (10 Paare von t3 Seed 1), nativ,
      14 Threads (`arena_load_bytecheck_second_machine.json`, `verdict`, `first_difference` None). Specs von
      g2-b67sN bytegleich zu g2-b28sN (SHA256 9795128a..., beide Seeds, hier nachgerechnet).
    - **Stand und A1:** g2-b65 der Zweitmaschine, gewaehlte Epoche 2 bei beiden Seeds (Angabe der
      Verbindungssitzung aus `evaluations/artifacts/second_machine/towers_val_eval_g2-b65s{1,2}.json`, vom
      Koordinator NICHT nachgelesen). Das auf der Hauptmaschine parallel trainierte g2-b65 ist ein ZWEITER Lauf
      desselben Arms und nicht die Quelle von g2-b67.
    - **Je Runde (Netto, B minus A):** Seed 1 R1 -0,04, R2 -0,00, R3 -0,32, R4 -0,21, R5 -0,90 (z -2,10); Seed 2
      R1 -0,16, R2 -0,25, R3 -0,95 (z -2,32), R4 -0,04, R5 +0,80 (z +1,69). Kein Rundenmuster ueber beide Seeds.
    - **Standard-Kennzahlen (Seed 1 / Seed 2, B minus A bzw. A : B):** vertikale Punkte -1,82 (z -4,11) / -1,09
      (z -2,24); Spezialpunkte -0,70 (z -3,32) / -0,39 (z -1,62); horizontale Punkte -0,72 / +0,28; Strafleiste
      -0,02 / +0,66; volle Spalten 1,02 : 0,85 / 1,07 : 0,86; Spalten >= 4 2,42 : 2,26 / 2,37 : 2,30; maximale
      Spaltenhoehe 5,70 : 5,61 / 5,73 : 5,59; Zeilenfuellung 18,29 : 17,86 / 18,03 : 18,04; belegte Spezialfelder
      1,50 : 1,23 / 1,43 : 1,34; Strafleiste gesamt 9,10 : 9,08 / 8,52 : 9,17; Plattenpunkte A minus B +0,56
      [-0,25; 1,37] / +0,40 [-0,34; 1,14]. Der Rueckstand liegt in beiden Seeds bei vertikalen Punkten und
      Spezialfeldern, wie bei g2-b41 und den Aesten auf 128 kalt.
    - **K8a (vor der Arena gemessen, n 500 Stellungen je Seed, 100 je Runde, Einheit Anteil verschiedener Zuege,
      `value_move_divergence_t6_s{1,2}.json`):** A gegen B gesamt 0,514 / 0,500, A gegen A (zweiter Such-Seed)
      0,200 / 0,168; je Runde A gegen B Seed 1 0,43 0,61 0,58 0,45 0,50, Seed 2 0,48 0,62 0,51 0,40 0,49. Zum
      Vergleich t5 (gleiche Basis auf beiden Seiten): 0,166 / 0,126. Die Abweichung ist bei verschiedener Basis
      rund dreimal so gross; eine Richtung liefert K8a nicht.
    - **Ungepaarte Differenz zu g2-b41 (5e-05 auf der Urform, -2,00, z -2,55):** +0,48 Punkte. HERLEITUNG, nicht
      gemessen: SE von g2-b41 aus Margin durch z rund 0,78, Differenz-SE rund 1,00, z rund +0,5. Die kleine
      Lernrate hebt den Rueckstand der Urform nicht nachweisbar.
    - **Laufzeit:** Arena 3.177,8 s / 3.215,8 s (7,94 / 8,04 s je Partie), 14 Threads, Zweitmaschine; K8a 716,8 /
      717,9 s, 14 Threads (das Artefakt traegt `gebremst` true bei Nebenlast "keine", ungeklaert); A1 512,3 /
      516,3 s, 16 Threads.
    - **Offen:** `sources.json` von g2-b67 sagt laut Verbindungssitzung "native Inferenz nicht anwendbar",
      waehrend Paritaet und Arena nativ liefen (ungeklaert, nicht nachgelesen).
  - **STUFENWAHL fuer g2-b68 (2026-12-07, nach der Regel oben, VOR A1 und Arena): Stufe a.** Bester Stand je
    Seed, zeilengewichteter Brier R3-R5, n 178.308 Val-Zeilen, Tessa-Val-Satz
    (`towers_val_eval_g2-b44{a,b}s{1,2}.json`, abgelesen mit `tools/chains/entity_g2_b65_remote_pick.py --run`):
    g2-b44a Seed 1 Epoche 2 0,16327, Seed 2 Epoche 1 0,16379, Mittel 0,16353; g2-b44b Seed 1 Epoche 2 0,16448,
    Seed 2 Epoche 2 0,16491, Mittel 0,16470. Abstand 0,00117, knapp ueber der Schwelle 0,001, also entscheidet
    der Brier. `policy_val_loss` an denselben Staenden: a 1,3232 / 1,2855, b 1,2759 / 1,2744 (b besser; nach der
    Regel nicht entscheidend). A1-Quellen: `g2-b44as1_ep2`, `g2-b44as2_ep1`. A1, K8a und t7 wuerden auf der
    Zweitmaschine laufen (`tools/chains/entity_g2_b68_remote.md`). 
  - **OFFLINE-LESUNG g2-b44 gegen g2-b65 (2026-12-07, Hauptmaschine, je am besten Stand; PUNKTWERTE, kein
    Bootstrap-KI gerechnet).** Grundmenge 178.308 Val-Zeilen R3-R5 des Tessa-Val-Satzes, Einheit Brier bzw.
    `policy_val_loss` (`towers_val_eval_g2-b65s{1,2}.json`, g2-b44 wie oben), Seed 1 / Seed 2:

    | Lauf | bester Stand | Brier R3-R5 | minus g2-b65 | `policy_val_loss` | minus g2-b65 |
    | --- | --- | --- | --- | --- | --- |
    | g2-b65 (Basis eingefroren) | ep2 / ep2 | 0,16480 / 0,16534 | | 1,2696 / 1,2678 | |
    | g2-b44a (Basis offen, 0,1-fach) | ep2 / ep1 | 0,16327 / 0,16379 | -0,00153 / -0,00155 | 1,3232 / 1,2855 | +0,0536 / +0,0177 |
    | g2-b44b (Basis offen, 0,01-fach) | ep2 / ep2 | 0,16448 / 0,16491 | -0,00032 / -0,00043 | 1,2759 / 1,2744 | +0,0063 / +0,0066 |

    Lesart: die offene Basis macht den Wert in R3-R5 um rund 0,0015 (a) bzw. 0,0004 (b) besser und die Policy in
    beiden Stufen und beiden Seeds schlechter, bei Stufe a deutlich. Das ist der Fall, den par.5c als "traegt
    nicht" liest; nach dem Nutzer-Entscheid oben haelt das t7 nicht auf. Kein Stand erreicht den Bezug g2-b25sN
    Epoche 2 (0,16076 / 0,16179). **Nebenlesung Minimum:** das Brier-Minimum von g2-b65 liegt in beiden Seeds in
    Epoche 2, nicht in Epoche 1 (Epoche 1 0,16601 / 0,16539). **Maschinenvergleich:** g2-b65 der Zweitmaschine
    hat am selben Stand 0,16479 / 0,16530 (Angabe der Verbindungssitzung), hier 0,16480 / 0,16534; die beiden
    Laeufe desselben Arms liegen 0,00001 bis 0,00004 auseinander.
  - **ERGEBNIS t7 (2026-12-08, gerechnet auf der ZWEITMASCHINE): g2-b68 gegen g2-b28 OFFEN, Vorzeichen positiv.**
    Auswertung `tools/probes/towers_arena_block_summary.py t7 g2-b68` auf der Hauptmaschine, Artefakte
    `evaluations/artifacts/towers_a1_t7_s{1,2}_*`, Bericht der Zweitmaschine
    `tools/chains/entity_g2_b68_report.md`. Margin je Partie B minus A, Grundmenge Arena-Partien, Einheit Punkte,
    SE ueber Bloecke zu 5 Paaren:

    | Seed | n | Margin | SE | z | Punkte A : B |
    | --- | --- | --- | --- | --- | --- |
    | 1 | 200 Paare, 40 Bloecke | +0,66 | 0,87 | +0,75 | 56,97 : 57,63 |
    | 2 | 200 Paare, 40 Bloecke | +1,09 | 1,16 | +0,94 | 56,23 : 57,32 |
    | gepoolt | 80 Bloecke | **+0,87** | 0,72 | **+1,21** | |

    - **Lesung:** die Schwelle z >= 2 ist nicht erreicht, g2-b68 TRAEGT nicht nachweisbar; es ist aber der erste
      Tuerme-Stand der Reihe, der gegen g2-b28 nicht verliert (gepoolt bisher: g2-b41 -2,00, g2-b55 -3,31,
      g2-b57 -4,97, g2-b53 -5,67, g2-b54 -6,95, g2-b67 -1,52; Zahlen aus dem Kopf dieser Datei). **Offene Basis im Spiel (HERLEITUNG, ungepaart):** t7 minus t6 = +0,87 - (-1,52) =
      +2,39 Punkte; mit den zwei gepoolten SE (0,72 und 0,62) als unabhaengig gerechnet SE 0,95, z rund 2,5.
      Beide Arenen liefen auf derselben Maschine gegen denselben Gegner mit denselben Seeds, ein direktes Duell
      g2-b68 gegen g2-b67 gibt es nicht. Die Offline-Lesung oben (Wert leicht besser, Policy schlechter) hat das
      Spielergebnis NICHT vorhergesagt: die Sorge "Policy schlechter, traegt nicht" (par.10, Zusatz zur
      Entscheidungsmetrik von g2-b44) ist im Spiel nicht eingetreten.
    - **Stand und A1:** Quellen `g2-b44as1_ep2` und `g2-b44as2_ep1` (Feld `checkpoint` der Artefakte
      `round_block_posttrain_g2-b68s{1,2}.json`, Angabe der Verbindungssitzung); Paritaet bestanden, nativ in
      Ordnung, Wert-Fusion 512 (`towers_parity_g2-b68s{1,2}_leafeu.json`, hier nachgelesen); Specs g2-b68sN
      bytegleich g2-b28sN (Angabe der Verbindungssitzung). Fruehstopp je Block (Brier Block minus Haupt,
      Val-Pruefhaelfte, n 28.520 bis 33.715 Zeilen je Runde): signifikant nur R1, beide Seeds (-0,00141 und
      -0,00129); Angabe der Verbindungssitzung, nicht nachgelesen.
    - **Je Runde (Netto, B minus A):** Seed 1 R1 -0,12, R2 -0,17, R3 -0,33, R4 +0,53, R5 +0,87 (z +1,43); Seed 2
      R1 -0,26 (z -1,78), R2 +0,26, R3 +0,25, R4 +0,23, R5 +0,93 (z +1,77). R5 positiv in beiden Seeds, einzeln
      nicht signifikant; R1 negativ in beiden Seeds.
    - **Standard-Kennzahlen (Seed 1 / Seed 2, B minus A bzw. A : B):** horizontale Punkte -0,17 / +1,44 (z +3,34);
      vertikale Punkte -0,42 / -0,07; Spezialpunkte -0,12 / -0,03; Strafleisten-Posten -0,22 / +0,42; volle Spalten
      0,99 : 0,96 / 1,03 : 0,99; Spalten >= 4 2,31 : 2,32 / 2,31 : 2,37; Spalten >= 3 3,38 : 3,40 / 3,23 : 3,35;
      maximale Spaltenhoehe 5,70 : 5,68 / 5,70 : 5,65; volle Zeilen 0,12 : 0,12 / 0,10 : 0,11; Zeilenfuellung
      18,21 : 18,09 / 17,93 : 18,26; Spezialfelder belegt 1,50 : 1,36 / 1,40 : 1,38; Strafleiste gesamt
      8,97 : 8,76 / 8,70 : 9,12; Plattenpunkte A minus B +0,12 [-0,59; +0,83] / +0,32 [-0,44; +1,07]. Der
      Spalten-Rueckstand von t6 (volle Spalten 1,02 : 0,85) ist weg. Punkte je Kriterium: Artefakte `*_plate_points*`,
      hier nicht einzeln gelesen.
    - **K8a vorab (n 500 Stellungen je Seed, 100 je Runde, Einheit Anteil anderer Zug):** gesamt 0,532 / 0,476,
      Rauschboden A gegen A 0,200 / 0,168 (Angabe der Verbindungssitzung; R1 am Artefakt nachgelesen: 0,54 gegen
      0,27 und 0,43 gegen 0,16). Praktisch gleich t6 (0,514 / 0,500): K8a trennt die zwei Staende NICHT, die Arena
      trennt sie um +2,39. Das ist ein weiterer Punkt fuer die Validierung der Kennzahl
      (`PREREG_entity_value_metric_validation.md`).
    - **Laufzeit:** Arena 3.174,5 / 3.270,0 s, 14 Threads, 7,94 / 8,17 s je Partie; K8a 731,9 / 711,8 s; exklusiv
      laut Bericht. Das Feld `gebremst` der K8a-Artefakte von t6 und t7 ist FALSCH true: die Sonde setzt es auf
      `bool(args.nebenlast)` (`tools/probes/value_tower_move_divergence.py:570`), jeder nicht leere Text ergibt
      true, auch "keine". Ebenso veraltet: `tools/export_towers_onnx.py:239` traegt fest "native Inferenz nicht
      anwendbar" in die `.sources.json`. Beides nicht korrigiert.
  - **Reihenfolge und Last:** nach der Trainingskette (A1 und Training zugleich sprengen den Speicher). A1 fuer
    g2-b67 beider Seeds, Arena t6, dann A1 fuer g2-b68, Arena t7. Immer nur EINE CPU-Arena zugleich; die
    Kalibrierungs-Arena w7 (eigene Sitzung) reiht sich dazwischen ein. Kosten aus `docs/measured_runtimes.md` laut
    Uebergabe-Notiz (nicht nachgeprueft): A1 792 s allein bis rund 2.700 s gebremst je Seed, Arena rund 68 bis
    71 min je Seed. **Geaendert 2026-12-07:** beide Linien laufen auf der ZWEITMASCHINE statt hier (g2-b67 / t6
    erledigt; g2-b68 / t7 angewiesen, `tools/chains/entity_g2_b68_remote.md`). Auf der Hauptmaschine werden A1 zu
    g2-b67 / g2-b68 und t6 / t7 NICHT gestartet, damit keine Kennung zweimal gerechnet wird.

- **ERGEBNIS g2-b54 (2026-12-07, Koordinator): die kleine Lernrate VERLIERT gegen g2-b28 am deutlichsten.**
  g2-b42asN am besten Stand (128 kalt, Wert-Turm 1,5e-05) plus A1 (freie Bloecke, hartes Ziel, Block-Lernrate
  5e-05), Arena t4, @400, 200 Paare je Seed, Blockgroesse 5, nativ; Auswertung
  `tools/probes/towers_arena_block_summary.py t4 g2-b54`. Einheit Margin je Partie, g2-b54 minus g2-b28, Grundmenge
  Bloecke zu 5 Paaren:
  - Seed 1 (n = 40 Bloecke): -7,02, SE 1,09, z -6,47. Seed 2 (n = 40): -6,88, SE 1,00, z -6,87.
    **Gepoolt (n = 80): -6,95, SE 0,73, z -9,47: VERLIERT** nach der Regel par.9.
  - Netto je Runde (Seed 1 / Seed 2): R1 -0,39 / -0,43, R2 -0,87 / -1,27, R3 -2,64 / -2,06, R4 -1,03 / -1,10,
    R5 -1,13 / -1,66. Ueber alle Runden: vertikal -2,90 / -3,28, horizontal -2,80 / -2,25, Spezialpunkte
    -1,55 / -1,47, Strafleisten-Steine +0,35 / +1,00.
  - Kennzahlen je Partie, g2-b54 gegen g2-b28 (Seed 1; Seed 2): volle Spalten 0,81 gegen 1,06; 0,79 gegen 1,09.
    Maximale Spaltenhoehe 5,59 gegen 5,76; 5,56 gegen 5,70. Spalten >= 4: 2,27 gegen 2,49; 2,24 gegen 2,46.
    Spalten >= 3: 3,25 gegen 3,38; 3,19 gegen 3,42. Volle Zeilen 0,06 gegen 0,13; 0,10 gegen 0,15. Zeilenfuellung
    17,61 gegen 18,55; 17,54 gegen 18,52. Belegte Spezialfelder 1,15 gegen 1,57; 1,16 gegen 1,64. Eigene Punkte
    52,55 gegen 59,56; 51,67 gegen 58,56. Strafleiste gesamt 9,17 gegen 8,81; 9,89 gegen 8,89. Plattenpunkte
    g2-b28 minus g2-b54: +0,96 [0,27; 1,66]; +0,35 [-0,39; 1,10].
  - **Trennungen als Differenz der Arena-Margins (ungepaart gerechnet, SE aus beiden Arenen; dieselben Gegner und
    Startseeds, die Rechnung ist damit eher vorsichtig):** g2-b54 minus g2-b53 = -1,28 (SE 0,98, z -1,3): die
    kleine Lernrate traegt MIT A1 nicht, wie schon ohne A1 (par.5e). g2-b55 minus g2-b54 = +3,64 (SE 1,01,
    z +3,6): der parametrische Kopf allein, bei gleicher Turm-Lernrate, ist der einzige Arm mit klarem Vorsprung
    vor seinem Bezug. g2-b57 minus g2-b54 = +1,98 (SE 1,02, z +1,9): das weiche Ziel allein, knapp unter der
    Schwelle.
  - **Lesung:** alle vier Staende auf der Grundform 128 kalt verlieren gegen g2-b28 deutlicher als die Urform
    g2-b41 (-2,00). Der parametrische Kopf holt davon am meisten zurueck, erreicht die Urform aber nicht.
  - Laufzeit: 4.123,3 / 4.249,6 s Wanduhr, 10,31 / 10,62 s je Partie, 14 Threads, GPU frei, daneben Commits.

- **ERGEBNIS g2-b53 (2026-12-07, Koordinator): der Bezug selbst VERLIERT gegen g2-b28 am deutlichsten.** Grundform
  g2-b38sN Epoche 2 (128 kalt, 5e-05) plus A1 mit freien Bloecken, Paritaet bestanden.
  - **Arena t3** (`towers_a1_t3_s{1,2}_g2-b28s{N}_vs_g2-b53s{N}_s20263101_fixed200.json`; Bauform und Einheit wie
    t1): Seed 1 -6,83 (SE 0,87, z -7,87), Seed 2 -4,50 (SE 0,96, z -4,70), **gepoolt -5,67 (SE 0,66, z -8,64,
    80 Bloecke)**.
  - **Je Runde** (Rundensaldo je Brett, Kandidat minus g2-b28; Seed 1 / Seed 2): R1 -0,55 (z -4,14) / -0,49
    (z -3,80); R2 -0,52 / -0,27; R3 -1,70 (z -4,50) / -0,38; R4 -0,41 / -1,24 (z -2,41); R5 -2,00 (z -4,22) / -1,02
    (z -2,04). In beiden Seeds ueber z 2: Runde 1 und Runde 5.
  - **Sechs Kennzahlen (je Brett, g2-b28 / g2-b53, Seed 1; Seed 2):** Reihen: Fuellung 18,27 / 17,70; 18,16 / 17,65,
    volle Zeilen 0,12 / 0,08; 0,12 / 0,06. Spalten: volle 0,99 / 0,80; 1,07 / 0,81, max. Hoehe 5,70 / 5,54; 5,74 /
    5,57, Teilspalten >= 4 2,40 / 2,24; 2,32 / 2,27, >= 3 3,36 / 3,29; 3,28 / 3,28; vertikale Tiling-Punkte Kandidat
    minus g2-b28 -2,33 (z -5,22); -2,45 (z -4,65), horizontale -1,54 (z -3,34); -1,62 (z -3,61). Strafleiste: gesamt
    8,71 / 9,71; 9,41 / 9,14 (Differenz der Steine +1,00, z 2,21; -0,27). Platten: Endwertung g2-b28 minus g2-b53
    +1,67 [0,90; 2,43]; +1,10 [0,40; 1,81]; Spezialpunkte -1,19 (z -5,17); -1,00 (z -4,87), belegte Spezialfelder
    1,49 / 1,26; 1,50 / 1,24. Eigene Punkte 57,72 / 50,88; 56,80 / 52,30.
  - **Trennung, als Differenz der Arena-Margins gegen denselben Gegner (UNGEPAART, die SE addieren sich
    quadratisch, je 80 Bloecke):** g2-b55 minus g2-b53 = +2,36 (SE 0,96, z +2,5): der parametrische Kopf mit
    parametrischen Bloecken und kleiner Lernrate ist besser als die Grundform. g2-b57 minus g2-b53 = +0,70 (SE 0,97,
    z +0,7): das weiche Ziel ist von der Grundform nicht zu unterscheiden. Welcher Teil davon der Lernrate gehoert,
    sagt erst g2-b54 (Arena t4, siehe "ERGEBNIS g2-b54": g2-b55 minus g2-b54 +3,64, z +3,6).
  - **Lesung:** die Arme der Nacht sind nicht schlechter als ihr Bezug, der Bezug ist schlecht. Alle drei Staende
    mit Wert-Fusion 128 kalt liegen weit hinter g2-b28 und hinter der Urform g2-b41 (512 warm, -2,00, z -2,55);
    der Wechsel auf 128 kalt (par.7, nach den Breiten-Armen par.5b offline entschieden) ist damit in der Arena MIT
    A1 nicht bestaetigt. UNGEPRUEFT: ob die Breite selbst, der Kaltstart oder der fruehe Stand (Epoche 2) traegt;
    eine Arena g2-b41 gegen g2-b53 im selben Aufbau gibt es nicht.
  - **Laufzeit:** 4.088,8 / 4.063,6 s (10,22 / 10,16 s je Partie, 14 Threads, GPU frei, daneben nur Commits).

## par.11 Ort der Hilfskoepfe `points` und `opp_points`: ausgelagert (2026-12-06)

Die Arme g2-b39 / g2-b58 / g2-b12 (nach A1: g2-b59, g2-b60, g2-b61), ihre Paarungen, die Entscheidungsmetrik und
die offenen Festlegungen stehen seit dem 2026-12-06 in `PREREG_entity_aux_heads.md` (bis 2026-12-08
`PREREG_entity_tower_aux_heads.md`; Nutzer-Auftrag: eigene Prereg). Die Vorgeschichte (erste Fassung von g2-b12 und g2-b39, Bau, Kendall, g2-b40) bleibt in par.5b.

## par.12 Rundenbloecke lernen das Rundenergebnis: ausgelagert (2026-12-06)

Der Arm g2-b62, die vierte Zielquelle `d` und die Empfehlung zur Naht stehen seit dem 2026-12-06 in
`PREREG_entity_round_result_heads.md` (Nutzer-Auftrag: eigene Prereg). Hier bleibt nur der Verweis; g2-b49
(Form-Ziel des Hauptkopfs, Quellen `a` bis `c`) bleibt in par.5d.

## par.13 ZURUECKSTELLUNG aller Tuerme-Aeste (Nutzer 2026-12-08)

Nutzer 2026-12-08, nach dem Kosten-Nutzen-Bericht einer Subsitzung und den Ergebnissen t7, w7 / w8 und g2-b45:
*"so wie ich es seh haben die tuerme ihren auftrag nicht erfuellt und es ist auch nicht absehbar dass sie ihn
erfuellen koennen. wir haben noch immer keine ahnung wie wir den value kopf in den griff bekommen. und dann kostet
der turm im self play exorbitant mehr"*, dann *"ich denk das nachtrainieren der rundenkoepfe ist ein guter weg (mit
all den derivaten)"* und als Auftrag: *"stell alle zwei tuerme aeste zurueck"*.

- **Zurueckgestellt (nicht gestrichen, nichts geloescht):** g2-b45 samt A1 als g2-b71 und Arena t8 (par.5c; die
  Anweisung `tools/chains/entity_g2_b71_remote.md` ist ZURUECKGEZOGEN, Kennung g2-b71 und Tag t8 bleiben vergeben),
  g2-b44 Stufe b und jede Wiederholung von g2-b68 / t7, g2-b46, g2-b49 (Form-Ziel des Hauptkopfs, alle Quellen),
  g2-b63 / g2-b64 (lambda 1,0), g2-b56 (schon vorher), der g3-Ast "weiches Ziel plus parametrischer Kopf" in seiner
  Tuerme-Fassung, und die Hilfskopf-Arme g2-b59 bis g2-b61 (`PREREG_entity_aux_heads.md`).
- **Stand der Messungen, auf dem der Entscheid steht:** sechs Tuerme-Staende verlieren mit A1 gegen g2-b28
  (par.10), g2-b68 mit offener Basis ist offen bei +0,87 (z +1,21, 80 Bloecke). Kosten: eine Arena-Partie mit einer
  Tuerme-Seite ist 1,44- bis 1,49-mal so teuer wie mit zwei gemeinsamen Netzen (Angabe des Kosten-Nutzen-Berichts
  aus `docs/measured_runtimes.md`, vom Koordinator nicht nachgerechnet); die Kosten im Self-Play sind NICHT
  gemessen.
- **Was weiterlaeuft, und wo:** die Derivate der Rundenbloecke (parametrischer Kopf, weiches Ziel, Lehrer-Ziel der
  Folgerunde, vierte Zielquelle) am GEMEINSAMEN Netz, registriert in `PREREG_entity_round_result_heads.md` par.10.
  Der Skalen-Befund aus w7 / w8 bleibt in `PREREG_entity_value_metric_validation.md`.
- **g3 wird mit dem gemeinsamen Netz geplant** (Vorschlag des Koordinators: "die Tuerme als Architektur schliessen
  und g3 mit dem Einzelnetz planen", dazu die Stauchungs-Arena am besten Stand von g2-b28 als naechste Messung;
  Nutzer 2026-12-08: *"ja mach das"*). Der Wortlaut des Nutzers fuer die Aeste ist "zurueckstellen", nicht
  "streichen"; so ist es hier eingetragen.
- **Code und Werkzeuge der Tuerme bleiben im Baum** (Netz, Export, native Inferenz samt Wert-Block, Ketten). Eine
  Wiederaufnahme braucht einen neuen Nutzer-Entscheid. **AUFGEHOBEN 2026-12-20 durch par.15.**

## par.14 ABSCHLUSS (Nutzer 2026-12-08)

Nutzer 2026-12-08: *"PREREG_entity_shared_base_towers damit sind wir durch denk ich."* Die Datei wechselt von OFFEN
auf ENTSCHIEDEN; das Verdikt ist das von par.13: kein Tuerme-Stand schlaegt das gemeinsame Netz g2-b28, g3 wird mit
dem gemeinsamen Netz geplant.

- **Was damit NICHT beantwortet ist und offen bleibt, ohne dass hier noch etwas laeuft:** g2-b68 (offene Basis)
  steht bei +0,87 (z +1,21, 80 Bloecke, t7), also weder Gewinn noch Verlust; g2-b45 ist trainiert, A1 (g2-b71) und
  Arena t8 sind nie gefahren (par.5c); die Kosten der Tuerme im Self-Play sind nicht gemessen (par.13).
- **Zurueckgestellte Aeste bleiben zurueckgestellt, nicht gestrichen** (Liste in par.13); eine Wiederaufnahme
  braucht einen neuen Nutzer-Entscheid und dann eine neue Prereg, diese Datei wird nicht wieder geoeffnet.
- **Die allgemeine Frage der Hilfskoepfe lebt weiter** (Nutzer 2026-12-08: *"die prereg
  PREREG_entity_tower_aux_heads ist obsolet in der form, aber nicht als generelle frage"*; Datei seit 2026-12-08
  umbenannt in `PREREG_entity_aux_heads.md`), ebenso die
  Rundenkopf-Derivate (`PREREG_entity_round_result_heads.md`) und der Skalen-Befund
  (`PREREG_entity_value_metric_validation.md`).

## par.15 RUECKBAU des Tuerme-Netzes (Nutzer 2026-12-20, E3)

Nutzer 2026-12-20 (Rueckbauplan `docs/test_review_2026-12-19/dead_arm_removal_plan.md`, Entscheid E3): "Zurueckbauen".
Der "bleibt im Baum"-Satz aus par.13 ist damit aufgehoben, das Verdikt (par.13/par.14: kein Tuerme-Stand schlaegt das
gemeinsame Netz) bleibt unveraendert; die Aeste sind weiter geschlossen, jetzt ohne Code.

- **Entfernt (Python):** `MosaicEntityTowersNet` (`engine/py/entity_towers_net.py`), alle `--towers-*`-Optionen und
  `--entity-architecture` samt Manifest-, Checkpoint- und Resume-Feldern in `train.py`, `tools/export_towers_onnx.py`,
  `tools/towers_freeze_epoch.py`, `tools/probes/towers_parity.py`, `tools/probes/towers_value_swap_check.py`, die
  Tuerme-Teile von Sonden und Tests. Neu: `engine/py/retired_towers.py` (klare Meldung bei einer entfernten Option, einem der
  zehn Tuerme-Rezepte oder einem Tuerme-Checkpoint).
- **Entfernt (Rust):** der Tuerme-Pfad der nativen Inferenz in `engine/src/entity_infer.rs` (`ValueTower`, `HeadSet::Towers`,
  `towers_forward`, Wert-Block); ein ONNX mit Praefix `towers.` wird mit `TOWERS_REMOVED_MSG` abgelehnt. Fixture
  `towers_value_block_mini.onnx` und ihr Erzeuger sind gestrichen.
- **Nicht mehr ladbar:** die zehn Rezepte `entity_g2_b35`, `b42`-`b46`, `b49`, `b51`, `b52`, `b65` (bleiben als Dateien,
  scheitern beim Start mit Hinweis) und die zehn lokalen Tuerme-`.pth` (`g2-b35`, `g2-b38`). Herkunft der Zahlen dieser
  Datei: Manifeste `models/manifest_train_*.json` und Git-Historie.
- **Blieb:** `ParametricMarginLogits` (`engine/py/parametric_margin.py`, seit Schritt 3), `margin_form_*` (lebend in der
  g3-Linie), das Auswertungswerkzeug `tools/probes/arena_block_summary.py` (frueher `towers_arena_block_summary.py`).
- **Umbenennung:** `tools/probes/towers_arena_block_summary.py` heisst jetzt `tools/probes/arena_block_summary.py`; die Nennungen des alten Namens in Preregs und `tools/chains/*.md` (n = 21 Dateien, Grep 2026-12-20) sind Verlaufstext und bleiben.
- **Wiederaufnahme:** nur aus der Git-Historie (Commit des Rueckbaus) plus neuer Nutzer-Entscheid und neue Prereg.
