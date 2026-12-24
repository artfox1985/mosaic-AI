<!-- STATUS: ENTSCHIEDEN | Frage: Zeigen die drei Verhaltensmuster, die beim Spielen gegen den Champion auffielen, sich auch im Korpus, und in welcher Groessenordnung? | Beleg: Korpuslauf ueber 12.007 Partien (par.10). **Arm C: das Netz KONDITIONIERT auf die Platten** -- drei von vier Zielstrukturen ueber dem Rauschen. Arm B: Sturz auf 0 in Runde 1 hier ohne nachweisbaren Unterschied, in Entity-Arenen -8 Prozentpunkte (Nachtrag par.10). Arm A1: Richtung bestaetigt, Betrag verfehlt (1,68 statt zweistellig). Arm A2: Runden-Erwartung trifft, Reihen-Erwartung WIDERLEGT -- geraeumt werden die KURZEN Reihen 1 und 2. -->
<!-- OFFEN: keine -->

# Vorregistrierung: Verhaltens-Audit am Korpus (drei Arme aus den Claude-Partien)

**Angelegt 2026-09-11.** Anlass sind die vier selbst gespielten Partien g02 bis g05 gegen
`v27-b01_brierbest` @400 (`PREREG_claude_play_interface.md` par.7). Sie haben drei Muster
gezeigt, die eine Arena aus Bauart nicht zeigen kann, weil sie auf beide Seiten gleich
wirken oder gar nicht in der Siegquote landen. Diese Prereg macht aus den vier
Einzelbeobachtungen drei Messungen mit grossem n.

**Diese Prereg TRAEGT Kanal 4** aus `PREREG_dome_stack_information_sets.md` par.11
("Anomalie-Report ... 13 Stapelziehungen in einer Runde waeren dort oben gestanden").
Arm A ist seine Spezifikation; die Beobachtung aus den Partien liefert sie mit.

## par.1 Was heute da ist (am Code geprueft 2026-09-11)

- **Die Zwangsraeumung steht schon im Log.** `engine/src/game.rs:869` und `:966` schreiben
  `"⚠️ {name}: Musterreihe {} ({}) nicht platzierbar → {n}× Strafleiste"`. Jedes Log mit
  `--log-games` traegt sie; es braucht keinen Engine-Eingriff.
- **Ausgewertet wird sie nirgends.** `tools/analyze_game_log.py` kennt den Ausdruck nicht
  (grep leer, 2026-09-11).
- **Die Wertungsplatten SIND kodiert.** `engine/src/features.rs:804` one-hot ueber die acht
  Platten, `:1306` schaltet im 2D-Encoder plattenabhaengige Ebenen (Zeilen, Spalten,
  Diagonalen, Rand). Arm C ist damit eine Frage an den gelernten Prior, nicht an die
  Merkmale.
- **Die Ziehungen sind als Regel entschieden**, nicht als Verhalten:
  `PREREG_score_clamp_incentive.md` par.11 (Nutzer 2026-09-10). par.10 derselben Prereg
  misst 3,1 Gratis-Ziehungen je Partie und Seite bei 39 % Partien mit Stand 0 -- eine
  Mittelung ueber alle Partien, nicht bedingt auf den Zustand.
- **Die Vollendungsfrage ist offen.** `PREREG_long_row_payoff.md`: Vollendungsquote
  beidseits rund 0,53, "B2 muss die VOLLENDUNG heben (Trainingsfrage)". Arm B ist der
  schaerfste Teilfall davon: die Reihe wird nicht nur nicht vollendet, sie ist gar nicht
  mehr platzierbar.

## par.2 Die drei Arme

### Arm A -- Anomalie-Report (Kanal 4), zwei Zaehler

**A1 Ziehungen je Plattenplatzierung, BEDINGT auf den Punktestand.**
n = alle Plattenplatzierungen mit mindestens einer Ziehung, Grundmenge = Plattenplatzierungen
je Seite und Runde, Einheit = Ziehungen je Platzierung. Aufgeteilt in Stand 0 und Stand > 0
VOR der ersten Ziehung dieser Platzierung.
*Vorab-Erwartung (aus g02-g05, also n = 4, ausdruecklich Hypothese):* bei Stand > 0 nahe 1,
bei Stand 0 zweistellig.

**A2 Zwangsraeumungen.** n = alle Partien des Korpus, Grundmenge = Partien je Seite,
Einheit = Vorfaelle je Partie und Steine je Vorfall, aufgeschluesselt nach Musterreihe (0-5)
und Runde.
*Vorab-Erwartung:* die Vorfaelle haeufen sich in den Reihen 4 und 5 und in den Runden 4-5.

### Arm B -- kostet der Sturz auf 0 die Partie?

