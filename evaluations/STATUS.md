# Mosaic-AI – Status: Projektabschluss

**Stand 2026-10-09 abends. Projektabschluss.** v35 war die letzte Generation (Nutzer 2026-10-04: *"v34 hat das
projektziel meiner meinung nach bereits erreicht"*); ihr Ergebnis `v35-b16` ist seit 2026-10-09 Champion und traegt
den Anzeigenamen **Tessa**. Eine v36 gibt es nicht. Dieses Dokument traegt nur noch den Endstand und die offenen
Nutzer-Entscheide.

**PROJEKTENDE 2026-11-28.** Nutzer: *"Wir beenden das projekt nun."* und *"Wir werden irgendwann ein neues Projekt starten. Dieses ist mittlerweile zu gross/unuebersichtlich."* Die nach dem Abschluss vom 2026-10-09 begonnene Entity-Linie (Attention-Netz, PPO ohne Suche, Abschnitt 4) ist damit beendet, ohne Tessa geschlagen zu haben: bester gemessener Stand K2 u3874 ohne Suche gegen Tessa @400 32:68 Partien, -7,8 Punkte je Partie (`PREREG_ppo_entity_training.md` par.9.13). **Tessa = v35-b16 bleibt das Schlussmodell.** Die letzte Kette (`PREREG_entity_closeout_arms.md`, Phase 1) wurde in Arm C bei Update 4549 von 4874 angehalten; alle offenen Entity-Preregs stehen auf UEBERHOLT mit Abschnitt "Projektende". Gebaut, aber nie gelaufen: `BatchEnv.drafting_overflow` (nur `cargo check`, nicht im Wheel), Stil-Eingabe, Potential-Gewichte je Runde (`--potential-round-weights`), Panel-Sonde.

Neufassung vom 2026-10-09 (`/mosaic-generation-turnover` Schritt 6, Projektabschluss). Der vollstaendige Stand davor
liegt in `../archive/history.md`, Kapitel **"Vollstaendiger STATUS-Stand vom 2026-10-09 (vor der Neufassung zum
Projektabschluss)"**, davor das Kapitel **"Generationsbericht v35 und Promotion v35-b16 (2026-10-04 bis 2026-10-09)"**.

**Pflegeregel:** wer einen Befund erzeugt, traegt ihn im selben Zug hier nach, prueft, ob ein anderer Abschnitt dadurch
falsch wird, und greppt nach den Konsumenten (CLAUDE.md, Rueckwaerts-Pruefung). **Prozesswissen steht NICHT hier**,
sondern in `../docs/` (`generation_loop.md`, `promotion_checklist.md`, `working_rules.md`, `pitfalls.md`,
`measured_runtimes.md`, `architecture_reference.md`, `engine_manual.md`).

---

## 1. WAS GERADE LAEUFT

**Nichts. Maschine frei, Projekt beendet (2026-11-28).** Letzter Lauf war Phase 1 von `PREREG_entity_closeout_arms.md` (abgebrochen in Arm C, Update 4549); kein python-Prozess, keine Kette, kein Wecker. Der Stand vom 2026-10-09 (Promotionskette v35-b16) steht in `../archive/history.md`.

**WIEDERAUFNAHME 2026-11-30 (Nutzer):** neue Linie Entity-Netz unter der Gumbel-Suche @400, erste Generation aus dem korrigierten Tessa-Korpus, vorregistriert in `PREREG_entity_search_generations.md` (OFFEN). Vor jeder Erzeugung Stufe 0: Korrekturen K1-K6 (Startsetzungs-Sicht, Vorderseiten-Leck ueber die Aktionsliste, bekannte Stapelplatten im Suchpfad, Anzeige-Leck, Sichtpruefung, blindes Ziehen als Zufallsknoten). Stand: K1 (`df1177c4`) und K2-K4 (`0ae4e120`) gebaut und committet, Anker in Drift und Konservierung GRUEN (Prereg par.10.1, par.10.3); `NUM_ACTIONS` jetzt 415, damit sind alle alten Trainings-Caches neu zu bauen. K6a gemessen: 8,6 Stapelzuege je Partie (par.10.2). Offen: K5 (Sichtpruefung, laeuft), K7 (Ausgaenge nach Namen, kein Mondkopf), Korpus-Korrektur fuer das g1-Fenster (laeuft), dann g1 kalt, dann DAgger-Afterburner. mosaic-rAI ist archiviert. Aufraeumen 2026-11-30 (Nutzer: "A und B"): nach Snapshot `1a36470f` (Dateien je Gruppe groessengleich darin geprueft) geloescht A = 1.508 PPO-Checkpoints (27,0 GB) in `evaluations/artifacts/ppo_*` und `closeout/C`, behalten `ppo_r2_k2/*_u03874.pth` und `ppo_k2_cont/*_u04374.pth`; B = 109 Dateien (0,85 GB) in `models/` (`ppo-p2-u949`, `entity_smoke_untrained`, `entity-g1-pv.pth`, Seeds `entity-s1-*` ausser `fs_entity-seed5_best` und `fs_2d-seed2_best`). Tote Verweise darauf nur noch in der beendeten PPO-Linie (`models/ppo_entity.recipe.json`, `tools/chains/ppo_*`, Default von `tools/probes/chip_allocation_probe.py`).

