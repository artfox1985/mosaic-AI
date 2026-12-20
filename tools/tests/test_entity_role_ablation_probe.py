"""Synthetische Tests der rollenbezogenen Auslastungssonde (tools/probes/entity_role_ablation_probe.py).
CPU, kleine Netze, keine Modelldateien, kein Val-Cache."""
import sys
from pathlib import Path

import unittest

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tools" / "probes"))
sys.path.insert(0, str(ROOT / "engine" / "py"))

import entity_role_ablation_probe as P  # noqa: E402


def _tiny_net():
    import torch
    from neural_net import MosaicEntityNet
    torch.manual_seed(0)
    net = MosaicEntityNet(input_size=20, num_actions=10, hidden_size=16, d_model=8, entity_layers=2,
                          entity_heads=2, planes_channels=3, policy_hidden=12)
    return net.eval()


def _margin_net():
    import torch
    from config import INPUT_SIZE
    from neural_net import MosaicEntityNet
    torch.manual_seed(1)
    return MosaicEntityNet(input_size=INPUT_SIZE, hidden_size=16, d_model=8, entity_layers=2, entity_heads=2,
                           opp_points_head=True, value_head_variant="margin", margin_k_min=-5,
                           margin_k_max=5, margin_target="rest", margin_leaf_mode="p").eval()


def _synthetic_half(net, n_rows, n_files, seed, batch_size=16):
    """HalfCache mit zufaelligen, aber gueltigen Feldern fuer `net`."""
    import torch
    g = torch.Generator().manual_seed(seed)
    c = net.conv.in_channels
    with torch.no_grad():
        n_act = net(torch.zeros(1, c, 6, 6), torch.zeros(1, net.input_size))[0].shape[1]
    rounds = np.array([(i % 5) + 1 for i in range(n_rows)])
    file_pos = np.array([i % n_files for i in range(n_rows)], dtype=np.int64)
    masks = (torch.rand(n_rows, n_act, generator=g) < 0.5).to(torch.uint8)
    masks[:, 0] = 1
    tp = torch.rand(n_rows, n_act, generator=g) * masks.float()
    tp = tp / tp.sum(dim=1, keepdim=True)
    pol_w = torch.tensor([1.0 if i % 2 == 0 else 0.0 for i in range(n_rows)])
    outcome = (torch.rand(n_rows, generator=g) < 0.5).float()
    m_eff = torch.where(outcome > 0, torch.full((n_rows,), 3.0), torch.full((n_rows,), -3.0))
    # Nutzungskarte: Ziele der Zusatzkoepfe und Phase je Zeile (0 drafting, 1 tiling, 2 sonstige).
    points = torch.rand(n_rows, generator=g) * 1.6 - 0.8
    opp_points = torch.rand(n_rows, generator=g) * 1.6 - 0.8
    opp_mask = torch.tensor([1.0 if i % 4 else 0.0 for i in range(n_rows)])
    phase = np.array([i % 3 for i in range(n_rows)], dtype=np.int64)
    batches = []
    for a in range(0, n_rows, batch_size):
        s = slice(a, min(a + batch_size, n_rows))
        m = s.stop - s.start
        batches.append({
            "planes": (torch.rand(m, c, 6, 6, generator=g) < 0.3).to(torch.uint8),
            "states": torch.rand(m, net.input_size, generator=g) * 0.01,
            "masks": masks[s], "target_p": tp[s], "pol_w": pol_w[s],
            "rounds": torch.as_tensor(rounds[s]), "outcome": outcome[s], "vw": torch.ones(m),
            "m_eff": m_eff[s], "m_now": torch.zeros(m),
            "side_mix": torch.stack([torch.full((m,), 0.3), torch.full((m,), 0.5)], dim=1),
            "points": points[s], "opp_points": opp_points[s], "opp_mask": opp_mask[s],
            "phase": torch.as_tensor(phase[s])})
    return P.HalfCache(batches, rounds, file_pos, n_files, pol_w.numpy(), np.ones(n_rows, dtype=bool),
                       outcome.numpy(), phase=phase)


