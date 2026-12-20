"""Tests der SR5-Sonde (tools/probes/round5_enumeration_probe.py) mit Attrappe des Rust-Einstiegs."""
import json
import pickle
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import round5_enumeration_probe as probe  # noqa: E402


def _cmp(gain, complete=True, same_step=None, gap_big=0, wall=0.01, steps=10, bestand_wall=0.005):
    """Ausgabe-Attrappe im Format von round5_enumeration_compare_from_json."""
    b_score = 20
    e_score = b_score + gain
    return {
        "bestand": {"first_step": "x", "final_score": b_score, "points": 5, "leaves": 3, "leaf_cap_hit": False,
                    "steps": 7, "budget_exhausted": False, "wall_s": bestand_wall},
        "enumeration": {"first_step": "y", "final_score": e_score, "points": 5, "completions": 4, "steps": steps,
                        "budget_exhausted": not complete, "cap_hit": False, "complete": complete,
                        "node_budget": 20000, "max_completions": 512, "wall_s": wall},
        "enumeration_big": {"first_step": "y", "final_score": e_score + gap_big, "points": 5, "completions": 9,
                            "steps": steps * 10, "budget_exhausted": False, "cap_hit": False, "complete": True,
                            "node_budget": 200000, "max_completions": 5120, "wall_s": wall * 10},
        "same_step": gain == 0 if same_step is None else same_step,
        "gain": gain,
        "gain_big": gain + gap_big,
        "gap_big_vs_enumeration": gap_big,
        "player": 0,
    }


def _record(game_id, player, phase="tiling", rnd=5):
    return {"game_id": game_id, "player": player, "state": {"phase": phase, "round": rnd, "current_player": player}}


def _rows(spec):
    rows = []
    for (gid, player, is_start, kw) in spec:
        r = _cmp(**kw)
        r.update({"game_id": gid, "player": player, "is_start": is_start})
        rows.append(r)
    return rows


