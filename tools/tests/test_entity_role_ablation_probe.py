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


def test_ranking_and_selection_of_least_important_units():
    imp = np.array([0.5, 0.1, 0.1, 0.9, 0.0, 0.3, 0.7, 0.2])
    assert P.n_select(8, 0.25) == 2 and P.n_select(8, 0.5) == 4 and P.n_select(8, 0.75) == 6
    assert list(P.least_important_units(imp, 0.25)) == [1, 4]          # 0.0 und der erste der 0.1
    assert list(P.least_important_units(imp, 0.5)) == [1, 2, 4, 7]
    assert list(P.top_units(imp, 0.5)) == [0, 3, 5, 6]
    low, top = set(P.least_important_units(imp, 0.5)), set(P.top_units(imp, 0.5))
    assert low.isdisjoint(top) and len(low | top) == 8
    assert P.n_select(1728, 0.25) == 432 and P.n_select(5, 0.5) == 3


def test_jaccard():
    assert P.jaccard([0, 1, 2], [0, 1, 2]) == 1.0
    assert P.jaccard([0, 1], [2, 3]) == 0.0
    assert abs(P.jaccard([0, 1, 2, 3], [2, 3, 4, 5]) - 2 / 6) < 1e-12
    assert P.jaccard([], []) is None


def test_apply_mean_ablation_changes_exactly_the_selected_units():
    import torch
    torch.manual_seed(3)
    for kind, shape, n_units in (("row", (5, 6), 6), ("token", (5, 4, 6), 6), ("token_flat", (5, 4, 6), 24)):
        out = torch.randn(*shape)
        mask_np = np.zeros(n_units, dtype=bool)
        mask_np[[1, 4]] = True
        mean = torch.arange(n_units, dtype=torch.float32) + 100.0
        res = P.apply_mean_ablation(out, kind, torch.as_tensor(mask_np), mean)
        if kind == "row":
            sel, keep = res[:, mask_np], res[:, ~mask_np]
            assert torch.equal(keep, out[:, ~mask_np])
            assert torch.equal(sel, mean[mask_np].expand(5, -1))
        elif kind == "token":
            assert torch.equal(res[..., ~mask_np], out[..., ~mask_np])
            assert torch.equal(res[..., mask_np], mean[mask_np].expand(5, 4, -1))
        else:
            flat_res, flat_out = res.reshape(5, -1), out.reshape(5, -1)
            assert torch.equal(flat_res[:, ~mask_np], flat_out[:, ~mask_np])
            assert torch.equal(flat_res[:, mask_np], mean[mask_np].expand(5, -1))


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


def test_importance_shapes_and_zero_weight_gives_zero():
    import torch
    net = _tiny_net()
    specs = P.ablation_specs(net)
    half = _synthetic_half(net, 20, 4, seed=5)
    means = P.compute_means(net, half, specs, "cpu")
    assert means["trunk.flat"].shape == (36 * 8,) and means["trunk.block0.out"].shape == (8,)

    def pol(heads, b):
        return P.policy_row_loss(heads["policy"].float(), b["masks"].float(), b["target_p"]), b["pol_w"]

    def nothing(heads, b):
        return heads["policy"][:, 0], torch.zeros_like(b["pol_w"])

    imp, wsum, nrows = P.compute_importance(net, half, specs, means, "cpu", {"policy": pol, "value": nothing})
    assert wsum["policy"] == 10.0 and nrows["policy"] == 10 and wsum["value"] == 0.0
    for n in specs:
        assert imp["policy"][n].shape == means[n].shape
        assert np.all(imp["policy"][n] >= 0) and np.isfinite(imp["policy"][n]).all()
        assert np.all(imp["value"][n] == 0)
    assert imp["policy"]["fusion.relu2"].sum() > 0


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


