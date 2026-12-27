"""Erklaervideo-Weg (Teilabrufe, fehlende Datei) und Release-Name aus dem Champion."""
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

BASE_DIR = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(BASE_DIR), str(BASE_DIR / "tools")]

from flask import Flask  # noqa: E402

import build_release  # noqa: E402
import tutorial_video  # noqa: E402


class TutorialVideoTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        app = Flask(__name__)
        tutorial_video.register(app, self.root)
        self.client = app.test_client()

    def test_missing_video_is_404(self):
        self.assertEqual(self.client.head("/tutorial.mp4").status_code, 404)

    def test_project_and_bundle_location_serve_ranges(self):
        for folder, content in (("dist", b"0123456789"), ("video", b"abcdefghij")):
            (self.root / folder).mkdir()
            (self.root / folder / tutorial_video.VIDEO_NAME).write_bytes(content)
            with self.client.get("/tutorial.mp4", headers={"Range": "bytes=2-4"}) as response:
                self.assertEqual((response.status_code, response.data), (206, content[2:5]))
                self.assertEqual(response.mimetype, "video/mp4")


class ReleaseNameTest(unittest.TestCase):
    def name_for(self, champion):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "models").mkdir()
            (root / "engine").mkdir()
            (root / "models" / "champion.txt").write_text(champion + "\n", encoding="utf-8")
            (root / "engine" / "pyproject.toml").write_text('version = "2.0.0"\n', encoding="utf-8")
            with mock.patch.object(build_release, "PROJECT_ROOT", root):
                return build_release.release_name()

    def test_entity_and_old_line(self):
        self.assertEqual(self.name_for("g4-b20s2_leafeu"), "Mosaic-AI_v2.0-alpha-g4")
        self.assertEqual(self.name_for("v35-b16_brierbest"), "Mosaic-AI_v2.0-alpha35")

    def test_unknown_line_stops(self):
        with self.assertRaises(SystemExit):
            self.name_for("test")


if __name__ == "__main__":
    unittest.main()
