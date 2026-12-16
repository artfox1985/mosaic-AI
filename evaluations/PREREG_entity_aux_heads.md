<!-- STATUS: OFFEN | Frage: Tragen die Hilfskoepfe `points` und `opp_points` im Training, oder sind sie Beiwerk? | Beleg: Arm registriert (Nutzer 2026-12-16, par.7): g3-b21 = Rumpf wie g3-b16 mit Punktegewicht 0 (beide Koepfe ohne Gradient), g3-b23 = Rundenbloecke auf Stand P wie g3-b18, Lehrerstufe g3-b22 entfaellt; Entscheidung gepaarte Arena g3-b23 gegen g3-b18, 80 Bloecke, z >= 2 bzw. <= -2 (par.7.4). Im Spiel liest g3 die Koepfe nicht (par.7.1). Netze g3-b23s1/s2 fertig (Regel par.15.3 ohne Verfall, Paritaet gruen, par.7.7); Arena offen. Tuerme-Arme g2-b59 bis g2-b61 zurueckgestellt (par.6). -->
<!-- OFFEN: Arena g3-b23 gegen g3-b18 (par.7.4): Start nur auf Nutzer-Wort, CPU-Fenster mit der g3-Koordination (par.7.7) -->
# Entity-Linie: Hilfskoepfe `points` und `opp_points` (allgemeine Frage; Tuerme-Arme zurueckgestellt)

## par.0 Herkunft und Abgrenzung

