# Code-Review 2026-12-28: Gesamtbild

Sieben Lese-Durchgaenge (Sonnet, mittlerer Aufwand) ueber Regeln, Suche, Netz-Eingaenge, Training, Messwerkzeuge, Server und Oberflaeche, dazu
der Suchkern. Schwerpunkt: Aenderungen seit 2026-10-02. Nur gelesen, nichts gebaut oder ausgefuehrt. "Bestaetigt" heisst: der Koordinator hat die
genannte Stelle selbst gelesen; ein nachgestellter Lauf ist es nicht.

| Nr. | Schwere | Stelle | Fund | Pruefung | Wann |
| --- | --- | --- | --- | --- | --- |
| 1 | hoch | `static/index.html:139`, `static/js/app.js` `confirmScoringTiles`, Ladeblock | "Ueberspringen" bei den Wertungsplatten (oder Neuladen in dieser Phase) stoesst die Startplatte der KI nicht an; ist sie zuerst dran, steht die Partie | bestaetigt | vor dem Release |
| 2 | mittel | `engine/src/self_play/deviate.rs:384` | Weg C und Ausflug bewerten Kandidaten auf dem ECHTEN Zustand; leert ein Kandidat eine Fabrik, sieht das Netz das verdeckte Bonusplaettchen | bestaetigt | vor der g5-Erzeugung |
| 3 | mittel | `champion_gui_spec.py` `arena_sims`, `arena_start_sims` | `round_sims_factor` und `round_net_sims` werden in GUI, Lehrer und `claude_play` nicht eingerechnet; heute wirkungslos | bestaetigt | mit dem Bau von `round_sims_factor` |
| 4 | mittel | `engine/src/round5.rs` `newly_revealed` | Raeumt Aktion C zwei Manufakturen zugleich leer, rechnet der Runde-5-Loeser mit den wahren Plaettchen statt mit allen Moeglichkeiten. Betrifft Heuristik und Anker; Champion und Tessa spielen mit `r5_net_solver` 0 | bestaetigt, Haeufigkeit nicht gemessen | Nutzer-Entscheid: kann den Anker aendern |
| 5 | mittel | `engine/src/serialize.rs` `player_from_json`, `state_json_to_exact_json` | Aus "eine Kuppelplatte gelegt" wird 0; die Suche plant im Baum eine Platte zu viel. Sonden `foreign_position_baseline.py`, `value_tower_move_divergence.py` | Bruecke bestaetigt, Betroffenheit der Sonden laut Bericht | vor dem naechsten Einsatz der Sonden |
| 6 | mittel | `static/js/app.js` `openStackPicker` | Nach Neuladen mitten im Stapelzug zieht das Wiederoeffnen sofort eine weitere Platte | bestaetigt | vor dem Release |
| 7 | niedrig | `static/js/app.js`, Ladeblock | Lehrer-Stufe und Wertungsanzeige fehlen nach dem Neuladen | bestaetigt | vor dem Release |
| 8 | niedrig | `server.py` `_json_body`, `/api/new_game` | Ein fremder "einfacher" POST ohne JSON startet eine neue Partie; CORS verhindert nur das Lesen der Antwort | Code bestaetigt, im Browser nicht versucht | vor dem Release |
| 9 | niedrig | `tools/plate_points_from_arena.py` `model_report` | `--block` wird im Modell-Modus ignoriert: SE der Werte je Wertungsplatte und je Feld ueber Paare statt Bloecke. Die Margin in `pool_arena_cells.py` ist richtig (Bloecke) | bestaetigt, Groesse nicht gemessen | vor der Auswertung von t143 |
| 10 | niedrig | `tools/probes/round_block_probe.py` `--epochs`, `tools/chains/entity_block_stages.ps1` | Rundenbloecke laufen immer 4 Epochen, auch bei Rezept 8 / T_max 8 (g4-b02, b04, b05); b04 gegen b05 bleibt gleich behandelt | bestaetigt | vor dem g5-Training festlegen |
| 11 | niedrig | `tools/arena.py`, `tools/paired_arena_env_ab.py` | Abgebrochene Partien (`completed` false) zaehlen mit; die g4-Arenen nutzen `paired_gating.py`, das abbricht | Fehlen der Pruefung bestaetigt | bei Gelegenheit |
| 12 | niedrig | `engine/src/py.rs` `apply_dome_stack_choose` | Eine abgelehnte Stapelwahl beendet trotzdem das Ziehen; nur direkte API-Aufrufe | bestaetigt | mit dem naechsten Engine-Bau |
| 13 | niedrig | `engine/src/net_mcts/root_report.rs` `compute_root_value_debug` | Debug-Ansicht zeigt den Wurzelwert aus EINEM Netz-Pass, die Suche mittelt zwei | Stelle gelesen | bei Gelegenheit |

