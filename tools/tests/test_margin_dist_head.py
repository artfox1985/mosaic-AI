# -*- coding: utf-8 -*-
"""Ast M, Stufen M0/M1: Margin-Verteilungs-Kopf (evaluations/PREREG_entity_search_generations.md
par.4j).

Was hier festgenagelt wird:
  1. Zielgroessen je Record (`corpus_dataset.effective_margin_of_step`,
     `margin_now_of_step`): M* aus den GEKLEMMTEN `scores`, Gleichstand nach `winner`
     auf +-1, Vorzeichen von M* == Sieger ohne Ausnahme, NaN bei unbekanntem Ausgang;
     m_now aus den angezeigten Punktestaenden des Record-Zustands.
  2. Der Cache-Knopf MOSAIC_CACHE_MARGIN_DIST steht in BEIDEN Schluesseln, aus der
     Umgebung gelesen; ohne ihn bleibt das Schluesselmaterial ohne Marker (alle
     vorhandenen Bloecke und Monolithen behalten ihren Schluessel).
  3. Der Verlust (engine/py/margin_dist.py): Zielbereich, offene Raender, Maske,
     Gewichtung mit Nenner = maskierte Gewichtssumme.
  4. Der Kopf (`Mosaic2DNet`/`MosaicEntityNet`, value_head_variant="margin"): m_now aus
     dem Flachvektor, V_P/V_EU gegen Handrechnung, `value` = 2 V - 1, Rueckerkennung aus
     dem state_dict.
  5. Die Stelle des Punktestands im Flachvektor (`config.FLAT_EGO_SCORE_INDEX`,
     `FLAT_OPP_SCORE_INDEX`) gegen `state.players[].score` an echten Records (nur mit
     Wheel und Korpusdatei, sonst uebersprungen).
"""
from __future__ import annotations

import math
import os
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))

import torch  # noqa: E402

ENV = "MOSAIC_CACHE_MARGIN_DIST"


class _Env:
    def __init__(self, name, value):
        self.name, self.value, self.before = name, value, None

    def __enter__(self):
        self.before = os.environ.get(self.name)
        if self.value is None:
            os.environ.pop(self.name, None)
        else:
            os.environ[self.name] = self.value
        return self

    def __exit__(self, *_):
        if self.before is None:
            os.environ.pop(self.name, None)
        else:
            os.environ[self.name] = self.before


def _step(player, scores, winner, state_scores=(0, 0), unclamped=None, completed=None):
    s = {"player": player, "scores": list(scores), "winner": winner,
         "state": {"players": [{"score": state_scores[0]}, {"score": state_scores[1]}]}}
    if unclamped is not None:
        s["scores_unclamped"] = list(unclamped)
    if completed is not None:
        s["completed"] = completed
    return s


