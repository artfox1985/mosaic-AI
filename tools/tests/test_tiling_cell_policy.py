# -*- coding: utf-8 -*-
"""S1 des Netz-Tilings, Python-Teil (`evaluations/PREREG_entity_net_tiling.md` par.4i-b, P2).

Geprueft wird:

1. Spiegel: `neural_net.tiling_cell_action_id` gegen `features.rs::tiling_cell_action_id`. Die
   Rust-Formel wird aus dem QUELLTEXT gelesen und fuer alle 3 x 3 x 4 Eingaben ausgewertet (Bauform
   wie `test_action_id_mirror.py`: kein gebautes Wheel als Wahrheit, das koennte aelter sein als der
   Quellstand). Dazu Basis, Anzahl und `NUM_ACTIONS` in config.py, features.rs und net_mcts.rs.
2. `corpus_dataset.tiling_cell_policy_target`: Ziel nur an S0-Platzierungsschritten, Maske nur
   legale Zellen; Loeser-, S1-, Chip- und End-Schritte ohne Ziel.
3. Knopf `MOSAIC_TILING_CELL_POLICY` in BEIDEN Cache-Schluesseln (Fenster und Block), nur wenn
   gesetzt.
4. Cache-Bau aus einer echten Partie des installierten Wheels: ohne Knopf ist der Cache Byte fuer
   Byte derselbe, ob die Records `chooser == "s0"` tragen oder nicht; mit Knopf tragen genau die
   S0-Platzierungsschritte `pol_w = 1`, ein One-hot auf die Zell-ID und eine Maske ueber die legalen
   Zellen, alle anderen Zeilen bleiben wie ohne Knopf.

Stil unittest (pre-commit-Hook laeuft `unittest discover`). Kein stiller Skip: fehlt das Wheel,
faellt Teil 4 mit ImportError.
"""
from __future__ import annotations

import json
import os
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import h5py
import numpy as np

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))

import config  # noqa: E402
import corpus_dataset  # noqa: E402
import file_cache_key  # noqa: E402
import neural_net  # noqa: E402
from corpus_io import dump_records  # noqa: E402

FEATURES_RS = REPO / "engine" / "src" / "features.rs"
NET_MCTS_RS = REPO / "engine" / "src" / "net_mcts.rs"
KNOB = "MOSAIC_TILING_CELL_POLICY"
FILE_NAME = "selfplay_s1cell_test_20261207_0000_g1.pkl"


def rust_tiling_cell_action_id():
    """Die Rust-Funktion als Python-Aufrufbares, aus ihren zwei `let`-Zeilen und dem Rueckgabeausdruck.

    Uebersetzt werden nur `x.min(5)` -> `min(x, 5)` und die Ganzzahldivision; jede andere Bauform
    der Funktion laesst die Regexe scheitern, dann faellt der Test laut statt still zu passen.
    """
    text = FEATURES_RS.read_text(encoding="utf-8")
    start = text.index("pub fn tiling_cell_action_id(")
    body = text[start:text.index("\n}\n", start)]
    exprs = {}
    for name in ("row6", "col6"):
        m = re.search(rf"let {name} = \((.*?)\)\.min\(5\);", body)
        assert m is not None, f"{name} nicht in der erwarteten Bauform in features.rs"
        exprs[name] = m.group(1).replace("/", "//")
    ret = body.strip().splitlines()[-1].strip()
    assert ret == "TILING_CELL_ACTION_ID_BASE + row6 * 6 + col6", f"Rueckgabe geaendert: {ret!r}"
    base = rust_const(FEATURES_RS, "TILING_CELL_ACTION_ID_BASE")

    def f(slot_row, slot_col, space_index):
        env = {"slot_row": slot_row, "slot_col": slot_col, "space_index": space_index}
        row6 = min(eval(exprs["row6"], {}, env), 5)  # noqa: S307 (Literal aus dem eigenen Quelltext)
        col6 = min(eval(exprs["col6"], {}, env), 5)  # noqa: S307
        return base + row6 * 6 + col6
    return f


def rust_const(path: Path, name: str) -> int:
    m = re.search(rf"pub(?:\(crate\))? const {name}: usize = (\d+);", path.read_text(encoding="utf-8"))
    assert m is not None, f"{name} nicht in {path.name} gefunden"
    return int(m.group(1))


def tiling_action(pattern_row, slot_row, slot_col, space_index, player=0):
    return {"type": "tiling", "player": player, "pattern_row": pattern_row, "slot_row": slot_row,
            "slot_col": slot_col, "space_index": space_index}