Ausgelagert am 2026-12-06 aus `PREREG_entity_shared_base_towers.md` par.11 (Nutzer: *"ja die points und opp heads
kannst ebenfalls in eine prereg auslagern. bei denen kann ich ueberhaupt nicht abschaetzen wieviel sie bringen oder
ob sie einfach nutzloses beiwerk sind"*). Der Text von par.2 bis par.5 ist der dort registrierte, unveraendert;
Absatzverweise ohne Dateinamen (par.5b, par.5c, par.9, par.10) meinen darin die Tuerme-Prereg. Die Vorgeschichte
(erste Fassung von g2-b12 und g2-b39 auf Breite 512, Bau der Koepfe und Rezeptklassen, Kendall, Arm g2-b40) bleibt
in der Tuerme-Prereg par.5b, Absatzblock "Hilfskoepfe an der geteilten Basis". Die vier Rundenbloecke (A1) sind
kein Thema dieser Datei, sie stehen in `PREREG_entity_round_result_heads.md`.

**Umwidmung 2026-12-08.** Nutzer: *"die prereg PREREG_entity_tower_aux_heads ist obsolet in der form, aber nicht als
generelle frage"*, dann zum Vorschlag "Frage verallgemeinern ... Datei umbenennen auf PREREG_entity_aux_heads.md, die
Tuerme-Arme bleiben darin als zurueckgestellte Historie, Verweise per Grep nachziehen": *"mach das"*. Die Datei hiess
bis dahin `PREREG_entity_tower_aux_heads.md` und fragte nur nach dem Tuerme-Netz; die Frage gilt jetzt fuer jede
Bauform ("tragen die Koepfe im Training, oder sind sie Beiwerk?"). par.2 bis par.5 sind die Tuerme-Arme, unveraendert
und zurueckgestellt (par.6); ein moeglicher Weg am gemeinsamen Netz steht als nicht registrierter Vorschlag in par.7.

## par.1 Was ueber den Nutzen der Koepfe gemessen ist (nachgelesen 2026-12-06)

- **Am Tuerme-Netz: nichts.** Kein Arm mit oder ohne Hilfskoepfe ist gelaufen; in `models/` und
  `evaluations/artifacts/` liegt nichts zu g2-b12, g2-b39, g2-b40, g2-b58 bis g2-b61 (per `ls` nachgesehen). Jeder
  bisherige Tuerme-Stand hat `points` an der Basis mit festem Gewicht 0,5 und kein `opp_points`; ob das hilft,
  schadet oder nichts tut, ist offen.
- **Am gemeinsamen Netz: nur die Gewichtung, nicht der Kopf.** Die Unsicherheits-Gewichtung (Kendall) hat dort
  nicht getragen (`PREREG_entity_value_target.md` par.10.32, zitiert nach Tuerme-Prereg par.5b: Punkte-Gewicht lief
  von 0,5 auf 7,03 in 4 Epochen, Wert-Brier R4/R5 und Policy schlechter). Ein Lauf des gemeinsamen Netzes OHNE die
  Koepfe (der urspruengliche g2-b12, "Abbau der Punkte-Koepfe M6") ist nie gebaut oder gelaufen (Tuerme-Prereg
  par.5b, "g2-b12, Herkunft").
- **Im Spiel wirken die Koepfe nicht:** die Suche liest sie in den g2-Arenen nicht (Tuerme-Prereg par.5b,
  "Ausgangslage": `MOSAIC_POINTS_UTILITY_W` 0, `score_utility_c` 0,0 in `models/g2-b28s1.spec.json`). Sie koennen
  nur ueber den Gradienten im Training wirken. Die Frage "nuetzlich oder Beiwerk" ist damit eine reine
  Trainingsfrage, und die drei Arme in par.2 sind ihre erste Messung.

## par.2 Die drei Arme, ausgehend von g2-b53 (registriert 2026-12-06, VOR Bau und Lauf; ZURUECKGESTELLT, Tuerme-Form)

- **Anlass (Nutzer 2026-12-06, nach der Frage, wo `points` und `opp_points` bei den Tuermen haengen):** *"dann
  formulieren wir b39 etwas um bzw. machen eine prereg daraus wenn nicht schon vorhanden. wir gehen von b53 aus:
  einmal point und opp head direkt an der basis, dann einmal beide am wert turm und als vergleich halt ohne alle
  diese hilfskoepfe. waere gute beschaeftigung fuer die zweitmaschine"*.
- **Ausgangslage (gelesen):** `points` sitzt an der geteilten Basis S1 vor beiden Fusionen
  (`engine/py/entity_towers_net.py:7-8`, `:242-250`), lernt in Phase 1 mit und ist in Phase 2 eingefroren (`:27`);
  `opp_points` gibt es im Bestand nicht (`:13`). Der Wert-Turm hat damit, anders als der Wert-Rumpf des gemeinsamen
  Netzes g2-b28, kein eigenes Punkte-Signal. Die Suche liest beide Koepfe in den g2-Arenen nicht (par.5b,
  "Ausgangslage"); sie wirken nur ueber den Gradienten.
- **Bezug: g2-b53** = g2-b35-Basis (`points` an der Basis, kein `opp_points`), Wert-Turm 128 kalt, 5e-05, bester
  Stand, nach A1 (par.10).
- **Drei Arme, je 2 Seeds, jeder mit eigener Phase 1, Phase 2 wie die Grundform (128 kalt, 5e-05), bester Stand,
  danach A1:**

  | Turm-Stand | nach A1 | Hilfskoepfe | Phase 1 | Bau |
  | --- | --- | --- | --- | --- |
  | g2-b39 (neu gefasst) | g2-b59 | `points` UND `opp_points` an der Basis | mit beiden Koepfen | gebaut (par.5b, Klasse `phase1_b39` / `phase1_b39_fixed`); Phase 2 auf 128 kalt umzustellen |
  | g2-b58 (neu) | g2-b60 | `points` UND `opp_points` am WERT-TURM (auf der Wert-Fusion), Basis ohne Hilfskoepfe | wie g2-b12 (dieselbe Phase 1 wird geteilt) | NICHT gebaut: Koepfe am Turm, Verlust in Phase 2, Export ohne die Ausgaenge |
  | g2-b12 (neu gefasst) | g2-b61 | KEINE (Basis lernt nur an der Policy) | `points_weight` 0 | gebaut (par.5b, Klasse `phase1_b12`); Phase 2 auf 128 kalt umzustellen |

  Kennungen g2-b58 bis g2-b61 vor der Vergabe gegriffen, ohne Treffer. Die fruehere Fassung von g2-b39 und g2-b12
  (Phase 2 `_p2row` auf Breite 512, Lesung gegen g2-b35, keine Arena; par.5b) ist damit ERSETZT; g2-b40 (Kendall
  allein) bleibt, wie es ist.
- **Paarungen und was sie trennen:** g2-b59 gegen g2-b61 = Hilfskoepfe an der Basis gegen keine; g2-b60 gegen
  g2-b61 = Hilfskoepfe am Wert-Turm gegen keine (gleiche Phase 1, also gleiche Basis und gleicher Policy-Turm);
  g2-b59 gegen g2-b53 = der `opp_points`-Kopf allein; g2-b61 gegen g2-b53 = der `points`-Kopf allein.

## par.3 Entscheidungsmetrik (ZURUECKGESTELLT, Tuerme-Form)

- **Entscheidungsmetrik (vor dem Lauf):** (1) Arena nach par.9 und par.10 gegen g2-b28sN, gepoolte Margin ueber
  80 Bloecke, z >= 2 traegt, z <= -2 verliert, je Runde und mit den sechs Standard-Kennzahlen; (2) offline
  gepaart auf dem Tessa-Val-Satz: Brier R3-R5 des Wert-Turms am besten Stand und Brier je Runde des Blattwerts nach
  A1; (3) `policy_val_loss` am Policy-besten Stand der Phase 1 gegen g2-b35, weil sich bei g2-b59 und g2-b61 die
  Basis und damit der Policy-Turm mitbewegt. Ein Arm, dessen Policy "schlechter" wird, traegt nicht, auch wenn der
  Wert gewinnt (wie par.5c).

## par.4 Vor dem Lauf zu entscheiden (OFFEN; ZURUECKGESTELLT, Tuerme-Form)

- **OFFEN, vor dem Lauf zu entscheiden:**
  - Verlustgewichte der Hilfskoepfe. Der Bezug g2-b53 sitzt auf g2-b35 mit FESTEM Punktegewicht 0,5; `phase1_b39`
    ist mit Kendall gebaut. Mit Kendall aenderten sich gegen g2-b53 zwei Dinge. Vorschlag des Koordinators: festes
    Gewicht 0,5 fuer beide Koepfe (Klasse `phase1_b39_fixed`), am Wert-Turm ebenso; das ist ein Handwert ohne
    eigene Messung fuer `opp_points` und braucht den Nutzer-Entscheid (par.5b, "Verlustgewichte").
  - Ob die Rundenbloecke von g2-b60 die Hilfskoepfe am Turm mitlesen (Vorschlag: nein, A1 unveraendert).
- **ENTSCHIEDEN (Nutzer 2026-12-08, auf "Dein Entscheid zu den Verlustgewichten ist offen"): *"ich wuerd hier
  autotunen."*** Die Hilfskoepfe bekommen gelernte Gewichte nach Kendall (im Training gebaut, `train.py:5180`,
  Rezeptklasse `phase1_b39`), kein festes 0,5; die Klasse `phase1_b39_fixed` entfaellt. Folge fuer die Lesung: gegen
  g2-b53 (festes Punktegewicht 0,5) aendern sich bei g2-b59 und g2-b60 zwei Dinge, Ort der Koepfe und
  Gewichtung; der saubere Vergleich laeuft deshalb zwischen den drei Armen (g2-b59, g2-b60, g2-b61), die gelernten
  Gewichte (`loss_log_vars` im Trainings-Log) werden mitberichtet. Offen bleibt der zweite Punkt (Rundenbloecke
  von g2-b60).