Netz-Eingaenge und Inferenz: kein Fund. Suchkern (Perspektive, Zufallsknoten, Halbierung): kein Fund ausser Nr. 13. Der noch ungebaute Umbau
`round_sims_factor` ist beim Lesen ohne Fehler geblieben (Ausnahme Nr. 3).

**Nicht gelesen:** JSON-Pfad des Encoders in `features.rs`, `round_transition_deep.rs`, `chip_stage.rs`, `chip_policy.rs`, `entity_row_info.rs`, `stage3.rs`,
`search_common`, `tools/frozen_champion_worker.py`, `tools/build_cache_parallel.py`, mehrere Merkmals- und Verlustmodule in `engine/py`, die meisten
Sonden. `train.py`, `lib.rs`, `py.rs` und `static/js/app.js` nur in Teilen. `envelope.rs` ausgelassen, weil es zurueckgebaut wird.

## Behebung (Nutzer 2026-12-28: "Ja, beheben")

- **Behoben und geprueft:** Nr. 1, 6, 7 (im Browser an einem eigenen Testserver nachgestellt: Ueberspringen, Neuladen vor der Wahl,
  Neuladen im Stapelzug vor und nach dem Aufhoeren), Nr. 8 (`tools/tests/test_server_edge_cases.py`), Nr. 9 (`se_block`,
  `cluster_se` in `tools/block_stats.py`), Nr. 11. Dazu die Beschriftung "Standard: H/V/D": stehen bleiben die drei ausgelosten Platten.
- **Gebaut und geprueft (`d9e80110`, Rust-Tests 598 gruen):** Nr. 2, 3, 5, 12, 13. Zu Nr. 5: Platten und Marken zaehlen immer gemeinsam hoch, die Zahl
  ist also exakt aus `tokens_used` ablesbar.
- **Nr. 10, Festlegung:** die Rundenbloecke bleiben bei 4 Epochen, jetzt ausdruecklich als `BlockEpochs` in
  `tools/chains/entity_block_stages.ps1` (auch g4-b20 lief so).
- **Nr. 4, gebaut und geprueft (`d9e80110`); Drift gegen `hv1_wega` seitdem ROT, eine von zehn Partien, allein durch diese Korrektur
  (`PREREG_entity_early_round_depth.md` par.6), neu eingefroren 2026-12-28 als `hv1_engine2` (Nutzer: "Ja, neu einfrieren"):** der Elo-Anker spielt mit seinem eigenen eingefrorenen Wheel, die
  Korrektur aendert ihn nicht; die lebende Heuristik weicht ohnehin seit Weg A (2026-12-19) von ihm ab. Betroffen sind Stufe 1 der Oberflaeche
  und die Drift-Referenz `hv1_wega`. Schlaegt deren Pruefung nach dem Bau an, muessen die Abweichungen in Runde 5 beginnen; dann wird die
  Referenz mit Nutzer-Wort neu eingefroren.
- **Nr. 9, Wirkung an t142:** ueber 40 Bloecke bleiben die Aussagen (Eckplatten z +2,7, Vertikale +2,9, Aeussere +2,6; Margin +0,2).
