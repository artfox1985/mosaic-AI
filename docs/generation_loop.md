# Die Generationen-Schleife

**Kanonischer Ort seit 2026-08-31** (Nutzer-Auftrag: *"erstmal generationen
schleife erstellen die idealerweise spaltenverstaerkend ist und immer besser
wird von den siegen als die vorgaenger generation"*). Schwesterdatei zu
`promotion_checklist.md`: dort steht, was beim Champion-WECHSEL zu tun ist,
hier, wie eine Generation zustande kommt und woran sie gemessen wird.

**Diese Datei beschreibt das VERFAHREN fuer eine beliebige Generation N, nicht
einen konkreten Durchlauf.** Wo eine Generation eigene Zahlen, Zuschnitte oder
Arme hat, stehen die in ihrer eigenen Fenster-Prereg (`PREREG_vN_window.md`)
und der aktuelle Stand im Dashboard (`docs/dashboard.html`, generiert). Wer hier eine konkrete
Generation einsetzt, hat die Datei falsch benutzt.

Die Mechanik war laengst gebaut -- `self_play.py`, die Korpus-Sonden,
`train.py`, `tools/paired_gating.py`, `tools/elo_tracker.py`,
`tools/set_champion.py`. Was gefehlt hat, sind die vorab festgelegten TORE:
bis v22 wurde jeder Schritt einzeln entschieden.

## Begriffe (die Verwechslungen kosten sonst eine Generation)

* **Generation N** -- der Trainings-Durchlauf und seine Arme (`vN-b01`,
  `vN-b02`, ... nach `generation_naming.md`).
* **Vor-Generation N-1** -- die Generation davor. **Ihr BESTER STAND** (nicht
  ihr erster Arm) ist der Bezug beider Tore.
* **Generator** -- das Netz, das die Partien fuer das Fenster N spielt: der
  beste Stand von N-1. Nicht der Kandidat, der daraus entsteht.
* **Amtierender Champion** -- das Netz mit der hoechsten Elo-Kante. Kann aus
  einer ANDEREN Linie stammen als die laufende Schleife; siehe Falle (1).
* **Linie** -- eine Kette von Generationen, die auseinander hervorgehen. Eine
  neue Linie beginnt, wenn ein Zyklus bewusst mit anderem Material oder
  anderer Zielsetzung startet.

## Ein Durchlauf

| Schritt | Werkzeug | Tor |
| --- | --- | --- |
| 1. Erzeugen (Generator = bester Stand von N-1) | `self_play.py`, Zuschnitt nach `PREREG_vN_window.md` | -- |
| 2. Korpus pruefen | `tools/probes/corpus_column_outcome_symmetry_probe.py`, `tools/corpus_sanity_check.py` | **Tor 0** |
| 3. Fenster bauen | Datei-Liste + Cache-Bloecke (`tools/build_cache_incremental.py`) | -- |
| 4. Trainieren (Arme nach `generation_naming.md`) | `train.py` | -- |
| 5. Bester Kandidat gegen den besten Stand von N-1 | `tools/paired_gating.py` | **Tor 1** |
| 6. Spaltenprofil des Kandidaten | argmax-Instrument | **Tor 2** |
| 7. Kante gegen den amtierenden Champion messen und berichten | `tools/paired_gating.py` / `tools/elo_tracker.py` | -- |
| 8. Promotion, falls die Champion-Kante faellt | `promotion_checklist.md` | -- |
| 9. Self-Play fuer N+1 starten | `self_play.py` | **erst wenn Tor 1 UND Tor 2 halten** |

Schritt 7 faellt IMMER an, auch wenn Schritt 8 ausbleibt: ohne ihn weiss die
naechste Generation nicht, wie weit ihre Linie vom Champion entfernt ist.

**Zwei Freigaben, die nicht verwechselt werden duerfen** (Nutzer-Anweisung
2026-08-31): Tor 1 und Tor 2 geben die **naechste Generation** frei -- haelt
ein Modell aus N beides, darf das Self-Play fuer N+1 starten. Die
**Promotion** zum Champion ist davon unabhaengig und faellt erst, wenn die
Kante gegen den amtierenden Champion faellt (Schritt 8). Eine Linie darf also
mehrere Generationen ratschen, bevor sie den Champion einholt.

## Vor der Erzeugung: hat die Suche dem Netz noch etwas voraus? (seit 2026-10-04)

Die Schleife ist ein Verbesserungsoperator: das Netz lernt Verteilung und Wert seiner eigenen
Suche. Hat es sie bei festem Sim-Budget eingeholt, traegt die naechste Generation bei diesem
Budget nichts mehr; das war v35-b01 (`PREREG_v35_window.md` par.11b/par.11d: Wertkopf lernt aus
keiner Klasse, die 100-Sim-Suche ist dem rohen Netz beim Wert in Runde 1 unterlegen und bis
Runde 3 nicht ueberlegen, bei 400 Sims ab Runde 2 voraus). **Darum vor jeder Erzeugung messen,
nicht erst nach dem Training:** `tools/checkpoint_val_eval.py` mit dem Generator als Checkpoint
auf dem Val-Satz der Vorgeneration, Block `root_q_compare` (rohes Netz gegen Suchwert der Wurzel
auf identischen Zustaenden, je Runde und Klasse, Block-Bootstrap ueber Dateien; 33 s auf der GPU).
Fehlt der Vorsprung der Suche in Runde 1 bis 3 (CI der Differenz Netz minus root_q mit 0 oder
negativ), ist das Sim-Budget der Erzeugung fuer dieses Netz zu klein; dann Sims erhoehen oder
andere Stellungen liefern, aber nicht mit demselben Budget weiter erzeugen. Dasselbe gilt fuer die
Policy (par.11b: gelernt wird nur aus den Zielen der tieferen Suche).

## Tor 0 -- traegt der Korpus das Signal?

Wortlaut und Herleitung: `PREREG_heuristic_v2_long_rows.md` par.3b.12
(dort fuer die Spalten-Kampagne formuliert; die Form ist uebertragbar).

* **primaer, inhaltlich:** trennt die Zielgroesse der Kampagne den AUSGANG?
  (Symmetrie-Sonde auf der Value-Klasse, signifikant > 0.) Der Value-Kopf
  kann per Konstruktion nur lernen, was Sieg von Niederlage trennt; trennt es
  nicht, ist das Material wertlos -- unabhaengig von jeder Rate.
* **sekundaer, gegen Degeneration:** eine Mindest-EREIGNISZAHL im Korpus
  (nicht eine Rate -- eine Rate ignoriert die Korpusgroesse). Die Schwelle
  gehoert in die Fenster-Prereg der Generation, mit Herleitung.
* Raten sind Berichtsgroessen.

## Tor 1 -- Siege gegen den Vorgaenger (das Ratschen-Tor)

**Der beste Kandidat aus N schlaegt den besten Stand von N-1 in einer
gepaarten Arena, signifikant.** Instrument `tools/paired_gating.py` (SPRT,
Blockgroesse 5 seit 2026-08-29).

**IN CHAMPION-STRENGE (Nutzer-Anweisung 2026-08-31: "Gating Kriterien wie bei
einem Spiel gegen den Champ").** Das Ratschen-Tor wird also NICHT lockerer
gefahren, nur weil der Gegner aus der eigenen Linie kommt: ein
SPRT-Fruehstopp unter 150 Paaren ist eine INFORMATIVE Messung und **kein
Tor-Ergebnis**. Es gilt n >= 150 Paare oder eine Replikation mit eigenem
Seed. Grund: der Seed bewegt die Metrik in diesem Projekt 4- bis 6-mal
staerker als jeder Knopf, und bei n=400 wurden 5,75 Prozentpunkte Streuung
fuer IDENTISCHE Konfiguration gemessen. Praezedenz ist die b05-Kante, die
mit 25 Paaren fruehgestoppt hat und deshalb nur als informativ verbucht
wurde.

## Tor 2 -- die Kampagnen-Groesse darf nicht fallen (das Richtungs-Tor)

**Die Groesse, um die es der Kampagne geht, gemessen am gleichen Instrument
wie bei der Vor-Generation, darf nicht unter deren Wert fallen.** Aktuell ist
das der Spaltenbau; wechselt die Kampagne ihr Ziel, wechselt die Groesse mit
-- das Tor bleibt.

**AUF ZWEI FLAECHEN messen (Nutzer-Anweisung 2026-08-31), sie koennen
auseinanderlaufen:**

| Flaeche | Kennzahl | Quelle | Was sie beantwortet |
| --- | --- | --- | --- |
| **Self-Play** (argmax-Instrument) | volle Spalten je Partie und Seite | `self_play.py --deterministic --no-root-noise` + `tools/corpus_sanity_check.py` | Was der Generator in den NAECHSTEN Korpus schreibt |
| **Arena** (gegen den Vorgaenger) | volle Spalten je Seite, aus der Brettgeometrie der Partie-Logs | gepaarte Arena mit `--log-games` + `tools/probes/arena_column_probe.py` (seit 2026-08-31; Punkte je Kriterium via `tools/plate_points_from_arena.py` nur noch als Berichtsgroesse) | Ob er Spalten auch GEGEN Widerstand baut |

Warum beide: im Self-Play konkurriert niemand um die Farben, die man
braucht. Ein Netz kann gegen sich selbst sauber Spalten bauen und daran
scheitern, sobald ein Gegner die Auslage leerraeumt -- und umgekehrt kann ein
arenastarker Spaltenbauer einen spaltenarmen Korpus hinterlassen und damit die
naechste Generation aushungern. Die Self-Play-Zahl ist die
Korpus-Eigenschaft, die Arena-Zahl die Spiel-Eigenschaft.

**Instrument der Arena-Flaeche, berichtigt 2026-09-01:** die erste Fassung
dieses Abschnitts behauptete, die ANZAHL voller Spalten sei aus den
Partie-Logs nicht rekonstruierbar, und setzte deshalb k1-Punkte als
Kennzahl. Das war falsch: `tools/probes/arena_column_probe.py` liest die
Spalten aus der Brettgeometrie der Logs, und Tor 2b von v23 wurde damit
gemessen (`PREREG_v23_window.md` par.2d, 0,6456 gegen 0,4304; Nutzer-Vorgabe
"Ich brauch keine k1 Punkte"). k1 zahlt `7*(f/6)^2` je Spalte, ist monoton im
Fuellstand und bleibt als Berichtsgroesse brauchbar, aber nicht als Tor-Mass.
Die Doku stand einen Tag hinter der Messung; wer das Tor-Instrument wechselt,
zieht diese Datei im selben Zug nach.

**Praezedenz seit v25, festgeschrieben 2026-09-09 (Nutzer: "nicht nachmessen"):**
die Self-Play-Flaeche wird NICHT vor der Erzeugung mit dem argmax-Instrument @400
gemessen, sondern EX POST am erzeugten Korpus: `tools/corpus_sanity_check.py` ueber die
Policy-Klasse des Generators (Kette Schritt 1, Artefakt `corpus_sanity_<gen>-policy.json`,
Feld `sp_voll`, Einheit volle Spalten je Seite, n = 8.000 Seiten aus 4.000 Partien),
Bezug ist dieselbe Zahl der Vorgeneration am selben Instrument. Belegt: v24-b07 als
Generator 0,637, v25-b01 als Generator 0,737 (KI je +-0,017). Der Preis: die Zahl liegt
erst vor, wenn die Erzeugung gelaufen ist; ein gerissenes Tor 2a kostet dann eine
Erzeugung (rund 8,4 h). Die Arena-Flaeche gegen den Vorgaenger ist seit v25 nicht mehr
gemessen worden, die Gating-Artefakte tragen keine Spaltenzahl. Ursache: Tor 1 laeuft seit
v24 ueber `tools/paired_gating.py`, und das Werkzeug hatte kein `--log-games`; die
Spaltensonde braucht die Logzeilen im Arena-JSON, die nur `paired_arena_env_ab.py`
schrieb. Mit dem Werkzeugwechsel fiel die zweite Flaeche still weg (gefunden 2026-09-09
abends). Abhilfe: `--log-games` in `paired_gating.py` (Patch 2026-09-09), Tor 2b fuer
v26-b01 gegen v25-b01 wird nachgeholt, und ab v27-b01 liefert jedes Tor 1 die Tor-2b-Zahl
mit. Was stattdessen vorliegt,
ist der Kennzahlen-Block der Anker-Arena (v25-b01 1,307, v26-b01 1,267 volle Spalten je
Partie, je n = 150 gegen den Anker, nicht gegen den Vorgaenger); das ist NICHT das
Instrument oben, und 1,267 liegt als Punktschaetzer unter 1,307. Wer Tor 2b wieder
braucht, faehrt das Gating mit `--log-games` und `tools/probes/arena_column_probe.py`
wie bei v23. Fuer v26-b01 als Generator liefert die v27-Kette die Tor-2a-Zahl mit
(`corpus_sanity_v26-b01-policy.json` gegen 0,737).

**Nachtrag 2026-09-14: die Tor-2a-Reihe ist ueber fuenf Generationen monoton** -- v24-b07 0,637,
v25-b01 0,737, v26-b01 0,777, v27-b01 0,816, v28-b02 0,843 (je +-0,017, n = 8.000 Seiten). Der
Zuwachs wird dabei kleiner: +0,100 / +0,040 / +0,039 / +0,027. Wer die Zahl liest, halte zwei
Dinge auseinander: sie misst die Self-Play-FLAECHE des Generators, nicht seine Spielstaerke, und
vier Differenzen sind keine Kurve.

**Nachtrag 2026-09-10:** beides gemessen. Tor 2a ex post 0,777 gegen 0,737
(`PREREG_v27_window.md` par.7), Tor 2b nachgeholt mit `paired_gating.py --log-games`
(seit 2026-09-10): 0,993 gegen 0,803 volle Spalten je Seite in derselben Arena, je n = 400
(`PREREG_v26_window.md` par.8b). Die Anker-Arena hatte als Ersatzflaeche das Gegenteil
angezeigt (1,267 gegen 1,307): gegen den schwachen Fixpunkt sagt die Spaltenzahl nichts
ueber die Kampagnen-Groesse. Ab v27 laeuft jedes Tor 1 mit `--log-games`, Tor 2b kommt
damit ohne eigenen Lauf.

**Den Bezugswert holt man sich, indem man die Vor-Generation am selben
Instrument misst**, nicht aus dem Gedaechtnis und nicht aus einem Bericht mit
anderem Betriebspunkt. Das ist keine Formalie: dieselbe Groesse liegt je nach
Sims-Zahl um mehr als das Doppelte auseinander (25-100 Sims ~0,6 gegen 0,34
ab 250, gemessen an v22-b05 und v24-b06).

**Am Champion v28-b02 ist die Kurve am 2026-09-13 ueber 100-600 Sims
durchgemessen und faellt MONOTON**: 1,0975 / 0,9575 / 0,8950 / 0,8200 volle
Spalten je Seite bei 100 / 200 / 400 / 600 Sims (je 200 argmax-Self-Play-Partien,
`PREREG_search_depth_column_optimum.md` par.8e). Ein Plateau gibt es dort nicht
mehr, und es faellt allein die VOLLENDUNG: die Teilspalten (>= 3 und >= 4)
bleiben ueber den ganzen Bereich unveraendert. Auch die BETRIEBSART zaehlt, nicht
nur die Sims-Zahl: argmax ohne Wurzelrauschen und policy-aktiv mit Temperatur
sind nicht gegeneinander ablesbar.
**Nachtrag 2026-10-04:** diese Kurve wurde mit dem Bestands-Stichentscheid der
Erzeugungs-Zugwahl gemessen (Gleichstand = erster Eintrag, `tau_tiebreak_q` 0).
Mit Q-Stichentscheid (Modus 2) liegt @400 in Vollendung, Punkten und Strafleiste
gleich mit @100 (`PREREG_asymmetric_selfplay.md` par.8b1, je 100 bzw. 200
Partien); der monotone Abfall ist also mindestens teilweise ein Artefakt des
Stichentscheids und vor der naechsten Sims-Entscheidung neu zu messen.

**"Mindestens genauso viel" ist der Punktschaetzer** (Nutzer-Anweisung
2026-08-31: "mindestens genauso viel Affinitaet zum Spaltenbau wie der
Vorgaenger. Mehr nehm ich gern."). Liegt der Kandidat darunter, ist das Tor
gerissen -- auch wenn der Abstand nicht signifikant ist. Was dann passiert,
steht unten: Vorlage mit beiden Zahlen samt Signifikanz, keine stille
Promotion. Fuer die erste Generation einer neuen Linie gibt es
keinen Vorgaenger: dann ist der Bezug der Gruendungswert, und er wird beim
Start der Linie festgehalten.

**Warum das ein eigenes Tor braucht und sich nicht aus den Siegen ergibt:**
weil Staerke und Kampagnen-Groesse gegeneinander stehen koennen. Gemessener
Praezedenzfall (2026-08-30, Suchtiefen-Strang): flach gesucht baut dasselbe
Netz rund 0,6 volle Spalten und VERLIERT Partien (25 gegen 400 Sims: 11:29),
tief gesucht 0,34 und gewinnt sie. Ein reines Sieg-Tor zoege die Schleife
also in die Richtung, die die Kampagne gerade abschaffen will.

**Als NICHT-FALLEN formuliert, nicht als Steigerung:** eine Steigerung je
Generation ist das Ziel, aber es gibt keinen Beleg, dass sie in jeder
Generation erreichbar ist -- die zweite DAgger-Runde war bereits gesaettigt.
Ein Tor, das Unmoegliches verlangt, wird umgangen; ein Tor gegen Rueckschritt
haelt.

**Trainings-Seed (Nutzer-Entscheid 2026-09-10):** je Generation ein NEUER Seed (v25
20260925, v26 20260929, v27 20260933, weiter im Vierer-Schritt), aber innerhalb einer
Generation teilen ALLE Arme denselben Seed (v24-Praxis, alle Arme 20260828). Grund: Arme
einer Generation werden gegeneinander gemessen, dort waere ein wechselnder Seed 4- bis 6-mal
staerker als jeder Knopf; Generationen unterscheiden sich ohnehin im Material, ein fester
Seed ueber Generationen wuerde nur Seed-Glueck festschreiben.

## Richtung je Generation und erwartete Saettigung (Nutzer 2026-09-05)

**Jede Generation soll in der Arena SPALTENVERSTAERKEND und SIEGVERSTAERKEND
sein** -- das ist die Richtung, die Tor 1 (Siege) und Tor 2 (Spalten, auf
beiden Flaechen) gemeinsam absichern; keines der beiden allein reicht
(Praezedenzfall oben: flach gesucht mehr Spalten und weniger Siege).

**Erwartete Saettigung (Schaetzungen des Nutzers, nicht gemessen):** volle
Spalten saettigen irgendwo zwischen 1 und 2 je Partie und Seite, die Punkte
um die 100. Tor 2 ist deshalb als NICHT-FALLEN formuliert: ab der Saettigung
ist "mehr Spalten" kein erreichbares Ziel mehr, und ein Tor, das dann eine
Steigerung verlangt, wuerde umgangen.

**Ueberholt fuer die Entity-Linie (Nutzer 2026-12-02: *"[Gegner stoeren] wird nicht mehr notwendig sein mit dem
margin kopf"*):** der Wertkopf bewertet die Margin, also die gegnerischen Punkte direkt mit; Stoeren ist dort kein
eigener Ast mehr. Der folgende Absatz bleibt als Begruendung der 2D-Aera stehen.

**Was danach traegt:** ist der eigene Bau gesaettigt, wird das Netz vermutlich
nur noch besser, indem es den Gegenspieler effektiv STOERT. **Rangfolge der
Denial-Hebel nach Groesse (Nutzer 2026-09-05):** (1) Fliesen aus den
Fabriken -- die Farben nehmen, die der Gegner fuer seine Reihen braucht, in
jedem Zug moeglich; (2) Kuppelplatten -- die Platte wegnehmen, die seine
Spalte oder seinen Kuppel-Bonus vollenden wuerde; (3) erst weit dahinter die
Bonusplaettchen -- als FARB-Denial, nicht als Mengen-Denial (Nutzer-
Praezisierung 2026-09-05): jeder Spieler nimmt je Runde genau zwei Chips
(Pflicht, `engine_manual.md` Abschnitt D), die Zahl ist also nicht zu
verweigern; aber eine fehlende Zelle kostet 2 passende oder 3 beliebige
Chips, und wer dem Gegner die Chips seiner Reihenfarbe wegnimmt, verteuert
ihm jede Zelle um einen Chip. Die drei Hebel sind eine KETTE: was der Gegner
nicht mehr aus der Auslage bekommt (1), muss er mit Chips ersetzen, und wenn
auch die passenden Chips fehlen (3), ist der Abschluss seiner Musterreihe so
teuer wie moeglich. Das ist der
Zeitpunkt, an dem die Kampagnen-Groesse von Tor 2 wechseln kann (der
Abschnitt oben sagt ausdruecklich: wechselt das Ziel, wechselt die Groesse,
das Tor bleibt).
Messgroesse fuer "stoert effektiv" waere dann die GEGNER-Seite derselben
Instrumente (Spalten, Punkte, Kuppel-Bonus des Gegners in der Arena), nicht
die eigene. Heute ist keine der Saettigungen erreicht: v24-b01 baut 0,6-0,7
volle Spalten je Seite in der Arena bei 45-48 Punkten.

## Wenn ein Tor reisst

Vorab festgelegt, damit es nicht im Einzelfall verhandelt wird.

* **Tor 0 reisst:** kein Training. Der Korpus ist das Material; ein
  degeneriertes Material trainiert man nicht "trotzdem mal". Bericht und
  Nutzer-Vorlage.
* **Tor 1 reisst, Tor 2 haelt:** keine Promotion, aber der Korpus bleibt im
  Fenster und der bisherige beste Stand erzeugt weiter. Die Schleife verliert
  eine Runde, nicht ihre Richtung.
* **Tor 2 reisst, Tor 1 haelt:** **keine stille Promotion.** Das ist der
  Fall, in dem die Schleife ihre Richtung verliert, ohne dass es weh tut --
  also der gefaehrlichste. Vorlage an den Nutzer mit beiden Zahlen; eine
  Promotion ist dann eine bewusste Entscheidung gegen das Richtungs-Tor,
  keine Nebenwirkung.
* **Beide reissen:** Generation verworfen, Ursachenanalyse vor dem naechsten
  Erzeugungslauf.

## Abgebrochenes Self-Play exakt fortsetzen (Chunk-Seed)

Die Regel "fertige Dateien nie loeschen, nur den Rest nachziehen" (samt Ausnahme
bei geaenderter Suche) steht in `working_rules.md`, Abschnitt "Training und
Korpus"; hier das Verfahren.

Der Seed eines Chunks ist `base_seed + chunk_idx`; der Rust-Worker sieht nur diesen Seed. `chunk_idx` zaehlt
VERSUCHE: nach einem haengenden Chunk laufen alle folgenden mit verschobenem Seed. "Basis + Zahl fertiger Chunks"
trifft dann einen schon gespielten Seed und erzeugt dieselben Partien noch einmal.

Darum schreibt `self_play.py` je Klasse `seedlog_<version>.jsonl` in den Datenordner (`selfplay_seed_log.py`): ein
Eintrag je Chunk, dessen Partien in den Korpus gehen. Den Seed zum Fortsetzen nennt

```
python selfplay_seed_log.py <version> --data-dir data
```

und der Rest laeuft mit `--games <Gesamt minus fertige Partien> --seed <dieser Wert>` und sonst identischen
Argumenten. Ein `--seed`, ab dem schon gespielte Chunks liegen, bricht vor der ersten Partie ab. Ohne Retry vor dem
Abbruch sind es dieselben Chunks wie im ungestoerten Lauf, Feld fuer Feld identisch (belegt 2026-09-04 an zwei Partien
des toten Chunks 5 gegen Chunk 0 des Tail-Laufs, `evaluations/night_run_20260902.md`; Beleg nicht neu gelesen);
Voraussetzung: Suche und Wheel unveraendert. Klassen, die vor dem 2026-12-29 erzeugt wurden, haben kein Protokoll:
dort prueft nichts, die Retry-Meldungen stehen nur in der Ausgabe des Laufs.

Handgriff: fertige Dateien am g-Suffix zaehlen (nicht aus der Rate hochrechnen);
Reste `.progress_*_cN.jsonl` und `.heartbeat_*_cN.json` des toten Chunks liegen
lassen (sie belegen die Gleichheit); das zweite Manifest der Klasse (`games`,
`seed` weichen ab) als erwartete Abweichung in der Prereg registrieren. Anlass:
ein Neustart der Claude-Code-Sitzung beendet alle Hintergrundaufgaben
(2026-09-04); lange Laeufe gehoeren in Terminal-Tabs bzw. Ketten-Skripte.

## Generatorwahl unter Armen (Luecke, gefunden 2026-09-01)

"Generator = bester Stand von N-1" reicht, solange eine Generation EINEN
Kandidaten hat. v23 hatte vier (b01, b02, b03, b05), und die Wahl fiel am
Messtag nach einer Regel, die nirgends vorab stand ("nicht belegt besser,
also bleibt der Amtsinhaber"; `PREREG_v24_window.md` par.4, Nachtrag). Dabei
wurde die Kampagnen-Groesse fuer zwei der drei Herausforderer gar nicht
gemessen. Damit das nicht wieder im Einzelfall verhandelt wird, gilt ab v24:

* **Jeder Arm bekommt sein Spaltenprofil am argmax-Instrument**, bevor er als
  Generator ausscheidet. Ein Arm ohne Tor-2-Messung ist kein Kandidat und kein
  Ausgeschiedener, sondern ungemessen.
* **Arena-Vergleiche zwischen Armen sind erst ab n >= 150 Paaren oder mit
  Replikation ein Entscheid** (dieselbe Strenge wie Tor 1). 80 Paare sind
  informativ; wer daraus "gleich stark" liest, sagt dazu, dass das Instrument
  bei dieser Groesse +-10 Siege nicht aufloest.
* **Die Regel bei Gleichstand (Nutzer-Entscheid 2026-09-02), in drei Stufen:**
  1. **Staerke ist Ausschlusskriterium, kein Rangmass.** Ein Arm, der gegen
     den besten Stand signifikant verliert (n >= 150 Paare oder Replikation),
     scheidet als Generator aus, egal wie viele Spalten er baut -- dieselbe
     Logik wie Tor 1, Schutz vor dem gemessenen Tausch (flach sucht
     spaltenreich und verliert).
  2. **Unter den nicht unterscheidbaren Armen entscheidet der Punktschaetzer
     der Kampagnen-Groesse** am argmax-Instrument, also das Mass von Tor 2.
     Grund ist Falle (2) unten: das Profil des Generators bestimmt, was im
     naechsten Korpus vorkommt. Punktschaetzer ohne Signifikanzforderung, wie
     bei Tor 2.
  3. **Liegt die Differenz dort unter der Block-SE, bleibt der Amtsinhaber.**
     Kein Wechsel ohne Grund.
  Rueckblick v23: b05 lag bei den Spalten +0,034 vorn bei Block-SE 0,05, also
  Stufe 3, Amtsinhaber b01 -- dieselbe Wahl, jetzt mit Regel.

## Zwei Fallen, die die Schleife von selbst stellt

**(1) "Vorgaenger" ist NICHT "amtierender Champion".** Sobald eine Linie
neben einer aelteren Elo-Leiter laeuft, gibt es zwei Bezugspunkte. Tor 1 misst
gegen den besten Stand der EIGENEN Linie -- sonst reisst es in jeder
Generation, solange die Linie den Champion noch nicht eingeholt hat, und die
Schleife kaeme nie in Gang. Die Kante gegen den Champion wird trotzdem in
JEDER Generation gemessen und BERICHTET (Schritt 7); sie ist das Ziel der
Kampagne, aber nicht das Ratschen-Tor. Erst wenn sie faellt, wechselt der
Champion.

**(2) "Generator" ist NICHT "Kandidat".** Die Partien einer Generation
erzeugt der beste Stand der Vor-Generation (`generation_naming.md`: Fenster
vN traegt die Partien von v(N-1)), und das Profil des GENERATORS bestimmt,
was im Korpus ueberhaupt vorkommt. Tor 2 misst den Kandidaten deshalb am
gleichen Instrument wie den Generator -- gleiche Zugwahl, gleiche Sims --
sonst vergleicht man zwei Betriebspunkte. Der Betriebspunkt der ERZEUGUNG
wird davon unabhaengig in der Fenster-Prereg entschieden und kann bewusst ein
anderer sein.

## Was hier NICHT steht

* Der Fenster-Zuschnitt und die Schwellen einer konkreten Generation --
  `PREREG_vN_window.md`.
* Die Trainings-Arme einer Generation -- `generation_naming.md`.
* Der aktuelle Stand, die laufenden Zahlen und welche Generation gerade dran
  ist -- `docs/dashboard.html` (generiert, Quellen: Prereg-Koepfe, Ketten, Statusdateien).
* Ob die Schleife automatisiert wird. Heute ist sie eine Abfolge von
  Handgriffen mit Toren; ein Treiberskript waere Bequemlichkeit, und die
  Erfahrung dieser Kampagne spricht dafuer, die Tore erst von Hand zu fahren,
  bis sie sich zweimal bewaehrt haben.
