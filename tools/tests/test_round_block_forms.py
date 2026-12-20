# -*- coding: utf-8 -*-
"""Form der A1-Rundenbloecke: Bestandspfad bitgleich (tools/round_block_forms.py,
tools/probes/round_block_probe.py --block-head / --block-target). Mini-Netze, CPU, synthetische
Zeilen, keine Daten.

Festgenagelt wird nur noch: Default = Bestand: `build_probe_model` ohne/mit block_head="free"
bitgleich, globaler RNG danach gleich; Epoche ohne Schluessel "block_form_sigma" = Bestandsaufruf
des Verlusts; Standard-Formrecord. Die Formen parametrisch / weiches Ziel / Lehrer der Folgerunde
sind negativ bzw. zurueckgestellt (PREREG_entity_round_result_heads.md, PREREG_entity_shared_base_towers.md
par.13); ihre Tests sind entfernt (Stufe 2 des Test-Reviews, 2026-12-20). Form 4 (Zielquelle d) hat
test_round_dist_convolved.py.

Aufruf: python -X utf8 tools/tests/test_round_block_forms.py
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(REPO / "tools" / "probes"))
sys.path.append(str(REPO / "tools" / "tests"))

import torch  # noqa: E402

import round_block_forms as rbf  # noqa: E402
import round_block_probe as rbp  # noqa: E402
import test_round_block_probe as trp  # noqa: E402
from margin_dist import margin_round_block_loss  # noqa: E402

K_MIN, K_MAX = trp.K_MIN, trp.K_MAX
K = K_MAX - K_MIN + 1


def _states_equal(a, b):
    return list(a) == list(b) and all(torch.equal(a[k], b[k]) for k in a)


def _epoch(model, data, cache_extra=None, lr=1e-2, optimizer="adam"):
    cache, keep = trp._cache(model, *data)
    if cache_extra:
        cache.update(cache_extra(cache))
    params = rbp.block_parameters(model)
    opt = (torch.optim.Adam(params, lr=lr) if optimizer == "adam" else torch.optim.SGD(params, lr=lr))
    rw = torch.ones(keep.numel())
    rw[::3] = 0.0
    n = data[2].numel()
    stats = rbp.train_blocks_epoch(model, opt, cache, rw, n, n if optimizer == "sgd" else 64,
                                   torch.Generator().manual_seed(0), torch.device("cpu"), 0.2)
    return cache, rw, stats


class DefaultIsExisting(unittest.TestCase):
    def test_default_build_and_record(self):
        with self.subTest(case="default_build_bit_identical_and_rng_untouched"):
            ckpt, _ = trp._base_ckpt()
            a, _ = rbp.build_probe_model(ckpt, seed=3)
            rng_a = torch.get_rng_state()
            b, _ = rbp.build_probe_model(ckpt, seed=3, block_head="free")
            rng_b = torch.get_rng_state()
            self.assertTrue(_states_equal(a.state_dict(), b.state_dict()))
            self.assertTrue(torch.equal(rng_a, rng_b))
            self.assertIsNone(getattr(a, "round_block_param", None))
        with self.subTest(case="default_block_form_record"):
            rec = rbp.block_form_record()
            self.assertEqual((rec["block_head"], rec["block_target"], rec["block_form_sigma_by_round"]),
                             ("free", "hard", None))

    def test_default_epoch_is_existing_loss_call(self):
        # Ein SGD-Schritt ueber alle Zeilen = Gradient von value_weight * sum_b L_b des
        # Bestandsaufrufs (ohne form_sigma). Toleranz statt Bitgleichheit: die Sonde summiert in
        # permutierter Zeilenreihenfolge (`randperm`), die Referenz in Cache-Reihenfolge.
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=128)
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        ref, _ = rbp.build_probe_model(ckpt, seed=5)
        cache, rw, _ = _epoch(model, data, lr=1.0, optimizer="sgd")
        opt = torch.optim.SGD(rbp.block_parameters(ref), lr=1.0)
        rl = rbp.round_logits_of(ref, cache["feats"].float())
        l_r, _ = margin_round_block_loss(rl, cache["m_eff"], cache["m_now"], cache["outcome"], K_MIN,
                                         K_MAX, True, cache["rounds"], rw=rw, side_mix=cache["side_mix"])
        (0.2 * l_r.sum()).backward()
        opt.step()
        for (n, p), q in zip(model.margin_round_heads.named_parameters(),
                             ref.margin_round_heads.parameters()):
            self.assertTrue(torch.allclose(p, q, atol=1e-6), n)


if __name__ == "__main__":
    unittest.main()