class ProbeTests(unittest.TestCase):
    def setUp(self):
        self._td = tempfile.TemporaryDirectory()
        self.addCleanup(self._td.cleanup)
        self.tmp = Path(self._td.name)

    def test_read_file_list_skips_comments_and_blank(self):
        p = self.tmp / "list.txt"
        p.write_text("# Kopf\n\na.pkl\n  b.pkl  \n#c.pkl\n", encoding="utf-8")
        self.assertEqual(probe.read_file_list(p), ["a.pkl", "b.pkl"])

    def test_is_round5_tiling_filters_phase_and_round(self):
        self.assertTrue(probe.is_round5_tiling(_record("g", 0)))
        self.assertFalse(probe.is_round5_tiling(_record("g", 0, rnd=4)))
        self.assertFalse(probe.is_round5_tiling(_record("g", 0, phase="drafting")))
        self.assertFalse(probe.is_round5_tiling({"state": None}))

    def _dump(self, name, recs):
        f = self.tmp / name
        with open(f, "wb") as fh:
            pickle.dump(recs, fh)
        return f

    def test_collect_marks_first_record_per_game_and_board(self):
        recs = [_record("g1", 0), _record("g1", 0), _record("g1", 1), _record("g2", 0),
                _record("g2", 1, rnd=4), _record("g2", 1, phase="drafting")]
        f = self._dump("c.pkl", recs)
        calls = []

        def compare(state_json, player):
            calls.append((json.loads(state_json)["round"], player))
            return _cmp(1)

        got = probe.collect([f], compare, log=lambda *a, **k: None)
        self.assertEqual((got["files_read"], got["records_seen"]), (1, 6))
        self.assertEqual([c[0] for c in calls], [5, 5, 5, 5])
        self.assertEqual([r["is_start"] for r in got["rows"]], [True, False, True, True])
        self.assertEqual([r["game_id"] for r in got["rows"]], ["g1", "g1", "g1", "g2"])
        # max_states bricht ab
        f = self._dump("c2.pkl", [_record("g", 0)] * 5)
        got = probe.collect([f], lambda s, p: _cmp(0), log=lambda *a, **k: None, max_states=2)
        self.assertEqual(len(got["rows"]), 2)

    def _summarize_numbers_with_n_and_base(self):
        rows = _rows([
            ("g1", 0, True, dict(gain=2)),
            ("g1", 0, False, dict(gain=0)),
            ("g1", 1, True, dict(gain=1)),
            ("g2", 0, True, dict(gain=0, complete=False, gap_big=3)),
        ])
        s = probe.summarize(rows)
        self.assertEqual((s["entscheide"]["wert"], s["entscheide"]["n"]), (4, 4))
        self.assertEqual(s["vollstaendige_aufzaehlung"]["wert"], 0.75)
        self.assertEqual(s["budget_gerissen_gesamt"]["wert"], 0.25)
        self.assertEqual(s["andere_wahl"]["wert"], 0.5)  # Gewinn 2 und 1
        self.assertEqual((s["gewinn_je_entscheid"]["wert"], s["gewinn_je_entscheid"]["n"]), (0.75, 4))
        # Tiling-Beginn: Zeilen 1, 3, 4 -> Gewinne 2, 1, 0
        self.assertEqual(s["gewinn_je_tiling_beginn"]["n"], 3)
        self.assertAlmostEqual(s["gewinn_je_tiling_beginn"]["wert"], 1.0)
        # je Partie: g1 = 2 + 1, g2 = 0 -> Mittel 1,5 bei n = 2
        self.assertEqual((s["gewinn_je_partie"]["n"], s["gewinn_je_partie"]["wert"]), (2, 1.5))
        t = s["gerissen_abstand_gross_gegen_standard"]
        self.assertEqual((t["wert"], t["n"]), (3.0, 1))
        for key, m in s.items():
            if isinstance(m, dict) and "wert" in m:
                self.assertTrue(m["grundmenge"] and m["einheit"], key)
        self.assertEqual(s["kosten"]["aufzaehlung_schritte"]["n"], 4)
        self.assertFalse(s["schwelle_nullbefund"]["gewinn_je_partie_unter_0_2"])

    def _summarize_handles_empty_and_no_torn(self):
        s = probe.summarize([])
        self.assertEqual(s["entscheide"]["wert"], 0)
        self.assertIsNone(s["vollstaendige_aufzaehlung"]["wert"])
        s = probe.summarize(_rows([("g", 0, True, dict(gain=0))]))
        self.assertEqual(s["gerissen_abstand_gross_gegen_standard"]["n"], 0)
        self.assertIsNone(s["gerissen_abstand_gross_gegen_standard"]["wert"])

    def _summarize_skips_rows_without_stock_choice(self):
        no_choice = _cmp(0)
        no_choice["bestand"].update({"has_choice": False, "first_step": None, "final_score": None, "points": None})
        no_choice.update({"same_step": False, "gain": None, "gain_big": None, "gap_big_vs_enumeration": 0})
        no_choice.update({"game_id": "g", "player": 1, "is_start": True})
        good = _cmp(2)
        good.update({"game_id": "g", "player": 0, "is_start": True})
        s = probe.summarize([good, no_choice])
        self.assertEqual(s["bestand_ohne_wahl"]["wert"], 0.5)
        self.assertEqual((s["andere_wahl"]["wert"], s["andere_wahl"]["n"]), (1.0, 1))
        self.assertEqual((s["gewinn_je_entscheid"]["wert"], s["gewinn_je_entscheid"]["n"]), (2.0, 1))
        self.assertEqual((s["gewinn_je_partie"]["wert"], s["gewinn_je_partie"]["n"]), (2.0, 1))
        self.assertEqual(s["eigener_endstand"]["bestand"]["n"], 1)

    def test_summarize_cases(self):
        for name in ("numbers_with_n_and_base", "handles_empty_and_no_torn", "skips_rows_without_stock_choice"):
            with self.subTest(case=name):
                getattr(self, "_summarize_" + name)()

    def test_main_writes_result_with_runtime_block(self):
        self._dump("c.pkl", [_record("g1", 0), _record("g1", 1)])
        lst = self.tmp / "list.txt"
        lst.write_text("c.pkl\n", encoding="utf-8")
        out = self.tmp / "out.json"
        with mock.patch.object(probe, "default_compare", lambda big_factor: (lambda s, p: _cmp(1))):
            rc = probe.main(["--list", str(lst), "--data-dir", str(self.tmp), "--max-files", "1",
                             "--out", str(out)])
        self.assertEqual(rc, 0)
        res = json.loads(out.read_text(encoding="utf-8"))
        self.assertEqual(set(res["laufzeit"]), {"wanduhr_s", "cpu_s", "threads", "s_je_partie"})
        self.assertEqual(res["partien"], 1)
        self.assertEqual(res["kennzahlen"]["entscheide"]["wert"], 2)


if __name__ == "__main__":
    unittest.main()
