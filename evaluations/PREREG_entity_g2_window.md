<!-- STATUS: OFFEN | Frage: Aus welchem Fenster (Erzeuger, Klassen, Mengen, Altbestand, Validierung) wird die zweite Generation der Entity-Linie trainiert, und welche Record-Felder muessen vor der Erzeugung im Wheel sein? | Beleg: Fenster entschieden und erzeugt (par.4-4d, par.8); g2-b01 gegen g1-b58 nicht unterlegen, Tessa nicht eingeholt (par.9); ohne Maske haengt der Arena-Stand an der Epochenwahl: g2-b25 (Epoche 7) verliert gegen g2-b01, g2-b28 (Epoche 2) nicht; lambda-Sweep: Wertverfall waechst mit lambda, Beimischung noetig, kein Sweep-Punkt in der Arena von g2-b28 unterscheidbar (0,15 gepoolt z -1,71, 0,5 ein Seed z +1,82); Wertkopf lernt die Trainingspartien auswendig; Wert-Kurve und Auslastungssonde siehe par.5b, par.7b. -->
# Fenster der zweiten Generation (g2) der Entity-Linie

## par.1 Auftrag

Nutzer 2026-12-01: *"waehrenddessen kannst schon ueberlegen welches fenster wir fuer das self play
erstellen, gerne als prereg"*. Haupt-Prereg der Linie: `PREREG_entity_search_generations.md`.

## par.2 Ausgangslage (geprueft bzw. gelesen 2026-12-01)

- **g1-Fenster** (`data/window_entity_g1_k12.txt`, Haupt-Prereg par.6 und par.10.5): 2.000 Dateien,
  1.600 korrigierte v34-b01-Dateien aus dem b09-Fenster (@400) plus 400 Dateien Tessa-Korpus
  (`selfplay_v35-b16-policy-s400`), alle Policy-Traeger; Trainingsanteil 1.850 Dateien mit
  3.609.480 Zustaenden, Val 150 Tessa-Dateien (Haupt-Prereg par.10.9). Kaltstart, Brier-Minimum in
  Epoche 1.
- **DAgger-Korpus** (Haupt-Prereg par.10.17): 2.000 Partien g1 @400, Policy-Ziel und `root_q` von
  Tessa @400, Wertziel Ausgang der g1-Partie; als alleiniger Afterburner-Korpus ohne Wirkung
  (123:127), Wertkopf lernte die Ausgaenge auswendig.
- **Brier je Runde** (Haupt-Prereg par.10.16): g1 liegt in jeder Runde hinter Tessa, der Abstand
  waechst bis R5 (+0,0157); lambda-Profil E (frueh Ausgang, spaet Suchwert) ist auf dem WDL-Kopf im
  Brier besser (par.4e), fuer Ast M nicht uebernommen (par.4j).
- **Warmstart gegen Kaltstart** (Auswertung aller 84 Trainings-Manifeste, Haupt-Prereg par.10.17):
  Kaltstarts haben das Brier-Minimum 19 von 20 Mal in Epoche 1, Warmstarts meist in Epoche 2-7;
  Tessas Wertkopf ist ueber viele Warmstart-Generationen gewachsen.
- **Projektlehren** (Projektgedaechtnis, in dieser Sitzung nicht neu gemessen): Zwei-Klassen-Fenster
  (Policy-Sockel plus wertlastiger Schwarm) seit v20; Policy im Warmstart-Regime frueh gesaettigt,
  Wertkopf datenhungrig; in der v33-Aera war Volumen KEIN Hebel mehr (`PREREG_v33_window.md`
  par.6d); Korpora mit alten Regeln nie wieder ins Fenster; RAM-Grenze rund 5 Mio. Zustaende.

## par.3 Erzeuger und Suche

- **Erzeuger:** das Netz, das nach Ast M feststeht (Ast-M-Netz, wenn es die Uebernahmeregel in M3
  erfuellt, sonst g1). Grund: eine Generation auf einem Kopf, der gleich ersetzt wird, waere
  verschenkt; und die Vorstufe par.6b muss mit demselben Netz laufen.
- **Spec:** Linien-Spec `models/entity_line_tiling_s0.spec.json` (Sims je Knotenart R2 plus Netz-Tiling S0, seit 2026-12-01), der
  Hauptentscheid nach dem Ergebnis von par.6b; Strafleisten-Korrektur und Huelle nach dem Stand von
  Ast H / Ast M (Kruecken der Ast-M-Seite auf 0, sobald gemessen).
- **Streuung wie im DAgger-Rezept** (`models/entity_g1_dagger.recipe.json`): Weg C
  `deviate_prob` 1,0, `tau_argmax_from_move` 1, `start_slot_random_p` 0,15, `tie_mirror_p` 0,5,
  `return_order_random_p` 0,81, `label_rng_split`, eigene Inferenz an.
- **Schwarm wie im v35-Fenster in zwei Unterklassen** (`models/v35_b02.recipe.json`, gelesen
  2026-12-01; Nutzer: *"beim wertschwarm hatten wir ja auch ausfluege und weg c varianten"*):
  `value-deviate` (value-only, Weg C `deviate_prob` 1,0) und `value-excursion` (value-only, Ausflug
  Weg B `excursion_prob` 1,0, KL-Abzweig `excursion_kl_weight` an, `no_root_noise`), dazu
  `excursion_reshuffle`. Im Policy-Sockel Weg C wie oben, keine Ausfluege. Die Wuerfel-Klasse der
  Eroeffnung aus v35 (`policy-dice-v2-r1`) offen, siehe par.8.

## par.4 Klassen und Mengen (Vorschlag, HERLEITUNG)

- **Policy-Klasse (Sockel):** 4.000 Partien mit dem Hauptentscheid aus par.6b; Policy- und
  Wertziele. Kosten: g1 allein 2,96 s je Partie bei 10 Threads und @400 (Haupt-Prereg par.10.15),
  also rund 3,3 h (Hochrechnung; mit 565 Sims am Hauptentscheid eher mehr).
- **Wert-Schwarm (nur wenn par.6b ihn traegt):** 4.000-8.000 Partien mit kleinerem Hauptentscheid,
  Policy maskiert, nur Wertziele (Ausgang bzw. Rest-Margin bei Ast M; `root_q` nur, wenn die
  Beimischung in M5 traegt). Begruendung: der Wertkopf ist der Engpass (par.10.16, par.10.17).
  Faellt par.6b so aus, dass die Suche erst ab hohen Sims vor dem Netz liegt, entfaellt der
  Schwarm-Anteil von `root_q`, die Ausgaenge bleiben nutzbar.
- **Altbestand:** das g1-Fenster vollstaendig (korrigiert nach K1/K2, gleiche Regeln) als
  Policy-Traeger, weil Tessas und v34-b01s Policy-Ziele noch staerker sind als die des Erzeugers;
  ueber die Generationen wird der Anteil per A/B "Fenster mit gegen ohne aelteste Aera"
  (Val-Brier je Runde, externer Val-Satz) abgebaut.
- **DAgger-Korpus:** als Policy-Traeger mit (Tessa-Ziele auf Stellungen des Schuelers), Wertziele
  aus den g1-Partien; offen, siehe par.8.
- Groesse (HERLEITUNG): 3,6 Mio. (g1-Fenster) + rund 0,75 Mio. (4.000 Partien zu rund 190 Zustaenden)
  + Schwarm; die RAM-Grenze von rund 5 Mio. Zustaenden erzwingt beim Schwarm entweder kleinere
  Mengen oder das Abtrennen eines Teils des Altbestands.

**ENTSCHIEDEN 2026-12-02 (Nutzer), ersetzt die Mengen oben:** *"6000 sockel spiele -> 2000 tessa und 4000 g1,
20000 schwarm spiele -> 8000 g1, 8000 tessa, 4000 v34. dann bekommt der value head 26k spiele"*, dazu *"du kannst
die self plays so oder so machen. dann haben wir bereits puffer fuer die verdopplungskurven"*.

| Quelle | Sockel (Policy + Wert) | Schwarm (nur Wert) | Bestand nutzbar | neu zu erzeugen |
| --- | --- | --- | --- | --- |
| Erzeuger der Generation ("g1" im Wortlaut) | 4.000 | 8.000 | 0 | 12.000 |
| Tessa (v35-b16) | 2.000 | 8.000 | 2.500 (250 Trainingsdateien; die 1.500 Val-Partien bleiben draussen) | rund 7.500 |
| v34-b01 | - | 4.000 | 16.000 (davon Schwarm deviate/excursion 8.000) | 0 |

Bestand gezaehlt 2026-12-02 aus `data/window_entity_g1_k12_{train,val}.txt` (Dateien je Klasse, 10 Partien je
Datei). Groesse (HERLEITUNG): 26.000 Partien zu rund 195 Zustaenden (g1-Fenster: 3.609.480 / 18.500) = rund
5,1 Mio. Zustaende, mit duennen Policy-Zielen rund 2,37 KB je Zustand = rund 12 GB; Spitzenbedarf von train.py
nicht gemessen. **Die Mengen werden voll erzeugt**; die Verdopplungskurve (par.7b) laeuft auf Teilmengen davon
als MESSUNG mit (Puffer), nicht als Stopp-Regel der Erzeugung. **Offen, Lesart des Koordinators (nicht vom Nutzer
bestaetigt):** (1) "g1" = der Erzeuger dieser Generation, also der M3-Kandidat `entity-marginlam03a1`, falls M3
besteht; (2) die 4.000 v34-Partien kommen aus den bestehenden Schwarm-Klassen deviate/excursion (je 2.000); die
v34-Policy-Klassen fallen damit aus dem Fenster; (3) die neuen Tessa-Partien werden mit dem korrigierten Motor
(K1-K12) und der Tessa-Spec erzeugt; ihre Erzeugung haengt nicht an M3 und kann davor laufen.

## par.4b Sims der Tessa-Erzeugung (registriert 2026-12-02, VOR dem Lauf; Nutzer: *"ja bereit sie vor. muessen nur
vorher checken welche sim anzahl sinn macht"*)

**Frage:** mit wie vielen Sims spielt der Tessa-Schwarm (8.000 Partien, nur Wertziele)? Der Sockel bleibt beim Bestand
@400 (`v35-b16-policy-s400`, 2.500 Trainingspartien decken die 2.000). Warum die Frage traegt: das Wertziel der Linie
mischt den Wurzelwert der Erzeugersuche bei (lambda 0,3, Wertziel par.10.35); ist die Suche beim Wert schlechter als
das rohe Netz, lernt der Kopf Rauschen. Praezedenz `PREREG_v35_window.md` par.11d (Erzeuger v34-b01, 2D): @100 war die
Suche in R1 signifikant SCHLECHTER als das Netz und in R2/R3 nicht besser, @400 ab R2 klar vorn, R1 auch @400 nicht
signifikant (-0,0002).

**Lauf:** `models/entity_g2_tessa.recipe.json`, Klassen `sims-probe-s100/-s200/-s400`: Einstellung des Schwarms
value-deviate (value_only, Weg C, deviate_prob 1,0), Erzeuger Tessa mit der Erzeugungs-Spec des Tessa-Korpus
(`models/v35_generation.spec.json`), je 200 Partien (20 Dateien), gleiche Seeds 20268100, aktuelles Wheel (K1-K12),
Ausgabe `data/probe_tessa_sims/`, Kette `tools/chains/entity_g2_tessa_sims_probe.ps1`. Auswertung
`tools/checkpoint_val_eval.py` Block `root_q_compare` mit dem rohen Netz `alphazero_v35-b16_brierbest.pth` (Manifest
`models/manifest_train_v35-b16_20261009_041044.json`), je Stufe als Klasse; Artefakt
`evaluations/artifacts/tessa_sims_probe_rootq.json`.

**Messgroesse:** je Stufe und Runde 1-4 diff = Brier(rohes Netz) minus Brier((root_q+1)/2) auf identischen Zustaenden,
positiv = Suche besser; Grundmenge die Zustaende der Stufe mit root_q_mask > 0 und bekanntem Ausgang; Einheit Brier je
Zustand; CI Datei-Bootstrap (20 Dateien je Stufe). Mitberichtet: Runde 5, Kosten je Partie je Stufe (Manifest).

**Regel (vor dem Lauf):** gewaehlt wird die KLEINSTE Stufe, bei der R2, R3 und R4 je signifikant positiv sind und R1
nicht signifikant negativ. Abweichung von der Regel der Stammdatei par.6b (dort alle Runden 1-4 positiv), weil nach
der Praezedenz auch @400 in R1 nicht signifikant vorn lag und die strenge Fassung keine Stufe waehlen wuerde. Erfuellt
keine Stufe die Regel: @400 (Praezedenz v35-b02). Liegt die gewaehlte Stufe unter 400, folgt vor der Massen-Erzeugung
die Staerkepruefung par.7d Punkt 1 (kleine gepaarte Arena Schwarm-Stufe gegen @400, gleiches Netz; Start nur mit dem
Nutzer).

**Ergebnis (2026-12-02, Koordinator):** 3 x 200 Partien, je Stufe 20 Dateien, Wanduhr 421,6 / 614,3 / 977,7 s, also
2,11 / 3,07 / 4,89 s je Partie @100 / @200 / @400 (10 Threads, Maschine sonst frei; Lauf-Manifeste in
`data/probe_tessa_sims/`). Auswertung `tessa_sims_probe_rootq.json` (200,9 s; Exit 3 = Selbstpruefung FAIL, erwartet:
anderer Val-Satz als im Training, Policy-Breite 414 gegen 415; das Netz laedt vollstaendig, 7 ueberzaehlige
Schluessel = stillgelegte Koepfe). Grundmenge je Stufe die Zustaende mit root_q_mask > 0 und bekanntem Ausgang,
Einheit Brier je Zustand, diff = Netz minus Suche (positiv = Suche besser), CI Datei-Bootstrap ueber 20 Dateien:

| Stufe | R1 | R2 | R3 | R4 | R5 (Bericht) |
| --- | --- | --- | --- | --- | --- |
| @100 (n 6.233 / 6.535 / 6.291 / 5.756 / 4.105) | +0,0038 [-0,0054; +0,0115] | +0,0080 [-0,0020; +0,0156] | **+0,0133** [+0,0059; +0,0198] | **+0,0130** [+0,0074; +0,0188] | +0,0183 |
| @200 (n 6.154 / 6.521 / 6.278 / 5.687 / 4.149) | +0,0014 [-0,0062; +0,0079] | +0,0044 [-0,0043; +0,0127] | **+0,0124** [+0,0059; +0,0181] | **+0,0140** [+0,0088; +0,0194] | +0,0180 |
| @400 (n 6.217 / 6.448 / 6.244 / 5.655 / 4.128) | -0,0029 [-0,0100; +0,0032] | +0,0022 [-0,0060; +0,0102] | +0,0046 [-0,0011; +0,0106] | **+0,0164** [+0,0110; +0,0219] | +0,0280 |

- **Nach der Regel erfuellt keine Stufe** (R2 nirgends signifikant positiv) -> **@400** (Praezedenz v35-b02).
- Mitzulesen: die Praezedenz wiederholt sich fuer Tessa NICHT. @100 ist die Suche in R1 nicht schlechter als das Netz
  (v34-b01 damals -0,0103 signifikant), und R3 ist @100/@200 signifikant vorn, @400 nicht. Die Stufen sind aber NICHT
  gepaart: jede Stufe bewertet ihre eigenen Stellungen, und die @400-Partien haben schwerere (das rohe Netz liegt dort
  in R4 bei 0,185 gegen 0,163 @100). Mit 20 Dateien je Stufe ist die Aufloesung gering (CI-Breite rund 0,015 in R2).
  Der Befund spricht nicht gegen kleinere Sims beim Wert, belegt sie aber auch nicht; die Staerkepruefung par.7d
  (spielt der Schwarm schwaecher?) ist dafuer nicht gelaufen.

