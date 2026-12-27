# Geltende Regeln (kompakt)

**Kanonischer Ort seit 2026-08-28** (aus STATUS.md entflochten, Nutzer-Hinweis:
STATUS ist kein Langzeitgedaechtnis); Herkunft der Inhalte: STATUS-Stand
2026-08-28. Wer aendert, aendert HIER -- STATUS.md verweist nur noch.

Langform samt Herleitung: `../archive/history.md`, Kapitel "Vollstaendiger
STATUS-Stand vom 2026-08-25", Abschnitt "GELTENDE REGELN".

**Aufteilung, damit keine dritte Kopie entsteht:** Regeln, die bereits in
`../CLAUDE.md` stehen, sind hier nur EINZEILER mit Verweis -- der Wortlaut
gilt dort. Vollstaendig steht hier, was es nur in STATUS gab. Die
Vorfalls-Herkunft steht in `pitfalls.md`.

## Messen und Auswerten

- **Score-Auswertungen IMMER auf Block-Ebene.** Paar-SEs werden sonst massiv
  unterschaetzt, und Extrembloecke erzeugen Artefakte.
- **Blockgroesse 5 in JEDER gepaarten Arena** (Nutzer, 2026-08-29 und erneut
  2026-09-01). Der Seed faellt je Block, alle Paare eines Blocks teilen die
  Spiel-Population; 5 gibt bei 80 Partien 16 gleiche Bloecke statt 25/25/25/5.
  Seit 2026-09-01 ist 5 der Default in `paired_gating.py`,
  `paired_arena_env_ab.py` und `hybrid_paired_arena.py`; eine andere Blockgroesse wird EXPLIZIT
  gesetzt und in der Prereg genannt. Vorfaelle in `pitfalls.md`.
- **Aufloesung schlaegt Sparsamkeit.** Bei n=400 streut dieselbe Konfiguration
  um 5,75 Prozentpunkte; der Seed bewegt die Metrik 4- bis 6-mal staerker als
  jeder Knopf. Keine Spar-Schwelle auf ein blindes Mass bauen.
- **Value-Aenderungen brauchen Arena-Gating** -- es gibt keinen validierten
  Offline-Praediktor.
- **Sechs Standard-Kennzahlen in JEDEM Messbericht**: Reihen-, Spalten- und
  Strafleistenauslastung, Punkte je Wertungsplatte, eigene Punkte, Margin.
  Wortlaut und Werkzeugliste: `CLAUDE.md`, Abschnitt "Standard-Kennzahlen
  jedes Messberichts".
