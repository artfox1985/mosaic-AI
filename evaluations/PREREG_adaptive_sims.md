<!-- STATUS: OFFEN | Frage: Spielt die Entity-Linie bei gleichem Sims-Budget je Partie staerker, wenn die Suche ihr Budget je Entscheid selbst verteilt (mehr Sims, wo Suche und Netz auseinanderliegen), statt einer festen Zuteilung je Knotenart? | Beleg: registriert 2026-12-01; das fruehe Suchende bei klaren Zuegen ist gebaut (Default aus) und nicht gemessen (par.7a); den Aufschlag der vierfachen Suche nach dem Vorsprung zu sparen, faellt durch (par.7c); die Umverteilung ist nicht gebaut; die Abweichungsmessung der Vorstufe ist gelaufen (PREREG_entity_search_generations.md par.6b). -->
<!-- OFFEN: Messplan fuer die Arena dem Nutzer vorlegen (par.7a); Vor einem Bau Konzentration und Vorhersagbarkeit der Diskrepanz mit dem dann aktuellen Netz messen (par.5); Voraussetzungen par.5 pruefen; Idee Umschichten zwischen den Runden (par.6) wieder vorlegen -->
# Adaptive Sims: festes Budget je Partie, Verteilung durch die Suche

## par.1 Auftrag

Nutzer 2026-12-01: *"nimm die adaptive sims idee als eigenen ast auf fuer spaetere generationen.
vielleicht sogar eigene prereg. dann geben wir nur ein sim budget vor und gehen mehr in richtung
autotuning"*.

Ziel: statt die Sims je Runde oder je Knotenart von Hand zu setzen, gibt die Spec nur ein Budget je
Partie (oder je Runde) vor; die Suche entscheidet je Entscheid, wie viel davon sie verbraucht.

## par.2 Ausgangslage (gelesen 2026-12-01)

- **Feste Zuteilungen in der Entity-Linie** (`PREREG_entity_search_generations.md`): Sims je Runde
  50/150/700/700 verlor rund 3 Punkte je Partie, vor allem durch die flache Suche der
  Hauptentscheide in Runde 1-2 (par.10.18); Sims je Knotenart (Hauptentscheid 565, Rotation 64,
  Mondreihenfolge 96, Stapel 200) war neutral, 114:116, und ist seither Standard der Linie (par.4d,
  par.10.20). Folgerung dort: Teilknoten mit wenigen Optionen brauchen wenig Sims; mehr Tiefe am
  Hauptentscheid brachte bei g1 nichts.
- **Vorgeschichte im 2D-Zeitalter:** ein adaptives Halving-Budget wurde nie gebaut, weil die
  Familie der Wurzel-Regler wiederholt H0 lieferte (`PREREG_prior_blind_spot.md` um Z. 172-176);
  Playout Cap Randomization (KataGo) war gebaut und im A/B negativ
  (`PREREG_start_position_seeding.md` um Z. 475-478, Verweis auf
  `RESEARCH_alphazero_improvements_2026-08-01.md`). Beides galt fuer andere Netze und ein anderes
  Ziel (Trainingsdaten statt Spielstaerke bei festem Budget) und ist nicht direkt uebertragbar.
- **Voraussetzung:** die Vorstufe par.6b misst je Runde und Knotenart, wie oft Suche und Netz
  deutlich auseinanderliegen (Wert, Zugwahl, KL). Erst damit ist bekannt, ob es genug Entscheide
  gibt, bei denen zusaetzliche Sims etwas aendern, und woran man sie frueh erkennt.

## par.3 Bauformen (Entwurf, nicht gebaut)

- **A Fruehabbruch mit Nachschlag:** jeder Entscheid beginnt mit einem kleinen Grundbudget; liegt
  die Suche danach nahe am Netz (Wert-Abstand und Zugwahl unter Schwellen), wird abgebrochen, sonst
  bis zu einer Obergrenze nachgesucht. Die gesparten Sims bleiben im Topf der Partie.
