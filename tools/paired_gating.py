"""Gepaartes Netz-vs-Netz-Gating als STANDARD-Werkzeug fuer Kandidaten-
Vergleiche (Task #76, Phase A, 2026-07-23; SPRT-Upgrade 2026-07-23,
Nutzer-Anstoss).

## Warum ein eigenes Skript (statt `tools/arena.py::run_net_vs_net` weiterzunutzen)

`tools/arena.py::run_net_vs_net` spielt Kandidat A vs. Kandidat B direkt gegeneinander
und entscheidet per SPRT -- schnell, aber NICHT gepaart: Startspieler/Brett
alternieren zwar ueber viele Spiele (i % 2), aber JE EINZELNES Spiel hat ein
Kandidat zufaellig das potenziell staerkere/schwaechere Brett (falls es einen
strukturellen Brett-/Zugreihenfolge-Bias gibt) UND es gibt keine Varianz-
reduktion durch geteilte Startbedingungen zwischen Vergleichs-Laeufen.
Dieses Skript ergaenzt (ersetzt NICHT) `run_net_vs_net` fuer die eigentliche
GATING-Entscheidung (loest ein neuer Kandidat den amtierenden Champion ab?):
gepaarte Spiel-PAARE mit identischem Seed und getauschten Brettern, dazu eine
sequenzielle Stopp-Entscheidung mit kontrolliertem Fehlerniveau.

## Design: gepaarte Spiele

Verifiziert (siehe `self_play.rs::run_net_vs_net_arena` bzw. der neue Rust-
Test `self_play::tests::run_net_vs_net_arena_seeds_deterministically_like_
run_net_arena_match`): `net_vs_net_arena_match`s interne Pro-Spiel-Seed-
Ableitung ist GENAUSO deterministisch aus `seed + i * const` wie
`net_arena_match`/`arena_match` -- zwei Aufrufe mit identischem `seed` und
`n_games` liefern daher fuer Spielindex `i` exakt dieselben Startbedingungen
(Wertungsplatten-Auswahl, Startspieler-Index), unabhaengig davon, welche
Modelle auf welchem Brett stehen.

Ein **Paar** = EIN Seed, ZWEI Spiele:
  - Orientierung 1: Kandidat A auf Brett 0, Kandidat B auf Brett 1.
  - Orientierung 2: Kandidat B auf Brett 0, Kandidat A auf Brett 1 (SELBER Seed).

Die Rust-API liefert kein eingebautes "ein Aufruf, Brett-Tausch pro Spielpaar"
-- deshalb zwei separate `net_vs_net_arena_match`-Aufrufe mit vertauschten
Modellpfaden (und vertauschten sims/c_puct, damit der jeweilige Kandidat
weiterhin seine EIGENEN Suchparameter behaelt) bei GLEICHEM `seed`. Damit
bekommt jeder Kandidat innerhalb eines Paares GENAU EIN Spiel auf Brett 0 und
EINS auf Brett 1 -- ein etwaiger Brett-/Zugreihenfolge-Bias faellt PRO PAAR
heraus, nicht erst im Erwartungswert ueber viele Paare.

Jedes Paar faellt in genau eine von drei Kategorien:
  - `b` ("A-Sweep")    : A gewinnt BEIDE Spiele des Paares (2:0) -- informativ, Beleg fuer A.
  - `c` ("B-Sweep")    : B gewinnt BEIDE Spiele des Paares (0:2) -- informativ, Beleg fuer B.
  - Split (1:1)        : NICHT informativ (Brett-/Reihenfolge-Grenzfall, wird
    weder in die SPRT-Statistik noch in den Vorzeichentest einbezogen -- analog
    zu einem "Draw" in einem klassischen Vorzeichentest). Empirisch (Plumbing-
    Smoke, siehe STATUS.md) typischerweise die HAEUFIGSTE Kategorie bei
    aehnlich starken Kandidaten.

## Statistik: Bernoulli-SPRT auf den informativen Paaren als STOPP-Regel
(Nutzer-Anstoss, 2026-07-23, Fishtest-Muster)

Die urspruengliche erste Fassung dieses Skripts brach bei "kumulativem
McNemar p<0.05 je Block" ab -- das ist ein informelles, wiederholtes
Signifikanztesten OHNE Sequenz-Korrektur (dasselbe Verfahrens-Problem, das in
der Floor-Shaping-Signifikanzanalyse beobachtet wurde: wiederholtes Peeking
bei einem festen Alpha-Niveau treibt das TATSAECHLICHE Fehlerniveau ueber
mehrere Blicke auf ca. 7-10% statt der nominellen 5%). Ersetzt durch ein
echtes Wald-SPRT (1945) -- exakt das Fishtest/Stockfish-Testmuster, hier auf
INFORMATIVE PAARE statt Einzelspiele angewendet:

  H0: P(A gewinnt ein informatives Paar) = p0 = 0.5 (kein Unterschied)
  H1: P(A gewinnt ein informatives Paar) = p1 = 0.65 (Standard, per
      `--h1`/`sprt_p1` anpassbar)
  alpha = beta = 0.05 (Standard, je per CLI anpassbar)

Log-Likelihood-Ratio je informativem Paar: `+ln(p1/p0)` wenn A das Paar
gewinnt (Sweep b), `+ln((1-p1)/(1-p0))` wenn B gewinnt (Sweep c); Splits
tragen NICHTS bei (weder zum LLR noch zur Paarzahl der SPRT). Wald-Schranken
`ln(beta/(1-alpha))` (untere) und `ln((1-beta)/alpha)` (obere) -- bei
alpha=beta=0.05 symmetrisch bei ca. ±2.944 (Rechen-Selbsttest: `ln(0.05/0.95)
= ln(0.95/0.05)*-1 = -2.9444...`, siehe `_sprt_bounds_selftest()` unten).
LLR-Update NACH JEDEM Block gegen diese Schranken:
  - LLR >= obere Schranke -> H1 angenommen, A signifikant besser -> GATING-
    Entscheid fuer A, Stopp.
  - LLR <= untere Schranke -> H0 angenommen, KEIN Beleg dass A besser ist ->
    kein Ablöse-Entscheid (Champion B bleibt), Stopp (spart Rechenzeit bei
    einem klar unterlegenen/gleich starken Kandidaten, statt bis zum harten
    Deckel weiterzuspielen).
  - Weder noch UND harter Deckel (Standard 200 Paare) erreicht -> Abbruch
    OHNE SPRT-Entscheid ("kein Entscheid im SPRT-Sinn"), die Fixed-n-
    Statistik unten gilt dann als Notbehelf-Auswertung.

`p1=0.65` als Konvention: bei einer typischen informativen-Paar-Rate von
~35% (Faustwert aus fruehen Beobachtungen, schwankt je Kandidatenpaar)
entspricht das ungefaehr einer Gesamt-Winrate-Differenz von +10 Prozentpunkten
zwischen den Kandidaten -- ein Schwellenwert in der Groessenordnung, ab der ein
Champion-Wechsel praktisch lohnt. Bei anderer informativer Rate verschiebt
sich die implizierte Winrate-Differenz entsprechend; `--h1` erlaubt eine
bewusste Neukalibrierung, ohne Code anzufassen.

**Der exakte Paar-Vorzeichentest (`mcnemar_exact_p`, gleiche Formel wie in
`paired_arena_speedbundle.py`/`paired_arena_ismcts.py`) UND die gepaarte
Differenz-KI bleiben erhalten** -- sie sind aber jetzt NUR NOCH die finale
Bericht-Statistik (am Ende des Laufs berechnet, egal ob per SPRT oder per
Deckel gestoppt), NICHT mehr die Stopp-Entscheidung selbst. Das SPRT
uebernimmt ausschliesslich das "wann aufhoeren" -- die deskriptive
Fixed-n-Auswertung bleibt unveraendert exakt (`p`, `mean_pair_diff`, `ci95`
im Ergebnis-JSON).

Bloecke a 5 Paare (= 10 Spiele je Block; Default seit 2026-08-29, vorher
25 -- Begruendung am BLOCK_SIZE-Konstantenkommentar), harter Deckel
200 Paare (= 400 Spiele) falls das SPRT nie entscheidet.

## Nutzung

    python tools/paired_gating.py --model-a models/alphazero_v12_best.onnx \\
        --model-b models/alphazero_v10_best.onnx --name-a v12_best --name-b v10_best \\
        --sims 400

Schreibt `evaluations/paired_gating_result_<name_a>_vs_<name_b>.json`
(inkl. Block-Logs mit LLR-Verlauf) und druckt am Ende eine fertige
`elo_tracker.py add`-Kommandozeile (Zahlen aus der Fixed-n-Statistik, nicht
aus dem SPRT-Zwischenstand).

## 2026-10-01: unvollstaendige Partien brechen den Lauf ab

Die Engine markiert jedes Arena-Ergebnis mit `completed` (und bei Abbruch
`abort_reason`). Enthaelt ein Block eine unvollstaendige Partie, wird sie NICHT
gewertet: der Lauf bricht mit `IncompleteGamesError` ab, `main` schreibt ein
Abbruch-Artefakt `<out>_ABORTED.json` (Liste der Partien, bisherige Bloecke)
und endet mit Exit-Code 2. Das regulaere Artefakt traegt je Eintrag in
`blocks` die Felder `incomplete_games` (dann 0) und `completed_field_missing`
(> 0 nur auf einem Wheel vor diesem Bau).

## 2026-09-09: `--log-games`

Tor 2b (`docs/generation_loop.md`, Abschnitt Tor 2) will die volle Spaltenzahl
je Seite AUS DEN PARTIEN DES TORS -- gerechnet wird sie von
`tools/probes/arena_column_probe.py`, die dafuer je Partie die Logzeilen im
Artefakt braucht. Die trug bis v23 `tools/paired_arena_env_ab.py` bei (dort
gibt es `--log-games` seit 2026-08-11). Seit dem Werkzeugwechsel auf
`paired_gating.py` als Tor-1-Instrument war Tor 2b stillschweigend unmessbar:
das Gating-Artefakt hatte gar kein `games`-Feld, die Sonde haette nur
"keine Partie mit Log" gemeldet. `--log-games` schliesst genau diese Luecke --
Default AUS, und bei AUS ist das Artefakt Feld fuer Feld das bisherige.

## 2026-10-07: Zwischenstand je Block und `--resume`

Anlass: ein Rechner-Neustart hat eine laufende Kette mitten in der Erzeugung
getoetet; ein Gating von rund 2 h haette dasselbe Schicksal gehabt und waere
von vorn gelaufen. Vorbild ist der Zwischenstand je Epoche in train.py
(`resume_path()`). Nach JEDEM fertigen Block schreibt das Gating atomar
`<out>.partial.json` (`partial_path_for`): vollstaendige Konfiguration mit
sha256 der Modell- und Spec-Dateien, alle fertigen Bloecke mit den Partie-
Records, die die Wertung braucht (bei `--log-games` die vollen Records),
kumulative Zaehler, LLR und die bisher verbrauchte Wanduhr/CPU.

`--resume` liest ihn, vergleicht die Konfiguration mit der Kommandozeile
(Abweichung = harter Abbruch, ein gemischtes Artefakt waere ein anderes Mass),
wertet die uebernommenen Bloecke ueber DIESELBE Funktion neu
(`GatingTally.add_block`), vergleicht LLR und Zaehler mit den gespeicherten
Werten und spielt ab dem naechsten Blockindex weiter. Die Blockseed-Formel
`base_seed + block_index * 1_000_000` sorgt dafuer, dass Block k dieselben
Partien bekommt wie im Erstlauf. Ohne `--resume` wird ein liegender
Zwischenstand ignoriert und ueberschrieben; nach dem fertigen Artefakt wird er
geloescht (wie `_resume.pth`). Mit `--resume` traegt `laufzeit` zusaetzlich
`segment_wanduhr_s` und `fortgesetzt_ab_block`; `wanduhr_s`/`cpu_s` sind dann die
Summe der Segmente OHNE den verlorenen angefangenen Block (Muster train.py).

## 2026-10-08: `--fixed-length` (feste Laenge, SPRT nur mitgeschrieben)

`PREREG_v35_window.md` par.19.0 Punkt 3 (Schnellblick): je Seed GENAU
`--max-pairs` Paare, die Wald-Schranken werden nur mitgeschrieben. Ohne den
Schalter bricht ein frueher SPRT-Entscheid den Blick ab, und zwei Seeds
haetten verschieden viele Partien. Mit `--fixed-length` laeuft die Schleife bis
zum Deckel; das Artefakt traegt `sprt_verdict = "FIXED_LENGTH"` (es gab keine
Stopp-Regel), dazu `fixed_length: true`, `sprt_first_crossing` (erster Block,
nach dem der LLR eine Schranke erreicht haette, sonst null) und
`sprt_decision_at_end` (was der SPRT mit dem End-LLR sagen wuerde: Name von A,
"H0" oder null). Keine Champion-Uebernahme (das Urteil ist kein SPRT-Entscheid).
Default AUS: Ergebnis-Artefakt, Zwischenstand und `--resume`-Pruefung sind ohne
den Schalter Feld fuer Feld die bisherigen (der Schluessel `fixed_length`
erscheint in der Zwischenstand-Konfiguration nur, wenn er an ist).

## 2026-12-04: `--board-calls {sequential,parallel}` (beide Brett-Aufrufe gleichzeitig)

In `run_net_vs_net_arena` ist die Partie die Parallel-Einheit
(engine/src/self_play.rs:9135-9142); ein Aufruf spielt `n` = Blockgroesse
Partien, also hoechstens 5 gleichzeitig, auch bei 14 Threads. `parallel` startet
die zwei Aufrufe eines Blocks in zwei Python-Threads: `net_vs_net_arena_match`
gibt die GIL waehrend des Spielens frei (`py.detach`, engine/src/lib.rs:409),
und jeder Aufruf baut seinen EIGENEN rayon-Pool (`ThreadPlan::Pool`,
self_play.rs:9138). Die eingestellte Thread-Zahl wird deshalb aufgeteilt
(`split_board_threads`: 14 -> 7 + 7), die Summe bleibt die eingestellte Zahl;
`0` (globaler rayon-Pool) bleibt fuer beide `0`, sie teilen sich dann den einen
Pool. `--threads 1` ist mit `parallel` unzulaessig (das waeren 2 Threads).
Die Partien haengen nur am Pro-Partie-Seed (self_play.rs:9117-9123), die
Seiten-Specs werden je Aufruf als Wert uebergeben (lib.rs:407-412), und
`raw1`/`raw2` werden ueber ihren Future zugeordnet, nicht ueber die
Fertig-Reihenfolge. Default `sequential` = Bestandsverhalten; die Partien und
alle Wertungsfelder sind in beiden Betriebsarten dieselben (Pruefwerkzeug:
tools/probes/paired_gating_board_calls_bytecheck.py). Bei `parallel` traegt
`laufzeit` additiv `board_calls: "parallel"`; ohne Schalter fehlt das Feld
(Artefakt schluesselgleich zum Bestand, fehlend = `sequential`). `threads`
bleibt die insgesamt eingestellte Zahl. Zwischenstand und `--resume`-Pruefung kennen den Schalter nicht (er
aendert keine Partie, wie `threads`).

WICHTIG (Phase A, 2026-07-23): dieses Skript ist reine Code-Lieferung.
Es wird NICHT fuer eine echte Gating-Entscheidung ausgefuehrt, solange der
aktuelle netcq2-Self-Play-Batch das installierte Wheel nutzt -- nur ein
Winz-Parameter-Plumbing-Smoke (n=2, sims=20, v10_best gegen sich selbst) ist
in Phase A erlaubt (siehe `evaluations/STATUS.md`, Abschnitt "Gepaartes
Gating als Standard").
"""
import sys
import os
import json
import hashlib
import time
from datetime import datetime
import math
import random
import argparse
from pathlib import Path
from math import comb
from concurrent.futures import ThreadPoolExecutor

