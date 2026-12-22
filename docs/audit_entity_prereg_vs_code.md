# Audit: Entity-Preregs gegen den Code (Stand HEAD, 2026-12-17)

Nur gelesen: Read, Grep, `ls`, `git show`; keine Messung, kein Build, kein Commit.
Ausgenommen (ungetrackt, Arbeit der Netz-Tiling-Sitzung): `engine/py/chip_*`,
`engine/src/chip_policy.rs`, `engine/src/chip_stage.rs`. Specs der Linie
(`g3-b06sN`, `g3-b18sN`, `g3-b20sN`, `g3-b20s1-st`) und Rezepte
`models/entity_g2_*`, `entity_g3_*`, `entity_g4_*` wurden einbezogen.

**Pruefweg (Regel 0):** acht Sonnet-Agenten haben je eine Gruppe von Preregs
kartiert. Ihre Befunde sind Behauptungen. Jedes "fehlt" und jedes "widerspricht"
unten habe ich selbst nachgegriffen (Marke **[selbst]**). Zeilen ohne Marke sind
die Agentenangabe ohne eigene Nachlese (Marke **[Agent]**).

## 0. Korrekturstand (2026-12-17, nach dem Audit)

Nachgezogen (Nachtrag-Absatz am Dateiende, bei zwei Preregs auch der Zeile-1-Kopf; Index neu erzeugt): Nr. 3, 4, 5, 6, 7
(`disagreement_search_teacher`, `difficulty_levels`, `ppo_entity_training`, `base_and_specialist`,
`attention_architecture`) sowie Nr. 11 (`search_knobs`, `round_result_heads`) und Nr. 15 (`g2_actor_critic`).
Nr. 1 (Traeger-Maske): auf Nutzer-Entscheid in `carrier_mask_arena` und `g3_window` nachgezogen. Offen, weil Nutzer-Entscheid noch ausstehend: Nr. 2 (Zweig `game`). Nicht angefasst: Nr. 8
(`net_tiling` wird von der Netz-Tiling-Sitzung bearbeitet), Nr. 9, 10, 12, 13, 14.

## 1. Befunde, nach Tragweite

### widerspricht

1. **Traeger-Maske: g3-Rezept folgt dem aelteren Satz, die juengeren Preregs sagen "bleibt/offen"** **[selbst]**
   `models/entity_g3_train.recipe.json:4` schreibt "KEIN Traeger-Manifest (jede Datei traegt Policy, keine Maske)";
   `MOSAIC_CARRIER_MANIFEST` kommt im g3-Rezept nicht vor (Grep `CARRIER|IGNORE_POLICY` ergibt nur Z.31
   `MOSAIC_IGNORE_POLICY_TARGET_VALID`). Dagegen: `PREREG_entity_g2_carrier_mask_arena.md` par.3/par.4 und Schluss
   (Z.217-221): "die Maske bleibt bis auf Weiteres", Rezeptfrage vom Nutzer zurueckgestellt;
   `PREREG_entity_g3_window.md:610`: "Rezeptfrage Traeger-Maske: offen". Die Aussage "Maske entfaellt ab dem naechsten Arm"
   steht nur in `PREREG_entity_g2_dose_curve.md` par.7b (aelter). Kein Beleg, dass g3 das Fenster (alle Dateien tragen
   Policy) ausdruecklich als Ersatz der Maske registriert; das g3-Rezept-Kommentar ist die einzige Begruendung.
   Zu klaeren: entweder Prereg nachziehen ("g3 ohne Maske, weil jede Datei Policy traegt") oder Rezept.

2. **Toter Zweig eines negativen Arms: `margin_value_subsample_unit="game"` (g2-b31)** **[selbst]**
   `train.py:1044` (Default `"row"`), `:1277-1280` (Zweig `== "game"`), `:1724-1725`, `:2733-2734`; Rezeptklasse
   `phase2_game` in `models/entity_g2_b31.recipe.json` und `entity_g2_b35.recipe.json` (Agent). Prereg
   `PREREG_entity_g2_lambda_sweep.md` par.7 registriert "keine Lesung erfuellt, `phase2_game` wird nicht gefahren",
   aber weder Rueckbau noch "bleibt". CLAUDE.md "Rueckbau gehoert zum Verdikt": entweder zurueckbauen oder in der Prereg
   als "bleibt" eintragen. Default `row` ist bitgleich (umgesetzt).

