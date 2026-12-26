<!-- STATUS: ENTSCHIEDEN | Frage: Welche Suchknoepfe tragen fuer das Entity-Netz: Sims-Verteilung, mehrere Welten bei knappen Zuegen, Punkte-Utility, Huelle und Strafleiste im Blattwert? | Beleg: Sims je Runde 50/150/700/700 verliert rund 3 Punkte je Partie (par.10.18); Sims je Knotenart neutral, 114:116, und Standard der Linie (par.4d, par.10.20). Ast W VERLIERT bei gleicher Rechenzeit, -3,69 Punkte je Partie, z -5,3, bleibt aus (par.4b); S GESTRICHEN 2026-12-25, der Blattwert E[u] enthaelt die Punkte-Utility schon (par.4c); Ast H: Huelle bleibt (ohne sie -8,6 Punkte je Partie); Strafleiste faellt mit der Buchung der offenen Abrechnung (91:119, Stammdatei par.6c) (par.4f); Ast T zurueckgestellt (par.4g); M4 (Blattwert P(Sieg) gegen E[u]) in g3 gemessen, kein Effekt nachgewiesen (z -1,50, Abschnitt "Offener Punkt M4"). -->
<!-- OFFEN: keine -->
# Entity-Linie: Suchknoepfe (Aeste W, S, R, H, T)

## par.0 Herkunft und Zaehlweise

Ausgelagert am 2026-12-01 aus `PREREG_entity_search_generations.md` (Stammdatei der
Entity-Linie), Text unveraendert verschoben. **Die Absatznummern sind die der Stammdatei
und linienweit eindeutig**: ein `par.X`, das hier nicht steht, steht in der Stammdatei oder
in einer Schwester-Prereg; der Wegweiser ist Stammdatei par.4a. Verweise im Baum auf
`PREREG_entity_search_generations.md par.X` loesen ueber diesen Wegweiser auf.
Messkonvention ("SPRT wie Tor 1"): Stammdatei par.7a.

**Durchsicht 2026-12-01 (Stammdatei par.9b; V2 ENTSCHIEDEN 2026-12-01: Fruehstopp bleibt, Nichtunterlegenheits-Fragen laufen gespiegelt, Stammdatei par.7a):** R2 wurde nach
einem Verbesserungs-SPRT, der bei 115 Paaren auf H0 stoppte, ohne vorab registrierte
Uebernahmeregel Standard (V2); alle Arme hier sind auf g1 = Epoche 1 gemessen (par.10.9,
"Policy kaum trainiert") und gelten fuer spaetere Generationen als ungemessen (R2 dort).

## par.4b Ast W: mehrere Welten nur bei knappen Zuegen

Nutzer 2026-11-30: *"nimm das mal mit als eignen arm/ast"*. Eigener Ast, unabhaengig von K6.

**Idee:** die Suche bleibt bei einer Welt (`NUM_DETERMINIZATIONS = 1`), ausser die Wurzel ist
knapp. Dann wird dieselbe Entscheidung ueber k weitere, unabhaengig ausgewuerfelte Welten
(`build_determinized_forest`, vorhanden, `net_mcts.rs` um `:2750`) gesucht und die Wurzelwerte
gemittelt. Begruendung: die Einzelwelt-Suche ist ueber Welten instabil
(`PREREG_deep_search_disagreement_precheck.md`, dort @5000 gemessen); Mitteln senkt genau diese
Streuung, kostet aber nur dort, wo die Wahl kippen kann. Die fruehere Messung "k > 1 schlechter"
(`:2700ff.`) teilte das GLEICHE Sims-Budget auf alle Zuege auf; hier geht Zusatzbudget gezielt
an knappe Zuege.

**Offen im Bau (vor dem Lauf hier festlegen):** Knappheitsmass (Vorschlag: Abstand der beiden
besten Wurzelkinder in completed-Q oder in der Gumbel-Bewertung), Schwelle, k, Sims je
Zusatzwelt, Aggregation (Mittel der completed-Q je Kind).

**Messung** (Nutzer 2026-11-30: *"das machen wir mit dem entity netz"*): erst nach Stufe 1, mit
dem neuen Entity-Netz g1 unter der Gumbel-Suche gegen dasselbe mit Ast W, @400, gepaart, Blockgroesse 5,
2 Seeds, SPRT wie Tor 1. Zwei Arme: (W1) Zusatzbudget obendrauf, (W2) gleiches mittleres Budget
je Partie (Basis bekommt entsprechend mehr Sims). Berichtet werden zusaetzlich: Anteil knapper
Zuege (n, Grundmenge Drafting-Entscheide, Einheit Anteil), Wanduhr je Partie, die sechs
Standard-Kennzahlen. Traegt W2, geht Ast W in die Erzeugung der Generationen; traegt nur W1, ist
es eine Kostenfrage (Nutzer-Entscheid).

**Berichtigung und Bauentwurf Ast W (2026-12-01; Vormessung vom Koordinator nachgelesen):** die Vormessung
(`PREREG_ismcts_determinizations.md` um 566-593) hat k > 1 AUCH mit wachsendem Budget gemessen (gleiche Tiefe
je Welt, @600/@1200/@2400): k = 1 / 2 / 4 ergab 81,75 / 77,0 / 73,0 Prozent, k = 4 trotz vierfachem Budget
signifikant schlechter (Block-t -3,73, McNemar p 0,0026); Deutung dort: das Mitteln der completed-Q-POLITIKEN
(`average_completed_q_policy`) schadet (Strategy Fusion). Die Begruendung oben ("teilte das gleiche Budget")
ist damit unvollstaendig. Entwurf deshalb anders: Zusatzwelten nur fuer die zwei Finalisten der Basiswelt,
Aggregation als Mittel der Q je Finalist (nicht Politik-Mittel), k = 2, Sims je Zusatzwelt rund main/2;
Knappheit Delta q der Finalisten, Schwelle aus einem Schattenlauf kalibriert (Kipprate je Knotenart, Knotenarten
mit Kipprate unter 5 Prozent fallen heraus), nicht von Hand; Arme W1/W2 wie oben; Spec-Feld `world_check`.
H0 oder ein Minus ist nach der Vorgeschichte plausibel. Nach K6b, mit dessen Entscheid.

**Festlegung VOR Bau und Lauf (Nutzer 2026-12-13, beide Vorschlaege angenommen).** Bedingung erfuellt: K6b ist
entschieden, K6 geht in die Erzeugung (Stammdatei par.10.25); Ast W laeuft deshalb mit `stack_chance` 1.
- **Schwelle:** das groesste Delta q, unterhalb dessen die Kipprate im Schattenlauf W0 noch mindestens 5 Prozent
  betraegt (dieselbe 5-Prozent-Grenze wie fuer die Knotenarten oben). Bis W0 gelaufen ist, ist die Schwelle ein
  PFLICHTWERT ohne Default: `world_check` 1 ohne `world_check_delta_q` ist ein harter Fehler des Spec-Lesers.
- **Arm W2:** gleiche Wanduhr statt gleicher Sims, Verfahren wie E+ in `PREREG_entity_g3_experiment_plan.md`
  par.12b: Faktor f aus einer Kostensonde nach dem Vorbild `tools/probes/two_pass_arm_cost_probe.py` (Wanduhr je
  Drafting-Suche, W1-Spec gegen Basis mit Sims mal f, kleinstes f, bei dem die Basis mindestens so lange braucht);
  die Basis von W2 bekommt alle Sims-Budgets der Spec mal f.
