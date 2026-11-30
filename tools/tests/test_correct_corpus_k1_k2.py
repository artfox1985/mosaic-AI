# -*- coding: utf-8 -*-
"""Abnahmen fuer tools/correct_corpus_k1_k2.py (PREREG_entity_search_generations.md par.6).

* synthetischer Record der Wahlstufe (peek + Wahlzuege) -> A/B korrekt, normiert, Felder;
* Start-Record verworfen; unveraenderter Record pickle-gleich;
* Orakel: die A/B-Zustaende des Werkzeugs sind GLEICH dem, was die Engine bei gesetztem Tor
  `stack_stop_node` selbst schreibt (zwei Partien mit gleichem Seed, eine mit Tor, gleiche
  Zuege). Verglichen wird das ganze `state_to_json` ausser dem Log-Fenster; vom Log wird die
  Aufhoer-Zeile verglichen (das Fenster der Tor-Partie traegt fruehere Aufhoer-Zeilen mit).
"""
from __future__ import annotations

import json
import pickle
import random
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools"))
import correct_corpus_k1_k2 as K  # noqa: E402

try:
    import mosaic_rust  # noqa: F401
    HAVE_ENGINE = True
except ImportError:  # pragma: no cover
    HAVE_ENGINE = False


def _choose(pidx, r, c):
    return {"pending_index": pidx, "slot_col": c, "slot_row": r, "type": K.CHOOSE}


def _state(pending_ids, mask, prefix=5, round_=2, stack_count=10, cur=0):
    return {
        "round": round_, "phase": "drafting", "current_player": cur,
        "players": [{"name": "a"}, {"name": "b"}],
        "pending_stack_draw": [{"id": i, "bonus": 0} for i in pending_ids],
        "dome_pool_mask": list(mask),
        "dome_stack_count": stack_count,
        "dome_pool_view": {"unknown_prefix": prefix, "blocks": []},
        "log": ["[R2] x"],
        "valid_moves": [{"id": 405, "type": K.PEEK}, {"id": 356, "type": "dome_stack_choose", "chosen_id": 7}],
    }


def _record(gid="g1"):
    mask = [0] * 18
    mask[3] = 1
    return {
        "game_id": gid, "player": 0, "value": 0.3, "scores": [40, 50], "winner": 1,
        "root_q": 0.4, "root_child_q": [0.1, 0.2, 0.3],
        "state": _state([7], mask),
        "policy": [
            {"action": _choose(0, 0, 1), "prob": 0.2},
            {"action": {"type": K.PEEK}, "prob": 0.5},
            {"action": _choose(0, 1, 1), "prob": 0.3},
        ],
        "valid_actions": [{"type": K.PEEK}, _choose(0, 0, 1), _choose(0, 1, 1)],
    }