### fehlt (Prereg sagt "steht im Baum/Rezept", Baum hat es nicht)

3. **`models/ppo_entity.recipe.json`** **[selbst]** (`ls`: nicht vorhanden; Agent: `git show HEAD:` "does not exist",
   geloescht in `af367a0d`). `PREREG_entity_disagreement_search_teacher.md` (Kopf ENTSCHIEDEN): "Stufe M steht im
   Rezept". Die PPO-Linie wurde in `d55382ee` (2026-11-30) entfernt; die Aussage gilt nur als Protokoll.
4. **`models/levels/beginner.spec.json`** **[selbst]** (`ls models/levels`: nicht vorhanden).
   `PREREG_difficulty_levels.md` par.13/Abschluss: "bleibt". Kopf UEBERHOLT, reine Dokumentationsdrift.

### widerspricht (nur Dokumentationsdrift, Preregs UEBERHOLT)

5. `PREREG_ppo_entity_training.md` par.9.11 (Z.428, 454, 1284-1289): "Bau (`--a-tessa-phases`, Phasenmaske,
   Rust-Test `tessa_phase_mask_limits_tessa_to_masked_phases`) bleibt im Code". **[selbst]** Grep ueber
   `*.py,*.rs,*.ps1,*.json` im ganzen Baum: 0 Treffer.
6. `PREREG_base_and_specialist.md` Z.176: "`--log-critic-a/b` und `tools/probes/panel_skill_decomposition.py` liegen
   ungelaufen im Baum". **[selbst]** gleicher Grep: 0 Treffer.
7. `PREREG_entity_attention_architecture.md` (Kopf, par.7b Folge, par.9 "auf main tract 0.21"): ueberholt;
   `engine/Cargo.toml:20` `tract-onnx = "=0.23.10"` (Agent), gemergt laut `PREREG_entity_search_generations.md`.
   Code ist richtig, die Prereg nicht nachgezogen.
8. `PREREG_entity_net_tiling.md` par.4i-g-1 beschreibt den Loeser-Rueckfall noch als vorhanden; par.4i-h-4
   ("streich den Notnagel raus", Nutzer 2026-12-16) hat ihn entfernt, Code folgt par.4i-h-4
   (`engine/src/self_play/tiling_resolve.rs:500-509`, Agent). Textwiderspruch innerhalb der Prereg.
9. `PREREG_arena_seed_variance.md`: Kopf nennt "Regel-Aenderung: Nutzer-Entscheid (par.4)", par.4 (Z.80-88) steht
   als "Offen". Nur Formulierungswiderspruch, kein Code.

### Nebenbefunde (weder fehlt noch widerspricht)

10. Veraltete Orts-Zitate in Preregs nach der Modul-Zerlegung (`net_mcts.rs:8712`, `net_mcts.rs` Z.8288,
    `tiling_solver.rs enumerate_tiling_completions`, `self_play.rs`, `net_mcts.rs:1535-1562`): Funktionen liegen jetzt
    in `engine/src/net_mcts/*`, `engine/src/self_play/*`, `tiling_enumeration.rs:128`. Sache stimmt.
11. Prereg zitiert nicht mehr vorhandene Dateien: `models/entity_line_tiling_s0.spec.json`,
    `models/v35-b16_brierbest_node_sims_r2.spec.json` (`PREREG_entity_search_knobs.md` par.4d; Spec-Rolle tragen jetzt
    `g3-bNN.spec.json`), `tools/chains/entity_g3_b19.ps1` **[selbst]** (`ls`: nicht vorhanden; `entity_g3_b19_arena.ps1`
    laut Agent ebenfalls weg; zitiert in `PREREG_entity_round_result_heads.md` par.13 und `solver_target_head`).
12. Rezeptklassen `b17` (laut `PREREG_entity_g4_experiment_plan.md` par.9a-2 "NICHT trainiert") und `b10` stehen im
    g3-Rezept (`models/entity_g3_train.recipe.json:124`, `:183` **[selbst]**) ohne gefundenen "bleibt"-Vermerk
    (Vermerk in der Prereg nicht gesucht). Schwach.
