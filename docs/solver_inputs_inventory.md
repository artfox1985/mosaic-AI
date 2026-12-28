# Inventur: Werte und Stellen aus dem Tiling-Loeser (S4-Eingangsvariante)

Auftrag: `evaluations/PREREG_entity_net_tiling.md` par.4i-f, Absaetze "S4 DIREKT AUF S0" und
"BAUPLAN" Punkt 2. Stand: Zweig `s4-no-solver-inputs`, 2026-12-14. Zeilennummern beziehen sich auf
diesen Zweig NACH dem Bau der Variante (Fundstellen in `features.rs` und `neural_net.py` sind
gegenueber `main` verschoben). Jede Zeile ist **geprueft** (mit Fundstelle, an diesem Zweig gelesen
oder gegrept) oder **ungeprueft** markiert.

Begriffe. *Loeser* = `engine/src/tiling_solver.rs` (Rekursion ueber die Tiling-Platzierungen der vollen
Musterreihen). *Regelmechanik* = `round_end.rs` (Wertung, Strafen, Unplatzierbarkeit); sie bleibt.

## 1. Netz-Eingaben aus dem Loeser (fallen mit der Variante weg)

Der Flachvektor ist 888 Werte breit (`features.rs::INPUT_SIZE`, geprueft). Das Entity-Netz liest ihn
ueber `flat_branch` (`engine/py/neural_net.py`; die frueher genannte Zeile 343 in `entity_towers_net.py` entfiel mit dem Rueckbau E3, nicht neu geprueft).

| # | Wert | Index im Bestandsvektor | Anzahl | Quelle | Urteil |
|---|---|---|---|---|---|
| 1 | `estimated_score` je Spieler, `(solve_round_final_score - score) / 100` | 89 (Ego), 141 (Gegner) | 2 | Direktpfad `features.rs:1491` (`solve_round_final_score`, `tiling_solver.rs:621`), JSON-Pfad `features.rs:936` (liest das Record-Feld aus `serialize.rs:268`), Python-Zwilling `neural_net.py:316` | Loeser-Heuristik (Tiling-Maximum der Rundenpunkte), **soll weg** |
| 2 | Tiling-Projektion: je Spieler 36 Zellen "wird in dieser Runde neu gefuellt" plus 9 Slots "wird vollendet" | 794-883 | 90 | `push_tiling_projection` (`features.rs:670`), Direktpfad `features.rs:1745` (`project_max_tiling`, `tiling_solver.rs:791`), JSON-Pfad `features.rs:1264` ueber `json_to_state`, Wheel-Export `lib.rs:2388` `tiling_projection_values_from_json`, Python `neural_net.py:727` | Loeser-Heuristik, **soll weg** |

Summe: **92 Werte** (`features.rs::SOLVER_INPUT_VALUES`). Lage der Indizes geprueft durch den Test
`features::tests::solver_free_vector_is_legacy_minus_the_solver_values`: Index 88 und 140 tragen den
Punktestand, 89 und 141 den `estimated_score` (Vergleich mit `solve_round_final_score`), 794-883 die
Projektion (Zuschnitt `LEN_BEFORE_TILING_PROJECTION..LEN_BEFORE_ORDERED_DESIGNS`).

