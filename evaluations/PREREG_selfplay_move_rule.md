<!-- STATUS: ENTSCHIEDEN | Frage: Lernt das naechste Netz mehr, wenn das Self-Play den gespielten Zug nach der Gumbel-Regel waehlt (Zufall + Netz-Empfehlung + Suchwert) statt nur nach dem Suchwert? | Beleg: Nutzer-Entscheid: die originale Gumbel-Regel gilt ab der g5-Erzeugung (par.10). Kein messbarer Schaden, kein messbarer Gewinn: 500 gegen 500 Partien nicht unterscheidbar (par.9). Die Lernwirkung ist nicht gemessen. -->
<!-- OFFEN: keine -->

# Vorregistrierung: Zugwahl im Self-Play

## par.1 Anlass

Fund des Fachreviews (`PREREG_net_search_design_review.md` par.2 Nr. 2). Nutzer 2026-12-30: *"ok bereite die messung zur zugwahl vor"*.

Am Ende des Halbierens bleiben zwei Finalisten. Drei Regeln waehlen daraus:

| Name | Regel | Wo |
| --- | --- | --- |
| `value` | hoechster Suchwert | Self-Play, `tau_tiebreak_q` 2, g5-Rezept |
| `arena` | ln(Prior) + sigma(Suchwert) | Arena, GUI |
| `original` | Gumbel-Zufall + ln(Prior) + sigma(Suchwert) | Gumbel AlphaZero |

**Policy-Ziel und Suchwert der Stellung haengen nicht an der Regel**, sie stehen vorher fest. Die Regel bestimmt den gespielten Zug, damit den Verlauf der Partie, ihren Ausgang
(Wertziel, Gewicht 0,3 im g4-Rezept) und welche Stellungen im Korpus liegen.

## par.2 Vorgeschichte: warum heute nur der Suchwert zaehlt

Durchgesehen 2026-12-30 auf Rueckfrage des Nutzers (*"vielleicht hatte es einen grund dass wir nur den suchwert verwenden (zb spaltenbau)"*): Preregs, `docs/`, `archive/history.md`.

1. **Zufall in der Zugwahl kostete den Spaltenbau** (`PREREG_search_path_remeasurements.md`, Messung 3-V; Netz v24-b06, 100 Sims, 200 Partien je Punkt): volle Spalten je Seite 0,195 mit
   Ziehung nach Besuchen, 0,5325 ganz ohne; monoton ueber vier Punkte. Die Vielfalt litt nicht: 399 von 400 Endbrettern verschieden (Punkt 12), 400 von 400 mit Ziehung. Darum
   `tau_argmax_from_move` 1. Das war Ziehung nach Besuchen unter ALLEN Kandidaten, nicht der Gumbel-Zufall unter zwei Finalisten; wie weit es uebertraegt, ist ungemessen.
2. **Danach entschied bei Gleichstand der erste Eintrag**, also Gumbel-Zufall plus Prior OHNE Suchwert (`docs/pitfalls.md`). `value` schlug das mit 0,755 [0,715; 0,795]
   (200 Partien, v34-b01, 100 Sims) und baute 1,09 gegen 0,85 volle Spalten je Seite (`PREREG_asymmetric_selfplay.md` par.5e3). Fast gleich gut war "meiste Besuche, dann Suchwert"
   (0,745 [0,690; 0,800]).
3. **Die Gumbel-Regel MIT Suchwert stand als Frage in par.5e, war aber kein Arm.** Kein Vergleich von `arena` oder `original` in der Erzeugung gefunden. Der Spaltenbau steht als Grund
   fuer das Abschalten der Ziehung da, nicht als Grund gegen diese Regel.
4. **Weniger Gewicht fuer den Suchwert half den Spalten nicht:** `c_scale` 0,36 ergab 0,5000 gegen 0,5150 (`PREREG_gumbel_c_scale_arm.md` par.5, 2D-Netz).

**Folge:** `original` holt einen Teil des Zufalls zurueck, der teuer war, und Abwechslung war kein Mangel. Abwechslung allein ist darum hier KEIN Grund fuer einen Wechsel.
Gegen `value` spricht nur der moegliche Fluch des Gewinners (HERLEITUNG): von zwei verrauschten Werten gewinnt oefter der zufaellig ueberschaetzte. Das misst par.3.

## par.3 Messung: gepaart nach derselben Suche

- **Werkzeug:** `tools/probes/selfplay_move_rule_probe.py`. Die Regeln verbrauchen keinen Suchzufall, darum werden alle drei aus EINER Suche abgelesen. Noetig ist ein Wheel, dessen
  `net_search_state_json_trace` den Gumbel-Zufall an der Wurzel einschalten kann (`root_noise`, aus = Bestand).