- **Bauform (Spec-Felder je Seite, ohne Feld Bestand bitgleich):** `world_check` 0 aus, 1 aktiv, 2 Schatten (W0:
  jede Suche mit mindestens zwei besuchten Wurzelkindern rechnet die Zusatzwelten, gespielt wird der Zug der
  Basiswelt); `world_check_delta_q` (Pflicht bei 1); `world_check_worlds` k (Default 2); `world_check_sims_frac`
  (Default 0,5, Sims je Zusatzwelt = Bruchteil der Sims der Basissuche); `world_check_node_kinds` (Liste der
  Knotenarten, an denen 1 prueft; fehlt es, alle; der Schatten prueft immer alle). Wirkt im Arena- und
  Referee-Pfad (`net_search_drafting_action`, Reuse-Einstieg, Wurzelbericht), NICHT im Self-Play-Pfad
  (`net_drafting_policy`); die Erzeugung bekommt es erst nach einem W2-Entscheid. Finalisten = die zwei besuchten
  Wurzelkinder mit den meisten Besuchen, Gleichstand nach `ln(prior) + sigma(Q)`; Finalist 1 ist der Zug der
  Basiswelt. Delta q = |Q(F1) - Q(F2)| der Basiswelt (Q = Wert/Besuche aus Sicht des Ziehenden). Jede Zusatzwelt
  ist eine neue Gumbel-Suche mit frischer Wurzel-Determinisierung, deren Wurzel auf die zwei Finalisten
  beschraenkt ist. Entscheid bei Ausloesung: Finalist mit dem hoeheren Mittel der Q ueber Basiswelt und
  Zusatzwelten (gleich gewichtet; fehlt ein Finalist in einer Welt, zaehlt sie fuer ihn nicht). Kippen = dieser
  Finalist ist nicht F1. Die Mondstapel-Nachsuche laeuft danach unveraendert auf dem gewaehlten Zug. Im Schatten laufen die
  Zusatzwelten NACH dem fertigen Zug (nach der Mondstapel-Nachsuche); weil der Such-RNG je Entscheid aus
  Partie-Seed und Schrittzaehler neu entsteht, ist eine W0-Partie Zug fuer Zug dieselbe wie ohne Feld (im Test
  fuer Einzelsuchen belegt, fuer ganze Partien HERLEITUNG).
- **Beleg im Log:** eine Zeile `[world_check]` je Partie, nur wenn eine Seite das Feld setzt; je Entscheid
  Runde, Knotenart, Delta q, Kippen. Die W0-Auswertung rechnet daraus die Kipprate je Knotenart und je
  Delta-q-Klasse (Grundmenge gepruefte Drafting-Suchen, Einheit Anteil gekippt) und die Schwelle.
- **Werkzeuge:** W0-Auswertung und Spec-Ableitung `tools/probes/world_check_shadow_eval.py` (`eval`, `spec`);
  Kostensonde fuer W2 `tools/probes/world_check_cost_probe.py`. Bekannte Unschaerfe des Belegs: der Zaehler ist
  thread-lokal wie der K6-Zaehler (Stammdatei par.10.25); W0 deshalb mit `--board-calls sequential`.
- **GEBAUT 2026-12-13, nicht gelaufen:** Tests `net_mcts.rs::search_config_spec_world_check_fields_are_optional_and_validated`, `world_check_root_filter_restricts_root_to_finalists`, `world_check_off_and_shadow_keep_the_move_and_shadow_records_entries` (ohne Feld und mit nie ausloesender Schwelle derselbe Zug; Schatten derselbe Zug bei Einzelsuchen) und `tools/tests/test_world_check_shadow_eval.py`. W0-Kennung **g3-b15sN** (Nutzer 2026-12-14, ersetzt g3-b14 vom 2026-12-13, siehe Kennungskonflikt unten): `models/g3-b15sN.spec.json` = `g2-b90sN` plus `world_check` 2, sonst unveraendert (erzeugt mit `world_check_shadow_eval.py spec --mode 2`); Netz `alphazero_g2-b87sN_leafeu.onnx`. Kennungen fuer W1/W2 vergibt der Nutzer nach W0.
- **Anker-Invarianz 2026-12-14: GRUEN.** Drift-Lauf `tools/verify_frozen_heuristic.py` gegen
  `models/frozen_heuristics/hv4_anchor` mit dem Wheel dieses Engine-Stands (Ast W, K8b-Ausspiel-Einstieg,
  `restore_round_dome_count`; Engine-Stand `2209208b`): 1.763 Schritte Feld fuer Feld gleich, nur additiv
  hinzugekommene Felder. Lief neben einem Cache-Bau (CPU); Laufzeit 35,0 s, GEBREMST. Artefakt
  `evaluations/artifacts/anchor_v2_drift_engine_g3_branches_20261214.json`.
- **KENNUNGSKONFLIKT (gefunden 2026-12-14):** auf main ist g3-b14 seit `e71b0f49` (2026-12-14) das Training
  "S4-Eingang ohne Loeser-Werte" (`tools/chains/entity_g3_b14.ps1`), dessen Kette `models/g3-b14sN.spec.json` als
  Kopie von g3-b01sN anlegt und abbricht, wenn die Datei schon liegt. Die W0-Specs dieses Asts tragen denselben
  Pfad. **Geloest 2026-12-14 (Nutzer: *"g3-b15"*):** W0 heisst g3-b15sN, die Specs sind umbenannt (Inhalt
  unveraendert); g3-b14 gehoert dem S4-Training.
- **Lauf** (W0, W1, W2, Kostensonde) nur auf Wort des Nutzers.

**Festlegung fuer g4, VOR dem Lauf (2026-12-23; Nutzer: *"Ja, mitlaufen lassen"*).** Ersetzt die g3-Specs g3-b15sN, Netz und
Suchform sind heute andere.
- **Netz und Spec:** g3-b31sN (`models/alphazero_g3-b31sN_moments_leafeu.onnx`), Suchform S ohne ST, beide Seiten; W0 = diese
  Spec plus `world_check` 2 (`evaluations/artifacts/g3_b31w_specs/p2_g3-b31sN_S_W0.spec.json`, abgeleitet mit
  `world_check_shadow_eval.py spec`). Die offene Frage "laeuft `world_check` mit ST" entfaellt damit fuer die Arenen.
- **W0:** beide Seiten Schatten, 50 Paare je Seed @400, Tags t114 / t115, Arena-Seeds 20261470 / 20261471, Kette
  `tools/chains/entity_g4_world_check_w0.ps1`. Auswertung ueber beide Seeds zusammen: Schwelle nach der 5-Prozent-Regel oben,
  `--min-n` 30. Findet die Auswertung keine Schwelle (Kipprate ueberall unter 5 Prozent), endet Ast W ohne Arena: dann aendern
  die Zusatzwelten zu selten einen Zug.
- **Rauchtest vor W0 (2026-12-23, 5 Paare @400, Seed 20269601, g3-b31s1):** 10 von 10 Partien mit und ohne Schatten gleich
  (alle Logzeilen ausser `[world_check]` und den Zaehlern `[node_sims]` / `[stack_chance]`, dazu die Punktestaende); die
  HERLEITUNG "eine W0-Partie ist Zug fuer Zug dieselbe" ist damit an ganzen Partien belegt. Kein Messwert fuer die Schwelle.
