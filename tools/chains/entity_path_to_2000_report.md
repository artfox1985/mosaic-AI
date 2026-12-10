# Weg der Entity-Linie zu Elo 2000+: Bestandsaufnahme der Zweitmaschine (2026-12-09)

Auftrag (Nutzer, Chat auf der Zweitmaschine): *"was ist zu tun um unsere suche/entity netz auf ein elo ranking von
2000+ zu bringen"*, danach Durchsicht aller Entity-Preregs. Reine Lese- und Analysearbeit: kein Lauf, kein Build;
neu sind nur dieser Bericht und die Sonde `tools/probes/arena_seed_variance.py`. Nichts hiervon ist registriert;
alles ist Vorschlag fuer die Hauptmaschine.

**Auftraege fuer die Hauptmaschine (Kurzliste, Details in den genannten Abschnitten):**
1. Sonde `tools/probes/arena_seed_variance.py` mit allen dort liegenden Arenen laufen lassen (Abschnitt 5b; hier
   nur k = 10 Arenen). Vorher pruefen, ob die Gruppierung nach Dateiname `value_swap_*` und die Lambda-Ketten
   erfasst; reine Auswertung, keine Rechenlast.
2. Nach t15/t16: Tessa-Marke fuer den besten Stand (Abschnitt 2, 5 Nr. 1) und Lagebericht (Abschnitt 6) nach dem
   neuen Skill `/mosaic-generation-gap-report` (`.claude/skills/mosaic-generation-gap-report/SKILL.md`, Zeiger in
   CLAUDE.md).
3. Veraltete Stellen in STATUS und Prereg-Koepfen nachziehen (Abschnitt 7), danach
   `python tools/generate_prereg_index.py`.

## 1. Methode und Pruefstand

- Gelesen: `evaluations/STATUS.md`, alle 28 `evaluations/PREREG_entity_*.md` (fuenf Subagenten, Opus, Aufwand
  mittel, je ein Themenblock: Wertkopf/Blattwert, Wertziel/Architektur/Kapazitaet, Stammdatei/Suche,
  Generationsfenster/Daten, Tuerme), dazu `PREREG_capacity_sim_frontier.md` par.15 und
  `PREREG_geometric_envelope.md` par.8.5.
- **Geprueft in dieser Sitzung** (Fundstelle gelesen): alle Zahlen in Abschnitt 2 und 3 mit Fundstelle. Die
  Artefakte selbst sind NICHT nachgerechnet; die Zahlen sind an der Prereg-Stelle geprueft.
- **Nur Agenten-Befund** (nicht einzeln geprueft): die Widerspruchsliste in Abschnitt 6, ausser wo vermerkt.
- Rangfolge und Lesarten in Abschnitt 4 und 5 sind HERLEITUNG, keine Messung.

## 2. Stand

- **Champion Tessa (v35-b16): Elo 1660 [1607; 1713]**, Leitersegment 2, Anker `hv4_anchor`@150 = 1000
  (`evaluations/STATUS.md:615`). Die Anzeige in `server.py` rechnet auf derselben Skala (`server.py:143-145`).
  2000 heisst also rund +340 Leiter-Elo ueber Tessa (Herleitung: Erwartungswert rund 88 % gegen Tessa).
- Tempo der 2D-Linie (`archive/history.md`, `PREREG_v34_window.md:1`): v30 1436, v34 1595, v35 1660; letzter
  Sprung +65. Seit 2026-10-09 kein neuer Champion.
- **Referenz der Entity-Linie: g2-b28.** Gegen den Erzeuger g1-b58 gepoolt +4,33 Punkte je Partie
  [+3,20; +5,46], 80 Bloecke = 800 Partien, Siege 482:318 (`PREREG_entity_g2_window.md:517`).
- **g2-b28 ist nie gegen Tessa gelaufen.** Unter `evaluations/artifacts/` liegen nur
  `paired_g2-b01s2_*`, `paired_g2-b25s{1,2}_*`, `paired_g2-b26s{1,2}_*` gegen `tessa_live` (per `ls` geprueft).
  Letzte Marken (Margin aus Tessas Sicht, Punkte je Partie, alle per SPRT oder Deckel 50 Paare beendet):
  g2-b01 +3,20 [s1, 80 Partien] / +0,55 [s2, 100 Partien] (`PREREG_entity_g2_window.md` par.9);
  g2-b26 s1 +2,51 (SE 0,87, z +2,89, 80 Partien), s2 +3,34 (SE 2,66, 100 Partien)
  (`PREREG_entity_g2_value_head_retrain.md:177`).
  Lesart (Herleitung): die Linie liegt grob 1 bis 3 Punkte je Partie hinter Tessa; wo g2-b28 steht, ist offen.

