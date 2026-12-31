<!-- STATUS: OFFEN | Frage: Mit welchem Korpus und welchem Trainingsplan entsteht die fuenfte Generation der Entity-Linie (g5), und schlaegt sie den Champion g4-b20? | Beleg: Umfang, Fenster und Zellen entschieden (Nutzer 2026-12-28: 50.000 neue Partien, davon 10.000 mit vierfacher Suche in Runde 1 und 2, par.3); Vorab-Messungen am Erzeuger bestanden, die Simulationszahl bleibt (par.8); Altpartien und Val-Satz festgelegt (par.9); Start der Erzeugung braucht ein eigenes Wort (par.5). -->
<!-- OFFEN: Start der Erzeugung, eigenes Wort, wartet auf Nutzer; Probe-Chunks auf der zweiten Maschine samt neuem Wheel in der Anweisung (par.8); Teil der neuen Partien in der Fensterliste und Trainingsrezept bauen (par.5); Startform nach g4-b26 nachziehen (par.4, par.5); Suchformen der Erzeugung um Durchschnitt und Kuppelstapel ergaenzen, mit dem neuen Wheel (par.1) -->

# Vorregistrierung: Generation g5, Erzeugung und Training

**Angelegt 2026-12-28** auf Nutzer-Auftrag (*"Ja, g5-Rezept"*). **Entschieden am selben Tag** (*"ja mischen und erhöh die 4fache suche auf 10k spiele"*): Fenster und Umfang
wie in par.3, Zellen wie in par.4. Bezug: `PREREG_entity_g4_experiment_plan.md` (g4-Plan).

## par.1 Was feststeht (gemessen oder vom Nutzer entschieden)

| Punkt | Festlegung | Quelle |
| --- | --- | --- |
| Suche der Erzeugung | mit S, ohne ST, ohne Huelle | g4-Plan par.12l, par.12u |
| Suche der Erzeugung, Zusatz | `chip_probabilities` 1 und `stack_outcome_growth` 1, Nutzer 2026-12-31 | `PREREG_bonus_chip_luck_correction.md` par.8, `PREREG_stack_outcome_growth.md` par.4a |
| Ausflug-Klasse | entfaellt | g4-Plan par.12i |
| Weg C | bleibt, `MOSAIC_DEVIATE_MIN_LEGAL` 3 in policy- und Wuerfel-Klasse | `PREREG_deviation_diversity_rebuild.md` par.12 |
| Runde 1 und 2 vierfach | eigene Klasse, `round_sims_factor` [4, 4, 1, 1]; Anteil offen | `PREREG_entity_early_round_depth.md` par.7 |
| Zugwahl der Erzeugung | originale Gumbel-Regel (`tau_tiebreak_q` 3) statt hoechstem Suchwert, Nutzer 2026-12-30 | `PREREG_selfplay_move_rule.md` par.10 |
| Trainingsform | Linien-Teile, Lambda 0,3 in allen Runden, hartes Formziel, kein Bootstrap im Hauptkopf | g4-Plan par.12g, par.12v; `PREREG_entity_g4_lambda_sweep.md` par.10 |
| Tiefenvergleich | 4 Schichten warm aus g4-b05sN gegen 2 Schichten warm aus g4-b20sN | g4-Plan par.12x |

## par.2 Erzeuger

g4-b20s1 und g4-b20s2, je die halbe Partienzahl, @400, Form des Champions. Wie in g4 zwei Seeds, damit das Fenster nicht an einem einzelnen Netz haengt.

## par.3 Umfang und Fenster (ENTSCHIEDEN, Nutzer 2026-12-28)

| Klasse | je Erzeuger-Seed | zusammen |
| --- | --- | --- |
| gewoehnlich, mit Weg C (policy) | 18.000 | 36.000 |
| Wuerfel (Runde 1, wie g4) | 2.000 | 4.000 |
| Runde 1 und 2 vierfach, mit Weg C | 5.000 | 10.000 |
| **neue Partien** | **25.000** | **50.000** |
| alt, gespielt vom g3-Netz: Klasse policy ohne ST (`data/selfplay_g3-b31s1-policy-nost_*.pkl`) | | 12.000 |
| alt, gespielt vom g2-Netz (g2-b90s1 und s2, aus dem g3-Korpus) | | 4.000 |
| **Fenster** | | **66.000** |

