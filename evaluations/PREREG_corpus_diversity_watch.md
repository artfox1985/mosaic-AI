<!-- STATUS: OFFEN | Frage: Woran merken wir je Generation, dass dem Korpus Vielfalt fehlt, bevor ein Vielfalt-Arm gebaut wird? | Beleg: vorregistriert 2026-12-25, nichts gebaut, nichts gemessen; drei netzfreie Groessen W1-W3 und die Robustheits-Sonde als W4 (par.3), Leseregel vor Sicht der Zahlen (par.5). -->
<!-- OFFEN: Auswertung `tools/probes/corpus_diversity_watch.py` bauen (par.4); Basislinie g2, g3, g4 rueckwirkend rechnen (par.6); Einbindung in /mosaic-generation-turnover, Nutzer-Freigabe (par.7); erster Einsatz am g5-Korpus ohne Ausflug-Klasse (par.2) -->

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