**DAgger-Kosten 2026-12-01 (par.10.15):** ein Netzaufruf wird im DAgger rund 2,4-mal teurer (zwei Gewichtssaetze, auch g1 zweimal geladen). Neuer Knopf `MOSAIC_LABEL_DEFERRED=1` fuehrt die Lehrer-Suchen nach den Partien gesammelt aus: Smoke 20 Partien 7,62 statt 14,65 s je Partie, Records bytegleich; Knopf seit `2d89cc55` im Rezept `entity_g1_dagger` (Records 4.033 von 4.033 gleich, vom Koordinator nachgeprueft). **DAgger-Lauf laeuft seit 2026-12-01 03:26** im Terminal-Tab (2.000 Partien, Manifest `data/manifest_g1k-dagger-tessa400_20261201_032635.json`): rund 105 s je 10 Partien (Chunks 2-3), also langsamer als der Smoke; OneDrive belegt dabei rund 2,3 Kerne (10-s-Stichprobe), Ursache des Abstands ungeprueft. Danach: Afterburner (Warmstart g1, nur DAgger-Korpus), Arenen gegen g1 und die ehrliche Live-Tessa. Batch-Plaene jetzt beim ersten Gebrauch (2,41 s je Laden gespart). Interleave mit eigener Inferenz: bitgleich, aber +75 Prozent Zeit, verworfen; eigene 2D-Inferenz fuer Tessa nicht gebaut (Herleitung rund -23 Prozent, unter der 25-Prozent-Schwelle).

**Eigene Entity-Inferenz (2026-11-30, nicht committet):** `engine/src/entity_infer.rs`, Schalter `MOSAIC_ENTITY_NATIVE=1` (Default aus). Paritaet gegen tract auf 1.200 Korpus-Zustaenden max. 4,6e-5; Self-Play @400 mit g1k 3,31 statt 5,07 s je Partie (Tessa 2D unter tract 4,27). Netz-Inferenz bleibt groesster Posten (64 % nativ), danach Tiling-Loeser (17 %). Details und Vorschlagsliste: `PREREG_entity_search_generations.md` par.10.12.

## 2. CHAMPION UND LEITER

**Champion laut `models/champion.txt`: `v35-b16_brierbest`** (seit 2026-10-09 16:4x, par.22a), Spec
`models/v35-b16_brierbest.spec.json`, byte-gleich `v34-b01_brierbest.spec.json` (sha256 `721e08f0...`;
Startkuppel-Suche, Runde 5 per Netz, Tree Reuse aus). Anzeigename **Tessa**. Der Server zieht Champion, Spec und
Anzeige-Kalibrierung erst nach einem Neustart (par.22a, 5b).

| Modell | Elo | KI95 | Quelle |
| --- | --- | --- | --- |
| **v35-b16@400 (Champion, Tessa)** | **1660** | **[1607; 1713]** | 1.050 Partien, 2 von 5 Kanten frueh gestoppt (par.22a) |
| v34-b01@400 (Vorgaenger) | 1575 | [1527; 1624] | vorher 1595; die neuen Kanten verschieben die Leiter (par.22a) |
| v32-b01@400 | 1450 | [1405; 1497] | par.22a |
| Heuristik `hv4_anchor`@150 (Anker) | 1000 | fix | Leitersegment 2 |

Stand des Fits 2026-10-09 (`elo_tracker.py report`, 92 Zeilen, kein Knoten ohne Ankerverbindung; par.22a).

**Kanten von v35-b16** (alle 2026-10-09, Register `evaluations/elo_history.csv`):

| Kante | Ergebnis | Verweis |
| --- | --- | --- |
| Tor 1 gegen v34-b01, Seeds 20261600/01 | 135:75 und 154:86, gepoolt **289:161 = 64,2 %**, Block-z +6,63, beide SPRT-Stopp | par.20a/20b |
| Replikation bis zum Deckel, Seed 20261603 | **249:151 = 62,3 %**, 200 Paare, Block-z +5,07 | par.22a |
| Anker `hv4_anchor` @150 | **46:4** (n = 50) | par.22a |
| Champion-2 gegen das Artefakt `v32-b01` | **107:43 = 71,3 %** (n = 150) | par.22a |

**Diagnostiken, gepaart gegen v34-b01** (par.22a): Brier-Regel haelt (frozen_v3 0,22688 gegen 0,22806); sigma/Prior
2,03, unter 3; R4/R4b/R5 in der Richtung leicht schwaecher, ohne Intervall. Anzeige-Kalibrierung in `server.py`
A = -0,0312 / B = 0,5870 (par.22a, 5b). Paritaets-Fixture neu erzeugt am 2026-10-09, Hash `f9892cce9c5176f0`
(`engine/tests/fixtures/net_parity_champion.txt`; par.22a Nachtrag 5d, frischer Prozess gruen).