- **Danach W2 als Entscheidungsarena, W1 entfaellt zunaechst:** Seite B = `world_check` 1 mit Schwelle und Knotenarten aus W0,
  Seite A = dieselbe Spec ohne Ast W mit allen Sims-Budgets mal f (gleiche Wanduhr, Kostensonde
  `tools/probes/world_check_cost_probe.py`). Je Seed 200 Paare @400, Block 5, gepoolt 80 Bloecke, Margin B minus A: z >= 2
  traegt, z <= -2 verliert, sonst kein Unterschied nachgewiesen und Ast W bleibt aus. Dazu die sechs Standard-Kennzahlen,
  Anteil ausgeloester und gekippter Suchen, Wanduhr. W1 (Zusatzbudget obendrauf) nur, wenn W2 traegt und der Preis offen ist.

**ERGEBNIS W0 (2026-12-23, `evaluations/artifacts/world_check_w0_g3-b31.json`).** Grundmenge gepruefte Drafting-Suchen (zwei
besuchte Finalisten), 200 Partien, n 28.208, Einheit Anteil gekippt: gesamt 0,139; main 0,136 (18.354), moon_order 0,167
(4.404), rotation 0,112 (3.200), stack_sub 0,148 (2.244), slot_only 2 von 6. Alle Knotenarten bleiben (ueber 5 Prozent). Beide
Seiten sind derselbe Spieler, die Partien eines Paares also vermutlich gleich; das wirksame n ist dann die Haelfte
(HERLEITUNG aus durchweg geraden Zaehlungen), die Raten aendert das nicht.
- **Die Schwellenregel versagt woertlich:** kumuliert gelesen gibt sie x = 0,62474, ausgeloest wuerden 99,99 Prozent der
  Suchen. Grund: schon die Gesamtrate liegt ueber 5 Prozent. Der Zweck "nur knappe Wurzeln" ist damit verfehlt.
- **Kipprate je Zehntel von Delta q** (je n 2.820): 0,474 / 0,352 / 0,238 / 0,157 / 0,093 / 0,043 / 0,026 / 0,008 / 0,001 /
  0,001. Oertlich faellt sie zwischen dem fuenften und sechsten Zehntel unter 5 Prozent, bei Delta q 0,0135.
- **VORSCHLAG des Koordinators (nach Ansicht von W0, vor Kostensonde und W2):** Schwelle 0,0135. Ausgeloest wuerde rund die
  Haelfte der Suchen, erfasst waeren 3.704 von 3.922 Kippfaellen (94 Prozent).
- **ENTSCHEID 2026-12-23, VOR Kostensonde und W2: Schwelle 0,0135**, alle Knotenarten. Getroffen vom Koordinator, nicht vom
  Nutzer: die Frage lag dem Nutzer vor und blieb unbeantwortet, er hat fuer seine Abwesenheit eigene Entscheide freigegeben
  (*"brauchst mich nicht nach entscheidungen fragen"*). Die Regel heisst damit: hoechstes Delta q, bis zu dem die OERTLICHE
  Kipprate je Zehntel mindestens 5 Prozent betraegt. Sie ist nach Ansicht von W0 gewaehlt; W0 dient nur der Kalibrierung,
  das Verdikt kommt aus W2 mit neuen Partien. Umkehrbar bis zum Start von W2.
- **Kostensonde, erster Lauf 2026-12-23: UNBRAUCHBAR, f NICHT uebernommen.** Exklusiv, 14 Threads, je Netz-Seed 300 Stellungen,
  3 Wiederholungen, 890 s (`evaluations/artifacts/world_check_w2_cost.json`; das Feld `f_gewaehlt` 1,7 nicht verwenden).
  Dieselbe Einstellung streute um Faktor 1,5 bis 3 (Seed 1, Basis mal 1,4: 10,0 / 25,4 / 23,8 s), und die Kosten steigen im
  Gitter nicht einmal monoton. Ursache nicht geklaert; Vermutung: 14 Threads auf 6 Kernen mit je zwei Rechenfaeden.
  **Verfahren geaendert, bevor ein brauchbares f vorlag:** `--cpu-block`, CPU-Zeit mit EINEM Thread, die Arme je Block
  abwechselnd an denselben Stellungen, f linear interpoliert, der groessere Wert beider Netz-Seeds. Der Rauchtest neben der
  Arena streute ebenfalls stark; der Lauf gehoert deshalb in eine Pause ohne Arena.
- **Kostensonde, zweiter Lauf 2026-12-23: f = 1,65 fuer W2.** CPU-s je Suche, ein Thread, je Netz-Seed 300 Drafting-Entscheide
  in 30 Bloecken zu 10, Ladezeit des Netzes abgezogen, Gitter 1,0 / 1,4 / 1,8 / 2,2; keine Arena daneben, aber das Training
  g4-b02 auf der GPU, beide Netz-Seeds gleichzeitig und kurze Auswertungen (GEBREMST; das Verhaeltnis schuetzt der Wechsel der
  Arme je Block). Beide Reihen steigen monoton im Budget.

  | Netz-Seed | W1 | Basis 1,0 / 1,4 / 1,8 / 2,2 | f | 95-%-KI (Block-Bootstrap, 2.000) |
  | --- | --- | --- | --- | --- |
  | 1 | 0,358 | 0,229 / 0,315 / 0,385 / 0,480 | 1,648 | 1,54 bis 1,77 |
  | 2 | 0,323 | 0,223 / 0,316 / 0,390 / 0,472 | 1,440 | 1,36 bis 1,54 |

  Regel: der groessere Wert, fuer beide Seeds. Bei Netz-Seed 2 bekommt die Basis damit rund 14 Prozent mehr Budget als
  gemessen noetig; das geht zulasten von Ast W. Artefakt `evaluations/artifacts/world_check_w2_cost_cpu.json` (Quellen
  `..._cpu_s1.json`, `..._cpu_s2.json`, je rund 640 s); die Kette `entity_g4_world_check_w2.ps1` liest es. Seite A spielt mit 659 Sims.

**ERGEBNIS W2 (2026-12-24): Ast W VERLIERT, bleibt aus.** Seite A = g3-b31sN, alle Sims-Budgets mal 1,65 (659 Sims); Seite B =
dasselbe Netz @400 mit `world_check` 1, Schwelle 0,0135. Tags t116 / t117, Arena-Seeds 20261474 / 20261475, je 200 Paare,
Block 5, Margin B minus A in Punkten je Partie, SE ueber Blockmittel.

| Netz-Seed | Siege B : A (Partien) | Punkte B / A | Margin B minus A | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 170 : 230 | 62,02 / 65,32 | -3,30 | 0,99 | -3,3 | 40 |
| 2 | 169 : 231 | 62,53 / 66,60 | -4,07 | 1,00 | -4,1 | 40 |
| **gepoolt** | **339 : 461** | 62,28 / 65,96 | **-3,69** | **0,70** | **-5,3** | **80** |

Die Regel (z <= -2 verliert) ist klar erfuellt, beide Seeds einzeln ebenso. **W1 entfaellt** (nur vorgesehen, wenn W2 traegt).
- **Wie oft W eingriff** (Zeile `[world_check]`, 800 Partien, Grundmenge gepruefte Drafting-Suchen der Seite B, n 56.406):
  ausgeloest 28.647 (50,8 Prozent), Zug gekippt 7.538 (13,4 Prozent aller, 26,3 Prozent der ausgeloesten), rund 9 gekippte
  Zuege je Brett und Partie. Die Schwelle verhielt sich also wie im Schattenlauf.