## par.5 Ort und Umfang des Laufs (ZURUECKGESTELLT, Tuerme-Form)

- **Ort des Laufs:** zweite Maschine, ab dem 2026-12-07 (Nutzer). Je Arm zwei Phasen-1-Trainings (g2-b58 teilt die
  von g2-b12), zwei Phasen-2-Trainings, zwei A1, eine Arena mit zwei Seeds.

- **REIHENFOLGE (Nutzer 2026-12-06, nach der Liste der offenen Nummern):** *"bevor wir die points und opps machen
  sollten wir b44 und b45 naeher anschauen. sonst bekommen wir evtl. andere ergebnisse"*. Die drei Arme laufen
  also NACH g2-b44 (der Wert darf gedaempft an die Basis) und g2-b45 (eigener oberster Rumpf-Block fuer den Wert,
  beide Tuerme-Prereg par.5c). Lesung des Koordinators: beide Arme aendern, was die Basis bzw. der Wert-Turm vom
  Wert-Verlust sieht; traegt einer davon, waere er die neue Grundform, und die Frage nach den Hilfskoepfen
  wuerde auf ihr gestellt statt auf g2-b53. Der Bezug in par.2 (g2-b53) ist damit VORLAEUFIG und wird nach den
  Ergebnissen von g2-b44 und g2-b45 bestaetigt oder ersetzt.