def test_hooks_on_tiny_net_touch_only_selected_units_and_null_plan_is_identity():
    import torch
    net = _tiny_net()
    specs = P.ablation_specs(net)
    assert set(specs) == {"trunk.block0.out", "trunk.block1.out", "trunk.flat", "flat_branch.relu",
                          "fusion.relu1", "fusion.relu2"}
    assert specs["trunk.block0.out"][1] == "token" and specs["trunk.flat"][1] == "token_flat"
    assert P.combined_layers(list(specs)) == ["trunk.block0.out", "trunk.block1.out", "fusion.relu1",
                                              "fusion.relu2"]
    planes, flat = torch.rand(7, 3, 6, 6), torch.rand(7, 20)
    with torch.no_grad():
        ref = net(planes, flat)
        tap = P.ActivationTap(specs)
        net(planes, flat)
        ref_acts = {k: v.clone() for k, v in tap.out.items()}
        tap.remove()
    n_units = {"trunk.block0.out": 8, "trunk.block1.out": 8, "trunk.flat": 36 * 8, "flat_branch.relu": 16,
               "fusion.relu1": 16, "fusion.relu2": 16}
    means = {k: np.full(n, 0.25) for k, n in n_units.items()}
    # Null-Plan: bitgleicher Ausgang
    null = {k: np.zeros(n, dtype=bool) for k, n in n_units.items()}
    with torch.no_grad(), P.MeanAblationHooks(specs, null, means, "cpu"):
        out0 = net(planes, flat)
    assert all(torch.equal(a, b) for a, b in zip(ref, out0))
    # Ablation einer Schicht: die Abgriffs-Hooks NACH den Ablations-Hooks sehen den veraenderten Ausgang
    for name in ("fusion.relu1", "trunk.block0.out", "trunk.flat"):
        mask = np.zeros(n_units[name], dtype=bool)
        mask[[0, 3]] = True
        with torch.no_grad(), P.MeanAblationHooks(specs, {name: mask}, means, "cpu"):
            tap = P.ActivationTap({name: specs[name]})
            out1 = net(planes, flat)
            got = tap.out[name]
            tap.remove()
        kind = specs[name][1]
        a = got.reshape(7, -1) if kind == "token_flat" else got
        r = ref_acts[name].reshape(7, -1) if kind == "token_flat" else ref_acts[name]
        assert torch.equal(a[..., ~mask], r[..., ~mask])
        assert torch.all(a[..., mask] == 0.25)
        assert not torch.equal(out1[0], ref[0])                     # die Policy hat sich bewegt


def test_importance_matches_manual_taylor_on_a_row_layer():
    import torch
    net = _tiny_net()
    specs = {"fusion.relu2": P.ablation_specs(net)["fusion.relu2"]}
    half = _synthetic_half(net, 8, 2, seed=9, batch_size=8)
    means = P.compute_means(net, half, specs, "cpu")

    def pol(heads, b):
        return P.policy_row_loss(heads["policy"].float(), b["masks"].float(), b["target_p"]), b["pol_w"]

    imp, wsum, _ = P.compute_importance(net, half, specs, means, "cpu", {"policy": pol})
    b = half.batches[0]
    tap = P.ActivationTap(specs)
    out = net(b["planes"].float(), b["states"].float())
    a = tap.out["fusion.relu2"]
    tap.remove()
    loss = (P.policy_row_loss(out[0], b["masks"].float(), b["target_p"]) * b["pol_w"]).sum()
    g, = torch.autograd.grad(loss, [a])
    manual = (g.double() * (a.detach().double() - torch.as_tensor(means["fusion.relu2"]))).abs().sum(0)
    assert np.allclose(imp["policy"]["fusion.relu2"], manual.numpy() / wsum["policy"])


def test_evaluate_net_end_to_end_on_tiny_margin_net():
    net = _margin_net()
    specs = P.ablation_specs(net)
    sel = _synthetic_half(net, 30, 3, seed=11)
    chk = _synthetic_half(net, 30, 3, seed=12)
    idx = np.random.default_rng(0).integers(0, chk.n_files, size=(50, chk.n_files))
    res = P.evaluate_net(net, specs, sel, chk, "cpu", idx, False, "test")
    assert set(res["ablation"]) == set(specs) | {P.COMBINED_NAME}
    assert "branch_ablation" not in res and "usage_map" not in res   # ohne Schalter keine Zusatzbloecke
    for cname, block in res["ablation"].items():
        for role in P.ROLES:
            assert set(block[role]) == {str(f) for f in P.FRACTIONS}
            g = block[role]["0.5"]["gesamt"]
            assert g["policy_kl"]["diff"] is not None and g["policy_kl"]["diff"] >= -1e-9
    for n in specs:
        j = res["schichten"][n]["jaccard_top50"]
        assert j is not None and 0.0 <= j <= 1.0
    assert res["verdikte_netz"]["regel1"]["policy"]["stufe"] in (P.MET, P.MISSED, P.UNCLEAR)
    assert res["verdikte_netz"]["regel2"]["stufe"] in (P.MET, P.MISSED, P.UNCLEAR)
    comb = res["ablation"][P.COMBINED_NAME]["policy"]["0.75"]["abladierte_einheiten"]
    assert comb["fusion.relu1"] == 12 and comb["trunk.block0.out"] == 6