- **Sechs Kennzahlen**, B minus A je Brett (800 Bretter je Seite). z der Punktgroessen aus den Paarmitteln
  (`plate_points`), der Rundengroessen aus Blockmitteln (`rounds`); Spalten und Fuellung nur als Mittel ohne z:
  1. Reihen: vollgemachte Musterreihen in R1 -0,10 (z -2,9) und R2 -0,12 (z -2,5), ab R3 kein Unterschied; gefuellte
     Brettfelder 18,40 gegen 18,68.
  2. Spalten: volle 1,13 gegen 1,20; groesste Hoehe 5,76 gegen 5,77; Spalten >= 4 2,31 gegen 2,36, >= 3 3,29 gegen 3,37.
  3. Strafleiste: 9,68 gegen 8,90 Strafpunkte (+0,79, z 2,6); Zuege direkt auf die Strafleiste in R5 +0,17 (z 4,9).
  4. Wertungsplatten: Endwertung -0,81 (z -2,9); je Kriterium (n Paare mit aktivem Kriterium): Vertikale Reihen -0,99
     (z -2,4, 149), Spezialfelder -0,50 (z -2,1, 170); Diagonale -0,07, Eckplatten -0,15, Farbenreiche -0,03, Horizontale
     -0,08, Mehrfarbige Felder -0,14, Aeussere Felder -0,16 (alle |z| < 2).
  5. Eigene Punkte: 62,28 gegen 65,96; Legepunkte -1,74 (z -3,9).
  6. Margin: -3,69 (Tabelle). Nach Runden R1 -0,08, R2 -0,10, R3 -0,87, R4 -0,86, R5 -0,96: der Rueckstand entsteht ab R3.
- **Deutung (HERLEITUNG):** gemessen ist "Zusatzwelten gegen dieselbe Rechenzeit als normale Suche", nicht "Zusatzwelten
  schaden". Ob W gegen die Basis @400 (W1) neutral oder schaedlich ist, bleibt offen. Der Befund passt zur Vormessung aus
  `PREREG_ismcts_determinizations.md` (mehr Welten schlechter als eine). Ein Vorbehalt: f = 1,65 gab der Basis bei Netz-Seed 2
  rund 14 Prozent mehr Budget als die Kostensonde dort verlangte; Netz-Seed 1, fuer den f passte, verliert ebenso.
- **Knopf bleibt vorerst:** `world_check` liegt im eigenen Modul `engine/src/net_mcts/world_check.rs` und ist ohne Spec-Feld aus.
  Der Rueckbau (samt Sonden, Ketten, Tests) braucht einen Wheel-Bau und gehoert zum naechsten.
- Laufzeit 5.548,6 s / 5.872,2 s, 14 Threads, 13,9 / 14,7 s je Partie, GEBREMST (Training g4-b02 daneben). Artefakte
  `evaluations/artifacts/g4_wcheck_t11{6,7}_*` (`_fixed200`, `_rounds`, `_columns`, `_plate_points`, `_chips`). Kein Elo-Eintrag
  (gleiches Netz auf beiden Seiten).

**RUECKBAU 2026-12-24:** Modul `engine/src/net_mcts/world_check.rs`, die fuenf Spec-Felder, die Logzeile und der Wurzelfilter
`root_filter` sind aus der Engine entfernt, dazu die Eintraege in `spec_env.py` und `champion_gui_spec.py`. Eine Spec mit `world_check`
weist der Leser jetzt ab. Bis zum naechsten Wheel-Bau kennt das installierte Wheel das Feld noch. Mit Freigabe des Nutzers
geloescht: `models/g3-b15s1.spec.json`, `models/g3-b15s2.spec.json`, `tools/chains/entity_g4_world_check_w0.ps1`,
`tools/chains/entity_g4_world_check_w2.ps1`, `tools/probes/world_check_cost_probe.py`, `tools/probes/world_check_shadow_eval.py`,
`tools/tests/test_world_check_shadow_eval.py`. Alles zurueckholbar aus dem Stand vor `d208914a`. **Wiedervorlage nur**, falls mehr Sims
einmal nichts mehr bringen (Nutzer 2026-12-24: *"vielleicht wär es interessant gewesen für die gui oder claude games"*): dort schlug
W2 die Zusatzwelten mit mehr Sims bei gleicher Zeit; gegen 400 Sims ohne Zeitausgleich ist Ast W nicht gemessen.

## par.4c Ast S: gesaettigte Punkte-Utility in der Suche

Nutzer 2026-11-30: *"ja, nimm ast s als eigenen arm auf. sprich die suche spielt auf sieg und der
rumpf weiss wie punkte und gegnerpunkte gemacht werden"*. Grundsatz damit: der Blattwert der Suche
bleibt der Siegwert (WDL); Punkte und Gegnerpunkte sind Hilfsziele des Rumpfs (Koepfe points,
opp_points, par.6). Ast S prueft, ob eine Punkte-Utility als Spec-Knopf dort hilft, wo der Siegwert
flach wird (P(Sieg) nahe 0 oder 1).

**Vorgeschichte (alte Netze, alle ohne Gewinn gegen den Champion):** lineare Mischung w
(`PREREG_aggression_remapping.md`: alle Arme H0); gesaettigte, re-zentrierte Score-Utility c = 0,2
(`PREREG_saturating_score_utility.md` par.15-17: Margin +2 bis +5, aber weniger volle Spalten und
gegen den damaligen Champion 77:83 statt 88:72); Margin als Wertziel (`PREREG_v35_window.md` par.14,
b04: kein Hebel ueber b02, schlechtester Brier). PPO-Gegenbefund: die Margin-Belohnung trug dort
(`PREREG_disagreement_search_teacher.md`, Stufe M), aber ohne Suche, wo die Belohnung das einzige
Signal ist.

**Form (ENTSCHIEDEN 2026-12-01, par.4j):** u(x) = 1/(1+exp(-0,25 x_eff)) - 0,5 auf die effektive
Margin (Gleichstand ueber den Startspielerstein), k = 0,25 gemessen an 740 Arena-Partien (MLE
0,245) und gestuetzt durch 48 menschliche Partien; ersetzt fuer Ast S die Form `atan((x - x0)/b)`.
Bau: die heutige Utility (`apply_score_utility`, `net_mcts.rs:3902-3931`) um diese Form erweitern,
Bestand bitgleich. Die heutige Mischung ist ADDITIV mit Abschneiden (`v + u`, danach
`clamp(0, 1)`, Zaehler `SCORE_UTILITY_UNIT_CLAMPED`); Nutzer 2026-12-01: *"kann dann aber ueber 1
kommen"*. Neue Form deshalb als KONVEXE Mischung V = (1 - c) * P(Sieg) + c * (0,5 + u(x_eff)) mit c
in [0, 1]: bleibt ohne Abschneiden in [0, 1], erhaelt die Reihenfolge nahe 0 und 1, c = 0 ist der
Bestand.

**Messung:** nach Stufe 1, g1 unter der Gumbel-Suche @400 gegen g1 mit
`MOSAIC_SCORE_UTILITY_C` > 0 (Wert und Skala `MOSAIC_SCORE_UTILITY_B` vor dem Lauf hier festlegen,
Ausgangspunkt c = 0,2 aus der Vorgeschichte), gepaart, Blockgroesse 5, 2 Seeds, SPRT wie Tor 1.
Kein Neutraining. Entscheidungsmetrik: gepoolter Block-z der Siegquote; dazu die sechs
Standard-Kennzahlen (Spaltenauslastung besonders, weil dort die Vorgeschichte verlor). Regel: nur
ein Siegquoten-Gewinn (Block-z >= +1,96) uebernimmt den Knopf; mehr Margin allein nicht.

