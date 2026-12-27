"""Waechter fuer `play_engine.py`: jedes mitgelieferte Netz spielt mit seiner eigenen Engine-Datei, und die kann alles,
was der Server von einer Partie verlangt."""
import hashlib
import json
import re
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(BASE_DIR))

import difficulty_levels as dl  # noqa: E402
from anchor_player import ANCHOR  # noqa: E402
import play_engine as pe  # noqa: E402

MODELS = BASE_DIR / "models"
TABLE = json.loads((MODELS / pe.TABLE).read_text(encoding="utf-8"))["engines"]
CHAMPION_FILE = MODELS / "champion.txt"
HAVE_ENGINES = all((MODELS / e["wheel"]).exists() for e in TABLE.values())


def fake_models(root: Path, content: bytes, sha: str) -> Path:
    with zipfile.ZipFile(root / "w.whl", "w") as z:
        z.writestr(f"mosaic_rust/{pe.BINARY}", content)
    (root / pe.TABLE).write_text(json.dumps({"engines": {"net": {"wheel": "w.whl", "binary_sha256": sha}}}), encoding="utf-8")
    return root


class FileTest(unittest.TestCase):
    def test_file_is_unpacked_once_and_checked(self):
        with tempfile.TemporaryDirectory() as d:
            models = fake_models(Path(d), b"engine", hashlib.sha256(b"engine").hexdigest())
            path = pe.engine_file("net", models)
            self.assertEqual(path.read_bytes(), b"engine")
            (models / "w.whl").unlink()  # im Release-Paket liegt nur die entpackte Datei
            self.assertEqual(pe.engine_file("net", models), path)
            path.write_bytes(b"other")
            with self.assertRaises(ValueError):
                pe.engine_file("net", models)

    def test_missing_engine_is_an_error_not_a_fallback(self):
        with tempfile.TemporaryDirectory() as d:
            models = fake_models(Path(d), b"engine", "0" * 64)
            (models / "w.whl").unlink()
            with self.assertRaises(ValueError):
                pe.engine_for("net", models, object())

    def test_live_engine_without_net_or_entry(self):
        live = object()
        with tempfile.TemporaryDirectory() as d:
            self.assertIs(pe.engine_for(None, Path(d), live), live)
            self.assertIs(pe.engine_for("net", Path(d), live), live)


class TableTest(unittest.TestCase):
    def test_anchor_has_an_entry_with_the_spec_of_its_package(self):
        entry = json.loads((MODELS / pe.TABLE).read_text(encoding="utf-8"))["heuristics"][ANCHOR]
        package = MODELS / "frozen_heuristics" / ANCHOR
        if package.exists():
            self.assertEqual(entry["spec"], json.loads((package / "spec.json").read_text(encoding="utf-8")))
            self.assertEqual(entry["wheel_sha256"], hashlib.sha256((MODELS / entry["wheel"]).read_bytes()).hexdigest())

    def test_unknown_heuristic_is_an_error(self):
        with tempfile.TemporaryDirectory() as d, self.assertRaises(ValueError):
            pe.heuristic_engine("hv9", Path(d))

    def test_shipped_nets_have_an_entry(self):
        self.assertIn(dl.TESSA, TABLE)
        if CHAMPION_FILE.exists():
            self.assertIn(CHAMPION_FILE.read_text(encoding="utf-8").strip(), TABLE)


@unittest.skipUnless(HAVE_ENGINES, "Wheels der Netze nicht im Arbeitsbaum")
class EngineTest(unittest.TestCase):
    def test_own_engine_offers_everything_the_server_calls(self):
        calls = set()
        for name, objects in (("server.py", "_rust|new_rust"), ("level_player.py", "game"), ("difficulty_levels.py", "game"),
                              ("guided_game.py", "copy|game"), ("teacher_player.py", "copy|game")):
            text = (BASE_DIR / name).read_text(encoding="utf-8")
            calls |= set(re.findall(rf"\b(?:{objects})\.([a-z_]+)\(", text))
        self.assertIn("ai_step_net_json", calls)
        for model in TABLE:
            engine = pe.engine_for(model, MODELS, None)
            self.assertEqual([c for c in sorted(calls) if not hasattr(engine.PyGame, c)], [], model)
            self.assertTrue(hasattr(engine, "FrozenWorkerEngine"))
            self.assertTrue(hasattr(engine, "apply_action_states_json_batch"))

    def test_own_engine_is_not_the_installed_one(self):
        import mosaic_rust as live
        for model in TABLE:
            self.assertIsNot(pe.engine_for(model, MODELS, live).PyGame, live.PyGame)
        self.assertIs(sys.modules["mosaic_rust"], live)


if __name__ == "__main__":
    unittest.main()
