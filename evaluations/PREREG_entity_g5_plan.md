<!-- STATUS: OFFEN | Frage: Mit welchem Korpus und welchem Trainingsplan entsteht die fuenfte Generation der Entity-Linie (g5), und schlaegt sie den Champion g4-b20? | Beleg: VORSCHLAG des Koordinators vom 2026-12-28, nichts gebaut, nichts gestartet; Umfang par.3, Training par.4, offene Entscheide par.6. -->
<!-- OFFEN: Umfang und Fenster (par.3), wartet auf Nutzer; Trainingszellen (par.4), wartet auf Nutzer; Start der Erzeugung, eigenes Wort, wartet auf Nutzer; Rezeptdateien bauen und Probe-Chunks fahren (par.5) -->

# Vorregistrierung: Generation g5, Erzeugung und Training

**Angelegt 2026-12-28** auf Nutzer-Auftrag (*"Ja, g5-Rezept"*). Alles unter "VORSCHLAG" ist kein Entscheid. Bezug: `PREREG_entity_g4_experiment_plan.md` (g4-Plan).

## par.1 Was feststeht (gemessen oder vom Nutzer entschieden)

| Punkt | Festlegung | Quelle |
| --- | --- | --- |
| Suche der Erzeugung | mit S, ohne ST, ohne Huelle | g4-Plan par.12l, par.12u |
| Ausflug-Klasse | entfaellt | g4-Plan par.12i |
| Weg C | bleibt, `MOSAIC_DEVIATE_MIN_LEGAL` 3 in policy- und Wuerfel-Klasse | `PREREG_deviation_diversity_rebuild.md` par.12 |
| Runde 1 und 2 vierfach | eigene Klasse, `round_sims_factor` [4, 4, 1, 1]; Anteil offen | `PREREG_entity_early_round_depth.md` par.7 |
| Trainingsform | Linien-Teile, Lambda 0,3 in allen Runden, hartes Formziel, kein Bootstrap im Hauptkopf | g4-Plan par.12g, par.12v; `PREREG_entity_g4_lambda_sweep.md` par.10 |
| Tiefenvergleich | 4 Schichten warm aus g4-b05sN gegen 2 Schichten warm aus g4-b20sN | g4-Plan par.12x |

## par.2 Erzeuger (VORSCHLAG)

g4-b20s1 und g4-b20s2, je die halbe Partienzahl, @400, Form des Champions. Wie in g4 zwei Seeds, damit das Fenster nicht an einem einzelnen Netz haengt.

## par.3 Umfang und Fenster (VORSCHLAG)

| Klasse | je Erzeuger-Seed | zusammen |
| --- | --- | --- |
| gewoehnlich, mit Weg C (policy) | 18.000 | 36.000 |
| Wuerfel (Runde 1, wie g4) | 2.000 | 4.000 |
| Runde 1 und 2 vierfach, mit Weg C | 3.000 | 6.000 |
| **neue Partien** | **23.000** | **46.000** |
| dazu alt: Klasse policy ohne ST aus g4 (`data/compare_g4_nost`, Erzeuger g3-b31s1) | | 12.000 |
| **Fenster** | | **58.000** |

- **Warum 40.000 plus 6.000:** g4 hatte 40.000 neue Partien. Das halbe g4-Fenster war offline schlechter, Policy und Wert sind datenhungrig (g4-Plan par.12f);
  wie viel eine Vergroesserung ueber g4 hinaus bringt, ist nicht gemessen. Die 6.000 vierfachen Partien sind die Rechenzeit der alten Ausflug-Klasse.
- **Warum 12.000 alte Partien:** dieselbe Menge wie im g4-Fenster. Sie stammen aus derselben Suchform (S, ohne ST). Der Nutzen alter Partien selbst ist ungemessen.
- **Grenze der Vierfach-Klasse:** gemessen ist, dass die Partien besser gespielt sind, nicht dass ein Netz daraus mehr lernt. Der Trainingsplan in par.4 trennt
  ihren Beitrag nicht heraus; das waere eine eigene Zelle mit zwei weiteren Trainings.

**Rechenzeit (HERLEITUNG aus gemessenen s je Partie):** Hauptmaschine 5,316 s (10 Threads, ein Chunk zu 50 Partien, Erzeuger g3-b31s1), zweite Maschine 3,108 s
(16 Threads, 14.400 Partien, derselbe Erzeuger); vierfach mal 2,23 (Arena mit 14 Threads, in der Erzeugung nicht gemessen).

