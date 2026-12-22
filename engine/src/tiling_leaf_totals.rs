//! Summen der ST-Zaehler (`TilingLeafDiag`) ueber alle Self-Play-Partien
//! (PREREG_entity_generation_cost.md, Erzeugungskosten-Profil).
//!
//! Die Zaehler einer Partie werden in `game_loop.rs` ausgelesen und im
//! Aufzeichnungsmodus verworfen; hier werden sie je Seite und Runde aufsummiert.
//! Gate: `MOSAIC_PROFILE_SELFPLAY=1` (`profiling::selfplay_profile::selfplay_profile_enabled`,
//! einmal gecachtes `bool`). Aus: [`accumulate`] kehrt nach diesem Lesen zurueck,
//! ohne Sperre, ohne Allokation, ohne Zufallszahl. An: nur Addition, keine Wirkung
//! auf das Spiel. Auslesen per [`snapshot_json`], Zuruecksetzen per [`reset`].

use crate::net_mcts::{TilingLeafDiag, TilingLeafRound};
use std::sync::Mutex;

#[derive(Clone, Copy, Default)]
struct SideTotals {
    /// Partien, in denen diese Seite ST an hatte.
    games_configured: u64,
    /// Partien, in denen diese Seite ST in Runde 5 an hatte.
    games_round5: u64,
    rounds: [TilingLeafRound; 4],
    round5: TilingLeafRound,
}

static TOTALS: Mutex<[SideTotals; 2]> = Mutex::new(
    [SideTotals { games_configured: 0, games_round5: 0, rounds: [ZERO_ROUND; 4], round5: ZERO_ROUND }; 2],
);

const ZERO_ROUND: TilingLeafRound = TilingLeafRound {
    searches: 0,
    sims: 0,
    arrivals: 0,
    nodes: 0,
    completions: 0,
    fallback_empty: 0,
    fallback_budget: 0,
    fallback_eval: 0,
    argmax_differs: 0,
    enum_us: 0,
    eval_us: 0,
    truncated: 0,
    escalations: 0,
};

fn add_round(a: &mut TilingLeafRound, b: &TilingLeafRound) {
    a.searches += b.searches;
    a.sims += b.sims;
    a.arrivals += b.arrivals;
    a.nodes += b.nodes;
    a.completions += b.completions;
    a.fallback_empty += b.fallback_empty;
    a.fallback_budget += b.fallback_budget;
    a.fallback_eval += b.fallback_eval;
    a.argmax_differs += b.argmax_differs;
    a.enum_us += b.enum_us;
    a.eval_us += b.eval_us;
    a.truncated += b.truncated;
    a.escalations += b.escalations;
}

fn accumulate_with(enabled: bool, diag: &[TilingLeafDiag; 2]) {
    if !enabled {
        return;
    }
    let mut t = TOTALS.lock().unwrap_or_else(|e| e.into_inner());
    for (side, d) in diag.iter().enumerate() {
        if !d.configured {
            continue;
        }
        let s = &mut t[side];
        s.games_configured += 1;
        for (i, r) in d.rounds.iter().enumerate() {
            add_round(&mut s.rounds[i], r);
        }
        if d.round5_on {
            s.games_round5 += 1;
            add_round(&mut s.round5, &d.round5);
        }
    }
}

/// Bucht die Zaehler EINER Partie auf die Summen (nur bei `MOSAIC_PROFILE_SELFPLAY=1`).
pub fn accumulate(diag: &[TilingLeafDiag; 2]) {
    accumulate_with(crate::profiling::selfplay_profile::selfplay_profile_enabled(), diag);
}

pub fn reset() {
    *TOTALS.lock().unwrap_or_else(|e| e.into_inner()) = [SideTotals::default(); 2];
}

fn round_json(r: &TilingLeafRound, with_r5: bool) -> String {
    let mut s = format!(
        "{{\"searches\":{},\"sims\":{},\"arrivals\":{},\"nodes\":{},\"completions\":{},\
         \"fallback_empty\":{},\"fallback_budget\":{},\"fallback_eval\":{},\"argmax_differs\":{},\
         \"enum_us\":{},\"eval_us\":{}",
        r.searches,
        r.sims,
        r.arrivals,
        r.nodes,
        r.completions,
        r.fallback_empty,
        r.fallback_budget,
        r.fallback_eval,
        r.argmax_differs,
        r.enum_us,
        r.eval_us
    );
    if with_r5 {
        s.push_str(&format!(",\"truncated\":{},\"escalations\":{}", r.truncated, r.escalations));
    }
    s.push('}');
    s
}

/// Summen als JSON: je Seite `p0`/`p1` Partienzahlen und `r1`..`r4`, `r5` mit allen
/// Zaehlern (`enum_us`/`eval_us` in Mikrosekunden, wie summiert).
pub fn snapshot_json() -> String {
    let t = *TOTALS.lock().unwrap_or_else(|e| e.into_inner());
    let side = |s: &SideTotals| -> String {
        let mut parts = vec![
            format!("\"games_configured\":{}", s.games_configured),
            format!("\"games_round5\":{}", s.games_round5),
        ];
        for (i, r) in s.rounds.iter().enumerate() {
            parts.push(format!("\"r{}\":{}", i + 1, round_json(r, false)));
        }
        parts.push(format!("\"r5\":{}", round_json(&s.round5, true)));
        format!("{{{}}}", parts.join(","))
    };
    format!(
        "{{\"enabled\":{},\"p0\":{},\"p1\":{}}}",
        crate::profiling::selfplay_profile::selfplay_profile_enabled(),
        side(&t[0]),
        side(&t[1])
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex as TestLock;

    // Die Summen sind global: Tests dieses Moduls laufen nacheinander.
    static SERIAL: TestLock<()> = TestLock::new(());

    /// Die Summen sind global; Tests, die `reset()` rufen, laufen darum nacheinander.
    static GLOBAL_TOTALS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn diag(configured: bool, round5_on: bool, k: u64) -> [TilingLeafDiag; 2] {
        let mut d = TilingLeafDiag { configured, round5_on, ..Default::default() };
        d.rounds[0].nodes = k;
        d.rounds[3].enum_us = 10 * k;
        d.round5.eval_us = 100 * k;
        d.round5.escalations = k;
        [d, TilingLeafDiag::default()]
    }

    #[test]
    fn sums_two_games_and_resets() {
        let _guard = GLOBAL_TOTALS.lock().unwrap_or_else(|e| e.into_inner());
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        reset();
        accumulate_with(true, &diag(true, true, 2));
        accumulate_with(true, &diag(true, false, 3));
        let t = *TOTALS.lock().unwrap();
        assert_eq!(t[0].games_configured, 2);
        assert_eq!(t[0].games_round5, 1);
        assert_eq!(t[0].rounds[0].nodes, 5);
        assert_eq!(t[0].rounds[3].enum_us, 50);
        assert_eq!(t[0].round5.eval_us, 200);
        assert_eq!(t[0].round5.escalations, 2);
        assert_eq!(t[1].games_configured, 0);
        let j = snapshot_json();
        assert!(j.contains("\"games_configured\":2"), "{j}");
        reset();
        assert_eq!(TOTALS.lock().unwrap()[0].rounds[0].nodes, 0);
    }

    #[test]
    fn gate_off_counts_nothing() {
        let _guard = GLOBAL_TOTALS.lock().unwrap_or_else(|e| e.into_inner());
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        reset();
        accumulate_with(false, &diag(true, true, 9));
        let t = *TOTALS.lock().unwrap();
        assert_eq!(t[0].games_configured, 0);
        assert_eq!(t[0].rounds[0].nodes, 0);
    }
}