# ---------------------------------------------------------------------------
# Nutzungskarte der Breite
# ---------------------------------------------------------------------------

def _margin_net_with_blocks():
    import torch
    from config import INPUT_SIZE
    from neural_net import MosaicEntityNet
    torch.manual_seed(2)
    return MosaicEntityNet(input_size=INPUT_SIZE, hidden_size=16, d_model=8, entity_layers=2, entity_heads=2,
                           opp_points_head=True, value_head_variant="margin", margin_k_min=-5,
                           margin_k_max=5, margin_target="rest", margin_leaf_mode="p",
                           margin_round_blocks="leaf").eval()


def _towers_net(round_blocks="leaf"):
    import torch
    from config import INPUT_SIZE
    from entity_towers_net import MosaicEntityTowersNet
    torch.manual_seed(4)
    return MosaicEntityTowersNet(input_size=INPUT_SIZE, hidden_size=16, d_model=8, entity_layers=1,
                                 entity_heads=2, value_head_variant="margin", margin_k_min=-5, margin_k_max=5,
                                 margin_target="rest", margin_leaf_mode="p",
                                 margin_round_blocks=round_blocks).eval()


def test_usage_map_end_to_end_joint_and_towers():
    for net in (_margin_net_with_blocks(), _towers_net()):
        specs = P.ablation_specs(net)
        sel = _synthetic_half(net, 30, 3, seed=31)
        chk = _synthetic_half(net, 30, 3, seed=32)
        idx = np.random.default_rng(0).integers(0, chk.n_files, size=(50, chk.n_files))
        res = P.evaluate_net(net, specs, sel, chk, "cpu", idx, False, "test", usage_map=True)
        um = res["usage_map"]
        assert set(um["schichten"]) == set(specs)
        for n, lay in um["schichten"].items():
            assert lay["urteil"]["urteil"] in (P.MAP_CONFIRMED, P.MAP_NOT_CONFIRMED)
            assert abs(sum(c["anteil_breite"] for c in lay["klassen"].values()) - 1.0) < 1e-9
            for c in um["verbraucher"]:
                share = lay["traegermenge"][c]["anteil_breite"]
                assert share is None or 0.0 < share <= 1.0
        if hasattr(net, "detach_value_base"):
            assert um["tuerme_netz"] and um["hinweis_tuerme"]
            assert net.detach_value_base is True
            # Die Policy liest die Wert-Fusion nicht, der Wert die Policy-Fusion nicht.
            assert um["schichten"]["value_fusion.relu2"]["traegermenge"]["policy"]["anteil_breite"] is None
            assert um["schichten"]["fusion.relu2"]["traegermenge"]["value"]["anteil_breite"] is None
            # Mit offenem Schalter erreicht der Wert die Basis.
            assert um["schichten"]["trunk.block0.out"]["traegermenge"]["value"]["anteil_breite"] is not None
            assert "opp_points" not in um["verbraucher"]
        else:
            assert "opp_points" in um["verbraucher"] and "round_block4" in um["verbraucher"]
    # Ohne Karte bleibt der Rueckgabewert der rollenbezogenen Sonde ohne usage_map.
    net = _margin_net()
    specs = P.ablation_specs(net)
    sel, chk = _synthetic_half(net, 20, 2, seed=41), _synthetic_half(net, 20, 2, seed=42)
    idx = np.random.default_rng(0).integers(0, 2, size=(20, 2))
    assert "usage_map" not in P.evaluate_net(net, specs, sel, chk, "cpu", idx, False, "test")


