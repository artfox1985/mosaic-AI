<!-- STATUS: OFFEN | Frage: Woran merken wir je Generation, dass dem Korpus Vielfalt fehlt, bevor ein Vielfalt-Arm gebaut wird? | Beleg: W1-W3 gebaut, Basislinie g2-g4 gerechnet (par.9): g4 gegen g3 keine Warnung, kein Zeichen in beiden Seeds; die Policy-Ziele in Runde 1 sind unter S deutlich schaerfer (0,53 gegen 0,64-0,71 nats), das ist allein kein Symptom. W4 nicht gerechnet. -->
<!-- OFFEN: erster Einsatz am g5-Korpus ohne Ausflug-Klasse (par.2, Ablauf /mosaic-generation-turnover Schritt 7b) -->

# Vorregistrierung: Vielfalt-Waechter je Generation

**Angelegt 2026-12-25** auf Nutzer-Auftrag (*"der wächter je generation ist gut"*, dann *"Ja, vorregistrieren"*).

## par.1 Anlass

Die Vielfalt-Arme der Entity-Linie haben keinen Nutzen nachgewiesen. Der Ausflug entfaellt ab g5 (`PREREG_entity_g4_experiment_plan.md` par.12i).
Der Nutzen von Weg C ist ungemessen (par.12j dort). Gewichtung nach Ueberraschung (`PREREG_policy_surprise_weighting.md`) und gezieltes
Abzweigen (`PREREG_targeted_branching.md`) sind entschieden negativ. Die Robustheit auf fremden Stellungen zeigt kein Problem
(`PREREG_foreign_position_baseline.md`).

Damit fehlt ein SYMPTOM, gegen das ein weiterer Vielfalt-Arm gebaut werden koennte. Gemessen wird es heute auch nicht fortlaufend.

Gelesen am 2026-12-25 im Code: die Erzeugung ist bis auf die Gumbel-Zufallswerte an der Wurzel deterministisch.
- Alle Erzeugungsrezepte setzen `tau_argmax_from_move: 1`, also argmax ab dem ersten Halbzug (`self_play.py:620`).
- Aktiv ist die Gumbel-Suche (`USE_GUMBEL_SEARCH`, `engine/src/net_mcts/gumbel.rs:235`); Dirichlet-Rauschen gibt es nur im PUCT-Pfad.
- Die Partien streuen also nur durch das Steinziehen, Weg C und die Gumbel-Werte.

Fallen davon Teile weg, wie der Ausflug ab g5, soll der Waechter es zeigen.

## par.2 Benannter Nutzniesser

Der erste Einsatz ist der **g5-Korpus ohne Ausflug-Klasse**. Er beantwortet, ob die Streuung gegenueber g4 faellt, wenn die Rechenzeit des
Ausflugs in gewoehnliche Partien geht. Danach laeuft der Waechter je Generation einmal nach der Korpus-Abnahme, vor dem Training.

## par.3 Groessen

Grundmenge je Generation: die Partien der Klasse policy des Generationsfensters, je Erzeuger-Seed getrennt. Ausflugszweige und
Wuerfel-Klasse zaehlen nicht mit, damit sich ihr Wegfall nicht als Vielfaltsverlust der Hauptlinie tarnt. Weg-C-Partien zaehlen mit:
sie SIND die Hauptlinie der Klasse.

| Nr. | Groesse | n | Einheit | schlechte Richtung |
| --- | --- | --- | --- | --- |
| W1 | Entropie der Policy-Ziele (`target_audit.entropy_nats`), je Runde 1-5 | Drafting-Entscheide mit mehr als einer legalen Aktion | nats je Entscheid | faellt |
| W2 | Eroeffnungs-Streuung: Entropie der Zielreihe (Reihe 1-5 oder Strafleiste) der ersten zwei Drafting-Zuege je Spieler | Partien x Spieler | nats je Zug | faellt |
| W3 | Endbrett-Streuung: Anteil verschiedener Endwand-Belegungen, dazu Entropie des Profils der vollen Spalten (welche Spalten voll) | Partien x Spieler | Anteil, nats je Brett | faellt |
| W4 | Robustheitsabstand: Wertfehler-Aufschlag auf Tessa-Stellungen (F3) minus Generationsabstand D_gen, Sonde aus `PREREG_foreign_position_baseline.md` | bis 2.000 Stellungen | Brier je Stellung | steigt |