Wer die Werte liest: nur der Flachzweig. `flat_branch` bekommt den ganzen Vektor; einzelne Index-Leser
sind der Margin-Kopf (Punktestaende bei 88 und 140, Runde bei 0; beide VOR bzw. UM die entfernten
Stellen, Gegner-Index wandert 140 -> 139: `config.py::FLAT_OPP_SCORE_INDEX`,
`entity_infer.rs::margin_now_from_flat`, beides nachgezogen) und die Buchungsspalten (relativ zur
Modellbreite, Breitenerkennung nachgezogen). Weitere Leser, die an der MODELL-Breite entscheiden und nachgezogen sind: Rust
`margin_booked::margin_booked_wanted_for_model` (Buchungsspalten im Margin-Kopf `entity_infer.rs` und in der
Eingangs-Umrechnung `input_rescale.rs`), Python `neural_net.Mosaic2DNet.margin_now_from_flat` und die
Umrechnungs-Maske (`is_margin_booked_width`, `is_solver_free_width`), `train.widen_flat_input_weight`
(ueber `width_without_margin_booked`). Absolute Index-Leser ausserhalb dieser: gegrept wurden nur
`FLAT_`- und `MARGIN_FLAT_`-Konstanten ueber `engine/`, `config.py`, `train.py`; die Sonden unter
`tools/probes/` (z. B. `margin_dist_count.py`, `round_block_probe.py` lesen `config.FLAT_OPP_SCORE_INDEX`
und folgen damit dem Knopf des eigenen Prozesses) und `tools/build_towers_value_block_test_onnx.py` wurden
**nicht** durchgesehen, ob sie je ein 796er-Netz laden: **ungeprueft**.

Aktiv im Spielpfad der g3-Spec (`models/g3-b01s1.spec.json`): ja, fuer jedes Netz mit Bestandsbreite.
Jedes Blatt der Netzsuche baut den Vektor ueber `features_for_net` (`features.rs`, geprueft) und ruft
dabei beide Loeser-Werte fuer beide Spieler. Die Breite des g3-Netzes selbst (888 mit oder ohne
Chip-Block) ist **ungeprueft**.

## 2. Was NICHT aus dem Loeser stammt (bleibt)

Geprueft durch Grep nach `tiling_solver`, `solve_`, `project_max_tiling` in den Bauern:

- Planes (`features.rs::state_to_planes_direct`, 79 Kanaele): keine Loeser-Referenz in `features.rs`
  ausser den zwei oben; die Hilfen `provocation::remaining_colors`, `completability::cell_is_completable` (frueher `column_build`),
  `plate_builder::achievable_column_fill` enthalten keine Loeser-Referenz (`column_build.rs`, heute `completability.rs`, verweist nur
  an Zeile 71 und 844, beides Tiling-WAHL, nicht Merkmale; `provocation.rs` gar nicht).
- E4 (`supply_demand.rs`), Chip-Gedaechtnis (`chip_memory.rs`), Rundenabrechnung (`margin_booked.rs`):
  keine Loeser-Referenz im Produktivcode; in `chip_memory.rs:203/227` und `margin_booked.rs:241/265`
  steht `resolve_tiling_step` nur in `mod tests`. Die Abrechnung rechnet ueber
  `round_end::find_unplaceable_rows` (Regelmechanik).
- `round_end::projected_unplaceable_penalty` (Strafe unplatzierbarer Reihen): Regelmechanik, bleibt.
- Die Huellen-Familie der Spec (siehe Abschnitt 4, Zeile "Huelle"): kein Loeser.

## 3. Spielpfad-Stellen, die den Loeser rufen (Netz-Eingabe: nein; sie bleiben, ausser eigener Entscheid)

Die Variante aendert NUR die Eingabe. Diese Stellen sind Entscheidungslogik und gehoeren nicht zum
Knopf; sie stehen hier, damit "ohne Loeser" nicht missverstanden wird. "g3-Spec aktiv" heisst: bei den
Werten von `models/g3-b01s1.spec.json` (geprueft: `tiling_value_select` 1, `r5_net_solver` 0,
`envelope_tiling_w` 0.0, `envelope_tiling_value_w` 0.0, kein Feld `round_est_c`, kein Feld
`round_transition_leaf`).

