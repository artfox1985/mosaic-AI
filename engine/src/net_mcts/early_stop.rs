//! Fruehes Suchende bei klaren Zuegen (`PREREG_adaptive_sims.md` par.3 A/B und par.7).
//!
//! Spec-Feld `early_stop` (`min_fraction`, `min_lead`), fehlt es, ist alles aus. Geprueft wird nur dort, wo alle
//! noch lebenden Wurzelkandidaten gleich viele Besuche haben: an den Halving-Stufengrenzen und, in der Stufe mit
//! zwei Kandidaten, zwischen Teilstuecken (die Besuche wechseln dann ab). Abbruch, wenn
//!   1. mindestens `min_fraction` des Budgets verbraucht ist (und noch Budget uebrig),
//!   2. das beste Kind der finalen Zugwahl ([`gumbel_final_root_action`]) mindestens `min_lead` vor dem
//!      zweitbesten der Max-Besuchs-Menge liegt (`ln(prior) + sigma(Q)`),
//!   3. dieses Kind zu den lebenden Kandidaten gehoert.
//! Nach dem Abbruch laeuft keine Simulation mehr, die finale Zugwahl liest also denselben Baum. Wegen (3) gilt
//! das auch fuer [`gumbel_final_root_action_among`] ueber die Ueberlebenden.
//!
//! Beobachtungsmodus (`MOSAIC_EARLY_STOP_OBSERVE=<Datei>`): die Suche laeuft voll wie ohne Feld, die
//! Pruefpunkte lesen nur und schreiben je Punkt eine JSON-Zeile. Ein gesetztes `early_stop` wirkt dann NICHT.
//!
//! Nur die Zugwahl ueber [`gumbel_final_root_action`] ist abgedeckt. Die Self-Play-Zugwahl aus Besuchszahlen
//! (`self_play/net_drafting_policy.rs`) sieht nach einem Abbruch eine andere Verteilung.

use super::*;
use std::io::Write as _;

/// Teilstuecke der Zwei-Kandidaten-Stufe: so oft je Kandidat wird abgewechselt.
const FINAL_STAGE_CHUNKS: u32 = 4;

/// Wert des Spec-Felds `early_stop`. Beide Angaben sind Pflicht, es gibt keine Default-Schwelle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EarlyStopConfig {
    /// Anteil des Budgets (0..=1), vor dem nie abgebrochen wird.
    pub min_fraction: f64,
    /// Mindestvorsprung (> 0) in der Einheit `ln(prior) + sigma(Q)`.
    pub min_lead: f64,
}

/// Liest das Spec-Feld; fehlt es, `None` (Bestand).
pub(crate) fn parse_early_stop(path: &str, v: Option<&Value>) -> Result<Option<EarlyStopConfig>, String> {
    let Some(v) = v else { return Ok(None) };
    let map = v
        .as_object()
        .ok_or_else(|| format!("Spec-Datei {path}: 'early_stop' muss ein Objekt sein, ist {v}"))?;
    if let Some(unknown) = map.keys().find(|k| !["min_fraction", "min_lead"].contains(&k.as_str())) {
        return Err(format!(
            "Spec-Datei {path}: 'early_stop' kennt den Schluessel '{unknown}' nicht (erlaubt: min_fraction, min_lead)"
        ));
    }
    let number = |name: &str| -> Result<f64, String> {
        map.get(name)
            .ok_or_else(|| format!("Spec-Datei {path}: 'early_stop' fehlt der Schluessel '{name}'"))?
            .as_f64()
            .ok_or_else(|| format!("Spec-Datei {path}: 'early_stop.{name}' ist keine Zahl"))
    };
    let min_fraction = number("min_fraction")?;
    if !(0.0..=1.0).contains(&min_fraction) {
        return Err(format!(
            "Spec-Datei {path}: 'early_stop.min_fraction' muss in [0, 1] liegen, ist {min_fraction}"
        ));
    }
    let min_lead = number("min_lead")?;
    if !(min_lead.is_finite() && min_lead > 0.0) {
        return Err(format!("Spec-Datei {path}: 'early_stop.min_lead' muss > 0 sein, ist {min_lead}"));
    }
    Ok(Some(EarlyStopConfig { min_fraction, min_lead }))
}