**Artefakte:** `models/frozen_champions/v35-b16/` (Wheel `cd8995bf...`, Golden Probe 10 Sonden / 40 Partien, venv
ohne Netz, Referee-Selbsttest gruen; par.22a) und als Vorgaenger `models/frozen_champions/v34-b01/` (Promotion
2026-10-03, `PREREG_v34_window.md` par.10e). `frozen_champions/v32-b01` faellt nach der Zwei-Champion-Regel heraus
(Abschnitt 5). `.onnx`, `.pth` und Wheels der Artefakte sind NICHT im Repo.

## 3. ERGEBNIS DER SCHLUSSREIHE v35

Gegner ist der damalige Champion `v34-b01` (Tor 1, gepaartes Gating @400, gepoolt ueber die Seeds), sofern nicht
anders vermerkt; "Schnellblick" = 2 x 50 Paare (par.19.0). Alle Messungen 2026-10-04 bis 2026-10-09.

| Arm | Hebel | Ergebnis | Verweis |
| --- | --- | --- | --- |
| b01 | Fenster aus den fuenf v34-b01-Klassen, Wertmaske | 208:192 = 52,0 %, Block-z +0,92, ein Seed, nicht entschieden | par.11c |
| b02 | Fenster komplett @400 mit Modus 2 neu erzeugt (11.000 Partien) | 596:454 = 56,8 %, Block-z +4,07 | par.12e |
| b03 | Wertziel: Trajektorien-Bootstrap k = 1 | 381:269 = 58,6 %, Block-z +5,12 | par.13b |
| b05 | Trajektorien-Bootstrap k = 2 | 451:349 = 56,4 %, Block-z +3,88 | par.13d |
| b06 | Trajektorien-Bootstrap k = 3 | 455:345 = 56,9 %, Block-z +3,83 | par.13f |
| b04 | Wertziel: Margen-Bootstrap b = 20 | 674:526 = 56,2 %, Block-z +3,98; schlechtester Brier, kein Hebel ueber b02 | par.14c |
| b07 | lambda 1,0 (kein Suchwert-Anteil) | 418:382 = 52,25 %, Block-z +1,26: traegt NICHT | par.15b |
| b08 | EMA der Checkpoints | kein Tor 1, Vorab-Test negativ | par.16a |
| b08b | EMA, Auswahl am eigenen Brier-Minimum | Schnellblick gegen b02 92:108 = 46,0 %, Block-z -0,98 | par.16c |
| **b10** | Schwarm als Policy-Traeger (1.200 statt 400), keine Erzeugung | **420:270 = 60,9 %, Block-z +6,22** | par.18b |
| **b09** | +4.000 Policy-Partien @400 | **390:270 = 59,1 %, Block-z +4,15** | par.17c |
| b11 | TD(lambda) ueber den Pfad, lambda 0,5 | Schnellblick gegen b02 78:122 = 39,0 %, Block-z -3,93 | par.19.1a |
| b12 | wie b11 plus Gegnerstellungen | gegen b02 97:103 = 48,5 %, Block-z -0,43 | par.19.2a |
| b13 | halb Trajektorie k = 1, halb Rollout | gegen b02 105:95 = 52,5 %, Block-z +0,86 | par.19.3a |
| b14a | TD_LAMBDA 0,7, Trajektorie k = 1 | gegen b02 98:102 = 49,0 %, Block-z -0,35 | par.19.4a |
| b14b | value-target-lambda 0,5, Trajektorie k = 1 | gegen b02 94:106 = 47,0 %, Block-z -0,78 | par.19.4b |
| b15 | Konfidenzgewichtung s = 0,01224 | Schnellblick 108:92 = 54,0 %; volle Breite gegen b02 351:379 = 48,1 %, Block-z -1,12 | par.19.5b/19.5d |
| **b16** | **b09-Fenster, alle 1.600 Dateien Policy-Traeger (b10 + b09 gestapelt)** | **289:161 = 64,2 %, Block-z +6,63; Replikation 62,3 %, Block-z +5,07: CHAMPION** | par.20b, par.22a |
| b17 | v34-b01 plus Tree-Reuse-Spec (gleiches Netz) | 637:563 = 53,1 %, Block-z +2,22: traegt knapp | `PREREG_tree_reuse.md` par.3c |
| b18 | b16 plus Tree-Reuse-Spec | Schnellblick gegen b16 102:98 = 51,0 %, Block-z +0,29: nicht spannend | `PREREG_tree_reuse.md` par.3e |
| b19 | b16 plus Trajektorien-Bootstrap k = 1 | Schnellblick gegen b16 104:96 = 52,0 %, Block-z +0,54: kein Hebel | par.21a |
| Sonde | Tiling-Ueberraschung des Wertkopfs | kein systematischer Spielraum, Mini-Suche nicht gebaut | `PREREG_tiling_surprise_probe.md` par.3b |

"par." ohne Dateinamen = `PREREG_v35_window.md`. **Lehre:** der Hebel sass bei den Policy-Traegern (b10, b09, gestapelt
b16); keine Wertziel-Variante und keine Gewichtsmittelung legte Belegbares auf das @400-Fenster (par.13-16
Zusammenfassung, par.19.6); Tree Reuse traegt auf v34-b01 knapp, auf b16 nicht sichtbar.

## 4. PREREG-BESTAND (Stand 2026-10-09 abends: 1 OFFEN; Ziel rund 7 erreicht)

