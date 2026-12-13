# Mosaic-AI – Status

**Pflegeregel:** wer einen Befund erzeugt, traegt ihn im selben Zug hier nach, prueft, ob ein anderer Abschnitt dadurch
falsch wird, und greppt nach den Konsumenten (CLAUDE.md, Rueckwaerts-Pruefung). **Kurz und aktuell (Nutzer 2026-12-02):**
hier steht nur der Stand; Herleitungen und Zahlen in den Preregs, Erledigtes in `../archive/history.md`. Prozesswissen
in `../docs/` (`generation_loop.md`, `promotion_checklist.md`, `working_rules.md`, `pitfalls.md`, `measured_runtimes.md`,
`architecture_reference.md`, `engine_manual.md`).

Neu gefasst 2026-12-11 zum Generationswechsel g2 -> g3. Der vollstaendige vorige Stand (776 Zeilen, Uebergaben vom
2026-12-03 bis 2026-12-11) steht in `../archive/history.md`, Kapitel "Vollstaendiger STATUS-Stand vom 2026-12-11";
der Bericht zum Wechsel im Kapitel "Generationswechsel g2 -> g3".

---

## 1. WAS GERADE LAEUFT

**Hauptmaschine: Plan T Phase 4, g3-b02 FERTIG 2026-12-13 06:53** (s1 und s2; Nutzer nach der Pause: *"maschine
ist wieder frei, fahre fort"*). Native Paritaet beider Seeds bestanden (`entity_native_margin_parity_g3-b02sN.json`),
Manifeste: wd 1e-4, Liste `window_entity_g3_52k.txt`, Cache `.cache_g3_52k_chip0.h5`, 4 Epochen, kein mu, kein Chip.
GPU frei; die 52k-Zellen b04, b06, b08 starten erst auf Nutzer-Wort.
Daneben auf der CPU **Plan S Seed 1** FERTIG 2026-12-13 07:08 (alle sieben Arenen mit Runden-, Spalten- und Plattenpunkt-Artefakten; Auswertung nach par.6 erst mit Seed 2), gestartet 00:11 (Nutzer: *"Ja, Plan S starten"*;
`tools/chains/entity_g3_plan_s.ps1 -Seed 1`, Status `logs/g3_plan_s_s1.status`, sieben Arenen S2-S8 = Specs
g2-b94s1 bis g2-b100s1 gegen g2-b90s1, Tags t20-t26, Arena-Seed 20261341, 200 Paare fest; Laufzeiten GEBREMST durch
das Training). Faktor A ueber `alphazero_g2-b87sN_leafp.onnx` (2026-12-13 exportiert, nativ `blatt=P` im Log); Specs
fuer Seed 2 (g2-b94s2 bis g2-b100s2, Tags t27-t33, Seed 20261342) liegen. Tree-Reuse-Smoke GRUEN (5 Paare,
`smoke_plan_s_reuse_g2-b97s1_s20261341.json`): `[tree_reuse]` in 10/10 Partien nur auf der Reuse-Seite, Treffer
451 von 695 Suchen; die Fehltreffer-Zaehler (`PREREG_tree_reuse.md` par.5.6) sind nicht gebaut.
Endlisten 52k geschrieben 2026-12-13 (5.200 / 5.100 ohne Val; die 26k- und Val-Listen dabei ab Zeile 2 unveraendert,
nur die Kopfzeile ohne "--subset-only"); alle 5.100 Bloecke lagen schon. g3-Erzeugung fertig 2026-12-12 22:35
(s1-excursion mit Ueberschuss g7002, bleibt aus beiden Fenstern). Plan T **g3-b01** fertig, beide Seeds (Kette
9.805 s / 6.953 s, Paritaet bestanden).

**Phase 0 erledigt (2026-12-11):** Rezept um g1-b58 und Tessa ergaenzt, Pflicht-Felder an Probe-Chunks gezaehlt;
Sonde g1-b58 gegen den Erzeuger ENTFAELLT (Gegner-Netz bekommt die Spec des Laufs, `PREREG_entity_g3_window.md`
par.13.3 Nr. 6); Vorab-Messungen des Skill-Schritts 1b vollstaendig (2N ohne Information, Divergenz (b) par.13.4).

**Zweite Maschine:** s2-Haelfte und `tessa-excursion` fertig, auf der Hauptmaschine gegen die Hashlisten geprueft
(2.000 und 400 Dateien, alle gleich). Plan T **g3-b03** (beide Seeds, `tools/chains/entity_g3_b03_remote.md`; Regel: beide Seeds einer Zelle auf derselben
Maschine, Plan Phase 3) FERTIG 2026-12-12 21:07, nach `models/` und `evaluations/artifacts/` geholt, 45 Dateien
gegen die Freigabe sha256-gleich, Paritaet beider Seeds bestanden, Faktoren C/E und Cache-Schluessel im Manifest.
**g3-b05** und **g3-b07** FERTIG (beide Seeds; 2026-12-13 geholt, mit den Tor-Arenen 100 Dateien sha256-gleich),
Paritaet aller vier bestanden, Manifeste: 26k, Cache `.cache_g3_26k_chip1.h5`, Chip 1, b05 wd 1e-4, b07 mu 0,3.
Tor-Arenen **g3-b01 gegen Tessa und gegen den Erzeuger** FERTIG: alle vier per SPRT H1 fuer g3-b01
(`PREREG_entity_g3_experiment_plan.md` par.11: Tor BESTANDEN; nur die Quoten am Stopp sind als Schaetzer verzerrt).
Offen drueben, je auf Wort des Nutzers: **Plan S Seed 2** (`tools/chains/entity_g3_plan_s_remote.md`, CPU) und
**g3-b06, g3-b08** (`tools/chains/entity_g3_b06_b08_remote.md`, GPU, baut den 52k-Chip-Cache; Transfer
`data/g3_b06_b08_remote_transfer.sha256`, 1.402 Dateien, 1,55 GB; Blockbau nicht neben Plan S).
**Hauptmaschine GPU: g3-b04** (52k, Faktor C) laeuft seit 2026-12-13 08:09, s1 dann s2 mit `-NoMerge`, Nutzer: *"Ja, b04 starten"*.

## 2. GENERATION g3: STAND DER VORBEREITUNG

**Erzeuger:** `g2-b87s1` und `g2-b87s2` je zur Haelfte, mit eigener Stauchung (Specs `models/g2-b90s1.spec.json` /
`g2-b90s2.spec.json`, Fit nach `PREREG_entity_g3_experiment_plan.md` par.9: Zwei-Pass-Fit in beiden Seeds). EINGEFROREN in der Bestands-Einstellung (Variante a, Nutzer 2026-12-11; Fahrplan par.10.2 E3).

**Fenster** (`PREREG_entity_g3_window.md` par.13, Entwurf): 52.000 Partien, alle mit voller Suche und Policy-Ziel;
g2-b87 40.000 (Wuerfel 4.000, normal 8.000, Ausflug 14.000, Weg C 14.000), g1-b58 8.000, Tessa 4.000. Die
Teilmenge zu 26.000 halbiert jede Zelle (Faktor A von Plan T).

**Versuchsplan** (`PREREG_entity_g3_experiment_plan.md`): Plan T 2^(4-1) mal 2 Seeds (Fenster, Form-Ziel aus der
Suche, Chip-Gedaechtnis, Weight Decay; g3-b01 bis g3-b08) und Plan S 2^(4-1) auf g2-b87 vor der Erzeugung (Blattwert
M4, Einpass, Tree Reuse, Huellenprofil). Reihenfolge, Maschinen und Halte: Fahrplan par.10 dort (Variante a: Erzeuger eingefroren, s2 laeuft drueben, Plan S nach der Erzeugung; E1-E9 entschieden, Start erst auf Wort des Nutzers; Inventur aller g3-Punkte und Spuren E/G/D in par.10.7). Ast
g3-b09 bis g3-b11 (parametrischer Hauptkopf, bedingte Lehrerstufe, Bloecke `d`) in `PREREG_entity_g3_window.md` par.15.

**Versatz des Blattwerts:** Ursache ist der zweite Vorwaertspass (`PREREG_entity_leaf_value_calibration.md` par.8):
die g2-Erzeugung lief mit Einpass (Rezept-Umgebung `MOSAIC_SINGLE_PASS_OTHER_VAL` 1), alle Entity-Arenen mit zwei
Paessen (keine Arena-Spec traegt das Feld, Artefakt-Umgebung ohne den Knopf; geprueft 2026-12-11).

**Vor dem ersten g3-Training noch offen** (Skill `/mosaic-generation-turnover`, Fahrplan par.10.3):
- Netz-Audit (Skill-Schritt 8), Lastsonde fuer Cache-Bau neben der Erzeugung, Python-Bau (Fahrplan par.10.4).
- Ein Wheel-Bau nach der Erzeugung mit Anker-Invarianz und Zugvergleich (Fahrplan par.10.1 Nr. 2).

**Naechste freie Kennungen:** g3-b12, g2-b101 (g2-b94 bis g2-b100 = Plan-S-Specs je Seed; g2-b91s1 / g2-b92s1 / g2-b93s1 = Sims-Specs der Vorab-Messungen; g2-b88 / g2-b89 zurueckgezogen und unbenutzt, g2-b90s1 / s2 =
gestauchte Erzeuger), Arena-Tag t34 (t20-t33 = Plan S). Vor jeder Vergabe greppen.

## 3. OFFENE NUTZER-ENTSCHEIDE

- Fenster g3 (`PREREG_entity_g3_window.md` par.13.3): Val-Anteil (Vorschlag rund 50 Dateien je Erzeuger, Tessa-Val-Satz
  als externer Vergleich), Verteilung auf die Maschinen (Vorschlag s1 hier, s2 drueben), Namen und Seed-Bereiche,
  Tessa-Anteil, ob ein Anteil g1-b58 gegen den Erzeuger kommt (nach der Sonde). Vom Nutzer als "an sich durch"
  bezeichnet (2026-12-11); die Werte sind noch nicht als entschieden eingetragen.
- Versuchsplan g3: par.8 und die Vorab-Entscheide E1-E9 des Fahrplans sind entschieden (`PREREG_entity_g3_experiment_plan.md` par.10.2, par.10.7); Start von Phase 0 auf Wort des Nutzers; Ast par.15.5 (Arena-Gegner, Bau des
  Kopfs, Export, Lehrer der `d`-Bloecke, mu, Regel).
- Aus g2: Promotion der Entity-Linie (zurueckgestellt, *"machen wir noch nicht"*), Rolle von g2-b87 fuer Ketten und
  Arena-Referenz, ob die Arena-Regel einen Seed-Anteil bekommt (`PREREG_arena_seed_variance.md`), ob die Stauchung
  auch in der Promotions-Arena gilt (`PREREG_entity_g3_window.md` par.9), ob die g2-Stammdatei geschlossen wird,
  ein Arm fuer die Hilfskoepfe am gemeinsamen Netz (`PREREG_entity_aux_heads.md` par.7).
- Uebergabe-Notiz `evaluations/handover_value_head_program_20261207.md` liegt vorgemerkt im Index: ins Repo oder nicht.
- Skill-Schritt 1b um Rueckblick und Kontrolle waehrend der Erzeugung ergaenzen (Nutzer 2026-12-11 angewiesen; der
  Skill liegt in `.claude/` und ist fuer diese Sitzung gesperrt, Text liegt beim Nutzer).

## 4. CHAMPION UND LEITER

**Champion: Tessa = `v35-b16_brierbest`** (seit 2026-10-09), Elo 1671 [1619; 1726] auf Leitersegment 2 (Anker
`hv4_anchor`@150 = 1000; konvergierender Fit seit 2026-12-11, vorher gemeldet 1660 nach festen 500 Iterationen).
Einzelheiten der Promotion: `PREREG_v35_window.md` par.22a. Artefakte `models/frozen_champions/v35-b16/` und `v34-b01/`.
Entity-Linie im Register seit 2026-12-11 (gepaarte Arenen @400, 95-Prozent-Bootstrap ueber Seed-Bloecke): g2-b87s1
1710 [1648; 1772], g2-b87s2 1702 [1640; 1764], g2-b28s1 1709, g2-b28s2 1688, g1-b58 1614 [1560; 1674]; v34-b01 1586,
v32-b01 1461. Die Entity-Linie hat noch keinen Champion; g2-b28 und g2-b87 schlagen `tessa_live` gepoolt (+2,69 bzw.
+2,31 Punkte je Partie, je 80 Bloecke, Lagebericht g2 `tools/chains/entity_gap_report_g2.md`), Promotion
zurueckgestellt.

## 5. PREREG-BESTAND (Stand 2026-12-11)

**18 OFFEN** (Ziel rund 7, aus den Statuskoepfen gezaehlt; neu 2026-12-11 der Entwurf `entity_g4_experiment_plan`): `adaptive_sims`, `arena_concurrent_board_calls`,
`arena_seed_variance`, `entity_aux_heads`, `entity_deviation_excursion_benefit`, `entity_dice_opening_class`,
`entity_g2_carrier_mask_arena`, `entity_g2_dose_curve`, `entity_g2_window`, `entity_g3_experiment_plan`, `entity_g4_experiment_plan`,
`entity_g3_window`, `entity_net_tiling`, `entity_root_win_p_blend`, `entity_round_result_heads`,
`entity_search_generations`, `entity_search_knobs`, `entity_value_metric_validation`. Kandidaten zum Schliessen
liegen vor allem in den g2-Dateien (Stammdatei g2-Fenster, Dosiskurve, Traegermaske); jeder Schluss ist ein
Nutzer-Entscheid. Liste: `PREREG_INDEX.md` (generiert).

## 6. HANDGESETZTE KNOEPFE DER ENTITY-LINIE (Erzeuger g3)

Nur was im Erzeuger wirkt (Spec `models/g2-b90s1.spec.json`, gelesen 2026-12-11; Rezept-Umgebung des g2-Rezepts).

- **Sims je Knotenart:** `main` 565, `rotation` 64, `moon_order` 96, `stack_sub` 200, `slot_only` 400; Runde 5
  `r5_net_sims` 400; `pcr_cheap_node_kinds` 1. Ob die Sims reichen, misst Abschnitt 1 Nr. 2.
- **Blattwert:** Stauchung je Runde `leaf_value_round_scale` [0,4141; 0,9655; 1,0446; 1,0483; 1,0116]; Huelle
  `envelope_search_c` 1,0 mit Profil 1,0 / 0,92 / 0,67 / 0,33 / 0, Form 2, Projektion 1, `special_row6_w` 1,0;
  Strafleiste `floor_shaping_w` 0. Einpass ueber die Umgebung (das Spec-Feld fehlt).
- **Streuung im Self-Play:** Weg C 1,0; argmax ab Zug 1; Startslot 0,15; Rueckgabe 0,81; Spiegel 0,5; Stichentscheid
  2; Ausflug und Wuerfel nach der Fenster-Aufteilung.
- **Training (g2-Stand):** Wertgewicht 0,2, lambda 0,3, Wert-Stichprobe q 1/4, lr 5e-5 cosine, Batch 256,
  Brier-Auswahl. Weight Decay ist Faktor D von Plan T.

## 7. VERWEISE UND LAUFZEITEN (gemessen)

| Was | Wo |
| --- | --- |
| Kostentabelle aller Laeufe | `../docs/measured_runtimes.md` |
| Tessa-Erzeugung auf der zweiten Maschine | `../docs/tessa_remote_generation.md` |
| Promotions-Checkliste | `../docs/promotion_checklist.md` |
| Namen der Modelle | `../docs/generation_naming.md` |
| Chronik | `../archive/history.md` (zuletzt: "Generationswechsel g2 -> g3") |

Planungsgroessen (exklusiv, 10 Threads, sofern nicht vermerkt):

| Aufbau | Dauer | Quelle |
| --- | --- | --- |
| Erzeugungsform g2-b87s1 / Spec g2-b90s1, Klasse `policy` (Weg C), Einpass, 100 Partien, 10 Threads | 3,13 s je Partie (zwei Paesse nur gebremst gemessen) | `PREREG_entity_g3_window.md` par.13.4, Nachtrag nachmittags |
| g2-b87 Arena-Form, Einpass / zwei Paesse | 2,9-3,1 / 4,7-5,0 s je Partie | `PREREG_entity_g3_experiment_plan.md` par.9 |
| Arena Entity @400 nativ, je Partie | 8,6 s (g1-Zeit) | Wertziel par.10.37 |
| Tessa Self-Play, Schwarm value_only @100 / @200 / @400 | 2,11 / 3,07 / 4,89 s je Partie | `PREREG_entity_g2_generation_sims.md` par.4b |
| Lehrer-Lauf Tessa @100 mit Lehrer @400 / @800, 100 Partien | 733 / 963 s | `PREREG_entity_g2_generation_sims.md` par.4d |
