//! Record-Feld `state_exact_fields` (additiv neben `state`): `state` vereinigt
//! mit dem Feld ist ein gueltiges Eingabe-JSON fuer
//! `serialize::json_to_state_exact` (mit selbst ergaenztem `log_exact: []`)
//! und beschreibt den Vor-Zustand des Records bis auf den Log.
use super::*;
use crate::serialize::{json_to_state_exact, state_to_json_exact};

/// `state` plus `state_exact_fields` eines Records plus `log_exact: []`
/// (der Log steht nicht im Record-Feld, siehe `state_exact_fields_json`).
fn union_of(rec: &Value) -> Value {
    let mut u = rec["state"].as_object().cloned().expect("state ist ein Objekt");
    let extra = rec[STATE_EXACT_FIELDS_KEY].as_object().expect("state_exact_fields ist ein Objekt");
    for (k, v) in extra {
        assert!(!u.contains_key(k), "Zusatzschluessel {k} steht schon in state");
        u.insert(k.clone(), v.clone());
    }
    u.insert("log_exact".into(), json!([]));
    Value::Object(u)
}

/// Entfernt `log` und `log_exact` (und nichts sonst) fuer den Vergleich.
fn without_log(v: &Value) -> Value {
    let mut o = v.as_object().cloned().expect("Objekt");
    o.remove("log");
    o.remove("log_exact");
    Value::Object(o)
}

/// Art eines Records: Startsetzung (erkennbar an `start_tile_pending` in
/// `valid_moves`, die Phase ist dort schon "drafting"), sonst die Phase.
fn record_kind(r: &Value) -> &'static str {
    let is_start = r["state"]["valid_moves"]
        .as_array()
        .is_some_and(|a| a.iter().any(|m| m["type"] == "start_tile_pending"));
    match (is_start, r["state"]["phase"].as_str()) {
        (true, _) => "start",
        (false, Some("drafting")) => "drafting",
        (false, Some("tiling")) => "tiling",
        _ => "other",
    }
}

fn short_game() -> Vec<Value> {
    let mut rng = StdRng::seed_from_u64(123);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    play_one_game(
        40, SELF_PLAY_C, ids, ["P0".into(), "P1".into()], 0, "exact_g1",
        &mut rng, None, false, None, crate::mcts::HeuristicVariant::Hv1, 123,
    )
}

#[test]
fn record_union_restores_the_exact_state() {
    let recs = short_game();
    let (mut n_start, mut n_draft, mut n_tile) = (0usize, 0usize, 0usize);
    for (i, r) in recs.iter().enumerate() {
        let union = union_of(r);
        let rebuilt = json_to_state_exact(&union)
            .unwrap_or_else(|e| panic!("Record {i}: json_to_state_exact lehnt ab: {e}"));
        // Original = `state` plus Record-Feld; der Log fehlt dort und wird
        // auf beiden Seiten aus dem Vergleich genommen.
        let mut again = without_log(&state_to_json_exact(&rebuilt, true));
        let mut want = without_log(&union);
        match record_kind(r) {
            "drafting" => n_draft += 1,
            "tiling" => n_tile += 1,
            "start" => {
                // Start-Record: `state` ist die Ego-Sicht des Setzenden mit
                // den `valid_moves` des echten Zustands
                // (`start_record_state_json`); die werden aus der Sicht
                // nicht neu berechnet und bleiben aus dem Vergleich.
                n_start += 1;
                again.as_object_mut().unwrap().remove("valid_moves");
                want.as_object_mut().unwrap().remove("valid_moves");
            }
            other => panic!("Record {i}: unerwartete Art {other}"),
        }
        assert_eq!(again, want, "Record {i}: Rundtrip weicht ab");
    }
    assert!(n_draft > 0 && n_tile > 0 && n_start > 0, "start {n_start}, drafting {n_draft}, tiling {n_tile}");
}

/// Der volle Log (`log_exact`) steht in KEINEM Record-Feld.
#[test]
fn record_field_has_no_log_exact() {
    let recs = short_game();
    assert!(!recs.is_empty());
    for (i, r) in recs.iter().enumerate() {
        let f = r[STATE_EXACT_FIELDS_KEY].as_object().unwrap_or_else(|| panic!("Record {i} ohne Feld"));
        assert!(!f.contains_key("log_exact"), "Record {i}: log_exact im Record-Feld");
        assert!(f.contains_key("bag_order_exact"), "Record {i}: Pflichtfeld fehlt");
    }
}

/// Bindet den Tiling-Bau direkt an den ORIGINALZUSTAND: aus einem
/// rekonstruierten Tiling-Zustand einen neuen Record bauen, dessen
/// Vereinigung muss `state_to_json_exact` des Vor-Zustands sein.
#[test]
fn tiling_record_union_equals_exact_json_of_the_pre_state() {
    let recs = short_game();
    let mut checked = 0;
    for r in recs.iter().filter(|r| r["state"]["phase"] == "tiling").take(5) {
        let state = json_to_state_exact(&union_of(r)).expect("Rekonstruktion");
        let original = state_to_json_exact(&state, true);
        let mut game = Game { state };
        let mut rng = StdRng::seed_from_u64(7);
        let rec = Value::Object(tiling_step(&mut game, None, &mut rng));
        assert_eq!(union_of(&rec), original, "Tiling-Record traegt nicht den Vor-Zustand");
        checked += 1;
    }
    assert!(checked > 0);
}

/// Groessenmessung (Ausgabe mit `--nocapture`): Bytes des serialisierten
/// Felds je Record gegen Bytes des Records ohne das Feld, Mittel ueber
/// alle Records EINER Partie (Seed 123), getrennt nach Phase.
#[test]
fn state_exact_fields_size_per_record() {
    let recs = short_game();
    let mut acc: std::collections::BTreeMap<String, (usize, usize, usize)> = Default::default();
    // Bytes je Zusatzschluessel (Summe ueber alle Records der Partie).
    let mut per_key: std::collections::BTreeMap<String, usize> = Default::default();
    for r in &recs {
        for (k, v) in r[STATE_EXACT_FIELDS_KEY].as_object().unwrap() {
            *per_key.entry(k.clone()).or_default() += v.to_string().len();
        }
        let field = r[STATE_EXACT_FIELDS_KEY].to_string().len();
        let mut without = r.as_object().cloned().unwrap();
        without.remove(STATE_EXACT_FIELDS_KEY);
        let rest = Value::Object(without).to_string().len();
        let phase = record_kind(r).to_string();
        let e = acc.entry(phase).or_default();
        e.0 += 1;
        e.1 += field;
        e.2 += rest;
    }
    for (phase, (n, field, rest)) in &acc {
        eprintln!(
            "[state_exact_fields] phase={phase} n={n} feld_bytes_mittel={:.1} record_ohne_feld_bytes_mittel={:.1} anteil={:.3}",
            *field as f64 / *n as f64,
            *rest as f64 / *n as f64,
            *field as f64 / *rest as f64
        );
    }
    let total: usize = per_key.values().sum();
    for (k, b) in &per_key {
        eprintln!(
            "[state_exact_fields] schluessel={k} bytes_summe={b} anteil_am_feld={:.3} n_records={}",
            *b as f64 / total as f64,
            recs.len()
        );
    }
    assert!(!acc.is_empty());
}
