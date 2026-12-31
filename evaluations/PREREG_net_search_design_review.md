<!-- STATUS: OFFEN | Frage: Welche Teile von Netz, Suche und Training weichen vom Stand der Technik ab, und was davon wird geaendert, gemessen oder ausgebaut? | Beleg: Fachreview vom 2026-12-29 aufgeschrieben, Fundliste mit Pruefstand in par.2 bis par.5. Kein Fund belegt fuer sich einen Staerkeverlust. -->
<!-- OFFEN: Training und Netz (par.3 Nr. 5 bis 7) ohne Plan; Handwerte und Kruecken aus par.6 abarbeiten -->

# Fachreview Netz und Suche (2026-12-29)

## par.1 Auftrag und Pruefstand

Nutzer 2026-12-29: *"lass ein fachmann review laufen über die netz architektur samt suche ob es sonst noch themen gibt die nicht state of the art sind oder die
für ein stirnrunzeln sorgen würden. vielleicht haben wir noch ein paar zombies"*. Nutzer 2026-12-30: *"schreib das review in einer prereg auf. auch die kleineren
punkte"*.

Der Review lief als Leseprüfung am Code, ohne Messung. **[G]** = am Code nachgelesen, Fundstelle steht dabei. **[P]** = Angabe des Pruefers, nicht nachgelesen.
**[H]** = Herleitung. Kein Fund ist als Staerkeverlust gemessen.

## par.2 Hauptfunde

1. **Runde 5: Netzwert, wo der Endstand ausrechenbar ist. [G]** Endet das Drafting der Runde 5 im Suchbaum, schaetzt das Netz (`engine/src/net_mcts/node.rs`,
   `make_node`), obwohl danach nur noch Legen und Endwertung folgen (`engine/src/round5.rs`, `leaf_value`). Eigene Prereg: `PREREG_round5_leaf_exactness.md`.
2. **Zugwahl im Self-Play ist nicht die Gumbel-Regel. [G]** Bei `tau_tiebreak_q` 2 gewinnt unter den Kandidaten, die das Halving ueberlebt haben, der mit dem
   hoechsten Suchwert Q (`engine/src/self_play/action_choice.rs`, `survivor_best_q_index`, `tau_tiebreak_index`). Arena und GUI rechnen die Netz-Empfehlung mit ein (`gumbel_final_root_action` in
   `engine/src/net_mcts/gumbel.rs`).
   - **Doku war falsch:** `PREREG_asymmetric_selfplay.md` nannte Modus 2 "Gumbel-MuZero-Form"; an beiden Stellen berichtigt.
   - **Bekannt:** Modus 2 schlug den alten Stand der Erzeugung klar (dort, Leseregel "BEIDE Modi bestehen"). Ein Vergleich mit der echten Gumbel-Regel wurde
     nicht gefunden; ein Nachteil ist also nicht belegt.
   - **Vorgeschichte** (Zufall in der Zugwahl kostete Spalten, Vielfalt war kein Mangel): `PREREG_selfplay_move_rule.md` par.2.
   - **ERLEDIGT 2026-12-30:** Einzelzuege und 500 gegen 500 Partien verglichen, nicht unterscheidbar (dort par.6, par.9). Nutzer-Entscheid: die originale
     Gumbel-Regel gilt ab g5 (dort par.10).
   - **Reichweite:** betrifft nur den gespielten Zug, nicht das Policy-Ziel; das steht vorher fest (`net_drafting_policy.rs`).
3. **Policy-Ziel wird quadriert. [G]** Bis 2026-12-30 galt `POLICY_TARGET_SHARPEN_EXPONENT = 2.0` (`engine/py/neural_net.py`), angewandt in `engine/py/corpus_build.py`. Die Suche liefert schon eine
   verbesserte Verteilung; das Quadrieren schaerft sie ein zweites Mal. Es stammt aus der Heuristik-Zeit. Nutzer 2026-12-29: *"ich denk die policy ziele sind noch
   artefakte"*. Rueckbau als eigene Aenderung, weil er das naechste Netz veraendert.

## par.3 Kleinere Punkte