class Targets(unittest.TestCase):
    def test_effective_margin_sign_and_ties(self):
        from corpus_dataset import effective_margin_of_step
        self.assertEqual(effective_margin_of_step(_step(0, (70, 61), 0)), 9.0)
        self.assertEqual(effective_margin_of_step(_step(1, (70, 61), 0)), -9.0)
        # Gleichstand: der Startspielerstein entscheidet, `winner` sagt welcher Sitz.
        self.assertEqual(effective_margin_of_step(_step(0, (50, 50), 0)), 1.0)
        self.assertEqual(effective_margin_of_step(_step(1, (50, 50), 0)), -1.0)
        self.assertEqual(effective_margin_of_step(_step(1, (50, 50), 1)), 1.0)

    def test_clamped_scores_not_unclamped(self):
        """Geklemmt 0:0 bei ungeklemmt -3:-1: Gleichstand im geklemmten Stand; der
        ungeklemmte Stand haette den falschen Sieger (determine_winner klemmt)."""
        from corpus_dataset import effective_margin_of_step, final_margin_of_step
        st = _step(0, (0, 0), 0, unclamped=(-3, -1))
        self.assertEqual(final_margin_of_step(st), -2.0)
        self.assertEqual(effective_margin_of_step(st), 1.0)

    def test_sign_equals_winner_always(self):
        from corpus_dataset import effective_margin_of_step
        import random
        rng = random.Random(4711)
        for _ in range(2000):
            a, b = rng.randint(0, 120), rng.randint(0, 120)
            w = 0 if a > b else 1 if b > a else rng.randint(0, 1)
            for p in (0, 1):
                m = effective_margin_of_step(_step(p, (a, b), w))
                self.assertNotEqual(m, 0.0)
                self.assertEqual(m > 0, w == p)

    def test_unknown_outcome_is_nan(self):
        from corpus_dataset import effective_margin_of_step
        self.assertTrue(math.isnan(effective_margin_of_step({"player": 0, "state": {}})))
        self.assertTrue(math.isnan(effective_margin_of_step(_step(0, (10, 5), 0, completed=False))))
        self.assertEqual(effective_margin_of_step(_step(0, (10, 5), 0, completed=True)), 5.0)

    def test_margin_now_from_state(self):
        from corpus_dataset import margin_now_of_step
        self.assertEqual(margin_now_of_step(_step(0, (1, 1), 0, state_scores=(23, 30))), -7.0)
        self.assertEqual(margin_now_of_step(_step(1, (1, 1), 0, state_scores=(23, 30))), 7.0)


class CacheKeys(unittest.TestCase):
    FILES = ["selfplay_m_a.pkl", "selfplay_m_b.pkl"]
    WINDOW_KW = dict(value_target_variant="nortv", encoder="2d", conjunction_head=False)
    BLOCK_KW = dict(value_target_variant="nortv", encoder="2d", conjunction_head=False,
                    bootstrap_native=True)

    def _keys(self):
        import corpus_dataset
        from file_cache_key import per_file_cache_key
        wk = corpus_dataset.window_cache_key("data", self.FILES, **self.WINDOW_KW)
        return wk.key, wk.material, per_file_cache_key(self.FILES[0], **self.BLOCK_KW)

    def test_without_knob_no_marker(self):
        with _Env(ENV, None):
            _, material, _ = self._keys()
        self.assertNotIn("margindist", material)

    def test_knob_changes_both_keys_from_the_environment(self):
        with _Env(ENV, None):
            w0, _, b0 = self._keys()
        with _Env(ENV, "1"):
            w1, material, b1 = self._keys()
        with _Env(ENV, "0"):
            w2, _, b2 = self._keys()
        self.assertIn("+margindist_v1", material)
        self.assertNotEqual(w0, w1)
        self.assertNotEqual(b0, b1)
        self.assertEqual((w0, b0), (w2, b2), "nur exakt '1' schaltet ein")

    def test_block_key_source_has_the_marker(self):
        text = (REPO / "engine" / "py" / "file_cache_key.py").read_text(encoding="utf-8")
        self.assertIn('material += "|margindist_v1"', text)

    def test_dataset_appends_fields_only_when_active(self):
        text = (REPO / "engine" / "py" / "corpus_dataset.py").read_text(encoding="utf-8")
        self.assertIn("margin_eff_final_l = [] if _margin_dist_active else None", text)
        self.assertIn("if getattr(self, 'margin_eff_final', None) is not None:\n            base = base + "
                      "(self.margin_eff_final[idx], self.margin_now[idx])", text)


