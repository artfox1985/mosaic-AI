# -*- coding: utf-8 -*-
"""`--board-calls {sequential,parallel}` in `tools/paired_gating.py` (2026-12-04).

Keine Engine: `mr.net_vs_net_arena_match` ist eine Attrappe, die ihre
Argumente mitschreibt und ein JSON zurueckgibt, an dem man den Aufruf
wiedererkennt.

Geprueft:
  (a) `sequential` ruft in der alten Reihenfolge mit den alten Argumenten
      (beide Aufrufe mit der vollen Thread-Zahl, ohne `log_games`-Argument,
      wenn der Schalter aus ist);
  (b) `parallel` liefert dieselben raw1/raw2, egal welcher Aufruf zuerst fertig
      wird (vertauschte Wartezeiten), und die zwei Aufrufe laufen tatsaechlich
      gleichzeitig (Schranke fuer zwei Teilnehmer);
  (c) eine Ausnahme im zweiten (und im ersten) Aufruf kommt beim Aufrufer an,
      der TypeError-Zweig fuer `log_games` greift auch parallel;
  (d) die Thread-Aufteilung (`split_board_threads`) und die an die Aufrufe
      gereichten `num_threads`;
  dazu: `run_paired_gating` schreibt `laufzeit.board_calls` nur bei `parallel`
  (ohne Schalter bleibt der Block schluesselgleich), `threads` bleibt
  die eingestellte Zahl, Partien/Wertung sind in beiden Betriebsarten gleich,
  und die CLI kennt den Schalter (Default `sequential`).
"""
from __future__ import annotations

import io
import json
import sys
import threading
import time
import types
import unittest
from pathlib import Path
from unittest import mock

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))

import paired_gating as pg  # noqa: E402


class FakeEngine:
    """Attrappe fuer `mosaic_rust`. Jeder Aufruf liefert `n_games` Records, die
    den Aufruf (Modellreihenfolge, Seed, Index) tragen; Brett 0 gewinnt."""

    def __init__(self, delays: dict | None = None, barrier: threading.Barrier | None = None,
                 fail_on: tuple | None = None, exc: BaseException | None = None):
        self.calls = []
        self.lock = threading.Lock()
        self.delays = delays or {}
        self.barrier = barrier
        self.fail_on = fail_on
        self.exc = exc
        self.finish_order = []

    def net_vs_net_arena_match(self, model_a, model_b, **kw):
        with self.lock:
            self.calls.append(((model_a, model_b), dict(kw)))
        if self.barrier is not None:
            self.barrier.wait()
        time.sleep(self.delays.get((model_a, model_b), 0.0))
        if self.fail_on == (model_a, model_b):
            raise self.exc
        with self.lock:
            self.finish_order.append((model_a, model_b))
        records = [{"winner": 0, "scores": [30, 20], "total_floor": [1, 2], "completed": True,
                    "call": [model_a, model_b], "seed": kw["seed"], "i": i,
                    **({"log": [f"{model_a} {model_b} {i}"]} if kw.get("log_games") else {})}
                   for i in range(kw["n_games"])]
        return json.dumps(records)


ARGS = dict(model_a="a.onnx", model_b="b.onnx", sims_a=11, sims_b=22, c_puct_a=1.5,
            c_puct_b=2.5, n=5, seed=4242, threads=14, spec_a="sa.json", spec_b="sb.json")


def call_block(mr, **overrides):
    kw = {**ARGS, **overrides}
    return pg.play_pair_block(mr, kw.pop("model_a"), kw.pop("model_b"), kw.pop("sims_a"),
                              kw.pop("sims_b"), kw.pop("c_puct_a"), kw.pop("c_puct_b"),
                              kw.pop("n"), kw.pop("seed"), kw.pop("threads"), **kw)


EXPECTED_CALL_1 = (("a.onnx", "b.onnx"),
                   dict(sims_a=11, sims_b=22, n_games=5, seed=4242, num_threads=14, c_puct_a=1.5,
                        c_puct_b=2.5, spec_a="sa.json", spec_b="sb.json"))
EXPECTED_CALL_2 = (("b.onnx", "a.onnx"),
                   dict(sims_a=22, sims_b=11, n_games=5, seed=4242, num_threads=14, c_puct_a=2.5,
                        c_puct_b=1.5, spec_a="sb.json", spec_b="sa.json"))