/// Ein Pruefpunkt im Beobachtungsmodus, bis zum Suchende gehalten.
struct Checkpoint {
    point: &'static str,
    used: u32,
    living: usize,
    best: usize,
    lead: f64,
    best_alive: bool,
    policy: Vec<f64>,
    children: usize,
}

#[derive(Default)]
struct Observer {
    path: String,
    checkpoints: Vec<Checkpoint>,
    stage_start: u32,
    stage_extra: u32,
    /// Zwischenstaende des ersten Finalisten: (Besuch in der Stufe, Besuche, Wertsumme).
    snapshots: Vec<(u32, u32, f64)>,
}

/// Zustand einer Wurzelsuche.
pub(super) struct EarlyStop {
    rule: Option<EarlyStopConfig>,
    observer: Option<Observer>,
    sims: u32,
    drawn: usize,
    stopped: bool,
    /// Stand des Simulationszaehlers beim Suchbeginn, nur fuer die Schlusszeile.
    executed_before: u64,
}

impl EarlyStop {
    pub(super) fn new(search_config: &SearchConfig, sims: u32, drawn: usize) -> Self {
        let observer = observe_path().map(|path| Observer { path, ..Observer::default() });
        // Beobachten hat Vorrang. Bei k > 1 Welten entscheidet die gemittelte Politik, nicht ein Baum.
        let rule = search_config
            .early_stop
            .filter(|_| observer.is_none() && num_determinizations() <= 1);
        Self { rule, observer, sims, drawn, stopped: false, executed_before: search_simulations_executed() }
    }

    pub(super) fn stopped(&self) -> bool {
        self.stopped
    }

    /// Beginn einer Halving-Stufe. Rueckgabe: Besuche je Kandidat am Stueck (`extra` = Bestand).
    pub(super) fn begin_stage(&mut self, living: usize, extra: u32, used: u32) -> u32 {
        if let Some(o) = self.observer.as_mut() {
            o.stage_start = used;
            o.stage_extra = if living == 2 { extra } else { 0 };
            o.snapshots.clear();
        }
        if self.rule.is_some() && living == 2 {
            extra.div_ceil(FINAL_STAGE_CHUNKS).max(1)
        } else {
            extra
        }
    }

    /// Nur Beobachtung: in der Zwei-Kandidaten-Stufe laeuft erst A, dann B. Der Stand "beide k Besuche" wird
    /// nachgestellt, indem A kurz auf seinen Zwischenstand gesetzt und danach wiederhergestellt wird.
    pub(super) fn observe_visit(
        &mut self,
        nodes: &mut [Node],
        candidate_node: &[Option<usize>],
        current: &[usize],
        used: u32,
    ) {
        let Some(o) = self.observer.as_mut() else { return };
        let extra = o.stage_extra;
        if extra == 0 || current.len() != 2 {
            return;
        }
        let (Some(a), Some(b)) = (candidate_node[current[0]], candidate_node[current[1]]) else { return };
        let chunk = extra.div_ceil(FINAL_STAGE_CHUNKS).max(1);
        let position = used - o.stage_start;
        if position <= extra {
            if position % chunk == 0 && position < extra {
                o.snapshots.push((position, nodes[a].visits, nodes[a].value));
            }
            return;
        }
        let k = position - extra;
        if k % chunk != 0 || k >= extra {
            return;
        }
        let Some(&(_, visits, value)) = o.snapshots.iter().find(|s| s.0 == k) else { return };
        if visits != nodes[b].visits {
            return;
        }
        let saved = (nodes[a].visits, nodes[a].value);
        nodes[a].visits = visits;
        nodes[a].value = value;
        let at = o.stage_start + 2 * k;
        if let Some(c) = checkpoint(nodes, candidate_node, current, "final_pair", at) {
            o.checkpoints.push(c);
        }
        nodes[a].visits = saved.0;
        nodes[a].value = saved.1;
    }