| Stelle | Funktion | Loeser-Aufruf | g3-Spec aktiv |
|---|---|---|---|
| `self_play.rs:2832` `resolve_tiling_step_with_variant` | Tiling-Wahl der Netz-Seiten ohne S0, Zweig `net: Some` -> `best_first_step_exact_or_valued_envelope` (`tiling_solver.rs:2074`), Zweig `None` -> `best_first_step_exact_or_valued` | ja (Maximum der Punkte, dann Netz-Stichentscheid unter Top-12) | **S0 ruft sie als "Bestand" mit** (`self_play.rs:2958`); sie wird nur als Rueckfall bei leerer Abschluss-Menge gespielt (`self_play.rs`, Zweig "Leere Menge: Bestand spielen") und fuer den Zaehler `deviates`. Der Prereg-Satz "dient nur dem Zaehler" ist damit eng gelesen unvollstaendig: der Rueckfall ist ein zweiter Zweck. Ungeprueft, ob der Rueckfall je eintritt. **Abschaltbarkeit ist NICHT Teil dieses Auftrags** (Datei `self_play.rs` gesperrt) |
| `self_play.rs:2943` `resolve_tiling_step_value_select` (S0) | Aufzaehlung aller Abschluesse (`enumerate_tiling_completions`, `tiling_solver.rs:1204`) und Wahl nach Netzwert | Aufzaehlung ueber `round_end`-Mechanik laut Prereg (Regelmechanik, kein Loeser); Fundstelle hier nur oberflaechlich gelesen: **ungeprueft** | ja |
| `self_play.rs:8384/8399`, `referee.rs:208/735` | Aufrufer der Tiling-Wahl in Self-Play und Arena | ja, wie oben | ja |
| `round5.rs:444/448/2021/2024` | Runde 5: exakter Loeser mit Endwertung (`solve_round_final_score_endaware`) | ja | `r5_net_solver` 0, also **Runde 5 ohne Netz-Loeser**; ob dann `round5.rs` spielt, **ungeprueft**. Gehoert zum Auftrag SR5, nicht zu diesem |
| `net_mcts.rs:3522` `round_estimate_points` (K4) | Rundenschaetzer am Blattwert | `solve_round_final_score` | nein: `round_est_c` fehlt in der Spec, Default 0, Zweig "wird gar nicht betreten" (`knob_registry.rs`, Eintrag `MOSAIC_ROUND_EST_C`; Code-Zweig nicht selbst gelesen, ungeprueft) |
| `round_transition.rs:152/821` (Variante B, `MOSAIC_ROUND_TRANSITION_LEAF`) | Tiling am pseudo-terminalen Blatt | `best_first_step_exact` | nein: Feld fehlt, Default 0 (Registry, ungeprueft am Code) |
| `self_play.rs:1665` | Ziel des Mondreihenfolge-Kopfs: beste Reihenfolge nach `solve_round_final_score` | ja | Kopf aus (`moon_head` False im Manifest `manifest_train_g3-b01s1_p_*.json`, cli_args), Self-Play-Seite ungeprueft |
| `mcts.rs:81`, `plate_builder.rs:666`, `plate_builder_v3.rs`, `column_build.rs:844` (heute `completability.rs`) | Heuristik-Pfade (Elo-Anker, Plattenbauer, Spaltenbauer) | ja | Heuristik, nicht Netz; `heuristik_variante` "hv1" steht in der Spec, was daran der Netz-Spielpfad nutzt, ist ungeprueft |
| `serialize.rs:268` | Record-/UI-Feld `estimated_score` (`state_to_json`) | `solve_round_final_score` | ja, sobald ein Record oder die Oberflaeche geschrieben wird (Kosten je Schritt, ungeprueft ob im Self-Play-Hotpath). Die Variante laesst das Feld stehen, der Python-Encoder liest es nicht mehr |
| `lib.rs:2259` (Zustandsansicht `tiling_potenzial`), `lib.rs:2633` (`top_k_tilings`), `py.rs:1370/1405/1412` | Oberflaeche und Python-Exporte | ja | Anzeige, kein Netz-Eingang |

## 4. Huelle (Such-Term der Spec, Auftrag des Koordinators)

**Stand 2026-12-28: der Such-Term, sein Tiling-Zweig und `envelope.rs` sind aus der Engine zurueckgebaut**
(`PREREG_entity_g4_experiment_plan.md` par.12u). Der Rest dieses Abschnitts beschreibt den Stand davor.