1. **Teilzuege verwerfen den Suchbaum. [P]** Fuer einen Teilzug wie die Drehung einer Kuppelplatte startet die Suche neu und wirft weg, was sie eben gerechnet
   hat. Ob das schadet, ist ungemessen. `tree_reuse` wirkt nur im Arena-Agenten (Doku des Felds in `search_config.rs`, **[G]**).
   Betroffen sind in der Erzeugung alle Teilzuege (Nutzer 2026-12-30: *"die kuppelrotation. der mondstapel. und der verdeckte stapel"*): Drehung 64, Mondreihenfolge 96, Schritte am verdeckten Stapel 200,
   reine Platzwahl 400 Simulationen (`models/g5_generation.spec.json`, **[G]**). Baum-Uebernahme nur in `drafting_agents.rs` gefunden, nicht in der Self-Play-Zugwahl **[G]**. Am verdeckten Stapel
   passt der alte Baum nach dem Aufdecken echter Platten nur noch zum Teil (Herleitung).
   **Vorgeschichte (nachgelesen 2026-12-30):** der Knopf `tree_reuse` ist auch in der Arena AUS (steht nicht in `models/g4-b20s2_leafeu.spec.json`, Default 0). Am alten Netz trug er knapp
   (v34-b01, 1.200 Partien, 53,1 %, z +2,22, `PREREG_tree_reuse.md` par.3c), am Entity-Netz ist kein Effekt nachgewiesen (Margin +0,26, SE 0,45, `PREREG_entity_g3_experiment_plan.md`).
   Fuer die Erzeugung blieb er deshalb ungebaut; Dauer und Vielfalt dort sind ungemessen (`PREREG_tree_reuse.md` par.5 Nr. 1). Ein Behalten NUR ueber Teilzuege desselben Zugs wurde nicht getrennt gemessen gefunden.
2. **Skalierung der Suchwerte. [G]** Der Kopf von `gumbel.rs` behauptete, alle Formeln seien exakt aus der Referenz (mctx) uebernommen. Bei sigma stimmt das nicht: ohne
   Min-Max-Skalierung und mit `c_scale` 1,0 statt des Bibliothekswerts 0,1. Die Abweichung ist gewollt und bei `GUMBEL_C_VISIT` begruendet; der Kopf ist berichtigt.
3. **Veraltete Kommentare. [G]** `search_config.rs` nennt `tree_reuse` "ungebaut", obwohl der Pfad in `reuse.rs` existiert (berichtigt). `net.rs` spricht noch von der PUCT-Suche und
   nennt `points` ungelesen; diese Datei ist gerade in fremder Bearbeitung.
4. **Implicit Minimax rechnet bei Gewicht 0 mit. [G]** `update_im_value_backup` laeuft bei jedem Backup, die Mischung gibt bei Gewicht 0 den Suchwert unveraendert
   zurueck. Kosten ungemessen, Wirkung keine.
5. **Symmetrie der Fabriken ungenutzt. [P]** Eine Vertauschung der Fabriken aendert das Spiel nicht, wird im Training aber nicht zum Vermehren der Daten verwendet. Suche nach
   einem solchen Schritt in `train.py` und `engine/py`: kein Treffer. Ob das Netz die Symmetrie schon durch seinen Aufbau hat, ist nicht geprueft.
6. **Lernrate faellt nicht aus. [P]** `lr_t_max` 12 bei 4 Epochen: der Cosinus-Plan bricht frueh ab. Es war im g4-Plan ein bewusster Faktor
   (`PREREG_entity_g4_experiment_plan.md`, Arm g4-b02 mit 8 und 8, **[G]**); dort zuerst das Ergebnis lesen.
7. **Kein Gradient Clipping. [G]** Suche nach `clip_grad` und `grad_norm` in den Python-Dateien: kein Treffer. Ein Schaden ist nicht bekannt.
8. **Tessas Originalspec laeuft nicht auf der lebenden Engine. [G]** `envelope_search_c` 1.0 ist ein ausgebautes Feld (`removed_envelope_fields.rs`), sein eingefrorenes Wheel ist
   dafuer noetig.

## par.4 Zombies

**Ausgebaut 2026-12-30** (Nutzer: *"dann mach das"*): `chip_policy_prior`, die fuenf Spec-Felder ohne Leser und die vier festen Konstanten samt ihren toten Zweigen. Alte Spec-Dateien laden weiter
(`engine/src/net_mcts/removed_search_fields.rs`). 584 Rust-Tests gruen, die Netz-Paritaet ohne neue Vergleichsdatei. Anker und Partienvergleich laufen mit dem naechsten Wheel.

**Tot, wird ausgebaut:**

- **Mond-Ziel** `moon_order_target` (`engine/src/self_play/moon_order.rs`) **[G]**: AUSGEBAUT 2026-12-30. Je Zug wurden bis zu sechs
  Reihenfolgen mit dem Loeser bewertet, fuer ein Ziel, das kein aktuelles Netz lernt. Zuege unveraendert **[H]**: hoechstens drei Reststeine, also hoechstens sechs
  Reihenfolgen, und erst darueber zog die Funktion eine Zufallszahl. Alte Korpora und Caches bleiben lesbar, das Feld wird uebergangen.