def test_paired_summary_and_bootstrap():
    rng = np.random.default_rng(0)
    n, f = 200, 10
    fp = np.arange(n) % f
    base = rng.random(n)
    abl = base + 0.01
    w = np.ones(n)
    idx = np.random.default_rng(1).integers(0, f, size=(200, f))
    s = P.paired_summary(abl, base, w, np.ones(n, dtype=bool), fp, f, idx)
    assert abs(s["diff"] - 0.01) < 1e-12 and s["sig_pos"] and not s["sig_neg"]
    assert abs(s["ci95"][0] - 0.01) < 1e-9 and abs(s["ci95"][1] - 0.01) < 1e-9
    kl = P.paired_summary(np.full(n, 0.2), None, w, np.ones(n, dtype=bool), fp, f, idx)
    assert abs(kl["diff"] - 0.2) < 1e-12 and kl["ohne"] is None
    empty = P.paired_summary(abl, base, np.zeros(n), np.ones(n, dtype=bool), fp, f, idx)
    assert empty["diff"] is None and empty["n_zeilen"] == 0


def _summ(lo, hi, sig_pos=None, sig_neg=None):
    return {"diff": (lo + hi) / 2, "ci95": [lo, hi],
            "sig_pos": lo > 0 if sig_pos is None else sig_pos, "sig_neg": hi < 0 if sig_neg is None else sig_neg}


def _ablation(pol_ci, brier_ci):
    res = {}
    for key in P.ROW_SETS:
        res[key] = {"policy_loss": _summ(*pol_ci), "brier_main": _summ(*brier_ci)}
    return {P.COMBINED_NAME: {"policy": {"0.5": res}, "value": {"0.5": res}}}


def test_threshold_levels_and_seed_combination():
    thr = P.POLICY_LOSS_MAX_RISE
    assert P.threshold_level(_summ(0.001, 0.004), thr) == P.MET
    assert P.threshold_level(_summ(0.006, 0.02), thr) == P.MISSED
    assert P.threshold_level(_summ(0.003, 0.008), thr) == P.UNCLEAR
    assert P.threshold_level(None, thr) == P.UNCLEAR
    assert P.combine_seeds([P.MET, P.MET]) == P.HOLDS
    assert P.combine_seeds([P.MISSED, P.MISSED]) == P.FAILS
    assert P.combine_seeds([P.MET, P.MISSED]) == P.UNDECIDED
    assert P.combine_seeds([P.MET, P.UNCLEAR]) == P.UNDECIDED


def test_rule1_and_rule2_per_net():
    r1 = P.rule1_net(_ablation((0.0, 0.004), (0.003, 0.01)))
    assert r1["policy"]["stufe"] == P.MET and r1["value"]["stufe"] == P.MISSED
    assert r1["value"]["hauptmenge"] == "R3-R5" and r1["policy"]["hauptmenge"] == "gesamt"
    assert r1["policy"]["je_runde"]["R3"] == P.MET
    layers = {"trunk.block0.out": 0.1, "trunk.block1.out": 0.2, "fusion.relu1": 0.25, "fusion.relu2": 0.1,
              "trunk.flat": 0.9, "flat_branch.relu": 0.9}
    pos = {k: {"policy_loss_value_rank_minus_policy_rank": _summ(0.01, 0.02),
               "brier_main_policy_rank_minus_value_rank": _summ(0.001, 0.003)} for k in P.ROW_SETS}
    assert P.rule2_net(layers, pos)["stufe"] == P.MET                # trunk.flat zaehlt nicht
    assert P.rule2_net({**layers, "fusion.relu1": 0.3}, pos)["stufe"] == P.MISSED
    neg = {k: {"policy_loss_value_rank_minus_policy_rank": _summ(-0.02, -0.01),
               "brier_main_policy_rank_minus_value_rank": _summ(0.001, 0.003)} for k in P.ROW_SETS}
    assert P.rule2_net(layers, neg)["stufe"] == P.MISSED
    flat = {k: {"policy_loss_value_rank_minus_policy_rank": _summ(-0.01, 0.02),
                "brier_main_policy_rank_minus_value_rank": _summ(0.001, 0.003)} for k in P.ROW_SETS}
    assert P.rule2_net(layers, flat)["stufe"] == P.UNCLEAR


def _net_entry(net_role, seed, pol_level, val_level, r2_level, round_levels=None):
    rl = round_levels or {f"R{r}": pol_level for r in P.ROUNDS}
    return {"rolle_netz": net_role, "seed": seed, "verdikte_netz": {
        "regel1": {"policy": {"stufe": pol_level, "je_runde": rl},
                   "value": {"stufe": val_level, "je_runde": {f"R{r}": val_level for r in P.ROUNDS}}},
        "regel2": {"stufe": r2_level}}}


