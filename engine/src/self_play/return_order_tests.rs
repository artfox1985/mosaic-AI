// ── Rueckgabe-Reihenfolge (PREREG_dome_return_order.md par.4) ────────────────
use super::*;
use crate::dome::{DomeSpace, DomeTile};
use crate::tile::TileColor;

/// Platte mit drei Normalfeldern einer Farbe und einem vierten Feld
/// (`special = true` -> Spezialfeld, sonst Jokerfeld) -- genau der Aufbau
/// der echten Platten (`dome.rs::build_dome_tile_pool`: 3 Normal + 1
/// Sonderfeld).
fn tile(id: usize, color: TileColor, special: bool) -> DomeTile {
    let sonder = if special { DomeSpace::special() } else { DomeSpace::wild() };
    DomeTile::new(
        id,
        vec![
            DomeSpace::normal(color),
            DomeSpace::normal(color),
            DomeSpace::normal(color),
            sonder,
        ],
        if special { 3 } else { 0 },
    )
}

/// Zustand mit gefuelltem `pending_stack_draw` und EINER gebundenen
/// Musterreihe des Spielers am Zug.
fn state_with_draw(drawn: Vec<DomeTile>, bound_color: TileColor) -> GameState {
    let mut rng = StdRng::seed_from_u64(11);
    let mut game = Game::start(["A".into(), "B".into()], 0, vec![0, 1, 2], &mut rng);
    for p in game.state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    let pi = game.state.current_player;
    // Reihe 2 (Index 1) auf `bound_color` binden, noch nicht voll.
    game.state.players[pi].pattern_lines[1].add_tiles(&[bound_color]);
    game.state.pending_stack_draw = drawn;
    game.state
}

/// (c) Der Permutations-Helfer: drei Platten -> genau sechs VERSCHIEDENE
/// Reihenfolgen, eine Platte -> genau eine. Die erste ist immer die
/// Eingabe- (= Zieh-)Reihenfolge, worauf die Gleichstandsregel baut.
#[test]
fn order_permutations_counts_and_starts_with_the_draw_order() {
    let three = order_permutations(&[7, 8, 9]);
    assert_eq!(three.len(), 6, "3! = 6 Reihenfolgen");
    assert_eq!(three[0], vec![7, 8, 9], "erste Reihenfolge = Ziehreihenfolge");
    let mut seen: Vec<Vec<usize>> = three.clone();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 6, "alle sechs muessen verschieden sein");
    assert_eq!(order_permutations(&[7]), vec![vec![7]], "1! = 1");
    assert_eq!(order_permutations(&[]), vec![Vec::<usize>::new()], "0! = 1");
    // Der Deckel: mehr als RETURN_ORDER_MAX_PERMUTED Restplatten
    // permutieren nur den Kopf, der Schwanz bleibt in Ziehreihenfolge.
    let capped = return_order_candidates(&[1, 2, 3, 4, 5]);
    assert_eq!(capped.len(), 6, "hoechstens 3! Kandidaten");
    assert!(capped.iter().all(|c| c[3..] == [4, 5]), "Schwanz bleibt stehen");
    assert_eq!(capped[0], vec![1, 2, 3, 4, 5], "Kandidat 0 = Ziehreihenfolge");
}

/// Gleichstands-Helfer (der einzige Teil von Modus 1, der ohne Netz
/// pruefbar ist): groesster Wert gewinnt, bei Gleichstand der ERSTE
/// Kandidat -- und Kandidat 0 ist die Ziehreihenfolge.
#[test]
fn best_scored_index_prefers_the_first_candidate_on_a_tie() {
    assert_eq!(best_scored_index(&[0.5, 0.5, 0.5]), 0, "Gleichstand -> Ziehreihenfolge");
    assert_eq!(best_scored_index(&[0.5, 0.9, 0.7]), 1);
    assert_eq!(best_scored_index(&[0.9, 0.9, 0.2]), 0, "erster der beiden Besten");
    assert_eq!(best_scored_index(&[]), 0);
    assert_eq!(best_scored_index(&[0.1, f64::NAN]), 0, "NaN ueberholt nie");
    assert_eq!(
        best_scored_index(&[f64::NAN, 0.1]),
        0,
        "NaN an Position 0 -> Ziehreihenfolge bleibt (sicherer Rueckfall)"
    );
    // Ein ausgefallener Kandidat traegt NEG_INFINITY und kann nie gewinnen.
    assert_eq!(best_scored_index(&[f64::NEG_INFINITY, 0.4]), 1);
}