- **PUCT-Pfad** (`net_mcts.rs`, `best_puct` in `gumbel.rs`) **[G]**: AUSGEBAUT 2026-12-30 samt Wurzelrauschen nach Dirichlet. Anker GRUEN (Drift und Konservierung), 10 Netzpartien des
  Champions Zug fuer Zug gleich. Das Manifest traegt `use_gumbel_search` weiter mit festem Wert.
- **`chip_policy_prior`** (`chip_policy.rs`) **[G]**; das Python-Gegenstueck `chip_policy_target.py` lebt.
- **Spec-Felder ohne Leser in der Suche** **[G]**: `root_noise`, `action_temp`, `tau_argmax_from_move`, `deviate_prob`, `deviate_candidates`. Die gleichnamigen Umgebungsvariablen leben.
- **PyO3-Bindungen ohne Aufrufer** in versionierten .py- und .ps1-Dateien **[G]**, AUSGEBAUT 2026-12-30: `tiling_projection_values_from_json`, `tiling_s0_compare_batch_json`, `profiling_snapshot`, `profiling_reset`, `tiling_candidates_json`,
  `advance_after_tiling_json`, `autoplay_to_next_round_and_resample_json`, `net_leaf_children_states_json_batch`.
- **Fest abgeschaltete Konstanten** **[G]**: `ROUND_TRANSITION_SAMPLING`, `SHUFFLE_STACK_PEEK_IN_SEARCH`, `BATCH_ROOT_EXPANSION`, `POINTS_UTILITY_WEIGHT`.

**Verdacht, erst das Verdikt der jeweiligen Prereg lesen [P]:** `round_est_*`, `special_unlock_*`, Mehrfach-Determinisierung, `score_utility_*`, `implicit_minimax_alpha`, `long_row_init_shaping_w`,
`POINTS_UTILITY_W`/`AGGR_LAMBDA`, `VALUE_CAL_A/B`, `TILING_SELECT`, `TILING_PUNKTE_W`, `margin_form_teacher`, `--rtv`, `round_net_sims`, `return_order_mode` 1/2, iterativer Runde-5-Loeser, `STACK_DRAW_RESERVATION`,
`points_dist`, Margin-Bloecke "feed". Beim iterativen Loeser ist zu beachten: `r5_exact_endgame_probe.py` und `round5_leaf_exactness_probe.py` benutzen ihn **[G]**.

**Sieht alt aus, wird gebraucht [P]:** Koepfe `points`/`opp_points`, WDL- und 2D-Pfad, `tree_reuse`, `prior_only_rounds`, `tau_tiebreak_q`, `dome_dice*`, `deviate*`.

**Regeln fuer den Ausbau:** kein Zug darf sich aendern (Anker-Invarianz, Bitgleichheit der Suche); ausgebaute Pflichtfelder der Specs brauchen eine Vertraeglichkeit wie
`removed_envelope_fields.rs`; alte Korpora muessen lesbar bleiben.

## par.5 Reihenfolge

1. Quadrieren des Policy-Ziels: AUSGEBAUT 2026-12-30 (Marke `policy_raw_v1` in beiden Cache-Schluesseln). Wirkung auf die Staerke ungemessen; der Einfluss steckt
   im naechsten Training und ist dort mit den uebrigen Aenderungen vermengt.
2. Mond-Ziel, dann PUCT-Pfad, dann die uebrigen toten Teile.
3. Runde 5: Schalter `round5_exact_leaf` gebaut, Arena gewonnen, kommt in die geplante siebte GUI-Stufe (`PREREG_round5_leaf_exactness.md` par.9).
4. Zugwahl im Self-Play: erledigt, originale Gumbel-Regel ab g5 (Nutzer-Entscheid, `PREREG_selfplay_move_rule.md` par.10).
5. Uebrige Punkte aus par.3 nur auf Nutzer-Wort.

## par.6 Handwerte und Kruecken (Durchsicht 2026-12-30)

Nutzer: *"das wir weg von handwerten kommen. gibt es sonst noch kandidaten zu handwerten oder krücken?"* Durchsicht der Konstanten in Suche, Tiling und Self-Play plus der Champion-Spec und des
g5-Rezepts; das Training ist nicht durchgesehen.

**Handwerte, die im Champion oder in der Erzeugung wirken:**

