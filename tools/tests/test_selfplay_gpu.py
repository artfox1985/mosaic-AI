# -*- coding: utf-8 -*-
"""`self_play.py --gpu` startet nur mit einer Kartenfassung, die gegen das installierte Wheel geprueft ist."""
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import selfplay_gpu  # noqa: E402
from selfplay_gpu import BUILD_INFO, activate_gpu_engine, file_sha256, gpu_config_error  # noqa: E402


class GpuEngineTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.dir = Path(temp.name)
        (self.dir / "mosaic_rust").mkdir()
        self.library = self.dir / "mosaic_rust" / "mosaic_rust.cp314-win_amd64.pyd"
        self.library.write_bytes(b"engine")
        self.write_info()
        patch = mock.patch.object(selfplay_gpu, "installed_engine_sha256", return_value="wheel")
        patch.start()
        self.addCleanup(patch.stop)

    def write_info(self, **changes):
        info = {"engine_sha256": file_sha256(self.library), "same_games_as_sha256": "wheel", **changes}
        (self.dir / BUILD_INFO).write_text(json.dumps(info), encoding="utf-8")

    def error(self, mode="network", chunk=500, threads=250):
        return gpu_config_error(mode, chunk, threads, self.dir)

    def test_verified_build_is_accepted(self):
        self.assertIsNone(self.error())

    def test_other_wheel_other_file_or_missing_proof_is_refused(self):
        self.write_info(same_games_as_sha256="older wheel")
        self.assertIn("nicht gegen das installierte Wheel", self.error())
        self.write_info(engine_sha256="x")
        self.assertIn("Bauprotokoll", self.error())
        (self.dir / BUILD_INFO).unlink()
        self.assertIn("keine Kartenfassung", self.error())

    def test_mode_and_sizes(self):
        self.assertIn("--mode network", self.error(mode="mcts"))
        self.assertIn("--chunk", self.error(chunk=50))
        self.assertIn("--threads", self.error(threads=0))

    def test_activation_reaches_child_processes(self):
        with mock.patch.dict(os.environ), mock.patch.object(sys, "path", list(sys.path)):
            info = activate_gpu_engine(self.dir)
            self.assertEqual(sys.path[0], str(self.dir))
            self.assertEqual(os.environ["MOSAIC_GPU_COLLECTOR"], "1")
        self.assertEqual(info["same_games_as_sha256"], "wheel")


if __name__ == "__main__":
    unittest.main()