- **Warum 40.000 plus 10.000:** g4 hatte 40.000 neue Partien. Das halbe g4-Fenster war offline schlechter, Policy und Wert sind datenhungrig (g4-Plan par.12f);
  wie viel eine Vergroesserung ueber g4 hinaus bringt, ist nicht gemessen. Vorgeschlagen waren 6.000 vierfache Partien (die Rechenzeit der alten
  Ausflug-Klasse), der Nutzer hat auf 10.000 erhoeht; das sind 20 Prozent der neuen Partien und rund 36 Prozent der Rechenzeit (HERLEITUNG).
- **Warum 16.000 alte Partien:** 12.000 vom vorigen und 4.000 vom vorvorigen Netz (im g4-Fenster 8.000 und 4.000). Der Nutzer hat den Anteil des
  g3-Netzes am 2026-12-28 von 8.000 auf 12.000 erhoeht (*"g3 kannst auf 12000 erhöhen"*). Alter Anteil 24 Prozent, in g4 waren es 23. Der Nutzen alter Partien selbst ist ungemessen.
- **Grenze der Vierfach-Klasse:** gemessen ist, dass die Partien besser gespielt sind, nicht dass ein Netz daraus mehr lernt. Der Trainingsplan in par.4 trennt
  ihren Beitrag nicht heraus; das waere eine eigene Zelle mit zwei weiteren Trainings.

**Rechenzeit (HERLEITUNG aus gemessenen s je Partie):** Hauptmaschine 5,316 s (10 Threads, ein Chunk zu 50 Partien, Erzeuger g3-b31s1), zweite Maschine 3,108 s
(16 Threads, 14.400 Partien, derselbe Erzeuger); vierfach mal 2,23 (Arena mit 14 Threads, in der Erzeugung nicht gemessen).

| Verteilung | Dauer |
| --- | --- |
| beide Maschinen, ausgeglichen | rund 34 h |
| je Maschine ein Erzeuger-Seed | 46 h (Hauptmaschine) und 27 h (zweite) |
| alles auf der zweiten Maschine | rund 54 h |

Die Probe-Chunks (par.5) ersetzen diese Zahlen vor dem Start.

## par.4 Training und Pruefung

| Zelle | Form | Seeds |
| --- | --- | --- |
| g5-b01 (Grundzelle) | 2 Schichten, warm aus g4-b20sN, 4 Epochen, Lernratenplan wie g4-b20 | 2 |
| g5-b02 (Tiefe) | wie g5-b01, aber 4 Schichten, warm aus g4-b05sN | 2 |

- **Einzelzellen statt Faktorplan:** von den vier Faktoren des Lagebericht-Vorschlags bleibt nur die Tiefe uebrig. Lambda ist entschieden, Fenstergroesse und
  Vierfach-Klasse werden hier gesetzt statt gemessen.
- **Kostenlage der Tiefe:** 4 Schichten kosten das 1,16- bis 1,19-Fache an Rechenzeit je Partie (g4-Plan par.12t).
- **Startform:** Warmstart mit 4 Epochen bleibt; der Kaltstart g4-b04 trug nicht gegen g4-b20 (-0,78, z -1,3; g4-Plan par.12y).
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

1. g4 ist abgeschlossen (g4-b04 gegen g4-b20 registriert, g4-Plan par.12y); danach Generationswechsel (`/mosaic-generation-turnover`).
2. Gebaut am 2026-12-28: Rezept `models/entity_g5_generation.recipe.json`, Suchformen `models/g5_generation.spec.json` und `models/g5_generation_early4.spec.json`
   (wie `S_envelope00.spec.json`, ohne die entfernten Huellen-Felder), Kette `tools/chains/entity_g5_generation.ps1`, Anweisung
   `tools/chains/entity_g5_generation_remote.md`. Netz-Export mit Such-Momenten `alphazero_g4-b20sN_moments_leafeu.onnx`: gemeinsame Ausgaenge auf je 8
   Zufallseingaben gleich dem Arena-Export (Abweichung 0). Testpartien (4 je Klasse, Arena-Nebenlast, keine Zeitmessung):
   alle Klassen laufen durch, Such-Momente stehen in den Records, und die vierfache Suche kommt an: hoechstens 2.260 statt 565 ausgefuehrte Schritte je Entscheid
   in Runde 1 und 2, ab Runde 3 unveraendert (Feld `search_sims`, 551 Records der Klasse early4). Die Fensterliste und das Trainingsrezept sind noch nicht gebaut.
