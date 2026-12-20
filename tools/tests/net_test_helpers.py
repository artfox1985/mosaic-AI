"""Gemeinsame Test-Helfer: Mini-Netz (gemeinsames Entity-Netz, CPU, ohne Daten) und ein echter
`_train_one_epoch`-Durchgang. Kein `test_`-Praefix, damit `unittest discover` die Datei nicht
als Testdatei sammelt.

Verbraucher: test_policy_certainty.py, test_lr_start_fraction.py, test_param_head_shared.py,
test_towers_value_arms.py. Stammt aus test_towers_followup_arms.py (Tuerme-Arm geschlossen,
evaluations/PREREG_entity_shared_base_towers.md Zeile 1); das Netz ist seither das gemeinsame
`MosaicEntityNet`, nicht mehr die Tuerme-Klasse.
"""
from __future__ import annotations

import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.append(str(REPO / "tools" / "tests"))  # Batch-Hilfen aus test_margin_dist_head

import torch  # noqa: E402

import test_margin_dist_head as margin_tests  # noqa: E402
from config import INPUT_SIZE  # noqa: E402
from neural_net import MosaicEntityNet  # noqa: E402

HIDDEN = 16
SMALL = dict(input_size=INPUT_SIZE, hidden_size=HIDDEN, d_model=8, entity_layers=1, entity_heads=2,
             value_head_variant="margin", margin_k_min=-5, margin_k_max=5, margin_target="rest",
             margin_leaf_mode="p")


def make_net(seed=7, **kw):
    torch.manual_seed(seed)
    return MosaicEntityNet(**dict(SMALL, **kw))


def make_inputs(net, b=6, seed=11):
    g = torch.Generator().manual_seed(seed)
    planes = torch.rand(b, net.planes_channels, 6, 6, generator=g)
    flat = torch.rand(b, INPUT_SIZE, generator=g) * 0.5
    return planes, flat


def states_equal(a: dict, b: dict, keys=None) -> bool:
    keys = list(a) if keys is None else keys
    return all(torch.equal(a[k], b[k]) for k in keys)


def make_ckpt(net):
    return {"model_state": {k: v.detach().clone() for k, v in net.state_dict().items()},
            "hidden_size": HIDDEN}


class EpochRun:
    """Ein echter `_train_one_epoch`-Durchgang mit einem Mini-Netz (Batch-Hilfen aus
    test_margin_dist_head.LossWeighting)."""

    K_MIN, K_MAX = -5, 5
    B = 24
    _batch = margin_tests.LossWeighting._batch
    _dataset = staticmethod(margin_tests.LossWeighting._dataset)

    def _setup(self, points_weight=0.5):
        import train
        return train.LossSetup(
            exclude_round5=False, value_weight=0.0, points_weight=points_weight,
            moon_loss_weight=1.0,
            mse_loss=torch.nn.MSELoss(), margin_dist=(self.K_MIN, self.K_MAX, True))

    def _run(self, setup, opt_cls=torch.optim.Adam, lr=1e-3):
        import train
        net = make_net(seed=11).train()
        opt = opt_cls(net.parameters(), lr=lr)
        batches = [self._batch(1)]
        out = train._train_one_epoch(net, batches, self._dataset(), opt, "cpu", "2d", len(batches), 0,
                                     setup)
        return net, out