- **Netz und Suche:** Erzeuger g4-b20s2 mit `models/g5_generation.spec.json`, also der g5-Erzeugung.
- **Simulationen** wie in der Erzeugung je Knotenart (565 / 64 / 96 / 200 / 400, Runde 5: 400), Teilzuege sind eigene Entscheide.
- **Grundmenge:** Drafting-Entscheide mit mehr als einem Zug aus der g4-Validierung, 400 je Runde, je Partie und Runde hoechstens einer. **Einheit** Entscheid, Intervalle ueber
  Partien. Die Partien stammen vom Vorgaenger-Erzeuger g3-b31s1; Partien von g4 liegen noch nicht vor.
- **Zwei Suchen je Stellung** mit verschiedenem Zufall.
- **Groessen**, je Runde, je Knotenart und gesamt:
  (a) `differs`: Anteil, in dem die Regel einen anderen Zug waehlt als `value`;
  (b) `gain`: Gewinn gegenueber `value` in Siegwahrscheinlichkeit, 0 bei gleichem Zug. Richter ist eine Suche mit 2.260 Simulationen (4 x 565, die Zahl des Hauptentscheids) auf beiden Folgestellungen, gleicher Seed;
  (c) `optimism`: Suchwert des gewaehlten Zugs minus Urteil des Richters, nur wo die Regeln uneinig sind. Zeigt, wie gut der Wertkopf gerade dort liegt;
  (d) `varies`: Anteil der Stellungen, in denen die zwei Suchen verschiedene Zuege ergeben (Abwechslung).
- **Nicht bewertbar:** Folgestellungen ohne weiteres Drafting (Rundenende). Sie werden gezaehlt und fehlen in (b).
- **Grenzen:** Der Richter nutzt dasselbe Netz; einen Fehler, den der Wertkopf bei jeder Tiefe macht, sieht er nicht. Und keine der Groessen sagt, was das naechste Netz daraus lernt.
- **Ablauf:** Probelauf `--per-round 5 --workers 2` prueft nur das Werkzeug, danach der Hauptlauf.
- **Berichtigt nach zwei Probelaeufen, vor dem Hauptlauf (2026-12-30):** (1) Zuege gleichen Namens (nur andere Mondreihenfolge) liessen Suchen ausfallen, 16 von 50; (2) der
  Einstieg las die exakten Felder nicht und suchte darum ohne eigene Teilzuege; (3) er rechnete ueberall mit 400 Simulationen. Die Zahlen dieser Probelaeufe zaehlen nicht.
- **Sechs Standard-Kennzahlen:** entfallen, es werden keine Partien gespielt.

## par.4 Leseregel (vor dem Lauf)

Je Herausforderer (`arena`, `original`), gepoolt ueber die Runden:

1. **`gain` ganz ueber 0:** weiter zu par.5. Noch kein Vorschlag fuers Rezept, denn Spalten sieht diese Messung nicht.
2. **`gain` enthaelt 0 oder liegt darunter:** `value` bleibt, Verdikt negativ. `varies` und `optimism` werden berichtet, entscheiden aber nichts.

Bestehen beide, gehen beide in par.5.

## par.5 Zweite Stufe, nur nach Fall 1: Partien mit Spalten als Waechter

Anordnung wie `PREREG_asymmetric_selfplay.md` par.5e1: Self-Play im Erzeugungsrezept, eine Seite je Partie mit dem Herausforderer, die andere mit `value`. Eine Arena taugt nicht, sie
laeuft nie durch diese Zugwahl. Bericht mit allen sechs Standard-Kennzahlen. **Vorschlag fuers Rezept nur, wenn** die Siegquote des Herausforderers ganz ueber 0,50 liegt UND kein
Verlust an vollen Spalten je Seite nachweisbar ist (Intervall der Differenz nicht ganz unter 0). Der Wechsel bleibt ein Nutzer-Entscheid.

Dafuer braucht die Engine die Regeln als weitere Werte von `tau_tiebreak_q` und eine Einstellung je Seite; beides ist NICHT gebaut (der fruehere Seitenknopf ist ausgebaut). Die
Partienzahl wird vor dem Bau hier eingetragen.

## par.6 Ergebnis (2026-12-30)

Artefakt `evaluations/artifacts/selfplay_move_rule.json`: 2.000 Entscheide (400 je Runde), 0 Suchen ausgelassen, 7 Uneinigkeiten nicht bewertbar (Rundenende), 2.312 s mit 12 Prozessen,
GEBREMST (kleine Sonden und zehn Arena-Partien daneben). Einheit Entscheid, `gain` in Prozentpunkten Siegchance, Intervalle 95 Prozent ueber Partien.