def with_threads(call, num_threads):
    (models, kw) = call
    return models, {**kw, "num_threads": num_threads}


class SequentialIsTheOldPath(unittest.TestCase):
    def test_order_and_arguments_unchanged(self):
        mr = FakeEngine()
        g1, g2 = call_block(mr)
        self.assertEqual(mr.calls, [EXPECTED_CALL_1, EXPECTED_CALL_2])
        self.assertEqual([r["call"] for r in g1], [["a.onnx", "b.onnx"]] * 5)
        self.assertEqual([r["call"] for r in g2], [["b.onnx", "a.onnx"]] * 5)

    def test_default_equals_explicit_sequential(self):
        mr_default, mr_explicit = FakeEngine(), FakeEngine()
        self.assertEqual(call_block(mr_default), call_block(mr_explicit, board_calls="sequential"))
        self.assertEqual(mr_default.calls, mr_explicit.calls)

    def test_log_games_only_added_when_on(self):
        mr = FakeEngine()
        call_block(mr, log_games=True)
        self.assertTrue(all(kw.get("log_games") is True for _, kw in mr.calls))

    def test_unknown_mode_is_rejected(self):
        with self.assertRaises(ValueError):
            call_block(FakeEngine(), board_calls="both")


class ParallelGivesTheSameResult(unittest.TestCase):
    def test_same_raw1_raw2_regardless_of_finish_order(self):
        sequential = call_block(FakeEngine())
        for delays in ({("a.onnx", "b.onnx"): 0.3, ("b.onnx", "a.onnx"): 0.0},
                       {("a.onnx", "b.onnx"): 0.0, ("b.onnx", "a.onnx"): 0.3}):
            mr = FakeEngine(delays=delays)
            got = call_block(mr, board_calls="parallel")
            self.assertEqual(got, sequential)
            slow = max(delays, key=delays.get)
            self.assertEqual(mr.finish_order[-1], slow)   # die Wartezeit hat gewirkt

    def test_both_calls_run_at_the_same_time(self):
        # Sequenziell kaeme der zweite Aufruf nie an der Schranke an.
        mr = FakeEngine(barrier=threading.Barrier(2, timeout=10))
        call_block(mr, board_calls="parallel")
        self.assertEqual(len(mr.calls), 2)

    def test_arguments_equal_sequential_except_threads(self):
        mr = FakeEngine()
        call_block(mr, board_calls="parallel")
        by_models = {models: (models, kw) for models, kw in mr.calls}
        self.assertEqual(by_models[("a.onnx", "b.onnx")], with_threads(EXPECTED_CALL_1, 7))
        self.assertEqual(by_models[("b.onnx", "a.onnx")], with_threads(EXPECTED_CALL_2, 7))


class ParallelPassesExceptionsThrough(unittest.TestCase):
    def test_exception_in_second_call_reaches_caller(self):
        mr = FakeEngine(fail_on=("b.onnx", "a.onnx"), exc=ValueError("Netz B kaputt"))
        with self.assertRaisesRegex(ValueError, "Netz B kaputt"):
            call_block(mr, board_calls="parallel")

    def test_exception_in_first_call_reaches_caller(self):
        mr = FakeEngine(fail_on=("a.onnx", "b.onnx"), exc=RuntimeError("Netz A kaputt"),
                        delays={("b.onnx", "a.onnx"): 0.1})
        with self.assertRaisesRegex(RuntimeError, "Netz A kaputt"):
            call_block(mr, board_calls="parallel")

    def test_type_error_without_log_games_is_reraised(self):
        mr = FakeEngine(fail_on=("b.onnx", "a.onnx"), exc=TypeError("falsche Signatur"))
        with self.assertRaises(TypeError):
            call_block(mr, board_calls="parallel")

    def test_type_error_with_log_games_becomes_system_exit(self):
        mr = FakeEngine(fail_on=("b.onnx", "a.onnx"), exc=TypeError("unexpected keyword log_games"))
        with self.assertRaises(SystemExit) as ctx:
            call_block(mr, board_calls="parallel", log_games=True)
        self.assertIn("log_games", str(ctx.exception))