- **B Gumbel-gerecht:** das Budget der Sequential-Halving-Stufen wird nach der Trennschaerfe der
  Kandidaten bemessen (klarer Favorit nach der ersten Stufe: Abbruch; enge Spitze: weitere
  Stufen). Bauform muss die Gumbel-Garantie der Policy-Verbesserung erhalten.
- **C Topf je Partie:** ein festes Budget je Partie und Seite, das ueber die Entscheide verteilt
  wird (z.B. Anteil nach erwarteter Restzahl der Entscheide), damit die Partie nicht am Ende ohne
  Budget dasteht.
Schwellen sollen nicht von Hand gesetzt bleiben: Kandidat ist die Schaetzung aus der Verteilung der
Abweichungen in par.6b (z.B. Quantile je Runde und Knotenart), passend zur Leitlinie der Linie
(Handwerte abbauen).

## par.4 Messung (vorlaeufig)

Arena bei gleichem tatsaechlichem Sims-Budget je Partie und Seite (gezaehlt, nicht geplant; Zaehler
wie bei R2, `tools/probes/node_sims_from_arena.py`): adaptiv gegen die feste Linien-Zuteilung R2,
gepaart, Blockgroesse 5, SPRT, sechs Standard-Kennzahlen, Sekunden je Partie. Fuer das Self-Play
zusaetzlich: Qualitaet der Ziele (Abstand Suchwert gegen Netz je Runde wie par.6b) bei gleichem
Budget. Entscheidungsregel vor dem Lauf festlegen.

## par.5 Reihenfolge

Nicht vor den ersten eigenen Generationen der Entity-Linie; Voraussetzungen: Vorstufe par.6b
(Abweichungsmessung) gelaufen, Wertkopf der Linie festgelegt (Ast M,
`PREREG_entity_search_generations.md` par.4j), weil die Abbruchschwellen am Wertkopf haengen.
Verwandt: Ast T (automatische Knoepfe, dort zurueckgestellt, par.4g).

**Nachtrag 2026-12-22:** die Vorfrage "wie stark konzentriert sich die Diskrepanz, und ist sie vor
der Suche vorhersagbar" ist in `PREREG_search_prior_divergence_map.md` vorregistriert (par.3 Nr. 1
und 4, Leseregel par.6 Nr. 4). Ihr Ergebnis gehoert zur Wiedervorlage bei der g5-Planung.

**Nachtrag 2026-12-28:** jene Prereg ist ohne den Lauf geschlossen (dort par.8). Die Messung ist damit Voraussetzung
**dieser** Datei: vor einem Bau Konzentration und Vorhersagbarkeit mit dem dann aktuellen Netz und seinem Korpus messen.
Definition dort par.3 Nr. 1 und 4, Leseregel par.6 Nr. 4, Werkzeug `tools/probes/search_prior_divergence_map.py`.

## par.6 Idee: Sims zwischen den Runden umschichten (Nutzer 2026-12-25, nicht registriert, nichts gestartet)

Nutzer: *"das was du dir sparen kannst in runde 4 und 5 kannst reinvestieren in runde 1 und 2"*, danach *"schreib es in die
adaptive sims als idee. wir haben vorher noch genug andere themen in g4"*. Es ist die einfachste Form der Adaptivitaet:
eine feste Verteilung je Runde statt je Entscheid. Geht ohne Engine-Umbau (`round_net_sims`, `r5_net_sims`), schliesst
sich aber mit `node_kind_net_sims` aus (`engine/src/net_mcts/search_config.rs`, Spec-Leser).

**Heutige Verteilung** (g4-b19s1 in Arena t126, 400 Partien, gelaufene Wurzel-Simulationen je Partie und Seite im
Drafting, ohne Startsetzung; `tools/probes/node_sims_from_arena.py`; je Runde aus Suchen mal Sims je Zelle summiert):
R1 rund 5.900, R2 6.100, R3 6.100, R4 5.700, R5 3.900.

**Was gemessen ist:**