class Loss(unittest.TestCase):
    def test_target_bins_open_edges_and_mask(self):
        from margin_dist import margin_target_bins
        m_star = torch.tensor([9.0, -3.0, 80.0, float("nan"), 1.0])
        m_now = torch.tensor([4.0, 2.0, 0.0, 0.0, 70.0])
        out = torch.tensor([1.0, 0.0, 1.0, -1.0, 1.0])
        idx, valid = margin_target_bins(m_star, m_now, out, -50, 50, residual=True)
        # Rest 5, -5, 80 -> Rand 50, NaN maskiert (Index 50 beliebig), 1-70 = -69 -> Rand -50.
        self.assertEqual(idx.tolist(), [55, 45, 100, 50, 0])
        self.assertEqual(valid.tolist(), [1.0, 1.0, 1.0, 0.0, 1.0])
        idx_e, _ = margin_target_bins(m_star, m_now, out, -50, 50, residual=False)
        self.assertEqual(idx_e.tolist(), [59, 47, 100, 50, 51])

    def test_loss_matches_hand_computation(self):
        from margin_dist import margin_dist_loss
        torch.manual_seed(0)
        logits = torch.randn(3, 5)
        m_star = torch.tensor([1.0, -2.0, float("nan")])
        m_now = torch.tensor([0.0, 0.0, 0.0])
        out = torch.tensor([1.0, 0.0, -1.0])
        rw = torch.tensor([2.0, 1.0, 5.0])
        loss, wsum = margin_dist_loss(logits, m_star, m_now, out, -2, 2, True, rw)
        lsm = torch.log_softmax(logits, dim=-1)
        expect = (2.0 * -lsm[0, 3] + 1.0 * -lsm[1, 0]) / 3.0
        self.assertAlmostEqual(float(loss), float(expect), places=6)
        self.assertEqual(wsum, 3.0)


