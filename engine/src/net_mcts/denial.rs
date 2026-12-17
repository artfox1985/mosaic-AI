//! Denial-Tiebreak, Farb-Denial-Sonde und Wahl des finalen Wurzelkinds (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

/// ε-Fenster des Denial-Tie-Breaks (PREREG_denial_tiebreak.md, Task E3) via
/// `MOSAIC_DENIAL_TIEBREAK_EPS` -- Default `0.0` = AUS = byte-identisches
/// Bestandsverhalten (`apply_denial_tiebreak`s Fruehausstieg liest diesen
/// Wert). Einmalig gelesen (OnceLock, #30-Muster, siehe `floor_shaping_
/// weight`/`gumbel_top_m_override` oben). ε liegt auf der completed-Q-Skala
/// ([0,1]-Gewinnwahrscheinlichkeit, siehe `completed_q_per_candidate`) --
/// KEINE separate Klemmung noetig, negative/absurd grosse Werte degenerieren
/// von selbst zu "nie ausserhalb des Fensters" bzw. "Fenster leer" in
/// `apply_denial_tiebreak_with`.
pub(super) fn denial_tiebreak_eps() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_DENIAL_TIEBREAK_EPS", 0.0))
}

/// z-Schwelle des E3b-Unsicherheits-Fensters (PREREG_denial_tiebreak.md,
/// Abschnitt "E3b" -- Nachfolger von E3, siehe dortiges ERGEBNIS) via
/// `MOSAIC_DENIAL_UNCERT_Z` -- Default `0.0` = AUS = byte-identisches
/// Bestandsverhalten (`apply_denial_tiebreak_uncert_with`s Fruehausstieg
/// liest diesen Wert, gleiches Muster wie `denial_tiebreak_eps` oben).
/// Einmalig gelesen (OnceLock, #30-Muster). `z` skaliert den Zwei-Anteils-
/// Standardfehler in `denial_uncert_qualifies` -- KEINE separate Klemmung
/// noetig (negative Werte degenerieren von selbst zu "Fenster nie erfuellt
/// ausser bei exakter Q-Gleichheit").
pub(super) fn denial_uncert_z() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_DENIAL_UNCERT_Z", 0.0))
}

/// Mindest-Besuchsanteil `f` des E3b-Besuchs-Gates (PREREG_denial_tiebreak.md,
/// Abschnitt "E3b") via `MOSAIC_DENIAL_MIN_VISIT_FRAC` -- Default `0,5`
/// (PREREG-Vorgabe). Nur wirksam, wenn `denial_uncert_z() > 0.0` (siehe
/// dortige Doku); gleiches OnceLock-Cache-Muster wie `denial_uncert_z`.
pub(super) fn denial_min_visit_frac() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_DENIAL_MIN_VISIT_FRAC", 0.5))
}

// ── PREREG_denial_tiebreak.md (Task E3): Denial-Tie-Break an der Wurzel ────
//
// Unter allen Wurzelkindern, deren completed-Q im ε-Fenster um das der
// `gumbel_final_root_action`-Basisaktion liegt (quasi-gleichwertige Züge),
// spielt die Suche stattdessen den Zug mit der NIEDRIGSTEN prognostizierten
// Gegner-Punktzahl (aus Wurzelspieler-Sicht). ε=0.0 (Default) => sofortiger
// Return der Basisaktion, kein zusätzlicher Vergleich, kein Netz-/RNG-
// Verbrauch -- byte-identisches Bestandsverhalten (gleiches Additiv-Muster
// wie `MOSAIC_FLOOR_SHAPING_W`/`MOSAIC_TAU_ARGMAX_FROM_MOVE`).

