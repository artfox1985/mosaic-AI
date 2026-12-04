"""Synthetische Tests der Auslastungssonde (tools/probes/entity_capacity_probe.py), CPU, winzige Tensoren."""
import sys
from pathlib import Path

import unittest

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))
sys.path.insert(0, str(ROOT / "engine" / "py"))

from entity_capacity_probe import (ActivationRecorder, CovAccumulator, layer_metrics,  # noqa: E402
                                   parameter_groups, sample_rows)


def test_streamed_covariance_matches_numpy():
    rng = np.random.default_rng(0)
    x = rng.normal(size=(300, 5))
    acc = CovAccumulator(5)
    for part in np.array_split(x, 7):
        acc.add(part)
    mean = acc.s / acc.n
    cov = acc.ss / acc.n - np.outer(mean, mean)
    assert np.allclose(cov, np.cov(x, rowvar=False, bias=True))


def test_metrics_on_rank_two_data_with_dead_and_constant_units():
    rng = np.random.default_rng(1)
    z = rng.normal(size=(500, 2))
    x = np.zeros((500, 6))
    x[:, 0] = z[:, 0]
    x[:, 1] = z[:, 1]
    x[:, 2] = z[:, 0] + z[:, 1]
    x[:, 3] = 0.0           # tot (ReLU) und konstant
    x[:, 4] = 3.0           # konstant, nicht tot
    x[:, 5] = 2 * z[:, 0]
    acc = CovAccumulator(6)
    acc.add(x)
    m = layer_metrics(acc, is_relu=True)
    assert m["dead"] == 1
    assert m["near_constant"] == 2
    assert m["n_pc_99"] == 2
    assert 1.0 <= m["participation_ratio"] <= 2.0
    assert m["n_samples"] == 500


def test_isotropic_data_uses_all_dimensions():
    rng = np.random.default_rng(2)
    acc = CovAccumulator(4)
    acc.add(rng.normal(size=(20000, 4)))
    m = layer_metrics(acc, is_relu=False)
    assert m["dead"] is None
    assert m["n_pc_90"] == 4
    assert abs(m["participation_ratio"] - 4.0) < 0.2


def test_sample_rows_caps_per_round_and_counts_others():
    rounds = np.array([1] * 10 + [2] * 3 + [0] * 2 + [5] * 6)
    rows, counts = sample_rows(rounds, per_round=4, seed=7)
    assert counts["R1"] == {"verfuegbar": 10, "gezogen": 4}
    assert counts["R2"]["gezogen"] == 3
    assert counts["ausserhalb_R1_R5"] == 2
    assert set(rounds[rows]) <= {1, 2, 5}
    assert list(rows) == sorted(rows)


def test_recorder_on_tiny_entity_net():
    import torch
    from neural_net import MosaicEntityNet
    torch.manual_seed(0)
    net = MosaicEntityNet(input_size=20, num_actions=10, hidden_size=16, d_model=8, entity_layers=2,
                          entity_heads=2, planes_channels=3, policy_hidden=12)
    net.eval()
    rec = ActivationRecorder(net)
    planes = torch.rand(30, 3, 6, 6)
    flat = torch.rand(30, 20)
    rounds = np.array([1, 2, 3, 4, 5] * 6)
    with torch.no_grad():
        rec.set_rounds(rounds)
        net(planes, flat)
    rec.remove()
    m = rec.metrics()
    assert m["trunk.input"]["R1"]["n_samples"] == 6 * 36
    assert m["trunk.block0.ffn_hidden"]["all_rounds"]["n_units"] == 16
    assert m["trunk.flat"]["all_rounds"]["n_units"] == 36 * 8
    assert m["trunk.flat"]["all_rounds"]["n_samples"] == 30
    assert m["fusion.relu2"]["R3"]["n_samples"] == 6
    groups = parameter_groups(net)
    assert groups["total"] == sum(p.numel() for p in net.parameters())
    assert "trunk.block1" in groups and "trunk.embed_pos" in groups


class EntityCapacityProbeTests(unittest.TestCase):
    def test_all(self):
        for name, fn in sorted(globals().items()):
            if name.startswith("test_") and callable(fn):
                with self.subTest(name):
                    fn()


if __name__ == "__main__":
    unittest.main()