`PREREG_INDEX.md` (generiert, Stand-Zeile im Tabellenteil): **137 Dateien = 1 OFFEN + 122 ENTSCHIEDEN + 14 UEBERHOLT.** Nutzer 2026-10-09: *"Difficulty levels kannst offen lassen. Den rest
schliessen."* `asymmetric_selfplay` (par.9), `subtree_value_bias` (par.5) und `variance_scaled_cpuct` (par.5) sind als
"nicht mehr verfolgt" ENTSCHIEDEN; `v35_window` ENTSCHIEDEN (par.22a). Die eine OFFEN bleibt bewusst:

| Prereg | Was noch aussteht |
| --- | --- |
| `difficulty_levels` | ganze Leiter der GUI-Stufen auf den letzten Champion vertagt, jetzt also auf Tessa = v35-b16 |
| `luck_adjusted_value_targets` | NACH dem Abschluss angelegt (2026-11-21): Stufe 1 = Varianz-Sonde, wie viel Ergebnisvarianz das Glueck an den vier Rundenuebergaengen erklaert; **ENTSCHIEDEN 2026-11-21: STOP.** R2_z = -0,017 (95 % -0,026..-0,008, n = 5.000 Partien), alle Gegenproben gruen; Uebergangsglueck erklaert nichts Nennenswertes, Hebel A erledigt (Prereg par.8) |
| `deep_search_disagreement_precheck` | NACH dem Abschluss angelegt (2026-11-21): Vorpruefung fuer Hebel B, waehlt Tessa @5000 oft und spuerbar anders als @400 (Dissens- und Regret-Ueberschuss ueber zwei Rauschboeden, frozen_v3, Drafting R1-4); **ENTSCHIEDEN 2026-11-22: STOP** (Regret-Ueberschuss -0,003, 95 % -0,007..0,002, n = 299): die tiefe Suche ist ueber Determinisierungen selbst instabil, ein Einzelwelt-Lehrer taugt nicht als Zielquelle; Zusatzarm par.4b (Lehrer ueber die Rundengrenze) ebenfalls STOP (Regret-Ueberschuss -0,002, 95 % -0,008..0,003); Hebel B erledigt |
| `entity_attention_architecture` | NACH dem Abschluss angelegt (2026-11-21): neue Netzarchitektur (Attention ueber Spielobjekte), additiv neben dem Bestand. Gebaut: `MosaicEntityNet` (Attention ueber die 36 Zellen, laedt ohne Engine-Aenderung). Stufe 1 ENTSCHIEDEN (2026-11-22): GO zur Arena, `fs_entity` in Brier, Policy-Val und Punkte-MSE in 6/6 gepaarten Seeds vorn (Vorzeichentest p = 0,031, Policy-Val im Mittel -0,023; par.9); Einheit je Metrik ihr bester Checkpoint. Stufe 2 ENTSCHIEDEN (2026-11-23): POSITIV, Arena @400 `fs_entity` Seed 5 `_best` gegen `fs_2d` Seed 2 `_best`, 474:326 Partien, gepoolter Block-z +6,05, beide Seeds positiv; +5,96 Punkte je Partie, mehr volle Spalten (+0,15), -2,0 Strafpunkte (par.11). Diagnose gegen Tessa (par.12, kein Tor): kalt klar darunter, 22:58 Partien nach SPRT-Fruehstopp, rund 12 Punkte je Partie. Erste Generation `entity-g1` trainiert (2026-11-23, Warmstart, Fenster v35_b09 plus Tessa-Korpus, PREREG_ppo_entity_training par.2a): Val-Minimum Epoche 1-3, danach Anstieg; Ueberanpassung oder Verschiebung zu Tessa noch nicht getrennt. Leitidee der Linie (Nutzer): Suche raus, GPU-lastig, Tiling im Netz; darum Kostenbudget und Wanduhr-Zusatz gestrichen, Wanduhr erst bei PPO-P3. Tessa-Korpus fuer die erste Entity-Generation fertig: 4.000 Partien @400, `selfplay_v35-b16-policy-s400_*` (Rezept `models/entity_gen1_tessa.recipe.json`, Restlauf ab Chunk 388 mit Seed 20264488, Manifeste `data/manifest_v35-b16-policy-s400_20261122_*`). Seitenarm T (Tiling wird nie gelernt, Policy-Gewicht 0): Pilot T-V 1 von 20 Entscheiden, alle aus einer Datei (par.13); Nutzer-Entscheid: kein Hauptlauf, kein eigener Bau, das Tiling lernt PPO. Lade-Test (par.7a/7b): unter tract 0.21 Attention bis 42-mal Tessa, unter 0.23 Slot-Variante 1,1- bis 1,6-fach; das TRAINIERTE Netz (par.7c) kostet bei Batch 1 das 1,76-fache von `fs_2d` unter 0.23 und das 4,6-fache unter 0.21 (kein Tor, nur Kostenzahl fuer PPO-P3); Tessa unter 0.23 nicht bitgleich (Paritaets-Fixture rot), Wechsel liegt auf Branch `tract-0.23`, NICHT auf main, Nutzer-Entscheid |
| `critic_excursions` | ENTSCHIEDEN 2026-11-27 (par.8.2): 800 Updates Ausfluege (0,05, Spur-Schnitt) ab u3349. Kritiker besser: Wertkopf-Probe an u4149 -16,9 statt -19,3 Punkte (3,1 SE), aber weit unter -2 SE. Staerke u4149 gegen u3349 -1,07 Punkte (SE 0,51, z -2,1; Siege 0,482), Kurve -2,24/-2,69/-1,45/-1,07; volle Spalten 0,50 gegen 1,27, Platten 6,9 gegen 9,7, Strafpunkte +1,2. Nach par.5 fliegen die Ausfluege aus dem Rezept; ob der bessere Kritiker den Verlust wert ist, entscheidet der Nutzer. Heuristik-Baseline (par.3a): u3349 gegen Heuristik@150 94 von 100, +33,3 Punkte, hergeleitet rund 1.480 Elo. |
| `coupled_sibling_rollouts` | Angelegt 2026-11-26, OFFEN: gekoppelte Geschwister-Rollouts (Top-3 der Policy, K Welten je Zweig gemeinsam ausgewuerfelt) als Lehrer an Abweichungs-Stellungen und als Kritiker-Ziel, ohne Suche (Suche spaeter anhaengbar, Nutzer). R0 Klon-Einstieg `BatchEnv.clone_into` gebaut und abgenommen (par.8.1, Anker-Drift gruen), R1 Sonde an u3349 BESTANDEN (par.8.3: Rollout-Sieger mit frischen Welten +4,31 Punkte vor dem Policy-Zug, SE 0,32; trennscharf +8,66; Kopplungsgewinn nur 1,19; Kritiker-tau 0,065; 0,031 s je Rollout), R2 A/B 200 Updates ab u3349 (Ausflugs-Lauf kostete Staerke), Kontrollarme gleiche Updates und gleiche Wanduhr; R2-Kosten grob 16-fach, p/K nach R1 neu festzulegen (gemessen rund 12-fach je Update bei p 2 %, K 4). **R2 ENTSCHIEDEN 2026-11-27 (par.8.5): Signal wirkt, lohnt nicht.** p 0,25 %, K 8, ab u3349: Arm gegen K1 (gleiche Updates) +1,53 Punkte (SE 0,46, z +3,3), gegen K2 (gleiche Wanduhr, 525 Updates) -0,86 (SE 0,52, z -1,65); Zeit Faktor 2,66. Der Lehrer senkt die Strafpunkte (-0,7 bis -0,85, 3,4-4,2 SE), die Wertkopf-Probe bleibt bei rund -18 bis -19 Punkten. Kein Uebernehmen, reines PPO bleibt; P3 mit K2 u03874. |