static DENIAL_TIEBREAK_FIRED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static DENIAL_TIEBREAK_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Zaehlt eine Denial-Tie-Break-Auswertung -- nur erreicht, wenn `ε>0` UND
/// das Netz einen `opp_points`-Kopf hat (siehe `apply_denial_tiebreak_with`s
/// Fruehausstiege; bei `ε=0`/Legacy-Netz bleiben BEIDE Zaehler unveraendert,
/// keine "leere" Buchung). `fired`: true, wenn tatsaechlich eine ANDERE
/// Aktion als die Gumbel-Basisaktion gewaehlt wurde. Billiges Debug-
/// Instrument fuer die PREREG-Messgroesse "Anteil getauschter Zuege" -- zwei
/// `AtomicU64`, `Ordering::Relaxed` (keine kausale Abhaengigkeit anderer
/// Zustandsaenderungen an diesem Zaehler, gleiches Muster wie
/// `profiling.rs`s Zaehler-Paare).
pub(super) fn note_denial_tiebreak(fired: bool) {
    DENIAL_TIEBREAK_TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if fired {
        DENIAL_TIEBREAK_FIRED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Snapshot `(fired, total)` der Denial-Tie-Break-Zaehler -- fuer die
/// Stichproben-Auswertung "wie oft feuert der Tie-Break" aus
/// PREREG_denial_tiebreak.md.
pub fn denial_tiebreak_stats() -> (u64, u64) {
    (
        DENIAL_TIEBREAK_FIRED.load(std::sync::atomic::Ordering::Relaxed),
        DENIAL_TIEBREAK_TOTAL.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// Setzt beide Denial-Tie-Break-Zaehler zurueck (Test-/Mess-Helfer, gleiches
/// Muster wie `profiling::reset_all`).
pub fn reset_denial_tiebreak_stats() {
    DENIAL_TIEBREAK_FIRED.store(0, std::sync::atomic::Ordering::Relaxed);
    DENIAL_TIEBREAK_TOTAL.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Perspektiv-Logik des Denial-Tie-Breaks (Implementierungsauftrag Punkt 2):
/// `Node::points_forecast`/`opp_points_forecast` sind IMMER ego-
/// perspektivisch bezüglich `nodes[cid].state.current_player` (siehe
/// `node_from_net_outputs`/Task #28), NICHT zwingend bezüglich des an der
/// WURZEL ziehenden Spielers `root_player` -- die meisten Aktionen wechseln
/// den Zieher (`GameState::switch_player`), manche mehrstufigen Aktionen
/// (z.B. `ChooseDrawStackSlot`, siehe `moves.rs`-Kommentar "über zwei
/// Spielerentscheidungen ... ohne switch_player()") NICHT. Zwei Fälle:
///   - Kind-Zieher == `root_player` (Zug wechselt NICHT): das Kind bewertet
///     mit seinem EIGENEN `points_forecast` weiterhin die Punkte von
///     `root_player` selbst -- der gesuchte GEGNER-Wert steckt in seinem
///     `opp_points_forecast`.
///   - Kind-Zieher == `1 - root_player` (Normalfall, Zug wechselt): das Kind
///     bewertet mit seinem EIGENEN `points_forecast` bereits die Punkte
///     SEINES Ziehers, also des WURZEL-GEGNERS -- direkt verwenden;
///     `opp_points_forecast` wäre hier fälschlich wieder `root_player`s
///     eigene Punkte.
/// `None`, wenn der jeweils benötigte Wert am Kind fehlt (sollte bei
/// vorhandenem `opp_points`-Kopf nicht vorkommen -- Aufrufer-Gating in
/// `apply_denial_tiebreak_with` prüft das netzweit an der Wurzel; hier
/// trotzdem defensiv `Option` statt `unwrap`).
pub(super) fn opp_points_forecast_from_root_perspective(nodes: &[Node], root_player: usize, cid: usize) -> Option<f64> {
    let child = &nodes[cid];
    let raw = if child.state.current_player == root_player {
        child.opp_points_forecast
    } else {
        child.points_forecast
    };
    raw.map(|v| v as f64)
}

/// Reiner Entscheidungskern des Denial-Tie-Breaks, OHNE Env-Var-Zugriff --
/// nimmt `eps` als Parameter statt ihn aus dem Prozess-weiten `OnceLock`-
/// Cache (`denial_tiebreak_eps()`) zu lesen (gleiches Trennungsmuster wie
/// `blended_leaf_win_prob`/`_with`), damit Tests das Fenster ohne die
/// "einmal pro Prozess gecacht"-Falle direkt durchspielen können.
///
/// Kandidatenmenge: NUR `nodes[0].children` (dieselbe Population, über die
/// bereits `gumbel_final_root_action` entscheidet) -- bewusst NICHT
/// `nodes[0].untried`: unbesuchte Kandidaten haben nie einen eigenen
/// `make_node`-Aufruf gesehen (kein `points_forecast`/`opp_points_forecast`
/// vorhanden) und teilen sich ohnehin alle denselben `v_mix`-Platzhalter
/// statt einer echten completed-Q-Schätzung (siehe `completed_q_per_
/// candidate`) -- kein "quasi-gleichwertiger Zug" im Sinne der PREREG. Ein
/// Einbezug würde IMMER den im PREREG als Fallback erlaubten Zusatz-Batch-
/// Forward erzwingen; da `baseline` (`gumbel_final_root_action`) ohnehin nie
/// aus `untried` kommt, bleibt die Tie-Break-Population konsistent zur
/// Baseline-Auswahl. KOSTEN dieser Funktion: NULL zusätzliche Netz-Forward-
/// Pässe -- jedes Wurzelkind hat seinen `points_forecast`/`opp_points_
/// forecast` bereits bei seiner eigenen `make_node`-Expansion berechnet
/// bekommen (siehe `node_from_net_outputs`), hier nur zusätzlich gelesen
/// statt (wie vorher) nach der Blattwert-Blendung verworfen.
pub(super) fn apply_denial_tiebreak_with(nodes: &[Node], baseline: usize, eps: f64) -> usize {
    if eps <= 0.0 {
        return baseline;
    }
    if nodes[0].opp_points_forecast.is_none() {
        warn_missing_opp_head_for_denial_tiebreak_once();
        return baseline;
    }
    let children = &nodes[0].children;
    if children.len() <= 1 {
        note_denial_tiebreak(false);
        return baseline;
    }
    let Some(baseline_pos) = children.iter().position(|&c| c == baseline) else {
        // Sollte nie vorkommen (`gumbel_final_root_action` waehlt IMMER aus
        // `nodes[0].children`) -- defensiv trotzdem unveraendert zurueck
        // statt zu paniken.
        return baseline;
    };
    let root_player = nodes[0].state.current_player;
    let cq = completed_q_per_candidate(nodes, 0);
    let best_q = cq[baseline_pos].1;
    let mut chosen_idx = baseline_pos;
    let mut chosen_opp = opp_points_forecast_from_root_perspective(nodes, root_player, baseline);
    for (i, &cid) in children.iter().enumerate() {
        if i == baseline_pos {
            continue;
        }
        if cq[i].1 < best_q - eps {
            continue; // ausserhalb des Aequivalenzfensters
        }
        let Some(opp) = opp_points_forecast_from_root_perspective(nodes, root_player, cid) else {
            continue;
        };
        if chosen_opp.is_none_or(|b| opp < b) {
            chosen_opp = Some(opp);
            chosen_idx = i;
        }
    }
    let chosen = children[chosen_idx];
    note_denial_tiebreak(chosen != baseline);
    chosen
}

// ── PREREG_denial_tiebreak.md, Abschnitt "E3b": Denial-Tie-Break mit
// UNSICHERHEITS-Fenster -- ersetzt E3s rohe ε-Q-Differenz (dort refutiert,
// siehe ERGEBNIS oben: der Suchsieger traegt Auswahl-Bias, Fenster-Nachbarn
// mit wenig Besuchen sind real oft schlechter als ε) durch ein besuchs-
// gewichtetes Aequivalenz-Kriterium. E3 (`MOSAIC_DENIAL_TIEBREAK_EPS`)
// bleibt UNVERAENDERT bestehen (Default AUS) -- E3b ist ein ZWEITER,
// alternativer Mechanismus an derselben Stelle, keine Ablösung im Code.

/// Reines E3b-Qualifikations-Kriterium (PREREG_denial_tiebreak.md, Abschnitt
/// "E3b"), OHNE Env-/Node-Zugriff -- direkt mit synthetischen Werten testbar
/// (gleiches Trennungsmuster wie `apply_denial_tiebreak_with`/`calibrate_
/// win_prob_with`). Kandidat `a` (`n_a` Besuche, completed-Q `q_a`) gilt als
/// gleichwertig zum Sieger `b` (`n_b`, `q_b`), wenn BEIDE Bedingungen halten:
///
/// 1. Besuchs-Gate: `n_a >= min_visit_frac * n_b` -- eliminiert die im
///    Sequential Halving frueh weggehalbierten Kandidaten (vergleichbare
///    Schaetzerqualitaet wie der Sieger).
/// 2. Unsicherheits-Fenster: `q_b - q_a <= z * SE`, mit dem Zwei-Anteils-
///    Standardfehler `SE = sqrt(Q_pool*(1-Q_pool)*(1/n_a+1/n_b))`,
///    `Q_pool = (q_a*n_a + q_b*n_b)/(n_a+n_b)` (defensiv auf `[0,1]`
///    geklemmt -- completed-Q ist eine Gewinnwahrscheinlichkeit und sollte
///    dort ohnehin liegen, der Clamp schuetzt nur vor Gleitkomma-
///    Ausreissern knapp ausserhalb der Grenzen).
///
/// Randfall `n_a<=0.0 || n_b<=0.0` (Division durch 0 in `1/n_a`/`1/n_b`
/// waere undefiniert) ODER `SE<=0.0` (Q_pool exakt auf `0`/`1` geklemmt --
/// bei gueltigen `[0,1]`-Q-Werten impliziert das ohnehin schon `q_a==q_b`,
/// der Test bleibt trotzdem als explizite Absicherung stehen): qualifiziert
/// dann NUR bei exakter Q-Gleichheit (PREREG: "behandle N=0/SE=0 sauber").
///
/// `z<=0.0` ist HIER bewusst NICHT gesondert behandelt (kein Early-Return) --
/// das AUS-Verhalten des Gesamt-Features lebt in `apply_denial_tiebreak_
/// uncert_with`s eigenem Fruehausstieg (byte-identisch + keine Zaehler-
/// Buchung), diese reine Funktion bleibt fuer JEDES `z` (auch `<=0`)
/// mathematisch wohldefiniert und direkt testbar.
pub(crate) fn denial_uncert_qualifies(n_a: f64, q_a: f64, n_b: f64, q_b: f64, z: f64, min_visit_frac: f64) -> bool {
    if n_a < min_visit_frac * n_b {
        return false;
    }
    if n_a <= 0.0 || n_b <= 0.0 {
        return q_a == q_b;
    }
    let q_pool = ((q_a * n_a + q_b * n_b) / (n_a + n_b)).clamp(0.0, 1.0);
    let se_sq = q_pool * (1.0 - q_pool) * (1.0 / n_a + 1.0 / n_b);
    if se_sq <= 0.0 {
        return q_a == q_b;
    }
    q_b - q_a <= z * se_sq.sqrt()
}

/// E3b-Variante von [`apply_denial_tiebreak_with`]: ersetzt dessen rohes
/// ε-Fenster durch `denial_uncert_qualifies` (Besuchs-Gate + Unsicherheits-
/// Fenster um die completed-Q-Differenz zum Sieger). Gleiches Trennungs-
/// muster: reiner Entscheidungskern, `z`/`min_visit_frac` als Parameter statt
/// aus den Env-Var-Caches gelesen. `z<=0.0` -> sofortiger Return der
/// Basisaktion, KEIN Vergleich, KEINE Zaehler-Buchung -- byte-identisches
/// Bestandsverhalten, exakt wie `apply_denial_tiebreak_with`s `eps<=0.0`-
/// Fruehausstieg. Kandidatenmenge/opp-Kopf-Gating/Perspektiven-Logik IDENTISCH
/// zu `apply_denial_tiebreak_with` (siehe dortige Kommentare fuer die
/// Begruendung, insbesondere warum NUR `nodes[0].children`, nicht `untried`,
/// betrachtet wird). Bucht DENSELBEN prozessweiten Debug-Zaehler
/// (`note_denial_tiebreak`/`denial_tiebreak_stats`) wie der E3-Pfad -- die
/// Feuerrate ist laut PREREG Stufe 1 das Entscheidungsinstrument fuer BEIDE
/// Mechanismen, und `apply_denial_tiebreak` stellt (Abbruch bei `eps>0 &&
/// z>0`) sicher, dass zu jedem Zeitpunkt hoechstens EINER der beiden Pfade
/// aktiv ist, ein gemeinsamer Zaehler also nie Ergebnisse zweier Mechanismen
/// vermischt.
pub(super) fn apply_denial_tiebreak_uncert_with(nodes: &[Node], baseline: usize, z: f64, min_visit_frac: f64) -> usize {
    if z <= 0.0 {
        return baseline;
    }
    if nodes[0].opp_points_forecast.is_none() {
        warn_missing_opp_head_for_denial_tiebreak_once();
        return baseline;
    }
    let children = &nodes[0].children;
    if children.len() <= 1 {
        note_denial_tiebreak(false);
        return baseline;
    }
    let Some(baseline_pos) = children.iter().position(|&c| c == baseline) else {
        // Siehe `apply_denial_tiebreak_with`-Kommentar: sollte nie vorkommen,
        // defensiv trotzdem unveraendert zurueck statt zu paniken.
        return baseline;
    };
    let root_player = nodes[0].state.current_player;
    let cq = completed_q_per_candidate(nodes, 0);
    let n_b = nodes[baseline].visits as f64;
    let q_b = cq[baseline_pos].1;
    let mut chosen_idx = baseline_pos;
    let mut chosen_opp = opp_points_forecast_from_root_perspective(nodes, root_player, baseline);
    for (i, &cid) in children.iter().enumerate() {
        if i == baseline_pos {
            continue;
        }
        let n_a = nodes[cid].visits as f64;
        let q_a = cq[i].1;
        if !denial_uncert_qualifies(n_a, q_a, n_b, q_b, z, min_visit_frac) {
            continue; // ausserhalb des Aequivalenzfensters oder zu wenig Besuche
        }
        let Some(opp) = opp_points_forecast_from_root_perspective(nodes, root_player, cid) else {
            continue;
        };
        if chosen_opp.is_none_or(|b| opp < b) {
            chosen_opp = Some(opp);
            chosen_idx = i;
        }
    }
    let chosen = children[chosen_idx];
    note_denial_tiebreak(chosen != baseline);
    chosen
}

/// Reine Guard-Funktion des E3/E3b-Konfigurationskonflikts (siehe
/// `apply_denial_tiebreak`), OHNE Env-Zugriff -- direkt mit synthetischen
/// `eps`/`z`-Werten testbar (`#[should_panic]`), damit der Panic-Pfad
/// geprueft werden kann, OHNE die echten, prozessweit gecachten
/// `denial_tiebreak_eps()`/`denial_uncert_z()`-OnceLocks anzufassen (die
/// duerfen in `cargo test`s gemeinsamem Testprozess NIE auf einen
/// Nicht-Default-Wert gesetzt werden, sonst wuerden alle anderen, parallel
/// laufenden Denial-Tie-Break-Tests kontaminiert).
pub(super) fn assert_denial_tiebreak_config_not_conflicting(eps: f64, z: f64) {
    if eps > 0.0 && z > 0.0 {
        panic!(
            "MOSAIC_DENIAL_TIEBREAK_EPS>0 ({eps}) UND MOSAIC_DENIAL_UNCERT_Z>0 ({z}) gleichzeitig \
             gesetzt -- zwei widerspruechliche Denial-Tie-Break-Aequivalenzdefinitionen (E3: rohes \
             Q-Fenster, refutiert; E3b: besuchsgewichtetes Unsicherheitsfenster, siehe \
             evaluations/PREREG_denial_tiebreak.md). Genau einen der beiden Env-Knoepfe setzen, \
             nicht beide."
        );
    }
}

/// Env-gelesener Wrapper von [`apply_denial_tiebreak_with`]/
/// [`apply_denial_tiebreak_uncert_with`] (produktiver Aufrufer:
/// `select_final_root_child`). Liest BEIDE Denial-Tie-Break-Env-Knoepfe (E3
/// `MOSAIC_DENIAL_TIEBREAK_EPS` und E3b `MOSAIC_DENIAL_UNCERT_Z`) und bricht
/// hart ab, wenn beide gleichzeitig `>0` sind (`assert_denial_tiebreak_
/// config_not_conflicting`) -- eine stille Praeferenz fuer einen der beiden
/// Mechanismen wuerde einen Nutzer glauben lassen, er teste E3, obwohl
/// tatsaechlich E3b greift (oder umgekehrt). Sonst: `z>0` -> E3b-Pfad
/// (`apply_denial_tiebreak_uncert_with`), sonst E3-Pfad
/// (`apply_denial_tiebreak_with`, inkl. dessen `eps<=0.0`-Fruehausstieg bei
/// beiden Default-Werten).
pub(super) fn apply_denial_tiebreak(nodes: &[Node], baseline: usize) -> usize {
    let eps = denial_tiebreak_eps();
    let z = denial_uncert_z();
    assert_denial_tiebreak_config_not_conflicting(eps, z);
    if z > 0.0 {
        apply_denial_tiebreak_uncert_with(nodes, baseline, z, denial_min_visit_frac())
    } else {
        apply_denial_tiebreak_with(nodes, baseline, eps)
    }
}

/// Dispatcht die finale Wurzel-Zugwahl auf `gumbel_final_root_action`
/// (Gumbel-Modus) oder `best_root_child` (PUCT), je nach `USE_GUMBEL_SEARCH`.
/// Der Denial-Tie-Break (`apply_denial_tiebreak`) wirkt NUR im Gumbel-Zweig
/// (PREREG_denial_tiebreak.md: "Wirkt bei der finalen Wurzelzug-Wahl der
/// Netz-Suche (Gumbel-Pfad)") -- der PUCT-Legacy-Zweig bleibt unangetastet.
/// Gemeinsame Stelle für ALLE Aufrufer der finalen Zugwahl (Self-Play über
/// `net_search_drafting_action`/`net_root_child_stats_and_policy`, Arena über
/// `net_search_drafting_action[_hybrid]`, GUI/Debug über
/// `net_search_with_tree[_from_nodes]`) -- eine einzige Änderungsstelle wirkt
/// dadurch überall dort, wo die tatsächlich gespielte Aktion aus dem
/// Suchergebnis bestimmt wird, OHNE `root_q`/`root_child_q`/die aufgezeich-
/// neten Policy-Targets zu berühren (die werden weiterhin unabhängig davon in
/// `net_root_child_stats_and_policy` aus `nodes`/`forest` gebaut, siehe
/// dortige Kommentare) -- exakt dasselbe Trennungsmuster wie beim τ-
/// Annealing (Commit 4c5db0e): reine Zugwahl, kein Trainingsziel-Einfluss.
pub(super) fn select_final_root_child(nodes: &[Node]) -> Option<usize> {
    if USE_GUMBEL_SEARCH {
        gumbel_final_root_action(nodes).map(|baseline| {
            // PREREG_opponent_disruption_v2.md §5.2: reiner ZAEHLMODUS, VOR
            // dem Tie-Break und ohne Einfluss auf dessen Eingaben oder auf
            // den Rueckgabewert -- die gespielte Aktion bleibt exakt
            // `apply_denial_tiebreak(...)`.
            color_denial_probe(nodes, baseline);
            apply_denial_tiebreak(nodes, baseline)
        })
    } else {
        best_root_child(nodes, &nodes[0].children)
    }
}

// ── PREREG_opponent_disruption_v2.md §5.2: Stoerfenster-Zaehlmodus ─────────
//
// Beantwortet OHNE Verhaltenseingriff die Vorfrage "wie oft tritt ueberhaupt
// ein Stoerfenster auf?": eine Wurzelentscheidung, in der ein nach dem
// E3b-Kriterium gleichwertiger Kandidat dem Gegner mehr von einer AKUT
// gebrauchten Farbe wegnimmt als der Suchsieger, ohne die eigene Strafleiste
// staerker zu fuellen. Der Zaehler laeuft, der Zug bleibt der Zug.
//
// Runde 5 erreicht diese Stelle im Bestand nie (`r5_solver_takes_over`
// kurzschliesst schon in `net_search_drafting_action`/
// `net_root_child_stats_and_policy`, dort kein Gumbel-Baum) -- PREREG §9.6
// Punkt 2, hier bewusst nicht noch einmal gegatet. AUSNAHME seit 2026-09-26:
// eine Seite mit `r5_net_solver = false` (`PREREG_r5_net_vs_solver.md`) sucht
// auch in Runde 5 mit dem Gumbel-Baum und zaehlt dann hier mit; der
// Zaehlmodus ist Default AUS.

static COLOR_DENIAL_PROBE_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static COLOR_DENIAL_PROBE_FENSTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static COLOR_DENIAL_PROBE_STOERBAR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// `z`-Schwelle des Zaehlmodus, `MOSAIC_COLOR_DENIAL_PROBE_Z` -- Default
/// `0.0` = AUS = kein Zaehlen, keine Kosten. BEWUSST getrennt von
/// `MOSAIC_DENIAL_UNCERT_Z`: dieser Knopf darf den E3b-Tie-Break NICHT
/// aktivieren (der wuerde das Spielverhalten aendern und die
/// Byte-Identitaets-Zusicherung brechen).
fn color_denial_probe_z() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_COLOR_DENIAL_PROBE_Z", 0.0))
}

/// Mindest-Besuchsanteil des Zaehlmodus, `MOSAIC_COLOR_DENIAL_PROBE_MIN_VISIT_FRAC`
/// -- Default `0,5` wie beim E3b-Vorbild (`denial_min_visit_frac`).
fn color_denial_probe_min_visit_frac() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_COLOR_DENIAL_PROBE_MIN_VISIT_FRAC", 0.5))
}

/// Snapshot `(total, fenster, stoerbar)` des Zaehlmodus.
/// `total` = ausgewertete Wurzelentscheidungen (inkl. Ein-Kandidaten-Faelle,
/// gleicher Nenner-Zuschnitt wie `denial_tiebreak_stats`),
/// `fenster` = davon mit >=1 gleichwertigem Nicht-Sieger,
/// `stoerbar` = davon mit >=1 gleichwertigem Kandidaten, der mehr stoert und
/// nicht mehr Strafleiste kostet.
pub fn color_denial_probe_stats() -> (u64, u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (
        COLOR_DENIAL_PROBE_TOTAL.load(Relaxed),
        COLOR_DENIAL_PROBE_FENSTER.load(Relaxed),
        COLOR_DENIAL_PROBE_STOERBAR.load(Relaxed),
    )
}

/// Setzt alle drei Zaehler zurueck (Muster `reset_denial_tiebreak_stats`).
pub fn reset_color_denial_probe_stats() {
    use std::sync::atomic::Ordering::Relaxed;
    COLOR_DENIAL_PROBE_TOTAL.store(0, Relaxed);
    COLOR_DENIAL_PROBE_FENSTER.store(0, Relaxed);
    COLOR_DENIAL_PROBE_STOERBAR.store(0, Relaxed);
}

/// Reiner Zaehlkern OHNE Env-Zugriff (Trennungsmuster wie
/// `apply_denial_tiebreak_with`/`denial_uncert_qualifies`) -- direkt mit
/// synthetischen `Node`-Vektoren testbar.
///
/// KEINE Rueckgabe, KEINE Mutation an `nodes`, kein RNG-Zugriff, kein
/// Netz-Forward: alle Eingaben (Besuche, completed-Q, Wurzelzustand) liegen
/// nach dem Baumbau bereits vor. Kandidatenmenge ausschliesslich
/// `nodes[0].children` -- identisch zu E3/E3b (siehe
/// `apply_denial_tiebreak_with`-Kommentar, warum nicht `untried`).
pub(super) fn color_denial_probe_with(nodes: &[Node], baseline: usize, z: f64, min_visit_frac: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    if z <= 0.0 {
        return; // AUS: kein Zaehlen, keine Kosten.
    }
    COLOR_DENIAL_PROBE_TOTAL.fetch_add(1, Relaxed);
    let children = &nodes[0].children;
    if children.len() <= 1 {
        return;
    }
    let Some(baseline_pos) = children.iter().position(|&c| c == baseline) else {
        return; // defensiv, wie im Tie-Break: nie beobachtet, nie paniken.
    };
    let root = &nodes[0].state;
    let cq = completed_q_per_candidate(nodes, 0);
    let n_b = nodes[baseline].visits as f64;
    let q_b = cq[baseline_pos].1;
    let bedarf = crate::provocation::opponent_demand_acute(root, root.current_player);
    // Der Basiszug selbst: nur Stein-Zuege tragen eine Farbe/Stueckzahl. Eine
    // Nicht-Stein-Basis (Kuppelwahl o.ae.) bekommt (0,0) -- dann kann jeder
    // stoerende Stein-Kandidat sie schlagen, was sachlich richtig ist.
    let (stoer_b, floor_b) = match nodes[baseline].action.as_ref() {
        Some(Action::Stone(m)) => crate::provocation::disruption_score(root, m, &bedarf),
        _ => (0, 0),
    };
    let mut fenster = false;
    let mut stoerbar = false;
    for (i, &cid) in children.iter().enumerate() {
        if i == baseline_pos {
            continue;
        }
        if !denial_uncert_qualifies(nodes[cid].visits as f64, cq[i].1, n_b, q_b, z, min_visit_frac) {
            continue; // ausserhalb des Aequivalenzfensters oder zu wenig Besuche
        }
        fenster = true;
        let Some(Action::Stone(m)) = nodes[cid].action.as_ref() else { continue };
        let (stoer_a, floor_a) = crate::provocation::disruption_score(root, m, &bedarf);
        if stoer_a > stoer_b && floor_a <= floor_b {
            stoerbar = true;
            break; // eine qualifizierte Alternative genuegt fuer die Rate
        }
    }
    if fenster {
        COLOR_DENIAL_PROBE_FENSTER.fetch_add(1, Relaxed);
    }
    if stoerbar {
        COLOR_DENIAL_PROBE_STOERBAR.fetch_add(1, Relaxed);
    }
}

/// Env-gelesener Wrapper von [`color_denial_probe_with`] (produktiver
/// Aufrufer: `select_final_root_child`).
pub(super) fn color_denial_probe(nodes: &[Node], baseline: usize) {
    let z = color_denial_probe_z();
    if z <= 0.0 {
        return; // Fruehausstieg VOR jedem weiteren Env-Lesen (Default-Kosten: ein f64-Vergleich).
    }
    color_denial_probe_with(nodes, baseline, z, color_denial_probe_min_visit_frac());
}
