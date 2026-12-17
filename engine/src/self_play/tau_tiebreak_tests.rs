// ═══════════════════════════════════════════════════════════════════════════
// Stichentscheid der tau-Zugwahl (PREREG_asymmetric_selfplay.md par.5e/par.5e1)
// ═══════════════════════════════════════════════════════════════════════════
use super::*;
use rand::rngs::StdRng;
use rand::SeedableRng;
use std::collections::BTreeMap;

fn champion_net() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
}

// ── Seitenknopf MOSAIC_TAU_TIEBREAK_SIDE (par.5e1 Frage 3), ohne Netz ─────

/// Die Seite ist ein Hash des Partie-Seeds: reproduzierbar, rund 50:50,
/// eine eigene Muenze (nicht die des Stoerers), und der Testprozess laeuft
/// ohne Knopf (Bestand).
#[test]
fn tiebreak_side_is_balanced_reproducible_and_off_by_default() {
    assert!(!tau_tiebreak_side_enabled(), "Test laeuft ohne MOSAIC_TAU_TIEBREAK_SIDE");
    let n = 10_000u64;
    let (mut side1, mut same_as_aggr) = (0u32, 0u32);
    for i in 0..n {
        let game_seed = 20261740u64.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let s = tiebreak_side_for(game_seed);
        assert!(s <= 1);
        assert_eq!(s, tiebreak_side_for(game_seed), "reproduzierbar");
        side1 += s as u32;
        same_as_aggr += u32::from(s == dome_dice_side(game_seed));
    }
    assert!((4800..=5200).contains(&side1), "Seite 1 in {side1} von {n}");
    assert!((4700..=5300).contains(&same_as_aggr), "eigene Muenze: {same_as_aggr}");
}

/// Zuordnung: AUS ist die Identitaet; AN gibt nur dem Agenten der Seite den
/// Modus der Basis, Basis und Gegenseite bekommen 0, sonst bleibt jedes Feld.
#[test]
fn tiebreak_side_configs_assign_mode_to_one_side_only() {
    use crate::net_mcts::{TAU_TIEBREAK_Q_DEFAULT as OFF, TAU_TIEBREAK_Q_SURVIVORS as M2};
    let base = SearchConfig { tau_tiebreak_q: M2, ..SearchConfig::from_env() };
    let agents = [base, base];
    assert_eq!(tiebreak_side_configs(base, agents, false, None), (base, agents), "AUS: Bestand");
    assert_eq!(tiebreak_side_configs(base, agents, false, Some(1)), (base, agents), "AUS ignoriert die Seite");
    for side in 0..2usize {
        let (b, a) = tiebreak_side_configs(base, agents, true, Some(side));
        assert_eq!(b.tau_tiebreak_q, OFF, "Basis (Startsetzung usw.) ohne Modus");
        assert_eq!(a[side].tau_tiebreak_q, M2, "Seite {side} mit Modus");
        assert_eq!(a[1 - side].tau_tiebreak_q, OFF, "Gegenseite Bestand");
        assert_eq!(SearchConfig { tau_tiebreak_q: M2, ..a[1 - side] }, base, "sonst unveraendert");
        assert_eq!(a[side], base);
    }
    let (b, a) = tiebreak_side_configs(base, agents, true, None);
    assert_eq!((b.tau_tiebreak_q, a[0].tau_tiebreak_q, a[1].tau_tiebreak_q), (OFF, OFF, OFF));
}

/// Verbotene Kombinationen des Seitenknopfs; AUS ist immer in Ordnung.
#[test]
fn tiebreak_side_conflicts_are_rejected() {
    assert_eq!(tiebreak_side_conflict(false, 0, true, true), None, "AUS: nichts zu pruefen");
    assert_eq!(tiebreak_side_conflict(true, 1, false, false), None);
    assert_eq!(tiebreak_side_conflict(true, 2, false, false), None);
    assert!(tiebreak_side_conflict(true, 0, false, false).is_some(), "Modus 0");
    assert!(tiebreak_side_conflict(true, 1, true, false).is_some(), "mit Klasse W");
    assert!(tiebreak_side_conflict(true, 2, false, true).is_some(), "mit Ausflug");
}