| `play_time_rollouts` | ENTSCHIEDEN 2026-11-28 (Nutzer: Rollouts zur Spielzeit, GPU-gebuendelt, fallen nicht unter "Suche raus"): A waehlt an jeder Entscheidung unter den Top-3 per gekoppelter Rollouts (K 8, argmax beider Seiten, eigenes Netz als Gegnermodell). Gebaut und abgenommen (par.8.1/8.2: 895 Tests und Anker-Drift gruen, k = 1 gleich argmax). Gegen das eigene argmax-Netz Rauchlauf 20:0, +41 Punkte je Partie (n 20). **Gegen Tessa @400 kein Gewinn (M2, par.8.3):** beide Seeds an der unteren SPRT-Schranke, gepoolt 24:56 Partien, -8,21 Punkte je Partie (Block-SE 3,34, 80 Partien) gegen -7,8 ohne Rollouts; A ueberlaeuft mehr (+2,5 Ereignisse) und vollendet weniger Spalten. Deutung: der Gewinn ist Ausnutzung des eigenen Gegnermodells. M1 auf Nutzer-Entscheid entfallen. Geschwister-Daten fuer die Kritiker-Pruefung liegen vor. |
| `critic_pairwise_offline` | ENTSCHIEDEN 2026-11-28: Kritiker von u4374 offline auf Geschwister-Rollouts nachtrainiert (Training 7.660, Test 3.011 Stellungen aus eigenen Partien). Kein Lernen: Test-tau Basis 0,130, Regression 0,095, Regression plus Paar-Verlust 0,079 (gepaart -0,035 und -0,051, SE 0,015); Paar-Verlust lernt nur die Trainings-Stellungen (tau 0,19). Rauschdecke 0,377. Kein Trainingsarm (par.7). |
| `base_and_specialist` | **UEBERHOLT 2026-11-28 (Projektende).** Angelegt 2026-11-28, OFFEN (Nutzer: eine Basis mit Spielverstaendnis, Punkte machen und Gegner stoeren, stilunabhaengig; darauf Spezialisten; Tessa ist EIN Stil): Befund heute, PPO ueberschreibt die Basis (KL-Gewicht nach 25 Updates 0, KL zum Anker rund 4,8), Pool nur eigene Linie. Stufe 0 vorregistriert: Panel G1, U949, U2549, U4374 (ohne Suche) gegen sich, Tessa @400, HV4, HV3; additives Punkte-Modell s (Punkte machen) und d (druecken), Reste als Stil-Abhaengigkeit, Kritiker-Fehler je Gegner; Bau `--log-critic-a/b` offen, rund 2,5 h `[HERGELEITET]`. Stufen 1 und 2 nur skizziert (par.4). |
| `entity_closeout_arms` | **UEBERHOLT 2026-11-28 (Projektende).** Letzte Hebel der Linie (Tessa im Pool, GAE-Horizont, Lernrate, Stil-Gegner, Gegnerzuege, gezielter Lehrer, Stil-Eingabe) gegen reines PPO bei gleicher Wanduhr; Phase 1 in Arm C bei Update 4549 von 4874 abgebrochen, kein Arm gegen Tessa gemessen (par.9). |
| `entity_search_hybrid` | **UEBERHOLT 2026-11-28 (Projektende).** Angelegt 2026-11-28, OFFEN (Nutzer: Suche fuer einen Seitenast wieder frei): PPO-Netz IN die Suche, der vorhandene WDL-Kopf wird zweiter Kritiker auf das Ergebnis (kein neuer Kopf), Belohnung bleibt am Punkte-Kritiker. Gewichtsfrage registriert (par.6.1): Potential-Anpassung senkt die Rest-Margin-MSE um 6,6 % (Rezept-Terme) bzw. 19,5 % (Rundenprojektion), n 75.127 Entscheide; Gleichstand der Regel offen, und die Rundenprojektion verlor als Potential schon im Training (ppo par.9.8). Stufe A (A1-A4) nach Phase 1 des Abschlusses. |