def test_verdicts_across_seeds_including_not_decided():
    nets = [_net_entry("actor", 1, P.MET, P.MISSED, P.MET),
            _net_entry("actor", 2, P.MET, P.MISSED, P.MISSED,
                       round_levels={"R1": P.MET, "R2": P.MISSED, "R3": P.MET, "R4": P.MET, "R5": P.MET}),
            _net_entry("critic", 1, P.UNCLEAR, P.MET, P.MISSED),
            _net_entry("critic", 2, P.MET, P.MET, P.MISSED)]
    v = P.verdicts_across_seeds(nets)
    a, c = v["actor"], v["critic"]
    assert a["regel1_halbe_breite"]["policy"]["verdikt"] == P.HOLDS
    assert a["regel1_halbe_breite"]["value"]["verdikt"] == P.FAILS
    assert a["regel2_getrennte_einheiten"]["verdikt"] == P.UNDECIDED      # Seeds widersprechen sich
    assert a["regel1_halbe_breite"]["policy"]["regel3_je_runde"]["R2"] == P.UNDECIDED
    assert a["regel1_halbe_breite"]["policy"]["regel3_je_runde"]["R1"] == P.HOLDS
    assert c["regel1_halbe_breite"]["policy"]["verdikt"] == P.UNDECIDED   # ein Seed unklar
    assert c["regel1_halbe_breite"]["value"]["verdikt"] == P.HOLDS
    assert c["regel2_getrennte_einheiten"]["verdikt"] == P.FAILS
    single = P.verdicts_across_seeds([_net_entry("actor", 1, P.MET, P.MET, P.MET)])
    assert single["actor"]["regel1_halbe_breite"]["policy"]["verdikt"] == P.UNDECIDED


def test_evaluate_net_end_to_end_on_tiny_margin_net():
    net = _margin_net()
    specs = P.ablation_specs(net)
    sel = _synthetic_half(net, 30, 3, seed=11)
    chk = _synthetic_half(net, 30, 3, seed=12)
    idx = np.random.default_rng(0).integers(0, chk.n_files, size=(50, chk.n_files))
    res = P.evaluate_net(net, specs, sel, chk, "cpu", idx, False, "test")
    assert set(res["ablation"]) == set(specs) | {P.COMBINED_NAME}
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


def test_carrier_set_hand_example_and_participation_ratio():
    # 5 + 3 + 1 = 9 = genau 90 % von 10: die Schwelle zaehlt als erreicht.
    assert list(P.carrier_set([5.0, 3.0, 1.0, 1.0])) == [0, 1, 2]
    assert list(P.carrier_set([1.0, 3.0, 5.0, 1.0])) == [0, 1, 2]           # Gleichstand nach Index
    assert len(P.carrier_set(np.ones(10))) == 9
    assert list(P.carrier_set([0.0, 7.0, 0.0])) == [1]
    assert P.carrier_set(np.zeros(4)) is None
    assert abs(P.participation_ratio(np.ones(8)) - 8.0) < 1e-12
    assert abs(P.participation_ratio([0.0, 2.0, 0.0]) - 1.0) < 1e-12
    assert P.participation_ratio(np.zeros(3)) is None


def test_consumer_classes():
    cls = P.consumer_classes({"policy": np.array([0, 1, 2]), "value": np.array([2, 3]), "points": None}, 6)
    assert set(cls) == {"keiner", "nur policy", "nur value", "policy+value"}
    assert cls["nur policy"]["idx"] == [0, 1] and cls["policy+value"]["idx"] == [2]
    assert cls["nur value"]["idx"] == [3] and cls["keiner"]["idx"] == [4, 5]
    assert abs(sum(c["anteil_breite"] for c in cls.values()) - 1.0) < 1e-12
    assert abs(cls["keiner"]["anteil_breite"] - 2 / 6) < 1e-12


