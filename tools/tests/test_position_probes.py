"""Synthetische Tests der Stellungs-Sonden (position_probe_common, excursion_move_choice,
foreign_position_baseline), ohne Engine und ohne Netz: die ID-Funktion wird injiziert."""
import math
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))
sys.path.insert(0, str(ROOT))

import position_probe_common as pc  # noqa: E402
import excursion_move_choice as emc  # noqa: E402
import foreign_position_baseline as fpb  # noqa: E402


def fake_id(env: dict) -> int:
    return int(env["id"])


def kid(aid: int, prior: float = 0.1, visits: int = 0, moon=None) -> dict:
    act = {"type": "stone", "k": aid, "moon_order": list(moon or [])}
    return {"action": act, "action_id": aid, "prior": prior, "visits": visits}


def test_map_env_action_unique_and_moon_order():
    kids = [kid(1), kid(2, moon=[3, 4]), kid(2, moon=[4, 3])]
    assert pc.map_env_action({"type": "stone", "id": 1}, kids, fake_id) is kids[0]
    hit = pc.map_env_action({"type": "stone", "id": 2, "moon_order": [4, 3]}, kids, fake_id)
    assert hit is kids[2]
    assert pc.map_env_action({"type": "stone", "id": 2, "moon_order": [1]}, kids, fake_id) is None
    assert pc.map_env_action({"type": "stone", "id": 9}, kids, fake_id) is None


def test_id_sets_agree():
    kids = [kid(1), kid(2)]
    assert pc.id_sets_agree([{"id": 2}, {"id": 1}], kids, fake_id)
    assert not pc.id_sets_agree([{"id": 1}], kids, fake_id)


def test_mover_win_p_flips_perspective():
    assert pc.mover_win_p(0.7, 0, 0) == 0.7
    assert abs(pc.mover_win_p(0.7, 1, 0) - 0.3) < 1e-12
    assert pc.mover_win_p(None, 0, 0) is None


def test_kl_zero_for_equal_and_positive_otherwise():
    p = {"a": 0.5, "b": 0.5}
    assert abs(pc.kl(p, p)) < 1e-12
    assert pc.kl(p, {"a": 0.9, "b": 0.1}) > 0
    assert abs(pc.kl({"a": 1.0}, {"a": 0.5, "b": 0.5}) - math.log(2)) < 1e-12


def test_tempered_draw_limits():
    rng = np.random.default_rng(0)
    w = [0.97, 0.01, 0.01, 0.01]
    cold = [pc.tempered_draw(w, 1.0, rng) for _ in range(2000)]
    flat = [pc.tempered_draw(w, math.inf, rng) for _ in range(4000)]
    assert np.mean(np.array(cold) == 0) > 0.9
    assert 0.2 < np.mean(np.array(flat) == 0) < 0.3


def test_bootstrap_mean_groups_and_nan():
    b = pc.bootstrap_mean([1.0, 1.0, 3.0, float("nan")], ["f1", "f1", "f2", "f2"], n_boot=200)
    assert b["n"] == 3 and b["n_groups"] == 2
    assert abs(b["mean"] - 5 / 3) < 1e-12
    assert b["ci95"][0] <= b["mean"] <= b["ci95"][1]


def test_glance_actions_complete_or_none():
    acts = [{"action": {"k": 1}, "action_id": 1, "prior": 0.4}, {"action": {"k": 2}, "action_id": 2, "prior": 0.6}]
    good = {"n_actions": 2, "n_prior_missing": 0, "actions": acts, "win_p": 0.6, "current_player": 0}
    assert pc.glance_actions(good) == acts
    assert pc.glance_actions(dict(good, n_prior_missing=1)) is None
    assert pc.glance_actions(dict(good, n_actions=3)) is None
    assert pc.glance_actions({"error": "x"}) is None
    assert abs(sum(pc.glance_prior_dist(good).values()) - 1.0) < 1e-12


def test_derive_specs_budgets():
    tmp_path = Path(tempfile.mkdtemp())
    base = tmp_path / "b.spec.json"
    base.write_text('{"node_kind_net_sims": {"main": 565, "rotation": 64}, "r5_net_sims": 400, "x": 1}')
    specs = pc.derive_specs(str(base), str(tmp_path / "out"), "t", 16)
    import json
    ref = json.loads(Path(specs["ref"]).read_text())
    arm = json.loads(Path(specs["arm"]).read_text())
    assert ref["node_kind_net_sims"] == {"main": 9040, "rotation": 1024} and ref["r5_net_sims"] == 6400
    assert set(specs) == {"arm", "ref"}
    assert arm["node_kind_net_sims"]["main"] == 565 and arm["tree_reuse"] == 0 and arm["x"] == 1


def _site(policy, played):
    return {"policy": policy, "played_action": played}


