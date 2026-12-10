<!-- STATUS: ENTSCHIEDEN | Frage: Mit wie vielen Sims spielt der Tessa-Schwarm der g2-Erzeugung, spielt Tessa @100 so stark wie @400, und ist die Mehr-Abweichung hoeherer Sims Information oder Rauschen? | Beleg: Schwarm bleibt @400: keine Stufe erfuellt die Regel der Vorstufe (par.4b), @100 verliert gepaart -11,96 Punkte je Partie (par.4c); @800 gegen @400 ist nach der Regel Information, aber klein (par.4d). -->
# Sims der Tessa-Erzeugung fuer das g2-Fenster: Vorstufe, Staerkeabstand, Information oder Rauschen

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.4b, par.4c und par.4d (Nutzer: *"die stammdatei ist viel zu gross"*); der Text ist woertlich verschoben, angepasst sind nur
Ueberschriften und Querverweise. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen
`PREREG_entity_search_generations.md`; Verweise auf Absaetze, die im Fenster geblieben sind, lauten "g2-Fenster
par.X" (`PREREG_entity_g2_window.md`). Die Absatznummern sind die des Fensters, damit bestehende Verweise gueltig bleiben.
(Stand 2026-12-08: der Text von "g2-Fenster par.7d" steht woertlich in `PREREG_entity_g3_window.md` par.11 D, samt
Befund, welche Punkte hier gelaufen sind; im g2-Fenster bleibt die Ueberschrift mit Zeiger.)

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
die Staerkepruefung g2-Fenster par.7d Punkt 1 (kleine gepaarte Arena Schwarm-Stufe gegen @400, gleiches Netz; Start nur mit dem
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
  Der Befund spricht nicht gegen kleinere Sims beim Wert, belegt sie aber auch nicht; die Staerkepruefung g2-Fenster par.7d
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

**Frage (g2-Fenster par.7d Punkt 1):** spielt Tessa @100 so stark wie @400? Die Vorstufe par.4b misst nur, ob der Wurzelwert
die Partie besser vorhersagt als das rohe Netz; der Wertkopf lernt aber den Ausgang UNTER der Spielweise des
Schwarms. **Lauf:** `tools/paired_gating.py`, Seite A = Tessa @400 (Referenz), Seite B = Tessa @100, Modell beidseits
`alphazero_v35-b16_brierbest.onnx`, Spec beidseits `models/v35_generation.spec.json` (wie die Erzeugung, Runde 5 per
Netz @400 auf beiden Seiten), Env wie das Rezept (`MOSAIC_STACK_DRAW_RESEARCH=1`, `MOSAIC_SINGLE_PASS_OTHER_VAL=1`,
`MOSAIC_R5_NET_SOLVER=0`), c_puct 1,5, Blockgroesse 5, Deckel 100 Paare, SPRT p0 0,50 gegen p1 0,65, Seed 20268200,
`--log-games`, Kette `tools/chains/entity_tessa_strength_then_m3.ps1` (danach M3, Wertziel par.10.37). Ohne
Weg C und ohne Rauschen der Erzeugung (Arena-Einstellung); gemessen ist die Spielstaerke der Suche, nicht die
Stellungsverteilung des Schwarms.

**Regel (vor dem Lauf, Schwelle aus g2-Fenster par.7d):** der Schwarm darf @100 spielen, wenn die gepaarte Margin-KI
(Block-Ebene, Punkte je Partie, B minus A) ganz ueber -3 liegt UND der SPRT nicht auf H1 (Referenz @400 deutlich
besser) endet. Sonst bleibt es bei @400 (par.4b). Bericht: Siegquote, Margin, die sechs Standard-Kennzahlen je Seite.
Punkt 2 von g2-Fenster par.7d (Zugqualitaet per Neusuche) ist nicht Teil dieses Laufs. Die Erzeugung auf der zweiten Maschine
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
dieselben Zuege waehlt wie @400 (Self-Play mit argmax, Zugvergleich; geplant nach M3, g2-Fenster par.7d Punkt 2).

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