def test_spearman_and_group_carriers():
    assert abs(P.spearman([1, 2, 3, 4], [10, 20, 30, 40]) - 1.0) < 1e-12
    assert abs(P.spearman([1, 2, 3, 4], [4, 3, 2, 1]) + 1.0) < 1e-12
    assert P.spearman([1, 1, 1], [1, 2, 3]) is None
    assert list(P.rankdata_average([3.0, 1.0, 3.0])) == [2.5, 1.0, 2.5]
    g = P.group_carriers({"R1": np.array([9.0, 1.0, 0.0, 0.0]), "R2": np.array([0.0, 0.0, 9.0, 1.0]),
                          "R3": None}, 4)
    assert g["traegermenge_anteil_breite"] == {"R1": 0.25, "R2": 0.25, "R3": None}
    assert g["jaccard"] == {"R1|R2": 0.0}
    assert g["nur_in_einer_gruppe_anteil_breite"] == 0.5 and g["nur_in_einer_gruppe_anteil_vereinigung"] == 1.0


def test_phase_codes_from_states():
    from config import INPUT_SIZE
    from value_residual_report import PHASE_OFFSET, PHASE_ORDER, SIGHT_START
    first = SIGHT_START + PHASE_OFFSET
    s = np.zeros((4, INPUT_SIZE), dtype=np.float32)
    s[0, first + PHASE_ORDER.index("drafting")] = 1.0
    s[1, first + PHASE_ORDER.index("tiling")] = 1.0
    s[2, first + PHASE_ORDER.index("start_placement")] = 1.0
    codes, rep = P.phase_codes_from_states(s)                              # Zeile 3 ohne Bit
    assert list(codes) == [0, 1, 2, 2] and rep["verfuegbar"] and rep["zeilen_ohne_bit"] == 1
    s[3, first] = 0.5
    codes, rep = P.phase_codes_from_states(s)
    assert codes is None and not rep["verfuegbar"]
    codes, rep = P.phase_codes_from_states(np.zeros((3, 20)))
    assert codes is None and not rep["verfuegbar"]


def test_grouped_importance_rounds_and_phases_sum_to_total_and_match_role_importance():
    net = _margin_net_with_blocks()
    specs = P.ablation_specs(net)
    half = _synthetic_half(net, 40, 4, seed=21, batch_size=16)
    means = P.compute_means(net, half, specs, "cpu")
    consumers = P.make_usage_consumers(net, False)
    assert list(consumers) == ["policy", "value", "points", "opp_points", "round_block1", "round_block2",
                               "round_block3", "round_block4"]
    sums, wsums, nrows = P.compute_grouped_importance(net, half, specs, means, "cpu", consumers)
    for c in consumers:
        assert abs(wsums[c]["round"].sum() - wsums[c]["total"]) < 1e-9
        assert abs(wsums[c]["phase"].sum() - wsums[c]["total"]) < 1e-9
        for n in specs:
            assert np.allclose(sums[c]["round"][n].sum(axis=0), sums[c]["total"][n], rtol=1e-10, atol=1e-14)
            assert np.allclose(sums[c]["phase"][n].sum(axis=0), sums[c]["total"][n], rtol=1e-10, atol=1e-14)
    # Block b sieht nur Zeilen seiner Runde.
    for b in range(1, 5):
        w = wsums[f"round_block{b}"]["round"]
        assert w[b - 1] > 0 and all(w[i] == 0 for i in range(5) if i != b - 1)
    # Rundenbloecke lesen fusion: ihr Gradient erreicht den Rumpf (neu gerechnet), aber nicht den Policy-Kopf.
    assert sums["round_block1"]["total"]["trunk.block0.out"].sum() > 0
    # policy und value: dieselbe Wichtigkeit wie die Rollen der rollenbezogenen Sonde.
    imp, wsum, _ = P.compute_importance(net, half, specs, means, "cpu", P.make_role_losses(net, True, False))
    for role in P.ROLES:
        assert abs(wsums[role]["total"] - wsum[role]) < 1e-6
        for n in specs:
            assert np.allclose(sums[role]["total"][n] / wsums[role]["total"], imp[role][n], rtol=1e-5, atol=1e-10)