13. "Chip-Gedaechtnis ist Standard" (g3-Plan/g4): im Code nur als Env-Knopf `config.py:68`, im g3-Rezept je Klasse
    (b06, b16, b20, b21), nicht in `common`. Kein g4-Trainingsrezept im Baum. Lesart "Standard = Arm-Wahl", nicht
    Basis-Default; mit dem Nutzer klaeren, was "Standard" hier heisst.
14. `models/g3-b16s*`-Manifeste tragen `MOSAIC_SOLVER_TARGET_HEAD=1`, `PREREG_entity_solver_target_head.md` nennt b16
    nicht. Nur Altmanifeste, kein Code.
15. `PREREG_entity_g2_actor_critic.md` par.1 sagt "IN ARBEIT, nicht gebaut", der Code hat den Pfad inzwischen
    (`tools/export_actor_critic_onnx.py`, `engine/src/entity_infer.rs` `load_actor_critic`, Agent).

### Von den Agenten gemeldet, von mir widerlegt

- "`sr5_escalations` nicht gefunden" (Agent Gruppe 5): **[selbst]** `engine/src/self_play/tiling_step.rs:220`
  `f.insert("sr5_escalations"...)` gefunden. Kein Befund.
- "`tools/arena_luck_correction.py`, `from_state_json_exact`, `resample_hidden`, `net_heads_states_json_batch` nicht
  geprueft" (Gruppe 1): **[selbst]** alle vorhanden (`tools/arena_luck_correction.py`; `engine/src/py.rs:324`, `:361`;
  `engine/src/lib.rs:3044`). umgesetzt.
- `MOSAIC_SOLVER_TARGET_HEAD` in Code: **[selbst]** kein Treffer in `engine/**/*.rs|py` (Rueckbau bestaetigt;
  `train.py`/`tools` nicht einzeln neu gegrept, Agent: nur Altmanifeste und eine fremde Sonde mit `--train-cache-file`).

## 2. Tabelle je Prereg

Urteile: u = umgesetzt, F = fehlt, W = widerspricht, n = nicht pruefbar, k = keine Umsetzungsentscheidung.
"Ag" = Agentenangabe, "S" = selbst nachgelesen.

### PREREG_entity_attention_architecture (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 2/3, 11 | Entity-Netz ist additiver zweiter Pfad, `Mosaic2DNet` bleibt | `engine/py/neural_net.py:2585` `class MosaicEntityNet(Mosaic2DNet)`; `train.py:4026` `--encoder` 2d/entity (Ag) | u |
| 3.4, 7c | d_model 48, 2 Bloecke, 4 Koepfe | `train.py:4037-4043`; `entity_g3_train.recipe.json:22` (Ag) | u |
| 3.3, 4.1 | Laden ueber Layout `PlanesPlusFlat` | `neural_net.py:2589`; `engine/src/net.rs:981` (Ag) | u |
| 7b, 9 | tract 0.23 nur auf Branch, main 0.21 | `engine/Cargo.toml:20` `=0.23.10` (Ag) | W (Prereg ueberholt, Nr. 7) |
| 3.3a | Vorschlag Arm K (Hilfskoepfe zusammenlegen) | kein Entscheid | k |
| 13 | Seitenarm T ohne Bau | PPO-Code nicht im Baum | k |

### PREREG_entity_aux_heads (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 7.8 | `points`/`opp_points` bleiben, Gewicht 0,5, g4 traegt sie | `config.py:155` `POINTS_WEIGHT = 0.5`; `entity_g3_train.recipe.json:12` `opp_points_head: true`; kein g4-Trainingsrezept (Ag) | u (g3), n (g4) |
| 7.1 | `points` immer, `opp_points` nur mit Schalter | `neural_net.py:2123-2127` (Ag) | u |
| 7.8 | Klasse b21 und Ketten `entity_g3_b21.ps1`, `b23_arena.ps1` bleiben | `ls` (Ag) | u |
| 4 | Klasse `phase1_b39_fixed` entfaellt | lebt in `entity_g2_b35.recipe.json` (Ag), Teil der zurueckgestellten Tuerme-Arme | n |