3. Je Klasse ein Probe-Chunk zu 50 Partien auf beiden Maschinen: Dauer, Korpuspruefung, Anteil der Tiefe.
4. Start der Erzeugung NUR auf eigenes Nutzer-Wort. Stand 2026-12-28: der Nutzer startet g5 nicht so bald (*"nein g5 werden wir nicht so schnell starten"*).
   **Nach der Freigabe zuerst der Probelauf der Grafikkarte (Nutzer 2026-12-30, `PREREG_gpu_selfplay_collector.md` par.10), er zaehlt als erster Teil der Erzeugung:** 2.200 Partien `s1-policy` und 550 `s1-early4`. Beide Klassen
   gehoeren damit der Hauptmaschine; der Rest wird mit dem naechsten freien Seed aus dem Protokoll fortgesetzt. Vor der Freigabe startet auch dieser Teil nicht.
5. Der g5-Cache uebernimmt 13 statt 4 gezogene Kuppelplatten; gebaut und geprueft werden sie schon mit g4-b26 (Nutzer 2026-12-30: *"Ja, in b26 vorziehen"*; `PREREG_shared_factory_weights.md` par.8a, par.10).
   Das Record-Format bleibt, die Erzeugung haengt nicht daran. Wird g4-b25 oder g4-b26 Grundform, startet g5-b01 warm aus dieser Form statt aus g4-b20, und par.4 ist vor dem Training nachzuziehen.
6. Korpus-Abnahme, Vielfalt-Waechter (`PREREG_corpus_diversity_watch.md`), Netz-Audit, Training, Arenen.

## par.6 Nicht in g5 (Empfehlung des Koordinators, vom Nutzer nicht beanstandet)

| Punkt | Grund |
| --- | --- |
| Stapelwahl in zwei Schritten (`PREREG_entity_input_sight_gaps.md` par.7c) | aendert Aktionen und Records, der warme Start aus g4 waere ohne Umbau nicht mehr moeglich (HERLEITUNG); UEBERHOLT 2026-12-30: stattdessen 13 gezogene Platten, siehe par.5 Punkt 5 |
| Suchbudget je Entscheid selbst verteilen (`PREREG_adaptive_sims.md`) | nicht gebaut; die Vierfach-Klasse nutzt den gemessenen Teil der Idee |

## par.7 Vorab-Punkte aus dem Generationswechsel (Bestandsaufnahme 2026-12-28)

| Punkt | Stand |
| --- | --- |
| Erzeuger-Netze, Suchformen, Wheel | liegen; SHA-256 beider Netz-Exporte und des installierten Wheels gleich dem Soll, Anker-Drift des installierten Wheels GRUEN (`anchor_engine2_drift_installed_20261228.json`) |
| Einfrieren | g4-b20s2 eingefroren; g4-b20s1 nicht, wie g3-b31 beim Wechsel auf g4 |
| Welche Altpartien | ENTSCHIEDEN 2026-12-28 (par.9), Liste gebaut |
| Val-Satz | ENTSCHIEDEN 2026-12-28 (par.9); gezogen wird nach der Erzeugung |
| Sims-Vorschau am Erzeuger | GELAUFEN 2026-12-28 (par.8): die Simulationszahl bleibt |
| Rueckblick, was g4 von der Suche aufgenommen hat | GELAUFEN 2026-12-28 (par.8): 14,3 und 12,2 Prozent |
| Probe-Chunks | Hauptmaschine bestanden (par.8), zweite Maschine offen |
| Trainingsrezept | nicht gebaut; Vorlage Klasse b20 in `models/entity_g4_train_late.recipe.json`, neu sind Fenster, Cache, Val-Pool, `val_frac`, Linien-Teile und Startnetze, fuer g5-b02 `entity_layers` 4; seit 2026-12-30 lernt JEDES neue Training auf der unveraenderten Suchverteilung statt auf ihrem Quadrat: Policy-Verlust nicht mit g4 vergleichbar, Datei-Bloecke entstehen neu |
| Netz-Audit | nach Fenster und Cache; `tools/probes/input_block_ablation.py` (Wirkungs-Inventur) ist mit Commit `b7c16ac9` entfernt und muesste aus der Historie zurueck |
| Vielfalt-Waechter | nach der Korpus-Abnahme; Vergleichsbasis `corpus_diversity_watch_baseline.json` liegt |