- Runde 1 mit 16-facher Tiefe (6.400 statt 400): +3,78 Punkte je Partie, z +6,1, die Haelfte davon faellt erst in Runde 2
  und 3 an (`PREREG_entity_round1_search_depth.md` par.7). Vierfach in Runde 1 und 2 zusammen (g4-b20): +4,41,
  z +7,8, bei 2,2-facher Rechenzeit (`PREREG_entity_early_round_depth.md` par.7); vierfach nur in Runde 1 ist nicht gemessen.
- Das umgekehrte Profil 50/150/700/700 verlor rund 3 Punkte (g1, 80 Paare, z rund -2;
  `PREREG_entity_search_knobs.md` par.10.18).
- An Runde 5 zu sparen hat in der 2D-Linie deutlich gekostet: 400 schlaegt 100 (z +7,56) und 200 (z +3,90)
  (`PREREG_r5_net_vs_solver.md` par.6f, par.6h). Fuer das Entity-Netz nicht gemessen.
- Was Sparen in Runde 4 kostet, ist nicht gemessen.

**Rechnung (HERLEITUNG):** halbe Hauptentscheide in Runde 4 geben rund 2.700 Sims frei, das reicht fuer das 1,45-Fache in
Runde 1. Bei gleichem Gewinn je Verdopplung (Annahme) waeren das rund +0,5 Punkte abzueglich des Verlusts in Runde 4, unter
der Aufloesung von 80 Bloecken (SE 0,62). Doppelte Tiefe in Runde 1 ohne Gegenfinanzierung kostet rund 20 Prozent mehr
Sims je Partie, vierfache knapp 60 Prozent.

**Vorschlag, wenn das Thema drankommt:** zwei Arenen g4-b01 gegen sich selbst, je 2 Seeds und 200 Paare, Aufbau wie
`PREREG_entity_round1_search_depth.md` par.2: (1) Runde 1 vierfach (1.600), (2) Runde 4 halb (200). Zusammen geschaetzt 5 bis
6 Stunden CPU. Erst danach lohnt eine budgetgleiche Umschichtung oder der Bau von par.3. Leseregel vor dem Lauf festlegen.

## par.7 Einsatzorte fuer den Fruehabbruch (Nutzer 2026-12-29; Bauform A/B gebaut, nichts gemessen)

Nutzer: *"sprich für die arena gut, für das self play evtl. als eigene klasse oder in zusammenspiel mit der vierfach suche"*.

- **Arena:** beide Seiten mit derselben Abbruchregel; vorher eine Kontroll-Arena, dasselbe Netz mit gegen ohne Abbruch.
- **Self-Play, mit der vierfachen Suche (Vorschlag: zuerst):** Untergrenze ist das heutige Budget, nur der Aufschlag in Runde 1 und 2 faellt bei
  klaren Zuegen weg. Kein Lernziel entsteht so aus weniger Suche als in der gewoehnlichen Klasse. HERLEITUNG aus den g5-Probe-Chunks (13,05 gegen
  4,43 s je Partie, je 50 Partien, 10 Threads): bei 10.000 Partien kostet der Aufschlag rund 24 von 85 h; entfiele die Haelfte, rund 12 h (14 Prozent).
- **Self-Play, eigene Klasse:** weniger Suche als heute bei klaren Zuegen, dafuer mehr Partien. Getrennt gehalten, damit sie sich im Training
  einzeln weglassen und vergleichen laesst.
- **Vorfrage fuer alle drei:** Anteil der Stellungen, in denen der spaetere Zug nach einem Viertel oder der Haelfte der Suche schon feststeht, und
  ob ein Signal das rechtzeitig anzeigt; fuer das Self-Play zusaetzlich, wie weit das Policy-Ziel vom vollen Lauf abweicht.

### par.7a Gebaut 2026-12-30 (Nutzer: *"das kannst ja schon bauen lassen"*), nicht gemessen

- **Ort:** `engine/src/net_mcts/early_stop.rs`, Spec-Feld je Seite `early_stop` mit `min_fraction` (Anteil des Budgets, vor dem nie
  abgebrochen wird) und `min_lead` (Mindestvorsprung in `ln(prior) + sigma(Q)`). Beide Pflicht, keine Default-Schwelle. Fehlt das Feld: aus.