    /// Pruefpunkt an einer Stelle mit gleichen Besuchszahlen. Ohne Regel und Beobachtung sofort zurueck.
    pub(super) fn check(&mut self, nodes: &[Node], candidate_node: &[Option<usize>], current: &[usize], used: u32) {
        if self.stopped || used >= self.sims || (self.rule.is_none() && self.observer.is_none()) {
            return;
        }
        let Some(c) = checkpoint(nodes, candidate_node, current, "stage", used) else { return };
        if let Some(rule) = self.rule {
            if f64::from(used) >= rule.min_fraction * f64::from(self.sims) && c.best_alive && c.lead >= rule.min_lead {
                self.stopped = true;
                #[cfg(test)]
                LAST_STOP.with(|s| s.set(Some((c.best, used))));
            }
        }
        if let Some(o) = self.observer.as_mut() {
            o.checkpoints.push(c);
        }
    }

    /// Nur ein Wurzelkandidat: nichts zu vergleichen, Ende ab der Mindestmenge. Beobachtet wird bei 1/4, 1/2, 3/4.
    pub(super) fn single_visit(&mut self, nodes: &[Node], candidate_node: &[Option<usize>], used: u32) {
        if used >= self.sims || (self.rule.is_none() && self.observer.is_none()) {
            return;
        }
        let visited = candidate_node[0].is_some_and(|cid| nodes[cid].visits > 0);
        if let Some(rule) = self.rule {
            if visited && f64::from(used) >= rule.min_fraction * f64::from(self.sims) {
                self.stopped = true;
                #[cfg(test)]
                LAST_STOP.with(|s| s.set(candidate_node[0].map(|cid| (cid, used))));
            }
        }
        let sims = self.sims;
        if let Some(o) = self.observer.as_mut() {
            if (1..4).any(|q| used == (sims.saturating_mul(q)).div_ceil(4)) {
                o.checkpoints.extend(checkpoint(nodes, candidate_node, &[0], "single", used));
            }
        }
    }

    /// Suchende: schreibt im Beobachtungsmodus alle Zeilen dieser Suche in einem Zug. Liest nur.
    pub(super) fn finish(
        &self,
        nodes: &[Node],
        candidate_node: &[Option<usize>],
        current: &[usize],
        reused: bool,
    ) {
        let Some(o) = self.observer.as_ref() else { return };
        let final_choice = if reused {
            let survivors: Vec<usize> = current.iter().filter_map(|&ci| candidate_node[ci]).collect();
            gumbel_final_root_action_among(nodes, &survivors)
        } else {
            gumbel_final_root_action(nodes)
        };
        let final_policy = improved_policy(nodes, 0);
        let state = &nodes[0].state;
        let node_kind = node_kind_of(&drafting_actions(state)).name();
        let action = |cid: usize| nodes[cid].action.as_ref().map(|a| action_to_env_dict(state, a));
        static SEARCH_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let search = SEARCH_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let base = |point: &str, at: u32| {
            json!({
                "pid": std::process::id(), "search": search, "point": point, "round": state.round_number,
                "node_kind": node_kind, "budget": self.sims, "used": at,
                "fraction": f64::from(at) / f64::from(self.sims.max(1)), "candidates": self.drawn,
            })
        };
        let mut text = String::new();
        for c in &o.checkpoints {
            // KL(Ende || Pruefpunkt); `null`, wenn sich die Kinderliste seither geaendert hat.
            let kl = (c.children == nodes[0].children.len() && c.policy.len() == final_policy.len()).then(|| {
                final_policy
                    .iter()
                    .zip(&c.policy)
                    .filter(|pair| *pair.0 > 0.0)
                    .map(|(&p, &q)| p * (p / q.max(1e-12)).ln())
                    .sum::<f64>()
            });
            let mut line = base(c.point, c.used);
            line["living"] = json!(c.living);
            line["best"] = json!(action(c.best));
            line["lead"] = json!(c.lead.is_finite().then_some(c.lead));
            line["best_alive"] = json!(c.best_alive);
            line["same_as_final"] = json!(final_choice == Some(c.best));
            line["kl_final_vs_checkpoint"] = json!(kl);
            text.push_str(&format!("{line}\n"));
        }
        // Eine Schlusszeile je Suche, damit auch Suchen ohne Pruefpunkt in der Grundmenge stehen.
        let mut end = base("end", (search_simulations_executed() - self.executed_before) as u32);
        end["best"] = json!(final_choice.and_then(action));
        text.push_str(&format!("{end}\n"));
        append_lines(&o.path, &text);
    }
}