class CellIdMirror(unittest.TestCase):
    def test_mirrors_match_rust(self):
        with self.subTest(case="constants_match_rust"):
            self.assertEqual(neural_net.TILING_CELL_ACTION_ID_BASE, rust_const(FEATURES_RS, "TILING_CELL_ACTION_ID_BASE"))
            self.assertEqual(neural_net.TILING_CELL_ACTION_COUNT, rust_const(FEATURES_RS, "TILING_CELL_ACTION_COUNT"))
            # S3 (par.4i-h-7): Rust-NUM_ACTIONS ist der VOLLE Raum (467); die Python-Breite ist ohne Knopf
            # MOSAIC_CHIP_POLICY der S1-Raum (451, Zell-IDs sind die letzten).
            self.assertEqual(config.NUM_ACTIONS_CHIP, rust_const(NET_MCTS_RS, "NUM_ACTIONS"))
            self.assertEqual(config.NUM_ACTIONS_BASE,
                             neural_net.TILING_CELL_ACTION_ID_BASE + neural_net.TILING_CELL_ACTION_COUNT)
            self.assertEqual(neural_net.NUM_ACTIONS, config.NUM_ACTIONS)
        rust = rust_tiling_cell_action_id()
        for sr in range(3):
            for sc in range(3):
                for si in range(4):
                    with self.subTest(case="python_formula_matches_rust_source", sr=sr, sc=sc, si=si):
                        self.assertEqual(neural_net.tiling_cell_action_id(sr, sc, si), rust(sr, sc, si))

    def test_cell_ids(self):
        with self.subTest(case="bijective_on_rule_conform_placements"):
            # Wie der Rust-Test `tiling_cell_action_id_is_bijective_on_rule_conform_placements`:
            # `slot_row = pattern_row // 2`, `space_index` aus der passenden Teilreihe; alle 36
            # Zell-IDs verschieden, im Bereich 415..450, Zeile = Musterreihe.
            seen = set()
            for pr in range(6):
                for sc in range(3):
                    for si in ((pr % 2) * 2, (pr % 2) * 2 + 1):
                        cid = neural_net.tiling_cell_action_id_of(tiling_action(pr, pr // 2, sc, si))
                        self.assertTrue(415 <= cid <= 450, cid)
                        self.assertEqual((cid - 415) // 6, pr)
                        self.assertEqual((cid - 415) % 6, sc * 2 + si % 2)
                        self.assertNotIn(cid, seen)
                        seen.add(cid)
            self.assertEqual(len(seen), 36)
        with self.subTest(case="old_tiling_id_unchanged_and_other_types_have_no_cell"):
            a = tiling_action(3, 1, 2, 3)
            self.assertEqual(neural_net.action_to_id(a), 274 + 3 * 9 + 3 + 2)
            self.assertIsNone(neural_net.tiling_cell_action_id_of({"type": "use_chips", "pattern_row": 2}))
            self.assertIsNone(neural_net.tiling_cell_action_id_of({"type": "end_tiling"}))
            no_space = {k: v for k, v in a.items() if k != "space_index"}
            self.assertIsNone(neural_net.tiling_cell_action_id_of(no_space))


def tiling_record(chooser, played, valid):
    rec = {"policy": [{"action": played, "prob": 1.0}], "valid_actions": valid}
    if chooser is not None:
        rec["tiling_choice"] = {"chooser": chooser}
    return rec


class PolicyTarget(unittest.TestCase):
    VALID = [tiling_action(2, 1, 0, 0), tiling_action(2, 1, 0, 1), tiling_action(2, 1, 2, 1),
             {"type": "use_chips", "player": 0, "pattern_row": 4}]

    def test_policy_target(self):
        with self.subTest(case="s0_placement_gets_one_hot_on_its_cell_and_legal_cell_mask"):
            played = self.VALID[1]
            target, legal = corpus_dataset.tiling_cell_policy_target(tiling_record("s0", played, self.VALID))
            self.assertEqual(target, 415 + 2 * 6 + 1)
            self.assertEqual(legal, [415 + 2 * 6 + 0, 415 + 2 * 6 + 1, 415 + 2 * 6 + 5])
        with self.subTest(case="played_cell_is_in_the_mask_even_if_valid_actions_miss_it"):
            played = tiling_action(0, 0, 1, 0)
            target, legal = corpus_dataset.tiling_cell_policy_target(
                tiling_record("s0", played, self.VALID[:1]))
            self.assertIn(target, legal)
        cases = {
            "solver": tiling_record("solver", self.VALID[0], self.VALID),
            "s1": tiling_record("s1", self.VALID[0], self.VALID),
            "no_field": tiling_record(None, self.VALID[0], self.VALID),
            "chips": tiling_record("s0", self.VALID[3], self.VALID),
            "end": tiling_record("s0", {"type": "end_tiling"}, [{"type": "end_tiling"}]),
            "no_space_index": tiling_record(
                "s0", {k: v for k, v in self.VALID[0].items() if k != "space_index"}, self.VALID),
        }
        for name, rec in cases.items():
            with self.subTest(case="no_target_outside_s0_placements", record=name):
                self.assertIsNone(corpus_dataset.tiling_cell_policy_target(rec))


def s2_record(entries, valid):
    """S2-Record wie self_play.rs `tiling_step_with_variant` ihn schreibt: `policy` = je legaler
    Platzierung ein Eintrag (gespielte zuerst), `tiling_choice.chooser == "s2"`."""
    return {"policy": [{"action": a, "prob": p} for a, p in entries], "valid_actions": valid,
            "tiling_choice": {"chooser": "s2", "s2_changed": False, "s2_sims": 16, "s2_evals": 5}}


class S2PolicyDistribution(unittest.TestCase):
    """Luecke zwischen S2 (Engine) und P2 (Datensatz): S2-Records tragen unter dem Knopf die volle
    completed-Q-Verteilung ueber die Zell-IDs; S0 bleibt das One-hot."""
    VALID = PolicyTarget.VALID

    def test_distribution(self):
        with self.subTest(case="s2_record_gives_normalized_full_distribution_over_cells"):
            rec = s2_record([(self.VALID[2], 0.5), (self.VALID[0], 0.3), (self.VALID[1], 0.2)], self.VALID)
            probs, legal = corpus_dataset.tiling_cell_policy_distribution(rec)
            self.assertEqual(legal, [415 + 12 + 0, 415 + 12 + 1, 415 + 12 + 5])
            self.assertEqual(set(probs), set(legal))
            self.assertAlmostEqual(probs[415 + 12 + 5], 0.5)
            self.assertAlmostEqual(probs[415 + 12 + 0], 0.3)
            self.assertAlmostEqual(sum(probs.values()), 1.0)
        with self.subTest(case="s2_masses_are_renormalized_and_merged_per_cell"):
            # Zwei Musterreihen auf dieselbe Zelle: Massen addiert; Summe 2 -> normiert.
            same_cell = tiling_action(3, 1, 0, 1)
            rec = s2_record([(self.VALID[1], 1.0), (same_cell, 0.6), (self.VALID[0], 0.4)], self.VALID)
            probs, _ = corpus_dataset.tiling_cell_policy_distribution(rec)
            self.assertAlmostEqual(probs[415 + 12 + 1], 0.8)
            self.assertAlmostEqual(probs[415 + 12 + 0], 0.2)
        with self.subTest(case="s0_distribution_is_the_one_hot"):
            rec = tiling_record("s0", self.VALID[1], self.VALID)
            probs, legal = corpus_dataset.tiling_cell_policy_distribution(rec)
            self.assertEqual(probs, {415 + 12 + 1: 1.0})
            self.assertEqual((415 + 12 + 1, legal), corpus_dataset.tiling_cell_policy_target(rec))
        no_space = {k: v for k, v in self.VALID[0].items() if k != "space_index"}
        cases = {
            "solver": tiling_record("solver", self.VALID[0], self.VALID),
            "s1": tiling_record("s1", self.VALID[0], self.VALID),
            "no_field": tiling_record(None, self.VALID[0], self.VALID),
            "s2_empty": s2_record([], self.VALID),
            "s2_chips": s2_record([(self.VALID[3], 1.0)], self.VALID),
            "s2_no_space_index": s2_record([(self.VALID[0], 0.5), (no_space, 0.5)], self.VALID),
            "s2_negative": s2_record([(self.VALID[0], 1.2), (self.VALID[1], -0.2)], self.VALID),
            "s2_nan": s2_record([(self.VALID[0], float("nan"))], self.VALID),
            "s2_zero_sum": s2_record([(self.VALID[0], 0.0), (self.VALID[1], 0.0)], self.VALID),
        }
        for name, rec in cases.items():
            with self.subTest(case="no_distribution_for_other_choosers_or_broken_s2_targets", record=name):
                self.assertIsNone(corpus_dataset.tiling_cell_policy_distribution(rec))


class S2CacheBuild(unittest.TestCase):
    """Bau ueber `MosaicDataset`: Partie des installierten Wheels, ein Tiling-Platzierungs-Record
    der Runden 1-4 wird synthetisch zum S2-Record (completed-Q-Ziel ueber zwei Zellen). Mit Knopf:
    `pol_w = 1`, Ziel = geschaerfte, normierte Verteilung genau auf den Zell-IDs mit Masse, Maske =
    legale Zell-IDs; ohne Knopf `pol_w = 0` (Bestand fuer Tiling)."""

    @classmethod
    def setUpClass(cls):
        import mosaic_rust as mr  # Pflicht: ohne Wheel kein Beleg (nie leer gruen)
        steps = json.loads(mr.self_play_games(n_games=1, base_sims=8, seed=20261207, num_threads=1,
                                              prefix="s2cell"))
        cls.records, cls.idx = [], None
        for i, s in enumerate(steps):
            r = dict(s)
            act = (r.get("policy") or [{}])[0].get("action", {})
            if cls.idx is None and act.get("type") == "tiling" and 1 <= r["state"].get("round", 0) <= 4:
                cells = [a for a in r.get("valid_actions") or []
                         if neural_net.tiling_cell_action_id_of(a) is not None
                         and neural_net.tiling_cell_action_id_of(a) != neural_net.tiling_cell_action_id_of(act)]
                if cells:
                    r["policy"] = [{"action": act, "prob": 0.75}, {"action": cells[0], "prob": 0.25}]
                    r["tiling_choice"] = {"chooser": "s2", "s2_changed": False, "s2_sims": 16, "s2_evals": 3}
                    cls.idx = i
            cls.records.append(r)
        assert cls.idx is not None, "Partie ohne Tiling-Record mit zwei Zellen, Test waere leer"

    def test_s2_row_with_and_without_knob(self):
        b = CacheBuild()
        b.root = tempfile.mkdtemp(prefix="s2cell_")
        try:
            _, off = b._build("off", self.records, knob=False)
            _, on = b._build("on", self.records, knob=True)
            d_off, d_on = CacheBuild._read(off), CacheBuild._read(on)
        finally:
            shutil.rmtree(b.root, ignore_errors=True)
        i = self.idx
        rec = self.records[i]
        probs, legal = corpus_dataset.tiling_cell_policy_distribution(rec)
        self.assertEqual(float(d_off["policy_weights"][i]), 0.0)
        self.assertEqual(float(d_on["policy_weights"][i]), 1.0)
        pol = d_on["policies"][i].astype(np.float64)
        e = corpus_dataset.POLICY_TARGET_SHARPEN_EXPONENT
        want = np.zeros(config.NUM_ACTIONS)
        for c, p in probs.items():
            want[c] = p ** e
        want /= want.sum()
        self.assertTrue(np.allclose(pol, want, atol=1e-3), (np.flatnonzero(pol), pol[np.flatnonzero(pol)]))
        self.assertEqual(sorted(np.flatnonzero(pol).tolist()), sorted(probs))
        self.assertEqual(sorted(np.flatnonzero(d_on["masks"][i]).tolist()), legal)
        self.assertTrue(all(415 <= c <= 450 for c in legal))


def _env_without_knob(**extra):
    env = {k: v for k, v in os.environ.items() if k != KNOB}
    env.update(extra)
    return mock.patch.dict(os.environ, env, clear=True)


class KnobInBothCacheKeys(unittest.TestCase):
    FILES = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-b_0001.pkl"]

    def _keys(self):
        wk = corpus_dataset.window_cache_key("data", self.FILES, value_target_variant="nortv", encoder="2d",
                                             conjunction_head=False)
        block = file_cache_key.per_file_cache_key("selfplay_test-a_0001.pkl", file_size=1234, value_target_variant="nortv",
                                                  encoder="2d", conjunction_head=False, bootstrap_native=True)
        return wk, block

    def test_knob_changes_both_keys_only_when_set(self):
        with _env_without_knob():
            wk_off, block_off = self._keys()
        with _env_without_knob(**{KNOB: "0"}):
            wk_zero, block_zero = self._keys()
        with _env_without_knob(**{KNOB: "1"}):
            wk_on, block_on = self._keys()
        self.assertNotIn("tilingcellpolicy", wk_off.material)
        self.assertEqual((wk_off.key, block_off), (wk_zero.key, block_zero), "nur exakt '1' schaltet")
        self.assertIn("+tilingcellpolicy_v1", wk_on.material)
        self.assertNotEqual(wk_off.key, wk_on.key)
        self.assertNotEqual(block_off, block_on)


class CacheBuild(unittest.TestCase):
    """Echter Bau ueber `MosaicDataset` aus einer kurzen Heuristik-Partie des installierten Wheels.

    Die Partie traegt nur `chooser == "solver"` (Heuristik-Seiten, kein S0); die S0-Records werden
    synthetisch markiert: JEDER Tiling-Record der Runden 1-4 bekommt `"s0"` (Platzierungen, Chips und
    Ende), die Runde-5-Records bleiben `"solver"` wie beim echten Loeser."""

    @classmethod
    def setUpClass(cls):
        import mosaic_rust as mr  # Pflicht: ohne Wheel kein Beleg (nie leer gruen)
        cls.steps = json.loads(mr.self_play_games(n_games=1, base_sims=8, seed=20261207, num_threads=1,
                                                  prefix="s1cell"))
        cls.marked = []
        for s in cls.steps:
            r = dict(s)
            kind = (r.get("policy") or [{}])[0].get("action", {}).get("type")
            if kind in ("tiling", "use_chips", "end_tiling") and 1 <= r["state"].get("round", 0) <= 4:
                r["tiling_choice"] = {"chooser": "s0"}
            cls.marked.append(r)

    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="s1cell_")

    def tearDown(self):
        shutil.rmtree(self.root, ignore_errors=True)

    def _build(self, sub, records, knob):
        env = {KNOB: "1"} if knob else {}
        with _env_without_knob(**env):
            d = os.path.join(self.root, "data")
            os.makedirs(d)
            dump_records(os.path.join(d, FILE_NAME), records)
            wk = corpus_dataset.window_cache_key(d)
            ds = corpus_dataset.MosaicDataset(d, encoder="2d")
            kept = os.path.join(self.root, f"{sub}.h5")
            shutil.copyfile(ds.cache_path_h5, kept)
            del ds
            shutil.rmtree(d)
        return wk, kept

    @staticmethod
    def _read(path):
        with h5py.File(path, "r") as f:
            out = {k: f[k][()] for k in f.keys()}
        if "masks_packed" in out:
            out["masks"] = np.unpackbits(out.pop("masks_packed"), axis=-1, count=config.NUM_ACTIONS)
        return out

    def test_without_knob_cache_is_byte_identical(self):
        wk_a, a = self._build("plain", self.steps, knob=False)
        wk_b, b = self._build("marked", self.marked, knob=False)
        self.assertEqual(wk_a.key, wk_b.key)
        da, db = self._read(a), self._read(b)
        self.assertEqual(sorted(da), sorted(db))
        for k in da:
            self.assertTrue(np.array_equal(da[k], db[k], equal_nan=da[k].dtype.kind == "f"), k)
        self.assertEqual(da["policies"].shape[1], config.NUM_ACTIONS)

    def test_with_knob_only_s0_placements_change(self):
        # Vorbedingung: die Partie deckt alle drei Tiling-Schritte ab, sonst waere der Test schwach.
        kinds = {s["policy"][0]["action"]["type"] for s in self.marked
                 if s.get("tiling_choice", {}).get("chooser") == "s0"}
        self.assertEqual(kinds, {"tiling", "use_chips", "end_tiling"},
                         "Partie deckt nicht alle drei Tiling-Schritte ab, Test waere schwach")
        self.assertTrue(any(s.get("tiling_choice", {}).get("chooser") == "solver" for s in self.marked))
        _, off = self._build("off", self.marked, knob=False)
        wk_on, on = self._build("on", self.marked, knob=True)
        self.assertIn("+tilingcellpolicy_v1", wk_on.material)
        d_off, d_on = self._read(off), self._read(on)
        self.assertEqual(len(d_on["policy_weights"]), len(self.marked))
        n_s0 = 0
        for i, rec in enumerate(self.marked):
            tgt = corpus_dataset.tiling_cell_policy_target(rec)
            if tgt is None:
                for k in ("policies", "masks", "policy_weights"):
                    self.assertTrue(np.array_equal(d_on[k][i], d_off[k][i]), f"Zeile {i} {k}")
                continue
            n_s0 += 1
            cell, legal = tgt
            self.assertEqual(float(d_off["policy_weights"][i]), 0.0, "Bestand: Tiling ohne Policy-Gewicht")
            self.assertEqual(float(d_on["policy_weights"][i]), 1.0)
            pol = d_on["policies"][i].astype(np.float32)
            self.assertEqual(int(np.argmax(pol)), cell)
            self.assertEqual(float(pol.sum()), 1.0)
            self.assertEqual(sorted(np.flatnonzero(d_on["masks"][i]).tolist()), legal)
            self.assertTrue(all(415 <= c <= 450 for c in legal))
        self.assertGreater(n_s0, 0)
        for k in d_off:
            if k not in ("policies", "masks", "policy_weights"):
                self.assertTrue(np.array_equal(d_on[k], d_off[k], equal_nan=d_on[k].dtype.kind == "f"), k)


if __name__ == "__main__":
    unittest.main()