class SplitSynthetic(unittest.TestCase):
    def test_split_a_b(self):
        rec = _record()
        out, c = K.correct_records([rec])
        self.assertEqual(len(out), 2)
        a, b = out
        self.assertEqual(c["split_a"], 1)
        self.assertEqual(c["split_b"], 1)
        # A: peek gegen stop, normiert, Policy-Gewicht 0 per Feld
        self.assertTrue(a["policy_from_revealed_fronts"])
        probs = {pe["action"]["type"]: pe["prob"] for pe in a["policy"]}
        self.assertAlmostEqual(probs[K.PEEK], 0.5)
        self.assertAlmostEqual(probs[K.STOP], 0.5)
        self.assertAlmostEqual(sum(probs.values()), 1.0)
        self.assertEqual([x["type"] for x in a["valid_actions"]], [K.PEEK, K.STOP])
        self.assertNotIn("root_child_q", a)
        self.assertNotIn("root_q", a)  # Suchwert mit Kenntnis der Vorderseiten
        self.assertEqual(b["root_q"], rec["root_q"])
        self.assertEqual(a["state"]["dome_pool_mask"][7], 1)  # gezogene Platte verdeckt
        self.assertEqual(a["state"]["pending_stack_draw_known"], [False])
        self.assertTrue(a["state"]["stack_faces_hidden"])
        self.assertNotIn("stack_draw_stopped", a["state"])
        self.assertIn(K.STOP, [m["type"] for m in a["state"]["valid_moves"]])
        # B: nur Wahlzuege, renormiert, Flag gesetzt, Maske unveraendert
        self.assertNotIn("policy_from_revealed_fronts", b)
        self.assertEqual([pe["prob"] for pe in b["policy"]], [0.2 / 0.5, 0.3 / 0.5])
        self.assertEqual(b["root_child_q"], [0.1, 0.3])
        self.assertTrue(all(x["type"] == K.CHOOSE for x in b["valid_actions"]))
        self.assertTrue(b["state"]["stack_draw_stopped"])
        self.assertEqual(b["state"]["dome_pool_mask"][7], 0)
        self.assertNotIn(K.PEEK, [m["type"] for m in b["state"]["valid_moves"]])
        self.assertTrue(b["state"]["log"][-1].startswith("[R2] a: hoert auf zu ziehen (1 "))
        # Wertfelder unveraendert in beiden
        for x in (a, b):
            for k in ("value", "scores", "winner", "player", "game_id"):
                self.assertEqual(x[k], rec[k])
        # Original nicht veraendert
        self.assertEqual(rec["state"]["dome_pool_mask"][7], 0)

    def test_counterfactual_b_dropped(self):
        rec = _record()
        nxt = _record()
        nxt["state"] = _state([7, 11], rec["state"]["dome_pool_mask"])  # Partie zog weiter
        out, c = K.correct_records([rec, nxt])
        self.assertEqual(c["b_dropped_counterfactual"], 1)
        self.assertEqual(c["choose_stage_peek_played"], 1)
        # rec -> nur A; nxt (letzter Record) -> A und B
        self.assertEqual([("policy_from_revealed_fronts" in x) for x in out], [True, True, False])
        self.assertEqual(c["split_a"], 2)
        self.assertEqual(c["split_b"], 1)
        # anderer game_id dazwischen zaehlt nicht als Fortsetzung
        other = _record("g2")
        other["state"] = _state([7, 11], rec["state"]["dome_pool_mask"])
        out2, c2 = K.correct_records([_record(), other])
        self.assertEqual(c2["b_dropped_counterfactual"], 0)

    def test_without_peek_only_stop(self):
        rec = _record()
        rec["policy"] = [pe for pe in rec["policy"] if pe["action"]["type"] != K.PEEK]
        rec["valid_actions"] = [x for x in rec["valid_actions"] if x["type"] != K.PEEK]
        rec["root_child_q"] = [0.1, 0.3]
        a, b = K.correct_records([rec])[0]
        self.assertEqual(a["policy"], [{"action": {"type": K.STOP}, "prob": 1.0}])
        self.assertEqual(a["valid_actions"], [{"type": K.STOP}])
        self.assertAlmostEqual(sum(pe["prob"] for pe in b["policy"]), 1.0)

    def test_start_dropped_and_unchanged_identical(self):
        start = {"game_id": "g1", "state": {"pending_stack_draw": []},
                 "policy": [{"action": {"type": "choose_dome_slot", "is_start": True}, "prob": 1.0}]}
        plain = {"game_id": "g1", "state": {"pending_stack_draw": [], "x": 1},
                 "policy": [{"action": {"type": "stone"}, "prob": 1.0}], "valid_actions": []}
        rot = _record()
        rot["policy"] = [{"action": {"type": "choose_dome_rotation", "rotation": 0}, "prob": 1.0}]
        before = pickle.dumps(plain), pickle.dumps(rot)
        out, c = K.correct_records([start, plain, rot])
        self.assertEqual(c["start_dropped"], 1)
        self.assertEqual(c["mid_stack_rotation_stage"], 1)
        self.assertEqual(len(out), 2)
        self.assertEqual((pickle.dumps(out[0]), pickle.dumps(out[1])), before)

    def test_known_reconstruction_from_own_block(self):
        # Eroeffnung: Praefix 1, dann eigener Block [9, 4], fremder Block len 2
        pre = _state([], [0] * 18, prefix=1, stack_count=5)
        pre["dome_pool_view"] = {"unknown_prefix": 1, "blocks": [
            {"own": True, "len": 2, "designs_ordered": [9, 4]},
            {"own": False, "len": 2, "designs_ordered": None}]}
        mid = _state([2, 9, 4], [0] * 18, prefix=0, stack_count=2)
        known, status = K.reconstruct_known(pre, mid)
        self.assertEqual(status, "reconstructed")
        self.assertEqual(known, [False, True, True])
        a = K.build_state_before_stop(mid, known)
        self.assertEqual(a["dome_pool_mask"][2], 1)
        self.assertEqual(a["dome_pool_mask"][9], 0)  # bekannt -> nicht verdeckt (K3)
        # falsche Bestandszahl -> konservativ
        mid2 = dict(mid, dome_stack_count=3)
        self.assertEqual(K.reconstruct_known(pre, mid2), ([False] * 3, "fallback"))

    def test_output_name(self):
        self.assertEqual(
            K.output_name("selfplay_v35-b16-policy-s400_20261122_0248_g10.pkl"),
            "selfplay_v35-b16-policy-s400-k12_20261122_0248_g10.pkl")
        with self.assertRaises(ValueError):
            K.output_name("selfplay_v35-b16-policy-s400-k12_20261122_0248_g10.pkl")