### PREREG_entity_brier_minimum_teacher (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 8 | Knopf `--margin-form-teacher-scope` form/full, Default form | `train.py:4152`, `:389`; `engine/py/margin_dist.py:62` (Ag) | u |
| 8, 9 | `--lr-schedule-start-epoch`, Default 0, Resume-Sperre aufgehoben | `train.py:4099`, `:533-557` (Ag) | u |
| 9 | `--base-epochs` bleibt | `tools/probes/round_block_probe.py:976` (Ag; nicht in train.py) | u |
| Schluss | Linie geschlossen, Knoepfe bleiben, Stauchung entfaellt | Knoepfe vorhanden (Ag) | u |

### PREREG_entity_capacity_probe (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 1, 2 | Groesse d48/2/4 bleibt, keine Verkleinerung | `train.py:4037-4043`; Sonde `tools/probes/entity_capacity_probe.py` (Ag) | u |

### PREREG_entity_closeout_arms (UEBERHOLT)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 9 | Arme nie gelaufen; gebaut-nie-gelaufen: `drafting_overflow`, `add_style_inputs.py`, `--a-style` | Grep ausserhalb evaluations/archive: nur README, `archive/history.md`; `tools/ppo` weg (Ag) | u (nichts im Baum, kein Restknopf) |

### PREREG_entity_deviation_excursion_benefit (OFFEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 4 | Vergleichsklassen ohne Weg C, `deviate_prob` 0,0 | `entity_g2_generation_no_deviate.recipe.json:34,47` (Ag) | u |
| 9 | Record-Felder `deviation`, `excursion_branch`, `excursion_branch_site` (rein additiv) | `engine/src/self_play/excursion.rs:219-246`; `game_loop.rs:1233` (Ag) | u |
| 9 | Korpus-Leser wertet Felder nicht aus | Python-Leser nicht gegrept | n |

### PREREG_entity_dice_opening_class (OFFEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 2/3 | nichts gebaut, kein g2-b06 | `ls models` ohne g2-b06/b09; Klasse `policy-dice-v2-r1` in Erzeugungsrezepten (Ag) | u |

### PREREG_entity_g2_actor_critic (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 1 | Export und nativer Pfad fuer g2-b30 | `tools/export_actor_critic_onnx.py`; `entity_infer.rs:1003-1004` (Ag) | u (Prereg-Text "nicht gebaut" ueberholt, Nr. 15) |

### PREREG_entity_g2_carrier_mask_arena (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 3, 4, Schluss | Maske bleibt bis auf Weiteres, Rezeptfrage zurueckgestellt | `entity_g3_train.recipe.json:4` "KEIN Traeger-Manifest"; `entity_g2_train.recipe.json:25` setzt es (S) | W (Nr. 1) |

### PREREG_entity_g2_dose_curve (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 7b | Traeger-Maske entfaellt ab dem naechsten Arm | g3-Rezept ohne Manifest (S); widerspricht der spaeteren carrier_mask_arena | W (Nr. 1) |

### PREREG_entity_g2_generation_sims (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 4b-d | Schwarm bleibt @400 | `entity_g2_tessa.recipe.json` Klassen `sims: 400`; Erzeugungsrezept nicht gelesen (Ag) | n (Erzeugung), u (Tessa-Klassen) |

### PREREG_entity_g2_input_package (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 2 | `--input-rescale-v1` Standard ab g3, in g2 nicht | `train.py:4234`, `:956`; `entity_g3_train.recipe.json:20` `input_rescale_v1: true`; auch `entity_g3_d3`, `entity_g3_dagger_r1_train` (Ag, Agent 3 und 4 bestaetigen) | u |
| 2 | g2-b14 (Chip-Gedaechtnis) in g3 als eigener Ast | Chip-Dateien ausgenommen | n |

### PREREG_entity_g2_net_audit (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 5c, 9a | kein Korrektur-Umbau; Abnahme-Zelle R5 x Ego 10+ | `tools/probes/value_residual_report.py:658,661,826` (Ag) | u (Werkzeug), k (kein Linienknopf) |

### PREREG_entity_g2_value_head_retrain (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 1-3 | nicht uebernommen; Werkzeug `--retrain-main-head` bleibt | `tools/probes/round_block_probe.py:68,105,120,212` (Ag) | u |

