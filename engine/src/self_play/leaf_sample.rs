//! Blatt-Stichproben: Knopf, Konflikte, Aufzeichnung und Reservoir-Schritt (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Eigener Strom der Blatt-Stichprobe (Reservoir und Ausspielen). Gegen alle
/// `*_SEED_DISTINGUISHER` im Baum gegrept (2026-12-08), bewacht von
/// `leaf_sample_seed_distinguisher_is_unique`.
pub(super) const LEAF_SAMPLE_SEED_DISTINGUISHER: u64 = 0x1EAF_5A3B_5EED_C0DE;
/// Zaehler des Reservoir-Stroms; das Ausspielen von Blatt i nimmt `1 + i`.
pub(super) const LEAF_SAMPLE_RESERVOIR_COUNTER: u64 = 0;
/// Obergrenze fuer k (Schutz gegen Tippfehler; je Blatt eine ganze Partie).
const LEAF_SAMPLE_K_MAX: usize = 1_000;

/// Prueft einen Rohwert von `MOSAIC_LEAF_SAMPLE_K`: ungesetzt/leer = 0.
pub(super) fn parse_leaf_sample_k(raw: Option<&str>) -> Result<usize, String> {
    let s = match raw.map(str::trim) {
        None | Some("") => return Ok(0),
        Some(s) => s,
    };
    match s.parse::<usize>() {
        Ok(k) if k <= LEAF_SAMPLE_K_MAX => Ok(k),
        _ => Err(format!(
            "MOSAIC_LEAF_SAMPLE_K={s:?} ist keine ganze Zahl in 0..={LEAF_SAMPLE_K_MAX}"
        )),
    }
}

/// `MOSAIC_LEAF_SAMPLE_K` mit Pruefung (OnceLock, Variable VOR dem ersten
/// Lesen setzen). `run_net_self_play` lehnt einen ungueltigen Wert ab.
pub(crate) fn leaf_sample_k_checked() -> Result<usize, String> {
    static CELL: std::sync::OnceLock<Result<usize, String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| parse_leaf_sample_k(std::env::var("MOSAIC_LEAF_SAMPLE_K").ok().as_deref()))
        .clone()
}

/// Wie [`leaf_sample_k_checked`], ungueltig = 0 (fuer `engine_config_json`).
pub(crate) fn leaf_sample_k() -> usize {
    leaf_sample_k_checked().unwrap_or(0)
}

/// Kombinationen, unter denen das Ausspielen nicht dieselbe Partieform haette
/// wie die Hauptpartie (Seiten aus dem Partie-Seed, Lehrer):
/// abgelehnt VOR dem Lauf. `None` = erlaubt.
pub(super) fn leaf_sample_conflict(
    k: usize,
    dome_dice: bool,
    tiebreak_side: bool,
    teacher: bool,
) -> Option<String> {
    if k == 0 {
        return None;
    }
    let mut bad: Vec<&str> = Vec::new();
    if dome_dice {
        bad.push("MOSAIC_DOME_DICE");
    }
    if tiebreak_side {
        bad.push("MOSAIC_TAU_TIEBREAK_SIDE");
    }
    if teacher {
        bad.push("MOSAIC_LABEL_MODEL");
    }
    if bad.is_empty() {
        None
    } else {
        Some(format!(
            "MOSAIC_LEAF_SAMPLE_K={k} schliesst {} aus: das Ausspielen eines Blatts leitet Seiten \
             und Netze nicht aus der Hauptpartie ab (PREREG_entity_value_metric_validation.md par.7f).",
            bad.join(", ")
        ))
    }
}

/// Warum ein Blatt NICHT ausgespielt werden kann (`skip_reason`), `None` =
/// ausspielbar. Grundlage: `unified_game_loop` setzt einen `start_state` ohne
/// weiteres Setup ein und bedient die Phasen StartPlacement/Drafting
/// (inklusive `pending_*`-Teilstufen ueber `drafting_actions`) und Tiling;
/// alles andere endet die Schleife sofort (`_ => break`).
pub(super) fn leaf_playout_skip_reason(state: &GameState) -> Option<&'static str> {
    match state.phase {
        Phase::Drafting | Phase::Tiling => {}
        _ => return Some("phase_not_playable"),
    }
    if state.players.iter().any(|p| p.start_tile_pending) {
        return Some("start_tile_pending");
    }
    None
}