def _diff(a, b, path=""):
    out = []
    if isinstance(a, dict) and isinstance(b, dict):
        for k in set(a) | set(b):
            if path == "" and k == "log":
                continue
            if k not in a or k not in b:
                out.append(f"{path}/{k} fehlt auf einer Seite")
            else:
                out += _diff(a[k], b[k], f"{path}/{k}")
    elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)):
            out += _diff(x, y, f"{path}[{i}]")
    elif a != b:
        out.append(f"{path}: {a!r} != {b!r}")
    return out


@unittest.skipUnless(HAVE_ENGINE, "mosaic_rust fehlt")
class EngineOracle(unittest.TestCase):
    def test_states_match_engine_with_gate(self):
        import mosaic_rust
        n_ok = 0
        n_known = 0
        for seed in range(6):
            rnd = random.Random(seed)
            fp = seed % 2
            off_g, on_g = (mosaic_rust.PyGame(("a", "b"), fp, seed) for _ in range(2))
            for g in (off_g, on_g):
                g.ai_start_tile_json(1 - fp, 5)
                g.ai_start_tile_json(fp, 5)
            steps = 0
            while not off_g.is_over() and steps < 3000:
                st = json.loads(off_g.state_json())
                peek_ok = any(m["type"] == K.PEEK for m in st["valid_moves"])
                if st["phase"] == "drafting" and not st["pending_stack_draw"] and peek_ok and rnd.random() < 0.6:
                    cp = st["current_player"]
                    try:
                        off_g.apply_dome_stack_peek()
                    except ValueError:  # offene Rotationsstufe
                        off_g.ai_step_json(5, False)
                        on_g.ai_step_json(5, False)
                        steps += 1
                        continue
                    on_g.set_stack_stop_node(cp, True)
                    on_g.apply_dome_stack_peek()
                    for _ in range(rnd.choice([0, 0, 1, 2, 3, 5])):
                        s = json.loads(off_g.state_json())
                        if not any(m["type"] == K.PEEK for m in s["valid_moves"]):
                            break
                        off_g.apply_dome_stack_peek()
                        on_g.apply_dome_stack_peek()
                    off = json.loads(off_g.state_json())
                    on_a = json.loads(on_g.state_json())
                    on_g.apply_dome_stack_stop()
                    on_b = json.loads(on_g.state_json())
                    known, _ = K.reconstruct_known(st, off)
                    n_known += sum(known)
                    a = K.build_state_before_stop(off, known)
                    b = K.build_state_after_stop(off)
                    self.assertEqual(_diff(a, on_a), [], f"A, Seed {seed}")
                    self.assertEqual(_diff(b, on_b), [], f"B, Seed {seed}")
                    self.assertEqual(b["log"][-1], on_b["log"][-1])
                    # Maske: in A alle unbekannten gezogenen 1, in B alle gezogenen 0
                    for t, kn in zip(off["pending_stack_draw"], known):
                        self.assertEqual(a["dome_pool_mask"][t["id"]], 0 if kn else 1)
                        self.assertEqual(b["dome_pool_mask"][t["id"]], 0)
                    n_ok += 1
                    ch = [m for m in on_b["valid_moves"] if m["type"] == "dome_stack_choose" and m["rotation"] == 0]
                    m = rnd.choice(ch)
                    for g in (off_g, on_g):
                        g.apply_dome_stack_choose(m["chosen_id"], m["slot_row"], m["slot_col"], 0)
                    on_g.set_stack_stop_node(cp, False)
                    continue
                r = json.loads(off_g.ai_step_json(5, False))
                on_g.ai_step_json(5, False)
                if not r.get("applied"):
                    break
                steps += 1
        self.assertGreater(n_ok, 30)
        self.assertGreater(n_known, 0, "kein Fall mit bekannter Platte (K3) erreicht")


if __name__ == "__main__":
    unittest.main()
