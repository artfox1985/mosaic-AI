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

## 1. WAS GERADE LAEUFT (Uebergabe 2026-12-13 08:25, Anlass: Kontext der Sitzung voll, `/mosaic-handover`)

### LAEUFT

- **Hauptmaschine GPU:** frei. g3-b10 FERTIG (09:31, ep3 in beiden Seeds), g3-b11 FERTIG (11:07, Wanduhr 5.700 s
  beide Seeds, GEBREMST neben Plan-T-Arena; native Paritaet bestanden in beiden Seeds). Arena g3-b11 gegen g3-b01
  vorbereitet (zwei Paesse, beide roh, `tools/chains/entity_g3_b11_arena.ps1`, t58/t59; `PREREG_entity_g3_window.md` par.15.7); CPU-Reihenfolge laut Nutzer: Plan-T s1, Seed-Duell, Erzeugungs-Sonde, dann diese Arena.
- **Hauptmaschine CPU:** Seed-Duell g2-b87s1 gegen s2 laeuft (Sitzung K8b, seit ~17:40). Plan-T-Arenen Seed 1 FERTIG
  (17:34, 64.677 s GEBREMST); Zwischenstand `PREREG_entity_g3_experiment_plan.md` par.13: A Fenster +4,05 (z 8,4),
  C +0,91 (z 1,9), D/E null; vorlaeufig bis Seed 2. Erzeugungs-Sonde FERTIG (g4 par.4b, Divergenz-Schritt offen); Arena g3-b11 laeuft seit 18:59 (t58, dann t59), danach Nachlauf Divergenz-Schritt (Nutzer), dann Maschine an die Netz-Tiling-Sitzung.
- **Zweite Maschine (Freigabe Nutzer 2026-12-13):** g3-b09 (GPU, `tools/chains/entity_g3_b09_remote.md`) FERTIG, geholt
  (66 Dateien hashgleich); Stufe-2-Regel: VERFALL in beiden Seeds, g3-b10 laeuft ab K (s1 e2p50, s2 ep1), Start auf
  Nutzer-Wort (`PREREG_entity_g3_window.md` par.15.6). S2-Sims-Stufe beide Seeds FERTIG und ausgewertet: 8 Sims gewaehlt (t70-t73, `PREREG_entity_net_tiling.md` par.4i-e).
- **Zweite Maschine:** g3-b06/b08 fertig, geholt (84 Dateien hashgleich) und geprueft: Paritaet in allen vier bestanden, Manifeste wie Rezept (52k chip1, b08 mu 0,3 + wd 1e-4); Plan S Seed 2 fertig. Frueher bereit: **Plan S Seed 2**
  (`tools/chains/entity_g3_plan_s_remote.md`, CPU) und **g3-b06, g3-b08** (`tools/chains/entity_g3_b06_b08_remote.md`,
  GPU, baut den 52k-Chip-Cache; Transfer `data/g3_b06_b08_remote_transfer.sha256`, 1.402 Dateien, 1,55 GB; der
  Blockbau laeuft nicht neben Plan S). Der Nutzer kopiert hin und startet drueben; die Hauptmaschine holt Ergebnisse
  aus der Freigabe der zweiten Maschine (nur lesen, robocopy, danach sha256 je Datei gegen die Quelle).

### FERTIG SEIT DER LETZTEN NEUFASSUNG (Belege in `PREREG_entity_g3_experiment_plan.md`)

- **Pass-Arme par.12b Stufe 2 (2026-12-14, zweite Maschine, t50-t55):** gegen Z (zwei Paesse) gepoolt S symmetrisch
  **+5,33 (z 9,4)**, E+ (Einpass, Sims x 1,8) +1,59 (z 2,5), Z-d -1,95 (z -3,1). Der Optimismus-Bonus von Z kostet;
  S gewinnt vor allem ueber Tiling-Punkte (+3,2/+3,4) und weniger Strafe;
  Verdikt fuer Suche und g4-Erzeugung beim Nutzer.

- **Mechanismus des zweiten Passes, Stufe 1** (g3-Plan par.12b, 1.200 Wurzeln, 25.003 Kinder): der Spalt der
  Sichten aendert das beste Kind in 49 Prozent der Wurzeln (tau 0,41); der rangwirksame Rest haengt an den nach dem
  Zug liegenden Steinen (r +0,42). Stufe 2 (Arme S, Z-d, E+) wartet auf das Wort des Nutzers.
- **Sonde Zielqualitaet Einpass gegen zwei Paesse** (g3-Plan par.12a, 2026-12-13, 1.200 Stellungen): NICHT
  ENTSCHEIDBAR, jeder Arm gewinnt nur gegen die Referenz seines Modus (Top-1 +0,057 / -0,054); die tiefen
  Referenzen waehlen nur in 56 Prozent denselben Zug. Referenzfrei: Einpass-Wurzelwert knapp besser kalibriert
  (Brier -0,003). Plan-T-Arenen: ZWEI PAESSE (Nutzer 2026-12-13), Start auf sein Wort. Engine-Einstieg
  `net_search_root_report_states_json_batch` gemergt (`8057b532`), Wheel neu, Anker-Drift GRUEN.