**GESTRICHEN 2026-12-25, nicht gefahren (Nutzer: *"Ja, streichen"*).** Der Ast setzt einen Blattwert P(Sieg) voraus. Seit dem Margin-Kopf ist
der Blattwert der Linie E[u] mit derselben Form und Skala: V_EU = Summe p_k sigmoid(0,25 x_k) = 0,5 + E[u(x)] (`engine/py/neural_net.py`,
`MARGIN_UTILITY_K`; `engine/src/entity_infer.rs:128`). In der konvexen Mischung oben ist c = 0 also P(Sieg), und c = 1 entspricht dem
heutigen Bestand (mit E[u(x)] statt u an einem Punktwert). Beide Enden sind gemessen (M4, `PREREG_entity_g3_experiment_plan.md` par.12): P(Sieg) minus E[u]
Sieganteil -0,0175 (z -1,50), Margin -1,51 Punkte je Partie (z -3,36). NICHT gemessen ist eine Mischung dazwischen; ein Gewinn
ueber beide Enden hinaus ist nicht zu erwarten (HERLEITUNG).

## par.4d Ast R: Sims je Runde (registriert 2026-12-01, VOR Bau und Lauf)

Nutzer 2026-12-01, nach der Brier-Tabelle aus `PREREG_v35_window.md` par.11d (v34-b01, Val-Satz
v35, Verlust je Zustand; Netz besser als Raten R1 0,6 %, R2 4,6 %, R3 15,6 %, R4 27,3 %, R5 48,2 %;
Suche @400 erst ab R2 belegt vor dem Netz): *"vielleicht lassen wir die suche dann weg in runde 1
und 2 und nutzen die gewonnene zeit fuer eine tiefere suche in runde 3-4"*, dann *"dann mach die 50
sims in runde 1, 150 fuer runde 2 und fuer runde 3-4 haben wir dann jeweils 700 zur verfuegung"*.

**Bau:** Spec-Feld je Seite fuer die Sims der Netzsuche in Runde 1-4, Muster `r5_net_sims`
(`knob_registry.rs` Eintrag `MOSAIC_R5_NET_SOLVER`, `net_mcts.rs` `r5_adjusted_base_sims`):
OPTIONAL, fehlt es, gilt die Basis-Sims-Zahl bitgleich (Fixture ohne Neuerzeugung gruen, Anker
beide Modi gruen). Runde 5 bleibt wie in der Spec.

**Arm R1:** 50 / 150 / 700 / 700 (Runde 1 / 2 / 3 / 4), Runde 5 wie Spec. Die Summe 1.600 ist
4 x 400; gleiches GESAMTbudget je Partie gilt aber nur, wenn die Zahl der Suchentscheide je Runde
gleich ist. Vor dem Lauf wird deshalb aus vorhandenen @400-Partien gezaehlt: n Suchentscheide je
Runde (Grundmenge Drafting-Entscheide mit Suche, Einheit Entscheide je Partie und Seite) und
daraus Sims je Partie fuer Arm R1 gegen gleichmaessig @400; beides steht im Ergebnis. Weicht das
Budget um mehr als 10 % ab, wird das berichtet, nicht stillschweigend nachskaliert (der Arm ist der
Nutzer-Entscheid).

**Zaehlung (2026-12-01, Koordinator):** 20 Dateien des DAgger-Korpus (200 Partien g1 @400,
`data/selfplay_g1k-dagger-tessa400_*`), Grundmenge Drafting-Entscheide mit mehr als einer legalen
Option (Records mit `label_source` teacher), Einheit Entscheide je Partie und Seite: R1 16,09, R2
15,83, R3 15,65, R4 14,12 (R5 10,39). Sims je Partie und Seite in Runde 1-4: gleichmaessig @400
24.676, Arm R1 24.018, also **-2,7 Prozent**, innerhalb der 10-Prozent-Grenze; gefahren wird der
Arm wie vom Nutzer gesetzt.

**Arm R2 (Vorschlag 2026-12-01, nach dem R1-Verdikt par.10.18; Nutzer: *"wir sind mit der
unterschiedlichen sim anzahl je runde noch nicht fertig. vielleicht graetscht uns hier die
kuppelplattenauswahl hinein"*):** Sims nach KNOTENART statt nach Runde. Zaehlung wie oben (200
Partien, Drafting-Entscheide mit mehr als einer Option, Einheit je Partie und Seite), eingeteilt
nach der Menge der legalen Aktionsarten im Knoten:

| Knotenart | R1 | R2 | R3 | R4 | Summe R1-4 |
| --- | --- | --- | --- | --- | --- |
| Hauptentscheid (Steine, Platte nehmen/legen, Chips, Stapel-Blick; gemischt) | 9,63 | 9,76 | 9,73 | 9,68 | 38,80 |
| Rotation (`choose_dome_rotation`, 4 Optionen) | 2,00 | 2,00 | 2,00 | 2,00 | 8,00 |
| Mondreihenfolge (`choose_moon_top`) | 2,18 | 2,27 | 2,30 | 2,31 | 9,06 |
| Stapel-Teilknoten (Blick/Aufhoeren, Stapelslot, Rueckgabe zuerst) | 1,43 | 1,81 | 1,61 | 0,10 | 4,95 |
| nur Slotwahl | 0,84 | 0 | 0 | 0,02 | 0,86 |

Plattenentscheide als Lehrer-Top-Aktion (Slot, Rotation, Stapel): R1 6,6, R2 5,6, R3 5,4, R4 3,7 je
Partie und Seite, also vorne gebuendelt (R1 41 Prozent aller Entscheide), waehrend die Gesamtzahl in
R1-R4 fast gleich bleibt. Ast R hat diese Strukturentscheide in R1-R2 mit 50/150 Sims gesucht.

Profil R2 (gleiches Budget, Runde 1-4; Runde 5 unveraendert @400): Rotation 64 Sims (Gumbel-Breite
`clamp(round(sims/16), 4, 16)`, `net_mcts.rs:5044-5050`, also 4 = alle Rotationen), Mondreihenfolge 96
(Breite 6 = alle bis zu 6 Reihenfolgen), Stapel-Teilknoten 200, nur Slotwahl 400, Hauptentscheid
**565**. Budget: gleichmaessig 400 x 61,67 = 24.668 Sims je Partie und Seite in R1-4; R2 8 x 64 +
9,06 x 96 + 4,95 x 200 + 0,86 x 400 + 38,80 x 565 = 24.638, also -0,1 Prozent. Der Hauptentscheid
bekommt damit 41 Prozent mehr Sims in jeder Runde, nichts wird frueh gekuerzt. Bau: Spec-Feld je
Seite fuer Sims je Knotenart (Knotenart aus der offenen Teilstufe des Zustands), fehlt es, bitgleich.

**ENTSCHIEDEN nach par.10.20 (Nutzer 2026-12-01: *"simaufteilung aus r2 wird generell
uebernommen"*):** die Sims-Aufteilung von Arm R2 (`node_kind_net_sims` main 565, rotation 64,
moon_order 96, stack_sub 200, slot_only 400; Runde 5 400) ist ab jetzt Standard der Entity-Linie, fuer
die Entity-Seite in Arenen, Self-Play und DAgger. Spec der Linie:
`models/v35-b16_brierbest_node_sims_r2.spec.json` (seit par.10.21 abgeloest durch `models/entity_line_tiling_s0.spec.json` = R2 plus Netz-Tiling S0). Ausnahme: die ehrliche Live-Tessa als Gegner
behaelt ihre eigene Spec `models/v35-b16_brierbest.spec.json` (Fortschrittsmarke, par.7).

**Messung (Diagnose, Spieltzeit-Frage):** g1 mit Arm R1 gegen g1 @400 gleichmaessig, gepaart,
Blockgroesse 5, SPRT wie Tor 1, `--no-promote-winner`; dazu die sechs Standard-Kennzahlen und
Sekunden je Partie je Seite. Erst wenn das traegt: dieselbe Verteilung im Self-Play (dort nicht
null Sims in Runde 1-2, weil der Policy-Kopf laut `PREREG_v35_window.md` par.11b nur aus
@400-Zielen lernt; die Self-Play-Frage gehoert dann zu par.6b).