## par.6 Ergebnisse

Keine.

**ZURUECKGESTELLT (Nutzer 2026-12-08: *"stell alle zwei tuerme aeste zurueck"*).** Die Arme g2-b59 bis g2-b61
laufen nicht; Begruendung und Umfang in `PREREG_entity_shared_base_towers.md` par.13. Nichts gestrichen, nichts
geloescht.

## par.7 Messung am gemeinsamen Netz: Arm g3-b21 / g3-b23 (registriert 2026-12-16, VOR Bau und Lauf)

Der fruehere Vorschlag (2026-12-08, Rezept von g2-b25 ohne die Koepfe, Arena gegen g2-b28) ist durch den g3-Stand
UEBERHOLT und hiermit ersetzt.

**par.7.1 Wo die Koepfe hingen (in der Sitzung vom 2026-12-16 am Code gelesen).**
- Netz: `points` wird immer gebaut, ohne Schalter (`engine/py/neural_net.py:2105`); `opp_points` nur mit
  `opp_points_head` (`neural_net.py:2125`), im g3-Rezept an (`models/entity_g3_train.recipe.json`, `common`:
  `"opp_points_head": true`). Beide lesen die fusionierte Rumpf-Ausgabe `shared`.
- Verlust: beide mit DEMSELBEN Gewicht, `p + value_weight*v + points_weight*points + points_weight*opp`
  (`engine/py/train_losses.py:525-527`); `points_weight` ungesetzt = `POINTS_WEIGHT` 0,5 (`config.py:155`). Die
  Manifeste von g3-b16 und g3-b19 tragen `points_weight: None`, also 0,5.
- Abschalten ohne Bau: `--points-weight 0` schaltet die Rollengewichte ein (`train.py:2023-2030`), `opp_points`
  folgt dem Punktegewicht (`train.py:2028`); die Rollengewichte ersetzen die feste Summe (`compose_loss`,
  `train_losses.py:521-530`), ein Term mit Gewicht 0 wird nicht addiert, seine Parameter bekommen grad None
  (`role_weighted_loss`, `train_losses.py:137-158`), sein Verlust wird weiter gemessen. Zulaessig nur mit
  `--loss-weighting fixed` (`role_weights_error`, `train_losses.py:193`), das ist der Default und das g3-Rezept setzt
  nichts anderes. Rezeptschluessel `points_weight` ist im Bestand gebraucht (z.B. `models/entity_g2_b35.recipe.json`). Die Koepfe
  bleiben im Netz, Export und Rust-Lader sind unberuehrt (Rust verlangt `points`, `engine/src/net.rs:1395`;
  `opp_points` optional).
- Leser im Spiel, alle in der Spec `models/g3-b18s1.spec.json` aus: `MOSAIC_POINTS_UTILITY_W` Default 0
  (`engine/src/net_mcts.rs:283`, bei w = 0 kein Blend `:4376`), nicht in der Spec; `score_utility_c` 0,0; Margen-Term
  im Tiling nur bei `envelope_tiling_value_w` != 0 (`engine/src/tiling_solver.rs:2008`), Spec 0,0;
  `MOSAIC_TILING_PUNKTE_W` Default 0 (`engine/src/self_play.rs:2674`); S0 (`tiling_value_select` 1) liest bewusst nur
  den Wert-Kopf (Doc-Kommentar in `self_play.rs` vor der S0-Bewertung). Rundenbloecke: beide Koepfe eingefroren
  (`tools/probes/round_block_probe.py:80`). Die Koepfe wirken in g3 also nur ueber den Gradienten im Training.
