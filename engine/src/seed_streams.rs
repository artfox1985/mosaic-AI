//! Seed-Ableitung und Stromindizes (aus `shaping.rs` ausgelagert, reine Verschiebung, 2026-12-20,
//! `docs/test_review_2026-12-19/dead_arm_removal_plan.md` Schritt 3): `game_weight_from_seed` bestimmt als
//! Hash die Seitenwahl von Dome-Dice und Tau-Tiebreak, `derive_search_seed` und die Stromindizes trennen
//! den Such-RNG von der Partie. Kein Shaping-Begriff; die Datei bleibt, wenn `shaping.rs` zurueckgebaut wird.

/// Deterministische Ableitung des Partiegewichts aus dem Partie-Seed.
///
/// Reproduzierbar (kein Zufall zur Laufzeit -- dieselbe Partie ergibt dasselbe
/// Gewicht), gleichverteilt in `[0, max]`. Die Mischung ist der
/// SplitMix64-Finalizer; er wird gebraucht, weil aufeinanderfolgende Partie-Seeds
/// im Self-Play sich oft nur in den unteren Bits unterscheiden und eine rohe
/// Modulo-Bildung dann eine Treppe statt einer Streuung ergaebe.
pub fn game_weight_from_seed(seed: u64, max: f64) -> f64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    max * ((z % 1_000_000) as f64 / 999_999.0)
}

/// PREREG_search_rng_split.md: Such-RNG von der Partie trennen. Leitet einen
/// EIGENEN, deterministischen Seed fuer EINE Such-/Entscheidungs-Episode aus
/// `(game_seed, move_index)` ab -- Praezedenz `game_weight_from_seed` oben
/// (gleicher SplitMix64-Finalizer), hier zweistufig, weil ZWEI Eingaben statt
/// einer gemischt werden muessen: erst `game_seed` durch den Finalizer, dann
/// `move_index` addiert und NOCHMAL durch den Finalizer -- eine simple
/// Summe/XOR beider Werte waere bei benachbarten `move_index`-Werten
/// (0,1,2,...) nur eine Treppe in den unteren Bits, keine echte Streuung.
///
/// Aufrufer (self_play.rs/py.rs, siehe dortige Kommentare) bauen daraus
/// `StdRng::seed_from_u64(derive_search_seed(...))` und geben DIESE Instanz
/// an die Suche/Entscheidungs-Sampling weiter -- NICHT mehr den echten
/// Partie-RNG. Der Partie-RNG selbst wird dadurch nur noch durch ECHTE
/// Spielzustands-Ereignisse (`Game::start`, `Bag::refill_from_tower` über
/// `apply_tiling`s `EndTiling`) verbraucht, deren Haeufigkeit NICHT von der
/// Suchtiefe (sims) abhaengt -- das ist der Kern des Schnitts (Prereg §2/§5).
pub fn derive_search_seed(game_seed: u64, move_index: u64) -> u64 {
    let mut z = game_seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    z = z.wrapping_add(move_index.wrapping_add(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    z
}

// ── Stromindizes der Startsetzung (PREREG_search_rng_split.md) ───────────────
//
// Beide sind `move_index`-Argumente fuer `derive_search_seed` und liegen
// ABSICHTLICH weit oberhalb jedes Zaehlers, den eine Partie erreichen kann.
// Die Zaehler, die sonst in `derive_search_seed` gehen, sind der
// Alle-Schritte-Zaehler `steps` (`unified_game_loop`, `seed_from_steps == true`;
// der Haenger-Schutz bricht bei 100_000 ab) und der Halbzug-Zaehler
// `move_number` (1-basiert, dieselbe Groessenordnung). Beide bleiben um mehr
// als neun Zehnerpotenzen unter 2^40 -- eine Kollision ist damit nicht
// unwahrscheinlich, sondern unmoeglich.
//
// EINE Stelle fuer beide Konstanten, weil sie von drei Modulen gelesen werden
// (self_play.rs Arena-, Self-Play- und Heuristik-Schleife, referee.rs
// in-process UND Worker-Protokoll). Zwei Kopien waeren zwei Gelegenheiten,
// den in-process- und den Worker-Pfad auf verschiedene Stroeme zu setzen --
// und genau deren Byte-Gleichheit ist der Kernbeweis von
// PREREG_agent_encapsulation.md par.8b.

/// Stromindex der Startsetzungs-STREUUNG von Platte und Rotation
/// (`MOSAIC_START_TILE_RANDOM_P0/P1`, PREREG_start_dome_choice.md par.9a):
/// ein Summand je Spieler, `START_TILE_STREAM + pi`.
///
/// NICHT betroffen ist die Streuung des SLOTS (`MOSAIC_START_SLOT_RANDOM_P`):
/// die zieht per Entwurf aus dem Partie-RNG (par.9b), damit sie je Partie
/// reproduzierbar bleibt.
pub const START_TILE_STREAM: u64 = 1 << 40;

/// Stromindex der Startsetzungs-SUCHE (`MOSAIC_START_BY_SEARCH`,
/// PREREG_start_dome_choice.md par.9c): ein Summand je Setzung,
/// `START_SEARCH_STREAM + start_step`. `start_step` ist 0 fuer die erste und
/// 1 fuer die zweite Setzung (der Nicht-Starter legt zuerst) -- dieselbe
/// Schritt-Konvention wie im Referee.
///
/// WARUM ein eigener Strom und nicht `steps` 0/1 direkt: bei
/// `seed_from_steps == false` zaehlt die Drafting-Suche mit `move_number` ab 1,
/// und dann bekaemen die zweite Startsetzung und der erste Drafting-Entscheid
/// denselben Seed. Zu [`START_TILE_STREAM`] ist der Abstand konstruktiv:
/// dessen groesster Index ist 2^40 + 1, und dieser Strom addiert hoechstens 1
/// auf 2^41.
pub const START_SEARCH_STREAM: u64 = 1 << 41;