def test_pick_rules_excludes_search_move():
    kids = [kid(1, 0.6), kid(2, 0.3), kid(3, 0.1)]
    pol = [{"action": {"type": "stone", "id": 1}, "prob": 0.7},
           {"action": {"type": "stone", "id": 3}, "prob": 0.2},
           {"action": {"type": "stone", "id": 2}, "prob": 0.1}]
    rng = np.random.default_rng(1)
    for _ in range(50):
        out = emc.pick_rules(_site(pol, {"type": "stone", "id": 2}), kids, rng, fake_id)
        assert out["S"] is kids[0]
        assert out["R0"] is kids[1]
        assert out["R2"] is kids[2]
        assert out["R1"] is not kids[0] and out["R3"] is not kids[0]


def test_pick_rules_skips_tie_and_marks_played_equal_search():
    kids = [kid(1), kid(2)]
    tie = [{"action": {"type": "stone", "id": 1}, "prob": 0.5}, {"action": {"type": "stone", "id": 2}, "prob": 0.5}]
    rng = np.random.default_rng(2)
    assert emc.pick_rules(_site(tie, {"type": "stone", "id": 2}), kids, rng, fake_id) == {
        "_skip": "suchziel_gleichstand"}
    pol = [{"action": {"type": "stone", "id": 1}, "prob": 0.8}, {"action": {"type": "stone", "id": 2}, "prob": 0.2}]
    out = emc.pick_rules(_site(pol, {"type": "stone", "id": 1}), kids, rng, fake_id)
    assert out["R0"] == "gleich_suchzug"


def test_metric_rows_and_verdict():
    sites = []
    for i in range(40):
        f = f"f{i % 8}"
        sites.append({"file": f, "round": 1, "kids": {
            "S": {"ref_wp": 0.6, "net_wp": 0.6, "kl": 0.1},
            "R0": {"ref_wp": 0.58, "net_wp": 0.57, "kl": 0.1},
            "R1": {"ref_wp": 0.57, "net_wp": 0.37, "kl": 0.3},
            "R2": {"ref_wp": 0.59, "net_wp": 0.55, "kl": 0.2},
            "R3": {"ref_wp": 0.30, "net_wp": 0.5, "kl": 0.5}}})
    rows = emc.metric_rows(sites)
    assert abs(rows[0]["a_R0"] - 0.02) < 1e-12 and abs(rows[0]["b_R1"] - 0.04) < 1e-12
    ev = emc.evaluate(rows)
    v = emc.verdict(ev, {"mean_abs_brier_diff": 0.001})
    assert v["regel_erfuellt"] == ["R1", "R2"]
    assert v["ausgang"].startswith("R1 schlaegt R0")
    v2 = emc.verdict(ev, {"mean_abs_brier_diff": 1.0})
    assert v2["ausgang"].startswith("nicht aufgeloest")


def test_baseline_candidate_filter_f0_before_site():
    base = {"state": {"phase": "drafting", "round": 1, "valid_moves": []}, "valid_actions": [{"type": "stone"}, {"type": "stone"}],
            "state_exact_fields": {}}
    assert fpb.is_candidate(dict(base), "F0", True)
    assert fpb.is_candidate(dict(base, deviation={"rel": -1}), "F0", True)
    assert not fpb.is_candidate(dict(base, deviation={"rel": 1}), "F0", True)
    assert fpb.is_candidate(dict(base, deviation={"rel": 1}), "F1", True)
    no_exact = {k: v for k, v in base.items() if k != "state_exact_fields"}
    assert not fpb.is_candidate(no_exact, "F1", True) and fpb.is_candidate(no_exact, "F3", False)


def test_baseline_sub_node_excluded_only_for_bridge():
    base = {"state": {"phase": "drafting", "round": 1, "valid_moves": []}}
    sub = dict(base, valid_actions=[{"type": "choose_moon_top"}, {"type": "choose_moon_top"}])
    full = dict(base, valid_actions=[{"type": "stone"}, {"type": "stone"}])
    assert fpb.is_sub_node(sub) and not fpb.is_sub_node(full)
    assert not fpb.is_candidate(sub, "F3", False) and fpb.is_candidate(full, "F3", False)
    assert fpb.is_candidate(dict(sub, state_exact_fields={}), "F1", True)


def test_baseline_surcharge_and_dgen():
    m = lambda x: {"mean": x, "ci95": [x - 0.01, x + 0.01]}  # noqa: E731
    summ = {"g3-b31": {"F0": {k: m(0.10) for k in fpb.METRICS}, "F1": {k: m(0.15) for k in fpb.METRICS}},
            "g2-b90": {"F0": {k: m(0.13) for k in fpb.METRICS}, "F1": {k: m(0.11) for k in fpb.METRICS}}}
    s = fpb.surcharges(summ, {"g3-b31": "F0", "g2-b90": "F1"})
    assert abs(s["g3-b31"]["F1"]["value_brier"]["mean"] - 0.05) < 1e-12
    assert abs(s["D_gen"]["value_brier"]["mean"] - 0.03) < 1e-12
    assert s["D_gen"]["value_brier"]["range"][0] < 0.03 < s["D_gen"]["value_brier"]["range"][1]


class PositionProbeTests(unittest.TestCase):
    def test_all(self):
        for name, fn in sorted(globals().items()):
            if name.startswith("test_") and callable(fn):
                with self.subTest(name):
                    fn()


if __name__ == "__main__":
    unittest.main()