- Grenze der Messung: Warmstart ist g2-b87sN, das MIT den Koepfen trainiert ist. Der Arm misst, ob die Koepfe beim
  Weitertrainieren (4 Epochen, Fenster 52.000) tragen, nicht ein Netz, das sie nie hatte.

**par.7.2 Entscheid (Nutzer 2026-12-16).** Auf die Wahl "Einzelarm g3-b21 oder Faktor in Plan T4": *"g3-b21 machst
mir auf basis von b18 aber halt mit points weight 0. b22 faellt so oder so weg (war bei b19 auch so denk ich)."*

**par.7.3 Arm.** Kennungen (gegen Index, Arbeitsbaum inkl. ungetrackter Dateien und Rueckmeldung des
g3-Koordinators geprueft; g3-b20 ist vom Netz-Tiling-Schueler belegt):
- **g3-b21sN** (N = 1, 2): Rumpf, Rezeptklasse b21 = Klasse b16 (Fenster 52.000, Cache chip1, Chip-Gedaechtnis,
  parametrischer Wert-Hauptkopf logistic, Zwischenstaende, Warmstart g2-b87sN) mit EINZIGER Aenderung
  `"points_weight": 0.0`. Kette wie g3-b16 (`entity_g3_plan_t.ps1`).
- **g3-b22**: Lehrerstufe, laeuft nicht (Nutzer, par.7.2; nachgefragt 2026-12-16: gemeint war das Entfallen von g3-b17
  beim Kopf-Ast, dort nach Regel par.15.3 ohne Verfall). Kennung reserviert, nicht vergeben. Die Regel par.15.3 laeuft
  als KONTROLLE mit (rund 150 s GPU je Seed, `g3_b16_stage2_rule_s1_eval.json`): nur bei "kein Verfall" geht die Kette
  weiter wie g3-b16 -> g3-b18; bei "Verfall" oder "Seeds uneinig" haelt sie an (Nutzer-Entscheid), weil der Weg dann
  nicht mehr derselbe waere.
- **g3-b23sN**: Rundenbloecke auf Stand P von g3-b21sN (Epoche mit kleinster `policy_val_loss`), wie g3-b18 auf
  g3-b16 (`entity_g3_b11.ps1`), Spec als Kopie von `models/g3-b06sN.spec.json`. g3-b23 ist das Spielnetz.
- Gegenueber g3-b18 aendert sich damit genau das Punktegewicht (0,5 auf 0 fuer `points` und `opp_points`); Daten,
  Warmstart, Epochen, Stand-Wahl und Blockstufen sind gleich.

**par.7.4 Entscheidungsmetrik (vor dem Lauf).** Gepaarte Arena g3-b23sN (B) gegen g3-b18sN (A), Seed gegen Seed,
Arenaform wie `PREREG_entity_g4_experiment_plan.md` par.9a-3 (200 Paare @400 je Seed, Block 5, nativ, S0, zwei Paesse
roh), gepoolt ueber 80 Bloecke; Einheit Punkte je Partie, B minus A. Dazu die sechs Standard-Kennzahlen, Runden und
Chips.
- z >= +2: ohne die Koepfe besser, sie SCHADEN; g4 trainiert mit Punktegewicht 0.
- z <= -2: die Koepfe TRAGEN; sie bleiben.
- dazwischen: kein Nachweis; Bestand (0,5) bleibt, vermerkt mit der Aufloesung. HERLEITUNG aus SE 0,62 in par.9a-3:
  sichtbar ab rund 1,2 Punkten je Partie.
- Nebenlesung, nicht entscheidend: offline gepaart auf `data/window_entity_g3_val.txt` Brier je Runde und
  `policy_val_loss` von g3-b21sN gegen g3-b16sN (gleiche Epochen); der Verlust der stillgelegten Koepfe wird
  mitberichtet.