try:
    sys.stdout.reconfigure(encoding="utf-8")
except Exception:
    pass

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))
# Rezeptdatei (docs/working_rules.md "Rezeptdatei statt langer Flag-Listen";
# Klasse = Lauf, z.B. ein Seed). Das `env` muss VOR `set_champion` stehen, das
# `config` importiert (MOSAIC_DATA_DIR beim Import, config.py:28), und vor
# `import mosaic_rust` in `run_paired_gating`. Nur als Skript: andere Werkzeuge
# importieren dieses Modul (hybrid_paired_arena.py) und bringen ihre eigene
# Umgebung mit.
from recipe_config import (RecipeError, apply_recipe_env_from_argv,  # noqa: E402
                           apply_to_parser, check_engine_config, manifest_block,
                           mosaic_env_snapshot)
from recipe_config import expected_engine_config as expected_engine_config_for  # noqa: E402

_RECIPE_PRE = None
if __name__ == "__main__":
    try:
        _RECIPE_PRE = apply_recipe_env_from_argv(tool="paired_gating")
    except RecipeError as _e:
        raise SystemExit(f"Rezept abgelehnt: {_e}")

from arena_trends import append_run  # noqa: E402  (Task #92, Trend-Log-Append)
from set_champion import set_champion as _set_champion  # noqa: E402  (Nutzer-Anstoss 2026-07-27)
from runtime_block import laufzeit_block  # noqa: E402  (CLAUDE.md-Pflichtblock, Codepflege-Audit 2026-08-27)
import pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[0]))  # stats_exact liegt in tools/
from stats_exact import mcnemar_exact_p  # noqa: E402  (par.8h Punkt 4)

BLOCK_SIZE = 5                  # Nutzer-Entscheid 2026-08-29: der Seed faellt
                                # JE BLOCK, Paare eines Blocks teilen die
                                # Spiel-Population (Block-Korrelation
                                # 2026-08-04) -- kleine Bloecke = viele
                                # unabhaengige Bloecke. War 25; Praezedenz
                                # der Gatings ist 5 (37 Bloecke a 5 am
                                # 2026-08-07). docs/pitfalls.md
MAX_PAIRS = 200                 # harter Deckel (Nutzer-Anstoss: 150 -> 200)
DEFAULT_SIMS = 400
DEFAULT_C_PUCT = 1.5
# 0/1 laeuft in net_vs_net_arena_match sequenziell (self_play.rs: num_threads<=1);
# 10 Threads messen ~4x schneller bei unveraenderter Seed-Paarung (Befund Task #79).
DEFAULT_THREADS = 10

# SPRT-Konvention (Fishtest-Muster, Nutzer-Anstoss 2026-07-23) -- siehe
# Modul-Docstring fuer die volle Begruendung von p1=0.65.
SPRT_P0 = 0.5
SPRT_P1 = 0.65
SPRT_ALPHA = 0.05
SPRT_BETA = 0.05





def paired_ci(diffs: list[int], z: float = 1.96) -> tuple[float, float, float]:
    """Normalapprox. 95%-KI (Standard z=1.96) fuer den Mittelwert der
    gepaarten Differenzen `d_i in {-2, 0, +2}`. Liefert (mean, lo, hi);
    bei n<2 kollabiert das KI auf den Mittelwert (keine Streuung schaetzbar)."""
    n = len(diffs)
    if n == 0:
        return 0.0, 0.0, 0.0
    mean = sum(diffs) / n
    if n < 2:
        return mean, mean, mean
    var = sum((d - mean) ** 2 for d in diffs) / (n - 1)
    se = (var / n) ** 0.5
    return mean, mean - z * se, mean + z * se


def sprt_bounds(alpha: float = SPRT_ALPHA, beta: float = SPRT_BETA) -> tuple[float, float]:
    """Wald-Abbruchschranken (1945) fuer den truncated SPRT -- identische
    Formel wie `tools/arena.py::sprt_bounds` (dort auf EINZELSPIELE angewendet,
    hier auf INFORMATIVE PAARE, siehe Modul-Docstring). Untere Schranke
    `ln(beta/(1-alpha))`, obere Schranke `ln((1-beta)/alpha)`. Bei
    alpha=beta=0.05: ±ln(19) = ±2.9444... (symmetrisch, weil alpha=beta)."""
    lower = math.log(beta / (1 - alpha))
    upper = math.log((1 - beta) / alpha)
    return lower, upper


def sprt_llr_delta(a_won_pair: bool, p0: float = SPRT_P0, p1: float = SPRT_P1) -> float:
    """LLR-Zuwachs fuer EIN informatives Paar (identische Formel wie
    `tools/arena.py::sprt_llr_delta`, hier pro Paar statt pro Einzelspiel).
    `a_won_pair`: True fuer einen A-Sweep (b), False fuer einen B-Sweep (c)
    -- Splits rufen diese Funktion nie auf (siehe Aufrufstelle)."""
    if a_won_pair:
        return math.log(p1 / p0)
    return math.log((1 - p1) / (1 - p0))


def _sprt_bounds_selftest() -> None:
    """Kurzer Rechen-Selbsttest (Nutzer-Anforderung): bestaetigt
    `sprt_bounds(0.05, 0.05)` gegen die per Hand ausgerechneten Werte
    `ln(0.05/0.95)` / `ln(0.95/0.05)` -- laeuft bei jedem Skript-Start einmal
    (billig, reine Arithmetik, keine Seiteneffekte)."""
    lower, upper = sprt_bounds(0.05, 0.05)
    hand_lower = math.log(0.05 / 0.95)
    hand_upper = math.log(0.95 / 0.05)
    assert abs(lower - hand_lower) < 1e-12, f"sprt_bounds untere Schranke weicht ab: {lower} vs {hand_lower}"
    assert abs(upper - hand_upper) < 1e-12, f"sprt_bounds obere Schranke weicht ab: {upper} vs {hand_upper}"
    assert abs(lower + upper) < 1e-12, "bei alpha=beta sollten die Schranken symmetrisch sein (lower == -upper)"