/// Ein Blatt-Record (par.7f Stufe 2). `outcome` = (scores, scores_unclamped,
/// winner, completed) der Fortsetzung, `None` wenn sie kein Ergebnis hat;
/// `skip_reason` nennt dann den Grund. `margin_final_for_player` wird hier
/// bewusst NICHT geschrieben: einzige Quelle ist
/// `engine/py/corpus_dataset.py::effective_margin_of_step` auf diesem Record
/// (Felder `scores`, `winner`, `completed`, `player`).
#[allow(clippy::too_many_arguments)]
pub(super) fn leaf_sample_record(
    source_game_id: &str,
    leaf_index: usize,
    sample: &crate::net_mcts::LeafSample,
    candidates_total: u64,
    searches_total: u64,
    source_game_completed: bool,
    playout_seed: u64,
    outcome: Option<([i32; 2], [i32; 2], Value, bool)>,
    skip_reason: Option<&str>,
) -> Value {
    let node_kind = if sample.drafting_ended {
        "drafting_end".to_string()
    } else {
        crate::net_mcts::node_kind_of(&drafting_actions(&sample.state)).name().to_string()
    };
    let mut m = Map::new();
    m.insert("leaf_sample".into(), json!(true));
    m.insert("source_game_id".into(), json!(source_game_id));
    m.insert("leaf_index".into(), json!(leaf_index));
    m.insert("game_id".into(), json!(format!("{source_game_id}_leaf{leaf_index}")));
    m.insert("state".into(), state_to_json(&sample.state, true));
    m.insert(STATE_EXACT_FIELDS_KEY.into(), state_exact_fields_json(&sample.state));
    m.insert("leaf_round".into(), json!(sample.leaf_round));
    m.insert("root_round".into(), json!(sample.root_round));
    m.insert("depth".into(), json!(sample.depth));
    m.insert("node_kind".into(), json!(node_kind));
    m.insert("tree_kind".into(), json!(sample.tree_kind));
    m.insert("drafting_ended".into(), json!(sample.drafting_ended));
    m.insert("raw_value".into(), json!(f64::from(sample.raw_value)));
    m.insert("value_eu".into(), json!(sample.value_eu));
    m.insert("value_perspective".into(), json!("player_to_move_at_leaf"));
    m.insert("leaf_value_shaped".into(), json!(sample.leaf_value_shaped));
    // Zweiter Blattwert (PREREG_entity_leaf_value_calibration.md par.6.3): Sicht
    // des Spielers, der am Blatt NICHT am Zug ist (`1 - player`), dieselbe Stufe
    // und Umrechnung wie `raw_value`/`value_eu`. Quelle "flipped_pass" (der beim
    // Bewerten gelesene geflippte Pass), "one_minus_mover" (Einpass-Suche,
    // abgeleitet, per Konstruktion Nullsumme) oder "flipped_pass_missing" (null).
    m.insert("other_raw_value".into(), json!(sample.other_raw_value.map(f64::from)));
    m.insert("other_value_eu".into(), json!(sample.other_value_eu));
    m.insert("other_value_perspective".into(), json!("player_not_to_move_at_leaf"));
    m.insert("other_value_source".into(), json!(sample.other_value_source));
    m.insert(
        "other_value_missing_reason".into(),
        json!((sample.other_value_eu.is_none()).then_some(
            "no flipped pass stored at this node although the search ran with two passes"
        )),
    );
    m.insert("player".into(), json!(sample.leaf_player));
    m.insert("root_player".into(), json!(sample.root_player));
    m.insert("visits".into(), json!(sample.visits));
    m.insert("search_root_visits".into(), json!(sample.search_root_visits));
    m.insert("move_number".into(), json!(sample.move_number));
    m.insert("search_index".into(), json!(sample.search_index));
    m.insert("candidates_total".into(), json!(candidates_total));
    m.insert("searches_total".into(), json!(searches_total));
    m.insert("source_game_completed".into(), json!(source_game_completed));
    m.insert("playout_seed".into(), json!(playout_seed));
    match outcome {
        Some((scores, scores_unclamped, winner, completed)) => {
            m.insert("scores".into(), json!(scores));
            m.insert("scores_unclamped".into(), json!(scores_unclamped));
            m.insert("winner".into(), winner);
            m.insert("completed".into(), json!(completed));
            if !completed {
                m.insert("skip_reason".into(), json!(skip_reason.unwrap_or("playout_incomplete")));
            }
        }
        None => {
            m.insert("completed".into(), json!(false));
            m.insert("skip_reason".into(), json!(skip_reason.unwrap_or("no_outcome")));
        }
    }
    Value::Object(m)
}