Das Netz fuhr sich in g02, g03 und g04 in Runde 1 selbst auf 0 und verlor alle drei; in g05
fiel es nie auf 0 und gewann. **Das ist bei n = 4 reines Rauschen und hier nur die
Hypothese**, nicht der Befund.

Messgroesse: Siegquote der Seite, gruppiert danach, ob sie in RUNDE 1 auf 0 faellt.
n = alle Korpuspartien, Grundmenge = Seiten (zwei je Partie), Einheit = Siege je Seite.
**Der Rueckwaerts-Konfounder ist benannt und behandelt:** wer spaeter auf 0 faellt, tut das
womoeglich, WEIL er verliert. Runde 1 schliesst das weitgehend aus -- dort startet jede Seite
bei 5 Punkten, und der einzige Weg nach unten sind die eigenen Ziehungen. Spaetere Runden
werden getrennt ausgewiesen, aber nicht als Beleg verwendet.
*Falsifikator:* liegt die Differenz der Siegquoten im Rauschen (Blockgroesse 5, gepaarte
Auswertung auf Blockebene), ist das Muster aus den vier Partien erledigt und wird nicht
weiterverfolgt.

### Arm C -- konditioniert das Netz auf die ausliegenden Wertungsplatten?

In g02 baute es ZWEI volle Spalten, obwohl die Spaltenplatte nicht auslag, und liess dafuer
drei Spezialfelder leer (-9). Die Information liegt an (par.1).

Messgroesse, je Zielstruktur und je Seite: volle Spalten mit und ohne Platte 1 (Vertikale
Reihen), vollstaendige Eckplatten mit und ohne Platte 5 (Eckplatten), leere Spezialfelder mit
und ohne Platte 6 (Spezialfelder), farbenreiche Zeilen mit und ohne Platte 7.
n = alle Korpuspartien, Grundmenge = Partien je Plattenkombination, Einheit = Strukturen je
Partie.
*Falsifikator:* unterscheiden sich die Raten nicht ueber das Rauschen hinaus, konditioniert
der Prior nicht auf die Platten. Das waere ein Befund mit Folgen fuer den Leitstern-Hebel
Plattenblick -- und es waere KEIN Beweis, dass ein plattenbedingter Kopf hilft, sondern nur,
dass der heutige es nicht tut.

## par.3 Bauform

EIN Werkzeug, `tools/probes/corpus_behaviour_audit.py`, das vorhandene Partielogs liest und
ein JSON je Lauf schreibt (mit `laufzeit`-Block nach CLAUDE.md). Keine Engine-Aenderung, kein
neues Self-Play, keine Arena. A1 und B brauchen dieselben Logzeilen (die Zieh- und
Punktzeilen), A2 die Raeumungszeile, C das Endraster plus `scoring_tile_ids` aus der
Kopfzeile. Auswertung auf BLOCK-Ebene (Blockgroesse 5), wie fuer jede Score-Analyse in
diesem Projekt vorgeschrieben.

**GEPRUEFT 2026-09-11 -- die Quelle sind die RECORDS, nicht Partielogs.** Der Punkt war
falsch gestellt und ist damit erledigt:

- `--log-games` ist ein ARENA-Flag (`tools/paired_arena_arm_worker.py:101`, durchgereicht an
  `net_arena_match`), kein Self-Play-Flag. `self_play.py` schreibt ueberhaupt keine
  Partielogs (grep ueber die Datei, 2026-09-11), und `tools/night_v28_generate.sh` ruft es
  ohne so ein Flag auf. Es gibt also keine Self-Play-Partielogs, in keiner Generation.
- **Der Record traegt den Log aber selbst mit.** Jeder Datensatz hat `state.log`, ein
  mitlaufendes FENSTER der letzten Zeilen (im letzten Record einer Partie rund 30 von rund
  300). Da es je Zug einen Record gibt, ueberlappen die Fenster; wer sie ueber die Records
  einer Partie ueberlappend zusammensetzt, bekommt den vollstaendigen Log zurueck.
- **Die Zusammensetzung muss ueber die UEBERLAPPUNG laufen, nicht ueber eine Menge.**
  Gemessen an `data/selfplay_v27-b01-policy_20260910_2350_g10.pkl`: 301 gegen 299, 348 gegen
  340, 313 gegen 309, 339 gegen 333 Zeilen. Gleiche Zeilen kommen in einer Partie mehrfach
  vor; ein `set` verliert sie.
- **Alle drei Arme sind damit aus dem vorhandenen Korpus messbar**, ohne neue Erzeugung: die
  Ziehzeile traegt den Punktestand mit (`📦 Netz: 1. Kachel vom Stapel gezogen (Rueckseite:
  Special) −1 Pkt → 4 Gesamt`), die Raeumungszeile steht drin, und `state` enthaelt
  `scoring_tile_ids`, `round`, `players` samt Punkten und das Raster.