## par.8 Vorab-Messungen am Erzeuger g4-b20 (registriert 2026-12-28 VOR dem Lauf)

Auftrag Nutzer 2026-12-28: *"dann mach die vorab messungen"*. Kette `tools/chains/entity_g5_preview.ps1`, nur Hauptmaschine, exklusiv, installiertes Wheel
`7b27e43b...`. Die Erzeugung selbst startet damit nicht (par.5 Nr. 4). Aufbau wie an g3-b31 (`PREREG_entity_g4_experiment_plan.md` par.11d Nr. 7 und 8); die
Frage ist, ob die Suche dem Netz noch etwas beizubringen hat, nicht, ob mehr Simulationen staerker spielen.

1. **Probe-Chunks:** je 50 Partien `probe-s1-policy`, `probe-s1-dice`, `probe-s1-early4`, 10 Threads. Berichtet werden Sekunden je Partie und Klasse, Abbrueche,
   `search_sims` je Runde und der Anteil der Abweichzuege. Abnahme: alle 150 Partien vollstaendig; early4 sucht in Runde 1 und 2 rund vierfach, ab Runde 3 wie policy.
2. **Suche gegen Netz** auf diesen Partien (`g5_preview_divergence.json`), Netz g4-b20s1. Grundmenge Zuege mit Suche und mehr als einer legalen Aktion, je Klasse.
   Wert: U-Brier Netz minus Suche (`root_win_p`); Intervall ganz ueber 0 heisst, die Suche hat beim Wert etwas zu lehren. Policy: Anteil "Suchzug ungleich
   Favorit des Netzes" gegen den Rauschboden aus 3 (andere Stellungen, ohne Wurzelrauschen, also nur Groessenordnung); weit darueber heisst lernbares Signal.
   Bezug g3-b31s1: 0,46 bis 0,48 Zuege, KL 0,81 bis 0,89 nats.
3. **Zugvergleich N gegen 2N** (`g5_preview_n_vs_2n.json`): beide Seiten g4-b20s1, `g5_generation.spec.json` gegen `g5_generation_2n.spec.json` (Simulationen je
   Knotenart verdoppelt, `r5_net_sims` 400 gleich), 100 Drafting-Stellungen je Runde aus `data/window_entity_g4_val.txt`, Rauschboden N gegen N mit zweitem Seed.
   Kontrolle: Runde 5 muss gleich sein. Differenz gepoolt (R1 bis R4) unter 2 SE: Verdopplung bewegt weniger als ein neuer Seed. Darueber: sie aendert Zuege
   systematisch; das belegt weder besseres Spiel noch mehr Lehrstoff.
4. **Rueckblick** (`g5_lookback_*.json`): KL(Suche || Prior) in nats je Drafting-Entscheid auf dem g4-Val-Satz (nicht trainiert, geprueft: 0 von 100 Dateien in den
   Trainingslisten), Klassen `g3-b31s1-policy` (26 Dateien) und `g3-b31s2-policy` (31), je Seed auf der Klasse des eigenen Erzeugers. Aufnahme =
   1 - KL(g4-b20sN) / KL(g3-b31sN), je Runde und gepoolt. BESCHREIBEND; Bezug: g2 und g3 nahmen je rund 9 Prozent auf. Grenze: die Val-Partien
   spielte g3-b31 in der Form ST, g4-b20 trainierte beim Seed-1-Anteil auf Partien ohne ST.