class DecomposedLoss(unittest.TestCase):
    """M1b (PREREG_entity_value_target.md par.4j, "Suchwert-Beimischung"): zerlegte
    Kreuzentropie, Seite gegen root_q gemischt, Form am echten Ende."""

    K_MIN, K_MAX = -5, 5

    def _rows(self, n=64, seed=0):
        g = torch.Generator().manual_seed(seed)
        logits = torch.randn(n, self.K_MAX - self.K_MIN + 1, generator=g) * 2.0
        m_star = torch.randint(-12, 13, (n,), generator=g).float()
        m_star = torch.where(m_star == 0, torch.ones_like(m_star), m_star)
        m_now = torch.randint(-8, 9, (n,), generator=g).float()
        m_now[0] = 30.0   # nur Siegseite im Raster (Rest-Kopf)
        m_now[1] = -30.0  # nur Verlustseite im Raster
        m_star[2] = float("nan")
        out = (m_star > 0).float()
        out[2] = -1.0
        rw = torch.rand(n, generator=g) + 0.5
        return logits, m_star, m_now, out, rw

    def test_lambda_one_equals_cross_entropy(self):
        from margin_dist import margin_dist_loss, margin_target_bins, margin_dist_decomposed_ce
        logits, m_star, m_now, out, rw = self._rows()
        n = logits.shape[0]
        g = torch.Generator().manual_seed(7)
        p_root = torch.rand(n, generator=g)
        mix = torch.stack([torch.ones(n), p_root], dim=1)
        for residual in (True, False):
            ref, w_ref = margin_dist_loss(logits, m_star, m_now, out, self.K_MIN, self.K_MAX,
                                          residual, rw)
            dec, w_dec = margin_dist_loss(logits, m_star, m_now, out, self.K_MIN, self.K_MAX,
                                          residual, rw, side_mix=mix)
            self.assertLess(abs(float(ref) - float(dec)), 1e-5)
            self.assertEqual(w_ref, w_dec)
            # Auch je Zeile, nicht nur im Mittel.
            idx, _ = margin_target_bins(m_star, m_now, out, self.K_MIN, self.K_MAX, residual)
            per_row = margin_dist_decomposed_ce(logits, idx, m_now, self.K_MIN, self.K_MAX,
                                                residual, mix)
            ce = torch.nn.functional.cross_entropy(logits, idx, reduction="none")
            self.assertLess(float((per_row - ce).abs().max()), 1e-5)

    def test_gradient_pulls_side_probability_towards_root_q(self):
        """root_q = 0,2, y = 1, lambda = 0: V_P = P(x > 0) wandert nach 0,2, waehrend der
        Zielbereich auf der Siegseite liegt."""
        from margin_dist import margin_dist_loss, margin_side_positive
        torch.manual_seed(3)
        logits = torch.zeros(1, self.K_MAX - self.K_MIN + 1, requires_grad=True)
        m_star, m_now, out = torch.tensor([3.0]), torch.tensor([0.0]), torch.tensor([1.0])
        mix = torch.tensor([[0.0, 0.2]])
        pos = margin_side_positive(m_now, self.K_MIN, self.K_MAX, True, 1, "cpu")

        def v_p():
            return float((torch.softmax(logits.detach(), -1) * pos.float()).sum())

        v0 = v_p()
        loss, _ = margin_dist_loss(logits, m_star, m_now, out, self.K_MIN, self.K_MAX, True,
                                   side_mix=mix)
        loss.backward()
        with torch.no_grad():
            logits -= 0.1 * logits.grad
        self.assertAlmostEqual(v0, 5.0 / 11.0, places=6)  # k = 1..5 auf der Siegseite
        self.assertLess(v_p(), v0, "erster Schritt muss V_P von 5/11 Richtung 0,2 senken")
        opt = torch.optim.SGD([logits], lr=0.5)
        for _ in range(3000):
            opt.zero_grad()
            loss, _ = margin_dist_loss(logits, m_star, m_now, out, self.K_MIN, self.K_MAX, True,
                                       side_mix=mix)
            loss.backward()
            opt.step()
        self.assertLess(abs(v_p() - 0.2), 5e-3)  # SGD-Konvergenz, nicht exakt
        # Die Form innerhalb der Siegseite bleibt am echten Ende: Zielbereich k = 3.
        p = torch.softmax(logits.detach(), -1)[0]
        self.assertGreater(float(p[3 - self.K_MIN] / p[pos[0]].sum()), 0.95)

    def test_rows_without_root_q_use_lambda_one(self):
        """Datensatz: Zeilen mit root_q_mask 0 bekommen lambda = 1, egal was root_q traegt;
        Verlust dieser Zeilen = Kreuzentropie."""
        from corpus_dataset import MosaicDataset
        from margin_dist import margin_dist_loss
        ds = MosaicDataset.__new__(MosaicDataset)
        ds.margin_eff_final = torch.tensor([4.0, -2.0, 7.0, -1.0])
        ds.margin_now = torch.zeros(4)
        ds.rounds = torch.tensor([1, 2, 4, 5])
        ds.root_q = torch.tensor([-0.6, 0.9, 0.2, -1.0])     # Cache-Skala [-1,1]
        ds.root_q_mask = torch.tensor([1.0, 0.0, 1.0, 0.0])
        frac = ds.prepare_margin_side_mix([0.9, 0.8, 0.6, 0.4, 0.3])
        self.assertEqual(frac, 0.5)
        mix = ds.margin_side_mix
        for got, want in zip(mix[:, 0].tolist(), [0.9, 1.0, 0.4, 1.0]):
            self.assertAlmostEqual(got, want, places=6)
        self.assertAlmostEqual(float(mix[0, 1]), 0.2, places=6)
        self.assertAlmostEqual(float(mix[2, 1]), 0.6, places=6)
        torch.manual_seed(5)
        logits = torch.randn(4, 11)
        out = (ds.margin_eff_final > 0).float()
        sel = torch.tensor([False, True, False, True])
        ref, _ = margin_dist_loss(logits[sel], ds.margin_eff_final[sel], ds.margin_now[sel],
                                  out[sel], -5, 5, True)
        dec, _ = margin_dist_loss(logits[sel], ds.margin_eff_final[sel], ds.margin_now[sel],
                                  out[sel], -5, 5, True, side_mix=mix[sel])
        self.assertLess(abs(float(ref) - float(dec)), 1e-5)
        # Zeilen MIT root_q weichen ab (lambda < 1, p_root != y).
        ref, _ = margin_dist_loss(logits[~sel], ds.margin_eff_final[~sel], ds.margin_now[~sel],
                                  out[~sel], -5, 5, True)
        dec, _ = margin_dist_loss(logits[~sel], ds.margin_eff_final[~sel], ds.margin_now[~sel],
                                  out[~sel], -5, 5, True, side_mix=mix[~sel])
        self.assertGreater(abs(float(ref) - float(dec)), 1e-3)

    def test_one_sided_grid_is_finite_with_gradient(self):
        from margin_dist import margin_dist_loss
        logits = torch.randn(2, 11, requires_grad=True)
        m_star, m_now = torch.tensor([40.0, -40.0]), torch.tensor([30.0, -30.0])
        out = torch.tensor([1.0, 0.0])
        mix = torch.tensor([[0.0, 0.1], [0.0, 0.9]])
        loss, _ = margin_dist_loss(logits, m_star, m_now, out, -5, 5, True, side_mix=mix)
        loss.backward()
        self.assertTrue(torch.isfinite(loss))
        self.assertTrue(bool(torch.isfinite(logits.grad).all()))
        # Nur eine Seite im Raster: s = y, Verlust = Kreuzentropie.
        ref, _ = margin_dist_loss(logits, m_star, m_now, out, -5, 5, True)
        self.assertLess(abs(float(ref) - float(loss)), 1e-5)

    def test_dataset_appends_side_mix_only_when_prepared(self):
        text = (REPO / "engine" / "py" / "corpus_dataset.py").read_text(encoding="utf-8")
        self.assertIn("if getattr(self, 'margin_side_mix', None) is not None:\n"
                      "            base = base + (self.margin_side_mix[idx],)", text)
        self.assertIn("self.margin_side_mix = None", text)