## 3. Was im Spiel nachweislich traegt (Einheit Punkte je Partie, Bloecke a 5 Paare)

| Befund | Zahl | Fundstelle | Vorbehalt |
| --- | --- | --- | --- |
| Spaeter Wertstand schadet (W1, Epoche 8 gegen 1) | -16,71, z -29,3, 80 Bloecke | `PREREG_entity_value_metric_validation.md` par.8.3 | Tuerme-Stand |
| Spaete Policy + frueher Wert (g2-b30) gegen g2-b28 | +1,31, z +2,25, 80 Bloecke | `PREREG_entity_g2_actor_critic.md` par.1 | zwei Netze, doppelte Inferenz ueber tract, Seeds ungleich |
| A1-Rundenbloecke (t5) | +1,52, z +2,28, 80 Bloecke | `PREREG_entity_round_result_heads.md` par.9.1 | gemessen an den Tuermen, nicht am gemeinsamen Netz |
| Stauchung des Blattwerts (w7) | +3,42, z +4,29, 80 Bloecke | `PREREG_entity_value_metric_validation.md` par.8.6 | nur am ueberangepassten Stand Epoche 8 |
| Huelle als Kruecke (ohne Huelle) | -8,57 [-12,77; -4,37], 13 Bloecke | `PREREG_entity_search_knobs.md` par.4f | gemessen mit dem g1-Erzeuger lam03a1-s2, nicht an g2-b28 |

**Nicht getragen** (Arena ohne Signal oder negativ): lambda-Punkte (`PREREG_entity_g2_lambda_sweep.md` par.4),
alle Tuerme-Arme (`PREREG_entity_shared_base_towers.md` par.14), Hilfskoepfe, Eingangspaket, Chip-Gedaechtnis
g2-b14 (-2,07, z -2,63), Wertkopf-Neutraining g2-b10/b26, Block-Derivat g2-b72 (-1,69, z -2,41), Sims-Umverteilung,
S0, K6 (Korrektheit, kein Gewinn). Brier-Abstaende um 0,001 sind arena-blind, auch im Vorzeichen
(`PREREG_entity_value_metric_validation.md` par.8.4).

## 4. Was die Preregs gemeinsam ueber die Ursache sagen

- **Der Wertkopf lernt Partien auswendig:** lambda 1,0, Epoche 8 gegen 1: Train-Brier -0,0567, Val-Brier +0,0319 /
  +0,0277 (`PREREG_entity_g2_lambda_sweep.md:274`). Verfall in R2 bis R4, nicht in R5
  (`PREREG_entity_brier_minimum_teacher.md` par.4).
- **Die Policy ist datenhungrig und nicht satt:** letzte Verdopplung pdose600 -> pdose2000 +0,0353 / +0,0336
  Kreuzentropie, so viel wie die erste (`PREREG_entity_g2_dose_curve.md:134`). Mehr Partien helfen, mehr
  Durchlaeufe auf denselben Daten nicht (Gegenprobe, ebd. par.7b).
- Folge: die Policy will Epoche 7, der Wert Epoche 1-2; ein geteiltes Netz bekommt nicht beides (daher g2-b30).
- Breite, Lernrate, weiches Ziel, R1/R2-Abtastung, fruehere Basis-Epoche bremsen den Verfall teils, heben das
  Niveau nicht (`PREREG_entity_shared_base_towers.md` par.13/14).

## 5. Vorgeschlagene Rangfolge (HERLEITUNG)