**Erste Zahlen aus der Stichprobe** (n = 4 Partien aus einer Datei, Grundmenge Partien,
Einheit Vorfaelle je Partie -- eine Vorschau, kein Ergebnis): Stapelziehungen 4, 24, 5, 36;
Zwangsraeumungen 0, 1, 2, 2. Die Spreizung bei den Ziehungen ist genau das Muster aus den
Claude-Partien und der Grund, warum A1 auf den Punktestand bedingt werden muss statt zu
mitteln (`PREREG_score_clamp_incentive.md` par.10 mittelt und kommt auf 3,1).

## par.4 Kosten

Reines Parsen, kein Rechenlauf; nach Erfahrung mit `analyze_game_log.py` unter 0,5 s je
Partie (par.8.12a der Einhuellenden). Bau des Werkzeugs geschaetzt zwei bis drei Stunden
(ANNAHME). Der Lauf darf neben der laufenden Erzeugung stattfinden, sobald das Lesen der
Logs die Erzeugung nicht stoert; im Zweifel danach.

## par.5 Was aus den Zahlen NICHT folgt

Kein Elo-Knoten, keine Champion-Entscheidung, kein Trainingsziel. Arm A und B sagen, WIE OFT
etwas passiert, nicht, ob es falsch ist: eine unplatzierbare Reihe zu fuellen kann richtig
sein, wenn sie dem Gegner Steine entzieht, und bei Stand 0 ist die Stapel-Durchsicht
regelkonform und gratis (Regelbuch S.4/S.9). Ein Suchfilter oder ein Trainingsterm waere ein
eigener Arm mit eigener Vorregistrierung -- erst die Rate, dann die Frage.

## par.6 Reihenfolge

1. Klaeren, ob Partielogs vorliegen (par.3).
2. Werkzeug bauen, an den vier Claude-Logs gegenpruefen: es muss dort A1, A2 und C exakt die
   Zahlen liefern, die in `PREREG_claude_play_interface.md` par.7 von Hand stehen. Das ist
   der Selbsttest.
3. Lauf ueber den Korpus, Ergebnis hier in par.7.
4. Verdikt je Arm, Statuskopf nachziehen, Index neu erzeugen.

## par.7 Ergebnisse

**Am Korpus: nichts gemessen** (der Lauf kommt mit v29, par.8 P.1).

**Aus LEBENDEN Partien liegt Arm A1 aber bereits belegt vor (2026-09-11, g06/g07 gegen
`v28-b02_brierbest`, `PREREG_claude_play_interface.md` par.7).** Das ist keine
Korpusmessung und ersetzt sie nicht -- es ist die Vorhersage des Arms an zwei Partien, und
sie trifft in beide Richtungen:

| Partie | Zug | Punktestand VOR dem Zug | Ziehungen in diesem Zug |
| --- | --- | --- | --- |
| g06 | Netz R1/R2/R3/R4 | 5 / 7 / 12 / 28 | 1 / 1 / 1 / 1 |
| g07 | Netz R1 | 5 | **13** (fuenf bezahlt, dann Stand 0) |
| g07 | Netz R2 | 0 | **8** |
| g07 | Netz R2 | 0 | **7** |
| g07 | Netz R3 | 0 | **4** |
| g07 | Netz R4 | 12 | 1 |
| g07 | Claude R2 | 7 | 2 |
| g07 | Claude R3 | 0 | 1 |

n = 12 Zuege mit Ziehung, Grundmenge die beiden Partien g06/g07, Einheit Ziehungen je
Plattenzug. Bei Stand > 0: 1,17 im Mittel (7 Ziehungen in 6 Zuegen, Maximum 2). Bei Stand 0:
6,6 (33 in 5 Zuegen, Maximum 13). In g06 fiel keine Seite je auf 0 -- und es gab keinen
einzigen Mehrfachzug. Die Gegenprobe steht damit dreimal (g05, g06 und der v28-Zug in g07
R4, nach Rueckkehr auf 12 Punkte).

**Was das fuer den Korpuslauf aendert: nichts am Aufbau, aber es schaerft die Erwartung.**
A1 misst dieselbe Groesse ueber Zehntausende Partien und liefert die Verteilung, nicht nur
das Vorzeichen; die Vorschau (par.3, Ziehungen 4/24/5/36 je Partie) passt zu dem hier
sichtbaren Mechanismus. Die Konfundierung bleibt dieselbe und wird dort behandelt: wer bei 0
steht, steht meist schlecht -- die Frage ist nicht, OB schlechte Lagen mehr ziehen, sondern
ob die Ziehzahl an der 0-Grenze SPRINGT. In g07 springt sie im selben Zug, in dem der Stand
die 0 erreicht (Ziehung 5 bezahlt, Ziehung 6 gratis, weitere acht folgen).