class ValueSubsample(unittest.TestCase):
    """M1c (PREREG_entity_value_target.md par.4j, "Wertverlust auf einer Stichprobe der
    Zustaende je Partie"): Partie-Rekonstruktion und Stichprobenmaske."""

    @staticmethod
    def _games(sizes, seed=0):
        """Zeilen wie im Cache: je Partie Runden 1..5 aufsteigend, |M*| konstant, Vorzeichen
        wechselt mit dem Spieler. Aufeinanderfolgende Partien haben verschiedenes |M*|."""
        import random
        rng = random.Random(seed)
        rounds, m, truth = [], [], []
        last = None
        for g, n in enumerate(sizes):
            mag = last
            while mag == last:
                mag = float(rng.randint(1, 40))
            last = mag
            rs = sorted(rng.randint(1, 5) for _ in range(n))
            rs[0], rs[-1] = 1, 5
            rs.sort()
            for i, r in enumerate(rs):
                rounds.append(r)
                m.append(mag if i % 2 == 0 else -mag)
                truth.append(g)
        return torch.tensor(rounds), torch.tensor(m), torch.tensor(truth)

    def test_reconstruct_game_index(self):
        from margin_dist import reconstruct_game_index
        rounds, m, truth = self._games([30, 45, 2, 60, 31])
        self.assertTrue(torch.equal(reconstruct_game_index(rounds, m), truth))
        # Runde faellt bei gleichem |M*|: trotzdem neue Partie.
        r = torch.tensor([1, 3, 5, 1, 2, 5])
        mm = torch.tensor([4.0, -4.0, 4.0, 4.0, -4.0, 4.0])
        self.assertEqual(reconstruct_game_index(r, mm).tolist(), [0, 0, 0, 1, 1, 1])
        # NaN (unbekannter Ausgang) bleibt eine Partie; NaN gegen endlich trennt.
        r = torch.tensor([1, 2, 3, 3, 4])
        mm = torch.tensor([float("nan"), float("nan"), float("nan"), 7.0, -7.0])
        self.assertEqual(reconstruct_game_index(r, mm).tolist(), [0, 0, 0, 1, 1])
        # Bekannte Grenze der Heuristik: gleiches |M*|, Runde faellt nicht -> verschmolzen.
        r = torch.tensor([1, 2, 5, 5])
        mm = torch.tensor([3.0, -3.0, 3.0, -3.0])
        self.assertEqual(reconstruct_game_index(r, mm).tolist(), [0, 0, 0, 0])

    def test_q_one_is_all_ones_and_loss_unchanged(self):
        from margin_dist import value_subsample_mask, margin_dist_loss
        _, _, g = self._games([20, 33, 7])
        mask = value_subsample_mask(g, 1.0, epoch=3, seed=9)
        self.assertTrue(torch.equal(mask, torch.ones(len(g))))
        torch.manual_seed(2)
        logits = torch.randn(6, 11)
        m_star = torch.tensor([3.0, -2.0, 5.0, -1.0, 2.0, 4.0])
        m_now = torch.zeros(6)
        out = (m_star > 0).float()
        rw = torch.rand(6) + 0.5
        a, wa = margin_dist_loss(logits, m_star, m_now, out, -5, 5, True, rw)
        b, wb = margin_dist_loss(logits, m_star, m_now, out, -5, 5, True, rw * torch.ones(6))
        self.assertTrue(torch.equal(a, b))
        self.assertEqual(wa, wb)

    def test_q_one_does_not_touch_the_batch(self):
        """Bei q = 1 ruft train.py die Maske gar nicht auf; ohne Aufruf haengt der
        Datensatz kein Feld an (Tupel-Form und Verlust bitgleich zu M1)."""
        train = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertIn('if value_head == "margin" and float(margin_value_subsample_q) < 1.0:\n'
                      '            _sub_frac = dataset.set_value_subsample_epoch(', train)
        ds_text = (REPO / "engine" / "py" / "corpus_dataset.py").read_text(encoding="utf-8")
        self.assertIn("self.value_subsample_w = None", ds_text)
        self.assertIn("if getattr(self, 'value_subsample_w', None) is not None:\n"
                      "            base = base + (self.value_subsample_w[idx],)", ds_text)

    def test_fraction_close_to_q_and_counts_per_game(self):
        import math as _m
        from margin_dist import value_subsample_mask
        sizes = [((i * 37) % 90) + 10 for i in range(400)]
        _, _, g = self._games(sizes, seed=1)
        for q in (0.25, 1.0 / 16.0):
            mask = value_subsample_mask(g, q, epoch=0, seed=1)
            self.assertTrue(set(mask.unique().tolist()) <= {0.0, 1.0}, "keine Hochskalierung")
            frac = float(mask.mean())
            self.assertLess(abs(frac - q), 0.01 * max(1.0, q * 16), f"q={q}: Anteil {frac}")
            # Je Partie floor(q n) oder ceil(q n) Zeilen.
            for gi, n in enumerate(sizes):
                k = int(mask[g == gi].sum())
                self.assertIn(k, (_m.floor(q * n), _m.ceil(q * n)), f"Partie {gi}, n={n}")

    def test_epoch_and_seed_change_the_selection_deterministically(self):
        from margin_dist import value_subsample_mask
        _, _, g = self._games([50] * 40, seed=2)
        a = value_subsample_mask(g, 0.25, epoch=0, seed=1)
        self.assertTrue(torch.equal(a, value_subsample_mask(g, 0.25, epoch=0, seed=1)))
        b = value_subsample_mask(g, 0.25, epoch=1, seed=1)
        c = value_subsample_mask(g, 0.25, epoch=0, seed=2)
        self.assertFalse(torch.equal(a, b))
        self.assertFalse(torch.equal(a, c))
        # Ueberlappung zweier Epochen etwa q^2 der Zeilen, nicht q (neu gezogen).
        overlap = float((a * b).mean())
        self.assertLess(overlap, 0.12)

    def test_dataset_sets_mask_per_epoch(self):
        from corpus_dataset import MosaicDataset
        rounds, m, truth = self._games([40, 25, 60], seed=3)
        ds = MosaicDataset.__new__(MosaicDataset)
        ds.rounds, ds.margin_eff_final = rounds, m
        ds.game_index = None
        frac0 = ds.set_value_subsample_epoch(0.25, 0, 1)
        self.assertTrue(torch.equal(ds.game_index, truth))
        w0 = ds.value_subsample_w.clone()
        ds.set_value_subsample_epoch(0.25, 1, 1)
        self.assertFalse(torch.equal(w0, ds.value_subsample_w))
        self.assertAlmostEqual(frac0, float(w0.mean()), places=6)

    def test_policy_loss_does_not_see_the_mask(self):
        """Die Maske wirkt nur im Margin-Zweig: `s_value_sub` kommt in train.py nur beim
        Abtrennen und beim Margin-Gewicht `_rw_m` vor, nie im Policy-Gewicht `w` oder in
        `rw` (Punkte, Gegnerpunkte)."""
        train = (REPO / "train.py").read_text(encoding="utf-8")
        lines = [ln.strip() for ln in train.splitlines() if "s_value_sub" in ln]
        allowed = {
            "s_value_sub = None",
            "s_value_sub = _batch[-1].to(device).float().view(-1)",
            "if s_value_sub is not None:",
            "_rw_m = s_value_sub if rw is None else rw * s_value_sub",
        }
        self.assertEqual(set(lines), allowed)
        self.assertNotIn("rw = rw * s_value_sub", train)