| Regel gegen `value` | anderer Zug | `gain` | `varies` minus `value` |
| --- | --- | --- | --- |
| `arena` | 14,0 % [12,7; 15,3] | +0,01 [-0,02; +0,03] | -4,7 Punkte [-6,0; -3,3] |
| `original` | 19,7 % [18,3; 21,1] | -0,04 [-0,07; -0,01] | +10,7 Punkte [+8,8; +12,5] |

- **Verdikt nach par.4 Nr. 2, beide Herausforderer negativ:** `value` bleibt, Stufe 2 (par.5) entfaellt, die Engine-Regeln werden nicht gebaut.
- **In keiner Runde** liegt ein `gain` ganz ueber 0. Je Knotenart (nur Beschreibung, sechs Vergleiche ohne Korrektur): bei der Kuppeldrehung sind beide Regeln schlechter
  (`arena` -0,14 [-0,19; -0,08], `original` -0,34 [-0,42; -0,27], n = 218); beim Hauptzug liegt `arena` bei +0,04 [+0,00; +0,07], n = 1.336.
- **Der Suchwert ist dort, wo die Regeln uneinig sind, nicht zu hoch** (`optimism` -0,51 Prozentpunkte [-0,71; -0,30], n = 726 Suchen, alle drei Regeln negativ): kein Hinweis, dass
  die Wahl nach dem hoechsten Suchwert vor allem Ueberschaetzungen trifft. Der Richter nutzt dasselbe Netz (par.3, Grenzen).
- **Abwechslung:** zwei Suchen derselben Stellung ergeben bei `value` in 21,2 Prozent verschiedene Zuege, bei `original` in 31,8. Das zaehlt nach par.4 nicht als Grund.

## par.7 Was par.6 NICHT beantwortet (Nutzer 2026-12-30)

*"die frage ist ob sie fuers self play was bringt."* Die Messung vergleicht einzelne Zuege nach dem Urteil desselben Netzes. `gain` von -0,04 Prozentpunkten ist statistisch von 0 verschieden,
fuer die Spielstaerke aber praktisch null. Was ein Netz aus Partien der einen oder anderen Regel LERNT, sagt sie nicht.

- **Dafuer:** mehr Abwechslung (31,8 statt 21,2 Prozent verschiedene Zuege bei zwei Suchen derselben Stellung).
- **Dagegen:** Zufall in der Zugwahl kostete frueher Spalten, und Vielfalt war kein Mangel (par.2).
- **Beantworten koennte es nur** ein Paar von Erzeugungen, eine je Regel, je ein Training darauf und eine Arena der beiden Netze. Nicht gebaut (par.5, letzter Absatz), nicht beauftragt.

## par.8 Direkter Vergleich der Self-Play-Partien (festgelegt 2026-12-30, vor der Erzeugung)

*"ich denk das geht auch anders. du kannst die self plays ja schon miteinander vergleichen"* (Nutzer 2026-12-30). Zwei Saetze Partien, die sich nur in der Zugwahl unterscheiden.

- **Bau:** `tau_tiebreak_q` 3 spielt die Spitze der letzten Halbierung (`Node::halving_best`): Gumbel-Rauschen der Wurzel + ln(Prior) + sigma(Q). Kein zusaetzlicher Zufall, Policy-Ziel
  unveraendert. 0 und 2 bleiben, wie sie sind.
- **Erzeugung:** `models/selfplay_move_rule.recipe.json`, Klassen `value` (2) und `gumbel` (3), je 500 Partien, gleicher Basis-Seed 20560000, sonst die Form der g5-Klasse `s1-policy`
  (g4-b20s1, Weg C). Eigene Ordner unter `data/probe_move_rule/`. Das ist keine g5-Erzeugung und geht in kein Trainingsfenster.
- **Auswertung:** `tools/probes/move_rule_corpus_compare.py`: die sechs Standard-Kennzahlen je Seite und die Vielfalt (W1 bis W3 des Vielfalt-Waechters), Differenz gumbel minus value,
  Intervall ueber Dateien zu 10 Partien.
- **Leseregel:**
  1. Volle Spalten je Seite ODER Punkte je Seite deutlich schlechter (95-Prozent-Intervall ganz unter 0): die Gumbel-Regel scheidet aus, `value` bleibt.
  2. Sonst, wenn die Vielfalt der Bretter (W3a `slots`, Runden 2 bis 4) in mindestens zwei der drei Runden deutlich steigt: ein Trainingspaar lohnt sich, Vorschlag an den Nutzer.
  3. Sonst: `value` bleibt, der Schalterwert 3 wird ausgebaut.