/// Liest einen Pruefpunkt, `None`, wenn die lebenden Kandidaten nicht alle gleich (und am haeufigsten) besucht sind.
fn checkpoint(
    nodes: &[Node],
    candidate_node: &[Option<usize>],
    current: &[usize],
    point: &'static str,
    used: u32,
) -> Option<Checkpoint> {
    let visits_of = |ci: usize| candidate_node[ci].map_or(0, |cid| nodes[cid].visits);
    let common = visits_of(*current.first()?);
    let max_n = nodes[0].children.iter().map(|&c| nodes[c].visits).max()?;
    if common == 0 || common != max_n || current.iter().any(|&ci| visits_of(ci) != common) {
        return None;
    }
    let best = gumbel_final_root_action(nodes)?;
    // Dieselbe Formel wie `gumbel_final_root_action`.
    let score = |cid: usize| {
        let q = nodes[cid].value / nodes[cid].visits as f64;
        (nodes[cid].prior as f64).max(1e-9).ln() + gumbel_sigma(q, max_n)
    };
    let second = nodes[0]
        .children
        .iter()
        .copied()
        .filter(|&c| c != best && nodes[c].visits == max_n)
        .map(score)
        .fold(f64::NEG_INFINITY, f64::max);
    Some(Checkpoint {
        point,
        used,
        living: current.len(),
        best,
        lead: score(best) - second,
        best_alive: current.iter().any(|&ci| candidate_node[ci] == Some(best)),
        policy: improved_policy(nodes, 0),
        children: nodes[0].children.len(),
    })
}

/// Zieldatei des Beobachtungsmodus, `None` = aus.
fn observe_path() -> Option<String> {
    #[cfg(test)]
    if let Some(path) = TEST_OBSERVE_PATH.with(|p| p.borrow().clone()) {
        return Some(path);
    }
    static PATH: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| std::env::var("MOSAIC_EARLY_STOP_OBSERVE").ok().filter(|p| !p.trim().is_empty()))
        .clone()
}

/// Haengt die Zeilen einer Suche an; die Sperre gilt je Suche, nicht je Simulation.
fn append_lines(path: &str, text: &str) {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| f.write_all(text.as_bytes()));
    if let Err(e) = written {
        static WARNED: std::sync::Once = std::sync::Once::new();
        WARNED.call_once(|| eprintln!("MOSAIC_EARLY_STOP_OBSERVE: {path} nicht schreibbar: {e}"));
    }
}