/// (a) Modus 0 gibt exakt die Ziehreihenfolge zurueck -- fuer jede
/// Kombination aus Restplatten. Das ist die Bitidentitaets-Zusage aus
/// par.4: kein Klon, kein Netzaufruf, keine Zufallszahl.
/// Dazu, als Block: Modus 1 ohne Netz faellt auf dieselbe Ziehreihenfolge zurueck.
#[test]
fn mode_zero_returns_the_draw_order() {
    let drawn = vec![
        tile(101, TileColor::Blau, false),
        tile(102, TileColor::Rot, true),
        tile(103, TileColor::Gelb, false),
    ];
    let state = state_with_draw(drawn, TileColor::Gelb);
    let (sr, sc) = state.players[state.current_player].dome_grid.empty_slots()[0];
    for chosen in [101usize, 102, 103] {
        let want: Vec<usize> = state
            .pending_stack_draw
            .iter()
            .filter(|t| t.tile_id != chosen)
            .map(|t| t.tile_id)
            .collect();
        assert_eq!(
            choose_return_order(&state, chosen, sr, sc, 0, 0, None),
            want,
            "Modus 0 muss die Ziehreihenfolge liefern (chosen={chosen})"
        );
    }

    // Ohne Netz faellt Modus 1 auf die Ziehreihenfolge zurueck (statt eine
    // Partie zu reissen) -- das ist der Pfad der netzlosen Aufrufer.
    {
        let drawn = vec![
            tile(301, TileColor::Rot, false),
            tile(302, TileColor::Blau, false),
            tile(303, TileColor::Gelb, false),
        ];
        let state = state_with_draw(drawn, TileColor::Gelb);
        let (sr, sc) = state.players[state.current_player].dome_grid.empty_slots()[0];
        assert_eq!(choose_return_order(&state, 301, sr, sc, 0, 1, None), vec![302, 303]);
    }
}

/// (b) Modus 2 an einem konstruierten Zustand mit ZWEI Restplatten, von
/// denen eine offensichtlich passt: der Rueckleger sammelt Gelb, also
/// bedienen die drei Gelb-Felder der einen Platte seine offene
/// Musterreihe, die Blau-Felder der anderen nicht. Die passende muss
/// OBEN liegen, und oben ist Position 0 (game.rs:187 zieht per
/// `remove(0)`, game.rs:290 legt per `push` ans Ende -- innerhalb des
/// Blocks kommt `return_order[0]` also zuerst wieder).
/// Dazu, als Block: die Handregel selbst (`return_order_tile_score`).
#[test]
fn mode_two_puts_the_matching_tile_on_top() {
    // Ziehreihenfolge bewusst UNGUENSTIG: die passende Platte kommt als
    // letzte, Modus 2 muss sie nach vorne ziehen.
    let drawn = vec![
        tile(201, TileColor::Rot, false),  // behalten
        tile(202, TileColor::Blau, false), // passt nicht (keine Blau-Reihe)
        tile(203, TileColor::Gelb, false), // passt (Reihe auf Gelb gebunden)
    ];
    let state = state_with_draw(drawn, TileColor::Gelb);
    let (sr, sc) = state.players[state.current_player].dome_grid.empty_slots()[0];
    assert_eq!(
        choose_return_order(&state, 201, sr, sc, 0, 2, None),
        vec![203, 202],
        "die passende Platte gehoert an Position 0 (= kommt zuerst wieder)"
    );
    // Gegenprobe: ist die Reihe auf BLAU gebunden, dreht sich die
    // Rangfolge -- und die Ziehreihenfolge bleibt stehen.
    let drawn = vec![
        tile(201, TileColor::Rot, false),
        tile(202, TileColor::Blau, false),
        tile(203, TileColor::Gelb, false),
    ];
    let state = state_with_draw(drawn, TileColor::Blau);
    assert_eq!(
        choose_return_order(&state, 201, sr, sc, 0, 2, None),
        vec![202, 203],
        "jetzt passt die erste Platte -- Ziehreihenfolge bleibt"
    );

    // Die Handregel selbst: Spezialfeld zaehlt 2, Jokerfeld 1, ein
    // Normalfeld nur bei gebundener Musterreihe derselben Farbe.
    {
        let state = state_with_draw(Vec::new(), TileColor::Gelb);
        let pi = state.current_player;
        // 3x Gelb (Treffer) + Spezialfeld = 3 + 2.
        assert_eq!(return_order_tile_score(&state, pi, &tile(1, TileColor::Gelb, true)), 5);
        // 3x Gelb (Treffer) + Jokerfeld = 3 + 1.
        assert_eq!(return_order_tile_score(&state, pi, &tile(2, TileColor::Gelb, false)), 4);
        // 3x Blau (kein Treffer) + Jokerfeld = 0 + 1.
        assert_eq!(return_order_tile_score(&state, pi, &tile(3, TileColor::Blau, false)), 1);
    }
}