- **Was der Vergleich nicht kann:** er zeigt Niveau und Abwechslung der Partien, nicht, ob ein Netz daraus mehr lernt.
- **Kosten (Schaetzung aus dem g5-Probe-Chunk, 4,43 s je Partie exklusiv):** rund 40 Minuten je Satz, neben einem Training auf der Karte mehr.

## par.9 Ergebnis des Partienvergleichs (2026-12-30)

Artefakt `evaluations/artifacts/move_rule_corpus_compare.json`: je 500 Partien, 50 Dateien je Regel, gleicher Basis-Seed. Differenz gumbel minus value, 95-Prozent-Intervall ueber Dateien.

| Groesse, je Seite und Partie | `value` | `gumbel` | Differenz |
| --- | --- | --- | --- |
| Punkte | 68,44 | 68,01 | -0,44 [-1,96; +1,08] |
| volle Spalten | 1,229 | 1,207 | -0,022 [-0,080; +0,036] |
| Spalten mit mindestens 3 / 4 | 3,384 / 2,331 | 3,406 / 2,332 | +0,022 / +0,001, beide mit 0 im Intervall |
| volle Reihen; Fuellung der Reihen | 0,231; 3,112 | 0,223; 3,117 | -0,008; +0,004, beide mit 0 im Intervall |
| Strafleiste, Steine | 5,278 | 5,312 | +0,034 [-0,146; +0,214] |
| Abstand der Endstaende, Betrag | 15,50 | 15,96 | +0,47 [-1,15; +2,09] |
| Punkte je Wertungsplatte, k0 bis k7 | siehe Artefakt | siehe Artefakt | alle acht mit 0 im Intervall |
| Vielfalt der Bretter, W3a `slots` Runde 2 | 0,172 | 0,160 | -0,012 [-0,054; +0,030] |
| dieselbe, Runde 3 | 0,252 | 0,206 | -0,046 [-0,091; -0,001] |
| dieselbe, Runde 4 | 0,216 | 0,188 | -0,028 [-0,061; +0,005] |

- **Verdikt nach par.8 Nr. 3: `value` bleibt, der Schalterwert 3 ist ausgebaut** (Engine, `self_play.py`, Rezeptklasse `gumbel`; Einbau: Commit `bf6d2818`). Kein Trainingspaar.
- **Die groessere Streuung einzelner Zuege aus par.6 kommt auf den Brettern nicht an.** Von den uebrigen Vielfaltsgroessen ist W2 kleiner (1,506 gegen 1,429, -0,076 [-0,126; -0,027]), der Rest
  nicht unterscheidbar. Bei rund 30 verglichenen Groessen ohne Korrektur ist ein einzelner Ausreisser zu erwarten; zu lesen ist nur: kein Hinweis auf mehr Abwechslung.
- **Grenze:** nicht unterscheidbar heisst nicht gleich; bei den Punkten schliesst die Messung einen Unterschied bis rund 2 Punkte nicht aus.
- **Ablauf:** der zweite Satz brach beim ersten Start vor der ersten Partie ab, weil `selfplay_knobs.py` den Wert 3 noch nicht kannte; danach vollstaendig.
- **Laufzeit:** 2.068 s und 2.164 s (4,14 und 4,33 s je Partie), 10 Threads, GEBREMST durch das Training auf der Karte.

## par.10 Nutzer-Entscheid: originale Gumbel-Regel im Self-Play (2026-12-30)

*"warum hast du die echte gumbel suche ausgebaut wenn sie korrekter ist aber keinen schaden anrichtet?"*, danach *"bau es um aufs original im self play."* Der Entscheid geht dem Verdikt aus par.9 vor.

- **Umgesetzt:** Schalterwert 3 von `tau_tiebreak_q` ist wieder in der Engine, in `self_play.py` und in `selfplay_knobs.py`; `models/entity_g5_generation.recipe.json` setzt ihn in allen Klassen.
- **Unveraendert:** Policy-Ziel und Suchwerte (par.1), der Default 0 des Knopfs, die Rezepte bis g4 (sie beschreiben erzeugte Korpora), Arena und GUI (Regel `arena`, ohne Zufall).
- **Nicht gemessen und beim Lesen von g5 zu beachten:** ob ein Netz daraus mehr lernt. g5 unterscheidet sich von g4 damit auch in der Zugwahl; ein Unterschied zwischen beiden Generationen
  laesst sich nicht allein den uebrigen Aenderungen zuschreiben.