Die g3-Spec fuehrt die Huellen-Familie aktiv: `envelope_search_c` 1.0, `envelope_projection_mode` 1,
`envelope_hull_form` 2, `envelope_profile` [1.0, 0.92, 0.67, 0.33, 0.0]; die `_w`-Felder stehen auf 0.0
(geprueft: Spec-Datei).

| Stelle | Rechnet aus dem Loeser? | Netz-Eingabe | Spielpfad |
|---|---|---|---|
| Such-Term (e) der Drafting-Suche: `net_mcts.rs:5415` (`env_c = envelope_search_c`, Zweig bei `!= 0.0`) -> `envelope::search_shift_state` (`envelope.rs:1354`) | **nein** (geprueft: `envelope.rs` hat im Code keine Referenz auf `tiling_solver`, `solve_*`, `project_max_tiling`, `top_k_tilings`; seine `crate::`-Abhaengigkeiten sind `board`, `completability::cell_is_completable` (frueher `column_build`), `dome`, `net_mcts::read_f`, `provocation::remaining_colors`, `scoring::ownership_index_for_grid`, `state`, `tile`, `tie_mirror`) | nein | ja (c = 1.0) |
| `envelope_projection_mode` 1 = "Musterreihen, K3-P" (`envelope.rs:293-303`, Moduskommentar) -> `envelope_score_projected_in` (Definition `envelope.rs:415`, Aufruf im Moduszweig `envelope.rs:1271`) | **nein**: Name "projection" taeuscht, es ist die anteilige Projektion der Musterreihen auf ihre Zielzellen (Kommentar `envelope.rs:280-287`), reine Brettgeometrie, kein Aufruf von `project_max_tiling` | nein | ja |
| Tiling-Zweig der Huelle (d) und Wert-Anteil: `tiling_solver.rs:2152` `best_first_step_envelope_valued`, Spec `envelope_tiling_w`, `envelope_tiling_value_w` | **ja** (Teil der Tiling-Wahl, siehe Abschnitt 3) | nein | Gewicht 0.0 in der g3-Spec; ob der Zweig bei 0.0 trotzdem laeuft, ist **ungeprueft** |

Fazit: Der Huellen-Such-Term laesst sich von der Eingangsvariante nicht beruehren; der Knopf
`MOSAIC_NO_SOLVER_INPUTS` ist fuer ihn ohne Bedeutung.

## 5. Zusammenfassung der Variante

- **Entfernt**: 92 Werte (Tabelle 1), nicht genullt. Begruendung: (a) die Prereg verlangt eine neue
  Eingangsbreite mit frischer Eingangsschicht; (b) Nullen waeren fuer die Engine nicht erkennbar (kein
  Breitenunterschied), und Suche, Arena und Self-Play wuerden entweder einen Knopf oder ein Modell-
  Metadatum brauchen, waehrend die Engine E4, Chip-Gedaechtnis und Buchung bereits an der Flach-Breite
  des geladenen Modells erkennt; (c) beim Entfernen entfaellt der Loeseraufruf im Merkmalsbau, bei
  Nullen nicht ohne weiteren Eingriff.
- **Breiten** (Bestand -> Variante): 888 -> 796; 936 -> 844; 918 -> 826; 966 -> 874; mit Buchung je +2
  (798, 846, 828, 876). Zwischenstufen-Breiten (1187/1235 samt Chip/Buchung, g4)
  sind bewusst nicht abgedeckt.
- **Erkennung**: Rust an der Modell-Flach-Breite (`features.rs::solver_free_legacy_width`), Python am
  Knopf `MOSAIC_NO_SOLVER_INPUTS` (`config.py`).
- **Rest**: Abschaltbarkeit der Bestand-Mitrechnung in S0 (`self_play.rs:2958`) und die Frage, ob der
  Loeser-Rueckfall bei leerer Abschluss-Menge je eintritt, sind Folgearbeit; die Datei ist in diesem
  Auftrag gesperrt.
