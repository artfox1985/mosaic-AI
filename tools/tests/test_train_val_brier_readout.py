# -*- coding: utf-8 -*-
"""Test der Leseregel in tools/probes/train_val_brier_readout.py auf synthetischen Artefakten: kein Modell, kein
Cache, nur die Verdikt-Logik und die Pruefungen (PREREG_entity_g2_lambda_sweep.md par.5, Train/Val-Brier-Test)."""
import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "probes"))
import train_val_brier_readout as tvb  # noqa: E402

ENV = {"MOSAIC_VAL_POOL": "^x_"}
EPOCHS = list(range(1, 9))
N_FILES = 12
FIELDS = [f"rb_{rs}_{s}" for rs in tvb.ROUND_KEYS for s in ("n", "sq_net", "outcome_sum")]


def write_world(tmp: Path, train_slope: float, shift_history: float = 0.0) -> dict:
    """Train-Brier aendert sich je Epoche um train_slope * lambda, Val-Brier steigt um 0,004 * lambda."""
    art, models = tmp / "art", tmp / "models"
    art.mkdir()
    models.mkdir()
    files = {s: [f"x_{s}_{i:02d}.pkl" for i in range(N_FILES)] for s in tvb.SETS}
    rng = np.random.default_rng(7)
    noise = {s: rng.normal(0.0, 0.01, size=N_FILES) for s in tvb.SETS}
    file_sets = {"lists": {s: {"path": f"data/{s}.txt", "files": files[s]} for s in tvb.SETS},
                 "checks": {"val_equals_reference_list": True},
                 "manifests_checked": [{"file_list": "w.txt", "val_frac": 0.0154, "val_pool": "^x_",
                                        "train_file_limit": None, "extra_data_dir": None}]}
    (tmp / "sets.json").write_text(json.dumps(file_sets), encoding="utf-8")
    (tmp / "env.json").write_text(json.dumps({"mosaic_env": ENV}), encoding="utf-8")
    for seed in (1, 2):
        for lam, arm in tvb.ARMS:
            name = f"{arm}s{seed}"
            history = []
            for s in tvb.SETS:
                ckpts = []
                for e in EPOCHS:
                    base = 0.185 + 0.004 * lam * (e - 1) if s == "val" else 0.18 + train_slope * lam * (e - 1)
                    per_file = {}
                    for i, f in enumerate(files[s]):
                        row = []
                        for rs in tvb.ROUND_KEYS:
                            n = {"R1-4": 400.0, "all_rounds": 500.0}.get(rs, 100.0)
                            row += [n, n * (base + noise[s][i]), n * 0.5]
                        per_file[f] = row
                    level = float(np.mean([base + x for x in noise[s]]))
                    ckpts.append({"path": f"models/alphazero_{name}_p_ep{e}.pth",
                                  "meta": {"version": f"{name}_p", "epochs": e}, "per_file": per_file,
                                  "lists": {"all": {"value_val_brier": level}}})
                    if s == "val":
                        history.append({"epoch": e, "value_val_brier": level + shift_history})
                (art / f"train_val_brier_{name}_{s}.json").write_text(json.dumps({
                    "per_file_fields": FIELDS, "checkpoints": ckpts, "env_report": {"target": ENV},
                    "val_cache": {"window_key": "k"}, "laufzeit": {"wanduhr_s": 1.0, "threads": 6}}),
                    encoding="utf-8")
            (models / f"manifest_train_{name}_p_20260101_000000.json").write_text(json.dumps({
                "mosaic_env": ENV, "epoch_history": history,
                "cli_args": {"value_target_lambda_by_round": [lam] * 5, "file_list": "w.txt", "val_frac": 0.0154,
                             "val_pool": "^x_", "train_file_limit": None, "extra_data_dir": None}}),
                encoding="utf-8")
    return {"art": art, "models": models}


def run(tmp: Path) -> tuple[int, dict]:
    out = tmp / "out.json"
    argv = ["x", "--artifact-dir", str(tmp / "art"), "--models-dir", str(tmp / "models"),
            "--file-sets", str(tmp / "sets.json"), "--env-file", str(tmp / "env.json"), "--out", str(out)]
    with mock.patch.object(sys, "argv", argv), contextlib.redirect_stdout(io.StringIO()):
        code = tvb.main()
    return code, json.loads(out.read_text(encoding="utf-8"))


class TrainValBrierReadoutTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)

    def tearDown(self):
        self._tmp.cleanup()

    def test_memorisation_supported_and_gap_monotone(self):
        write_world(self.tmp, train_slope=-0.002)
        code, doc = run(self.tmp)
        self.assertEqual(code, 0)
        self.assertEqual(doc["checks"]["status"], "PASS")
        self.assertTrue(doc["memorisation"]["verdict"].startswith("gestuetzt"))
        self.assertTrue(doc["regularisation"]["verdict"].startswith("gestuetzt"))
        r = next(x for x in doc["runs"] if x["arm"] == "g2-b27s1")
        c = r["change_last_minus_first"]["all_rounds"]
        self.assertAlmostEqual(c["train"]["diff"], -0.014, places=9)
        self.assertAlmostEqual(c["val"]["diff"], 0.028, places=9)
        self.assertAlmostEqual(c["gap"]["diff"], 0.042, places=9)
        self.assertEqual(c["train"]["ci_side"], "below")
        self.assertEqual(r["n_rows"]["val"]["all_rounds"], N_FILES * 500)

    def test_memorisation_refuted_when_train_rises(self):
        write_world(self.tmp, train_slope=0.004)
        code, doc = run(self.tmp)
        self.assertEqual(code, 0)
        self.assertTrue(doc["memorisation"]["verdict"].startswith("widerlegt"))
        self.assertTrue(doc["regularisation"]["verdict"].startswith("nicht gestuetzt"))

    def test_history_mismatch_is_red(self):
        write_world(self.tmp, train_slope=-0.002, shift_history=0.01)
        code, doc = run(self.tmp)
        self.assertEqual(code, 3)
        self.assertEqual(doc["checks"]["status"], "FAIL")

    def test_missing_arm_is_incomplete(self):
        world = write_world(self.tmp, train_slope=-0.002)
        (world["art"] / "train_val_brier_g2-b08s2_train.json").unlink()
        code, doc = run(self.tmp)
        self.assertEqual(code, 2)
        self.assertTrue(doc["regularisation"]["verdict"].startswith("nicht lesbar"))


if __name__ == "__main__":
    unittest.main()