_sprt_bounds_selftest()


# STATUS "Partie-Zeitlimit ersetzen" (2026-10-01): die Engine markiert jedes
# Arena-Ergebnis mit `completed` (true nur bei regulaerem Partieende,
# self_play.rs `insert_completion_fields`) und bei Abbruch mit `abort_reason`
# ("step_limit", "hang_alarm" oder "loop_exit"). Bis dahin ging eine
# abgebrochene Partie mit ihrem Zwischenstand OHNE Markierung in die Wertung.
# Eine unvollstaendige Partie wird hier NIE gewertet: der Lauf bricht ab und
# schreibt ein Abbruch-Artefakt (siehe `main`).
class IncompleteGamesError(RuntimeError):
    """Ein Block enthielt unvollstaendige Partien. `report` ist das
    Abbruch-Artefakt (dict), das `main` unter `--out` ablegt."""

    def __init__(self, message: str, report: dict):
        super().__init__(message)
        self.report = report


def find_incomplete_games(g1: list[dict], g2: list[dict], first_pair_index: int,
                          block_seed: int) -> list[dict]:
    """Alle Partien eines Blocks mit `completed is False`, je Partie mit ihrer
    Zuordnung (Paar, Orientierung, Abbruchgrund). Ein FEHLENDES Feld zaehlt
    hier nicht (Wheel vor 2026-10-01, siehe `count_completed_field_missing`)."""
    out = []
    for orientation, block in ((1, g1), (2, g2)):
        for i, g in enumerate(block):
            if g.get("completed") is False:
                out.append({
                    "pair_index": first_pair_index + i,
                    "orientation": orientation,
                    "block_seed": block_seed,
                    "abort_reason": g.get("abort_reason"),
                    "steps": g.get("steps"),
                    "game_seed": g.get("game_seed"),
                })
    return out


def count_completed_field_missing(g1: list[dict], g2: list[dict]) -> int:
    """Partien ohne `completed`-Feld (Wheel vor 2026-10-01): dort ist ein
    Abbruch nicht erkennbar. Wird gezaehlt und ausgewiesen, nicht gewertet."""
    return sum(1 for g in (*g1, *g2) if "completed" not in g)


BOARD_CALL_MODES = ("sequential", "parallel")


def split_board_threads(threads: int) -> tuple[int, int]:
    """Thread-Zahlen der zwei gleichzeitigen Brett-Aufrufe (`--board-calls
    parallel`). Jeder Aufruf mit `num_threads >= 2` baut einen EIGENEN
    rayon-Pool dieser Groesse (engine/src/self_play.rs:8727-8733 und
    9138-9139), `1` spielt sequenziell auf dem aufrufenden Thread, `0` nimmt
    den globalen rayon-Pool. Aufgeteilt wird so, dass die Summe die
    eingestellte Zahl nicht uebersteigt: `t >= 2` -> (ceil(t/2), floor(t/2));
    `0` -> (0, 0), beide teilen sich den einen globalen Pool. `1` (und
    Negatives) ist nicht aufteilbar und wirft ValueError."""
    if threads == 0:
        return 0, 0
    if not isinstance(threads, int) or threads < 2:
        raise ValueError(f"--board-calls parallel braucht --threads 0 oder >= 2 (war {threads!r}); "
                         f"zwei Aufrufe mit je 1 Thread waeren 2 Threads statt {threads!r}")
    return (threads + 1) // 2, threads // 2


def play_pair_block(mr, model_a: str, model_b: str, sims_a: int, sims_b: int,
                     c_puct_a: float, c_puct_b: float, n: int, seed: int,
                     threads: int, spec_a: str | None = None,
                     spec_b: str | None = None,
                     log_games: bool = False,
                     board_calls: str = "sequential") -> tuple[list[dict], list[dict]]:
    """Spielt EINEN Block von `n` gepaarten Seeds -- je Seed zwei Spiele mit
    getauschten Brettern (siehe Modul-Docstring). `g1[i]`/`g2[i]` teilen sich
    denselben abgeleiteten Pro-Spiel-Seed (identisches `seed`+`n_games`,
    Index `i`), nur die Modell-Brett-Zuordnung ist vertauscht.

    `log_games` (2026-09-09): reicht den gleichnamigen Parameter von
    `net_vs_net_arena_match` durch (lib.rs:331/344). Der ist laut dessen
    Doku reine ZUSATZAUSGABE -- kein neuer Suchpfad, kein RNG-Verbrauch --,
    haengt also nur `game_seed`/`first_player`/`names`/`log` an jeden Record.
    Bei `False` wird das Argument GAR NICHT gesetzt: die Aufrufliste bleibt
    dann die bisherige (und laeuft auch auf einem Wheel ohne den Parameter).

    `board_calls` (2026-12-04, Modul-Docstring): `"sequential"` (Default) ist
    der Bestandspfad, Zeile fuer Zeile unveraendert. `"parallel"` startet beide
    Aufrufe gleichzeitig in zwei Python-Threads, je mit der Haelfte der Threads
    (`split_board_threads`), und ordnet `raw1`/`raw2` ueber ihren Future zu --
    unabhaengig davon, welcher zuerst fertig wird. Eine Ausnahme eines der
    beiden Aufrufe kommt beim Aufrufer an (bei zwei Ausnahmen die von Aufruf 1,
    wie sequenziell); anders als sequenziell laeuft der andere Aufruf dabei zu
    Ende, weil ein Rust-Aufruf nicht abbrechbar ist."""
    if board_calls not in BOARD_CALL_MODES:
        raise ValueError(f"board_calls muss einer von {BOARD_CALL_MODES} sein (war {board_calls!r})")
    # 2026-09-03 (Champion-Kante mit Such-Knopf, PREREG_saturating_score_utility
    # par.16): per-Seite SearchConfig-Spec, damit ein Env-Knopf NUR auf einer
    # Seite wirkt (ohne Spec lesen beide Seiten from_env -> Spiegelmatch).
    # `None` je Seite = Bestandsverhalten (byte-identisch).
    extra = {"log_games": True} if log_games else {}
    try:
        if board_calls == "sequential":
            raw1 = mr.net_vs_net_arena_match(
                model_a, model_b, sims_a=sims_a, sims_b=sims_b, n_games=n, seed=seed,
                num_threads=threads, c_puct_a=c_puct_a, c_puct_b=c_puct_b,
                spec_a=spec_a, spec_b=spec_b, **extra,
            )
            raw2 = mr.net_vs_net_arena_match(
                model_b, model_a, sims_a=sims_b, sims_b=sims_a, n_games=n, seed=seed,
                num_threads=threads, c_puct_a=c_puct_b, c_puct_b=c_puct_a,
                spec_a=spec_b, spec_b=spec_a, **extra,
            )
        else:
            # Dieselben Argumente wie oben, nur `num_threads` je Aufruf halbiert.
            # Die Specs gehen als Wert in den Aufruf (lib.rs:407-412), kein
            # prozessweiter Zustand: zwei gleichzeitige Aufrufe mit vertauschten
            # Seiten sehen je ihre eigene Spec.
            threads_1, threads_2 = split_board_threads(threads)
            with ThreadPoolExecutor(max_workers=2, thread_name_prefix="board-call") as pool:
                future1 = pool.submit(
                    mr.net_vs_net_arena_match,
                    model_a, model_b, sims_a=sims_a, sims_b=sims_b, n_games=n, seed=seed,
                    num_threads=threads_1, c_puct_a=c_puct_a, c_puct_b=c_puct_b,
                    spec_a=spec_a, spec_b=spec_b, **extra,
                )
                future2 = pool.submit(
                    mr.net_vs_net_arena_match,
                    model_b, model_a, sims_a=sims_b, sims_b=sims_a, n_games=n, seed=seed,
                    num_threads=threads_2, c_puct_a=c_puct_b, c_puct_b=c_puct_a,
                    spec_a=spec_b, spec_b=spec_a, **extra,
                )
                # `result()` wirft die Ausnahme des jeweiligen Threads erneut;
                # der `with`-Ausgang wartet auf den anderen Aufruf.
                raw1 = future1.result()
                raw2 = future2.result()
    except TypeError as e:
        if not log_games:
            raise
        raise SystemExit(
            "--log-games: das installierte Wheel kennt an "
            "`net_vs_net_arena_match` keinen Parameter `log_games` "
            f"({e}). Erwartet wird die Signatur aus engine/src/lib.rs:331. "
            "Ohne passendes Wheel bleibt der Lauf besser ungestartet, statt "
            "Stunden ohne die Logzeilen zu spielen."
        ) from e
    return json.loads(raw1), json.loads(raw2)


def validate_gating_params(block_size: int, max_pairs: int, sprt_p1: float,
                           sprt_alpha: float, sprt_beta: float) -> None:
    """Code-Review 2 (2026-10-02) Befund 4: die Parameter gingen ungeprueft in die Schleife.
    `--block-size 0` lief endlos (kein Block kommt je voran), `--h1 1.0` endete erst nach Stunden in
    `log(0)`, und `--h1 <= 0.5` drehte das LLR-Vorzeichen still um (der SPRT haette dann fuer B
    "entschieden", wenn A gewinnt). Wirft ValueError mit der Ursache."""
    if not isinstance(block_size, int) or block_size < 1:
        raise ValueError(f"block_size muss >= 1 sein (war {block_size!r})")
    if not isinstance(max_pairs, int) or max_pairs < 1:
        raise ValueError(f"max_pairs muss >= 1 sein (war {max_pairs!r})")
    if not (SPRT_P0 < sprt_p1 < 1.0):
        raise ValueError(f"--h1 muss zwischen {SPRT_P0} und 1 liegen, beide ausgeschlossen (war {sprt_p1!r})")
    for name, v in (("sprt_alpha", sprt_alpha), ("sprt_beta", sprt_beta)):
        if not (0.0 < v < 1.0):
            raise ValueError(f"{name} muss zwischen 0 und 1 liegen, beide ausgeschlossen (war {v!r})")


# ── Zwischenstand je Block und Wiederaufnahme (2026-10-07, Modul-Docstring) ──
PARTIAL_FORMAT = 1
PARTIAL_SUFFIX = ".partial.json"
BLOCK_SEED_STRIDE = 1_000_000   # Blockseed = base_seed + Blockindex (ab 0) * Stride
# Steht im Zwischenstand, wird aber NICHT verglichen: die Seed-Paarung haengt
# nicht an der Thread-Zahl (Kommentar an DEFAULT_THREADS), nur die Laufzeit.
RESUME_UNCHECKED_KEYS = ("threads",)
# Felder je Partie, die `GatingTally.add_block` liest. Ohne `--log-games`
# speichert der Zwischenstand nur diese (sonst waere er so gross wie ein
# Artefakt mit Logs); mit `--log-games` den vollen Record, weil daraus das
# Feld `games` des Artefakts entsteht.
SCORING_RECORD_FIELDS = ("winner", "scores", "total_floor")