### PREREG_entity_g2_lambda_sweep (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 6 Nr.6 | g2-b10/g2-b26 kein Rezept-Standard | kein Gegenbeleg gesucht (Ag) | n |
| 7 | g2-b31: keine Lesung erfuellt, `phase2_game` nicht gefahren, kein Rueckbau registriert | `train.py:1044,1277-1280,1724,2733` (S) | W (Nr. 2) |

### PREREG_entity_g2_window (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 5b/2 | Eingangsskalierung (b13) Standard ab g3 | `neural_net.py:897`, `entity_g3_train.recipe.json:20` (Ag) | u |
| 5 | g2-b01: 8 Epochen, lr_t_max 12, val_frac 0,0154 | `entity_g2_train.recipe.json` (Ag) | u |
| 5 | Policy-Maske ueber Manifest (g2) | `entity_g2_train.recipe.json:25,27` (Ag) | u (g2), W fuer g3 (Nr. 1) |
| 9 | Entity-Netz spielt Fortschrittsmarke mit eigener Spec (565/64/96/200/400, R5 400) | `models/g2-b01s1.spec.json` (Ag) | u |
| 7 | Record-Felder `tiling_choice`, `root_win_p`, `search_sims`, `pending_stage`, `hidden_bonus_chip_kinds`, `spent_bonus_chips` | `game_loop.rs:787,794`; `pending_stage.rs:657`; `chip_memory.rs:160,180` (Ag; Einfuegestellen teils nicht gelesen) | u |

### PREREG_entity_g3_experiment_plan (OFFEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 13a | Fenster 52.000 geht nach g4 | `data/window_entity_g3_52k.txt` 5.200 Dateien (Ag) | u |
| 13a | Faktor C und E nicht Standard | b16/b20/b21 ohne `margin_form_search_mu`/`weight_decay`; `train.py:4166` Default 0.0 (Ag) | u |
| 3, D | Chip-Gedaechtnis "Standard" | nur Env-Knopf `config.py:68`, je Klasse im Rezept (Ag) | u (Arm-Wahl), Lesart offen (Nr. 13) |
| 3 | epochs 4, lr_t_max 12, lambda 0,3, Rest-Ziel, q 0,25 | `entity_g3_train.recipe.json:6,9,25-27` (Ag; Agent 7 bestaetigt) | u |
| 12/10.7 | Arenen mit zwei Paessen | `tools/chains/entity_g3_b18_arena.ps1:55`, `b06_tessa_arena.ps1:56`; Default `knob_registry.rs:130` (Ag) | u |
| 13b | "b08 gegen tessa_live" entfaellt | keine Kette (Ag) | u |

### PREREG_entity_g3_window (OFFEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 8 | `--input-rescale-v1` fest im Rezept, kein Parameter-Default | `entity_g3_train.recipe.json:20`; `train.py:1043` Default False (Ag) | u |
| 8 | Einbahnstrasse: skalierter Stand laedt nicht ins unskalierte Netz | `train.py:972-973` (Ag) | u |
| 15.5 Nr.6 | `--lr-schedule-start-epoch` mit Bruchteil | nur Signatur `train.py:1054` | n |
| F | Rezeptfrage Traeger-Maske offen | g3-Rezept ohne Manifest (S) | W (Nr. 1) |

### PREREG_entity_g4_experiment_plan (OFFEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 4c | S (`two_pass_symmetric`) fuer 50 % der Erzeugung | Spec-Schluessel in `g2-b104s1`/`g2-b108s1.spec.json:42`; keine g4-Spec | n (Plan, nichts gebaut) |
| 9a-2 | g3-b17 wird nicht trainiert | kein Modell `g3-b17`; Klasse b17 im Rezept (S) | u (Nr. 12) |
| 9a-3 | g3-b18 kommt in g4 | Modelle/Specs g3-b18, Klasse b16 (Ag) | u |
| 3/11a | `points`/`opp_points` tragen, 0,5 | `config.py:155` (Ag) | u |
| 2 | g4 ohne Loeser-Eingaben | Klasse b20 mit `MOSAIC_NO_SOLVER_INPUTS 1`, kein g4-Rezept | n |