**Divergenz Netz gegen Suche (Nachtrag 2026-12-02, Nutzer: *"mir fehlt die aussage wie oft und wie weit netz von
suche divergieren"*; Messgroessen Stammdatei par.6b "Haeufigkeit grosser Unterschiede"):** Werkzeug
`tools/probes/net_search_divergence.py` (neu), Artefakt `tessa_sims_probe_divergence.json`, 99,7 s (GPU plus 6
Threads). Grundmenge die Such-Entscheide der Vorstufe (n = 28.920 / 28.789 / 28.692 @100 / @200 / @400), Pruefungen
gruen (Zeilenzuordnung Record zu Cache, root_q, Runde: 0 Abweichungen). Einheit Anteil der Entscheide bzw. nats.

| Stufe | Anteil |Suche - Netz| > 0,10, reiner Sucheffekt (`root_win_p`), R1 / R4 / alle | dasselbe mit `root_q` (Korrekturen, Kalibrierung), alle | argmax Suchpolicy != argmax Prior (Ersatz fuer den gespielten Zug) | KL(Suche||Prior) Median |
| --- | --- | --- | --- | --- |
| @100 | 2,3 % / 20,5 % / 12,8 % | 24,9 % | 43,1 % | 0,38 |
| @200 | 2,9 % / 25,2 % / 15,2 % | 27,7 % | 48,2 % | 0,58 |
| @400 | 4,0 % / 28,0 % / 17,1 % | 30,3 % | 51,3 % | 0,73 |

Lesart: die Abweichung waechst mit jeder Verdopplung weiter, auch von @200 nach @400; bei @400 ist keine Saettigung
sichtbar (ob die zusaetzliche Abweichung Information oder Rauschen ist, trennt diese Messung nicht; eine Stufe @800
fehlt). In R1 ist die Suche fast das Netz (reiner Sucheffekt 2-4 %), waehrend `root_q` dort bei 21-25 % der
Entscheide um mehr als 0,10 abweicht: die von Hand gesetzten Korrekturen verschieben den Wurzelwert in R1 weit mehr
als die Suche. Grenzen: die Zugwahl-Groesse vergleicht das verbesserte Policy-Ziel, nicht den gespielten Zug; die
Stufen sind nicht gepaart; Tessas Netz hat keinen Ausgang fuer die K2-Aktion `dome_stack_stop` (3.806 Entscheide
fallen aus Zugwahl und KL heraus, Knotenart stack_sub stark ausgeduennt); Record-`policy` und Policy-Ziel im Cache
weichen auf 73.373 Zeilen um mehr als 2e-3 ab (max. 0,49), Ursache nicht geklaert (das Werkzeug nutzt die
Record-Policy).

## par.4c Staerkeabstand Tessa @100 gegen @400 (registriert 2026-12-02, VOR dem Lauf; Nutzer: *"irgendwie ist die
aussage zur sims vorstufe schwach. mit 100 sims sind wir ueberall besser lt. brier. aber wir wissen nicht ob es
gleichwertig spielt oder nicht"*, dann *"ja, staerkearena zuerst"*)

**Frage (par.7d Punkt 1):** spielt Tessa @100 so stark wie @400? Die Vorstufe par.4b misst nur, ob der Wurzelwert
die Partie besser vorhersagt als das rohe Netz; der Wertkopf lernt aber den Ausgang UNTER der Spielweise des
Schwarms. **Lauf:** `tools/paired_gating.py`, Seite A = Tessa @400 (Referenz), Seite B = Tessa @100, Modell beidseits
`alphazero_v35-b16_brierbest.onnx`, Spec beidseits `models/v35_generation.spec.json` (wie die Erzeugung, Runde 5 per
Netz @400 auf beiden Seiten), Env wie das Rezept (`MOSAIC_STACK_DRAW_RESEARCH=1`, `MOSAIC_SINGLE_PASS_OTHER_VAL=1`,
`MOSAIC_R5_NET_SOLVER=0`), c_puct 1,5, Blockgroesse 5, Deckel 100 Paare, SPRT p0 0,50 gegen p1 0,65, Seed 20268200,
`--log-games`, Kette `tools/chains/entity_tessa_strength_then_m3.ps1` (danach M3, Wertziel par.10.37). Ohne
Weg C und ohne Rauschen der Erzeugung (Arena-Einstellung); gemessen ist die Spielstaerke der Suche, nicht die
Stellungsverteilung des Schwarms.

**Regel (vor dem Lauf, Schwelle aus par.7d):** der Schwarm darf @100 spielen, wenn die gepaarte Margin-KI
(Block-Ebene, Punkte je Partie, B minus A) ganz ueber -3 liegt UND der SPRT nicht auf H1 (Referenz @400 deutlich
besser) endet. Sonst bleibt es bei @400 (par.4b). Bericht: Siegquote, Margin, die sechs Standard-Kennzahlen je Seite.
Punkt 2 von par.7d (Zugqualitaet per Neusuche) ist nicht Teil dieses Laufs. Die Erzeugung auf der zweiten Maschine
darf unabhaengig davon mit @400 laufen (Nutzer: *"auf der anderen maschine kann ich ja die erzeugung dennoch laufen
lassen. schadet nicht"*).

**Ergebnis (2026-12-02, Koordinator):** Artefakt `paired_tessa_s400_vs_s100_s20268200.json`, Wanduhr 296 s
(5,9 s je Partie, 10 Threads, Maschine sonst frei). SPRT-Ende auf H1 nach 25 Paaren (LLR +3,05): @400 gewinnt 37 von 50
Partien (13 Paare A-Sweep, 1 B-Sweep, 11 Splits). Gepaarte Margin B minus A: -11,96 Punkte je Partie, Block-SE 2,05
(5 Bloecke zu 5 Paaren, Grundmenge Paare, Einheit Punkte je Partie), KI [-15,97; -7,95] ganz unter -3; mittlere Punkte
66,46 gegen 54,50. **Nach der Regel bleibt der Schwarm @400.** Einschraenkung: nur 5 Bloecke, die Normal-KI ist
damit optimistisch schmal; der Abstand zur Schwelle (rund 9 Punkte) ist aber gross. Die sechs Standard-Kennzahlen
(`tools/probes/arena_column_probe.py`, `tools/plate_points_from_arena.py` auf den Logs) sind NICHT gerechnet, weil
direkt danach M3 die Maschine belegt (Exklusivitaet). **Nachtrag nach M3** (Artefakte
`arena_columns_paired_tessa_s400_vs_s100_s20268200.json`, `plate_points_paired_tessa_s400_vs_s100_s20268200.json`,
n = 50 Partien je Seite): @400 / @100 Punkte 66,5 / 54,5, volle Spalten 1,16 / 1,04, Spalten >= 4 2,50 / 2,34,
lange Reihen 3,18 / 3,26, Strafpunkte 7,46 / 7,54; gepaart (@400 minus @100) Platzierung +10,5 KI [+7,0; +14,0],
Platten +0,9 [-0,9; +2,7], Strafleiste -0,1 [-2,1; +2,1]. Der Abstand sitzt fast ganz in der Platzierung, kein
Kriterium einzeln signifikant. **Nebenbefund (Agent, Koordinator am Record nachgeprueft):** der echte Wert-Schwarm
sucht auch Runde 5 nur mit den Basis-Sims (`self_play.rs:6291-6293`: der PCR-Billigzweig umgeht `r5_net_sims`; alle
1.458 Such-Records der ersten @100-Datei der Vorstufe tragen Budget 100); in dieser Arena spielte @100 Runde 5
dagegen mit 400. Der echte Schwarm @100 waere also noch schwaecher; das Urteil wird dadurch nur fester. **Lesart (Nutzer 2026-12-02):** die Arena
beantwortet nur, wie viel schwaecher @100 ist; massgeblich fuer den Schwarm ist, ob @100 auf den eigenen Stellungen
dieselben Zuege waehlt wie @400 (Self-Play mit argmax, Zugvergleich; geplant nach M3, par.7d Punkt 2).

## par.4d Information oder Rauschen: @400 gegen @800 auf denselben Stellungen, dazu Zugvergleich (registriert
2026-12-02, VOR dem Lauf; Nutzer: *"dann mach auch eine messung mit 800 und untersuche ob es rauschen oder echte info
ist"*)

**Frage:** die Divergenz Suche gegen Netz waechst bis @400 weiter (par.4b, Nachtrag). Ist die zusaetzliche Abweichung
Information (der Wert sagt den Ausgang besser vorher) oder Rauschen? **Aufbau gepaart:** ein Schueler (Tessa @100,
argmax ab Zug 1, ohne Wurzelrauschen und ohne Weg C, Spec mit Runde 5 @100) spielt 100 Partien; auf DENSELBEN
Stellungen sucht ein Lehrer Tessa einmal @400 und einmal @800 (DAgger-Pfad, Zugverlauf gleich, die Auswertung prueft
Zustand fuer Zustand). Rezept `models/entity_g2_tessa_move_agreement.recipe.json` (Klassen agree-s100, agree-s100-t400,
agree-s100-t800, Seeds 20268300), Kette `tools/chains/entity_tessa_move_agreement.ps1`, Record-Felder `played_action`
und `teacher_action` hinter `MOSAIC_RECORD_PLAYED_ACTION=1` (gebaut 2026-12-02). Lehrer-Spec
`models/v35_generation.spec.json` mit `r5_net_sims` 400 in BEIDEN Lehrerlaeufen: Runde 5 ist damit die Kontrolle
(gleiche Sims, Unterschiede nur aus dem Zufallsstrom der Suche).

**Messgroessen:** (1) `tools/probes/sims_information_check.py`: je Runde Brier des Wurzelwerts gegen den Ausgang
(`root_win_p` = reiner Sucheffekt, `root_q` = mit Korrekturen), @400 gegen @800 GEPAART je Stellung, diff =
Brier(@400) - Brier(@800); dazu wie weit sich der Wert bewegt und wie oft der Lehrer-Zug gleich bleibt. (2)
`tools/probes/swarm_move_agreement.py` fuer @100 gegen @400 und @100 gegen @800: Uebereinstimmung des gespielten Zugs,
Top-3, Wertverlust. Grundmenge Lehrer-Records mit mehr als einer Aktion und bekanntem Ausgang; Einheit Brier bzw.
Anteil je Stellung; CI Datei-Bootstrap (10 Dateien, 1000 Ziehungen, Seed 20261201).

**Lesart (vor dem Lauf):** Information, wenn diff in mindestens einer der Runden 2-4 signifikant positiv ist und in
keiner signifikant negativ; Rauschen, wenn sich der Wert bewegt (Anteil |Delta| > 0,05 deutlich ueber dem der
Kontrolle R5), der Brier aber nirgends besser wird; dazwischen "nicht aufgeloest" (100 Partien, 10 Dateien:
geringe Aufloesung, HERLEITUNG). Kein Entscheid fuer die laufende Tessa-Erzeugung (@400 bleibt); der Befund geht
in die Sims-Wahl der eigenen Erzeugung (Stammdatei par.6b) ein.

**Ergebnis (2026-12-02, Koordinator):** Laeufe agree-s100 / -t400 / -t800, je 100 Partien, Wanduhr 238 / 733 / 963 s
(Manifeste in `data/probe_tessa_agreement/`, 10 Threads, Maschine sonst frei). Identitaetspruefung gruen: 100 Partien,
15.375 gespielte Zuege gleich in Lauf ohne und mit Lehrer. Artefakte `tessa_move_agreement_s100_vs_s400.json`,
`..._s100_vs_s800.json`, `tessa_sims_information_400_vs_800.json` (27 s; erster Lauf mit falschem Laufzeit-Block,
time.time statt time.monotonic, behoben und neu gerechnet, Zahlen gleich).

(1) **@400 gegen @800 auf denselben Stellungen** (n = 14.293 Stellungen; Brier-Differenz Brier(@400) - Brier(@800),
positiv = @800 besser, Datei-Bootstrap ueber 10 Dateien):

| Runde | n | diff `root_win_p` | diff `root_q` | Wert bewegt > 0,05 | gleicher Lehrer-Zug |
| --- | --- | --- | --- | --- | --- |
| R1 | 3.075 | +0,00022 [-0,00008; +0,00053] | +0,00034 | 0,0 % | 82,1 % |
| R2 | 3.221 | +0,00028 [-0,00024; +0,00079] | +0,00034 | 0,1 % | 80,6 % |
| R3 | 3.082 | +0,00024 [-0,00023; +0,00077] | +0,00034 | 0,3 % | 79,6 % |
| R4 | 2.848 | **+0,00120** [+0,00033; +0,00195] | **+0,00128** | 1,2 % | 77,8 % |
| R5 (Kontrolle) | 2.067 | 0 (exakt) | 0 | 0,0 % | 100 % |
| alle | 14.293 | **+0,00040** [+0,00011; +0,00065] | **+0,00048** | 0,3 % | 83,0 % |

- **Nach der Regel: Information.** R4 ist signifikant positiv, keine Runde negativ. Die Kontrolle R5 (gleiche Sims
  in beiden Lehrerlaeufen) ist bitgleich: es gibt keinen Zufallsanteil zwischen den Laeufen, jeder Unterschied in R1-R4
  kommt aus den zusaetzlichen Sims.
- Groesse: klein. Der Wert bewegt sich von @400 nach @800 kaum (|Delta| > 0,05 bei 0,3 % der Stellungen), wird dabei
  aber im Mittel besser; der Zug aendert sich bei 17 % der Stellungen (R4 22 %). Die grosse Divergenz Suche gegen Netz
  aus dem Nachtrag oben ist bei @400 also schon fast ganz erreicht; @800 verfeinert.
(2) **Zugvergleich** (n = 14.265 Entscheide, gespielter Zug von @100 gegen den Zug des Lehrers): @100 waehlt denselben
Zug wie @400 in 67,8 % [67,5; 68,2] (R1 69,2 / R4 65,6 / R5 70,3 %), wie @800 in 62,8 % [62,2; 63,3]; unter den Top-3
(nach Lehrer-Q) 87,7 bzw. 86,5 %; mittlerer Wertverlust nach Lehrer-Bewertung 0,0071 bzw. 0,0090 (Einheit
Suchwert in [0,1], kein reines P(Sieg)). Das bestaetigt die Arena par.4c von der Zugseite: @100 spielt rund ein
Drittel der Entscheide anders als @400. Sechs Standard-Kennzahlen: entfallen (Sonde ueber Records, keine Arena-Partien
zwischen zwei Einstellungen; die Staerke steht in par.4c).

## par.5 Training

Warmstart vom Erzeuger (nicht kalt; Grund par.2), Rezept wie g1 bis auf den Kopf (Ast M) und die
Epochenzahl; Auswahl nach Brier, zusaetzlich Epochen-Checkpoints (`--save-epoch-models`).

**Vorbereitet 2026-12-03 (Nutzer: *"bereite mal b01 vor, geh aber davon aus dass nicht alle self plays im data
ordner dann zu verwenden sind"*), nichts gestartet:** Rezept `models/entity_g2_train.recipe.json` (Klasse `base`,
wie `entity_margin_booked.recipe.json` lam03booked, geaendert nur Fenster, `--load g1-b58`, Val-Split) und
Fensterliste per `tools/build_window_entity_g2.py` -> `data/window_entity_g2.txt`: explizite Liste mit Sollzahl je
Klasse (Abbruch bei Abweichung), 2.600 Dateien = Erzeuger 1.200 (Sockel 400, Schwarm 800), Tessa 1.000 (Sockel 200
von 250 ohne die 150 Val-Dateien, seed-gezogen, Schwarm 800), v34-b01 400 (je 200 aus value-deviate/value-excursion `-k12`, seed-gezogen).
Nicht im Fenster: `*-nodev`, `value-plain`, DAgger, v34-Policy-Klassen. Gesetzt als VORSCHLAG, offen beim Nutzer:
(a) ~~Tessa-Sockel voll 2.500~~ ENTSCHIEDEN (Nutzer 2026-12-03: *"wir nehmen nur 2000 tessa partien"*): 2.000, Fenster
26.000 Partien; (c) ~~Epochen 4 wie g1~~ ENTSCHIEDEN (Nutzer 2026-12-03: *"g2-b01 mit 8 Epochen, alle anderen Arme mit der Zahl,
die b01 zeigt (voraussichtlich 4), lr_t_max ueberall fest auf 12"*): g2-b01 trainiert 8 Epochen; die uebrigen Arme der
Tabelle par.5b bekommen die Epochenzahl des Brier-Minimums von g2-b01 (Epochen-Checkpoints); `lr_t_max` 12 in allen
Armen, damit die ersten Epochen jedes Arms dieselbe LR-Kurve haben wie g2-b01. Early Stopping (Patience 5, beide
Koepfe, `train.py`) bleibt an und kann g2-b01 vor Epoche 8 beenden;
(d) g2-b01 hat ohne A1-Nachtraining keine Rundenbloecke, der Erzeuger spielt mit ihnen (`_leafeu`), fuer das Tor
par.9 also A1 vorher (A1 ist Standardschritt jedes Arms, Punkt e); (e) ~~Namensregel je Seed gegen Armtabelle~~ ENTSCHIEDEN (Nutzer
2026-12-03: *"dann machen wir bei gleichem netz aber anderem seed g2-b01s1"*): die Nummern der Tabelle par.5b sind
Arme, Seeds bekommen das Suffix `s1`/`s2` (`g2-b01s1`, `g2-b01s2`; `docs/generation_naming.md`); das
A1-Nachtraining ist Standardschritt jedes Arms, `g2-bXXsN` ist das Modell nach A1, der Stand davor heisst
`g2-bXXsN_p` (Nutzer 2026-12-03: *"ich dachte nachtraining mit a1 ist nun das standardrezept?"*, *"nenn in _p. das
reicht"*; vorher kurz als eigener Arm g2-b15 gefuehrt, Nutzer ebenfalls 2026-12-03, ersetzt *"nachtraining wird dann g2-b01"*: *"jeder arm bekommt eine b nummer, das nachtraining mit
den seeds bekommt dann den s suffix. dann bleibt es konsistent"*; `docs/generation_naming.md`). **ENTSCHIEDEN (Nutzer 2026-12-03: *"val split ueber die erzeuger
partien"*):** Val-Split nach par.6 aus den Erzeuger-Partien, im Rezept 40 Dateien `selfplay_g1-b58-policy_` (val_frac 0,0154 von 2.600); die
150 Tessa-Val-Dateien bleiben ausserhalb des Fensters als fester externer Val-Satz.
**Policy-Maske auf dem Schwarm (ENTSCHIEDEN, Nutzer 2026-12-03: *"Ja, ueber Manifest maskieren"*):** das Rezept setzt
`MOSAIC_IGNORE_POLICY_TARGET_VALID=1`, damit greift die value_only-Markierung `policy_target_valid=false` der
Schwarm-Records nicht (`corpus_dataset.py:2061`), und die Policy lernte auf allen 26.000 Partien statt wie in par.4
auf den 6.000 Sockel-Partien (g1 genauso: g1-b03 mit Manifest "jede Fensterdatei traegt", g1-b56 ohne Manifest).
Korrektur ueber das Traeger-Manifest `data/policy_carrier_manifest_entity_g2.json` (Praefixe der drei Sockel-Klassen,
`corpus_dataset._is_policy_carrier`); die Datei-Bloecke sind traegeragnostisch, die Maske kommt beim Zusammenfuegen
(`build_cache_incremental.py:117`, `merge(..., mask_parts=...)`), schon gebaute Bloecke bleiben gueltig. Der Arm g2-b02
(Sockel ohne Weg C) braucht ein eigenes Manifest mit den `-nodev`-Praefixen.
**Gegenbefund und Pruefweg (Nutzer 2026-12-03: *"vielleicht war es absicht weil wir draufgekommen sind dass die
policy nicht wirklich gesaettigt hat"*, dann *"aber das koennen wir uns ja noch immer ansehen mit der verdopplung"*):**
das Unmaskieren war die b16-Lehre (`PREREG_v35_window.md` Tabelle Zeile 1195-1197: b10 Schwarm als Traeger +6,22,
b16 alle 1.600 Dateien Traeger +6,63, beide SPRT-Stopp; Zeile 1219-1221: Policy-Val steigt monoton, der Kopf hat mehr
Kapazitaet als die Traegerdateien fuellen; uebernommen in `PREREG_entity_search_generations.md` Zeile 353-354). Die
Maske bleibt fuer g2-b01 vorerst gesetzt; ob die Policy auf 6.000 Sockel-Partien satt ist, liest die Verdopplungskurve
par.7b (Policy getrennt vom Wert). Ist sie nicht satt, ist "Schwarm als Policy-Traeger" der naechste Arm (Rezept ohne
`MOSAIC_CARRIER_MANIFEST`; nur neues Zusammenfuegen der Bloecke, kein Neubau).

## par.5b Geplante Arme des g2-Trainings (angelegt 2026-12-03; Nutzer: *"leg mir mal bitte alle geplanten g2-b nummern an, damit wir bereits abschaetzen koennen was wir alles zu tun haben in g2"*)

PLAN, nichts davon trainiert. Die Nummern sind eine Vergabe des Koordinators zur Uebersicht; Reihenfolge und Umfang
entscheidet der Nutzer. Jeder Arm aendert EINE Sache gegen g2-b01 und bekommt seine Regel vor dem Lauf in der
genannten Quelle. Gesammelt aus Stammdatei par.6c (Wiedervorlagen), par.4m, par.9b R3, Wertziel-Prereg (Schluss),
diesem Fenster und `PREREG_entity_deviation_excursion_benefit.md` ("Weg-C-Prereg").

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| ~~g2-b01~~ | Basis: Fenster par.4 (26.000 Partien), Warmstart vom Erzeuger g1-b58, Wertziel lam03, Epochen-Checkpoints | Kandidat der Generation; Tor und Fortschrittsmarke par.9 | Erzeugung, Netz-Audit (Stammdatei par.6c Nr. 9) | par.5 |
| g2-b02 | Sockel des Erzeugers ohne Weg C (`policy-nodev`, `policy-dice-v2-r1-nodev`) | bringt Weg C im Sockel etwas (Policy, Wert, Arena)? | 4.000 Partien ohne Weg C | Weg-C-Prereg par.5 |
| g2-b03 | `value-plain` an Stelle von value-excursion | bringt der Ausflug dem Wertkopf etwas? | Klasse `value-plain` (Arbeitsname; 4.000 Partien auf der zweiten Maschine eingetaktet, Nutzer 2026-12-03) | Weg-C-Prereg par.6 |
| g2-b04 | `value-plain` an Stelle von value-deviate | bringt Weg C im Schwarm dem Wertkopf etwas? | wie g2-b03 | Weg-C-Prereg par.6 |
| g2-b05 | Wertziele vor der Abweichstelle maskiert | faellt die gemessene Verschiebung (-3,84 Punkte) ins Gewicht? | Abweichstelle je Partie (Zaehlregel offen) | Weg-C-Prereg par.7 K2 |
| g2-b06 | ohne die Wuerfel-Klasse | Effekt der Wuerfel-Klasse, auch die Reaktion auf eine ungewohnte Eroeffnung | Arena mit Wuerfel-Seite (ungeprueft) | Stammdatei par.6c, par.8 Nr. 5 |
| g2-b07 | die aelteste Aera (4.000 Schwarm-Partien von v34-b01, par.4) ERSETZT durch gleich viele Schwarm-Partien des Erzeugers | traegt der Altbestand noch, bei gleicher Menge? | Ersatzpartien des Erzeugers (siehe unten) | par.3, par.8 Nr. 2 |
| g2-b08, g2-b17, g2-b18, g2-b27 | lambda-Sweep OHNE Traeger-Maske, 8 Epochen (umgestellt 2026-12-03, Absatz unten): 0,15 (b08) / 0,5 (b17) / 0,7 (b18) / 1,0 (b27, reiner Ausgang), der Punkt 0,3 ist g2-b25 (vorher g2-b01); je Stufe ein eigener Arm (Nutzer 2026-12-03: *"die lambda stufen bekommen eigene b nummer"*), Nummern hinten angehaengt, damit b09 bis b16 bleiben | wo liegt das Optimum auf eigenen Partien, gibt es einen Knick, und braucht es die Beimischung des Suchwerts ueberhaupt? | Trainings-Monolith von g2-b20/g2-b25 | Stammdatei par.6c |
| g2-b09 | Beimischung als zerlegte Kreuzentropie gegen `root_win_p` (M5) | besseres Beimischungs-Ziel als `root_q`? | `root_win_p` ist P(Sieg) in den g2-Records | Wertziel-Prereg, Schluss |
| ~~g2-b10~~ | Epochen entkoppeln: Rumpf der Policy-besten Epoche eingefroren, Wertkopf samt A1 neu | Policy der spaeten mit Wert der fruehen Epoche? | g2-b01 mit Epochen-Checkpoints | Stammdatei par.6c |
| g2-b11 | kleinerer Kopf 512 -> 32 -> 111 | ist der Wertkopf zu gross? | - | Stammdatei par.6c |
| g2-b12 | Abbau der Punkte-Koepfe (M6) | tragen die Punkte-Koepfe noch? | - | Wertziel-Prereg, Schluss |
| g2-b13 | Skalen-Umbau der Eingaenge (Buchung `/12`, Kanaele 77/78 auf [0, 1]), im Netz-Graphen, Cache von g2-b01 (Bauform nach par.5b, "Paket") | schaden schlecht skalierte Eingaenge? | Netz-Audit (1), Netz-Flag und ONNX-Kennung | Stammdatei par.6c |
| g2-b14 | Chip-Gedaechtnis C im Netzeingang (`MOSAIC_CHIP_MEMORY_FEATURES`), auf dem Teilfenster (Absatz "g2-b14 auf dem Teilfenster") | hilft das Gedaechtnis ueber verdeckte und verbrauchte Chips? | Cache mit den Feldern | Stammdatei par.4m |
| g2-b29 | Zwilling von g2-b14 OHNE Chip-Gedaechtnis, gleiches Teilfenster und Rezept; Referenz von g2-b14 | - (Kontrolle) | Teilfenster | par.5b, Absatz "g2-b14 auf dem Teilfenster" |
| ~~g2-b15~~ | ENTFALLEN (Nutzer 2026-12-03): A1 ist Standardschritt jedes Arms (par.5 Punkt e). Die Frage "Rundenbloecke als Blattwert auch in g2" wird zur Abnahme innerhalb jedes Arms: `_p` gegen das Modell nach A1, Brier je Runde, Regel wie Wertziel par.10.36 (keine Runde schlechter). Nummer bleibt frei | - | - | Stammdatei par.6c |
| g2-b16 | S1: Netz legt die Steine (rund 467 Aktionen), eigener Strang parallel | kann das Netz das Tiling uebernehmen? | Tiling-Felder der g2-Records, neue Caches | Netz-Tiling par.4i, Stammdatei par.9b R3 |
| g2-b23 | S2: Minisuche im Tiling (Gumbel ueber alle Kinder, Arme 8/16/32 Sims), Policy-Ziel completed-Q; aendert gegen g2-b16, nicht gegen g2-b01 | traegt eine Suche ueber den Tiling-Zuegen gegenueber der reinen Netz-Imitation? | g2-b16 bestanden | Netz-Tiling par.4i |
| g2-b24 | S3: Chips zerlegt (Reihe, 15 Chip-Arten, Abschluss, Aufhoeren bei offener Chip-Option), Eingangsblock fuer offene Stufe und Restvorrat an Chips; aendert gegen g2-b23 | kann das Netz auch die Chips uebernehmen? | g2-b23 bestanden, neue Caches (Eingang und Aktionsraum) | Netz-Tiling par.4i |
| ~~g2-b25~~ | ohne Traeger-Maske (alle Dateien tragen Policy, wie g2-b20) UND 8 Epochen wie g2-b01; Arena-Checkpoint = Policy-val-beste Epoche | wo liegt das Policy-Minimum ohne Maske, und wie spielt dieser Stand? | Leseregel "Maske faellt" (par.7b) erfuellt | par.7b, Nutzer 2026-12-03 |
| g2-b28 | g2-b25 am Checkpoint der Epoche 2 (`_p_ep2`) mit A1 nachtrainiert; kein neues Rumpf-Training | traegt der Wegfall der Traeger-Maske ALLEIN in der Arena, an einem Stand ohne Wertverlust? | Epochen-Checkpoints von g2-b25 (zweite Maschine; lokal nicht vorhanden), A1 je Seed | par.5b, Absatz "Arena g2-b28 gegen g2-b01" |
| g2-b30 | Akteur und Kritiker aus zwei fertigen Netzen, kein Training: policy von g2-b25sN (Policy-Epoche 7 mit A1), alle anderen Ausgaenge von g2-b28sN (Epoche 2 mit A1), doppelte Inferenz je Blatt | bringt es Spielstaerke, wenn Policy und Wert je ihren besten Stand haben? | Arena-Stand g2-b25sN mit A1 (`.pth`, `_leafeu.onnx`, Spec) auf der Hauptmaschine | par.5b, Absatz "g2-b30: Akteur und Kritiker aus zwei fertigen Netzen" |
| ~~g2-b26~~ | Verfahren von g2-b10 (Rumpf eingefroren, Wert-Hauptkopf samt A1 neu) auf dem g2-b25-Checkpoint der Policy-val-besten Epoche | gleiche Frage wie b10, auf dem Netz ohne Traeger-Maske | Kopplung (Policy-Minimum von b25 spaeter als Brier-Minimum); eigene Nummer, weil g2-b10 auf g2-b01 sitzt (Nutzer 2026-12-03) | par.7b, Absatz Kopplung |
| ~~g2-b19~~ | Dosis Policy: Sockel plus 600 Schwarm-Dateien als Policy-Traeger, 2 Epochen | Policy-Kurve, untere Stufe | Traeger-Manifest `pdose600` | par.7b |
| ~~g2-b20~~ | Dosis Policy: alle 2.000 Schwarm-Dateien Policy-Traeger (= keine Maske, Rezept wie g1), 2 Epochen | Policy-Kurve, obere Stufe; Leseregel "Maske faellt" | Traeger-Manifest `pdose2000` | par.7b |
| ~~g2-b21~~ | Dosis Wert: Sockel plus 500 Schwarm-Dateien, 2 Epochen | Wert-Kurve, untere Stufe | Fensterliste `vdose500` | par.7b |
| ~~g2-b22~~ | Dosis Wert: Sockel plus 1.000 Schwarm-Dateien, 2 Epochen | Wert-Kurve, mittlere Stufe (volle Stufe = g2-b01) | Fensterliste `vdose1000` | par.7b |

Durchgestrichen = ERLEDIGT, Stand 2026-12-04 (Nutzer: *"streiche in der tabelle ... jene durch die wir bereits erledigt haben"*): der Arm ist trainiert und sein Ergebnis registriert. g2-b01 (Basis; Tor und Fortschrittsmarke par.9), g2-b10 (kein Arena-Signal), g2-b25 (schadet gegen g2-b01, Maske bleibt), g2-b26 (offline wirkungslos), alle vier in par.5b unter ihrem ERGEBNIS-Absatz; g2-b19 bis g2-b22 (Dosis-Messpunkte, par.7b). g2-b15 ist durchgestrichen, weil ENTFALLEN. Offen bleiben alle uebrigen Zeilen; g2-b27 hat erst Seed 1 trainiert.

Die Dosis-Arme g2-b19 bis g2-b22 (Nutzer 2026-12-03, Rueckfrage zur Namenskonvention; vorher kurz als
`g2-dose-<stufe>s<seed>` angelegt, nie trainiert) sind Messpunkte: Modelle `g2-bXXsN_p`, OHNE A1, verglichen mit
`g2-b01sN_p` Epoche 2.

Die Tiling-Arme g2-b23 und g2-b24 (Nutzer 2026-12-03: *"S2 und S3 noch in g2 als Arme aufnehmen"*; Anlass: Netz-Tiling
soll in g3 komplett sein, `PREREG_entity_g3_window.md` par.3) bauen als Kette auf g2-b16 auf: jede Stufe wird gegen
die vorige gemessen, nicht gegen g2-b01. Abnahmeregeln vor dem Lauf in `PREREG_entity_net_tiling.md`.

g2-b25 (Nutzer 2026-12-03: *"ich wuerd dann einen ast anwerfen mit mehr epochen und ohne maskierung damit wir wissen wo
das minimum lt. policy ist. mit dem koennen wir dann die arena anwerfen"*): startet nur, wenn die Tessa-Auswertung
der Policy-Kurve die Leseregel "Maske faellt" erfuellt. Rezept wie g2-b01 (8 Epochen, lr_t_max 12, Warmstart g1-b58,
Epochen-Checkpoints, 2 Seeds), nur ohne `MOSAIC_CARRIER_MANIFEST`; A1 als Standardschritt auf dem Arena-Checkpoint.
Gewaehlt wird die Epoche mit der kleinsten Policy-Val auf dem g2-Val-Split (nicht die Brier-beste); mitberichtet
Brier je Epoche, weil der Wertkopf bei g2-b01 sein Minimum frueher hatte (s1 Epoche 2, s2 Epoche 1, par.7b). Arena wie
bei g2-b01: Tor gegen g1-b58 und Fortschrittsmarke gegen Tessa (par.9). Fuer das Paket der zweiten Maschine (unten)
heisst "Maske faellt": die Arme trainieren ohne Traeger-Manifest.
Umsetzung (2026-12-03, vorbereitet fuer die zweite Maschine, `tools/chains/entity_g2_b25_remote.md`): Rezept
`models/entity_g2_b25.recipe.json` = g2-b01-Rezept mit dem Manifest `pdose2000` (alle Fenster-Dateien tragen Policy,
inhaltlich keine Maske, wie g2-b20); so wird der Trainings-Monolith von g2-b20 wiederverwendet. Folgekette
`tools/chains/entity_g2_b25_followup.ps1` waehlt die Policy-val-beste Epoche aus dem Manifest, dann A1, Export,
Paritaet, Tessa (Seeds 20262513/20262523) und Tor (20262514/20262524).
**Kopplung mit g2-b10 (Nutzer 2026-12-03: *"evtl. muessen wir b25 gleich mit b10 koppeln um ein ausgeglichenes netz
zu bekommen"*), OFFEN bis zur epoch_history von g2-b25:** liegt das Policy-Minimum ohne Maske spaeter als das
Brier-Minimum, laeuft dasselbe Verfahren auf den Epochen-Checkpoints von g2-b25 (Rumpf der Policy-besten
Epoche eingefroren, Wertkopf samt A1 neu), unter eigener Nummer **g2-b26** (g2-b10 bleibt der Arm auf g2-b01). Liegen beide Minima in derselben Epoche, laeuft b26 trotzdem (Nutzer 2026-12-03: beide Seeds, Zelle der 2x2-Diagnose unten).
**Schranke Rueckrichtung (Nutzer 2026-12-03: *"wir brauchen aber noch eine schranke falls es mal in die andere
richtung gehen sollte"*):** b10 setzt voraus, dass der Rumpf fuer die Policy noch lernt, waehrend der Wertkopf schon
ueberanpasst (Policy-Epoche >= Brier-Epoche). Liegt das Policy-Minimum VOR dem Brier-Minimum, wuerde b10 den Wertkopf
auf einem Rumpf neu trainieren, der fuer den Wert weniger gelernt hat (HERLEITUNG: hoechstens so gut wie im eigenen
Brier-Minimum, eher schlechter). Regel fuer jeden Arm und jeden Seed:
1. **Policy-Epoche >= Brier-Epoche:** b10-Verfahren auf dem Rumpf der Policy-Epoche (wie bisher).
2. **Policy-Epoche < Brier-Epoche:** KEIN b10. Der Arm nimmt den Rumpf der Brier-Epoche mit A1 wie vor b10; im
   Bericht stehen beide Epochen und die Policy-Luecke (Policy-Val der Brier-Epoche minus Policy-Minimum, Pruefhaelfte,
   mit KI).
3. **Gespiegelter Arm** (Rumpf der Brier-Epoche eingefroren, nur der Policy-Kopf neu; eigene Nummer, NICHT gebaut)
   wird erst vorgeschlagen, wenn im Fall 2 die Policy-Luecke signifikant UND groesser als 0,0119 ist. 0,0119 ist die
   Luecke von g2-b10s2 (Epoche 3 gegen 1), die in der Arena nur "nicht schlechter, Richtung positiv" ergab; die
   Schwelle steht auf einem einzigen Punkt und ist VORLAEUFIG, Wiedervorlage nach den Arenen g2-b10s1 und g2-b26.
4. **2x2-Diagnose:** faellt eine Zelle unter Fall 2 (etwa g2-b25s2), laeuft b26 dort trotzdem als Zelle, aber die
   Interaktion dieses Seeds wird nur als Hinweis berichtet, weil das Nachtraining dann auf einem anderen Rumpftyp sitzt.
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
  (Absatz "Umstellung des Sweeps" unten).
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
  (gepoolt +2,16 [+0,39; +3,91], par.9) nur als Hinweis lesbar (andere Arena-Seeds, kein gepaarter Vergleich).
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
**Bau g2-b10 (2026-12-03, Nutzer: *"fuer den bau von b10 musst du nicht warten bis die kopplung entschieden ist"*):**
`tools/probes/round_block_probe.py --retrain-main-head [--main-head-init checkpoint|random]`. Neu trainiert wird
`value_head` (zwei Linear-Schichten auf `shared`, `neural_net.py` Margin-Zweig) mit `margin_dist_loss` wie in
train.py ueber R1-R5, dazu die Bloecke R1-R4 wie A1; Rumpf und uebrige Koepfe eingefroren. Fruehstopp des
Hauptkopfs am Brier von R5 auf der Auswahlhaelfte (die Suche liest den Hauptkopf im A1-Netz nur in R5), die Bloecke
je eigenes Minimum. Bausteine getestet (23 Tests der Sonde, Suite 848 gruen), ein ganzer Lauf steht aus. Hinweis:
bei g2-b01s1 fallen Policy- und Brier-Minimum beide auf Epoche 2, b10 auf diesem Seed waere also derselbe Rumpf wie
A1; bei s2 liegen sie auf Epoche 3 und 1. Auf der zweiten Maschine als g2-b26, Schritt 3b der b25-Anleitung (bei Kopplung).
**Erstlauf g2-b10s2 (Nutzer 2026-12-03: *"ja lass b10 auf laufen g2-b01s2 e3"*; registriert VOR dem Lauf):** Basis
`alphazero_g2-b01s2_p_ep3.pth` (Policy-Minimum von s2, 1,3366; Brier-Minimum dort Epoche 1), `--main-head-init
checkpoint`, Seed 2, Daten wie A1 von g2-b01 (Rezept `entity_g2_train`, Klasse base, Trainingsliste
`window_entity_g2_train.txt`, Tessa-Val-Satz). Zweck: (1) Funktionsprobe des Schalters im ganzen Lauf, (2)
Offline-Bericht. Gelesen wird auf der Pruefhaelfte des Tessa-Val-Satzes (75 Dateien), Datei-Bootstrap der Sonde:
Brier und U-Brier je Runde R1-R5 des neuen Hauptkopfs gegen den alten (gleicher Rumpf), dazu das b10-Netz als
Ganzes (Bloecke R1-R4, Hauptkopf R5) gegen das A1-Netz `alphazero_g2-b01s2.pth` (Epoche 1). Lesart: b10 ist
offline ein Kandidat, wenn es in keiner Runde R3-R5 signifikant schlechter ist als das A1-Netz; ueber eine Arena
entscheidet der Nutzer danach. Policy unveraendert per Konstruktion (Rumpf und Policy-Kopf eingefroren). Danach
Export (Blatt E[u]) und Paritaet wie die A1-Netze.
**ERGEBNIS offline (2026-12-03):** Sonde ohne Abbruch, 1.102 s Wanduhr (`round_block_probe_g2-b10s2.json`); Fruehstopp
des Hauptkopfs gegen den alten Kopf derselben Epoche 3: R5-Brier -0,0012 [-0,0017; -0,0007] (negativ = neu besser).
Registrierter Vergleich b10-Netz gegen A1-Netz `alphazero_g2-b01s2.pth` (`checkpoint_val_eval`, Blattwert je Runde,
`b10s2_vs_a1_pairs_checkhalf.json`; Grundmenge Pruefhaelfte Tessa-Val, n = 75 Dateien, Einheit Brier je Zustand
gegen den reinen Ausgang; positiv = b10 besser): R3 +0,0000 [-0,0021; +0,0022], R4 -0,0018 [-0,0043; +0,0006], R5
**+0,0045 [+0,0019; +0,0069]**; Policy-Val +0,0119 [+0,0092; +0,0143] (Rumpf Epoche 3 statt 1). **Lesart erfuellt:
keine Runde R3-R5 signifikant schlechter, b10 ist offline Kandidat.** Export und Paritaet bestanden (max. 3,1e-5).
**Arena g2-b10s2 (Nutzer: *"schauen wir mal ob es in der arena was bringt"*; registriert VOR dem Lauf):** gespiegelt
wie die g2-Tore, A = g2-b01s2 (A1-Netz), B = g2-b10s2, beide Spec `g2-b01s2.spec.json` (Kopie als
`g2-b10s2.spec.json`), @400, c_puct 1,5, Blockgroesse 5, Deckel 200 Paare, H1 0,65 (SPRT prueft "A besser"), Seed
20263101, 10 Threads, `MOSAIC_ENTITY_NATIVE=1`, Kette `tools/chains/entity_g2_b10s2_arena.ps1`. Lesart: H0 und
Block-z > 0 und Margin > 0 = b10 traegt; H0 ohne positives Signal = kein Gewinn; H1 = b10 schadet. Ein Seed (auf s1
fallen Policy- und Brier-Minimum zusammen, dort ist kein b10 moeglich).
**ERGEBNIS Arena g2-b10s2 (2026-12-03):** SPRT **H0 nach 50 Paaren** (100 Partien, LLR -2,99), Siege g2-b01s2
44 : 56 g2-b10s2 (Paare: 9 A beide, 15 B beide, 26 geteilt). Block-Ebene (10 Bloecke a 5 Paare, `tools/gating_block_z.py`):
Siegquote von A 0,44, **Block-z -1,41** (fuer b10 +1,41). **Margin b10 +0,68 Punkte je Partie** (Punkte 53,68 gegen
53,00; Grundmenge 50 Paare, Einheit Punktedifferenz je Partie, Block-SE 1,83, z +0,37). Nach der registrierten Lesart
(H0, Block-z > 0, Margin > 0) **traegt b10**, aber schwach: weder Siegquote noch Margin sind signifikant, der SPRT
hat frueh auf H0 gestoppt. Belegt ist "b10 nicht schlechter, Richtung positiv", kein gemessener Gewinn.
Sechs Kennzahlen (je Partie, n = 100 je Seite, A = b01s2 / B = b10s2; `arena_columns_b10s2_s20263101.json`,
`plate_points_b10s2_s20263101.json`, Differenzen A minus B mit 95-%-KI ueber die Paare):
1. Reihen: Fuellung 17,99 / 17,59, volle Zeilen 0,09 / 0,05.
2. Spalten: voll 1,03 / 1,01, max. Hoehe 5,66 / 5,67, >= 4: 2,41 / 2,28, >= 3: 3,21 / 3,26.
3. Strafleiste: 10,44 / 9,06 (A minus B +1,38 [-0,15; +2,91]).
4. Plattenpunkte: A minus B +0,82 [-0,85; +2,49]; je Kriterium alle KI ueber null, groesste Posten Vertikale Reihen
   +2,47 [-0,68; +5,63] und Diagonale +1,05 [-0,15; +2,26] fuer A.
5. Eigene Punkte: 53,00 / 53,68.
6. Margin: -0,68 / +0,68.
Bild: b10 holt etwas weniger auf den Platten und verliert weniger an der Strafleiste; beides nicht signifikant.
Laufzeit 966,5 s Wanduhr, 9,66 s je Partie, 10 Threads.
Nicht bis zum Deckel nachgespielt (Nutzer 2026-12-03: *"Nein, so lassen"*): die s2-Zelle der 2x2-Diagnose geht mit
Block-SE 1,83 (50 Paare) ein.

**Bau g2-b10s1 und Arena (Nutzer 2026-12-03: *"bau b10s1 nach der arena"*, Arena dazu als Zelle der 2x2-Diagnose
unten; registriert VOR dem Lauf):** Die Zeile oben ("kein b10 moeglich") gilt nur fuer einen ANDEREN Rumpf: auf s1
liegen Policy- und Brier-Minimum beide auf Epoche 2 (Manifest `manifest_train_g2-b01s1_p_20261203_110101.json`,
8 Epochen: Policy-Val 1,3379, Brier 0,1833), b10s1 hat also den Rumpf und die Policy des A1-Netzes, neu sind
Hauptkopf und Bloecke R1-R4. Erwartung (HERLEITUNG): kleiner als auf s2, weil der alte Kopf an seinem eigenen
Minimum steht. Basis `alphazero_g2-b01s1_p_ep2.pth`, `--main-head-init checkpoint`, Seed 1, sonst wie der Erstlauf
g2-b10s2; Offline-Vergleich gegen `alphazero_g2-b01s1.pth` auf der Pruefhaelfte (75 Dateien), Lesart wie dort
(Kandidat, wenn keine Runde R3-R5 signifikant schlechter). Die Arena laeuft unabhaengig vom Offline-Ergebnis (die
2x2-Zelle braucht die Zahl): Bauform und Seed wie die Arena g2-b10s2 (A = g2-b01s1, Spec `g2-b01s1.spec.json`,
Kopie als `g2-b10s1.spec.json`). Kette `tools/chains/entity_g2_b10s1.ps1`, Val-Umgebung
`tools/chains/entity_g2_tessa_val_eval_env.json` (Umgebung von g2-b01s1_p ohne Traeger-Manifest, wie beim Erstlauf).
Start erst nach dem Ende der Arena g2-b10s2.
**ERGEBNIS g2-b10s1 (2026-12-03):** Sonde 1.065 s, Hauptkopf-Fruehstopp Epoche 2. Offline gegen das A1-Netz
(Pruefhaelfte, 75 Dateien, positiv = b10 besser): Policy-Val 0,0 (bitgleich), Brier R1-R4 Differenzen unter 1e-9 (die
Bloecke trainieren auf gleichem Rumpf, gleichem Seed und gleichen Daten praktisch dasselbe), **R5 +0,00074 [+0,00024;
+0,00126]**. b10s1 unterscheidet sich vom A1-Netz also nur im R5-Wert. Arena: Deckel 200 Paare ohne SPRT-Entscheid
(LLR +0,63), Siege g2-b01s1 206 : 194 g2-b10s1, **174 von 200 Paaren geteilt** (16 A beide, 10 B beide).
Block-Ebene (40 Bloecke): Siegquote von A 0,515, Block-z fuer A +1,10 (fuer b10 -1,10); **Margin b10 +0,135 Punkte je
Partie** (55,145 gegen 55,01; Block-SE 0,29, z +0,46). Lesart: weder H0 noch H1, kein Signal in eine Richtung; passt zur
Erwartung (gleicher Rumpf, Kopf am eigenen Minimum). Sechs Kennzahlen (je Partie, n = 400 je Seite, A / B):
Reihenfuellung 17,95 / 17,91, volle Zeilen 0,107 / 0,107; Spalten voll 0,918 / 0,903, max. Hoehe 5,67 / 5,63, >= 4:
2,24 / 2,25, >= 3: 3,38 / 3,35; Strafleiste 9,38 / 9,08 (A minus B +0,30 [-0,03; +0,64]); Plattenpunkte A minus B
+0,23 [-0,06; +0,52]; Punkte 55,01 / 55,145; Margin -0,135 / +0,135 (`arena_columns_b10s1_s20263101.json`,
`plate_points_b10s1_s20263101.json`). Richtung wie bei s2 (b10 etwas weniger Platten, etwas weniger Strafleiste),
beides nicht signifikant. Laufzeit Arena 3.137 s, 7,84 s je Partie, 10 Threads.

**2x2-Diagnose Maske x Wertkopf-Nachtraining (Nutzer 2026-12-03: *"wir machen zwar schoen einfaktorielle tests. aber
ob sich dann interaktionen ergeben wissen wir eigentlich nicht"*, dann *"ja, trag beides ein"*; registriert VOR jeder
der beiden Arenen ausser der laufenden g2-b10s2):** Die Arme g2-b01, g2-b10, g2-b25 und g2-b26 bilden einen vollen
2x2-Versuch:

| | Wertkopf bleibt | Wertkopf neu (Verfahren g2-b10) |
|---|---|---|
| mit Traeger-Maske | g2-b01 | g2-b10 |
| ohne Maske | g2-b25 | g2-b26 |

- **Groesse:** Interaktion I = (M(b26 gegen b25)) - (M(b10 gegen b01)), M = mittlere Margin von B minus A je Paar
  (Punkte je Partie, gespiegelte Paare), aus den zwei gepaarten Arenen. Margin, NICHT Siegquote: die Siegquote ist
  nach oben gestaucht, zwei je fuer sich wirksame Knoepfe saehen darauf auch bei Additivitaet in Punkten
  unteradditiv aus (HERLEITUNG aus der Form der Skala).
- **Fehler auf Block-Ebene** (Blockgroesse 5). Tragen beide Arenen denselben Basis-Seed (20263101) und spielt dieselbe
  Paarnummer dieselbe Startbedingung (ANNAHME nach `PREREG_search_rng_split.md`, vor der Auswertung an zwei Records
  pruefen), wird I je gemeinsamem Block gebildet und der Fehler aus diesen Blockdifferenzen; sonst SE(I) =
  Wurzel(SE1^2 + SE2^2) aus den Block-SEs beider Arenen.
- **Seeds gleich in beiden Zeilen:** die Interaktion wird nur aus Zellen desselben Trainings-Seeds gebildet. g2-b26
  bekommt beide Seeds (Nutzer 2026-12-03: *"naja b26 wird auch beide seeds bekommen"*), damit ist s2 vollstaendig
  (b01s2, b10s2, b25s2, b26s2). s1 ist seit g2-b10s1 (Absatz "Bau g2-b10s1 und Arena") ebenfalls vollstaendig.
  Ein Paar aus verschiedenen Seeds
  wird hoechstens als Hinweis berichtet, nie als Interaktion.
- **Lesart (Diagnose, kein Tor):** |z(I)| < 2: keine Interaktion nachgewiesen (das ist KEIN Additivitaetsbeleg);
  z(I) >= 2: ueberadditiv (das Nachtraining traegt ohne Maske mehr); z(I) <= -2: unteradditiv. Die Entscheidung
  ueber jeden Arm bleibt bei seinem eigenen Paar.
- Arena g2-b26 gegen g2-b25: gleiche Bauform wie die Arena g2-b10s2 (gespiegelt, @400, Blockgroesse 5, Deckel 200
  Paare, H1 0,65, Seed 20263101); Start nach Ruecksprache (b25-Anleitung, Schritt 3b).

**ERGEBNIS g2-b26 und 2x2 (2026-12-03, zweite Maschine, Artefakte von dort uebernommen; s1-Arena mit Nachspiel auf 200 Paare):**
- **Bau:** beide Seeds auf `alphazero_g2-b25sN_p_ep7.pth` (Kopplungsfall), Umgebung wie A1 von g2-b25 (eigenes
  b25-Manifest, Val-Cache `fc527bedb0b2`), 4 Epochen, Sonde 1.229 s bzw. 1.242 s Wanduhr, 16 Threads
  (`round_block_probe_g2-b26sN.json`). Fruehstopp des Hauptkopfs (Brier V_P, Auswahlhaelfte, R5): s1 Epoche 2,
  **s2 Epoche 0, der alte Kopf blieb also unveraendert**. Die Bloecke R1-R4 reproduzieren A1 (gleicher Rumpf, Seed,
  Daten): Brier-Differenzen unter 1e-5. **g2-b26s2 ist damit praktisch g2-b25s2**, g2-b26s1 unterscheidet sich im
  R5-Kopf. Paritaet bestanden (max. 4,6e-5 bzw. 4,2e-5).
- **Offline gegen das A1-Netz** (Tessa-Val, Pruefhaelfte, n = 75 Dateien, Einheit Brier je Zustand gegen den reinen
  Ausgang, positiv = b26 besser; `b26sN_vs_a1_pairs_checkhalf.json`): Policy bitgleich, R3/R4 unter 1e-4, **R5 s1
  +0,00027 [-0,00031; +0,00081], s2 0**. Zum Vergleich g2-b10 auf g2-b01: R5 s1 +0,00074, s2 +0,0045, beide
  signifikant. Offline schrumpft der Effekt des Nachtrainings ohne Maske also auf null (s2: kein Schritt gefunden).
  Sondeninterner Nebenbefund s1: E[u]-Steigung R5 neu minus alt -0,015 (signifikant), Brier unveraendert.
- **Paarung geprueft** (Vorbedingung oben): Paare 0, 7 und 33 tragen in der b10- und der b26-Arena beider Seeds
  denselben `game_seed`, dieselbe Orientierung, dieselben Wertungsplatten und denselben Startspieler; I wird je
  gemeinsamem Block gebildet.
- **Arena b26 gegen b25** (Grundmenge Paare der Arena, Einheit Punkte je Partie, B minus A, Block-SE aus Bloecken zu
  5 Paaren): s1 zuerst SPRT H0 nach 55 Paaren (LLR -3,51), Siege 47 : 63, Margin +3,72, SE 1,31 (11 Bloecke). Der
  SPRT prueft "A besser" und stoppt auf H0, wenn B gut aussieht, die Schaetzung war nach oben verzerrt. **Nachspiel
  auf feste 200 Paare** (`paired_g2-b25s1_vs_g2-b26s1_s20263101_fixed200.json`, die ersten 55 Paare bitgleich zum
  gestoppten Lauf): Siege 186 : 214, Margin **+1,39, SE 0,93 (40 Bloecke), z +1,51**; die 145 Paare nach dem Stopp
  allein +0,51. s2: Deckel 200 Paare, 200 : 200, alle 200 Paare
  geteilt, Margin -0,07, SE 0,05 (40 Bloecke); das ist die Nullkontrolle praktisch gleicher Netze.
- **Interaktion I** (Punkte je Partie): s2 **I = -0,85, SE 1,89 (10 gemeinsame Bloecke), z -0,45**: keine
  Interaktion nachgewiesen. s1 (Nachspiel, Paarung an den Paaren 0, 7, 33, 150 geprueft): **I = +1,26, SE 0,98
  (40 gemeinsame Bloecke), z +1,28**: keine Interaktion nachgewiesen. Der fruehgestoppte Stand (I +4,40, z +3,46) ist
  damit ueberholt.
- **Lesart:** Offline bringt das Nachtraining auf g2-b25 nichts mehr (s2 kein Schritt, s1 nicht
  signifikant). Dass die Wirkung "ohne Maske verschwindet", laesst sich in der Arena NICHT belegen: schon auf g2-b01
  hatte b10 kein Arena-Signal (s1 +0,135, s2 +0,68, beide nicht signifikant), und b26 gegen b25 bleibt in s1 nach dem
  Nachspiel unter Signifikanz (+1,39, z +1,51). In keinem Seed eine nachgewiesene Interaktion. Sechs Kennzahlen des
  Nachspiels (A = b25s1 / B = b26s1, n = 400 Bretter je Seite): Reihenfuellung 18,00 / 18,06, volle Zeilen
  0,120 / 0,147; Spalten max. Hoehe 5,67 / 5,70, >= 4: 2,31 / 2,31, >= 3: 3,27 / 3,31; Strafleiste 10,34 / 9,39
  (A minus B **+0,95 [+0,23; +1,68]**); Plattenpunkte A minus B -0,29 [-0,84; +0,25]; Punkte 54,33 / 55,72; Margin
  -1,39 / +1,39. Einziger signifikanter Posten: b26 verliert weniger an der Strafleiste (Richtung wie b10 auf b01).
- **Tor gegen g1-b58** (A = g1-b58): s1 H0 nach 75 Paaren, 69 : 81, Margin b26 +0,59, SE 1,76, z +0,33; s2 H0 nach
  130 Paaren, 131 : 129, +0,12, SE 1,55, z +0,08. **Fortschrittsmarke Tessa** (A = b26): s1 H0 nach 40 Paaren,
  33 : 47, Tessa +2,51, SE 0,87, z +2,89; s2 Deckel 50 Paare, 46 : 54, Tessa +3,34, SE 2,66, z +1,26.
- **Sechs Kennzahlen** (je Partie; `arena_columns_*_g2-b26sN_*.json`, `plate_points_*`), 2x2 s1, A = b25s1 / B = b26s1:
  Reihenfuellung 17,98 / 18,05, volle Zeilen 0,136 / 0,145; Spalten max. Hoehe 5,54 / 5,72, >= 4: 2,34 / 2,25,
  >= 3: 3,38 / 3,32; Strafleiste 10,77 / 9,65 (A minus B +1,13 [-0,50; +2,76]); Plattenpunkte A minus B
  -1,15 [-2,21; -0,10]; Punkte 51,91 / 55,63; Margin -3,72 / +3,72. 2x2 s2: beide Seiten gleich bis auf Rundung
  (Punkte 53,68 / 53,61, Strafleiste 10,30 / 10,31). Tor: b26 mit mehr Strafleiste (g1-b58 minus b26 s1
  -2,41 [-3,59; -1,22], s2 -1,28 [-2,28; -0,28]) und in s1 mehr Plattenpunkten (-1,69 [-2,85; -0,54]), Muster wie
  g2-b25.
- Laufzeit (Wanduhr, 14 Threads): 2x2 s1 621 s (5,64 s je Partie), Nachspiel 2.287 s (5,72 s je Partie), s2 2.258 s; Tor 850 s / 1.487 s; Tessa 659 s / 806 s.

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

**Auswahlregel des Arena-Stands: eine Groesse besser, die andere gleich (Nutzer 2026-12-03: *"sprich eine kann klar
besser sein, die andere sollte aber gleich bleiben"*, dann *"registrier die regel so in par.5b"*; registriert VOR dem
lambda-Sweep und vor der Arena g2-b28):**
Anlass: g2-b25 ging an der Policy-besten Epoche 7 in die Arena, mit Policy-Val -0,06 / -0,07 und Brier +0,009 / +0,007
gegen g2-b01 (Nachtrag "Epochenverlauf gegen g2-b01"). Beide Zahlen standen im Manifest; es fehlte eine Regel, die
verbietet, die eine gegen die andere zu tauschen. Nutzer dazu: *"offline metriken taugen nur wenig. zum schluss zaehlt
die arena"*. Offline wird deshalb nur noch ausgesiebt, nicht gekroent.
1. **Kandidaten:** je Arm und Seed alle Epochen-Checkpoints `_p_epE` (Hauptkopf, vor A1).
2. **Wert bleibt gleich:** Brier je Runde gegen den reinen Ausgang auf dem festen Tessa-Val-Satz (150 Dateien,
   `checkpoint_val_eval.py`, Block `round_brier`), gepaarte Differenz Kandidat minus Bezugspunkt mit Datei-Bootstrap
   (1.000 Ziehungen, `dose_curve_pairs.py`). Eine Epoche besteht, wenn in keiner der Runden 3-5 das 95-%-KI ganz ueber
   0 liegt (dieselbe Schwelle wie die Leseregel "Maske faellt", par.7b). R1, R2 und gesamt werden mitberichtet.
3. **Policy darf gewinnen:** unter den Epochen, die Punkt 2 bestehen, ist der Arena-Stand die mit der kleinsten
   `policy_val_loss` auf dem Val-Split der eigenen Partien (40 Dateien, `epoch_history`). Grund fuer die zwei Saetze:
   der Brier rechnet gegen den Ausgang und ist auf dem festen Satz ueber Generationen vergleichbar (par.6); das
   Policy-Ziel des Tessa-Satzes ist Tessas Besuchsverteilung und misst Aehnlichkeit zu Tessa, das des eigenen Splits
   die Suche des eigenen Erzeugers.
4. **Besteht keine Epoche Punkt 2,** hat der Arm keinen Arena-Stand und faellt heraus; das wird berichtet, nicht
   umgangen. Liegt die gewaehlte Epoche bei der Policy nicht unter dem Bezugspunkt, geht der Arm ebenfalls nicht in
   die Arena (nichts gewonnen).
5. **Danach wie bisher:** A1 auf dem gewaehlten Checkpoint, A1-Abnahme (keine Runde R1-R4 schlechter als der
   Hauptkopf), Paritaet, Arena. Die Regel misst den Hauptkopf; in der Arena lesen R1-R4 die A1-Bloecke, nur R5 den
   Hauptkopf. Die A1-Abnahme ist deshalb der zweite Haltepunkt, kein Ersatz.
6. **Bezugspunkte (Festlegung des Koordinators, vom Nutzer nicht einzeln bestaetigt):**
   - g2-b25 gegen g2-b01: Bezugspunkt ist der Hauptkopf-Stand von g2-b01sN (Brier-beste Epoche, s1 Epoche 2, s2
     Epoche 1). **g2-b28 bleibt wie registriert Epoche 2**; die Regel wird fuer g2-b25 nachgerechnet, sobald die
     Epochen-Checkpoints dort ausgewertet sind, und eine abweichende Epoche wird gemeldet, nicht still getauscht.
     Anhalt aus den Manifesten (g2-Val-Split, keine KIs, also NICHT die Regel selbst): Brier-Abstand zu g2-b01 in
     Epoche 2 +0,0015 / +0,0003, Epoche 3 +0,0025 / +0,0018, Epoche 4 +0,0049 / +0,0029, Epoche 7 +0,0089 / +0,0065.
   - lambda-Sweep (g2-b08, g2-b17, g2-b18, g2-b27): Bezugspunkt ist g2-b25sN an der Epoche von g2-b28 (lambda 0,3
     ohne Maske, Hauptkopf vor A1). **Jeder Punkt, der besteht, geht in die Arena gegen g2-b28sN** (A = g2-b28sN,
     Bauform wie g2-b28 gegen g2-b01: gespiegelt, @400, Blockgroesse 5, Basis-Seed 20263101, feste 200 Paare je Seed
     ohne SPRT-Stopp; Margin B minus A, gepoolt ueber 80 Bloecke, z >= 2 / z <= -2 / dazwischen kein Unterschied
     nachgewiesen). Gleiche Paarnummern und gleiche Seite A machen die Punkte untereinander je gemeinsamem Block
     vergleichbar (Hinweis, kein direktes Paar).
7. **Grenzen (HERLEITUNG):** "KI enthaelt 0" ist kein Nachweis von Gleichheit; die Breite des KI wird mitberichtet,
   und ein Arm mit auffaellig breitem KI wird als "nicht pruefbar" gefuehrt statt als bestanden. Acht Epochen je Lauf
   sind acht Tests in die milde Richtung (eine Epoche besteht leichter zufaellig). Die gespiegelte Form (Brier besser,
   Policy gleich) ist hier nicht geregelt, weil `policy_val_loss` aus der `epoch_history` kein KI traegt; braucht sie
   ein Arm, wird sie vorher registriert. Kosten: nur Rechenzeit (Val-Auswertung der Epochen-Checkpoints), keine
   gemessene Dauer fuer diesen Aufbau.

**Ohne eigene Nummer, aber Arbeit in g2:**
- Netz-Audit vor dem Training (Stammdatei par.6c Nr. 9): Residuen-Report, Zielpruefungen, Perspektiv-Test,
  Wirkungs-Inventur; die Eingangs-Inventur ist erledigt.
- M4: Blattwert P(Sieg) gegen E[u], eine Arena, kein Training (Stammdatei par.6c).
- Tor gegen den Erzeuger und Fortschrittsmarke gegen Tessa (par.9); Arena "volle gegen halbe Menge" nur, wenn die
  Offline-Kurve knapp ist (par.7b Nr. 5).

**Umfang (ZAEHLUNG aus der Tabelle, keine Zeitschaetzung):** 23 Arme (g2-b01 bis g2-b18 ohne das entfallene b15, dazu g2-b23 bis g2-b28 (b26 wie b10 ein Sondenlauf auf eingefrorenem Rumpf, b28 nur A1 auf einem Checkpoint von b25, beide kein volles Training); die lambda-Punkte sind b08, b17, b18, b27). Bei 2 Seeds je Arm sind
das 42 Trainings, jedes mit A1 als Standardschritt, davon g2-b16, g2-b23 und g2-b24 ein eigener Strang; dazu die Dosis-Arme g2-b19 bis g2-b22 (je 2 Seeds, 8 kurze Trainings ohne A1).
Eine gemessene Dauer fuer ein Training der Entity-Linie auf einem Fenster dieser Groesse wurde in
`docs/measured_runtimes.md` nicht gefunden; ohne sie gibt es hier keine Stundenzahl. Neue Partien brauchen g2-b02
(4.000, entschieden) und g2-b03/b04 (`value-plain`, auf der zweiten Maschine eingetaktet). Nicht jeder Arm braucht eine Arena: offline entscheidbar
sind nach heutigem Stand g2-b08 bis g2-b13, g2-b17, g2-b18 und g2-b27 (Brier, U-Brier, Policy-Fehler je Runde), eine Arena ist
vorgesehen fuer g2-b01, g2-b02, g2-b06, g2-b14, g2-b16, g2-b23, g2-b24, g2-b25, g2-b28 und bei einem Unterschied fuer g2-b03 bis g2-b05 und g2-b07.

**Seeds: ENTSCHIEDEN (Nutzer 2026-12-03: *"Ueberall 2 Seeds"*).** Jeder Arm der Tabelle laeuft mit 2
Trainings-Seeds, auch die Punkte des lambda-Sweeps und die Kopf-Arme auf eingefrorenem Rumpf. Die vom Koordinator
vorgeschlagene Staffelung (ein Seed zuerst, zweiter nach Regel) ist damit verworfen. Grund fuer 2 Seeds (gelesen):
der Seed bewegt die Metrik 4- bis 6-mal staerker als jeder Knopf (CLAUDE.md, Abschnitt Irrtumskosten), die
Seed-Streuung des Brier je Runde liegt bei 0,001 bis 0,0025 (Wertziel par.10.33).

**Zu g2-b07 (Nutzer 2026-12-03: *"koennen wir sauber kompensieren, mit zusaetzlichen schwarm partien aus der
erzeugung. die brauchen wir sowieso fuer die excursion frage"*):** der Arm laesst die v34-Partien nicht ersatzlos
weg, sondern tauscht sie gegen gleich viele Schwarm-Partien des Erzeugers; damit misst er die Aera und nicht die
Menge. Als Ersatz dienen die normalen Schwarm-Partien, die fuer g2-b03/b04 ohnehin erzeugt werden (Arbeitsname
`value-plain`, zweite Maschine). Weil jeder Arm ein eigenes Training ist, koennen dieselben Partien in g2-b03,
g2-b04 und g2-b07 jeweils einen anderen Block ersetzen; eigene Partien nur fuer g2-b07 braucht es nicht. Menge
(Nutzer 2026-12-03: *"auf der zweiten maschine laufen alle g1 schwarm partien + 4000 plain schwarm partien"*):
4.000, das reicht fuer jeden der drei Arme. Mitzulesen
(HERLEITUNG): die v34-Partien sind value-deviate und value-excursion, je 2.000 (Lesart par.4), der Ersatz ist
normales Spiel; g2-b07 aendert also Aera UND Klassenart. Trennen laesst sich das ueber g2-b03 und g2-b04: zeigen
beide, dass die Klassenart nichts ausmacht, ist g2-b07 ein reiner Aera-Test. Die strenge Fassung (Ersatz durch je
2.000 value-deviate und value-excursion des Erzeugers) wuerde 4.000 weitere Partien kosten und ist nicht geplant.

**Zu g2-b08, g2-b17, g2-b18 (Nutzer 2026-12-03: *"b08 auch mit einem lambda sweep?"*, auf den Vorschlag des Koordinators *"ja"*):**
vier Punkte 0,15 / 0,3 / 0,5 / 0,7 statt des Paars 0,3 gegen 0,5. Grund: die Reihe 0,7 / 0,5 / 0,3 war auf dem
Tessa-Korpus monoton und am Rand offen (Stammdatei par.6c), auf eigenen Partien kann sich das Optimum in beide
Richtungen verschieben, und zwei Punkte zeigen eine Richtung, aber keinen Knick. Drei zusaetzliche Arme, je 2
Seeds. Offline entscheidbar (Brier und U-Brier je Runde gegen den reinen Ausgang). Kein Punkt bei 0 (HERLEITUNG:
dort lernt der Kopf nur den eigenen Suchwert und kann sich selbst bestaetigen). Regel vor dem Lauf festzulegen.

**Umstellung des Sweeps und Punkt 1,0 (Nutzer 2026-12-03: *"haben wir eigentlich schon einen beweis dass wir lambda
ueberhaupt brauchen?"*, auf den Vorschlag des Koordinators *"Ja, aufnehmen"*; nichts davon trainiert):**
- **Lage (gelesen, Wertziel par.10.35):** belegt ist nur die Reihe 0,7 / 0,5 / 0,3 auf dem Tessa-Korpus, Brier gepoolt
  0,19621 / 0,19603 / 0,19559 (je 2 Seeds, beste Epoche 2), Abstand 0,3 gegen 0,5 je Runde 0,0004 bis 0,0006 und nur in
  R1 signifikant. Ein Arm ohne Beimischung steht in Wertziel par.10.28 (nachgelesen 2026-12-03): M1b, Arm "rest" (ohne Beimischung)
  gegen mixflat (lambda 0,5), Tessa-Val-Satz 150 Dateien, Seeds gepoolt: mixflat in Epoche 1 in keiner Runde
  schlechter und in R1-R3 signifikant besser (R1 -0,00169 [-0,00259; -0,00074], R2 -0,00187, R3 -0,00132), in Epoche 2
  in allen fuenf Runden besser; Verdikt dort "Die Beimischung traegt". Das ist ein Offline-Beleg auf dem Tessa-Korpus
  (Lehrer Tessa; Start und Traeger-Stand der M1b-Laeufe hier NICHT nachgelesen), kein Beleg auf eigenen Partien ohne Maske;
  g2-b27 ist die Wiederholung dieser Frage im neuen Aufbau. Keine Arena lambda gegen lambda.
- **Neuer Punkt g2-b27: lambda 1,0** in allen Runden, sonst wie g2-b25.
- **Der ganze Sweep laeuft ohne Traeger-Maske, 8 Epochen, Epochen-Checkpoints, lr_t_max 12** (Rezept wie g2-b25, nur
  lambda geaendert; Monolith von g2-b20/g2-b25). Bezugspunkt 0,3 ist damit g2-b25, nicht mehr g2-b01. Grund: die Maske
  ist nach par.7b gefallen, und die Hypothese unten ist mit Maske nicht sichtbar.
- **Hypothese "Kopplung ueber die Suche" (HERLEITUNG, ungeprueft):** bei lambda 0,3 stammt der groessere Teil des
  Wertziels aus dem Suchwert der Wurzel, das Policy-Ziel aus derselben Suche. Ohne Maske lernt der Rumpf auf allen
  Schwarm-Partien die Suche nachzubilden, und der Wertkopf passt sich schneller ueber. Stuetze: Nachtrag zu g2-b25
  ("Epochenverlauf gegen g2-b01", oben). Zweiter Kandidat fuer denselben Effekt, den lambda allein nicht trennt: 14.000
  der 20.000 Schwarm-Partien stammen von Tessa und v34 (anderer Lehrer).
- **Leseregel (vor dem Lauf):** je Arm und Seed aus `epoch_history` (g2-Val-Split) die Epoche des Brier-Minimums, die
  Epoche des Policy-Minimums und der Brier-Anstieg vom Minimum bis zur Policy-Epoche; dazu Brier und U-Brier je Runde
  auf dem Tessa-Val-Satz gegen den reinen Ausgang, gepaart gegen g2-b25 mit Datei-Bootstrap. Die Hypothese gilt als
  gestuetzt, wenn der Brier-Anstieg bis zur Policy-Epoche in beiden Seeds monoton mit lambda faellt; als widerlegt,
  wenn er bei 1,0 nicht kleiner ist als bei 0,3. "Beimischung noetig" gilt als belegt, wenn 1,0 am eigenen
  Brier-Minimum in mindestens einer der Runden 3-5 in beiden Seeds signifikant schlechter ist als der beste Punkt
  darunter; sonst nicht belegt. Geprueft 2026-12-04 (`train.py:1151-1167`): `value_val_brier` im Manifest rechnet
  P(Sieg) = (pred_v + 1) / 2 gegen den rohen, ungeblendeten Ausgang (`wdl_outcome`), nicht gegen die lambda-Mischung;
  die Zahl ist also zwischen den lambda-Punkten vergleichbar. Tragende Groesse fuer "Beimischung noetig" bleibt wie
  registriert der Tessa-Val-Brier (150 Dateien, mit KI); der Val-Split der eigenen Partien hat 40 Dateien.
- ~~Arena erst nach dem Offline-Befund und nur fuer den besten Punkt gegen g2-b25.~~ ERSETZT 2026-12-03 durch die
  Auswahlregel im Absatz "Auswahlregel des Arena-Stands" unten: offline wird nur ausgesiebt, in die Arena geht jeder
  Punkt, der die Regel besteht. Die Leseregel oben bleibt als Diagnose der Hypothese.
- **Vorbereitet 2026-12-03 (Nutzer: *"wir werden auf dieser maschine dem lambda sweep angehen"*), nichts gestartet:**
  Rezept `models/entity_g2_lambda_sweep.recipe.json` (aus dem b25-Rezept abgeleitet, Klassen `lam015` / `lam05` /
  `lam07` / `lam10`, geaendert nur `value_target_lambda_by_round`), Kette `tools/chains/entity_g2_lambda_sweep.ps1`
  (Hauptmaschine; erst Seed 1 aller Punkte, dann Seed 2, innerhalb eines Seeds 1,0 zuerst; nur Training, 8 Laeufe).
  Gelesen: lambda ist das Gewicht des Ausgangs (`engine/py/corpus_dataset.py`, `prepare_margin_side_mix`), 1,0 also
  der reine Ausgang; der Punkt ist als Liste gesetzt, damit derselbe Codepfad laeuft wie bei den anderen. Monolith
  `.cache_ff513b06368d.h5`, Val-Cache `.cache_caf6bcd32630.h5`, Manifest pdose2000 und `alphazero_g1-b58.pth` liegen
  auf der Hauptmaschine vor. UNGEPRUEFT: dass lambda den Cache-Schluessel nicht aendert (Pruefung beim Start: Log
  `Schluessel ff513b06368d bestaetigt`, sonst abbrechen und NICHT neu mergen).

**Rundentabelle des Sweeps (Nutzer 2026-12-04: *"du siehst dir nur den gesamten wert kopf und policy an, aber nicht
ueber die runden hinweg. es ist bekannt dass runde 1 staerker durch die partieausgang verzerrt wird als runde 5"*;
registriert VOR dem Lauf, Diagnose):** `epoch_history` traegt nur einen gepoolten Brier und einen gepoolten
Policy-Verlust je Epoche (geprueft am Manifest von g2-b27s1: keine Felder je Runde), die Kopplungs-Lesung oben ist
also ueber alle Runden gemittelt. **Messung:** Brier je Runde R1-R5 gegen den reinen Ausgang auf dem Tessa-Val-Satz
(150 Dateien, Einheit Brier je Zustand, Runde des Zustands) fuer jede der 8 Epochen jedes lambda-Punkts und beider
Seeds, dazu je Runde der Brier des Suchwerts und der Konstanten; gepaart mit Datei-Bootstrap jeder Punkt gegen
lambda 0,3 an DERSELBEN Epoche. Dafuer wertet die Auswertungskette g2-b25 an allen acht Epochen aus
(`lambda_sweep_g2-b25sN_epochs_val_eval.json`, gleiche Val-Liste und Umgebung wie die Auswahlregel); die Tabelle baut
`tools/probes/lambda_sweep_readout.py` (Block `rounds`). Die Policy gibt `checkpoint_val_eval.py` nur gepoolt aus
(`policy_val_loss_pooled`), sie steht je Epoche, nicht je Runde. **Leseregel:** "lambda je Runde" ist gestuetzt, wenn
in beiden Seeds ein hoeheres lambda in R1 oder R2 signifikant schlechter ist als 0,3 und in R5 an derselben Epoche
nicht schlechter (oder besser); dann waere ein Arm mit rundenabhaengigem `value_target_lambda_by_round` (frueh tief,
spaet hoch) der Folgekandidat, als eigener Arm nach Nutzer-Entscheid. Ist der Schaden in allen Runden gleich
gerichtet, bleibt es bei der gepoolten Lesung. Die Auswahlregel des Arena-Stands (R3-R5) bleibt davon unberuehrt.

**ERGEBNIS lambda-Sweep ohne Maske (2026-12-04; 8 Trainings, je 8 Epochen, Sweep 24.501 s, je Training 3.005 bis
3.145 s; Auswertungskette `tools/chains/entity_g2_lambda_sweep_select.ps1` 1.240 s; Cache-Schluessel `ff513b06368d`
bei jedem Lauf bestaetigt):**
- **Kopplungs-Hypothese: WIDERLEGT nach der Leseregel, in beiden Seeds** (`lambda_sweep_readout.json`, Block
  `coupling_verdict`; Grundmenge g2-Val-Split 40 Dateien, gepoolter Brier gegen den rohen Ausgang aus `epoch_history`,
  ein Lauf je Zelle, ohne KI). Brier-Anstieg vom Minimum bis zur Policy-Epoche (in allen 10 Laeufen Epoche 7) fuer
  lambda 0,15 / 0,3 / 0,5 / 0,7 / 1,0: Seed 1 +0,00626 / +0,00783 / +0,01110 / +0,01612 / +0,02786, Seed 2 +0,00451 /
  +0,00619 / +0,00956 / +0,01339 / +0,02596. Der Anstieg WAECHST monoton mit lambda, er faellt nicht; mehr reiner
  Ausgang macht das Ueberpassen des Werts staerker, nicht schwaecher. Policy-Minimum in derselben Reihenfolge: Seed 1
  1,2758 / 1,2761 / 1,2766 / 1,2774 / 1,2797, Seed 2 1,2779 / 1,2770 / 1,2775 / 1,2789 / 1,2799.
- **"Beimischung noetig": BELEGT** (`lambda_sweep_readout_admixture_pairs_s{1,2}.json`; Tessa-Val-Satz 150 Dateien,
  302.995 Zustaende, Brier je Zustand, Datei-Bootstrap, Differenz Bezug minus 1,0). lambda 1,0 an Epoche 1 gegen 0,7 an
  Epoche 1: R3 -0,00139 [-0,00202; -0,00071] (Seed 1), -0,00116 [-0,00173; -0,00066] (Seed 2), R4 in beiden Seeds
  ebenfalls ganz unter 0; gegen 0,5 an Epoche 1 dasselbe Bild (R3 -0,00195 / -0,00151, beide KI unter 0). Die Paare
  gegen 0,15 und 0,3 stehen im Artefakt, vergleichen aber in drei von vier Faellen Epoche 2 gegen Epoche 1 und tragen
  das Urteil nicht.
- **Auswahlregel des Arena-Stands** (`arena_epoch_g2-bNNsN.json`, Bezug g2-b25sN Epoche 2): g2-b27 (1,0) und g2-b18
  (0,7) in beiden Seeds KEIN Arena-Stand (jede Epoche in R3 oder R4 schlechter); g2-b17 (0,5) Seed 1 kein Arena-Stand,
  Seed 2 Epoche 3 (Policy 1,2907 gegen 1,2982; R2 dabei -0,00266 [-0,00462; -0,00088], R2 steht nicht in der Regel);
  g2-b08 (0,15) Seed 1 Epoche 2 (Policy 1,29698 gegen 1,29718, praktisch gleich), Seed 2 Epoche 3 (Policy 1,2900 gegen
  1,2982). In keinem Lauf besteht eine Epoche ab 4. Der Policy-Gewinn der gewaehlten Staende ist der einer Epoche mehr,
  nicht der von lambda (HERLEITUNG: g2-b25 selbst hat an Epoche 3 Policy 1,2899 in Seed 2, `epoch_history`).
- **Rundentabelle** (`lambda_sweep_readout_rounds_pairs_s{1,2}.json`, 32 Paare je Seed gegen lambda 0,3 an derselben
  Epoche; Zellen ueber alle Zustaende der Runde, n R1 57.147, R2 67.540, R3 65.846, R4 63.659, R5 48.803): der Schaden
  hoeherer lambda ist in ALLEN Runden gleich gerichtet und am groessten in R2 und R3, nicht in R1. An Epoche 8, lambda
  1,0 gegen 0,3, Seed 1 / Seed 2: R1 0,2501 gegen 0,2415 / 0,2495 gegen 0,2409 (1,0 liegt damit auf der Konstanten
  0,2500), R2 0,2656 gegen 0,2333 / 0,2658 gegen 0,2319, R3 0,2488 gegen 0,2168 / 0,2473 gegen 0,2154, R4 0,1952 gegen
  0,1739 / 0,1966 gegen 0,1751, R5 0,1040 gegen 0,0963 / 0,1050 gegen 0,0979. R5 ist am wenigsten empfindlich: lambda
  0,5 ist dort in Seed 2 an keiner Epoche signifikant schlechter, in Seed 1 nur an Epoche 4 und 5; signifikant BESSER
  ist ein hoeheres lambda in R5 nur an Epoche 1 von Seed 1 (0,0992 gegen 0,0998). Nach dem Buchstaben der Leseregel ist
  "lambda je Runde" damit gestuetzt (lambda 0,5 in R2 ab Epoche 3 in beiden Seeds signifikant schlechter, in R5 an
  Epoche 3 nicht); die Regel trennt aber schlecht, denn zugleich ist der Schaden ueberall gleich gerichtet, und ein
  hoeheres lambda bringt in R5 keinen Gewinn. Lesung des Koordinators (HERLEITUNG): ein rundenabhaengiges lambda mit
  hohem R5 kostet in R5 wenig, gewinnt dort aber auch nichts; der Hebel liegt bei TIEFEREM lambda in R2 bis R4.
- **lambda 0,15 gegen 0,3:** an Epoche 1 und 2 kein Unterschied; ab Epoche 3 ist 0,15 in R3 in beiden Seeds
  signifikant besser (Epoche 7: +0,00231 [+0,00120; +0,00344] / +0,00265 [+0,00150; +0,00374]), in R4 ab Epoche 6
  (Seed 1) bzw. 5 (Seed 2), in R5 nie; Policy an Epoche 7 +0,00056 [+0,00008; +0,00103] / +0,00054 [+0,00014;
  +0,00095]. Die Reihe ist bis zum unteren Rand monoton, der Rand ist offen; ein Punkt unter 0,15 ist nicht gemessen
  (Nutzer-Entscheid). 0,15 bremst den Verfall, hebt ihn aber nicht auf: auch dort besteht keine Epoche ab 4.
- **Folge:** der reine Ausgang als Ziel verschlechtert den Kopf mit jeder Epoche. Zum Vergleich der Brier des
  Suchwerts R1-R5: 0,2387 / 0,2221 / 0,1994 / 0,1615 / 0,0954, allerdings nur auf der Teilmenge mit Suchwert (n 43.479
  / 44.306 / 44.026 / 42.638 / 30.936) und damit nicht zellengleich mit der Tabelle; in R1 bis R4 liegt er unter jedem
  Netzstand der Tabelle, in R5 gleichauf. Arena-Kandidaten nach der Regel: g2-b08s1 Epoche 2, g2-b08s2 Epoche
  3, g2-b17s2 Epoche 3, je gegen g2-b28sN (A1, Export, Paritaet vorher). Kette (VOR dem Lauf, nur syntaktisch
  geprueft): `tools/chains/entity_g2_lambda_sweep_arena.ps1`; A1 mit der Rezeptklasse des Arms (seinem lambda) und
  seinem eigenen Trainings-Manifest, Spec gleich g2-b28sN (die mit der von g2-b01sN identisch ist, geprueft per
  Diff der s1-Dateien), Arena in der registrierten Bauform. Erwartung des Koordinators (HERLEITUNG, vor dem Lauf):
  g2-b08s1 Epoche 2 ist offline von g2-b25s1 Epoche 2 nicht zu unterscheiden, dort ist kein Unterschied zu
  erwarten; die beiden Epoche-3-Staende messen vor allem "eine Epoche mehr Policy bei gehaltenem Wert".

**ERGEBNIS Arenen der Sweep-Punkte gegen g2-b28sN (2026-12-04; drei Ketten nacheinander, kein anderer Lauf dieser Sitzungsfamilie gemeldet):
kein Punkt unterscheidet sich nachweisbar von g2-b28.** Bauform wie registriert (A = g2-b28sN, B = Sweep-Punkt,
gespiegelt, @400, c_puct 1,5, Blockgroesse 5, Basis-Seed 20263101, feste 200 Paare, `MOSAIC_ENTITY_NATIVE=1`).
Grundmenge je Zeile: 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren; Einheit Margin: Punkte je Partie, B minus
A, Mittel und SE ueber die Blockmittel (aus `per_pair_scores` nachgerechnet).

| B (lambda, Epoche) | A | Margin B minus A | SE | z | Siege B : A | Artefakt |
|---|---|---|---|---|---|---|
| g2-b08s1 (0,15, Ep. 2) | g2-b28s1 | -0,49 | 0,967 | -0,51 | 193 : 207 | `paired_g2-b28s1_vs_g2-b08s1_s20263101_fixed200.json` |
| g2-b08s2 (0,15, Ep. 3) | g2-b28s2 | -1,82 | 0,945 | -1,93 | 190 : 210 | `paired_g2-b28s2_vs_g2-b08s2_s20263101_fixed200.json` |
| g2-b08 gepoolt (80 Bloecke) | g2-b28 | -1,16 | 0,676 | -1,71 | 383 : 417 | beide |
| g2-b17s2 (0,5, Ep. 3) | g2-b28s2 | +1,22 | 0,667 | +1,82 | 206 : 194 | `paired_g2-b28s2_vs_g2-b17s2_s20263101_fixed200.json` |

- **Lesung:** keine Zeile erreicht z >= 2 oder z <= -2. lambda 0,15 liegt in beiden Seeds unter g2-b28, lambda 0,5
  (ein Seed, weil Seed 1 keinen Arena-Stand hat) darueber; ein Ein-Seed-Wert mit z +1,82 ist kein Beleg fuer 0,5.
  Die Erwartung "g2-b08s1 ohne Unterschied" ist eingetreten; die Epoche-3-Staende zeigen in entgegengesetzte
  Richtungen und stuetzen damit "eine Epoche mehr Policy hilft" nicht.
- **Abnahmen vor der Arena:** A1 in allen drei Laeufen ohne Runde R1-R4, deren Block im Brier signifikant schlechter
  als der Hauptkopf ist (`round_block_posttrain_g2-b08s1.json`, `_g2-b08s2.json`, `_g2-b17s2.json`, Pruefhaelfte 75
  Dateien, beide Lesarten mit und ohne Fruehstopp); Paritaet nativ gegen PyTorch bestanden, groesste Abweichung
  3,1e-05 / 3,8e-05 / 3,4e-05 bei Toleranz 1e-03 (n = 600 Zustaende je Lauf).
- **Standard-Kennzahlen** (Mittel je Partie, n = 400 Bretter je Seite; B / A; Quellen `arena_columns_<v>_vs_b28_`
  und `plate_points_<v>_vs_b28_s20263101.json`):

| Kennzahl | b08s1 / b28s1 | b08s2 / b28s2 | b17s2 / b28s2 |
|---|---|---|---|
| eigene Punkte | 56,60 / 57,09 | 55,82 / 57,65 | 57,01 / 55,80 |
| volle Spalten | 0,943 / 1,033 | 0,915 / 1,063 | 1,018 / 1,003 |
| Spalten >= 4 | 2,29 / 2,35 | 2,29 / 2,35 | 2,26 / 2,34 |
| Spalten >= 3 | 3,31 / 3,35 | 3,27 / 3,33 | 3,23 / 3,42 |
| Reihen: Fuellung Summe | 18,17 / 17,99 | 17,77 / 18,38 | 17,72 / 18,32 |
| Reihen: lange vollendet | 3,13 / 3,12 | 3,10 / 3,19 | 3,01 / 3,15 |
| Strafleiste | 9,19 / 8,91 | 8,77 / 9,37 | 8,78 / 9,76 |
| Endwertung (Platten gesamt) | 7,59 / 7,88 | 7,50 / 8,31 | 8,04 / 7,65 |

- **Plattenpunkte je Kriterium, gepaart A minus B** (Grundmenge: Paare mit aktivem Kriterium, 61 bis 89 Paare):
  Vertikale Reihen sind das einzige Kriterium, das in beiden lambda-0,15-Arenen gleich gerichtet und mit KI ohne
  Null ausfaellt: +1,89 [+0,67; +3,12] (Seed 1) und +1,43 [+0,25; +2,62] (Seed 2), je n = 61 Paare; gegen g2-b17s2
  -0,69 [-1,80; +0,42]. Diagonale Reihen wechseln zwischen den Seeds das Vorzeichen (-0,48 / +0,54, beide KI ohne
  Null), also kein Befund. Gegen g2-b17s2 schliesst kein Kriterium die Null aus; dort traegt die Strafleiste
  (g2-b28s2 +0,98 Strafpunkte mehr, KI [+0,12; +1,85], n = 200 Paare).
- **Laufzeit:** Ketten 3.870 / 3.948 / 3.863 s; davon Arena 3.162 / 3.206 / 3.174 s (7,90 / 8,02 / 7,93 s je
  Partie, 14 Threads), A1 666 / 698 / 649 s.

**Train/Val-Brier-Test nach dem Sweep (Nutzer 2026-12-04: *"nimm den train/val brier test nach dem sweep auf"*;
registriert VOR dem Lauf; ERGEBNIS registriert 2026-12-04, beide Lesungen gestuetzt):**
- **Anlass:** g2-b27s1 (lambda 1,0) hat das Brier-Minimum in Epoche 1 (0,18568) und steigt bis Epoche 8 auf 0,21760;
  g2-b25s1 (lambda 0,3) steigt vom Minimum (Epoche 1, 0,18434) bis zur Policy-Epoche 7 um +0,0078, g2-b27s1 um
  +0,0279 (`epoch_history`, Val-Split der eigenen Partien, 40 Dateien, ein Seed, ohne KI). Die Unterstichprobe
  `margin_value_subsample_q` 0,25 zieht je Epoche neu, aber INNERHALB jeder Partie (`engine/py/margin_dist.py`,
  `value_subsample_mask`): jede Partie ist in jeder Epoche mit rund einem Viertel ihrer Zeilen vertreten, und alle
  tragen denselben Ausgang.
- **Frage:** lernt der Wertkopf die Ausgaenge der Trainingspartien auswendig (Partie-Ebene), oder verschiebt sich
  seine Vorhersage auch auf den Trainingspartien (Drift, keine Luecke)?
- **Messung:** Brier gegen den reinen Ausgang je Runde und gesamt (`tools/checkpoint_val_eval.py`, Block
  `round_brier`) fuer alle 8 Epochen-Checkpoints `_p_epE` der vier Sweep-Punkte, beide Seeds, auf zwei Dateimengen
  derselben Klasse: (a) die 40 Val-Dateien des Laufs, (b) 40 Trainingsdateien, fest gezogen aus den uebrigen
  `selfplay_g1-b58-policy_*`-Dateien des Val-Pools (gleicher Erzeuger, gleiche Klasse; der Unterschied ist nur die
  Zugehoerigkeit zum Training). Grundmenge: Zustaende mit bekanntem Ausgang in je 40 Dateien; Einheit: mittlerer
  quadratischer Fehler je Zustand. Luecke = Val minus Train je Epoche, KI per Datei-Bootstrap je Menge. g2-b25
  (0,3) wird mitgemessen: seine Epochen-Checkpoints 1-8 beider Seeds liegen seit 2026-12-04 auf der Hauptmaschine
  (von der zweiten Maschine kopiert, SHA256 gleich; Nutzer: *"hol dir die b25 epochen checkpoints auch"*).
- **Leseregel:** "Auswendiglernen auf Partie-Ebene" gilt als gestuetzt, wenn bei lambda 1,0 in beiden Seeds der
  Train-Brier von Epoche 1 bis 8 faellt (KI der Differenz ganz unter 0), waehrend der Val-Brier steigt; als
  widerlegt, wenn der Train-Brier mit dem Val-Brier steigt. Zweite Lesung: waechst die Luecke an der letzten Epoche
  in beiden Seeds monoton mit lambda, wirkt die Beimischung des Suchwerts als Regularisierung. Reine Diagnose, kein
  Rezept-Entscheid; Folgerungen (etwa Unterstichprobe auf Partie-Ebene) werden eigens registriert.
- **Bau (2026-12-04, VOR dem Lauf):** Dateimengen `tools/build_train_val_brier_file_sets.py`, Kette
  `tools/chains/entity_g2_train_val_brier.ps1` (je Arm und Seed zwei Aufrufe von `checkpoint_val_eval.py`, Umgebung
  `tools/chains/entity_g2_train_val_brier_env.json`), Auswertung `tools/probes/train_val_brier_readout.py` (Test
  `tools/tests/test_train_val_brier_readout.py`, synthetisch).
- **Dateimengen (geprueft, `evaluations/artifacts/train_val_brier_file_sets.json`):** der Val-Split steht in keinem
  Manifest; nachgerechnet wie `train.py` (Block `MOSAIC_VAL_POOL`: Fenster 2.600 Dateien, val_frac 0,0154, Pool 200
  Dateien, Split-Seed 20260707) ergibt er 40 Dateien, gleich `data/window_entity_g2_val.txt`. Die 40 Trainingsdateien
  sind `random.Random(20261204).sample` aus den 160 Pooldateien ausserhalb des Splits; alle 40 stehen in
  `data/window_entity_g2_train.txt`, und die vier vorliegenden Manifeste (g2-b27s1, g2-b18s1, g2-b25s1/s2) tragen
  weder `train_file_limit` noch `MOSAIC_DATA_EXCLUDE`. Listen: `data/train_val_brier_g2_val.txt`,
  `data/train_val_brier_g2_train.txt`. Der Beleg am Lauf selbst folgt mit der Messung: die Auswertung vergleicht den
  Val-Brier jeder Epoche mit `epoch_history` (Toleranz 1e-4) und meldet eine Abweichung als rote Pruefung.
- **Festlegungen beim Bau (VOR dem Lauf, Koordinator der Subsitzung):** gelesen wird an der Rundenmenge gesamt
  (`all_rounds`, Zeilen mit bekanntem Ausgang und Wertgewicht > 0), R1-R5 werden mitberichtet. "Faellt" heisst wie
  registriert KI der Differenz Epoche 8 minus Epoche 1 ganz unter 0; "steigt" heisst Punktschaetzer der Differenz
  > 0, das KI steht daneben; alles andere ist "nicht entschieden". "Monoton" heisst streng steigend ueber lambda
  0,15 / 0,3 / 0,5 / 0,7 / 1,0. Bootstrap 1.000 Ziehungen mit der Datei als Block; innerhalb einer Menge gepaart,
  Val und Train unabhaengig gezogen (verschiedene Dateien).
- **ERGEBNIS (2026-12-04, Lauf 07:06-07:20, `evaluations/artifacts/train_val_brier_readout.json`, Einzelartefakte
  `train_val_brier_<arm>sN_<val|train>.json`):** Lesung 1 gestuetzt, Lesung 2 gestuetzt. Alle Pruefungen PASS: Val-Brier
  jeder Epoche gleich `epoch_history` (Toleranz 1e-4, 80 Checkpoints), Version und Epoche im Checkpoint-Kopf, Dateinamen
  gleich den Listen, Umgebung gleich der Umgebungsdatei; der Val-Cache `.cache_caf6bcd32630.h5` wurde gefunden.
  Grundmenge je Checkpoint: 82.413 Zustaende (Val, 40 Dateien) und 82.584 Zustaende (Train, 40 Dateien), Rundenmenge
  gesamt; Einheit mittlerer quadratischer Fehler je Zustand; KI 95 % per Datei-Bootstrap (1.000 Ziehungen).
  - **Lesung 1 (lambda 1,0, g2-b27):** Epoche 8 minus Epoche 1, Train-Brier -0,0559 [-0,0630; -0,0491] (s1) und
    -0,0567 [-0,0626; -0,0502] (s2), Val-Brier +0,0319 [+0,0254; +0,0388] und +0,0277 [+0,0217; +0,0340]. Der Wertkopf
    wird auf seinen Trainingspartien besser (0,176 auf 0,120), auf den Val-Partien derselben Klasse schlechter (0,186 auf
    0,218 bzw. 0,213): Auswendiglernen auf Partie-Ebene, keine Drift. Dasselbe Vorzeichenmuster (Train-KI ganz unter 0,
    Val-Differenz > 0) zeigen alle 10 Laeufe, auch lambda 0,15 (Train -0,022/-0,020, Val +0,008/+0,006, s1/s2).
  - **Lesung 2 (Luecke Val minus Train an Epoche 8):** s1 0,030 / 0,038 / 0,050 / 0,066 / 0,097, s2 0,026 / 0,034 /
    0,045 / 0,061 / 0,094 bei lambda 0,15 / 0,3 / 0,5 / 0,7 / 1,0, in beiden Seeds streng steigend. Die KI benachbarter
    lambda ueberlappen (etwa s1 0,15 [0,015; 0,045] gegen 0,3 [0,023; 0,052]); "monoton" ist wie festgelegt eine Aussage
    ueber die Punktschaetzer, getrennt sind die Enden (0,15 und 1,0 in beiden Seeds disjunkt). An Epoche 1 ist die
    Luecke in keinem Lauf von 0 getrennt (bei lambda 1,0 +0,010, KI schliesst 0 ein).
  - **Laufzeit (gemessen):** Kette 833 s Wanduhr, davon Netzauswertung 817 s ueber 20 Aufrufe (0,128 s je Datei mal
    Checkpoint, cuda, 6 Threads) und einmaliger Cache-Bau der Trainingsmenge 172,8 s.
  - Reine Diagnose; Folgerungen fuer das Rezept zieht diese Messung nicht (siehe Leseregel).

**g2-b30: Akteur und Kritiker aus zwei fertigen Netzen (Auftrag des Koordinators 2026-12-04 im Namen des Nutzers;
registriert VOR dem Lauf; Werkzeuge gebaut 2026-12-04, nichts gemessen):**
- **Anlass:** der Wert-Brier ist nach Epoche 1-2 am besten und verfaellt danach, die Policy erreicht ihr Minimum erst
  in Epoche 7; beide teilen einen Rumpf. g2-b25 (Epoche 7) verlor gegen g2-b01, g2-b28 (Epoche 2) nicht (Absaetze
  "ERGEBNIS Arena g2-b25 gegen g2-b01" und "ERGEBNIS Arena g2-b28 gegen g2-b01"); ein neuer Wertkopf auf dem spaeten
  Rumpf (g2-b10, g2-b26) brachte in der Arena nichts. Geprueft wird hier ohne Training, ob die Trennung von Akteur
  (Policy) und Kritiker (Wert) Spielstaerke bringt.
- **Netz g2-b30sN:** ein ONNX mit zwei vollstaendigen Entity-Netzen nebeneinander, `policy` aus g2-b25sN, alle anderen
  Ausgaenge (`value`, `value_p`, `value_eu`, Margin-Logits, A1-Bloecke, `points`, `opp_points`) aus g2-b28sN, Blattwert
  `eu` wie bei den Einzelexporten. Export `tools/export_actor_critic_onnx.py` (nutzt den Exportweg von
  `export_onnx.py`, Herkunft mit SHA256 in `.onnx.sources.json`), Spec = Spec von g2-b28sN (hashgleich zu g2-b25sN und
  g2-b26sN, geprueft 2026-12-04 an g2-b28sN/g2-b26sN; die Kette prueft b25 gegen b28 vor dem Start). Geprueft
  2026-12-04: beide Checkpoint-Familien haben Flachbreite 890, Planes 79 Kanaele, d_model 48, Policy 415; A1 aendert
  nur die Rundenbloecke (g2-b28s1 gegen `alphazero_g2-b25s1_p_ep2.pth`: alle 65 gemeinsamen Tensoren bitgleich).
- **Inferenzpfad: tract auf BEIDEN Seiten, nicht nativ.** Die native Entity-Inferenz erkennt ein Netz am Initializer
  `conv.pos` (`engine/src/entity_infer.rs` `onnx_is_entity`) und liest benannte Gewichte eines einzigen Netzes; im
  zusammengesetzten Graphen heissen sie `actor.*`/`critic.*` (HERLEITUNG aus der torch-Namensgebung, die Paritaet
  prueft die Ablehnung). Mit `MOSAIC_ENTITY_NATIVE=1` fiele g2-b30 still auf tract zurueck (`engine/src/net.rs`
  `build_entity_native` gibt `None`), die Einzelseite liefe nativ. Ein nativer Pfad fuer zwei Teilnetze waere eine
  Engine-Aenderung (Wheel-Bau, Anker-Invarianz, Nutzer-Entscheid) und ist NICHT gebaut. Die Kette setzt
  `MOSAIC_ENTITY_NATIVE=0`. Folge: diese Arenen sind mit den nativen Arenen der Linie nicht direkt gepaart; tract und
  nativ duerfen je Ausgabewert bis 1e-3 abweichen (Lade-Selbstpruefung, `net.rs` ENTITY_NATIVE_SELFCHECK_TOL).
- **Paritaet VOR der Arena** (`tools/probes/actor_critic_parity.py`, tract ueber `mosaic_rust.onnx_eval`, 120
  Zustaende aus `data/selfplay_v35-b16-policy-s400_*.pkl`, Toleranz 1e-3 je Ausgabewert): Policy gleich dem
  Arena-ONNX von g2-b25sN, Wertzeile und `points` gleich dem von g2-b28sN, tract gleich PyTorch; Gegenprobe, dass
  Policy von g2-b28sN und Wert von g2-b25sN abweichen; die native Inferenz muss das ONNX ablehnen. Rot heisst: keine
  Arena, Log melden.
- **Bauform:** je Seed zwei gespiegelte Arenen, Kette `tools/chains/entity_g2_b30.ps1`: (1) A = g2-b28sN, B = g2-b30sN
  (nur die Policy verschieden: Epoche 7 statt 2 bei gleichem Wert); (2) A = g2-b25sN, B = g2-b30sN (nur Wert, `points`
  und `opp_points` verschieden). Je Arena feste 200 Paare mit mitgeschriebenem SPRT (`--fixed-length`, H1 0,65), @400
  beide Seiten, c_puct 1,5, Blockgroesse 5 (40 Bloecke je Seed), Basis-Seed 20263101, eigene Specs,
  `--log-games`, `--no-promote-winner`, 14 Threads.
- **Entscheidungsmetrik:** je Arena Margin B minus A (Punkte je Partie; Grundmenge Paare der Arena; Block-SE aus
  Bloecken zu 5 Paaren), je Seed (40 Bloecke) und gepoolt ueber beide Seeds (80 Bloecke), mit z und 95-%-KI. Siege und
  Block-z der Siegquote werden mitberichtet, entscheiden aber nicht.
- **Leseregel (gepoolt, je Arena):**
  - **Gewinn:** gegen g2-b28 z >= 2 UND gegen g2-b25 z >= 2. Die Trennung bringt Staerke ueber beide Einzelstaende.
    Folgefrage (Wert-Gradient vom Rumpf abklemmen, zwei Tuerme im Training) oeffnet sich NUR als Nutzer-Entscheid,
    nichts davon wird aus diesem Ergebnis heraus gebaut oder gestartet.
  - **Null:** gegen g2-b28 |z| < 2. Die spaete Policy bringt auf dem fruehen Wert keine nachweisbare Staerke; die Linie
    "Akteur und Kritiker trennen" ist damit GESCHLOSSEN (neue Arme dieser Linie nur mit neuer Registrierung).
  - **Schaden:** gegen g2-b28 z <= -2. Die Policy der Epoche 7 schadet selbst auf dem Wert der Epoche 2; Linie
    geschlossen wie bei Null.
  - **Gemischt:** gegen g2-b28 z >= 2, gegen g2-b25 aber z < 2: kein Gewinn, Befund an den Nutzer.
  - Die Arena gegen g2-b25 allein beantwortet die Wertfrage bei fester spaeter Policy (traegt der fruehe Wert die
    spaete Policy?); sie wird immer mitberichtet. "KI enthaelt 0" ist kein Nachweis von Gleichheit, die Breite des KI
    steht dabei.
- **Dazu die sechs Kennzahlen** (`CLAUDE.md`), je Seite und Seed, als Differenz A minus B mit 95-%-KI ueber die Paare:
  Reihenfuellung, Spalten (voll, max. Hoehe, >= 3 / >= 4), Strafleiste, Plattenpunkte je Kriterium, eigene Punkte,
  Margin (`arena_column_probe.py`, `plate_points_from_arena.py`, `per_pair_scores`), dazu Tiling-Punkte und
  Rundenstrafen wie bei g2-b28. Hinweis ohne Entscheid: gleiche Paarnummern und Basis-Seed wie die Arenen gegen g2-b01
  erlauben einen Blick je gemeinsamem Block, wegen des anderen Inferenzpfads aber schwaecher als dort.
- **Voraussetzung, Stand 2026-12-04 (geprueft per Dateiliste `models/`):** `alphazero_g2-b28sN.pth`,
  `alphazero_g2-b28sN_leafeu.onnx` und `g2-b28sN.spec.json` liegen auf der Hauptmaschine; von g2-b25 liegen nur die
  Epochen-Checkpoints `_p_ep1..8`, NICHT der Arena-Stand mit A1 (`alphazero_g2-b25sN.pth`, `_leafeu.onnx`,
  `g2-b25sN.spec.json`). Der liegt auf der zweiten Maschine (A1 dort gelaufen, `round_block_posttrain_g2-b25sN.json`,
  Basis `_p_ep7`). Die Kette haelt ohne diese Dateien an; ein lokaler Nachbau per A1 waere nicht bitgleich (g2-b26:
  Bloecke reproduzieren A1 nur bis Brier-Differenzen unter 1e-5) und ist nicht vorgesehen.
- UNGEPRUEFT bis zum Lauf: dass tract den zusammengesetzten Graphen laedt und die Kernausgaenge per Name findet
  (Paritaet); ob die Suche `points`/`opp_points` ueberhaupt liest (die Spec setzt `score_utility_c` 0); Dauer. Anhalt
  (HERLEITUNG, keine Planungsgroesse): Netz-Aufruf Entity einthreadig tract 530 us gegen nativ 215 us bei Batch 1
  (`docs/measured_runtimes.md`, Zeile g1k), g2-b30 rechnet zwei Netze je Blatt; die nativen Arenen g2-b28 gegen
  g2-b01 brauchten 5,82 / 5,86 s je Partie bei 14 Threads. Die Arenen hier werden deutlich laenger dauern.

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

**Abhaengigkeiten, die die Reihenfolge festlegen (HERLEITUNG):** g2-b14 aendert den Cache, g2-b13 nur das Netz (Weg B); faellt einer
positiv aus, laufen spaetere Arme auf dem neuen Cache, also zuerst. g2-b10 braucht den Checkpoint von
g2-b01. Die Fenster-Arme g2-b02 bis g2-b07 sind voneinander unabhaengig.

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
- Stand g2-b13: im Bau. **Bauform ENTSCHIEDEN: Skalierung im Netz-Graphen** (Nutzer 2026-12-03: *"Ja, Weg B"*). Anlass:
  die Kanaele 77/78 liegen im Cache roh als uint8 (`corpus_dataset.py:223-247` `_pack_planes`, geprueft), Werte wie 1/6
  sind dort nicht speicherbar. Das Netz teilt deshalb selbst am Anfang des `forward` (Buchung x 100/12, Kanal 77 /6,
  Kanal 78 /3); Merkmalsbau und Caches bleiben unveraendert, **g2-b13 trainiert auf dem Cache von g2-b01** und aendert
  gegen g2-b01 nur das Netz. Kennung `mosaic.input_rescale` in den ONNX-`metadata_props`; gebraucht nur vom nativen
  Rust-Pfad, der das Netz selbst nachrechnet (`entity_infer.rs`). m_now liest weiter die rohen Buchungswerte mit /100.

## par.5c Netz-Audit vor dem Training von g2-b01 (gelaufen 2026-12-03, Nutzer: *"Erst Audit"*)

Pruefkanaele 1-4 der Stammdatei (`PREREG_entity_search_generations.md` Abschnitt "Pruefkanaele", Fahrplan Nr. 9),
VOR dem Start von g2-b01. Pruefung 5 (Wirkungs-Inventur) gehoert zum ersten Checkpoint nach einem Korrektur-Umbau und
entfaellt hier. **Verdikt: kein Defekt in Eingaengen, Zielen oder Kodierer; kein Korrektur-Umbau vor g2-b01 noetig.**
Zwei Restbefunde des Wertkopfs (Punkt 2) sind Kalibrierung, keine Bauform-Fehler.

1. **Eingangs-Inventur** auf dem Trainings-Monolithen von g2-b01 (`.cache_d8f5cca700e7.h5`; Stichprobe 200.000 von
   4.916.099 Zustaenden, Seed 0; Einheit Rohwert nach Normierung; Artefakt `input_range_survey_g2_b01_train.json`,
   40,3 s). Bild wie auf dem g1-Cache (Stammdatei, ERGEBNIS (1)): Punktestaende 0 bis 0,86/0,92 mit p99 0,52/0,54,
   Buchung genau [-0,12; 0] (Std 0,024, 52 bzw. 54 % ungleich 0), Ebenen-Kanaele 77/78 unnormiert (0-6, Std 1,19;
   0-3, Std 0,65). Flags: 420 binaer, 22 konstant (g1: 23), 32 klein (ueberwiegend duenn besetzt, nicht klein
   skaliert), keine Spalte gross. Nichts Neues gegenueber dem bekannten Skalen-Befund (Buchung `/12`, Kanaele 77/78);
   der Umbau bleibt der Arm g2-b13.
2. **Residuen-Report** des Erzeugers g1-b58 (Pruefhaelfte des Tessa-Val-Satzes, n 151.358 Zustaende aus 75 Dateien,
   Einheit u bzw. Wahrscheinlichkeit, Datei-Bootstrap 1.000; Artefakt `value_residual_report_g1-b58.json`, 79 s).
   Gesamt ohne Bias: err_u +0,0009 [-0,0011; +0,0029], err_p -0,0000 [-0,0024; +0,0023]. Auffaellig nach der Regel
   (KI ganz auf einer Seite, n >= 500), bei rund 30 Randgruppen je Fehlergroesse: **Runde 5** err_u +0,0132
   [+0,0104; +0,0158], err_p +0,0139 [+0,0108; +0,0171] (n 24.440; der Wertkopf ueberschaetzt die eigene Lage in der
   letzten Runde, robust); Gegner mit 3 Strafsteinen err_u +0,037 [+0,011; +0,063] (n 3.366, KI breit); Runden 1-4
   und "Startspielerstein an der Fabrik" mit Betraegen unter 0,006. **Offene Plattenkriterien** (nachgetragen 2026-12-03,
   Nutzer: unscharf statt Abstand zu einem Hoechstwert, die Raster-Maxima des Werkzeugs sind verworfen): Zahl der
   begonnenen, nicht abgeschlossenen Einheiten der drei aktiven Platten (Reihe/Spalte/Diagonale 1-5 von 6,
   Wildfelder teilweise, Rand 1-19 von 20, Eckplatte 1-3 von 4, leeres Spezialfeld, Reihe mit 1-4 Farben und nicht
   voll; `value_residual_report.py` `open_units`), Gruppen 0 bis 10 (10 = 10 und mehr), Ego und Gegner, Lauf auf der
   CPU (100 s; alle anderen Gruppen zahlengleich zum GPU-Lauf). Kein Verlauf ueber die Gruppen, die Mittel springen im
   Vorzeichen; auffaellig sind 7 von 44 Tests (zufaellig erwartet rund 2). Das einzige gerichtete Muster ist
   gespiegelt: **10 und mehr offene Einheiten beim Ego** err_u +0,015 [+0,005; +0,026], err_p +0,018 (n 27.270),
   **beim Gegner** err_u -0,015 [-0,025; -0,004], err_p -0,017 (n 27.766). Lesart (HERLEITUNG, ungeprueft): das Netz
   rechnet offenes Plattenpotenzial hoeher an, als es sich bis zum Ende einloest; vermutlich mit Runde 5 verflochten.
   **Kreuztabelle Runde x offene Einheiten** (Nutzer 2026-12-03: *"mach die kreuztabelle"*; Schalter
   `--cross-round-open`, Artefakt `value_residual_report_g1-b58_cross.json`, CPU 99 s; 246 Tests mit n >= 500, rund
   12 zufaellig auffaellig erwartet): die beiden gespiegelten Randbefunde sind KEIN gemeinsamer Mechanismus.
   (a) Ego 10 und mehr offen ist ein Runde-5-Effekt: R5/10+ err_u +0,027 (n rund 10.000, auffaellig), in R3 +0,011
   und R4 +0,006 nicht auffaellig; die uebrigen R5-Zellen liegen zwischen -0,011 und +0,009. Damit traegt diese eine
   Zelle (rund 40 % der R5-Zustaende) fast den ganzen R5-Befund (gewichtet rund +0,011 von +0,013): **der Wertkopf
   ueberschaetzt die eigene Lage in Runde 5, wenn noch viele Plattenkriterien offen sind**, also offenes Potenzial,
   das sich in der letzten Runde nicht mehr einloest. (b) Gegner 10 und mehr offen ist ein Mittelspiel-Effekt: R3/10+
   -0,038 und R4/10+ -0,017 (beide auffaellig), R5/10+ -0,001. Die restlichen auffaelligen Zellen sind klein besetzt
   (500 bis 1.500 Zustaende) und ohne Verlauf, im Rahmen der Mehrfachtests. Folge fuer die Abnahme von g2-b01 (statt
   nur U-Brier R5): die Zelle R5 x Ego 10+ gegen g1-b58 (Regel registriert 2026-12-03, par.9). Lesart
   (HERLEITUNG): der R5-Befund ist eine Kalibrierfrage des Wertkopfs, Kandidat fuer die Abnahme von g2-b01 (U-Brier R5
   gegen g1-b58).
3. **Zielpruefungen Z1-Z3** auf 200 Partien des g2-Fensters (38.566 Records; Artefakt
   `target_audit_window_entity_g2.json`, 195 s). Z1 (M*, `wdl_outcome`, Gleichstand) und Z2 (`m_now` mit und ohne
   Buchung, Abrechnung gegen die Engine): **0 Abweichungen**. Z3: `policy_target_valid` ueberall wie im Rezept; alle
   20.795 gelisteten Abweichungen sind `Z3.pol_w_value_only` (Policy-Gewicht des Laders auf Mehrfach-Zuegen der
   Value-only-Klassen). Das ist die bekannte Wirkung von `MOSAIC_IGNORE_POLICY_TARGET_VALID=1` (Rezept) und im
   Monolithen neutralisiert, weil alle Value-only-Klassen Nicht-Traeger sind (Traeger-Maske, 2.000 von 2.560
   Bloecken). Werkzeug-Korrektur dazu: `target_audit.py` uebernimmt `MOSAIC_CARRIER_MANIFEST` nicht mehr aus dem
   Trainingsrezept (keine Zieldefinition), statt abzubrechen.
4. **Perspektiv-Test des Kodierers** (`engine/src/perspective_invariance.rs`, Rust-Test, gruen): 200 Stellungen aus
   20 Zufallspartien; nach Tausch der Spielerbretter und aller am Spielerindex haengenden Felder (Liste im Modulkopf)
   sind Flachvektor (888), Ebenen und Buchungswerte BITGLEICH. Gegenprobe (nur Bretter getauscht, `current_player`
   stehen gelassen): mindestens 190 von 200 Vektoren aendern sich, der Test besteht also nicht trivial.

## par.6 Validierung

- **Fester externer Val-Satz** fuer den Vergleich ueber Generationen: die 150 Tessa-Val-Dateien des
  g1-Fensters (`data/window_entity_g1_k12_val.txt`), Brier je Runde gegen den reinen Ausgang
  (`tools/checkpoint_val_eval.py`, Block `round_brier`). Bleibt in allen Generationen gleich.
- **Val-Split der neuen Partien** (nach Partien getrennt) fuer die Epochenwahl.
- Zusaetzlich die Trennung "Datenmangel gegen Verteilungsverschiebung" aus Haupt-Prereg par.6b
  (zurueckgehaltene v34-b01-Dateien).

## par.7 Record-Felder VOR der Erzeugung (Projektlehre: ein Feld, das erst nach dem Start ins Wheel kommt, fehlt der ganzen Generation)

- **Zweiter Wurzelwert P(Sieg)**, falls die Suche mit V2 = E[u] spielt (Haupt-Prereg par.4j: dann ist
  `root_q` keine Siegwahrscheinlichkeit).
- **Tiling-Records fuer Netz-Tiling S1-S3** (Haupt-Prereg par.4i): heute traegt die Tiling-ID kein
  `space_index` und der Record nennt nur die Chip-Reihe, nicht die verbrauchten Chips; damit g2
  schon Lernmaterial fuer S1 liefert, muessen Zelle (Reihe, Slot, Feld) und Chip-Allokation (nach
  Farbsignatur) additiv in den Record.
- **F3, schwebende Wahl an Zwischenknoten** (Haupt-Prereg, K5-Befund F3; ENTSCHIEDEN, Nutzer 2026-12-01: *"ja, F3 vor g2 einbauen"*): Zustandsfelder der offenen Teilstufe (Platte und Slot vor der Rotation, offene Rueckgabe-Menge, offene Mondsteine samt bisheriger Reihenfolge) additiv in den Record, ohne Leck verdeckter Information; die neue Eingabebreite (Block aus `pending_stage.rs`) ist eine spaetere Netz-Aenderung.
- **Zaehler der Sims je Knotenart** im Self-Play-Einstieg (heute nur in der Arena verdrahtet,
  Haupt-Prereg par.10.20).
- Pruefung vor dem Start: je Feld einen Record des Probelaufs oeffnen und das Feld suchen.
- Teil e (Nutzer 2026-12-01: *"die ausgegebenen chips sollten nicht aus der hand verschwinden"*):
  ausgegebene Chips je Spieler als Gedaechtnis und die noch verdeckten Chips je Art.

**GEBAUT (2026-12-01, Commits `735639bd` Strafleisten-Feld, `3d3e0fcf` Record-Felder; Eintrag
Haupt-Prereg par.10.23):** additive Felder `tiling_choice` (Waehler s0/solver, S0-Zaehler,
verbrauchte Chips mit Farbsignatur und Art; die volle Zielzelle mit `space_index` stand schon in
`policy[0].action`), `root_win_p` (Besuchsmittel der unkorrigierten Blatt-P(Sieg), Umstellpunkt fuer
V2 `net_mcts.rs` `leaf_win_prob`), `search_sims` (Knotenart, Budget, gelaufen), im Zustand
`pending_stage` (F3) und `hidden_bonus_chip_kinds`, je Spieler `spent_bonus_chips`. Probelauf 20
Partien g1 mit Linien-Spec (`data/g2_fields_probe_20261201/`): Zugverlauf und alle Bestandsfelder
bytegleich zum vorigen Wheel, jedes Feld belegt (4.112 Records, Chip-Bilanz 20 in jedem Record).
Netzeingang und NUM_ACTIONS unveraendert.

## par.7b Dosispruefung: reichen die Partien? (Nutzer 2026-12-01: *"wie genau ueberpruefst du ob die partieanzahl ausreichend ist fuers self play bzw. fuers training?"*)

Gemessen, nicht geschaetzt, und zwar WAEHREND der Erzeugung (GPU-Training darf neben dem
CPU-Self-Play laufen, CLAUDE.md):
1. **Verdopplungskurve:** die Erzeugung schreibt Dateien in Bloecken; nach 1.000, 2.000, 4.000
   (ggf. 8.000) neuen Partien je ein Warmstart-Training nach dem g2-Rezept, 2 Epochen, 2 Seeds, mit
   demselben Altbestand. Gemessen auf dem festen Val-Satz (par.6): Brier je Runde gegen den reinen
   Ausgang und Policy-Val, gepaarte Differenz zwischen benachbarten Stufen mit Datei-Bootstrap.
2. **Regel:** weiter erzeugen, solange die letzte Verdopplung in mindestens einer der Runden 3-5
   eine Brier-Verbesserung mit CI ohne 0 bringt; stoppen, wenn zwei Verdopplungen hintereinander
   nichts Signifikantes bringen. Policy und Wert getrennt lesen (Projektlehre: Policy saettigt frueh,
   der Wertkopf ist hungrig), damit eine eventuelle Schwarm-Klasse (nur Wert) gezielt verlaengert
   wird.
3. **Ueberanpassungs-Signal je Stufe:** Epoche des Brier-Minimums und Abstand Train- zu Val-Verlust.
   Liegt das Minimum in Epoche 1 und steigt der Val-Brier danach steil (Muster Afterburner, par.10.17
   der Haupt-Prereg), ist der Korpus fuer den Kopf zu klein.
3b. **Leseregel zur Epoche des Minimums (Nutzer 2026-12-02: *"ja, trag die Leseregel ein"*):** es gibt keine
   Zielepoche. Gelesen wird die RICHTUNG ueber die Verdopplungsstufen: mit mehr Daten muss das Brier-Minimum spaeter
   kommen und der Abstand Train- zu Val-Verlust kleiner werden. Bleibt das Minimum trotz Verdopplung bei Epoche 1-2,
   fehlt nicht Datenmenge, sondern es liegt woanders (geteilter Rumpf; Test "Epochen entkoppeln", Wiedervorlage
   Stammdatei par.6c). Zur Einordnung (HERLEITUNG, nicht nachgemessen): mit Wert-Stichprobe q 1/4 sieht der
   Wertverlust je Epoche ein Viertel der Zeilen; Minimum in Epoche 2 heisst fuer den Wertkopf rund einen halben
   Durchgang durch die Wertzeilen. Bisher gemessen: Margin-Arme Minimum in Epoche 2 von 4 (Wertziel par.10.35).
4. **Zwei Val-Saetze** (Haupt-Prereg par.6b): beide schlechter = Datenmangel (mehr Partien), nur der
   Tessa-Satz schlechter = Verteilungsverschiebung (anderer Lehrer bzw. Altbestand).
5. **Abschluss:** eine Arena "Training auf voller gegen halbe Menge" nur, wenn die Offline-Kurve
   knapp ist (Praezedenz: Korpus-Dosis 2026-08, voll gegen halb 479:321, `PREREG_corpus_dose.md`
   laut Projektgedaechtnis).
Kosten (HERLEITUNG): je Stufe 2 Laeufe zu rund 10-15 min GPU plus Auswertung, parallel zur Erzeugung.

**Ausfuehrung 2026-12-03 (registriert VOR dem Lauf; Nutzer: *"setz die verdopplungskurve auf und starte"*, Lesart
"Policy-Dosis ueber Schwarm" per Rueckfrage, dann *"selbes spiel dann mit dem value kopf"*).** Die Erzeugung ist
abgeschlossen; die Kurven laufen deshalb als Teilmengen des fertigen g2-Fensters statt waehrend der Erzeugung.
- **Policy-Kurve:** Fenster und Val-Split wie g2-b01; Policy tragen die Sockel (560 Trainingsdateien, 5.600 Partien)
  plus 600 bzw. alle 2.000 Schwarm-Dateien (rund 11.600 / 25.600 Policy-Partien). Stufe 0 = g2-b01 Epoche 2.
  Die oberste Stufe ist "keine Maske" (Nutzer 2026-12-03: *"wuerd mich nicht stoeren wenn wir nicht mehr zwischen
  policy und value unterscheiden muessen"*, dann *"mach pdose2000"*; ersetzt die zuerst registrierte Stufe 1.800,
  bevor sie gerechnet war). Begruendung des Nutzers fuer das Gewicht der Policy: *"die policy ist nochmal
  wichtiger wegen unserem lambda wert im blatt"*. Lesart (HERLEITUNG): bei `value_target_lambda_by_round` 0,3
  stammt der groessere Teil des Wertziels aus dem Suchwert der Wurzel, und den lenkt der Prior; die Policy
  wirkt damit ueber das Ziel auch auf den Wertkopf.
- **Leseregel "Maske faellt":** ist pdose2000 auf dem Tessa-Val-Satz in beiden Seeds bei Policy-Val nicht
  signifikant schlechter als Stufe 0 und beim Brier keiner der Runden 3-5 signifikant schlechter (gepaart,
  Datei-Bootstrap wie unten), entfaellt die Traeger-Maske ab dem naechsten Arm: kein Traeger-Manifest, alle
  Dateien tragen beide Ziele. Wird Policy-Val signifikant schlechter, bleibt die Maske; Vermutung dazu
  (HERLEITUNG, ungeprueft): die Policy-Ziele des Schwarms stammen aus seiner billigeren Wert-Suche.
- **Wert-Kurve:** Traeger-Maske wie g2-b01; Fenster = alle 600 Sockel-Dateien plus 500 bzw. 1.000 Schwarm-Dateien
  (Trainingsteil 1.060 / 1.560 Dateien), volle Stufe 2.000 = g2-b01 Epoche 2. `val_frac` = 40/Fenster, damit
  derselbe Val-Satz von 40 Dateien gezogen wird (Pool und Split-Seed unveraendert; die Kette bricht ab, wenn der
  nachgerechnete Val-Satz abweicht).
- Teilmengen je Schwarm-Klasse anteilig und verschachtelt (`tools/build_dose_curve_g2.py`, Seed 20261203); Rezept
  `models/entity_g2_dose.recipe.json` (g2-b01-Rezept mit 2 Epochen, lr_t_max 12, also dieselbe LR-Kurve wie die
  ersten beiden Epochen von g2-b01; Annahme dabei: Epoche 2 eines 8-Epochen-Laufs gleicht einem 2-Epochen-Lauf bis
  auf GPU-Nichtdeterminismus); je Stufe 2 Seeds; Kette `tools/chains/entity_g2_dose_curve.ps1`, Namen
  `g2-b19`..`g2-b22` mit Modellen `g2-bXXsN_p` (Armtabelle par.5b). Monolithen aus den vorhandenen Bloecken zusammengefuegt.
- **Epochen der Wert-Stufen (Nutzer 2026-12-03 *"ja, setz das so um"*, vor deren Start):** eine Epoche ist ein voller
  Durchlauf ueber den Trainingsteil (`train.py:2048-2060`, DataLoader ueber den ganzen Datensatz, Schleife `:2644`).
  Bei 2 Epochen bekaemen g2-b21/g2-b22 nur rund 41 % / 61 % der Gradientenschritte der vollen Stufe (Trainingsteil
  1.060 / 1.560 statt 2.560 Dateien; Verhaeltnis ueber Dateien, nicht ueber Zeilen gezaehlt), und "mehr Daten"
  waere mit "mehr Schritte" vermengt. Deshalb **g2-b21 5 Epochen, g2-b22 3 Epochen** (Klassenwert `epochs` im
  Rezept), lr_t_max bleibt 12; verglichen wird je Stufe die **Brier-beste Epoche auf dem g2-Val-Split** (Policy:
  Policy-val-beste Epoche), nicht eine feste Epoche. Rest-Konfund (HERLEITUNG): die spaeten Epochen laufen auf
  kleinerer LR als Epoche 2 der vollen Stufe. Die Policy-Stufen g2-b19/g2-b20 bleiben bei 2 Epochen: gleicher
  Trainingsteil wie g2-b01, also gleiche Schrittzahl.
- **Auswertung (Regel wie Punkt 2, getrennt je Kopf):** fester Tessa-Val-Satz (150 Dateien), Brier je Runde gegen
  den reinen Ausgang und Policy-Val, gepaarte Differenz benachbarter Stufen mit Datei-Bootstrap, je Seed. Ein Kopf
  gilt als *nicht satt*, wenn die letzte Verdopplung in beiden Seeds eine Verbesserung mit KI ohne 0 bringt (Wert: in
  mindestens einer der Runden 3-5; Policy: Policy-Val), als *satt*, wenn keine der beiden Verdopplungen in einem Seed
  signifikant verbessert; sonst offen. Mitberichtet: Epoche des Minimums auf dem g2-Val-Split (bei den Policy-Stufen nur
  1 gegen 2, die Leseregel 3b ist dort nur grob lesbar) und Abstand Train- zu Val-Verlust.
- **Gegenprobe der Policy-Kurve bei gleichem Policy-Signal (Nutzer 2026-12-03: *"Ja, eintragen"*; eingetragen, bevor
  in dieser Datei ein Ergebnis der Policy-Stufen steht).** Die Policy-Stufen haben gleiche Schrittzahl, aber mit der
  Maske waechst auch das Policy-Signal je Epoche (Policy-Partien x Epochen: Stufe 0 5.600 x 2, pdose600 11.600 x 2,
  pdose2000 25.600 x 2). Da der Policy-Fehler bei den Warmstart-Armen bis Epoche 4 weiter fiel (Stammdatei par.6c,
  Verweis Wertziel par.10.35), ist die Policy der Stufe 0 in Epoche 2 nicht austrainiert; eine Verbesserung durch
  pdose kann "mehr Daten" oder "mehr Policy-Updates" sein. Folge: das Urteil *satt* traegt bei 2 Epochen, das Urteil
  *nicht satt* braucht die Gegenprobe. Sie kostet kein Training, weil g2-b01 mit 8 Epochen und lr_t_max 12
  (`models/entity_g2_train.recipe.json`) dieselbe LR-Kurve faehrt und Epochen-Checkpoints schreibt: verglichen wird
  auf dem Tessa-Val-Satz, gepaart mit Datei-Bootstrap je Seed, **pdose600 Epoche 2 (23.200 Policy-Durchgaenge) gegen
  g2-b01 Epoche 4 (22.400)** und **pdose2000 Epoche 2 (51.200) gegen g2-b01 Epoche 8 (44.800, nicht ganz erreicht)**.
  Leseregel: schlaegt pdose sein Gegenstueck in beiden Seeds bei Policy-Val mit KI ohne 0, ist die Policy
  datenhungrig; sonst waren es die Updates, und *nicht satt* gilt nicht als belegt. Restkonfunde (HERLEITUNG): die
  spaeten g2-b01-Epochen laufen auf kleinerer Lernrate (benachteiligt g2-b01); die Policy-Ziele des Schwarms stammen
  aus seiner Wert-Suche (benachteiligt pdose). UNGEPRUEFT: ob der Policy-Verlust unter der Maske ueber die
  Traeger-Zeilen oder ueber den ganzen Batch normiert wird (aendert die Staerke, nicht die Richtung). Nur wenn
  *nicht satt* herauskommt und die Gegenprobe knapp ist: pdose-Stufen auf 4 Epochen verlaengern (Vorschlag, nicht
  entschieden).
  **Nachtrag 2026-12-03 (gemessen, vor jedem pdose-Ergebnis):** auf g2 gilt die Praemisse "Policy faellt bis Epoche
  4" nicht. `g2-b01s1_p` (`manifest_train_g2-b01s1_p_*.json`, `epoch_history`; Grundmenge g2-Val-Split 40 Dateien,
  Einheit Kreuzentropie je Policy-Zeile): Policy-Val 1,3501 / **1,3379** / 1,3419 / 1,3445 / 1,3540 / 1,3676 /
  1,3796 / 1,4008 (Epochen 1-8), Policy-Train faellt durchgehend 1,3714 -> 1,0756. Minimum in Epoche 2, danach
  Schere: nach Punkt 3 das Ueberanpassungs-Signal des Policy-Kopfs bei 5.600 Policy-Partien (ein Seed). Folge fuer
  die Gegenprobe: g2-b01 Epoche 4/8 liegt auf dem g2-Split schlechter als Epoche 2, mehr Updates auf denselben
  Daten helfen hier nicht; die Gegenprobe wird damit voraussichtlich leicht bestanden (HERLEITUNG) und ist auf dem
  Tessa-Satz trotzdem zu rechnen, weil sie dort registriert ist.
  **Seed 2 schwaecht das ab** (`manifest_train_g2-b01s2_p_20261203_125525.json`, zweite Maschine, gleiche Grundmenge
  und Einheit): Policy-Val 1,3493 / 1,3395 / **1,3366** / 1,3391 / 1,3467 / 1,3626 / 1,3765 / 1,3958, Minimum in
  Epoche 3 (0,0029 unter Epoche 2), danach dieselbe Schere. Ueber beide Seeds: Minimum in Epoche 2-3, also frueher
  als "bis Epoche 4", aber in s2 nicht schon in Epoche 2. Der Wert-Brier hat sein Minimum in s1 in Epoche 2
  (0,1833), in s2 in Epoche 1 (0,1837).
- **Volle Stufe der Wert-Kurve (Folge der Regel "Brier-beste Epoche je Stufe"):** g2-b01sN_p in seiner Brier-besten
  Epoche auf dem g2-Val-Split, also s1 Epoche 2, s2 Epoche 1 (dieselben Checkpoints, auf denen A1 gesetzt wurde).
  Die Policy-Kurve vergleicht weiter fest in Epoche 2 (gleiche Schrittzahl), plus Gegenprobe oben.
- **Fortsetzung, falls ein Kopf *nicht satt* ist (Nutzer 2026-12-03: *"trag es in par.7b ein. bis dahin koennen wir
  uns noch ueberlegen welche klasse wir bei bedarf dort hinzufuegen"*):** Puffer gezaehlt 2026-12-03 (Schwarm-
  Dateien `selfplay_*-value-*.pkl` in `data/`, die NICHT in `data/window_entity_g2.txt` stehen, Einheit Dateien zu
  je 10 Partien): ohne v34 nur 404, davon 400 `g1-b58-value-plain` und 4 `g1-b58-value-excursion` (Herkunft der 4
  ungeprueft); v34-b01 dazu 2.000 (sechs Klassen). Die naechste Verdopplung der Wert-Kurve (2.000 -> 4.000 Schwarm-
  Dateien) ist aus dem Puffer ohne v34 also nicht moeglich, eine Zwischenstufe 2.404 waere keine Verdopplung.
  `value-plain` ist zudem das Material von g2-b03/g2-b04 (Armtabelle par.5b); in der Kurve wuerde es Menge und
  Partieart zugleich aendern. **Offen, Nutzer-Entscheid erst bei Bedarf:** welche Klasse die Stufe 4.000 fuellt
  (neue Erzeugung einer Fensterklasse, v34 oder `value-plain`). Die Policy-Kurve ist davon nicht betroffen, sie
  laeuft nur ueber die Traeger-Maske im vorhandenen Fenster.
- **ERGEBNIS 2026-12-03 (Tessa-Auswertung).** Artefakte `evaluations/artifacts/dose_curve_g2_tessa_eval.json`
  (`tools/checkpoint_val_eval.py`, 15 Checkpoints, Umgebung von g2-b01s1_p ohne `MOSAIC_CARRIER_MANIFEST`, damit alle
  Tessa-Val-Dateien Policy tragen; Laufzeit 208,4 s Wanduhr, 6 Threads, cuda) und
  `dose_curve_g2_tessa_pairs_s1.json` / `_s2.json` (`tools/probes/dose_curve_pairs.py`, 1.000 gepaarte
  Datei-Ziehungen, Seed 20261203). Grundmenge: Tessa-Val-Satz, n = 150 Dateien; Policy 220.061 Policy-Zeilen
  (Einheit Kreuzentropie je Policy-Zeile, gepoolt), Brier R3 65.846 / R4 63.659 / R5 48.803 / alle 302.995 Zustaende
  (Einheit Brier je Zustand gegen den reinen Ausgang). Vorzeichen: Referenz minus Kandidat, positiv = Kandidat besser;
  [KI 95 %].

  | Paar (s1 / s2) | Policy-Val | Brier R3 | Brier R4 | Brier R5 |
  | --- | --- | --- | --- | --- |
  | b01 ep2 -> pdose600 | +0,0338 [+0,0326; +0,0350] / +0,0357 [+0,0345; +0,0369] | +0,0009 ns / +0,0006 ns | 0,0000 ns / +0,0010 ns | -0,0003 ns / +0,0009 [+0,0000; +0,0019] |
  | pdose600 -> pdose2000 | +0,0353 [+0,0344; +0,0363] / +0,0336 [+0,0324; +0,0348] | -0,0002 ns / -0,0005 ns | +0,0006 ns / -0,0002 ns | +0,0013 [+0,0004; +0,0022] / +0,0009 [+0,0001; +0,0017] |
  | b01 ep2 -> pdose2000 (Maske faellt) | +0,0691 [+0,0677; +0,0705] / +0,0693 [+0,0677; +0,0709] | +0,0006 [-0,0009; +0,0021] / +0,0001 [-0,0013; +0,0015] | +0,0006 [-0,0008; +0,0020] / +0,0008 [-0,0006; +0,0023] | +0,0011 [-0,0001; +0,0023] / +0,0019 [+0,0007; +0,0030] |
  | Gegenprobe b01 ep4 -> pdose600 | +0,0356 [+0,0336; +0,0375] / +0,0330 [+0,0311; +0,0350] | | | |
  | Gegenprobe b01 ep8 -> pdose2000 | +0,1222 [+0,1193; +0,1252] / +0,1216 [+0,1186; +0,1246] | | | |
  | Wert 500 -> 1.000 (b21 ep1 -> b22 ep1) | | -0,0004 ns / +0,0016 [-0,0000; +0,0034] | -0,0006 ns / +0,0008 ns | +0,0006 ns / 0,0000 ns |
  | Wert 1.000 -> 2.000 (b22 ep1 -> b01 Brier-best: s1 ep2, s2 ep1) | | +0,0018 [+0,0000; +0,0037] / +0,0009 [-0,0009; +0,0025] | +0,0029 [+0,0009; +0,0050] / +0,0015 [-0,0002; +0,0033] | +0,0045 [+0,0029; +0,0060] / -0,0001 [-0,0014; +0,0013] |

  (ns = KI enthaelt 0; volle Zahlen in den Paar-Artefakten.)
  - **Policy: *nicht satt*.** Die letzte Verdopplung (pdose600 -> pdose2000) verbessert Policy-Val in beiden Seeds
    mit KI ohne 0, und sie bringt so viel wie die erste (+0,035 / +0,034 gegen +0,034 / +0,036): kein Abflachen
    sichtbar.
  - **Gegenprobe bestanden: die Policy ist datenhungrig.** pdose600 Epoche 2 schlaegt g2-b01 Epoche 4 und pdose2000
    Epoche 2 schlaegt g2-b01 Epoche 8 in beiden Seeds mit KI ohne 0. Mehr Updates auf denselben 5.600 Policy-Partien
    helfen auf Tessa-Val nicht (g2-b01 Policy-Val ep2/ep4/ep8 s1 1,3855 / 1,3873 / 1,4386), mehr Partien schon.
  - **Leseregel "Maske faellt": ERFUELLT.** pdose2000 ist bei Policy-Val in beiden Seeds besser als Stufe 0, kein
    Brier in R3-R5 ist signifikant schlechter (s2 R5 sogar signifikant besser). Die Traeger-Maske entfaellt ab dem
    naechsten Arm; g2-b25 ist damit freigegeben (Bedingung Armtabelle par.5b). Die Vermutung oben (Schwarm-Policy
    aus billigerer Wert-Suche schadet) ist auf dieser Grundmenge nicht eingetreten.
  - **Wert: *offen*.** Die letzte Verdopplung verbessert in s1 alle drei Runden 3-5 mit KI ohne 0, in s2 keine:
    weder *nicht satt* (braucht beide Seeds) noch *satt* (s1 verbessert signifikant). Die erste Verdopplung ist in
    beiden Seeds ohne signifikante Verbesserung in R3-R5 (s2 R3 an der Grenze). Die Stufe 4.000 (Fortsetzung oben)
    ist damit nicht ausgeloest; Nutzer-Entscheid.
  - **Mitberichtet (g2-Val-Split, Manifeste `epoch_history`, 40 Dateien):** Epoche des Minimums Policy-Val bei
    g2-b19/g2-b20 in beiden Seeds Epoche 2 von 2; Brier-Minimum g2-b21 und g2-b22 in beiden Seeds Epoche 1, g2-b01
    s1 Epoche 2, s2 Epoche 1. Abstand Policy Train zu Val in Epoche 2: g2-b01 0,020 / 0,021, pdose600 0,017 / 0,019,
    pdose2000 0,017 / 0,018 (mehr Policy-Daten, kleinere Schere). Wert-Verlust Train zu Val in Epoche 1: g2-b21
    0,108 / 0,107, g2-b22 0,100 / 0,097, g2-b01 0,082 / 0,087 (Einheit `value_loss` des Rezepts): die kleineren
    Wert-Stufen passen sich schon in Epoche 1 staerker an.

## par.7c Sims und Partien je Klasse (Nutzer 2026-12-01: *"fuer mich stellen sich immer zwei fragen: welche sim anzahl und wieviel partien"*, dann *"nimm das so ins g2-fenster auf"*)

Beide haengen ueber die Rechenzeit zusammen (Kosten rund Partien x Sims). Aufteilung nach Kopf
(HERLEITUNG, gestuetzt auf die Projektlehren in par.2): die Policy braucht Sims (ihr Ziel ist die
Suchverteilung), aber wenige Partien; der Wert braucht Partien (sein Ziel ist der Ausgang bzw. die
Rest-Margin), aber kaum Sims.

| Klasse | Sims | Partien |
| --- | --- | --- |
| Policy-Sockel | Hauptentscheid aus Haupt-Prereg par.6b (kleinste Zahl, bei der die Suche in R1-R4 klar vor dem Netz liegt) | bis die Policy-Kurve der Dosispruefung (par.7b) satt ist |
| Wert-Schwarm | so wenig wie moeglich, solange die Partien sinnvoll gespielt sind (par.7d) | bis die Brier-Kurve der Dosispruefung satt ist |

## par.7d Werden die Schwarm-Partien sinnvoll gespielt? (Nutzer 2026-12-01: *"wie ueberpruefst ob die partien sinnvoll gespielt werden?"*)

Das Risiko ist nicht nur Rauschen: der Wertkopf lernt den erwarteten Ausgang UNTER DER POLITIK, die
die Partie zu Ende spielt. Spielt der Schwarm schwaecher als der Erzeuger, lernt der Kopf den Wert
einer Stellung fuer einen schwaecheren Spieler (verzerrtes Ziel). Pruefung je Kandidaten-Sims-Zahl
des Schwarms, vor der Massen-Erzeugung:
1. **Staerkeabstand:** kleine gepaarte Arena Schwarm-Einstellung gegen Erzeuger-Einstellung (gleiches
   Netz), z.B. 100 Partien, Margin je Partie auf Block-Ebene. Schwelle vor dem Lauf festlegen
   (Vorschlag: Margin-Abstand hoechstens rund 3 Punkte je Partie, Groessenordnung von Ast R).
2. **Zugqualitaet:** eine Stichprobe von rund 500 Schwarm-Entscheiden mit der Erzeuger-Suche neu
   suchen: Anteil der Schwarm-Zuege, die dort unter den Top-3 liegen, und Wertverlust (Q des
   gewaehlten Kinds minus Q des besten) in Siegwahrscheinlichkeit; je Runde und Knotenart.
3. **Stellungsverteilung:** die sechs Standard-Kennzahlen, Partielaenge, Haeufigkeit der Knotenarten
   je Runde des Schwarms gegen die Policy-Klasse; grosse Abweichungen heissen, der Schwarm erzeugt
   Stellungen, die der Erzeuger nie erreicht.
4. **Wirkung auf den Wert:** im Rahmen der Dosispruefung (par.7b) ein Training mit gegen ohne
   Schwarm, gemessen auf dem Val-Split der POLICY-Klasse und dem festen Tessa-Val-Satz: hilft der
   Schwarm dort nicht oder schadet, ist er zu schwach oder zu verschoben.
Gewaehlt wird die kleinste Schwarm-Sims-Zahl, die 1 und 2 besteht; 3 und 4 entscheiden, ob der
Schwarm ueberhaupt ins Fenster kommt.

**Abgrenzung zu Weg C und Ausfluegen:** beide verschieben die Stellungsverteilung ABSICHTLICH (ein
oder wenige Zuege abseits der eigenen Politik, danach spielt der Erzeuger-Einstellung weiter); das
ist gewollte Abdeckung, kein Fehler. Punkt 3 wird deshalb getrennt gelesen: (a) Stellungen VOR dem
Abzweig gegen die Policy-Klasse (muessen gleich verteilt sein), (b) Stellungen NACH dem Abzweig nur
als Bericht. Die Punkte 1 und 2 pruefen die Spielweise NACH dem Abzweig, denn deren Staerke bestimmt
das Wertziel. Laenge des Ausflugs und Abzweigpunkt wie in v35 (Weg B,
`PREREG_targeted_branching.md` par.7); ob die dortigen Einstellungen fuer das Entity-Netz passen, ist
ungeprueft.

**Ein Ast-Wechsel je Generation (Stammdatei par.9b R3, ENTSCHIEDEN 2026-12-01):** g2 bekommt Ast M, falls M3 besteht; dann wird S1 NICHT mit dem g2-Training trainiert, sondern mit g3 (die Tiling-Record-Felder aus par.7 werden trotzdem vor g2 gebaut, damit g2 das Lernmaterial liefert). Besteht Ast M nicht, bekommt g2 S1. **Geaendert 2026-12-02 (Nutzer: Mittelweg fuer S1):** Ast M hat bestanden;
S1 wird trotzdem parallel zum g2-Training auf den g2-Records trainiert und darf das g2-Netz nach bestandenen
Abnahmen (Treffer gegen S0, gespiegelte Arena "nicht deutlich schlechter") begleiten (Stammdatei par.9b, R3).

## par.8 Offene Nutzer-Entscheide

1. ~~DAgger-Korpus ins g2-Fenster (als Policy-Traeger) oder nicht.~~ ENTSCHIEDEN (Nutzer 2026-12-02: *"er bleibt
   draussen"*): die 2.000 DAgger-Partien (`selfplay_g1k-dagger-tessa400_*`, 200 Dateien) kommen NICHT ins g2-Fenster.
2. ~~Altbestand vollstaendig oder sofort teilweise (z.B. nur Tessa-Korpus plus ein Teil v34-b01).~~
   ENTSCHIEDEN (Nutzer 2026-12-02: *"dann musst halt vom speicher her auslagern. das darf nicht unser
   bottleneck sein wenn es dem value head hilft."*): der Arbeitsspeicher entscheidet NICHT ueber die
   Fenstergroesse. Was dem Wertkopf hilft, bestimmen die Dosispruefung (par.7b) und das A/B "mit gegen
   ohne aelteste Aera"; reicht der Speicher dafuer nicht, wird der Ladepfad ausgelagert (Bau, Haupt-Prereg
   par.6c). Damit entfaellt die RAM-Grenze in par.4 als Begrenzung des Schwarms. Gemessen (2026-12-02,
   h5py, Summe der Datensatzgroessen): das g1-Fenster `data/.cache_d4872bcafb95.h5` belegt entpackt
   11,49 GB fuer 3.609.480 Zustaende (3,2 KB je Zustand), davon `states` 6,41 GB (888 x float16) und
   `policies` 3,00 GB (415 x float16, dicht, auch fuer Zeilen ohne Policy-Ziel); Rechner 31,9 GB.
   Der tatsaechliche Spitzenbedarf von train.py ist NICHT gemessen.
   Duenne Policy-Ziele seit 2026-12-02 gebaut (Haupt-Prereg par.6c): `policies` belegt im RAM 0,07 statt 3,00 GB.
3. ~~Mengen der Policy-Klasse und des Schwarms (nach par.6b).~~ ENTSCHIEDEN 2026-12-02, siehe par.4 (26.000 Partien).
4. ~~Ob g2 schon mit Netz-Tiling-Records erzeugt wird.~~ ENTSCHIEDEN (Nutzer 2026-12-01: *"ja,
   felder vor der g2-erzeugung bauen"*): die Tiling-Felder aus par.7 (volle Zelle mit
   `space_index`, verbrauchte Chips nach Farbsignatur, Marker fuer S0-Entscheide) werden vor der
   Erzeugung gebaut und im Probelauf nachgeprueft. g2 spielt das Tiling mit S0 (Linien-Spec), S0 ist
   damit der Lehrer fuer S1 (Haupt-Prereg par.4i), nicht mehr der Loeser. S1 wird mit dem
   g2-Training trainiert (Erweiterung auf rund 467 Aktionen faellt mit den neuen Caches zusammen);
   S2/S3 danach, S4 frueestens eine Generation spaeter und getrennt gemessen.
5. ~~Ob die Eroeffnungs-Wuerfel-Klasse wieder mit hinein soll.~~ ENTSCHIEDEN (Nutzer 2026-12-01:
   *"ja, wuerfelklasse wieder mit rein. die bringt keine echte staerke, soll aber das netz
   vorbereiten dass die erste kuppelplatte halt nicht immer an einer position liegt"*): Klasse
   `policy-dice-v2-r1` wie in `models/v35_b02.recipe.json` (Wuerfel nur Runde 1, Platzwahl eps 0,02,
   Platte aus dem Prior mit T 2, Platzsuche @600; Linien-Spec statt Tessa-Spec), Wertmaske der
   Wuerfelphase im Training (`MOSAIC_MASK_DICE_PHASE_VALUE`, steht schon im g1-Rezept). Zweck
   Abdeckung, nicht Staerke; deshalb kein eigenes Tor, nur Bericht der sechs Kennzahlen.
   **Zweck praezisiert (Nutzer 2026-12-02):** *"das netz kann sie von mir aus immer gerne auf die selbe position legen.
   aber es soll auch darauf reagieren koennen wenn es sein gegner nicht tut"*. Gemeint ist also die REAKTION der normal
   spielenden Seite auf eine ungewohnte Eroeffnung des Gegners (im v35-Vorlauf: KL der G-Seite +16 %, signifikant;
   neue Stellungen nicht eindeutig, `PREREG_asymmetric_selfplay.md` par.5d3a/b). Aufteilung im Rezept 2.000 policy /
   2.000 Wuerfel (ENTSCHIEDEN, Nutzer 2026-12-02: *"ja, 2000/2000 passt"*); der Effekt wird im g2-Training gemessen (Wiedervorlage Stammdatei par.6c).
6. **Weg C im Sockel, value-deviate und value-excursion: tragen sie?** AUSGELAGERT am 2026-12-03 (Nutzer: *"splitte
   die weg c und excursion frage evtl. in eine eigene prereg"*) nach
   `PREREG_entity_deviation_excursion_benefit.md`: dort Lage, die Messung der Nebenwirkung (abweichende Seite -3,84
   Punkte je Partie, n 774), der Entscheid zu den Vergleichsklassen ohne Weg C (2 x 2.000 Partien, Rezept
   `models/entity_g2_generation_no_deviate.recipe.json`) und die geplanten Fenstervergleiche. Nichts davon ist fuer
   das Fenster entschieden; die Erzeugung laeuft mit dem Bestand aus par.4.

## par.9 Entscheidungsmetrik der Generation

Wie Haupt-Prereg par.7: Tor gegen den Erzeuger @400 (gepaart, Blockgroesse 5, SPRT), Fortschrittsmarke
gegen die ehrliche Live-Tessa mit ihrer eigenen Spec; dazu Brier je Runde auf dem festen Val-Satz und
die sechs Standard-Kennzahlen.

**Zweite Leseregel: Fortschritt ist eine eigene Aussage (Nutzer 2026-12-03: *"sollte der kandidat nicht staerker
sein?"*, dann *"trag es so in die working rules und die leseregel ein"*).** Regel und Leitwert zum Fruehstopp:
`docs/working_rules.md`, Abschnitt "Fruehstopp oder feste Laenge in der Arena".
- **Tor (unveraendert):** Schutz gegen Rueckschritt. Gespiegelt, Referenz Seite A, der SPRT prueft "Referenz deutlich
  besser"; bestanden bei H0 oder am Deckel, also *nicht unterlegen*. Fruehstopp erlaubt. Ein Kandidat ohne Gewinn
  besteht es (g2-b25: gepoolt -0,02).
- **Fortschritt (neu):** die Generation bzw. der Arm gilt als Fortschritt gegen den Erzeuger, wenn bei FESTER Laenge
  (200 Paare je Seed, `--fixed-length`, sonst Bauform des Tors) die untere Grenze des 95-%-KI der gepoolten Margin
  Kandidat minus Erzeuger (Block-Ebene, beide Seeds) ueber 0 liegt. Liegt das KI ganz unter 0, ist es ein Rueckschritt;
  sonst "kein Fortschritt nachgewiesen".
- **Erzeugerwahl fuer g3:** bestehen mehrere Arme das Tor, entscheidet der direkte Arm-Vergleich bei fester Laenge
  (wie g2-b25 und g2-b28 gegen g2-b01), nicht das Tor.
- **Folge fuer die schon registrierten Tore (gelesen im Abschnitt "Stand beider Seeds" unten und par.5b):** g2-b01
  gepoolt +2,16 [+0,39; +3,91] stammt aus zwei FRUEHGESTOPPTEN Laeufen (H0 nach 105 und nach 35 Paaren, 28 Bloecke).
  Der Stopp fiel zugunsten des Kandidaten, die Margin ist in diese Richtung verzerrt: nach der neuen Regel ein
  HINWEIS auf Fortschritt, kein Beleg. g2-b25: s1 Stopp nach 80 Paaren, s2 am Deckel von 200; gepoolt -0,02, kein
  Fortschritt nachgewiesen. Ein Fortschritts-Lauf fester Laenge gegen g1-b58 ist fuer keinen Arm gespielt; ob er
  nachgeholt wird (fuer den Arm, der Erzeuger von g3 werden soll), ist Nutzer-Entscheid.

**ENTSCHIEDEN (Nutzer 2026-12-03): das Entity-Netz spielt die Fortschrittsmarke mit SEINER Spec**, nicht mit der
Tessa-Spec wie g1 (par.10.9 der Stammdatei): *"unsere seite hat nun eine andere aufteilung. auch das gehoert zum
entity netz"*. Fuer g2-b01s1 heisst das `models/g2-b01s1.spec.json` (= `g1-b58.spec.json`): Drafting R1-4 je
Knotenart main 565 / rotation 64 / moon_order 96 / stack_sub 200 / slot_only 400, Startsetzung 565, Runde 5 400
(`net_mcts.rs:8712-8722`, `:8767-8771`); Tessa sucht mit ihrer Spec ueberall mit `--sims` 400. Die Zahl ist damit
nicht direkt mit der g1-Marke (9:31, Margin -11,7) vergleichbar.

**Abnahme-Regel Zelle R5 x Ego 10+ (registriert 2026-12-03 VOR der Messung, Nutzer: *"registriere die zelle r5 x
ego10+ als regel"*; Herkunft par.5c Punkt 2, Kreuztabelle).**

- **Frage:** ueberschaetzt der Wertkopf von g2-b01 die eigene Lage in Runde 5 bei vielen offenen Plattenkriterien
  weniger als der Erzeuger? Referenz g1-b58 in dieser Zelle: err_u +0,0266 [+0,0195; +0,0342], err_p +0,0306
  [+0,0199; +0,0417], n 10.811 Zustaende (`value_residual_report_g1-b58_cross.json`, `result/round_x_open_ego/R5/10`).
- **Netze:** g2-b01s1 und g2-b01s2, je der Stand nach A1. Runde 5 liest den Hauptausgang, den A1 nicht veraendert
  (par.10.36 der Wertziel-Prereg), die Zelle ist fuer `_p` und den Stand nach A1 also dieselbe (HERLEITUNG; die
  Messung prueft es mit, indem sie fuer s1 beide Staende auswertet).
- **Grundmenge und Einheit:** Pruefhaelfte des Tessa-Val-Satzes (75 von 150 Dateien, `file_halves`, Seed 20261201),
  Zustaende der Runde 5 mit 10 und mehr offenen Einheiten beim Spieler am Zug (`open_units`, Definition par.5c
  Punkt 2), dieselben Zustaende fuer beide Netze (die Gruppierung haengt nur an den Merkmalen, nicht am Netz);
  Einheit u fuer err_u = E[u] minus u_real, Wahrscheinlichkeit fuer err_p.
- **Messgroesse:** gepaarte Differenz D = err_u(g2-b01sN) minus err_u(g1-b58) in der Zelle, Datei-Bootstrap 1.000
  Ziehungen, Seed 20261201, Block = Val-Datei. Werkzeug (gebaut 2026-12-03, vor der Messung):
  `python -X utf8 -u tools/probes/value_residual_report.py --net g2-b01sN --cross-round-open --paired-against g1-b58`;
  dieselben Bootstrap-Ziehungen fuer beide Netze, Abbruch, wenn die Zeilenzahl je Datei und Gruppe abweicht (dann
  waere es nicht gepaart). Artefakt `value_residual_report_g2-b01sN_vs_g1-b58_cross.json`, Feld `rule_cell`. Der
  Teil von g1-b58 wird wiederverwendet (`value_residual_report_parts/g1-b58_cross.json`).
- **Verdikt je Arm (beide Seeds):** *verbessert*, wenn in BEIDEN Seeds die 95-%-KI von D ganz unter 0 liegt UND
  err_u(g2-b01sN) nicht unter -0,0266 faellt (kein Ueberschiessen ueber 0 hinaus um mehr als den Referenzbetrag);
  *verschlechtert*, wenn in mindestens einem Seed die KI von D ganz ueber 0 liegt; sonst *unveraendert*.
- **Mitberichtet, nicht Teil des Verdikts:** D fuer err_p; err_u ueber ganz Runde 5; die Gegenzelle R5 x Gegner 10+;
  die Mittelspiel-Zellen R3/R4 x Gegner 10+ (par.5c (b)); n je Zelle.
- **Folge:** Teil der Abnahme, nicht des Tors; ueber die Uebernahme entscheidet das Tor. Bei *unveraendert* oder
  *verschlechtert* bleibt die R5-Kalibrierung ein offener Befund fuer den naechsten Korrektur-Umbau (EIN Umbau,
  skill `mosaic-generation-turnover` Schritt 8), keine Einzel-Reparatur.
- **ERGEBNIS (2026-12-03): *verbessert*.** Artefakte `value_residual_report_g2-b01s{1,2}_vs_g1-b58_cross.json`, Feld
  `rule_cell`; Zellen-n 10.811 Zustaende, Grundmenge Tessa-Val-Satz (150 Dateien, 151.358 Zeilen), Einheit err_u in
  U-Einheiten je Zustand; Paarungspruefung ohne Abbruch. D (g2 minus g1-b58): s1 -0,0113 [-0,0153; -0,0071],
  s2 -0,0254 [-0,0289; -0,0220], beide KI ganz unter 0; err_u(g2) s1 +0,0153, s2 +0,0012, also nicht unter
  -0,0266 (kein Ueberschiessen). err_p: s1 -0,0123 [-0,0171; -0,0076], s2 -0,0269 [-0,0311; -0,0230].
  Kontrolle der Herleitung oben: `g2-b01s1_p` (vor A1) liefert in der Zelle exakt dieselben Werte wie `g2-b01s1`,
  A1 beruehrt Runde 5 also nicht. Mitberichtet (err_u, D mit KI, g2 / g1-b58): ganz Runde 5 (n 24.440) s1 -0,0077
  [-0,0108; -0,0044] (0,0055 / 0,0131), s2 -0,0233 [-0,0258; -0,0211] (-0,0101 / 0,0131); Gegenzelle R5 x Gegner 10+
  (n 10.744) s1 -0,0022 [-0,0064; +0,0020], s2 -0,0197 [-0,0229; -0,0163] (-0,0207 / -0,0010, also in s2 vom
  Betrag her schlechter); R3 x Gegner 10+ (n 4.450) s1 +0,0195, s2 +0,0128, beide KI ueber 0 (-0,018 bzw. -0,025
  gegen -0,0375, vom Betrag her besser); R4 x Gegner 10+ (n 12.221) ohne Befund. **Nebenbefund, nicht Teil der
  Regel:** R3 x Ego 10+ (n 4.186) wird in beiden Seeds schlechter, D s1 +0,0174 [+0,0103; +0,0244], s2 +0,0135
  [+0,0077; +0,0195] (err_u g2 0,0286 / 0,0248 gegen 0,0112): die Ueberschaetzung bei vielen offenen eigenen
  Kriterien wandert aus Runde 5 teilweise nach Runde 3. Laufzeit je Netz 15-16 s fuer den Teil (CPU, neben dem
  GPU-Training der Dosispruefung, also GEBREMST), Aufruf 23-30 s.

**Stand beider Seeds (2026-12-03; `g2-b01sN` nach A1, eigene Spec; Befund des Basisarms, die Erzeugerwahl fuer g3 faellt am Ende der Generation ueber alle Arme):**
- **Tor gegen g1-b58** (`evaluations/artifacts/paired_gate_g1-b58_vs_g2-b01s1_s20262002.json`, Seed 20262002, @400,
  Blockgroesse 5): SPRT **H0** nach 105 Paaren (210 Partien, LLR -3,33), Siege 102:108 (g1-b58:g2-b01s1),
  McNemar p 0,78. Margin g2 minus g1-b58 +1,88 Punkte je Partie, Block-Bootstrap ueber 21 Bloecke a 10 Partien
  KI [-0,13; +3,79]. **Seed 2** (`paired_gate_g1-b58_vs_g2-b01s2_s20262004.json`, zweite Maschine, Seed 20262004):
  H0 nach 35 Paaren (70 Partien, LLR -3,32), Siege 27:43, Sweeps 5:13, McNemar p 0,096, Margin +2,99 [-0,89; +6,60]
  ueber 7 Bloecke. Gepoolt (28 Bloecke, 280 Partien): Siegquote g2 53,9 %, Block-z +1,43, Margin +2,16 [+0,39; +3,91].
  **Lesart (BERICHTIGT am selben Tag):** der Tor-Lauf ist GESPIEGELT angelegt (Referenz g1-b58 Seite A, Kandidat
  Seite B, Konvention Stammdatei par.7a); der SPRT prueft "A ist besser" (`tools/paired_gating.py` Z. 62-76).
  H0 heisst also "g1-b58 nicht deutlich besser", d.h. g2-b01 ist in beiden Seeds **nicht unterlegen**. Die zuerst
  eingetragene Lesart "kein Nachweis einer Verbesserung von g2" war falsch, der SPRT hat diese Richtung nicht
  geprueft. Ueberlegenheit nach dem Tor-1-Kriterium (Block-z >= +1,96 oder gepoolt >= 52,5 % ohne Gegenbefund,
  par.7a): gepoolt 53,9 % erfuellt, Block-z +1,43 nicht; Gegenbefund-Kandidat ist die hoehere Strafleiste in s1.
  Das Tor-1-Kriterium verlangt 2 x 200 Paare, gespielt sind 105 + 35 (SPRT-Fruehstopp).
- **Kennzahlen** (`arena_columns_gate_...`, `plate_points_gate_...`, je 210 Bretter je Seite, Einheit je Partie):
  Punkte 55,56 / 57,44; volle Spalten 0,90 / 0,91; Teilspalten >= 4 2,34 / 2,41; volle Zeilen 0,07 / 0,12;
  Strafleiste 7,88 / 9,20 (g2 mehr, Block-Bootstrap der Differenz +1,32 [+0,37; +2,25]); Endwertung Platten
  7,27 / 9,24, groesste Posten Mehrfarbige Felder 3,39 / 6,17 (n 72 Bretter mit aktivem Kriterium) und
  Spezialfelder -10,24 / -8,51 (n 80); uebrige Kriterien innerhalb von 0,5.
  Seed 2 (je 70 Bretter): Punkte 54,20 / 57,19; volle Spalten 0,77 / 1,01; Teilspalten >= 4 2,43 / 2,34; volle
  Zeilen 0,06 / 0,04; Strafleiste 8,94 / 8,64 (hier KEIN Mehr der g2-Seite); Platten 9,04 / 8,84 (Spezialfelder
  -10,88 / -9,19, n 16; Vertikale Reihen 7,00 / 6,34, n 32). Das Platten-Plus von s1 wiederholt sich nicht.
- **Fortschrittsmarke gegen Tessa** (`paired_g2-b01s1_vs_tessa_live_s20262001.json`, Seed 20262001, @400, eigene
  Spec): SPRT H0 nach 40 Paaren (80 Partien, LLR -2,99), Siege 34:46, Punkte 59,6 / 62,8 (g2 / Tessa), Margin
  -3,20 je Partie, Block-Bootstrap ueber 8 Bloecke a 10 Partien [-5,53; -0,40]. **Seed 2**
  (`paired_g2-b01s2_vs_tessa_live_s20262003.json`, zweite Maschine, Seed 20262003, 14 Threads): H0 nach 50 Paaren
  (100 Partien, LLR -3,61), Siege 42:58, McNemar p 0,15, Punkte 55,5 / 56,1, Margin -0,55 [-4,97; +4,69] ueber 10
  Bloecke. In beiden Seeds Strafleiste der g2-Seite hoeher (9,0 / 7,0 und 9,5 / 7,7) und Plattenpunkte niedriger
  (9,7 / 11,0 und 7,6 / 9,0), groesster Plattenposten des Rueckstands Vertikale Reihen (s1 6,5 / 10,3, s2 6,8 / 7,9).
  Wegen der eigenen Spec nicht mit g1 vergleichbar (ENTSCHIEDEN oben).
- **A1 beider Seeds** (`round_block_posttrain_g2-b01s{1,2}.json`, Pruefhaelfte Tessa-Val 75 Dateien, Brier je
  Runde, Rundenbloecke minus Hauptkopf): s1 auf Epoche 2, keine Runde signifikant (R3 -0,00078 [-0,0021; +0,00038]);
  s2 (zweite Maschine) auf Epoche 1 (Brier-beste), R1 -0,0022 [-0,0041; -0,0004] und R2 -0,0010 [-0,0020; -0,0001]
  besser, R3/R4 ohne Befund. In keinem Seed eine Runde schlechter: A1 nach Wertziel par.10.36 abgenommen.
  Paritaet beider Exporte bestanden (Toleranz 0,001).
- Einordnung (HERLEITUNG): g2-b01 trainiert mit Traeger-Maske (Policy nur aus 560 Sockel-Dateien), g1-b56/b58
  ohne Maske (`manifest_train_g1-b56_*.json`: `carrier_manifest` null, 800 von 1.850 Trainingsdateien Schwarm). Ob
  die Maske den Wertgewinn aufzehrt, misst g2-b20 (par.7b).