def partial_path_for(out_path) -> Path:
    """`<out>.partial.json` neben dem Ergebnis-Artefakt."""
    return Path(str(out_path) + PARTIAL_SUFFIX)


def file_sha256(path) -> str | None:
    """sha256 einer Datei; None, wenn `path` leer ist oder keine Datei benennt
    (z.B. eine Spec als JSON-Text statt als Pfad)."""
    if not path or not os.path.isfile(path):
        return None
    digest = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def write_json_atomic(path, payload, indent=None) -> None:
    """Schreibt `payload` als JSON atomar (`.tmp` + `os.replace`): ein Abbruch
    mitten im Schreiben hinterlaesst die alte Datei, nie eine halbe."""
    path = Path(path)
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_text(json.dumps(payload, indent=indent), encoding="utf-8")
    os.replace(tmp, path)


def resume_config(*, model_a, model_b, name_a, name_b, spec_a, spec_b, sims_a, sims_b,
                  c_puct_a, c_puct_b, base_seed, block_size, max_pairs, sprt_p1,
                  sprt_alpha, sprt_beta, log_games, threads, mosaic_env,
                  recipe_block=None, expected_engine_config=None,
                  fixed_length=False) -> dict:
    """Die Konfiguration, die eine Fortsetzung mit dem Erstlauf teilen muss.
    Modelle per Pfad (Schraegstriche vereinheitlicht) UND sha256 der Datei;
    Specs als Wert und, wenn sie eine Datei benennen, mit sha256."""
    def norm(p):
        return None if p is None else str(p).replace("\\", "/")
    config = {
        "model_a": norm(model_a), "model_a_sha256": file_sha256(model_a),
        "model_b": norm(model_b), "model_b_sha256": file_sha256(model_b),
        "name_a": name_a, "name_b": name_b,
        "spec_a": norm(spec_a), "spec_a_sha256": file_sha256(spec_a),
        "spec_b": norm(spec_b), "spec_b_sha256": file_sha256(spec_b),
        "sims_a": sims_a, "sims_b": sims_b, "c_puct_a": c_puct_a, "c_puct_b": c_puct_b,
        "base_seed": base_seed, "block_size": block_size, "max_pairs": max_pairs,
        "sprt_p0": SPRT_P0, "sprt_p1": sprt_p1, "sprt_alpha": sprt_alpha, "sprt_beta": sprt_beta,
        "log_games": bool(log_games),
        "mosaic_env": dict(mosaic_env),
        "recipe_sha256": (recipe_block or {}).get("sha256"),
        "recipe_class": (recipe_block or {}).get("class"),
        "expected_engine_config": expected_engine_config,
        "threads": threads,
    }
    # 2026-10-08: nur bei gesetztem Schalter, damit Zwischenstaende ohne ihn
    # (auch aeltere) weiter ohne Abweichung fortsetzbar sind.
    if fixed_length:
        config["fixed_length"] = True
    return config


def resume_config_deviations(saved: dict, current: dict) -> list[str]:
    """Liste der Abweichungen zwischen gespeicherter und aktueller
    Konfiguration (ohne RESUME_UNCHECKED_KEYS). Der Vergleich laeuft auf der
    JSON-Form, damit Tupel/Listen und int/float wie im Zwischenstand stehen."""
    saved = json.loads(json.dumps(saved))
    current = json.loads(json.dumps(current))
    missing = "<fehlt>"
    out = []
    for key in sorted(set(saved) | set(current)):
        if key in RESUME_UNCHECKED_KEYS:
            continue
        if saved.get(key, missing) != current.get(key, missing):
            out.append(f"{key}: Zwischenstand {saved.get(key, missing)!r}, "
                       f"jetzt {current.get(key, missing)!r}")
    return out


def load_partial(path) -> dict:
    """Liest einen Zwischenstand; ein unlesbarer oder fremder Inhalt ist ein
    harter Abbruch (er wuerde sonst still als "kein Zwischenstand" gelten)."""
    try:
        data = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        raise SystemExit(f"--resume: Zwischenstand {path} nicht lesbar ({e!r}). Von Hand "
                         f"pruefen; ohne --resume wird er ignoriert und ueberschrieben.")
    if not isinstance(data, dict) or data.get("partial") is not True \
            or data.get("partial_format") != PARTIAL_FORMAT:
        raise SystemExit(f"--resume: {path} ist kein Zwischenstand im Format {PARTIAL_FORMAT} "
                         f"(partial={data.get('partial') if isinstance(data, dict) else None!r}).")
    return data


def sprt_decision(llr: float, lower: float, upper: float, name_a: str) -> str | None:
    """`name_a` bei LLR >= obere Schranke, "H0" bei LLR <= untere, sonst None."""
    if llr >= upper:
        return name_a
    if llr <= lower:
        return "H0"
    return None


def first_sprt_crossing(block_logs: list[dict], lower: float, upper: float,
                        name_a: str) -> dict | None:
    """Erster Block, nach dem der kumulative LLR eine Wald-Schranke erreicht
    (dieselbe Regel wie `sprt_decision`), oder None. Fuer `--fixed-length`:
    wo ein SPRT-Lauf gestoppt haette."""
    for log in block_logs:
        verdict = sprt_decision(log["llr"], lower, upper, name_a)
        if verdict is not None:
            return {"block": log["block"], "done_pairs": log["done_pairs"],
                    "llr": log["llr"], "verdict": verdict}
    return None


class GatingTally:
    """Alle kumulativen Groessen des Gatings. `add_block` ist die EINE Stelle,
    die einen Block wertet: fuer frisch gespielte Bloecke und fuer die aus dem
    Zwischenstand uebernommenen. So rechnet eine Fortsetzung bit-identisch
    weiter (gleiche Operationen in gleicher Reihenfolge), statt gespeicherte
    Summen zu uebernehmen."""

    def __init__(self, name_a: str, name_b: str, sprt_p1: float,
                 sprt_lower: float, sprt_upper: float, log_games: bool):
        self.name_a, self.name_b = name_a, name_b
        self.sprt_p1 = sprt_p1
        self.sprt_lower, self.sprt_upper = sprt_lower, sprt_upper
        self.log_games = log_games
        self.pair_a_sweeps = self.pair_b_sweeps = self.splits = 0
        self.a_wins_total = self.b_wins_total = 0
        self.pair_diffs: list[int] = []
        self.llr = 0.0
        # Task #92: Score-/Floor-Trend zusaetzlich zu Sieg/Niederlage mitschreiben
        # (beide Brett-Orientierungen aus Sicht von A/B, nicht nur wer gewinnt).
        self.a_score_sum = self.b_score_sum = 0.0
        self.a_floor_sum = self.b_floor_sum = 0.0
        self.zerozero_count = 0
        # Task #28 (2026-08-03, additiv): Per-Paar-Scores fuers Ergebnis-JSON --
        # der lambda_aggr-Sweep braucht je Seed-Paar gepaarte Gegnerpunkte ueber
        # mehrere Arme hinweg (identischer base_seed => Paar i ist ueber Arme
        # vergleichbar). Reine Zusatzfelder, keine Verhaltensaenderung.
        self.per_pair_scores: list[dict] = []
        # 2026-09-09: Partie-Records mit Logzeilen (nur bei `log_games`), im Format
        # von `tools/probes/arena_column_probe.py` (artifact["games"] -> je Partie
        # `log` + Header-Felder). Bleibt leer und wird nicht ins JSON geschrieben,
        # wenn der Schalter aus ist.
        self.logged_games: list[dict] = []
        self.done_pairs = 0
        self.block_idx = 0
        self.block_logs: list[dict] = []
        # Zwischenstand (2026-10-07): je Block die Records, aus denen `add_block`
        # ihn bei einer Fortsetzung neu wertet.
        self.block_records: list[dict] = []
        # 2026-10-01: Partien ohne `completed`-Feld (altes Wheel), siehe
        # `count_completed_field_missing`.
        self.completed_field_missing = 0

    def add_block(self, g1: list[dict], g2: list[dict], n: int, seed: int, dur: float,
                  missing: int) -> dict:
        """Wertet einen vollstaendigen Block (`n` Paare, Blockseed `seed`) und
        haengt sein Block-Log an. `missing` = Partien ohne `completed`-Feld."""
        name_a, name_b = self.name_a, self.name_b
        first_pair = self.done_pairs
        for i in range(n):
            a_won_o1 = g1[i]["winner"] == 0  # A auf Brett 0 (Orientierung 1)
            a_won_o2 = g2[i]["winner"] == 1  # A auf Brett 1 (Orientierung 2, B auf Brett 0)
            # Task #92: Score/Floor beider Spiele des Paares aus Sicht von A/B
            # mitschreiben (Orientierung 1: A=Brett0, B=Brett1; Orientierung 2:
            # vertauscht) -- unabhaengig davon, wer das Paar gewinnt.
            self.a_score_sum += g1[i]["scores"][0] + g2[i]["scores"][1]
            self.b_score_sum += g1[i]["scores"][1] + g2[i]["scores"][0]
            self.a_floor_sum += g1[i]["total_floor"][0] + g2[i]["total_floor"][1]
            self.b_floor_sum += g1[i]["total_floor"][1] + g2[i]["total_floor"][0]
            self.per_pair_scores.append({
                "pair_index": first_pair + i, "block_seed": seed,
                "a_score": g1[i]["scores"][0] + g2[i]["scores"][1],
                "b_score": g1[i]["scores"][1] + g2[i]["scores"][0],
                "a_wins_pair": int(g1[i]["winner"] == 0) + int(g2[i]["winner"] == 1),
            })
            for g in (g1[i], g2[i]):
                if g["scores"][0] == 0 and g["scores"][1] == 0:
                    self.zerozero_count += 1
            if self.log_games:
                # Zuordnung explizit, weil die Engine BEIDE Orientierungen mit
                # denselben generischen Spielernamen loggt ("NetzA"/"NetzB",
                # self_play.rs:3708) -- die sind Brett-Etiketten, keine
                # Modell-Etiketten. `names` bleibt darum unangetastet (der
                # Replayer bildet daraus Name -> Brettindex ab,
                # analyze_game_log.py:374); die Modellzuordnung steht daneben
                # in `side_names`/`board0_name`.
                for orientation, (rec, side) in enumerate(
                        ((g1[i], [name_a, name_b]), (g2[i], [name_b, name_a])), start=1):
                    entry = dict(rec)
                    entry["pair_index"] = first_pair + i
                    entry["orientation"] = orientation
                    entry["block_seed"] = seed
                    entry["side_names"] = side
                    entry["board0_name"] = side[0]
                    self.logged_games.append(entry)
            a_wins_pair = int(a_won_o1) + int(a_won_o2)
            b_wins_pair = 2 - a_wins_pair
            self.a_wins_total += a_wins_pair
            self.b_wins_total += b_wins_pair
            self.pair_diffs.append(a_wins_pair - b_wins_pair)
            if a_wins_pair == 2:
                self.pair_a_sweeps += 1
                self.llr += sprt_llr_delta(True, p1=self.sprt_p1)
            elif b_wins_pair == 2:
                self.pair_b_sweeps += 1
                self.llr += sprt_llr_delta(False, p1=self.sprt_p1)
            else:
                self.splits += 1  # nicht informativ -- traegt NICHT zur LLR bei

        self.done_pairs += n
        self.block_idx += 1
        self.completed_field_missing += missing
        report_p = mcnemar_exact_p(self.pair_a_sweeps, self.pair_b_sweeps)
        mean_d, ci_lo, ci_hi = paired_ci(self.pair_diffs)
        block_log = {
            "block": self.block_idx, "seed": seed, "n_pairs_block": n, "done_pairs": self.done_pairs,
            "a_wins_total": self.a_wins_total, "b_wins_total": self.b_wins_total,
            "pair_a_sweeps_b": self.pair_a_sweeps, "pair_b_sweeps_c": self.pair_b_sweeps,
            "pair_splits": self.splits, "llr": self.llr,
            "sprt_bounds": [self.sprt_lower, self.sprt_upper],
            "report_mcnemar_p": report_p, "mean_pair_diff": mean_d, "ci95": [ci_lo, ci_hi],
            "duration_s": dur,
            # 2026-10-01: je Block ausgewiesen (bewusst nicht auf oberster
            # Ebene: deren Feldmenge sichert test_paired_gating_recipe.py).
            # `incomplete_games` ist hier per Konstruktion 0, sonst haette
            # `IncompleteGamesError` vor der Wertung abgebrochen;
            # `completed_field_missing` > 0 heisst altes Wheel.
            "incomplete_games": 0,
            "completed_field_missing": missing,
        }
        self.block_logs.append(block_log)

        def keep(rec):
            if self.log_games:
                return dict(rec)
            return {k: rec[k] for k in SCORING_RECORD_FIELDS if k in rec}
        self.block_records.append({
            "block": self.block_idx, "seed": seed, "n_pairs_block": n, "duration_s": dur,
            "completed_field_missing": missing,
            "g1": [keep(r) for r in g1[:n]], "g2": [keep(r) for r in g2[:n]],
        })
        return block_log


