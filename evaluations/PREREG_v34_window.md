<!-- STATUS: ENTSCHIEDEN | Frage: Wie wird das v34-Fenster zugeschnitten und erzeugt (letzte Generation dieser Architektur), und traegt ein Arm? | Beleg: v34-b01 ist Champion seit 2026-10-03 (par.10e): Replikation gegen v32-b01 285:115, Block-z +10,00; Elo 1595 [1546; 1646]. Die Arme E2 (z -0,36) und E4 (z +0,96) tragen nicht (par.10b/10c). Rest: Paritaets-Fixture (5d) nach der v35-Erzeugung. -->

# Vorregistrierung: das v34-Fenster

**Angelegt 2026-09-27 als ENTWURF**, vor dem Generationswechsel v33 -> v34
(`/mosaic-generation-turnover`). **v34 ist die letzte Generation dieser Such- und Netzarchitektur**
(Nutzer 2026-09-27: *"Mir scheint wir kommen mit unserer aktuellen Suche und Netz Architektur an die
Decke. Somit werden wir v34 noch fahren und uns dann ueberlegen welche alternativen Ansaetze es
gibt"*). Sie faehrt das Paket der v33-Generation (par.3); danach werden alternative Ansaetze
geprueft, keine v35 im selben Rahmen.

Stand v33 (`PREREG_v33_window.md`): `v33-b01` hat Tor 1 formal getragen (420:380 = 52,50 %, Block-z
+1,41, par.10), die Fensterarme b02/b03/b04 sind davon nicht unterscheidbar (par.6d), `v33-b02`
verfehlt Tor 1 gegen den Champion (405:395, par.6e). **Keine Promotion** (Nutzer 2026-09-27),
Champion bleibt `v32-b01`.

## par.1 ZUSCHNITT: b04-Form (ENTSCHIEDEN 2026-09-27)

**Nutzer:** *"Ok, dann Takte es so ein"* auf den Vorschlag, den Zuschnitt von `v33-b04` zu
uebernehmen (`PREREG_v33_window.md` par.6c/par.6d): **die ganze v34-Erzeugung plus aus aelteren
Generationen NUR die Policy-Traeger des Traeger-Manifests**; das policy-maskierte Altmaterial
(alte Sockel-Nichttraeger, alte Schwarm-Klassen) faellt weg. Begruendung: vier Arme
ununterscheidbar, b04 ist das kleinste Fenster (1.381 statt 2.947 Dateien bei b01; Ersparnis an
Bloecken, Monolith und Training UNGEMESSEN, die b04-Trainingszeit lief unter Nebenlast), und das
v34-Paket wird nicht durch Altmaterial ohne die neuen Knoepfe verduennt.

| Generation | Klasse | ins Fenster | Policy-Ziel |
| --- | --- | --- | --- |
| G (v34-Erzeugung, neu) | policy | alle (Soll 400) | ja |
| G | value-wegc (Weg C, Huellenknopf an, par.5 Punkt 2) | alle (Soll 400) | nein |
| G | value-excursion (KL-Abzweig) | alle (Soll rund 400) | nein |
| G-1 (v33-Erzeugung, `v32-b01-*`) | policy | NUR Traeger | ja |
| G-2 (v32-Erzeugung, `v31-b01-*`) | policy | NUR Traeger | ja |

Traeger-Zahlen aus `tools/generate_carrier_manifest.py --pick` -> `data/policy_carrier_manifest_v34.json`;
v33 hatte 135 aus G-1 und 45 aus G-2 (`PREREG_v33_window.md` par.1), fuer v34 UNGEPRUEFT bis zum
Lauf des Werkzeugs. Die Kette bricht ab, wenn das Fenster Nicht-Traeger aus G-1/G-2 enthaelt.

**Trainings-Seed 20260961** (Vierer-Schritt, `docs/generation_loop.md`: v33 20260957), alle Arme
derselbe. **Val-Pool:** nur Dateien der G-Erzeugung, Muster nach dem Versionsnamen (par.5 Punkt 1).

## par.2 TORE

Wie `PREREG_v33_window.md` par.2: **Tor 1** gegen den besten Stand der eigenen Linie (den
Generator), Seeds 20261600/20261601 a 200 Paare, Blockgroesse 5, *"z >= +1,96 oder gepoolt >= 52,5
Prozent ohne Gegenbefund"*, Block-z ueber `tools/gating_block_z.py`. **Tor 2a** `sp_voll` des neuen
Sockels gegen den v33-Sockel (Nicht-Unterlegenheit), **Tor 2b** volle Spalten im Tor-1-Lauf.
**Champion-Kante** gegen `v32-b01` berichtet (`docs/generation_loop.md`, Falle 1), falls der
Generator nicht der Champion ist. **Stufenregel gilt** (par.5 Punkt 4): loest GENAU EINER der beiden
Seeds einzeln Block-z >= +1,96 aus, laeuft Seed 20261602 mit identischen Einstellungen; Verdikt auf
dem gepoolten Block-z ueber alle gelaufenen Seeds, Kriterium unveraendert
(`PREREG_v33_window.md` par.2a).

### par.2a NUTZER-ENTSCHEID 2026-10-01 23:10: Tor 1 gegen den Generator entfaellt, direkt die Promotions-Kante

Nutzer, als Tor 1 gegen `v33-b01` lief: *"erachte ich nur bedingt als sinnvoll. ich denk wir bedienen hier
nur den prozess. ich haett die r5 kette vorgezogen und dann mit v34 und der optimierten r5 die promotion
gemacht"*; auf Rueckfrage: Kette abbrechen, Promotion messen, Champion spielt "wie er heute spielt".
Tor 1 gegen `v33-b01` wurde nach rund 15 min abgebrochen (kein Artefakt, keine Wertung), verwaiste
Prozesse beendet. **Stattdessen, vor dem Lauf registriert:**

* **A:** `v34-b01_brierbest` mit `models/v33_gating_r5net.spec.json` (Startkuppel-Suche an, Runde 5 per
  Netz, R5-Verdikt `PREREG_r5_net_vs_solver.md` par.6d). **B:** Champion `v32-b01_brierbest` mit seiner
  eingefrorenen Spec `models/frozen_champions/v32-b01/spec.json` (Loeser in Runde 5, ohne
  Startkuppel-Suche), also so, wie er heute spielt.
* Seeds 20261600/20261601 a 200 Paare, 400 Sims, Blockgroesse 5, SPRT 0,001 wie Tor 1, `--log-games`,
  Stufenregel par.2 (dritter Seed 20261602 bei Widerspruch). Kriterium wie Tor 1: z >= +1,96 oder
  gepoolt >= 52,5 % ohne Gegenbefund; danach Nutzer-Entscheid und `/mosaic-champion-promotion`.
* **Zuordnung, vorab benannt:** ein Gewinn gehoert dem Paket "v34-Netz plus Startkuppel-Suche plus
  Runde 5 per Netz", nicht dem Netz allein; der R5-Anteil ist ueber Stufe 1/2 gesondert belegt.
* Die Kette `tools/night_v34_chain.sh` bleibt fuer Schritt 1-5 (Fenster, Training) der Bezug; ihre
  Schritte 6-7 sind fuer v34 ersetzt durch `tools/v34_promotion_gate.sh`.

**ERGEBNIS par.2a (2026-10-01 23:06 bis 2026-10-02 00:45, exklusiv bis auf zwei kurze python-Prozesse
um 23:3x, seedgetrieben ohne Wirkung):** beide Seeds per SPRT vorzeitig entschieden.

| Seed | v34-b01-r5net : v32-b01 | Paare | gepaarte Differenz je Paar | volle Spalten je Seite A / B |
| --- | --- | --- | --- | --- |
| 20261600 | **141:79** | 110 | +0,564 [+0,315; +0,812] | 1,182 / 0,868 |
| 20261601 | **98:42** | 70 | +0,800 [+0,531; +1,069] | 1,186 / 0,814 |
| gepoolt | **239:121 = 66,4 %** | 180 | | Block-z **+7,37** (36 Bloecke) |

**Verdikt: das Kriterium ist klar erfuellt** (beide Seeds einzeln >= +1,96, keine Stufenregel).
Zuordnung wie vorab benannt: dem Paket v34-Netz plus Startkuppel-Suche plus Runde 5 per Netz.
Promotion selbst: Nutzer-Entscheid, danach `/mosaic-champion-promotion`. Vollstaendigkeit: alle 360
Partien mit 5 abgerechneten Runden (`floor_per_round`), Schritte 180-223; Wanduhr 3.725,8 s und
2.195,0 s (16,94 / 15,68 s je Partie, 10 Threads).

## par.3 DAS PAKET: was sich gegenueber v33 aendert

| Aenderung | Quelle | Stand |
| --- | --- | --- |
| Fenster b04-Form | par.1 | entschieden |
| Ausflug zweigt nach Rundenprofil x Policy-Diskrepanz ab (`MOSAIC_EXCURSION_KL_WEIGHT` 1), Record-Feld `branch_kl` | `PREREG_targeted_branching.md` par.7 | Quelltext gebaut, NICHT kompiliert |
| Ausflug mischt die verdeckte Welt am Abzweig neu (`excursion_reshuffle`) | Code-Review #14 | gebaut, Wheel f27f8ff6 |
| Spiegelknopf, Stichentscheide 50:50 (`tie_mirror_p` 0,5) | `PREREG_tie_mirror.md` | gebaut |
| getrennte Label-RNG (`label_rng_split`) | Code-Review #13 | gebaut |
| Einpass-Konsum in der Suche (`single_pass_other_val`) | `PREREG_evaluator_pretests.md` par.5b | **AN** (Nutzer 2026-10-01): A/B 415:385, z +1,04 (par.8d dort), Kostentor -39,4 % je Partie; Env `MOSAIC_SINGLE_PASS_OTHER_VAL=1` im Rezept, damit auch die Label-Pfade ihn lesen |
| Runde 5 per Netz statt Loeser (`r5_net_solver` 0) | `PREREG_r5_net_vs_solver.md` | **AN** (Nutzer 2026-10-01): A/B 495:305, z +10,17 (par.6a dort); Env `MOSAIC_R5_NET_SOLVER=0` im Rezept. R5-Policy-Ziele werden Besuchsverteilungen; das Label 4->5 (`exact_round5_outcome`) laeuft weiter ueber den Loeser |
| Trainings-Arm E2 (Margen-Schwellen am WDL-Logit) | `PREREG_evaluator_pretests.md` par.8a, STATUS 6.17 | Bau offen (rund ein halber Tag) |
| Trainings-Arm E4 (Angebots-Bedarfs-Abschnitt im Encoder, additiv) | `PREREG_evaluator_pretests.md` par.8c | Bau offen (1-2 Tage laut Recherche-Bericht) |

**E2-Arm, Bau-Stand 2026-10-01 nachts (Agent, Quelltext, NICHT ausgefuehrt; Kernbefunde vom
Koordinator am Code geprueft):** Verlust = Mittel von 5 BCEs P(Marge > t) = sigmoid(z - t/s_r),
t in {-10,-5,0,5,10}, z = Logit-Differenz des WDL-Kopfs (`neural_net.py:1838`, zwei Ausgaenge
[Niederlage, Sieg]; derselbe `logit_diff` wie im Wertverlust, `train.py:651`), s_r je Runde lernbar
(Start ln 10, Muster des Vortest-Lesers), keine Modellschicht. An t = 0 ist das Ziel `winner`
(Gleichstand wie registriert). Flags `--margin-thresholds` (Default aus), `--margin-threshold-weight`
(1,0). **Cache-Neubau noetig:** `endgame_margin` ist der Runde-5-Wurzelwert, keine Marge
(`corpus_dataset.py:1374-1384`); neuer Knopf `MOSAIC_CACHE_FINAL_MARGIN=1` schreibt `final_margin`
(`scores_unclamped`-Differenz) und steht in beiden Cache-Schluesseln. Name `v34-b02`, sonst Rezept
wie `v34-b01`. **Einschraenkungen, vorab benannt:** der t = 0-Term addiert Gewicht auf den harten
Ausgang (Vermengung mit einem Hard-Outcome-Effekt; Alternative: nur die vier Schwellen ungleich 0,
Nutzer-Entscheid offen); der Vortest lief auf Drafting R1-4, der Arm greift auf alle Records mit
bekanntem Ausgang.
**NUTZER-ENTSCHEID 2026-10-02 VOR dem Training:** *"ohne die 0, wie im urspruenglichen Vorschlag"* --
Schwellen **t in {-10, -5, +5, +10}** (Recherche-Bericht `RESEARCH_evaluator_architecture_external_2026-09-25.md`
E2 nannte genau diese vier; die 0 kam erst mit dem Vortest-Leser in `PREREG_evaluator_pretests.md` par.4
dazu). Damit entfaellt die Vermengung mit einem Hard-Outcome-Effekt; der Vortest prueft streng genommen
den Leser MIT der 0 (Abweichung benannt). Umgesetzt in `engine/py/margin_thresholds.py`
(`MARGIN_THRESHOLDS`), Tests 24 gruen.

**E4-Arm, Zuschnitt REGISTRIERT 2026-10-02 (Bau 2026-10-01 nachts, kompiliert und getestet 2026-10-02:
Lib-Tests 768 gruen inkl. 8 E4-Tests, Python-Suite 390 gruen, Anker-Invarianz auf dem Wheel
`9449b63c...` gruen):** Knopf `MOSAIC_SUPPLY_DEMAND_FEATURES=1`, Abschnitt `engine/src/supply_demand.rs`,
**48 Werte = 2 Spieler (Zieher zuerst) x 6 Musterreihen x 4 Groessen**, ueber ALLE legalen Steinzuege
zusammengefasst (Quellen nicht getrennt): A groesste Steinzahl ohne Ueberlauf / Kapazitaet, B ein Zug
fuellt genau (0/1), C ein Zug fuellt ueberhaupt (0/1), D kleinster Ueberlauf beim Fuellen min(x,4)/4.
A, B, D sind die Vortest-Groessen (par.8c der Bewerter-Prereg), C macht D eindeutig. Eingabe 888 -> 936,
additiv: der Basisvertrag (Hash `6ef829e564c58bd5`) bleibt 888, die Engine erkennt ein E4-Modell an
seiner Breite, Warmstart null-initialisiert die neuen Spalten (`train.py:1852-1866`). Name `v34-b03`,
sonst Rezept wie `v34-b01`. Einschraenkung, vorab benannt: die Gegnerseite ist durch den Vortest nicht
gedeckt (dort nur die eigene Seite). Nach dem Training Netz-Gesundheit gegen `v34-b01` (Normen, tote
Einheiten, Ankopplung der 48 Spalten, Val-Brier), dann A/B.

**VORGEMERKT als Folge-Arm E4b (Nutzer 2026-10-02: *"das hoert sich vernuenftig an, kannst
registrieren. ob und wie es traegt wird sich zeigen"*):** die Groessen getrennt nach QUELLE,
Sonnenseite gegen Mondbereich (Vorschlag aus `RESEARCH_evaluator_architecture_external_2026-09-25.md`
E4: "groesste Menge der passenden Farbe aus EINER Sonnenseite", "aus dem Mondzug"), 96 Werte statt 48,
Eingabe 984. Spieltechnischer Grund: ein Mondzug kann den Startspielerstein (-2) bringen und nimmt nur
oberste Steine, ein Sonnenzug schiebt den Rest auf die Mondseite (`engine_manual.md` 4B/4C).
Reihenfolge: NUR wenn E4 traegt; vorher ein eigener Vortest der getrennten Groessen (Muster par.8c,
Luecke gegen den Trunk), da die Trennung ungetestet ist.

**Zuordnung, vorab benannt:** die Erzeugungs-Knoepfe fahren gemeinsam; ein Tor-1-Gewinn des
Grundarms ist dem Paket zuzuschreiben, keinem Einzelknopf. Einzeln lesbar sind nur die Trainings-Arme
E2/E4 gegen den Grundarm (gleiches Fenster, gleicher Seed) und die Offline-Pruefung des
KL-Abzweigs (`PREREG_targeted_branching.md` par.7a).

**Vor der Erzeugung zu pruefen (Record-Feld-Regel):** brauchen E2 oder E4 ein Merkmal, das NICHT
aus den heutigen Records rekonstruierbar ist, muss das Feld VOR der Erzeugung in die Records.
E2 liest Endstand/Marge (heute in den Records, `scores`, `scores_unclamped`), E4 rechnet aus dem
Zustand; beides UNGEPRUEFT, wird vor dem Start am Code geprueft.
**Geprueft 2026-09-27:** E2 braucht die Endmarge je Partie, die Records tragen `scores` und
`scores_unclamped` (`engine/src/self_play.rs:4954-4991`); E4 rechnet aus dem Record-Zustand, der
E4-Vortest lief genau so auf v33-Records (`PREREG_evaluator_pretests.md` par.5c, Einschraenkung:
Records mit offener Wahl rekonstruiert `json_to_state` nicht, par.5c). **Kein neues Record-Feld
vor der Erzeugung noetig**; die E4-Einschraenkung ist beim Encoder-Bau zu loesen (dort liegt der
Zustand, nicht das JSON, vor -- beim Bau pruefen).

## par.4 ABNAHMEN DER ERZEUGUNG (je Klasse)

* **Manifest-Diff** gegen die v33-Erzeugung (`manifest_v32-b01-*`): erwartet `model`, `seed`,
  `version`, `spec` (falls der Generator wechselt), `recipe`, die neuen `engine_config`-Schluessel
  (`tie_mirror_p`, `label_rng_split`, `excursion_reshuffle`, `excursion_kl_weight`, ggf.
  `single_pass_other_val`, `r5_net_solver`) und `mosaic_env`. Jede weitere Abweichung stoppt.
* **Waechter `expect_engine_config`** aus dem Rezept gegen die Chunk-Prozesse (gebaut, b00a9e09).
* **Smoke-Lauf** mit gesetzten Knoepfen vor dem Start (STATUS 3e).
* **Tor 0** je Klasse, **Tor 2a** am Sockel.
* **Spiegelknopf:** Anteil `tie_mirrored` je Klasse nahe 50 % (Binomial-CI ueberdeckt 0,5).
* **KL-Abzweig:** Abnahme nach `PREREG_targeted_branching.md` par.7 (Median der Werkzeug-KL am
  ersten Ausflug-Record ueber dem 75-%-Quantil aller Drafting-Stellen).

## par.5 OFFENE ENTSCHEIDE (vor dem Start, Nutzer)

1. **Generator: ENTSCHIEDEN 2026-09-27 `v33-b01`** (Nutzer: *"Generator is v33-b01"*). Rezept
   eingetragen: `models/alphazero_v33-b01_brierbest.onnx`, Spec `models/v33_generation.spec.json`
   (byte-gleiche Kopie von `v32_generation.spec.json`, sha256 `4a3f9db3...` beide geprueft),
   Versionen `v33-b01-<Klasse>`, Seeds 20260946 / 47 / 48. Vorlage war: nach `docs/generation_loop.md` ("Generator = bester Stand von N-1", Tor 1 ist das
   Ratschen-Tor, nicht das Champion-Tor) ist das **`v33-b01`**: es hat Tor 1 formal getragen, b02
   nicht, b03/b04 hatten keins. Die Nicht-Promotion betrifft den Champion, nicht den Generator.
   Alternative `v32-b01` (Champion): dann traegt die Erzeugung dieselben Versionsnamen wie die
   v33-Erzeugung (`v32-b01-policy` ...), Namenskonflikt, eigenes Muster noetig. **Vorschlag:
   `v33-b01`** (Versionen `v33-b01-<Klasse>`, Val-Pool `^selfplay_v33-b01-`).
2. **Schwarm-Klasse: ENTSCHIEDEN 2026-09-27** (Nutzer: *"Mach weg c (mit aktiviertem
   huellenknopf)"*): dritte Klasse ist **`value-wegc`** (Weg C: argmax-Spiel mit einer Abweichung
   an zufaelliger Stelle, value-only, wie `v33-b03`) statt `value-tempc-nohull`, **Huellenknopf
   AN** (Spec wie Sockel und Ausflug, `envelope_search_c` 1,0 in `models/v32_generation.spec.json:6`,
   geprueft 2026-09-27; beim Generatorwechsel die byte-gleiche Spec unter dem Generatornamen).
   Gruende: die Vielfaltssonde fand fuer den temperierten Schwarm nur +1,1 %
   (`PREREG_v33_window.md` par.9, "falscher Ort"); Tor 0 0,598 volle Spalten je Seite gegen 0,974
   bei Weg C (b03); Weg C ist die Vergleichsbasis der KL-Abnahme (`PREREG_targeted_branching.md`
   par.4/par.7). **Vorbehalt:** als ERSATZ der dritten Klasse ist Weg C ungemessen; b03 hat ihn nur
   ZUSAETZLICH ins Fenster gelegt (ohne messbaren Beitrag).
3. **E1 / R5 in der Erzeugung: ENTSCHIEDEN 2026-10-01** (Nutzer: *"E1 an, Runde 5 mit Netz, Seed 2 nicht
   wiederholen"*): beide an, ueber das `env` des Rezepts (`models/v34.recipe.json`), Waechter
   `expect_engine_config` single_pass_other_val true / r5_net_solver false. **Vor dem Start:** Kostentor
   der Erzeugung mit beiden Knoepfen (Muster E1-Kostentor, je 100 Partien), weil die Netzsuche in
   Runde 5 bei 100 Sims ungemessen kostet.
4. **Stufenregel fuer Tor 1: ENTSCHIEDEN 2026-09-27, gilt auch fuer v34** (Nutzer: *"Ja gilt"*),
   Wortlaut par.2. Vorlage war: (dritter Seed bei Widerspruch): galt fuer v33, ob sie Pflicht wird,
   sollte nach dem Einsatz entschieden werden (`PREREG_v33_window.md` par.2a). Bei v33 loeste sie
   nicht aus.
5. **Warmstart** der Arme: vom Generator (v33-Praxis: warm vom Generator `v32-b01`).
6. **Sims des Sockels** (Nutzer-Frage 2026-09-27: *"ob wir mehr sims fuer den sockel andenken
   sollen"*). Heute 100. Bestand, am Kopf der Preregs gelesen 2026-09-27:
   * `PREREG_search_depth_column_optimum.md` par.8e (2026-09-13, Champion v28-b02): Staerke
     saettigt bei 400 (@100 45:105, @200 53:97, @600 74:76 jeweils gegen @400); der KORPUS verliert
     mit der Tiefe monoton volle Spalten (1,098 / 0,958 / 0,895 / 0,820 je Seite bei 100 / 200 /
     400 / 600, @100 gegen @400 z +3,74), nur ueber die Vollendung. Betriebspunkt 100 blieb;
     Sockel @100 4,40 h gegen @400 8,29 h.
   * `PREREG_reanalyze_label_depth.md` par.A5 (2026-09-03, v23): 200 Policy-Dateien mit @400
     nachgelabelt, Arena 75:85 (p 0,55), argmax-Spalten 0,445 gegen 0,515, Value-Kopf unbewegt.
   Die Befunde stammen von v28 bzw. v23, also sechs bzw. elf Generationen zurueck; ob sie fuer
   v33-b01 noch gelten, ist UNGEMESSEN.
   **ENTSCHIEDEN 2026-09-27: 100 Sims wie bisher** (Nutzer: *"Lass ihn mal bei 100 sims"*), kein
   Sims-Arm.

## par.6 REZEPT

Erzeugung: `models/v34.recipe.json` (Rezeptdatei, `docs/working_rules.md`), Aufruf je Klasse
`python -X utf8 -u self_play.py --recipe models/v34.recipe.json --class <klasse>`, als Kette
`tools/night_v34_generate.sh` (noch zu schreiben). Platzhalter bis zum Entscheid par.5: `model`,
je Klasse `version` und `seed` (Vorschlag 20260946 / 47 / 48 im Vierer-Schritt nach v33 42 / 43 /
44), `excursion_kl_weight` 1 in der Ausflug-Klasse. 3 x 4.000 Partien, 100 Sims, 11 Threads wie v33.

Training: Referenz-Manifest des v33-Grundarms (`models/manifest_train_v33-b01_*.json`), Rezept
unveraendert (warm, 12 Epochen, lr 5e-5 cosine, WDL, nortv, lambda 0,7, `--select-by-brier`);
erwartete Manifest-Abweichungen `load`, `name`, `file_list`, `cache_file`, `seed`, `val_pool`.

## par.7 VORPRUEFUNGEN VOR DEM START

### par.7a Smoke-Lauf des Rezepts (2026-10-01, exklusiv, Wheel 1.1.0)

`MOSAIC_DATA_DIR=data/probe_v34smoke python -X utf8 -u self_play.py --recipe models/v34.recipe.json
--class <klasse> --games 20 --version smoke-v34-<klasse>`, je Klasse nacheinander.

**Erster Versuch ROT, Rezeptfehler gefunden:** `expect_engine_config` war rezeptweit und trug
`excursion_kl_weight: 1`, das nur die Ausflug-Klasse setzt; der Waechter brach `policy` vor dem
ersten Spiel ab (`excursion_kl_weight: erwartet 1, Engine meldet 0`), ohne Spur in `data/`.
**Behoben:** Waechter-Erwartung je Klasse (`classes.<name>.expect_engine_config` ergaenzt bzw.
ueberschreibt die rezeptweite, `tools/recipe_config.py::expected_engine_config`, eingehaengt in
`self_play.py`, `train.py`, `tools/paired_gating.py`; 4 neue Tests, Rezept-Tests 104 gruen). Im
Rezept erwartet `value-excursion` 1, `policy` und `value-wegc` erwarten 0 (faengt auch ein
Env-Leck). Rezept-sha256 danach `5ca42e9b1592...`.

**Zweiter Versuch GRUEN** (Grundmenge je Klasse 20 angeforderte Partien, Einheit Partie):

| Klasse | Waechter | Partien (Haupt / Ausflug) | Records | `tie_mirrored` True / False (Partien) | `branch_kl` | s je Partie (n = 20) |
| --- | --- | --- | --- | --- | --- | --- |
| policy | gruen, 6 Knoepfe | 20 / 0 | 3.953 | 11 / 9 | auf 0 Records | 2,54 |
| value-wegc | gruen, 6 Knoepfe | 20 / 0 | 3.979 | 8 / 12 | auf 0 Records | 2,61 |
| value-excursion | gruen, 6 Knoepfe | 10 / 10 | 3.275 | 6 / 14 | auf genau 10 Records = erster Record jedes Ausflugs, Werte 0,09-3,92 | 1,90 |

Manifest je Klasse: `recipe` mit `path`, `sha256`, `class`, `content`, `overrides` (nur `games` und
`version`, wie gewollt), `engine_config_check` (Abweichungen leer), `mosaic_env`
(`MOSAIC_R5_NET_SOLVER=0`, `MOSAIC_SINGLE_PASS_OTHER_VAL=1`, `MOSAIC_STACK_DRAW_RESEARCH=1`, dazu
`MOSAIC_DATA_DIR` des Smokes); `engine_config` meldet die sechs erwarteten Werte. `tie_mirrored` ist
je Partie einheitlich und in allen 60 Partien gesetzt (25 True). **Keine Planungsgroesse:** n = 20
je Klasse, die Ausflug-Klasse zaehlt Ausfluege als Partien mit. Die Smoke-Dateien liegen in
`data/probe_v34smoke` (Loeschliste des Generationswechsels).

## par.8 KOSTEN

### par.8a Kostentor der Erzeugung, GEMESSEN 2026-10-01 (par.5 Punkt 3, exklusiv, Wheel 1.1.0)

`bash tools/v34_cost_gate.sh`: Generator `v33-b01`, Spec `v33_generation.spec.json`, Flags der
Klasse `policy` aus dem Rezept (ohne `--recipe`, damit der Loeser-Arm nicht am Waechter scheitert),
E1 in BEIDEN Armen an, Seed 20261698, 11 Threads, 100 Sims. Grundmenge je Arm 100 Partien,
Einheit Sekunden Wanduhr je Partie (Manifest `laufzeit`, `data/probe_v34costgate`).

| Arm | `r5_net_solver` (engine_config) | Partien | Zuege | Wanduhr | s je Partie |
| --- | --- | --- | --- | --- | --- |
| Loeser in Runde 5 | True | 100 | 19.840 | 244,6 s | 2,446 |
| Netz in Runde 5 (v34-Rezept) | False | 100 | 19.907 | 272,7 s | 2,727 |

**Ergebnis: Runde 5 per Netz kostet in der Sockel-Einstellung +11,5 % je Partie** (+0,28 s). Ein
Lauf je Arm, keine Streuung gemessen. Netzzeit je Runde-5-Entscheidung @100 als HERLEITUNG:
28,1 s Mehr-Wanduhr x 11 Threads auf 3.223 Records mit Runde 5 im Netz-Arm (zaehlt alle
Record-Arten der Runde) ergibt rund 0,1 s Faden-Zeit mehr je Runde-5-Record; nicht je echter
Entscheidung gemessen (`PREREG_r5_net_vs_solver.md` par.6b).

**Planungszahl Erzeugung (HERLEITUNG):** v33 12,99 h; E1 -39,4 % (Kostentor v33, Sockel) und
R5-Netz +11,5 % (hier, Sockel) ergeben multiplikativ rund 12,99 x 0,606 x 1,115 = 8,8 h, WENN
beide Faktoren fuer alle drei Klassen gelten (UNGEPRUEFT fuer Weg C und Ausflug). Direkter
Anhalt: der Sockel mit beiden Knoepfen lief hier 2,73 s je Partie, 4.000 Partien also rund
3,0 h fuer die Sockel-Klasse.

### par.8b Herleitungen vor der Messung (Stand 2026-09-27)


* Erzeugung v33: 12,99 h fuer 3 x 4.000 Partien (`PREREG_v33_window.md` par.9). Mit E1 rund
  7,9 h, WENN die -39,4 % des Kostentors (gemessen nur an der Sockel-Einstellung, je 100 Partien)
  fuer alle Klassen gelten; UNGEPRUEFT fuer Weg C und Ausflug. Weg C lief bei b03 20:02-00:44 fuer
  4.000 Partien, 10 Threads, UNTER NEBENLAST (keine Planungsgroesse).
* Tor 1 rund 3,4 h (2 x 40 Bloecke a rund 150 s).

## par.9 ERZEUGUNG UND ABNAHMEN (2026-10-01)

**Erzeugung** (`bash tools/night_v34_generate.sh`, Nutzer-Freigabe 2026-10-01, 10:06:42-17:25:01, Exit 0):
je Klasse 400 Dateien / 4.000 Partien, Rezept-Waechter je Klasse gruen (6 Knoepfe), **0
`[Watchdog]`-Zeilen** in der Aufgabenausgabe (obere Schranke fuer verworfene Panics plus
Deadlines, Review #23). Wanduhr (Manifest `laufzeit`, 11 Threads): policy 9.472,7 s (2,37 s je
Partie), value-wegc 9.474,3 s (2,37 s), value-excursion 7.335,7 s (1,83 s); **zusammen 7,30 h**
gegen 8,8 h hergeleitet (par.8a). Nebenlast waehrend policy: drei Datei-Edits per kurzem `python`
(je rund 1 s), gemeldet; seedgetrieben, also ohne Wirkung auf die Partien.

| Abnahme (par.4) | Ergebnis |
| --- | --- |
| Manifest-Diff je Klasse gegen v33 (`manifest_v32-b01-*`) | **GRUEN**: erwartet `cli_args.model/seed/spec/version`, `version`, `spec_file.path` (Inhalt gleich), Rezept-Block, `mosaic_env`, neue `engine_config`-Schluessel. Zusaetzlich, erklaert: `engine_config.return_order_random_p` 0,0 -> 0,81 (v33 meldete noch der Elternprozess, behoben 2026-09-27; `cli_args` gleich), neuer Block `engine_config_parent`, `r5_solver_iterative`/`r5_solver_node_budget` (Default aus/200), `value-wegc` threads 10 -> 11 (im Rezept vermerkt) |
| Waechter `expect_engine_config` | **GRUEN** je Klasse, Abweichungen leer |
| Tor 0 je Klasse (`corpus_sanity_check.py`) | Exit 0 in allen drei Klassen; Kennzahlen unten |
| **Tor 2a** (Sockel, n = 8.000 Seiten) | `sp_voll` **0,921 (+-0,017)** gegen **0,966 (+-0,017)** bei v33 (`v32-b01-policy`): **GERISSEN** (-0,045; z rund -3,7, HERLEITUNG aus den beiden 95-%-Intervallen). Nach `PREREG_v30_window.md` par.3 H4/Punkt 5: Nutzer-Vorlage, keine stille Fortsetzung |
| Spiegelknopf (`PREREG_tie_mirror.md` par.3 Punkt 2) | **GRUEN**: 49,03 / 48,95 / 48,35 % gespiegelte Hauptpartien (Fenster 47-53 %), `tie_mirror_acceptance_v34.json` |
| KL-Abzweig (`PREREG_targeted_branching.md` par.7) | **GREIFT**: Median 1,095 gegen q75 0,804 der Referenz, `excursion_kl_acceptance_v34.json` |

**Sechs Standard-Kennzahlen je Klasse** (`corpus_sanity_<klasse>.json`, je 4.000 Partien / 8.000
Seiten; Margin per Konstruktion 0), Sockel v33 zum Vergleich:

| Kennzahl | Sockel v33 (`v32-b01-policy`) | **Sockel v34** | value-wegc v34 | value-excursion v34 |
| --- | --- | --- | --- | --- |
| volle Reihen / Fuellstand | 0,092 / 2,95 | **0,070 / 2,89** | 0,071 / 2,90 | 0,079 / 2,94 |
| volle Spalten / >= 4 / >= 3 | 0,966 / 2,26 / 3,21 | **0,921 / 2,21 / 3,13** | 0,942 / 2,22 / 3,13 | 1,032 / 2,27 / 3,16 |
| Strafleiste (Steine je Partie und Seite) | 4,99 | **5,76** | 5,71 | 4,97 |
| eigene Punkte | 53,33 | **49,70** | 50,10 | 53,51 |
| Plattenpunkte k1 / k3 / k4 / k5 / k6 | 7,07 / 3,34 / 10,29 / 8,87 / -9,41 | **6,83 / 3,21 / 10,16 / 8,98 / -9,57** | 6,91 / 3,15 / 10,11 / 8,94 / -9,53 | 7,57 / 3,14 / 10,27 / 9,21 / -9,45 |

**Spalten nach `tie_mirrored` getrennt** (Seiten, `tie_mirror_acceptance_v34.json`): Sockel 0,907
gespiegelt (n 3.922) gegen 0,933 ungespiegelt (n 4.078); value-wegc 0,920 / 0,962; value-excursion
1,017 / 1,046. Auch der ungespiegelte Sockel liegt unter v33 (0,933 gegen 0,966): der Spiegelknopf
erklaert den Rueckgang hoechstens zum Teil. Weitere Kandidaten, UNGEPRUEFT: Generatorwechsel
(`v33-b01` baute in Tor 1 gepoolt 1,024 gegen 1,060 volle Spalten je Seite, par.10 der v33-Prereg),
E1 und R5-Netz bei 100 Sims (ihre A/B liefen bei 400 Sims und zeigten dort MEHR volle Spalten und
WENIGER Strafleiste, `PREREG_evaluator_pretests.md` par.8d, `PREREG_r5_net_vs_solver.md` par.6a).
Nicht gedeutet; Entscheid beim Nutzer.

### par.9a Diagnose des Tor-2a-Risses (2026-10-01, Nutzer: Option 1, ohne neue Partien)

Die Kostentor-Korpora (par.8a: `data/probe_v34costgate`, v33-b01, Sockel-Flags, E1 an, Runde 5 per
Loeser bzw. Netz, je 100 Partien, Seed 20261698; `data/probe_e1gate`: v32-b01, E1 aus/an, je 100
Partien, Seed 20261699) aus restic `a3755374` in den Scratchpad zurueckgeholt (nicht nach `data/`),
ausgewertet mit `tools/corpus_sanity_check.py` und einem gepaarten Vergleich.

**R5 Loeser gegen Netz bei 100 Sims, GEPAART:** in **100 von 100** Partien ist der Spielerzustand am
ersten Runde-5-Record in beiden Armen identisch; alle Unterschiede entstehen in Runde 5. Grundmenge
100 Partien (Einheit Partie, beide Seiten summiert; 95-%-Intervall ueber Partien):

| Netz minus Loeser | je Seite | je Partie | z | Partien mit Unterschied |
| --- | --- | --- | --- | --- |
| eigene Punkte | **-3,54** | -7,08 +- 2,36 | **-5,9** | 97 |
| groesste Strafleiste in Runde 5 (Steine) | **+0,57** | +1,13 +- 0,43 | **+5,2** | 79 |
| volle Spalten | -0,045 | -0,09 +- 0,15 | -1,2 | 30 |
| volle Reihen | -0,025 | -0,05 +- 0,06 | -1,7 | 6 |

Anderer Sieger in 24 von 100 Partien. **Groesse und Richtung decken sich mit dem Tor-2a-Riss**
(Sockel v34 gegen v33: Punkte -3,63, Strafleiste +0,77, Spalten -0,045, Reihen -0,022). Lesart als
HERLEITUNG, nicht gemessen: die Netzsuche in Runde 5 bei 100 Sims verliert im Self-Play gegen sich
selbst Punkte und fuellt die Strafleiste; das ist KEINE Staerkeaussage (beide Seiten spielen gleich,
das A/B bei 400 Sims Kopf an Kopf gewann das Netz 495:305, `PREREG_r5_net_vs_solver.md` par.6a, und
dort hatte das Netz WENIGER Strafleiste). Der Spiegelknopf (par.9: gespiegelt -0,026 Spalten am
Sockel) und der Generatorwechsel kommen fuer die Spalten dazu, ungetrennt.

**E1 aus gegen an bei 100 Sims** (v32-b01, ungepaart, je 200 Seiten): Punkte 53,38 / 53,26,
Strafleiste 4,96 / 4,85, volle Spalten 1,090 / 0,990 (+-0,105), volle Reihen 0,085 / 0,130. Kein
Hinweis auf Punkte oder Strafleiste; die Spalten-Differenz liegt innerhalb der Streuung.

**NUTZER-ENTSCHEID 2026-10-01 zum Tor-2a-Riss:** *"nur spielen wir nicht mit 100 sims"* und *"das wurde
nur gewaehlt fuers self play"*, auf Rueckfrage: die 100 Sims sind allein die Kosten-Einstellung der
Erzeugung, gespielt wird mit 400. Der Riss gilt als Self-Play-Effekt von Runde 5 per Netz (par.9a),
Tor 2a ist AKZEPTIERT, kein A/B bei 100 Sims, weiter mit dem Grundarm `v34-b01` (Fenster, Training,
Tor 1 bei 400 Sims). Nutzer dazu: *"eigentlich ist es kein fairer vergleich wenn du loeser mit 200 sims aus dem v33 korpus
gegen das netz mit 100 sims im v34 korpus vergleichst"*. Festgehalten: Tor 2a dieser Generation
vergleicht zwei Sockel mit VERSCHIEDENER Runde-5-Methode (v33 Loeser, Knotenbudget 200; v34 Netz,
100 Sims) und ist darum kein Generator-Vergleich unter gleichen Bedingungen; die gepaarte Diagnose
par.9a stellt dieselben beiden Methoden gegeneinander. **Ab der naechsten Generation** (beide Sockel
mit Netz in Runde 5) ist Tor 2a wieder gleich bedingt; bis dahin taugt die v34-Zahl 0,921 als
Bezug nur fuer Sockel mit derselben Runde-5-Methode.

**NACHTRAG 2026-10-02 (`PREREG_r5_net_vs_solver.md` par.6e/par.6f):** am Erzeugungspunkt schlaegt das Netz
mit 400 R5-Sims das Netz mit 100 Kopf an Kopf (464:336, z +7,56), und mehr R5-Suche senkt im Self-Play
die Punkte BEIDER Seiten (Sim-Leiter, 400 gegen 100 rund -4,5 je Seite). Faehrt v35 Runde 5 mit 400
Sims, ist Tor 2a v35 gegen v34 wieder NICHT gleich bedingt (Netz @400 gegen Netz @100); der Satz
"ab der naechsten Generation wieder gleich bedingt" gilt dann erst ab v36. Ob Netz @100 Kopf an Kopf
gegen den Loeser verliert, bleibt ungemessen.

## par.10 ARME E2 UND E4: TRAINING UND NETZ-GESUNDHEIT (2026-10-02)

Beide Arme mit Fenster, Split, Seed und Rezept von `v34-b01` (Ketten `tools/v34_e2_arm.sh`,
`tools/v34_e4_arm.sh`); Val-Menge identisch (147 Dateien, `cmp` in der Kette). E2: Manifest-Diff gegen
v34-b01 nur `cache_file`, `margin_thresholds`, `margin_threshold_weight`, `name`. Trainingsdauer 3.411,9 s
(E2) und 3.045,7 s (E4), je 12 Epochen.

**Gegatetes Netz, aus dem Log bestimmt (Code-Review 2 #1, `train.py:2879-2881`):** E2 schreibt KEIN
`_brierbest` (Brier-Minimum in Epoche 1 = `best_epoch`), gegatet wird `v34-b02_best`; E4 schreibt
`_brierbest` (Epoche 3), gegatet wird `v34-b03_brierbest`.

| Arm | Val-Brier bestes (Epoche) | Epoche 12 | Verlauf |
| --- | --- | --- | --- |
| v34-b01 Grundarm | 0,18527 (4) | 0,18545 | flach |
| v34-b02 E2 | 0,18546 (1) | 0,18613 | steigt ab Epoche 1 |
| v34-b03 E4 | 0,18501 (3) | 0,18532 | durchgehend unter dem Grundarm |

Unterschiede unter der Aufloesung der Offline-Metrik (Bezug `project_offline_metric_resolution_limit`);
E2 traegt im gegateten Netz nur eine Epoche Schwellen-Training (Auswahlregel `--select-by-brier`, vorab
registriert), der A/B misst also eine schwache E2-Dosis.

**Netz-Gesundheit gegen den Warmstart `v33-b01_brierbest`** (Gewichte, kein Datensatz): keine NaN/Inf
in allen vier Staenden; BN-Gamma mit |g| < 1e-3 in keiner der vier BN-Schichten (0 Einheiten, als
Ersatzgroesse fuer tote Einheiten, Aktivierungen NICHT gemessen). Relative Gewichtsaenderung zum
Warmstart: b01 3,96-15,62 %, b02 1,45-13,60 % (nur eine Epoche), b03 3,25-12,78 % je Schicht; Normen
aller drei innerhalb 1 % voneinander, auffaellig nur `value_head.2` bei E2 (+13,60 %, die Schwellen
teilen den WDL-Logit). **Ankopplung der 48 E4-Spalten** (`flat_branch.0.weight`, Spaltennorm, n = 48
gegen 888): neu median 0,262 (min 0,127, max 0,723), alt median 2,366 (p10 1,004); gestartet bei 0
(Warmstart null-initialisiert), nach 3 Epochen also angekoppelt, rund ein Neuntel der Altspalten,
keine Spalte tot oder dominant. Verdikt: beide Arme gesund, weiter zum A/B gegen `v34-b01`.

### par.10a A/B der Arme gegen v34-b01, REGISTRIERT 2026-10-02 VOR dem Start

A = Arm (E2 `v34-b02_best`, E4 `v34-b03_brierbest`), B = `v34-b01_brierbest`, beide Seiten mit
`models/v33_gating_r5net.spec.json` (Startkuppel-Suche, Runde 5 per Netz, so wie v34-b01 die
Promotions-Kante gefahren hat, par.2a). 400 Sims, je 200 Paare, Blockgroesse 5, fester Umfang (SPRT
1e-12), `--log-games`, 10 Threads. **Seeds:** E2 20261684/85, E4 20261686/87 (20261682-89 am
2026-10-01 frei geprueft; 20261682/83 gehen an das R5-A/B 400 gegen 200). **Leseregel wie Tor 1
(par.2):** Arm traegt bei gepooltem Block-z >= +1,96 oder gepoolt >= 52,5 % ohne Gegenbefund;
Stufenregel: loest GENAU EINER der beiden Seeds einzeln z >= +1,96 aus, laeuft der dritte Seed
(E2 20261688, E4 20261689). **Folge:** traegt ein Arm, misst EINE Promotions-Kante den besseren der
tragenden Arme gegen den Champion (Muster par.2a); traegt keiner, bleibt die Promotions-Kante von
v34-b01 (par.2a) die einzige. Promotion nur auf Nutzer-Entscheid. Vor dem ersten A/B ein Probelauf
E4 gegen v34-b01 (5 Paare, 50 Sims, eigener Ausgabepfad), weil ein Netz mit Eingabebreite 936 noch
nie durch `paired_gating.py` lief.

### par.10b ERGEBNIS A/B E2 gegen v34-b01 (2026-10-02 11:31-15:23, `tools/v34_arms_ab_chain.sh`, exklusiv)

| Seed | v34-b02 (E2) : v34-b01 | Block-z |
| --- | --- | --- |
| 20261684 | 192:208 | -0,85 |
| 20261685 | 203:197 | +0,29 |
| **gepoolt** | **395:405 = 49,4 %** | **-0,36** (80 Bloecke) |

**Verdikt nach par.10a: E2 traegt NICHT** (kein Seed >= +1,96, keine Stufenregel). Einschraenkung wie in
par.10 benannt: das gegatete Netz hat nur eine Epoche Schwellen-Training. Die sechs Kennzahlen (Reihen,
Spalten, Strafleiste, Plattenpunkte, Punkte, Marge) liegen in `ab_v34-b02_vs_v34-b01_s2026168{4,5}*.json`
samt `_plate_points`/`arena_columns_`-Artefakten; die Auswertung folgt nach der Kette (waehrend der
Arena laeuft kein Python-Lauf). Laufzeit je Seed rund 1 h 57 min (40 Bloecke, 400 Partien).

### par.10c ERGEBNIS A/B E4 gegen v34-b01 (2026-10-02 15:23-20:25, `tools/v34_arms_ab_chain.sh`, exklusiv)

| Seed | v34-b03 (E4) : v34-b01 | Block-z |
| --- | --- | --- |
| 20261686 | 205:195 | +0,46 |
| 20261687 | 208:192 | +0,98 |
| **gepoolt** | **413:387 = 51,6 %** | **+0,96** (80 Bloecke) |

**Verdikt nach par.10a: E4 traegt NICHT** (z +0,96 < +1,96, 51,6 % < 52,5 %; kein Seed >= +1,96, keine
Stufenregel). Richtung beide Seeds positiv, passend zum etwas besseren Val-Brier (par.10), aber unter
der Schwelle. **Folge (par.10a):** keine weitere Promotions-Kante; Kandidat bleibt `v34-b01` mit der
Kante par.2a. E4b (Quellen getrennt) entfaellt nach seiner Bedingung ("nur wenn E4 traegt", par.3).
Sechs Kennzahlen: Auswertung folgt aus den Artefakten `ab_v34-b03_vs_v34-b01_s2026168{6,7}*.json`.
Laufzeit: Seed 20261686 2 h 19 min, Seed 20261687 2 h 44 min (je 400 Partien, exklusiv).

### par.10d NUTZER-ENTSCHEID 2026-10-02 abends: v34-b01 wird promoviert

Nach den Verdikten par.10b/par.10c (kein Arm traegt) auf die Vorlage "Kandidat ist v34-b01 mit der Kante
par.2a": *"ja er wird promoviert"*. Promoviert wird das PAKET der Kante par.2a: Netz
`v34-b01_brierbest` mit `models/v33_gating_r5net.spec.json` (Startkuppel-Suche, Runde 5 per Netz).
Ablauf `/mosaic-champion-promotion` (Checkliste `docs/promotion_checklist.md`) nach dem Neustart der
Maschine (Nutzer: Neustart nach dem R5-A/B 400 gegen 200).

### par.10e PROMOTION v34-b01 (2026-10-02 23:53 bis 2026-10-03 05:11, `tools/v34_promotion_chain.sh`, exklusiv)

Ablauf `docs/promotion_checklist.md`. `models/champion.txt` = `v34-b01_brierbest`, Champion-Spec
`models/v34-b01_brierbest.spec.json` (byte-gleich `v33_gating_r5net.spec.json`, sha256 `721e08f0...`:
Startkuppel-Suche, Runde 5 per Netz). Wheel live `9449b63c...`.

**Elo-Kanten** (Register `evaluations/elo_history.csv`, fuenf Zeilen 2026-10-02/03):

| Kante | Ergebnis | Aufbau |
| --- | --- | --- |
| Gating gegen v32-b01, Seeds 20261600/01 (par.2a) | 141:79 und 98:42, frueh gestoppt nach 110/70 Paaren | paired_gating, SPRT 0,001 |
| **Replikation bis zum Deckel**, Seed 20261603 | **285:115 = 71,3 %**, 200 Paare, Block-z **+10,00** | paired_gating, SPRT 1e-12, Champion mit eingefrorener Spec |
| Anker `hv4_anchor` @150 | **45:5** (n = 50 fest) | frozen_referee_match, Worker 150 Sims / c_puct 0,3 ausdruecklich; Handshake ROT (Cross-Aera, vorgesehen), Golden GRUEN |
| Champion-2 gegen das Artefakt `v31-b01` | **108:42 = 72,0 %** (n = 150) | frozen_referee_match, Handshake GRUEN, Golden GRUEN |

**Elo nach dem Fit:** `v34-b01@400` **1595 [1546; 1646]** aus 960 Partien (2 von 5 Kanten frueh
gestoppt); `v32-b01@400` 1460 [1416; 1507] (vorher 1472, die neuen Kanten verschieben die Leiter).
**Transitive Pruefung, HERLEITUNG:** v34 gegen v32 rund +135 Elo (Fit-Differenz), v32 gegen v31 rund
+27; erwartet gegen v31 also rund +162 Elo = 71,8 %, gemessen 72,0 %.

**Pflicht-Diagnostiken, gepaart gegen v32-b01:**

| | v32-b01 | **v34-b01** | Paarungs-Beleg |
| --- | --- | --- | --- |
| R4: Value-Kopf Steigung / R2 | 0,456 / 0,408 | 0,457 / 0,419 | eingefrorenes Substrat (sha256 `f2e173d1...`, game_ids gegen die Referenz geprueft 2026-10-02); Eingabe-Sonde 0,087 / 0,034 beidseits identisch |
| R4: Punkte-Kopf Steigung / R2 | 1,250 / 0,327 | 1,225 / 0,331 | dieselben |
| R4: Vorzeichen-Anker | 50/70 | 50/70 | dieselben |
| R4b: Trunk -> Marge / Siegwahrscheinlichkeit | 0,940 / 0,910 | 0,930 / 0,905 | Decke 0,983 / 0,914 |
| R4b: Koepfe realisiert (Margenskala) | -2,28 | -2,08 | dieselben |
| R5: Value-Daempfung (Steigung) / R2 | 0,177 / 0,328 | **0,272 / 0,392** | Kennlinie BITGLEICH (a = -0,78786, b = 0,39438), 24 Zustaende x 6 Kombinationen |
| R5: Punkte-Kopf Steigung / R2 | 1,068 / 0,378 | 1,080 / 0,380 | dieselben |
| Platt `frozen_v3`: A / B / Brier | -0,0127 / 0,5989 / 0,22864 | **+0,0059 / 0,5804 / 0,22806** | v32 reproduziert seine Werte EXAKT |
| Platt `frozen_v1` (Trend): B / Brier | 0,5462 / 0,26181 | 0,5204 / 0,26848 | dieselben Laeufe |
| sigma/Prior, Median (Runden 1-4) | 1,743 | **1,544** | 233 verwertbare von 300 Zustaenden |

**Lesart, knapp:** R4/R4b unveraendert (Trunk traegt, Koepfe verlieren). Die R5-Daempfung ist
deutlich kleiner geworden (Steigung 0,177 -> 0,272); fuer v34 ist das wieder spielrelevant, weil der
Champion Runde 5 per Netz spielt (Checkliste 5, Wiedervorlage 2026-10-01). Ein Intervall traegt das
Werkzeug nicht aus, 139 Paare aus 24 Zustaenden sind geklumpt: Richtung, kein Befund. Die
**Brier-Regel haelt** (0,22806 gegen 0,22864); auf dem alten frozen_v1 ist v34 schlechter (Trend,
aeltere Verteilung). sigma/Prior unter 3, die c_visit/c_scale-Familie oeffnet sich NICHT.
**Laufzeiten** (Artefakte): Replikation 2 h 36 min, Anker rund 10 min, Champion-2 54 min, R4 46 min,
R4b 14 s, R5 14,5 min, Platt je rund 15 s, sigma/Prior 11,8 min, Golden Probe 21 min.

**5b Anzeige-Kalibrierung:** `server.py` `_DISPLAY_CAL_A/_B` auf 0,0059 / 0,5804 (wirkt nach
Server-Neustart). **5d Netz-Paritaets-Fixture: OFFEN** -- der Lauf in `tools/night_v35_swarm.sh`
scheiterte an `STATUS_DLL_NOT_FOUND` (0xc0000135): der Python-Pfad im Git-Bash-PATH war ein
Windows-Pfad mit Doppelpunkt; von Hand nachziehen, sobald die v35-Erzeugung durch ist (cargo ist Last).
**Punkt 7, Artefakt `models/frozen_champions/v34-b01/`:** `model.onnx`, `model.pth`, `spec.json`,
Wheel `9449b63c...` (byte-gleich mit dem installierten, `direct_url.json`), Manifest, Golden Probe
(10 Sonden, 21 min), venv ohne Netz, Referee-Selbsttest GRUEN (Handshake, 10/10, zwei Echtpartien
1:1). Netze und Wheel per `.gitignore` NICHT im Repo.
**Zwei-Champion-Regel:** `frozen_champions/v31-b01` faellt heraus (amtierend v34-b01, Vorgaenger
v32-b01); Loeschung nur mit restic-Beleg und pfadgenauer Nutzer-Freigabe. `frozen_champions/v33-b01`
(Generator v34) ebenfalls Kandidat. Tages-Snapshot dafuer: `b39f5a06` (2026-10-03 05:12, ohne VSS).

### par.10f Sechs Standard-Kennzahlen der A/Bs E2 und E4 (nachgetragen 2026-10-03, aus den Artefakten)

Quelle `ab_v34-b0{2,3}_vs_v34-b01_s2026168{4,5,6,7}.json` (`games[]`, `score_geo`, `total_floor`,
`long_rows_completed`) und die `_plate_points.json` dazu. **Grundmenge:** Bretter je Modell, beide Seeds
gepoolt, n = 800 je Seite und Arm; Einheit je Brett (eine Seite einer Partie). Plattenpunkte: je Partie
mit aktivem Kriterium, Mittel der zwei Seed-Mittel. Signifikanz NICHT gerechnet; das Verdikt steht auf
dem Block-z (par.10b/par.10c), diese Tabelle ist Bericht, keine Entscheidungsgroesse.

| Kennzahl (je Brett) | E2 v34-b02 / v34-b01 | Diff | E4 v34-b03 / v34-b01 | Diff |
| --- | --- | --- | --- | --- |
| Eigene Punkte | 57,30 / 57,54 | -0,24 | 57,59 / 56,70 | +0,89 |
| Marge zum Gegner | -0,24 | | +0,89 | |
| Strafleiste (`total_floor`) | 7,59 / 8,01 | -0,42 | 8,11 / 8,04 | +0,08 |
| Volle Spalten | 1,014 / 1,116 | -0,103 | 1,074 / 1,075 | -0,001 |
| Spalten >= 4 | 2,280 / 2,355 | -0,075 | 2,331 / 2,321 | +0,010 |
| Volle Reihen | 0,086 / 0,076 | +0,010 | 0,113 / 0,077 | +0,035 |
| Reihen >= 4 | 2,041 / 2,096 | -0,055 | 2,029 / 1,992 | +0,036 |
| Lange Musterreihen vollendet | 3,159 / 3,230 | -0,071 | 3,194 / 3,171 | +0,022 |
| Plattenpunkte gesamt | 8,07 / 8,33 | -0,27 | 8,49 / 8,32 | +0,17 |

**Plattenpunkte je Kriterium** (Arm / v34-b01): E2 Vertikale Reihen 7,07 / 8,63 (-1,56), Mehrfarbige
Felder 4,33 / 3,80 (+0,53), Eckplatten 9,36 / 9,13, Aeussere Felder 10,27 / 10,28, Spezialfelder
-9,49 / -9,59, Diagonale 0,33 / 0,46, Horizontale 0,26 / 0,26, Farbenreiche 0,22 / 0,18. E4 Vertikale
Reihen 7,96 / 8,12, Mehrfarbige Felder 4,08 / 3,65 (+0,43), Eckplatten 9,68 / 9,51, Aeussere Felder
10,31 / 10,23, Spezialfelder -9,55 / -9,51, Horizontale 0,38 / 0,29, Diagonale 0,19 / 0,18,
Farbenreiche 0,14 / 0,18.

**Lesart, knapp:** E2 baut weniger volle Spalten (-0,10 je Brett) und verliert vor allem auf "Vertikale
Reihen" (-1,56 Punkte, wo aktiv), bei weniger Strafleiste; E4 liegt in allen Groessen nahe am
Grundarm, leicht vorne bei Punkten und vollen Reihen. Beides passt zu den Verdikten (E2 z -0,36, E4
z +0,96), keine Groesse kehrt sie um.

## Rueckbau 2026-12-28

Entfernt: E2 (Cache-Feld `final_margin`, Knopf `MOSAIC_CACHE_FINAL_MARGIN`) und E4 (Angebots-Bedarfs-Block,
`engine/src/supply_demand.rs`, `MOSAIC_SUPPLY_DEMAND_FEATURES`); beide gemessen und nicht getragen (par.10).
Die Arme `v34-b02` (E2) und `v34-b03` (E4) sind aus dem Baum nicht mehr baubar, die Engine legt fuer ein
936er-Netz keinen Angebots-Bedarfs-Block mehr an. Der Grundarm `v34-b01` ist nicht betroffen.