## par.8 Offene Nutzer-Entscheide

1. ~~Reihenfolge gegen die v28-Kette~~ **ENTSCHIEDEN (Nutzer 2026-09-11): der Lauf kommt
   erst mit v29.** Bis dahin bleibt diese Prereg vorregistriert und ungemessen; gebaut wird
   das Werkzeug, wenn v29 ansteht, gegen den dann vorliegenden Korpus.
2. **Umfang von Arm C:** nur `v27-b01` (der heutige Champion) oder die Kette v25/v26/v27, um
   zu sehen, ob die Plattenblindheit ueber die Generationen zu- oder abnimmt?

## AGENTEN-AUFTRAG (Stand 2026-09-13, fuer eine autonome Abarbeitung durch einen Opus-Agenten)

### 1. Ziel und Verdikt-Regel

Zu beantworten ist, ob die drei Verhaltensmuster aus den Claude-Partien sich auch im Korpus
zeigen und in welcher Groessenordnung. Die Verdikt-Regeln stehen je Arm in **par.2**:
**Arm A** (Anomalie-Report) hat keinen Falsifikator, er liefert Verteilungen -- A1 Ziehungen je
Plattenplatzierung, BEDINGT auf den Punktestand vor der ersten Ziehung (Vorab-Erwartung: bei
Stand > 0 nahe 1, bei Stand 0 zweistellig), A2 Zwangsraeumungen je Partie und Steine je Vorfall
nach Musterreihe und Runde (Vorab-Erwartung: Haeufung in den Reihen 4 und 5, Runden 4-5).
**Arm B**: liegt die Differenz der Siegquoten "faellt in RUNDE 1 auf 0" gegen "faellt nicht" im
Rauschen (gepaarte Auswertung auf Blockebene, Blockgroesse 5), ist das Muster aus den vier
Partien erledigt und wird nicht weiterverfolgt. **Arm C**: unterscheiden sich die Raten der
Zielstrukturen mit und ohne die zugehoerige Wertungsplatte nicht ueber das Rauschen hinaus,
konditioniert der Prior nicht auf die Platten -- ein Befund mit Folgen fuer den Leitstern-Hebel
Plattenblick, aber KEIN Beleg, dass ein plattenbedingter Kopf hilft. **par.5 bindet die
Lesart:** Arm A und B sagen, WIE OFT etwas passiert, nicht ob es falsch ist; kein Elo-Knoten,
keine Champion-Entscheidung, kein Trainingsziel.

### 2. Voraussetzungen

- **Der Lauf kommt ERST MIT v29** (par.8 Punkt 1, Nutzer-Entscheid 2026-09-11): gebaut wird das
  Werkzeug, wenn v29 ansteht, gemessen wird gegen den dann vorliegenden Korpus.
- **Maschine:** reines Parsen, kein Rechenlauf (par.4). Der Lauf darf neben der laufenden
  Erzeugung stattfinden, solange das Lesen der Dateien sie nicht stoert; im Zweifel danach.
  **Nie neben einer Arena** (CLAUDE.md).
- **Quelle sind die RECORDS, nicht Partielogs** (par.3, GEPRUEFT 2026-09-11): `self_play.py`
  schreibt keine Partielogs; `--log-games` ist ein Arena-Flag
  (`tools/paired_arena_arm_worker.py:101`). Jeder Record traegt `state.log` als mitlaufendes
  Fenster der letzten rund 30 Zeilen; die Fenster ueberlappen. **Die Zusammensetzung muss ueber
  die UEBERLAPPUNG laufen, nicht ueber eine Menge** -- gemessen an
  `data/selfplay_v27-b01-policy_20260910_2350_g10.pkl`: 301 gegen 299, 348 gegen 340, 313 gegen
  309, 339 gegen 333 Zeilen; gleiche Zeilen kommen mehrfach vor, ein `set` verliert sie.
- **Dateien, die existieren muessen:** der v29-Korpus (`data/selfplay_v28-b02-*.pkl`, nach der
  Erzeugung) und die Claude-Logs `evaluations/artifacts/claude_play/g0*/game.log` fuer den
  Selbsttest. **Das Werkzeug `tools/probes/corpus_behaviour_audit.py` existiert NICHT**
  (geprueft 2026-09-13, Verzeichnis-Listing `tools/probes/`).
- **Vorher durch sein muss:** die v29-Erzeugung (mindestens der Schwarm), damit ein Korpus
  vorliegt.

### 3. Schritte

