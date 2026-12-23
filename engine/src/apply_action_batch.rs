//! Eine Drafting-Aktion auf einen gespeicherten EXAKTEN Zustand anwenden und den Folgezustand
//! wieder exakt ausgeben (`PREREG_excursion_move_choice.md` par.4 Nr. 1, zugleich der
//! P-Stufen-Generator von `PREREG_foreign_position_baseline.md` par.5 Nr. 2).
//!
//! Rein additiv: kein Bestandspfad ruft dieses Modul auf.
//!
//! - **Zustand:** `serialize::json_to_state_exact` rein, `serialize::state_to_json_exact` raus,
//!   dieselbe Bauform wie `root_report_one` in `lib.rs`. Verdeckte Ordnungen kommen aus den
//!   exakten Feldern; es wird nichts neu gemischt.
//! - **Aktion:** als Dict, wie es `serialize::action_to_dict` schreibt (also wie in
//!   `valid_actions` und `played_action` der Records). Gesucht wird sie in
//!   `game::drafting_actions(state)` per Dict-Gleichheit; eine Aktion, die dort nicht vorkommt,
//!   ist ein Fehler, kein stiller Ersatz.
//! - **Anwenden:** `self_play::apply_chosen_action`, derselbe Pfad wie die Abweichung in der
//!   Erzeugung (`self_play/deviate.rs`, `deviation_best_action`). Er liest
//!   `MOSAIC_STACK_DRAW_RESEARCH` (`self_play/stack_draw.rs`); wer Folgezustaende wie die
//!   g4-Erzeugung will, setzt die Variable wie deren Rezept.
//! - **Was NICHT passiert:** kein automatisches Weiterspielen. Endet mit der Aktion das Drafting,
//!   steht der Folgezustand in der Tiling-Phase; der Aufrufer entscheidet, ob er ihn nutzt
//!   (`phase` steht im Ergebnis).

use serde_json::{json, Value};

use crate::game::Game;
use crate::serialize::{action_to_dict, json_to_state_exact, state_to_json_exact};

/// Wendet `action` (Dict wie `action_to_dict`) auf den exakten Zustand `state` an. Ergebnis:
/// `{"state": <exakter Folgezustand>, "phase": ..., "round": ..., "current_player": ...}`.
pub fn apply_action_exact(state: &Value, action: &Value) -> Result<Value, String> {
    let st = json_to_state_exact(state)?;
    if st.phase != crate::state::Phase::Drafting || st.players.iter().any(|p| p.start_tile_pending) {
        return Err("kein Drafting-Entscheid (Phase oder Startsetzung offen)".to_string());
    }
    let actions = crate::game::drafting_actions(&st);
    let chosen = actions
        .iter()
        .find(|a| action_to_dict(a) == *action)
        .cloned()
        .ok_or_else(|| format!("Aktion nicht unter den {} legalen: {action}", actions.len()))?;
    let mut game = Game { state: st };
    crate::self_play::apply_chosen_action(&mut game, chosen)?;
    let s = &game.state;
    Ok(json!({
        "state": state_to_json_exact(s, false),
        "phase": format!("{:?}", s.phase),
        "round": s.round_number,
        "current_player": s.current_player,
    }))
}

/// String-Hulle fuer den Python-Einstieg: je Paar ein JSON-String oder `{"error": ...}`.
pub fn apply_action_exact_str(state_json: &str, action_json: &str) -> String {
    let parsed = serde_json::from_str::<Value>(state_json)
        .map_err(|e| format!("state_json: JSON-Parse-Fehler: {e}"))
        .and_then(|s| {
            serde_json::from_str::<Value>(action_json)
                .map_err(|e| format!("action_json: JSON-Parse-Fehler: {e}"))
                .map(|a| (s, a))
        });
    match parsed.and_then(|(s, a)| apply_action_exact(&s, &a)) {
        Ok(v) => v.to_string(),
        Err(e) => json!({ "error": e }).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn drafting_game(seed: u64) -> Game {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(["P1".into(), "P2".into()], 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game
    }

    /// Derselbe Folgezustand wie `apply_chosen_action` direkt auf dem Spielzustand, fuer jede
    /// legale Aktion der Startstellung.
    #[test]
    fn apply_action_exact_matches_direct_application() {
        let game = drafting_game(7);
        let state_json = state_to_json_exact(&game.state, false);
        let actions = crate::game::drafting_actions(&game.state);
        assert!(actions.len() > 1, "Teststellung braucht eine echte Wahl");
        for a in &actions {
            let mut direct = Game { state: game.state.clone() };
            crate::self_play::apply_chosen_action(&mut direct, a.clone()).expect("legal");
            let out = apply_action_exact(&state_json, &action_to_dict(a)).expect("legal");
            assert_eq!(out["state"], state_to_json_exact(&direct.state, false), "Aktion {a:?}");
        }
    }

    /// Eine Aktion, die nicht legal ist, wird abgelehnt statt ersetzt.
    #[test]
    fn apply_action_exact_rejects_unknown_action() {
        let game = drafting_game(7);
        let state_json = state_to_json_exact(&game.state, false);
        let err = apply_action_exact(&state_json, &json!({"type": "no_such_action"})).unwrap_err();
        assert!(err.contains("nicht unter den"), "{err}");
    }

    /// Der Eingangszustand bleibt unberuehrt: zweimal dieselbe Anwendung, zweimal dasselbe
    /// Ergebnis (kein versteckter Zufall).
    #[test]
    fn apply_action_exact_is_deterministic() {
        let game = drafting_game(11);
        let state_json = state_to_json_exact(&game.state, false);
        let a = action_to_dict(&crate::game::drafting_actions(&game.state)[0]);
        assert_eq!(apply_action_exact(&state_json, &a), apply_action_exact(&state_json, &a));
    }

    /// Kaputtes JSON gibt `{"error": ...}`, keine Panik.
    #[test]
    fn apply_action_exact_str_reports_parse_errors() {
        let out: Value = serde_json::from_str(&apply_action_exact_str("{", "{}")).unwrap();
        assert!(out["error"].as_str().unwrap().contains("state_json"));
    }
}