def test_towers_switch_default_detaches_and_probe_switch_reaches_base():
    import torch
    from neural_net import named_outputs
    net = _towers_net()
    g = torch.Generator().manual_seed(13)
    planes, flat = torch.rand(5, net.conv.in_channels, 6, 6, generator=g), torch.rand(5, net.input_size, generator=g)
    base_params = [p for n, p in net.named_parameters() if n.startswith("conv.")]
    assert net.detach_value_base is True and "detach_value_base" not in vars(net)
    out_default = net(planes, flat)
    loss = named_outputs(net, out_default)["margin_logits"].sum()
    grads = torch.autograd.grad(loss, base_params, allow_unused=True)
    assert all(gr is None or float(gr.abs().sum()) == 0.0 for gr in grads)
    with P.ValueBaseGradient(net):
        assert net.detach_value_base is False
        out_open = net(planes, flat)
        loss = named_outputs(net, out_open)["margin_logits"].sum()
        grads = torch.autograd.grad(loss, base_params, allow_unused=True)
        assert any(gr is not None and float(gr.abs().sum()) > 0.0 for gr in grads)
    assert net.detach_value_base is True and "detach_value_base" not in vars(net)
    assert all(torch.equal(a, b) for a, b in zip(out_default, out_open))
    names = set(P.ablation_specs(net))
    assert {"value_fusion.relu1", "value_fusion.relu2", "fusion.relu1", "fusion.relu2"} <= names


def test_map_layer_verdict_by_the_registered_wording():
    def d(v):
        return {"diff": v}
    classes = {"nur policy": {"anteil_breite": 0.3}, "nur value": {"anteil_breite": 0.2},
               "keiner": {"anteil_breite": 0.5}}
    damage = {"traegermenge:policy": {"policy": d(0.10), "value": d(0.01)},
              "traegermenge:value": {"policy": d(0.02), "value": d(0.20)},
              "klasse:nur policy": {"policy": d(0.05), "value": d(0.02)},      # rel 0.5 gegen 0.1
              "klasse:nur value": {"policy": d(0.002), "value": d(0.10)}}      # rel 0.5 gegen 0.02
    v = P.map_layer_verdict(classes, damage, ["policy", "value"])
    assert v["urteil"] == P.MAP_CONFIRMED and v["anteile_zitierbar"]
    damage["klasse:nur value"] = {"policy": d(0.002), "value": d(0.01)}       # rel 0.05 gegen 0.02 ... noch ok
    assert P.map_layer_verdict(classes, damage, ["policy", "value"])["urteil"] == P.MAP_CONFIRMED
    damage["klasse:nur value"] = {"policy": d(0.002), "value": d(0.001)}      # rel 0.005 < 0.02
    v = P.map_layer_verdict(classes, damage, ["policy", "value"])
    assert v["urteil"] == P.MAP_NOT_CONFIRMED and not v["anteile_zitierbar"]
    v = P.map_layer_verdict({"keiner": {"anteil_breite": 1.0}}, {}, ["policy", "value"])
    assert v["urteil"] == P.MAP_NOT_CONFIRMED and v["grund"]
    small = {"nur policy": {"anteil_breite": 0.01}, "keiner": {"anteil_breite": 0.99}}
    assert P.map_layer_verdict(small, damage, ["policy", "value"])["urteil"] == P.MAP_NOT_CONFIRMED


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


def test_branch_ablation_leaves_other_points_untouched():
    """Ohne den Schalter bleibt der Rueckgabewert von evaluate_net ohne Zweig-Schluessel (Punkte 1-5)."""
    net = _margin_net()
    specs = P.ablation_specs(net)
    sel = _synthetic_half(net, 20, 2, seed=31)
    chk = _synthetic_half(net, 20, 2, seed=32)
    idx = np.random.default_rng(2).integers(0, chk.n_files, size=(20, chk.n_files))
    res = P.evaluate_net(net, specs, sel, chk, "cpu", idx, False, "test")
    assert "branch_ablation" not in res


class EntityRoleAblationProbeTests(unittest.TestCase):
    def test_all(self):
        for name, fn in sorted(globals().items()):
            if name.startswith("test_") and callable(fn):
                with self.subTest(name):
                    fn()


if __name__ == "__main__":
    unittest.main()
