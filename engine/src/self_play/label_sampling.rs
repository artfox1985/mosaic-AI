//! Etikett-Stichproben (rtv, Bootstrap) und ihre RNG-Trennung (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Rundenuebergangs-Label-Konfiguration (rtv/bootstrap) der vereinheitlichten
/// Schleife -- `Some` NUR in den Self-Play-Pfaden mit Netz (`play_one_game`
/// mit `net: Some(..)`, `play_net_self_play_game`). `profiled` schaltet die
/// Task-#80/#81-Kostenkategorien zu (nur der Produktionspfad hatte sie).
pub(super) struct LabelSamplingConfig<'n> {
    pub(super) net: &'n Net,
    pub(super) record_rtv: bool,
    pub(super) profiled: bool,
}

// ── #13: eigener Zufallsstrom fuer das Label-Sampling ────────────────────────
//
// ANLASS (`evaluations/review/code_review_2026-09-26_verification.md` #13):
// rtv- und Bootstrap-Labels zogen aus dem PARTIE-`rng`. Ihre Schleifen haben
// Wanduhr-Deckel (`round_transition.rs::sample_round_transition_value`,
// `round_transition_deep.rs`), und die "ehrlichen Deckel" machen zwar den
// WERT bei Feuern deterministisch, nicht aber die ANZAHL der gezogenen
// Zufallszahlen. Danach treibt derselbe `rng` den `EndTiling`-Refill der
// naechsten Runde: feuert ein Deckel (Nebenlast, Drosselung), wird die Partie
// ab Runde 2 eine andere. Mechanismus am Code belegt (Review #13), die
// Wirkung ist Herleitung.
//
// FIX: hinter `MOSAIC_LABEL_RNG_SPLIT` zieht das Label-Sampling aus einem
// EIGENEN, aus dem Partie-Seed abgeleiteten Strom (Muster
// `PREREG_search_rng_split.md`: `derive_search_seed(game_seed ^ DISTINGUISHER,
// counter)`). Je Runde und je Label-Art ein frischer Strom -- auch ein
// feuernder rtv-Deckel verschiebt so die Bootstrap-Ziehung derselben Runde
// nicht. Der Partie-`rng` sieht bei aktivem Knopf KEINE Label-Ziehung mehr;
// sein Verbrauch haengt damit nicht mehr an der Wanduhr.
//
// DEFAULT AUS = BYTE-IDENTISCH: ohne Knopf laufen exakt dieselben Aufrufe mit
// demselben `rng` wie vorher (die Helfer unten sind reine Auszuege). Mit Knopf
// aendern sich die Self-Play-Bytes (andere Label-Stichproben UND ein anderer
// Refill-Strom ab Runde 2), darum Knopf statt stiller Umstellung.

/// Stromindex des Label-Samplings. EIGENER Wert, gegen alle Distinguisher im
/// Baum gegrept (Stand 2026-09-26: `RETURN_ORDER_SEED_DISTINGUISHER`,
/// `RETURN_ORDER_NODE_SEED_DISTINGUISHER`, `DEVIATE_SEED_DISTINGUISHER`,
/// `EXCURSION_SEED_DISTINGUISHER`, die lokale Konstante in
/// `asym_preference_side`, `net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER`,
/// `round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER`,
/// `tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER` sowie die kurzen XOR-Werte
/// `0x5EED`/`0xBEEF` in `round_transition.rs` und `0xDEB0_6DEB_06DE_B06D` in
/// `py.rs`). Bewacht von `label_seed_distinguisher_is_unique`.
pub(super) const LABEL_SEED_DISTINGUISHER: u64 = 0x1ABE_15A3_5EED_C0DE;

/// Label-Art im Zaehler-Argument: rtv und Bootstrap bekommen je Runde
/// getrennte Stroeme (`counter = runde * LABEL_STREAMS_PER_ROUND + art`).
pub(super) const LABEL_STREAM_RTV: u64 = 0;
pub(super) const LABEL_STREAM_BOOTSTRAP: u64 = 1;
const LABEL_STREAMS_PER_ROUND: u64 = 2;