**Warum diese vier:**
- W1 misst, ob die Ziele schaerfer werden. Das kann Fortschritt sein oder Verarmung; allein ist W1 deshalb kein Symptom (par.5).
- W2 misst die Eroeffnungs-Streuung unabhaengig von den zufaelligen Farben der Fabriken.
- W3 misst die Breite der Spielplaene, auf denen das Netz trainiert.
- W4 ist die eigentliche Folge fehlender Vielfalt, also schlechtere Werte auf fremdem Spiel. Er ist aber teuer: 15.359 s auf der zweiten
  Maschine im Lauf vom 2026-12-24.

W1-W3 brauchen kein Netz und lesen nur Records. W4 braucht Netz und Referenzsuche.

**Nicht aufgenommen:**
- Der Anteil verschiedener Stellungen: bei Zufallsziehung der Fabriken ist fast jede Stellung nach dem ersten Zug einmalig. Die Zahl
  waere immer nahe 1 und damit blind.
- KL(Suchziel || Prior): sie trennt Information nicht von Rauschen (Einpass-Befund, par.12i dort).

## par.4 Bau

Geplant ist `tools/probes/corpus_diversity_watch.py`:
- Eingabe ist eine Liste von Korpusdateien je Generation und Seed. Der Code von `target_audit.entropy_nats` wird wiederverwendet.
- Datei-Bootstrap mit 1.000 Ziehungen gibt 95-Prozent-Intervalle.
- Ein Artefakt mit `laufzeit`-Block und Fortschrittszaehler mit `flush=True`.
- Welche Record-Felder Zielreihe und Endwand tragen, wird beim Bau im Code nachgelesen und hier nachgetragen.

W4 bleibt die bestehende Sonde, mit dem Erzeuger der neuen Generation, und laeuft auf der zweiten Maschine.

Die Kosten von W1-W3 sind nicht gemessen. HERLEITUNG: Records einer Datei zu laden dauert 1,2-1,6 s (gemessen 2026-12-24 an einer
Datei mit 2.038 Records). Eine Stichprobe von 200 Dateien je Seed kostet damit Minuten.

## par.5 Leseregel (vor Sicht jeder Zahl)

Handwerte als Schwellen sind ausgeschlossen. Der Massstab ist die Streuung, die schon gemessen vorliegt.

1. **Zeichen je Groesse:** der Wert von Generation n liegt in der schlechten Richtung ausserhalb des 95-Prozent-Intervalls von
   Generation n-1. Das muss in BEIDEN Erzeuger-Seeds gelten.
2. **Symptom = Warnung:**
   - Entweder zeigt W4 ein Zeichen. W4 ist die Folge, um die es geht.
   - Oder mindestens zwei von W1-W3 zeigen ein Zeichen in derselben Generation.
   - W1 allein ist kein Symptom, weil schaerfere Ziele auch Lernfortschritt sein koennen.
3. **Folge einer Warnung:** zuerst W4, falls nicht schon gerechnet. Ein Vielfalt-Arm wird erst vorregistriert, wenn W4 das Zeichen traegt.
   Ohne Warnung wird kein Vielfalt-Arm gebaut.
4. Die rueckwirkende Basislinie (par.6) legt nur Intervalle fest, keine Schwellen. Faellt in ihr schon ein Zeichen, wird es
   berichtet und nach Regel 2 gelesen.

## par.6 Basislinie

Rueckwirkend auf g2, g3 und g4, je Klasse policy, je Seed. Danach steht fuer g5 der Vergleich mit g4.