/// Liest (scores, scores_unclamped, winner, completed) aus dem letzten Record
/// einer Fortsetzung; jeder Record einer Partie traegt dieselben Werte
/// (`unified_game_loop`, Stempel-Schleife). `None` ohne Records.
pub(super) fn playout_outcome(records: &[Value]) -> Option<([i32; 2], [i32; 2], Value, bool)> {
    let last = records.last()?;
    let pair = |key: &str| -> Option<[i32; 2]> {
        let a = last.get(key)?.as_array()?;
        Some([a.first()?.as_i64()? as i32, a.get(1)?.as_i64()? as i32])
    };
    let scores = pair("scores")?;
    let scores_unclamped = pair("scores_unclamped").unwrap_or(scores);
    let winner = last.get("winner").cloned().unwrap_or(Value::Null);
    let completed = last.get("completed").and_then(|c| c.as_bool()).unwrap_or(false);
    Some((scores, scores_unclamped, winner, completed))
}

/// EIN Schritt des gewichteten Reservoir-Samplings (Reservoir-Groesse 1,
/// sequenzielles Verfahren): gegeben die bisherige Gewichtsumme
/// `weight_sum_before` und das Gewicht `w` des aktuellen Kandidaten, zieht
/// hoechstens EINE Zufallszahl aus `rng` und entscheidet, ob der aktuelle
/// Kandidat den bisherigen ersetzt. Gibt `(ersetzen?, neue Gewichtsumme)`
/// zurueck.
///
/// `w <= 0.0` ersetzt NIE und zieht KEINE Zufallszahl -- ein Kandidat mit
/// Gewicht 0 (z.B. Runde 5 im Default-Profil) kann per Konstruktion nicht
/// gewinnen, das ist strukturell und nicht nur statistisch garantiert.
///
/// Korrektheit des Verfahrens: verarbeitet man Elemente sequenziell und
/// ersetzt bei jedem Element `i` den aktuellen Kandidaten mit
/// Wahrscheinlichkeit `w_i / (w_1+...+w_i)`, ist die Endverteilung exakt
/// proportional zu den Gewichten -- Standardbeweis per Induktion ueber `i`
/// (Basisfall `i=1`: Wahrscheinlichkeit 1, trivial korrekt; Induktionsschritt:
/// ein bereits korrekt verteilter Kandidat bleibt mit Wahrscheinlichkeit
/// `1 - w_i/S_i` erhalten, skaliert seine Gewinnwahrscheinlichkeit also exakt
/// auf `w_j/S_i` fuer `j<i`). Reine Funktion, isoliert testbar -- gleiches
/// Prinzip wie [`deviation_site`].
pub(super) fn reservoir_step<R: Rng + ?Sized>(weight_sum_before: f64, w: f64, rng: &mut R) -> (bool, f64) {
    if w <= 0.0 {
        return (false, weight_sum_before);
    }
    let weight_sum = weight_sum_before + w;
    let accept = rng.random::<f64>() < w / weight_sum;
    (accept, weight_sum)
}