| `tessa_pool_and_targeted_teacher` | Angelegt 2026-11-28, OFFEN: Arm T (26 von 512 Partien je Update gegen Tessa) und Arm G (Rollout-Lehrer nur an Ueberlauf-Stellungen), gemeinsamer Kontrollarm reines PPO bei gleicher Wanduhr, je rund 6 h. Frei seit dem M2-Ergebnis von `play_time_rollouts` (2026-11-28, kein Gewinn gegen Tessa). |
| `disagreement_search_teacher` | ENTSCHIEDEN 2026-11-27: Stufe M (Margin-Belohnung, beta 1,0) TRAEGT (par.8.3: u3349 gegen u2549 +4,16 Punkte, 8 SE, 58,2 % Siege; Vorsprung ueber den Gegner, dessen Strafpunkte 12,0 gegen eigene 9,6) und steht im Rezept `models/ppo_entity.recipe.json`. S1 faellt aus (par.8.5): Wertkopf-Probe auch nach dem Ausflugs-Lauf -16,9 Punkte; S2/S3 entfallen mit. Ordnungsfrage des Kritikers weiter in `coupled_sibling_rollouts`. |
| `ppo_entity_training` | **UEBERHOLT 2026-11-28 (Projektende).** NACH dem Abschluss angelegt (2026-11-22): PPO fuer die Entity-Linie, erst nach der ersten Generation (mit Tessa angelernt), Drafting UND Tiling ueber die Policy, Bewertung ohne Suche, P3 ohne Suche gegen Tessa @400 (umgestellt 2026-11-24); OFFEN. P0 abgenommen (2026-11-23, par.9.1): BatchEnv-Paritaet 14.598 Zustaende ohne Abweichung, Anker gruen, 143.628 Partien/h mit Netz ohne Suche. P1 Lauf 1 STEIGT (2026-11-24, par.9.2): 300 Updates zu 256 Partien, ohne Suche gegen das Startnetz 85,6 % der Partien (Block-z +45,1, Margin +22,9 Punkte), Kurve ab Update 200 fast flach; Gegner nur das Startnetz (sass im Pool), Tiling-Abweichung und vier Standard-Kennzahlen fehlen noch (BatchEnv schreibt keine Partie-Logs). Lauf 2 (512 je Update, gleiche Partienzahl) GLEICH (par.9.3, direkt Block-z +1,34), aber 22 % weniger Wanduhr; P2 laeuft mit 512 je Update (Nutzer-Entscheid, par.5); Partie-Logs, Standard-Kennzahlen und Loeser-Vergleich gebaut (par.9.4): PPO-Tiling stimmt zu 67,6 % mit dem Loeser ueberein (Startnetz 42,8 %), Runde-4-5-Punkte gleich dem Loeser, gesamt -1,2 Punkte; P2 (800 Updates, 409.600 Partien, 7,8 h) STEIGT bis u949 (par.9.5): gegen den P1-Endstand 71,1 % (Block-z +20,6, +12,6 Punkte), Zuwachs zuletzt flach; gelerntes Tiling schlaegt ab u549 den Loeser in Runde 4-5 (u949 +2,90 Punkte). P3 umgestellt: PPO-Netz OHNE Suche gegen Tessa @400 (par.5/par.6); Arena gebaut und abgenommen (par.5, `nosearch_match.py --b-tessa`); P3-Diagnose (par.9.6): u949 ohne Suche gegen Tessa @400 beide Seeds an der unteren SPRT-Schranke, 5:45, rund -20 Punkte (Wertungsplatten -6,6, Tiling Runde 2-5 rund -8,7, Strafleiste +5,5 Strafpunkte); kein GO. 1-Ply-Vorausschau ueber den Value-Kopf schadet, auch unter den Top-3 der Policy (par.9.7: 34,1 %, Block-z -14,4, -10,5 Punkte); P5 (2026-11-25, par.9.8): Belohnung eigene Punkte ungeklemmt mit Potential (Platten, faellige Strafe sofort, Huelle Row6Pair 0,25 je Stein), Kritiker erklaerte Varianz 0,9; Rauchtest-Sieger gegen u949 +1,5 Punkte bei n=200 (nicht signifikant), mehr Platten und volle Spalten, Strafleiste weiter hoeher; Rundenprojektion der Engine verworfen (-4,5 Punkte); Langlauf 800 Updates (par.9.9) MEHR PUNKTE: u1749 gegen u949 +6,25 Punkte (13 SE, 61,1 % Siege), Kurve steigt noch; volle Spalten 1,44 (Tessa 1,46), aber Strafpunkte 12,1 (Tessa 6,7) und Platten 9,8 (Tessa 14,0). Verlaengerung P5b (800 Updates ab u1749, par.9.10): u2549 gegen u1749 +2,01 Punkte (3,9 SE), formal steigend, aber der Zuwachs liegt in der ersten Haelfte (u2149 +1,95); Strafpunkte 10,1, Platten 11,2, volle Spalten 1,52, Huellenmass H 0,79 (erstmals gemessen). Keine weitere reine Verlaengerung; weiter ab u2549 mit Margin-Belohnung (`disagreement_search_teacher`, Stufe M). Entscheidend P3 gegen Tessa (ohne Suche). P3c, P4 (Tessa im Pool) und der Kontrollarm mit Sieg-Belohnung abgelegt (par.9.11, 2026-11-26); offen nur P3. Die Tessa-Werte oben (14,0 / 6,7 / 1,46) sind gegen u949 gemessen; Tessa gegen v34: Platten 9,1 (u3349 10,8, gleiche Verteilungsform), Strafpunkte 7,5-8,1 (par.9.12). **P3-Diagnose 2 (2026-11-27, par.9.13):** K2 u3874 ohne Suche gegen Tessa @400 in beiden Seeds an der unteren SPRT-Schranke (32:68 Partien, 50 Paare), Rueckstand -7,8 Punkte statt -20,3 (par.9.6); Tiling eingeholt, Rest Strafleiste (+7,8 Strafpunkte) und Platten (-5, weniger volle Spalten); Tessa nimmt mehr in die Reihen 5/6. Weitertraining u3874 -> u4374 (2026-11-28, par.9.14): +0,98 Punkte je Partie gegen u3874 (Block-SE 0,52, 2.000 Partien), kein Nachweis, Zuwachs flacht ab (Tiling R4+5 +1,6, volle Spalten -0,09, weniger Nahmen in Reihe 5/6); u4374 ist Kandidat fuer die Rollouts zur Spielzeit (M1), P3 ohne Rollouts fuer u4374 noch offen. Fenster der Linie wird vereinfacht, Ausfluege, Weg C und Temperatur bleiben (par.2b). Startnetz fuer PPO: `entity-g1` Epoche 12 (ohne Suche klar vor `_brierbest`, par.2a). ARBEITSLISTE vor P1 und gemeldete Verdachtsfaelle (u.a. Startplatzierungs-Priors aus Gegnersicht im Suchpfad, Nutzer-Entscheid): par.8a |