Grenze: die Suchform wechselt zwischen den Generationen (g3 Einpass, g4 S). Ein Zeichen zwischen g3 und g4 kann von der Suchform kommen
statt vom Korpus. Das wird beim Lesen der Basislinie benannt, nicht herausgerechnet.

## par.7 Einbindung

Der Waechter soll nach der Korpus-Abnahme und vor dem Netz-Audit in den Ablauf `/mosaic-generation-turnover`. Die Aenderung des Skills
wartet auf Nutzer-Freigabe, sobald der Bau steht.

## par.8 Bau und Aenderungen VOR der Basislinie (2026-12-25)

Gebaut: `tools/probes/corpus_diversity_watch.py`. Gesehen vor dieser Festlegung war nur ein Probelauf an je 4 Dateien (40 Partien) von g2
und g4-s1, zur Pruefung der Felder; keine Basislinie.

- **Felder (im Code gelesen):** W2 liest `played_action.row` der Records mit `type` `stone` (Strafleiste `row` -1,
  `engine/src/execution.rs:367`, Musterreihen 0-5). W3 liest `state.players[i].dome_grid` (3 x 3 Plaetze, je Platz 4 Felder mit
  `filled`), Spalte = 2 * Platzspalte + Feldindex mod 2 wie `tools/probes/column_build_structural_probe.py`.
- **AENDERUNG W3:** der "Anteil verschiedener Endwand-Belegungen" ist blind. Schon die Feinheit `plates` am Rundenanfang ist im
  Probelauf an 40 Partien in jeder Runde zu 100 Prozent distinkt, die volle Belegung erst recht. W3 wird darum:
  - W3a: der Anteil verschiedener Kuppelbretter am Rundenanfang, Feinheit `slots` (welche Plaetze belegt), je Runde 2-5. Code aus
    `tools/probes/generation_probe_report.canon_board`. Der Anteil haengt an n, darum wird er in jeder Gruppe an Teilstichproben
    gleicher Dateizahl (20 Dateien, 1.000 Ziehungen ohne Zuruecklegen) gerechnet. `plates` wird mitberichtet.
  - W3b: unveraendert die Entropie des Profils voller Spalten, am letzten Record der Partie. Dort kann die letzte Belegung der Runde 5
    noch fehlen; das trifft jede Generation gleich.
- **Bestand der Korpora:** vom g2-Korpus (Klasse `g1-b58-policy`, ein Seed) liegen noch 40 der 200 Fensterdateien vor, von g3 je
  rund 250 der 1.100 je Seed, von g4 alle. Stichprobe je Gruppe hoechstens 200 Dateien, fester Seed. g2 hat nur einen Seed; Regel 1
  aus par.5 (beide Seeds) ist fuer g2 nicht anwendbar, g2 dient nur als Verlauf.

## par.9 ERGEBNIS Basislinie (2026-12-25)

Artefakt `evaluations/artifacts/corpus_diversity_watch_baseline.json`. Grundmenge je Gruppe: 200 Dateien (2.000 Partien) der Klasse
policy, bei g2 alle 40 vorhandenen (400 Partien). Intervalle 95 Prozent, Datei-Bootstrap 1.000; W3a an Teilstichproben von 20 Dateien.