/// Erzeugungs-Sims (models/v35.recipe.json `sims`).
const SIMS: u32 = 100;
/// Partie-Seeds 4711..=4730 (par.5e1: 20 Partien).
const GAME_SEEDS: std::ops::RangeInclusive<u64> = 4711..=4730;
/// Such-Seed der Analysesuche je Zustand (par.5e1).
const SEARCH_SEED: u64 = 7;

/// Eine Netz-Self-Play-Partie in Erzeugungsbedingungen (Root-Noise, nicht
/// deterministisch, `SearchConfig::from_env()`), OHNE Wuerfel und ohne
/// Stoerer. Labels (rtv) aus: sie aendern keine Stellung, nur Kosten.
fn play_generation_game(net: &Net, seed: u64) -> Vec<Value> {
    let mut rng = StdRng::seed_from_u64(seed);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let (records, _x, _d) = play_net_self_play_game_with_dice(
        net,
        SIMS,
        crate::net_mcts::DEFAULT_C_PUCT,
        ids,
        ["Netz".to_string(), "Netz".to_string()],
        (seed % 2) as usize,
        "tie_report",
        &mut rng,
        true,
        false,
        false,
        None,
        None,
        0,
        seed,
        None,
        SearchConfig::from_env(),
        false,
        None,
        DOME_DICE_LAST_ROUND_DEFAULT,
    );
    records
}

/// Ergebnis der Analysesuche an EINEM Entscheid.
struct TieOutcome {
    round: u32,
    /// Einzelbaum-Statistik vorhanden (sonst Runde-5-Loeser, Wald oder
    /// leere Suche: dann zaehlen (a)-(c) nicht).
    tree: bool,
    /// (a) mindestens zwei Wurzelkinder auf der maximalen Besuchszahl.
    tie_at_max: bool,
    /// (b) Bestand (`argmax_index`) != Modus 1 (Besuche, dann Q).
    differs_mode1: bool,
    /// (c) Bestand != Modus 2 (hoechstes Q unter den Ueberlebenden).
    differs_mode2: bool,
    /// (c) Q(Modus 2) - Q(Bestand), Gewinnwahrscheinlichkeit, nur bei Abweichung.
    q_gain_mode2: Option<f64>,
    /// Modus 2 haette mangels Ueberlebender auf Modus 1 zurueckgegriffen.
    no_survivors: bool,
}