**Nachtrag 2026-11-21:** Index jetzt 140 Dateien = 2 OFFEN + 124 ENTSCHIEDEN + 14 UEBERHOLT (drei neue Zeilen oben; luck_adjusted_value_targets und deep_search_disagreement_precheck entschieden).

`difficulty_levels` bleibt auf Nutzer-Entscheid offen (einziger Nutzen fuer die GUI: Leiter der Stufen auf Tessa).

## 5. OFFENE NUTZER-ENTSCHEIDE

**Erledigt 2026-10-09 abends** (Nutzer: *"V32 raus. Loeschen kannst wie vorgeschlagen"*): Loeschung nach
`docs/closeout_deletion_inventory.md` Abschnitt 5 ausgefuehrt (26387 Dateien, 29942.2 MB: alle Trainingscaches, Arme ohne
b02/b10/b16, Fortsetzungsstaende, alte Knoten, Artefakt `frozen_champions/v32-b01`, Smoke-Dateien, `engine/target`,
`dist/Mosaic-AI`, `build`; 32 Ketten-Skripte per `git rm`), vorher daily-Snapshot `60e490bd`, Verifikation und restic-Beleg je
Gruppe. Preregs geschlossen (Abschnitt 4). Nach dem Loeschen von `engine/target` baut der naechste `cargo`-Lauf komplett neu.

