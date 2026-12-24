<!-- STATUS: ENTSCHIEDEN | Frage: Wie viel schlechter bewertet und spielt der Erzeuger g3-b31 Stellungen fremder Spieler und Stellungen nach groben Fehlern als eigene, gemessen an einer Referenzsuche, und wie viel Korpus liegt heute hinter einer Abweichung? | Beleg: kein Problem gezeigt; P-Stufen klar unter einem Generationsschritt, F-Stufen unentschieden nur wegen F1 (Aufschlag minus D_gen -0,0008 Brier, CI-Obergrenze +0,00004), F2 und F3 darunter (par.7); Dosis par.3 Nr. 0. -->
<!-- OFFEN: keine -->
# Basislinie: Fremdheitsaufschlag des Erzeugers g3-b31

## par.1 Auftrag und Bezug

Nutzer 2026-12-23 zu drei fachlichen Maengeln der heutigen Vielfalt (Wurzelrauschen, Weg C, Ausflug):
*"dann lass uns dass angehen"* und *"ja, Basislinie auf g3-b31 vorregistrieren"*. Die drei Maengel:
1. **Dosis:** unbekannt, wie viel Korpus ueberhaupt hinter einer Abweichung liegt.
2. **Grobe Fehler:** keine Quelle liefert Stellungen nach einem echten Patzer.
3. **Kein Nachweis fuer den Normalfall:** ob das Netz ohne temperierte Klasse auf fremden Stellungen schwach ist, ist
   nicht gemessen. Die Entity-Linie spielt in allen g4-Klassen argmax ab Halbzug 1
   (`models/entity_g4_generation.recipe.json` Zeile 13); die 2D-Linie hatte bis mindestens v32 eine temperierte
   Klasse `value-tempc` (`PREREG_v25_window.md` par.17, `PREREG_v32_window.md`). Einen Entscheid, der sie fuer die
   Entity-Linie streicht, habe ich nicht gefunden (kein Beleg gefunden, nicht "nie entschieden"). Grund fuer argmax
   war der Spaltenbau (Messung 3-V, `PREREG_search_path_remeasurements.md`), eine Material-, keine Trainingsmessung.

Diese Messung ist die **Basislinie** zur Robustheits-Messung des Trainings-Kontrasts
(`PREREG_entity_deviation_excursion_benefit.md` par.10.8): dieselben Stufen und Messgroessen, aber EIN Netz, kein
Training. Sie sagt, OB es ein Problem gibt; WOHER es kommt, sagt erst der Kontrast.

## par.2 Was sie beantwortet und was nicht

- Ja: wie gross der Fremdheitsaufschlag des heutigen Erzeugers ist, je Stufe, in einer Einheit, die sich gegen
  einen Generationsschritt lesen laesst (par.6).
- Ja (beschreibend): ob der Aufschlag ueber die Generationen waechst (g2-b90 gegen g3-b31 auf den Stufen, die fuer
  beide fremd sind). Ein wachsender Aufschlag waere ein Zeichen fuer Verengung.
- Nein: ob mehr Vielfalt den Aufschlag senkt. Das misst nur der Trainings-Kontrast.

## par.3 Stufen und Zaehlung

**Nr. 0, Dosis (aus Records allein, kein Netz):** Anteil der Drafting-Entscheide je Klasse, die hinter einer
Abweichung liegen: nach der Weg-C-Stelle (`deviation.rel == 1`) oder in einer Ausflugspartie (`excursion_branch`).
Sonde `tools/probes/deviation_dose_count.py`, g4-Korpus Seed 1 (Klassen policy, excursion, dice-v2-r1), Artefakt
`evaluations/artifacts/g4_deviation_dose_s1.json`. Rein beschreibend; Vergleichsgroesse KataGo: 2,5 % der Stellungen
werden abgezweigt (Wu 2019, Anhang D, am Paper gelesen 2026-12-23), dazu 5 % der Partien mit frueher Abzweigung.

**ERGEBNIS Nr. 0 (2026-12-23, Artefakt `evaluations/artifacts/g4_deviation_dose_s1.json`, 1.364 s, ein Thread).**
Grundmenge Drafting-Records (`state.phase == "drafting"`, ohne Startsetzung, `dice_place` mitgezaehlt), Einheit
Records, CI Datei-Bootstrap 1.000 Ziehungen:

| Klasse | Dateien | Partien | mit Abweichung | Drafting-Records | hinter Abweichung |
| --- | --- | --- | --- | --- | --- |
| policy (Weg C) | 1.100 | 11.000 | 10.882 | 1.689.821 | 75,6 % [75,2; 76,0] |
| dice-v2-r1 (Weg C) | 200 | 2.000 | 1.975 | 304.802 | 75,8 % [74,8; 76,8] |
| excursion | 704 | 7.040 (3.520 Haupt-, 3.520 Ausflugspartien) | 3.520 | 901.967 | 39,3 % [39,1; 39,6] |

Lesart: die Dosis ist NICHT klein. In den Weg-C-Klassen liegen drei Viertel der Entscheide hinter der Abweichung,
weil die Stelle meist frueh liegt (Rundenmasse 0,448 auf Runde 1). Die Aussage im Chat vom 2026-12-23 ("die Dosis
ist klein") war damit falsch; Mangel 1 aus par.1 ist in dieser Form erledigt. Offen bleibt, wie FREMD diese Records
sind: nach einer zahmen Abweichung spielen beide Seiten wieder ihr eigenes Spiel, die Folgestellungen koennen dem
Netz schnell wieder vertraut sein. Das misst die Basislinie (F0 enthaelt deshalb nur Records VOR der Stelle) und
die Vielfalts-Abnahme in `PREREG_deviation_diversity_rebuild.md` par.5 Nr. 6.

**Stellungsstufen** (je 2.000 Drafting-Stellungen mit mehr als einer legalen Aktion, aus festen Dateien gezogen,
festes Seed; Quellen und Bruecke wie `PREREG_entity_deviation_excursion_benefit.md` par.10.8 "Baufragen geklaert"):

| Stufe | Quelle | fremd fuer g3-b31 | Zustand |
| --- | --- | --- | --- |
| F0 | g3-b31 selbst (`selfplay_g3-b31s1-policy_*`, nur Records VOR der Weg-C-Stelle) | nein | exakt |
| F1 | g2-b90 (`selfplay_g2-b90s1-*`) | Vorgeneration | exakt |
| F2 | g1-b58 (`selfplay_g1-b58-g3-*`) | schwaecherer Spieler | exakt |
| F3 | Tessa v35-b16 (`selfplay_v35-b16-policy-s400-k12`) | andere Netzlinie | Bruecke |
| P1, P3 | aus F0, danach 1 bzw. 3 gleichverteilte legale Zuege beider Seiten | nach grobem Fehler | exakt |

**P-Stufen gehoeren hier hinein.** Aus der Leseregel des Trainings-Kontrasts sind sie genommen, weil sie W+ per
Konstruktion bevorzugen (dort par.10.8 Nr. 5). In der Basislinie gibt es keinen W+-Arm; die Verzerrung entfaellt, und
sie sind das einzige Instrument fuer Mangel 2. P5 entfaellt (Kosten, und nach 3 Zufallszuegen ist der Fehler schon
grob; HERLEITUNG).

## par.4 Ziel und Messgroessen

- **Referenz:** Arena-Suche des Erzeugers g3-b31 mit 16-fachen Rezept-Sims (Bauform wie
  `tools/probes/single_pass_target_quality_probe.py`), eine je Stellung. Gegenprobe Bruecke: F0 einmal exakt, einmal
  ueber die Bruecke; die Differenz ist der Brueckenfehler.
- Je Netz (g3-b31; beschreibend zusaetzlich g2-b90) und Stufe, Einheit Wert je Stellung:
  - **Wertfehler:** Brier von `value_p` gegen die Referenz-Siegwahrscheinlichkeit.
  - **Policy-Fehler:** KL(Referenz-Suchziel || Prior).
  - **Zugwahl:** Anteil, in dem die Rezept-Suche des Netzes denselben Zug waehlt wie die Referenz.
  - **Fremdheitsaufschlag:** Fehler in Stufe X minus Fehler in F0 (je Netz auf SEINER eigenen F0; fuer g2-b90 ist das
    F1).
- **Masstab Generationsschritt:** `D_gen` = Fehler(g2-b90 auf F0) minus Fehler(g3-b31 auf F0), je Messgroesse. Er
  sagt, wie viel eine Generation Training an genau diesen Stellungen gebracht hat.
- CI: Datei-Bootstrap (Datei der Herkunft), 1.000 Ziehungen.

## par.5 Bau

1. Neue Sonde `tools/probes/foreign_position_baseline.py`: Stellungsauswahl je Stufe, Zustand je Quelle (exakt oder
   Bruecke `state_json_to_exact_json`), Referenzsuche (`net_search_root_report_states_json_batch`), Netzkoepfe
   (`net_heads_states_json_batch`), Rezept-Suche je Netz, Auswertung; Fortschrittszaehler, laufzeit-Block.
   **GESCHRIEBEN 2026-12-23, nicht ausgefuehrt** (Maschine exklusiv belegt), Bausteine geteilt mit
   `excursion_move_choice.py` (`tools/probes/position_probe_common.py`, Tests `tools/tests/test_position_probes.py`).
   Abweichungen von par.4/par.5: Netzurteil (Siegwahrscheinlichkeit, Prior) aus dem neuen Einstieg
   `net_glance_states_json_batch` statt `net_heads_states_json_batch` (der liefert `value`, nicht `value_p`;
   Herleitung und Rauchtest in `PREREG_excursion_move_choice.md` par.4 Nr. 2); die Aktionsliste der P-Stufen kommt
   aus demselben Einstieg. Brueckenkontrolle als eigene Stufe F0B (dieselben Stellungen wie F0). Stufen-Differenzen sind ungepaart;
   die Sonde gibt dafuer die Spanne aus den CI-Grenzen beider Mittel aus, kein gepaartes CI. g2-b90 = Netz
   `alphazero_g2-b87s1_leafeu.onnx` mit Spec `g2-b90s1.spec.json` (Bauform `single_pass_target_quality_probe.py`).
   Die Sonde schreibt kein Verdikt, solange par.6 nicht bestaetigt ist.
   **Rauchtest 2026-12-23** (Wheel mit `net_glance`, Engine-Stand `033b4753`; Artefakt
   `evaluations/artifacts/foreign_position_baseline_smoke30.json`): 30 Stellungen je Stufe, 7 Stufen, 210
   Stellungen. Brueckenfehler 0, Zufallsgang ohne Verluste, 2 P3-Stellungen ohne Wert (nur eine legale Aktion).
   Die Mechanik traegt. Bei n = 30 sind die Zahlen keine Befunde, mit EINER Ausnahme, die vor dem Hauptlauf zu
   klaeren ist: **die Bruecke verfaelscht die Policy-KL.** Auf denselben 30 Stellungen ist die KL von g3-b31
   exakt 0,89 nats, ueber die Bruecke (F0B) 4,90 nats; der Wertfehler bleibt gleich (Brier 0,0014 gegen 0,0015).
   F3 laeuft ueber die Bruecke und zeigt 2,24 nats. Solange das nicht erklaert ist, ist F3 nur im Wertfehler
   lesbar (Regel par.6 letzter Punkt).
   **Ursache (Befund der g4-Sitzung 2026-12-23, von mir nachgeprueft):** `state_json_to_exact_json` verliert
   angefangene Teilzuege und die Knoten-Schalter. Nachpruefung: 60 Drafting-Records (jeder 5. mit exakten Feldern)
   der ersten Datei `selfplay_g3-b31s1-policy_*`, `union_state_json` gegen das Brueckenergebnis:
   `extended_action_nodes_exact` und `stack_stop_node_exact` weichen in 60/60 ab, `pending_stage` in 17/60 (genau
   die 17, in denen es exakt gesetzt ist), die Laenge von `valid_moves` in 15/60. Die g4-Sitzung fand an ihrer
   Stichprobe (jeder 5. der ersten 300 Records) 60/60, 9/60 und 7/60 und dazu geleerte `dome_pool_known_blocks`
   (14/60, von mir nicht geprueft). An Teilknoten vergleicht die KL damit Policies ueber verschiedene
   Aktionsmengen. Dass das den Sprung 0,89 -> 4,90 erklaert, ist HERLEITUNG, nicht gemessen; Pruefung: F0B-KL nach
   `pending_stage` gesetzt / nicht gesetzt trennen (die Rauchtest-Sonde schreibt keine Zeilen je Stellung, das
   muss sie dafuer noch).
   Betrifft auch jede andere Messung, die Policy-Groessen ueber die Bruecke liest.
   **Nutzer-Entscheid 2026-12-23: "Felder nachtragen". Umgesetzt, soweit moeglich:**
   - Die Tessa-Records tragen KEINE exakten Felder (0 von 1.531 Drafting-Records der ersten Datei), und ihr
     Trainingszustand enthaelt die Teilzug-Felder nicht (Mond-Reihenfolge ohne Fabrik und Reihenfolge,
     Kuppel-Rotation ohne Platte und Zielfeld). Teilzuege sind damit nicht rekonstruierbar.
   - Die Knoten-Schalter sind nachtragbar: in g3-b31 sind sie Konstanten (`[true, true]` in 4.603 von 4.603
     Drafting-Records dreier Dateien). Tessa hat dieselbe Knotenstruktur (dieselben Aktionstypen inkl.
     `choose_moon_top` und `choose_dome_rotation`, drei Dateien je Korpus); dass ihre Schalter ebenfalls an waren,
     ist daraus HERLEITUNG.
   - Messung ohne Suche, 400 Drafting-Stellungen aus zwei g3-b31-Dateien, Netz-Prior am exakten gegen den
     Brueckenzustand: Vollknoten (n = 277) gleiche Aktionsmenge 257/277 und mittlere KL 0,91 nats ohne
     Nachtrag, 277/277 und 0,003 nats MIT nachgetragenen Schaltern; Teilknoten (n = 123) in beiden Faellen 0/123.
     Restabweichung der Siegwahrscheinlichkeit im Mittel 0,005 (Determinisierung der verdeckten Information,
     dieselbe Klasse wie die der Suche).
   - Sonde: `BRIDGE_SWITCHES` werden nach der Bruecke gesetzt; Teilknoten (an den Aktionstypen erkannt) fallen in
     den Brueckenstufen F3 und F0B heraus. Bezug fuer beide ist die neue Auswertungsstufe F0V (die Vollknoten von
     F0, keine eigene Suche). Das Artefakt traegt jetzt Zeilen je Stellung.
   - Rauchtest danach (F0, F0B, F3 je 30, nur g3-b31, GEBREMST 345 s; Artefakt
     `evaluations/artifacts/foreign_position_baseline_bridge_smoke30.json`): auf denselben 25 Vollknoten
     Policy-KL F0B 1,017 gegen F0V 1,023 nats, Brier 0,0015 gegen 0,0014. Der Brueckenfehler der KL ist damit
     behoben. F3 liegt bei 0,79 nats (vorher 2,24). Die CI-Spannen dieses Rauchtests sind wegen weniger Dateien
     nicht belastbar.
   - Folge fuer die Lesart: F3 misst nur noch Vollknoten. Ein Fremdheitsaufschlag an Teilknoten ist fuer Tessa
     nicht messbar.
   **Laufzeit, GEBREMST** (neben einer Arena mit 14 Threads, Sonde mit 4 Threads): 594 s Wanduhr, 2,83 s je
   Stellung, je Stufe 1,5 bis 4,5 s. Fuer 7 x 2.000 Stellungen unter diesen Bedingungen rund 11 h (HERLEITUNG,
   linear); exklusiv mit allen Kernen nicht gemessen.
2. **P-Stufen-Generator: offen.** Gemeinsamer Baustein mit `PREREG_excursion_move_choice.md` par.4 Nr. 1
   (Einstieg "Aktion auf Zustand anwenden"). **Erledigt 2026-12-23:** `apply_action_states_json_batch` ist gebaut;
   die P-Stufen ziehen je Schritt eine Aktion gleichverteilt aus `valid_actions` des Folgezustands (Bau-Notiz:
   endet das Drafting vorher, wird die Stellung verworfen und gezaehlt). Fruehere Lage: es gab keinen Python-Einstieg, der eine Aktion aus `valid_actions` anwendet
   (`PREREG_entity_deviation_excursion_benefit.md` par.10.8 Baufrage Nr. 5). Zu pruefen, in dieser Reihenfolge: (a)
   ein vorhandener Rust-Einstieg, der von einem Zustand aus Zufallszuege spielt; (b) ein kleiner neuer Einstieg in
   einem eigenen Modul (`engine/src/random_walk.rs` o.ae.), dann mit Wheel-Bau und Anker-Invarianz; (c) die P-Stufen
   streichen und Mangel 2 offen lassen. Entscheid vor dem Bau.
3. Laufzeit vor dem Lauf an 200 Stellungen messen (`docs/measured_runtimes.md`). Hergeleitet aus par.10.8 Nr. 6: 6
   Stufen x 2.000 plus 2.000 Brueckenkontrolle = 14.000 Referenzsuchen zu rund 0,42 s, rund 100 min; dazu die
   Netzsuchen (2 Netze, einfache Sims). Nicht gemessen.

## par.6 Leseregel (vom Nutzer bestaetigt 2026-12-23: "ja ist bestätigt und freigegeben"; F3 gilt nach par.5 nur fuer Vollknoten)

Die Schwellen sind Setzungen; gelesen wird die CI. Entscheidend ist der Wertfehler, die Zugwahl wird mitgelesen.
- **Problem gezeigt:** Aufschlag des Wertfehlers von g3-b31 groesser als `D_gen` mit CI ganz darueber, in mindestens
  einer der Stufen F1 bis F3 ODER in P1. Lesart: fremd sein kostet mehr als eine Generation Training einbringt. Folge:
  der Weg-C-Umbau (`PREREG_deviation_diversity_rebuild.md`) und eine Quelle fuer grobe Fehler bekommen Vorrang; der
  Trainings-Kontrast laeuft mit dem umgebauten Weg C.
- **Kein Problem gezeigt:** Aufschlag in allen Stufen kleiner als `D_gen` mit CI ganz darunter. Lesart: die heutige
  Vielfalt reicht fuer diese Fremdheitsleiter; mehr Vielfalt ist Absicherung, kein Engpass.
- **Unentschieden:** sonst. Bericht, kein Ausgang.
- **Getrennt gelesen:** F-Stufen beantworten Mangel 3 (fremder Stil), P-Stufen Mangel 2 (grobe Fehler). Ein Problem
  nur in P heisst: Stil ist abgedeckt, Fehler nicht.
- F3 nur mit abgezogenem Brueckenfehler; ist er auf F0 signifikant und groesser als der F3-Aufschlag, wird F3 nur
  berichtet (Regel wie par.10.8 der Weg-C-Prereg).
- Beschreibend: Aufschlag g2-b90 gegen g3-b31 auf F3, P1, P3 (fuer beide fremd). Waechst er, ist das ein Hinweis auf
  Verengung ueber die Generationen, kein Beleg.

## par.7 Stand

2026-12-23: vorregistriert. Dosis-Zaehlung (par.3 Nr. 0) gestartet; Sonde seither gebaut, Rauchtest und Schalter-Nachtrag in par.5
(Commit `2ca03d90`).

**2026-12-24: Hauptlauf auf der Zweitmaschine** (`tools/chains/position_probes_remote.md`, Stand `6e7a81a3`; Artefakt
`evaluations/artifacts/foreign_position_baseline_remote.json`, sha256 `3ed0fb72...` beim Abholen gegen die Hashliste
gleich). Einheit Wertfehler: Brier (Netzwert minus Referenzwert)^2 je Stellung; Grundmenge je Stufe die Stellungen
der Stufe, Bootstrap ueber Dateien. n je Stufe und Netz: F0, F1, F2, F3 je 2.000; F0B und F0V 1.448 (Vollknoten aus
F0); P1 1.959, P3 1.897 (36 bzw. 51 Stellungen mit nur einem legalen Zug ohne Wert, 5 bzw. 52 nach dem Gang nicht
mehr im Drafting). Brueckenfehler 0 in F3 und F0B.

Wertfehler g3-b31 (Brier): F0 0,00228, F1 0,00541, F2 0,00493, F3 0,00512, P1 0,00366, P3 0,00360.
`D_gen` (g2-b90 auf F0 minus g3-b31 auf F0) 0,00391.

**Vergleich mit `D_gen`.** Aufschlag(X) minus `D_gen` ist Fehler_g3(X) minus Fehler_g2(F0) (der F0-Fehler von g3-b31
kuerzt sich). CI dafuer: Bootstrap ueber Dateien, 10.000 Ziehungen, ungepaart fuer F1 bis F3 (andere Dateien als F0),
gepaart fuer P1 und P3 (aus denselben F0-Dateien); Auswertungsschritt dieser Registrierung (`tools/probes/baseline_vs_dgen.py`), nicht in der Sonde (die
Sonde schreibt nur die konservative Spanne aus addierten Einzel-CIs, Feld `aufschlag`, die ueberall breiter ist):

| Stufe | Aufschlag g3-b31 | Aufschlag minus D_gen | 95-%-CI |
| --- | --- | --- | --- |
| F1 (g2-b90s1) | 0,00313 | -0,00078 | [-0,00161; +0,00004] |
| F2 (g1-b58-g3) | 0,00265 | -0,00126 | [-0,00206; -0,00047] |
| F3 (Tessa, Vollknoten) | 0,00284 | -0,00107 | [-0,00203; -0,00005] |
| P1 | 0,00138 | -0,00253 | [-0,00314; -0,00199] |
| P3 | 0,00131 | -0,00260 | [-0,00324; -0,00199] |

Brueckenfehler auf F0 (F0B minus F0V): -0,000006 Brier, Spanne [-0,00048; +0,00048], nicht signifikant; F3 wird
deshalb direkt gelesen.

**Verdikt nach par.6:**
- **P-Stufen (grobe Fehler, Mangel 2): kein Problem gezeigt.** P1 und P3 liegen mit CI ganz unter `D_gen`, ein
  grober Fehler kostet g3-b31 rund ein Drittel eines Generationsschritts.
- **F-Stufen (fremder Stil, Mangel 3): unentschieden.** F2 und F3 liegen ganz darunter, F1 verfehlt die Regel um
  0,00004 Brier an der CI-Obergrenze. Keine Stufe liegt ueber `D_gen`.
- **Insgesamt:** "Problem gezeigt" trifft nirgends zu; "kein Problem gezeigt" verfehlt die Regel nur an F1. Fremd sein
  kostet g3-b31 ueberall weniger, als eine Generation einbringt (Punktwerte 20 bis 68 Prozent von `D_gen`). Fuer
  `PREREG_deviation_diversity_rebuild.md` heisst das: der Weg-C-Umbau bekommt aus dieser Messung KEINEN Vorrang; er
  bleibt Absicherung, nicht Engpass.

Mitgelesen: Policy-KL g3-b31 liegt auf F1, F2, P1, P3 UNTER F0 (Lesart, ungeprueft: dort liegt der Prior naeher an der
Referenzsuche), auf F3 darunter mit CI bis +0,003; Zuguebereinstimmung mit der Referenz 0,63 bis 0,66 in allen Stufen (F0 0,646).
Beschreibend (par.6 letzter Punkt): g2-b90 hat auf F3 0,0178 Brier, gegen 0,0062 auf F0 und 0,0188 auf seinem eigenen
Korpus F1; sein Aufschlag auf Tessa gegenueber dem eigenen Korpus ist -0,0009 [-0,0044; +0,0026], der von g3-b31
+0,0028. Hinweis auf Verengung ueber die Generationen, kein Beleg.

Laufzeit (exklusiv laut Bericht, alle Kerne): 15.359 s fuer 13.391 Stellungen je Netz, 1,15 s je Stellung; die Zeit
je Stellung steigt von 0,55 s (F0) bis 2,41 s (F0B), cpu_s/wanduhr_s 3,4 von 16 Kernen. Ein Defender-Schnellscan lief
in den letzten rund 13 min.