/// Analysesuche @SIMS mit Such-Seed 7 an einem Drafting-Record. `None`, wenn
/// der Record nicht zur Grundmenge gehoert (kein `root_q` oder <= 1 Aktion).
fn analyze_record(net: &Net, ext: bool, r: &Value) -> Option<TieOutcome> {
    let n_actions = r.get("valid_actions").and_then(Value::as_array).map(|v| v.len()).unwrap_or(0);
    if r.get("root_q").is_none() || n_actions <= 1 {
        return None;
    }
    let mut state_rng = StdRng::seed_from_u64(1);
    let mut st = crate::serialize::json_to_state(&r["state"], &mut state_rng).expect("Record-Zustand");
    st.extended_action_nodes = [ext, ext];
    assert_eq!(st.phase, Phase::Drafting, "Records mit root_q sind Drafting-Entscheide");
    // Modus 2 als Schalter fuer das AUSLESEN der Halving-Ueberlebenden: die
    // Suche selbst liest `tau_tiebreak_q` nicht (net_mcts.rs
    // `net_root_child_stats_policy_prior_and_own`).
    let cfg = SearchConfig {
        tau_tiebreak_q: crate::net_mcts::TAU_TIEBREAK_Q_SURVIVORS,
        ..SearchConfig::from_env()
    };
    let sims = net_effective_sims(crate::net_mcts::round_adjusted_base_sims(&st, SIMS, &cfg), n_actions);
    let mut search_rng = StdRng::seed_from_u64(SEARCH_SEED);
    let (stats, _policy, _root_q, _child_q, _prior, own) = crate::net_mcts::net_root_child_stats_policy_prior_and_own(
        net,
        &st,
        sims,
        crate::net_mcts::DEFAULT_C_PUCT,
        true,
        &mut search_rng,
        &cfg,
    );
    let total: u64 = stats.iter().map(|(_, v, _)| u64::from(*v)).sum();
    let mut out = TieOutcome {
        round: st.round_number,
        tree: false,
        tie_at_max: false,
        differs_mode1: false,
        differs_mode2: false,
        q_gain_mode2: None,
        no_survivors: false,
    };
    let Some(own) = own.filter(|_| !stats.is_empty() && total > 0) else {
        return Some(out);
    };
    out.tree = true;
    let max_v = stats.iter().map(|(_, v, _)| *v).max().unwrap_or(0);
    out.tie_at_max = stats.iter().filter(|(_, v, _)| *v == max_v).count() >= 2;
    // Genau die drei Zugwahlen des tau-Zweigs (Bestand, Modus 1, Modus 2).
    let weights: Vec<f64> = stats.iter().map(|(_, v, _)| *v as f64).collect();
    let base = argmax_index(&weights);
    let mode1 = tau_tiebreak_index(&stats, Some(&own), crate::net_mcts::TAU_TIEBREAK_Q_VISITS_THEN_Q);
    let mode2 = tau_tiebreak_index(&stats, Some(&own), crate::net_mcts::TAU_TIEBREAK_Q_SURVIVORS);
    out.no_survivors = survivor_best_q_index(&stats, Some(&own)).is_none();
    out.differs_mode1 = mode1 != base;
    out.differs_mode2 = mode2 != base;
    if out.differs_mode2 {
        let q_of = |a: &Action| own.children.iter().find(|c| c.0 == *a).map(|c| c.2);
        if let (Some(q2), Some(qb)) = (q_of(&stats[mode2].0), q_of(&stats[base].0)) {
            out.q_gain_mode2 = Some(q2 - qb);
        }
    }
    Some(out)
}

/// Eine `[tie_report]`-Zeile ueber eine Teilmenge der Entscheide.
fn report_tie_line(label: &str, rows: &[&TieOutcome]) {
    let n = rows.len();
    let tree: Vec<&&TieOutcome> = rows.iter().filter(|o| o.tree).collect();
    let n_tree = tree.len();
    let share = |k: usize| if n_tree > 0 { k as f64 / n_tree as f64 } else { f64::NAN };
    let a = tree.iter().filter(|o| o.tie_at_max).count();
    let b = tree.iter().filter(|o| o.differs_mode1).count();
    let c = tree.iter().filter(|o| o.differs_mode2).count();
    let no_surv = tree.iter().filter(|o| o.no_survivors).count();
    let mut gains: Vec<f64> = tree.iter().filter_map(|o| o.q_gain_mode2).collect();
    gains.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    let mean = if gains.is_empty() { f64::NAN } else { gains.iter().sum::<f64>() / gains.len() as f64 };
    let median = match gains.len() {
        0 => f64::NAN,
        k if k % 2 == 1 => gains[k / 2],
        k => (gains[k / 2 - 1] + gains[k / 2]) / 2.0,
    };
    eprintln!(
        "[tie_report] {label}: n={n} Entscheide (Grundmenge: Drafting-Records mit root_q und > 1 Aktion), \
         davon mit Einzelbaum n_baum={n_tree} (Nenner der Anteile), ohne Baum {} | \
         (a) Gleichstand auf max. Besuchen {a}/{n_tree} = {:.4} | \
         (b) Bestand != Besuche-dann-Q {b}/{n_tree} = {:.4} | \
         (c) Bestand != hoechstes Q der Ueberlebenden {c}/{n_tree} = {:.4}, \
         Q-Differenz (Gewinnwahrscheinlichkeit) mittel {mean:.4} median {median:.4} (n={}) | \
         ohne Ueberlebende {no_surv}",
        n - n_tree,
        share(a),
        share(b),
        share(c),
        gains.len()
    );
}