def restore_tally_from_partial(tally: GatingTally, partial: dict, base_seed: int,
                               block_size: int, max_pairs: int) -> None:
    """Wertet die Bloecke des Zwischenstands ueber `tally.add_block` neu und
    vergleicht Ergebnis und gespeicherte Werte (LLR je Block und gesamt,
    Zaehler). Jede Abweichung ist ein harter Abbruch: dann passt der
    Zwischenstand nicht zu diesem Code oder ist beschaedigt."""
    records = partial.get("block_records") or []
    saved_logs = partial.get("blocks") or []
    if len(records) != len(saved_logs):
        raise SystemExit(f"--resume: Zwischenstand traegt {len(records)} Block-Records, aber "
                         f"{len(saved_logs)} Block-Logs -- beschaedigt, Abbruch.")
    for idx, rec in enumerate(records):
        want_seed = base_seed + idx * BLOCK_SEED_STRIDE
        want_n = min(block_size, max_pairs - tally.done_pairs)
        if rec.get("seed") != want_seed or rec.get("n_pairs_block") != want_n:
            raise SystemExit(f"--resume: Block {idx + 1} im Zwischenstand hat Seed "
                             f"{rec.get('seed')} und {rec.get('n_pairs_block')} Paare, erwartet "
                             f"Seed {want_seed} und {want_n} Paare -- Abbruch.")
        log = tally.add_block(rec["g1"], rec["g2"], rec["n_pairs_block"], rec["seed"],
                              rec["duration_s"], rec.get("completed_field_missing", 0))
        saved_llr = saved_logs[idx].get("llr")
        if saved_llr is None or abs(log["llr"] - saved_llr) > 1e-9:
            raise SystemExit(f"--resume: LLR nach Block {idx + 1} neu gerechnet {log['llr']!r}, "
                             f"gespeichert {saved_llr!r} -- Abbruch.")
    checks = [
        ("done_pairs", tally.done_pairs, partial.get("done_pairs")),
        ("a_wins_total", tally.a_wins_total, partial.get("a_wins_total")),
        ("b_wins_total", tally.b_wins_total, partial.get("b_wins_total")),
        ("pair_a_sweeps_b", tally.pair_a_sweeps, partial.get("pair_a_sweeps_b")),
        ("pair_b_sweeps_c", tally.pair_b_sweeps, partial.get("pair_b_sweeps_c")),
        ("pair_splits", tally.splits, partial.get("pair_splits")),
        ("next_block_index", tally.block_idx, partial.get("next_block_index")),
    ]
    bad = [f"{name}: neu gerechnet {got!r}, gespeichert {want!r}"
           for name, got, want in checks if got != want]
    saved_llr = partial.get("sprt_llr")
    if saved_llr is None or abs(tally.llr - saved_llr) > 1e-9:
        bad.append(f"sprt_llr: neu gerechnet {tally.llr!r}, gespeichert {saved_llr!r}")
    if bad:
        raise SystemExit("--resume: der neu gewertete Zwischenstand weicht von den gespeicherten "
                         "Werten ab -- Abbruch:\n  - " + "\n  - ".join(bad))