**P1 -- Werkzeug bauen (par.3, rund zwei bis drei Stunden, ANNAHME)**

1. `tools/probes/corpus_behaviour_audit.py` anlegen: liest Record-Dateien, setzt `state.log` je
   Partie ueberlappend zusammen, schreibt EIN JSON je Lauf mit `laufzeit`-Block (CLAUDE.md).
   Bezeichner englisch (CLAUDE.md); Dateiname englisch. Was je Arm gebraucht wird:
   A1 und B die Zieh- und Punktzeilen (die Ziehzeile traegt den Punktestand mit:
   `Netz: 1. Kachel vom Stapel gezogen (Rueckseite: Special) -1 Pkt -> 4 Gesamt`),
   A2 die Raeumungszeile (`engine/src/game.rs:869` und `:966` schreiben sie schon;
   `tools/analyze_game_log.py` kennt den Ausdruck NICHT, grep leer 2026-09-11),
   C das Endraster plus `scoring_tile_ids`, `round` und `players` aus `state`.
   Fortschrittszaehler mit `flush=True` (CLAUDE.md), Auswertung auf **Block-Ebene**
   (Blockgroesse 5).
2. **Selbsttest (par.6 Punkt 2, bindend):** das Werkzeug gegen die Claude-Logs laufen lassen; es
   muss dort A1, A2 und C exakt die Zahlen liefern, die in
   `PREREG_claude_play_interface.md` par.7 von Hand stehen -- unter anderem die A1-Tabelle aus
   g06/g07 (bei Stand > 0: 1,17 im Mittel, 7 Ziehungen in 6 Zuegen; bei Stand 0: 6,6, also 33 in
   5 Zuegen, Maximum 13). Weicht eine Zahl ab, wird nicht der Korpuslauf gestartet, sondern der
   Fehler gesucht.
   Befehl (Muster):
   `python -X utf8 -u tools/probes/corpus_behaviour_audit.py --logs evaluations/artifacts/claude_play --out evaluations/artifacts/corpus_behaviour_selftest.json`

**P2 -- Korpuslauf (par.6 Punkt 3)**

3. Lauf ueber den v29-Korpus, als Hintergrundaufgabe OHNE Pipe und OHNE Umleitung:
   `python -X utf8 -u tools/probes/corpus_behaviour_audit.py --data-dir data --pattern "selfplay_v28-b02-*.pkl" --block-size 5 --out evaluations/artifacts/corpus_behaviour_audit_v29.json`
   **Dauer:** unter 0,5 s je Partie (ANNAHME aus der Erfahrung mit `analyze_game_log.py`,
   par.4); bei 12.000 Partien also rund 1,5 h (ANNAHME, in `docs/measured_runtimes.md` steht
   fuer diese Sonde nichts). **Bei Abbruch:** der Lauf ist rein lesend und idempotent, er wird
   einfach wiederholt; bei OneDrive-Dateisperren (`os error 32`-Klasse) einen Wiederholversuch
   je Datei einbauen.

**P3 -- Arm C, Umfang (Nutzer-Entscheid par.8 Punkt 2)**

4. **Schritt "Zuschnitt registrieren und Nutzer fragen":** offen ist, ob Arm C nur auf dem
   damaligen Champion gefahren wird oder auf der Kette (v25/v26/v27, inzwischen auch v28), um zu
   sehen, ob die Plattenblindheit ueber die Generationen zu- oder abnimmt. Der Agent legt beide
   Varianten mit Kosten vor und waehlt nicht selbst.

### 4. Auswertung und Registrierung

- **Zahlen mit n, Grundmenge, Einheit** -- je Arm genau wie in par.2 festgelegt:
  A1 "n = alle Plattenplatzierungen mit mindestens einer Ziehung, Grundmenge Plattenplatzierungen
  je Seite und Runde, Einheit Ziehungen je Platzierung", getrennt fuer Stand 0 und Stand > 0
  VOR der ersten Ziehung;
  A2 "n = alle Partien des Korpus, Grundmenge Partien je Seite, Einheit Vorfaelle je Partie und
  Steine je Vorfall", aufgeschluesselt nach Musterreihe 0-5 und Runde;
  B "n = alle Korpuspartien, Grundmenge Seiten (zwei je Partie), Einheit Siege je Seite";
  C "n = alle Korpuspartien, Grundmenge Partien je Plattenkombination, Einheit Strukturen je
  Partie".
  **Der Rueckwaerts-Konfounder in Arm B ist benannt und behandelt** (par.2): nur Runde 1 gilt als
  Beleg, spaetere Runden werden getrennt ausgewiesen, aber nicht als Beleg verwendet.