**par.7.5 Kosten (Planungsgroessen, je Seed).** Rumpf 5.408 bis 7.507 s (g3-b16, Manifeste
`manifest_train_g3-b16sN_p_*`, GPU), Rundenbloecke rund 3.630 s (`evaluations/artifacts/g3_b18_chain_laufzeit.json`),
Arena rund 4.340 s (par.9a-3, GEBREMST gemessen). Zusammen rund 6 h GPU und 2,4 h CPU fuer beide Seeds. Die Arena ist
ein CPU-Auftrag und laeuft nicht neben der g4-Erzeugung.

**par.7.6 Bau und Lauf.** GEBAUT 2026-12-16 in Abstimmung mit der g3-Koordination: Rezeptklasse b21 in
`models/entity_g3_train.recipe.json` (Diff gegen b16 nur `points_weight` 0.0, per Skript geprueft), `-Cell b21` in
`tools/chains/entity_g3_plan_t.ps1`, `-SourceCell b21` -> g3-b23 in `tools/chains/entity_g3_b11.ps1`, Stufennamen in
`tools/probes/g3_b09_stage2_rule.py`, Wrapper `tools/chains/entity_g3_b21.ps1` (Rumpf, Regel als Kontrolle, Rundenbloecke;
Status `logs/g3_b21.status`) und Arena `tools/chains/entity_g3_b23_arena.ps1` (Tags t87 / t88, Arena-Seeds 20261413 /
20261417, vor dem Bau gegreppt; Status `logs/g3_b23_arena_s<N>.status`). DryRuns gruen. Gestartet wird nur auf
ausdrueckliches Nutzer-Wort, nach der Belegung der Maschine durch Netz-Tiling, Merge und g4-Vorbereitung
(`PREREG_entity_g4_experiment_plan.md` par.11a).

**par.7.7 Lauf der Netze (2026-12-16).** Kette `tools/chains/entity_g3_b21.ps1` im Terminal, 01:52 bis 08:30, Wanduhr
23.882 s, GEBREMST (daneben ein `cargo test` aus einem pre-push-Hook, der Cache-Bau fuer g3-b20 und ein `cargo test` der
Netz-Tiling-Sitzung; `g3_b23_chain_laufzeit.json` traegt `gebremst: false`, weil dort nur Nebenlast BEIM START geprueft
wird). Je Seed Rumpfkette 8.663 s (s1, `logs/g3_plan_t_g3-b21s1.status`); Rundenbloecke 3.527 / 3.600 s
(`g3_b23_chain_laufzeit.json`).
- Rollengewichte laut Log: policy 1,0, value 0,2, points 0,0, opp_points 0,0, "ohne Gradient: points, opp_points";
  Manifest `models/manifest_train_g3-b21s1_p_20261216_015236.json`: `points_weight` 0.0.
- Regel par.15.3 (`evaluations/artifacts/g3_b21_stage2_rule.json`): "kein Verfall nachgewiesen (beide Seeds)", der Weg ist
  derselbe wie g3-b16 -> g3-b18. Stand P = Epoche 4 in beiden Seeds, wie bei g3-b18 (`g3_b23_epoch_choice.json`,
  `g3_b18_epoch_choice.json`).
- Native Paritaet bestanden (Toleranz 0,001, 600 Zustaende je Netz: `entity_native_margin_parity_g3-b21s1.json`,
  `..._g3-b23s1.json`, `..._g3-b23s2.json`); `models/g3-b23sN.spec.json` inhaltsgleich mit `g3-b06sN`.
- Nebenlesung Epoche 4 (Val-Satz des Trainings, je Seed, n = 2 Laeufe je Arm, KEINE Entscheidungsgroesse):
  `policy_val_loss` g3-b18 1,2136 / 1,2121, g3-b23-Rumpf 1,2123 / 1,2102; Wert-Brier 0,1781 / 0,1779 gegen 0,1785 /
  0,1787. Ohne die Koepfe Policy um 0,0013 bis 0,0019 nats tiefer, Brier um 0,0004 bis 0,0008 hoeher; beides unter der
  Aufloesung der Offline-Metriken.
- Offen: die Arena par.7.4 (CPU, Start nur auf Nutzer-Wort, Zeitfenster mit der g3-Koordination).