- **Regel:** geprueft wird nur, wo alle lebenden Wurzelkandidaten gleich viele Besuche haben (Stufengrenzen, dazu vier Teilstuecke in der Stufe
  mit zwei Kandidaten). Gespielt wird nach einem Abbruch der Zug, der beim Pruefen vorn lag.
- **Beobachtungsmodus** `MOSAIC_EARLY_STOP_OBSERVE=<Datei>`: die Suche laeuft voll und schreibt je Pruefpunkt eine Zeile. Er beantwortet die
  Vorfrage oben, ohne eine Partie zu veraendern.
- **Geprueft:** Rust-Tests 580 gruen, 0 rot, 6 ignoriert (Kopie auf Stand `5d723262` plus dieser Bau). Der Anker-Vergleich nach dem naechsten
  Wheel-Bau steht aus.
- **Grenze:** nur fuer die Arena geeignet. Die Self-Play-Zugwahl liest Besuchszahlen, die nach einem Abbruch anders verteilt sind.
- **Naechster Schritt:** Messplan (erst Beobachtung, dann Kontroll-Arena mit gegen ohne Abbruch) dem Nutzer vorlegen, vorher keine Messung.

### par.7b Messung fuer das Self-Play: normale Suche fertig, dann entscheiden (festgelegt 2026-12-30, vor dem Lauf)

Nutzer: *"wollten wir es nicht im zusammenhang mit der vierfach suche verwenden?"*, danach *"ja, bereite die messung vor und starte sie"*.

**Bauidee (nicht gebaut):** In Runde 1 und 2 laeuft zuerst die normale Suche der Erzeugung vollstaendig. Liegt ein Zug klar vorn, ist Schluss; Zug
und Lernziel entstehen dann wie in der gewoehnlichen Klasse. Sonst folgt die vierfache Suche. Ein Abbruch der vierfachen Suche nach einem Viertel
(par.7a) ist NICHT dasselbe: ihr Zeitplan verteilt die Besuche dann noch breit.

- **Werkzeug:** `tools/probes/early_round_extension_probe.py`; Stellungen, Zugregel (`value`) und Richter aus `selfplay_move_rule_probe.py`.
- **Netz und Suche:** g4-b20s2, `models/g5_generation.spec.json`, Zufall an der Wurzel an, Simulationen je Knotenart wie in der Erzeugung, vierfach = 4 mal so viele.
- **Grundmenge:** Drafting-Entscheide mit mehr als einem Zug aus der g4-Validierung (Partien von g3-b31s1), 400 je Runde in Runde 1 und 2, je Partie
  und Runde hoechstens einer. **Einheit** Entscheid, Intervalle ueber Partien.
- **Je Stellung** zwei normale und zwei vierfache Suchen, vier verschiedene Seeds. Paar i = normale Suche i gegen vierfache Suche i.
- **Groessen:** gleicher Zug normal gegen vierfach, dazu vierfach gegen vierfach als Rauschgrenze; `gain` der vierfachen Suche in Siegwahrscheinlichkeit
  (Richter 2.260 Simulationen auf den Folgestellungen, 0 bei gleichem Zug); Abstand der Lernziele (halbe Summe der Betraege, Nachbildung aus der Spur).
- **Signale:** Vorsprung im Suchwert (`q_lead`) und in ln(Prior) + sigma(Suchwert) (`score_lead`), beide nach der normalen Suche.
- **Schwelle:** aus der einen Haelfte der Partien (Ziel-Anteile 0,3 bis 0,8), berichtet nur auf der anderen Haelfte.
- **Leseregel** (auf der anderen Haelfte, je Signal):
  1. Gibt es einen Ziel-Anteil von mindestens 0,4, bei dem der Verlust je Entscheid (Mittel) hoechstens 10 Prozent des `gain` der vierfachen Suche betraegt UND
     der Abstand der Lernziele an den gestoppten Stellungen hoechstens das 1,25-fache des Abstands vierfach gegen vierfach: Vorschlag an den Nutzer, es zu bauen.
  2. Ist der `gain` der vierfachen Suche selbst nicht von 0 zu trennen, ist die Messung fuer Punkt 1 zu grob; berichtet wird dann nur die Zuggleichheit.
  3. Sonst: nicht bauen.
