# Architektur (Referenz)

**Kanonischer Ort seit 2026-08-28** (aus STATUS.md entflochten, Nutzer-Hinweis:
STATUS ist kein Langzeitgedaechtnis); Herkunft der Inhalte: STATUS-Stand
2026-08-28. Wer aendert, aendert HIER -- STATUS.md verweist nur noch.

**Stand der uebernommenen Beschreibung: 2026-08-25** (so war der Abschnitt in
STATUS ueberschrieben). **Pflegeregel: wer die Architektur aendert, zieht diese
Datei im selben Zug nach** -- und setzt das Stand-Datum neu. Genau daran hat es
gefehlt: die Kanalzahl war beim Uebertrag ueberholt (siehe unten).

## Such- und Engine-Seite (`engine/src/net_mcts.rs`)

- `ACTIVE_LEAF = LeafEval::Net`; Stufe 1 (DFS-Blatt) liegt dormant, Rueckfall
  ist ausgeschlossen (Rundenweitsicht ist harte Anforderung).
- **Leitsatz (Nutzer 2026-09-05): Drafting und Tiling gehen Hand in Hand --
  das Drafting muss zum Teil schon wissen, wie das Tiling agieren wird, um
  Fliesen zu legen und Punkte zu erzeugen.** Stand der Engine dazu: der
  Suchbaum laeuft nur INNERHALB einer Runde; das Blatt am Uebergang Drafting
  -> Tiling ist pseudo-terminal und bekommt EINEN Netzwert auf dem Zustand
  VOR dem Tiling (`ROUND_TRANSITION_SAMPLING = false`, net_mcts.rs:95). Kein
  Stein wird im Baum gelegt; das Tiling erreicht die Suche nur ueber das Netz
  (Eingaben: gebundene Reihen, annehmende Zellen, `solve_round_final_score`
  je Spieler als Punkt-Schaetzer mit greedy Chips, features.rs:690) und ueber
  die K3-P-Projektion fuer die Huelle. Ausnahme Runde 5 (exakter Loeser samt
  Endwertung). Das ist der bekannte Schwachpunkt hinter K3-P (par.9 der
  Einhuellenden-Prereg: H im Draft-Baum konstant) und Gegenstand von
  `PREREG_round_transition_search_sampling.md` (par.7: Aufspaltung in
  deterministisches Tiling im Blatt gegen Neubefuellungs-Sampling).
  **Mit Knopf ST gilt "kein Stein wird im Baum gelegt" NICHT mehr** (Spec-Feld
  `tiling_leaf_enumeration`, Default 0, PREREG_entity_net_tiling.md par.4i-d/par.4i-f;
  `apply_tiling_leaf_enumeration` in net_mcts.rs): am Grenzknoten (Phase Tiling, Runde 1-4)
  zaehlt die Suche alle Abschluesse des EIGENEN Tilings des Wurzelspielers auf
  (`tiling_enumeration::enumerate_tiling_completions`, einschliesslich Chip-Zuteilungen und
  "aufhoeren mit uebrigen Chips"), bewertet jeden Abschluss als Blatt (ein Netz-Batch je Knoten)
  und nimmt das Maximum als Blattwert. Das Tiling des Gegners wird nicht aufgefaechert, Runde 5
  bleibt Bestand, leere Aufzaehlung oder Budgetbruch faellt auf den Bestandswert zurueck
  (gezaehlt, Logzeile `[tiling_st]`). Ohne den Knopf bleibt der Absatz oben die ganze Wahrheit.
- Gumbel-Suche aktiv: `GUMBEL_TOP_M = 16`, `GUMBEL_C_SCALE = 1,0`,
  `DEFAULT_C_PUCT = 1,5`, `floor_shaping_weight = 0,3`.
- `ROUND_TRANSITION_SAMPLING = false`,
  `SHUFFLE_STACK_PEEK_IN_SEARCH = false`, `bootstrap_horizon_rounds = 2`.
- **Runde 5 ist Expectiminimax** mit Zufallsknoten an den Chip-Aufdeckstellen;
  `NODE_BUDGET = 200` ist eine Bezahlbarkeits-, keine Hinreichenszahl --
  **kein geloestes Endspiel** (~3 Halbzuege, Orakel-Uebereinstimmung 81,4
  Prozent). **Korrektur 2026-10-01:** die Suche ist eine Tiefensuche OHNE iterative Vertiefung mit
  einem Knotenzaehler ueber alle Wurzelkinder (`round5.rs:590-624`); erschoepft das erste Kind das
  Budget, entscheidet die Vorsortierung -- gemessen in 86 von 117 Runde-5-Entscheidungen (73,5 %,
  Kalibriersonde `PREREG_r5_net_vs_solver.md` par.6b). "~3 Halbzuege" und die 81,4 Prozent (dieselbe Suchform mit
  20.000 Knoten) tragen damit nicht. Im A/B verliert der Loeser gegen die Netzsuche in Runde 5
  305:495 (z -10,17, `PREREG_r5_net_vs_solver.md` par.6a); ein iterativer Loeser ist dort par.5a. Der frueher hier genannte zweite, eingefrorene Loeser
  `round5_anchor.rs` ist mit B4b **entfernt** (2026-08-27); der Anker-Schutz
  liegt seither in einem eingefrorenen Heuristik-Artefakt, aktuell
  `models/frozen_heuristics/hv1_anchor_seg2` (Neuverankerung 2026-09-12; das
  vorherige `hv1_anchor` ist seit 2026-09-13 geloescht), und eine
  Anker-Messung laeuft ueber `tools/anchor_arena.py`.
- **Der Stapelzug wird gesammelt aufgeloest**
  (`self_play.rs::resolve_and_apply_stack_draw`, Default-Pfad): die Suche
  bewertet EINEN Peek, danach zieht eine handgeschriebene Schleife weiter und
  waehlt Platte, Slot und Rotation selbst -- Kosten und Ergebnis weichen vom
  Bewerteten ab.
- **`apply_via_chosen_action` ist je Pfad verschieden.** Korpus und
  Netz-Self-Play loesen den Stapelzug NICHT gleich auf; die Tabelle der Pfade
  und die Folgen fuer die Trainingsziele stehen in STATUS, Abschnitt
  "STAPELZUG" (aktueller Strang mit offenem Wecker in
  `PREREG_v23_window.md` par.4).
- **Es gibt DREI In-Process-Pfade**: `play_arena_game` (Heuristik gegen
  Heuristik), `unified_game_loop` (Netz gegen Heuristik, **hier haengt der
  Anker**) und `RefereeGame`. Wer den Referee mit dem Arena-Pfad vergleicht,
  MUSS `set_apply_modes((True, False))` setzen -- sonst bekommt die Heuristik
  das Netz-Verhalten.

## Netz- und Trainingsseite (`config.py`, `engine/py/neural_net.py`)

- **`INPUT_SIZE = 755`** (config.py:38 und engine/src/features.rs:18 -- die
  beiden EINZIGEN Literale; alles andere liest sie oder holt sie aus den
  Checkpoint-Metadaten). Wachstum: 708 -> 714 (+6 `col_f_max`, 2026-08-25)
  -> 744 (+30 Sicht-Arm v24-b04, 2026-09-05) -> 755 (+11 Kuppelstapel-Wissen,
  Abschnitt 15, Variante B, 2026-09-11). **`NUM_ACTIONS = 406`** (config.py:43).
- **`NUM_PLANES_CHANNELS = 79`** (engine/src/features.rs:813, geprueft
  2026-08-28). Der STATUS-Stand vom 2026-08-25 nannte hier noch **77**; die
  beiden Spezialfeld-Kanaele kamen mit Schritt 1a des v22-Schlachtplans dazu
  (`e91cd34`, additiv, Paritaets-Hash haelt). Der aeltere Zuwachs war Kanal 76
  (Erreichbarkeit).
- Die neuen Groessen werden in `serialize::serialize_player` **einmal**
  gerechnet und ins Zustands-JSON geschrieben; der Rust-JSON-Pfad und Python
  LESEN sie, nur `state_to_features_direct` rechnet selbst (bewacht von den
  `direct_matches_json_path_*`-Tests). Kosten als Bitmaske: plus 0,27 Prozent
  je Korpus statt plus 3,80 Prozent als Liste.
- **Altmodelle bleiben bitgleich**: `net::split_planes_flat_batch_src` kuerzt
  den Planes-Block auf die Modellbreite und liest den Flat-Block ab der
  Quell-Grenze; neue Groessen haengen am ENDE ihres Blocks. Am Champion
  belegt (Paritaets-Hash unveraendert), nicht hergeleitet.
- Champion-Encoder ist **2D** (`Mosaic2DNet`); der flache `MosaicNet` bleibt
  Parallel- und Messarm.
- Koepfe: `policy`, `value`, `moon_order`, `points`, `ownership`,
  `opp_points`. `ownership` ist 140 breit, `OWNERSHIP_WEIGHT = 0,0`
  (config.py:79) -- der Champion-Kopf ist **untrainiert**.
- `VALUE_WEIGHT = 0,2`, `POINTS_WEIGHT = 0,5` (config.py:66/67),
  `VALUE_SCALE = 50,0`, `TD_LAMBDA = 0,5`, `VALUE_OPP_EPSILON = 0,0`
  (neural_net.py:807/808/813).
- **Value-Ziel ist margen-BLIND** (`values_wdl`, TD-Blend aus
  Bootstrap-Gewinnwahrscheinlichkeit und hartem Ausgang). Training:
  `--value-head wdl --select-by-brier`.
- Der WDL-Bootstrap ist seit 2026-08-27 **nativ per Default**; entstaucht wird
  nur noch die Blockliste der fuenf tanh-Aera-Praefixe
  (`LEGACY_STRETCHED_PREFIXES`), mit eigener eingefrorener Konstante fuer den
  v20-Traeger-Kurzschluss (`V20_CARRIER_SHORTCUT_PREFIXES`).
- Champion: `models/champion.txt` zeigt auf `v21_2d_brierbest` (geprueft
  2026-08-28).

## Wo der Code Information ABSICHTLICH vernichtet (Naht-Audit 2026-09-09)

**Wozu diese Liste.** Selfplay, Arena, Gating und die Offline-Metriken vergleichen zwei
Agenten IM SELBEN Weltmodell. Ein Fehler im geteilten Modell wirkt auf beide Seiten gleich
und kuerzt sich weg -- er kostet null Elo, bei jeder Partienzahl. **Symmetrische Defekte
sind fuer symmetrische Messung unsichtbar.** Die einzige Gegenwehr ist, die Stellen
aufzuzaehlen, an denen Information absichtlich verschwindet, und jede zwei Fragen
beantworten zu lassen: WESSEN Informationsmenge modelliert sie, und was nimmt sie weg, das
der Spieler rechtmaessig HAT?