/// Messbericht par.5e1 Frage 1 (kein Gate, nur auf Anweisung): wie oft
/// liegen die Wurzelkinder der Erzeugung bei den Besuchen gleichauf, und wie
/// oft weicht die Bestands-Zugwahl des tau-Zweigs (`argmax_index`, erster
/// Eintrag) von "Besuche, dann Q" (Modus 1) bzw. "hoechstes Q unter den
/// Halving-Ueberlebenden" (Modus 2) ab? 20 Partien des Champions (Seeds
/// 4711..=4730, 100 Sims, Root-Noise, `SearchConfig::from_env()`, ohne
/// Wuerfel), je Drafting-Entscheid mit `root_q` und > 1 Aktion EINE Suche
/// @100 mit Such-Seed 7 und Root-Noise. Je Runde und als Summe.
///
/// Erzeugungsnaehe haengt an der Umgebung: die Kette setzt die Env-Knoepfe
/// des Rezepts (`MOSAIC_TAU_ARGMAX_FROM_MOVE=1` usw.). `r5_net_sims` hat
/// keinen Env-Knopf; Runde 5 sucht hier darum mit 100 statt den 400 der
/// Erzeugungs-Spec. Der Test schlaegt nicht fehl, er berichtet.
/// `cargo test --release --lib tie_frequency_report -- --ignored --nocapture`
#[test]
#[ignore = "Messbericht par.5e1 Frage 1, nur auf Anweisung"]
fn tie_frequency_report() {
    let t0 = std::time::Instant::now();
    let net = champion_net();
    let ext = crate::net_mcts::net_supports_extended_action_nodes(&net);
    eprintln!(
        "[tie_report] Start: {} Partien, {SIMS} Sims, Such-Seed {SEARCH_SEED}, tau ab Halbzug {:?}, Netz {:?}",
        GAME_SEEDS.count(),
        crate::net_mcts::tau_argmax_from_move(),
        crate::net::test_champion_model_path()
    );
    let games: Vec<(u64, Vec<Value>)> = GAME_SEEDS
        .into_par_iter()
        .map(|seed| {
            let records = play_generation_game(&net, seed);
            eprintln!(
                "[tie_report] Partie {seed} fertig: {} Records, {:.0} s seit Start",
                records.len(),
                t0.elapsed().as_secs_f64()
            );
            (seed, records)
        })
        .collect();
    let t_games = t0.elapsed().as_secs_f64();
    let records: Vec<&Value> = games.iter().flat_map(|(_, rs)| rs.iter()).collect();
    let done = AtomicU64::new(0);
    let outcomes: Vec<TieOutcome> = records
        .par_iter()
        .filter_map(|r| {
            let out = analyze_record(&net, ext, r);
            if out.is_some() {
                let k = done.fetch_add(1, Ordering::Relaxed) + 1;
                if k % 100 == 0 {
                    eprintln!("[tie_report] {k} Entscheide analysiert, {:.0} s seit Start", t0.elapsed().as_secs_f64());
                }
            }
            out
        })
        .collect();
    let mut by_round: BTreeMap<u32, Vec<&TieOutcome>> = BTreeMap::new();
    for o in &outcomes {
        by_round.entry(o.round).or_default().push(o);
    }
    for (round, rows) in &by_round {
        report_tie_line(&format!("Runde {round}"), rows);
    }
    let all: Vec<&TieOutcome> = outcomes.iter().collect();
    report_tie_line("SUMME", &all);
    eprintln!(
        "[tie_report] laufzeit: wanduhr_s={:.1} (Partien {t_games:.1}), threads={}, Partien={}, s_je_partie={:.1}",
        t0.elapsed().as_secs_f64(),
        rayon::current_num_threads(),
        games.len(),
        t_games / games.len().max(1) as f64
    );
}