### PREREG_entity_leaf_value_calibration (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 1, 7 | Spec-Feld `leaf_value_round_scale`, Fit entfaellt, Parser bleibt | `net_mcts/leaf_value.rs:15`, `search_config.rs:583`, `node.rs:907` (Ag) | u |
| 8.2 | Einpass nicht Rezept-Entscheid, Default zwei Paesse | `net_mcts/knobs.rs:656` `SINGLE_PASS_OTHER_VAL_DEFAULT = false` (Ag); Werte in g3-Rezepten nicht gelesen | u (Default), n (Rezeptwerte) |

### PREREG_entity_measurement_methods (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 10.19, 11 | Werkzeug `arena_luck_correction.py`, Bindungen `from_state_json_exact`, `resample_hidden`, `net_heads_states_json_batch` bleiben additiv | `tools/arena_luck_correction.py`; `py.rs:324,361`; `lib.rs:3044` (S) | u |
| 11 | Orakel-Metriken nicht gebaut | nichts gegrept | n |

### PREREG_entity_net_tiling (OFFEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 10.21 | S0 (Netzwert waehlt unter allen Abschluessen) Standard, Spec `tiling_value_select` | `search_config.rs:467,771,1550`; alle sieben Linien-Specs `"tiling_value_select": 1` (S); `game_loop.rs:71`, `arena.rs:305` (Ag) | u |
| 10.21 | Aufzaehlung, Budget 20.000 Knoten / 512 Abschluesse | `tiling_enumeration.rs:57,60,128` (Ag) | u |
| 10.21, 4i-g-1 | S0 ersetzt R1-4; Loeser nur zum Zaehlen | `self_play/tiling_resolve.rs:482,498-511` (Ag) | u |
| 4i-h-4 | Rueckfall auf Loeser entfaellt (`s0_empty_set_step`) | `tiling_resolve.rs:500-509` (Ag) | u (Prereg-Text 4i-g-1 ueberholt, Nr. 8) |
| 4i-g-1 | SR5 adaptiv, Spec `round5_tiling_enumeration`, Default aus, Record `sr5_escalations` | `tiling_variants.rs:100-117`; `search_config.rs:504,777`; `tiling_step.rs:220` (S) | u |
| 4i-g, 4i-d | ST `tiling_leaf_enumeration`, Default aus, nur R1-4 | `search_config.rs:521,779`; `net_mcts/tiling_leaf.rs:165,212-224`; nur `g3-b20s1/s2-st.spec.json` setzen es (Ag) | u |
| 4i-g | ab g4 ohne Loeser-Eingaben (`MOSAIC_NO_SOLVER_INPUTS`) | `neural_net.py:131-139`, `file_cache_key.py:221-235`; kein g4-Rezept (Ag) | u (Knopf), n (g4) |
| 4i-h-4 3e | `--trainable-groups` und `--label-*` bleiben | `train.py:193,1205,2307`; `dagger_freeze.py`; `self_play.py:64,79-81` (Ag) | u |
| 4i-h-4 3f | `--file-weight-share` (Default aus) | `train.py:194,1208,1851` (Ag) | u |
| 4i-h-5 | `mse_norm`, `cells` in `tiling_module.py`, Default aus | `tiling_module.py:99-100,159-161` (Ag) | u |
| 4i-h-5, 4i-f | Loeser-Lernziel-Kopf zurueckgebaut | siehe solver_target_head | u |
| 4i-h-7, 4i-h-6 | S3/chip_stage | ungetrackt, ausgenommen | n |

### PREREG_entity_root_win_p_blend (UEBERHOLT seit 2026-12-18)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 2/3 | Voraussetzung `root_win_p` = P(Sieg) in Records; Arm nicht gebaut | `net_mcts/root_report.rs:153,214` (Ag) | u |

### PREREG_entity_round_result_heads (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 11-13 | Zielquelle `d` (zwei Stufen, mu 0) ist Blockform der Linie | `tools/chains/g3_block_stages.ps1:5-6,38-40` (Ag) | u |
| 13 | alle g3-Ketten bauen ueber `g3_block_stages.ps1` | Ketten `plan_t`, `b11`, `b14`, `b20`, `dagger_r1_train` (Ag) | u |
| 13 | Kette `entity_g3_b19.ps1` | `ls`: nicht vorhanden (S) | F (nur zitierte Datei, Nr. 11) |
| 11 | Grenze b = 30, mu = 0 volle Kreuzentropie | `tools/round_block_forms.py:99,460-468` (Ag) | u |