def run_paired_gating(model_a: str, model_b: str, name_a: str | None = None,
                       name_b: str | None = None, sims_a: int = DEFAULT_SIMS,
                       sims_b: int = DEFAULT_SIMS, c_puct_a: float = DEFAULT_C_PUCT,
                       c_puct_b: float = DEFAULT_C_PUCT, block_size: int = BLOCK_SIZE,
                       max_pairs: int = MAX_PAIRS, sprt_p1: float = SPRT_P1,
                       sprt_alpha: float = SPRT_ALPHA, sprt_beta: float = SPRT_BETA,
                       base_seed: int | None = None, threads: int = DEFAULT_THREADS,
                       promote_winner: bool = False, spec_a: str | None = None,
                       spec_b: str | None = None, log_games: bool = False,
                       expected_engine_config: dict | None = None,
                       recipe_block: dict | None = None,
                       partial_path: str | Path | None = None,
                       resume: bool = False, fixed_length: bool = False,
                       board_calls: str = "sequential") -> dict:
    """Orchestriert das volle gepaarte Gating (siehe Modul-Docstring). Die
    STOPP-Entscheidung ist ein Wald-SPRT auf den informativen Paaren (b/c);
    bricht NACH einem VOLLSTAENDIGEN Block ab, sobald die LLR eine der beiden
    Wald-Schranken erreicht, oder wenn `max_pairs` Paare erreicht sind (dann
    OHNE SPRT-Entscheid). Importiert `mosaic_rust` HIER (nicht auf
    Modulebene) -- welches Wheel geladen wird, entscheidet allein der
    aufrufende Python-Interpreter, nicht dieses Skript.

    `promote_winner` (Nutzer-Anstoss 2026-07-27, "bau mir set_champion.py
    direkt in den Gating-Prozess automatisch ein"): wird NUR wirksam, wenn
    der SPRT `name_a` (den Kandidaten) als signifikant besser entscheidet --
    NIE bei `H0` oder `UNDECIDED_CAP_REACHED`. Default hier bewusst `False`
    (sichere Bibliotheks-Vorgabe fuer programmatische Aufrufer); die CLI
    (`main()`, s.u.) setzt den Default auf `True`, da `paired_gating.py`
    laut Modul-Docstring genau fuer die Frage "loest ein neuer Kandidat den
    amtierenden Champion ab?" gebaut ist -- historisch wurde in diesem
    Projekt JEDE entschiedene Gating-Runde als neue Referenz/neuer Generator
    uebernommen (siehe evaluations/STATUS.md).

    `log_games` (2026-09-09, siehe Modul-Docstring): legt zusaetzlich das Feld
    `games` ins Ergebnis-JSON -- eine FLACHE Liste aller Einzelpartien in
    Spielreihenfolge, je Partie der unveraenderte Rust-Record (inkl. `log`,
    `game_seed`, `first_player`, `names`) plus die Zuordnungsfelder
    `pair_index`, `orientation`, `block_seed`, `board0_name`, `side_names`.
    Default AUS: dann fehlt das Feld ganz und das Artefakt ist Feld fuer Feld
    das bisherige.

    Rezeptdatei (docs/working_rules.md): `recipe_block` (aus
    `recipe_config.manifest_block`, None ohne Rezept) landet als Feld `recipe`
    im Ergebnis, dazu IMMER `mosaic_env` (alle `MOSAIC_*` des Prozesses) --
    beide additiv. `expected_engine_config` (Abschnitt des Rezepts): vor dem
    ersten Block gegen `mosaic_rust.engine_config_json()` geprueft; hier ist
    der Elternprozess der spielende Prozess, die Pruefung sieht also genau,
    was spielt. Abweichung -> Abbruch mit Liste.

    `partial_path`/`resume` (2026-10-07, Modul-Docstring): mit `partial_path`
    schreibt jeder fertige Block dorthin einen Zwischenstand; `resume` liest
    einen liegenden, prueft die Konfiguration und setzt ab dem naechsten
    Block fort. `partial_path=None` (Default fuer Bibliotheks-Aufrufer) =
    Bestandsverhalten ohne Zwischenstand. Das LOESCHEN nach dem fertigen
    Artefakt ist Sache des Aufrufers (`main`), weil erst er das Artefakt
    schreibt.

    `board_calls` (2026-12-04, Modul-Docstring): Betriebsart der zwei
    Brett-Aufrufe je Block. Wird nur bei `"parallel"` an `play_pair_block`
    gereicht (der Default-Pfad ruft es mit der bisherigen Argumentliste) und
    steht dann additiv als `laufzeit.board_calls` im Artefakt (ohne Schalter
    fehlt das Feld, fehlend = `sequential`)."""
    validate_gating_params(block_size, max_pairs, sprt_p1, sprt_alpha, sprt_beta)
    if board_calls not in BOARD_CALL_MODES:
        raise ValueError(f"board_calls muss einer von {BOARD_CALL_MODES} sein (war {board_calls!r})")
    if board_calls == "parallel":
        split_board_threads(threads)   # wirft vor dem ersten Block, nicht erst darin
    block_call_extra = {} if board_calls == "sequential" else {"board_calls": board_calls}

    name_a = name_a or os.path.basename(model_a)
    name_b = name_b or os.path.basename(model_b)
    # Zwischenstand VOR dem Engine-Import und vor jedem Block lesen (Muster
    # train.py: der Abbruch bei einem unpassenden Stand soll sofort kommen).
    partial = None
    if partial_path is not None:
        partial_path = Path(partial_path)
        if partial_path.exists():
            if resume:
                partial = load_partial(partial_path)
            else:
                print(f"  Hinweis: liegender Zwischenstand {partial_path} wird IGNORIERT "
                      f"(ohne --resume) und nach dem ersten Block ueberschrieben.", flush=True)
        elif resume:
            print(f"  --resume: kein Zwischenstand {partial_path} -- normaler Lauf ab Block 1.",
                  flush=True)
    if base_seed is None and partial is not None:
        base_seed = (partial.get("config") or {}).get("base_seed")
        print(f"  --resume ohne --seed: Basis-Seed {base_seed} aus dem Zwischenstand.", flush=True)
    base_seed = base_seed if base_seed is not None else random.randint(0, 10 ** 9)
    config = None
    if partial_path is not None:
        config = resume_config(
            model_a=model_a, model_b=model_b, name_a=name_a, name_b=name_b,
            spec_a=spec_a, spec_b=spec_b, sims_a=sims_a, sims_b=sims_b,
            c_puct_a=c_puct_a, c_puct_b=c_puct_b, base_seed=base_seed,
            block_size=block_size, max_pairs=max_pairs, sprt_p1=sprt_p1,
            sprt_alpha=sprt_alpha, sprt_beta=sprt_beta, log_games=log_games,
            threads=threads, mosaic_env=mosaic_env_snapshot(),
            recipe_block=recipe_block, expected_engine_config=expected_engine_config,
            fixed_length=fixed_length)
    if partial is not None:
        deviations = resume_config_deviations(partial.get("config") or {}, config)
        if deviations:
            raise SystemExit(
                f"--resume: die Konfiguration weicht vom Zwischenstand {partial_path} ab -- "
                f"Abbruch (ein gemischtes Artefakt waere ein anderes Mass):\n  - "
                + "\n  - ".join(deviations))
        saved_threads = (partial.get("config") or {}).get("threads")
        if saved_threads != threads:
            print(f"  Hinweis: --threads {threads} statt {saved_threads} im Zwischenstand "
                  f"(Partien gleich, Laufzeit nicht vergleichbar).", flush=True)

    import mosaic_rust as mr

    engine_config_check = None
    if expected_engine_config:
        deviations = check_engine_config(json.loads(mr.engine_config_json()),
                                         expected_engine_config)
        if deviations:
            raise SystemExit("Rezept-Waechter: engine_config weicht vom Rezept "
                             "(expect_engine_config) ab -- Abbruch vor dem ersten Block:\n  - "
                             + "\n  - ".join(deviations))
        engine_config_check = {"expected": expected_engine_config, "deviations": [],
                               "source": "paired_gating-Prozess"}

    # CLAUDE.md "Laufzeiten messen, nicht schaetzen": Startmarken fuer den
    # `laufzeit`-Block im Ergebnis-JSON (Codepflege-Audit 2026-08-27 -- das
    # Gating war einer von drei Nachzueglern ohne den Pflichtblock).
    t_wall0, t_cpu0 = time.monotonic(), time.process_time()

    sprt_lower, sprt_upper = sprt_bounds(sprt_alpha, sprt_beta)

    tally = GatingTally(name_a, name_b, sprt_p1, sprt_lower, sprt_upper, log_games)
    sprt_verdict = None   # None=laeuft noch, name_a=A signifikant besser, "H0"=kein Beleg fuer A

    print(f"Gepaartes Gating (Task #76): {name_a}@{sims_a} (c_puct={c_puct_a}) vs "
          f"{name_b}@{sims_b} (c_puct={c_puct_b}) -- Basis-Seed={base_seed}, "
          f"Bloecke a {block_size} Paare, harter Deckel {max_pairs} Paare")
    print(f"  SPRT: H0 p={SPRT_P0} vs. H1 p={sprt_p1}, alpha={sprt_alpha} beta={sprt_beta}, "
          f"Wald-Schranken [{sprt_lower:+.4f}, {sprt_upper:+.4f}]")

    # Wiederaufnahme (2026-10-07): die fertigen Bloecke ueber DIESELBE Wertung
    # (`GatingTally.add_block`) neu rechnen und gegen den Zwischenstand
    # pruefen; die Laufzeit der frueheren Segmente wird aufaddiert.
    prev_wall_s = prev_cpu_s = 0.0
    prev_segments = 0
    resumed_from_block = None
    if partial is not None:
        restore_tally_from_partial(tally, partial, base_seed, block_size, max_pairs)
        lz_prev = partial.get("laufzeit_so_far") or {}
        prev_wall_s = float(lz_prev.get("wanduhr_s") or 0.0)
        prev_cpu_s = float(lz_prev.get("cpu_s") or 0.0)
        prev_segments = int(lz_prev.get("segments") or 1)
        resumed_from_block = tally.block_idx + 1
        print(f"  Fortgesetzt ab Block {resumed_from_block} ({tally.done_pairs} Paare uebernommen; "
              f"kumulativ {name_a} {tally.a_wins_total}:{tally.b_wins_total} {name_b}, "
              f"LLR={tally.llr:+.3f} neu gerechnet = gespeichert, bisherige Wanduhr "
              f"{prev_wall_s:.1f} s in {prev_segments} Segment(en))", flush=True)
        # Ein Stand, dessen letzter Block die Schranke schon gerissen hat (Abbruch
        # zwischen Zwischenstand und Artefakt), spielt keinen Block mehr.
        sprt_verdict = (None if fixed_length
                        else sprt_decision(tally.llr, sprt_lower, sprt_upper, name_a))
        if sprt_verdict is not None:
            print(f"  SPRT-Entscheid stand schon im Zwischenstand ({tally.done_pairs} Paare, "
                  f"LLR={tally.llr:+.3f}): {sprt_verdict}.", flush=True)

    while sprt_verdict is None and tally.done_pairs < max_pairs:
        done_pairs = tally.done_pairs
        block_idx = tally.block_idx
        n = min(block_size, max_pairs - done_pairs)
        seed = base_seed + block_idx * BLOCK_SEED_STRIDE
        t0 = time.time()
        g1, g2 = play_pair_block(mr, model_a, model_b, sims_a, sims_b, c_puct_a, c_puct_b,
                                  n, seed, threads, spec_a=spec_a, spec_b=spec_b,
                                  log_games=log_games, **block_call_extra)
        dur = time.time() - t0

        # 2026-09-09: fruehestmoegliche Absicherung -- lieber nach dem ERSTEN
        # Block abbrechen als nach Stunden ein Artefakt ohne Logzeilen haben.
        if log_games and block_idx == 0 and n > 0 and "log" not in g1[0]:
            raise SystemExit(
                "--log-games: `net_vs_net_arena_match` hat den Parameter "
                "angenommen, liefert aber kein Feld `log` je Partie. Das "
                "Wheel passt nicht zu engine/src/self_play.rs:2966 "
                "(LoopMode::Summary { log_games }). Lauf abgebrochen."
            )

        # 2026-10-01 ("Partie-Zeitlimit ersetzen"): VOR jeder Wertung pruefen.
        # Eine unvollstaendige Partie traegt einen Zwischenstand ohne
        # Endwertung; sie zu werten hiesse, ein lastabhaengiges Ergebnis in
        # die SPRT-Statistik zu legen. Also: zaehlen, ausweisen, abbrechen.
        missing = count_completed_field_missing(g1, g2)
        if missing and tally.completed_field_missing == 0:
            print(f"  WARNUNG: {missing} Partien ohne Feld `completed` -- das Wheel ist "
                  f"aelter als 2026-10-01, ein Abbruch waere NICHT erkennbar.", flush=True)
        incomplete = find_incomplete_games(g1, g2, done_pairs, seed)
        if incomplete:
            reasons = sorted({str(x["abort_reason"]) for x in incomplete})
            message = (
                f"Block {block_idx + 1} (Seed={seed}) enthaelt {len(incomplete)} "
                f"UNVOLLSTAENDIGE Partie(n) (abort_reason: {', '.join(reasons)}). "
                f"Sie werden nicht gewertet; der Lauf bricht ab. Bisher gewertet: "
                f"{done_pairs} Paare in {block_idx} Bloecken."
            )
            report = {
                "aborted": "incomplete_games",
                "abort_message": message,
                "name_a": name_a, "name_b": name_b, "model_a": model_a, "model_b": model_b,
                "spec_a": spec_a, "spec_b": spec_b,
                "sims_a": sims_a, "sims_b": sims_b, "c_puct_a": c_puct_a, "c_puct_b": c_puct_b,
                "base_seed": base_seed,
                "done_pairs_before_abort": done_pairs,
                "incomplete_games": len(incomplete),
                "incomplete_game_list": incomplete,
                "completed_field_missing": tally.completed_field_missing + missing,
                "blocks": tally.block_logs,
                "laufzeit": {**laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=threads,
                                              n_games=done_pairs * 2 + 2 * n),
                             **block_call_extra},
                "recipe": recipe_block,
                "mosaic_env": mosaic_env_snapshot(),
            }
            raise IncompleteGamesError(message, report)

        tally.add_block(g1, g2, n, seed, dur, missing)
        print(f"  Block {tally.block_idx} (Seed={seed}, n={n} Paare, {dur:.1f}s): kumulativ "
              f"{name_a} {tally.a_wins_total}:{tally.b_wins_total} {name_b} | Paare "
              f"{tally.done_pairs} (A-Sweep b={tally.pair_a_sweeps} B-Sweep "
              f"c={tally.pair_b_sweeps} Split={tally.splits}) | "
              f"LLR={tally.llr:+.3f} [{sprt_lower:+.3f},{sprt_upper:+.3f}] | "
              f"Bericht-McNemar p={tally.block_logs[-1]['report_mcnemar_p']:.4f} | gepaarte Diff "
              f"{tally.block_logs[-1]['mean_pair_diff']:+.3f} "
              f"[{tally.block_logs[-1]['ci95'][0]:+.3f},{tally.block_logs[-1]['ci95'][1]:+.3f}]",
              flush=True)

        # Zwischenstand NACH jedem fertigen Block, VOR dem SPRT-Stopp: auch ein
        # Abbruch zwischen dem letzten Block und dem Artefakt verliert nichts.
        if partial_path is not None:
            write_json_atomic(partial_path, {
                "partial": True,
                "partial_format": PARTIAL_FORMAT,
                "saved_at": datetime.now().isoformat(timespec="seconds"),
                "config": config,
                "next_block_index": tally.block_idx,
                "next_block_seed": base_seed + tally.block_idx * BLOCK_SEED_STRIDE,
                "done_pairs": tally.done_pairs,
                "a_wins_total": tally.a_wins_total, "b_wins_total": tally.b_wins_total,
                "pair_a_sweeps_b": tally.pair_a_sweeps, "pair_b_sweeps_c": tally.pair_b_sweeps,
                "pair_splits": tally.splits,
                "sprt_llr": tally.llr, "sprt_bounds": [sprt_lower, sprt_upper],
                "completed_field_missing": tally.completed_field_missing,
                "laufzeit_so_far": {
                    "wanduhr_s": prev_wall_s + (time.monotonic() - t_wall0),
                    "cpu_s": prev_cpu_s + (time.process_time() - t_cpu0),
                    "threads": threads,
                    "segments": prev_segments + 1,
                },
                "blocks": tally.block_logs,
                "block_records": tally.block_records,
            })

        if fixed_length:
            # Feste Laenge (par.19.0 Punkt 3): der SPRT wird nur mitgeschrieben,
            # die erste Schranken-Beruehrung steht spaeter aus den Block-Logs im
            # Artefakt (`sprt_first_crossing`).
            continue
        sprt_verdict = sprt_decision(tally.llr, sprt_lower, sprt_upper, name_a)
        if sprt_verdict == name_a:
            print(f"  SPRT-Entscheid nach {tally.done_pairs} Paaren: {name_a} signifikant besser "
                  f"(LLR={tally.llr:+.3f} >= obere Schranke {sprt_upper:+.3f}).")
        elif sprt_verdict == "H0":
            print(f"  SPRT-Entscheid nach {tally.done_pairs} Paaren: KEIN Beleg dass {name_a} besser "
                  f"ist (LLR={tally.llr:+.3f} <= untere Schranke {sprt_lower:+.3f}) -- {name_b} bleibt.")
    sprt_first_crossing = None
    sprt_decision_at_end = None
    if fixed_length:
        sprt_verdict = "FIXED_LENGTH"
        sprt_first_crossing = first_sprt_crossing(tally.block_logs, sprt_lower, sprt_upper, name_a)
        sprt_decision_at_end = sprt_decision(tally.llr, sprt_lower, sprt_upper, name_a)
        print(f"  Feste Laenge: {tally.done_pairs} Paare gespielt, SPRT nur mitgeschrieben "
              f"(LLR={tally.llr:+.3f}, Schranken [{sprt_lower:+.3f},{sprt_upper:+.3f}]; erste "
              f"Beruehrung: {sprt_first_crossing}; Entscheid mit End-LLR: {sprt_decision_at_end}).",
              flush=True)
    if sprt_verdict is None:
        sprt_verdict = "UNDECIDED_CAP_REACHED"
        print(f"  {max_pairs} Paare (harter Deckel) erreicht OHNE SPRT-Entscheid "
              f"(LLR={tally.llr:+.3f}, Schranken [{sprt_lower:+.3f},{sprt_upper:+.3f}]) -- "
              f"Fixed-n-Auswertung unten gilt als Notbehelf.")

    # Ab hier liest der Bestandscode die Summen unter ihren alten Namen.
    pair_a_sweeps, pair_b_sweeps, splits = tally.pair_a_sweeps, tally.pair_b_sweeps, tally.splits
    a_wins_total, b_wins_total = tally.a_wins_total, tally.b_wins_total
    pair_diffs, llr, done_pairs = tally.pair_diffs, tally.llr, tally.done_pairs
    a_score_sum, b_score_sum = tally.a_score_sum, tally.b_score_sum
    a_floor_sum, b_floor_sum = tally.a_floor_sum, tally.b_floor_sum
    zerozero_count, per_pair_scores = tally.zerozero_count, tally.per_pair_scores
    logged_games, block_logs = tally.logged_games, tally.block_logs

    final_p = mcnemar_exact_p(pair_a_sweeps, pair_b_sweeps)
    mean_d, ci_lo, ci_hi = paired_ci(pair_diffs)
    n_games_total = done_pairs * 2
    # Task #92: Score-/Floor-Trend ueber BEIDE Brett-Orientierungen (n_games_total
    # Einzelspiele je Seite, nicht nur die done_pairs).
    avg_score_a = a_score_sum / n_games_total if n_games_total else None
    avg_score_b = b_score_sum / n_games_total if n_games_total else None
    avg_floor_a = a_floor_sum / n_games_total if n_games_total else None
    avg_floor_b = b_floor_sum / n_games_total if n_games_total else None
    zerozero_anteil = zerozero_count / n_games_total if n_games_total else None
    if resume:
        # 2026-10-07 (Muster train.py `fortgesetzt_ab_epoche`): Summe ueber alle
        # Segmente OHNE den verlorenen angefangenen Block; die Startmarken werden
        # um die Vorsegmente verschoben, damit `laufzeit_block` sie mitzaehlt und
        # `s_je_partie` aus der Summe rechnet. Ohne Fortsetzung sind die
        # Vorsegmente 0 und die beiden Zusatzfelder None.
        runtime = laufzeit_block(t_wall0 - prev_wall_s, cpu_start=t_cpu0 - prev_cpu_s,
                                  threads=threads, n_games=n_games_total)
        runtime["segment_wanduhr_s"] = (round(time.monotonic() - t_wall0, 1)
                                         if resumed_from_block is not None else None)
        runtime["fortgesetzt_ab_block"] = resumed_from_block
    else:
        runtime = laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=threads,
                                  n_games=n_games_total)
    # 2026-12-04: Betriebsart der Brett-Aufrufe (`threads` bleibt die insgesamt
    # eingestellte Zahl; bei `parallel` bekommt jeder Aufruf die Haelfte). Nur
    # bei `parallel` gesetzt: ohne Schalter bleibt der `laufzeit`-Block
    # schluesselgleich zum Bestand (tools/tests/test_paired_gating_resume.py
    # prueft das), ein fehlendes Feld heisst `sequential`. Bei `--resume` nennt
    # das Feld die Betriebsart DIESES Segments.
    if board_calls != "sequential":
        runtime["board_calls"] = board_calls
    result = {
        "name_a": name_a, "name_b": name_b, "model_a": model_a, "model_b": model_b,
        "spec_a": spec_a, "spec_b": spec_b,
        "sims_a": sims_a, "sims_b": sims_b, "c_puct_a": c_puct_a, "c_puct_b": c_puct_b,
        "done_pairs": done_pairs, "n_games_total": n_games_total,
        "a_wins_total": a_wins_total, "b_wins_total": b_wins_total,
        "pair_a_sweeps_b": pair_a_sweeps, "pair_b_sweeps_c": pair_b_sweeps,
        "pair_splits": splits,
        "sprt_verdict": sprt_verdict, "sprt_llr": llr, "sprt_bounds": [sprt_lower, sprt_upper],
        "sprt_p0": SPRT_P0, "sprt_p1": sprt_p1, "sprt_alpha": sprt_alpha, "sprt_beta": sprt_beta,
        "report_mcnemar_p": final_p, "mean_pair_diff": mean_d, "ci95": [ci_lo, ci_hi],
        "base_seed": base_seed, "blocks": block_logs,
        "avg_score_a": avg_score_a, "avg_score_b": avg_score_b,
        "per_pair_scores": per_pair_scores,
        "avg_floor_a": avg_floor_a, "avg_floor_b": avg_floor_b,
        "zerozero_anteil": zerozero_anteil,
        # CLAUDE.md-Pflichtblock. `cpu_s` ist hier aussagekraeftig: die Partien
        # laufen IM SELBEN Prozess (PyO3-Rust-Threads), und `process_time()`
        # summiert ueber alle Threads des Prozesses.
        "laufzeit": runtime,
        # Rezeptdatei (additiv): None ohne Rezept; `mosaic_env` immer.
        "recipe": (None if recipe_block is None else
                   {**recipe_block, **({"engine_config_check": engine_config_check}
                                       if engine_config_check is not None else {})}),
        "mosaic_env": mosaic_env_snapshot(),
    }
    # 2026-10-08: nur mit --fixed-length, sonst bleibt das Artefakt das bisherige.
    if fixed_length:
        result["fixed_length"] = True
        result["sprt_first_crossing"] = sprt_first_crossing
        result["sprt_decision_at_end"] = sprt_decision_at_end
    # 2026-09-09: `games` NUR anhaengen, wenn der Schalter an war -- sonst
    # bleibt das Artefakt schluesselgleich zum Bestand (Tor-2b-Sonde meldet
    # bei fehlendem Feld ohnehin "kein `games`-Feld").
    if log_games:
        result["log_games"] = True
        result["games"] = logged_games

    # Task #92: Arena-Trend-Log -- eine Zeile aus Sicht von A (Kandidat).
    append_run(
        quelle="paired_gating", modell=name_a, gegner=name_b, sims=sims_a,
        n_spiele=n_games_total, winrate=(a_wins_total / n_games_total if n_games_total else None),
        avg_score=avg_score_a, avg_score_gegner=avg_score_b,
        avg_floor=avg_floor_a, avg_floor_gegner=avg_floor_b,
        zerozero_anteil=zerozero_anteil,
    )

    verdict_label = {
        name_a: f"{name_a} signifikant besser (SPRT)",
        "H0": f"kein Beleg, dass {name_a} besser ist (SPRT H0 angenommen)",
        "UNDECIDED_CAP_REACHED": "harter Deckel erreicht, KEIN SPRT-Entscheid",
        "FIXED_LENGTH": "feste Laenge, KEINE Stopp-Regel (SPRT nur mitgeschrieben)",
    }[sprt_verdict]

    print("-" * 60)
    print(f"ERGEBNIS: {name_a} {a_wins_total}:{b_wins_total} {name_b} "
          f"(von {n_games_total} Spielen, {done_pairs} Paaren)")
    print(f"  SPRT-Entscheid: {verdict_label}")
    print(f"  Informative Paare: A-Sweep b={pair_a_sweeps}  B-Sweep c={pair_b_sweeps}  "
          f"Split={splits}")
    print(f"  Fixed-n-Bericht-Statistik (NICHT die Stopp-Entscheidung): "
          f"exakter Paar-Vorzeichentest p={final_p:.4f}")
    print(f"  Gepaarte Differenz (A-Siege minus B-Siege pro Paar): "
          f"{mean_d:+.3f}  95%-KI [{ci_lo:+.3f}, {ci_hi:+.3f}]")
    print(f"  Hinweis fuers elo_tracker-Protokoll:")
    print(f"    python tools/elo_tracker.py add --player-a {name_a} --sims-a {sims_a} "
          f"--player-b {name_b} --sims-b {sims_b} --wins-a {a_wins_total} "
          f"--wins-b {b_wins_total} --n {n_games_total} "
          f"--comment \"Gepaartes Gating (Task #76), SPRT={sprt_verdict}, p={final_p:.4f}\"")

    if promote_winner:
        if sprt_verdict == name_a:
            try:
                _set_champion(name_a)
                print(f"  Champion automatisch gesetzt: {name_a} (models/champion.txt) "
                      f"-- Server-Neustart noetig, damit es wirkt.")
            except SystemExit as e:
                print(f"  WARNUNG: Champion NICHT automatisch gesetzt ({e}).")
        else:
            print(f"  Champion NICHT automatisch gesetzt (SPRT-Entscheid={sprt_verdict}, "
                  f"kein signifikanter Sieg fuer {name_a}).")

    return result