**Folge:** Die Simulationszahl der Erzeugung bleibt, wenn 2 beim Wert ueber 0 liegt und die Zugabweichung klar ueber dem Rauschboden. Andernfalls geht die Frage
vor dem Start an den Nutzer. Entfallen: kleinere Suchstufe und Wert-Schwarm (g5 hat beides nicht). Probe und Bitvergleich auf der zweiten Maschine stehen noch aus.

**Engine-Wechsel VOR dem ersten Lauf (2026-12-28):** gemessen wird auf dem inzwischen installierten Wheel `45e55020...` (pyd `dd38c538...`, Stand nach dem
Rueckbau des Ausflugs, Commit `2141e054`), nicht auf `7b27e43b...`. Belege der Gleichheit: `removal_excursion_selfplay_bitcheck_s1-{policy,dice,early4}.json`
(4.102, 2.010 und 2.027 Records, 0 ungleich), `removal_excursion_champion_bytecheck.json` (20 Partien gleich), Anker-Drift GRUEN
(`frozen_verify_hv1_engine2.json`). Der Vergleich lief auf einem Bau desselben Quellstands; ob es dieselbe Wheel-Datei war, steht nicht in den Artefakten.

### ERGEBNIS (2026-12-28): Probe bestanden, die Suche lehrt noch, die Simulationszahl bleibt

1. **Probe-Chunks bestanden.** 150 von 150 Partien vollstaendig, 10 Threads: policy 4,43, dice 4,43, early4 13,05 s je Partie. Ausgefuehrte Simulationen je
   Entscheid (`search_sims`, Mittel) early4 gegen policy: Runde 1 1.576 / 397, Runde 2 1.555 / 386 (das 3,97- und 4,03-Fache), Runde 3 388 / 389, Runde 4 414 / 416,
   Runde 5 400 / 400. Partien mit Abweichzug: 49, 49 und 48 von je 50. HERLEITUNG fuer die Erzeugung auf dieser Maschine: `s1-policy` plus `s1-dice`
   (20.000 Partien) rund 25 h, alle 50.000 Partien rund 85 h.
2. **Suche gegen Netz** (`g5_preview_divergence.json`, Netz g4-b20s1, je 50 Partien):

   | Klasse | n Zuege | U-Brier Netz minus Suche [95 %] | Zug ungleich Favorit | KL (nats) |
   | --- | --- | --- | --- | --- |
   | policy | 7.122 | +0,0021 [0,0002; 0,0041] | 0,419 | 0,715 |
   | dice | 7.036 | +0,0062 [0,0050; 0,0076] | 0,416 | 0,738 |
   | early4 | 7.042 | +0,0026 [0,0004; 0,0047] | 0,452 | 0,915 |

   Der Wert liegt in allen drei Klassen ueber 0, bei policy und early4 knapp (Intervall ueber 5 Dateien je Klasse). Runde 5 der Klasse policy zeigt
   keinen Vorsprung (-0,0022 [-0,0118; 0,0071]). early4 weicht in Runde 1 und 2 staerker vom Netz ab: KL 1,21 und 1,17 gegen 0,71 und 0,77 bei policy. Gegen
   g3-b31s1 (0,457 Zuege, KL 0,81 in policy) liegt g4-b20s1 naeher an seiner Suche; andere Partien und Suchform, kein gepaarter Vergleich.
3. **N gegen 2N** (`g5_preview_n_vs_2n.json`, n 400 Stellungen in R1 bis R4, 343 Partien): 71 verschiedene Zuege (0,178) gegen 39 im Rauschboden (0,098),
   Differenz 0,080, gepaarte SE 0,022 (Partie als Block), z 3,6. Je Runde 0,15 / 0,20 / 0,16 / 0,20 gegen 0,11 / 0,12 / 0,08 / 0,08. Kontrolle Runde 5: 0 von
   100. Nach der Regel: die Verdopplung aendert Zuege systematisch; ueber besseres Spiel oder mehr Lehrstoff sagt das nichts.
