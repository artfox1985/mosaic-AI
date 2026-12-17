//! Hänger-Schutz-Wallclocks und Spielschritt-Obergrenze (aus self_play.rs ausgelagert, reine Verschiebung).

/// Boden-Wallclock für den Hänger-Schutz, unabhängig von der Sim-Zahl – sehr
/// niedrige Sims (Tests, kleine Debug-Läufe) sollen trotzdem nie unter dieses
/// Minimum fallen.
const MIN_GAME_TIMEOUT_SECS: u64 = 30;

/// Hänger-Schutz-Wallclock für reine Heuristik-Partien (`play_one_game`,
/// `play_arena_game`), SKALIERT mit der tatsächlich verwendeten Sim-Zahl statt
/// eines fixen Werts – ein fixer Wert (früher 30s, kalibriert auf niedrige
/// Sim-Zahlen, "normal 1-4s") reißt bei jeder künftigen Erhöhung der Sims
/// wieder: bei 400 Sims plus den seit diesem Zyklus zusätzlichen
/// Blattbewertungskosten (Wertungsplatten-/Unplaceable-Penalty-Projektion pro
/// Knoten) wurden Partien vereinzelt vor Rundenende abgebrochen, scores/winner
/// sind dann kein echtes Endergebnis. Faktor 0.3s/Sim kalibriert so, dass bei
/// 400 Sims wie zuletzt 120s Puffer herauskommen.
pub(super) fn heuristic_game_timeout_secs(sims: u32) -> u64 {
    ((sims as u64 * 3) / 10).max(MIN_GAME_TIMEOUT_SECS)
}

/// Hänger-Schutz-Wallclock für netzbeteiligte Partien (`play_net_game`,
/// `play_net_vs_net_game`, `play_net_self_play_game`) – jede Simulation
/// braucht eine ONNX-Inferenz, das ist deutlich langsamer als reine
/// Heuristik-Suche, daher ein höherer Faktor pro Sim als bei
/// `heuristic_game_timeout_secs`. SKALIERT mit der Sim-Zahl aus demselben
/// Grund: bei 30s fix wurden Self-Play-Partien bei 400 Sims systematisch vor
/// Rundenende (Runde 3-4 von 5) abgeschnitten – die aufgezeichneten
/// scores/winner solcher Partien sind dann KEIN echtes Endergebnis
/// (Wertungsplatten werden nur bei Phase::End angewendet), was das gesamte
/// Punkte-Marge-Value-Target korrumpiert. Faktor 0.45s/Sim kalibriert so, dass
/// bei 400 Sims wie zuletzt 180s Puffer herauskommen.
pub(super) fn net_game_timeout_secs(sims: u32) -> u64 {
    ((sims as u64 * 9) / 20).max(MIN_GAME_TIMEOUT_SECS)
}

// ── Partie-Abbruch: Schrittlimit statt Wanduhr (STATUS "Partie-Zeitlimit
// ersetzen", Nutzer 2026-10-01) ─────────────────────────────────────────────
//
// Bis 2026-10-01 brach die Arena-Partie bei Wanduhr >= `net_game_timeout_secs`
// ab (bei 400 Sims 180 s) und ging OHNE Markierung mit dem Zwischenstand in
// die Wertung. Eine Wanduhr als Abbruchbedingung ist lastabhaengig: dieselbe
// Partie endet unter CPU-Nebenlast frueher als ohne, das Ergebnis haengt also
// an der Maschine statt am Seed. Neu:
//
//   1. Die EIGENTLICHE Abbruchbedingung ist ein deterministisches
//      Schrittlimit ([`MAX_GAME_STEPS`]) -- gleicher Seed, gleiche Partie,
//      gleicher Abbruchpunkt, unabhaengig von der Last.
//   2. Die Wanduhr bleibt nur als Haenger-Alarm: in den Arena-Pfaden
//      [`ARENA_HANG_ALARM_FACTOR`]-mal grosszuegiger als das alte Limit
//      ([`net_arena_hang_alarm_secs`], [`heuristic_arena_hang_alarm_secs`]).
//      Greift er, ist das Ergebnis als unvollstaendig markiert (`completed:
//      false`, `abort_reason: "hang_alarm"`) und `tools/paired_gating.py`
//      bricht den Lauf ab, statt die Partie zu werten.
//   3. Die Self-Play-Pfade behalten ihre bisherigen Wanduhr-Werte: dort sind
//      sie mit `EXTRA_GAME_TIMEOUT_SECS` bereits grosszuegig (Netz) bzw. bei
//      Heuristik-Partien ein Vielfaches der Normaldauer, jedes Ergebnis traegt
//      schon `completed`, und der praeemptive Watchdog
//      (`run_with_watchdog`, Deadline = alter Wert + `WATCHDOG_MARGIN_SECS`)
//      ist an genau diesen Wert gekoppelt -- ein groesserer Schleifen-Alarm
//      dort wuerde nie greifen, weil der Watchdog vorher abbricht.