- **Attention-Ablation an g2-b87** (`PREREG_entity_g4_experiment_plan.md` par.6a, 2026-12-13): der Rumpf traegt,
  vor allem die Policy (+0,19 nats gesamt, beide Seeds), der Flach-Zweig mehr (Policy +0,36, Wert-Brier +0,04, in
  R5 +0,085); kein toter Rumpf. Diagnose ohne Verdikt. Val-Cache dafuer neu gebaut (`.cache_596c45d319c4.h5`;
  der alte `.cache_eb9c542319c1.h5` passt seit NUM_ACTIONS 451 nicht mehr).
- Plan T trainiert und geprueft (Paritaet bestanden, Faktoren und Cache-Schluessel im Manifest): **g3-b01 bis b05
  und b07**, je beide Seeds. b04 (52k, mu 0,3, kein Chip, kein wd) hier auf der GPU, fertig 2026-12-13 12:01, Kette
  6.988 / 6.925 s. b03/b05/b07 von der zweiten Maschine geholt, sha256-gleich.
- **Plan S AUSGEWERTET** (beide Seeds, Seed 2 von der zweiten Maschine geholt, 29 Dateien sha256-gleich;
  `PREREG_entity_g3_experiment_plan.md` par.12, `tools/probes/plan_s_factorial_summary.py`): **Faktor B Einpass VERLIERT**
  -1,28 Punkte je Partie (z -2,84; Seeds z -2,08 / -1,94), Verlust in R2/R3. A (P(Sieg), Sieganteil) z -1,50, C (Reuse)
  z +0,57, D (Profil) z -1,46: kein Effekt nachgewiesen. **HALT H1: Befund beim Nutzer** (Erzeugung g3 lief mit
  Einpass). Plan-T-Arenen mit ZWEI PAESSEN entschieden (2026-12-13), Start auf Nutzer-Wort; die Sonde Zielqualitaet
  (Option 3) ist gelaufen und nicht entscheidbar (par.12a).
- Von der zweiten Maschine ausserdem geholt (Nachbarsitzung, nicht von hier nachgeprueft): s2-Erzeugung g2-b90s2
  (2.000 Dateien) und Tessa-Erzeugung (400 Dateien), hashgleich; `search_seed` fehlt in rund 24 Prozent der Schritte,
  gegen Fenster par.13.1 noch zu lesen.
- **Tor-Arenen g3-b01 gegen Tessa und gegen den Erzeuger** (zweite Maschine, SPRT-Fruehstopp): **alle vier BESTANDEN**
  (par.11). Nutzer: *"sie taugen als tor"*; verzerrt sind nur die Quoten am Stopp als Staerkeschaetzer. Das ist KEIN
  Promotions-Beschluss; eine Promotion laeuft ueber `/mosaic-champion-promotion` und den Nutzer.
- 52k-Endlisten geschrieben (5.200 / 5.100 ohne Val); g3-Erzeugung fertig 2026-12-12 22:35.

### ERSTE AUFGABE DER NEUEN SITZUNG

1. ERLEDIGT 2026-12-13: g3-b04 beide Seeds geprueft (Paritaet, Manifest), Laufzeit in `docs/measured_runtimes.md`.
2. ERLEDIGT 2026-12-13: b06/b08 geholt und geprueft.
3. ERLEDIGT 2026-12-13: Plan S ausgewertet (par.12), HALT H1 offen beim Nutzer.
4. Danach erst, auf Nutzer-Wort: Plan-T-Arenen (nach Plan S, Fahrplan par.10).

### FREIGABEN UND VERBOTE (woertlich bzw. Regel)

- *"gestartet wird erst auf mein wort"*: jeder neue Lauf (auch b06/b08, Plan S Seed 2, Plan-T-Arenen) nur auf Wort.
- Zweite Maschine: der Nutzer startet dort; die Freigabe dort wird nur gelesen (Nutzer: *"du kopierst"*). Keine
  Rechner- oder Nutzernamen ins Repo.
- Kein Push; Push-Stand nirgends erwaehnen. Nie loeschen ohne pfadgenaue Freigabe.
- GPU plus EIN CPU-Lauf parallel erlaubt; Laufzeiten unter Nebenlast GEBREMST markieren.
- Lange Laeufe im Terminal-Tab, ohne Pipe, mit Waechter.

### OFFENE NUTZER-ENTSCHEIDE

- Start Plan S Seed 2 und g3-b06/b08 auf der zweiten Maschine (Anweisungen liegen).
- Was aus dem bestandenen Tor von g3-b01 folgt (Promotion oder Weiterlaufen des Plans), offen beim Nutzer.
- Naechste freie Kennungen: g3-b12, g2-b101, Arena-Tag t34.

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
- Versuchsplan g3: par.8 und die Vorab-Entscheide E1-E9 des Fahrplans sind entschieden (`PREREG_entity_g3_experiment_plan.md` par.10.2, par.10.7); Start von Phase 0 auf Wort des Nutzers; Ast par.15.5 ENTSCHIEDEN 2026-12-13
  (Gegner g3-b01, Kopf `logistic` warm, Lehrer wie Plan T, mu 0,0), Bau des Kopfs am gemeinsamen Netz offen.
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
