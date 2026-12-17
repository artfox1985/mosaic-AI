//! Wirkung und Kosten der reparierten Regel
//! (`PREREG_stack_draw_reservation_rule.md`, STATUS "Reparatur der
//! Blindzieh-Stopp-Regel"). Netzfrei, konstruierte Bretter -- dieselben
//! wie in par.6b, damit die Zahlen nebeneinander stehen.
//!
//! Der Knopf wird per `set_var` im Test gesetzt; weil
//! `stack_draw_reservation()` seinen Wert in einem `OnceLock` festhaelt,
//! kann EIN Testlauf nur EINEN Arm sehen. Deshalb misst dieser Test nur
//! den Arm, der gerade eingestellt ist, und gibt ihn mit aus -- der
//! Vergleich entsteht aus zwei Laeufen, nicht aus einem.
use super::stack_draw_depth_probe::*;
use std::time::Instant;

#[test]
fn depth_and_cost_of_active_version() {
    let arm = if super::stack_draw_reservation() { "REPARIERT" } else { "BESTAND" };
    println!("\nArm: {arm}  (MOSAIC_STACK_DRAW_RESERVATION)");
    println!("{:<10}{:>12}{:>10}{:>14}", "Platten", "Spez. leer", "Tiefe", "Zeit je Zug");
    for (n_platten, n_gefuellt) in [(2usize, 2usize), (4, 2), (4, 4), (6, 6)] {
        let mut g = ziehbereites_spiel(vec![0, 4, 6], 42);
        let empty = brett_vorbereiten(&mut g, n_platten, n_gefuellt);
        let t0 = Instant::now();
        let (depth, _, _) = ziehtiefe(g);
        let dt = t0.elapsed();
        println!("{n_platten:<10}{empty:>12}{depth:>10}{:>13.1?}", dt);
    }
}