/// `MOSAIC_LABEL_RNG_SPLIT`: `"1"` schaltet den eigenen Label-Strom ein,
/// `"0"`/leer/ungesetzt aus, alles andere aus mit Warnung ([`read_flag01_env`],
/// Code-Review 2026-10-02 Befund 21; vorher schaltete JEDER nicht-leere Wert
/// ausser `"0"` ein). Default aus (= Bestand, byte-identisch).
/// Prozessweit gecacht (OnceLock): die Variable MUSS vor dem ersten Lesen
/// gesetzt sein, gleiche Regel wie `return_order_random_p`.
pub(crate) fn label_rng_split_enabled() -> bool {
    #[cfg(test)]
    if let Some(v) = LABEL_RNG_SPLIT_OVERRIDE.with(|c| c.get()) {
        return v;
    }
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_flag01_env("MOSAIC_LABEL_RNG_SPLIT", false))
}

#[cfg(test)]
thread_local! {
    /// Test-Override fuer [`label_rng_split_enabled`] -- thread-lokal, Muster
    /// `ROOT_CHILD_Q_OVERRIDE` (net_mcts.rs): die Exploiter-Tests (par.7) brauchen
    /// den Label-Strom AN, ohne die prozessweite OnceLock-Variable fuer alle
    /// parallelen Test-Threads festzulegen.
    static LABEL_RNG_SPLIT_OVERRIDE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Nur Tests: setzt (oder mit `None` loescht) den Label-Strom-Schalter fuer DIESEN Thread.
#[cfg(test)]
pub(crate) fn set_label_rng_split_for_test(v: Option<bool>) {
    LABEL_RNG_SPLIT_OVERRIDE.with(|c| c.set(v));
}

/// Der abgeleitete Label-Strom EINER Label-Ziehung (Runde `round`, Art
/// `stream`). Reine Funktion von `(game_seed, round, stream)`.
fn label_rng(game_seed: u64, round: u32, stream: u64) -> StdRng {
    StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ LABEL_SEED_DISTINGUISHER,
        (round as u64) * LABEL_STREAMS_PER_ROUND + stream,
    ))
}

/// `Some(strom)` bei aktivem Split, sonst `None` (dann nimmt der Aufrufer den
/// Partie-`rng`, Bestand). Bei `split = false` wird nichts abgeleitet.
pub(super) fn split_label_rng(split: bool, game_seed: u64, round: u32, stream: u64) -> Option<StdRng> {
    split.then(|| label_rng(game_seed, round, stream))
}

/// rtv-Label einer Runde -- reiner Auszug aus `unified_game_loop` (dieselben
/// Aufrufe, dieselbe Profiling-Klammer), damit er mit Partie- ODER Label-Strom
/// laufen kann.
pub(super) fn sample_rtv_label<R: Rng + ?Sized>(
    lbl: &LabelSamplingConfig<'_>,
    round_before: u32,
    pre: &crate::round_transition::PreChanceState,
    rng: &mut R,
) -> [f64; 2] {
    if lbl.profiled {
        crate::profiling::with_category(crate::profiling::Category::Rtv, || {
            crate::profiling::timed(crate::profiling::note_rtv_ns, || {
                sample_round_transition_for_round(round_before, pre, lbl.net, rng)
            })
        })
    } else {
        sample_round_transition_for_round(round_before, pre, lbl.net, rng)
    }
}

/// Bootstrap-Label einer Runde -- reiner Auszug wie [`sample_rtv_label`].
pub(super) fn sample_bootstrap_label<R: Rng + ?Sized>(
    lbl: &LabelSamplingConfig<'_>,
    pre: &crate::round_transition::PreChanceState,
    rng: &mut R,
) -> [f64; 2] {
    if lbl.profiled {
        crate::profiling::with_category(crate::profiling::Category::Bootstrap, || {
            crate::profiling::timed(crate::profiling::note_bootstrap_ns, || {
                crate::round_transition_deep::bootstrap_value_after_rounds(
                    pre, lbl.net,
                    crate::round_transition_deep::BOOTSTRAP_HORIZON_ROUNDS,
                    rng,
                )
            })
        })
    } else {
        crate::round_transition_deep::bootstrap_value_after_rounds(
            pre, lbl.net,
            crate::round_transition_deep::BOOTSTRAP_HORIZON_ROUNDS,
            rng,
        )
    }
}