Noch offen:
1. **Direkte Kante b16 gegen b10: ENTSCHIEDEN, wird nicht gefahren** (Nutzer 2026-10-09 abends: *"Wir machen keine kante
   mehr gegen b10"*). b10 war dafuer im Baum geblieben und ist damit Loeschkandidat (69,3 MB, restic), nur auf Freigabe.
2. **Claude-Partien g13/g14 gegen Tessa** (Nutzer 2026-10-08: erst gegen das finale Modell; das ist jetzt v35-b16).
3. **Server-Neustart**, damit die Anzeige Champion, Spec und Kalibrierung von v35-b16 zieht (par.22a, 5b). Ob er seit
   16:4x erfolgt ist: ungeprueft.
4. **Push** (Abschnitt 7).
5. Verbliebene N-Gruppen der Loeschvorlage (Korpora 2.471 MB, b02, b10 [s. Punkt 1], Nebenstaende b16/v34-b01, `hv2_generator`,
   Release-Zip `dist/Mosaic-AI_v1.1-alpha31.zip`, `player_profiles.json.bak`): bleiben, bis der Nutzer anders entscheidet.
6. Aeltere Punkte aus dem frueheren Abschnitt 6 (Code-Review 2 #17-#19, Budget-Knopf der Hilfsknoten, Gruppe B des
   Aufraeumens, Sichtluecke bei gezogenen Stapelplatten, `-Deep`-Lauf der Backup-Verifikation u. a.) stehen woertlich
   im Archivkapitel vom 2026-10-09; ohne Gegenwort gelten sie am Projektende als nicht mehr verfolgt (Vorschlag, kein
   Entscheid). Der `-Deep`-Lauf ist am 2026-10-09 gefahren (Loeschprotokoll).

## 6. VERWEISE UND LAUFZEITEN (gemessen)

| Was | Wo |
| --- | --- |
| Kostentabelle aller Laeufe | `../docs/measured_runtimes.md` (v35 ab Abschnitt "v35-Fenster, Training und Tor 1, gemessen am 2026-10-04") |
| Promotions-Checkliste | `../docs/promotion_checklist.md` |
| Loesch-Inventar zum Abschluss | `../docs/closeout_deletion_inventory.md` |
| Projektueberblick | `../docs/project_overview.md` |
| Englische Darstellung | `../README.md`, Abschnitt "Current Status" |
| Herleitungen v35 und Promotion | `PREREG_v35_window.md` par.9-22a |
| Chronik bis zur Neufassung | `../archive/history.md`, Kapitel "Generationsbericht v35 und Promotion v35-b16" und "Vollstaendiger STATUS-Stand vom 2026-10-09" |

Planungsgroessen aus v35 (exklusiv, sofern nicht vermerkt; Quelle `docs/measured_runtimes.md` und die genannten Absaetze):

| Aufbau | Dauer | Quelle |
| --- | --- | --- |
| Erzeugung @400, Modus 2, 11 Threads | 5,20-6,92 s je Partie; v35-b02 11.000 Partien 18,9 h | measured_runtimes, Erzeugung v35-b02 (2026-10-05) |
| Training Warmstart 12 Epochen, cuda | 1.676,8 s (2,04 M Samples, b02) bis 2.086,8 s (2,83 M, b16) | measured_runtimes; par.20b |
| Tor 1 je Seed, 200 Paare @400, 10 Threads | 7.100-7.300 s (17,5-18,2 s je Partie) | measured_runtimes, Arm-Kette 2026-10-06/07 |
| Schnellblick 2 x 50 Paare | 3.319 s (b18, 2026-10-09) | `PREREG_tree_reuse.md` par.3e |
| Arm ohne Erzeugung und Blockbau (b16) | 3,0 h | par.20b |
| Promotionskette v35-b16 | 4 h 27 min (Replikation 7.397 s, Bloecke 1-9 GEBREMST) | par.22a |

## 7. RELEASE UND PUSH-STAND

**Abschluss-Release gebaut 2026-10-09 19:08** (Nutzer: *"Leg den build an"*): `tools/build_release.py` (PyInstaller onedir, rund
30 s Analyse und Bau, Zip wenige Sekunden) -> `dist/Mosaic-AI_v1.1-alpha35.zip`, 43,1 MB gepackt, 91,0 MB entpackt, 127 Eintraege.
Inhalt geprueft: `models/champion.txt` = `v35-b16_brierbest`, `alphazero_v35-b16_brierbest.onnx`, `v35-b16_brierbest.spec.json`,
`mosaic_rust.cp314-win_amd64.pyd` (Wheel-Stand cd8995bf), README_GAME, engine_manual. Das Zip ist wie das alpha31-Zip NICHT im
restic-Backup (`dist/` ausgeschlossen); wer es behalten will, legt es ausserhalb ab. `dist/Mosaic-AI/` ist durch den Build neu
entstanden (Build-Ausgabe, nicht gesichert). Das alte `Mosaic-AI_v1.1-alpha31.zip` (v31-b01) liegt weiter daneben.



**25 Commits vor `origin/main`, NICHT gepusht** (`git rev-list --count origin/main..HEAD` am 2026-10-09; letzter Commit
`a3fa6be3`, 2026-10-09 16:50:03). Kein Push ohne Anweisung. Vor einem Push: `cargo test --release --no-run` (CLAUDE.md,
pre-push-Hook) und der Pfad-/Namens-Pruefbefehl aus CLAUDE.md.

Im Arbeitsbaum, nicht committet: `player_profiles.json` (veraendert, Server-Seite) und `player_profiles.json.bak`
(unverfolgt); beide nie committen. Die Neufassung von `evaluations/STATUS.md` und das Kapitelpaar in `archive/history.md` sind mit dem
Abschluss-Commit vom 2026-10-09 abends eingecheckt.
