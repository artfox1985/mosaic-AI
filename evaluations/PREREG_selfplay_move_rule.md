<!-- STATUS: OFFEN | Frage: Lernt das naechste Netz mehr, wenn das Self-Play den gespielten Zug nach der Gumbel-Regel waehlt (Zufall + Netz-Empfehlung + Suchwert) statt nur nach dem Suchwert? | Beleg: die Zuege selbst sind praktisch gleich gut, kein Gewinn (par.6); bis auf Weiteres bleibt der Suchwert. Als Naechstes werden zwei Saetze Self-Play-Partien direkt verglichen (par.8); die Lernwirkung selbst ist ungemessen (par.7). -->
<!-- OFFEN: Partienvergleich value gegen gumbel, 500 je Regel (par.8); nur bei bestandenem Vergleich ein Trainingspaar (par.7) -->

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