def _margin_net(target="rest", leaf="p", k_min=-3, k_max=3):
    from neural_net import MosaicEntityNet
    from config import INPUT_SIZE
    return MosaicEntityNet(input_size=INPUT_SIZE, d_model=16, entity_layers=1, entity_heads=2,
                           opp_points_head=True, value_head_variant="margin",
                           margin_k_min=k_min, margin_k_max=k_max, margin_target=target,
                           margin_leaf_mode=leaf).eval()


class Head(unittest.TestCase):
    def test_output_names(self):
        net = _margin_net()
        names = net.output_names()
        self.assertEqual(names[:2], ["policy", "value"])
        for n in ("margin_logits", "value_p", "value_eu"):
            self.assertIn(n, names)
        self.assertNotIn("value_wdl_logits", names)

    def test_margin_now_from_flat(self):
        from config import FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, INPUT_SIZE
        net = _margin_net()
        x = torch.zeros(2, INPUT_SIZE)
        x[0, FLAT_EGO_SCORE_INDEX], x[0, FLAT_OPP_SCORE_INDEX] = 0.57, 0.61
        # fp16-Rundung wie im Cache: 1,37 ist in fp16 nicht exakt.
        x[1, FLAT_EGO_SCORE_INDEX] = torch.tensor(1.37, dtype=torch.float16).float()
        self.assertEqual(net.margin_now_from_flat(x).view(-1).tolist(), [-4.0, 137.0])

    def test_leaf_values_against_hand_computation(self):
        from config import FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, INPUT_SIZE, MARGIN_UTILITY_K
        net = _margin_net()
        logits = torch.tensor([[0.0, 1.0, 2.0, 0.5, -1.0, 0.3, 0.0]])  # k = -3..3
        x = torch.zeros(1, INPUT_SIZE)
        x[0, FLAT_EGO_SCORE_INDEX], x[0, FLAT_OPP_SCORE_INDEX] = 0.10, 0.11  # m_now = -1
        v, heads = net._margin_value(logits, x)
        p = torch.softmax(logits, dim=-1)[0].tolist()
        xs = [k - 1 for k in range(-3, 4)]
        vp = sum(pk * (1.0 if xk > 0 else 0.5 if xk == 0 else 0.0) for pk, xk in zip(p, xs))
        veu = sum(pk / (1.0 + math.exp(-MARGIN_UTILITY_K * xk)) for pk, xk in zip(p, xs))
        self.assertAlmostEqual(float(heads["value_p"]), vp, places=6)
        self.assertAlmostEqual(float(heads["value_eu"]), veu, places=6)
        self.assertAlmostEqual(float(v), 2.0 * vp - 1.0, places=6)
        # Endmargin-Kopf: x_k = k, m_now spielt keine Rolle.
        net_e = _margin_net(target="end")
        _, he = net_e._margin_value(logits, x)
        vp_e = sum(pk * (1.0 if k > 0 else 0.5 if k == 0 else 0.0) for pk, k in zip(p, range(-3, 4)))
        self.assertAlmostEqual(float(he["value_p"]), vp_e, places=6)
        # Blattwert eu: `value` = 2 V_EU - 1.
        v_eu, _ = _margin_net(leaf="eu")._margin_value(logits, x)
        self.assertAlmostEqual(float(v_eu), 2.0 * veu - 1.0, places=6)

    def test_checkpoint_round_trip(self):
        from neural_net import (build_model_from_checkpoint, value_head_variant_from_state,
                                margin_head_kwargs_from_state)
        net = _margin_net(target="end", leaf="eu", k_min=-4, k_max=6)
        state = net.state_dict()
        self.assertEqual(value_head_variant_from_state(state), "margin")
        self.assertEqual(margin_head_kwargs_from_state(state),
                         {"margin_k_min": -4, "margin_k_max": 6, "margin_target": "end",
                          "margin_leaf_mode": "eu"})
        model, _ = build_model_from_checkpoint({"model_state": state, "hidden_size": 512})
        model.eval()
        from config import INPUT_SIZE
        torch.manual_seed(1)
        planes = torch.rand(2, net.planes_channels, 6, 6)
        flat = torch.rand(2, INPUT_SIZE)
        with torch.no_grad():
            a, b = net(planes, flat), model(planes, flat)
        for ta, tb in zip(a, b):
            self.assertTrue(torch.equal(ta, tb))

    def test_wdl_state_still_detected_as_wdl(self):
        from neural_net import value_head_variant_from_state, margin_head_kwargs_from_state
        state = {"value_head.2.weight": torch.zeros(2, 64)}
        self.assertEqual(value_head_variant_from_state(state), "wdl")
        self.assertEqual(margin_head_kwargs_from_state(state), {})