- **Arenen JE RUNDE R1-R5 lesen, nicht nur als Partie-Mittel** (Nutzer
  2026-12-04: *"wir sollten viel mehr auf die runden schauen als alles zu
  mitteln und uns dann zu wundern"*). Bei jedem Arena-Bericht
  `tools/probes/arena_round_breakdown.py <paired_*.json> --out ...` mitlaufen
  lassen (Log-Parser, braucht `--log-games`) und die Rundentabelle (Margin
  kumuliert, Rundensaldo, Posten) VOR dem Partie-Mittel zeigen. Ergaenzt die
  sechs Kennzahlen, ersetzt sie nicht. Auch Offline-Auswertungen (Kopf, Policy)
  je Runde statt nur gesamt.
- **Laufzeit ins Artefakt**, nicht nur nach STATUS: `laufzeit`-Block mit
  `wanduhr_s`, `cpu_s`, `threads`, `s_je_partie`. Siehe `CLAUDE.md`,
  Abschnitt "Laufzeiten messen, nicht schaetzen"; Planungsgroessen in
  `measured_runtimes.md`.
- **Lange Laeufe nie in eine Pipe**, keine eigene Umleitung; Fortschritt mit
  `flush` sichtbar machen. Siehe `CLAUDE.md`, Abschnitt "Lange Laeufe NIE in
  eine Pipe".
- **Messungen laufen exklusiv**, ein Build ist Nebenlast. Siehe `CLAUDE.md`,
  gleichnamiger Abschnitt; Vorfall in `pitfalls.md`.
- **Vor der Auswertung das eigene Lauf-Manifest gegen das Referenz-Manifest
  halten** (`cli_args`). Ein fehlendes Flag meldet sich nicht, es ist ein
  Default. Vorfall in `pitfalls.md`.
- **Anker-Messungen laufen ueber `tools/anchor_arena.py`**, nicht ueber die
  In-Process-Heuristik. Seit B4b (`round5_anchor.rs` entfernt) bewegt eine
  Aenderung an `round5.rs` auch den Heuristik-Pfad; der Schutz liegt jetzt im
  Artefakt `models/frozen_heuristics/hv1_anchor_seg2` (bis zur Neuverankerung am
  2026-09-12 war es `hv1_anchor`, seit 2026-09-13 geloescht). Herleitung: STATUS,
  Abschnitt "NAECHSTE SCHRITTE / B".

- **FOKUS-REGEL: gemessen wird auf k1** (vertikale Reihen, 7 Punkte je Spalte).
  Andere Kriterien nur, wenn ein Zuschnitt sie ausdruecklich braucht -- dann
  mit Begruendung. Nutzer-Entscheid 2026-08-18.
- **Prozessweite Knoepfe: KEIN Spiegelmatch.** Wer einen prozessglobalen Knopf
  misst, faehrt je Arm einen EIGENEN Prozess. Ein Spiegelmatch im selben
  Prozess gibt beiden Seiten dieselbe Knopfstellung und misst nichts.
- **Knopf-A/B nur, wenn das Netz gelernt haben KANN, worauf der Knopf wirkt**
  (Nutzer 2026-09-14, "henne ei problem"). Wirkt ein Knopf ueber die
  Netz-EINGABE und war er bei der Erzeugung des Trainingskorpus AUS, kennt das
  Netz die Groesse nicht; ein Nullbefund heisst dann "unbeantwortet", nicht
  "traegt nicht". Vorab in der Prereg so registrieren. NICHT betroffen: reine
  Suchknoepfe (Rundenschaetzer am Blattwert, Tiling im Blatt) und die ABLATION
  eines Knopfs, der bei der Erzeugung AN war (z. B. `moon_order_variants`,
  Spezialfeld-Ablation). Pruefzeile vor jedem Knopf-A/B: war der Knopf bei der
  Erzeugung des Trainingskorpus aktiv? Die Spec steht im Ketten-Skript der
  Generation. Beispiel: `PREREG_dome_return_order.md` par.10/par.11
  (`dome_return_order` Modus 1, v29-Korpus ohne gewaehlte Reihenfolge).
  Verwandt: `pitfalls.md`, "Ein neues Record-Feld muss VOR der Erzeugung im
  Wheel sein".
- **Trainings-A/B: nie mit der Auswahlmetrik richten.** `val_combined` ist
  zugleich das Kriterium, nach dem der beste Checkpoint gewaehlt wird; ein
  kleineres LR verzoegert das Early-Stopping und gibt dem Arm mehr Ziehungen
  auf demselben Val-Split (Minimum sinkt, ohne dass das Netz besser ist). Bei
  ungleichem Epochenbudget oder Stopp-Verhalten entscheidet eine
  Held-out-Metrik, die NICHT das Auswahlkriterium ist, vorab genannt (Herkunft:
  Seed-Sweep 2026-07-28, lr1e-5-Arm; Zahlen dazu ungeprueft, n nicht mehr
  nachvollziehbar, daher nicht uebernommen).
- **Aus "Eingriff X in Richtung Y verliert" folgt NICHT "Y ist falsch"** --
  nur, dass X in diesem Zustand verliert. Es fehlt die Kontrollgruppe: ein
  Agent, der Y KANN. (Herkunft: STATUS-Strukturbefunde, Stand 2026-08-30.)

### Fruehstopp oder feste Laenge in der Arena (Nutzer-Entscheid 2026-12-03)

**Leitwert: Fruehstopp (SPRT) nur, wenn aus der Arena nichts ausser Ja oder Nein gebraucht wird. Sobald irgendeine
Zahl daraus weiterverwendet wird, feste Laenge.**

Der SPRT ist auf eine Frage geeicht (Siegquote der entschiedenen Paare, 0,5 gegen 0,65) und haelt genau dann an,
wenn die bisherige Stichprobe in eine Richtung ausschlaegt. Margin, Siegquote und Kennzahlen, die man an diesem
Punkt abliest, sind in diese Richtung verzerrt, und die Blockzahl ist je Lauf eine andere.

| Fruehstopp erlaubt | Feste Laenge |
| --- | --- |
| Tor gegen den Erzeuger | Vergleich zweier Arme derselben Generation |
| Fortschrittsmarke gegen den alten Champion | Entscheidungsmetrik ist die Margin |
| Promotion | Ergebnis geht in eine Rechnung (Interaktion, Poolen ueber Seeds, gemeinsame Bloecke) |
| grobes Aussieben klar schwaecherer Kandidaten | die sechs Kennzahlen sollen mit Intervall gelesen werden |
| | erwarteter Effekt klein, oder "kein Unterschied" soll etwas heissen |

- **Standard innerhalb einer Generation: feste Laenge mit mitgeschriebenem SPRT.** `tools/paired_gating.py
  --fixed-length` spielt genau `--max-pairs` Paare und schreibt den SPRT nur mit (`sprt_first_crossing`,
  `sprt_decision_at_end`). Damit gibt es die Ja-Nein-Antwort am ersten Kreuzen UND eine unverzerrte Margin. Der
  Fruehstopp spart nur Zeit.
- **Tor und Fortschritt sind zwei Aussagen.** Das Tor ist gespiegelt (Referenz Seite A, der SPRT prueft "Referenz
  deutlich besser") und verlangt nur, dass der Kandidat NICHT SCHWAECHER ist; ein Netz ohne jeden Gewinn besteht es.
  Fortschritt ist eine eigene Aussage ueber die Margin bei fester Laenge: untere Grenze des 95-%-KI der gepoolten
  Margin (Block-Ebene, Kandidat minus Referenz) ueber 0. Eine Margin aus einem fruehgestoppten Tor belegt keinen
  Fortschritt, sie ist ein Hinweis.
- **Bestehen mehrere Arme das Tor,** entscheidet nicht das Tor zwischen ihnen, sondern der direkte Arm-Vergleich bei
  fester Laenge.
- Anlass (g2, `evaluations/PREREG_entity_g2_value_head_retrain.md` par.3 und `evaluations/PREREG_entity_g2_window.md` par.9): die Interaktion der 2x2-Diagnose auf einem
  fruehgestoppten Paar (+4,40, z +3,46) war nicht lesbar und wurde auf 200 Paare nachgespielt; die Tore von g2-b25
  endeten nach 80 und 200 Paaren und gingen mit 16 und 40 Bloecken in denselben Pool; g2-b25 bestand das Tor mit
  gepoolter Margin -0,02.

### Dritter Seed bei knappem Ergebnis (Nutzer-Entscheid 2026-12-23)

**Liegt ein Trainings-Arm nach zwei Seeds gepoolt bei 2 <= |z| < 3, heisst das Ergebnis "knapp". Ein dritter Trainings-Seed
laeuft NIE automatisch, nur nach Rueckfrage beim Nutzer** (praezisiert am selben Tag). Die Vorlage beantwortet drei Fragen:
1. Was bringt der Faktor (Punkte je Partie mit CI, Folge fuer die naechste Generation), wenn er echt ist?
2. Was kostet der Seed (Stunden GPU und CPU, aus gemessenen Laufzeiten)?
3. Was liesse sich mit derselben Rechenzeit Besseres machen? Massstab ist die naechste Generation: Generationen sind
   bisher der groesste Treiber (Nutzer 2026-12-23).

Ohne dritten Seed bleibt "knapp" stehen, und der Nutzer entscheidet ueber die Uebernahme. Mit ihm gilt gepoolt ueber drei
Seeds wieder |z| >= 2. Unter 2 bleibt es bei "kein Unterschied nachgewiesen", ab 3 gilt das Urteil sofort. Grund: Trainings-Seeds streuen, und genau die knappen Urteile kippen, wenn man
das mitrechnet. Die 3 ist gesetzt, nicht gemessen. Gilt nicht rueckwirkend, nicht fuer Arenen mit demselben Netz auf beiden
Seiten (Suchknoepfe) und nicht fuer Kontraste mit eigener bestaetigter Leseregel. Herleitung:
`evaluations/PREREG_arena_seed_variance.md` par.6.

### Auslastung: GPU und CPU duerfen parallel laufen (Nutzer-Entscheid 2026-08-31)

Nutzer: *"ich will eine auslastung von gpu und cpu und nicht alles seriell
fahren."* Das praezisiert die Exklusivitaets-Regel aus `CLAUDE.md`
("Messungen laufen EXKLUSIV"), es hebt sie nicht auf.

**Was parallel darf:** ein Training auf der GPU und EIN CPU-Auftrag daneben
(Arena, Sonde, Relabeling, Cache-Bau). Die Ressourcen sind verschieden, und
die Sorge der Ursprungsregel -- verstuemmelte Partien -- ist fuer unsere
Arenen gemessen ausgeraeumt: am 2026-08-29 war der lastgebremste Erstlauf
PARTIEGLEICH mit dem sauberen Neustart (nur die `game_id`-Zeitstempel
differierten). Last bremst, sie verfaelscht nicht, solange die Suche
sim-budgetiert und seed-getrieben ist -- und das ist sie ueberall im Baum
(es gibt kein Zeitbudget in der Suche).

**Nachgemessen 2026-12-05 auf der Entity-Linie:** dieselben 20 Partien einer
Paar-Arena (@400 ueber tract, 14 Threads) exklusiv und neben sechs
`cargo build --release` plus GPU-Training wiederholt, beide Male Feld fuer Feld
GLEICH mit dem Originallauf (`tools/probes/arena_load_bytecheck.py`;
`CLAUDE.md`, "Messungen laufen EXKLUSIV", Stand 2026-12-05). Builds, Tests und
Sonden duerfen seither neben einer Arena laufen; die Laufzeit gilt dann als
GEBREMST (23,8 gegen 31,4 s je Partie).

**Was weiter EXKLUSIV bleibt (wegen der LAUFZEIT, nicht wegen der Ergebnisse):**
zwei CPU-Messungen gegeneinander. Ein
Self-Play neben einer Arena, zwei Arenen nebeneinander, eine Sonde neben
einem Self-Play -- das teilt dieselbe Ressource und macht beide Laufzeiten
wertlos, ohne dass ein zweiter Kern frei wuerde.

**Thread-Budget (12 Kerne), GEMESSEN statt geschaetzt.** Ein Training zieht
rund **EINEN Kern**: `cpu_s / wanduhr_s` liegt ueber vier v22-Laeufe bei
0,92 bis 0,98 (b02 und b04 sind Cache-Treffer, also reines Training). Der
`DataLoader` wird ohne `num_workers` gebaut (train.py:1323), laeuft also im
Hauptprozess -- es gibt gar keine Worker-Prozesse. Die `threads`-Zahl im
Manifest ist `torch.get_num_threads()` (train.py:2268), eine KAPAZITAET, keine
Last; in `measured_runtimes.md` stand sie faelschlich als "6 (DataLoader)".

Der CPU-Auftrag daneben kann also **rund 10 Threads** bekommen -- das ist der
Default von `paired_gating.py`, es muss nichts heruntergesetzt werden. Einen
Kern fuer das Training, einen fuer das Betriebssystem.

**Pflicht dabei:** der `laufzeit`-Block eines unter Nebenlast gefahrenen
Laufs ist KEINE Planungsgroesse und wird im Artefakt als *unter Nebenlast*
markiert. Sonst wandern gebremste Zahlen in `measured_runtimes.md` und die
naechste Sitzung plant falsch. Die Gegenprobe bei Zweifeln ist billig: einen
Lauf auf der ruhigen Maschine wiederholen und auf Partiegleichheit pruefen.

## Training und Korpus

- **Fenster-Pinning: ZWEI Variablen**, nicht eine -- Trainings waehrend
  laufender Generierung immer pinnen (Split-Shift, Cache-Neubau,
  Kontamination).
- **Traeger-Status vor jeder Policy-Aussage pruefen.** Korpora sind per
  Default NICHT policy-traeger.
- **Backup- und Alt-Regel-Korpora kommen NIE wieder ins Training.**
- **Promotions-Checkliste: `promotion_checklist.md`.** Enthaelt u.a. 5b
  Anzeige-Kalibrierung (Platt-Refit je Champion, mit Verteilungs-Caveat) und
  5c sigma/Prior-Balance (wird nur notiert; die Schwelle 3 ist seit 2026-12-27
  gestrichen). **Nachschub bei Gating-Fehlschlag**: Langform im Archiv, hier
  nur der Merkposten, dass beides existiert und gilt.
- **Nie auf plattenblindes Normalspiel eichen.** Kalibrierung, Skalenkonstanten
  und Zielraten nicht gegen die Verteilung heutiger Netze, wenn genau deren
  Verhalten das Ziel ist (Nutzer 2026-08-17, wiederholt 2026-08-23/24).
  Trennlinie: **NIVEAUS aus Self-Play** (Abschlussraten, Vollendungsquoten,
  Grundraten, Zielprofile) sind als Referenz wertlos, wenn dem Erzeuger die
  gesuchte Faehigkeit fehlt; **DIFFERENZEN aus gepaarten A/B-Laeufen** bleiben
  gueltig, weil dasselbe Netz auf beiden Seiten steht. Bei jeder Zahl zuerst
  fragen, welche Rolle sie spielt, auch bei Nebensaetzen. Vor einer neuen
  Skalenkonstante nachsehen, wie die benachbarte kalibriert wurde (als Referenz
  gesetzt, nicht aus Spieldaten abgeleitet). Ist eine Groesse am Modell selbst
  messbar, wird sie gemessen, nicht aus Grundraten gefaltet. Fuer lange Reihen
  ist die analytische Versorgungsrechnung die einzige zulaessige Referenz,
  solange kein Agent existiert, der sie kann. Brauchbare
  Groessenordnungs-Referenz: Mensch-gegen-Netz-Partien in `static/log/game_*.log`
  (klein, einseitig, keine Verteilungsschaetzung). Verfrueht, nicht gestorben:
  sobald ein Champion die Wertungsplatten beruecksichtigt, wird die Kalibrierung
  auf Normalspiel wieder legitim; der Ausschlag der k1-Grundrate ist das Signal.
  Vorfaelle: Konjunktions-Kopf-Platt-Korrektur, Margen-Skala `std(D)`,
  Reihen-Durchsatztabelle in `domain_knowledge.md` §1 (gemessen auf einem Netz,
  das lange Reihen nicht vollendet).
- **Ein Wheel liegt IM Artefakt, das es ausfuehrt** (`frozen_heuristics/<name>/`
  oder `frozen_champions/<name>/`), kein Sammelordner. Nutzer-Entscheid
  2026-08-26, Herleitung: STATUS, Abschnitt "C2".
- **Einfrieren, sobald etwas Referenz WIRD** -- Ausloeser ist die
  Rollenuebernahme (Generator, Anker, Gegner), nicht "sieht fertig aus".
- **Abgebrochenes Training FORTSETZEN, nicht neu starten.** train.py schreibt
  seit 2026-09-05 nach jeder Epoche `models/alphazero_<name>_resume.pth`
  (Gewichte, Optimizer, Scheduler, Historien, Best-Tracker, RNG; atomar;
  Default an, `--no-epoch-checkpoint` schaltet ab) und loescht die Datei nach
  erfolgreichem Ende. Wiederaufnahme: derselbe Befehl plus `--resume`; ein
  Fingerabdruck-Waechter bricht bei jeder Rezept-Abweichung hart ab. Belegt:
  Fortsetzung nach simuliertem Absturz liefert bitgleiche Gewichte und
  Epochenwerte wie der ununterbrochene Lauf (3 Epochen, 12 Dateien, GPU).
  Anlass: v24-b03 starb durch einen Maschinen-Neustart in Epoche 12/12 ohne
  gespeicherten Stand (3 h 40 min GPU).
  **Pause auf Zuruf statt Kill:** `touch models/alphazero_<name>.stop` --
  train.py speichert nach der laufenden Epoche, loescht die Stopp-Datei und
  endet mit Exit-Code 75; ein Kill kostet dagegen die angefangene Epoche.
  Test beider Wege war `tools/tests/train_resume_pause_test.sh` (Mini-Fenster,
  rund 2 min GPU); der Treiber ist am 2026-09-20 entfallen, weil seine Fixtures
  tot waren (Modell `v23-b01_brierbest` und der v23-Korpus sind geloescht,
  `PREREG_code_cleanup_closeout.md` par.8f/8g). Das Ergebnis unten bleibt der
  Beleg; wer die Wege neu pruefen will, verankert den Treiber aus der Historie
  auf dem aktuellen Fenster.
  **GRUEN am 2026-09-06 02:00 (alle Faelle A-E):** Pause nach Epoche 1 per
  Testhaken `MOSAIC_TEST_PAUSE_STOP_AT_EPOCH`, Exit 75, Stopp-Datei
  geloescht, `--resume` danach bitgleich zu A (max |dW| 0,0) -- wie B
  (Absturz) und E (`--fast-loader`). Lief als GPU-Auftrag neben der
  b04-Replikation (Laufzeiten darum gebremst: A 15,9 s, E 9,3 s).
  **`--fast-loader`** (batchweises Indizieren, 2026-09-05): auf dem Mini-Fenster
  bitgleiche Gewichte zum Standardpfad (max dW 0,0) bei 9,2 s gegen 18,0 s
  Wanduhr fuer drei Epochen (Test E, 2026-09-06 00:26). **Volllauf v24-b03
  (2026-09-06, Fenster `window_v24_b03`, Samples im End-Manifest):
  460 s je Epoche** (Zwischenstaende 00:35:59 -> 00:43:39, `wall_s_so_far`
  520,7 -> 980,7 s), gemessen NEBEN einer laufenden Arena mit 10 Threads;
  Standard-Lader: 16 min (b04, neben Arena) bzw. 13,9 min (b01, ohne Nachbar;
  Chronik 2026-09-05 19:07). Faktor rund 2. Default bleibt aus bis zum
  Nutzer-Entscheid; das Manifest traegt den Lader seit 2026-09-06 in
  `cli_args.fast_loader` und `laufzeit.lader` (das b03-Manifest 002718 noch
  nicht: Lauf startete vor dem Fix).
- **Arena-Zwischenstand je Block: abgebrochenes Gating FORTSETZEN** (Nutzer
  2026-10-07, nach einem Rechner-Neustart mitten in einer Kette; Muster ist
  der Epochen-Zwischenstand oben). `tools/paired_gating.py` schreibt nach
  jedem fertigen Block atomar `<out>.partial.json`: Konfiguration (Modelle per
  Pfad und sha256, Specs, Sims, c_puct, Basis-Seed, Blockgroesse, max-pairs,
  SPRT-Parameter, `--log-games`, alle `MOSAIC_*`), die fertigen Bloecke mit den
  Partie-Records der Wertung (mit `--log-games` den vollen Records), Zaehler,
  LLR und die bisher verbrauchte Wanduhr/CPU. Wiederaufnahme: derselbe Befehl
  plus `--resume`. Jede Konfigurations-Abweichung bricht hart ab; die
  uebernommenen Bloecke werden ueber dieselbe Wertung neu gerechnet und gegen
  die gespeicherten LLR und Zaehler geprueft; weiter geht es beim naechsten
  Blockindex, und weil der Blockseed `Basis-Seed + Blockindex x 1.000.000`
  ist, bekommt Block k dieselben Partien wie im Erstlauf. Ohne `--resume` wird
  ein liegender Zwischenstand ignoriert und ueberschrieben; nach dem fertigen
  Artefakt (jetzt ebenfalls atomar geschrieben) wird er geloescht. Mit
  `--resume` traegt `laufzeit` zusaetzlich `segment_wanduhr_s` und
  `fortgesetzt_ab_block`; `wanduhr_s`, `cpu_s` und `s_je_partie` rechnen dann
  ueber alle Segmente ohne den verlorenen angefangenen Block. Ketten setzen
  `--resume` immer (ohne Zwischenstand harmlos); die Kette
  `tools/night_v35_b09_b10_chain.sh` hat dazu einen Wiederaufnahme-Modus
  `RESUME=1`, der liegende Schritte prueft und wiederverwendet statt zu
  stoppen. Stand 2026-10-07 23:53: gebaut, 18 Tests in
  `tools/tests/test_paired_gating_resume.py` gruen (Suite 531); der erste
  echte Einsatz (Fortsetzung eines abgebrochenen Gatings) steht aus.
- **Haengt oder stirbt ein Self-Play, nie die fertigen Dateien loeschen**
  (Nutzer-Korrektur, 2x `rm` auf bereits fertige Chunks). Jede 10-Partien-Datei
  wird erst bei Fertigstellung geschrieben, ist also gueltig. Nach
  Ursachenbehebung nur den fehlenden Rest nachziehen (Gesamtziel minus fertige
  Partien); das Verfahren, das den Rest Feld fuer Feld identisch erzeugt,
  steht in `generation_loop.md`, Abschnitt "Abgebrochenes Self-Play exakt
  fortsetzen (Chunk-Seed)". **Ausnahme:** wurde der Suchalgorithmus (MCTS,
  Widening, Blattbewertung) waehrend des Stillstands geaendert, mischt ein
  Fortsetzen zwei Suchversionen in ein Fenster; dann Neustart der Runde
  vorschlagen und die Abwaegung (Konsistenz gegen gesparte Rechenzeit) dem
  Nutzer vorlegen.

- **Jede Kette setzt `MOSAIC_FEATURES_FROM_RUST=1` ausdruecklich im Kopfblock**
  (Nutzer-Entscheid 2026-09-17, `PREREG_rust_data_layer.md` par.9a/par.9b). Der
  Schalter entscheidet, welcher Bauer den Inhalt der gecachten Merkmale liefert:
  `features.rs` rechnet die Erreichbarkeits-Groessen frisch, der Python-Zwilling
  LIEST sie aus dem Record. Auf Records von vor dem 2026-09-12 (A2-Phantom-Fix)
  sind die beiden nicht mehr bit-identisch, und weil Bloecke memoisiert werden,
  erbt ein Arm sonst die Semantik dessen, der den Block zuerst gebaut hat.
  Er steht darum seit dem 2026-09-17 in BEIDEN Cache-Schluesseln (Block und
  Fenster), gemeinsam mit `config.FEATURE_FORMULA_VERSION` – wer eine
  Merkmalsformel aendert, die eine GESPEICHERTE Groesse betrifft
  (`cell_reachable_mask`, `col_f_max`), zieht diese Version im selben Zug hoch.
  Anlass war, dass der Schalter innerhalb von v29 uneinheitlich stand: gesetzt
  in `night_v29_b02_b03.sh`, ungesetzt in drei weiteren Ketten.
- **Zwei gleichzeitige Aenderungen brauchen den Kontrollarm auf der
  UNVERAENDERTEN Achse.** Praezedenz: Ownership-Kopf einschalten plus
  Korpuswechsel -- ohne den w0-Kontrollarm auf DEMSELBEN Korpus sind Kopf und
  Korpus konfundiert und der Effekt ist nicht zuordenbar. Das ist die eine
  Bedingung, die nicht wegfallen darf.
- **Solange die serielle Referenz fuer den vollen Cache fehlt (2,58 h), traegt
  der Cache KEINE Champion-Entscheidung.** Belegt ist Bit-Identitaet auf 120
  Dateien, nicht auf den 4,19 Mio Zustaenden.
- **`--cache-file` nutzt, wer `--val-frac 0` faehrt** oder ein exakt passendes
  Fenster baut (seit 2026-09-11 ehrt `--val-frac 0` die `--file-list`; vorher globte
  der Datensatz dann still den ganzen Ordner, `PREREG_code_cleanup_closeout.md` par.3 A8): der Voll-Cache passt per Design nicht auf Laeufe mit Val-Split
  (anderer Fenster-Schluessel, der Waechter lehnt korrekt ab).
- **B1-Vorgabe fuer jeden Nachfolge-Arm**: wer die Initiierung langer Reihen
  hebt, ohne die Vollendungsquote deutlich ueber 0,53 zu bringen, wiederholt
  B1.
- **Kuenftige Einfrierungen legen die `.pth` mit ab** -- als `model.pth` IM
  Artefakt, unversioniert (die globale `*.pth`-Ignore-Regel greift, Schutz ist
  der Backup-Ordner). Die ONNX bleibt getrackt (Byte-Beweisstueck; ein
  Re-Export aus der `.pth` ist nicht byte-stabil). Schwesterregel zu "Ein Wheel
  liegt IM Artefakt" oben.

### Korpusdateien tragen 10 Partien -- immer (Nutzer-Anweisung 2026-08-31)

Nutzer: *"ich will eigentlich immer 10 dateien pro pkl. dann laesst es sich
sauberer aufsplitten."* `self_play.py --per-file` steht per Default auf 10
(self_play.py:715); **die Regel ist, ihn nicht zu ueberschreiben.**

Warum die Granularitaet zaehlt: Fenster und Splits arbeiten auf DATEI-Ebene,
nicht auf Partie-Ebene. Bei 10 Partien je Datei rotiert ein Fenster in
10er-Schritten und ein Val-Split zieht in 10er-Schritten; bei 20 ist jede
Entscheidung doppelt so grob. Konkret im v23-Fenster: die hv2-Seite (10 je
Datei) liess sich auf 17.450 Partien genau treffen, die b05-Seite (20 je
Datei) haette nur 20er-Spruenge erlaubt.

**Praezedenz, damit es nicht wieder passiert:** die v22-b05-Erzeugung lief mit
`--per-file 20`. Der Wert stand im Nachtrezept
`evaluations/night_run_20260830.md` und wanderte von dort ueber die
STATUS-Uebergabe in die gefahrenen Befehle -- ohne dass irgendwo eine
Begruendung dafuer steht. Ein ueberschriebener Default ohne Begruendung ist
genau die Sorte Detail, die eine Uebergabe unbemerkt weitertraegt.

## Arbeitsweise

- **Loeschen nur mit expliziter, pfadgenauer Rueckfrage.** Eine Frage ist
  keine Anweisung.
- **Push nie ohne ausdrueckliche Anweisung.** Der Push-Stand wird nirgends
  gemeldet, auch nicht im Chat, nur auf Nachfrage (`CLAUDE.md`, Abschnitt
  "Push- und Commit-Stand gehoeren nicht in Dokumente").
- **Parallele Sitzungen: Spurdisziplin.** Fremde Straenge und Preregs nicht
  abarbeiten; `git add` pfadgenau statt verzeichnisweit (am 2026-08-25 sind
  drei fremde Dateien in einen Commit gerutscht). Staffelstab-Regel fuer
  Messungen: `CLAUDE.md`, Abschnitt "Messungen laufen EXKLUSIV".
- **Prereg-Kopf und Index**: wer ein Ergebnis registriert, zieht den
  Zeile-1-Kopf im selben Zug nach und laesst
  `python tools/generate_prereg_index.py` laufen. Gueltige Status:
  OFFEN / ENTSCHIEDEN / UEBERHOLT. Wortlaut: `CLAUDE.md`, Abschnitt
  "Prereg-Statuskopf und Index".
- **Heuristik-Anker-Parameterpaket: NICHT ANFASSEN** -- es definiert die
  Elo-Leiter.
- **Elo-Betrugsschutz (GUI)**: gewertete Spiele nur gegen verankerte Gegner.
- **Nahtbreite messen, nicht Zeilen zaehlen.** Vor jedem Schnitt auszaehlen,
  wieviele lokale Namen die geplante Naht ueberqueren; zweistellig = falsche
  Naht. Abschnitts-Banner markieren Anfaenge, keine Enden. Herleitung samt
  Messwerten: STATUS, Abschnitt "ARCHITEKTUR: B -> C -> A gefahren".
- **Geprueft oder markiert. Kein Drittes.** REGEL 0, Wortlaut in `CLAUDE.md`
  ganz oben.

## Geschlossene Wege (nicht neu vorschlagen)

**Kanonischer Ort seit 2026-08-30** (aus STATUS.md herausgeloest -- eine
Verbotsliste im Dokument, das regelmaessig geleert wird, ist die teuerste
Verlustklasse: verschwindet sie, wird der geschlossene Weg noch einmal
gemessen).

- Q-Skalierungs-Option
- jeder Suchparadigmen-Wechsel (zwei externe Recherchen)
- Mehrfach-Determinisierung (`PREREG_ismcts_determinizations.md`: k=4 faellt
  unter zwei Anordnungen signifikant ab)
- Phasenfaktor, Vollendbarkeits-Relaxation im Routing und die zwei
  Punktekarten (`PREREG_heuristic_v2_long_rows.md` par.11-16)
- `PREREG_long_row_payoff.md` B1
- `PREREG_bootstrap_horizon.md` (beide Arme)
- **v2 weiterentwickeln** -- Nutzer-Entscheid 2026-08-26: "v2 ist durch". Es
  ist eingefroren, weil es fertig ist.

## Arbeitskonventionen

- **Der Leitstern ist der Priorisierungstest.** Ziel ist ein staerkerer
  Spieler, gemessen am direkten Duell; der benannte Hebel ist der
  Plattenblick (rund 10 Punkte je Partie bleiben liegen). Bei jeder
  Priorisierung gilt die Frage: was traegt das dazu bei?
  Daraus folgt (Nutzer 2026-08-17): ein Plattenzuwachs, der Siege kostet, ist
  kein Erfolg; ein Zuwachs bei den Zaehl-Kriterien k3/k4 zaehlt nicht, gefragt
  sind die konjunktiven k1/k2/k5; eine Staerkeaussage verlangt das direkte
  Duell, der Vergleich ueber den Heuristik-Anker sagt es nicht vorher (w0_best:
  indirekt vorne, direkt 43:57, `PREREG_corpus_distillation.md` par.10.3). Der
  Gegner-Stoeren-Ast ist seit 2026-12-02 durch den Margin-Kopf erledigt.
- **Registrierpflicht vor jedem Bau.** Was auf der Parkliste steht, wird vor
  dem Bau vorregistriert, nicht danach.
- **Zahlen gehoeren in die Registrierung, nicht ins Werkzeug.** Korpus- und
  Fensterwerkzeuge bekommen Parameter, keine hartkodierten Groessen; der
  konkrete Aufruf wird bei der Kampagne registriert.
- **Vor der Sanierung eines EINGEFRORENEN Artefakts klaeren, ob das
  verify-Tooling die Datei hasht** (Praezedenz: golden_probe-Manifest-Sanierung
  25a632f). Sonst bricht die Abnahme des Artefakts an der eigenen Reparatur.
- **Agenten-Kapselung: je Knopf ein Commit mit Paritaets-Gate.**
- **Messartefakte liegen ungetrackt in `evaluations/artifacts/`**
  (`.gitignore`). Folge: ein frischer Klon hat sie nicht, Preregs zitieren sie
  aber als Beleg. Deterministische Sonden sind wiederholbar (belegt: der
  Wiederholungslauf des Strafleisten-Tors war byte-identisch), alles mit
  Netz-Zufall nicht ohne Weiteres. Zurueckdrehen: `.gitignore`-Zeile entfernen
  und `git add -f evaluations/artifacts`.
- **Push- und Commit-Stand stehen in keinem Dokument und keinem Dashboard**
  (Nutzer 2026-08-28, verschaerft 2026-12-02): ein "n Commits voraus" verrottet
  sofort. Der Push-Stand wird auch im Chat nicht gemeldet; Wortlaut in
  `CLAUDE.md`, Abschnitt "Push- und Commit-Stand gehoeren nicht in Dokumente".
- **Rezeptdatei statt langer Flag-Listen** (Nutzer 2026-09-26: *"Das kannst generell einfuehren
  fuer Funktionen mit vielen flags"*). Werkzeuge mit vielen Flags und Umgebungsvariablen
  (`self_play.py`, `train.py`, `tools/paired_gating.py`, die Cache-/Fensterwerkzeuge) nehmen
  `--recipe <datei.json>`; die Aufrufe der Ketten nennen nur noch Rezept (und ggf. Klasse/Arm).
  Bauform, EIN gemeinsamer Helfer fuer alle:
  * Schluessel des Rezepts sind die argparse-`dest`-Namen; ein Abschnitt `env` setzt
    `MOSAIC_*`-Variablen VOR dem ersten Import der Engine. **Unbekannte Schluessel brechen ab**
    (ein Tippfehler darf nicht still zum Default werden).
  * Explizite Kommandozeilen-Flags ueberschreiben das Rezept nur mit Protokoll im Manifest
    (Feld `recipe_overrides`), damit ein Abweichen sichtbar bleibt.
  * Das Lauf-Manifest traegt das Rezept (Pfad, sha256, Inhalt) und alle `MOSAIC_*` der
    Umgebung (`mosaic_env`), wie heute schon `spec_file`.
  * Wo die Engine meldet, was sie tatsaechlich gelesen hat (`engine_config_json`), vergleicht ein
    Waechter das VOR dem Start mit dem Rezept und bricht bei Abweichung ab. Die Erwartung
    (`expect_engine_config`) steht rezeptweit UND je Klasse; die Klasse ergaenzt bzw.
    ueberschreibt. Ein Knopf, den nur eine Klasse setzt, gehoert in deren Erwartung (Smoke v34
    2026-10-01: rezeptweit brach er die anderen Klassen vor dem ersten Spiel ab).
  * Abgrenzung: die Spec (`models/*.spec.json`) bleibt die Suchkonfiguration JE SEITE, die auch
    Arena und GUI laden; das Rezept beschreibt den LAUF und verweist auf die Spec.
  Erste Anwendung: die v34-Erzeugung (STATUS Fahrplan 3e), danach Training und Arena. Rezepte
  liegen neben ihren Specs unter `models/` und werden mit der Generation versioniert.