| Groesse (Einheit) | g2 | g3-s1 | g3-s2 | g4-s1 | g4-s2 |
| --- | --- | --- | --- | --- | --- |
| W1 alle Runden (nats je Entscheid) | 0,539 | 0,539 [0,534; 0,543] | 0,519 [0,514; 0,524] | 0,514 | 0,526 |
| W1 Runde 1 | 0,652 | 0,715 [0,712; 0,718] | 0,637 [0,634; 0,640] | 0,534 | 0,544 |
| W1 Runde 3 | 0,497 | 0,468 [0,460; 0,475] | 0,462 [0,454; 0,469] | 0,508 | 0,524 |
| W2 Zielreihe erste Zuege (nats je Zug) | 1,012 | 0,999 [0,980; 1,018] | 1,074 [1,053; 1,092] | 1,170 | 1,194 |
| W3a belegte Plaetze, Anteil distinkt, Runde 2 | 0,146 | 0,178 [0,150; 0,210] | 0,176 [0,145; 0,210] | 0,220 | 0,238 |
| W3a Runde 4 | 0,226 | 0,260 [0,225; 0,295] | 0,246 [0,210; 0,285] | 0,262 | 0,294 |
| W3b Profil voller Spalten (nats je Brett) | 1,330 | 1,347 [1,333; 1,360] | 1,341 [1,325; 1,355] | 1,326 | 1,325 |

**Lesung nach par.5, g4 gegen g3:**
- W1 ueber alle Runden: g4-s1 liegt unter dem Intervall von g3-s1, g4-s2 ueber dem von g3-s2. Kein Zeichen.
- W1 Runde 1: in beiden Seeds deutlich schaerfer. Das waere ein Zeichen, aber W1 zaehlt allein nicht (par.5 Regel 2). Erklaerung offen;
  die naheliegende ist der Wechsel der Suchform von Einpass (g3) auf S (g4), den par.6 als Grenze benennt. In Runde 3 geht W1 umgekehrt.
- W2: in beiden Seeds hoeher, also besser. W3a: gleich oder hoeher.
- W3b: g4-s1 liegt knapp unter dem Intervall von g3-s1 (-0,02 nats), g4-s2 im Intervall von g3-s2. Kein Zeichen.
- **Verdikt der Basislinie: keine Warnung.** Kein Hinweis, dass dem g4-Korpus Vielfalt fehlt.

Nebenbefund: W3a ist in Runde 5 blind, alle Bretter sind dort am Rundenanfang voll belegt (Anteil 0,005 = 1 von 200 in jeder Gruppe);
massgeblich sind die Runden 2-4. Laufzeit 1.148 s einkernig (0,137 s je Partie), Maschine nicht exklusiv geprueft.

## par.10 Zaehlregel im Code und Einbindung (2026-12-25, nach der Basislinie, vor jedem g5-Wert)

Der Nutzer hat die Einbindung freigegeben (*"Ja, einbinden"*). Die Lesung aus par.5 ist jetzt im Skript (`--compare`, `--pairs`)
festgelegt. Wo par.5 offen liess, wie eine Groesse mit mehreren Runden zaehlt, gilt:
- W1: Schluessel `w1_alle` (alle Runden). Die Runden einzeln werden nur berichtet.
- W2: `w2`.
- W3a: Zeichen, wenn mindestens zwei der Runden 2-4 (`w3a_halb.slots.R2` bis `R4`) unter dem Intervall der Vorgeneration liegen.
  Runde 5 ist blind (par.9).
- W3b: `w3b`.
- Eine Groesse zaehlt nur, wenn sie in ALLEN Seed-Paaren ein Zeichen zeigt.
- Warnung ohne W4: mindestens zwei Zeichen unter W2, W3a und W3b, oder eines davon zusammen mit W1.

Gegenprobe: auf der Basislinie g4 gegen g3 liefert der Code dasselbe wie die Lesung von Hand in par.9. Einzelzeichen in g4-s1 sind W1
und W3b, in g4-s2 keines; also keine Warnung.

Diese Festlegung fiel NACH Sicht der Basislinie, aber vor jedem g5-Wert. Sie kann die Basislinie nicht mehr kippen: dort ist in
keiner Groesse ein Zeichen in beiden Seeds.

Einbindung: neuer Schritt 7b in `.claude/skills/mosaic-generation-turnover/SKILL.md`, nach der Korpus-Abnahme und vor dem Netz-Audit
(Schritt 8). Verglichen wird gegen das Artefakt der Vorgeneration, darum braucht der Waechter deren Dateien nicht.