class FlatScoreIndex(unittest.TestCase):
    """Stelle des angezeigten Punktestands im Flachvektor an echten Records."""

    VAL_LIST = REPO / "data" / "window_entity_g1_k12_val.txt"

    def test_index_matches_player_scores(self):
        try:
            import mosaic_rust  # noqa: F401
        except ImportError:
            self.skipTest("kein Wheel")
        if not self.VAL_LIST.exists():
            self.skipTest("keine Val-Liste")
        name = self.VAL_LIST.read_text(encoding="utf-8").split()[0]
        path = REPO / "data" / name
        if not path.exists():
            self.skipTest("Korpusdatei fehlt")
        from corpus_io import load_records_fh
        from neural_net import state_to_tensor_rust
        from config import FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, FLAT_SCORE_SCALE
        with open(path, "rb") as fh:
            records = load_records_fh(fh)
        checked = nonzero = 0
        for step in records[::7]:
            st = step["state"]
            cp = int(st["current_player"])
            x = state_to_tensor_rust(st)
            self.assertEqual(round(float(x[FLAT_EGO_SCORE_INDEX]) * FLAT_SCORE_SCALE),
                             int(st["players"][cp]["score"]))
            self.assertEqual(round(float(x[FLAT_OPP_SCORE_INDEX]) * FLAT_SCORE_SCALE),
                             int(st["players"][1 - cp]["score"]))
            checked += 1
            nonzero += int(st["players"][cp]["score"] != st["players"][1 - cp]["score"])
        self.assertGreater(checked, 20)
        self.assertGreater(nonzero, 5, "Stichprobe ohne unterschiedliche Punktestaende")


if __name__ == "__main__":
    unittest.main()