- **Ersparnis** wird zweimal gerechnet: die vierfache Suche baut auf der normalen auf, oder sie beginnt von vorn.
- **Grenzen:** Der Richter nutzt dasselbe Netz. Zwoelf Schwellen werden angesehen, ohne Korrektur. Die Baum-Uebernahme zwischen Zuegen ist nicht nachgebildet.
- **Sechs Standard-Kennzahlen:** entfallen, es werden keine Partien gespielt.

### par.7c Ergebnis zu par.7b (2026-12-30): nicht bauen

Artefakt `evaluations/artifacts/early_round_extension.json`: 800 Entscheide aus 419 Partien, 0 ausgelassen, 1.707 s mit 10 Prozessen, GEBREMST (Training der anderen
Arbeit auf der Karte und kleine Auswertungen daneben; feste Simulationszahlen). Einheit Entscheid, Intervalle 95 Prozent ueber Partien, `gain` in Prozentpunkten Siegchance.

| Groesse | Runde 1 und 2 | Runde 1 | Runde 2 |
| --- | --- | --- | --- |
| gleicher Zug, normal gegen vierfach | 72,7 % [70,0; 75,3] | 73,0 % | 72,4 % |
| gleicher Zug, vierfach gegen vierfach | 84,3 % [81,9; 86,6] | 81,0 % | 87,5 % |
| `gain` der vierfachen Suche | +0,10 [+0,01; +0,20] | +0,14 [+0,02; +0,26] | +0,07 [-0,07; +0,21] |
| Abstand der Lernziele, normal gegen vierfach | 0,257 | 0,248 | 0,266 |
| Abstand der Lernziele, vierfach gegen vierfach | 0,129 | 0,127 | 0,131 |

Schwellen aus der ersten Haelfte, Werte auf der zweiten (dort `gain` +0,12 [-0,02; +0,27], n = 794 Paare; erlaubt nach Punkt 1: Verlust 0,012, Lernziel-Abstand 0,162):

| Signal, Ziel-Anteil | hoert auf | gleicher Zug dort | Verlust | Abstand der Lernziele | Ersparnis, aufbauend / von vorn |
| --- | --- | --- | --- | --- | --- |
| `q_lead` 0,4 | 46 % | 84,9 % | 0,08 | 0,180 | 36 % / 23 % |
| `q_lead` 0,5 | 56 % | 82,8 % | 0,08 | 0,193 | 43 % / 32 % |
| `score_lead` 0,4 | 45 % | 82,2 % | 0,04 | 0,169 | 39 % / 27 % |
| `score_lead` 0,5 | 55 % | 81,6 % | 0,04 | 0,176 | 47 % / 37 % |

- **Verdikt nach Punkt 2 der Leseregel:** auf der zweiten Haelfte ist der `gain` nicht von 0 zu trennen, die Messung ist fuer Punkt 1 zu grob. **Auch dem Mittel nach
  ist Punkt 1 verfehlt:** ab Ziel-Anteil 0,4 liegt an allen zehn Schwellen der Verlust ueber einem Zehntel des `gain` und der Lernziel-Abstand ueber der Grenze. Also kein Bauvorschlag.
- **Der Vorsprung trennt nur maessig:** wo er gross ist, stimmen die Zuege in 82 bis 85 Prozent ueberein statt in 73.
- **Das Lernziel ist der klarere Einwand:** zwischen normaler und vierfacher Suche liegt der doppelte Abstand wie zwischen zwei vierfachen. Ein Stopp gaebe einen Teil davon auf.
- **Kein groesserer Lauf vorgeschlagen:** ein Zehntel eines `gain` von rund 0,1 Prozentpunkten aufzuloesen, braeuchte bei dieser Streuung rund das Hundertfache an Stellungen (HERLEITUNG).
- Je Entscheid klein heisst nicht wirkungslos: ueber alle Entscheide in Runde 1 und 2 brachte die vierfache Suche +4,41 Punkte je Partie (`PREREG_entity_early_round_depth.md`).
