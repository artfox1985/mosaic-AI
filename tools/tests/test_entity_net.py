"""MosaicEntityNet (PREREG_entity_attention_architecture.md, Arm `fs_entity`).

Haelt fest, was das Netz zu einem ADDITIVEN zweiten Netzpfad macht:

- gleiche Ausgaenge in gleicher Reihenfolge wie `Mosaic2DNet` (net.rs liest seit K7 per
  Name, die Suche sieht keinen Unterschied);
- ein Checkpoint traegt seine Bauform vollstaendig und baut sich bitgleich wieder auf;
- fuer Daten- und Werkzeugpfade gilt er als "2d" (gleiche Eingaenge planes + flat), gebaut
  wird trotzdem die richtige Klasse;
- groessengleich zu Tessa (+-10 %, Prereg par.3.4), gemessen am Default.
"""
import os
import sys
import unittest

import torch

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "engine", "py"))
sys.path.insert(0, _ROOT)

import neural_net as nn_  # noqa: E402

TESSA_PARAMS = 2_875_769  # Mosaic2DNet v35-b16, gezaehlt 2026-11-22 an alphazero_v35-b16_brierbest.pth
# K7 (2026-11-30): davon entfallen auf die Koepfe, die neue Netze nicht mehr haben,
# 600_290 (ownership_head, 2D-Ablesung) und 16_581 (moon_order_head), gezaehlt
# 2026-11-30 am selben Checkpoint. Groessenvergleich daher gegen den Rest.
TESSA_LIVE_PARAMS = TESSA_PARAMS - 600_290 - 16_581


def _entity(**kw):
    args = dict(input_size=888, hidden_size=512, opp_points_head=True,
                value_head_variant="wdl")
    args.update(kw)
    return nn_.MosaicEntityNet(**args).eval()


class TestEntityNet(unittest.TestCase):
    def test_outputs_match_2d_net_layout(self):
        torch.manual_seed(0)
        ent = _entity()
        two = nn_.Mosaic2DNet(input_size=888, hidden_size=512, opp_points_head=True,
                              value_head_variant="wdl").eval()
        p, f = torch.randn(2, 79, 6, 6), torch.randn(2, 888)
        a, b = ent(p, f), two(p, f)
        self.assertEqual([tuple(x.shape) for x in a], [tuple(x.shape) for x in b])

    def test_checkpoint_roundtrip_is_bitwise(self):
        torch.manual_seed(1)
        ent = _entity(d_model=32, entity_layers=3, entity_heads=2)
        sd = ent.state_dict()
        self.assertEqual(nn_.encoder_from_state_dict(sd), "2d")
        self.assertTrue(nn_.is_entity_state_dict(sd))
        self.assertEqual(nn_.entity_hparams_from_state(sd),
                         {"d_model": 32, "planes_channels": 79, "entity_layers": 3, "entity_heads": 2})
        back, enc = nn_.build_model_from_checkpoint({"model_state": sd})
        back.eval()
        self.assertIsInstance(back, nn_.MosaicEntityNet)
        self.assertEqual(enc, "2d")
        p, f = torch.randn(3, 79, 6, 6), torch.randn(3, 888)
        for x, y in zip(ent(p, f), back(p, f)):
            self.assertTrue(torch.equal(x, y))

    def test_2d_checkpoints_still_build_the_2d_class(self):
        sd = nn_.Mosaic2DNet(input_size=888, hidden_size=512).state_dict()
        self.assertFalse(nn_.is_entity_state_dict(sd))
        model, enc = nn_.build_model_from_checkpoint({"model_state": sd})
        self.assertIs(type(model), nn_.Mosaic2DNet)
        self.assertEqual(enc, "2d")

    def test_default_is_size_matched_to_tessa(self):
        n = sum(x.numel() for x in _entity().parameters())
        self.assertLess(abs(n / TESSA_LIVE_PARAMS - 1.0), 0.10)

    def test_input_widths(self):
        self.assertEqual(nn_.model_input_widths(_entity(), "2d"), (888, 79))


class TestHeadsK7(unittest.TestCase):
    """K7 (PREREG_entity_search_generations.md par.6): Koepfe policy, value (wdl),
    points, opp_points; moon nur auf Wunsch; ownership/endgame entfernt."""

    def test_new_net_has_no_moon_and_names_match_tuple(self):
        m = _entity()
        self.assertEqual(m.output_names(), ["policy", "value", "points", "value_wdl_logits", "opp_points"])
        out = m(torch.randn(2, 79, 6, 6), torch.randn(2, 888))
        heads = nn_.named_outputs(m, out)
        self.assertEqual(tuple(heads["points"].shape), (2, 1))
        self.assertNotIn("moon", heads)
        self.assertFalse(any(k.startswith(("moon_order_head.", "ownership_head.", "endgame_head."))
                             for k in m.state_dict()))

    def test_moon_head_on_request_keeps_legacy_order(self):
        m = nn_.Mosaic2DNet(input_size=888, hidden_size=512, moon_head=True).eval()
        self.assertEqual(m.output_names(), ["policy", "value", "moon", "points"])

    def test_checkpoint_with_retired_heads_loads(self):
        sd = dict(nn_.Mosaic2DNet(input_size=888, hidden_size=512, moon_head=True).state_dict())
        sd["ownership_head.proj.weight"] = torch.zeros(1152, 512)
        sd["endgame_head.0.weight"] = torch.zeros(64, 512)
        model, _ = nn_.build_model_from_checkpoint({"model_state": sd})
        self.assertTrue(model.has_moon_head)
        self.assertEqual(model.output_names()[2], "moon")
        self.assertEqual(nn_.drop_retired_head_keys({"a": 1}), {"a": 1})


if __name__ == "__main__":
    unittest.main()
