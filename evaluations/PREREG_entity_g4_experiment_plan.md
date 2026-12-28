<!-- STATUS: ENTSCHIEDEN | Frage: Welche Trainingshebel (Plan T4) und welche Such- und Erzeugungsknoepfe (Plan S4) traegt die vierte Generation der Entity-Linie? | Beleg: der Generationsschritt traegt (g4-b01 gegen g3-b31 +12,11, z +18,6, par.12a), ebenso der Korpus ohne ST (par.12l) und der Huellen-Abbau (par.12m, par.12s); Linien-Teile knapp (par.12g). Champion ist g4-b20 ohne Huelle (par.12s), Kaltstarts mit 4 und 2 Schichten schlagen ihn nicht nachweisbar (par.12w, par.12y); Tiefe mit warmem Start geht nach g5 (par.12x). -->
<!-- OFFEN: keine -->
# Versuchsplan g4 (ENTWURF 2026-12-11): Kandidaten, Vorarbeiten und Planform

Nutzer 2026-12-11: *"ich schätz du kannst sogar schon den versuchsplan für g4 vorbereiten, einige themen haben wir ja
bereits geparkt"*.

**Stellung dieses Entwurfs:** der Versuchsplan einer Generation wird nach dem Lagebericht der Vorgaengerin
festgelegt (Skill `/mosaic-generation-gap-report`, Schritt 5: hoechstens 16 Laeufe, Mindestaufloesung IV, bis zu 8
Faktoren, ein Lauf = Zelle mit 2 Seeds). Dieser Entwurf legt darum KEINE Faktoren fest und vergibt keine Kennungen
(g4-bXX). Er sammelt die geparkten Themen mit Bau- und Datenstand, trennt, was vom g3-Ergebnis abhaengt, und plant
die Vorarbeiten, die in die Luecken des g3-Fahrplans passen (`PREREG_entity_g3_experiment_plan.md` par.10). Die
Sammelstelle `PREREG_entity_g3_window.md` par.14 bleibt die Quelle der Vormerkungen; hier steht die Planung dazu.
Pruefstand: jede Fundstelle ist in dieser Sitzung gelesen; was als HERLEITUNG oder UNGEPRUEFT markiert ist, ist
keine Messung.

## par.1 Was ohne Faktor in g4 uebernommen wird (bedingt auf g3)

| Punkt | Bedingung | Fundstelle |
| --- | --- | --- |
| Chip-Gedaechtnis im Eingang als Standard | ohne Bedingung, ENTSCHIEDEN (Nutzer 2026-12-14: *"Chip Gedaechtnis kommt so oder so. Wegen Korrektheit."*); Plan T Seed 1: D +0,34, z 0,7 (g3-Plan par.13) | `PREREG_entity_g3_experiment_plan.md` par.3, Leseregel Faktor D |
| Eingangsskalierung `--input-rescale-v1` | ohne Bedingung (Einbahnstrasse ab g3) | `PREREG_entity_g3_window.md` par.8 |
| Rezept-Stufen aus Plan T g3 (Fenstergroesse, Form-Ziel aus der Suche, Weight Decay) | je Faktor TRAEGT | `PREREG_entity_g3_experiment_plan.md` par.6 |
| Lesart des g4-Erzeugers aus Plan S g3 (M4, Einpass, Huellenprofil) | je Faktor TRAEGT. **Stand 2026-12-13: keiner traegt; Einpass VERLIERT (-1,28 Punkte, z -2,84), HALT H1 beim Nutzer, ob der g4-Erzeuger mit zwei Paessen spielt** (der "g3-Stand" unten waere hier Einpass) | ebd. par.10.2 E3, par.12 |
| Tree Reuse in der Erzeugung | Faktor C von Plan S traegt UND die Pruefung `PREREG_tree_reuse.md` par.5.1 (Durchlaufzeit, Diversitaet, Zielqualitaet). Stand 2026-12-13: Faktor C ohne nachgewiesenen Effekt (z +0,57), Bedingung nicht erfuellt | ebd. E3, par.12 |
| Self-Play mit Netz-Tiling S4 | S1 bis S4 in g3 gebaut und abgenommen | `PREREG_entity_net_tiling.md` par.4i-e (Nutzer 2026-12-10 *"korrekt"*) |

Fuer jede dieser Uebernahmen gilt: sie aendert den Erzeuger oder das Rezept der ganzen Generation und ist damit
kein Faktor. Faellt eine Bedingung, bleibt der g3-Stand.

## par.2 Bedingte Kandidaten (nur bei einem bestimmten g3-Ergebnis)

| Kandidat | Ausloeser | Fundstelle |
| --- | --- | --- |
| Brier-Minimum-Lehrer als Derivat | Faktor A von Plan T g3 (52.000 gegen 26.000) traegt den Wert nicht | `PREREG_entity_g3_window.md` par.14; teilweise ersetzt durch die Regel des Asts par.15.3 dort |
| Korrektur des Rest-Versatzes, Seite B (Spec-Feld `v' = 0,5 + a_r + s_r (v - 0,5)`, nicht gebaut) | Achsenabschnitt mit Einpass an g3 in einer Runde deutlich unter 0 UND Faktor B von Plan S traegt (Stand 2026-12-13: Faktor B verliert, Ausloeser nicht erfuellt) | ebd. par.14, par.10 |
| Kuerzerer Generationstakt | "Netz in der Schleife stabil"; Messgroesse noch nicht festgelegt (par.7 Nr. 4) | ebd. par.14 |
| K7 (Abweichung dort, wo Suche und Prior auseinanderliegen; Motor-Umbau) | Ergebnis der Diagnosen Diag-1 und Diag-2 (seit 2026-12-19; ein Lauf der Weg-C-Arme in g3 ist nicht zu finden, dort par.10.1) | `PREREG_entity_deviation_excursion_benefit.md` par.7, par.10.4 |

## par.3 Kandidaten fuer Plan T4 (Trainingshebel, Wert-Kopf und Policy-Ziel)

| Nr. | Kandidat | Fundstelle | Bau | Daten | Erwartung (HERLEITUNG) |
| --- | --- | --- | --- | --- | --- |
| T1 | lambda je Runde: kleineres lambda in R1/R2 als in R5 | `PREREG_entity_g3_window.md` par.11 B | GEBAUT: `--value-target-lambda-by-round` (`train.py:1772`, fuenf Werte R1..R5) | vorhanden | offline 0,001 bis 0,003 Brier nahe Epoche 2, unter der Arena-Schwelle rund 0,006 (ebd.); im Plan nur sichtbar, wenn der Effekt groesser ausfaellt |
| T2 | Wertziele der Kindstellungen der Wurzel (`root_child_q`) | ebd. par.14 | Verlust NICHT gebaut | Feld in normalen Drafting-Records: `engine/src/self_play.rs:4163-4188`; gezaehlt 2026-12-11 an `data/probe_g3_ref/selfplay_g3ref-s2-policy_20261211_1550_g10.pkl`: 1.434 von 1.434 Records mit `root_q` tragen es (2.044 Records gesamt) | greift am Auswendiglernen auf Partie-Ebene an (`PREREG_entity_g2_lambda_sweep.md` par.5); UNGEPRUEFT: Rekonstruierbarkeit der Kindzustaende (Zufall beim Kuppelplatten-Zug), Korrelation der Kind-Ziele einer Wurzel |
| T3 | TD-Bootstrap fuer den Formteil des Hauptkopfs (Ziel = verbuchter Teil plus Verteilung an einer spaeteren Stellung, Muster Zielquelle `d`) | ebd. par.14, par.15.5 Nr. 7 | gebaut und gemessen (g4-b22, par.12v) | vorhanden (Partien) | weniger Rauschen aus dem Partie-Ende, dafuer Netzfehler im Ziel (Praezedenz Horizont 3 schlechter als 2, `PREREG_bootstrap_horizon.md` par.9f); Hauptkopf spielt nur R5 und lehrt die R4-Bloecke. GEMESSEN 2026-12-28: +1,09, z +1,6, nicht uebernommen (par.12v) |
| T4 | Policy-Verlust nach Zielsicherheit gewichten | ebd. par.14 (Zielrauschen, Hebel 3) | GEBAUT mit EINEM Mass (Nachtrag 2026-12-20, am Code gelesen): `engine/py/policy_certainty.py`, Mass `target_entropy` aus dem gespeicherten Policy-Ziel, Einsatz `train.py:192` und `:1202`; nie gelaufen. Ein Mass aus einem Record-Feld ist weiter NICHT gebaut | Sicherheitsmass je Record fehlt; Kandidaten (UNGEPRUEFT): Besuchs-Entropie, Gumbel-Abstand der Finalisten, zweite Suche | Rauschboden: zwei Suchen desselben Netzes 0,76 nats auseinander, Zug verschieden in 26,5 Prozent (n 14.407, `PREREG_entity_g3_window.md` par.13.4) |
| T5 | weicheres Policy-Ziel (Temperatur) | ebd. par.14 (Hebel 2) | NICHT gebaut (grep `train.py` nach Temperatur des Ziels ohne Treffer, 2026-12-11) | vorhanden | wie T4; T4 und T5 greifen am selben Rauschen an und waeren im Plan ein vermengungsgefaehrdetes Paar |
| T6 | Rumpftiefe: 4 statt 2 Entity-Schichten (d_model 48, 4 Koepfe unveraendert), als eigener Ast mit Kaltstart auf demselben Korpus (Nutzer 2026-12-18: *"ja, nimm Rumpftiefe in den g4-Versuchsplan auf"*) | par.8 Nr. 1, par.6a (Rumpf traegt, Policy +0,19 nats) | Knopf vorhanden: `--entity-layers` (`train.py:4003`, Default 2; Rezept `models/entity_g3_train.recipe.json` `entity_layers` 2); UNGEPRUEFT, ob der native Inferenzpfad mehr als 2 Schichten liest | vorhanden | hebt eher die Policy als den Wert (par.6a: Wert spaet am Flach-Zweig); Rumpf ist 1,9 Prozent der Parameter, mehr Schichten verteuern die Inferenz wenig; jeder Warmstart bricht (par.3), darum Kaltstart mit 2 Seeds plus Arena |

Nicht in Plan T4, mit Grund:
- **Beitrag des Attention-Rumpfs** (`PREREG_entity_capacity_probe.md` par.4, Bauform-Vorschlag `PREREG_entity_g3_window.md`
  par.14): eine Ablation ohne Training, kein Faktor. Ihr Ergebnis kann eine Bauform-Frage fuer g4 ausloesen (Tiefe des
  Rumpfs), die dann als eigener Ast laeuft, weil eine neue Bauform jeden Warmstart bricht. Die Ablation ist gelaufen (par.6a: Rumpf traegt);
  die Tiefenfrage steht seit 2026-12-18 als T6 im Plan.
- **Hilfskoepfe am gemeinsamen Netz** (`PREREG_entity_aux_heads.md` par.7): ENTSCHIEDEN 2026-12-16 (par.7.8 dort): die Koepfe TRAGEN, ohne sie (g3-b23, Punktegewicht 0) verliert das Netz gegen g3-b18 gepoolt -1,83 Punkte je Partie (z -3,02, 80 Bloecke), gut die Haelfte in R1 am Startspielerstein; Punktegewicht 0,5 bleibt, g4 traegt die Koepfe weiter; kein Arm in Plan T4
  (STATUS Abschnitt 3); hier nur erinnert.

## par.4 Kandidaten fuer Plan S4 (Such- und Erzeugungsknoepfe auf dem g4-Erzeuger, vor der g4-Erzeugung)

| Nr. | Kandidat | Fundstelle | Bau |
| --- | --- | --- | --- |
| S1 | Adaptive Sims: Budget je Partie, Verteilung nach der Abweichung Suche gegen Netz | `PREREG_adaptive_sims.md` (registriert 2026-12-01 "fuer spaetere Generationen") | NICHT gebaut; Engine |
| S2 | Abbau der Huelle ueber die Generationen (`envelope_search_c` 1,0 -> 0,5 -> 0), je Generation ein Arm "ohne Huelle" als Fortschrittsmass | `tools/chains/entity_path_to_2000_report.md` Abschnitt 5a, Stufe 3 (Vorschlag, NICHT registriert) | Spec-Feld vorhanden (`net_mcts.rs:1149`), kein Bau |
| S3 | Entrauschte Policy-Ziele in der Erzeugung (mehrere Suchen je Stellung mitteln, ggf. nur R2-R4) | `PREREG_entity_g3_window.md` par.14 (Hebel 2) | NICHT gebaut; Engine, kostet Erzeugungszeit |
| S4 | Korrektur Rest-Versatz Seite B | par.2 (bedingt) | NICHT gebaut; Spec-Feld |
| S5 | Ast W / Tree Reuse in der Erzeugung | g3 Spur E und par.1 | Ast W ENTFAELLT (W2 2026-12-24: -3,69 Punkte je Partie, `PREREG_entity_search_knobs.md` par.4b); Tree Reuse je nach g3-Ergebnis |

Die Lesart-Faktoren aus Plan S g3 (M4, Einpass, Profil) werden in g4 nicht neu gemessen, sondern nach par.1
uebernommen.

### par.4a Arm S in der Erzeugung: Rechenzeit senken (Notiz 2026-12-14, Nutzer: *"fuer die erzeugung niederschreiben wie wir von der wanduhr runterkommen"*, *"wir koennen auch splitten. ein teil mit ein pass und ein teil mit zwei pass"*; KEIN Entscheid, nichts gebaut)

**Ausgangslage (geprueft 2026-12-14):**
- Die g3-Erzeugung lief mit **Einpass**: alle vier Manifeste (`data/manifest_g2-b90s{1,2}-{policy,excursion}_*.json`)
  tragen `MOSAIC_SINGLE_PASS_OTHER_VAL` 1; die Spec `g2-b90sN` hat kein Feld, und ohne Feld gilt die Umgebung
  (`engine/src/net_mcts.rs:2415`). Wanduhr dieser vier Laeufe zusammen 103.087 s fuer 36.000 Partien, 2,36-3,48 s je
  Partie, 10 Threads (teils unter Nebenlast).
- Kosten zwei Paesse gegen Einpass in der ERZEUGUNGSFORM: Smoke-Arme A/B 11,99 gegen 5,95 s je Partie (Faktor 2,01,
  je 100 Partien, `PREREG_entity_g3_window.md` Ergebnis A/B); **KORREKTUR 2026-12-14 (par.4b): diese Wanduhr-Zahlen
  sind GEBREMST** (dort "NACHTRAG 2026-12-11 nachmittags": derselbe Arm B nach Neustart 3,13 s statt 5,95, und die
  Arm-C-Lesart "doppelte `main`-Sims fast kostenlos" ist dort zurueckgenommen, +69 Prozent). Der Schluss "Mehrpreis
  sitzt zum Teil AUSSERHALB der Drafting-Suche" stuetzte sich auf diese Zahlen und gilt als ungestuetzt; das
  In-Prozess-Profil (`evaluations/artifacts/selfplay_cost_profile_g3_profile_{1pass,2pass}.json`, 20 Partien je Arm)
  legt das Gegenteil nahe (par.4b). In der Drafting-Suche allein 1,66-1,70 (`PREREG_entity_g3_experiment_plan.md`
  par.12b).
- S kostet 1,04-1,05 x Z (Drafting-Suche, par.12b). Staerke am selben Netz: S +5,33 ueber Z, Einpass -1,28 unter Z
  (Plan S), E+ (Einpass, Sims x 1,8) +1,59 ueber Z.

**Folge (HERLEITUNG):** reine S-Erzeugung kostete rund das 2,1-fache der g3-Erzeugung. Die Frage ist, welcher Teil der
Erzeugung den Mehrpreis wert ist.

**Wege, nach Bauaufwand:**

| Weg | Was | Kosten gegen g3 (HERLEITUNG) | Bau | Offene Frage |
| --- | --- | --- | --- | --- |
| W1 Split nach Partien (Nutzer) | Anteil q der Partien mit S-Spec, Rest Einpass wie g3 | rund 1 + 1,1 q (q = 0,5: rund 1,55) | keiner: zwei Self-Play-Laeufe, zwei Specs | Pass-Modus der LABELS je Teil festlegen (Suche aus der Spec, Labels aus `MOSAIC_SINGLE_PASS_OTHER_VAL`, Warnung `net_mcts.rs:861`); ein Korpus aus zwei Suchformen |
| W2 Split nach Runde | S nur in R3-R5 (dort sitzt der Gewinn: Netto je Runde par.12b), R1-R2 Einpass | unter W1 bei gleichem Anteil Zuege | Spec-Feld je Runde, Engine | nicht gemessen; Z-d (Split nach Baumtiefe) hat VERLOREN |
| W3 Split nach Ort | S in der Drafting-Suche, Einpass dort, wo der Mehrpreis ausserhalb sitzt | moeglicherweise nahe 1,0-1,3 | erst Kostenprofil, dann Engine | wo die 2,01 gegen 1,68 herkommen |
| W4 Einpass mit mehr Drafting-Sims | E+-Form; mehr `main` ist in der Erzeugungsform fast kostenlos (Arm C) | rund 1,0 | keiner (Spec) | E+ ist +1,6 ueber Z, aber S +5,3: W4 ersetzt S nicht |

**Was vor einem Entscheid zu messen waere:**
1. **Kostenprofil der Erzeugungsform** (Einpass gegen Z gegen S, je 100 Partien, exklusiv, mit Aufteilung nach
   Knotenart und Runde): klaert W3 und gibt allen Kostenzahlen oben einen Messwert. Benannter Nutzniesser: Wahl
   zwischen W1 bis W4.
2. **Arena S gegen Einpass in der Erzeugungs-Spec** (heute nur ueber Z verkettet: S +5,33 und Einpass -1,28 je gegen
   Z; direkter Abstand NICHT gemessen).
3. **Korpusqualitaet:** keine Arena sagt, ob ein S-Korpus ein besseres Netz ergibt (Suchknoepfe, die die Arena
   heben, haben den Korpus nicht immer verbessert). Belegbar nur ueber ein Training auf einem S-Teilkorpus; das
   gehoert in Plan S4 (par.4) bzw. Plan T4.
   **Diversitaet** (Nutzer 2026-12-14: *"es gibt zumindest bessere diversitaet"*): fuer W1 HERLEITUNG, nicht
   gemessen; der zweite Pass aendert die Zugwahl an 49 % der Wurzeln (`PREREG_entity_g3_experiment_plan.md` par.12b
   Stufe 1, Einpass gegen Z), ein Korpus aus zwei Suchformen streut also an vielen Stellen anders. Messbar mit der
   Erzeugungs-Sonde aus `PREREG_tree_reuse.md` par.5.1 Nr. 1 (je 100 Partien gleicher Seeds: zustandsbasierte
   Neuheit `tools/probes/*novelty*`, Anteil distinkter Bretter zu Rundenbeginn, KL der Policy-Ziele gegen den Prior,
   erste Abweichung gegen die Bezugspartie); dieselben Partien liefern das Kostenprofil aus Punkt 1. Diversitaet ist
   ein Argument FUER den Split, ersetzt aber nicht Punkt 3. Registrierung der Sonde: par.4b.
4. **Netz-Tiling:** S ist mit Loeser-Tiling gemessen; ein S-Arm in der Netz-Tiling-Messung S4 ist bei der
   Netz-Tiling-Sitzung vorgeschlagen (2026-12-14). Die S0-Tiling-Wahl liest S nicht (`self_play.rs:2898`), der Gewinn
   kommt aus der Suche.

### par.4b Erzeugungs-Sonde E/Z/S: Registrierung VOR dem Lauf (2026-12-14)

Setzt die Messpunkte 1 (Kostenprofil) und Diversitaet aus par.4a um; NICHTS gelaufen ausser Trockenlaeufen (Kette
`-DryRun`, Auswertung an Smoke-Material, Rezept-Lader). Benannter Nutzniesser: die Wahl zwischen W1 bis W4 (par.4a),
also die Erzeugungs-Form von g4. Start nach dem Seed-Duell auf Wort des Nutzers.

**Bau (geprueft 2026-12-14):**
- Rezept `models/entity_g4_generation_probe.recipe.json`, Klassen `e-1pass`, `z-2pass`, `s-2pass-sym`. Gegen die
  g3-Klasse `s1-policy` (`models/entity_g3_generation.recipe.json`) per `tools/recipe_config.resolve` verglichen: Arm E
  unterscheidet sich NUR in `version`, `seed`, `games` (Args und Env gleich).
- Spec `models/g2-b108s1.spec.json` = g2-b90s1 plus `two_pass_symmetric` 1, byte-gleich zu `models/g2-b104s1.spec.json`
  (Arena-Kennung von S); Kennung vor dem Anlegen gegrept (g2-b107sN ist in `PREREG_entity_g3_experiment_plan.md` fuer
  Arm T reserviert, g2-b108 frei).
- Kette `tools/chains/entity_g4_generation_probe.ps1` (Arme nacheinander E, Z, S; `-DryRun`; Status
  `logs/g4_generation_probe.status`; Abbruch bei MOSAIC_*-Shellvariablen, laufender Arena, Self-Play, Sonde, Build, vorhandenen
  Zieldateien; ein laufendes `train.py` bricht nicht ab, wird als Nebenlast gemeldet und ins Artefakt geschrieben).
  Schalter `-Profile` (Kostenprofil, 50 Partien je Arm) und `-Divergence` (KL gegen den Prior), beide Standard AUS.
- Auswertung `tools/probes/generation_probe_report.py`, Artefakt `evaluations/artifacts/g4_generation_probe.json` mit
  `laufzeit`-Block (Erzeugung, Summe der Manifest-Wanduhren) und `laufzeit_auswertung`.

**Arme.** Gemeinsam: Netz `models/alphazero_g2-b87s1_moments_leafeu.onnx` (der Export der g3-Erzeugung, Manifest
`data/manifest_g2-b90s1-policy_20261212_115803.json` `cli_args.model`), Klasse policy (Weg C, `deviate_prob` 1,0, sims 400,
chunk 50, 10 Threads), Seeds Basis 20296000 (Chunk-Seed = Basis + Chunk-Index, also 20296000 und 20296001; kein Manifest und
keine Prereg im Baum nutzt 20296xxx: `data/manifest_*` auf `cli_args.seed` 20280000-20299999 durchgesehen), je 100 Partien.

| Arm | Klasse | Spec (Suche) | `MOSAIC_SINGLE_PASS_OTHER_VAL` (Labels, und Suche mangels Spec-Feld) | Version (Dateien) |
| --- | --- | --- | --- | --- |
| E | `e-1pass` | `g2-b90s1` | 1 | `g2-b90s1-g4probe-e` |
| Z | `z-2pass` | `g2-b90s1` | 0 | `g2-b90s1-g4probe-z` |
| S | `s-2pass-sym` | `g2-b108s1` | 0 | `g2-b108s1-g4probe-s` |

Begruendung zum Pass-Modus: die Suche liest `single_pass_other_val` aus der Spec und faellt ohne Feld auf die Umgebung
zurueck (`engine/src/net_mcts.rs:2415`), die Label-Pfade lesen die Umgebung (`net_mcts.rs:1375-1385`); weichen beide ab, warnt
`self_play::run_net_self_play` (`net_mcts.rs:858` Warntext, Aufruf `self_play.rs:11311`). Alle drei Specs tragen das Feld
NICHT (geprueft, die Kette prueft es vor dem Start), also entscheidet die Klassen-Umgebung beide Seiten gleich: keine
Warnung. E ist die g3-Form (`MOSAIC_SINGLE_PASS_OTHER_VAL` 1 aus dem Rezept, `net_mcts.rs:2415`). Z und S brauchen 0:
S mit Einpass ist ein harter Spec-Fehler (`net_mcts.rs:2435`). Folge fuer S, UNGEPRUEFT in der Wirkung: `two_pass_symmetric`
ist ein Feld der SearchConfig (`net_mcts.rs:1390-1401`), die Label-Pfade ohne SearchConfig mitteln also nicht symmetrisch;
S ist damit "symmetrische Suche, Standard-Labels mit zwei Paessen", wie in der Arena (dort gibt es keine Labels). Der
Rezept-Waechter (`expect_engine_config`) liest nur die Umgebung (`lib.rs:1162`), sieht die Spec also nicht; darum die
statische Pruefung in der Kette.

**Messgroessen** (n, Grundmenge, Einheit; jeweils gegen den Verbraucher gelesen):
1. **Kosten, Wanduhr:** n = 100 Partien je Arm, Grundmenge Erzeugungsform wie g3, Einheit s Wanduhr je Partie bei
   10 Threads (`laufzeit.s_je_partie` des Manifests); Verbraucher: die g3-Zahlen in par.4a (2,36-3,48 s je Partie, gleiche
   Einheit). Dazu Verhaeltnis zu E.
2. **Kosten, Ort:** `-Profile`, n = 50 Partien je Arm, im Prozess (`tools/probes/selfplay_cost_profile.py`, chunk 10, NICHT
   dieselben Partien wie Punkt 1), Einheit Thread-Sekunden je Partie (Summe ueber Threads, nicht Wanduhr). Aufteilung nach
   Messpunkt (Netz-Inferenz, Bootstrap, Tiling, Suche), und der Mehrpreis gegen E in "in der Suche" (`gumbel_search_ns`)
   und "ausserhalb" (Rest). **Knotenart und Runde liefert das Profil NICHT** (`profiling.rs` kennt Messpunkte, keine
   Knotenarten). Ersatz, keine Zeit: Suchen und Sims je Knotenart und Runde aus `search_sims.executed` der Records
   (Einheit je Partie); sie sagen, WORAUF ein zweiter Pass je Blatt aufschlaegt, nicht wie viel er kostet.
3. **Diversitaet** (je Arm, gleiche Seeds):
   - Anteil distinkter Kuppelbretter zu Rundenbeginn (n = Partien, Grundmenge erster Record je Runde, Einheit Anteil
     distinkter Bretter), in drei Feinheiten (`slots`, `plates`, `full`). Neuheit gegen E (Anteil der Bretter, die E nicht
     hat, Wilson-KI) mit Lesehilfe "E zweite gegen erste Haelfte". Trockenlauf an den Smoke-Armen (30 Partien): `plates` und
     `full` sind ab Runde 2 zu 100 Prozent distinkt (saettigt, nicht aussagefaehig), nur `slots` in R2-R4 unterscheidet.
   - Erste Abweichung der gespielten Zuege je Paar gleicher Seed (Z gegen E, S gegen E, S gegen Z; n = Paare, Einheit
     Record-Index und Runde). Trockenlauf Smoke: alle 17 Paare weichen ab, Median Record-Index 3, alle in Runde 1: der
     Anteil saettigt, aussagekraeftig ist der Index.
   - Mittlere Entropie der Policy-Ziele (nat, Records mit mehr als einer Aktion).
   - KL(Suchpolicy || Prior) je Runde und Knotenart: `tools/probes/net_search_divergence.py` laeuft auf Entity-Records
     (Encoder `entity`, Netz g2-b87s1.pth, Val-Cache-Schluessel aus `models/manifest_train_g2-b25s1_p_20261203_163844.json`
     wie `tools/chains/entity_g3_divergence_sims.ps1`), Grundmenge Records mit `root_q` und mehr als einer legalen
     Aktions-ID. Schalter `-Divergence`, auf cuda oder `-DivergenceDevice cpu`; im Trockenlauf NICHT gelaufen (Last).
   - **Fehlt:** `tools/probes/state_novelty_probe.py` (zustandsbasierte Neuheit aus `PREREG_tree_reuse.md` par.5 Nr. 1) ist
     seit Commit d55382ee geloescht und war auf die Wuerfel-Sonden (`data/probe_asym`) zugeschnitten; das Bretter-Mass oben
     ist der kleine Ersatz, nicht dasselbe Instrument (kein Platzierungs-JS, kein M3). Die gepaarte Abweichung nach Runde
     (Wuerfel-Phase) entfaellt, da die Klasse keine Wuerfel hat.
4. **Die sechs Standard-Kennzahlen** (CLAUDE.md, "Standard-Kennzahlen") aus den Records ueber
   `tools/corpus_sanity_check.py` (`auswerten`; Quelle letzter Record je Partie, `score_geo`, `scoring_tile_points`; n =
   Partien und Seiten je Arm, Einheit je Partie und Seite): Reihenauslastung, Spaltenauslastung, Strafleiste (Steine je
   Partie und Seite), Punkte je Wertungsplatte, eigene Punkte, Margin (je Seite per Konstruktion 0 im Mittel, darum
   zusaetzlich der Betrag |Differenz| je Partie). Alle ableitbar; die Strafleiste zaehlt Steine, nicht Strafpunkte.

**Kosten (HERLEITUNG, nichts davon gemessen in dieser Sonde):**
- Aus den Smoke-Zahlen 5,95 (Einpass) und 11,99 s (zwei Paesse) je Partie, je 100 Partien: Z = 2,01 x E, S = 1,04-1,05 x Z =
  rund 12,5-12,6 s je Partie; E 100 x 5,95 = rund 10 Minuten, Z rund 20, S rund 21, zusammen rund 51 Minuten.
  **Diese Basis ist GEBREMST** (`PREREG_entity_g3_window.md` "NACHTRAG 2026-12-11 nachmittags": Arm B sauber 3,13 s, das
  In-Prozess-Profil 2,53 s) und wird deshalb nur als obere Schranke genannt.
- Aus dem sauberen Wert E = 3,13 s (`data/manifest_g2-b90s1-speedprobe-b100_*`, g3-Erzeugung 3,48 s je Partie) und den
  Profil-Verhaeltnissen aus den Artefakten `selfplay_cost_profile_g3_profile_{1pass,2pass}.json` (n = 20 Partien je Arm,
  Spec g2-b90s1, Export leafeu): Wanduhr 2,53 gegen 3,77 s (Faktor 1,49), Thread-Zeit 20,81 gegen 33,98 s (Faktor
  1,63). Daraus Z rund 4,7-5,1 s, S rund 4,9-5,4 s je Partie; E rund 5, Z rund 8, S rund 9 Minuten, zusammen rund 22
  Minuten, plus Profil rund 10 Minuten (50 Partien je Arm).
- **Ort des Mehrpreises, vorab aus denselben Profilartefakten (gerechnet 2026-12-14, n = 20 je Arm):** Mehrpreis 13,17
  Thread-s je Partie, davon 12,77 in der Suche (97 Prozent), 0,40 ausserhalb (3 Prozent). Erwartung der Sonde daher:
  der Mehrpreis sitzt nahezu vollstaendig in der Suche, W3 hat wenig zu holen. Die Sonde ersetzt n = 20 durch n = 50 und
  fuegt S hinzu.

**Leseregel (BESCHREIBEND, kein Tor).** Die Sonde entscheidet nichts; der Nutzer waehlt zwischen W1 bis W4 (par.4a). Berichtet
werden die Zahlen aus 1 bis 4 je Arm und die Differenzen gegen E, ohne Schwelle fuer Diversitaet und Kennzahlen.
**Schwelle fuer W3 (VORSCHLAG, vorab festgelegt, nicht beschlossen):** W3 wird verfolgt, wenn der Anteil des Mehrpreises
(S minus E, Thread-Sekunden je Partie aus dem Profil) AUSSERHALB der Suche mindestens 50 Prozent betraegt; dann spart W3
mindestens die Haelfte des Mehrpreises (Kosten E plus Mehrpreis in der Suche, `w3_kosten_gegen_E_herleitung` im
Artefakt). Zwischen 20 und 50 Prozent: beschreiben, Nutzer-Entscheid; unter 20 Prozent: W3 faellt aus Kostensicht, es ist
nichts zurueckzubauen. Die 50 Prozent sind eine Setzung (Mehrheit); die Profilartefakte sagen vorab rund 3 Prozent.
Messfehler-Lesart: Wanduhr unter Nebenlast ist GEBREMST und nur als Verhaeltnis zwischen Armen brauchbar, wenn die Last
waehrend aller drei Arme gleich war; Start darum exklusiv (Staffelstab), mit Training auf der GPU markiert die Kette die
Last, die Planungsgroesse ist dann nicht gesichert.

### par.4b ERGEBNIS (2026-12-14): Kosten und Diversitaet gemessen, Divergenz-Schritt abgebrochen

Lauf `tools/chains/entity_g4_generation_probe.ps1 -Profile -Divergence -DivergenceDevice cpu`, Start 18:27, exklusiv (keine
Nebenlast beim Start gemeldet, GPU frei). Artefakt `evaluations/artifacts/g4_generation_probe.json`. Grundmenge je Arm 100
Partien gleicher Seeds, Threads 10; Profil je Arm 50 Partien.

| Arm | Wanduhr s je Partie (Erzeugung) | zu E | Thread-s je Partie (Profil) | Sims je Partie |
| --- | --- | --- | --- | --- |
| E Einpass | 3,24 | 1,00 | 21,2 | 57.234 |
| Z zwei Paesse | 4,89 | 1,51 | 35,1 | 56.460 |
| S symmetrisch | 4,36 | 1,34 | 34,2 | 56.997 |

- **W3 faellt aus Kostensicht** (Schwelle par.4b): Mehrpreis S minus E 13,0 Thread-s je Partie, davon 1,2 Prozent
  ausserhalb der Suche (Z: 0,8 Prozent); unter 20 Prozent.
- **Diversitaet** (Anteil distinkter Rundenanfangsbretter, Feinheit Slots, n 100 je Runde): R2 E 0,24 / Z 0,26 / S 0,23;
  R3 0,34 / 0,53 / 0,46; R4 0,36 / 0,41 / 0,31. Feinere Feinheiten (Platten, voll) sind ab R2 in allen Armen 1,0.
  Beschreibend, keine Schwelle.
- **Margin-Betrag** je Partie: E 17,3, Z 15,5, S 16,1 Punkte.
- **Divergenz-Schritt ABGEBROCHEN** (`net_search_divergence.py`, Code 1): die 30 Sonden-Dateien fielen in keine Klasse
  ("ohne Klasse 30") und der Val-Cache `data/.cache_f0c3b3d97ac7.h5` fehlt (Neubau nur mit `--allow-build`). Ursache
  (geprueft): die Kette uebergab weder `--class-prefix selfplay_` (Klasse = Praefix, `net_search_divergence.py:470-478`) noch
  `--allow-build` (der Cache haengt an genau diesen 30 Dateien); die Vorlage `entity_g3_divergence_sims.ps1:9` hat beides.
  Der Trockenlauf druckt nur Befehle, der Pfad lief nie ende-zu-ende. Fix in der Kette nachgetragen (`65ef8b1a`).
- **Divergenz NACHGELAUFEN** (2026-12-14 20:50, Nutzer-Wort, direkter Skriptaufruf mit den zwei Argumenten, cpu,
  exklusiv; Artefakt `evaluations/artifacts/g4_generation_probe_divergence.json`, 187 s plus Cache-Bau 149 s). Grundmenge
  Zuege mit Suche je Arm (E n 14.568, Z 14.164, S 14.398), Netz g2-b87s1, Blattwert p:

  | Arm | Anteil |dq| > 0,10 | Zug ungleich Prior | KL P50 |
  | --- | --- | --- | --- |
  | E Einpass | 0,274 | 0,511 | 0,663 |
  | Z zwei Paesse | 0,200 | 0,512 | 0,689 |
  | S symmetrisch | 0,287 | 0,495 | 0,602 |

  Beschreibend: die Suche weicht in allen Armen in rund der Haelfte der Zuege vom Prior ab; S hat die kleinste
  KL-Mitte, Z den kleinsten Anteil grosser Wertsprunge. Kein Arm erzeugt deutlich mehr Suchinformation als E.

## par.5 Vorschlag zur Planform (HERLEITUNG des Koordinators, kein Entscheid)

- **Plan T4: 2^(4-1), 8 Laeufe zu je 2 Seeds, Aufloesung IV**, mit T1 bis T4 als Kandidaten. Gruende: T1 ist gebaut
  und kostet nichts; T2 und T3 sind die zwei Ideen gegen das Auswendiglernen des Werts, die nicht schon in g2 oder g3
  gelaufen sind; T4 statt T5, weil beide am selben Rauschen angreifen und T4 die Stellungen nicht verschiebt. Mit
  T5 als fuenftem Faktor waeren es 16 Laeufe (Aufloesung V), also doppelte Kosten (g3: rund 55 bis 65 GPU-Stunden
  fuer 8 Laeufe, `PREREG_entity_g3_experiment_plan.md` par.10.5).
- **Plan S4: 2^(4-1) auf dem g4-Erzeuger** mit S1 bis S3 und einem vierten Knopf nach dem g3-Ergebnis (S4 oder S5).
  S1 und S3 sind Engine-Bauten.
- **Sichtbarkeit:** Haupteffekt sichtbar ab rund 0,9 Punkten (Plan T g3, par.3 dort); die belegten Hebel der Linie
  liegen bei 1,3 bis 1,6 Punkten. T1 liegt offline unter der Arena-Schwelle und waere auch bei Erfolg moeglicherweise
  nicht nachweisbar (Pflichtvermerk nach Skill-Schritt 4).

### par.5a Planform-Vorschlag nach dem Stand vom 2026-12-20 (HERLEITUNG des Koordinators, kein Entscheid)

**UEBERHOLT 2026-12-23 fuer den Trainingsteil (Plan T4 und T6): es gilt par.12.** Plan S4 bleibt Vorschlag.

Nutzer 2026-12-20 auf die Frage nach Faktorzahl und c_scale: *"das solltest du mir eigentlich vorschlagen"*. Stand
der Kandidaten (alles dort nachgelesen): T4 ist raus (par.7 Nr. 7), mit ihm T5 und S3, weil das Thema Zielrauschen
fuer g4 geschlossen ist (par.7 Nr. 8); T1 ist gebaut, T2 und T3 sind nicht gebaut, T6 (Rumpftiefe) ist als Knopf da,
bricht aber den Warmstart (die g3-Rumpfe starten aus dem Netz der Vorgeneration, `tools/chains/entity_g3_b20.ps1`
Zeile 113 `$load = "g2-b87s$s"`); S1 ist nicht gebaut, S4 ist nicht ausgeloest (par.2), Ast W ist gebaut,
`c_scale` ist ein Prozess-Knopf (`MOSAIC_GUMBEL_C_SCALE`, `engine/src/net_mcts/gumbel.rs:62-75`: "NICHT pro Seite
setzbar").

- **Plan T4 (GPU, auf dem g4-Fenster, Warmstart aus g3-b31): 2^(4-1), 8 Zellen zu je 2 Seeds, Aufloesung IV.**
  Faktoren T1 (lambda je Runde), T2 (Wertziele der Kindstellungen), T3 (TD-Bootstrap des Formteils) und als
  vierter ein Lernplan-Faktor aus par.8 Nr. 3d (mehr Epochen mit `--lr-t-max` gleich der Epochenzahl, damit die
  Lernrate wirklich abklingt; heute endet der Lauf bei rund 75 Prozent der Start-Lernrate, dort nicht nachgelesen).
  Grund: der Schwerpunkt g4 ist das Netz (par.8), und "lernt es genug" ist mit einem Lernplan-Faktor direkt
  messbar, ohne Bau. Voraussetzung: T2 und T3 werden waehrend der Erzeugung gebaut (rund 48 h CPU, par.11d Nr. 6),
  sonst schrumpft der Plan auf 2^2 mit T1 und Lernplan (4 Zellen, voll aufgeloest). T1 bleibt mit dem Vorbehalt
  par.5 (offline unter der Sichtbarkeit).
- **T6 als eigener Ast neben dem Plan:** Kaltstart mit 4 Entity-Schichten auf demselben Fenster, 2 Seeds, dazu als
  Vergleich ein Kaltstart mit 2 Schichten (sonst vermengt die Arena Tiefe mit Warmstart). Vorher pruefen, ob der
  native Inferenzpfad mehr als 2 Schichten liest (par.3, UNGEPRUEFT).
- **NACHTRAG 2026-12-24 zu Plan S4: der Faktor Ast W ist heraus** (W2 verloren, `PREREG_entity_search_knobs.md` par.4b); es
  bleiben Huellen-Abbau und `c_scale`, also hoechstens ein 2^2.
- **Plan S4 (CPU, Arenen am g3-b31 mit der ST/H2/S-Spec): 2^3 voll, 8 Zellen zu je 2 Seeds**, Faktoren Ast W
  (`world_check` 2), Huellen-Abbau S2 (`envelope_search_c` 1,0 gegen 0,5) und `c_scale` (1,0 gegen 0,5; das
  Werkzeug nennt 0,269 als Gleichgewicht, par.11c, die Gegenprobe von 0,3 in der 2D-Linie verlor zehn Punkte
  Summe, `gumbel.rs:35-48`). Bedingung fuer `c_scale`: vorher in die `SearchConfig` ziehen (Praezedenz
  `implicit_minimax_alpha`, dort genannt), damit es pro Seite in der gepaarten Arena laeuft; ohne den Umzug faellt
  `c_scale` heraus und S4 ist ein 2^2. Fuer Ast W vorher pruefen, ob `world_check` mit ST zusammen laeuft (par.7
  Nr. 6, UNGEPRUEFT). Zeitpunkt: NACH der Erzeugung bzw. auf der Maschine, die nicht erzeugt; die Erzeuger-Spec ist
  entschieden (par.11d), ein tragender S4-Knopf geht in die Arena-Specs von g4 und in den Erzeuger von g5. Kosten
  (HERLEITUNG aus t110: 4.251 s je 200 Paare bei 14 Threads): 16 Laeufe rund 19 h auf einer Maschine.
- **Sichtbarkeit** wie par.5: Haupteffekt ab rund 0,9 Punkten je Partie.

## par.6 Vorarbeiten in den Luecken des g3-Fahrplans

Bezug sind die Phasen und Spuren von `PREREG_entity_g3_experiment_plan.md` par.10.3 und par.10.7. Engine-Code fuer g4
muss zum EINEN Wheel-Bau nach der g3-Erzeugung fertig sein (ebd. par.10.1 Nr. 2), sonst braucht es vor der
g4-Erzeugung einen zweiten Bau mit Anker-Invarianz. Record-Felder, die ein g4-Faktor braucht, muessen VOR der
g4-Erzeugung im Wheel sein (Projektlehre: ein spaeter gebautes Feld fehlt der ganzen Generation).

| Vorarbeit | Last | g3-Phase | Nutzniesser |
| --- | --- | --- | --- |
| Lernbarer Anteil des Zielrauschens: zwei Suchen je Stellung mitteln, Prior gegen den Mittelwert stellen | CPU, Sonde | Spur D (CPU-Luecke) | entscheidet, ob T4 / S3 ueberhaupt Hebel haben (ersetzt die ungepruefte Halbierung aus par.13.4 des g3-Fensters) |
| Attention-Ablation an g2-b87s1/s2 (Rumpf aus, Flach-Zweig aus) | GPU kurz, kein Training | Phase 1 (GPU frei) | Bauform-Frage g4 |
| Kind-Ziele pruefen: Rekonstruierbarkeit der Kindzustaende, Korrelation der Kind-Ziele einer Wurzel | Dateiarbeit | Phase 1 | T2 |
| Sicherheitsmass je Record festlegen; falls ein neues Record-Feld noetig ist, in den Wheel-Bau | Code | Phase 1-2 | T4 |
| Python-Bau der Verluste T2, T3, T4 (und T5, falls gewaehlt) | Code | Phase 1-4 | Plan T4 |
| Engine-Bau S1 (adaptive Sims), S3 (Mehrfachsuche), S4 (Spec-Feld Seite B) | Code, Kompilat im Wheel-Bau | Phase 1-2 schreiben | Plan S4 |
| Profil von T1 festlegen (R1/R2-Werte) aus der Nachrechnung | Dateiarbeit | jederzeit | T1 |

### par.6a Attention-Ablation an g2-b87: Registrierung VOR dem Lauf (2026-12-13)

Nutzer 2026-12-13: Freigabe "nur ablation und die sonde" (GPU der Hauptmaschine). Diagnose ohne Verdikt, kein
Training, kein Faktor; sie beantwortet par.8 Nr. 1 ("Beitrag des Attention-Rumpfs gegen Flach-Zweig und Fusion").

- **Werkzeug:** `tools/probes/entity_role_ablation_probe.py` Punkt 7 (`--branch-only`). Je Netz ohne Nachtraining
  drei Arme, je GANZ auf den Mittelwert aus der Auswahlhaelfte gesetzt: (rumpf) Ausgang des Entity-Rumpfs
  `trunk.flat`, (flach_zweig) Ausgang `flat_branch.relu`, (beide) als Kontrolle.
- **Netze:** `models/alphazero_g2-b87s1.pth`, `..._s2.pth` (Warmstart-Basis von g3 Plan T); Rollen-Etikett `actor`
  fuer beide (nur Beschriftung im Artefakt).
- **Daten:** Tessa-Val-Satz `data/window_entity_g1_k12_val.txt` (150 Dateien), Haelften per Datei (Seed 20261201),
  4.000 Zeilen je Runde und Haelfte. Cache: der alte `.cache_eb9c542319c1.h5` passt NICHT mehr (Schluessel enthaelt
  `NUM_ACTIONS`, seit Netz-Tiling S1 451 statt 415, config.py:85); neu gebaut mit unveraendertem Bestandscode als
  `.cache_596c45d319c4.h5`. g2-b87 hat 415 Aktionen: die Sonde kuerzt Policy-Ziel und Legalmaske auf 415
  (`narrow_policy_width`, Abbruch, falls das Ziel jenseits 415 Masse traegt; Zaehlung im Artefakt `policy_breite`).
  Erster Startversuch am 2026-12-13 brach an diesem Schluessel ab, bevor ein Netz gerechnet war. Der Satz ist fuer b87 fremd (Tessa-Erzeugung); das ist gewollt (fester Massstab), heisst aber:
  absolute Verluste sind nicht mit den g2/g3-Val-Werten vergleichbar, nur die gepaarten Differenzen zaehlen.
- **Messgroessen:** je Arm gepaarte Differenz zum unveraenderten Netz auf denselben Zeilen, je Runde R1-R5, R3-R5 und
  gesamt: Policy-Verlust, KL der Policy, Brier des Wert-Hauptkopfs, `brier_leaf` (R1-R4 Rundenblock); KI 95 % per
  Datei-Bootstrap (1000 Ziehungen).
- **Lesart (vorab festgelegt, beschreibend):** (a) Rumpf-Arm mit KI ueber 0 auf Policy UND Brier und mindestens so
  gross wie der Flach-Arm: der Attention-Rumpf traegt, die Tiefen-/Breitenfrage in g4 gilt dem Rumpf. (b) Rumpf-Arm
  KI schliesst 0 ein, Flach-Arm nicht: der Rumpf ist bei 1,9 Prozent der Parameter nahezu tot; g4-Frage ist dann,
  ob er mehr Kapazitaet braucht oder weg kann. (c) beide gross: beide Wege tragen, keine Bauform-Folgerung ohne
  Arena. Zwischenfaelle werden beschrieben, nicht in (a)-(c) gezwungen. Kein Arm ersetzt eine Arena-Kante (par.8 3f).
- **Aufruf** (GPU, Laufzeit ins Artefakt; daneben keine CPU-Messung):
  `python -X utf8 -u tools/probes/entity_role_ablation_probe.py --branch-only --device cuda --checkpoints
  models/alphazero_g2-b87s1.pth models/alphazero_g2-b87s2.pth --net-roles actor actor --net-seeds 1 2
  --out evaluations/artifacts/entity_branch_ablation_g2-b87.json`

**ERGEBNIS 2026-12-13** (Artefakt `evaluations/artifacts/entity_branch_ablation_g2-b87.json`; Grundmenge Pruefhaelfte,
n = 20.000 Zeilen je Netz, 4.000 je Runde; Einheit Policy nats je policy-gewichteter Zeile, Brier Quadratfehler je
Zeile; gepaart abladiert minus unveraendert, KI 95 % Datei-Bootstrap; 102 s Wanduhr fuer beide Netze, GPU; Kuerzung auf
415 Aktionen: 0 Zielmasse, 0 legale Zell-IDs entfernt):

| Arm | Seed | dPolicy gesamt | dBrier Hauptkopf gesamt | dBrier gelesener Wert gesamt | dBrier R5 |
|---|---|---|---|---|---|
| rumpf | s1 | +0,195 [+0,185; +0,206] | +0,0094 [+0,0068; +0,0117] | +0,0059 | +0,0029 (KI schliesst 0 knapp ein) |
| rumpf | s2 | +0,194 [+0,184; +0,204] | +0,0078 [+0,0054; +0,0099] | +0,0058 | +0,0038 |
| flach_zweig | s1 | +0,358 [+0,346; +0,369] | +0,0414 [+0,0348; +0,0475] | +0,0394 | +0,0866 |
| flach_zweig | s2 | +0,355 [+0,343; +0,366] | +0,0398 [+0,0335; +0,0457] | +0,0378 | +0,0847 |
| beide | s1 | +0,738 | +0,0370 | +0,0377 | +0,0856 |
| beide | s2 | +0,726 | +0,0363 | +0,0379 | +0,0846 |

- **Lesart nach der Registrierung: Zwischenfall zwischen (a) und (c), beschrieben, nicht eingeordnet.** Der Rumpf
  traegt: KI ueber 0 auf Policy und Brier in beiden Seeds; er erreicht aber nicht die Groesse des Flach-Arms ((a)
  verlangt "mindestens so gross"). (b) trifft nicht zu. Beide Seeds stimmen auf zwei Stellen ueberein.
- **Verteilung:** der Rumpf traegt vor allem die POLICY (rund 55 Prozent des Flach-Arm-Schadens, bei 1,9 Prozent der
  Parameter laut `PREREG_entity_capacity_probe.md` par.4), am staerksten in R1 (+0,29 nats); fuer den WERT ist er
  klein (Brier rund ein Fuenftel des Flach-Arms; R5 nahe 0, R1 uneinheitlich: s1 +0,009, s2 +0,002). Der Wert, besonders spaet (R4/R5), haengt am
  Flach-Zweig. Policy-Schaden "beide" (+0,73) liegt ueber der Summe der Einzelarme (+0,55): die Zweige ersetzen
  einander teilweise.
- **Folge fuer par.8 Nr. 1 (HERLEITUNG, kein Entscheid):** ein toter Rumpf ist ausgeschlossen; die Frage "mehr
  Tiefe" gilt fuer die Policy eher dem Rumpf (hoher Beitrag je Parameter), fuer den Wert eher dem Flach-Zweig bzw.
  der Fusion. Grenze: Mittelwert-Ablation ohne Nachtraining ueberschaetzt den Schaden gegenueber einem ohne den Zweig
  trainierten Netz und sagt nichts ueber Spielstaerke (par.8 3f); der Val-Satz ist fuer b87 fremd (nur Differenzen).

## par.7 Offene Nutzer-Entscheide

1. Faktorzahl von Plan T4: 4 Faktoren / 8 Laeufe (Vorschlag) oder 5 bis 8 Faktoren / 16 Laeufe.
2. Auswahl der Faktoren aus T1 bis T5 (Vorschlag par.5) und ob Plan S4 so gebaut wird.
3. Welche Vorarbeiten aus par.6 in den g3-Fahrplan aufgenommen werden (sie laufen nur in Luecken und verschieben
   keine g3-Phase; Engine-Code nur, wenn er zum Wheel-Bau fertig sein kann).
4. Messgroesse fuer "Netz in der Schleife stabil" (Ausloeser des kuerzeren Takts).
5. Ob der Huellen-Abbau (S2) als Ast registriert wird; bisher nur Vorschlag.
6. **ENTSCHIEDEN 2026-12-20 (Nutzer: *"nimm das fuer g4 mit"*), Anlass Lagebericht
   `tools/chains/entity_gap_report_g3.md` Abschnitt 3.2a (gebaut, aber nie gelaufen):** in g4 werden gemessen
   - T1 lambda je Runde und T4 Zielsicherheit (Mass `target_entropy`) als Faktoren von Plan T4. T1 liegt nach der
     Offline-Zahl in par.3 unter der Sichtbarkeit des Plans (par.5); es laeuft trotzdem mit, das Ergebnis wird mit
     diesem Vorbehalt gelesen.
   - (GEMESSEN 2026-12-24, VERLIERT, bleibt aus) Ast W, mehrere Welten bei knappen Zuegen (`PREREG_entity_search_knobs.md` par.4b; gebaut 2026-12-13, Specs
     `models/g3-b15sN.spec.json`, nie gelaufen) als Kandidat von Plan S4. `models/g3-b15s1.spec.json` unterscheidet sich von
     der Champion-Spec in `world_check` 2 und `leaf_value_round_scale` (verglichen 2026-12-20); vor dem Lauf auf die
     Spec des g4-Erzeugers umziehen (UNGEPRUEFT, ob `world_check` mit ST zusammen laeuft).
   Die Planform (Faktorzahl, Nr. 1 und 2) ist damit nicht entschieden; mit T1, T4, T6 und einem vierten Faktor waere
   Plan T4 ein 2^(4-1) mit 8 Zellen zu je 2 Seeds.
7. **T4 ist BEDINGT auf eine Vorpruefung (Nutzer 2026-12-20: *"Ja, aufsetzen"*; registriert VOR dem Lauf).**
   Frage: haengt das gebaute Mass `target_entropy` mit dem Zielrauschen zusammen, das T4 daempfen soll? Das Mass
   liest EIN Ziel; die Idee (`PREREG_entity_g3_window.md` par.14 Nr. 3) meint den Widerspruch ZWEIER Suchen.
   - Daten: die drei Laeufe der Rauschboden-Sonde (ebd. par.13.4), `g2-b90s1-smoke1pass`, `-sims-tN`, `-sims-t2N`,
     je 100 Partien, gleiche Stellungen, Schueler und Lehrer N unterscheiden sich nur im Such-Seed. Grundmenge wie
     dort (Drafting-Records mit Lehrer-Label, mehr als eine legale Aktion, nicht die Abweichstelle; dort n 14.407),
     Einheit je Stellung. Kein neuer Lauf.
   - Sonde: `tools/probes/policy_certainty_noise_precheck.py`. Je Stellung c = 1 - H(Ziel Schueler) / ln(n_legal)
     wie in `engine/py/policy_certainty.py`, dagegen (a) Zug Schueler != Lehrerzug N, (b) KL(Ziel Schueler || Ziel
     Lehrer N) in nats. Berichtet: Spearman gepoolt und je Runde, Zugabweichung je Fuenftel von c, und das
     gewichtete Mittel beider Rauschgroessen unter dem Gewicht der Bauform (Potenz alpha 0,5 / 1 / 2, Kappung
     [0,25; 4,0], Mittel 1) gegen das ungewichtete.
   - Leseregel (Festlegung des Koordinators, Schwellen von Hand): T4 BLEIBT im Plan, wenn bei alpha 1 die
     gewichtete Zugabweichung (a) um mindestens 10 Prozent relativ unter der ungewichteten liegt UND das Vorzeichen
     in mindestens vier der fuenf Runden gleich ist. T4 FAELLT aus dem Plan, wenn die Senkung unter 3 Prozent liegt
     oder das Gewicht die Zugabweichung hebt. Dazwischen entscheidet der Nutzer. (b) wird berichtet, traegt aber kein
     Verdikt: der KL zweier breiter Ziele ist auch ohne Rauschen groesser.
   - Grenze: die Vorpruefung sagt nur, ob das Gewicht verrauschte Stellungen trifft, nicht, ob das Netz dadurch
     staerker wird. UNGEPRUEFT, ob das Trainingsziel (`targets_p`) dem `policy`-Feld des Records unveraendert
     entspricht.
   - **ERGEBNIS 2026-12-20: ZWISCHEN den Schwellen, Entscheid beim Nutzer.** Artefakt
     `evaluations/artifacts/policy_certainty_noise_precheck.json`, n 14.407 Stellungen (0 ohne Zuordnung, 99
     Abweichstellen ausgeschlossen), Einheit je Stellung. Zugabweichung ungewichtet 0,2647; gewichtet bei alpha 0,5 /
     1 / 2: 0,2560 / 0,2457 / 0,2264, relativ -3,3 / **-7,2** / -14,5 Prozent. Vorzeichen bei alpha 1 in fuenf von
     fuenf Runden gleich (R1 -9,0, R2 -7,1, R3 -6,9, R4 -5,0, R5 -10,2 Prozent). Spearman c gegen Zugabweichung
     -0,16 gepoolt (je Runde -0,13 bis -0,23). Der KL (b) STEIGT unter dem Gewicht: 0,760 auf 0,844 bei alpha 1
     (+11,0 Prozent).
     Je Fuenftel von c (niedrig nach hoch; c-Mittel, Zugabweichung, KL): 0,17 / 0,259 / 0,18; 0,56 / 0,370 / 0,94;
     0,78 / 0,378 / 1,13; 0,93 / 0,229 / 0,99; 1,00 / 0,089 / 0,57. Der Zusammenhang ist NICHT monoton: das
     Fuenftel mit den breitesten Zielen bekommt das kleinste Gewicht, liegt aber im Zugwiderspruch am Mittel und
     hat den kleinsten KL; der Widerspruch sitzt im zweiten und dritten Fuenftel. Sauber getrennt wird nur das
     oberste Fuenftel (fast One-Hot, 0,089). Lesart (HERLEITUNG): das Mass belohnt vor allem eindeutige Stellungen
     und bestraft die breiten, die nicht die verrauschten sind. Bei alpha 1 sind 10,3 Prozent der Gewichte gekappt.
     Laufzeit 62,5 s, 1 Thread, GEBREMST (neben Training g3-b31).
   - **VERDIKT 2026-12-20: T4 ist in der gebauten Form AUS dem g4-Plan** (Nutzer: *"t4 kann raus"*). Der Eintrag
     in Nr. 6 gilt fuer T4 nicht mehr; T1 und Ast W bleiben. Grund: Ergebnis oben, das Mass trennt eindeutige von
     uneindeutigen Stellungen, nicht verrauschte von sauberen.
     **Rueckbau ERLEDIGT 2026-12-20** (Nutzer: *"ja"* auf die Freigabe; Knopf, Pruefung, Manifest-Eintrag und
     Gewichtungsblock aus `train.py` / `engine/py/train_losses.py`, Modul und Test per `git rm`, Verweise in
     `tiling_module.py`, `net_test_helpers.py`, CLAUDE.md; Default-Pfad unveraendert, SHA der Gewichte nicht
     verglichen, weil nur ein nie aktiver Zweig wegfiel). Die Sonde `tools/probes/policy_certainty_noise_precheck.py`
     bleibt als Beleg des Verdikts (importiert das Modul nicht). Fruehere Liste (CLAUDE.md, "Rueckbau gehoert zum Verdikt"): Knopf `--policy-certainty-measure` /
     `--policy-certainty-alpha` in `train.py`, Baustein `engine/py/policy_certainty.py`, Einsatz in
     `engine/py/train_losses.py`, Test `tools/tests/test_policy_certainty.py`, Verweise in
     `tools/tests/net_test_helpers.py`, `engine/py/tiling_module.py`, `docs/tools_index.md` und CLAUDE.md (dort als
     Vorbild genannt). Nicht im selben Zug, weil das Training g3-b31 laeuft und `train.py` benutzt; Dateien werden
     nur auf pfadgenaue Freigabe des Nutzers geloescht.
     Offen als Idee, NICHT registriert: Zielrauschen ueber den Abstand zweier Suchen oder ueber gemittelte Ziele
     (`PREREG_entity_g3_window.md` par.14 Nr. 2). Der Lehrer-Suchpfad der Doppelsuch-Laeufe ist seit Commit
     `6b07a729` (2026-12-19) zurueckgebaut; vorhanden ist das Nachsuch-Werkzeug `tools/relabel_drafts_with_net.py`
     (`PREREG_reanalyze_label_depth.md`, dort als tieferes Nachlabeln NEGATIV).
8. **Messung: Abstand des Netzes zum gemittelten gegen das einzelne Suchziel (Nutzer 2026-12-20: *"Ja,
   auswerten"*; registriert VOR dem Lauf, beschreibend, kein Verdikt).** Ersetzt die ungepruefte Halbierungsannahme
   aus `PREREG_entity_g3_window.md` par.13.4 ("lernbarer Teil der Luecke eher 0,4-0,65 nats").
   - Daten wie Nr. 7 (drei Laeufe, gleiche Stellungen, dort n 14.407). Drei Ziele je Stellung: Schueler, Lehrer N,
     Lehrer 2N (2N hat doppelte Sims; nach par.13.4 Ergebnis (a) ohne Mehrinformation, trotzdem kein reiner
     Seed-Zwilling). Prior q: rohes Netz `models/alphazero_g2-b87s1.pth` auf demselben Zustand, Datenweg und
     Glaettung wie `tools/probes/net_search_divergence.py` (Aktions-IDs, maskierte Softmax, `--kl-eps` Default).
   - Sonde: `tools/probes/averaged_target_gap.py`. Je Stellung KL(Ziel || q) fuer jedes Einzelziel, fuer das Mittel
     aus Schueler und Lehrer N (k = 2) und aus allen dreien (k = 3). Es gilt exakt: Mittel der Einzel-KL =
     KL(Mittelziel || q) + mittlere KL der Einzelziele zum Mittelziel (Jensen-Shannon-Teil); der zweite Summand ist
     der Rauschanteil, den k Suchen sichtbar machen. Berichtet gepoolt und je Runde, dazu Anteil der Stellungen,
     an denen der Prior-Favorit dem Favoriten des Einzelziels bzw. des Mittelziels entspricht.
   - Lesart: der Rauschanteil bei k = 2 und k = 3 ist eine UNTERGRENZE des Zielrauschens (ein Mittel aus k Suchen
     ist selbst noch verrauscht). Die Messung sagt, wie viel der Luecke Suche gegen Netz kein lernbares Signal ist;
     sie sagt nicht, ob ein Training auf gemittelten Zielen ein staerkeres Netz ergibt.
   - **ERGEBNIS 2026-12-20: das Zielrauschen ist klein gegen die Luecke.** Artefakt
     `evaluations/artifacts/averaged_target_gap.json` (Sonde von einem Agenten gebaut, Zahlen am Artefakt
     nachgelesen), n 14.407 Stellungen, Einheit nats je Stellung, Identitaet je Stellung auf 2,5e-15 erfuellt.

     | Zelle | n | KL Schueler | KL Lehrer N | KL Mittel k=2 | Rauschteil k=2 | Anteil k=2 | Anteil k=3 |
     | --- | --- | --- | --- | --- | --- | --- | --- |
     | alle | 14.407 | 0,943 [0,914; 0,973] | 0,939 | 0,856 [0,829; 0,884] | 0,085 | 9,0 % | 13,0 % |
     | R1 | 3.089 | 0,620 | 0,625 | 0,580 | 0,042 | 6,8 % | 11,3 % |
     | R2 | 3.287 | 1,009 | 0,995 | 0,915 | 0,087 | 8,7 % | 13,3 % |
     | R3 | 3.178 | 1,089 | 1,089 | 0,983 | 0,106 | 9,7 % | 14,8 % |
     | R4 | 2.806 | 1,086 | 1,074 | 0,972 | 0,108 | 10,0 % | 14,6 % |
     | R5 | 2.047 | 0,903 | 0,904 | 0,823 | 0,081 | 8,9 % | 8,1 % |

     Prior-Favorit gleich Favorit des Ziels: Schueler 0,489, Lehrer N 0,487, Mittel k=2 0,494, k=3 0,486. Lehrer 2N
     liegt in R1 bis R4 weiter vom Prior (KL 1,126 gepoolt) und ist in R5 gleich Lehrer N (dort laut par.13.4
     bitgleich); k=3 ist deshalb kein reiner Seed-Vergleich. Kontrolle: KL Schueler 0,943 passt zur
     Aufnahme-Messung (0,936 fuer g2-b87s1, anderer Datensatz, `PREREG_entity_g3_window.md` par.13.4 Ergebnis (c)).
     Laufzeit 129,3 s, 4 Threads, CPU, GEBREMST (neben Training g3-b31); neuer Val-Cache
     `data/.cache_4ab07eebaeb0.h5`.
     **Lesart (HERLEITUNG):** zwei Suchen machen die Haelfte des Rauschens sichtbar, wenn es sich wie eine Varianz
     verhaelt (Naeherung zweiter Ordnung); das ganze Zielrauschen laege dann bei rund 0,17 nats, also rund 18
     Prozent der Luecke, und der lernbare Teil bei rund 0,77 nats. Die Schaetzung aus par.13.4 (Rauschen rund 0,38
     nats, lernbar 0,4-0,65) war damit zu hoch fuer das Rauschen: der paarweise KL von 0,76 nats ueberzeichnet es,
     weil er von kleinen Wahrscheinlichkeiten in den Raendern lebt. Folge: gemittelte Ziele naehmen dem Verlust bei
     k = 2 rund 0,085 nats nicht lernbaren Anteil; der Hauptteil der Luecke Suche gegen Netz ist Signal, das das
     Netz nicht aufnimmt. NICHT geprueft: Abgleich Record-`policy` gegen das Cache-Ziel; ob der Blattwert-Modus die
     Policy-Logits unberuehrt laesst (Annahme).
   - **VERDIKT 2026-12-20: Thema Zielrauschen fuer g4 GESCHLOSSEN** (Nutzer: *"thema zielrauschen für g4
     schließen"*). In g4 wird weder ein Sicherheitsmass aus zwei Suchen noch ein gemitteltes Ziel gebaut, und es
     gibt keine Zweitsuche in der Erzeugung. Damit entfallen fuer g4 die drei Hebel aus
     `PREREG_entity_g3_window.md` par.14 ("Zielrauschen der Policy senken") und die Vorarbeiten "Sicherheitsmass je
     Record festlegen" und "Lernbarer Anteil des Zielrauschens" (par.6; der zweite ist mit dem Ergebnis oben
     beantwortet). Lesart des Koordinators, nicht Wortlaut des Nutzers: T5 (weicheres Policy-Ziel, par.3) greift am
     selben Rauschen an und faellt mit; soll T5 aus einem anderen Grund laufen, braucht es ein eigenes Wort.
9. **Vorpruefung Tiling-Wahl in Runde 5 gegen den wahren Endstand (Nutzer 2026-12-20: *"Nur Vorprüfung"*;
   registriert VOR Bau und Lauf).** Anlass: Befund F4 in `PREREG_entity_net_tiling.md` (Z.2544-2553): die
   Tiling-Wahl per Wertkopf (S0) ist ein Argmax ohne Streuung; ein unterschaetzter Abschluss wird nie gespielt.
   Runde 5 ist die einzige Runde, in der der wahre eigene Endstand jedes Abschlusses bekannt ist
   (`tiling_enumeration::completion_final_score`: Rundenpunkte plus Endwertung; das eigene Tiling haengt nicht vom
   Gegner ab, ebd. par.4i-c Nachtrag).
   - Grundmenge: Tiling-Beginne der Runde 5 (erster Tiling-Record je Partie und Spieler) aus
     `data/window_entity_g3_val.txt`; Stellungen mit gerissener Aufzaehlung (`budget_exhausted`, `cap_hit`) werden
     gezaehlt und ausgeschlossen. Einheit: Stellung. Die Partien stammen vom g3-Erzeuger g2-b90, NICHT von g3-b30.
   - Netz: g3-b30 (beide Seeds; zum Zeitpunkt der Messung g4-Erzeuger, seit 2026-12-20 g3-b31, par.11d), Bewertung jedes Abschlusses in der Form, die S0 dem Netz zeigt.
     Kein Engine-Umbau, kein Wheel-Bau; nur vorhandene Bindings.
   - Messgroessen: Anteil der Stellungen, an denen die Wahl den Endstand aendert (mehr als ein Endstand unter den
     Abschluessen); dort Anteil, an dem der Netz-Favorit ein wahrer Bestabschluss ist; Verlust = bester Endstand
     minus Endstand des Netz-Favoriten in Punkten (Mittel ueber ALLE Stellungen, P90, Anteil > 0 und >= 3);
     Rangkorrelation Netzwert gegen Endstand je Stellung; worin sich Netz-Favorit und Bestabschluss unterscheiden
     (gelegte Reihen, verbrauchte Chips), soweit aus dem Zustand lesbar.
   - Leseregel (Festlegung des Koordinators, Schwellen von Hand): F4 gilt in Runde 5 als BELEGT, wenn der mittlere
     Verlust mindestens 0,5 Punkte je Stellung betraegt ODER der Netz-Favorit an mindestens 20 Prozent der
     Stellungen mit echter Wahl kein Bestabschluss ist; als NICHT belegt bei mittlerem Verlust unter 0,2 Punkten
     UND unter 10 Prozent. Dazwischen beschreibend.
   - Grenze: Runde 5 hat keinen Rest der Partie; ein Befund dort sagt, wie gut der Wertkopf Abschluesse ordnet,
     nicht, was Streuung im Self-Play der Runden 1 bis 4 braechte. Fuer Runde 5 selbst gibt es mit
     `round5_tiling_enumeration` eine Wahl ohne Netz (SR5); ein grosser Verlust waere zuerst ein Argument dafuer.
   - **ERGEBNIS 2026-12-20: nach der Leseregel BELEGT, aber es ist KEIN Spielverlust in Runde 5.** Artefakt
     `evaluations/artifacts/round5_tiling_choice_regret.json`, Sonde `tools/probes/round5_tiling_choice_regret.py`
     (von einem Agenten gebaut; Zahlen am Artefakt, Code-Stelle selbst nachgelesen). Grundmenge 2.000
     Tiling-Beginne der Runde 5 aus 100 Val-Dateien, 71 wegen `cap_hit` ausgeschlossen, n 1.929; Einheit Stellung,
     Verlust in Punkten Endstand.
     **Berichtigung der Registrierung:** die Wertkopf-Wahl S0 gilt im Spiel nur in Runde 1 bis 4
     (`engine/src/self_play/tiling_step.rs:60`); in Runde 5 spielt der Bestand `best_first_step_round5`. Gemessen
     ist also, wie der Wertkopf Abschluesse ordnen WUERDE, nicht, was die Linie in Runde 5 spielt.

     | Kennzahl | g3-b30s1 | g3-b30s2 | Bestandswahl (ohne Netz) |
     | --- | --- | --- | --- |
     | Stellungen mit echter Wahl | 1.735 von 1.929 (89,9 %) | gleich | |
     | Netz-Favorit ist Bestabschluss (echte Wahl) | 63,9 % | 64,1 % | |
     | mittlerer Verlust, alle Stellungen | 1,65 [1,51; 1,81] | 1,81 [1,64; 1,99] | 0,05 [0,03; 0,08] (n 1.928) |
     | Anteil Verlust > 0 / >= 3 | 32,5 % / 19,3 % | 32,2 % / 18,9 % | 1,5 % / 0,9 % |
     | P90 / Maximum | 6 / 39 | 6 / 37 | 0 / 8 |
     | Spearman Netzwert gegen Endstand je Stellung | 0,62 | 0,63 | |

     Abschluesse je Stellung: Median 15, P90 168. An Stellungen mit Verlust behaelt der Netz-Favorit gegen den
     Bestabschluss im Mittel 3,03 Bonuschips mehr, legt 0,98 Steine weniger und laesst 0,87 Reihen mehr ungelegt
     (gepoolt n 1.248 Stellung-Netz-Paare). Kontrollen: bester Endstand der Sonde gleich dem Binding in 1.929 von
     1.929 Stellungen; die Netz-Bewertung stimmt in Runde 1 bis 4 mit `tiling_s0_compare_batch_json` ueberein (59
     von 59 je Seed), fuer Runde 5 lehnt das Binding ab, dort also nur Analogie. Laufzeit 590 s, 6 Threads, CPU,
     GEBREMST (neben Training g3-b31).
     **Lesart (HERLEITUNG):** der Wertkopf haelt in Runde 5 Chips zurueck, die nach Partieende nichts mehr wert
     sind. Das ist das Verhalten, das in Runde 1 bis 4 richtig sein kann, und es ist in Runde 5 nie durch gespielte
     Partien korrigiert worden, weil dort der Bestand legt: genau der Mechanismus von F4 (ein nie gespielter
     Abschluss wird nie am Ausgang gemessen), nur an der Stelle, an der das Netz gar nicht waehlt. Ob S0 in Runde 1
     bis 4 aehnlich danebenliegt, sagt die Messung NICHT; dort fehlt die Wahrheit, und dort wird gespielt, was das
     Netz waehlt, die Abschluesse des Favoriten werden also korrigiert, die der Nicht-Favoriten nicht.
     **Folgen:** (1) Runde 5 nicht auf den Wertkopf umstellen; der Bestand verliert 0,05 Punkte, das Netz 1,7.
     (2) ST in Runde 5 (H2) bewertet nur den Abschluss mit dem hoechsten Endstand und ist davon nicht betroffen
     (`engine/src/net_mcts/search_config.rs:533-538`). (3) F4 fuer Runde 1 bis 4 blieb hier offen (seit 2026-12-24 gemessen und
     WIDERLEGT, `PREREG_tiling_choice_exploration.md` par.8); messbar ueber
     gepaarte Fortsetzungen (gleiche Stellung, zwei Abschluesse, Rest der Partie mit gleichen Seeds), das waere ein
     Self-Play-Lauf und braucht ein Nutzer-Wort.
     **Entscheid des Nutzers 2026-12-20: NICHT messen, Wiedervorlage bei der Planung der naechsten Generation.**
     Gruende (Herleitung, nicht gemessen): keine Entscheidung in g4 haengt daran, weil Exploration im Tiling schon
     auf die naechste Generation verschoben ist; der R5-Befund (Chips zurueckhalten, die nach Partieende wertlos
     sind) uebertraegt sich vermutlich nicht auf Runde 1 bis 4, wo Chips ihren Wert behalten; die Messung haette
     je Abschluss nur den Ausgang EINER ausgespielten Partie und braeuchte Tausende Paare. Faellt die Wahl in der
     naechsten Generation knapp aus: kleine Stichprobe an Stellungen, an denen die zwei besten Abschluesse im
     Netz-Wert eng beieinander liegen.
 10. **Merkmalsformel 2 ist fuer g4 FEST (Nutzer 2026-12-20: "Ja, Formel 2").** g4 trainiert mit
     `MOSAIC_FEATURE_FORMULA` 2. Grundlage: Arena g3-b31 (Formel 2) gegen g3-b30 (Formel 1), t110/t111, gepoolt
     80 Bloecke, -0,44 Punkte je Partie, SE 0,51, z -0,86, also kein Nachweis in beide Richtungen; die Wahl ist ein
     Korrektheits-Entscheid, kein Staerke-Befund (`PREREG_entity_net_tiling.md` par.4i-h-13, Tabelle und Entscheid
     dort nachgelesen). Folgen fuer den Plan: Formel 2 ist kein Faktor des Trainingsplans; sie braucht einen
     eigenen Cache, Formel 1 bleibt fuer alle Altnetze gueltig.
 11. **Eingangs-Sicht: Design-Kodierung wird NICHT geaendert (Nutzer 2026-12-20; vorher am selben Tag "kommt mit
     g4").** Arm A3 aus `PREREG_entity_input_sight_gaps.md` par.4 ist gestrichen: Kodierungsguete, keine Sichtluecke,
     Obergrenze der zugehoerigen Entscheidung rund 0,005 Siegwahrscheinlichkeit je Partie
     (`PREREG_dome_return_order.md` par.12.5, 2D-Linie). Abschnitt 18 bleibt in der alten Form.
 12. **Zwischenstufen-Block kommt in g4 (Nutzer 2026-12-20: "ja, nimm den zwischenstufen-block in g4 auf").** Arm A1
     aus `PREREG_entity_input_sight_gaps.md` (par.7a dort): Eingangsblock `pending_stage` (299 Werte, par.7c dort; bis zum Umbau am 2026-12-20
     902), Flach-Breite 920 + 299 = 1219. Grundlage ist die Sonde par.6a dort: der Prior des Champions ist an Rotation und
     Rueckgabe-Kopf ueber die erste Stufe bitgleich (488/488, 215/215, 264/264 Paare), die Zwischenknoten sind rund
     28 % der Drafting-Records; ein Staerke-Nachweis unter Suche fehlt. Gebaut 2026-12-20 (par.7b dort): Knopf
     `MOSAIC_PENDING_STAGE_FEATURES` 1, mit Chip-Gedaechtnis und Rundenabrechnung `config.INPUT_SIZE` 1219, Marker in
     beiden Cache-Schluesseln, Warmstart 920 -> 1219 fuegt die Nullspalten an der Blockstelle ein; Cache-Bau und
     Training stehen aus.
     **Form (Nutzer 2026-12-20: "Fester Eingang"):** fester Eingang ALLER g4-Netze, kein Faktor des Trainingsplans,
     kein eigener Kontrast; die Staerke-Frage bleibt bewusst ungemessen.
     **KONFLIKT gefunden 2026-12-21, Entscheid Nutzer ("Engine-Fix nach Erzeugung"):** der Block ist mit
     `MOSAIC_NO_SOLVER_INPUTS` 1 (loeserfrei, par.7 Nr. 10) im Code NICHT kombinierbar
     (`engine/py/pending_stage_features.py:109`, Grund `features.rs` `solver_free_legacy_width` kennt keine Breite mit
     dem Block; so schon in `PREREG_entity_input_sight_gaps.md` par.7b). Aufgefallen beim Start des mitlaufenden
     Cache-Bauers (`tools/chains/entity_g4_cache_watch.ps1`, Abbruch beim ersten Schluessel, kein Block gebaut). Folge:
     nach der g4-Erzeugung die loeserfreie Breite mit Block in Engine und Python-Encoder ergaenzen (Wheel-Neubau,
     Anker-Drift gegen `hv1_wega`), danach den Cache-Bauer laufen lassen; vorher kein g4-Training und kein D26.
     **GEBAUT 2026-12-22** (`PREREG_entity_input_sight_gaps.md` par.7d): loeserfreie Breite mit Block, g4-Eingang
     loeserfrei 1127; Rust-Tests, Python-Tests, Anker-Drift (`hv1_wega`) und Konservierung gruen. Offen: Cache-Bau,
     native Inferenz bei 1127.
 13. **Chunk-Notdeckel ohne feste 450-s-Klammer (Nutzer 2026-12-21: *"stoppe die aktuelle erzeugung und bau den fix
     ein. dann kann auch auf dem laptop mit dem fix gefahren werden"*).** Anlass: Seed 1 riss den Deckel bei
     Chunk-Seed 20400032 (49 von 50 Partien gerettet, Terminal-Ausgabe 12:43); die Zweitmaschine braucht 537,1 s je
     Policy-Chunk (50 Partien, 10 Threads, ihr Bitgleich-Lauf), dort wuerde fast jeder Chunk gekappt. Befund im Code:
     `_chunk_timeout_secs` (`selfplay_worker.py`) rechnet Wellen mal `max(30, sims*3/10)` mal 5, fuer 50 Partien auf
     10 Threads bei 565 Sims also 5 x 169 x 5 = 4.225 s, und klemmte das auf die feste Obergrenze 450 s
     (2026-07-21, Heuristik-Zeit). Der Haenger-Schutz ist seit Task #71 der Herzschlag (180 s ohne Zug-Tick); die
     Klammer beendete nur Chunks MIT Fortschritt, und die Wanduhr entschied, welche (bevorzugt lange) Partien ins
     Korpus kommen. **Bau:** Klammer `MAX_CHUNK_TIMEOUT_SECS` entfernt, die Formel gilt ungeklemmt (Untergrenze
     120 s bleibt), die Anhebung fuer Folgepartien (`_scale_timeout_for_followups`) bleibt; Test
     `tools/tests/test_selfplay_followup_timeout.py`. Gespielte Partien aendern sich nur, wo der Deckel vorher griff.
     **Folgen fuer die Erzeugung:** Seed 1 gestoppt am 2026-12-21 13:18 nach 1.890 Policy-Partien (gezaehlt ueber
     `game_id` in den 189 Dateien; Chunk-Indizes c0 bis c37, c38 angebrochen und verworfen). Drei Chunks sind kurz,
     also gekappt: c6 43, c32 49, c37 48 Partien; die fehlenden 10 rueckten ans Ende. Fortsetzung mit
     `-ResumeClass policy -ResumeGames 9110 -ResumeSeed 20400038` (neuer Schalter in
     `tools/chains/entity_g4_generation.ps1`), dann Wuerfel und Ausflug unveraendert; Seed 2 faehrt auf der
     Zweitmaschine mit demselben Stand. Ein erster Fortsetzungs-Lauf (13:25 bis 13:30, fuer den Push angehalten) hinterliess nur sein Manifest `data/manifest_g3-b31s1-policy_20261221_132522.json` ohne Partie-Dateien; die gueltige Fortsetzung ist `..._133612` mit denselben Werten. Die Pflichtpruefung nach der Erzeugung zaehlt je Klasse gekappte Chunks und ersetzte Partien.

## par.8 Schwerpunkt g4: das Netz selbst (Nutzer 2026-12-12)

Nutzer 2026-12-12: *"notier mir in g4 den fokus auf das netz: ist es tief genug, lernt es genug usw."* Vorgemerkt als
SCHWERPUNKT der g4-Planung, noch keine Faktoren, kein Bau. Die Fragen:

1. **Tief genug?** Bauform heute laut Export von g3-b01s1 (Terminal-Log des Laufs 2026-12-12): Entity-Rumpf C=79,
   d_model 48, 2 Entity-Schichten, Flach-Eingang 890, versteckte Breite 512. Vorhandener Beleg nur zur BREITE und
   ohne Training: `PREREG_entity_capacity_probe.md` par.1-3 (kein Hinweis auf ueberschuessige Breite, keine Rolle
   kommt mit halber Breite aus) -- das sagt, dass das Netz nicht zu gross ist, nicht, dass es gross genug ist. Offen
   seit par.4 dort: Beitrag des Attention-Rumpfs (1,9 Prozent der Parameter) gegen Flach-Zweig und Fusion; die
   Ablation steht in par.6a hier (ERGEBNIS 2026-12-13: Rumpf traegt, vor allem die Policy). Zur TIEFE gibt es keine Messung.
2. **Lernt es genug?** Erste Lesung aus g3 Plan T (Teilmenge 26.000, 4 Epochen, Manifeste
   `models/manifest_train_g3-b01s1_p_*.json`, `..._g3-b03s1_p_*`, `..._g3-b03s2_p_*`): der Policy-Val-Verlust faellt
   bis Epoche 4 in allen drei Laeufen (b01s1 1,2643 -> 1,2411), der Value-Val-Verlust steigt ab Epoche 1 bzw. 2
   (b01s1 4,147 -> 4,195, Brier 0,1815 -> 0,1846; b03 mit Weight Decay und Form-Ziel flacher, 0,1805 -> 0,1818).
   Lesart (HERLEITUNG, n = 3 Laeufe, keine Arena): die Policy ist nach 4 Epochen nicht ausgelernt, der Wert-Kopf
   passt sich frueh an. Ob das Kapazitaet, Datenmenge (Faktor A von Plan T) oder Regularisierung (Faktor E) ist,
   beantwortet erst die g3-Lesung.
3. **Fragen, die ein Fachmann dazustellt** (Koordinator 2026-12-12, vom Nutzer uebernommen: *"ja mach das"*;
   jede Lesart HERLEITUNG bis zur Messung):
   - **3a Untergrenze des Fehlers (ERSTE VORARBEIT):** wie viel vom Value-Brier (b01s1 0,1815) ist Wuerfel- und
     Zugglueck, das kein Netz lernen kann? Ohne diese Untergrenze ist "lernt es genug" nicht beantwortbar. Weg:
     dieselbe Stellung mehrfach mit verschiedenen Zufallsfolgen ausspielen, Streuung des Ausgangs je Stellung
     messen, daraus den kleinsten erreichbaren Brier je Runde.
   - **3b Wirksame Stichprobe:** 4.815.865 Zustaende aus 26.000 Partien (rund 185 je Partie) tragen je Partie
     denselben Ausgang; fuer den Wert-Kopf ist die Partienzahl die bessere Groesse. Passt zum Befund oben
     (Trainings-Verlust b01s1 Wert 4,129 -> 4,033, Val 4,147 -> 4,195): eher Datenhunger als Kapazitaetsmangel.
   - **3c Kurven statt Punkte:** Fehler gegen Datenmenge (Faktor A gibt zwei Punkte, 26.000 / 52.000) und gegen
     Netzgroesse bei festen Daten (fehlt ganz).
   - **3d Optimierung:** Lernrate 5e-5, Batch 256, Cosine T_max 12 bei 4 Epochen (aus dem Log von g3-b01s1); der
     Lauf endet rechnerisch bei etwa 75 Prozent der Start-Lernrate (nicht nachgelesen, ob je Epoche oder je Schritt
     geschaltet wird). Eine Policy, die bei Epoche 4 noch faellt, kann ein unfertiger Plan sein statt zu wenig Tiefe.
     Dazu die Gewichtung der Koepfe gegeneinander.
   - **3e Was zaehlt unter der Suche:** Policy-Prior gegen Blattwert; bei 400 Sims traegt der Wert-Kopf (Gedaechtnis-
     Notiz zur Kopf-Zuordnung, in dieser Sitzung nicht nachgelesen). Mehr Tiefe, die nur die Policy hebt, braechte
     dann wenig.
   - **3f Verlust gegen Spielstaerke:** Offline-Metriken haben eine bekannte Aufloesungsgrenze; jede Netzfrage
     braucht eine Arena-Kante.
   - **3g Information im Eingang:** fehlt sie, hilft keine Tiefe (Faktor D ist so ein Fall).
   - **3h Lehrer-Decke:** das Netz lernt Suchziele des Vorgaengers; ein groesseres Netz lernt dessen Fehler genauer
     mit.
   - **3i Kosten:** die Suche ist sim-budgetiert; ein tieferes Netz kostet keine Staerke je Zug, aber Wanduhr in
     Self-Play und Arenen.
   Abgedeckt durch g3 Plan T: 3b/3c (Faktor A), 3b (Faktor E), 3g (Faktor D), 3f (Arenen). Offen: 3a, 3c
   (Netzgroesse), 3d.
4. **Wie messen?** Vorschlaege, nichts entschieden: Untergrenze nach 3a zuerst; Lernkurven je Kopf ueber mehr
   Epochen mit abklingender Lernrate; Trainings- gegen Val-Verlust je Kopf; ein tieferes bzw. breiteres Netz auf
   demselben Korpus als EIGENER Ast (eine neue Bauform bricht jeden Warmstart, par.3); Auslastungssonde Stufe 2.
5. Prueffolge: Untergrenze (3a), die g3-Lesung (Faktoren A, D, E), die Attention-Ablation (par.6), dann die
   Bauform-Frage.
6. **Schwerpunkt bestaetigt (Nutzer 2026-12-18):** *"und g4 kuemmern wir uns prinzipiell mehr ums netz an sich."* Die Rumpftiefe steht als T6 in par.3; die Prueffolge in Nr. 5 gilt weiter (Untergrenze 3a zuerst).

## par.9 Bestaetigungs-Arena des kombinierten Rezepts vor der g4-Erzeugung (PLAN 2026-12-14, nichts gebaut)

Nutzer 2026-12-14 auf die Uebersicht des Koordinators (52k, Kopf-Ast, S, Chip-Gedaechtnis, Netz-Tiling): *"ich denk nicht
dass sie sich addieren. da gibt es sicher ueberlappungen"*, dann *"ja, trag das in die g4-prereg ein"*.

**Bausteine und Belegstand** (je mit Fundstelle; Stand 2026-12-14):

| Baustein | Stand | Beleg |
| --- | --- | --- |
| Fenster 52.000 (Plan T Faktor A) | traegt, entschieden | +4,36 (z 9,0), beide Seeds; `PREREG_entity_g3_experiment_plan.md` par.13a |
| Kopf-Ast (parametrischer Hauptkopf, Lehrerstufe, Bloecke `d`) | traegt auf 26.000 | +2,14 (z 3,0); `PREREG_entity_g3_window.md` par.15.8 |
| S in der Suche (`two_pass_symmetric` 1) | traegt mit Loeser und S0 | +5,33 gegen Z (z 9,4); g3-Plan par.12b; Erzeugung 1,34x E (par.4b ERGEBNIS) |
| Chip-Gedaechtnis im Eingang | gesetzt (Korrektheit) | Nutzer-Entscheid, par.2; Plan T D +0,34 (z 0,7) |
| Netz-Tiling (S4 ohne Loeser-Eingaben, ST, SR5) | gesetzt, Bauform offen | `PREREG_entity_net_tiling.md` par.4i-f; g3-b14 (S4-Eingang in g3) im Training |

**Erwartung (HERLEITUNG, Nutzer und Koordinator einig):** die Effekte addieren sich NICHT. Fenster und Kopf-Ast wirken
beide ueber die Wertziele (mehr Daten glaetten den Wert, der Kopf-Ast kalibriert ihn); S holte rund 60 Prozent seines
Vorsprungs ueber Tiling-Punkte MIT Loeser, und genau diesen Teil ersetzt ST. Die Summe der Einzeleffekte ist darum keine
Prognose fuer das Paket.

**Geplante Messung (vor der g4-Erzeugung, aus dem g3-Fenster, ohne neue Generation):**
1. **Paket gegen den besten g3-Stand:** Paket = Fenster 52.000, Chip-Eingang, ohne Loeser-Eingaben (S4-Eingang), mit
   Kopf-Ast; gespielt mit ST und S. Gegner: bester g3-Stand g3-b08 (Plan T par.13a: +10,12, beste Zelle), in seiner Spec.
   Frage: traegt das Paket als Ganzes (z >= 2)?
2. **Kontrast Kopf-Ast auf 52.000:** dasselbe Paket ohne Kopf-Ast (Rumpf-Training wie Plan T, Bloecke wie der Bezug)
   gegen das Paket mit. Zweck: der Kopf-Ast kostet drei Trainingsstufen statt einer (g3-b09 mit Zwischenstaenden,
   Lehrerstufe g3-b10, Bloecke g3-b11; auf 26.000 kosteten g3-b10 plus g3-b11 zusammen 10.752 s fuer beide Seeds
   (Ketten-Wanduhren 5.052 + 5.700 s, GEBREMST), dazu g3-b09 auf der zweiten Maschine). Er kommt in g4 nur, wenn er auf der 52.000er-Basis ueber der Schwelle bleibt (z >= 2);
   sonst entfallen die Stufen.
3. Beide Arenen in der Bauform der g3-Aeste (200 Paare je Seed @400, Block 5, nativ, sechs Kennzahlen plus
   Chip-Nutzung R1-R4), gepoolt 80 Bloecke, zwei Trainings-Seeds.

**Was die Messung NICHT leistet:** sie zerlegt das Paket nicht in Einzelbeitraege. Bleibt Arena 1 deutlich unter der
Erwartung, folgt bei Bedarf ein kleiner Teilfaktorplan ueber die Bausteine (Nutzer-Entscheid).

**Voraussetzungen, vor dem Bau zu klaeren:** Plan T Seed 2 ausgewertet (erledigt 2026-12-15, par.13a der g3-Plan-Prereg); g3-b14
ausgewertet (S4-Eingang traegt in g3); Bauform des Netz-Tilings fuer das Paket (ST mit S0-Blatt, Arm (2S)); Rezept des
Kopf-Asts auf 52.000 (Stufe-2-Regel par.15.3 der g3-Fenster-Prereg sinngemaess; Kennungen beim Bau, vorher greppen).
Lauf nur auf Wort des Nutzers.

## par.9a Eingetaktet 2026-12-15: Kontrast Kopf-Ast mit S0 und Paket ohne Kopf-Ast gegen Tessa (registriert VOR Bau und Lauf)

Nutzer 2026-12-15: *"takte auch Paket mit Kopf-Ast gegen dasselbe Paket ohne ein. hier aber noch mit S0. solang das
netz tiling thema noch nicht geklaert. dann lass das paket ohne kopf ast gegen tessa spielen."*

**Was das gegenueber par.9 aendert:** das Netz-Tiling (S4-Eingang, ST) ist noch offen (`PREREG_entity_net_tiling.md`
par.4i-f: S4 ohne ST bricht in g3 ein, Hauptarm (2) laeuft). Bis dahin wird das Paket MIT Loeser-Eingaben und S0-Tiling
gemessen. Paket = Fenster 52.000 plus Chip-Gedaechtnis, Form-Ziel und Weight Decay aus (par.13a der g3-Plan-Prereg:
C und E nicht Standard, D gesetzt). **Das ist genau Plan-T-Zelle g3-b06** (Rezeptklasse b06; gepoolt +9,09 gegen
g2-b87), sie braucht kein neues Training.

1. **Paket ohne Kopf-Ast gegen Tessa:** g3-b06sN (Seite A) gegen `tessa_live` (Seite B, v35-b16 brierbest in ihrer
   Spec). Aufbau wie die g2-b87-Tessa-Arena (200 Paare @400, Block 5, nativ), Seite A in der g3-Arenaform zwei Paesse
   roh (`single_pass_other_val` 0; Nutzer 2026-12-14 fuer g3-Arenen). Kette `tools/chains/entity_g3_b06_tessa_arena.ps1`,
   Tags/Seeds t78/20261397 (s1), t79/20261398 (s2). Mass: Margin gepaart (Tessa minus b06), gepoolt 80 Bloecke, sechs
   Kennzahlen plus Chip-Nutzung. Reine Standortbestimmung, kein Tor; Vergleichswert die g2-b87-Tessa-Arena
   (`tools/chains/entity_g2_b87_tessa_report.md`), dort aber mit Bestands-Pass-Einstellung (Unterschied benannt).
   Ersetzte den Abschluss "b08 mit bester Plan-S-Spec gegen tessa_live" aus par.13a der g3-Plan-Prereg nicht stillschweigend;
   der Nutzer hat ihn am 2026-12-15 als obsolet gestrichen (g3-Plan-Prereg par.13b).
2. **Kontrast Kopf-Ast auf 52.000 mit Chip:** Kopf-Ast-Stufen wie g3-b09 -> b10 -> b11 (`PREREG_entity_g3_window.md`
   par.15), aber auf den Daten von b06: **g3-b16** (Stufe 1, parametrischer Wert-Hauptkopf, Viertel-Zwischenstaende),
   **g3-b17** (Stufe 2, Lehrerstufe ab dem Brier-besten Stand nach der Regel par.15.3), **g3-b18** (Rundenbloecke `d`).
   Kennungen vor dem Bau gegreppt, frei (g3-b15 ist auf dem Zweig `engine-g3-branches` vergeben). Arena g3-b18sN
   (Seite B) gegen g3-b06sN (Seite A), beide in der g3-Arenaform, S0, Tags/Seeds t81/20261399 (s1), t82/20261403 (s2).
   Regel aus par.9 Nr. 2: der Kopf-Ast kommt in g4 nur bei z >= 2 gepoolt; sonst entfallen seine Stufen.
   Kosten-Bezug: auf 26.000 kosteten g3-b10 plus g3-b11 zusammen 10.752 s fuer beide Seeds (GEBREMST), dazu g3-b09.
3. **Reihenfolge auf der Hauptmaschine:** CPU: Hauptarm (2) der Netz-Tiling-Messung (laeuft), dann Tessa-Arena s1, s2;
   GPU parallel: g3-b16 bis g3-b18, sobald die Ketten gebaut und geprueft sind (Cache `data/.cache_g3_52k_chip1.h5` von
   der zweiten Maschine kopiert, Hash-Abgleich); danach die Kontrast-Arena auf der CPU.

### par.9a-1 ERGEBNIS: g3-b06 gegen Tessa (2026-12-15)

Artefakte `evaluations/artifacts/g3_b06_tessa_t78_*` (Seed 1) und `g3_b06_tessa_t79_*` (Seed 2), je 200 Paare = 400
Partien, Bloecke zu 5 Paaren; gepoolt 80 Bloecke. Einheit Punkte je Partie, **g3-b06 minus Tessa** (gepaart); Auswertung
des Koordinators aus `per_pair_scores` der Artefakte. Reine Standortbestimmung, kein Tor.

| Seed | Siege b06 : Tessa | Margin je Partie | SE | z |
| --- | --- | --- | --- | --- |
| 1 (t78) | 307 : 93 | +11,81 | 0,87 | +13,6 |
| 2 (t79) | 298 : 102 | +11,86 | 0,81 | +14,6 |
| gepoolt (80 Bloecke) | 605 : 195 | **+11,83** | **0,59** | **+20,0** |

Vergleich: g2-b87 gegen Tessa gepoolt +2,31 (z 3,46, `tools/chains/entity_g2_b87_tessa_report.md`), dort Bestands-Pass-
Einstellung statt zwei Paesse roh (Unterschied benannt, nicht zerlegt).

**Sechs Kennzahlen** (Mittel je Brett ueber beide Seeds, n 800 Bretter je Seite; b06 / Tessa):
1. Reihen: volle Zeilen 0,24 / 0,08; Zeilenfuellung 18,96 / 17,62; lange Reihen begonnen 3,98 / 4,53, vollendet 3,06 / 3,18.
2. Spalten: volle Spalten 1,13 / 0,97; Spalten >= 4 2,42 / 2,31; >= 3 3,50 / 3,23; maximale Hoehe 5,77 / 5,69.
3. Strafleiste: 9,67 / 7,16 Strafpunkte je Partie (b06 +2,51 SCHLECHTER); Rundenstrafe aus dem Log -14,02 / -12,80.
4. Plattenpunkte je Kriterium (Differenz b06 minus Tessa): Vertikale +2,33, Mehrfarbige Felder +1,89, Spezialfelder +0,75,
   Horizontale +0,65, Eckplatten +0,53, Aeussere +0,37, Diagonale +0,31, Farbenreiche +0,17; Endwertung gesamt 10,48 / 7,77.
5. Eigene Punkte: 66,91 / 55,08; Tiling-Punkte (Plazierung) 60,92 / 53,00, Kuppel-Bonus 6,79 / 5,67.
6. Margin: +11,83 (oben).

**Je Runde** (Rundensaldo b06 minus Tessa, gepoolt): R1 +1,55, R2 +0,56, R3 -0,19, R4 +2,22, R5 +4,97; Endwertung +2,71.
Tiling-Punkte je Runde: R1 +0,65, R2 +0,20, R3 +0,69, R4 +2,69, R5 +3,70. Der Vorsprung entsteht in R4/R5 und in der
Endwertung (Vertikale, Mehrfarbige); R3 und die Strafleiste gehen an Tessa.
Chip-Nutzung: Summen gleich (Komplettierungen 2,58 / 2,59, ausgegeben 7,87 / 7,88 je Partie), der ZEITPUNKT nicht: b06
spart die Chips bis Runde 5 (ausgegeben R2 1,07 / 1,75, R3 1,39 / 2,25, R5 3,62 / 2,05; Bestand Ende R4 3,75 / 2,17;
Komplettierungen R5 0,99 / 0,59); passt zum Vorsprung in R5 (Herleitung, nicht zerlegt).

**Laufzeit:** 5.819 s und 5.960 s Wanduhr (14 Threads, 14,5 / 14,9 s je Partie), **GEBREMST** (daneben GPU-Training g3-b16
und Pruefungen einer anderen Sitzung).

### par.9a-2 Regel par.15.3 fuer den Kopf-Ast auf 52.000: kein Verfall, Stufe 2 entfaellt (2026-12-15)

Artefakt `evaluations/artifacts/g3_b16_stage2_rule.json` (Auswertungen `g3_b16_stage2_rule_s{1,2}_eval.json`, Val-Satz
`data/window_entity_g3_val.txt`, 100 Dateien, 119.583 Zustaende R3-R5; Einheit Brier je Zustand, P(Sieg) gegen Ausgang;
KI 95 Prozent aus 1.000 Datei-Ziehungen). Seed 1: K e3p75 0,14492, P ep4 0,14573, P minus K +0,00082 [-0,00034; +0,00202];
Seed 2: K ep2 0,14493, P ep4 0,14564, +0,00071 [-0,00082; +0,00234]. **Kein Verfall nachgewiesen in beiden Seeds**: nach
`PREREG_entity_g3_window.md` par.15.3 entfaellt die Lehrerstufe (g3-b17 wird NICHT trainiert), g3-b18 sitzt direkt auf
Stand P (Epoche 4) von g3-b16sN. Anders als auf 26.000 (g3-b09: Verfall in beiden Seeds). Kette
`tools/chains/entity_g3_b11.ps1 -SourceCell b16`.

Selbstpruefung von `checkpoint_val_eval.py` meldete FAIL (Code 3) mit demselben Muster wie bei g3-b09 (Epochenstaende
nur `value_val_loss` des parametrischen Kopfs, Viertel-Staende gegen die vorige Epoche verglichen); die Kopf-Ast-Kette
laesst seit `61ce9566` genau diesen Fall durch. Brier und `policy_val_loss` der Epochenstaende stimmen exakt mit dem
Manifest ueberein (Artefakt, `policy_val_loss_check`).
Stufe 1 Laufzeiten (Ketten-Status, GEBREMST durch parallele Arenen): g3-b16s1 13.150 s, g3-b16s2 9.085 s.

### par.9a-3 ERGEBNIS: Kontrast Kopf-Ast g3-b18 gegen g3-b06 (2026-12-15)

Artefakte `evaluations/artifacts/g3_b18_t81_p2_g3-b18s1_vs_g3-b06s1_s20261399_fixed200.json` und
`g3_b18_t82_p2_g3-b18s2_vs_g3-b06s2_s20261403_fixed200.json` (je 200 Paare @400, Block 5, nativ, S0, g3-Arenaform zwei
Paesse roh), dazu je `_rounds`, `_columns`, `_plate_points`, `_chips`. Einheit Margin: Punkte je Partie, B (g3-b18) minus
A (g3-b06), je Paar (b-a)/2, Bloecke zu 5 Paaren, z auf den Blockmitteln.

| Seed | Siege A:B | Punkte A / B | Margin | SE | z | Wanduhr |
| --- | --- | --- | --- | --- | --- | --- |
| s1 (t81) | 187:213 | 64,69 / 65,64 | +0,95 | 0,95 | 1,00 | 4.346 s GEBREMST |
| s2 (t82) | 173:227 | 63,93 / 65,78 | +1,85 | 0,79 | 2,34 | 4.328 s GEBREMST |
| gepoolt (80 Bloecke) | 360:440 | 64,31 / 65,71 | **+1,40** | 0,62 | **2,27** | |

GEBREMST: parallel lief das g3-b19-Training auf der GPU (10,8 s je Partie, beide Seiten zusammen; je Seite nicht erfasst).

**Verdikt nach par.9 Nr. 2: GEWINN (z >= 2 gepoolt), der Kopf-Ast kommt in g4.** Was der Kontrast misst: g3-b18 und
g3-b06 teilen Daten, Fenster, Chip-Gedaechtnis und Warmstart; verschieden sind (i) der parametrische Wert-Hauptkopf
(`value_head_param` logistic) und (ii) der Rumpfstand unter den Rundenbloecken (Epoche 4 statt Epoche 2, Wahl nach
kleinster `policy_val_loss`). Die Lehrerstufe entfiel (par.9a-2). Die Arena trennt (i) und (ii) nicht.

Sechs Kennzahlen (gepoolt, je Brett, A / B): volle Spalten 1,10 / 1,09; Spalten >= 4 2,37 / 2,37; volle Zeilen 0,21 /
0,22, Zeilenfuellung 18,61 / 18,60; Strafleiste 8,69 / 8,46; Plattenpunkte 10,49 / 10,84 (Spezialfelder -9,16 / -8,19,
Vertikale 8,36 / 8,73, Mehrfarbige 5,90 / 5,61, Diagonale 0,56 / 0,37, uebrige je unter 0,1 Unterschied); Punkte 64,31 /
65,71; Margin +1,40. Je Runde (`net`, B minus A, Mittel der Seeds): R1 +0,47, R2 +0,05, R3 -0,02, R4 +1,07, R5 -0,52,
Endwertung +0,35. Chips: ausgegeben 7,90 / 8,13, Komplettierungen 2,58 / 2,65 (gleiches Zeitprofil, R5 3,67 / 3,73).
Lesung (Herleitung, nicht zerlegt): der Vorsprung sitzt in R4 und R1 und bei den Spezialfeldern, nicht bei Spalten.

## par.11 Aus PREREG_entity_search_generations.md uebernommen (2026-12-15)

Jene Prereg ist ENTSCHIEDEN (par.11 dort: Tessa nach zwei Generationen geschlagen). Ihre Folge "Promotion nach
`/mosaic-champion-promotion`" ist nicht vollzogen und wandert hierher:

1. **Champion-Entscheid (Nutzer):** welches Netz in welcher Spec Tessa abloest. Kandidaten nach Beleg: g3-b06 (+11,83
   gegen Tessa, par.9a-1) und g3-b18 (Kopf-Ast, +1,40 gegen g3-b06, par.9a-3, gegen Tessa nicht direkt gemessen).
   Promotion nur ueber `/mosaic-champion-promotion` (kanonische Liste `docs/promotion_checklist.md`).
2. **Voraussetzungen vor einer Promotion** (search_generations par.9c, dort nicht am Code nachgeprueft): S0 in `py.rs`
   (GUI) und Referee verdrahten (Nr. 2); Rust-Tests, die vom Champion ownership/opp_points verlangen (Nr. 11).

### par.4c ENTSCHEID S in der Erzeugung: Split 50 % nach Partien (Nutzer 2026-12-16; UEBERHOLT 2026-12-20, siehe NACHTRAG unten: S fuer alle Partien)

Nutzer 2026-12-16 auf die Frage, ob S (zweiter Pass, `two_pass_symmetric` 1) in die g4-Erzeugung kommt: *"ich haette
gesagt teilweise (50%)."* Das ist Weg W1 aus par.4a mit q = 0,5: die Haelfte der g4-Partien mit S-Spec, die andere
Haelfte Einpass wie die g3-Erzeugung; zwei Self-Play-Laeufe, zwei Specs, kein Bau.

- **Kosten (HERLEITUNG aus gemessenen Planungsgroessen):** Einpass 3,24 s, S 4,36 s je Partie bei 10 Threads (par.4b
  ERGEBNIS, n 100 je Arm, Faktor 1,34); bei q = 0,5 im Mittel rund 3,80 s je Partie, also rund 1,17x der reinen
  Einpass-Erzeugung (statt rund 1,55x nach der aelteren Herleitung in par.4a).
- **Offen vor dem Start der Erzeugung:** der Pass-Modus der LABELS je Teil (par.4a, Spalte "Offene Frage" zu W1);
  Partienzahl und Seeds je Teil; Erzeuger-Netz und Specs (Kopf-Ast nach par.9a-3; Netz-Tiling ENTSCHIEDEN
  2026-12-16, `PREREG_entity_net_tiling.md` par.4i-g: Erzeuger und g4-Netze OHNE Loeser-Eingaben, Erzeuger-Spec mit
  S0 und ST). Alles vor dem Start ueber den Generationswechsel festzulegen.
- **Korpusqualitaet bleibt ungemessen** (par.4a Punkt 3): der Split legt die Erzeugung fest, er belegt nicht, dass
  ein S-Teilkorpus das bessere Netz ergibt.

**NACHTRAG 2026-12-20: der Split ist UEBERHOLT, S gilt fuer ALLE g4-Partien (Nutzer: "S ueberall").** Entscheid
und Messung stehen in `PREREG_entity_net_tiling.md` par.4i-h-12 (dort nachgelesen): Arena S am g3-b30 mit ST und
H2 auf beiden Seiten, S nur auf Seite B, t108/t109, je Seed 200 Paare = 400 Partien, gepoolt 80 Bloecke
**+5,66 Punkte Margin je Partie**, SE 0,63, z +8,9; Gewinn in R4 (+1,50) und R5 (+1,76). Kostentor exklusiv am
g3-b30: 10,61 gegen 10,80 s je Partie, Faktor 1,02 (S auf EINER Seite, 20 Partien je Lauf, Arena-Form). Der
Entscheid gilt auch fuer die Arena-Specs; `models/g3-b30s1_st.spec.json` und `g3-b30s2_st.spec.json` tragen
`two_pass_symmetric` 1 (Zeile 37, geprueft).
- **NACHTRAG 2026-12-23: die g4-Arenen und das g4-Gating laufen OHNE ST** (Arm S: Basis-Spec plus `two_pass_symmetric` 1,
  `single_pass_other_val` 0, ohne `tiling_leaf_enumeration`/`tiling_leaf_round5`; am g3-b31 liegt sie als
  `models/g3-b31s1_s.spec.json`, fuer s2 nur als Arena-Kopie unter `evaluations/artifacts/g3_b31st_specs/`; die g4-Netze
  brauchen ihre eigene S-Spec). Grund: gepaarte Arena ST+S gegen S am g3-b31, gepoolt 80 Bloecke -0,44 je
  Partie, z -0,79, kein Spielnachweis (`PREREG_entity_generation_cost.md` par.2c, Zusatz Spielform). Die Erzeugung von
  g4 bleibt mit ST (beide Seeds dasselbe Rezept); ob ST in der Erzeugung bleibt, entscheidet dort par.14.
- **Was damit wegfaellt:** der Einpass-Teil, die zweite Spec, der zweite Self-Play-Lauf je Art und die Frage nach
  dem Pass-Modus der Labels JE TEIL. Fuer den ganzen Korpus gilt die Form des Sonden-Arms S aus par.4b:
  `MOSAIC_SINGLE_PASS_OTHER_VAL` 0 (S mit Einpass ist ein harter Spec-Fehler), Labels mit zwei Paessen ohne
  symmetrische Mittelung; deren Wirkung bleibt UNGEPRUEFT (par.4b, Begruendung zum Pass-Modus).
- **Kosten der Erzeugung (HERLEITUNG):** in der Erzeugungsform kostet S 4,36 s je Partie bei 10 Threads (par.4b,
  n 100, Netz g2-b90 mit Loeser, ohne ST), fuer 40.000 Partien also rund 48 h auf einer Maschine statt rund 42 h
  beim Split. Der Faktor 1,02 des Kostentors gilt gegen ZWEI rohe Paesse in der Arena-Form, nicht gegen Einpass.
  Die Mehrkosten von ST im Self-Play sind weiter nicht gemessen; der Probe-Chunk mit gemessener Wanduhr bleibt
  Pflicht (par.11d Nr. 6).
- **Korpusqualitaet bleibt ungemessen**, jetzt fuer den ganzen Korpus: die Arena belegt, dass S staerker SPIELT,
  nicht, dass ein S-Korpus das bessere Netz ergibt.
- **Folge fuer Plan S4:** der Pass-Modus ist kein Faktor mehr, S ist in jeder Zelle fest.

### par.11a Reihenfolge vor der g4-Erzeugung (Nutzer 2026-12-16)

Nutzer 2026-12-16: *"netz tiling hat noch was in der pipeline, plane anschliessend den engine-g3-branch ein"*.
1. Die laufenden Laeufe der Netz-Tiling-Sitzung laufen zu Ende (kein Wheel-Neubau, solange ein Prozess das
   installierte Wheel benutzt).
2. Danach Merge von `engine-g3-branches` in `main` (K8b Ausspiel ab gespeicherter Stellung, Ast W mit W0 = g3-b15,
   Seed-Duelle, `paired_gating` ohne automatische Champion-Uebernahme; 30 Dateien laut `git diff --stat`), Wheel-Neubau,
   `cargo test --release`, Python-Suite, Anker-Pruefung `/mosaic-anchor-invariance`.
3. Danach Generationswechsel `/mosaic-generation-turnover` und Festlegung der Erzeugungs-Specs (par.4c).
Die Hilfskoepfe `points` / `opp_points` (`PREREG_entity_aux_heads.md` par.7) sind entschieden (par.7.8 dort): sie tragen, Gewicht 0,5 bleibt fuer g4.

**ERGEBNIS Schritt 2 (2026-12-16):** Merge `e7fa56bf` (Konflikte nur in drei Prereg-Koepfen und im Index). Wheel neu
gebaut und installiert; Anker-Drift `hv4_anchor` GRUEN, 1.763 Schritte Feld fuer Feld gleich, nur additive Felder
(`evaluations/artifacts/anchor_drift_live_wheel_20261216_g3branches.json`); `cargo test --release` 1.029 bestanden,
0 fehlgeschlagen, 31 ignoriert; Python-Suite 1.292 Tests OK (5 uebersprungen). Offen bleibt Schritt 3.

### par.11b Bau der Promotions-Voraussetzungen fuer g3-b18s2 (2026-12-17)

Auftrag der Koordination (Nutzer: *"Ja, bauen lassen"*); die Promotion selbst (set_champion, Kanten, Einfrieren) macht die
Koordination. Jede Aussage unten ist am Code gelesen oder in dieser Sitzung gelaufen, sonst markiert.

**Gebaut:**
- **S0 in GUI und Referee (Nr. 2):** `self_play/tiling_config_step.rs` (`s0_applies`, `resolve_tiling_step_s0`), gerufen von
  `py.rs::ai_tiling_step` (nur mit geladener Spec, `PyGame.load_search_spec`) und `referee.rs` (`choose_tiling_step_json`,
  `advance_to_decision`). Ohne Feld nie betreten, 2D bitgleich. Tests: `tiling_config_step_tests` (2).
- **Rust-Tests, die vom Champion Eigenschaften verlangen (Nr. 11):** am Code mit `MOSAIC_TEST_CHAMPION=g3-b18s2_leafeu`
  (neu, nur `cfg(test)`, `net.rs::test_champion_name`) gefunden: `batcher_eval_rows_matches_direct_eval_batch` (Probenlaenge
  folgt dem Netz; ownership darf leer sein, wenn der direkte Weg leer liefert) und `s2_field_on_narrow_net_keeps_records_bit_identical`
  (nimmt `alphazero_v35-b16.onnx`, wenn der Champion ein S1-Tor hat). `net_parity_hash_matches_champion_fixture` ist bis zur
  Neuerzeugung erwartet rot; Probe: Hash `5e142eae20f4d6dc` mit g3-b18s2_leafeu in zwei Prozessen gleich (Fixture danach per
  `git checkout` zurueckgesetzt, Erzeugung bleibt bei der Koordination).
- **Testlaeufe:** `cargo test --release`, 2D (`v35-b16_brierbest`): 1041 bestanden, 0 rot, 31 ignoriert. Entity: 1040 bestanden,
  1 rot (nur die Parity-Fixture). `unittest discover tools/tests`: 1402 Tests, 8 rot, alle ausserhalb dieser Arbeit
  (`test_chip_policy_target`, `test_chip_stage_features` der Netz-Tiling-Sitzung; `test_runtime_block_fields`:
  `tools/probes/solver_free_value_gap.py:83`).
- **GUI/Server (Befund 1):** `champion_gui_spec.py` (Spec-Fundort mit Endung `_leafeu`, Seiten-Felder, Warnung bei nicht
  verdrahteten Feldern, `MOSAIC_ENTITY_NATIVE=1` nur bei Seiten-Feldern); `server.py::_attach_champion_spec` ruft
  `load_search_spec` nur fuer den Champion mit Seiten-Feldern. `ai_debug_net_json` liest `self.search_config`. Tessa-Spec hat
  keine Seiten-Felder, bleibt auf dem Env-Weg (Test `test_champion_gui_spec`).
- **Golden Probe und Referee (Punkt 5):** `build_frozen_golden_probe.py` und `frozen_referee_match.py` setzen die native Inferenz
  bei Seiten-Feldern; Worker erben (Popen ohne `env=`). NICHT ausgefuehrt (Koordination).
- **Diagnostiken (Punkt 4):** `gumbel_scale_calibration.py --spec` (neuer Parameter `spec=None` an
  `net_search_state_json_trace`, ohne ihn bitgleich); `tools/platt_fit_dump.py` ersetzt `platt_fit.py` fuer Entity.

**Anzeige-Fit (Befund 3):** `server.py::_DISPLAY_CAL_BY_MODEL` je Modell. Eintrag fuer g3-b18s2 fehlt bis zur MESSUNG
(`checkpoint_val_eval.py --dump-predictions`, dann `platt_fit_dump.py`); der Server warnt beim Start. ANNAHME (ungeprueft):
die GUI zeigt `0,5 + E[u]` (Spalte `value_eu`), weil der `leafeu`-Export den Blattwert so liefert.

**NUTZER-ENTSCHEID R4/R4b:** `r4_value_calibration.py` und `r4b_zone_probe.py` rechnen per Torch auf Python-kodierten Zustaenden
der v30-Aera. Die Assertion `encoder == "2d"` stoert Entity nicht (`build_model_from_checkpoint` liefert immer "2d"); offen ist, ob
der Python-Encoder der aktuellen Konfiguration den Entity-Eingang trifft (Eingabebreite, Zusatzbloecke; ungeprueft).
Vorschlag: fuer Entity nicht anwendbar, die Kalibrierung je Runde liefert `platt_fit_dump.py` (`by_round`).
**ENTSCHIEDEN 2026-12-17 (Nutzer: "ja, R4/R4b fuer Entity nicht anwendbar"):** R4 und R4b entfallen fuer
Entity-Champions; die Kalibrierung je Runde liefert `platt_fit_dump.py` (`by_round`) im Schritt 5b.


### Nachtrag 2026-12-17 (Zeile 2 nachgezogen, Nutzer: "zieh die prereg nach")

- Divergenz-Nachlauf der Erzeugungs-Sonde: erledigt am 2026-12-14, 20:50 (par.4b "Divergenz NACHGELAUFEN"). Die
  Statusdatei `logs/g4_generation_probe.status` des abgebrochenen ersten Kettenaufrufs ist auf Nutzer-Wort geloescht.
- Champion-Entscheid Nachfolge Tessa (par.11): entschieden, g3-b18s2 (Nutzer 2026-12-17); Kanten aus den vorhandenen
  Arenen t78/t79 (g3-b06 gegen Tessa) und t81/t82 (g3-b18 gegen g3-b06), dazu Anker-Kante n=50 und Einfrieren.

### Nachtrag 2026-12-17: direkte Kante g3-b18s2 gegen Tessa (t97)

Nutzer 2026-12-17: *"b06 hat gegen tessa gespielt und nicht b18. sprich wir brauchen noch eine kante gegen tessa. dann
sollte sich das CI im Rahmen halten. der alt-champ v34 fliegt dann raus."* Die Kanten t78/t79 messen g3-b06 gegen Tessa;
fuer den Champion-Kandidaten fehlte die direkte Kante. Lauf: `tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b18
-Seed 2`, Tag t97, Arena-Seed 20261437, Aufbau wie t78/t79 (200 Paare fester Laenge @400, c_puct 1,5, Block 5, zwei
Paesse roh, nativ). Gestartet 2026-12-17 22:02. Die Champion-2-Kante gegen v34 entfaellt (Nutzer, Zitat oben).

**ERGEBNIS t97 (2026-12-17/18):** g3-b18s2 gegen Tessa **304:96** (n 400, 200 Paare, 40 Bloecke a 10), Siegdifferenz je
Paar +1,04, McNemar p 2,9e-21; mittlere Punkte 67,29 gegen 54,08 (Margin +13,21 je Partie, aus den Mittelwerten). 6.417 s
GEBREMST (Training g3-b29 daneben), 14 Threads. Artefakt
`evaluations/artifacts/g3_b18_tessa_t97_g3-b18s2_vs_tessa_live_s20261437_fixed200.json`.

### par.11c Vollzug der Promotion g3-b18s2 (2026-12-18)

Nutzer 2026-12-18: *"fahre mit der promotion fort"*. Abgearbeitet nach `docs/promotion_checklist.md`.

1. **set_champion:** `models/champion.txt` = `g3-b18s2_leafeu` (vorher `v35-b16_brierbest`); wirkt nach Server-Neustart.
2. **Kanten im Register** (`evaluations/elo_history.csv`): t78/t79 (g3-b06 gegen Tessa 307:93, 298:102), t81/t82
   (g3-b06 gegen g3-b18 187:213, 173:227), t97 (g3-b18s2 gegen Tessa 304:96), Anker (unten). Champion-2-Kante gegen
   v34 entfaellt (Nutzer 2026-12-17).
3. **Anker-Kante:** vorher Wheel aus HEAD gebaut, Anker-Drift GRUEN (1.763 Schritte Feld fuer Feld,
   `anchor_v2_drift_live_wheel_20261218.json`). `frozen_referee_match` gegen `hv4_anchor`, Worker 150 Sims c_puct 0,3,
   6 Worker, Seed-Basis 20262800, festes n 50: **50:0**, 416 s, Handshake ROT (Cross-Aera, vorgesehen), Golden-Selbsttest
   GRUEN (`anchor_g3-b18s2_vs_hv4_anchor.json`). 50:0 laesst das Intervall der Kante nach oben offen.
4. **Elo nach dem Fit** (Leitersegment 2, Anker fix 1000; `elo_tracker.py report` 2026-12-18, kein "NICHT mit
   Anker"): `g3-b18s2@400` **1885 [1825; 1947]** aus 850 Partien; `g3-b06s1@400` 1880 [1815; 1952]; `g3-b06s2@400`
   1847 [1786; 1912]; `v35-b16@400` (Tessa) 1672 [1619; 1731]; `v34-b01@400` 1587 [1535; 1643].
5. **Diagnostiken:** 5b Anzeige-Fit je Modell steht in `server.py` (`_DISPLAY_CAL_BY_MODEL` "g3-b18s2_leafeu" A 0,0357 /
   B 1,2225, je Runde in `_DISPLAY_CAL_BY_MODEL_ROUND`; Beleg `platt_g3-b18s2_dump_r1_5.json`), damit ist der Punkt
   "Anzeige-Fit fehlt" aus par.11b erledigt. R4/R4b fuer Entity nicht anwendbar (par.11b). **5c sigma/Prior:
   Verhaeltnis 3,72** (Median, n 269 Zustaende, 400 Sims, Spec `g3-b18s2.spec.json`, nativ; je Runde 3,53 / 3,86 /
   4,60 / 3,27 / 3,64; `gumbel_scale_calibration_g3-b18s2_leafeu.json`). **Das liegt ueber der Schwelle 3: nach
   Checkliste oeffnet sich die c_visit/c_scale-Familie per Regel wieder.** Erste 5c-Messung der Entity-Linie; die
   2D-Werte lagen bei 1,47 bis 2,92 (v21 bis v31). Ob der Wert ueber die Bauformen vergleichbar ist (Wertkopf Margin
   statt WDL), ist UNGEPRUEFT. Folge fuer g4: Kandidat im Plan S4 (Gleichgewicht laege bei c_scale 0,269 laut Werkzeug).
   5d Paritaets-Fixture neu, Hash `5e142eae20f4d6dc`, im frischen Prozess ohne Variable gruen.
6. **Artefakt** `models/frozen_champions/g3-b18s2/`: model.onnx (sha256 7bed7c23...), model.pth (60dab2eb...),
   spec.json = Spec der t97-Kante (18b47420..., gleich `g3-b18s2.spec.json` plus ausdruecklich `single_pass_other_val`
   0 = Bestand), Wheel f6b8adf7... (= live installiert), venv ohne Netz, Golden Probe 10 Sonden / 40 Partien (774 s,
   GEBREMST), Referee-Selbsttest gruen (Handshake gruen, Golden 10/10, 2 Partien;
   `referee_selftest_g3-b18s2.json`).
7. **Zwei-Champion-Regel:** `frozen_champions/` haelt jetzt g3-b18s2 und v35-b16; **v34-b01 faellt heraus**: geloescht 2026-12-18
   (Nutzer: *"dann mach das backup und lösche v34"*), Beleg restic-Snapshot `43b59b49` (alle 7 Artefaktdateien mit
   gleicher Groesse; das venv ist per `tools/backup_excludes.txt` ausgeschlossen und aus dem Wheel nachbaubar). Auf Nutzer-Wort (*"v34 live datei kannst auch löschen"*)
   ebenso die zehn Dateien `models/alphazero_v34-b01*` (onnx/pth/ref je Fassung, Loss-Grafik; alle im selben Snapshot mit
   gleicher Groesse); `models/v34-b01_brierbest.spec.json` und das Trainings-Manifest bleiben (getrackt, Knopf-Herkunft im
   Elo-Register).
8. **Anzeigename:** Nutzer 2026-12-18: *"neuer name is Sumsi"*. `static/js/app.js` (`AI_DISPLAY_NAME`) und die vier Texte in
   `static/index.html` tragen "Sumsi"; Tessa bleibt der Name von v35-b16.

### par.11d g4-Fenster: Vorschlag registriert VOR der Erzeugung (2026-12-19, Nutzer: *"Ja, vorregistrieren"*)

Auftrag 2026-12-18 (Nutzer: *"parallel kannst dir schon das fenster für g4 überlegen"*). Registriert ist die FORM des
Fensters; die offenen Punkte unten werden vor dem Start ueber den Generationswechsel (`/mosaic-generation-turnover`)
festgelegt. Nichts gebaut, nichts gelaufen.

**Bezug g3 (geprueft):** `data/window_entity_g3_52k.txt`, 5.200 Dateien zu 10 Partien (Grundmenge: Zeilen der Liste
ohne Kopf, gezaehlt nach Praefix): g2-b90s1 und g2-b90s2 je policy 1.100, excursion 700, dice-v2-r1 200 (zusammen
40.000 Partien = Wuerfel 4.000, normal 8.000, Ausflug 14.000, Weg C 14.000; Tabelle `PREREG_entity_g3_window.md`
"AUFTEILUNG GEAENDERT 2026-12-10"), g1-b58-g3-policy 400 und -excursion 400 (8.000), v35-b16-g3-excursion 400 (4.000).

| Punkt | Vorschlag | Grund |
| --- | --- | --- |
| Groesse | 52.000 Partien, EINE Klasse, alle mit Policy | Fenster 52.000 gegen 26.000 +4,36 je Partie (z 9,0), `PREREG_entity_g3_experiment_plan.md` par.13a; groessere Fenster sind nicht gemessen |
| Anteil Erzeuger | 40.000 Partien (77 %) vom g4-Erzeuger, zwei Seeds je Haelfte | wie g3 |
| Arten im Erzeuger-Teil | Wuerfel 4.000, normal 8.000, Ausflug 14.000, Weg C 14.000 (10/20/35/35 %) | Uebernahme aus g3, kein eigener g4-Beleg |
| S | Weg C und Wuerfel mit S-Spec (`two_pass_symmetric` 1), die Ausflug-Klasse (14.000) Einpass | par.4c NACHTRAG 2026-12-20 (Nutzer "S ueberall"), fuer die Ausflug-Klasse zurueckgenommen 2026-12-20 (par.11d Nr. 6, Nutzer "Einpass für die ausflugklasse") |
| Altbestand | 12.000 Partien (23 %): die 8.000 g1-b58 und 4.000 Tessa aus dem g3-Fenster, ODER statt ihrer g2-b90-Partien (Wahl offen, siehe unten) | g3: Altbestand-Tausch bei diesem n nicht aufloesbar (`PREREG_entity_g3_window.md` Zeile 409); kleinster Eingriff ist die unveraenderte Uebernahme |
| Erzeuger-Netz | ohne Loeser-Eingaben: g3-b31 (beide Seeds, Merkmalsformel 2, ONNX `models/alphazero_g3-b31sN_leafeu.onnx`); frueher g3-b30 (bedingt auf t104/t105, erfuellt) | ENTSCHIEDEN 2026-12-20 (Nutzer: *"ja, g3-b31 als erzeuger."*), `PREREG_entity_net_tiling.md` par.4i-h-12 (Entscheid) und par.4i-h-13 (g3-b31 gegen g3-b30 -0,44 je Partie, z -0,86, 80 Bloecke: gleich stark; Formel 2 wie das g4-Training); Grundlage g3-b30: ebd. par.4i-g, par.4i-h-8 |
| Erzeuger-Spec | S0 und ST (`tiling_leaf_enumeration` 1) mit ST auch in Runde 5 (`tiling_leaf_round5` 1), dazu S fuer alle Partien | ebd. par.4i-g; par.4c NACHTRAG; ST in Runde 5 ist seit 2026-12-20 Standard der ST-Specs (Nutzer, `PREREG_entity_net_tiling.md` Z.1905 und Z.3189; `models/g3-b30sN_st.spec.json` tragen das Feld). Specs `models/g3-b31s1_st.spec.json` / `g3-b31s2_st.spec.json` (Commit 7f21c7a7), byte-gleich mit `g3-b30sN_st.spec.json` (cmp 2026-12-20). Die Arena S am g3-b30 (t108/t109, ebd. par.4i-h-12) traegt: +5,66 je Partie, z 8,9; am g3-b31 UNGEMESSEN (Uebertragung angenommen, ebd.) |
| Val | 50 Dateien je Erzeuger-Seed aus dem Erzeuger-Teil (2 %), dazu unveraendert `data/window_entity_g3_val.txt` als fester Vergleichssatz ueber die Generationen | wie g3 (`PREREG_entity_g3_window.md` Zeilen 648-653) |
| Wheel | Erzeugung erst auf dem Wheel mit Weg A (`PREREG_entity_net_tiling.md` par.4i-h-10 Punkt 7) | sonst traegt der neue Korpus den Vorschau-Fehler weiter; ob der Fix einen loeserfreien Erzeuger ueberhaupt bewegt, ist UNGEPRUEFT |

**Offen vor dem Start (Nutzer bzw. Generationswechsel):**
1. **Chip-Ziele im Altbestand.** Chip-Policy-Ziele entstehen beim Cache-Bau nur aus Tiling-Records mit
   `tiling_choice.chooser == "s0"` (`engine/py/chip_policy_target.py` Zeilen 5-6). Ob g2-b90, g1-b58-g3 und
   v35-b16-g3 solche Records tragen, ist UNGEPRUEFT (Pruefung: Zaehlung der Records mit `chooser` s0 je Klasse). Tragen
   sie keine, liefert der Altbestand keine Chip-Ziele; dann waere der Erzeuger-Anteil zu erhoehen.
   **GEPRUEFT 2026-12-19** (Nutzer: *"Prüf ob g2 b90 und g3 b18 die s0 records tragen"*; Sonde
   `tools/probes/corpus_s0_chip_target_count.py`, je Klasse 20 Dateien, Einheit Records, Chip-Ziel = Record, fuer den
   `chip_policy_distribution` ein Ziel liefert):

   | Klasse | Records | davon s0 | davon solver | Chip-Ziele |
   | --- | --- | --- | --- | --- |
   | g2-b90s1 policy / excursion / dice | 41.609 / 34.292 / 41.095 | 7.441 / 6.503 / 7.417 | 2.234 / 2.212 / 2.162 | 868 / 795 / 870 |
   | g2-b90s2 policy / excursion / dice | 41.230 / 34.663 / 40.908 | 7.393 / 6.442 / 7.372 | 2.217 / 2.257 / 2.227 | 859 / 794 / 902 |
   | g1-b58-g3 policy / excursion | 41.364 / 34.745 | 7.343 / 6.395 | 2.241 / 2.253 | 891 / 797 |
   | v35-b16-g3 excursion (Tessa) | 33.648 | 0 | 8.496 | 0 |
   | DAgger g3-b20s1 r1 / r1b (Lehrer g3-b18) | 41.012 / 41.016 | 7.450 / 7.415 | 2.272 / 2.235 | 916 / 913 |
   | DAgger g3-b20s2 r1 / r1b (Lehrer g3-b18) | 40.724 / 40.990 | 7.410 / 7.423 | 2.251 / 2.294 | 930 / 896 |

   Folge: g2-b90 und g1-b58-g3 tragen S0-Records und Chip-Ziele, der Tessa-Anteil (4.000 Partien) traegt keine. Einen
   Self-Play-Korpus MIT g3-b18 als Spieler gibt es nicht (`data/selfplay_g3-b18*` leer); die DAgger-Korpora spielt der
   Schueler g3-b20, sie tragen S0 ebenfalls. Fuer das g4-Fenster heisst das: der Tessa-Anteil liefert keine Chip-Ziele
   (Wahl unter Punkt 2).
2. **Altbestand: welche Klassen.** Unveraendert (g1-b58 plus Tessa) oder g2-b90 als juengster Fremdbestand.
   **ENTSCHIEDEN 2026-12-19 (Nutzer):** *"tessa rotiert raus. und wenn ich mir gerade b30s1 anseh wir das fenster wie
   folgt sein: g3-b30 als erzeuger (wenn es so bleibt) g2-b90 altbestand 1 g1-b58 altbestand 2"*. Also Erzeuger g3-b30
   (bedingt auf das Arena-Ergebnis t104/t105), Altbestand g2-b90 und g1-b58, kein Tessa-Anteil. Beide Altbestaende
   tragen S0 und Chip-Ziele (Punkt 1).
   **Bedingung ERFUELLT 2026-12-19:** t104/t105 tragen nach Leseregel (6), g3-b30 gepaart +9,97 gegen g3-b20 (z
   10,5) und +4,74 gegen g3-b18 (z 7,4), 80 Bloecke (`PREREG_entity_net_tiling.md` par.4i-h-8). Erzeuger g3-b30;
   Erzeugung erst auf dem Weg-A-Wheel (oben).
   **Erzeuger GEAENDERT 2026-12-20 (Nutzer: *"ja, g3-b31 als erzeuger."*):** g3-b31 statt g3-b30, gleich stark
   (t110/t111 -0,44 je Partie, z -0,86, 80 Bloecke) und mit Merkmalsformel 2 wie das g4-Training
   (`PREREG_entity_net_tiling.md` par.4i-h-12 Entscheid, par.4i-h-13). Altbestand unveraendert.
   **Mengen ENTSCHIEDEN 2026-12-19 (Nutzer: *"g2-b90 8k, g1-b58 4k"*):** g2-b90 8.000, g1-b58 4.000 Partien.
   VORSCHLAG fuer die Arten (anteilig wie im g3-Fenster, kein Entscheid): g2-b90 je Seed 4.000 = policy 2.200,
   excursion 1.400, dice 400; g1-b58 je 2.000 policy (Weg C) und excursion. Ausgewaehlt werden ganze Dateien, die im
   g3-Fenster standen.
3. **Chip-Abschliessbarkeits-Merkmal** mit veralteter Reihen-Sperre (`PREREG_entity_net_tiling.md` par.4i-h-10
   Punkt 7): ein loeserfreier Netz-Eingang, betrifft also g4-Netze. Entscheid vor dem ersten g4-Training, wegen
   Record-Feldern moeglichst vor der Erzeugung.
   **ERLEDIGT 2026-12-19: FEHLBEFUND** (Nutzer: *"Ja als fehlbefund eintragen"*; `PREREG_entity_net_tiling.md`
   Absatz "Fehlbefund Chip-Abschliessbarkeit" am Ende von par.4i-h-11, dort nachgelesen): das Merkmal ist ausserhalb
   der Tiling-Phase immer leer, im Tiling gilt die Sperre der laufenden Phase. Kein Entscheid und kein Record-Feld vor
   der g4-Erzeugung offen.
4. **Erzeuger-Export und Rolle (Nutzer 2026-12-20).** g3-b31 erzeugt mit dem Momente-Export (Nutzer: *"ja"* auf
   "g3-b31 mit --margin-moments neu exportieren, so wie den g3-Erzeuger?"): `models/alphazero_g3-b31sN_moments_leafeu.onnx`
   (`export_onnx.py --version g3-b31sN --margin-leaf-mode eu --margin-moments`), Kennung `mosaic.feature_formula` 2;
   gegen `..._leafeu.onnx` auf 8 Zufallseingaben je Seed alle gemeinsamen Ausgaenge gleich (max. Abweichung 0),
   dazu `value_m1` / `value_m2`. Ohne den Export schriebe die Suche `root_margin_mean` / `root_margin_sq_mean`
   nicht (`PREREG_entity_g3_window.md` Nr. 1 PFLICHT (2)). g3-b31 wurde am
   2026-12-20 NICHT eingefroren (Nutzer: *"nein zum einfrieren"*), wie g2-b90 in g3. **Ueberholt am 2026-12-24** (Nutzer:
   *"mach mir sobald möglich g3-b31 zum frozen champ"*): Artefakt `models/frozen_champions/g3-b31s1`, Spec in Suchform S
   ohne ST (Form von t120), Wheel `b83369b9...`; Seed 1, weil er Gegner in t120 und Erzeuger des Vergleichskorpus ist,
   nicht weil er staerker waere (nicht belegt). `models/champion.txt` (GUI) ist davon nicht beruehrt. Auf Freigabe des
   Nutzers (2026-12-24) geloescht: `models/frozen_champions/g3-b18s2` und `models/frozen_champions/v35-b16_prewega`
   (Bruecken-Artefakt, Aufgabe erledigt); je 7 von 7 Dateien ohne venv in restic `bb27f71a`. Elo-Register: Nutzer *"ja zum register"* fuer t110/t111; eingetragen mit eigenen
   Knoten `g3-b30sN_sth2` gegen `g3-b31sN_sth2` (`evaluations/elo_history.csv`, Nachtrag 2026-12-21), weil g3-b30sN im
   Register mit der Spec OHNE ST steht (t106/t107) und t110/t111 mit ST und H2 liefen (Specs
   `evaluations/artifacts/g3_b31_specs/`, Diff geprueft).
5. **Partienzahl und Seeds je Art** (der Pass-Modus der Labels je Teil entfaellt mit dem Split, par.4c NACHTRAG).
   **ENTSCHIEDEN 2026-12-20 (Nutzer: *"Ja, wie vorgeschlagen"*):** 40.000 Partien, je Erzeuger-Seed g3-b31s1 / s2
   20.000 = Wuerfel 2.000, normal 4.000, Ausflug 7.000, Weg C 7.000 (normal und Weg C haben dieselbe Einstellung und
   laufen wie in g3 als eine Klasse "policy" mit 11.000). Rezept `models/entity_g4_generation.recipe.json`; Dateien
   heissen nach dem Erzeuger `selfplay_g3-b31sN-<art>`; Seed-Basen ab 20400000 (gegreppt frei in Rezepten und
   Ketten, 2026-12-20).
6. **Kosten.** (UEBERHOLT durch den Probe-Chunk unten: 8,3 s je Partie, rund 90 h auf einer Maschine.) HERLEITUNG aus
   par.4c NACHTRAG: rund 4,36 s je Partie bei 10 Threads, 40.000 Erzeuger-Partien also
   rund 48 h auf einer Maschine (beim frueheren Split 3,80 s und rund 42 h). Die Mehrkosten von ST im Self-Play sind nicht gemessen (`PREREG_entity_net_tiling.md` par.4i-g);
   vorher ein Probe-Chunk je Spec mit gemessener Wanduhr.
   **Probe-Chunk registriert VOR dem Lauf (2026-12-20):** Kette `tools/chains/entity_g4_probe_chunk.ps1`, je Art von
   g3-b31s1 EIN Chunk mit 50 Partien (Klassen `probe-s1-policy`, `-dice`, `-excursion` im Rezept
   `models/entity_g4_generation.recipe.json`, gleicher Basis-Seed wie die echte Klasse, Ausgabe
   `data/probe_g4_chunk`), exklusiv auf dem Wheel aus a1f56b5e (Rueckbau Schritt 8 der Test-Review-Sitzung), 10
   Threads. s2 laeuft nicht: Spec byte-gleich, Netz gleicher Bauform. Pruefung `tools/probes/g4_probe_chunk_check.py`
   -> `evaluations/artifacts/g4_probe_chunk_check.json`. Leseregel: GRUEN, wenn (a) der Rezept-Waechter in allen
   drei Laeufen gruen meldet, (b) `state_exact_fields`, `game_seed` und `deviation` auf jedem Record der Weg-C-Klasse
   stehen (Muster g3-Referenzprobe `data/probe_g3_ref`), (c) `root_margin_mean` / `root_margin_sq_mean` auf jedem
   Such-Record und keine negative Varianz, (d) `excursion_branch` in der Ausflug-Klasse und `dome_dice_side` in der
   Wuerfel-Klasse vorkommen, (e) Tiling-Records mit `tiling_choice` chooser s0 vorkommen. Sonst ROT, kein Start der
   Erzeugung. Die Kosten (s je Partie je Art) sind die Planungsgroesse der Erzeugung, kein Kriterium.
   **ERGEBNIS 2026-12-20: GRUEN, mit einer Berichtigung der Regel (b) und einem Kostenbefund.** Artefakte
   `evaluations/artifacts/g4_probe_chunk_check.json` und `g4_probe_chunk_chain_laufzeit.json`; Grundmenge je Art 50
   Partien (Ausflug: 58 Spielverlaeufe samt Ausfluegen), Einheit Records bzw. s je Partie; Wanduhr exklusiv
   (Staffelstab mit der Test-Review-Sitzung), 10 Threads, Wheel aus a1f56b5e.
   - (a) Rezept-Waechter in allen drei Manifesten gruen (Abweichungen leer); Spec `g3-b31s1_st`, Modell
     `alphazero_g3-b31s1_moments_leafeu.onnx`, `single_pass_other_val` false.
   - (b) `state_exact_fields` und `game_seed` auf 10.282 von 10.282 Records der Weg-C-Klasse; `deviation` auf 10.081
     von 10.282. **Berichtigung:** "auf jedem Record" war falsch registriert. Das Feld steht nur in Partien, in
     denen die Abweichung stattfand (`engine/src/self_play/game_loop.rs:1101`, `if let Some(dev)`); hier fehlt es
     in genau 1 von 50 Partien ganz (201 Records), in der g3-Referenzprobe ebenso in 1 von 10 Partien (201 von
     2.044 Records, `data/probe_g3_ref`). Kein Defekt, dieselbe Bauform wie g3.
   - (c) Momente auf jedem Such-Record (Weg C 7.138 von 7.138, Wuerfel 6.998, Ausflug 6.886), Varianz nirgends
     negativ.
   - (d) `excursion_branch` 3.907 Records in der Ausflug-Klasse, `dome_dice_side` auf allen 10.118 Records der
     Wuerfel-Klasse. (e) `tiling_choice` je Art 2.445 bis 2.583, davon s0 1.857 bis 1.939.
   - Punkte je Seite 65,2 bis 67,1, |Margin| 15,0 bis 17,0 je Art (Kennzahlen 5 und 6; 1 bis 4 berichtet erst die
     Abnahme des Korpus, ein Probe-Chunk prueft Felder und Kosten).
   - **Kosten: 8,28 / 8,24 / 7,91 s je Partie** (Weg C / Wuerfel / Ausflug, 10 Threads), nicht 4,36 wie aus par.4b
     hergeleitet (dort ohne ST, Netz g2-b90 mit Loeser). 40.000 Partien also rund 325.000 s = rund 90 h auf einer
     Maschine bei 10 Threads (HERLEITUNG aus n 150 Partien).
   - **Notdeckel:** ein Chunk zu 50 Partien braucht rund 415 s, der feste Deckel `MAX_CHUNK_TIMEOUT_SECS` ist 450 s (seit 2026-12-21 entfernt, par.7 Nr. 13)
     (`selfplay_worker.py:47`). Der Ausflug-Chunk riss ihn (459 s), wurde beendet, die fertigen Partien gerettet und
     der Rest mit neuem Seed nachgefordert. In der Erzeugung traefe das viele Chunks (Seeds weichen dann von
     Basis + Chunk-Index ab, Rechenzeit geht verloren). VORSCHLAG: `chunk` 25 im Rezept (rund 210 s je Chunk), kein
     Code-Eingriff; Nutzer-Entscheid.
   **NUTZER-ENTSCHEID 2026-12-20: Ausflug-Klasse ohne S, mit Einpass** (*"Ich würd eher weg s für die ausflugklasse
   weglassen"*, dann *"Einpass für die ausflugklasse"*). Nimmt "S fuer alle g4-Partien" (par.4c NACHTRAG) fuer die
   14.000 Ausflug-Partien zurueck; Weg C und Wuerfel bleiben mit S. Bau: Spec `models/g3-b31sN_st_onepass.spec.json`
   = `g3-b31sN_st` ohne `two_pass_symmetric` (sonst byte-gleich, diff geprueft), Klassen `sN-excursion` mit
   `MOSAIC_SINGLE_PASS_OTHER_VAL` 1 und Waechter-Wert `single_pass_other_val` true, wie die g3-Erzeugung. Anlass
   der Rechenzeit-Befund oben (Ausflug-Chunk am Notdeckel). Nebenbefund: nach einem Notdeckel zaehlt die Rettung
   in `self_play.py` (`_absorb_games`, Zeilen 398-430) jeden Verlauf als Spiel, auch jeden Ausflug; der
   Ausflug-Probe-Chunk hielt darum bei 30 Hauptpartien plus 28 Ausfluegen statt 50 plus 50 an. Offen, kein Fix
   gebaut. Wiederholung als Klasse `probe-s1-excursion-onepass` (Ausgabe `data/probe_g4_chunk_onepass`), Leseregel
   wie oben, dazu (f) 50 Hauptpartien und `single_pass_other_val` true im Manifest.
   **ERGEBNIS Einpass-Probe 2026-12-20: GRUEN** (`evaluations/artifacts/g4_probe_chunk_onepass_check.json`; Grundmenge
   50 Hauptpartien plus 50 Ausfluege = 100 Verlaeufe, 17.486 Records). (a) Waechter gruen, `single_pass_other_val`
   true, Spec `g3-b31s1_st_onepass`; (c) Momente auf 11.866 von 11.866 Such-Records, Varianz nirgends negativ; (d)
   `excursion_branch` 7.238 Records, `excursion_branch_site` 50; (e) `tiling_choice` 4.482, davon s0 3.361; (f) 50
   Hauptpartien, 50 Ausfluege, kein Notdeckel. Punkte je Seite 62,9, |Margin| 16,3. **Kosten: 415,5 s fuer den Chunk,
   4,16 s je Verlauf = 8,31 s je Hauptpartie samt Ausflug** (Einheit: das Manifest-Feld `s_je_partie` teilt durch
   Verlaeufe; der S-Lauf oben: 7,91 s je Verlauf bei 58 Verlaeufen). Einpass gegen S also rund Faktor 1,9 je Verlauf.
   MOEGLICHERWEISE GEBREMST: die Test-Review-Sitzung meldet, ein Hilfsagent habe zu Beginn eventuell Python-Tests
   gefahren (nicht geprueft). Der Chunk zu 50 liegt mit 415 s weiter knapp unter dem Deckel 450 s; der Vorschlag
   Chunk 25 bleibt stehen. **NUTZER-ENTSCHEID 2026-12-20: Chunk bleibt 50** (*"Bei 50 bleiben"*); ein Chunk, der
   den Deckel reisst, wird wie oben gerettet, mit dem offenen Zaehlfehler in der Ausflug-Klasse.
7. **Sims-Vorschau mit dem Erzeuger g3-b31s1 (registriert 2026-12-20 VOR dem Lauf; Nutzer: *"Ja arbeite sie ab"*, Skill
   `mosaic-generation-turnover` Schritt 1b).** Der Lehrerpfad der g3-Vorschau (`PREREG_entity_g3_window.md` par.13.4
   (a)) ist mit Commit 6b07a729 zurueckgebaut; Ersatz fuer "Information oder Rauschen" ist der Zugvergleich auf festen
   Stellungen. Kette `tools/chains/entity_g4_sims_preview.ps1`, exklusiv.
   - (1) **Divergenz Netz gegen Suche, Wert und Zug** (Skill Nr. 1, 2 und 7): `tools/probes/net_search_divergence.py`,
     Netz `alphazero_g3-b31s1.pth`, Blattwert eu, U-Brier, auf den Records der Probe-Chunks (Weg C und Wuerfel mit S,
     Ausflug Einpass; Ordner `data/probe_g4_chunk_mixed`). Grundmenge Zuege mit Suche und mehr als einer legalen
     Aktion je Klasse. BESCHREIBEND, Vergleich mit der g4-Sonde par.4b (Netz g2-b87s1: Zug ungleich Prior rund 0,50).
   - (2) **Zugvergleich N gegen 2N** (Ersatz fuer Skill Nr. 3): `tools/probes/value_tower_move_divergence.py` mit dem neuen
     Schalter `--spec-b`; beide Seiten `alphazero_g3-b31s1_moments_leafeu.onnx`, Seite A Spec `g3-b31s1_st` (N), Seite B
     `g3-b31s1_st_2n` (alle `node_kind_net_sims` verdoppelt, `r5_net_sims` 400 gleich), Arena-Entscheid
     (`FrozenWorkerEngine`, Sims je Knotenart aus der Spec ueber `round_adjusted_base_sims`,
     `engine/src/self_play/drafting_agents.rs:294`), 100 Drafting-Stellungen je Runde aus `data/window_entity_g3_val.txt`,
     gleicher Such-Seed je Stellung; Rauschboden N gegen N mit zweitem Seed. Grundmenge Stellungen, Einheit Anteil
     verschiedener Zuege, SE mit Partie als Block. Kontrolle: R5 muss N gegen 2N bitgleich sein (Anteil 0).
     **Leseregel:** liegt der Anteil N gegen 2N gepoolt (R1-R4) NICHT ueber dem Rauschboden (Differenz unter 2 SE),
     bewegt die Verdopplung den Zug weniger als ein neuer Seed: kein Hinweis auf Information, die Sims bleiben (Muster
     g3: 17,7 gegen 26,5 Prozent). Liegt er signifikant darueber, aendert die Verdopplung systematisch Zuege; ob das
     besser spielt, sagt erst eine Staerkearena N gegen 2N (Nutzer-Entscheid). Ein Zugvergleich misst Aenderung, nicht
     Guete.
   - Skill Nr. 4 (kleinere Stufe) und Nr. 5 (Suchform des Wert-Schwarms) ENTFALLEN: g4 hat keine kleinere Stufe und
     keinen Wert-Schwarm (Rezept `models/entity_g4_generation.recipe.json`: drei Klassen, alle 400 / Spec-Sims). Nr. 6
     (Rueckblick) folgt als eigener Punkt.
   - **ERGEBNIS 2026-12-20 (Kette 693 s exklusiv, Staffelstab mit der Test-Review-Sitzung; Laufzeit
     `evaluations/artifacts/g4_sims_preview_laufzeit.json`).**
     (2) Zugvergleich, Artefakt `g4_sims_preview_n_vs_2n.json`, n 500 Stellungen (100 je Runde), Einheit Anteil
     verschiedener Zuege:

     | Runde | N gegen 2N | Rauschboden N gegen N (zweiter Seed) |
     | --- | --- | --- |
     | R1 | 0,18 (SE 0,039) | 0,16 (0,037) |
     | R2 | 0,25 (0,044) | 0,09 (0,029) |
     | R3 | 0,25 (0,044) | 0,08 (0,027) |
     | R4 | 0,18 (0,039) | 0,10 (0,030) |
     | R5 Kontrolle | 0,00 | 0,05 (0,022) |

     Gepoolt R1-R4: 86 von 400 = 0,215 gegen 43 von 400 = 0,108; Differenz 0,108, rund 4 SE (HERLEITUNG, SE der
     Differenz aus beiden Binomial-SE ohne Paarung). Kontrolle R5 bitgleich (0 von 100). **Nach der Leseregel:
     die Verdopplung aendert Zuege systematisch, ueber dem Rauschboden.** Ob 2N besser spielt, ist damit offen; das
     beantwortet nur die Staerkearena N gegen 2N (Nutzer-Entscheid). Abweichung vom g3-Muster: dort lag N gegen 2N
     (17,7 Prozent) UNTER dem Seed-Rauschen (26,5 Prozent), aber auf dem Lehrerpfad mit Wurzelrauschen; der
     Arena-Entscheid hier sucht ohne Wurzelrauschen, der Rauschboden ist darum kleiner. Die beiden Zahlen sind nicht
     dieselbe Groesse.
     (1) Divergenz, Artefakt `g4_sims_preview_divergence.json`, Netz g3-b31s1, Grundmenge Zuege mit Suche und mehr als
     einer legalen Aktion: Weg C n 7.138, Wuerfel 6.998, Ausflug Einpass 11.866. Suchzug ungleich Prior-Favorit 0,457
     / 0,475 / 0,478 (g4-Sonde par.4b mit g2-b87s1: rund 0,50); Anteil |Wurzelwert minus Netz| > 0,10 0,257 / 0,289 /
     0,264; KL(Suche || Prior) Mittel 0,81 / 0,86 / 0,89 nats. Je Runde liegt der Zug-Anteil in R2-R4 bei 0,47-0,53,
     in R1 und R5 bei 0,39-0,42. BESCHREIBEND: die Suche weicht weiter in rund der Haelfte der Zuege vom Prior ab, etwas
     weniger als bei g2-b87s1.
   - **Lesart zur eigentlichen Frage (Nutzer 2026-12-20: *"die frage war ob die sim Anzahl reicht um dem netz was neues
     beizubringen"*): JA, bei N enthaelt die Suche Neues fuer das Netz, beim Wert und bei der Policy.**
     Wert: gegen den Ausgang (U-Brier, `--u-brier`, Grundmenge wie (1)) sagt der Blattwert der Suche `root_win_p` den
     Ausgang in allen drei Klassen signifikant besser voraus als das rohe Netz: Netz minus Suche +0,0038 [0,0012; 0,0062]
     (Weg C), +0,0051 [0,0016; 0,0076] (Wuerfel), +0,0065 [0,0050; 0,0079] (Ausflug); `root_q` mit Korrekturen nicht
     signifikant. Policy: die Suche spielt in 46-48 Prozent der Zuege nicht den Prior-Favoriten, zwei Suchen mit
     verschiedenem Seed waehlen aber nur in 9,6 Prozent verschiedene Zuege (Rauschboden aus (2), Arena-Entscheid ohne
     Wurzelrauschen, andere Stellungsmenge: g3-Val-Satz statt Probe-Chunk; HERLEITUNG, nicht gepaart). Die Abweichung
     vom Prior ist also ueberwiegend wiederholbar, kein Rauschen. Grenze: die Erzeugung sucht MIT Wurzelrauschen und
     Sampling; deren Zielrauschen ist groesser (g3: 26,5 Prozent, `PREREG_entity_g3_window.md` "ERGEBNIS
     Rauschboden"). Die Verdopplung (2) aendert weitere Zuege; ob sie dem Netz MEHR Lernbares gibt, misst weder (2)
     noch eine Staerkearena direkt (H1 in g3: Spielstaerke durch 2N gepaart -0,06, `PREREG_entity_net_tiling.md`).
   - **NUTZER-ENTSCHEID 2026-12-20: Staerkearena N gegen 2N gestrichen, Sims bleiben** (*"Streichen"*). Spec
     `models/g3-b31s1_st_2n.spec.json` bleibt als Messbeleg von (2).
   - (3) **Arena Netz ohne Suche gegen Netz mit Suche (Nutzer 2026-12-23: *"Ja, einplanen"*; registriert VOR Bauende und
     Lauf).** Frage: ist der Zug der Suche im Mittel besser als der Favorit des Netzes? (1) und (2) zeigen, dass die Suche
     anders waehlt und das meist wiederholbar, nicht, dass sie besser waehlt.
     Seiten: A = g3-b31sN mit Suche (Form S ohne ST, Specs in `evaluations/artifacts/g3_b31st_specs`), B = dasselbe Netz
     und dieselbe Spec plus `prior_only_rounds` [1, 2, 3, 4, 5]: im Drafting samt Zwischenentscheiden und in der
     Startsetzung spielt B den hoechsten Prior ohne Suche (`engine/src/net_mcts/prior_player.rs`). Das Tiling ist auf
     beiden Seiten gleich. Kein Winzbudget als Ersatz: bei kleinem Budget kommen mindestens vier Kandidaten an die Wurzel
     (`gumbel_top_m_for_budget`), eine Simulation spielt darum nicht den Prior-Favoriten.
     200 Paare je Seed, @400 fuer A, Block 5, Tags t118 / t119, Arena-Seeds 20261472 / 20261473, Kette
     `tools/chains/entity_g3_b31_prior_only_arena.ps1`, sechs Kennzahlen.
     **Leseregel:** Margin A minus B je Partie, gepoolt 80 Bloecke. z >= 2: die Suchzuege sind im Mittel besser, das
     Lernziel zeigt in die richtige Richtung. z <= -2: die Suche verschlechtert den Zug; dann kein weiteres Policy-Training
     auf diesen Zielen, Nutzer-Entscheid. Dazwischen: kein Nachweis, dass die Suche etwas lehrt, Nutzer-Entscheid.
     **Wheel dafuer (2026-12-23, Engine-Stand `033b4753`, SHA-256 b83369b9...):** 589 Engine-Tests gruen, Drift gegen
     `hv1_wega` GRUEN (`evaluations/artifacts/anchor_drift_hv1_wega_prior_only_20261223.json`), 10 Partien g3-b31s1 @400
     (Seed 20269601, Form S ohne ST) auf altem und neuem Wheel gleich. Der Self-Play-Pfad ist nicht bitverglichen.
     Grenze: gemessen wird der Arena-Entscheid ohne Wurzelrauschen, nicht das Erzeugungsziel, und nur das Mittel ueber
     alle Zuege. Kein Elo-Eintrag.
     **ERGEBNIS (2026-12-23, t118/t119): die Suchzuege sind im Mittel klar besser.** Margin A minus B +31,99 +- 1,07 je Partie,
     z +58, gepoolt 80 Bloecke (800 Partien); je Seed +31,58 und +32,40; kleinster Block +19,3. Siege 783 : 17. Nach der Leseregel
     zeigt das Lernziel in die richtige Richtung. Kennzahlen je Brett, mit / ohne Suche (s1; s2): (1) im
     Drafting vollgemachte Musterreihen 16,0 / 13,7; 15,9 / 13,9, Punkte der Platte
     "Horizontale Reihen" 1,02 / 0,13; 0,80 / 0,17; (2) volle Spalten 1,49 / 0,75; 1,61 / 0,70; (3) Strafpunkte (`total_floor`) 6,7 / 10,7;
     6,7 / 11,2; (4) Punkte je Wertungsplatte, wo aktiv: vertikale Reihen 12,1 / 6,3; 12,6 / 6,0, mehrfarbige Felder 5,0 / 3,1; 5,2 / 3,5,
     Eckplatten 10,5 / 9,0; 10,7 / 9,1, Aeussere Felder 11,0 / 9,7; 11,0 / 9,7, uebrige in den Artefakten; (5) eigene Punkte 78,6 / 47,1; 78,3 / 45,9;
     (6) Margin siehe oben. Der groesste Teil steckt in den Legepunkten (67,8 / 47,5; 67,7 / 47,3).
     **Was das NICHT sagt:** wie viel der 32 Punkte ein Netz aufnehmen kann, und ob mehr Sims mehr braechten. Artefakte
     `g3_b31prior_t118_*` und `g3_b31prior_t119_*`; Laufzeit GEBREMST (Korpus-Pruefungen und Cache-Bau daneben).
8. **Rueckblick: hat das g3-Training die Luecke aufgenommen? (registriert 2026-12-20 VOR dem Lauf; Skill Schritt 1b Nr.
   6, Vorbild `PREREG_entity_g3_window.md` par.13.4 (c)).** Kette `tools/chains/entity_g4_absorption.ps1`,
   `net_search_divergence.py` auf dem g3-Val-Satz (`data/window_entity_g3_val.txt`, nicht trainiert), Klassen
   `g2-b90s1-policy` (31 Dateien) und `g2-b90s2-policy` (27), Grundmenge Drafting-Entscheide mit Suche und mehr als einer
   legalen Aktion, Einheit nats je Entscheid. Prior des g3-Erzeugers g2-b87sN (die Luecke) gegen g3-b31sN (was bleibt),
   je Seed auf der Klasse seines eigenen Erzeugers (s1-Netze auf `g2-b90s1-policy`, s2 auf `-s2-`). Aufnahme = 1 -
   KL(g3-b31) / KL(g2-b87), je Runde und gepoolt. BESCHREIBEND; Lesehilfe: g3 nahm 9 Prozent auf (rund 0,09 nats), das
   Zielrauschen liegt nach par.7 Nr. 8 bei rund 0,17 nats (HERLEITUNG). Kein Entscheid aus diesem Punkt allein.
   **ERGEBNIS 2026-12-20: wieder rund 9,5 Prozent aufgenommen, die lernbare Luecke bleibt gross.** Artefakte
   `evaluations/artifacts/g4_absorption_{g2-b87s1,g2-b87s2,g3-b31s1,g3-b31s2}.json`, Kette 972 s (cuda); Grundmenge
   Drafting-Entscheide mit Suche und mehr als einer legalen Aktion, s1 n 45.585, s2 n 39.168, Einheit nats je Entscheid.

   | Runde | s1 KL g2-b87 / g3-b31 | Aufnahme s1 | s2 KL g2-b87 / g3-b31 | Aufnahme s2 |
   | --- | --- | --- | --- | --- |
   | R1 | 0,632 / 0,522 | 17,5 % | 0,738 / 0,628 | 14,9 % |
   | R2 | 0,995 / 0,878 | 11,8 % | 1,018 / 0,896 | 12,0 % |
   | R3 | 1,031 / 0,938 | 9,0 % | 1,077 / 0,964 | 10,5 % |
   | R4 | 1,038 / 0,989 | 4,7 % | 1,042 / 0,988 | 5,2 % |
   | R5 | 0,922 / 0,881 | 4,5 % | 0,853 / 0,833 | 2,3 % |
   | gepoolt | 0,923 / 0,836 | 9,4 % | 0,951 / 0,861 | 9,5 % |

   Zug der Suche ungleich Prior-Favorit gepoolt 0,508 -> 0,489 (s1), 0,512 -> 0,495 (s2). Lesart nach der Sims-Lesart im
   Skill (Schritt 1b): nach dem g3-Training bleiben 0,84-0,86 nats; abzueglich des g3-Rauschbodens von rund 0,17 nats
   (Bezug, fuer g3-b31 in Erzeugungsform nicht messbar, HERLEITUNG) rund 0,67-0,69 nats lernbar, von denen das Training
   eine Generation lang wieder nur rund ein Zehntel aufnahm, in R4/R5 kaum etwas. **Die Sims-Zahl ist damit nicht der
   Engpass; die Grenze sitzt bei Training, Kapazitaet oder Datenmenge** (dasselbe Muster wie g3: 9 Prozent; Epochen-
   Befund dort: spaete Epochen nehmen kaum mehr auf). Kein Entscheid allein aus diesem Punkt; er stuetzt "Sims bleiben".
9. **Generationswechsel, Stand 2026-12-20.** Speicher: der g3-Cache `data/.cache_g3_52k_chip1_nosolver_ff2.h5` traegt
   9.820.780 Zeilen in 1.727.650.329 Byte Datensaetzen (h5py `get_storage_size`), rund 176 Byte je Zustand; das
   g4-Fenster ist gleich gross (52.000 Partien), rund 1,7 GB (HERLEITUNG). Wheel: Kontrakt `a1741081e1b02a96`, Engine
   1.1.0, im Lauf-Manifest des Probe-Chunks. Golden-Probe des Erzeugers entfaellt (g3-b31 wird nicht eingefroren,
   Nutzer 2026-12-20). Dosispruefung (Skill Schritt 1b): eine Stufe, registriert in Nr. 10 (Nutzer 2026-12-21); die
   g2-Dosiskurve bleibt geschlossen (`PREREG_entity_g2_dose_curve.md`). Erzeugungskette `tools/chains/entity_g4_generation.ps1`
   (Trockenlauf gruen, beide Seeds).
   Altbestand-Liste `data/window_entity_g4_legacy.txt` (Nutzer 2026-12-20 *"Ja, wie vorgeschlagen"*), gebaut mit
   `tools/build_window_entity_g4.py --legacy-out`: 1.200 Dateien = 12.000 Partien, je Klasse die ersten N Dateien des
   g3-Fensters ohne g3-Val (g2-b90sN policy 220, excursion 140, dice 40; g1-b58-g3 policy 200, excursion 200). Das
   ganze g4-Fenster samt Val baut dasselbe Werkzeug nach der Erzeugung (Val 50 je Erzeuger-Seed,
   `random.Random(20261220 + Seed)`; der Seed ist vom Bauer gesetzt, Nutzer-Rueckfrage offen).
   **Wheel-Wechsel a1f56b5e -> f62b34ef (Tuerme-Rueckbau der Test-Review-Sitzung), Bitgleich-Vergleich 2026-12-20**
   (`tools/chains/entity_g4_wheel_bitcheck.ps1`, `tools/probes/selfplay_bitcheck.py`, Artefakte
   `evaluations/artifacts/g4_wheel_bitcheck_{policy,excursion}.json`, Kontrakt-Hash a1741081e1b02a96 auf beiden Wheels):
   Klasse probe-s1-policy mit gleichen Seeds, 10.282 von 10.282 Records gleich (Grundmenge alle Records, Einheit Records,
   ausgenommen `game_id`). Ausflugsklasse (Einpass): 95 von 95 gemeinsamen Trajektorien gleich (Grundmenge
   Trajektorien je `game_seed` und Haupt/Ausflug, ausgenommen `game_id` und `excursion_branch.main_game_id`, beide tragen
   den Zeitstempel des Laufs). Der Positionsvergleich des Werkzeugs meldet dort UNGLEICH, weil 5 Trajektorien fehlen.
   **Befund Notdeckel:** der neue Ausflugs-Chunk (50 Haupt- plus 50 Ausflugspartien) riss den Chunk-Notdeckel von 450 s
   (`selfplay_worker.py:47`); die Rettung meldete "95/50 Spiele gerettet" und schloss mit "50 Spiele" ab, 1
   Hauptpartie und 4 Ausfluege des abgebrochenen Chunks fehlen. Laufzeit derselben 50 Policy-Partien 439,0 s
   gegen 413,7 s im Probe-Chunk (+6 %, Ursache ungeprueft, moeglicherweise OneDrive-Last nach dem Loeschen von 11.948
   Dateien; Lauf exklusiv, sonst keine Rechenlast laut Prozessliste). Chunk 50 hat damit in der Ausflugsklasse keinen
   Abstand zum Deckel: Nutzer-Entscheid offen (Chunk verkleinern, Deckel anheben oder Rettung reparieren).
   **Korrektur des Zaehlfehler-Befunds (2026-12-20, `self_play.py:398-474` gelesen):** Erfolgs- und Rettungspfad
   zaehlen GLEICH, naemlich Trajektorien (jede `game_id`, Ausfluege tragen `_x1`); `--games` einer Ausflugklasse ist
   damit eine Zahl von Trajektorien (7.000 = rund 3.500 Haupt- plus 3.500 Ausflugspartien, wie im g3-Altbestand,
   10 Trajektorien je Datei). Ein gerissener Chunk verliert daher keine Partien gegen die Zielzahl, die Schleife spielt
   bis `--games` nach; verloren ist nur die Rechenzeit der abgebrochenen Trajektorien. Falsch war nur die Meldung
   ("95/50 Spiele"). Die Lesart "jeder Verlauf als Spiel" weiter oben (Nr. 6) ist damit kein Fehler, sondern die
   Einheit der Klasse. **NUTZER-ENTSCHEID 2026-12-20: beides** (*"beides"*): Ausflugsklassen `sN-excursion` mit Chunk
   40 im Rezept (40 Haupt- plus bis zu 40 Ausflugspartien je Chunk), und der Not-Deckel waechst mit dem Ausflug wie
   schon mit der Blatt-Stichprobe: `_scale_timeout_for_followups` in `selfplay_worker.py` (Faktor 1 +
   `excursion_prob`, bei 1,0 also 900 s), Test `tools/tests/test_selfplay_followup_timeout.py`, ohne Ausflug-Knopf
   unveraendert; die Rettungsmeldung nennt jetzt Trajektorien und angeforderte Partien getrennt.
   **Anker nach dem Wheel-Wechsel (2026-12-20, selbst gefahren, exklusiv):** Drift gegen `hv1_wega` GRUEN (1.756
   Schritte, additiv nur `/state/tiling_done`), Konservierung `hv1_anchor_seg2 --venv` GRUEN (1.763 Schritte);
   Artefakte `anchor_drift_hv1_wega_wheel_f62b34ef_20261220.json`, `anchor_conservation_seg2_20261220.json`. Das ROT
   der Drift gegen `hv1_anchor_seg2` ist seit Weg A erwartbar (Nutzer-Entscheid 2026-12-19, keine Neuverankerung;
   Skill `/mosaic-anchor-invariance`, Abschnitt "Weg A").
   **Pflichtpruefungen der Erzeugung (registriert 2026-12-20 VOR dem Start, Skill-Schritt 6; Nutzer: *"erledige 2 und
   3"*):** (a) Manifest-Diff: je Klasse das Manifest des ersten Chunks gegen das Rezept (`cli_args`, `mosaic_env`,
   `spec_file`, Kontrakt-Hash a1741081e1b02a96) und, fuer s1-policy und s1-excursion, gegen das Manifest der
   Probe-Klasse; jede Abweichung ausser Version, Seed, Ausgabeordner und Chunk ist ROT. (b) Stapel-Ziehung: harter
   Waechter `stack_draw_research` true in `expect_engine_config` aller sechs Erzeugungsklassen (Abbruch vor dem ersten
   Spiel, sonst). (c) Tor 0 vor dem ersten Training: `tools/corpus_sanity_check.py` je Klasse auf dem fertigen Korpus (die
   sechs Standard-Kennzahlen; am Probe-Korpus `g3-b31s1-policy-bitcheck` ausprobiert, 50 Partien, 7,2 s), Bezug die
   Probe-Chunks. ROT ist jede Meldung "nur x/y Partien komplett" im Erzeugungslog (`self_play.py`
   `_check_completion`). Eine Siegquoten-Schwelle registriere ich nicht: das Werkzeug rechnet keine Siegquote je
   Seite, und eine gesetzte Schwelle ohne Messung waere ein Handwert (`docs/generation_loop.md` "Tor 0": die Form
   ist uebertragbar, die Schwelle gehoert mit Herleitung in die Fenster-Prereg).
   **ERGEBNIS Pflichtpruefungen Seed 1 (2026-12-22, Erzeugung fertig 17:59): GRUEN.** (a) Manifest-Diff je Klasse gegen
   den Probe-Chunk (policy und dice gegen `data/probe_g4_chunk`, Ausflug gegen `data/probe_g4_chunk_onepass`), Felder
   `cli_args`, `mosaic_env`, `spec_file`, `engine_config`: abweichend nur Version, Seed, Partienzahl, Ausgabeordner, Chunk
   (Ausflug 40) und `git_commit` (zwischen den Klassen nur Doku-Commits, `0f108072` docs). (c) Vollstaendigkeit, Grundmenge
   alle Dateien der Klasse in `data/`, Einheit Trajektorien: policy 11.000 Hauptpartien in 1.100 Dateien, dice 2.000 in 200,
   Ausflug 7.040 Trajektorien (3.520 Haupt- plus 3.520 Ausflugspartien) in 704; unvollstaendige Partien 0 in allen drei
   Klassen. Gekappte Chunks nur im ersten policy-Lauf (`..._092626`): c6 43, c32 49, c37 48 Partien, zusammen 10 Partien,
   von der Schleife nachgespielt; c182 der Fortsetzung hat 10 Partien (Rest, 9.110 = 182 x 50 + 10). Tor 0
   (`tools/corpus_sanity_check.py`, Artefakte `evaluations/artifacts/corpus_sanity_g4_s1_{policy,dice-v2-r1,excursion}.json`):
   eigene Punkte 64,45 / 61,67 / 63,09 je Seite, Strafleiste 5,54 / 5,77 / 5,32 Steine, volle Spalten 1,17 / 1,10 / 1,14,
   volle Reihen 0,215 / 0,205 / 0,214 je Seite (policy / dice / Ausflug). Vermerk: waehrend der Erzeugung lief eine
   restic-Bereinigung einer anderen Sitzung (Commit `0f108072`); Nebenlast verfaelscht Self-Play-Partien nach CLAUDE.md
   "nicht gemessen", die Vollstaendigkeit ist davon unberuehrt.
   **ERGEBNIS Pflichtpruefungen Seed 2 (2026-12-23, Erzeugung auf der zweiten Maschine): GRUEN.** Uebertragung: 2.004 Dateien,
   jeder SHA-256 gleich der Hashliste von drueben (`logs/g4_s2_pull.status`). (a) Manifest-Diff aller neun Laeufe gegen die
   Probe-Chunks: abweichend nur Netz und Spec (Seed 2), Version, Seed, Partienzahl, Ausgabeordner, Chunk (Ausflug 40), Threads
   (16 oder 25 statt 10), `tag` der zwei Nachspiele, `git_commit`. (b) `stack_draw_research` true in allen neun. (c) Vollstaendigkeit
   (`tools/probes/corpus_completeness_check.py`, Artefakte `corpus_completeness_g4_s2_{policy,dice-v2-r1,excursion}.json`; Einheit
   Trajektorien): 11.000 / 2.000 / 7.040, unvollstaendig 0, Inhalts-Dubletten 0, jede Datei 10 Partien; Records 2.254.847 / 406.787 /
   1.221.566. **Standby-Schaden:** 22 abgeschnittene Partien (c11 9, c13 13) sind mit denselben Seeds nachgespielt; die drei
   ersetzten Dateien (`_20261221_1920_g590`, `_2306_g660`, `_2311_g670`) tragen genau diese 22 Indizes und je 10 komplette
   Partien. Determinismus der 45 unversehrten Partien: Angabe des Berichts `data/report_g4_s2.md`, hier nicht nachgeprueft.
   Tor 0 (`corpus_sanity_g4_s2_*.json`, policy / dice / Ausflug, je Seite): eigene Punkte 64,04 / 61,69 / 63,37, Strafleiste
   5,55 / 5,71 / 5,30 Steine, volle Spalten 1,16 / 1,10 / 1,14, volle Reihen 0,193 / 0,163 / 0,192. Volle Reihen liegen in allen drei
   Klassen unter Seed 1 (0,215 / 0,205 / 0,214; Halbbreite policy 0,006), dafuer mehr Ertrag auf Platte k3 (policy 5,59 gegen 5,10);
   Erzeuger ist ein anderes Netz (g3-b31s2), die Ursache ist nicht untersucht.
   **Netz-Audit vor g4-b01 (Skill mosaic-generation-turnover Schritt 8; Definition der Pruefungen `PREREG_entity_search_generations.md`
   Abschnitt "Pruefkanaele"), Stand der Teile:**
   - **(3) Ziele: GRUEN.** `tools/probes/target_audit.py` auf 200 Partien aus `data/window_entity_g4_52k_train.txt`, 38.391 Records,
     Umgebung des g4-Trainingsrezepts: 0 Abweichungen bei Endmarge, Ausgang, Buchung (1.912 Abrechnungen gegen die Engine) und
     Policy-Zielen; alle Klassen der Stichprobe mit `policy_target_valid` wahr (`target_audit_g4.json`).
   - **(1) Eingaenge: GRUEN.** `input_range_survey.py` auf `data/.cache_g4_52k.h5` (9.880.549 Zeilen, Stichprobe 200.000, Breite 1127):
     nur `tile_points_6` (Spezialfelder) ueber 1,5 im Betrag (bis -2,0), Buchung in [-0,12; 0] wie im g1-Audit. 44 Spalten konstant 0, alle
     erklaert oder schon bekannt: 22 wie in den Inventuren von g1 und g2 (Kuppel-Auslage 12, Phantom 7, Phasen 3; Ursache dort als
     vermutlich bauartbedingt vermerkt); 10 Chip-Arten, die der Vorrat nicht enthaelt (`dome::build_bonus_chip_pool`, 5 Paare je zwei
     Bloecke); 10 Mond-Plaetze 2 und 3, weil nach zwei Wahlen der Rest feststeht (`game.rs`, `ChooseMoonTop`); 2 Joker-Felder oben links
     auf Platz 3 und 4 der gezogenen Platten: nur die Platte mit Nummer 1 hat dort einen Joker, die Plaetze sind nach
     Nummer sortiert (`pending_stage.rs`, `write_drawn_plates`). Ebenen-Kanaele 77 und 78 weiter unnormiert (0-6, 0-3), wie im g1-Audit
     festgestellt. Artefakt `input_range_survey_g4.json`.
   - **(5) Wirkungs-Inventur an g4-b01 (2026-12-24): kein toter neuer Eingang.** `tools/probes/input_block_ablation.py`, g4-Val-Satz
     (195.091 Zeilen, 100 Dateien; Wert 191.271 Zeilen), je Abschnitt des Flachvektors im gelernten Pfad auf den Mittelwert gesetzt,
     Einheit Differenz je Zustand gegen das unveraenderte Netz, KI aus 1.000 Datei-Ziehungen; Zahlen s1 / s2.
     Policy (Kreuzentropie, unveraendert 1,0926 / 1,0931): am staerksten Spielerblock +0,389 / +0,402, Mondseite +0,147 / +0,152,
     kleine Manufakturen +0,141 / +0,148. Die neueren Eingaenge werden alle gelesen (KI ohne 0 in beiden Seeds): Sicht-Anbau +0,050 /
     +0,047, Zwischenstufe +0,030 / +0,029, Chip-Gedaechtnis +0,003 / +0,004, Buchung +0,0020 / +0,0017.
     Wert (P-Brier, unveraendert 0,1754 / 0,1759): Spielerblock +0,054 / +0,054, Endwertung +0,014 / +0,013, Kuppelzustand +0,008 /
     +0,009; die Zwischenstufe wirkt auf den Wert nicht. Ohne nennenswerte Wirkung auf Policy UND Wert: erreichbare Spaltenfuellung (6
     Spalten), Phantom-Anteile (12), geordnete eigene Designs (4), alle unter 0,0003. Die Ablation misst, was das fertige
     Netz nutzt; eine Information, die auch in einem anderen Abschnitt oder in den Ebenen steht, erscheint hier als klein. Folge: kein
     Umbau; die drei Abschnitte sind Streichkandidaten beim naechsten Vertragswechsel. Ein Vorher-Nachher gegen g3-b31 fehlt (dessen
     Breite 828 hat die neuen Abschnitte nicht). Artefakte `input_block_ablation_g4-b01s{1,2}.json`.
   - **(6) Ueberschaetzung bei vielen offenen eigenen Kriterien in Runde 3: am g4-Netz nicht mehr da.** Zelle R3 x Ego 10+ (n 4.895
     Zustaende, err_u in U-Einheiten): g3-b31 +0,007 / +0,002, g4-b01 -0,003 / -0,019, alle KI mit 0 (g2-b01 +0,029 / +0,025, dort auf
     dem Tessa-Val-Satz, also nur dem Vorzeichen nach vergleichbar). Die Nachbarzelle Ego 9 (n 5.266) liegt dafuer
     unter 0: -0,035 / -0,047 (KI ohne 0; g3-b31 -0,023 / -0,023, KI mit 0), Ursache nicht untersucht.
   - **Residuen-Vergleich g4-b01 gegen g3-b31** (derselbe Bericht wie (2), 191.271 Zustaende, P(Sieg) minus Ausgang): gesamt -0,002 / -0,002
     (KI mit 0) statt +0,011 / +0,005; je Runde 1 bis 5 s1 +0,007 / -0,008 / +0,006 / +0,002 / -0,015, s2 +0,007 / +0,003 / -0,008 /
     +0,003 / -0,013. Die gemeinsame Ueberschaetzung in Runde 3 und 4 ist weg; neu in beiden Seeds gleich ist eine leichte
     Unterschaetzung des Ziehenden in Runde 5 (KI ohne 0), der einzigen Runde ohne Rundenblock. Auffaellige Gruppen 118 / 114
     statt 169 / 163. Brier 0,1754 / 0,1759 statt 0,1810 / 0,1809, in jeder Runde kleiner. Vorbehalt: der Val-Satz besteht aus Partien von g3-b31,
     dem Erzeuger des g4-Fensters. Artefakte `value_residual_report_g4-b01s{1,2}_cross_g4val.json`, `..._vs_g3-b31s{1,2}_cross_g4val.json`.
   - **(2) Residuen des Wertkopfs der Erzeuger: auffaellig, kein Eingangs- oder Zieldefekt.** `value_residual_report.py` auf dem
     g4-Val-Satz (100 Dateien, 191.271 Zustaende, Breite 828), Einheit P(Sieg) minus Ausgang aus Sicht des Ziehenden, KI je
     Datei-Bootstrap; s1 / s2: gesamt +0,011 / +0,005; Runde 1 -0,007 / +0,006; 2 +0,009 / +0,005; 3 +0,018 / +0,017; 4 +0,020 / +0,017;
     5 +0,013 / -0,026 (alle KI ohne 0). In beiden Seeds gleich ist nur die leichte Ueberschaetzung des Ziehenden in Runde 3 und
     4. Runde 5 hat entgegengesetzte Vorzeichen, ist also eine Eigenheit des einzelnen Netzes, kein gemeinsamer Defekt (HERLEITUNG);
     die Rundenbloecke korrigieren nur Runde 1 bis 4. Auffaellige Gruppen insgesamt 169 / 163, je Gruppe ohne Korrektur fuer
     Mehrfachvergleiche. Folge: kein Umbau vor g4-b01; derselbe Bericht laeuft als Vergleich auf g4-b01.
     Artefakte `value_residual_report_g3-b31s{1,2}_cross_g4val.json`.
   - **(4) Perspektive: GRUEN.** Der Bestandstest deckte nur die Grundbreite mit Formel V1. Neu
     `perspective_invariance::tests::g4_input_blocks_are_invariant_under_player_swap`: alle vier Bloecke der Breite 1127 (loeserfrei
     V2, Zwischenstufe, Chip-Gedaechtnis, Buchung) bitgleich nach Spielertausch auf 2.311 Stellungen, davon 552 mit offenem Teilzug.
   **Fenster gebaut (2026-12-23):** `tools/build_window_entity_g4.py`, 5.200 Dateien (4.000 Erzeuger, 1.200 Altbestand), halbes
   Fenster 2.600 in gleicher Mischung, Val 100 Dateien, enthalten in beiden; `MOSAIC_VAL_POOL` steht im Rezept.
   **Gegenprobe zum Schalter `prior_only_rounds` (2026-12-23):** 300 zufaellige Drafting-Records aus 10 g3-b31s1-policy-Dateien,
   Einheit Anteil Records: Netzfavorit gleich Favorit des Suchziels 0,60 (Gleichverteilung 0,22), Suchfavorit unter den vier
   hoechsten Priors 0,93. Der Schalter spielt also wirklich den Netzfavoriten; ein Abbildungsfehler haette Zufallsniveau.
   **Cache-Inventar nach den Loeschungen (2026-12-20):** `tools/cache_inventory.py --orphans` meldet 0 Waisen (6.200
   Bloecke, 2,43 GB, zu 1.490 Korpusdateien in `data/`).
   **Fensterbauer korrigiert (2026-12-21):** `generator_classes` in `tools/build_window_entity_g4.py` ueberspringt
   jetzt auch die Klassen `bitcheck-*` (vorher nur `probe-*`). Mit ihnen haette der Endbau zwei Klassen ohne Dateien in
   `data/` als unvollstaendig gemeldet, und die Val-Ziehung fuer Seed 1 haette ihre Dateien mit in den Rahmen
   genommen. Geprueft: die Val-Auswahl nach der Korrektur ist gleich der Auswahl mit dem Rezept vor den bitcheck-Klassen
   (`8e0437e4`), 100 Dateien, 6 Erzeugerklassen, 40.000 Partien.
   **Wheel-Wechsel f62b34ef -> Stand `c8dbbd97` (D3-Rueckbau der Test-Review-Sitzung, installiert 2026-12-21):**
   Kontrakt-Hash unveraendert a1741081e1b02a96; laut jener Sitzung hv1_wega-Drift GRUEN, Konservierung seg2 GRUEN,
   Bitgleich-Arena GLEICH nur mit `MOSAIC_ENTITY_NATIVE` 0 (Angaben der Sitzung, hier nicht nachgeprueft). Der native
   Entity-Pfad der Erzeugung (`entity_infer.rs` geaendert) ist damit NICHT gedeckt: **vor dem Erzeugungsstart
   `tools/chains/entity_g4_wheel_bitcheck.ps1` auf diesem Wheel fahren** (Nutzer 2026-12-21: Start "noch nicht").
   **Verteilung (Nutzer 2026-12-21, *"Ja, parallel"*):** Seed 1 auf der Hauptmaschine (`-Seed 1`), Seed 2 parallel
   auf der zweiten Maschine nach `tools/chains/entity_g4_generation_s2_remote.md` (dasselbe Wheel kopiert, dort
   zuerst der Bitgleich-Vergleich gegen die Probe-Chunks). Auf der Hauptmaschine laeuft der Vergleich vor `-Seed 1`
   ebenfalls; vorher muss `data/probe_g4_bitcheck` (Lauf vom 2026-12-20) leer sein, sonst bricht die Kette ab.
   **Bitgleich-Vergleich auf dem Wheel `c8dbbd97`, Hauptmaschine 2026-12-21: GRUEN** (exklusiv, Staffelstab an beide
   Nachbarsitzungen, 719,8 s Wanduhr; nativer Pfad aktiv laut Startzeile). Policy 10.282 von 10.282 Records gleich;
   Ausflug (Einpass) 17.486 von 17.486 Records gleich, diesmal ohne fehlende Trajektorien (mitwachsender Not-Deckel).
   Verschieden war nur `excursion_branch.main_game_id` (Zeitstempel des Laufs); `tools/probes/selfplay_bitcheck.py`
   nimmt dieses Unterfeld jetzt wie `game_id` aus. Artefakte `evaluations/artifacts/g4_wheel_bitcheck_{policy,excursion}.json`,
   die vom 2026-12-20 als `..._wheel_f62b34ef.json`. Die alten 17 Dateien in `data/probe_g4_bitcheck` sind auf
   Nutzerwort geloescht (*"ja leg los"*).
10. **Dosisstufe D26 waehrend der Erzeugung (registriert 2026-12-21 VOR Bau und Lauf; Nutzer: *"Ja, mitlaufen
   lassen"*).** Frage: fehlen dem g4-Training Daten? Anlass ist der Rueckblick in Nr. 8: g3 nahm gepoolt rund 9,5 %
   des Suchvorsprungs auf, rund 0,84-0,86 nats KL bleiben stehen; offen ist, ob Datenmenge, Kapazitaet oder Rezept die
   Grenze ist. Die Stufe trennt nur "Datenmenge" vom Rest.
   - **WIEDER IM PLAN als Zelle g4-b14 (Nutzer 2026-12-23: *"Ja, aufnehmen"*, nach Zurueckstellung am selben Tag; vor dem
     Lauf).** Festgelegt: Bezugsarm ist g4-b01 (par.12, statt der Planform par.5a), Warmstart g3-b31sN, 8 Epochen,
     `lr_t_max` 24 (b01: 4 und 12). "Erste Haelfte" zaehlt nach der Stelle in Erzeugungsreihenfolge, nicht nach dem
     g-Suffix. Gemessen wird am Rumpf (Hauptkopf), ohne Rundenbloecke und Export; am Bezugsarm derselbe Stand. Gebaut:
     Listen `window_entity_g4_26k*.txt` (`tools/build_window_entity_g4.py`), Rezeptklasse b14, Kette
     `tools/chains/entity_g4_train.ps1 -Cell b14`. Laeuft nach der Erzeugung, nicht mehr daneben.
   - **Zuschnitt (halbiert, gleiche Mischung):** je Erzeugerklasse die Dateien der ersten Haelfte (g10 bis g<games/2>,
     derselbe Rahmen wie die Val-Ziehung), je Altbestand-Klasse die erste Haelfte ihrer Dateien in
     `data/window_entity_g4_legacy.txt`; zusammen 20.000 + 6.000 = 26.000 Partien (Einheit wie `--games`: Trajektorien
     in den Ausflugklassen). Ohne die 100 Val-Dateien (1.000 Partien, alle in den ersten Haelften) trainiert D26 auf
     25.000, das volle Fenster auf 51.000 Partien (Verhaeltnis 2,04). Die Abweichung von der Chat-Skizze ("14.000 neue
     plus ganzer Altbestand") ist Absicht: so aendert sich nur die Menge, nicht das Verhaeltnis Erzeuger zu Altbestand.
     Liste und Cache baut ein neuer Schalter des Fensterbauers, sobald die ersten Haelften vollstaendig sind.
   - **Bezugsarm und Rezept:** D26 faehrt das Rezept und das Startgewicht des Bezugsarms der Planform par.5a (der Arm
     ohne Faktor-Stufen) mit denselben 2 Seeds. Ist par.5a beim Halbzeitstand nicht entschieden, wartet D26; ein
     Training auf einem noch offenen Rezept waere kein Dosisvergleich.
   - **Schritte gleich, nicht Epochen gleich** (Lehre aus `PREREG_entity_g2_dose_curve.md` par.7b, Wert-Stufen):
     D26 bekommt die doppelte Epochenzahl des Bezugsarms und das doppelte `lr_t_max`, also dieselbe Zahl an
     Gradientenschritten und dieselbe LR-Kurve je Schritt. Die Epochen-Checkpoints liefern den Vergleich bei gleichen
     Epochen nebenbei.
   - **Messung:** auf dem g4-Val (`data/window_entity_g4_val.txt`) und dem festen g3-Val (`data/window_entity_g3_val.txt`)
     je Arm Policy-Verlust minus Entropie der Ziele (Ueberschuss in nats je Policy-Zustand) und Brier des Werts gegen
     den Ausgang (je Endzustand), am val-besten Checkpoint nach der Auswahlregel des Bezugsarms.
   - **Leseregel (vor dem Lauf):** Rauschmass ist der Abstand der beiden Seeds des Bezugsarms. Liegt das volle Fenster
     auf BEIDEN Val-Saetzen um mehr als dieses Mass vor D26, ist der Kopf datenhungrig (mehr Partien in g5 lohnen); ist
     der Abstand im Rauschen, liegt die Grenze bei Kapazitaet oder Rezept, und mehr Partien helfen nicht; vorn nur auf
     einem Val-Satz heisst Verschiebung, nicht Datenmangel (Regel der zwei Val-Saetze, g2 par.7b Nr. 4). Policy und
     Wert werden getrennt gelesen. Keine Elo-Frage, keine Arena.
   - **Kosten:** keine zusaetzlichen Partien, keine CPU-Last neben der Erzeugung ausser dem Cache-Bau (zaehlt als
     Nebenlast und laeuft, wenn die Bauform der Erzeugung das nach "Messungen laufen EXKLUSIV" zulaesst; sonst nach dem
     Ende der Erzeugung, dann ist D26 nur noch ein Arm neben dem Bezugsarm). Trainingsdauer je Seed: aus
     `docs/measured_runtimes.md` beim Start einzusetzen, nicht geschaetzt. Namen: `g4-bXXsN` beim Start nach
     `docs/generation_naming.md`.

## par.12 Trainingsplan g4: Einzelaeste gegen eine Grundzelle (ENTSCHIEDEN 2026-12-23, registriert VOR Bau und Lauf)

Nutzer 2026-12-23 auf den Vorschlag des Koordinators: *"lambda bleibt drinnen."*, dann praezisiert: *"wobei er eigentlich
nicht in den faktorplan gehört. wir machen einen eigenen sweep. auch mit rundenabhängigem lambda"*. Zum Lernplan: *"hier können wir
gegebenenfalls mit einem lehrer wieder auf das value ziel halten trainieren"*. Ersetzt den faktoriellen Plan T4 (par.5a):
zwei seiner vier Faktoren (T2, T3) sind nicht gebaut, und die Aeste unten brauchen verschiedene Bezuege. Preis: keine
Wechselwirkungen, und ein Kontrast ist erst ab rund 1,2 bis 1,5 Punkten je Partie sichtbar statt ab 0,9 (HERLEITUNG aus
SE 0,6 bis 0,7 bei 80 Bloecken).

**Zellen, je 2 Seeds.** Eine Nummer steht fuer die ganze Kette (Rumpf, Rundenbloecke, Export). Fenster, wenn nicht anders
genannt: `data/window_entity_g4.txt` (52.000 Partien, par.11d), Warmstart aus g3-b31sN, Rezept wie g3-b31 (4 Epochen, lr
5e-5, `lr_t_max` 12, lambda 0,3 in allen Runden, Merkmalsformel 2). **Zusaetzlich gegenueber g3-b31 in ALLEN Zellen:** der
Zwischenstufen-Block im Eingang (`MOSAIC_PENDING_STAGE_FEATURES` 1, Breite 1127, Korrektheits-Korrektur,
`PREREG_entity_input_sight_gaps.md` par.7d). Der Schritt g4-b01 gegen g3-b31 enthaelt also Daten UND diesen Eingang.
**Gebaut 2026-12-23, nicht gelaufen:** Rezept `models/entity_g4_train.recipe.json` (Klassen b01, b02), Kette
`tools/chains/entity_g4_train.ps1` mit `entity_block_stages.ps1` (aus der g3-b31-Kette zurueckgeholt), Val-Eintrag
`tools/set_recipe_val_pool.py`. **Rauchtest der ganzen Stufenfolge (2026-12-23, 32 Dateien Seed 1, 1 Epoche, KEIN Messwert):** Warmstart 828 -> 1127 (299
Nullspalten ab Spalte 826), Bloecke, Export durchgelaufen. Die Paritaets-Sonde brach zuerst ab, weil sie den
Zwischenstufen-Block nicht kannte; ergaenzt in `tools/probes/entity_native_margin_parity.py`. Danach BESTANDEN: groesste
Abweichung nativ gegen PyTorch 7,6e-5 (Policy-Logit, 600 Zustaende), Gegenprobe g3-b31s1 9,2e-5, ebenfalls bestanden.
**Fensterbauer korrigiert:** `tools/build_window_entity_g4.py` zaehlt jetzt in der Reihenfolge
der Erzeugung statt nach dem g-Suffix (ein fortgesetzter Lauf beginnt wieder bei g10) und laesst ueberzaehlige Dateien
draussen (Ausflug Seed 1: 4 Dateien), Test `tools/tests/test_build_window_entity_g4.py`. Der Val-Seed 20261220 bleibt:
ein beliebiger, vor der Ziehung festgelegter Zufallsstart ohne Einfluss auf die Auswertung.

| Zelle | Ast | einziger Unterschied | Bezug in der Arena |
| --- | --- | --- | --- |
| g4-b01 | Grundzelle | keiner | g3-b31 (Erzeuger): klassisches Tor |
| g4-b02 | Lernplan | 8 Epochen, `lr_t_max` 8 | g4-b01 |
| g4-b03 | Lernplan, Lehrerstufe | ENTFAELLT, kein Verfall (Nr. 1, 2026-12-24) | - |
| g4-b04 | Kaltstart, 2 Schichten | kein Warmstart, dazu Linien-Teile (par.12g) | Bezug fuer g4-b05 und g4-b09 |
| g4-b05 | Kaltstart, 4 Schichten | `entity_layers` 4, Linien-Teile wie g4-b04 | g4-b04 |
| g4-b06 | Weg C, W+ | GESTRICHEN 2026-12-25 (par.12j) | g4-b07 |
| g4-b07 | Weg C, W- | GESTRICHEN 2026-12-25 (par.12j) | g4-b06 |
| g4-b08 | Korpus ohne ST, Warmstart | Ersatz-Fenster | g4-b01 |
| g4-b09 | Korpus ohne ST, Kaltstart | Ersatz-Fenster, Linien-Teile wie g4-b04 | g4-b04 |
| g4-b14 | Dosisstufe D26 | halbes Fenster, gleiche Schrittzahl (par.11d Nr. 10) | keine Arena, offline gegen g4-b01 |
| g4-b15 | Ausflug, mit | Zufallszeilen auf Gewicht 0 | g4-b16 |
| g4-b16 | Ausflug, ohne | Ausflugs-Records auf Gewicht 0 | g4-b15 |
| g4-b18 | Weg C umgebaut (par.12e) | Policy-Klasse des Fensters von g4-b08 neu erzeugt | g4-b08 |

Das sind zwoelf feste Zellen (24 Trainings); g4-b03 ist entfallen. g4-b06 und g4-b07 sollten seit dem 2026-12-24 auf dem Fenster von g4-b18 laufen (par.12e) und sind am 2026-12-25 GESTRICHEN (par.12j); es bleiben zehn, dazu g4-b19 (par.12g). Stand 2026-12-25: abgeschlossen b01, b02, b08, b14, b15, b16, b19; b18 laeuft; b04 und b05 sind nicht gestartet, b09 ist entfallen (par.12l).

1. **Lernplan und Lehrerstufe.** Regel wie `PREREG_entity_g3_window.md` par.15.3: je Seed K = Stand mit kleinstem
   Wert-Brier R3 bis R5, P = Epoche mit kleinster `policy_val_loss`; Brier P gegen K gepaart, 1.000 Datei-Ziehungen.
   Verfall in BEIDEN Seeds: g4-b03 laeuft ab K mit festem Lehrer K auf dem Wertziel (mu 0,0). Kein Verfall: g4-b03 entfaellt.
   Seeds uneinig: Nutzer-Entscheid. Stand der Kenntnis: bei g3-b31 liegt das Brier-Minimum in Epoche 3 von 4 (0,17261 /
   0,17290, Epoche 4 0,17286 / 0,17376, `models/manifest_train_g3-b31sN_p_*.json`); auf 52.000 war am Kopf-Ast kein Verfall
   nachweisbar (par.9a-2), auf 26.000 schon. In g2 trugen beide Lehrer-Arme nicht (-0,10 und +0,08 Punkte,
   `PREREG_entity_brier_minimum_teacher.md` par.11). Die 8 Epochen sind eine Verdopplung, kein gemessener Wert.
   **ERGEBNIS Lehrer-Regel 2026-12-24: kein Verfall, g4-b03 ENTFAELLT.** g4-b02, alle 8 Epochenstaende auf dem g4-Val-Satz, Wert-Brier R3
   bis R5 (n 119.012 Zeilen, 100 Dateien): in BEIDEN Seeds ist Epoche 8 zugleich K und P (0,14595 / 0,14570; Epoche 4 0,14646 / 0,14697,
   Epoche 1 0,14882 / 0,14795). `policy_val_loss` faellt bis zur letzten Epoche (1,0785 / 1,0770). Der Lauf hat sein Minimum also
   nicht ueberschritten; ob mehr als 8 Epochen noch etwas bringen, ist damit nicht gemessen. Artefakte `g4_b02_teacher_rule.json`,
   `teacher_decay_g4-b02s{1,2}.json` (Selbstpruefung FAIL nur bei `value_val_loss`, das bekannte Muster aus par.9a-2; Brier und
   `policy_val_loss` gleich dem Manifest).
2. **Tiefe.** g4-b05 gegen g4-b04, beide kalt. Der native Pfad zaehlt die Schichten selbst (`engine/src/entity_infer.rs`
   Zeile 1622/1623), an 4 Schichten UNGEPRUEFT: vor der Arena Paritaets-Fixture. Je Seite Laufzeit berichten. Epochenzahl des
   Kaltstarts und Lernrate sind vor dem Start festzulegen, fuer g4-b04, g4-b05 und g4-b09 gleich.
3. **Lambda (T1)** ist kein Ast dieses Plans, sondern ein eigener Sweep mit und ohne Rundenabhaengigkeit:
   `PREREG_entity_g4_lambda_sweep.md`. Sein Bezug ist seit dem 2026-12-25 g4-b19 (par.12g), vorher g4-b01.
4. **Weg C.** Arme und Maske nach `PREREG_entity_deviation_excursion_benefit.md` par.10.6. Leseregel: Nr. 7.
   **Zeilenmaske (gebaut 2026-12-23, VOR jedem Training der vier Zellen; gilt auch fuer Nr. 6):** `tools/build_row_masks.py`
   schreibt beide Arme je Kontrast, `engine/py/row_mask.py` faltet sie in Policy- und Wertgewicht; Schalter `--row-mask` in
   `train.py`. Beleg "aus heisst bitgleich" (2026-12-23, 28 Dateien, 56.263 Zeilen, 1 Epoche, Seed 1, 69 Tensoren): zwei
   Laeufe vor dem Einbau und einer danach ohne Maske gleiche SHA-256; mit einer Zufallsmaske (8.000 Zeilen) andere Gewichte.
   **Block-Sonde eingehaengt 2026-12-24:** `round_block_probe.py` liest Maske und SHA-256 aus dem Manifest des Rumpfs; weichen Rezept
   und Manifest ab, bricht sie ab. Beleg am Testkorpus (28 Dateien, 56.263 Zeilen): ohne Maske Gewichte bitgleich zum Stand vorher
   (86 Tensoren), mit der Zufallsmaske 39.230 statt 45.718 Blockzeilen.
   **Masken gebaut 2026-12-24** (`data/row_masks_g4_52k`, 9.880.549 Trainingszeilen, 5.100 Dateien, Einheit Zeilen auf Gewicht 0, in beiden
   Armen eines Kontrasts gleich viele): Weg C 691.559 (7,0 Prozent; mit Policy-Gewicht 643.638, mit Wertgewicht 650.273), Ausflug 1.306.269
   (13,2 Prozent; 937.290 / 1.306.269).
   Praezisierung der Spezifikation: der Kontroll-Arm wird nicht nur je Runde, sondern je Runde x Policy-Zeile x
   Wertzeile gezogen (Seed 20261223, beide Trainings-Seeds dieselbe Maske). Grund: bei Ziehung nur je Runde verloren die Arme
   im Probelauf 5.340 gegen 4.444 Policy-Zeilen (42 Dateien, 81.681 Zeilen), der Kontrast haette also auch die Datenmenge
   gemessen; geschichtet sind beide gleich. Zeilen vor dem Abzweig und Zeilen ohne Entscheid zwischen dem 20. und 21. Entscheid:
   Regel wie `assign_groups` (letztere gehoeren ins Fenster). Die Rundenbloecke (A1, Stufe 1 und 2) lesen den Cache selbst und
   muessen dieselbe Maske bekommen, sonst traefe sie nur den Rumpf.
5. **Korpus ohne ST.** Form S (ohne ST, mit S; Nutzer 2026-12-23), gleiche Rechenzeit, gleiche Epochenzahl, Regeln in
   `PREREG_entity_generation_cost.md` par.14. In g4-b08 und g4-b09 ist die Klassen-Dreiheit des Erzeuger-Seeds 1 gemeinsam
   ersetzt; welche Klasse traegt, trennt das nicht. Verdikt vor der g5-Erzeugung.

6. **Ausflug (Nutzer 2026-12-23: *"Ja, aufnehmen"*, vorher zurueckgestellt).** Form Zeilenmaske nach
   `PREREG_entity_deviation_excursion_benefit.md` par.10.6, Abschnitt "Ausflug-Kontrast": in g4-b16 stehen die
   Ausflugs-Records (`excursion_branch`) auf Gewicht 0 (Policy und Wert), in g4-b15 dieselbe Zahl Zeilen je Runde
   ausserhalb; die Hauptpartien der Klasse bleiben in beiden Armen. Derselbe Maskenbauer wie Nr. 4, zweite Maske;
   er zaehlt den Anteil am g4-Fenster nach. Leseregel: Nr. 7. Verdikt vor dem Rezept der g5-Erzeugung.

7. **Massstab fuer Weg C und Ausflug (Nutzer 2026-12-23: *"dann ist die frage nach nutzen (=trainingseffekt, vielfalt,
   diskrepanz) nach rechenzeit wenn die klasse nicht schadet"*).** Der Grundsatz ersetzt den Vorschlag "kein Nachweis =
   Klasse faellt" aus `PREREG_entity_deviation_excursion_benefit.md` par.10.6. Die Ausformung unten ist vom Nutzer
   BESTAETIGT (2026-12-23: *"Ja, passt so"*), vor Bau und Lauf:
   - **Schritt 1, Schaden:** Arena mit gegen ohne, gepoolt 80 Bloecke. z <= -2: die Klasse faellt. z >= 2: sie bleibt.
   - **Schritt 2, dazwischen:** Nutzen je Rechenstunde gegen gewoehnliche Partien derselben Suchform, in drei Groessen:
     Trainingseffekt (Policy-Ueberschuss in nats und Wert-Brier auf g4-Val und g3-Val, mit gegen ohne), Vielfalt
     (Fremdheitsaufschlag, ebd. par.10.8), Diskrepanz (KL Suche gegen Prior je Record der Klasse,
     `tools/probes/net_search_divergence.py`). Kosten: Sekunden je Trainingszeile aus den `laufzeit`-Bloecken der
     Erzeugung. Die Klasse bleibt, wenn mindestens eine Groesse je Rechenstunde signifikant besser und keine signifikant
     schlechter ist; sonst geht ihre Rechenzeit in gewoehnliche Partien.
   - **Falle bei den Kosten:** der Ausflug laeuft im Einpass, die Klasse policy mit S. Ihre Sekunden je Partie sind darum
     nicht direkt vergleichbar; der Unterschied der Suchform gehoert herausgerechnet, nicht der Klasse gutgeschrieben.
   - Grenze: "kein Schaden nachgewiesen" ist bei einer Aufloesung von rund 1,2 bis 1,5 Punkten kein Beleg fuer "schadet
     nicht".

**Leseregel der Arenen** (alle Aeste ausser Nr. 4 und 6): gepaart, je Seed 200 Paare @400, Blockgroesse 5, gepoolt 80 Bloecke,
Margin je Partie. z >= 2 traegt, z <= -2 verliert, dazwischen "kein Unterschied nachgewiesen"; **knapp, also 2 <= |z| < 3:
Ergebnis "knapp", dritter Seed nur nach Rueckfrage mit Nutzen gegen Rechenzeit** (Nutzer 2026-12-23, `PREREG_arena_seed_variance.md` par.6). Beide Seiten spielen dieselbe
Spec, Suchform S ohne ST (`PREREG_entity_generation_cost.md` par.2c). Dazu die sechs Standard-Kennzahlen je Seite.

**Reihenfolge:** Netz-Audit, dann g4-b01, g4-b02 und g4-b14 (kein Bau noetig), dann g4-b04 und g4-b05, dann Weg C und Ausflug nach dem
Bau der Masken, zuletzt g4-b08 und g4-b09, sobald der Vergleichskorpus liegt.

### par.12a ERGEBNIS g4-b01 gegen g3-b31 (2026-12-23): die Grundzelle traegt, z +18,6

Gelesen aus `per_pair_scores` von `evaluations/artifacts/g4_b01_t12{0,1}_p2_g4-b01s{1,2}_vs_g3-b31s{1,2}_s2026147{6,7}_fixed200.json`.
Grundmenge je Seed 200 Paare = 400 Partien = 40 Bloecke, Einheit Punkte je Partie, g4-b01 minus g3-b31. Beide Seiten dieselbe
Spec (Form S ohne ST, Feld fuer Feld gleich), @400.

| | Margin | SE (Block) | z | Siege g4 : g3 |
| --- | --- | --- | --- | --- |
| Seed 1 (t120) | +11,34 | 0,83 | +13,6 | 302 : 98 |
| Seed 2 (t121) | +12,89 | 1,00 | +12,9 | 294 : 106 |
| **gepoolt (80 Bloecke)** | **+12,11** | 0,65 | **+18,6** | 596 : 204 (74,5 %) |

Nach der Leseregel oben: traegt; kein dritter Seed noetig (z weit ueber 3). **Was der Schritt NICHT trennt:** g4-b01
enthaelt neue Daten UND den Zwischenstufen-Block im Eingang; dazu spielen beide Seiten im selben Weltmodell, eine
Aussage gegen Tessa ist das nicht.

**Sechs Kennzahlen** (Mittel beider Seeds, 400 Bretter je Seite und Seed; g4-b01 / g3-b31; z auf Block-Ebene, wo genannt):
1. Reihen: volle Zeilen 0,28 / 0,12, Zeilenfuellung 19,33 / 18,10, lange Reihen vollendet 3,04 / 3,00; im Drafting
   vollgemachte Musterreihen +0,43 (z +5,7).
2. Spalten: volle 1,42 / 1,13 (+0,29, z +9,2), maximale Hoehe 5,89 / 5,76, >= 4 2,45 / 2,30, >= 3 3,48 / 3,24.
3. Strafleiste: 8,92 / 9,12 Strafpunkte, kein Unterschied nachgewiesen (z -0,6). Rundenstrafe in R1 kleiner (-0,59).
4. Wertungsplatten zusammen +2,79. Je Kriterium, nur Partien mit diesem Kriterium: Vertikale +2,98, Mehrfarbige +1,12,
   Spezialfelder +1,10, Eckplatten +1,03, Horizontale +0,61, Aeussere +0,47, Diagonale +0,26, Farbenreiche +0,02.
5. Eigene Punkte: 73,12 / 61,00.
6. Margin: Tabelle.

**Woher:** Legepunkte +7,49 (z +15,0), Platten +2,79, Kuppel-Boni +1,83 (z +14,3), Strafen +0,07 (unaufgeloest). Rundensaldo
ohne Endwertung R1 bis R5: +1,01 / +1,41 / +1,40 / +3,54 / +1,96; der Schwerpunkt liegt in Runde 4.

**Laufzeit, GEBREMST:** t120 4.180,8 s, t121 4.043,6 s (14 Threads; daneben Training auf der GPU, bei t120 auch Tests). Ketten-
Laufzeit von g4-b01 Seed 2 (A1, Stufe 1, Stufe 2, Export, Paritaet): 6.153 s; das Feld `gebremst` false in
`g4_b01_chain_laufzeit.json` ist falsch, t120 lief daneben. Paritaet Seed 2 BESTANDEN (groesste Abweichung 1,7e-4, 600
Zustaende).

### par.12b ERGEBNIS g4-b02 gegen g4-b01 (2026-12-24): 8 statt 4 Epochen, kein Unterschied nachgewiesen, z +1,3

Gelesen aus `per_pair_scores` von `evaluations/artifacts/g4_b02_t12{2,3}_p2_g4-b02s{1,2}_vs_g4-b01s{1,2}_s2026147{8,9}_fixed200.json`.
Grundmenge je Seed 200 Paare = 400 Partien = 40 Bloecke, Einheit Punkte je Partie, g4-b02 minus g4-b01. Beide Seiten dieselbe Spec
(Form S ohne ST), @400.

| | Margin | SE (Block) | z | Siege b02 : b01 |
| --- | --- | --- | --- | --- |
| Seed 1 (t122) | +1,22 | 0,87 | +1,4 | 213 : 187 |
| Seed 2 (t123) | +0,57 | 1,02 | +0,6 | 212 : 188 |
| **gepoolt (80 Bloecke)** | **+0,89** | 0,67 | **+1,3** | 425 : 375 (53,1 %) |

Nach der Leseregel: kein Unterschied nachgewiesen. Das ist kein Beleg fuer Gleichheit: das 95-Prozent-Intervall reicht von rund -0,4 bis
+2,2 Punkten. **Folge:** die uebrigen Zellen bleiben beim Lernplan der Grundzelle (4 Epochen); doppelte Rumpfzeit fuer hoechstens rund zwei
Punkte. Offline war Epoche 8 in beiden Seeds der beste Stand (Nr. 1 oben), der Vorsprung im Brier (R3 bis R5 0,0005 bis 0,0013 gegen Epoche 4
DESSELBEN Laufs) uebersetzt sich nicht in einen nachweisbaren Punktevorsprung.

**Sechs Kennzahlen** (Mittel beider Seeds, 400 Bretter je Seite und Seed; g4-b02 / g4-b01; z wo gerechnet):
1. Reihen: volle Zeilen 0,26 / 0,24, Zeilenfuellung 18,81 / 18,88, lange Reihen vollendet 2,98 / 2,98.
2. Spalten: volle 1,29 / 1,28, maximale Hoehe 5,83 / 5,83, >= 4 2,36 / 2,35, >= 3 3,40 / 3,43.
3. Strafleiste: 8,52 / 8,97 Strafpunkte (-0,45, z -1,6).
4. Wertungsplatten zusammen +0,29 (z +1,1); je Kriterium alle |z| <= 1,5: Mehrfarbige +0,53, Spezialfelder +0,18, Farbenreiche +0,13,
   Eckplatten +0,12, Aeussere +0,03, Diagonale -0,04, Vertikale -0,05, Horizontale -0,13.
5. Eigene Punkte: 70,38 / 69,49.
6. Margin: Tabelle. Rundensaldo ohne Endwertung R1 bis R5: +0,20 / +0,34 / -0,16 / +0,09 / +0,14.

**Laufzeit, GEBREMST:** t122 4.120 s, t123 4.717 s (14 Threads, Training und Auswertungen daneben). Paritaet beider Seeds BESTANDEN (groesste
Abweichung 2,0e-4). Training der Zelle: Kettenstueck ab dem fortgesetzten Rumpf Seed 1 bis Ende Seed 2 29.742 s, neben Arenen (das Feld `gebremst` false in `g4_b02_chain_laufzeit.json` ist falsch).

### par.12c Befund: g4-b01 eroeffnet punktarm (Befund der Claude-Partien, 2026-12-24)

Quelle `PREREG_claude_play_interface.md` par.15, letzter Abschnitt; tragende Zahlen gegen `evaluations/artifacts/claude_play/early_deficit.json`
gehalten. Nachtraeglich festgelegt, nicht vorregistriert. Grundmenge 1.600 Bretter von g4-b01 (t120 bis t123), 10 Bretter von Claude auf 5 Seeds,
Einheit Punkte je Brett.
- Stand nach Runde 3: g4-b01 22,2 (gegen g3-b31) / 20,8 (gegen g4-b02), Claude 34,9; Abstand 13,4 (SE 2,4). In Runde 1 legt Claude 3,5 Steine,
  g4-b01 2,3 / 2,2.
- Endmarge je Stein mehr als der Gegner in Runde 1: +4,1 (SE 0,7) / +5,9 (SE 0,7); je Punkt Vorsprung nach Runde 3 +0,86 / +0,82. Ein Teil wird
  also aufgeholt: der Zuwachs in R4 und R5 haengt mit -0,11 (SE 0,04) / -0,17 (SE 0,04) am Abstand nach Runde 3.

**Was das nicht zeigt:** Zusammenhaenge, keine Eingriffe. Dass ein frueher Vorsprung am Ende noch da ist, waere auch ohne Eroeffnungsfehler zu
erwarten; eine gute Auslage erzeugt mehr Steine UND mehr Marge. Der Vergleich mit Claude haengt an 5 Seeds, die Netzseite spielte dort mit ST,
in der Arena ohne. Dass beide Seiten einer Arena den Rueckstand teilen koennen, ist dagegen der Grund, ihn ernst zu nehmen (CLAUDE.md
"Symmetrische Defekte sieht keine Arena").

**Bilanz dagegen (nur Statuskoepfe gelesen):** `PREREG_shaping_scale_per_round.md` (Platten-Injektion wirkungslos),
`PREREG_stack_draw_reservation_rule.md` (Stopp-Regel ohne Staerkeunterschied), `PREREG_corpus_behaviour_audit.md` Arm B (auf 0 fallen in Runde 1).
Arm B ist inzwischen abgeglichen (`PREREG_claude_play_interface.md` par.15, letzter Unterabschnitt; `zero_fall_r1.json`, 166 fixed200-Arenen,
132.800 Bretter, 1.268 Stuerze): Siegquote nach Sturz -0,082 (SE 0,013), Endmarge -4,1 Punkte (SE 0,5). Der Wert liegt im Intervall des Audits
(-0,103 bis +0,034), das Audit war zu klein; kein Widerspruch. Stuerze sind mit 1,0 Prozent der Bretter zu selten, um den Rueckstand zu
erklaeren. Je bezahltem Stapelzug in Runde 1 fehlen am Ende 0,66 Punkte (SE 0,05), ein Teil des Preises kommt also zurueck.

**Pruefung nach g4 vorgezogen (Nutzer 2026-12-24: *"warum erst g5?"*, *"Ja, jetzt"*):** `PREREG_entity_round1_search_depth.md`, 16-fache Suche in
Runde 1 gegen die normale. Kein Handwert als Belohnung fuer kurze Reihen.

**Ergebnis 2026-12-24** (dort par.7): die tiefe Suche macht in Runde 1 mehr Reihen fertig (+0,48, z +16,6) und gewinnt +3,78 Punkte je Partie
(z +6,1, 80 Bloecke), gut ein Viertel davon in Runde 1, die Haelfte in Runde 2 und 3. Die punktarme Eroeffnung ist also zum Teil ein Suchfehler. Ein
Trainings-Arm mit tieferen Zielen in Runde 1 ist damit zulaessig, aber teuer (HERLEITUNG dort: rund 30 Stunden fuer 5.000 Partien bei 16-facher
Tiefe); Nutzer-Entscheid.

### par.12d Standort gegen die eingefrorene Tessa (registriert 2026-12-24 VOR dem Lauf, zweite Maschine)

**Frage:** haelt der Schritt g3-b31 -> g4-b01 (+12,11 im direkten Vergleich, par.12a) auch gegen einen fremden Gegner? Fehler, die beide
Entity-Netze teilen, sieht der direkte Vergleich nicht. Nebennutzen: g4-b01 und `g3-b31sN_S` bekommen ueber `v35-b16_frozen` eine Verbindung zur
Leiter; bisher haben beide keine Kante zum Anker. Der Lagebericht zum Ziel Elo 2000 braucht die Zahl.

**Aufbau** wie t106/t107 (`PREREG_entity_net_tiling.md` par.4i-h-11): Referee gegen `models/frozen_champions/v35-b16` mit eigenem Wheel, je Lauf 200
Seeds in beiden Sitzordnungen = 400 Partien @400, Block 5 Seeds. Alle vier Netze spielen dieselbe Spec (Form S ohne ST). t132 g4-b01s1 und t134
g3-b31s1 auf Seeds 20264401-20264600, t133 g4-b01s2 und t135 g3-b31s2 auf 20264601-20264800, die Differenz ist also je Seed gepaart.
Kette `tools/chains/entity_g4_frozen_tessa.ps1`, Anweisung `tools/chains/entity_g4_frozen_tessa_remote.md`.

**Leseregel** (Einheit Punkte je Partie, 80 Bloecke): D = (g4-b01 minus Tessa) minus (g3-b31 minus Tessa), gepaart je Block.
- z(D) >= 2: der Generationsschritt haelt gegen einen fremden Gegner; berichtet wird auch das Verhaeltnis D / 12,11 ohne eigene Schwelle.
- z(D) <= -2: g4-b01 ist gegen Tessa schwaecher als sein Vorgaenger; Befund an den Nutzer, bevor weitere Zellen auf b01 aufsetzen.
- dazwischen: kein Zuwachs gegen Tessa nachgewiesen.
**Korrektur 2026-12-26:** "in beiden Sitzordnungen" heisst hier nur Brettwechsel. In allen 1.600 Partien von t132-t135 beginnt das Netz, nie
Tessa (`first_player` gleich `board_a`, gezaehlt; Ursache und Groesse par.12n). D ist gepaart und beiderseits gleich betroffen; die absoluten
Margins und die Leiterwerte gegen `v35-b16_frozen` sind zugunsten des Netzes verschoben.

Die Hoehe ist mit g3-b30 (t106/t107, dort +16,85 fuer Seed 2) nicht direkt vergleichbar, dessen Spec war eine andere. Dazu die sechs
Standard-Kennzahlen je Seite und die Elo-Kanten. Rauchtest auf der Hauptmaschine: 2 Partien, Golden 10/10, externe Startsetzung an.

**ERGEBNIS (2026-12-24, zweite Maschine, 12:04 bis 18:09; Hashes der vier Artefakte gleich, Golden 10/10, Handshake Cross-Aera wie erwartet).**
Einheit Punkte je Partie, Margin Netz minus Tessa, je 400 Partien, 40 Bloecke zu 5 Seeds:

| Lauf | Netz | Siege | Punkte Netz / Tessa | Margin | SE | z |
| --- | --- | --- | --- | --- | --- | --- |
| t132 | g4-b01s1 | 366:34 | 67,3 / 44,8 | +22,46 | 1,19 | 18,9 |
| t133 | g4-b01s2 | 355:45 | 68,7 / 46,8 | +21,87 | 1,24 | 17,6 |
| t134 | g3-b31s1 | 327:73 | 62,9 / 47,0 | +15,88 | 1,30 | 12,2 |
| t135 | g3-b31s2 | 347:53 | 67,0 / 47,3 | +19,71 | 1,10 | 17,8 |

**D = +4,37 (SE 1,09, z +4,0, 80 Bloecke): der Generationsschritt haelt gegen einen fremden Gegner.** Je Seed +6,58 (z +4,6) und +2,16
(z +1,4); Seed 2 traegt fuer sich allein nicht. Verhaeltnis D / 12,11 = 0,36: gegen Tessa kommt gut ein Drittel des direkten Abstands an. Ein
Teil davon ist Saettigung (g3-b31 gewinnt schon 84 Prozent), der Anteil ist nicht gemessen.

**Leiter (Bradley-Terry-Fit des Registers, `v35-b16_frozen` 1662):** g4-b01 s1 2098, s2 2090, **Mittel 2094 [2024; 2174]**; g3-b31 (Form S) 1911 /
1942, Mittel 1926 [1857; 2000]; g4-b02 2120 / 2110, Mittel 2115 [2039; 2198], gegen g4-b01 kein nachgewiesener Unterschied (par.12b). Intervalle 95
Prozent, 443 Bootstrap-Ziehungen mit Block-Einheiten. **Die Marke 2000 ist damit fuer g4-b01 ueberschritten.** Grenze: g4 haengt nur ueber Tessa
an der Leiter; Anker-Kante und Kante gegen den Vorgaenger-Champion stehen aus und gehoeren zur Promotion.

**Kennzahlen je Brett** (Mittel der Seeds, g4-b01 / g3-b31, in Klammern Tessa in denselben Partien): volle Spalten 1,38 / 1,31 (0,73 / 0,74); Spalten
>= 3 3,48 / 3,46, >= 4 2,47 / 2,42; vollgemachte Musterreihen 17,67 / 17,47 (15,82 / 15,99); Strafpunkte -15,12 / -14,98 (-13,70 / -13,75); Plattenpunkte
gesamt 10,85 / 9,96 (5,39 / 5,96), davon Vertikale 11,38 / 10,36, Mehrfarbige 4,63 / 4,01, Aeussere 10,84 / 10,63, Ecken 10,07 / 9,80,
Horizontale 0,87 / 0,73, Diagonale 0,58 / 0,61, Farbenreiche 0,26 / 0,32, Spezialfelder -9,34 / -9,57; Punkte 67,98 / 64,96; Margin +22,16 / +17,79.
Volle Zeilen liefert `referee_arena_summary.py` nicht. Artefakte `evaluations/artifacts/g4_frozen_tessa_t13*` samt `_summary.json`, Bericht
`report_g4_frozen_tessa.md` daneben.

### par.12e Umgebauter Weg C: eigene Policy-Klasse und Zellen (registriert 2026-12-24 VOR Bau und Lauf)

**Entscheid (Nutzer 2026-12-24):** geprueft wird der UMGEBAUTE Weg C (*"wir wollten ja den umgebauten weg c überprüfen"*), auf einer eigenen
Neuerzeugung (*"die nehmen wir, weil dann haben wir mehr material für die dosistests"*), ohne ST auf der zweiten Maschine (*"Ja, so
erzeugen"*). Bauform und Abnahme: `PREREG_deviation_diversity_rebuild.md` par.4 bis 6 und par.8; besteht der Umbau die Abnahme nicht, wird nicht erzeugt.

**Korpus:** wie Klasse `compare-s1-policy` in `models/entity_g4_compare_generation.recipe.json` (Erzeuger g3-b31s1, Form S ohne ST, 14.400
Partien, Basis-Seed 20400000, gleicher Chunk), einziger Unterschied der Knopf des Umbaus. Eigener Ordner, eigene Version. Kosten HERLEITUNG aus
2,99 s je Partie (Lauf 3 des Vergleichskorpus, 3.000 Partien, 16 Threads): rund 12 h. **Eingebaute Pruefung:** gleiche Seeds heisst, eine
Partie ohne neu gezogene Stelle muss der Partie des Vergleichskorpus Zug fuer Zug gleichen; tut sie das nicht, hat sich mehr geaendert als der Knopf.

**Zellen:**
- **g4-b18 gegen g4-b08:** gleiches Fenster ohne ST, nur die Policy-Klasse des Erzeuger-Seeds 1 ist neu. Frage: ist der umgebaute Weg C besser
  als der alte? Leseregel der Arenen wie oben (80 Bloecke, z >= 2 / z <= -2).
- **g4-b06 gegen g4-b07 (GESTRICHEN 2026-12-25, par.12j):** Zeilenmaske wie Nr. 4, aber auf dem Fenster von g4-b18 neu gebaut. Frage: nuetzt der umgebaute Weg C ueberhaupt?
  Leseregel Nr. 7. Das Fenster ohne ST traegt nur EINEN Erzeuger-Seed in dieser Form; der andere bleibt in g4-Form mit altem Weg C und muss
  in beiden Armen gleich behandelt werden, das legt der Maskenbau VOR dem Training fest.
- Die Masken `wegc_with` und `wegc_without` aus Nr. 4 gehoeren zum alten Weg C und werden nicht verwendet. Die Ausflug-Masken bleiben gueltig.

**Grenzen:** die Wuerfel-Klasse weicht ebenfalls ab und behaelt den alten Weg C. g4-b18 misst den Umbau im Rahmen ohne ST; traegt der Korpus ohne
ST in g4-b08 nicht, bleibt der Vergleich alt gegen neu gueltig, die Uebertragung auf eine Erzeugung mit ST ist dann aber ungemessen.
**Dosis:** die 14.400 Partien stehen danach auch fuer Dosisstufen bereit; Form und Zelle dafuer sind nicht festgelegt.

**AENDERUNG 2026-12-24, VOR der Erzeugung (Nutzer: *"Ja, neue Seeds"*):** Basis-Seed **20420000** statt 20400000; der Satz "gleiche Seeds" und die
eingebaute Pruefung oben entfallen. Grund: die Abnahme (`PREREG_deviation_diversity_rebuild.md` par.9) zeigt, dass der Umbau nur 58 von 200
Partien aendert (29 Prozent), der Rest bleibt Record fuer Record gleich. Mit gleichen Seeds waeren rund 10.200 der 14.400 Partien Kopien des
Vergleichskorpus, als Dosis-Material wertlos (HERLEITUNG aus der Quote der Abnahme). Die Pruefung selbst hat die Abnahme schon erbracht: 200 Partien mit
Knopf aus gleich dem Vergleichskorpus, 142 Partien mit Auswahl unveraendert.
- **Folge fuer g4-b18 gegen g4-b08:** die Policy-Klasse des Erzeuger-Seeds 1 besteht dann aus ANDEREN Partien; der Unterschied traegt neben dem
  Umbau auch die Korpus-Ziehung. Der Umbau selbst betrifft rund 4.200 Partien, etwa 8 Prozent eines Fensters von 52.000 (HERLEITUNG); ein Verdikt
  "kein Unterschied" ist darum KEIN Beleg, dass der Umbau nichts taugt.

**KORPUS ABGENOMMEN 2026-12-25.** 1.440 Dateien, 14.400 Partien, alle komplett, 2.949.935 Records; alle Pruefsummen nach dem
Kopieren gleich. Erzeugt auf der zweiten Maschine, 44.748 s, 16 Threads, 3,11 s je Partie. Grundmenge der Zaehlung: alle Partien
des neuen Korpus gegen jede vierte Datei (3.600 Partien) der Klasse policy des Vergleichskorpus; Einheit Weg-C-Stellen:

| Korpus | Weg-C-Stellen | davon weniger als 3 Optionen | Partien mit neu gezogener Stelle |
| --- | --- | --- | --- |
| neu (`MOSAIC_DEVIATE_MIN_LEGAL` 3) | 14.032 | 0 | 3.497 (24,3 Prozent der Partien) |
| alt | 3.561 | 880 (24,7 Prozent) | 0 |

Die Neuziehung trifft also so viele Partien, wie vorher eine Zweierwahl hatten; die Hochrechnung oben (29 Prozent, rund 4.200 Partien)
war etwas zu hoch.
**Zuschnitt g4-b18:** Fenster `data/window_entity_g4_redraw.txt` = Fenster von g4-b08, darin 1.440 Dateien der Klasse policy durch die
1.440 neuen ersetzt, sonst Datei fuer Datei gleich; Rezept, `val_frac` und Val-Satz wie g4-b08 (par.12h). Arena gegen g4-b08, Tags
t136 (s1, Arena-Seed 20261486) und t137 (s2, 20261487).

**Nicht im Plan:** T2 (Wertziele der Kindstellungen) nicht gebaut, Machbarkeit offen, Kandidat fuer spaeter. T3
(TD-Bootstrap) war hier nur aus der folgenden Ueberlegung gestrichen, inzwischen gemessen und nicht uebernommen (par.12v): die Rundenbloecke lernen in Form `d` bereits die eigene Runde gefaltet mit der Lehrer-Verteilung am
Start der Folgerunde (`PREREG_entity_round_result_heads.md` par.11), und die Suche liest in R1 bis R4 diese Bloecke; T3 traefe
nur den Hauptkopf und den Rumpf. Wuerfel-Kontrast: zurueckgestellt.

### par.12f ERGEBNIS Dosisstufe g4-b14 (2026-12-24): halbes Fenster schlechter, Policy und Wert sind datenhungrig

Regel par.11d Nr. 10, beide Seeds, je Netz der Stand mit kleinster `policy_val_loss` (g4-b01 und g4-b14 je Epoche 4). Grundmenge: g4-Val 195.091
Zustaende (146.803 mit Policy-Gewicht), g3-Val 197.992 (150.276), je 100 Dateien; weder g3-Val noch g4-Val liegt in einem der beiden
Trainingsfenster (gezaehlt, Schnitt 0). Einheit: nats je Policy-Zustand, Wert-Brier je Zustand; Intervalle 95 Prozent, 1.000 Datei-Ziehungen.

| Val-Satz | Groesse | b01 s1 / s2 | Rauschmass (Abstand der b01-Seeds) | b14 s1 / s2 | b14 minus b01, s1 | b14 minus b01, s2 |
| --- | --- | --- | --- | --- | --- | --- |
| g4 | Policy-Verlust | 1,0920 / 1,0925 | 0,0004 | 1,1173 / 1,1159 | +0,0252 [0,0237; 0,0268] | +0,0235 [0,0219; 0,0253] |
| g3 | Policy-Verlust | 1,2236 / 1,2219 | 0,0018 | 1,2401 / 1,2413 | +0,0165 [0,0147; 0,0180] | +0,0194 [0,0178; 0,0211] |
| g4 | Wert-Brier | 0,1768 / 0,1775 | 0,0007 | 0,1803 / 0,1802 | +0,0035 [0,0018; 0,0051] | +0,0027 [0,0012; 0,0043] |
| g3 | Wert-Brier | 0,1718 / 0,1711 | 0,0007 | 0,1751 / 0,1745 | +0,0033 [0,0015; 0,0051] | +0,0034 [0,0019; 0,0051] |

**Lesart nach Regel:** das volle Fenster liegt auf BEIDEN Val-Saetzen, in beiden Seeds und bei beiden Groessen um mehr als das Rauschmass
vorn: Policy- und Wertkopf sind datenhungrig, mehr Partien in g5 lohnen. Die Entropie der Ziele ist je Val-Satz fuer beide Netze dieselbe; die
Differenz des Policy-Verlusts ist darum zugleich die des Ueberschusses, die Hoehe des Ueberschusses ist hier nicht berechnet.
- **Bei gleicher Schrittzahl wird das halbe Fenster ueberlernt:** in g4-b14 steigt der Wert-Brier auf g4-Val bis Epoche 8 auf 0,1827 / 0,1841,
  das Minimum liegt in Epoche 1 / 2; in g4-b01 faellt die Policy bis zur letzten Epoche. Gegen Epoche 8 waere der Abstand also groesser (Policy
  +0,031 / +0,032), die Tabelle nimmt den fuer b14 guenstigeren Stand.
- **Bei gleicher Epochenzahl** (b14 nach 4 von 8 Epochen) sind es halb so viele Schritte wie b01 nach 4: die Tabelle vergleicht damit nicht die
  Endpunkte gleicher Schrittzahl, sondern je Netz den gewaehlten Stand, wie registriert.

- **Je Runde (Bericht, Wert-Brier b14 minus b01, g4 s1/s2, g3 s1/s2):** R1 +0,0006 / +0,0019 / +0,0011 / +0,0015, R5 +0,0081 / +0,0063 /
  +0,0049 / +0,0041. Der Nutzen der Daten ist in R1 klein und waechst zu den spaeten Runden.

**Was das nicht zeigt:** keine Staerke (keine Arena, vorab so festgelegt), und keine Form der Kurve: zwei Punkte sagen nicht, wie viel eine
weitere Verdopplung ueber 51.000 Trainingspartien hinaus noch bringt. Artefakte `dose_step_g4-b14s{1,2}_{g4,g3}val.json`,
`g4_b14_epoch_choice.json`. Die Selbstpruefung auf g4-Val ist FAIL nur bei `value_val_loss` (bekanntes Muster, par.9a-2), Brier und
`policy_val_loss` gleich dem Manifest; auf g3-Val ist sie
FAIL, weil das Manifest die Werte des g4-Val traegt.

### par.12g ERGEBNIS g4-b19 gegen g4-b01 (2026-12-25): Linien-Teile tragen, knapp, z +2,74

+1,67 Punkte je Partie (SE 0,61, 80 Bloecke, 800 Partien, beide Seeds positiv: +2,22 und +1,12), 430 : 370 Siege.
Herleitung, Kennzahlen und Grenzen: `PREREG_entity_line_parts_value_head.md` par.10. "Knapp" nach der Stufung aus par.12.
**Kein dritter Seed (Nutzer 2026-12-25: *"nein reicht so"*):** es bleibt bei zwei Seeds und der Stufe "knapp".

**ENTSCHIEDEN (Nutzer 2026-12-25: *"ja, linien-teile ins grundrezept übernehmen"*, praezisiert: *"nicht erst ab der nächsten generation.
ab dieser generation wo es bereits sinn macht"*):** die Linien-Teile samt Rundenzielen je Linie (`--line-parts`, Bauform wie g4-b19)
gehoeren ins Grundrezept, in g4 ueberall dort, wo der Kontrast sauber bleibt, ab g5 in jede Trainingszelle. **Grundzelle fuer neue
g4-Zellen ist damit g4-b19.** Aufteilung (Koordination, keine der umgestellten Zellen ist gestartet):

| Zellen | Linien-Teile | Grund |
| --- | --- | --- |
| g4-b04, g4-b05, g4-b09 (Kaltstart) | JA, alle drei | sie werden nur untereinander verglichen; Zieldateien fuer das g4-Fenster liegen (`data/line_parts_g4_52k`), fuer das Fenster von b09 fehlen sie |
| g4-b10 bis g4-b13 (Lambda) | JA, Bezug g4-b19 statt g4-b01 | g4-b19 ist trainiert, kein zusaetzliches Training (`PREREG_entity_g4_lambda_sweep.md` par.5); gelaufen 2026-12-27, kein Punkt traegt, dort par.8 |
| Such-Arenen Plan S4 | auf dem Netz g4-b19 | staerkeres Netz, gleicher Preis |
| g4-b08 gegen g4-b01 | nein | Seed 1 ist trainiert, Seed 2 laeuft, Bezug ohne Teile |
| g4-b18 gegen g4-b08 | nein | der Bezug traegt keine; mit Teilen waeren zwei Dinge zugleich anders |

Folgen und Grenzen:
- Traegt g4-b08, ist die KOMBINATION aus Korpus ohne ST und Linien-Teilen ungemessen; sie braeuchte eine eigene Zelle.
- Runde 5 beobachten: dort verlor g4-b19 1,22 Punkte (z -3,1), Ursache nicht gemessen (`PREREG_entity_line_parts_value_head.md` par.10).
- Das Rezept `models/entity_g4_train.recipe.json` bleibt unveraendert, solange die Kette fuer b08 und b18 laeuft (sie liest es je
  Stufe); die Klassen der umgestellten Zellen bekommen `line_parts`, wenn sie angelegt werden. Die Zieldateien fuer das g5-Fenster
  baut `tools/build_line_parts.py` neu.

Nicht mitentschieden: ob g4-b19 Champion wird und die g5-Partien ERZEUGT.

### par.12h Zuschnitt von g4-b08 (Korpus ohne ST, Warmstart), registriert 2026-12-25 VOR Cache-Bau und Training

- **Fenster:** `data/window_entity_g4_nost.txt` (`tools/build_window_entity_g4.py --replace-seed1-with data/compare_g4_nost`): aus
  der Trainingsliste von g4-b01 (5.100 Dateien) gehen die 1.950 Dateien des Erzeugers g3-b31s1 heraus, die 2.917 Dateien
  des Vergleichskorpus ohne ST kommen hinein: 6.067 Trainingsdateien zu je 10 Hauptpartien. Erzeuger-Seed 2 und Altbestand
  bleiben. Zwei Dinge aendern sich also zusammen, wie entschieden ("Gleiche Rechenzeit"): die Suchform UND die Partienzahl.
- **Gemeinsamer Val-Satz** (offen aus `PREREG_entity_generation_cost.md` par.14): der g4-Val-Satz (100 Dateien, g4-Form),
  derselbe wie bei g4-b01, in keinem der Trainings-Fenster. **Vorbehalt:** der Vergleichskorpus traegt dieselben Basis-Seeds
  wie g3-b31s1; zu Val-Partien von Seed 1 kann es also Trainingspartien mit gleichem Startzustand und anderem Verlauf geben.
  Nicht gemessen; es entscheidet die Arena, nicht der Val-Satz.
- **Rezept:** wie g4-b01 (4 Epochen, gleiche Lernrate), `val_frac` 0,01622, damit genau 100 Dateien gezogen werden. Ohne
  Linien-Teile: der Kontrast ist g4-b01.
- **Arena:** g4-b08 gegen g4-b01, Tags t128 (s1, Arena-Seed 20261484) und t129 (s2, 20261485), Leseregel par.12.
- **Speicher, vor dem Training zu pruefen:** ein Training auf 5.100 Dateien belegt 26,9 GB (RSS, Protokoll g4-b15s2, Epoche 2)
  bei 32 GB im Rechner; 19 Prozent mehr Dateien waeren hochgerechnet rund 32 GB (HERLEITUNG). Reicht es nicht, wird
  ausgelagert und das Training langsamer. **GEMESSEN 2026-12-25 in Epoche 1 von s1:** 34,8 GB belegt, davon rund 18 GB im
  Arbeitsspeicher, das Training lagert laufend aus (GPU 28 bis 42 Prozent, Sonde mit 14 Threads daneben). Der Block-Bau laeuft darum NICHT neben einem Training.
- **Speicher behoben 2026-12-25:** Epoche 1 von s1 brauchte mit dem Laden 57 Minuten (g4-b01: 69 Minuten fuer den ganzen
  Rumpf mit vier Epochen). Seitdem liegen die Eingaben mit einem Byte statt zwei je Wert im Speicher (`engine/py/coded_states.py`, 13 statt 26 GB,
  verlustfrei). Beleg: Mini-Training (27.116 Zeilen, eine Epoche, cuda, Seed 1) vorher und nachher bitgleich in allen 69
  Tensoren; 366.328 Zeilen des echten Fensters bitgleich. s1 wurde nach Epoche 1 am Zwischenstand fortgesetzt.

### par.12i ERGEBNIS Schritt 1 Ausflug, g4-b15 (mit) gegen g4-b16 (ohne) (2026-12-25): kein Unterschied; Schritt 2

Gepaarte Arena, beide Form S ohne ST, @400, je Seed 200 Paare, Block 5. Einheit: Punkte je Partie, Margin mit minus ohne,
z auf den Blockmitteln.

| Lauf | Siege mit : ohne | Margin | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- |
| t124 (s1, 20261480) | 183 : 217 | -1,22 | 0,99 | -1,23 | 40 |
| t125 (s2, 20261481) | 214 : 186 | +1,47 | 0,93 | +1,57 | 40 |
| gepoolt | 397 : 403 | **+0,12** | 0,69 | **+0,18** | 80 |

**Lesart nach par.12 Nr. 7:** weder Schaden (z <= -2) noch Nutzen (z >= 2), also Schritt 2. Die Seeds liegen 2,69 Punkte
auseinander (SE 1,36, z 2,0). Aufloesung: SE 0,69, ein wahrer Unterschied unter rund 1,4 Punkten bleibt unerkannt; "kein
Unterschied nachgewiesen" ist kein Beleg fuer "schadet nicht".
**Nutzer 2026-12-25: *"arena ist auch nicht relevant"*.** Lesart der Koordination: der Gleichstand der Arena zaehlt beim Entscheid
ueber die Klasse nicht als Argument, weder dafuer noch dagegen; es entscheiden die drei Groessen aus Schritt 2.

**Sechs Standard-Kennzahlen** (je Brett, 400 Bretter je Seite und Seed; mit / ohne):

| Kennzahl | s1 | s2 |
| --- | --- | --- |
| Volle Reihen (Ziel 2) | 0,228 / 0,228 | 0,182 / 0,220 |
| Lange Reihen vollendet / begonnen | 2,93 / 3,80 gegen 3,00 / 3,83 | 3,01 / 3,85 gegen 2,95 / 3,89 |
| Volle Spalten (Ziel 2) | 1,218 / 1,315 | 1,325 / 1,273 |
| Spalten >= 4 / >= 3 | 2,37 / 3,37 gegen 2,38 / 3,44 | 2,42 / 3,50 gegen 2,34 / 3,30 |
| Strafleiste (Punkte) | 9,01 / 9,03 | 8,81 / 8,81 |
| Eigene Punkte | 68,72 / 69,93 | 69,49 / 68,02 |
| Margin | -1,22 | +1,47 |

Je Runde liegt keine Differenz der Netto-Punkte bei |z| >= 2 (gepoolt). **Punkte je Wertungsplatte** (mit minus ohne, gepoolt,
n Paare): Diagonale +0,03 (z 0,2, 147), Eckplatten +0,06 (z 0,3, 158), Farbenreiche +0,14 (z 2,1, 161), Horizontale -0,09
(z -0,8, 147), Mehrfarbige -0,39 (z -1,2, 150), Spezialfelder -0,21 (z -0,9, 147), Vertikale +0,05 (z 0,1, 147), Aeussere
+0,03 (z 0,2, 143); acht Vergleiche, keine Korrektur.

**Schritt 2, Groesse 1: Trainingseffekt.** `tools/checkpoint_val_eval.py`, je Netz Epoche 4 (Rumpf vor den Rundenbloecken),
mit minus ohne, negativ = mit Ausfluegen besser, Intervall 95 Prozent (1.000 Datei-Ziehungen, 100 Dateien je Val-Satz). Die Entropie
der Ziele ist fuer beide Netze dieselbe, die Differenz des Policy-Verlusts ist also die des Ueberschusses.

| Val-Satz | Seed | Policy (nats je Policy-Zustand) | Wert-Brier (je Zustand) |
| --- | --- | --- | --- |
| g4 | 1 | +0,0011 [+0,0001; +0,0021] | -0,0003 [-0,0012; +0,0007] |
| g4 | 2 | +0,0011 [+0,0002; +0,0022] | -0,0009 [-0,0019; +0,0001] |
| g3 | 1 | +0,0002 [-0,0009; +0,0012] | -0,0007 [-0,0016; +0,0002] |
| g3 | 2 | -0,0010 [-0,0019; -0,0001] | -0,0001 [-0,0008; +0,0006] |

Regel wie bei der Dosisstufe (par.11d Nr. 10, auf BEIDEN Val-Saetzen): die Policy geht auf g4-Val in beiden Seeds gegen den
Ausflug, auf g3-Val nicht; der Wert ist nirgends signifikant. **Trainingseffekt: weder besser noch schlechter.**
VORBEHALT: Nr. 7 legt nicht fest, wie die zwei Val-Saetze zusammenzulesen sind; diese Festlegung fiel NACH Sicht der Zahlen, in
Anlehnung an die Dosisstufe. Wer g4-Val allein liest, liest die Policy als leicht schlechter (0,1 Prozent des Verlusts;
par.12f: halbes Fenster +0,0252 / +0,0235).

**Kosten.** Erzeugung Seed 1 (Hauptmaschine, 10 Threads, `laufzeit` der Manifeste, Einheit ms Wanduhr je Zug): policy 34,0
(63.445,9 s, 1.865.746 Zuege), Ausflug 19,5 (23.770,9 s, 1.222.128). Der Ausflug lief im Einpass; S kostet am Probe-Chunk das
1,90-fache (7,91 gegen 4,16 s je Verlauf). Herausgerechnet kostet policy 17,9 ms je Zug, der Ausflug also rund gleich viel
(HERLEITUNG; Seed 2 auf der zweiten Maschine, 16 Threads: 16,8 gegen 12,2). Beide Arme trainieren auf gleich vielen Zeilen; das
Vorzeichen des Nutzens je Rechenstunde ist darum das der Groessen selbst.

**Schritt 2, Groesse 2: Vielfalt, registriert VOR dem Lauf.** Sonde `tools/probes/excursion_contrast_robustness.py`: alle vier
Netze an DENSELBEN Stellungen, Referenz g3-b31s1 mit 16-fachen Budgets (Form S), Fehlermasse wie
`PREREG_foreign_position_baseline.md` par.4. Nur Dateien ausserhalb des Trainings: F0 = 57 Policy-Dateien des g4-Val (hoechstens
4 Stellungen je Partie), F1 = 100 freie g2-b90-Dateien, F3 = 150 Tessa-Dateien ueber die Bruecke (je 2), bis 2.000 Stellungen je
Stufe. ABWEICHUNG von `PREREG_entity_deviation_excursion_benefit.md` par.10.8: F2 (g1-b58-g3) entfaellt, alle 400 Dateien liegen
im Fenster. Die Brueckenfehler kuerzen sich in der gepaarten Differenz, soweit sie beide Arme gleich treffen.
- **Entscheidungsgroesse:** Aufschlag-Differenz des Wertfehlers, (mit minus ohne in F1 bzw. F3) minus (mit minus ohne in F0),
  gepoolt ueber beide Seeds, Datei-Bootstrap 10.000.
- **Besser:** Intervall ganz unter 0 in F1 UND F3, und die Zugwahl-Uebereinstimmung dort nicht signifikant schlechter.
  **Schlechter:** Intervall ganz ueber 0 in F1 UND F3. Sonst: kein Nachweis.

**ERGEBNIS Groesse 2 (2026-12-25).** Mit minus ohne, gepoolt ueber beide Seeds, Intervall 95 Prozent (Datei-Bootstrap), Einheit je
Stellung; n 1.988 Stellungen aus 57 Dateien (F0), je 2.000 aus 100 Dateien (F1 g2-b90, F3 Tessa). Negativ beim Fehler = mit
Ausfluegen besser. "Aufschlag" = Differenz auf der fremden Stufe minus Differenz auf F0.

| Groesse | F0 | F1 Aufschlag | F3 Aufschlag |
| --- | --- | --- | --- |
| **Wertfehler (Brier gegen Referenz), entscheidet** | -0,00000 [-0,00013; +0,00010] | **-0,00037 [-0,00089; +0,00009]** | **-0,00070 [-0,00106; -0,00035]** |
| Policy (KL, nats) | -0,0065 [-0,0105; -0,0029] | +0,0091 [+0,0033; +0,0151] | +0,0067 [+0,0006; +0,0127] |
| Gleicher Zug wie die Referenz | -0,008 [-0,019; +0,002] | +0,004 [-0,011; +0,020] | +0,012 [-0,003; +0,027] |

Regel: "besser" nur bei Intervall ganz unter 0 in F1 UND F3. F1 schliesst die 0 ein: **Vielfalt: kein Nachweis.**
Was dafuer spricht und trotzdem nicht reicht: auf den Tessa-Stellungen ist der Wertfehler mit Ausfluegen in BEIDEN Seeds kleiner
(roh -0,0008 und -0,0006 von rund 0,0092, also etwa 8 Prozent), und F1 zeigt in beiden Seeds dieselbe Richtung. Der Policy-Aufschlag
geht umgekehrt, kommt aber fast ganz aus Seed 2, dessen Netz mit Ausfluegen auf F0 besser ist; auf F1 und F3 selbst unterscheiden sich die
Policys nicht (+0,0026 und +0,0002, beide Intervalle mit 0). Artefakt `excursion_contrast_robustness_g4.json`, 5.361 s, 14 Threads,
GEBREMST (Training daneben), keine Fehler in Bruecke oder Suche.

**Schritt 2, Groesse 3: Diskrepanz, registriert vor Sicht der Zahlen (Lauf gestartet).** `tools/probes/net_search_divergence.py`:
Erzeuger g3-b31s1 bzw. s2 auf den eigenen g4-Val-Dateien, KL(Suchziel || Prior) je Klasse. Besser: KL der Ausflug-Klasse hoeher
als die der Klasse policy, Intervalle ohne Ueberlappung in beiden Seeds; schlechter: umgekehrt. VORBEHALT: das Suchziel kommt
aus verschiedenen Suchformen (Einpass gegen S), der Vergleich trennt Klasse und Suchform nicht.

**ERGEBNIS Groesse 3 (2026-12-25).** KL(Suchziel || Prior) in nats je Entscheid mit Suche und mehr als einer legalen Aktion,
50 Val-Dateien je Seed, Intervall 95 Prozent (1.000 Datei-Ziehungen):

| Seed | policy (S) | Ausflug-Klasse (Einpass) |
| --- | --- | --- |
| 1 | 0,832 [0,816; 0,849], n 37.032 | 0,930 [0,902; 0,956], n 21.502 |
| 2 | 0,817 [0,806; 0,827], n 44.219 | 0,906 [0,869; 0,947], n 17.722 |

Nach dem Wortlaut der Regel "besser". Die NACHTRAEGLICHE Gegenprobe zum Vorbehalt trennt innerhalb der Klasse Hauptpartien und
Ausflugszweige (`excursion_branch`), beide im Einpass erzeugt, auf die Runden- und Knotenmischung der Klasse policy gewichtet:
Zweig minus Hauptpartie -0,001 [-0,042; +0,041] (s1) und -0,017 [-0,074; +0,033] (s2); Hauptpartie minus policy +0,095
[+0,072; +0,121] und +0,087 [+0,052; +0,119]. Der Aufschlag sitzt also ganz in den Hauptpartien derselben Klasse, die auch in
g4-b16 stehen: er gehoert zur Suchform Einpass (oder etwas anderem, das die ganze Klasse trifft), nicht zum Ausflug. Nach der
"Falle" in Nr. 7 darf er der Klasse nicht gutgeschrieben werden. **Diskrepanz: kein Nutzen des Ausflugs gezeigt.** Artefakte
`excursion_class_divergence_g3-b31s{1,2}.json`; die Gegenprobe ist eine Einmal-Auswertung ohne eigenes Artefakt.

**Entscheid nach Nr. 7:** die Klasse bleibt, wenn mindestens eine der drei Groessen besser und keine schlechter ist; sonst geht
ihre Rechenzeit in gewoehnliche Partien.

**VERDIKT 2026-12-25: die Ausflug-Klasse entfaellt ab der g5-Erzeugung, ihre Rechenzeit geht in gewoehnliche Partien.** Trainingseffekt weder
besser noch schlechter, Diskrepanz kein Nutzen des Ausflugs, Vielfalt kein Nachweis; keine Groesse erfuellt "besser". Das Verdikt
heisst "Nutzen nicht nachgewiesen", nicht "schaedlich". Grenze: verglichen sind Fenster GLEICHER Zeilenzahl, ob die Klasse in einem
kleineren oder aelteren Fenster mehr braechte, ist nicht gemessen. Die laufenden g4-Zellen behalten sie, sonst waeren ihre Kontraste
nicht vergleichbar. Rueckbau des Erzeugungs-Codes: `PREREG_entity_deviation_excursion_benefit.md`, erst mit dem g5-Rezept.

Artefakte `g4_b15_t12{4,5}_*`, `excursion_contrast_g4-b15s{1,2}_{g4,g3}val.json`. Laufzeit der Arenen 4.065 s und 4.538 s
(14 Threads, GEBREMST durch Training bzw. Cache-Bau).

### par.12j g4-b06 gegen g4-b07 (umgebauter Weg C, mit gegen ohne): GESTRICHEN 2026-12-25, nicht gefahren

**Nutzer 2026-12-25: *"Nein, streichen"*.** Grund ist die kleine Dosis (HERLEITUNG): in der alten Maske stellte die Klasse
g3-b31s2-policy (11.000 Partien) 227.354 Fensterzeilen; auf 14.400 Partien hochgerechnet rund 300.000 von 11,7 Mio Trainingszeilen, also
rund 2,6 Prozent. Dass die Arena mit SE rund 0,7 Punkten das aufloest, ist unwahrscheinlich; Preis waeren vier Trainings und zwei Arenen.

**Folge:** ob Weg C UEBERHAUPT nuetzt, bleibt ungemessen; der Massstab Nr. 7 wird auf Weg C nicht angewendet, das ist weder ein
Verdikt dafuer noch dagegen. g4-b18 gegen g4-b08 beantwortet nur, ob der umgebaute Weg C besser ist als der alte. Die Kennungen
b06 und b07 bleiben vergeben; Masken wurden auf dem Fenster von g4-b18 nicht gebaut, Rezeptklassen gibt es nicht.

### par.12k Fahrplan fuer den Rest von g4 (Nutzer 2026-12-25: *"ja so fahren"*), registriert VOR Bau und Lauf

Reihenfolge; die Zeiten sind Schaetzungen aus `docs/measured_runtimes.md`:

1. **g4-b08 und g4-b18** zu Ende fahren (laufen als Ketten).
2. **g4-b20, neu:** Fenster von g4-b08 (ohne ST) MIT Linien-Teilen, sonst wie beide. Entfaellt, wenn g4-b08 gepoolt klar verliert
   (z <= -3). Arena gegen g4-b19, einziger Unterschied ist der Korpus: Tags t138 / t139, Arena-Seeds 20261488 / 20261489, Leseregel
   par.12. Rezept `models/entity_g4_train_late.recipe.json`; Zieldateien `data/line_parts_g4_nost` baut `tools/build_line_parts.py`.
   Zweiter Champion-Kandidat neben g4-b19.
3. **Plan S4, Umfang festgelegt:** nur der Huellen-Abbau, `envelope_search_c` 0,5 (Seite A) gegen 1,0 (Seite B) am Netz g4-b19, beide
   Seeds, 200 Paare je Seed, Tags t140 / t141, Arena-Seeds 20261492 / 20261493, Leseregel par.12. `c_scale` entfaellt in g4.
4. **Kaltstart g4-b04 (2 Schichten) und g4-b05 (4 Schichten):** 8 Epochen, `lr_t_max` 8 (Lernplan wie g4-b02), Lernrate unveraendert.
   SETZUNG, nicht gemessen. g4-b05 gegen g4-b04: Tags t142 / t143, Arena-Seeds 20261494 / 20261495. Vor g4-b05 die Paritaet des
   nativen Pfads mit 4 Schichten. **g4-b09** nur, wenn g4-b08 unklar ausgeht (abs(z) < 2).
5. **Champion-Wahl und Lagebericht**, danach fruehestens die Erzeugung g5: beides je eigenes Nutzer-Wort.
6. **Lambda g4-b10 bis g4-b13** zuletzt, darf neben der g5-Erzeugung nur laufen, wenn deren Lastregel es zulaesst.
7. **Kartierung** (`PREREG_search_prior_divergence_map.md`) in einer Luecke vor der g5-Erzeugung. **Entfaellt** (Nutzer 2026-12-28, dort par.8).

Nicht in g4: Trainings-Arm mit tieferer Suche in Runde 1 (par.12c), adaptive Suche. Die dritte Dosisstufe g4-b17 ist gestrichen.

### par.12l ERGEBNIS g4-b08 gegen g4-b01 (2026-12-25): der Korpus ohne ST TRAEGT, z +4,9

Gepaarte Arena, beide Form S ohne ST, @400, je Seed 200 Paare, Block 5, native Inferenz. Einheit: Punkte je Partie, Margin g4-b08
minus g4-b01, z auf den Blockmitteln. Zuschnitt par.12h, Leseregel par.12, Auswertung `tools/pool_arena_cells.py g4_b08 t128,t129`.

| Lauf | Siege b08 : b01 | Margin | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- |
| t128 (s1, 20261484) | 240 : 160 | +4,33 | 0,76 | +5,72 | 40 |
| t129 (s2, 20261485) | 211 : 189 | +1,14 | 0,73 | +1,55 | 40 |
| gepoolt | 451 : 349 | **+2,73** | 0,55 | **+4,93** | 80 |

**Verdikt nach par.12 (ab z 3): g4-b08 traegt.** Bei gleicher Rechenzeit der Erzeugung bringt der Korpus ohne ST (2.917 Dateien)
mehr als der mit ST (1.950 Dateien). Suchform und Partienzahl aendern sich zusammen (par.12h); welcher Teil traegt, ist NICHT getrennt.

**Vorbehalt Seeds:** die beiden Seeds liegen 3,19 Punkte auseinander (SE 1,05, z 3,0), mehr als die Partienstreuung erklaert. Beide sind
positiv, Seed 2 allein ist kein Nachweis. Das z von 4,9 misst die Streuung der Partien dieser vier Netze, nicht die zwischen
Trainings; die Groesse des Effekts ist darum unsicherer als die SE von 0,55. Kein dritter Seed (nur nach Rueckfrage beim Nutzer).

**Sechs Standard-Kennzahlen** (je Brett, 400 Bretter je Seite und Seed; b08 / b01):

| Kennzahl | s1 | s2 |
| --- | --- | --- |
| Volle Reihen (Ziel 2) | 0,212 / 0,185 | 0,177 / 0,230 |
| Lange Reihen vollendet / begonnen | 3,04 / 3,93 gegen 2,95 / 3,75 | 3,03 / 3,91 gegen 2,98 / 3,80 |
| Volle Spalten (Ziel 2) | 1,320 / 1,190 | 1,325 / 1,243 |
| Spalten >= 4 / >= 3 | 2,42 / 3,44 gegen 2,33 / 3,40 | 2,37 / 3,45 gegen 2,33 / 3,39 |
| Strafleiste (Punkte) | 8,69 / 8,58 | 8,47 / 8,73 |
| Eigene Punkte | 70,06 / 65,73 | 70,26 / 69,12 |
| Margin | +4,33 | +1,14 |

**Netto je Runde** (b08 minus b01, gepoolt): R1 -0,02 (z -0,2), R2 -0,22 (z -1,0), R3 **+1,24 (z 3,9)**, R4 +0,20 (z 0,5), R5 +0,73
(z 1,8). **Punkte je Wertungsplatte** (gepoolt, n Paare): Vertikale +1,28 (z 3,3, 148), Eckplatten +0,42 (z 1,9, 131), Mehrfarbige
+0,58 (z 1,8, 158), Diagonale +0,13 (z 1,0, 156), Farbenreiche +0,04 (z 0,6, 164), Horizontale +0,01 (z 0,1, 147), Aeussere -0,04
(z -0,4, 153), Spezialfelder -0,24 (z -0,9, 143); acht Vergleiche, keine Korrektur. Die Strafleiste ist gleich (-0,07, z -0,2).

**Waechter Wert-Kopf** (`PREREG_entity_generation_cost.md` par.14; g4-Val-Satz, Epoche 4, aus den Trainings-Manifesten, b08 gegen b01):
Policy-Verlust 1,0786 / 1,0783 gegen 1,0920 / 1,0925, Wert-Verlust 4,1293 / 4,1241 gegen 4,1374 / 4,1310, Brier 0,1754 / 0,1755 gegen
0,1768 / 0,1775 (s1 / s2). Der Wert-Kopf wird nicht schlechter. Vorbehalt aus par.12h (gleiche Basis-Seeds) gilt.

**Folgen:** die Erzeugung laeuft ab g5 ohne ST (Nutzer 2026-12-25: *"st verwenden wir nicht mehr in der erzeugung"*). g4-b20 wird gefahren (Bedingung par.12k Nr. 2 erfuellt). **g4-b09 entfaellt** (nur bei abs(z) < 2 vorgesehen, par.12k Nr. 4);
damit gibt es keinen Kaltstart-Beleg zu dieser Frage. g4-b08 ist Champion-Kandidat; g4-b08 und g4-b19 haben nie gegeneinander gespielt.

### par.12m ERGEBNIS Plan S4, Huellen-Abbau am Netz g4-b19 (2026-12-26): halbe Huelle TRAEGT, z +5,6

Gepaarte Arena, dasselbe Netz auf beiden Seiten, Seite A mit `envelope_search_c` 0,5, Seite B mit 1,0 (einziger Unterschied der
Specs), sonst Form S ohne ST, @400, je Seed 200 Paare, Block 5, native Inferenz. Einheit: Punkte je Partie, Margin 0,5 minus 1,0, z auf
den Blockmitteln. Zuschnitt par.12k Nr. 3, Leseregel par.12, Auswertung `tools/pool_arena_cells.py g4_s4 t140,t141`.

| Lauf | Siege 0,5 : 1,0 | Margin | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- |
| t140 (g4-b19s1, 20261492) | 241 : 159 | +3,74 | 0,93 | +4,00 | 40 |
| t141 (g4-b19s2, 20261493) | 223 : 177 | +3,71 | 0,95 | +3,92 | 40 |
| gepoolt | 464 : 336 | **+3,72** | 0,66 | **+5,64** | 80 |

**Verdikt nach par.12 (ab z 3): `envelope_search_c` 0,5 traegt.** Beide Netze zeigen dieselbe Groesse.

**Sechs Standard-Kennzahlen** (je Brett, 400 Bretter je Seite und Seed; 0,5 / 1,0):

| Kennzahl | s1 | s2 |
| --- | --- | --- |
| Volle Reihen (Ziel 2) | 0,253 / 0,225 | 0,237 / 0,198 |
| Lange Reihen vollendet / begonnen | 3,03 / 3,98 gegen 2,90 / 3,84 | 3,00 / 3,94 gegen 2,97 / 3,80 |
| Volle Spalten (Ziel 2) | 1,313 / 1,283 | 1,290 / 1,323 |
| Spalten >= 4 / >= 3 | 2,46 / 3,48 gegen 2,34 / 3,37 | 2,43 / 3,53 gegen 2,38 / 3,38 |
| Strafleiste (Punkte) | 7,71 / 8,88 | 7,83 / 8,80 |
| Eigene Punkte | 73,69 / 69,96 | 71,99 / 68,28 |
| Margin | +3,74 | +3,71 |

**Netto je Runde** (0,5 minus 1,0, gepoolt): R1 +0,87 (z 8,5), R2 +1,50 (z 7,0), R3 +0,80 (z 2,8), R4 +0,50 (z 1,2), R5 -0,62 (z -1,9).
In Runde 1 werden 0,42 Reihen je Brett mehr fertig (z 14,5). **Punkte je Wertungsplatte** (gepoolt, n Paare): Spezialfelder +0,70
(z 2,6, 149), Eckplatten +0,41 (z 2,0, 155), Diagonale +0,40 (z 2,6, 138), Mehrfarbige +0,31 (z 0,9, 153), Horizontale +0,13 (z 1,2,
168), Aeussere +0,12 (z 1,0, 139), Farbenreiche +0,03 (z 0,4, 136), Vertikale -0,28 (z -0,8, 162); acht Vergleiche, keine Korrektur.

**Lesart:** in g1 kostete der Wegfall der Huelle noch 8 bis 10 Punkte und halbierte die vollen Spalten
(`PREREG_entity_search_knobs.md`, Ast H); am Netz g4-b19 haelt die halbe Huelle die Spalten und spart Strafleiste. Dass der Wertkopf den
Spaltenbau inzwischen selbst traegt, ist eine HERLEITUNG, nicht gemessen.

**Grenzen:** gemessen ist hier nur 0,5 gegen 1,0 am selben Netz; 0 gegen 0,5 steht in par.12p.
Gegen die eingefrorene Tessa haelt der Gewinn (par.12q); an g4-b20 ist 0 gegen 0,5 gemessen (par.12s), 0,5 gegen 1,0 dort nicht.

**Vorschlag, KEIN Entscheid:** 0,5 in die Spec des Champions und des Erzeugers von g5. par.5a sah das fuer einen tragenden S4-Knopf
vor, war aber selbst nur ein Vorschlag des Koordinators; beides entscheidet der Nutzer mit Champion-Wahl und g5-Rezept. Die
schon festgelegten Netz-gegen-Netz-Arenen (g4-b18, g4-b20, g4-b05) behalten 1,0 auf beiden Seiten, sonst waeren sie mit den gefahrenen
nicht vergleichbar.

**Folgetest, registriert VOR dem Lauf (Nutzer 2026-12-26: *"Ja, testen"*):** `envelope_search_c` 0 (Seite A) gegen 0,5 (Seite B) am Netz g4-b19, beide Seeds, je 200
Paare, Tags t144 / t145, Arena-Seeds 20261496 / 20261497, Leseregel par.12. Entscheid (Setzung vor dem Lauf): 0 loest 0,5
als Vorschlag nur ab, wenn 0 gepoolt mit z >= 3 vorn liegt; bei abs(z) < 2 bleibt es bei 0,5; 2 bis 3 geht als knapp an den Nutzer. **Ergebnis: par.12p.**

Artefakte `g4_s4_t14{0,1}_*`; Laufzeit 3.982 s und 4.022 s (14 Threads, GEBREMST durch das Training g4-b18).

### par.12n Haelt der Huellen-Gewinn gegen die eingefrorene Tessa? (registriert 2026-12-26 VOR dem Lauf, zweite Maschine)

Nutzer 2026-12-26: *"ja, beide vorbereiten, halbe hülle zuerst"*.

**Frage:** par.12m misst die halbe Huelle nur am Netz gegen sich selbst (+3,72). Haelt der Gewinn gegen einen fremden Gegner? Nebennutzen:
g4-b19 bekommt eine Kante zur Leiter. Verbraucher: Champion-Wahl, Lagebericht, Suchform des g5-Erzeugers.

**Aufbau** wie par.12d: Referee gegen `models/frozen_champions/v35-b16` mit eigenem Wheel, je Lauf 200 Seeds zu je 2 Partien mit Brettwechsel
= 400 Partien @400, Block 5 Seeds, dieselben Seeds wie dort. Seite A ist g4-b19, Form S ohne ST; Tessa spielt ihre eingefrorene Spec.

**Bekannte Schieflage (gefunden beim Rauchtest 2026-12-26):** `tools/frozen_referee_match.py` setzt `first_player` und `board_a` beide auf
`i % 2`, also beginnt immer Seite A. Folgen: (1) die absolute Margin ist zu hoch; der Beginnende liegt in 2.000 Partien Netz gegen Netz
(t128, t129, t136, t140, t141) um +1,99 Punkte vorn (SE 0,42 je Partie gerechnet, ohne Paarung), gegen Tessa selbst ungemessen. (2) Die zweite
Partie eines Seeds ist teils nur die gespiegelte erste (t132: 52 von 200 Seeds gleicher Endstand und gleiche Zugzahl). D bleibt lesbar, beide Arme
haben dieselbe Schieflage. Fuer diese vier Laeufe bleibt der Ablauf darum unveraendert (`--start-rule side_a`), sonst waere t132/t133 kein Bezug mehr.

**Umgebaut 2026-12-26** (Nutzer: *"Ja, umbauen"*): der Referee laesst als Voreinstellung in jedem Paar jede Seite einmal beginnen, wie die
Netz-Arenen (`seating` in `tools/frozen_referee_match.py`, `--start-rule paired`, Test `tools/tests/test_frozen_referee_seating.py`). Das
Artefakt traegt `start_rule`; fehlt das Feld, begann immer Seite A.

**Reichweite:** betroffen sind alle Laeufe ueber den Referee, also auch die Anker-Kanten gegen die eingefrorene Heuristik (gezaehlt an allen
Artefakten mit Partie-Records unter `evaluations/artifacts/` mit anchor, referee, frozen oder hv4 im Namen: Seite A beginnt in jeder Partie).
Netz-gegen-Netz-Arenen sind nicht betroffen (t128, t129, t136, t140, t141: jede Seite beginnt 200 von 400 Partien).

**Leiter (HERLEITUNG, keine Messung):** rechnet man den 36 Referee-Kanten des Registers einen Beginner-Vorteil von 27 Elo an (54 Prozent
Siege des Beginnenden in den 2.000 Partien oben), sinken alle Netze gegen den Anker gemeinsam um rund 30 Elo, g4-b01 von 2094 auf rund 2064.
Die Abstaende der Netze untereinander aendern sich nicht, `v35-b16_frozen` sinkt um 3. Das Register bleibt unveraendert; ob der Vorteil gegen
Tessa oder die Heuristik gleich gross ist, ist ungemessen. Neue Referee-Kanten sind mit alten nur mit diesem Vorbehalt vergleichbar.

| Lauf | Netz | `envelope_search_c` | Seeds |
| --- | --- | --- | --- |
| t146 | g4-b19s1 | 0,5 | 20264401-20264600 |
| t147 | g4-b19s2 | 0,5 | 20264601-20264800 |
| t148 | g4-b19s1 | 1,0 | 20264401-20264600 |
| t149 | g4-b19s2 | 1,0 | 20264601-20264800 |

**Leseregel** (Einheit Punkte je Partie, 80 Bloecke): D = (0,5 minus Tessa) minus (1,0 minus Tessa), gepaart je Block.
- z(D) >= 2: der Gewinn haelt gegen einen fremden Gegner; berichtet wird auch D / 3,72, ohne eigene Schwelle.
- z(D) <= -2: gegen Tessa schadet die halbe Huelle; Befund an den Nutzer, 0,5 geht nicht als Vorschlag in Champion und g5-Erzeuger.
- dazwischen: gegen Tessa kein Unterschied nachgewiesen. Der Vorschlag aus par.12m bleibt, mit diesem Vorbehalt.

**Aufloesung (HERLEITUNG):** in par.12d hatte D eine SE von 1,09, nachweisbar ist also etwa ab 2,2 Punkten. Kommt wie dort nur ein Drittel
des direkten Abstands an (rund 1,2), bleibt der Lauf voraussichtlich ohne Nachweis; das ist dann kein Beleg gegen die halbe Huelle.

Ohne eigene Regel berichtet: g4-b19 gegen g4-b01 (t132/t133, dieselben Seeds, volle Huelle), die sechs Standard-Kennzahlen je Seite, die
Elo-Kanten. Kette `tools/chains/entity_g4_frozen_tessa.ps1 -Set envelope`, Anweisung `entity_g4_frozen_tessa_envelope_remote.md` daneben.

### par.12o ERGEBNIS g4-b18 gegen g4-b08, umgebauter gegen alten Weg C (2026-12-26): kein Unterschied nachgewiesen

Gepaarte Arena, Form S ohne ST auf beiden Seiten, @400, je Seed 200 Paare, Block 5, native Inferenz. Einheit: Punkte je Partie, Margin
g4-b18 minus g4-b08, z auf den Blockmitteln. Zuschnitt par.12e, Leseregel par.12, Auswertung `tools/pool_arena_cells.py g4_b18 t136,t137`.

| Lauf | Siege b18 : b08 | Margin | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- |
| t136 (s1, 20261486) | 184 : 216 | +0,37 | 1,07 | +0,35 | 40 |
| t137 (s2, 20261487) | 213 : 187 | +0,52 | 0,98 | +0,53 | 40 |
| gepoolt | 397 : 403 | **+0,45** | 0,72 | **+0,62** | 80 |

**Verdikt nach par.12 (|z| unter 2): kein Unterschied.** Bei dieser SE waere erst ein Gewinn ab rund 1,4 Punkten aufgefallen (z 2).

| Kennzahl (b18 / b08) | s1 | s2 |
| --- | --- | --- |
| Volle Reihen | 0,182 / 0,260 | 0,233 / 0,250 |
| Lange Reihen vollendet / begonnen | 3,00 / 3,95 gegen 3,00 / 3,91 | 2,99 / 3,92 gegen 3,04 / 3,88 |
| Volle Spalten | 1,273 / 1,230 | 1,285 / 1,255 |
| Spalten >= 4 / >= 3 | 2,35 / 3,43 gegen 2,34 / 3,46 | 2,32 / 3,37 gegen 2,43 / 3,48 |
| Strafleiste (Punkte) | 8,56 / 9,00 | 8,12 / 8,92 |
| Eigene Punkte | 69,78 / 69,41 | 71,07 / 70,55 |
| Margin | +0,37 | +0,52 |

Netto je Runde (b18 minus b08, gepoolt): R1 -0,28 (z -3,5), R2 +0,26 (z 1,2), R3 +0,66 (z 2,1), R4 +0,41 (z 1,0), R5 -0,71 (z -1,8).
Punkte je Wertungsplatte (gepoolt, n Paare): Vertikale +0,27 (z 0,7, 141), Eckplatten +0,24 (z 1,2, 168), Spezialfelder +0,08 (z 0,3, 145),
Diagonale +0,03 (z 0,2, 148), Farbenreiche -0,03 (z -0,4, 125), Mehrfarbige -0,03 (z -0,1, 153), Aeussere -0,08 (z -0,8, 156), Horizontale
-0,17 (z -1,5, 164). Keine Platte traegt einen Unterschied.

**Grenzen (par.12e):** neu erzeugt ist nur die Policy-Klasse des Erzeuger-Seeds 1, es sind andere Partien, und die Wuerfel-Klasse behaelt den
alten Weg C. Gemessen ist umgebaut gegen alt, NICHT mit gegen ohne Weg C.

**Folge:** fuer das g5-Rezept gibt es aus dieser Messung keinen Grund fuer oder gegen den Umbau. **Nutzer-Entscheid 2026-12-26:** Weg C bleibt in
g5, die Klasse policy mit `MOSAIC_DEVIATE_MIN_LEGAL` 3 (`PREREG_deviation_diversity_rebuild.md` par.12). Die Wuerfel-Klasse wird genauso
umgestellt (Nutzer 2026-12-26: *"Ja, umstellen"*), ebenfalls mit `expect_engine_config` `deviate_min_legal` 3. Grund ist die Bauform, kein Messnutzen;
an der Wuerfel-Klasse ist der Umbau ungemessen. Bezug fuer weitere Zellen bleibt g4-b08
bzw. g4-b19. Artefakte `g4_b18_t13{6,7}_*`; Laufzeit 4.089 s (zwei Segmente) und 4.151 s, 14 Threads, GEBREMST durch Training.

### par.12p ERGEBNIS Folgetest ohne Huelle gegen halbe Huelle am Netz g4-b19 (2026-12-26): 0 knapp vorn, z +2,8, geht an den Nutzer

Gepaarte Arena, dasselbe Netz auf beiden Seiten, Seite A mit `envelope_search_c` 0, Seite B mit 0,5, sonst Form S ohne ST, @400, je
Seed 200 Paare, Block 5, native Inferenz. Einheit: Punkte je Partie, Margin 0 minus 0,5, z auf den Blockmitteln. Registriert in
par.12m, Auswertung `tools/pool_arena_cells.py g4_s5 t144,t145`.

| Lauf | Siege 0 : 0,5 | Margin | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- |
| t144 (g4-b19s1, 20261496) | 216 : 184 | +2,17 | 0,65 | +3,32 | 40 |
| t145 (g4-b19s2, 20261497) | 206 : 194 | +1,14 | 0,97 | +1,17 | 40 |
| gepoolt | 422 : 378 | **+1,66** | 0,59 | **+2,83** | 80 |

**Verdikt nach der Setzung in par.12m (z zwischen 2 und 3): knapp, Entscheid beim Nutzer.** Die Schwelle 3, ab der 0 den Vorschlag 0,5
von selbst abgeloest haette, ist nicht erreicht.

**Nutzer-Entscheid 2026-12-26** (*"Er spielt zumindest nicht schlechter. Bzw gleichwertig. Was an sich gut ist"*, dann *"Ja mach das"*):
`envelope_search_c` 0 ist der Vorschlag fuer die Spec des Champions. Wird ein anderes Netz als g4-b19 Champion, laeuft 0 gegen 0,5 einmal an
diesem Netz; der Lauf an g4-b08 entfaellt. Fuer den Erzeuger von g5 ist damit nichts entschieden (Grenzen unten).

| Kennzahl (0 / 0,5) | s1 | s2 |
| --- | --- | --- |
| Volle Reihen | 0,258 / 0,195 | 0,205 / 0,233 |
| Lange Reihen vollendet / begonnen | 2,95 / 3,91 gegen 3,00 / 3,93 | 3,00 / 3,96 gegen 3,05 / 3,95 |
| Volle Spalten | 1,245 / 1,398 | 1,268 / 1,383 |
| Spalten >= 4 / >= 3 | 2,38 / 3,42 gegen 2,35 / 3,43 | 2,36 / 3,40 gegen 2,39 / 3,44 |
| Strafleiste (Punkte) | 7,38 / 9,64 | 7,80 / 8,78 |
| Eigene Punkte | 71,84 / 69,66 | 71,89 / 70,76 |
| Margin | +2,17 | +1,14 |

**Netto je Runde** (0 minus 0,5, gepoolt): R1 +0,85 (z 8,2), R2 +1,59 (z 7,7), R3 +0,61 (z 1,7), R4 -0,20 (z -0,5), R5 -1,14 (z -3,4).
In Runde 1 werden 0,34 Reihen je Brett mehr fertig (z 10,2), in Runde 3 0,26 weniger (z -6,1). **Punkte je Wertungsplatte** (gepoolt, n
Paare): Mehrfarbige +0,20 (z 0,6, 148), Spezialfelder +0,16 (z 0,6, 147), Horizontale +0,07 (z 0,5, 159), Aeussere 0,00 (z 0,0, 158),
Farbenreiche -0,03 (z -0,4, 142), Diagonale -0,07 (z -0,5, 150), Eckplatten -0,21 (z -1,1, 164), Vertikale -0,27 (z -0,7, 132).

**Lesart:** der Gewinn kommt aus Strafleiste (1,61 Punkte je Brett weniger, z 5,2) und den Runden 1 und 2; bezahlt wird mit weniger vollen
Spalten in beiden Seeds (-0,15 / -0,12 je Brett, ohne eigenen Test) und einer schwaecheren Runde 5.

**Grenzen:** ein Netz-Rezept, Netz gegen sich selbst; gegen Tessa ist 0 an g4-b19 ungemessen (par.12n misst 0,5 und 1,0; an g4-b20s2 t166, par.12s). Ob ein Korpus, der ganz
ohne Huelle erzeugt wird, dem naechsten Netz beim Spaltenbau schadet, ist ungemessen: das betrifft den g5-Erzeuger, nicht den Champion.

Artefakte `g4_s5_t14{4,5}_*`; Laufzeit 4.204 s und 3.973 s, 14 Threads, GEBREMST durch das Training g4-b20.

### par.12q ERGEBNIS g4-b19 mit halber gegen volle Huelle, gemessen an der eingefrorenen Tessa (2026-12-27): der Gewinn haelt, z +2,3

Registriert in par.12n; zweite Maschine, 2026-12-26 17:22 bis 23:52. Pruefsummen der vier Artefakte gleich, Golden je 10/10. Je Lauf 400 Partien, 40 Bloecke zu
5 Seeds, Einheit Punkte je Partie, Margin Netz minus Tessa. Das Netz beginnt immer (Schieflage par.12n): die Margins sind zu hoch, D nicht betroffen.

| Lauf | Netz | Huelle | Siege | Punkte Netz / Tessa | Margin | SE |
| --- | --- | --- | --- | --- | --- | --- |
| t146 | g4-b19s1 | 0,5 | 359 : 41 | 70,55 / 46,24 | +24,31 | 1,20 |
| t147 | g4-b19s2 | 0,5 | 376 : 24 | 72,66 / 44,92 | +27,73 | 1,08 |
| t148 | g4-b19s1 | 1,0 | 360 : 40 | 67,57 / 45,21 | +22,36 | 1,18 |
| t149 | g4-b19s2 | 1,0 | 368 : 32 | 70,79 / 45,81 | +24,99 | 1,02 |

**D (halb minus voll, gepaart je Block) = +2,35, SE 1,04, z +2,27, 80 Bloecke; nach par.12n: der Gewinn haelt gegen einen fremden Gegner.** Je Seed +1,95 (z +1,2)
und +2,75 (z +2,1). D / 3,72 = 0,63. Er kommt aus den eigenen Punkten (+2,42, z +2,8); Tessas Punkte aendern sich nicht (+0,07). In Siegen ist fast nichts zu sehen
(735 gegen 728 von 800), das Netz gewinnt ohnehin gut neun von zehn Partien. Ganz ohne Huelle ist gegen die eingefrorene Tessa nur an g4-b20s2 gemessen (t166, par.12s), an g4-b19 nicht.

**Ohne eigene Regel, g4-b19 gegen g4-b01** (volle Huelle, dieselben Seeds, t148/t149 gegen t132/t133): +1,51 (SE 0,96, z +1,6), kein Unterschied nachgewiesen;
je Seed -0,09 und +3,12 (z +2,5). g4-b19 mit halber gegen g4-b01 mit voller Huelle: +3,86 (SE 0,96, z +4,0), Netz und Huelle zusammen.

| Kennzahl je Brett (Mittel der Seeds, in Klammern Tessa in denselben Partien) | halbe Huelle | volle Huelle |
| --- | --- | --- |
| Vollgemachte Musterreihen | 17,81 (15,91) | 17,71 (15,89) |
| Volle Spalten; Spalten >= 4 / >= 3 | 1,46; 2,53 / 3,52 (0,74; 2,15 / 3,05) | 1,45; 2,51 / 3,47 (0,70; 2,16 / 3,12) |
| Strafpunkte | -13,50 (-13,93) | -14,55 (-13,44) |
| Plattenpunkte gesamt | 10,88 (5,91) | 10,80 (5,34) |
| Vertikale / Aeussere / Ecken | 10,99 / 10,98 / 10,09 | 11,26 / 10,76 / 9,89 |
| Mehrfarbige / Horizontale / Diagonale | 4,78 / 1,16 / 0,40 | 4,68 / 0,92 / 0,72 |
| Farbenreiche / Spezialfelder | 0,21 / -9,22 | 0,26 / -9,29 |
| Eigene Punkte; Margin | 71,60; +26,02 | 69,18; +23,68 |

Volle Zeilen liefert `referee_arena_summary.py` nicht. **Stoerung in t148:** der Rechner lief zweimal kurz auf Akku und war 1 s im Standby; 96 nachgespielte Partien waren
gleich (Bericht der zweiten Maschine, hier nicht nachgeprueft). Artefakte `g4_frozen_tessa_t14{6,7,8,9}_*`, Bericht `report_g4_frozen_tessa_envelope.md`.

### par.12r ERGEBNIS g4-b20 gegen g4-b19, Korpus ohne ST bei gleichem Wertkopf (2026-12-27): traegt knapp, z +2,7

Gepaarte Arena, Form S ohne ST auf beiden Seiten, volle Huelle, @400, je Seed 200 Paare, Block 5, native Inferenz. Einheit: Punkte je Partie, Margin
g4-b20 minus g4-b19, z auf den Blockmitteln. Zuschnitt par.12k Nr. 2, Leseregel par.12, Auswertung `tools/pool_arena_cells.py g4_b20 t138,t139`.

| Lauf | Siege b20 : b19 | Margin | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- |
| t138 (s1, 20261488) | 214 : 186 | +1,10 | 1,05 | +1,05 | 40 |
| t139 (s2, 20261489) | 219 : 181 | +2,85 | 1,02 | +2,81 | 40 |
| gepoolt | 433 : 367 | **+1,98** | 0,73 | **+2,70** | 80 |

**Verdikt nach par.12 (z zwischen 2 und 3): traegt, aber knapp.** Ein dritter Seed laeuft nur nach Rueckfrage.

| Kennzahl (b20 / b19) | s1 | s2 |
| --- | --- | --- |
| Volle Reihen | 0,142 / 0,198 | 0,193 / 0,228 |
| Lange Reihen vollendet / begonnen | 3,03 / 3,97 gegen 2,94 / 3,83 | 3,01 / 3,85 gegen 2,98 / 3,91 |
| Volle Spalten | 1,333 / 1,253 | 1,395 / 1,225 |
| Spalten >= 4 / >= 3 | 2,41 / 3,43 gegen 2,38 / 3,35 | 2,38 / 3,42 gegen 2,39 / 3,40 |
| Strafleiste (Punkte) | 9,32 / 8,48 | 8,65 / 8,44 |
| Eigene Punkte | 70,05 / 68,94 | 72,18 / 69,33 |
| Margin | +1,10 | +2,85 |

Der Gewinn sitzt in der Platzierung (+2,86, z +6,3); dagegen steht mehr Rundenstrafe (-1,56, z -4,4). Netto je Runde (b20 minus b19): R1 -0,33 (z -3,3),
R2 +0,28 (z 1,3), R3 +0,51 (z 1,9), R4 -0,31 (z -0,8), R5 +1,27 (z 3,7). Punkte je Wertungsplatte (gepoolt, n Paare): Vertikale +0,50 (z 1,4, 162), Aeussere +0,43
(z 4,1, 145), Spezialfelder +0,33 (z 1,4, 149), Mehrfarbige +0,17 (z 0,5, 142), Diagonale +0,10 (z 0,7, 155), Eckplatten +0,07 (z 0,3, 143), Farbenreiche 0,00 (141),
Horizontale -0,12 (z -1,1, 163).

**Einordnung:** der Korpus ohne ST traegt zum zweiten Mal (g4-b08 gegen g4-b01 +2,73, par.12l), diesmal mit Linien-Teilen. Der Vergleich ist bei gleicher
Rechenzeit der Erzeugung, das Fenster ohne ST enthaelt mehr Partien. g4-b20 gegen g4-b08 ist nicht gespielt.

**VORSCHLAG, kein Entscheid:** g4-b20 als Champion-Netz von g4. Dann faellig: Huelle 0 gegen 0,5 an diesem Netz (par.12p), t151 ohne Suche
(`PREREG_difficulty_levels.md` par.15) und die Kanten der Promotion. Artefakte `g4_b20_t13{8,9}_*`; Laufzeit 4.083 s und 4.378 s, 14 Threads, GEBREMST durch das Training.

### 12s. Promotion g4-b20s2 OHNE Huelle (Nutzer-Entscheid 2026-12-27, VOR den Laeufen dieses Absatzes)

Nutzer: *"dann mach b20 ohne huelle als neuen champ"*. Champion ist damit Netz `g4-b20s2_leafeu` mit Spec Form S ohne ST und
`envelope_search_c` 0 (`models/frozen_champions/g4-b20s2/spec.json`, gleich `evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json`);
die GUI-Form mit ST ist `models/g4-b20s2_leafeu.spec.json`. `models/g4-b20s2.spec.json` bleibt die Spec der Abnahme-Arena t139 (volle
Huelle) und ist NICHT die Champion-Spec. Seed 2, weil t139 vor t138 lag; direkt gegeneinander haben die Seeds nicht gespielt.
Champion-1 ist g3-b31s1, Champion-2 Tessa v35-b16. Vorgaengerin im Server war g4-b01s1 (kein eingefrorenes Artefakt).

| Tag | Lauf | Umfang | Seeds |
|---|---|---|---|
| t151 | ohne Suche gegen Tessa ohne Suche (`PREREG_difficulty_levels.md` par.15) | 200 Paare | 20261498 |
| t164 | Gating-Kante gegen g3-b31s1 (dessen Artefakt-Spec) | 200 Paare fest, Block 5 | 20261510 |
| t165 | Anker hv1_anchor_seg2 | 50 Partien, je Seed beide Beginner | 20265101 bis 20265125 |
| t166 | eingefrorene Tessa v35-b16 (Champion-2) | 400 Partien, je Seed beide Beginner | 20267501 bis 20267700 |
| t167, t168 | Huelle 0 gegen 0,5 an g4-b20s1 und g4-b20s2 (Zelle s6) | je 200 Paare, Block 5 | 20261511, 20261512 |

**Lesart, vorab:** t164 bis t166 sind Leiter-Kanten, kein Tor; der Entscheid ist gefallen. t166 ist zugleich die erste Messung ganz
ohne Huelle gegen die eingefrorene Tessa. t167/t168 prueft die Uebertragung des Befunds von g4-b19 (par.12p) auf g4-b20: gepoolt
z <= -2 (0,5 besser) geht als Vorlage zurueck an den Nutzer, sonst bleibt die Spec. Kette: `tools/chains/entity_g4_promotion.ps1`.

**Diagnostiken (2026-12-27):** Anzeige-Fit 5b, gepoolt A -0,0205 / B 1,2546 (n 191.271 Zustaende, Val-Liste `data/window_entity_g4_val.txt`,
Spalte value_eu), steht in `server.py`; Artefakt `platt_g4-b20s2_dump_r1_5.json`. sigma/Prior 5c: Median **3,13** (n 269 Zustaende,
400 Sims, Champion-Spec; je Runde 3,47 / 2,22 / 3,43 / 3,24 / 3,15; 458,6 s, 1 Thread, GEBREMST), g3-b18s2 lag bei 3,72. Das liegt
ueber der Schwelle 3 der Checkliste. **KEIN Kandidat fuer g5** (berichtigt 2026-12-27 nach Einwand des Nutzers; hier stand das
Gegenteil): beide Gegenproben mit weniger Suchgewicht brachten nichts. `c_scale` 0,3 kostete beide Seiten zusammen zehn Punkte je
Partie (`engine/src/net_mcts/gumbel.rs`, Kommentar "GEGENPROBE"), 0,36 holte den Spaltenbau nicht zurueck
(`PREREG_gumbel_c_scale_arm.md` par.5). Beide sind an 2D-Netzen gemessen, an der Entity-Linie nicht. Der Wert ist eine
Beschreibung, kein Mangel: bei der Entity-Linie lag er beide Male ueber 3. Die Schwelle ist seit 2026-12-27 aus der Checkliste
gestrichen (Nutzer: *"Ja, streichen"*); 5c wird nur noch notiert.

**ERGEBNIS der Pruefspiele (2026-12-27): die Spec bleibt, 0 schlaegt 0,5 auch an g4-b20.** Einheit Punkte je Partie, Margin Seite A minus Seite B,
z auf den Blockmitteln. t151 steht in `PREREG_difficulty_levels.md` par.15.

| Lauf | Paarung | Siege | Margin | SE | z | Bloecke |
| --- | --- | --- | --- | --- | --- | --- |
| t164 | g4-b20s2 gegen g3-b31s1 (Champion-1) | 348 : 52 | **+20,41** | 0,76 | +26,7 | 40 |
| t165 | g4-b20s2 gegen Anker hv1_anchor_seg2 @150 | 50 : 0 | **+38,22** | 2,30 | +16,6 | 5 |
| t166 | g4-b20s2 gegen eingefrorene Tessa v35-b16 (Champion-2) | 379 : 21 | **+28,46** | 0,83 | +34,5 | 40 |
| t167 | Huelle 0 gegen 0,5, g4-b20s1 | 219 : 181 | +2,47 | 0,85 | +2,9 | 40 |
| t168 | Huelle 0 gegen 0,5, g4-b20s2 | 222 : 178 | +2,76 | 0,92 | +3,0 | 40 |
| gepoolt | t167 und t168 | 441 : 359 | **+2,62** | 0,62 | **+4,2** | 80 |

**Verdikt t167/t168 nach der Leseregel:** z ist nicht <= -2, die Champion-Spec (Huelle 0) bleibt; der Befund von g4-b19 (+1,66, par.12p)
uebertraegt sich. **Leiter nach dem Fit (Segment 2, Anker fix 1000): `g4-b20s2-env00@400` = 2211 [2141; 2294]**
(1.250 Partien, 4 Gegner), g3-b31s1_S 1895 [1825; 1972], g3-b18s2 1886 [1825; 1947], Tessa v35-b16 1672 [1621; 1729]. Die Intervalle der Leiter ueberlappen
fuer die g4-Knoten untereinander; deren Vergleich steht in den direkten Kanten.

**Beginner (t166):** das Netz beginnt 200-mal (192 Siege, +29,38) und Tessa 200-mal (187 Siege, +27,55). t166 ist mit t146 bis t149 (par.12q, dort
begann immer das Netz, andere Seeds, andere Netze) nicht gepaart vergleichbar. Golden 10/10 bei t165 und t166, Bilanz-Waechter in allen fuenf Laeufen ohne Abweichung.

| Kennzahl je Brett (A / B) | t164 | t167 | t168 | t166 | t165 |
| --- | --- | --- | --- | --- | --- |
| Volle Reihen | 0,33 / 0,12 | 0,22 / 0,18 | 0,27 / 0,20 | n. v. | n. v. |
| Lange Reihen vollendet; begonnen | 3,15 / 2,95; 4,07 / 3,79 | 3,01 / 3,01; 4,05 / 3,91 | 3,00 / 2,96; 3,92 / 3,90 | n. v. | n. v. |
| Vollgemachte Musterreihen | n. v. | n. v. | n. v. | 17,95 / 15,79 | 18,56 / 15,54 |
| Volle Spalten | 1,48 / 1,05 | 1,27 / 1,35 | 1,33 / 1,30 | 1,52 / 0,69 | 1,84 / 0,00 |
| Spalten >= 4 | 2,50 / 2,27 | 2,34 / 2,41 | 2,37 / 2,37 | 2,52 / 2,19 | 2,58 / 1,64 |
| Spalten >= 3 | 3,61 / 3,22 | 3,44 / 3,41 | 3,42 / 3,42 | 3,55 / 3,13 | 3,80 / 3,38 |
| Strafleiste (t165/t166: alle Strafpunkte) | 7,1 / 9,7 | 7,2 / 9,1 | 7,4 / 8,7 | 13,4 / 14,0 | 15,1 / 16,8 |
| Eigene Punkte | 78,1 / 57,6 | 73,8 / 71,4 | 72,8 / 70,0 | 74,2 / 45,7 | 76,4 / 38,1 |

"n. v.": das jeweilige Auswertungswerkzeug liefert die Groesse nicht.

| Punkte je Wertungsplatte | t164 (A minus B) | Huelle 0 minus 0,5, gepoolt (z) | t166 (Netz / Tessa) |
| --- | --- | --- | --- |
| Vertikale | +4,29 | +0,44 (1,2) | 12,03 / 4,77 |
| Spezialfelder | +1,96 | +0,64 (2,9) | -9,15 / -10,77 |
| Eckplatten | +1,23 | -0,19 (-0,9) | 10,41 / 8,13 |
| Horizontale | +0,81 | +0,17 (1,3) | 0,97 / 0,25 |
| Aeussere | +0,58 | +0,16 (1,4) | 10,90 / 9,79 |
| Mehrfarbige | +0,52 | +0,14 (0,4) | 4,82 / 2,08 |
| Farbenreiche | +0,13 | -0,04 (-0,6) | 0,24 / 0,21 |
| Diagonale | -0,36 | -0,14 (-1,0) | 0,41 / 0,41 |

**Lesart der Huelle:** wie an g4-b19 kommt der Gewinn aus der Strafleiste (-1,57 je Brett, z -5,4) und den Runden 1 und 2 (+0,77, z 7,8; +1,15,
z 4,9). Anders als dort kosten die vollen Spalten nichts Eindeutiges (-0,08 / +0,03 je Seed), und Runde 5 ist nicht nachweisbar schwaecher (-0,19, z -0,5).
**Grenzen:** Netz gegen sich selbst; der g5-Erzeuger ist am selben Tag eigens entschieden worden (par.12u). Artefakte `g4_promotion_t16{4,5,6}_*`,
`g4_s6_t16{7,8}_*`; Laufzeiten in `docs/measured_runtimes.md`.

**5d erledigt 2026-12-28:** Paritaets-Fixture auf `g4-b20s2_leafeu`, Hash `ec115d031e667522` (Commit `d9e80110`), in frischem Prozess ohne Variable gruen.

### 12t. Kaltstart g4-b04 (2 Schichten) und g4-b05 (4 Schichten), VOR dem Training

Nutzer 2026-12-27: *"starte parallel das training fuer das groessere netz"*. **Abweichung von par.12b/12i:** beide Zellen laufen auf dem
Korpus von g4-b20 (ohne ST, `data/.cache_g4_nost.h5`) mit dessen Linien-Teilen statt auf dem 52k-Fenster, weil g4-b20 der Champion ist
und die Zellen dort anschliessen sollen. Sonst wie par.12i Punkt 4: 8 Epochen, `lr_t_max` 8, Lernrate unveraendert 5e-5 (SETZUNG, fuer
einen Kaltstart ungemessen; steigt der Verlust-Rueckgang in Epoche 8 noch deutlich, ist das Ergebnis als untertrainiert zu lesen).
Reihenfolge b05s1, b04s1, b05s2, b04s2. Massgeblich ist g4-b05 gegen g4-b04 (t142 / t143, Seeds 20261494 / 20261495), beide kalt.
Form beider Seiten, festgelegt 2026-12-27 VOR den Netzen: S ohne ST und OHNE Huelle, wie der Champion (`S_envelope00.spec.json`; Zelle b05 in
`tools/chains/entity_g4_cell_arena.ps1`). Leseregel wie par.12: gepoolt 80 Bloecke, |z| >= 2.
Ein Vergleich gegen den warm gestarteten Champion vermengt Tiefe mit Warmstart und braucht eine eigene Registrierung.
Paritaet des nativen Pfads mit 4 Schichten vorab geprueft an einem Kunstnetz (Gewichte von g4-b20s2, Schichten 3 und 4 aus 1 und 2
mal 0,9 / 1,1): nativer Pfad meldet 4 Bloecke, groesste Abweichung 0,00014 (policy), bestanden. Die Kette prueft das echte Netz erneut.

#### ERGEBNIS (2026-12-28): 4 Schichten tragen knapp gegen 2, +1,32 Punkte, z +2,7

Artefakte `evaluations/artifacts/g4_b05_t142_*`, `g4_b05_t143_*`; je Seed 200 Paare = 400 Partien = 40 Bloecke, Margin je Partie, g4-b05 minus g4-b04.

| Seed | Siege | Margin | SE | z |
| --- | --- | --- | --- | --- |
| 1 (t142) | 203:197 | +0,10 | 0,63 | +0,2 |
| 2 (t143) | 222:178 | +2,55 | 0,73 | +3,5 |
| gepoolt, 80 Bloecke | 425:375 | +1,32 | 0,50 | +2,7 |

**Verdikt nach der Leseregel (|z| >= 2): die Tiefe traegt, aber knapp** (2 <= z < 3, `PREREG_arena_seed_variance.md` par.6), und allein durch Seed 2; die Seeds liegen
2,45 Punkte auseinander (z 2,5). Mit Seed-Anteil (tau^2 0,82) waere der SE 0,81 und z +1,6 (HERLEITUNG). Ein dritter Seed nur nach Rueckfrage.

- **Sechs Kennzahlen** (g4-b05 / g4-b04, Seed 1; Seed 2): eigene Punkte 70,0 / 69,9; 70,9 / 68,3. Strafleiste 8,67 / 8,60; 8,23 / 8,66 (gepoolt -0,18, z -0,6). Volle
  Spalten 1,28 / 1,16; 1,32 / 1,23. Spalten >= 4 2,38 / 2,41; 2,36 / 2,40. Volle Reihen 0,23 / 0,25; 0,20 / 0,22. Lange Reihen vollendet 2,97 / 2,95; 3,00 / 3,03. Wertungsplatten
  gepoolt +0,28 (z +1,5): Vertikale +0,98 (z +3,3), Eckplatten +0,44 (z +2,2), Diagonale -0,30 (z -2,2); acht Kriterien ohne Korrektur, also Hinweise.
- **Wo die Punkte herkommen:** Legepunkte +0,92 (z +2,1). Nach Runden holt g4-b05 in Runde 5 mehr (+1,03, z +2,6) und in Runde 2 weniger (-0,52, z -2,3).
- **Training** (Epoche 8, Seed 1 / Seed 2): `policy_val_loss` 1,0705 / 1,0705 gegen 1,0741 / 1,0726, Brier 0,1748 / 0,1735 gegen 0,1743 / 0,1741. Der Policy-Verlust
  faellt in Epoche 8 noch um 0,0024 bis 0,0037 in allen vier Netzen: beide Tiefen sind eher untertrainiert.
- **Bericht, kein Vergleich im Spiel:** auf demselben Val-Satz steht der warm gestartete Champion g4-b20 nach 4 Epochen bei 1,0840 / 1,0826 und Brier 0,1752 / 0,1753, also
  hinter allen vier Kaltstarts. Laenge und Start sind dabei vermengt.
- **Offen:** ob g4-b05 den Champion g4-b20 schlaegt (eigene Registrierung noetig), und was 4 Schichten in der Erzeugung kosten (in der Arena-Suche gemessen, naechster Abschnitt).
- **Keine Elo-Kante:** g4-b04 und g4-b05 haben keine Verbindung zum Anker.

#### Rechenzeit der 4 Schichten und Punkte je Rechenzeit (2026-12-28)

Nutzer 2026-12-28: *"schau mal wieviel langsamer die suche mit 4 schichten ist. dann können wir uns wieder ansehen punkte je rechenzeit"*. Aufbau: jedes Netz
gegen sich selbst, je 40 Partien, 14 Threads, Champion-Form @400, Wheel `d9e80110`, Einheit s je Partie (`depth_cost_b0{4,5}s{1,2}_20261228.json`).

| Netz | Seed 1 | Seed 2 | Mittel |
| --- | --- | --- | --- |
| g4-b04, 2 Schichten | 8,05 (GEBREMST, rund 90 s Nebenlast auf einem Kern) | 7,66 | 7,86 |
| g4-b05, 4 Schichten | 9,11 | 9,17 | 9,14 |

**4 Schichten kosten das 1,16-Fache, ohne den gebremsten Lauf das 1,19-Fache** (ganze Partie, CPU-nativer Pfad; die GPU ist nicht gemessen).

| Hebel | Punkte je Partie | Rechenzeit | Punkte je Verdopplung der Rechenzeit (HERLEITUNG) |
| --- | --- | --- | --- |
| 4 statt 2 Schichten | +1,32 (SE 0,50; mit Seed-Anteil 0,81) | 1,16 bis 1,19 | 5,2 bis 6,1 (SE rund 2 bis 4) |
| Runde 1 und 2 vierfach (`PREREG_entity_early_round_depth.md` par.7) | +4,41 (SE 0,56) | 2,23 | 3,8 (SE 0,5) |
| doppelt in allen Runden (g3-b20 mit ST) | -0,06 (SE 0,98) | nicht gemessen | kein Gewinn gezeigt |

Lesart: je Rechenzeit liegen beide Hebel in derselben Groessenordnung, der Unterschied ist nicht nachgewiesen. Die Umrechnung setzt gleichen Gewinn je
Verdopplung voraus (Annahme); Trainingszeit zaehlt nicht mit. Die Hebel schliessen sich nicht aus, ob sie sich addieren, ist ungemessen.

### 12u. ENTSCHIEDEN (Nutzer 2026-12-27): g5-Erzeugung ohne Huelle, Huelle wird zurueckgebaut

*"ja ohne hülle und bau sie auch zurück"*, auf die Frage, ob g5 so erzeugt werden soll, wie der Champion spielt.

- **Erzeugung g5:** `envelope_search_c` 0. Im Spiel gemessen (par.12m, par.12p, par.12s); als Korpus NICHT gemessen, Grund ist die Gleichheit von Erzeuger
  und gemessener Spielform.
- **Rueckbau:** der Such-Term der geometrischen Einhuellenden und seine Knoepfe verlassen die Engine. Eingefrorene Champions behalten ihr eigenes Wheel.
  Arenen gegen g4-b19 und aeltere Netze MIT Huelle brauchen danach das bisherige Wheel oder eine Spec ohne Huelle.
- **Lagebericht g4** liegt vor (`tools/chains/entity_gap_report_g4.md`); seine Frage N1 ist beantwortet (`PREREG_entity_round1_search_depth.md` par.9).
- **Reihenfolge:** erst das Wheel mit `round_sims_factor` bauen und pruefen (t170 / t171), dann der Rueckbau als eigener Bau mit eigener Pruefung (Anker,
  Champion gegen sich selbst Zug fuer Zug gleich, weil seine Spec 0 traegt).
- **Folge fuer die Schwierigkeitsstufen (gelesen 2026-12-27):** Stufe 4 "Schwer" ist Tessa (v35-b16) @400 auf der LEBENDEN Engine mit `envelope_search_c` 1,0
  (`difficulty_levels.py`, `models/frozen_champions/v35-b16/spec.json`). Ohne den Term spielte sie anders. **ENTSCHIEDEN (Nutzer 2026-12-27):**
  jedes mitgelieferte Netz behaelt seine eigene Engine-Datei (`play_engine.py`, `PREREG_difficulty_levels.md` par.24); der Rueckbau beruehrt die Stufen nicht.
- **Alte Specs:** der Parser lehnt unbekannte Schluessel ab, und die Specs der Netze tragen die Huellen-Felder. Der Rueckbau braucht eine Uebergangsregel:
  Felder entfernter Knoepfe werden angenommen, solange der Term darin aus ist (Gewicht 0), sonst Fehler mit Hinweis.

**Nachtrag 2026-12-28:** t170 / t171 sind gespielt, vierfache Suche in Runde 1 und 2 traegt klar (+4,41 Punkte je Partie, z +7,8). Die Klasse gehoert ins
g5-Rezept, mit dem Wheel aus Commit `d9e80110` oder neuer; Anteil offen, Vorschlag rund 6.000 Partien (`PREREG_entity_early_round_depth.md` par.7).

**Rueckbau gebaut und geprueft (2026-12-28; Nutzer: *"Ja, anfangen"*).** Entfernt: `envelope.rs`, der Such-Term, der Tiling-Zweig mit Wert-Anteil und alle zwoelf
`MOSAIC_*`-Knoepfe samt ihrer Spec-Felder. Das Rundenprofil des Ausflugs liegt jetzt in `self_play/excursion.rs`, Werte unveraendert. Uebergangsregel wie oben in
`net_mcts/removed_envelope_fields.rs` und `spec_env.py`: Gewicht 0 oder fehlend wird angenommen, sonst harter Fehler. Die g-Specs mit Huelle (z.B. g4-b19) brauchen
damit ein aelteres Wheel.

Bitgleich gegen das Wheel davor (`data/engine_early4`, SHA-256 `8e90bd53...`), neues Pruef-Wheel SHA-256 `4c610d5c...`:

| Pruefung | Ergebnis | Artefakt |
| --- | --- | --- |
| Champion, 20 Partien von t171 | GLEICH | `no_hull_wheel_champion_bytecheck_20261228.json` |
| Erzeugung am Champion-Netz, je 10 Spielverlaeufe policy / dice / excursion | 2.102 / 1.993 / 3.578 Records, 0 ungleich | `no_hull_selfplay_bitcheck_*_20261228.json` |
| Konservierung `hv1_anchor_seg2` | GRUEN, 1.763 Schritte | `anchor_seg2_conservation_no_hull_20261228.json` |
| Drift `hv1_wega` | ROT an derselben Stelle wie vor dem Rueckbau (Schritt 1051), Ursache Runde-5-Loeser (`PREREG_entity_early_round_depth.md` par.6) | `anchor_wega_drift_no_hull_20261228.json` |
| Rust-Tests | 592 gruen, 0 rot, 8 uebersprungen (vorher 598: 12 gestrichen, 6 neu) | |

### 12v. REGISTRIERT (2026-12-28, VOR dem Lauf): g4-b22, TD-Bootstrap im Hauptkopf (T3), zweite Maschine

Nutzer 2026-12-28: *"ja, eintrag ändern und test vormerken auf der zweitmaschine"*, dann *"dann bereite alles für die zweitmaschine vor"*.

**Frage:** traegt das Netz besser, wenn der Hauptkopf die Form der Punktedifferenz nicht vom Partie-Ende lernt, sondern vom verbuchten Teil plus der
Verteilung am Start der Folgerunde? T3 war nur aus einer Ueberlegung gestrichen (es traefe nur den Hauptkopf, und der spielt nur Runde 5); der
Hauptkopf formt im Training aber auch den gemeinsamen Rumpf, und das ist ungemessen.

**Bestand statt Neubau:** das Ziel ist seit g2-b49 Stufe `b` gebaut (`engine/py/margin_form_teacher.py`, Quelle `next_round`;
`PREREG_entity_shared_base_towers.md` par.5d), am Hauptkopf aber nie trainiert: der Arm wurde mit den Tuermen zurueckgestellt (dort par.13). Kein Manifest in
`models/` traegt diese Quelle (gezaehlt 2026-12-28); g3-b10 nutzte denselben Schalter mit Quelle `same`, ein anderes Ziel.

**Zelle:** wie g4-b19 (Fenster 52.000 Partien, Linien-Teile, Warmstart g3-b31sN, 4 Epochen, lambda 0,3 ueberall), einziger Unterschied das Form-Ziel des Rumpfs:

| Festlegung | Wert | Grund |
| --- | --- | --- |
| Horizont | Start der Folgerunde | wie Zielquelle `d`, die in den Rundenbloecken traegt (g2-b87, +1,62, z 3,34); Horizont 3 traf schlechter als 2 (`PREREG_bootstrap_horizon.md`) |
| Lehrer | g4-b19sN desselben Seeds, Ausgang `round_blocks` | das Netz ohne den Knopf, mit dem Kopf, der dort im Spiel gelesen wird |
| Anteil Partie-Ende (mu) | 0 | g2-b87 traegt mit mu 0; die Lehrer-Ziele mit mu 0,5 und 0,8 trugen nicht (g2-b73, g2-b74) |
| Geltungsbereich | nur Form | die Gewinnseite lernt weiter aus Ausgang und Suchwert (0,3 / 0,7) |
| Runde 5 | hartes Ziel | keine Folgerunde |

Bezug ist g4-b19 und nicht der Champion g4-b20: Fenster, Cache und Netze dieser Zelle liegen auf der zweiten Maschine.
**Arena:** g4-b22sN gegen g4-b19sN, beide Seiten Form S ohne ST und OHNE Huelle wie der Champion (die Lambda-Zellen spielten mit voller Huelle), @400, 200 Paare je
Seed, Block 5. Tags t174 / t175, Arena-Seeds 20261518 / 20261519.

**Leseregel (vor dem Lauf):** Margin je Partie, g4-b22 minus g4-b19, gepoolt 80 Bloecke. z >= 3: ins Trainingsrezept von g5. 2 <= z < 3: "knapp", der Nutzer
entscheidet, dritter Seed nur nach Rueckfrage. z < 2: nicht uebernommen, T3 abgeschlossen. Bericht ohne Verdikt: `policy_val_loss` und Brier je Epoche, die
sechs Standard-Kennzahlen. Der Wertverlust (Value) ist zwischen den Zellen NICHT vergleichbar, das Ziel ist ein anderes.
**Aufloesung:** wie `PREREG_entity_g4_lambda_sweep.md` par.9: SE rund 0,6, z = 3 ab rund 1,8 Punkten, mit Seed-Anteil ab 2,4 bis 2,7.
**Grenze:** der Bezug ist auf der Hauptmaschine trainiert. Der Lehrer hat dieselben Partien gesehen, die er etikettiert (wie bei g2-b87).

**Pruefung vor dem Lauf (2026-12-28):** Probelauf ueber 1 Epoche mit und ohne Knopf an 22 Dateien, beide ohne Fehler. Das Ziel gegen den echten Rest der Partie,
Grundmenge 140 Trainings-Partien (22.449 Zeilen der Runden 1 bis 4) und 80 Val-Partien (13.377 Zeilen), Einheit Punkte: mittlerer Fehler je Runde -0,57 bis +0,21,
Korrelation 0,29 bis 0,81 (steigt mit der Runde). Zum Vergleich ohne den Perspektivwechsel am Spielerwechsel: Korrelation 0,06 bis 0,45, negative
Log-Likelihood in jeder Runde schlechter. 83 Prozent der Zeilen haben eine Folgerunde.

**Ablauf:** Rezeptklasse `b22` in `models/entity_g4_train_late.recipe.json`, `tools/chains/entity_g4_lambda_sweep.ps1 -Only b22`, Anweisung
`tools/chains/entity_g4_b22_remote.md`. Start nach g4-b21 (gleiche Maschine). Aufwand (HERLEITUNG aus `PREREG_entity_g4_lambda_sweep.md` par.8): 3,6 bis 5,4 h.

**ERGEBNIS (2026-12-28): nicht uebernommen.** Artefakte `g4_b22_t174_*`, `g4_b22_t175_*`, Bericht `report_g4_b22.md`; SHA-256 aller 22 geholten Dateien
gleich der Quelle.

| Lauf | Siege | Margin je Partie | SE | z | Punkte g4-b22 / g4-b19 |
| --- | --- | --- | --- | --- | --- |
| t174 (Seed 1) | 221:179 | +1,63 | 1,03 | +1,6 | 72,3 / 70,7 |
| t175 (Seed 2) | 201:199 | +0,56 | 0,91 | +0,6 | 72,8 / 72,3 |
| gepoolt, 800 Partien, 80 Bloecke | 422:378 | **+1,09** | 0,69 | **+1,6** | |

**Verdikt nach der Leseregel (z < 2): nicht ins g5-Rezept, T3 abgeschlossen.** Ein Nachteil ist nicht zu sehen, ein Gewinn dieser Groesse waere mit 800 Partien nicht
nachweisbar. Trainingswerte Epoche 4 (Seed 1 / 2): `policy_val_loss` 1,0972 / 1,0946, Brier 0,1772 / 0,1763, wie g4-b19.

**Kennzahlen** (g4-b22 minus g4-b19 je Brett, gepoolt): Strafleiste -0,70 Punkte (z -2,5, weniger Strafe), Platzierung +1,78 (z +3,8), Wertungsplatten zusammen
-0,59 (z -2,5; Spezialfelder -0,60, Vertikale -0,49, Mehrfarbige -0,46), Runde 1 -0,41 (z -4,2), Runde 4 +1,51 (z +3,7). Lange Reihen
vollendet 3,05 gegen 3,03, volle Reihen 0,23 gegen 0,23, volle Spalten 1,28 gegen 1,28, Spalten >= 4 2,41 gegen 2,38. Das Netz spielt also etwas anders (mehr
aus dem Legen, weniger aus der Endwertung), in Summe ohne Nachweis; viele Vergleiche ohne Korrektur, Hinweise und kein Befund.
Laufzeit (zweite Maschine, 10 Threads): Training 7.169 und 8.049 s, Arena 3.258 s (GEBREMST) und 2.152 s.

### 12w. REGISTRIERT (2026-12-28, VOR dem Lauf): g4-b05 (4 Schichten) gegen den Champion g4-b20, zweite Maschine

Nutzer 2026-12-28: *"lass es auf der zweitmaschine spielen"*, auf die Frage, ob g4-b05 direkt gegen den Champion spielt oder zuerst ein dritter Seed folgt.

**Frage:** ist g4-b05 staerker als der Champion? Verglichen werden fertige Netze, nicht die Tiefe allein: g4-b05 hat 4 statt 2 Schichten, ist kalt statt warm
gestartet und lief 8 statt 4 Epochen, auf demselben Korpus. Die Tiefe allein misst par.12t (+1,32, knapp).

**Aufbau:** g4-b05sN gegen g4-b20sN, beide Seiten Champion-Form (`S_envelope00.spec.json`), @400, 200 Paare je Seed, Block 5, feste Laenge. Tags t176 / t177,
Arena-Seeds 20261520 / 20261521. Kette `tools/chains/entity_g4_cell_arena.ps1 -Cell b05ch`, Anweisung `tools/chains/entity_g4_b05_champion_remote.md`.

**Leseregel (vor dem Lauf):** Margin je Partie, g4-b05 minus g4-b20, gepoolt 80 Bloecke; der SE mit Seed-Anteil (tau^2 0,82) wird mitberichtet.

| Margin | Folge |
| --- | --- |
| z >= 3 | g4-b05 schlaegt den Champion: Champion-Wechsel und Kaltstart mit 4 Schichten als Grundform fuer g5 kommen als Vorschlag zum Nutzer |
| 2 <= z < 3 | knapp: Nutzer-Entscheid, dritter Seed nur nach Rueckfrage |
| -2 < z < 2 | kein nachgewiesener Unterschied: g4-b20 bleibt Champion, die Tiefe fuer g5 entscheidet der Nutzer mit dem g5-Rezept |
| z <= -2 | g4-b05 ist schwaecher: g4-b20 bleibt, Kaltstart mit 4 Schichten in dieser Form nicht ins g5-Rezept |

**Aufloesung:** SE rund 0,5 bis 0,6, z = 3 ab rund 1,7 Punkten. Mitberichtet: sechs Standard-Kennzahlen, Rundensaldo, Punkte je Rechenzeit (Kosten par.12t:
1,16- bis 1,19-fach je Partie, wenn beide Seiten 4 Schichten haben).

#### ERGEBNIS (2026-12-28): kein nachgewiesener Unterschied, g4-b20 bleibt Champion

Artefakte `g4_b05ch_t176_*`, `g4_b05ch_t177_*`, Bericht `report_g4_b05ch.md`; SHA-256 aller 10 Dateien gleich der Quelle.

| Lauf | Siege | Margin je Partie | SE | z | Punkte g4-b05 / g4-b20 |
| --- | --- | --- | --- | --- | --- |
| t176 (Seed 1) | 209:191 | +1,06 | 0,96 | +1,1 | 70,7 / 69,6 |
| t177 (Seed 2) | 205:195 | +1,14 | 0,81 | +1,4 | 71,3 / 70,1 |
| gepoolt, 800 Partien, 80 Bloecke | 414:386 | **+1,10** | 0,62 | **+1,8** | |

Mit Seed-Anteil (tau^2 0,82) SE 0,89, z +1,2 (HERLEITUNG). **Verdikt nach der Leseregel (-2 < z < 2): g4-b20 bleibt Champion; die Tiefe fuer g5 entscheidet
der Nutzer mit dem g5-Rezept** (vorgemerkt par.12x).

**Kennzahlen** (g4-b05 minus g4-b20 je Brett, gepoolt): Strafleiste -0,48 Punkte (z -1,8); Rundensaldo Runde 1 +0,51 (z +5,3), Runden 2 bis 5 ohne Nachweis; weniger Kosten fuer
gezogene Kuppelplatten in Runde 2 -0,49 (z -5,2) und 3 -0,61 (z -6,9); Wertungsplatten zusammen -0,26 (z -1,0). Lange Reihen vollendet 2,99 gegen 3,10, volle Reihen
0,21 gegen 0,23, volle Spalten 1,28 gegen 1,32, Spalten >= 4 2,35 gegen 2,39. Viele Vergleiche ohne Korrektur, Hinweise und kein Befund.
Laufzeit (zweite Maschine, 10 Threads): 4.238 und 3.640 s, 10,6 und 9,1 s je Partie, eine Seite mit 4 Schichten.

### 12x. VORGEMERKT fuer g5 (Nutzer 2026-12-28): Tiefenvergleich mit warmem Start auf beiden Seiten

Anlass, Nutzer 2026-12-28 nach dem ersten Seed von par.12w: *"der vergleich hinkt ein wenig. kalt gegen warmstart ist nicht ganz fair"*; auf den Vorschlag
unten: *"Ja, aufnehmen"*. Par.12w vermengt Tiefe, Startart und Epochenzahl und entscheidet nur ueber die fertigen Netze; die Tiefe allein misst
bisher par.12t (beide kalt, je 8 Epochen: +1,32, z +2,7, knapp).

**Zelle fuer den g5-Trainingsplan:** 4 Schichten, warm aus g4-b05sN, gegen 2 Schichten, warm aus g4-b20sN; g5-Korpus, Epochenzahl, Lernrate und alle uebrigen
Knoepfe gleich, 2 Seeds. Die Seite mit 2 Schichten ist die Grundzelle von g5, zusaetzlich zu trainieren sind also nur die zwei tieferen Netze.
Kennung, Tags, Seeds und Leseregel werden mit dem g5-Plan registriert, vor dem Training. Vorgeschlagen als Zelle g5-b02 in `PREREG_entity_g5_plan.md` par.4.

**Bleibende Ungleichheit:** g4-b20 stammt warm aus g3-b31, g4-b05 hat nur den g4-Korpus gesehen (8 statt 4 Epochen). Ganz gleiche Vorgeschichte haette nur
g4-b04 (2 Schichten, kalt) als Start der flachen Seite; das waeren zwei Trainings mehr und ist eine Option fuer den g5-Plan, kein Teil dieses Entscheids.

**Verhaeltnis zu par.12w:** dessen Leseregel gilt unveraendert fuer Champion und Grundform. Diese Zelle ist ein Vergleich und bleibt auch bei einem Ergebnis
ohne Nachweis im Plan; faellt par.12w mit z <= -2 aus, wird sie dem Nutzer noch einmal vorgelegt.

### 12y. REGISTRIERT (2026-12-28, VOR dem Lauf): g4-b04 (2 Schichten, kalt) gegen den Champion g4-b20

Nutzer 2026-12-28: *"eigentlich sollte b04 auch mal gegen b20 spielen. dann haben wir hier nochmal einen sauberen vergleich"*. Registriert nach Ansicht von t176
(g4-b05s1 gegen g4-b20s1, +1,06, z +1,1); t177 lief noch.

**Frage:** traegt ein Kaltstart mit 8 Epochen gegen den Warmstart mit 4 Epochen, bei gleicher Bauform (2 Schichten) und gleichem Korpus? Startart und Epochenzahl
bleiben vermengt. Hinweis dazu: bei warmem Start brachten 8 statt 4 Epochen +0,89 (z +1,3, par.12b), ohne Nachweis.

**Aufbau:** wie par.12w. g4-b04sN gegen g4-b20sN, beide Seiten `S_envelope00.spec.json`, @400, 200 Paare je Seed, Block 5, feste Laenge. Tags t178 / t179,
Arena-Seeds 20261522 / 20261523, Kette `tools/chains/entity_g4_cell_arena.ps1 -Cell b04ch`, auf der Hauptmaschine, 14 Threads. Wheel `60c8c718` (SHA-256 `7b27e43b...`);
par.12w laeuft noch auf dem aelteren Wheel. Der Champion spielte auf beiden Staenden 20 Partien gleich (`engine2_wheel_champion_bytecheck_20261228.json`).

**Leseregel (vor dem Lauf):** Margin je Partie, g4-b04 minus g4-b20, gepoolt 80 Bloecke; SE mit Seed-Anteil (tau^2 0,82) wird mitberichtet.

| Margin | Folge |
| --- | --- |
| z >= 3 | Kaltstart mit 8 Epochen ist staerker: als Startform fuer das g5-Training dem Nutzer vorlegen |
| 2 <= z < 3 | knapp: Nutzer-Entscheid, dritter Seed nur nach Rueckfrage |
| -2 < z < 2 | kein nachgewiesener Unterschied: Warmstart mit 4 Epochen bleibt, er kostet die Haelfte der Rumpfzeit |
| z <= -2 | Kaltstart ist schwaecher: Warmstart bleibt |

**Berichtigung (2026-12-28, waehrend t178, vor jedem Ergebnis dieser Zelle):** es unterscheidet sich noch ein drittes Merkmal, der Lernratenplan: `lr_t_max` 8 bei 8 Epochen
(g4-b04, g4-b05) gegen `lr_t_max` 12 bei 4 Epochen (g4-b20). Die Lernrate laeuft beim Champion also nicht aus. Alle uebrigen Trainings-Argumente der drei Netze sind je
Seed gleich, ausser Name und bei g4-b05 `entity_layers` (Vergleich der `cli_args` in den Manifesten `manifest_train_g4-b{04,05,20}s{1,2}_p_*`). "Startform" meint hier
und in par.12w das ganze Paket aus Kaltstart, Epochenzahl und Lernratenplan.

**Dreieck (Bericht, kein Verdikt):** (g4-b05 minus g4-b04) + (g4-b04 minus g4-b20) gegen (g4-b05 minus g4-b20). Passen die drei Werte zusammen, zerlegt sich
par.12w in Tiefe und Startform. SE der Summe rund 0,8, eine Abweichung unter rund 2 Punkten ist damit nicht zu sehen (HERLEITUNG).
Mitberichtet: sechs Standard-Kennzahlen, Rundensaldo.

#### ERGEBNIS (2026-12-28): kein nachgewiesener Unterschied, der Warmstart mit 4 Epochen bleibt

Artefakte `g4_b04ch_t178_*`, `g4_b04ch_t179_*`.

| Lauf | Siege | Margin je Partie | SE | z | Punkte g4-b04 / g4-b20 |
| --- | --- | --- | --- | --- | --- |
| t178 (Seed 1) | 212:188 | -0,35 | 0,81 | -0,4 | 68,9 / 69,2 |
| t179 (Seed 2) | 182:218 | -1,21 | 0,91 | -1,3 | 70,5 / 71,7 |
| gepoolt, 800 Partien, 80 Bloecke | 394:406 | **-0,78** | 0,61 | **-1,3** | |

Mit Seed-Anteil (tau^2 0,82) SE 0,88, z -0,9 (HERLEITUNG). **Verdikt nach der Leseregel (-2 < z < 2): Warmstart mit 4 Epochen bleibt die Startform fuer g5.**

**Dreieck (Bericht, kein Verdikt):** Tiefe +1,32 (par.12t) plus Startform -0,78 ergibt +0,54, direkt gemessen +1,10 (par.12w). Abweichung 0,56 bei einem SE der
Summe von rund 0,8 (HERLEITUNG): die drei Werte vertragen sich. Eine Zerlegung ist damit nicht belegt, keiner der drei erreicht z = 3.

**Kennzahlen** (g4-b04 minus g4-b20 je Brett, gepoolt): Strafleiste -0,28 Punkte (z -0,9). Wertungsplatten zusammen -0,69 (z -3,0): Vertikale -0,82 (z -2,4),
Horizontale -0,44 (z -3,2), Eckplatten -0,34 (z -1,5), Mehrfarbige -0,18, Aeussere Felder -0,15, Diagonale -0,07, Farbenreiche +0,03, Spezialfelder +0,21.
Rundensaldo Runde 1 +0,70 (z +7,8), Runde 2 -0,34 (z -1,4), Runde 3 +0,92 (z +2,9), Runde 4 +0,32 (z +0,8), Runde 5 -1,69 (z -4,4). Kosten fuer gezogene
Kuppelplatten niedriger in Runde 2 -0,48 (z -4,4) und Runde 3 -0,46 (z -5,6). Lange Reihen vollendet 3,00 gegen 3,01, volle Reihen 0,17 gegen 0,24, volle Spalten
1,23 gegen 1,29, Spalten >= 4 2,38 gegen 2,36. Der Kaltstart holt also frueh mehr und verliert es in Runde 5 und an der Endwertung; viele Vergleiche ohne Korrektur,
Hinweise und kein Befund.
Laufzeit (14 Threads, beide GEBREMST durch Sonden daneben): 4.354 und 3.561 s, 10,9 und 8,9 s je Partie.
