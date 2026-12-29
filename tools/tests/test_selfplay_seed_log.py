# -*- coding: utf-8 -*-
"""Kein Chunk-Seed gelangt zweimal in den Korpus, auch nicht nach Retry, Teilrettung und Abbruch (Review 2026-12-28, M1).

Die Erzeugungsschleife ist die echte; ersetzt sind nur der Chunk-Prozess und die Rettung aus seiner Fortschrittsdatei.
"""
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import self_play  # noqa: E402
from selfplay_seed_log import next_free_seed, record_seed, seed_error, seed_log_path, used_seeds  # noqa: E402

BASE = 1000


class Killed(Exception):
    pass


class SeedLogFileTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.path = seed_log_path(tmp.name, "x")

    def test_without_log_every_seed_is_free(self):
        self.assertIsNone(next_free_seed(self.path))
        self.assertIsNone(seed_error(self.path, BASE))

    def test_half_written_line_does_not_spoil_the_next(self):
        record_seed(self.path, BASE, 2)
        with open(self.path, "a", encoding="utf-8") as f:
            f.write('\n{"seed": 10')
        record_seed(self.path, BASE + 1, 2)
        self.assertEqual(used_seeds(self.path), [BASE, BASE + 1])

    def test_error_names_the_next_free_seed(self):
        record_seed(self.path, BASE + 4, 2)
        self.assertIn(f"--seed {BASE + 5}", seed_error(self.path, BASE + 4))
        self.assertIsNone(seed_error(self.path, BASE + 5))


class ResumeTest(unittest.TestCase):
    """2 Partien je Chunk; `outcomes` je Versuch: 'ok', 'hang', 'partial' (1 Partie gerettet), 'kill' (Lauf stirbt)."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)
        self.saved = []

    def run_loop(self, games, seed, outcomes=()):
        outcomes = iter(outcomes)
        last = {}

        def steps(chunk_seed, n):
            return [{"game_id": f"s{chunk_seed}_g{i}", "state": {}} for i in range(n)]

        def chunk(mode, model, n, sims, c_puct, chunk_seed, *args, **kwargs):
            outcome = next(outcomes, "ok")
            last.update(seed=chunk_seed, outcome=outcome)
            if outcome == "kill":
                raise Killed
            return json.dumps(steps(chunk_seed, n)) if outcome == "ok" else None

        def recover(path):
            return [steps(last["seed"], 1)] if last["outcome"] == "partial" else []

        def flush(buffer, *args):
            self.saved += [s["game_id"] for s in buffer]

        with mock.patch.multiple(self_play, DATA_DIR=self.dir, _run_chunk_supervised=chunk, _flush=flush,
                                 _recover_partial_progress=recover, _write_run_manifest=mock.Mock(),
                                 _append_laufzeit=mock.Mock(), _keep_system_awake=mock.Mock(),
                                 _allow_system_sleep=mock.Mock()):
            self_play.generate_data("mcts", games, 5, "x", chunk=2, per_file=1, seed=seed)

    def resume(self, total):
        free = next_free_seed(seed_log_path(self.dir, "x"))
        self.run_loop(total - len(self.saved), free)

    def test_retry_then_abort_then_resume_has_no_duplicates(self):
        with self.assertRaises(Killed):
            self.run_loop(10, BASE, ["ok", "hang", "ok", "ok", "kill"])
        # Alte Regel "Basis + fertige Chunks" (drei) laege auf einem schon gespeicherten Chunk.
        self.assertIn(f"s{BASE + 3}_g0", self.saved)
        with self.assertRaises(SystemExit):
            self.run_loop(4, BASE + 3)
        self.resume(10)
        self.assertEqual(len(self.saved), 10)
        self.assertEqual(len(set(self.saved)), 10)

    def test_partially_recovered_chunk_is_not_replayed(self):
        with self.assertRaises(Killed):
            self.run_loop(6, BASE, ["partial", "kill"])
        self.resume(6)
        self.assertEqual(len(self.saved), 6)
        self.assertEqual(len(set(self.saved)), 6)

    def test_without_retry_resume_equals_undisturbed_run(self):
        with self.assertRaises(Killed):
            self.run_loop(8, BASE, ["ok", "ok", "kill"])
        self.resume(8)
        resumed, self.saved = self.saved, []
        seed_log_path(self.dir, "x").unlink()
        self.run_loop(8, BASE)
        self.assertEqual(resumed, self.saved)

    def test_random_seed_is_not_checked(self):
        record_seed(seed_log_path(self.dir, "x"), 2**31, 2)
        self.run_loop(2, None)
        self.assertEqual(len(self.saved), 2)


if __name__ == "__main__":
    unittest.main()