/// Deterministisches Schrittlimit je Partie: Zahl der Schleifendurchlaeufe
/// (Startsetzung, Drafting-Entscheide inkl. der Zusatzknoten fuer Kuppel/
/// Rueckgabe, Tiling-Einzelschritte), also dieselbe Zaehlung wie das
/// Summary-Feld `steps` plus der eine Abschluss-Durchlauf.
///
/// Begruendung der Groesse, GEPRUEFT 2026-10-01: in allen 20
/// `evaluations/artifacts/ab_*.json` (v32/v33-Aera, 5.440 Partien,
/// Grundmenge Arena-Partien, Einheit `steps` je Partie) liegt `steps` zwischen
/// 169 und 230. 2.000 ist rund das 8,7-Fache des Maximums: weit genug weg,
/// dass keine regulaere Partie es je erreicht (also kein Zug sich bei Default
/// aendert), und eng genug, dass eine Endlosschleife ohne Fortschritt nach
/// Sekundenbruchteilen statt nach 100.000 Durchlaeufen endet. Das alte Limit
/// 100.000 stammt aus der Zeit vor jeder Messung und war faktisch nie die
/// greifende Bedingung -- die Wanduhr war es.
pub(crate) const MAX_GAME_STEPS: u32 = 2_000;

/// Faktor des Arena-Haenger-Alarms gegenueber dem alten Wanduhr-Limit.
/// Beleg (`docs/measured_runtimes.md`, Zeile "Tor 1, Seed 20261500"): 200
/// Paare @400 Sims, "rund 180 s je Block zu 5 Paaren". Ein Block sind zwei
/// NACHEINANDER laufende Rust-Aufrufe mit je 5 parallelen Partien
/// (`tools/paired_gating.py::play_pair_block`). HERLEITUNG daraus, nicht je
/// Partie gemessen: eine Partie dauert im Mittel rund 90 s Wanduhr, das alte
/// 180-s-Limit lag also nur Faktor 2 darueber -- die laengste Partie eines
/// Blocks unter Nebenlast kommt dem nahe. Faktor 10 legt den Alarm (1.800 s
/// bei 400 Sims) so weit darueber, dass er einen echten Haenger meldet, nicht
/// eine langsame Partie unter Last.
pub(super) const ARENA_HANG_ALARM_FACTOR: u64 = 10;

/// Haenger-Alarm (Sekunden) netzbeteiligter Arena-Partien, siehe
/// [`ARENA_HANG_ALARM_FACTOR`]. `sims` ist das Maximum aller Sim-Zahlen,
/// die in der Partie vorkommen (inkl. eigener Runde-5-Sims einer Seite).
pub(super) fn net_arena_hang_alarm_secs(sims: u32) -> u64 {
    net_game_timeout_secs(sims).saturating_mul(ARENA_HANG_ALARM_FACTOR)
}

/// Wie [`net_arena_hang_alarm_secs`] fuer die reine Heuristik-Arena.
pub(super) fn heuristic_arena_hang_alarm_secs(sims: u32) -> u64 {
    heuristic_game_timeout_secs(sims).saturating_mul(ARENA_HANG_ALARM_FACTOR)
}