### PREREG_entity_search_generations (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 10.4 F1/K8 | fremde Kuppelstapel-Bloecke typtreu mischen | `state.rs:429-447`; `net_mcts/determinize.rs:109` (Ag) | u |
| 10.4 K2/K3 | unbekannte gezogene Platten typtreu neu verteilt | `state.rs:420-428` (Ag) | u |
| 10 K6 | `stack_chance: 1` in Erzeugungs-Spec | `g3-b18s1.spec.json`, `g2-b90s1`, `g1-b58` (Ag) | u |
| 6b/6c | Buchung der offenen Rundenabrechnung (`MOSAIC_MARGIN_NOW_BOOKED`, `marginbooked_v1`) | `margin_booked.rs`; `config.py:76`; `file_cache_key.py:701` (Ag) | u |
| 6b/6c | chunk 50 | `entity_g3_generation.recipe.json` (Ag) | u |
| 7a | Deckel 200 Paare je Lauf | `tools/paired_gating.py:257,1203` (Ag) | u |

### PREREG_entity_search_hybrid (UEBERHOLT)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 7 | `--potential-round-weights` geschrieben, nie gelaufen | kein Treffer ausserhalb Doku (Ag) | u (kein Restknopf) |

### PREREG_entity_search_knobs (OFFEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 4d | Sims je Knotenart 565/64/96/200/400, R5 400 ist Standard der Linie | alle sieben Specs g3-b06/b18/b20(-st) tragen `node_kind_net_sims` {565,64,96,200,400} (S) | u |
| 4d | Live-Tessa behaelt eigene Spec | `models/v35-b16_brierbest.spec.json` ohne R2-Profil (Ag) | u |
| 4f | Huelle bleibt (`envelope_search_c` 1,0, Profil, Form 2, Projektion 1) | `g3-b18s1.spec.json` (Ag) | u |
| 4f | Strafleisten-Korrektur faellt, `floor_shaping_w` 0 | alle sieben Specs `0.0` (S) | u |
| 4d | zitiert `entity_line_tiling_s0.spec.json`, `..._node_sims_r2.spec.json` | nicht vorhanden (Ag, `git log` af367a0d) | F (nur Zitat, Nr. 11) |

### PREREG_entity_shared_base_towers (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 13/14 | Tuerme-Code bleibt Bestand (Wiederaufnahme nur Nutzer) | `entity_towers_net.py`; `train.py:4189-4190`, `:274-351`; `entity_infer.rs` (Ag) | u |
| 13/14 | g3 mit gemeinsamem Netz | Default `joint`; kein `towers` in g3-Rezepten und Spec (Ag) | u |
| 5b | `--towers-value-head-hidden` nur mit `--towers-value-init cold` | `train.py:278-279,306,341` (Ag) | u |

### PREREG_entity_solver_target_head (OFFEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 10.4 | Knopf `MOSAIC_SOLVER_TARGET_HEAD`, Modul, Test, Ketten b19, Rezeptklasse zurueckgebaut | Dateien `engine/py/solver_target_head.py`, `tools/tests/test_solver_target_head.py`, `tools/chains/entity_g3_b19*.ps1` nicht vorhanden; kein Treffer in `engine/**` (S); `tools` (Ag) | u |
| 11 | Folgearm g3-b29sN, Gast-Code kommt zurueck | nicht gebaut (Plan) | k |

### PREREG_entity_value_metric_validation (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 9 | Werkzeuge K8a/K8b/K8c bleiben (`value_tower_move_divergence.py`, `value_tower_move_outcome.py`, `value_decision_skew.py`); seit 2026-12-21 bleibt nur K8a, K8b/K9/K8c entfernt | `tools/probes/`; `lib.rs:430,3448` (Ag) | u |
| 8.x | `--leaf-sample-k`/`MOSAIC_LEAF_SAMPLE_K`, Default 0 | `self_play/leaf_sample.rs:14-32`; `knob_registry.rs:161` (Ag) | u |