| Verteilung | Dauer |
| --- | --- |
| beide Maschinen, ausgeglichen | rund 29 h |
| je Maschine ein Erzeuger-Seed | 39 h (Hauptmaschine) und 23 h (zweite) |
| alles auf der zweiten Maschine | rund 46 h |

Die Probe-Chunks (par.5) ersetzen diese Zahlen vor dem Start.

## par.4 Training und Pruefung (VORSCHLAG)

| Zelle | Form | Seeds |
| --- | --- | --- |
| g5-b01 (Grundzelle) | 2 Schichten, warm aus g4-b20sN, 4 Epochen, Lernratenplan wie g4-b20 | 2 |
| g5-b02 (Tiefe) | wie g5-b01, aber 4 Schichten, warm aus g4-b05sN | 2 |

- **Einzelzellen statt Faktorplan:** von den vier Faktoren des Lagebericht-Vorschlags bleibt nur die Tiefe uebrig. Lambda ist entschieden, Fenstergroesse und
  Vierfach-Klasse werden hier gesetzt statt gemessen.
- **Kostenlage der Tiefe:** 4 Schichten kosten das 1,16- bis 1,19-Fache an Rechenzeit je Partie (g4-Plan par.12t).
- **Startform:** geht g4-b04 gegen g4-b20 (g4-Plan par.12y, laeuft) mit z >= 3 aus, wird die Startform vor dem Training neu vorgelegt.
- **Arenen:** g5-b01 gegen den Champion g4-b20 und g5-b02 gegen g5-b01, gleiche Seeds gegeneinander, je 200 Paare je Seed, Block 5, feste Laenge, @400, Champion-Form.

**Leseregel (Vorschlag, wird mit den Tags vor dem Training festgeschrieben):** Margin je Partie, gepoolt 80 Bloecke; SE mit Seed-Anteil wird mitberichtet
(HERLEITUNG aus Block-SD 5,70 und tau^2 0,82: 0,64 auf Blockebene, 0,90 mit Seed-Anteil).

| Vergleich | z >= 3 | 2 <= z < 3 | z < 2 |
| --- | --- | --- | --- |
| g5-b01 gegen g4-b20 | Kandidat fuer den Champion-Wechsel | knapp, Nutzer | kein Generationsschritt nachgewiesen, Ursache suchen, bevor g6 geplant wird |
| g5-b02 gegen g5-b01 | 4 Schichten werden Grundform | knapp, Nutzer | 2 Schichten bleiben |

Kosten (HERLEITUNG): Trainingskette von g4-b20s1 14.857 s auf 61.680 Partien, also rund 4 h je Netz mit 2 Schichten, mit 4 Schichten mehr; dazu vier Arenen zu
rund 1 bis 1,2 h.

## par.5 Reihenfolge

1. g4 abschliessen: g4-b04 gegen g4-b20 registrieren, danach Generationswechsel (`/mosaic-generation-turnover`).
2. Rezeptdatei, Specs und Startskripte bauen; Seed-Bereiche vorher im Baum suchen. Offen zu pruefen: der noetige Netz-Export von g4-b20 (g4 nutzte einen Export mit
   Such-Momenten, fuer g4-b20 liegt nur `_leafeu.onnx`) und dass `round_sims_factor` in der ERZEUGUNG ankommt (gelesen ist der gemeinsame Budgetpfad, gemessen
   ist es nur in der Arena).
3. Je Klasse ein Probe-Chunk zu 50 Partien auf beiden Maschinen: Dauer, Korpuspruefung, Anteil der Tiefe.
4. Start der Erzeugung NUR auf eigenes Nutzer-Wort.
5. Korpus-Abnahme, Vielfalt-Waechter (`PREREG_corpus_diversity_watch.md`), Netz-Audit, Training, Arenen.

## par.6 Offene Entscheide mit Empfehlung

| Frage | Empfehlung | Grund |
| --- | --- | --- |
| Umfang 46.000 neu, davon 6.000 vierfach | ja | par.3 |
| 12.000 alte Partien im Fenster | ja | gleiche Menge wie g4 |
| Zellen g5-b01 und g5-b02 | ja | par.4 |
| Stapelwahl in zwei Schritten (`PREREG_entity_input_sight_gaps.md` par.7c) | nicht in g5 | aendert Aktionen und Records, der warme Start aus g4 waere nicht mehr ohne Umbau moeglich (HERLEITUNG) |
| Suchbudget je Entscheid selbst verteilen (`PREREG_adaptive_sims.md`) | nicht in g5 | nicht gebaut; die Vierfach-Klasse nutzt den gemessenen Teil der Idee |