1. **g2-b28 (oder g2-b30) gegen Tessa messen.** Billig, schliesst die groesste Wissensluecke ("wie weit ist
   eingeholt noch weg?").
2. **Datenmenge ueber die Generationsschleife.** Einziger Hebel, der beide Koepfe zugleich trifft (Policy
   ungesaettigt, Wert lernt auswendig, weil zu wenige unabhaengige Partien). Registriert ist g3-b02 mit 52.000
   Partien gegen g3-b01 mit 26.000 (`PREREG_entity_g3_window.md` par.4); hier als wichtigster Arm vorgeschlagen.
3. **Epochen je Kopf trennen:** g2-b30 traegt, braucht einen nativen Pfad statt doppelter tract-Inferenz; das
   Brier-Minimum-Lehrerprogramm versucht dasselbe in einem Netz. Laut Nutzer laufen am 2026-12-09 dessen
   Arenen t15 (g2-b84) und t16 (g2-b85) gegen g2-b28 (`PREREG_entity_brier_minimum_teacher.md` par.3); Leseregel
   GEWINN bei z >= 2, Obermarke zum Einordnen g2-b30 gegen g2-b28 (z +2,25; ebd. Z. 61-64). Traegt der Lehrer, entfaellt der native Pfad fuer g2-b30; erst danach
   entscheiden.
4. **Blattwert:** Stauchung/Versatz an g2-b28 im Spiel messen (bisher nur am ueberangepassten Stand), dann Ast H
   (Abschnitt 5a).
5. **Suchaeste danach** (W, S, Tree Reuse, Netz-Tiling, SR5): kein Text belegt einen grossen Hebel; fuer W
   erwartet die Prereg selbst H0 oder ein Minus (`PREREG_entity_search_knobs.md` par.4b), @800 gegen @400 bringt
   kaum Information (`PREREG_entity_g2_generation_sims.md` par.4d).

### 5a. Ast H konkret (Vorschlag, nicht registriert)

- **Befund:** die Erzeuger-Spec `models/g1-b58.spec.json` traegt das Huellenprofil 1,0 / 0,92 / 0,67 / 0,33 / 0,
  also die Kurve von `v23-b01` (`engine/src/envelope.rs:31-39`). `PREREG_geometric_envelope.md` par.8.5 verlangt:
  *"das Profil wird JE TRAEGER aus dieser Messung neu berechnet"*. In keiner der 28 Entity-Preregs steht
  `envelope_profile`, "Huellenprofil" oder "Profil je Traeger" (grep; enge Suchbegriffe, also Hinweis, kein
  Beweis). Das Artefakt `value_head_reliability_by_round.json` liegt nicht unter `evaluations/artifacts/`.
  Ebenfalls ungeprueft: ob die Huelle mit dem Rest-Kopf doppelt zaehlt (`PREREG_entity_value_target.md:1297-1298`).
- **Stufe 1:** Rangkorrelation Wertkopf gegen Endmarge je Runde an g2-b28, daraus `w_e` (laut Prereg unter einer
  Minute; Werkzeug ggf. nachbauen).
- **Stufe 2:** Huellen-Arena an g2-b28 wiederholen wie par.4f (gemessen 511-551 s je Seed), bei neuem Profil drei
  Seiten: altes Profil, neues Profil, ohne Huelle.
- **Stufe 3:** Abbau ueber Generationen statt hartem Abschalten (C der Erzeugung z.B. 1,0 -> 0,5 -> 0), je
  Generation der Arm "ohne Huelle" als Fortschrittsmass. Schrumpft die Luecke ueber zwei Generationen nicht, lernt
  das Netz den Spaltenwert aus der Endmarge nicht, und es braucht ein direkteres Ziel (Kandidat, ungeprueft:
  Hilfskopf auf Spaltenvollendung, `PREREG_entity_aux_heads.md` par.7).

### 5b. Speed: Durchlaufzeit von Self-Play, Aesten und Generationswechsel (Vorschlag, nicht registriert)

Nutzer: Speed meint hier die Durchlaufzeit, nicht die Analyse. Die Policy ist nicht satt (Abschnitt 4), mehr
Partien je Woche sind also Spielstaerke.

**Wo die Zeit hingeht (gemessen):**
- Arena: Inferenz-Anteil 0,88 (n = 20 Partien, 981.357 Netzaufrufe, Einheit Inferenz-Zeit je Prozess-CPU-Zeit);
  fuenf gleichzeitige Partien 761 us je Zeile gegen 316 us im Einzelfaden mit Batch 2, also gegenseitige Bremsung
  rund Faktor 2,4. Seeds verteilen, `--parallel-blocks` und Buendeln sind geprueft und verworfen; offen ist nur die
  Ursachensuche (`PREREG_arena_concurrent_board_calls.md` par.1, par.7).
- Arena je Arm, nativ, exklusiv: 3.162-3.206 s je Seed (400 Partien), ganze Kette 3.863-3.948 s
  (`docs/measured_runtimes.md:101`); je Arm mit zwei Seeds rund 2,2 h.
- Zwei Netze je Blatt (g2-b30) ueber tract: 23,8-26 s je Partie gegen rund 8 s Einzelnetz nativ
  (`docs/measured_runtimes.md:101-103`).
- Self-Play g1 nativ @400: 3,31 s je Partie, Tessa tract 4,27 s (`docs/measured_runtimes.md:95`). Hochrechnung
  (Herleitung): 26.000 Partien rund 24 h auf einer Maschine mit 10 Threads. Inferenz-Anteil im Self-Play nicht
  gemessen.

**Hebel (Herleitung):**
1. **Gegenseitige Bremsung der Inferenz.** Bereits ausfuehrlich bearbeitet (Nutzer: *"da hat es schon viele
   bemuehungen gegeben"*): `PREREG_arena_concurrent_board_calls.md` (OFFEN) misst gleichzeitige Brett-Aufrufe,
   getrennte Prozesse und zwei Bloecke gleichzeitig, alle 1,16- bis 1,50-mal langsamer als nacheinander, Nebenlast
   als Ursache ausgeraeumt, Kernzahl allein erklaert es nicht (par.2, par.6); Buendeln geschlossen (par.7). Die
   Ursachensuche ist fuer g3 oder spaeter registriert (par.1). Nutzer: wird vom Koordinator eingetaktet. Fuer das
   Self-Play ist der Anteil schon gemessen (`PREREG_entity_search_generations.md` par.10.12, 2026-11-30, je 150
   Partien @400, 10 Threads, Klasse policy-s400 mit Tessa-Spec, Netz g1k): Netz 64,4 % nativ / 80,2 % tract,
   Tiling-Loeser 17,1 % / 9,3 %; nativ 323 us je Aufruf unter Last gegen 215 us einthreadig (Batch 1). Die
   Bremsung ist im Self-Play also kleiner als in der Arena (Faktor rund 1,5 gegen 2,4; Herleitung, verschiedene
   Bauformen und Netze). Die Beschleunigungsliste par.10.13 (groessere Chunks, Loeser-Cache, Buendeln ueber
   Partien, SMT) stand am 2026-11-30 auf offen; den heutigen Stand je Zeile nicht geprueft (die g2-Erzeugung lief
   mit chunk 50, STATUS 1).
2. **Aeste als teilfaktoriellen Versuch planen** statt einfaktorieller Arme plus Paket-Arm (g3 par.3/5): jeder
   Haupteffekt wird aus allen Laeufen geschaetzt, also ueber mehr Partien UND mehr Trainings-Seeds.
   **Budget (Nutzer 2026-12-10): hoechstens 16 Laeufe je Generation, Mindestaufloesung IV, bis zu 8 Faktoren**;
   bei weniger Faktoren wird reduziert. Vor der Generation wird nur die HOECHSTZAHL der Faktoren festgelegt; sie
   bestimmt die Laufzahl (Standard-Versuchsplanung, kleinster Plan mit mindestens Aufloesung IV):

   | Faktoren | Laeufe | Plan | Aufloesung |
   | --- | --- | --- | --- |
   | 1-3 | 2 / 4 / 8 | vollstaendig | alle Wechselwirkungen schaetzbar |
   | 4 | 8 | 2^(4-1) | IV: Haupteffekte frei, Zweifach-Wechselwirkungen paarweise vermengt |
   | 5 | 16 | 2^(5-1) | V: auch Zweifach-Wechselwirkungen frei |
   | 6-8 | 16 | 2^(6-2) / 2^(7-3) / 2^(8-4) | IV |

   - Genauigkeit eines Haupteffekts: halbe gegen halbe Laufzahl (8 gegen 8 bei 16 Laeufen, 4 gegen 4 bei 8).
   - Aufloesung III (5 bis 7 Faktoren in 8 Laeufen) ist damit ausgeschlossen; ein Foldover ist im Regelfall
     nicht noetig. Wird ein Plan doch in zwei Bloecken gefahren: beide gegen dieselbe Referenz, dasselbe Wheel
     (sonst Anker-Invarianz), dieselben Arena-Seeds, Block als eigener Faktor.
   - Die Faktoren muessen VOR dem Start feststehen. Fuer g3 stehen sie schon (Aeste W, N, U, Versatz,
     Skalierung, g3 par.3/5/8/10); der Plan ersetzt nur die Zuordnung "ein Arm je Ast plus Paket-Arm". Eine
     spaete Idee kommt nicht in einen laufenden Plan, sondern in die naechste Generation.
   - Suchknoepfe (W, U, Huelle, Stauchung) brauchen kein Training und lassen sich jederzeit als eigener Plan auf
     einem fertigen Netz fahren; Trainingshebel muessen vor der Erzeugung bzw. dem Training feststehen.
3. **Offline nur als grober Filter:** Brier-Abstaende um 0,001 sind arena-blind, erst ab rund 0,006 tragfaehig
   (`PREREG_entity_value_metric_validation.md` par.8.4); nur klare Verlierer aussortieren.
4. **Nativer Pfad fuer zwei Netze je Blatt**, falls t15/t16 den Lehrer nicht tragen (Kosten je Partie grob
   gedrittelt, wenn so schnell wie das Einzelnetz; Annahme).
5. **Generationswechsel ueberlappen:** Nebenlast verfaelscht Entity-Arenen nicht mehr (CLAUDE.md, Stand
   2026-12-05). Aufraeumen, Snapshot, STATUS, Netz-Audit und Vorab-Messungen aus `/mosaic-generation-turnover`
   neben den letzten Arenen; reine Suchaeste auf dem fertigen Netz, waehrend das naechste Self-Play erzeugt. Nicht
   ueberlappen darf die Erzeugerwahl.
6. **Zweitmaschine mit festem Plan je Generation**, damit zwischen Auftraegen keine Wartezeit entsteht.

**Verworfen: Abbruch bei Aussichtslosigkeit.** Um +1 Punkt bei wahrem Effekt 0 auszuschliessen, muss die SE unter
0,51 liegen; bei Block-SE 0,58-0,67 nach 80 Bloecken (`PREREG_entity_g2_window.md:517`,
`PREREG_entity_round_result_heads.md:192`) greift die Schranke vor dem regulaeren Ende nie, nur bei groben
Verlierern, die der SPRT ohnehin beendet. Die Glueckskorrektur spart keine Varianz (Verhaeltnis 1,011 / 1,179,
`PREREG_entity_measurement_methods.md:90-91`).

**Gemessen 2026-12-09: Streuung zwischen Trainings-Seeds gegen Spielrauschen.** Grundmenge: alle hier liegenden
Arenen fester Laenge mit beiden Seeds, k = 10 (g2-b01 gegen g2-b28, g2-b29 gegen g2-b14, t6, t7, t9 bis t13, t17;
je 40 Bloecke a 5 Paare je Seed), Einheit Margin je Partie B minus A. W1-W4, w5-w8, t1-t5, Lambda-Sweep und g2-b30
liegen auf dieser Maschine nicht und fehlen. Gegenprobe: t11 gepoolt -0,51 und t12 -1,05 stimmen mit STATUS 0
ueberein.
- Seed-Differenz je Arena gegen ihre SE: Summe z^2 = 15,1 bei df 10 (p rund 0,13), 2 von 10 mit |z| > 1,96 (t9
  -3,25, t17 -2,42). Eine Seed-Streuung ist damit NICHT nachgewiesen.
- Momentenschaetzung tau = 0,58 Punkte je Partie (unsicher, k = 10); Block-SD 5,72.
- Folge fuer heutige Arenen (2 Seeds x 40 Bloecke): gepoolte SE 0,76, davon rund 30 % Seed-Anteil; 4 Seeds x 20
  Bloecke 0,70. Das Spielrauschen dominiert; W4 (Seeds -5,40 / +0,48) war ein Ausreisser ausserhalb dieser Menge.
- Folge fuer kleine Effekte (Herleitung aus tau): mit 2 Seeds kann die SE nie unter 0,41 fallen. Fuer SE 0,5, also
  einen 1-Punkt-Effekt bei z 2, braeuchte es mit 2 Seeds rund 410 Bloecke gepoolt, mit 4 Seeds rund 200, mit 8
  rund 160. Fuer Effekte um 1 Punkt lohnen mehr Seeds; fuer die heutigen Arena-Laengen nicht.
- Sonde `tools/probes/arena_seed_variance.py` (Aufruf `python -X utf8 tools/probes/arena_seed_variance.py
  evaluations/artifacts`; Gruppierung nach Dateiname, Block-Margin wie `tools/probes/towers_arena_block_summary.py`,
  nur Arenen mit mindestens 200 Paaren je Seed). Auf der Hauptmaschine mit allen Arenen wiederholen; die
  Gruppierung nach Dateiname ist fuer `value_swap_*` und die Lambda-Ketten ungeprueft.

## 6. Im Chat geklaert (Nutzer-Entscheide dieser Sitzung)

- **Festes Versuchsbudget je Generation (Nutzer-Entscheid, noch nicht registriert):** hoechstens 16 Laeufe als
  teilfaktorieller Plan, Mindestaufloesung IV, bis zu 8 Faktoren, bei weniger Faktoren reduziert; vorher nur die
  Hoechstzahl der Faktoren festlegen (Abschnitt 5b Nr. 2). Nutzer: *"das schaut recht vernuenftig aus und es
  ufert dann nicht so aus wie in g2"* (g2 vergab Kennungen bis g2-b87), am 2026-12-10 von 8 auf 16 Laeufe erhoeht. Gehoert in die g3-Prereg, bevor
  die Aeste dort als Einzelarme starten.

- **2000 ist eine feste Marke** (Leiter-Elo, Segment 2), keine Richtungsangabe. Der Lagebericht nach Abschnitt 5
  (Abstand, Zerlegung, Hebel, Prognose, Versuchsplan) folgt erst nach dem Ergebnis von t15/t16.

- **Netzgroesse ist kein Hebel** (Nutzer: *"wir haben genug kapazitaet und auslastung"*). Stuetze:
  `PREREG_entity_capacity_probe.md` par.1 (Rumpf und Fusion ohne tote Einheiten, `n_pc_99_frac` Fusion
  0,91-0,94; Parameter g2-b25 2.255.696, davon Attention-Rumpf 1,9 %) und `PREREG_capacity_sim_frontier.md`
  par.15 (Nutzer-These 2026-09-02: das Problem sitzt im Wertkopf). Grenze laut Sonde selbst: sie prueft
  ungenutzte Kapazitaet, nicht die Staerke eines groesseren Netzes.
- **Messleiter ueber ~1700 ist keine eigene Aufgabe:** jede Promotion bringt Kanten gegen Champion, Alt-Champion
  und Heuristik mit. Die Anker-Kante ist gesaettigt (v34 45:5, v35 46:4, je n = 50, `evaluations/elo_history.csv`);
  die Zahl oben kommt dann aus der Kette, das KI waechst mit ihrer Laenge (Herleitung).

## 7. Veraltete Stellen (Agenten-Befund; nachziehen auf der Hauptmaschine)

- STATUS 1a ("Fortschrittsmarke"): "naechste Marke mit g2", obwohl g2-Marken vorliegen.
- STATUS 3: `entity_search_knobs` "(Ast W, S, H ungemessen)", Ast H ist gemessen (par.4f).
- STATUS 1a ("Chip-Gedaechtnis"): "ab g2-Training", waehrend g2-b14 verliert und der Ast nach g3 geht.
- STATUS 1a ("Tiling Runde 1-4"): "S1 parallel zum g2-Training", es gibt kein S1-Training, der Bau liegt im
  Worktree.
- Kopf `PREREG_entity_brier_minimum_teacher.md` ("Stufe 2 laeuft") und `PREREG_entity_leaf_value_calibration.md`
  ("Seed 2 LAEUFT") gegen STATUS 0: auf der Hauptmaschine laeuft nichts, g2-b82s1 nach Epoche 4 gestoppt.
- Kopf `PREREG_entity_round_result_heads.md`: "t11 bis t13 stehen aus", STATUS 0 nennt Zahlen fuer t11/t12
  (noch selbst nachzurechnen, STATUS 0 Aufgabe 3).
- Kopf `PREREG_entity_leaf_value_calibration.md`: "Ueberkonfidenz kostet im Spiel" ohne den Vermerk, dass w7/w8
  am ueberangepassten Tuerme-Stand gemessen sind.
- Kopf `PREREG_entity_net_tiling.md`: "S0 im Self-Play ungeprueft" und "Python-Teil offen", laut Stammdatei
  par.10.23 erledigt bzw. P2 im Worktree gebaut.
- Geprueft davon nur: das Fehlen einer g2-b28-Tessa-Marke (Abschnitt 2).

Nach jedem Kopf-Nachzug: `python tools/generate_prereg_index.py`.