### PREREG_entity_value_target (ENTSCHIEDEN)
| par | Entscheid | Fundstelle | Urteil |
|---|---|---|---|
| 10.37 | Margin-Verteilung, lambda 0,3, q 1/4, A1; Blattwert E[u] | `entity_g3_train.recipe.json:13,25-27`; Export `entity_g3_b13_tiling.ps1:84` `--margin-leaf-mode eu` (Ag); Rezept traegt `margin_leaf_mode: "p"` nur als Checkpoint-Puffer | u (ueber Ketten, nicht allein aus Rezept) |
| 4j, 10.37 | `floor_shaping_w` 0 | alle sieben Specs `0.0` (S) | u |
| 348/414/466 | neue Knoepfe Default = Bestand bitgleich (`--margin-value-subsample-q`, `--loss-weighting`) | `train.py:1143-1152` | n (Defaults nicht einzeln gelesen) |
| 11 | M4-M6 wandern nach search_generations par.6c; Punkte-Koepfe bleiben | `opp_points_head: true` (Ag) | k |

### Preregs ohne Entity-Kopf-Wort im Namen (Kopf nennt "entity")
| Prereg | Urteil | Befund |
|---|---|---|
| PREREG_adaptive_sims (OFFEN) | par.2: Sims je Knotenart 565/64/96/200 Standard der Linie: durch die sieben Specs belegt (S, siehe search_knobs). Adaptive Bauformen nicht gebaut: k | |
| PREREG_arena_seed_variance (OFFEN) | k | Kopf/par.4 formal widerspruechlich (Nr. 9) |
| PREREG_base_and_specialist (UEBERHOLT) | W | Nr. 6 |
| PREREG_critic_pairwise_offline (ENTSCHIEDEN) | k (Negativverdikt, nichts gebaut; kein eigener Grep auf "pairwise") | |
| PREREG_difficulty_levels (UEBERHOLT) | u (Bau `heuristic_variant`, `load_search_spec`, sechs Felder, `search_config.rs:620,897-902`; `py.rs:209`), F (`beginner.spec.json`) | Nr. 4 |
| PREREG_disagreement_search_teacher (ENTSCHIEDEN) | F (Rezept `ppo_entity.recipe.json`), S1 faellt aus u (nichts gebaut) | Nr. 3 |
| PREREG_play_time_rollouts (ENTSCHIEDEN) | k (Bau mit `d55382ee` entfernt, Prereg verlangt ihn nicht) | |
| PREREG_ppo_entity_training (UEBERHOLT) | W | Nr. 5 |
| PREREG_tessa_pool_and_targeted_teacher (UEBERHOLT) | k | |

## 3. Zaehlung

- **Grundmenge:** 31 Dateien `evaluations/PREREG_entity_*.md` (`ls | wc -l`, selbst) plus 9 Preregs mit "entity" im
  Zeile-1-Kopf ohne `entity_` im Namen (Schleife ueber `head -1`, selbst) = **n = 40 Preregs**.
- **Einheit:** je Prereg 0 bis 7 Umsetzungsentscheide (Tabellenzeilen in Abschnitt 2); gezaehlt
  **103 Zeilen** (Grep auf Tabellenzeilen ohne Kopf). Davon mit Code- oder Rezept-Bezug W/F: Nr. 1 bis 4; reine
  Prereg-Drifts: Nr. 5 bis 9. Die Aufteilung der uebrigen Zeilen auf u/n/k habe ich nicht ausgezaehlt (ungeprueft).
- **Nicht abgedeckt (Agentengrenzen):** `PREREG_entity_g3_window` par.10, 12a/12b, 13.4; `net_tiling` par.4i-b/c/e,
  4i-h-3; die Rezeptwerte `MOSAIC_SINGLE_PASS_OTHER_VAL` in den g3-Rezepten; Spec-Spalten ausser den geprueften sieben.
  Tragende Befunde Nr. 1 bis 4 und 11 habe ich selbst nachgelesen; die "umgesetzt"-Zeilen sind Agentenbehauptungen
  mit Fundstelle, ausser den mit (S) markierten.