- **Die sechs Standard-Kennzahlen** (CLAUDE.md): diese Sonde faehrt KEINE Arena; Reihen-,
  Spalten- und Strafleistenauslastung, Plattenpunkte, eigene Punkte und Margin kommen aus dem
  Korpus selbst (`tools/corpus_sanity_check.py` auf denselben Dateien) und werden im Bericht
  neben den drei Armen ausgewiesen. Was im konkreten Kontext fehlt, wird begruendet -- stilles
  Weglassen ist ein Regelbruch.
- **Registrierung in par.7**, Verdikt je Arm (par.6 Punkt 4); **Zeile-1-Kopf im selben Zug**
  nachziehen (auf ENTSCHIEDEN, sobald alle drei Arme ein Verdikt tragen), danach sofort
  `python tools/generate_prereg_index.py`.
- **STATUS.md Abschnitt 1** und `archive/history.md` fortschreiben.
- **Rueckwaerts-Pruefung**:
  `grep -rn "corpus_behaviour_audit\|Ziehsucht\|Null-Klammer\|score_clamp_incentive" evaluations/ docs/ tools/`
  -- betroffen sind mindestens `PREREG_claude_play_interface.md` par.7/par.9,
  `PREREG_dome_stack_information_sets.md` par.11 (Kanal 4), `PREREG_score_clamp_incentive.md`
  par.10/par.11 (dort wird ueber alle Partien gemittelt: 3,1 Gratis-Ziehungen je Partie und
  Seite bei 39 Prozent Partien mit Stand 0 -- diese Zahl ist NICHT bedingt auf den Zustand und
  darf mit A1 nicht verrechnet werden), `PREREG_long_row_payoff.md` (Arm B).
- **Laufzeit-Zeile** in `docs/measured_runtimes.md` (Sondenlauf ueber n Partien, 1 Thread).
- **Elo-Register: nichts.** par.5 schliesst einen Elo-Knoten ausdruecklich aus.

### 5. Stopp-Punkte fuer den Nutzer

- **Umfang von Arm C** (par.8 Punkt 2): eine Generation oder die Kette. **Nutzer fragen.**
- **Jeder Folgeschritt aus den Zahlen** -- ein Suchfilter, ein Trainingsterm, ein Knopf -- ist
  ein eigener Arm mit eigener Vorregistrierung (par.5). Der Agent schlaegt vor, baut nicht.
- **Keine Loeschung** von Korpusdateien, auch nicht von Messmaterial, ohne pfadgenaue Freigabe.
- **Kein Push** ohne Anweisung.
- Sollte der Selbsttest (Schritt 2) abweichen, ist das ein Stopp: entweder das Werkzeug oder die
  von Hand gerechneten Zahlen in `PREREG_claude_play_interface.md` par.7 sind falsch, und das
  gehoert vor dem Korpuslauf geklaert.

### 6. Abhaengigkeiten und Reihenfolge

**Vorher:** die v29-Erzeugung (Korpus muss existieren) und die Claude-Partien g02-g07 als
Selbsttest-Grundlage (liegen vor). **Reihenfolge im Begleitprogramm**
(`PREREG_v29_window.md` par.7 Punkt 2 und Punkt 4, erster Spiegelstrich): die Ziehsucht-Sonde,
die Neurechnung der Blindzieh-Stopp-Regel (`PREREG_stack_draw_reservation_rule.md` par.7) und
die Ein-Schritt-Bewertung der Zieh-Aktion (`PREREG_chance_nodes.md` par.14 Teil B1) bearbeiten
DENSELBEN Befund und laufen zusammen mit diesem Audit. **Danach:** das Zugklassen-Differential
(`PREREG_claude_play_interface.md` par.10) auf demselben Replay. Was traegt, geht ins v30-Rezept
(`PREREG_v29_window.md` par.8 Punkt 3).


## par.9 WERKZEUG GEBAUT und SELBSTTEST GRUEN (2026-09-13)

`tools/probes/corpus_behaviour_audit.py` liegt im Baum (Fahrplan Nr. 23, par.6 Punkte 1 und 2).
Der Korpuslauf (Punkt 3) steht weiter aus und kommt mit v29.

### Selbsttest gegen die Handzaehlung (par.6 Punkt 2)

Ueber alle sechs Claude-Partien, gegen `PREREG_claude_play_interface.md` par.7 und eine
unabhaengige Zaehlung der Logzeilen:

| Partie | Ziehungen | davon mit Endstand 0 | Zwangsraeumungen |
| --- | --- | --- | --- |
| g02 | 28 | 23 | 0 |
| g03 | 25 | 18 | 2 |
| g04 | 32 | 26 | 3 |
| g05 | 7 | 0 | 1 |
| g06 | 4 | 0 | 0 |
| g07 | 36 | 29 | 2 |