class ThreadSplit(unittest.TestCase):
    def test_split_values(self):
        self.assertEqual(pg.split_board_threads(14), (7, 7))
        self.assertEqual(pg.split_board_threads(15), (8, 7))
        self.assertEqual(pg.split_board_threads(10), (5, 5))
        self.assertEqual(pg.split_board_threads(2), (1, 1))
        self.assertEqual(pg.split_board_threads(0), (0, 0))
        for t in range(2, 40):
            a, b = pg.split_board_threads(t)
            self.assertEqual(a + b, t)
            self.assertGreaterEqual(min(a, b), 1)

    def test_one_and_negative_are_rejected(self):
        for t in (1, -1):
            with self.assertRaises(ValueError):
                pg.split_board_threads(t)

    def test_odd_threads_reach_the_calls(self):
        mr = FakeEngine()
        call_block(mr, board_calls="parallel", threads=15)
        by_models = {models: kw["num_threads"] for models, kw in mr.calls}
        self.assertEqual(by_models, {("a.onnx", "b.onnx"): 8, ("b.onnx", "a.onnx"): 7})

    def test_parallel_with_one_thread_fails_before_any_call(self):
        mr = FakeEngine()
        with self.assertRaises(ValueError):
            call_block(mr, board_calls="parallel", threads=1)
        self.assertEqual(mr.calls, [])


def run_gating(mr, **overrides) -> dict:
    kwargs = dict(name_a="A", name_b="B", sims_a=10, sims_b=10, block_size=5, max_pairs=10,
                  base_seed=777, threads=14, fixed_length=True, log_games=False)
    kwargs.update(overrides)
    mr_module = types.ModuleType("mosaic_rust")
    mr_module.net_vs_net_arena_match = mr.net_vs_net_arena_match
    with mock.patch.dict(sys.modules, {"mosaic_rust": mr_module}), \
            mock.patch.object(pg, "append_run", lambda **_: None), \
            mock.patch("sys.stdout", new_callable=io.StringIO):
        return pg.run_paired_gating("a.onnx", "b.onnx", **kwargs)


class GatingArtefact(unittest.TestCase):
    def test_runtime_block_names_the_mode_and_keeps_total_threads(self):
        seq = run_gating(FakeEngine())
        par = run_gating(FakeEngine(), board_calls="parallel")
        # ohne Schalter bleibt der Block schluesselgleich zum Bestand
        self.assertNotIn("board_calls", seq["laufzeit"])
        self.assertEqual(par["laufzeit"]["board_calls"], "parallel")
        self.assertEqual(set(par["laufzeit"]) - set(seq["laufzeit"]), {"board_calls"})
        self.assertEqual(seq["laufzeit"]["threads"], 14)
        self.assertEqual(par["laufzeit"]["threads"], 14)
        for key in ("wanduhr_s", "cpu_s", "s_je_partie"):
            self.assertIn(key, par["laufzeit"])

    def test_scoring_identical_in_both_modes(self):
        seq = run_gating(FakeEngine(), log_games=True)
        par = run_gating(FakeEngine(delays={("a.onnx", "b.onnx"): 0.05}), board_calls="parallel",
                         log_games=True)
        skip = {"laufzeit", "blocks", "mosaic_env"}
        self.assertEqual({k: v for k, v in seq.items() if k not in skip},
                         {k: v for k, v in par.items() if k not in skip})
        # Blockzeilen bis auf die Blockdauer gleich (paired_gating.py add_block: `duration_s`)
        self.assertEqual(len(seq["blocks"]), len(par["blocks"]))
        for b_seq, b_par in zip(seq["blocks"], par["blocks"]):
            drop = lambda b: {k: v for k, v in b.items() if k != "duration_s"}
            self.assertEqual(drop(b_seq), drop(b_par))

    def test_parallel_with_one_thread_fails_before_the_first_block(self):
        mr = FakeEngine()
        with self.assertRaises(ValueError):
            run_gating(mr, board_calls="parallel", threads=1)
        self.assertEqual(mr.calls, [])


class CliKnowsTheSwitch(unittest.TestCase):
    def test_flag_parses_and_defaults_to_sequential(self):
        parser = pg.build_parser()
        base = ["--model-a", "a.onnx", "--model-b", "b.onnx"]
        self.assertEqual(parser.parse_args(base).board_calls, "sequential")
        self.assertEqual(parser.parse_args(base + ["--board-calls", "parallel"]).board_calls,
                         "parallel")
        with mock.patch("sys.stderr", new_callable=io.StringIO), self.assertRaises(SystemExit):
            parser.parse_args(base + ["--board-calls", "both"])


if __name__ == "__main__":
    unittest.main()
