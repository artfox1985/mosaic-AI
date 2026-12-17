//! Aktions-Wörterbuch im agent_env-Schema und direkte Aktions-IDs (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// `factory_index` einer Stein-Aktion (Port der Logik aus
/// `agents/agent_env.py::_drafting_actions`): 0–3 = kleine Fabriken,
/// 4 = große Fabrik (Sun), 5 = globaler Mond (Aktion C, `factory_id=None`).
pub(super) fn factory_index(state: &GameState, t: &TakeAction) -> i64 {
    match t.source {
        TakeSource::LargeFactorySun => 4,
        TakeSource::SmallFactoryMoon | TakeSource::LargeFactoryMoon => match t.factory_id {
            Some(fid) => factory_pos(state, fid),
            None => 5,
        },
        TakeSource::SmallFactorySun => match t.factory_id {
            Some(fid) => factory_pos(state, fid),
            None => 0,
        },
    }
}

fn factory_pos(state: &GameState, fid: usize) -> i64 {
    state
        .factories
        .iter()
        .position(|f| f.factory_id == fid)
        .map(|i| i as i64)
        .unwrap_or(0)
}

/// Mappt eine Engine-`Action` auf das agent_env-Dict (Schlüssel, die
/// `action_to_id` liest).
pub(crate) fn action_to_env_dict(state: &GameState, a: &Action) -> Value {
    match a {
        Action::Stone(m) => json!({
            "type": "stone",
            "factory_index": factory_index(state, &m.take),
            "color": m.take.color.value(),
            "row": m.place.row_index,
            // Nur Debug-/Introspektions-Info – action_to_id liest dieses Feld
            // NICHT (Moon-Order-Varianten teilen sich bewusst dieselbe ID; die
            // Suche kombiniert ihre Priors separat, siehe net_mcts.rs).
            "moon_order": m.take.moon_order.iter().map(|c| c.value()).collect::<Vec<_>>(),
        }),
        Action::ChooseDomeSlot(m) => {
            let d_idx = state
                .dome_display
                .iter()
                .position(|t| t.tile_id == m.dome_tile_id)
                .unwrap_or(0);
            json!({
                "type": "choose_dome_slot",
                "display_index": d_idx,
                "slot_row": m.slot_row,
                "slot_col": m.slot_col,
            })
        }
        Action::DrawStackPeek => json!({ "type": "dome_stack_peek" }),
        // K2: "aufhoeren zu ziehen", parameterlos (ID 414).
        Action::StopDrawStack => json!({ "type": "dome_stack_stop" }),
        Action::ChooseDrawStackSlot(m) => {
            // Position von `chosen_id` in der deduplizierten Pending-Liste --
            // exakt dieselbe Dedup-Reihenfolge wie `generate_draw_stack_moves`
            // (game.rs), damit `pending_index` konsistent zur Kandidaten-
            // generierung ist. `chosen_id` selbst fliesst NICHT in die ID ein
            // (wie bisher) -- `pending_index` ist nur eine grobe, beschraenkte
            // Ersatzdimension dafuer (siehe action_to_id/choose_draw_stack_slot).
            let mut ids: Vec<usize> =
                state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
            ids.sort_unstable();
            ids.dedup();
            let pending_index = ids.iter().position(|&id| id == m.chosen_id).unwrap_or(0);
            json!({
                "type": "choose_draw_stack_slot",
                "slot_row": m.slot_row,
                "slot_col": m.slot_col,
                "pending_index": pending_index,
            })
        }
        Action::ChooseDomeRotation(rot) => json!({ "type": "choose_dome_rotation", "rotation": rot }),
        // Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 3): die Farbe ist
        // der einzige Parameter -- welche Stufe des Knotens gerade laeuft,
        // steht NICHT im Dict (dieselbe ID-Familie fuer alle Stufen, wie bei
        // `choose_dome_rotation` fuer beide Kuppelpfade).
        Action::ChooseMoonTop(c) => json!({ "type": "choose_moon_top", "color": c.value() }),
        // R3 (`PREREG_dome_return_order.md` par.12.1): Position in der
        // ZIEHREIHENFOLGE der zurueckzulegenden Platten.
        Action::ChooseReturnFirst(pos) => {
            json!({ "type": "choose_return_first", "draw_index": pos })
        }
        Action::BonusChip(m) => json!({
            "type": "bonus_chip",
            "factory_index": factory_pos(state, m.factory_id),
        }),
        Action::Pass => json!({ "type": "pass" }),
    }
}