**Alle achtzehn Zahlen stimmen exakt.** Arm C ist im Log-Modus nicht pruefbar (er braucht das
Endraster, das nur im Record steht); dort liefert die Sonde ausdruecklich `null` statt still zu
schweigen.

**Dabei geklaert, warum par.7 fuer g02 "23 bei Stand 0" nennt und die Sonde 22 gratis zaehlt:**
die Grenzziehung bringt den Stand von 1 auf 0. Sie ENDET bei 0, kostet aber einen Punkt. Beide
Groessen werden jetzt getrennt ausgewiesen (`ziehungen_mit_endstand_null` und
`gratis_ziehungen`); die Handzaehlung meint die erste.

### Zwei Befunde aus dem Bau, beide am Korpus nachgezaehlt

**1. Der Punktestand ist bei 0 GECLAMPT.** Die Engine schreibt auch dann weiter "-1 Pkt", der
Stand bleibt 0 -- 66 von 324 Ziehzeilen in sechs Korpusdateien (n = 324 Ziehzeilen, Grundmenge
sechs Dateien, Einheit Zeilen). Wer den Stand vor einer Ziehung aus der Zeile selbst
zurueckrechnet (`total - delta`), haelt jede Gratis-Ziehung faelschlich fuer bezahlt und sieht
ausserdem nie eine Serie, die bei 0 STARTET -- sie sieht dort 1. Der Stand wird deshalb je Seite
laufend gefuehrt, mit Startstand 5.

**2. Im Self-Play heissen BEIDE Seiten "Netz".** Der Log unterscheidet sie nicht. Ein erster Wurf,
der ueber die NAMEN zaehlte, lieferte in Arm B in beiden Gruppen exakt 0,5 Siegquote -- bei 208
gegen 4792 Beobachtungen praktisch unmoeglich, und per Konstruktion: erben beide Seiten denselben
Sturz-Status, besteht jede Gruppe zur Haelfte aus Gewinnern. **Die exakte 0,5 war das Warnsignal,
nicht das Ergebnis.**

Der Record trennt die Seiten: er traegt `player`, und `state.players[player].score` stimmt mit dem
Endstand der neuen Ziehzeile ueberein (an einer Partie Zeile fuer Zeile nachgesehen). Die
Logfenster werden deshalb MIT ihrem Ursprungs-Record zusammengesetzt
(`join_overlapping_with_source`), die Seite kommt von dort. Im Log-Modus bleibt der Name der
Schluessel, dort sind die Namen verschieden.

**Folge fuer par.2 Arm A1:** die registrierte Zweiteilung (Stand 0 gegen Stand > 0 VOR der Serie)
hat im Korpus eine duenne Haelfte -- Serien starten selten bei 0, der Sturz passiert INNERHALB der
Serie. Genau das ist das Muster aus g07 ("fuenf bezahlt, dann Stand 0, dann weiter"). Die
Zweiteilung bleibt unveraendert stehen, ihre Duenne ist ein Befund; daneben weist die Sonde
bezahlte und gratis Ziehungen je Serie aus, plus die Ziehzahl nach Stand vorher.

### Was NICHT registriert wird

Die Zahlen aus den Probelaeufen ueber v28-Korpusdateien sind **Funktionsproben, kein Ergebnis**.
Der registrierte Lauf geht ueber den v29-Korpus (par.6 Punkt 3, Nutzer 2026-09-11), und die
Ergebnisse gehoeren dann in par.7.

## par.10 KORPUSLAUF ueber v29: Ergebnisse und Verdikte (2026-09-14)

Grundmenge: **12.007 Partien aus 1.201 Dateien** der v29-Erzeugung (`selfplay_v28-b02-*`),
Laufzeit 883 s bei einem Thread, 0,074 s je Partie. Auswertung auf Blockebene (Blockgroesse 5),
95-Prozent-Intervalle als Normalapproximation ueber die Bloecke.

### Arm C -- **VERDIKT: das Netz KONDITIONIERT auf die ausliegenden Platten**

Blockdifferenz "Struktur mit passender Platte minus ohne", je Seite gezaehlt:

| Zielstruktur | Platte | Differenz | 95-%-KI | Bloecke | |
| --- | --- | --- | --- | --- | --- |
| volle Spalten | 1 Vertikale Reihen | **+0,0723** | [+0,0487, +0,0960] | 1.970 | **schliesst 0 aus** |
| volle Eckplatten | 5 Eckplatten | **+0,0985** | [+0,0782, +0,1188] | 2.006 | **schliesst 0 aus** |
| farbenreiche Reihen | 7 Farbenreiche Reihen | **+0,0121** | [+0,0060, +0,0181] | 1.990 | **schliesst 0 aus** |
| leere Spezialfelder | 6 Spezialfelder | -0,0117 | [-0,0381, +0,0147] | 1.994 | enthaelt 0 |