| Nr. | Wert | Herkunft | Ersatz |
| --- | --- | --- | --- |
| 1 | Hoechstens 8 Ziehungen am Kuppelstapel | Entwurf, kein Messbeleg gefunden | gebaut und gemessen, Uebernahme offen: `PREREG_stack_outcome_growth.md` par.4a |
| 2 | Suchbudget je Entscheidungsart (565 / 64 / 96 / 200 / 400, Runde 5 400) | gerechnet, nur als Paket gemessen (`PREREG_entity_search_knobs.md`, Arm R2) | die Suche teilt ihr Budget selbst zu: `PREREG_adaptive_sims.md` |
| 3 | Hoechstens 4 gezogene Platten unterscheidbar | Rechenzeit | 13 in g4-b26 (`PREREG_shared_factory_weights.md` par.8a) |
| 4 | Hoechstens 512 fertige Bretter beim Legen in Runde 1 bis 4 (echter Zug und Suchblatt ST) | Rechenzeit; reisst im Spiel bei 42 von 7.274 Legeschritten (0,58 Prozent), dann Rueckfall (`PREREG_entity_net_tiling.md`) | stufenweise nachlegen wie in Runde 5 (`ROUND5_ESCALATION_FACTOR`) |
| 5 | Zufaellige Startplatzierung in 15 Prozent | Koordinator-Wahl (`PREREG_start_dome_choice.md`) | Dosis an der Vielfalt eichen |
| 6 | Zufaellige Rueckgabe-Reihenfolge 0,81 | geeicht, aber an der v30-Erzeugung (`PREREG_dome_return_order.md`) | mit dem heutigen Netz nacheichen |
| 7 | 16 Startkandidaten, mindestens 4, je 16 Simulationen einer; `c_visit` 50, `c_scale` 1 | Literatur; an alten Netzen nachgemessen, kein Unterschied (`PREREG_search_path_remeasurements.md`; `gumbel.rs`) | lassen |

**Kruecken und Altteile:**

- Eine geratene Welt je Suche (`determinize.rs`): fuer Plaettchen und Stapel laufen die Ersatzbauten; der Beutel wird erst nach Rundenende gebraucht.
- Mehrere geratene Welten mitteln (`NUM_DETERMINIZATIONS`): zweimal gemessen, schlechter (`PREREG_ismcts_determinizations.md`); ausgebaut 2026-12-30.
- Handbewertungen `score_utility_c`/`_b`, `long_row_init_shaping_w`, `implicit_minimax_alpha`: ausgebaut 2026-12-30 (Nutzer: *"ja bau sie aus."*). Geprueft an allen 372 Spec-Dateien in `models/`, `evaluations/` und `tools/`: die
  Gewichte stehen ueberall auf 0 (`score_utility_c` fehlt in einer). Alte Specs laden weiter, solange das Gewicht 0 ist oder fehlt (`net_mcts/removed_search_fields.rs`). `envelope_*` war im Code schon entfernt.
- `floor_shaping_w` samt Gegner-Gewichtung und Modul `shaping.rs`: ausgebaut 2026-12-30 (Nutzer: *"das braucht keiner mehr im live code"*). 13 aeltere Specs nennen das Feld nicht, dort galt 0,3. Tessa (GUI-Stufen
  "Leicht" und "Schwer") rechnet laut `models/play_engines.json` in ihrem eigenen Wheel 2.0.0 und behaelt die Bewertung; die lebende Engine koennte ihre Spec wegen `envelope_search_c` 1 ohnehin nicht laden. In den Specs ab g4
  steht das Gewicht auf 0. Folge: eine Suche OHNE Spec rechnet nun ohne den Term (Versionsstufe Y). Laeufe auf aelteren Wheels bekommen den Knopf weiter ueber `spec_env.py` (`OLDER_WHEEL_ENV`).
- **Beleg des Ausbaus** (2026-12-30, Wheel 2.1.0, SHA-256 `dc501d013c1b152d`): 594 Rust-Tests gruen; 10 von 10 Champion-Netz-Partien Zug fuer Zug gleich zum Wheel davor, ebenso 10 von 10 mit `chip_probabilities`; Drift
  `hv1_engine2` und Konservierung `hv1_anchor_seg2` GRUEN. Die Netz-Paritaet ohne Spec aendert sich gewollt: der alte Code mit `MOSAIC_FLOOR_SHAPING_W` 0 ergibt genau den neuen Wert `3ba6179851d847ed`, mit 0,3 den alten
  `93fd232744b4f7c7`. Die Vergleichsdatei ist erneuert.
- Fruehes Suchende (`early_stop`): gebaut, nie gemessen (`PREREG_adaptive_sims.md` par.7a).

**Kein Handwert:** Notdeckel gegen Haenger (`MAX_GAME_STEPS`, `MAX_DEPTH`, Zeitlimits) und die gemessenen Rundenverteilungen in `deviate.rs`.