## par.4f Ast H: Huellen-Verschiebung im Blattwert fuer g1 (registriert 2026-12-01, VOR dem Lauf)

Nutzer 2026-12-01: *"plan die huellen-arena nach ast r ein. die huellenverschiebung dient
eigentlich schon zur kompensation des schwachen wdl kopfes in den ersten runden"*. Geprueft
(`net_mcts.rs` um 4702-4734, Spec `models/v35-b16_brierbest.spec.json`): der Blattwert der Suche ist
die WDL-Siegwahrscheinlichkeit plus Strafleisten-Korrektur (`MOSAIC_FLOOR_SHAPING_W` 0,3) plus
Huellen-Verschiebung `envelope_search_c` 1,0 mit Rundenprofil 1,0 / 0,92 / 0,67 / 0,33 / 0
(Huellenform 2, Projektion 1); Punkte-Koepfe gehen nicht ein (`score_utility_c` 0, Denial 0). Die
Verschiebung wurde fuer Tessas Wertkopf geeicht; ob sie dem Entity-Netz hilft, ist ungemessen. Das
Profil faellt mit der Runde, passend zur Begruendung (frueh schwacher Wertkopf, `PREREG_v35_window.md`
par.11d).

**Messung (nach Ast R, Diagnose):** g1 mit `envelope_search_c` 0 gegen g1 mit der Tessa-Spec (1,0),
sonst identische Spec, @400, gepaart, Blockgroesse 5, SPRT wie Tor 1, `--no-promote-winner`; die
sechs Standard-Kennzahlen, Spaltenauslastung besonders (g1 0,77 volle Spalten je Partie gegen g1+AB,
par.10.17), dazu das Huellenmass H. Lesart: verliert der Arm ohne Huelle, traegt die Krucke fuer g1
noch; ist er gleich oder besser, ist sie fuer das Entity-Netz entbehrlich (par.7b: aktive Knoepfe
minimieren). Faellt Ast R positiv aus, laeuft Ast H mit dem Ast-R-Profil auf beiden Seiten, weil
beide in Runde 1-2 wirken.