def test_branch_ablation_hooks_cut_exactly_one_branch():
    """Ganze Zweige auf den Mittelwert: der abladierte Zweig hat keinen Einfluss mehr auf die Policy, der andere
    behaelt ihn; die zwei Abgriffe sind die Fusions-Eingaenge."""
    import torch
    net = _tiny_net()
    specs = P.ablation_specs(net)
    sub = P.branch_specs(specs)
    assert set(sub) == {P.BRANCH_TRUNK, P.BRANCH_FLAT}
    assert sub[P.BRANCH_TRUNK][0] is net.conv.norm and sub[P.BRANCH_FLAT][0] is net.flat_branch[-1]
    n_units = {P.BRANCH_TRUNK: 36 * 8, P.BRANCH_FLAT: 16}
    means = {k: np.full(n, 0.5) for k, n in n_units.items()}
    g = torch.Generator().manual_seed(5)
    pl1, pl2 = torch.rand(6, 3, 6, 6, generator=g), torch.rand(6, 3, 6, 6, generator=g)
    fl1, fl2 = torch.rand(6, 20, generator=g), torch.rand(6, 20, generator=g)

    def policy(cname, planes, flat):
        plan = {n: np.ones(n_units[n], dtype=bool) for n in P.BRANCH_CONFIGS[cname]}
        with torch.no_grad(), P.MeanAblationHooks(sub, plan, means, "cpu"):
            return net(planes, flat)[0]

    assert torch.equal(policy("rumpf", pl1, fl1), policy("rumpf", pl2, fl1))
    assert not torch.equal(policy("rumpf", pl1, fl1), policy("rumpf", pl1, fl2))
    assert torch.equal(policy("flach_zweig", pl1, fl1), policy("flach_zweig", pl1, fl2))
    assert not torch.equal(policy("flach_zweig", pl1, fl1), policy("flach_zweig", pl2, fl1))
    assert torch.equal(policy("beide", pl1, fl1), policy("beide", pl2, fl2))
    with torch.no_grad():
        assert not torch.equal(policy("beide", pl1, fl1), net(pl1, fl1)[0])


def test_branch_ablation_end_to_end_with_round_blocks():
    net = _margin_net_with_blocks()
    specs = P.ablation_specs(net)
    sel = _synthetic_half(net, 30, 3, seed=21)
    chk = _synthetic_half(net, 40, 4, seed=22)
    idx = np.random.default_rng(1).integers(0, chk.n_files, size=(40, chk.n_files))
    res = P.evaluate_branch_ablation(net, specs, sel, chk, "cpu", idx, False, "test")
    assert res["rundenbloecke"] == "leaf"
    assert res["n_einheiten"][P.BRANCH_FLAT] == 16
    assert set(res["konfigurationen"]) == {"rumpf", "flach_zweig", "beide"}
    for cname, c in res["konfigurationen"].items():
        assert set(c["ergebnis"]) == set(P.ROW_SETS)
        for key in ("R1", "R2", "R3", "R4", "R5", "R3-R5", "gesamt"):
            r = c["ergebnis"][key]
            assert r["brier_main"]["n_zeilen"] > 0 and r["brier_leaf"]["diff"] is not None
            # KL ist je Zeile >= 0; float32-Rundung bei winziger Ablation (flacher Zweig im Zufallsnetz) kann
            # den gewichteten Mittelwert um ~1e-7 unter 0 druecken
            assert r["policy_kl"]["diff"] is not None and r["policy_kl"]["diff"] >= -1e-6
    # Rundenblock R1-R4: je Runde die Zeilen dieser Runde (40 Zeilen, Runde = i % 5 + 1, eine Haelfte mit Gewicht)
    assert res["konfigurationen"]["beide"]["ergebnis"]["R2"]["brier_leaf"]["n_zeilen"] == 8
    # die Rundenzeile traegt die Differenz zum unveraenderten Netz: mit - ohne
    leaf = res["konfigurationen"]["rumpf"]["ergebnis"]["R1"]["brier_leaf"]
    assert abs(leaf["diff"] - (leaf["mit"] - leaf["ohne"])) < 1e-9
    compact = P.compact_branch_rows(res["konfigurationen"]["beide"]["ergebnis"])
    assert compact["R1"]["brier_leaf"]["n_zeilen"] == 8


class EntityRoleAblationProbeTests(unittest.TestCase):
    def test_all(self):
        for name, fn in sorted(globals().items()):
            if name.startswith("test_") and callable(fn):
                with self.subTest(name):
                    fn()


if __name__ == "__main__":
    unittest.main()
