<!-- STATUS: OFFEN | Frage: Spielt die Entity-Linie bei gleichem Sims-Budget je Partie staerker, wenn die Suche ihr Budget je Entscheid selbst verteilt (mehr Sims, wo Suche und Netz auseinanderliegen), statt einer festen Zuteilung je Knotenart? | Beleg: registriert 2026-12-01, nicht gebaut, fuer spaetere Generationen; Voraussetzung ist die Abweichungsmessung der Vorstufe (PREREG_entity_search_generations.md par.6b). -->
<!-- OFFEN: Wiedervorlage bei der g5-Planung, Voraussetzungen par.5 pruefen (Vorstufe par.6b ist gelaufen, PREREG_entity_search_generations.md); Konzentration und Vorhersagbarkeit der Diskrepanz aus PREREG_search_prior_divergence_map.md par.6 Nr. 4 einbeziehen -->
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