#[cfg(test)]
thread_local! {
    static TEST_OBSERVE_PATH: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    /// Letzter Abbruch dieses Threads: (bester Knoten laut Regel, verbrauchte Sims).
    static LAST_STOP: std::cell::Cell<Option<(usize, u32)>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    const SIMS: u32 = 128;

    fn net() -> Net {
        let path = crate::net::test_model_path("engine_test.onnx");
        Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!("{path:?}: {e}"))
    }

    fn states() -> Vec<GameState> {
        (1..=3u64).map(|seed| crate::round_transition::drive_to_round_start(seed, 2)).collect()
    }

    fn cfg(rule: Option<(f64, f64)>) -> SearchConfig {
        let early_stop = rule.map(|(min_fraction, min_lead)| EarlyStopConfig { min_fraction, min_lead });
        SearchConfig { early_stop, ..SearchConfig::from_env() }
    }

    /// Baum, naechste Zufallszahl und gelaufene Simulationen einer Suche.
    fn search(net: &Net, state: &GameState, config: &SearchConfig) -> (Vec<Node>, u64, u64) {
        let mut rng = StdRng::seed_from_u64(5);
        let before = search_simulations_executed();
        let nodes = build_gumbel_tree_inner(net, None, state, SIMS, false, &mut rng, None, false, config);
        (nodes, rng.random::<u64>(), search_simulations_executed() - before)
    }

    fn fingerprint(nodes: &[Node]) -> Vec<(Option<usize>, Option<Action>, u32, u64)> {
        nodes.iter().map(|n| (n.parent, n.action.clone(), n.visits, n.value.to_bits())).collect()
    }

    #[test]
    fn observe_mode_leaves_tree_and_rng_untouched() {
        let net = net();
        let path = std::env::temp_dir().join(format!("mosaic_early_stop_{}.jsonl", std::process::id()));
        std::fs::remove_file(&path).ok();
        for state in states() {
            let (off, off_rng, off_sims) = search(&net, &state, &cfg(None));
            TEST_OBSERVE_PATH.with(|p| *p.borrow_mut() = Some(path.to_str().unwrap().to_string()));
            // Auch mit gesetzter Regel laeuft die Suche beim Beobachten voll.
            let (seen, seen_rng, seen_sims) = search(&net, &state, &cfg(Some((0.0, 1e-9))));
            TEST_OBSERVE_PATH.with(|p| *p.borrow_mut() = None);
            assert_eq!(fingerprint(&off), fingerprint(&seen));
            assert_eq!((off_rng, off_sims), (seen_rng, seen_sims));
        }
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).ok();
        let lines: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lines.iter().filter(|l| l["point"] == "end").count(), 3);
        assert!(lines.iter().any(|l| l["point"] != "end"), "mindestens ein Pruefpunkt");
    }

    #[test]
    fn stop_keeps_the_move_the_rule_saw() {
        let net = net();
        let mut stops = 0;
        for state in states() {
            LAST_STOP.with(|s| s.set(None));
            let (nodes, _, executed) = search(&net, &state, &cfg(Some((0.25, 1e-9))));
            let Some((best, used)) = LAST_STOP.with(|s| s.get()) else { continue };
            stops += 1;
            assert_eq!(executed, u64::from(used));
            assert!(used < SIMS && f64::from(used) >= 0.25 * f64::from(SIMS));
            assert_eq!(gumbel_final_root_action(&nodes), Some(best));
        }
        assert!(stops > 0, "Testaufbau: kein einziger Abbruch");
    }

    #[test]
    fn no_stop_before_min_fraction() {
        let net = net();
        for state in states() {
            let (_, _, executed) = search(&net, &state, &cfg(Some((1.0, 1e-9))));
            assert_eq!(executed, u64::from(SIMS));
            let (_, _, executed) = search(&net, &state, &cfg(Some((0.6, 1e-9))));
            assert!(f64::from(executed as u32) >= 0.6 * f64::from(SIMS));
        }
    }

    #[test]
    fn spec_field_is_validated() {
        let parse = |v: Value| parse_early_stop("x.json", Some(&v));
        assert_eq!(parse_early_stop("x.json", None), Ok(None));
        assert_eq!(
            parse(json!({"min_fraction": 0.5, "min_lead": 2.0})),
            Ok(Some(EarlyStopConfig { min_fraction: 0.5, min_lead: 2.0 }))
        );
        for bad in [
            json!(1),
            json!({}),
            json!({"min_fraction": 0.5}),
            json!({"min_lead": 1.0}),
            json!({"min_fraction": -0.1, "min_lead": 1.0}),
            json!({"min_fraction": 1.1, "min_lead": 1.0}),
            json!({"min_fraction": 0.5, "min_lead": 0.0}),
            json!({"min_fraction": 0.5, "min_lead": "1"}),
            json!({"min_fraction": 0.5, "min_lead": 1.0, "extra": 1}),
        ] {
            let err = parse(bad.clone()).expect_err(&bad.to_string());
            assert!(err.contains("early_stop"), "{err}");
        }
    }
}