Die Liste ist endlich und greppbar: `.shuffle(`, `choose_multiple`, Kuerzungen wie
`net.rs::build_inputs`. Stand 2026-09-09: 24 Mischstellen; dazu seit 2026-09-16 die
Neubefuellung im Suchblatt (Variante B, eigene Zeile unten).

| Stelle | Was | Urteil |
| --- | --- | --- |
| `net_mcts.rs::determinize_hidden_information` / `determinize_hidden_information_for` (Rumpf ~:2659-2706), Aufruf ueber `determinize_root_for` (~:6858; Aufrufe ~:6938 und ~:7400; bis 2026-09 `:987` via `:3952`) | Wurzel-Determinisierung, ruft seit 2026-09-10 `state::determinize_dome_pool(state, Some(current_player), rng)` statt `dome_tile_pool.shuffle` | **REPARIERT** (par.7 Variante A): modelliert die Informationsmenge des SUCHENDEN (`current_player`, unmittelbar danach als `root_player` gelesen). Weggenommen wird nur noch das unbekannte Praefix plus, seit K8 (2026-11-30), Designs und Typ-Reihenfolge fremder Rueckgabe-Bloecke (Laenge und Typ-Multimenge je Block bleiben); der eigene Block bleibt stehen. `PREREG_dome_stack_information_sets.md`; zu fremden Bloecken die Zeile "fremde Rueckgabe-Bloecke" unten (REPARIERT) |
| `net_mcts.rs::world_check_select` (Ast W, `PREREG_entity_search_knobs.md` par.4b, 2026-12-13) | ZUSAETZLICHE Wurzel-Determinisierungen: je Zusatzwelt eine neue Gumbel-Suche ueber `build_gumbel_tree_inner_for` (Betrachter `None`), also derselbe Weg `determinize_root_for` -> `determinize_hidden_information` wie die Basiswelt, nur k-mal (Default 2) und mit auf die zwei Finalisten beschraenkter Wurzel. Nur mit Spec-Feld `world_check` 1 oder 2, ohne Feld kein Aufruf | in Ordnung: *Wessen Informationsmenge:* die des Suchenden (`current_player`), wie die Basiswelt. *Was weggenommen wird:* nichts zusaetzlich; die Zusatzwelten ziehen weitere Stichproben aus derselben Menge, die der Spieler nicht kennt. Gemittelt werden nur die Q der zwei Finalisten, nicht die Politik (Strategy-Fusion-Befund `PREREG_ismcts_determinizations.md`) |
| `state.rs::determinize_dome_pool`, unbekannter Praefix (~:407, bis 2026-09 `:243`) | mischt `dome_tile_pool[..prefix_len]` INKLUSIVE Index 0, der obersten Platte; deren Rueckseite (Typ Wild/Spezial) ist oeffentlich (`serialize.rs:357-363` `dome_stack_top_type`, Merkmal P.2 seit v24-b04) | **OFFENER BEFUND (Sichtinventur 2026-09-13, `PREREG_stack_top_feature.md` par.15 P.10):** nimmt dem Suchenden den sichtbaren Typ der obersten Platte, in jeder Determinisierung neu gewuerfelt. Fix GEBAUT 2026-09-13, 02:35 (`restore_top_plate_type`, Nutzer: "p10 fix kommt jetzt"), Wheel folgt nach dem Messende. Nachtrag 2026-11-30: der Fix steht im Code (`state.rs::determinize_dome_pool` ruft `restore_top_plate_type` am Ende, ~:424); ob das heutige Wheel ihn traegt, ist hier NICHT geprueft. **K9 (2026-12-01, `PREREG_entity_search_generations.md` par.3 Nachtrag):** der Tausch nahm die ERSTE typgleiche Platte und mischte nicht neu, die vorher oberste (Gegentyp) lag dadurch zu oft auf Platz 2 (gleiche Klasse wie der K2-Typfolge-Bias). Jetzt `state.rs::condition_top_plate_type`: oberste Platte gleichverteilt unter dem Typ im Segment, Rest des Segments neu gemischt; passt der Typ schon, unveraendert und ohne RNG. *Wessen Informationsmenge:* unveraendert die des Blickenden. *Was weggenommen wird:* nur die Reihenfolge im Segment, bedingt auf den sichtbaren Typ oben. Test `state.rs::k9_top_plate_conditioning_matches_conditional_uniform` (n = 20.000 Seeds, Typ und Design an Platz 1 und 2 gegen die bedingte Gleichverteilung, Band 5 Standardabweichungen) und `k9_conditioning_holds_in_the_foreign_block_branch`. Dieselbe Regel jetzt auch in `self_play.rs::reshuffle_hidden_world_for_excursion` und `serialize.rs::json_to_state` |
| `state.rs::determinize_dome_pool`, fremde Rueckgabe-Bloecke (Zweig ~:418-433, Rumpf `redistribute_unknown_designs` ~:529), K5/K8 2026-11-30 | seit K8: gibt es aus Sicht von `viewer = Some(v)` einen Block mit `returner != v`, bilden unbekanntes Praefix, ALLE fremden Bloecke und die fuer `v` verdeckten gezogenen Platten EINE unbekannte Menge (kanonisch nach `tile_id` sortiert, gemischt); verdeckte gezogene Positionen nehmen je eine Platte ihres Typs, jeder fremde Block so viele Spezial-/Wildplatten wie vorher und wird gemischt, der Rest wird gemischt das Praefix; Typ der obersten Platte danach wiederhergestellt. Ohne fremden Block Byte fuer Byte der Bestand. Bis K8: Block nur in sich permutiert, echte Design-Menge blieb (Begruendung "die Fronten lagen offen", `docs/engine_manual.md` Entscheid 2026-09-10, inzwischen berichtigt) | **REPARIERT (K8, 2026-11-30)**, vorher ORAKEL (Nutzer 2026-11-30, `PREREG_entity_search_generations.md` par.10.4 F1: der Gegner sieht von den gezogenen Platten nur die Rueckseiten (Typen) und die Vorderseite der gelegten Platte, weder die Designs der zurueckgelegten noch ihre Reihenfolge; Handbuch berichtigt). *Wessen Informationsmenge:* die des Suchenden. *Was er zu Unrecht behaelt:* die echte Design-Menge des fremden Blocks (und damit auch die des unbekannten Praefixes als Restmenge). *Was K8 jetzt wegnimmt:* Designs und Typ-Reihenfolge fremder Bloecke; es bleiben Lage, Laenge und Typ-Multimenge je Block (die gesehenen Rueckseiten), der eigene Block samt Reihenfolge und der Typ der obersten Platte. Abnahmen: Zwillingstests `stack_stop_tests.rs::k8_*` (Netzeingabe und determinisierte Welt gleich bei verschiedenen Designs bzw. verschiedener Reihenfolge im fremden Block), Bestandstest `state.rs::k8_without_foreign_blocks_is_byte_identical_to_the_old_path`. `viewer = None` (Diagnose-/Label-Rollouts) bleibt bewusst beim Bestand: Bloecke nur in sich permutiert. Der Netzeingang war schon korrekt (nur Laenge und Typen je fremdem Block) |
| `round_transition_deep.rs::simulate_one_round` (Aufruf ~:634, bis 2026-09 `:623`) | `simulate_one_round` determinisiert den Stapel beim Eintritt, ebenfalls ueber `determinize_dome_pool`, aber mit `viewer = None` | **REPARIERT (2026-11-30, Folgeauftrag zu K8)**: mit `viewer = None` gilt JEDER Block als fremd; seine Designs werden typtreu mit dem unbekannten Praefix (und verdeckten gezogenen Platten) neu verteilt, Lage, Laenge und Typ-Multimenge je Block bleiben, die Reihenfolge faellt weg. *Wessen Informationsmenge:* die gemeinsame beider Spieler -- die Rollout-Kette liefert `[f64; 2]` fuer BEIDE und laeuft aus den Label-Pfaden (Bootstrap-Label `self_play.rs::sample_bootstrap_label` in JEDER Netz-Self-Play-Partie mit `labels: Some`, rtv nur mit `record_rtv`), nicht aus dem Baum eines Wurzelspielers. Ein Block-Design kennt nur sein Rueckleger, der andere nur die Rueckseiten; gemeinsames Wissen ist darum nur Lage, Laenge, Typen. *Vorher:* jeder Block nur in sich permutiert, die echte Design-Menge blieb stehen (mildes Orakel fuer beide Seiten). Test `state.rs::viewer_none_redraws_designs_of_every_block` |
| `net_mcts.rs` ~:6523, ~:7121, ~:7506 (bis 2026-09 `:4010`, `:4139`, `:4448`) | Neumischen bei `DrawStackPeek` im Baum, seit 2026-09-10 ueber `determinize_dome_pool(.., Some(mover), ..)` | RUHEND (`SHUFFLE_STACK_PEEK_IN_SEARCH = false`, ~:2575, bis 2026-09 `:904`; gemessen schlechter, 17 % -> 9 % Siege). Der blinde Fleck der Kommentare dort ist berichtigt ("volles Mischen ist exakt richtig" war falsch) |
| `self_play.rs::mean_rollout_diff` (~:10073), `value_noise_floor_diagnostic` (~:10927); bis 2026-09 `:5140`/`:5973` | Diagnose-Rollouts wuerfeln das Verdeckte neu, seit 2026-09-10 ueber `determinize_dome_pool(.., None, ..)` | in Ordnung: Diagnose ohne Wurzelspieler, gleiche Klasse wie `round_transition_deep.rs::simulate_one_round` (seit 2026-11-30 auch hier: Block-Designs typtreu neu verteilt). Ohne bekannte Bloecke byte-identisch zum fruehreren `shuffle` |
| `net_mcts.rs::search_start_placement` (2026-09-12) | Wurzel-Determinisierung der STARTSETZUNGS-Suche, ueber `determinize_hidden_information_for(state, pi, rng)` -- der Wrapper mit EXPLIZITEM Betrachter | in Ordnung, und die Stelle, an der die Frage "wessen Informationsmenge?" den Code geaendert hat: der Suchende ist hier NICHT `current_player`. Der Nicht-Starter legt zuerst (`game.rs::apply_start_placement`), waehrend `current_player` schon der Startspieler ist -- der Bestands-Wrapper haette aus der Sicht der falschen Seite determinisiert. Weggenommen wird dasselbe wie an der Drafting-Wurzel (unbekanntes Praefix, seit K8 Designs und Reihenfolge in fremden Rueckgabe-Bloecken). Noetig ist sie, weil `apply_start_placement` die Luecke im Display SOFORT vom Stapel nachzieht: ohne sie saehe die Suche die echte verdeckte Nachziehplatte. `PREREG_start_dome_choice.md` par.9c. Seit 2026-11-30 (K1, `PREREG_entity_search_generations.md` par.3) liest auch der PRIOR die Sicht von `pi` (`start_placement_ego_state`), und der Start-Record traegt `player` = `pi` samt Zustand aus dessen Ego-Sicht (`self_play.rs::start_record_state_json`); vorher sah der Prior der ersten Setzung die Sicht des Starters |
| `round_transition.rs::round_transition_leaf_state` (2026-09-16) | Variante B des Rundenuebergangs: am pseudo-terminalen SUCHBLATT der Runden 1-4 wird EINE Fabrik-Neubefuellung gezogen -- `determinize_dome_pool(.., Some(viewer), ..)` fuer den Kuppelstapel, dann `advance_one_chance` (Beutel-Reihenfolge und Bonuschip-Vorrat gemischt, Turm-Nachfuellung ueber `draw_with_refill`). Knopf `MOSAIC_ROUND_TRANSITION_LEAF`, Default AUS | in Ordnung. **Wessen Informationsmenge:** die des SUCHENDEN, und zwar des WURZELSPIELERS (`viewer` kommt aus `RoundTransitionLeafCtx`, gesetzt an der Wurzel der drei Suchtreiber) -- nicht `current_player`, der im Tiling zwischen den Schritten wechselt. Dieselbe Mischregel wie die Wurzel, keine eigene (`PREREG_round_transition_search_sampling.md` par.8/par.9). **Was weggenommen wird:** die Reihenfolge im Beutel, im verdeckten Chip-Vorrat und im unbekannten Teil des Kuppelstapels -- alles echt verdeckt. **Was ausdruecklich NICHT weggenommen wird:** die Zusammensetzung. Die Fuellung kommt aus dem ECHTEN Beutel mit dem Turm daneben, nie aus der Summe und nie aus einem zusammengeworfenen Pool (par.10 BAUVORGABE) -- ein zaehlender Spieler kennt die Aufteilung Beutel/Turm je Farbe exakt (106 von 106 Entscheidungspunkten, `PREREG_stack_top_feature.md` par.14), und bei knappem Beutel sind die ersten Fliesen damit SICHER. Ein zusammengeworfener Pool wuerde genau diese Sicherheit wegwuerfeln. Sichttor dazu GEFAHREN 2026-09-17 (par.17.7 (d)): **GRUEN**, n = 300 Blatt-Zustaende der Runden 3 und 4 mit `bag_count` < 21, 0 Verstoesse in allen drei Kriterien (Quelle, exakte Bilanz, sichere Beutel-Steine), Instrument `tools/probes/round_transition_leaf_sight_gate.py`; im Kleinen geprueft von `leaf_fill_takes_only_tiles_from_bag_and_tower` |
| `features.rs::tiling_projection_from_json` (2026-09-17) | KEINE neue Mischregel, aber eine neue AUFRUFSTELLE einer bestehenden: der JSON-Pfad des Encoders rekonstruiert den Zustand ueber `serialize::json_to_state` mit festem Seed 0, und der mischt dabei Beutel, Turm, Kuppelstapel und Chip-Vorrat neu (Variante C, Abschnitt 17, `PREREG_round_transition_search_sampling.md` par.18) | in Ordnung, und der Grund ist, dass NICHTS davon gelesen wird: die Tiling-Projektion haengt allein an `state.players[pi]` (Feld-Herleitung im Kommentarblock ueber `tiling_solver::TilingKey`). Weggenommen wird dem Merkmal also nichts, das ein Spieler hat; die gemischten Bestaende gehen in keinen der 90 Werte ein. Bewacht wird das empirisch von `direct_matches_json_path_*`: der Direktpfad (ECHTER Zustand, nichts gemischt) und der JSON-Pfad muessen Wert fuer Wert gleich sein -- eine Abhaengigkeit von der gewuerfelten Reihenfolge wuerde dort auffallen. Dieselbe Route fahren `lib.rs::state_planes_from_json` und `lib.rs::scoring_shaping_e_json` seit laengerem |
| `tiling_solver.rs::tiling_key` (2026-09-21) | Der Cache-Schluessel des Tiling-Solvers fuehrt je Bonuschip nur noch die Farb-MENGE als Bitmaske (`round_end::chip_sig`) statt der Farbliste; die Reihenfolge INNERHALB eines Chips faellt damit weg | in Ordnung. **Wessen Informationsmenge:** keine -- der Schluessel ist kein Spielzustand, sondern eine Memoisierung ueber `state.players[pi]`. **Was weggenommen wird:** nichts, was ein Spieler hat. Die Reihenfolge in einem Chip ist ein Artefakt der Abschrift (`docs/bonus_chips_colors.csv` fuehrt zwei von fuenf zweifarbigen Kombinationen verdreht), im Spiel bedeutungslos; Wertung und Verbrauch lesen sie ohnehin als Menge (`round_end::chip_sig`, `colors.contains`). **Was ausdruecklich NICHT weggenommen wird:** die Reihenfolge UEBER die Chips. Ein erster Anlauf am 2026-09-20 sortierte auch die, mit derselben Austauschbarkeits-Begruendung -- das ist falsch, weil `chip_allocations` ab mehr als `CHIP_ALLOC_CAP` (14) Chips auf `greedy_chip_indices` zurueckfaellt und dort in HANDINDEX-Reihenfolge waehlt (`round_end.rs:574`, Vorfall `referee.rs:791-795`). Zwei Haende mit derselben Multimenge in anderer Reihenfolge koennen also verschieden ausgehen und duerfen keinen Schluessel teilen. Die Bitmaske deckt zusaetzlich den JSON-Weg ab: `serialize::bonus_chip_from_json` uebernimmt die Farbliste woertlich, Records von vor der Kanonisierung tragen dort weiter verdrehte Paare |
| `dome.rs::build_bonus_chip_pool` (2026-09-20) | sortiert die Farben jedes Plaettchens beim Vorratsbau kanonisch | in Ordnung, gleiche Begruendung wie die Zeile darueber -- das ist die Ursachenbehebung fuer engine-gebaute Zustaende. Sie deckt rekonstruierte Zustaende NICHT ab, dafuer sorgt die Bitmaske |
| `net_mcts.rs::determinize_hidden_information_for`, Chip-Teil (~:2686-2705, `hidden_chips.shuffle` ~:2700; bis 2026-09 `:1003`) | verdeckte Bonuschips | in Ordnung -- und **das Vorbild**: aufgedeckte Fabrik-Chips bleiben ausdruecklich unangetastet |
| `round_transition.rs::advance_one_chance` (~:210-211) und `sample_round_transition_value` (~:495-496), dazu die Test-Helfer `drive_to_*` (ab ~:573, `#[cfg(test)]`); `round_transition_resample.rs` mischt seit dem Umbau nicht mehr selbst, sondern ruft `advance_one_chance` (~:130; bis 2026-09 eigener Shuffle `:193`); Beutel-Shuffle in `self_play.rs::mean_rollout_diff` (~:10068, bis 2026-09 `:5093`) und `value_noise_floor_diagnostic` (~:10925) | Beutel und verdeckter Chip-Vorrat | in Ordnung: Reihenfolge ist echt verdeckt, die Multimenge bleibt erhalten |
| `scoring.rs:106` | Auswahl der Wertungsplatten | Spielaufbau, keine Informationsfrage |
| `mcts.rs` ~:505 (`root_state = state.clone()`, bis 2026-09 `:502`; Heuristik-MCTS, Elo-Anker) | KEINE Determinisierung: die Suche laeuft auf `state.clone()`, `DrawStackPeek` deckt im Baum die echten Stapelplatten auf, geleerte Fabriken die echten Bonuschips | **bewusst so belassen** (Nutzer 2026-09-26: *"Zu 9: lass es so."*). Die Heuristik sieht mehr, als ein Spieler rechtmaessig hat; das Leck ist Teil der Definition von `hv1_anchor_seg2`, eine Reparatur wuerde den Anker bewegen. Code-Review 2026-09-26 Befund #9, `evaluations/review/code_review_2026-09-26_verification.md` |
| `mcts.rs::rank_actions_cheap` (~:326, bis 2026-09 `:235`), `self_play.rs` Mond-Permutationen `perms.shuffle` (~:1646, bis 2026-09 `:803`) | Zugreihenfolge, Permutationen | Gleichstandsaufloesung, keine Informationsfrage |
| `self_play.rs::resolve_and_apply_stack_draw_with` (~:1315; Stopp-Regel ~:1336-1381, Wahl ~:1383-1393), betreten aus `apply_chosen_action_with` (~:1601) bei `!stack_draw_research() && !game::stack_move_decided_by_loop(..)` (`game.rs` ~:823), K5 2026-11-30 | KEINE Mischung: der Stapelzug in einem Stueck liest fuer Stopp-Regel (`best_eval_for_tile` ueber `pending_stack_draw`) und Wahl die VORDERSEITEN der gezogenen Platten, bevor aufgehoert wird | **bewusst belassen**, gleiche Klasse wie die `mcts.rs`-Zeile darueber (Anker-Definition). Orakel fuer jede Seite ohne erweiterte Knoten (`extended_action_nodes` aus): Heuristik, Anker, 406er-Netze und laut Kommentar `game.rs` ~:821 auch GUI, Referee, Replay -- ausser unter `MOSAIC_STACK_DRAW_RESEARCH=1`, wo jede Seite ueber die Schleife geht (Kommentar ~:1590). *Wessen Informationsmenge:* keine Spieler-Sicht, sondern die volle. *Was sie gibt, das der Spieler nicht hat:* die Designs der verdeckt gezogenen Platten vor dem Entscheid "weiter oder aufhoeren". Eine Reparatur bewegte `hv1_anchor_seg2` |
| `self_play.rs::sample_random_return_order` (`ReturnOrderRandom`, Shuffle ~:1233) und `sibling_ranking_diagnostic` (Kandidaten-Stichprobe `idxs.shuffle` ~:10567), K5 2026-11-30 | Erzeugungsstreuung der EIGENEN Rueckgabe-Reihenfolge (`MOSAIC_RETURN_ORDER_RANDOM_P`, Default 0 = aus) bzw. Stichprobe der Kinder einer Diagnose-Sonde | Aktions-Streuung bzw. Stichprobe, keine Informationsfrage: beide mischen keine verdeckte Information, sondern eine Wahl bzw. eine Kandidatenliste |
| `features.rs::action_to_id` (Zweig `"dome" \| "choose_dome_slot"`) | ID-BUENDELUNG statt Mischen: die vier Rotationen derselben (Platte, Slot) fallen auf EINE ID; ihre Besuchsmasse addiert sich (`t_policy[id] += prob`, `corpus_dataset.py:1314`) | **absichtlich**, weil die Rotation seit Baustein B eine eigene Stufe-2-Entscheidung mit eigener ID-Familie ist (`choose_dome_rotation`, 391-394): der Kopf lernt sie getrennt, nicht als Kreuzprodukt. Weggenommen wird nichts, das ein Spieler HAT -- es ist eine Aufteilung des Aktionsraums, keine Modellierung von Unwissen. Kehrseite: an der Startsetzung (`is_start`) gibt es die Stufe 2 nicht, dort verliert das Ziel die Rotation wirklich |
| `self_play.rs:226-235` (`action_to_env_dict`, Zweig `Stone`) | `moon_order` fliesst NICHT in die ID ein: Mondvarianten desselben Sonnenzugs teilen sich eine ID | **absichtlich**, und seit 2026-09-18 nur noch der RUECKFALL: die Suche kombiniert die Priors dieser Varianten separat (`net_mcts.rs` `build_untried_actions`), der Policy-Kopf traegt die Farbreihenfolge als EIGENEN Kopf (`moon`). Eine ID je PERMUTATION wuerde `NUM_ACTIONS` sprengen, ohne dass der Kopf die Trennung lernen koennte -- eine ID je TEILENTSCHEIDUNG dagegen nicht, und genau das ist Weg A (Zeile unten): fuenf Farb-IDs, mehrfach hintereinander benutzt. Fuer eine Seite mit 414er-Policy ist die Buendelung damit aufgehoben; fuer ein 406er-Netz und die Heuristik bleibt sie |
| `game.rs` (Weg A, `pending_moon_order`; R3, `pending_return_order`), 2026-09-18 | KEINE Mischung und keine Buendelung, sondern ihre UMKEHRUNG: die Mondstapel-Reihenfolge und der Kopf der Rueckgabe-Reihenfolge werden zu eigenen Entscheidungsknoten mit eigenen Aktions-IDs (`choose_moon_top` 406-410, `choose_return_first` 411-413, `NUM_ACTIONS` 406 -> 414) | **absichtlich, und hier eingetragen, weil die Regel unten das fuer JEDE Aenderung am Aktionsraum verlangt.** *Wessen Informationsmenge:* die des ziehenden Spielers, und zwar unveraendert -- der Knoten waehlt ausschliesslich unter Dingen, die er ohnehin in der Hand hat (die Reststeine seines eigenen Sonnenzugs; die von ihm selbst gezogenen, aufgedeckten Kuppelplatten). *Was weggenommen wird:* nichts. Der Gegner sieht vom Mondstapel weiterhin nur die oberste Farbe (`factory.rs` `moon_top_colors`) und vom Rueckgabeblock weiterhin nur Menge und Blockgrenze (`state.rs` `determinize_dome_pool`) -- der Knoten aendert an keiner dieser beiden Sichten etwas. *Tor:* `GameState::extended_action_nodes[spieler]`, gesetzt nur in `self_play::unified_game_loop` fuer eine Seite, deren Netz mindestens `NUM_ACTIONS` Policy-Ausgaenge hat. `PREREG_moon_stack_order.md` par.12.6, `PREREG_dome_return_order.md` par.12.7 |
| `serialize.rs::dome_pool_view` (Feld `designs`) | SORTIERUNG als Informationsvernichtung: die Design-Nummern des EIGENEN Rueckgabeblocks stehen als sortierte Multimenge im Record, die Reihenfolge fiel weg | **seit 2026-09-18 additiv aufgehoben** (R2/P.16): daneben steht `designs_ordered` in Stapelreihenfolge, und der Encoder liest daraus Abschnitt 18 (vier Werte, `INPUT_SIZE` 884 -> 888). Die Sortierung war eine Annahme ueber die SICHT ("der Spieler haelt die Reihenfolge im zurueckgelegten Block nicht auseinander"), und sie war falsch: er hat die Reihenfolge selbst GEWAEHLT, und `determinize_dome_pool` laesst sie ihm auch in der Suche. Fremde Bloecke bleiben unberuehrt `null` -- dort ist schon die MENGE der Designs nie gesehen worden. `PREREG_dome_return_order.md` par.12.6 |
| `self_play.rs::reshuffle_hidden_world_for_excursion` (Aufruf in `run_net_self_play` am Ausflug-Abzweig, gebaut 2026-09-26, ungebaut im Wheel, Knopf `MOSAIC_EXCURSION_RESHUFFLE`, Default aus) | Neumischung der verdeckten Welt am Abzweig eines Ausflugs (Weg B) mit dem Ausflug-RNG: `bag.tiles` komplett, das unbekannte Praefix des Kuppelstapels (`dome_pool_unknown_prefix_len`, Typ der obersten Platte danach wiederhergestellt ueber `state::condition_top_plate_type`, seit K9 2026-12-01 gleichverteilt unter dem Typ mit Neumischung des Rests), die verdeckten Bonuschips (Pool plus unaufgedeckte Fabrik-Chips, gemeinsam gemischt, auf dieselben Plaetze verteilt) | in Ordnung, **neu eingetragen** (Code-Review 2026-09-26 #14, Nutzer: "Takte es ein"). **Wessen Informationsmenge:** die GEMEINSAME Unwissenheit beider Spieler ("niemand weiss es"), ausdruecklich NICHT die eines Spielers -- darum nicht `determinize_dome_pool`, das nur "Sicht von v" (fremde Bloecke seit K8 typtreu neu gezogen) oder `None` (auch der eigene Block permutiert) kennt; beides vernichtete eine Reihenfolge, die ihr Rueckleger gewaehlt hat. **Was sie wegnimmt, das ein Spieler rechtmaessig hat:** nichts. Die Beutelreihenfolge, die Identitaeten im unbekannten Stapelpraefix und die verdeckten Chip-Werte kennt keiner; die Farbzaehler, die Stapelmaske, der Typ der obersten Platte, JEDER Rueckgabeblock samt Reihenfolge (`dome_pool_known_blocks`, auch bei `MOSAIC_DOME_POOL_KNOWLEDGE=0`), aufgedeckte Chips und offene Wahlen (`pending_*`) bleiben. Zweck ist keine Sicht-, sondern eine Kopplungsfrage: ohne Knopf teilen Haupt- und Ausflugspartie die verdeckte ZUKUNFT (`Bag::draw` nimmt ohne RNG vom Anfang), nicht nur den Vorlauf. Test `self_play.rs::review_2026_09_26_tests::excursion_reshuffle_keeps_public_and_own_knowledge` |
| `self_play.rs::run_net_self_play`, Ausspielen der Blatt-Stichprobe (ENTWURF 2026-12-08, nicht kompiliert, Knopf `MOSAIC_LEAF_SAMPLE_K`, Default 0 = aus, `PREREG_entity_value_metric_validation.md` par.7f Stufe 2) | KEINE neue Mischregel, sondern eine neue AUFRUFSTELLE von `reshuffle_hidden_world_for_excursion` (Zeile darueber): vor dem Ausspielen jedes Blatts wird ein Klon des Blatt-Zustands mit dem eigenen Strom des Blatts (`LEAF_SAMPLE_SEED_DISTINGUISHER`, Zaehler `1 + i`) neu gemischt, UNABHAENGIG von `MOSAIC_EXCURSION_RESHUFFLE`. Der Blatt-Zustand selbst ist ein Knoten aus `build_net_tree`, also aus einer Welt, die die Suche an ihrer Wurzel aus Sicht des Wurzelspielers gezogen hat (`determinize_root_for`) | in Ordnung, mit benannter Grenze. **Wessen Informationsmenge:** die gemeinsame Unwissenheit beider Spieler, wie am Ausflug-Abzweig: neu gezogen wird nur, was KEINER kennt (Beutelreihenfolge, unbekanntes Stapelpraefix bedingt auf den Typ der obersten Platte, verdeckte Chips). Zweck ist, dass der Ausgang nicht an der verdeckten Zukunft der Suchwelt haengt, die die Suche selbst ausgewuerfelt hat. **Was weggenommen wird, das ein Spieler rechtmaessig hat:** nichts; Farbzaehler, Rueckgabebloecke samt Reihenfolge, aufgedeckte Chips, offene Wahlen (`pending_*`) und gezogene Platten (`pending_stack_draw`) bleiben stehen. **Benannte Grenze (par.7f (a), Herleitung, ungeprueft am Lauf):** was die Wurzel-Determinisierung schon vor dem Blatt fuer den GEGNER gesampelt hat (seit K8 Designs und Reihenfolge seines eigenen Rueckgabe-Blocks, vor dem Aufhoeren verdeckt gezogene Platten), steht im Blatt-Zustand als Tatsache und wird von der Neumischung NICHT zurueckgenommen; im Ausspielen spielt der Gegner also mit einer gesampelten Version seines eigenen Wissens. Die Ausspielung geht in keinen Korpus (`data/leafsample/leafsample_*.pkl`) und nicht zurueck in die Hauptpartie |
| `net_mcts.rs::net_search_drafting_action_reuse` mit `take_reuse_start`/`retained_world_matches` (ENTWURF 2026-10-05, nicht kompiliert, Knopf `tree_reuse`/`MOSAIC_TREE_REUSE`, Default aus) | KEINE neue Mischung, sondern das GEGENTEIL: eine Reuse-Suche zieht an ihrer Wurzel KEINE neue Welt (`DETERMINIZE_ROOT_HIDDEN_INFO` wird fuer sie uebersprungen), sondern sucht in der Welt der Suche weiter, die den uebernommenen Teilbaum gebaut hat. Die alte Welt wird nur behalten, wenn sie mit allem vereinbar ist, was seitdem sichtbar wurde: gleiche Multimenge und Wissensbloecke des Stapels, eigene Rueckgabe-Bloecke positionsgleich, gleicher Typ der obersten Platte, gleiche Plaetze und Multimenge verdeckter Chips, und nach Einsetzen der verdeckten Felder der Welt ein gleicher `state_to_json_exact` | in Ordnung (HERLEITUNG, ungemessen). **Wessen Informationsmenge:** die des SUCHENDEN, wie an der Drafting-Wurzel: die behaltene Welt wurde aus seiner damaligen Informationsmenge gezogen, und die Treffer-Pruefung verwirft sie, sobald eine Aufdeckung ihr widerspricht; eine Stichprobe aus der alten Menge, bedingt auf die seitdem gesehenen Beobachtungen, ist eine Stichprobe aus der neuen (Rueckweisungs-Argument; UNGEPRUEFT, ob das Gegnerverhalten, das vom Gegnerwissen abhaengt, diese Bedingung verzerrt). **Was sie wegnimmt, das der Spieler rechtmaessig hat:** nichts, und sie gibt kein Orakelwissen: die echten verdeckten Werte gehen nur in den Treffer-Vergleich ein (Ja/Nein), nie in den Suchzustand. **Was sich aendert:** die Welt wird nicht mehr je Zug, sondern je Treffer-Kette neu gezogen, Fehler einer unguenstigen Welt sind damit ueber mehrere Zuege korreliert. Kein Treffer = frische Suche wie im Bestand. `PREREG_tree_reuse.md` par.2a |
| `features.rs::state_to_features_direct` und `serialize.rs::dome_pool_mask` (Kuppelstapel-Maske vor dem Aufhoeren, K2/K3, 2026-11-30; vorher nur `batch_env.rs::hide_drawn_plate_identities`, BatchEnv/PPO, 2026-11-23/24) | Setzt im Ziehzustand VOR dem Aufhoeren (`GameState::stack_faces_hidden`: Tor `stack_stop_node` des Spielers am Zug an, `stack_draw_stopped` aus) die Masken-Bits verdeckt gezogener Platten auf 1 (`GameState::hidden_drawn_tile_ids`). Direktpfad, JSON-Pfad (`dome_pool_mask` im JSON) und Python-Zwilling (`neural_net.py::state_to_tensor_python`, liest dieselbe Maske) sehen dasselbe; `json_to_state` zieht die gezogenen Platten beim Pool-Neubau wieder ab | **absichtlich.** *Wessen Informationsmenge:* die des Ziehenden. Laut Regel (`docs/engine_manual.md:83-91`) kennt er beim Ziehen nur die Rueckseiten; ohne den Eingriff verriete die Maske per Differenz, WELCHE Designs gezogen wurden (Leck (c), `PREREG_entity_search_generations.md` par.2.2). *Was weggenommen wird:* nur diese Differenz. Platten aus dem EIGENEN Rueckgabeblock bleiben sichtbar (Herkunft `GameState::pending_stack_draw_known`, festgestellt in `game::execute_draw_stack_peek` VOR dem Ziehen; im Block 516-879 von `pending_stage.rs` ueber `EnvStage::from_state`); nach dem Aufhoeren stehen alle Vorderseiten offen. *Benannte Grenze (konservativ):* eine Platte aus einem FREMDEN Block, die der Spieler per Ausschluss kennen koennte, bleibt verdeckt. *Tor aus* (Heuristik, Anker, 406er-Netze, Referee): unveraendert der Bestand. Seit dem Umzug war der BatchEnv-Eingang bytegleich zum Engine-Eingang derselben Seite (Test `env_observation_mask_and_id_stream_parity_k2`); BatchEnv samt Test ist am 2026-11-30 entfernt |
| `features.rs::features_for_net_other_view` mit `pending_stage::clear_block_for_other_view` (2026-12-20, `PREREG_entity_input_sight_gaps.md` par.7b) | KEINE Mischung, eine KUERZUNG: im Gegner-Pass der Suche (Kopie mit gedrehtem `current_player`) wird der Zwischenstufen-Block (902 Werte, nur an Modell-Breiten mit Block) auf 0 gesetzt | in Ordnung: modelliert wird die Informationsmenge des GEGNERS, und weggenommen wird nur, was dem Entscheider gehoert (eigene Rueckgabe-Reihenfolge, eigene bekannte gezogene Platten, die schwebende eigene Wahl). Mit weggenommen wird Offenes, das der Gegner am Tisch saehe (gewaehlte Platte und Slot vor der Rotation, Mondsteine in der Hand): bewusst, denn der Gegner-Blick eines Netzes ohne Block sieht das auch nicht, und ein Vektor 'Gegner am Zug mit offener Stufe' kommt in keinem Trainings-Record vor |
| `state.rs::determinize_dome_pool` mit `redistribute_hidden_drawn_plates` (Wurzel mitten im Stapelzug, K2/K3, 2026-11-30) | Vor dem Aufhoeren werden die unbekannten gezogenen Platten ZUSAMMEN mit dem unbekannten Praefix neu verteilt: Vereinigung kanonisch nach `tile_id` sortiert, gemischt, jede verdeckte gezogene Position bekommt die erste Platte GLEICHEN Typs, der Rest wird das Praefix. Typ der obersten Platte danach wiederhergestellt. Gibt es zusaetzlich einen fremden Block, uebernimmt seit K8 der Zweig `redistribute_unknown_designs` (Zeile "fremde Rueckgabe-Bloecke" oben), der die verdeckten gezogenen Platten in dieselbe Menge nimmt | **REPARIERT** (Leck (b), `PREREG_entity_search_generations.md` par.2.2: vorher liess die Determinisierung `pending_stack_draw` unberuehrt, eine Wurzel mitten im Zug sah die echten Vorderseiten). *Wessen Informationsmenge:* die des Blickenden; nur der Ziehende selbst (`viewer` = Spieler am Zug) behaelt die Platten aus seinem eigenen Rueckgabeblock, jeder andere Blick (`None`, Gegner) verdeckt alle gezogenen. *Was weggenommen wird:* die Identitaet der verdeckt gezogenen Platten, sonst nichts: ihr Typ (oeffentliche Rueckseite) je Position, Blockgrenzen, Blockmengen und der Typ der obersten Platte bleiben. Die kanonische Sortierung macht das Ergebnis unabhaengig davon, welche typgleiche Platte gezogen war (Zwillingstest `twin_states_differing_in_hidden_drawn_plate_determinize_alike`). Eine aus einem fremden Block gezogene Platte wird mit dem Praefix gemischt statt mit ihrem Block; das ist nach der Regel vom 2026-11-30 richtig (der Ziehende kennt ihr Design nicht), nicht nur konservativ. *Benannte Grenze (ungeprueft, Herleitung):* BEHOBEN 2026-11-30: die Entnahme "erste Platte des Typs" verzerrte die Typfolge des Rest-Praefix (gemessen im Test `state.rs::k2_redistribution_has_no_type_order_bias`, n = 20.000 Seeds, Grundmenge EIN fester Zustand, Einheit Anteil Spezialplatte an Praefix-Position 0: 0,2662 ohne Korrektur gegen 0,5000 erwartet, hergeleitet 0,2667); der Rest wird jetzt ein zweites Mal gemischt, wie im K8-Zweig. Ohne verdeckte gezogene Platte (leerer Stapelzug, Tor aus, nach dem Aufhoeren) Byte fuer Byte und im RNG-Verbrauch der Bestand |
| `serialize.rs::state_to_view_json` (Anzeige-Sicht, K4, 2026-11-30; `py.rs::state_view_json`, `server.py::_rust_view_state`, alle Antworten ueber `ok()`) | Vor dem Aufhoeren stehen unbekannte gezogene Platten in `pending_stack_draw` nur als `{hidden, type}`, `valid_moves` hat keine `dome_stack_choose`-Eintraege | **absichtlich.** *Wessen Informationsmenge:* die des Spielers am Zug vor dem Bildschirm (Leck (d), Partie g07). *Was weggenommen wird:* nur die Vorderseiten der verdeckt gezogenen Platten und die daraus gebaute Wahlliste; eigene Blockplatten bleiben mit Vorderseite (`known: true`). `state_to_json` selbst bleibt VOLLSTAENDIG (Server-intern, Werkzeuge, Records). *Seit 2026-11-30 je Betrachter* (`state_to_view_json(.., viewer)`, `server.py::_view_seat`, Nutzer "verdeck mir noch das json im menschlichem sitz", `PREREG_entity_search_generations.md` par.10.7): im KI-Spiel ist der Betrachter der menschliche Sitz; gezogene Platten des anderen Sitzes nur als `{hidden, type}`, auch nach dessen Aufhoeren; `dome_pool_view` aus Sicht des Betrachters; `dome_pool_mask` zaehlt fuer ihn verdeckte gezogene Platten als ungesehen; unaufgedeckte Bonuschips nur `{hidden: true}`; `valid_moves` leer, solange der andere Sitz handelt. *Benannte Grenzen:* ein Mensch-gegen-Mensch-Spiel an einem Bildschirm zeigt die Sicht des Spielers am Zug, auch dem anderen; die KI-Antwort `/api/ai/move` traegt daneben `ai_action` (mit `move` aus `serialize.rs::action_to_dict`; fuer `ChooseDrawStackSlot` samt `chosen_id` und `return_order`, den Platten-IDs in Rueckgabefolge) und `debug` (KI-Debugger, bewusstes Werkzeug) unverdeckt |
| Alt-Records vor K2, Zustand vor dem Aufhoeren (`serialize.rs::dome_pool_mask` ~:48-66; JSON-Merkmalspfad `features.rs` ~:780, Abschnitt Kuppelstapel-Maske), K5 2026-11-30 | KEINE Mischung, sondern eine fehlende Verdeckung im Bestand: `dome_pool_mask` setzt die Bits verdeckt gezogener Platten nur ueber `GameState::hidden_drawn_tile_ids`, und die ist leer, solange `stack_faces_hidden()` falsch ist (`state.rs` ~:250-256: verlangt das Tor `stack_stop_node` des Spielers am Zug). Records von vor K2 sind ohne Tor geschrieben, ihre Maske verraet per Differenz die gezogenen Designs; der JSON-Merkmalspfad liest die Maske woertlich | **behandelt** durch korrigierte KOPIEN: `tools/correct_corpus_k1_k2.py` teilt Wahlstufen-Records in "vor dem Aufhoeren" (A) und "nach dem Aufhoeren" (B) und setzt in A die Masken-Bits der unbekannten gezogenen Platten (`build_state_before_stop`); Ausgabe mit Namenszusatz `-k12`, Originale unberuehrt. Am Merkmalsvektor geprueft, Korrektur im Speicher auf echten Quelldateien (`tools/probes/correct_corpus_k1_k2_check.py`, `evaluations/artifacts/correct_corpus_k1_k2_check.json`: n = 385 A- und 296 B-Records, Grundmenge Stapelzug-Records aus 6 Stichprobendateien (3 aus `window_v35_b09`, 3 Tessa-Self-Plays), Einheit Records, 0 Fehler; geschriebene `-k12`-Dateien selbst sind damit NICHT geprueft). *Wessen Informationsmenge:* die des Ziehenden. *Was weggenommen wird:* nur die Differenz, die er vor dem Aufhoeren nicht hat. *Rest-Risiko:* wer die UNKORRIGIERTEN Alt-Korpora liest, bekommt Leck (c) in den Wertkopf (`PREREG_entity_search_generations.md` par.10.4 F2) |
| `serialize.rs::json_to_state` (ab ~:1367) und die Bruecke `lib.rs::state_json_to_exact_json` (~:2186), K5 2026-11-30 | Rekonstruktion aus dem Record: Beutel und Turm aus Farbzaehlern gemischt (~:1425-1426), Kuppelstapel aus `dome_pool_mask` gemischt (~:1403-1413, gezogene Platten abgezogen, Typ der obersten Platte seit K9 ueber `state::condition_top_plate_type_in`), `dome_pool_known_blocks` LEER (~:1497), Chip-Vorrat aus allen nicht sichtbaren Designs gezogen (~:1428-1455; seit K12, 2026-12-01, ohne die ausgegebenen Chips `spent_bonus_chips`, vorher konnte ein ausgegebener Chip im Vorrat landen, Test `serialize.rs::k12_spent_chips_never_reenter_the_rolled_pool`), `pending_dome_choice`/`pending_moon_order`/`pending_return_order` = `None`, `extended_action_nodes` und K2-Tor `stack_stop_node` aus (~:1513-1526) | in Ordnung NUR fuer Abnehmer, die allein `players[]` lesen (Tiling-Projektion, Zeile oben) oder in der Phase ohne verdeckten Bestand arbeiten. *Was weggenommen wird, das der Spieler HAT:* die eigene Rueckgabe-Reihenfolge samt Blockgrenzen, die schwebenden Wahlen (`pending_*`), das K2-Tor. *Was stehen bleibt, das er NICHT hat:* die Vorderseiten in `pending_stack_draw` und die Identitaet unaufgedeckter Fabrik-Chips (`serialize_factory` schreibt `bonus_chip` auch bei `chip_revealed: false`, ~:241). Eine nachfolgende Suche determinisiert die Chips neu, die gezogenen Platten aber NICHT, weil das Tor aus ist (`state.rs::hidden_drawn_positions` ~:432). Der Doc-Kommentar der Bruecke ("kein Orakelwissen", `lib.rs` ~:2182) gilt damit nicht fuer Zustaende mitten im Stapelzug. **KEIN Weg fuer Lehrer-Relabeling an Stapel- oder Zwischenknoten**; Folge (`PREREG_entity_search_generations.md` par.10.4 F5): der DAgger-Lehrer laeuft ueber das Live-Wheel mit gesetztem Tor auf dem exakten Partiezustand. Den echten Wissensstand traegt nur der exact-Pfad (`state_to_json_exact`/`json_to_state_exact`) |
| **ZURUECKGEBAUT (2026-12-19)**: Lehrer-Modus samt Code und Tests entfernt, Eintrag bleibt als Beleg fuer alte Korpora. `self_play.rs::teacher_drafting_label` und `start_placement_step_with_teacher` (DAgger-Lehrer, Knopf `MOSAIC_LABEL_MODEL`, Default aus, 2026-11-30) | KEINE neue Mischstelle: der Lehrer sucht auf einem KLON des exakten Partiezustands (vor dem Zug) mit derselben Suchfunktion wie der Schueler (`net_drafting_policy_with_own_gap`, Startsetzung `search_start_placement_isolated`), also mit derselben Wurzel-Determinisierung (`determinize_root_for` bzw. `determinize_hidden_information_for(state, pi, ..)`); nur der Zufallsstrom ist ein eigener (`TEACHER_SEED_DISTINGUISHER`). Am Klon wird das Tor beider Sitze (`extended_action_nodes`, `stack_stop_node`) nach der Lehrer-Breite gesetzt; `run_net_self_play` lehnt Lehrer mit anderem Tor als der Schueler ab (`teacher_width_conflict`), dort ist das Setzen ein No-Op | in Ordnung. *Wessen Informationsmenge:* die des ZIEHENDEN (bzw. an der Startsetzung des Setzenden `pi`), wie bei jeder Suche, inklusive K8 (fremde Rueckgabebloecke typtreu neu) und K2 (vor dem Aufhoeren verdeckte gezogene Platten). *Was weggenommen wird, das er hat:* nichts; insbesondere laeuft der Lehrer NICHT ueber `json_to_state` (Zeile darueber), behaelt also eigene Rueckgabe-Reihenfolge, schwebende Wahlen und Tor. Abnahmen (mit dem Rueckbau geloescht): `stack_stop_tests.rs::dagger_teacher_label_before_stop_is_peek_or_stop_only` (U-Zwillinge, gleiches Lehrer-Ziel), `self_play.rs::dagger_teacher_tests` (Zugfolge mit und ohne Lehrer byte-gleich). `PREREG_entity_search_generations.md` par.6 |
| `py.rs::PyGame::resample_hidden` (2026-12-01, nur Analyse: `tools/arena_luck_correction.py`) | mischt Beutel und Bonuschip-Pool (wie `advance_one_chance`) und das UNBEKANNTE Praefix des Kuppelstapels, bedingt auf den Typ der obersten Platte (Verwerfungsstichprobe); Rueckgabebloecke bleiben | in Ordnung, kein Spielpfad. *Wessen Informationsmenge:* die des ZUFALLS, nicht eines Spielers: gemischt wird nur, was zum Zeitpunkt KEINER der beiden kennt (die Stichprobe zieht alternative Ausgaenge eines Zufallsereignisses fuer die Glueckskorrektur, AIVAT). *Was weggenommen wird, das ein Spieler hat:* nichts; der sichtbare Typ der obersten Platte, eigene und fremde Rueckgabebloecke, aufgedeckte Chips und Zusammensetzungen bleiben. Abnahme: `py.rs` Test `resample_hidden_keeps_multisets_and_top_type`. `PREREG_entity_search_generations.md` par.10.19 |
| `net_mcts.rs::stack_chance_step` (K6, `PREREG_entity_search_generations.md` par.4 Bauentwurf K6b, 2026-12-01; Spec-Feld `stack_chance`, fehlt = aus) | Zwei neue Determinisierungsstellen IM Suchbaum. (1) Zufallsknoten am Ziehen: beim Anlegen eines Ausgangs `determinize_dome_pool(.., Some(mover), ..)`, Ziehen, dann Typ der neuen obersten Platte ueber `state::condition_top_plate_type` auf den Ausgang gesetzt; Ausgaenge = Typ der neuen obersten Platte (Spezial/Wild/leer), Gewichte aus den Typzaehlungen ihres Segments. (2) Zufallsknoten am Aufhoeren: je Besuch eine frische `determinize_dome_pool(.., Some(mover), ..)` vor `StopDrawStack`, Ausgaenge = sortierte Vorderseiten der gezogenen Platten, hoechstens 8, danach Gleichwahl unter den vorhandenen | **absichtlich, neu eingetragen.** *Wessen Informationsmenge:* die des ZIEHENDEN (`mover` = Spieler am Zug am Zufallsknoten; im Baum des Gegners auch der Gegner, dann aus dessen Sicht). Er kennt beim Ziehen nur die Rueckseiten; der Bestand (Feld aus) liess im Teilbaum unter dem Aufhoeren genau EINE Vorderseite der Wurzelwelt stehen und reichte deren Wert per Backup nach oben (Vorschau-Orakel ueber den Backup, nicht ueber den Netzeingang). *Was weggenommen wird:* die Vorderseiten der verdeckt gezogenen Platten und die Designs/Reihenfolge im unbekannten Praefix und in fremden Bloecken (dieselbe Menge wie an der Wurzel). *Was bleibt:* Typen je Position (Rueckseiten), Typ der obersten Platte, eigene Bloecke samt Reihenfolge, K3-bekannte gezogene Platten. Abnahmen `net_mcts.rs::stack_chance_tests` (Zwillinge, Typanteile am Ziehen, Aufhoeren nur aus der Informationsmenge, Determinismus, Wurzelbesuche == Sims) |
| **ENTFERNT 2026-11-30 mit der PPO-Linie** (Code nicht mehr im Baum, Zeile bleibt als Historie): `features.rs::DRAW_STACK_STOP_ACTION_ID` (172, BatchEnv) gegen `DOME_STACK_STOP_ACTION_ID` (414, Engine), K2, 2026-11-30 | KEINE Buendelung, sondern ZWEI Namen fuer denselben Engine-Zug `Action::StopDrawStack`: die Umgebung zeigt ihn phasenueberladen unter 172 (Maske 414 breit, wie die Stapel-Slot-IDs), Suche, Records und `action_to_id` unter 414. Fuer Netze mit 414 Ausgaengen bekommt 414 ein virtuelles Logit (`net_mcts::policy_logit_for_id`, logsumexp der Wahl-IDs nach dem Aufhoeren) | in Ordnung. *Wessen Informationsmenge:* unveraendert die des Ziehenden; das virtuelle Logit liest nur Wahl-IDs, die von Zahl der gezogenen Platten und freien Slots abhaengen, nicht von Vorderseiten. *Was weggenommen wird:* nichts; P(aufhoeren) ist bei gleichen Logits genau die alte Summe ueber die Wahlen (Test `virtual_stop_logit_equals_old_choice_mass`) |
| **ENTFERNT 2026-11-30 mit der PPO-Linie** (Code nicht mehr im Baum, Zeile bleibt als Historie): `batch_env.rs::GameSlot::successors` (1-Ply-Vorausschau, nur BatchEnv/PPO, 2026-11-24) | EINE Kopie je Entscheidung wird ueber `net_mcts::determinize_hidden_information_for(state, Ziehender, rng)` determinisiert (unbekannter Kuppelstapel, fremde Rueckgabebloecke in sich, verdeckte Bonus-Chips), ihr Partie-RNG neu gesetzt; alle Kandidaten starten von dieser Kopie | in Ordnung: modelliert die Informationsmenge des ZIEHENDEN, dieselbe Funktion wie Tessas Suchwurzel; weggenommen wird nur, was er nicht hat (Reihenfolge im Verdeckten, verdeckte Chips, kuenftige Zufallszuege). Abnahme `successors_match_real_step_on_visible_information`: seine Sicht auf die Folgestellung ist fuer Zuege ohne Zufall gleich der nach dem echten Zug. Die Sicht des GEGNERS in der Folgestellung ist gesampelt (sein eigener Rueckgabeblock ist fuer den Ziehenden fremd). Im laufenden Stapelzug NICHT verwendet (damals mischte `determinize_dome_pool` `pending_stack_draw` nicht, `PREREG_ppo_entity_training.md` par.8a Punkt 1f; seit K2 tut es das vor dem Aufhoeren, der Ausschluss blieb unveraendert). `PREREG_ppo_entity_training.md` par.5, P3b |
| **ENTFERNT 2026-11-30 mit der PPO-Linie** (Code nicht mehr im Baum, Zeile bleibt als Historie): `batch_env.rs::GameSlot::clone_world` / `BatchEnv.clone_into` (Geschwister-Rollouts, nur BatchEnv, 2026-11-27) | Kopie der Partie, determinisiert mit derselben Funktion und demselben Seed-Schema wie `successors` (das jetzt `clone_world` aufruft, Verhalten unveraendert); gleicher `world_seed` = gleiche Welt und gleicher Zufallsstrom | in Ordnung, gleiche Informationsmenge wie `successors` (die des ZIEHENDEN), gleiche Ausschluesse (Stapelzug, Chip-Stufe, Startsetzung). *Benannte Grenze:* im Rollout spielt der Klon bis zum Partieende, beide Seiten auf der ausgewuerfelten Welt; der Gegner sieht dort seinen eigenen Rueckgabeblock in gesampelter Reihenfolge, und beide sehen eine gesampelte Zukunft statt der echten. Das ist die Natur einer Simulation, kein Leck: an die echte Partie geht nichts zurueck (`clone_world_leaves_original_untouched`), und die Sicht des Ziehenden auf den Klon ist gleich der auf das Original (`clone_world_keeps_actor_view`). `PREREG_coupled_sibling_rollouts.md` par.3 R0 |
| **ENTFERNT 2026-11-30 mit der PPO-Linie** (Code nicht mehr im Baum, Zeile bleibt als Historie): `BatchEnv.clone_from_env` + `clear_tessa_seats` (Rollouts zur Spielzeit, `tools/ppo/nosearch_match.py --rollouts-a`, 2026-11-28) | Klon der laufenden Partie aus Sicht des Ziehenden (wie oben), danach Tessa-Sitze geloescht, damit das eigene Netz beide Seiten bis zum Ende spielt | in Ordnung: der Spieler sieht nur, was `clone_world` aus seiner Sicht auswuerfelt; der Gegner im Rollout ist ein Modell (A's Netz), kein Wissen ueber den echten Gegner. Gleiche benannte Grenze wie oben (`PREREG_play_time_rollouts.md` par.3). |

**Was dieser Audit NICHT sieht** (und wofuer die anderen Kanaele stehen): wo Information
nie ENTSTEHT (fehlende Merkmale -- dafuer `PREREG_stack_top_feature.md`, Sicht-Achse) und
wo sie falsch BEWERTET wird (dafuer `PREREG_score_clamp_incentive.md`). Die zweite Achse
des Sicht-Audits -- was WEISS die Suche und was vergisst sie zwischen zwei Zuegen -- steht
in jener Prereg par.11.

**Offene Sichtluecke dieser Art (K5, 2026-11-30, Nutzer-Entscheid offen,
`PREREG_entity_search_generations.md` par.10.4 F3):** der 888er-Eingang
(`features::state_to_features_direct` bzw. JSON-Pfad) liest `pending_dome_choice`,
`pending_moon_order` und `pending_return_order` nicht (`pending_stage.rs` Modulkopf ~:11-12;
in `features.rs` kein Lesezugriff auf diese Felder, auch nicht auf `stack_draw_stopped`). An den
Zwischenknoten (Rotation, Rueckgabe-Kopf, Mondreihenfolge, Wahl nach dem Aufhoeren) ist er
damit blind fuer die schwebende erste Stufe. Der Zwischenstufen-Block (`pending_stage.rs`, 888 + 299 = 1187)
hat sie, die Records tragen sie nicht (`state_to_json` serialisiert die `pending_*`-Wahlen
nicht, Kommentar `serialize.rs::json_to_state` ~:1514-1518). Fuer Self-Play-Generationen
muesste ein Record-Feld VOR der Erzeugung kommen; aus Alt-Korpora ist es nicht nachholbar.
Kein Mischen, darum nicht in der Tabelle, aber dieselbe Messblindheit: beide Seiten sind
gleich blind.

**Der Wissensstand selbst** haengt seit 2026-09-10 im Zustand: `GameState::dome_pool_known_blocks`
(`state.rs`, `KnownPoolBlock { len, returner }`) beschreibt das untere Ende des Stapels
blockweise, aeltester Block zuerst; gepflegt an den vier Pool-Stellen in `game.rs`
(`:183`/`:571`/`:984` Ziehen von oben, `:280`-Schleife Rueckgabe), geprueft von
`state::dome_pool_knowledge_is_consistent`. Ueber die Referee-/Worker-Grenze geht er als
`dome_pool_known_blocks_exact` (`serialize.rs`, `state_to_json_exact`/`json_to_state_exact`,
tolerant gelesen); die gemeinsame Anzeige-Sicht `state_to_json` traegt ihn bewusst NICHT,
weil er seitenabhaengig ist.

**Zweite Klasse derselben Sorte: die ID-BUENDELUNG** (zwei Zeilen oben, seit 2026-09-12).
Sie mischt nichts, sie legt verschiedene Aktionen auf denselben Platz im Policy-Raum (406,
seit 2026-09-18 414)
-- mit demselben Messverhalten: beide Seiten lesen dieselbe Tabelle, jeder Fehler darin
kuerzt sich in Arena und Gating weg.

**Anlass (2026-09-12), und warum der Waechter dort jetzt steht:** `action_to_id` hatte
keinen Zweig fuer den Aktionstyp `"dome"` (Startsetzung der Kuppelplatte, Record
`type: dome, is_start: true`). Der Rueckfall `_ => 405` legte JEDEN unbekannten Typ auf die
ID des verdeckten Ziehens (`dome_stack_peek`) -- alle bis zu 108 Startkandidaten auf einer
einzigen, und zwar auf der einer fremden, echten Aktion. Unbemerkt seit Wochen, weil
`corpus_dataset.py` Start-Records ohne `start_by_search` mit Policy-Gewicht 0 fuehrt: das
Ziel war falsch, aber gewichtslos. Gefunden hat es kein Messlauf, sondern das Lesen des
Codes. Seitdem: jeder von der Engine erzeugte Typ hat einen EXPLIZITEN Zweig
(`features.rs::KNOWN_ACTION_TYPES`), der Rueckfall ist ein harter Fehler (Test-Build
`panic!`, Release `debug_assert!` plus einmalige Warnung und der Sentinel
`UNKNOWN_ACTION_ID = 2` aus der ungenutzten ID-Luecke, damit eine laufende Partie nicht
stirbt und die Kollision auf keine echte Aktion faellt), und zwei Tests halten die Menge
der Erzeuger gegen die Menge der Zweige: `features.rs::action_to_id_branches_cover_exactly_the_engine_action_types`
(Rust) und `tools/tests/test_action_id_mirror.py` (Python-Spiegel gegen Rust-Quelltext).

**Regel fuer neue Stellen:** wer einen `shuffle`, eine Kuerzung auf verdeckten Bestand oder
eine neue ID-Buendelung einbaut, traegt sie hier ein, mit der Antwort auf die beiden Fragen
oben. Ein `shuffle`, der nicht sagen kann, wessen Unwissen er modelliert, ist ein Bug in
Wartestellung -- und eine Buendelung, die nicht sagen kann, welche Entscheidungen sie
absichtlich zusammenlegt, genauso.

## Aktionsraum (aus der README uebernommen und gegen den Code geprueft, 2026-12-20)

Die README fuehrte bis 2026-12-20 eine Tabelle mit 414 Aktionen. **Das war der
Stand vor den additiven Anbauten**; heute gilt `NUM_ACTIONS_BASE = 451`
(`config.py:118`), mit dem Knopf `MOSAIC_CHIP_POLICY=1` 467 (`config.py:119-120`).
Quelle der ID-Bildung ist `engine/src/features.rs::action_to_id` (:2538-2601);
die Ausgabebereiche und ihre Kollisionsfreiheit prueft der Test
`action_to_id_ranges_stay_within_num_actions_and_dont_collide` (:3479).

| Typ (`type`) | IDs | Bedeutung | Fundstelle |
| --- | --- | --- | --- |
| `pass` | 0 | kein legaler Zug | features.rs:2542 |
| `end_tiling` | 1 | Tiling-Phase beenden | :2543 |
| (reserviert) | 2 | `UNKNOWN_ACTION_ID`, nie eine echte Aktion | :2374 |
| `stone` | 10 bis 243 (Formel `10 + Farbe*48 + (Reihe+1)*6 + Fabrikindex`, Deckel 273) | Steine nehmen: Fabrik, Farbe, Zielreihe (Reihe -1 = Strafleiste) | :2544-2549 |
| `tiling` | 274 bis 327 (`274 + Musterreihe*9 + Slotzeile*3 + Slotspalte`) | Platte in der Tiling-Phase setzen | :2550 |
| `dome` / `choose_dome_slot` | 328 bis 354 (`328 + Auslage*9 + Slotzeile*3 + Slotspalte`) | Kuppelplatte aus der Auslage in einen Slot (auch die Startsetzung; die vier Rotationen fallen zusammen) | :2567-2569 |
| `choose_draw_stack_slot` | 355 bis 390 (`355 + gezogene Platte*9 + Slotzeile*3 + Slotspalte`) | gezogene Stapelplatte in einen Slot | :2570-2573 |
| `choose_dome_rotation` | 391 bis 394 | Rotation, gemeinsam fuer beide Pfade | :2574 |
| `use_chips` | 395 bis 400 (`395 + Musterreihe`) | Reihe mit Bonuschips vollenden | :2575 |
| `bonus_chip` | 401 bis 404 (`401 + Fabrikindex`) | aufgedeckten Chip nehmen | :2576 |
| `dome_stack_peek` | 405 | 1 Punkt zahlen, verdeckte Platte ziehen (parameterlos) | :2578 |
| `choose_moon_top` | 406 bis 410 (eine je Farbe) | Reihenfolge der Mondstapel (Weg A, 2026-09-18) | :2588 |
| `choose_return_first` | 411 bis 413 (nach Zieh-Position) | Reihenfolge der zurueckgelegten Platten (R3, 2026-09-18) | :2592-2595 |
| `dome_stack_stop` | 414 | "aufhoeren zu ziehen" (K2, 2026-11-30) | :2419, :2580 |
| Zell-IDs des Tilings | 415 bis 450 (`415 + Zeile6*6 + Spalte6`) | zweite Abbildung derselben Tiling-Aktion, Zelle im 6x6-Raster (S1, 2026-12-03/07) | :2424-2450 |
| Chip-Arten (nur mit `MOSAIC_CHIP_POLICY=1`) | 451 bis 465, 466 = Abschluss der Chip-Auswahl | S3 des Netz-Tilings | :2455-2462, `config.py:114-120` |

Die Erweiterung ist ADDITIV (neue IDs hinten angehaengt), damit Alt-Modelle mit
schmalerem Ausgang spielbar bleiben; die Suche gibt ihnen fuer fehlende IDs ein
virtuelles Logit (`net_mcts::policy_logit_for_id`, features.rs:2415-2418).
Die zwei Abbildungen der Tiling-Platzierung (274..327 und 415..450) stehen
nebeneinander, weil die alte ID den `space_index` nicht kennt und in den Masken
aller Bestandskorpora steckt (features.rs:2430-2438).

## Cache-Format (aus der README uebernommen und gegen den Code geprueft, 2026-12-20)

Der Trainings-Cache ist eine HDF5-Datei je Fenster (Monolith), zusammengesetzt
aus Bloecken je Selfplay-Datei (`tools/build_cache_incremental.py`,
`engine/py/corpus_cache_io.py::write_window_cache`, :376-396). Er traegt
Kern-Felder (`states`, `policies`, `masks`, `values_wdl`, `wdl_outcome`,
`root_q` u. a., `_CORE_FIELDS` :356-361), optionale Feldgruppen je Knopf
(`_OPTIONAL_GROUPS` :366) und `planes` als eigenes Dataset.

- **Bitpacken (geprueft):** `masks` ist strikt binaer und wird mit
  `np.packbits` auf 1 Bit je Aktion gepackt (`corpus_dataset.py:185-210`; die
  Datei nennt dort 406 Bit = 51 Byte als Rechenbeispiel aus der 406er-Zeit,
  bei 451 Aktionen ergibt dieselbe Rechnung 57 Byte, **hergeleitet, nicht am
  Cache gemessen**). `planes` ist ZWEITEILIG: die ersten 77 Kanaele (2772 Bit)
  werden zu 347 Byte gepackt, die zwei wertetragenden Spezialfeld-Kanaele
  (Werte 1..6 bzw. 0..3) haengen roh dahinter (72 Byte): **419 Byte je Zustand**
  (`neural_net.py:884`, `:900`, `:1744-1747`). Ein Voll-Pack haette die zwei
  Kanaele still auf 0/1 gedrueckt; `_pack_planes` bricht deshalb ab, wenn ein
  Wert > 1 in den ersten 77 Kanaelen steht (corpus_dataset.py:228-243).
- **Kompression: gzip Stufe 1, NICHT mehr lzf.** Die README nannte lzf. Seit
  2026-11-21 gilt `CACHE_COMPRESSION = {"compression": "gzip",
  "compression_opts": 1}` (`corpus_dataset.py:282-288`), weil das Schliessen
  einer lzf-Datei unter h5py 3.16 / HDF5 2.0 auf Windows abstuerzt
  (`docs/pitfalls.md`). Der Filter aendert nur die Ablage, nicht den Inhalt.
- **Selbstauskunft:** die Datei traegt ihren Fenster-Schluessel als
  Datei-Attribut (`mosaic_cache_key`, `mosaic_cache_key_full`,
  `corpus_dataset.py:290-292`), damit `--cache-file` nie still den falschen
  Korpus trainiert.
- **Groesse: Altstand, nicht neu gemessen.** Die README nannte "2.025.784
  Zustaende in 577 MB, rund 0,28 KB je Zustand" (Monolith v35-b01, lzf). Die
  Zustandszahl steht belegt in `evaluations/PREREG_v35_window.md` (:243) und
  `docs/measured_runtimes.md` (:611); die 577 MB habe ich NICHT wiedergefunden
  und seit dem Wechsel auf gzip nicht neu gemessen. Der heutige Bedarf je
  Zustand (888+ Merkmale, 451 Aktionen, Zusatzfelder je Knopf) ist ungemessen.
- **Schluessel-Fallen** (Cache-Bau, bleiben gueltig): Knoepfe wie
  `MOSAIC_IGNORE_POLICY_TARGET_VALID` und die Merkmalsbreite `INPUT_SIZE` sind
  Teil des Block-Schluessels (`engine/py/file_cache_key.py`), die Bau-Umgebung
  muss der Trainings-Umgebung gleichen; waehrend ein Waechter laeuft, darf
  nichts geaendert werden, was seine Worker importieren (`config.py`,
  `neural_net.py`); der Merge lehnt Bloecke abweichender Form ab, bevor er
  schreibt. Diese Fallen stammen aus der alten README und sind
  hier NICHT neu am Code nachgestellt (Schluessel-Beteiligung von
  `INPUT_SIZE` und Knoepfen: `file_cache_key.py` geprueft, Rest ungeprueft).

## Konstanten mit Fallstrick

- `bonus_points` in `dome.rs` ist ein **Diskriminator** (Special = 3,
  Wild = 0), KEIN Punktwert -- der echte Spezialfeld-Wert ist die Rasterreihe
  1 bis 6.
- `special_empty` zaehlt nur Spezialfelder auf **bereits gelegten** Platten.
- Die Handbuch-Nummerierung der Wertungsplatten ist um eins gegen die
  Code-Indizes verschoben: Handbuch 7 = Code 6 = Spezialfelder.
- `is_col_complete` / `completed_cols` (board.rs:212/220, geprueft 2026-08-28)
  heissen wie die Spaltenbau-Wahrheit, SIND sie aber nicht -- die lebt laut
  Audit-Befund 19 in `scoring.rs:709-712`. Toter Zweitpfad, Abraeumen steht
  auf der Merkliste (STATUS, Abschnitt 1e).
- `scoring_progress` (scoring.rs:160, geprueft 2026-08-28) ist der
  Elo-Anker-Term und haengt NUR an der Heuristik; das Netz hat ihn nie
  bekommen. Nicht anfassen. Die parametrisierte Schwester daneben ist
  ABSICHTLICH eine eigene Funktion (Kommentar scoring.rs:186-194).

## Env-Knoepfe: Fallstricke beim Lesen (aus STATUS herausgeloest 2026-08-30)

- **SECHS Dialekte fuer "ist dieser Bool-Knopf an?"** (shaping.rs:999,
  state.rs:209, tiling_solver.rs:374/386, net_mcts.rs:230): `X=true` schaltet
  je nach Knopf AN oder AUS. Schadensbild: ein A/B-Arm laeuft still als
  Kontrollarm. Geplanter Fix: ein `read_bool_env` neben `read_f64_env`,
  ~18 Stellen.
- **Drei stille Env-Verschlucker** -- `MOSAIC_INTERLEAVE_BATCH_MAX` ausser
  Range (net_batcher.rs:249), `MOSAIC_R5_NODE_BUDGET=0` oder Tippfehler
  (round5.rs:199), `MOSAIC_PLATTENKOPF_GAMES`-Parse (scoring.rs:1508): alle
  fallen wortlos auf den Default. Schadensbild: die Messung glaubt Knopf X und
  faehrt Default. Verwandt mit der Falle "Ein fehlendes Flag meldet sich nicht"
  in `pitfalls.md`, aber anderer Mechanismus (Parse-Fehler statt fehlendem
  Flag).
- **Der Value-Spread-Pfad verkleinert bei eval-Fehlern still den Pool** und
  liefert bei Serialisierungsfehler `"{}"` (self_play.rs:4607/4666).
- **Zwei verschiedene `w`, zwei verschiedene Messungen** (Klarstellung
  2026-08-27): das ROUTING-Gewicht der Huelle auf den Ownership-Marginalen im
  Tiling-Loeser (Verbraucherseite) ist NICHT das Trainings-Loss-Gewicht
  `OWNERSHIP_WEIGHT` / `--ownership-weight`.
- **Das endgame-Ziel ist `root_q` in der R5-Drafting-Zone**
  (corpus_dataset.py:1000-1012), und `root_q` schreibt nur der
  `NetSelfPlayAgent` (self_play.rs:1324). Ein Heuristik-Korpus traegt es
  strukturell nicht, die Maske ist dort komplett 0 -- **kein Bug**. Einmal als
  solcher fehlgedeutet (Endgame-Loss 0,0000 in v22-b01/b02).

## Merkposten ohne Arm (aus geschlossenen Preregs, 2026-09-05)

Hierher wandert, was als Prereg keinen Verbraucher mehr hat, aber nicht
vergessen werden soll. Wer einen Punkt aufnimmt, registriert ihn neu.

- **Sichtgleichheit Spieler/Netz** (`PREREG_stack_top_feature.md`, OFFEN --
  Nutzer 2026-09-05: Sichtgleichheit ist das Ziel, nicht Staerke; der Eintrag
  hier ist nur der Zeiger):
  die offen liegende Rueckseite der obersten Kuppelstapel-Platte sieht der
  Spieler am Tisch, das Netz nicht (par.3 dort). Stufe 0 waere ein
  Sicht-Inventar in beide Richtungen (par.5), Stufe 1 ein ADDITIVER
  Input-Zuschnitt (par.6: neue Kanaele ans Ende, Alt-ONNX bleiben spielbar,
  Input-Shape kommt vom Modell). Kein Staerkeziel; Anlass war eine
  Nutzer-Frage nach der GUI-Aenderung am Stapel-Dialog (Commit 94b9090).
- **Additiver Input-Mechanismus als Baustein** (dieselbe Prereg par.6, von
  `PREREG_uvfa_plate_regime.md` als Abhaengigkeit genannt): jede
  Regime- oder Sicht-Konditionierung des Netzes braucht ihn zuerst.