**Drei von vier Zielstrukturen liegen ueber dem Rauschen, alle drei in die erwartete Richtung.**
Der Falsifikator aus par.2 ("unterscheiden sich die Raten nicht ueber das Rauschen hinaus,
konditioniert der Prior nicht auf die Platten") ist damit NICHT eingetreten. Das ist kein
Grenzfall: die Intervalle sind eng und liegen deutlich von der Null entfernt, und die vierte
Struktur zeigt dieselbe Richtung, nur schwaecher.

**Was das NICHT heisst** (par.2 sagt es selbst): es ist kein Beleg, dass ein plattenbedingter Kopf
hilft -- nur, dass der heutige Prior die Platten bereits liest. Der Beobachtungsbefund aus g02
(zwei volle Spalten ohne ausliegende Spaltenplatte) bleibt damit ein Einzelfall und kein Muster.

### Arm B -- **VERDIKT: erledigt, das Muster aus vier Partien haelt nicht**

Siegquote der Seite, die in RUNDE 1 auf 0 faellt: **0,4813** (n = 268 Seiten) gegen **0,5002**
(n = 23.746). Blockdifferenz **-0,0346 [-0,1031, +0,0339]** ueber 236 Bloecke -- das Intervall
enthaelt die Null deutlich. **Der Falsifikator aus par.2 ist eingetreten**: die Differenz liegt im
Rauschen, das Muster aus g02/g03/g04 (drei Stuerze, drei Niederlagen) wird nicht weiterverfolgt.

**Nachtrag 2026-12-24 (Nutzer: "Berichtigen"):** das Verdikt belegt "kein Unterschied nachgewiesen", nicht "kostet nichts".
Das Intervall schliesst nur einen Nachteil ueber rund zehn Prozentpunkte aus. An 1.268 Stuerzen aus 166 geloggten Arenen der
Entity-Linie (132.800 Bretter) betraegt die Differenz der Siegquote -0,082 (SE 0,013), also innerhalb des Intervalls oben.
Andere Netzlinie und Arena statt Self-Play; ein Zusammenhang, kein Eingriff. Herleitung:
`PREREG_claude_play_interface.md` par.15, Abschnitt "Abgleich mit `PREREG_corpus_behaviour_audit.md` Arm B".

### Arm A1 -- **VERDIKT: Richtung bestaetigt, Groessenordnung klar verfehlt**

| Stand vor der Serie | Ziehungen je Serie | 95-%-KI | n Serien |
| --- | --- | --- | --- |
| 0 | **1,68** | [1,62, 1,73] | 3.444 |
| > 0 | **1,45** | [1,44, 1,46] | 47.551 |

Die Intervalle ueberlappen NICHT -- bei Stand 0 wird mehr gezogen. **Aber die Vorab-Erwartung war
"bei Stand 0 zweistellig"** (par.2, aus n = 4 Partien); tatsaechlich sind es 1,68. Der Effekt ist
real und klein. Gratis-Ziehungen gibt es in **5.268 von 50.995 Serien (10,3 %)**, im Mittel 0,23
je Serie.

**Die Lehre steht schon in par.2 und bestaetigt sich:** eine Groessenordnung aus vier
Mensch-Partien traegt nicht in den Korpus. Die Richtung traegt, der Betrag nicht.

### Arm A2 -- **VERDIKT: Runden-Erwartung bestaetigt, Reihen-Erwartung WIDERLEGT**

1,59 Zwangsraeumungen je Partie (Median 1, Maximum 8) ueber 12.007 Partien.

| Runde | Vorfaelle | | Musterreihe | Vorfaelle |
| --- | --- | --- | --- | --- |
| 1 | 1 | | 1 | **4.109** |
| 2 | 720 | | 2 | **4.274** |
| 3 | 3.798 | | 3 | 2.399 |
| 4 | **10.420** | | 4 | 2.892 |
| 5 | 4.093 | | 5 | 2.066 |
| | | | 6 | 3.292 |

**Die Runden-Erwartung trifft** ("Vorfaelle haeufen sich in den Runden 4-5": 14.513 von 19.032,
also 76 Prozent). **Die Reihen-Erwartung trifft NICHT**: erwartet waren die Reihen 4 und 5,
tatsaechlich sind es die kurzen Reihen 1 und 2 (8.383 von 19.032, 44 Prozent), waehrend die Reihen
4 und 5 zusammen nur 4.958 tragen. Das ist ein eigener Befund und kehrt die Vermutung um: nicht
die langen Reihen bleiben liegen, sondern die kurzen werden geraeumt.