**Arm H2 Strafleisten-Korrektur (Nutzer 2026-12-01: *"selbes thema mit der strafleiste. ich will da
keinen handgecrafteten wert drinnen stehen haben. das soll das netz selber checken"*):** g1 mit
Strafleisten-Korrektur 0 gegen 0,3, sonst wie oben. Bau-Voraussetzung: `MOSAIC_FLOOR_SHAPING_W` ist
heute ein reiner Env-Knopf mit OnceLock (`net_mcts.rs` `floor_shaping_weight`, Default 0,3 laut
`knob_registry.rs`), wirkt also prozessweit auf BEIDE Arena-Seiten; fuer das A/B braucht er ein
optionales Spec-Feld je Seite (fehlt es, gilt der Env-Wert, bitgleich).

**Fassung mit dem g2-Erzeuger (registriert 2026-12-02, VOR dem Lauf; Nutzer: *"ja, H2 nach der Vorstufe aufsetzen.
nimm die huelle auch dazu"*):** Anlass: die Strafleisten-Korrektur der Margin-Seite steht seit M3 auf 0, begruendet
(Rest-Kopf schaetzt die offene Strafe mit, `PREREG_entity_value_target.md` par.4j), aber nicht einzeln gemessen; die
Huelle steht unveraendert auf 1,0. Netz beidseits `alphazero_entity-marginlam03a1-s2_leafeu.onnx` (Erzeuger von g2),
@400, `MOSAIC_ENTITY_NATIVE=1`, gespiegelt nach Stammdatei par.7a (Seite A = mit Kruecke, Seite B = ohne), Blockgroesse 5,
Deckel 200 Paare je Seed, SPRT p0 0,50 gegen p1 0,65, `--log-games`, Kette `tools/chains/entity_g2_crutch_arenas.ps1`.
(1) **H2:** A `models/entity_g2_generation_floor03.spec.json` (`floor_shaping_w` 0,3) gegen B
`models/entity_g2_generation.spec.json` (0), Seeds 20261881/82. (2) **Huelle:** A `entity_g2_generation.spec.json`
(`envelope_search_c` 1,0) gegen B `models/entity_g2_generation_nohull.spec.json` (0), Strafleiste beidseits 0, Seeds
20261891/92. **Regel je Arm (Abbau nach der Uebernahmeregel von Ast M):** die Kruecke faellt (Seite B wird Spec des
Erzeugers), AUSSER ein Seed endet auf H1 (A deutlich besser), der gepoolte Block-z ist <= -1,96 oder die gepaarte
Margin-KI (Block-Ebene) liegt ganz unter -3; dann bleibt sie bzw. kommt zurueck (H2: 0,3). Bericht: die sechs
Standard-Kennzahlen, bei H2 besonders Strafpunkte, bei der Huelle besonders Spalten und Platten.

**Ergebnis mit dem g2-Erzeuger (2026-12-02, Koordinator):** Artefakte `paired_crutch_{h2_floor,hull}_s*.json`,
`arena_columns_crutch_*`, `plate_points_crutch_*`; Wanduhr H2 2.162 / 3.367 s, Huelle 511 / 551 s (10 Threads, Maschine
sonst frei). Grundmenge Paare (Block = 5 Paare), Einheit Punkte je Partie, Margin B minus A (B = ohne Kruecke).

| Arm | Seed | Paare | Partien A : B | SPRT | Punkte A / B | Strafpunkte A / B | volle Spalten A / B | Margin B-A (Block-SE) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| H2 | 20261881 | 125 | 142 : 108 | H1 | 54,9 / 50,3 | 7,3 / 13,6 | 0,81 / 0,94 | -4,54 (0,83) |
| H2 | 20261882 | 200 | 221 : 179 | Deckel (LLR +2,40) | 54,3 / 49,8 | 7,7 / 13,6 | 0,86 / 0,91 | -4,42 (0,80) |
| Huelle | 20261891 | 30 | 43 : 17 | H1 | 55,9 / 46,2 | 13,1 / 10,6 | 1,02 / 0,55 | -9,72 (2,26) |
| Huelle | 20261892 | 35 | 48 : 22 | H1 | 49,9 / 42,3 | 12,3 / 12,6 | 0,94 / 0,46 | -7,59 (3,61) |

Gepoolt: H2 Margin -4,47, KI [-5,61; -3,33], Block-z -3,98 (65 Bloecke); Huelle Margin -8,57, KI [-12,77; -4,37],
Block-z -4,42 (13 Bloecke). 0:0-Anteil ueberall 0.
- **Beide Kruecken BLEIBEN** (Regel: je Arm mindestens ein Seed auf H1, Block-z <= -1,96, Margin-KI ganz unter -3).
  Erzeuger-Spec von g2: `floor_shaping_w` 0,3 (Nutzer 2026-12-02: *"Regel streng, 0,3 ueberall"*), Huelle 1,0.
- H2: ohne Korrektur nimmt der Margin-Kopf fast die doppelte Strafe (13,6 gegen 7,3) und holt sie nicht zurueck; er
  preist die offene Strafe nicht ein. Gegenmittel im Bau: offene Rundenabrechnung in den verbuchten Stand
  (Stammdatei par.6c), danach H2 wiederholen. Fassung 2026-12-02: H2 laeuft dort zusammen mit der Buchung in einer
  Arena (lam03a1 mit 0,3 gegen gebucht ohne Strafleiste), H2 rein mit dem gebuchten Netz nur als Rueckfall.
  **Ergebnis 2026-12-02:** gebuchtes Netz ohne Strafleiste haelt mit und mehr (91:119, Block-z fuer B +2,32); die
  Strafleisten-Korrektur FAELLT fuer das gebuchte Netz, g2-Erzeuger g1-b58 (Stammdatei par.6c, Ergebnis).
- Huelle: ohne sie halbieren sich die vollen Spalten (1,02 -> 0,55; 0,94 -> 0,46) und es fehlen 8-10 Punkte je
  Partie; der Spaltenbau haengt beim Margin-Kopf noch an der Kruecke. (Stand g1. Am Netz g4-b19 schlaegt 0,5 die 1,0, `PREREG_entity_g4_experiment_plan.md` par.12m.) Sechs Kennzahlen in den Artefakten; Reihen und
  Plattenpunkte je Kriterium dort.

## par.4g Ast T: Knoepfe automatisch je Netz und Sims-Zahl (registriert 2026-12-01, nicht gebaut; ZURUECKGESTELLT)

**Zurueckgestellt (Nutzer 2026-12-01: *"lass ast t mal. der braucht ja dann ewig mit dem
feintunen. bringt evtl. erst was nach ein paar generationen"*):** kein Bau, bis einige Generationen
gelaufen sind; Wiedervorlage, wenn ein Knopf nach Ast H noch traegt und von Hand nicht mehr
sinnvoll zu setzen ist.

Nutzer 2026-12-01: *"ich haette gern so etwas wie einen autotune je netz und sim anzahl ... zum
schluss zaehlt der sieg (idealerweise mit vielen punkten und/oder hoher margin), die dreiecksform
sollte sich eigentlich von selbst daraus ergeben"*, dann *"ja mach mal weiter. dann brauchen wir
verlaessliche offline metriken"*.

Richtung: handgesetzte Zusatzterme im Blattwert (Huelle, Strafleiste) sind Ersatz fuer einen
schwachen fruehen Wertkopf; Endzustand ist Knopf 0, weil der Wertkopf die Form selbst lernt (lambda
je Runde par.4e, Generationen). Bis dahin stellt ein Black-Box-Verfahren (SPSA bzw. CLOP,
`RESEARCH_heuristic_methodology_external_2026-08-25.md`) wenige Zahlen je (Netz, Sims) direkt auf
Siege ein, Margin als Stichentscheid. Kandidaten: `envelope_search_c`, eine Staerke fuer Runde 1-2,
Strafleisten-Gewicht. Kosten (HERLEITUNG): bei rund 8,5 s je Partie und 10 Threads rund 420 Partien
je Stunde; Black-Box-Verfahren brauchen bei engen Gegnern Partien bis in die Zehntausende, also
Tage fuer 3-5 Zahlen. Deshalb vorher par.4h. Reihenfolge: nach Ast H (zeigt erst, ob die Knoepfe
fuer g1 etwas bewegen). Wird ein Knopf Generation fuer Generation gegen 0 getrieben, ist das
zugleich der Beleg fuer den Endzustand.

## Offener Punkt M4: Blattwert P(Sieg) gegen E[u] (geparkt 2026-12-08, NICHT registriert)

Geparkt am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b, Liste "Ohne eigene Nummer, aber Arbeit in g2"
(Nutzer: *"schau ob du offene themen in andere passende preregs parken kannst. wenn nicht erstell preregs."*). Der
Punkt ist ein Suchknopf am Blattwert ohne Training und gehoert damit zur Frage dieser Datei. Woertlich verschoben:

- M4: Blattwert P(Sieg) gegen E[u], eine Arena, kein Training (Stammdatei par.6c).

Herkunft und Entscheid zum Zeitpunkt stehen in der Stammdatei par.6c ("Bewusst NICHT vor dem Self-Play": M4 als
Vergleichsarm, Wertziel par.4j; Nutzer 2026-12-02: *"M4 nach dem Start"*). Keine Kennung, keine Leseregel, kein Lauf;
beides wird vor einem Lauf hier registriert.

**NACHTRAG 2026-12-25: M4 IST GEMESSEN**, als Faktor A von Plan S der dritten Generation (`PREREG_entity_g3_experiment_plan.md` par.12):
Sieganteil P(Sieg) minus E[u] -0,0175 (SE 0,0117, z -1,50), kein Effekt nachgewiesen; E[u] bleibt. Der Punkt ist erledigt, dieser Abschnitt
war nur nicht nachgezogen.

## par.10 Ergebnis

### par.10.18 Ast R: Sims je Runde 50/150/700/700 (2026-12-01, Koordinator)

Bau: Commit `6bfe3d3c` (Spec-Feld `round_net_sims`, laut Commit ohne Feld bitgleich, Fixture und
Anker beide Modi gruen; Agentenangabe, der Agent brach danach am Nutzungslimit ab, die Auswertung
unten ist vom Koordinator). Spec `models/v35-b16_brierbest_round_sims_r1.spec.json`. Ein direkter
Beleg, dass Seite A je Runde die gesetzten Sims sucht, fehlt; indirekt: die Arena kostete 10,77 s
je Partie gegen 8,45 s bei g1+AB gegen g1 (par.10.17), die Spec wirkt also.

**Arena g1 R1-Profil gegen g1 gleichmaessig @400:** Tessa-Spec sonst beidseits, eigene Inferenz,
Blockgroesse 5, Seed 20261721, `evaluations/artifacts/paired_g1k_round_sims_r1_vs_uniform_s20261721.json`:
**76:84** (80 Paare, SPRT H0, LLR -3,22), McNemar p = 0,64; Punkte 44,01 gegen 46,99, **Margin
-2,98 je Partie** (Block-SE 1,46, 16 Bloecke, z rund -2,0); Strafpunkte 9,07 gegen 9,74; volle
Spalten 0,69 gegen 0,86, Spalten >= 4 2,15 gegen 2,33, lange Reihen 3,21 gegen 3,34, Huelle H 0,505
gegen 0,531 (`arena_columns_paired_g1k_round_sims_r1_vs_uniform_s20261721.json`, Spezialfelder mit
der korrigierten Sonde). Gepaart je Partie (`plate_points_from_arena.py`, KI ueber Paare):
Platzierungspunkte -2,83 [-4,93; -0,73], Spezialbonus -0,91 [-1,64; -0,18], Plattenpunkte -0,58
[-1,77; +0,60], darunter Eckplatten -2,28 [-3,73; -0,82] und Aeussere Felder -0,58 [-1,12; -0,05].
Laufzeit 1.723,6 s, 10 Threads.

**Verdikt: Arm R1 verliert.** Kein Siegunterschied nachweisbar, aber rund 3 Punkte je Partie
weniger, vor allem bei den Platzierungspunkten und der Struktur (Ecken, Spalten). HERLEITUNG: die
flache Suche in Runde 1-2 kostet die fruehe Brettstruktur (Plattenwahl, Platzierung), die spaeter
nicht mehr aufzuholen ist; die Tiefe in Runde 3-4 gleicht das nicht aus. Damit entfaellt die
Koppelung in par.4f (Ast H laeuft mit gleichmaessig @400). Ein mittleres Profil wurde nicht gemessen.

### par.10.20 Arm R2: Sims je Knotenart (2026-12-01, Agent)

Bau: Commit `4bcb8e4a`. Spec-Feld je Seite `node_kind_net_sims` (Schluessel `main`, `rotation`,
`moon_order`, `stack_sub`, `slot_only`), wirksam im Drafting der Runden 1-4 ueber
`net_mcts.rs` `round_adjusted_base_sims` (also an denselben Einstiegen wie `round_net_sims`: Arena
und Referee, Self-Play, DAgger-Lehrer, Hybrid-Diagnose); Startsetzung = `main`, Runde 5 unveraendert.
Eine Spec mit `node_kind_net_sims` UND `round_net_sims` wird abgelehnt. Zuordnung in EINER Funktion
`net_mcts.rs` `node_kind_of` (Test je Knotenart; gemischte Listen wie {Stapel-Blick, Stapelslot}
bei Tor aus sind Hauptentscheid). Ohne Feld bitgleich: Lib-Suite 920 Tests gruen, Paritaets-Fixture
gruen ohne Neuerzeugung, Anker `hv4_anchor` Drift und Konservierung gruen.

**Abgleich der Zuordnung mit der Zaehlung in par.4d** (dieselben Regeln in Python auf
`valid_actions`; 20 Dateien `data/selfplay_g1k-dagger-tessa400_*` in sortierter Reihenfolge, 200
Partien; Grundmenge Records mit `label_source` teacher und mehr als einer legalen Aktion; Einheit
Entscheide je Partie und Seite): Hauptentscheid 9,63 / 9,75 / 9,73 / 9,69 (Tabelle 9,63 / 9,76 /
9,73 / 9,68), Rotation 2,00 je Runde (gleich), Mondreihenfolge 2,18 / 2,27 / 2,30 / 2,31 (gleich),
Stapel-Teilknoten 1,44 / 1,81 / 1,62 / 0,10 (Tabelle 1,43 / 1,81 / 1,61 / 0,10), nur Slotwahl 0 / 0 /
0 / 0,02. Abweichungen hoechstens 0,01, Rundung. **Befund dazu:** die 0,84 "nur Slotwahl" in R1
der Tabelle sind ausschliesslich Startsetzungs-Records (`is_start`); in der Engine laeuft die
Startsetzung ueber `search_start_placement` und bekommt `main` (565), nicht `slot_only` (400). Das
Budget der Vorhersage verschiebt sich dadurch um 0,84 x 165 = +139 Sims je Partie und Seite.

**Beleg, dass die Suche je Knotenart die gesetzten Sims faehrt:** thread-lokaler Zaehler der
Wurzel-Simulationen (`visit_candidate!` im Gumbel-Rumpf) und je Partie eine Logzeile `[node_sims]`
(Suchen, Budget, gelaufene Simulationen je Seite, Runde und Knotenart; nur, wenn eine Seite das Feld
setzt), Auswertung `tools/probes/node_sims_from_arena.py`, Artefakt
`evaluations/artifacts/node_sims_paired_g1k_node_sims_r2_vs_uniform_s20261731.json`. Grundmenge:
Arena-Suchen mit mehr als einer legalen Aktion (ohne Startsetzung), n = 230 Partien je Seite.
Gelaufene Simulationen / Budget = 1,0000 in JEDER Zelle beider Seiten; Seite A sucht Hauptentscheide
mit 565, Rotation 64, Mondreihenfolge 96, Stapel-Teilknoten 200, nur Slotwahl 400 (0,01 Suchen je
Partie), Runde 5 mit 400.

**Tatsaechliches Budget** (gelaufene Wurzel-Simulationen je Partie und Seite, Runde 1-4, ohne
Startsetzung): A 24.436, B 25.139, also **-2,8 Prozent** statt der vorhergesagten -0,1. Grund: die
Suchen-Zahl je Seite ist spielabhaengig; A trifft weniger Teilentscheide (Stapel-Teilknoten R1-4
5,22 gegen 6,28, Mondreihenfolge 8,91 gegen 9,48 je Partie), B rechnet jeden davon mit 400. Runde 5:
4.174 gegen 4.155. Mit der Startsetzung (+165 fuer A, sofern beide Seiten per Suche setzen) liegt A
bei rund -2,1 Prozent (HERLEITUNG). Innerhalb der 10-Prozent-Grenze aus par.4d.

**Arena g1 R2-Profil gegen g1 gleichmaessig @400:** beide `alphazero_entity-g1k_brierbest.onnx`,
Tessa-Spec sonst beidseits, eigene Inferenz, Blockgroesse 5, Seed 20261731,
`evaluations/artifacts/paired_g1k_node_sims_r2_vs_uniform_s20261731.json`: **114:116** (115 Paare,
SPRT H0, LLR -3,19), McNemar p = 1,00 (Sweeps 30:31, Splits 54). Punkte 44,73 gegen 44,39,
**Margin +0,34 je Partie** (Block-SE 1,44, 23 Bloecke a 10 Partien, z rund +0,2). Sechs Kennzahlen
(`arena_columns_paired_g1k_node_sims_r2_vs_uniform_s20261731.json`, `plate_points_from_arena.py`):
Reihen: lange Reihen 3,15 gegen 3,13; Spalten: volle 0,66 gegen 0,70, Spalten >= 4 2,23 gegen 2,22,
Huelle H 0,522 gegen 0,536; Strafleiste 10,33 gegen 10,56; Plattenpunkte gepaart +0,22 [-0,81;
+1,25], kein Kriterium mit KI ohne 0 (Eckplatten -0,43 [-1,48; +0,62], Vertikale Reihen -0,90
[-2,23; +0,44], Mehrfarbige Felder +1,24 [-0,28; +2,75], Spezialfelder +0,55 [-0,50; +1,61]);
Platzierungspunkte -0,70 [-2,28; +0,87]. Die Reihen-Zielverteilung (Fuellstaende je Musterreihe) ist
nicht erhoben, nur die langen Reihen. Laufzeit 2.396,4 s, 10 Threads, 10,42 s je Partie (R1: 10,77).

**Gegenueberstellung zu R1 (par.10.18):** R1 verlor rund 3 Punkte je Partie (Margin -2,98, Block-SE
1,46; Eckplatten -2,28, Platzierung -2,83), R2 verliert nichts (Margin +0,34, Block-SE 1,44; Ecken
und Platzierung ohne Befund). Die Umverteilung von den Teilknoten auf den Hauptentscheid (+41
Prozent Sims dort) bringt aber auch keinen messbaren Gewinn.

**Verdikt: Arm R2 ist neutral.** Kein Sieg- und kein Punkteunterschied nachweisbar (114:116, Margin
+0,34 +- 1,44); die Suche faehrt nachweislich die gesetzten Sims je Knotenart. HERLEITUNG: der
Schaden von R1 kam aus der flachen Suche der Hauptentscheide in R1-R2, nicht aus den Teilknoten;
Rotation mit 64 und Mondreihenfolge mit 96 Sims kosten nichts, mehr Tiefe am Hauptentscheid traegt
bei g1 aber nicht. Ein billigeres Profil (Teilknoten kuerzen, Hauptentscheid bei 400) waere damit
eine Kostenfrage, keine Staerkefrage; nicht gemessen.

## Nachtrag 2026-12-17 (Audit Prereg gegen Code)

Die in par.4d genannten Dateien `models/entity_line_tiling_s0.spec.json` und `models/v35-b16_brierbest_node_sims_r2.spec.json` sind mit Commit `af367a0d` entfernt. Die Spec-Rolle der Linie tragen `models/g3-b06sN`, `g3-b18sN`, `g3-b20sN` (alle mit `node_kind_net_sims` main 565, rotation 64, moon_order 96, stack_sub 200, slot_only 400, `tiling_value_select` 1, `floor_shaping_w` 0.0).