/// Direkter `Action → ID`-Match ohne JSON-Umweg (Performance, externer
/// Hinweis Abschnitt D, 2026-07-20) -- identische Logik zu
/// `features::action_to_id(&action_to_env_dict(state, a))`, nur ohne den
/// serde_json-Objektbau + String-Matching im heißesten Suchpfad
/// (`net_mcts::build_untried_actions`, pro legaler Aktion pro Knoten
/// aufgerufen). NUR für Drafting-Phase-Aktionen (alle `Action`-Varianten
/// decken das ab) -- Tiling-Phase-IDs (`end_tiling`/`tiling`/`use_chips` in
/// `action_to_id`) werden hier nicht gebraucht, `build_untried_actions`
/// läuft nur auf Drafting-Knoten. Parität mit dem JSON-Pfad wird per Test
/// abgesichert (`action_to_id_direct_matches_json_path_across_random_games`).
pub(crate) fn action_to_id_direct(state: &GameState, a: &Action) -> usize {
    match a {
        Action::Pass => 0,
        Action::Stone(m) => {
            let c_id: i64 = match m.take.color {
                TileColor::Blau => 0,
                TileColor::Gelb => 1,
                TileColor::Rot => 2,
                TileColor::Schwarz => 3,
                TileColor::Tuerkis => 4,
                TileColor::Wild => -1,
            }
            .max(0);
            let r_id = m.place.row_index as i64 + 1;
            let f_idx = factory_index(state, &m.take);
            (10 + c_id * 48 + r_id * 6 + f_idx).clamp(0, 273) as usize
        }
        Action::ChooseDomeSlot(m) => {
            let d_idx =
                state.dome_display.iter().position(|t| t.tile_id == m.dome_tile_id).unwrap_or(0);
            328 + d_idx * 9 + m.slot_row * 3 + m.slot_col
        }
        Action::ChooseDrawStackSlot(m) => {
            let mut ids: Vec<usize> = state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
            ids.sort_unstable();
            ids.dedup();
            let pending_index = ids.iter().position(|&id| id == m.chosen_id).unwrap_or(0);
            let p_idx = pending_index.min((crate::features::MAX_PENDING_STACK_TILES - 1) as usize);
            355 + p_idx * 9 + m.slot_row * 3 + m.slot_col
        }
        Action::ChooseDomeRotation(rot) => 391 + ((*rot / 90) as usize).min(3),
        // Weg A / R3 -- Spiegel der beiden neuen Zweige in
        // `features::action_to_id` (Paritaet bewacht von
        // `action_to_id_direct_matches_json_path_across_random_games`).
        Action::ChooseMoonTop(c) => {
            let c_id = TileColor::NORMAL.iter().position(|x| x == c).unwrap_or(0);
            406 + c_id
        }
        Action::ChooseReturnFirst(pos) => 411 + (*pos).min(RETURN_ORDER_MAX_PERMUTED - 1),
        Action::BonusChip(m) => (401 + factory_pos(state, m.factory_id)) as usize,
        Action::DrawStackPeek => 405,
        Action::StopDrawStack => crate::features::DOME_STACK_STOP_ACTION_ID,
    }
}

// ── Policy-Extraktion (Port von SelfPlayMixin.search_and_get_policy) ──────────