4. **Rueckblick** (`g5_lookback_*.json`), KL(Suche || Prior) g3-b31 -> g4-b20:

   | Runde | Seed 1 (n 37.032) | Aufnahme | Seed 2 (n 44.219) | Aufnahme |
   | --- | --- | --- | --- | --- |
   | R1 | 0,779 -> 0,598 | 23,2 % | 0,790 -> 0,645 | 18,4 % |
   | R2 | 0,893 -> 0,752 | 15,9 % | 0,844 -> 0,727 | 13,8 % |
   | R3 | 0,878 -> 0,753 | 14,2 % | 0,848 -> 0,750 | 11,6 % |
   | R4 | 0,843 -> 0,762 | 9,6 % | 0,834 -> 0,752 | 9,9 % |
   | R5 | 0,729 -> 0,698 | 4,2 % | 0,742 -> 0,713 | 3,8 % |
   | gepoolt | 0,832 -> 0,713 | **14,3 %** | 0,817 -> 0,717 | **12,2 %** |

   Zug der Suche ungleich Favorit gepoolt 0,467 -> 0,422 und 0,463 -> 0,429. g4 nahm mehr auf als g3 (9,4 und 9,5 Prozent, g4-Plan par.11d Nr. 8), in Runde 5
   wieder kaum etwas. Es bleiben rund 0,71 nats je Entscheid; ihr Rauschanteil ist fuer g4-b20 in Erzeugungsform nicht gemessen.

**Folge nach der Regel oben:** Wert ueber 0, Zugabweichung (0,42 bis 0,45) klar ueber dem Rauschboden (0,098): **die Simulationszahl der Erzeugung bleibt.**

**Lauf:** Probe 1.100 s, Suche gegen Netz 123 s, Zugvergleich 571 s, alles auf der Engine pyd `dd38c538...`. Der Rueckblick brach in der Kette ab, weil im
Arbeitsbaum gerade Python-Module umgebaut wurden; er lief danach aus einem Export des Commits `e7cb1763`, 469 s, Engine vor und nach jedem Netz gleich.
**Vor der Erzeugung:** `tools/chains/entity_g5_generation_remote.md` nennt noch das Wheel `7b27e43b...`; beide Maschinen brauchen dasselbe Wheel, das zum
heutigen `self_play.py` passt.

## par.9 Altpartien und Val-Satz (ENTSCHIEDEN, Nutzer 2026-12-28: *"So festlegen"*)

**Altpartien** (`data/window_entity_g5_legacy.txt`, gebaut mit `tools/build_window_entity_g5.py`, 1.600 Dateien, SHA-256 `c6bcf777...`):

| Klasse | Dateien | Partien | Bestand ausserhalb der Val-Saetze |
| --- | --- | --- | --- |
| g3-b31s1 policy ohne ST | 1.200 | 12.000 | 1.440 |
| g2-b90s1 / s2 policy | 110 / 110 | 2.200 | 220 / 220 |
| g2-b90s1 / s2 Ausflug | 70 / 70 | 1.400 | 140 / 140 |
| g2-b90s1 / s2 Wuerfel | 20 / 20 | 400 | 40 / 40 |

- **Regel:** je Klasse die ersten Dateien in Erzeugungsreihenfolge, keine Auswahl nach Inhalt. Das Verhaeltnis der g2-Klassen ist das des g4-Fensters; der
  g2-Teil ist Datei fuer Datei gleich dem des halben g4-Fensters (`window_entity_g4_26k.txt`).
- Val-Dateien von g3 und g4 sind ausgenommen (Ueberschneidung mit dem g4-Val-Satz: 0).
- Die Ausflug-Klasse entfaellt nur bei den neuen Partien (par.1); im g2-Anteil bleibt sie.

**Val-Satz:** 50 Dateien (500 Partien) je Erzeuger-Seed aus den neuen Partien, ueber die drei Klassen gezogen wie in g4: Rahmen ist die erste Haelfte jeder
Klasse, `random.Random(20261228 + Seed).sample`. Der Startwert 20261228 ist vom Bauer gesetzt (Datum des Entscheids, wie in g4). Sie zaehlen zu den 66.000
Partien des Fensters und gehen nicht ins Training. Zweiter, fester Vergleich ist der g4-Val-Satz (`data/window_entity_g4_val.txt`, 100 Dateien, alle vorhanden).