def build_parser() -> argparse.ArgumentParser:
    """Der CLI-Parser, herausgezogen aus `main()` (2026-09-27), damit die
    Rezept-Tests ihn gegen ein Rezept pruefen koennen, ohne das Gating zu
    starten. Inhalt unveraendert."""
    p = argparse.ArgumentParser(description="Gepaartes Netz-vs-Netz-Gating (Task #76)")
    p.add_argument("--model-a", required=True)
    p.add_argument("--model-b", required=True)
    p.add_argument("--name-a", default=None)
    p.add_argument("--name-b", default=None)
    p.add_argument("--sims", type=int, default=None, help="Setzt sims-a UND sims-b gleich")
    p.add_argument("--sims-a", type=int, default=DEFAULT_SIMS)
    p.add_argument("--sims-b", type=int, default=DEFAULT_SIMS)
    p.add_argument("--c-puct", type=float, default=None, help="Setzt c-puct-a UND c-puct-b gleich")
    p.add_argument("--c-puct-a", type=float, default=DEFAULT_C_PUCT)
    p.add_argument("--c-puct-b", type=float, default=DEFAULT_C_PUCT)
    p.add_argument("--block-size", type=int, default=BLOCK_SIZE)
    p.add_argument("--max-pairs", type=int, default=MAX_PAIRS, help="Harter SPRT-Deckel (Paare)")
    p.add_argument("--h1", type=float, default=SPRT_P1, dest="sprt_p1",
                    help="SPRT-Alternativhypothese P(A gewinnt informatives Paar) unter H1 (Standard 0.65)")
    p.add_argument("--sprt-alpha", type=float, default=SPRT_ALPHA)
    p.add_argument("--sprt-beta", type=float, default=SPRT_BETA)
    p.add_argument("--seed", type=int, default=None)
    p.add_argument("--spec-a", default=None, help="SearchConfig-Spec (JSON) fuer Modell A, alle Bretter")
    p.add_argument("--spec-b", default=None, help="SearchConfig-Spec (JSON) fuer Modell B, alle Bretter")
    p.add_argument("--threads", type=int, default=DEFAULT_THREADS)
    # 2026-12-04 (Modul-Docstring): Default `sequential` = Bestandsverhalten.
    p.add_argument("--board-calls", dest="board_calls", choices=BOARD_CALL_MODES,
                    default="sequential",
                    help="sequential: die zwei Brett-Aufrufe eines Blocks nacheinander (Bestand). "
                         "parallel: beide gleichzeitig, je mit der Haelfte von --threads "
                         "(dieselben Partien, bis zu 2x Blockgroesse Partien gleichzeitig).")
    # 2026-09-09 (Tor 2b, docs/generation_loop.md Abschnitt Tor 2): Partie-Logs
    # ins Artefakt, damit `tools/probes/arena_column_probe.py` die vollen
    # Spalten aus DENSELBEN Partien rechnet wie die Tor-1-Siegquote. Default
    # AUS = Bestandsverhalten, Artefaktfelder unveraendert.
    p.add_argument("--log-games", dest="log_games", action="store_true",
                    help="Je Partie die vollen Logzeilen ins Ergebnis-JSON "
                         "schreiben (Feld `games`, Format der Arena-Artefakte) "
                         "-- Eingabe fuer tools/probes/arena_column_probe.py")
    p.add_argument("--out", default=None, help="Ziel-JSON-Pfad (Default: evaluations/paired_gating_result_<a>_vs_<b>.json)")
    # 2026-10-07 (Modul-Docstring "Zwischenstand je Block"): Default AUS = der
    # Lauf beginnt bei Block 1, ein liegender Zwischenstand wird ignoriert.
    p.add_argument("--resume", dest="resume", action="store_true",
                    help="Liegt <out>.partial.json (Zwischenstand, nach jedem Block geschrieben), "
                         "die fertigen Bloecke uebernehmen und ab dem naechsten Block "
                         "weiterspielen. Vorher wird die Konfiguration geprueft (Modelle per "
                         "Pfad und sha256, Specs, Sims, c_puct, Seed, Blockgroesse, max-pairs, "
                         "SPRT, --log-games, MOSAIC_*); jede Abweichung bricht hart ab. Ohne "
                         "Zwischenstand laeuft der Lauf normal.")
    # 2026-10-08 (PREREG_v35_window.md par.19.0 Punkt 3): Default AUS = SPRT-Stopp
    # wie bisher.
    p.add_argument("--fixed-length", dest="fixed_length", action="store_true",
                    help="Feste Laenge: genau --max-pairs Paare, der SPRT stoppt NICHT, sondern "
                         "wird nur mitgeschrieben (sprt_first_crossing, sprt_decision_at_end); "
                         "sprt_verdict = FIXED_LENGTH, keine Champion-Uebernahme.")
    p.add_argument("--promote-winner", dest="promote_winner", action="store_true", default=True,
                    help="Setzt models/champion.txt automatisch auf --name-a, sobald der SPRT "
                         "signifikant zu dessen Gunsten entscheidet (Standard: an -- "
                         "paired_gating.py ist laut Design genau fuer Champion-Ablösungen "
                         "gedacht). Server braucht danach einen Neustart.")
    p.add_argument("--no-promote-winner", dest="promote_winner", action="store_false",
                    help="Deaktiviert die automatische Champion-Uebernahme (z.B. fuer reine "
                         "Ablations-/Experiment-Vergleiche, deren Sieger nicht der neue "
                         "Server-Default werden soll).")
    return p


def main(argv=None, recipe_pre=None) -> None:
    """`argv`/`recipe_pre` nur fuer Tests; als Skript gelten `sys.argv` und
    der Vorab-Parse am Modulkopf (`_RECIPE_PRE`)."""
    if recipe_pre is None:
        recipe_pre = _RECIPE_PRE
    p = build_parser()
    # Rezeptdatei: EIN zusaetzlicher Schritt statt `p.parse_args()`; ohne
    # --recipe ein normaler parse_args (plus --recipe/--class).
    try:
        args, recipe_overrides = apply_to_parser(
            p, argv,
            recipe_pre["recipe"] if recipe_pre else None,
            recipe_pre["class"] if recipe_pre else None,
            tool="paired_gating")
    except RecipeError as e:
        p.error(str(e))
    # `apply_to_parser` hebt `required` fuer Rezept-dests auf; null im Rezept
    # (Platzhalter) darf daraus kein Gating ohne Modell machen.
    for dest, flag in (("model_a", "--model-a"), ("model_b", "--model-b")):
        if getattr(args, dest) is None:
            p.error(f"{flag} fehlt (im Rezept null oder nicht gesetzt)")
    recipe_block = None
    expected_engine_config = None
    if recipe_pre:
        recipe_block = manifest_block(recipe_pre["recipe"], recipe_pre["recipe"].path,
                                      recipe_pre["class"], recipe_overrides)
        expected_engine_config = expected_engine_config_for(recipe_pre["recipe"], recipe_pre["class"]) or None

    sims_a = args.sims if args.sims is not None else args.sims_a
    sims_b = args.sims if args.sims is not None else args.sims_b
    c_puct_a = args.c_puct if args.c_puct is not None else args.c_puct_a
    c_puct_b = args.c_puct if args.c_puct is not None else args.c_puct_b
    try:
        validate_gating_params(args.block_size, args.max_pairs, args.sprt_p1, args.sprt_alpha, args.sprt_beta)
    except ValueError as e:
        p.error(str(e))
    if args.board_calls == "parallel":
        try:
            split_board_threads(args.threads)
        except ValueError as e:
            p.error(str(e))

    # Zielpfad VOR dem Lauf (2026-10-07): daneben liegt der Zwischenstand je
    # Block. Die Namen folgen derselben Ableitung wie in `run_paired_gating`.
    name_a_eff = args.name_a or os.path.basename(args.model_a)
    name_b_eff = args.name_b or os.path.basename(args.model_b)
    out_path = Path(args.out) if args.out else (
        Path(__file__).resolve().parent.parent / "evaluations"
        / f"paired_gating_result_{name_a_eff}_vs_{name_b_eff}.json"
    )
    partial_path = partial_path_for(out_path)

    try:
        result = run_paired_gating(
            args.model_a, args.model_b, name_a=args.name_a, name_b=args.name_b,
            sims_a=sims_a, sims_b=sims_b, c_puct_a=c_puct_a, c_puct_b=c_puct_b,
            block_size=args.block_size, max_pairs=args.max_pairs, sprt_p1=args.sprt_p1,
            sprt_alpha=args.sprt_alpha, sprt_beta=args.sprt_beta,
            base_seed=args.seed, threads=args.threads, promote_winner=args.promote_winner,
            spec_a=args.spec_a, spec_b=args.spec_b, log_games=args.log_games,
            expected_engine_config=expected_engine_config, recipe_block=recipe_block,
            partial_path=partial_path, resume=args.resume, fixed_length=args.fixed_length,
            board_calls=args.board_calls,
        )
    except IncompleteGamesError as e:
        # Abbruch-Artefakt statt Ergebnis: unter --out (bzw. dem Default-Pfad)
        # mit dem Zusatz `_ABORTED`, damit kein Auswerter es fuer ein fertiges
        # Gating haelt; kein Trend-Log, keine Champion-Uebernahme.
        rep = e.report
        base_out = out_path
        abort_path = base_out.with_name(base_out.stem + "_ABORTED" + base_out.suffix)
        abort_path.write_text(json.dumps(rep, indent=2), encoding="utf-8")
        print(f"ABBRUCH: {e}", flush=True)
        print(f"Abbruch-Artefakt: {abort_path}", flush=True)
        # Der Zwischenstand bleibt liegen (Stand nach dem letzten GEWERTETEN
        # Block). Ein --resume spielt den abgebrochenen Block erneut.
        if partial_path.exists():
            print(f"Zwischenstand bleibt liegen: {partial_path}", flush=True)
        raise SystemExit(2)

    # Atomar (2026-10-07): ein Abbruch mitten im Schreiben darf kein halbes
    # Artefakt hinterlassen, das eine Kette fuer fertig halten wuerde. Inhalt
    # byte-gleich zum frueheren `write_text(json.dumps(result, indent=2))`.
    write_json_atomic(out_path, result, indent=2)
    print(f"Ergebnis gespeichert: {out_path}")
    # Zwischenstand ist ein TRANSIENT (wie train.py `_resume.pth`): nach dem
    # fertigen Artefakt weg, sonst setzte ein spaeteres --resume einen fremden
    # Stand fort.
    if partial_path.exists():
        try:
            partial_path.unlink()
            print(f"Zwischenstand {partial_path.name} geloescht (Lauf vollstaendig).", flush=True)
        except OSError as e:
            print(f"  WARNUNG: Zwischenstand {partial_path} nicht loeschbar ({e!r}).", flush=True)
    # 2026-09-12: der Tracker zieht sein Intervall blockweise, wenn die Zeile ihre
    # Seed-Bloecke kennt; die Ableitung liest dieses Artefakt. Ein SPRT-Entscheid vor
    # dem Deckel ist ein Frueh-Stopp und gehoert als solcher ins Register.
    early = (" --early-stop" if result.get("sprt_verdict") not in ("UNDECIDED_CAP_REACHED", "FIXED_LENGTH")
             else "")
    print(f"  Register-Zusatz fuer elo_tracker add: --units-from-paired-artifact \"{out_path}\"{early}")


if __name__ == "__main__":
    main()
