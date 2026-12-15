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
    BLOCK_KW = dict(file_size=1234, value_target_variant="nortv", encoder="2d", conjunction_head=False,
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
        build = (REPO / "engine" / "py" / "corpus_build.py").read_text(encoding="utf-8")
        self.assertIn("margin_eff_final_l = [] if margin_dist_active else None", build)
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
        slots = (REPO / "engine" / "py" / "corpus_cache_io.py").read_text(encoding="utf-8")
        self.assertIn("ds.margin_side_mix = None", slots)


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

    def test_subsample_by_round(self):
        """q je Runde: R4/R5 mit q = 1 ganz, R1/R2 etwa 1/4, R3 etwa 1/2; deterministisch,
        je Epoche verschieden; alle q = 1 ergibt ueberall 1."""
        from margin_dist import reconstruct_game_index, value_subsample_mask_by_round
        rounds, m, _ = self._games([200] * 200, seed=3)
        gi = reconstruct_game_index(rounds, m)
        qs = [0.25, 0.25, 0.5, 1.0, 1.0]
        w = value_subsample_mask_by_round(gi, rounds, qs, epoch=0, seed=1)
        for r, q in enumerate(qs, start=1):
            frac = float(w[rounds == r].mean())
            self.assertAlmostEqual(frac, q, delta=0.02, msg=f"R{r}")
        self.assertTrue(torch.equal(w, value_subsample_mask_by_round(gi, rounds, qs, 0, 1)))
        self.assertFalse(torch.equal(w, value_subsample_mask_by_round(gi, rounds, qs, 1, 1)))
        ones = value_subsample_mask_by_round(gi, rounds, [1.0] * 5, 0, 1)
        self.assertTrue(bool((ones == 1).all()))
        with self.assertRaises(ValueError):
            value_subsample_mask_by_round(gi, rounds, [0.5] * 4, 0, 1)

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
        slots = (REPO / "engine" / "py" / "corpus_cache_io.py").read_text(encoding="utf-8")
        self.assertIn("ds.value_subsample_w = None", slots)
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
        """Die Maske wirkt nur im Margin-Zweig: `value_sub` kommt in train_losses.py nur beim
        Abtrennen und beim Margin-Gewicht `_rw_m` vor, nie im Policy-Gewicht `w` oder in
        `rw` (Punkte, Gegnerpunkte); train.py reicht sie nur durch."""
        import re
        train = (REPO / "train.py").read_text(encoding="utf-8")
        losses = (REPO / "engine" / "py" / "train_losses.py").read_text(encoding="utf-8")
        lines = [ln.strip() for ln in losses.splitlines() if re.search(r"\bvalue_sub\b", ln) and "`" not in ln]
        allowed = {
            "value_sub = None",
            "value_sub = batch[-1].to(device).float().view(-1)",
            "if value_sub is not None:",
            "_rw_m = value_sub if rw is None else rw * value_sub",
            "return batch, value_w, teacher_ref, value_sub, margin_mix, margin_eff, margin_now",
            "wdl_outcome, rw, rw2, denom, margin_eff, margin_now, margin_mix, value_sub,",
        }
        self.assertEqual(set(lines), allowed)
        self.assertNotIn("rw = rw * value_sub", losses)
        self.assertNotIn("rw = rw * s_value_sub", train)
        for ln in train.splitlines():
            if "s_value_sub" in ln:
                self.assertNotIn("rw", ln.replace("s_value_sub", ""), ln)

    # -- g2-b31: Stichprobe auf Partie-Ebene (`value_subsample_mask_by_game`) ------------
    def test_by_game_each_game_exactly_8_over_period_times_in_8_epochs(self):
        from margin_dist import value_subsample_mask_by_game
        sizes = [((i * 37) % 90) + 10 for i in range(300)]
        _, _, g = self._games(sizes, seed=4)
        for period in (2, 4, 8):
            hits = torch.zeros(len(sizes))
            for epoch in range(8):
                mask = value_subsample_mask_by_game(g, period, epoch, seed=1)
                self.assertTrue(set(mask.unique().tolist()) <= {0.0, 1.0}, "keine Hochskalierung")
                for gi in range(len(sizes)):
                    rows = mask[g == gi]
                    # alle oder keine Zeile der Partie
                    self.assertIn(float(rows.sum()), (0.0, float(len(rows))), f"Partie {gi}")
                    hits[gi] += float(rows[0])
            self.assertTrue(bool((hits == 8 // period).all()),
                            f"period {period}: Treffer je Partie {sorted(set(hits.tolist()))}")

    def test_by_game_fraction_close_to_one_over_period(self):
        from margin_dist import value_subsample_mask_by_game
        _, _, g = self._games([20] * 4000, seed=5)
        for period in (2, 4):
            for epoch in range(period):
                frac = float(value_subsample_mask_by_game(g, period, epoch, seed=2).mean())
                self.assertAlmostEqual(frac, 1.0 / period, delta=0.03, msg=f"p={period} e={epoch}")

    def test_by_game_deterministic_in_epoch_and_seed(self):
        from margin_dist import value_subsample_mask_by_game
        _, _, g = self._games([30] * 200, seed=6)
        a = value_subsample_mask_by_game(g, 4, epoch=1, seed=1)
        self.assertTrue(torch.equal(a, value_subsample_mask_by_game(g, 4, epoch=1, seed=1)))
        # Versatz haengt nicht an der Epoche: Epoche e und e + period waehlen dieselben Partien.
        self.assertTrue(torch.equal(a, value_subsample_mask_by_game(g, 4, epoch=5, seed=1)))
        self.assertFalse(torch.equal(a, value_subsample_mask_by_game(g, 4, epoch=2, seed=1)))
        self.assertFalse(torch.equal(a, value_subsample_mask_by_game(g, 4, epoch=1, seed=2)))
        # Aufeinanderfolgende Epochen sind disjunkt.
        self.assertEqual(float((a * value_subsample_mask_by_game(g, 4, 2, 1)).sum()), 0.0)

    def test_by_game_period_one_and_guards(self):
        from margin_dist import value_subsample_mask_by_game
        _, _, g = self._games([10, 20], seed=7)
        self.assertTrue(torch.equal(value_subsample_mask_by_game(g, 1, 3, 1), torch.ones(len(g))))
        self.assertEqual(len(value_subsample_mask_by_game(torch.zeros(0, dtype=torch.long), 4, 0, 1)), 0)
        for bad in (0, -2, 2.5, True):
            with self.assertRaises(ValueError):
                value_subsample_mask_by_game(g, bad, 0, 1)

    def test_dataset_sets_game_mask_per_epoch(self):
        from corpus_dataset import MosaicDataset
        rounds, m, truth = self._games([40, 25, 60, 33, 18, 50, 41, 29], seed=8)
        ds = MosaicDataset.__new__(MosaicDataset)
        ds.rounds, ds.margin_eff_final = rounds, m
        ds.game_index = None
        frac = ds.set_value_subsample_epoch_by_game(4, 0, 1)
        self.assertTrue(torch.equal(ds.game_index, truth))
        self.assertAlmostEqual(frac, float(ds.value_subsample_w.mean()), places=6)
        total = torch.zeros(len(truth))
        for epoch in range(4):
            ds.set_value_subsample_epoch_by_game(4, epoch, 1)
            total += ds.value_subsample_w
        self.assertTrue(torch.equal(total, torch.ones(len(truth))), "jede Zeile genau einmal in 4 Epochen")

    def test_row_unit_unchanged(self):
        """'row' bleibt der Bestand: dieselbe Funktion, derselbe Aufrufer, und train.py waehlt
        die Partie-Maske nur ueber `margin_value_subsample_period` (gesetzt nur bei 'game')."""
        train = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertIn('elif value_head == "margin" and float(margin_value_subsample_q) < 1.0:\n'
                      '            _sub_frac = dataset.set_value_subsample_epoch(\n'
                      '                float(margin_value_subsample_q), epoch, 0 if seed is None else int(seed))',
                      train)
        self.assertIn('elif value_head == "margin" and margin_value_subsample_period is not None:', train)
        self.assertIn('    margin_value_subsample_period = None\n', train)
        ds_text = (REPO / "engine" / "py" / "corpus_dataset.py").read_text(encoding="utf-8")
        self.assertIn("self.value_subsample_w = value_subsample_mask(self.game_index, q, epoch, seed)",
                      ds_text)
        # Funktionswerte der Zeilen-Maske wie im Bestand (Anteil, Zaehlung je Partie: oben).
        from margin_dist import value_subsample_mask
        _, _, g = self._games([50] * 40, seed=2)
        self.assertTrue(torch.equal(value_subsample_mask(g, 0.25, 0, 1),
                                    value_subsample_mask(g, 0.25, 0, 1)))

    def test_train_aborts_on_invalid_game_unit(self):
        """Abbruch VOR dem Datenaufbau: ohne Margin-Kopf, kein Stammbruch, q = 1, zusammen mit
        q je Runde, unbekannte Einheit."""
        import train
        name = "zz-unittest-game-unit-never-written"
        cases = [(dict(value_head="tanh", margin_value_subsample_q=1.0), "gilt nur"),
                 (dict(value_head="margin", margin_value_subsample_q=0.3), "Stammbruch"),
                 (dict(value_head="margin", margin_value_subsample_q=1.0), "(0, 1)"),
                 (dict(value_head="margin", margin_value_subsample_q=1.0,
                       margin_value_subsample_q_by_round="0.25,0.25,0.25,0.25,0.25"), "schliessen"),
                 ]
        for kw, needle in cases:
            env = "1" if kw["value_head"] == "margin" else None
            with _Env(ENV, env), self.assertRaises(SystemExit) as cm:
                train.train(name, input_epoch=1, margin_value_subsample_unit="game", **kw)
            self.assertIn(needle, str(cm.exception), kw)
        with _Env(ENV, "1"), self.assertRaises(SystemExit) as cm:
            train.train(name, input_epoch=1, value_head="margin", margin_value_subsample_unit="block")
        self.assertIn("unbekannt", str(cm.exception))


class LossWeighting(unittest.TestCase):
    """par.4k (PREREG_entity_value_target.md): selbstregelnde Verlustgewichte
    (engine/py/loss_weighting.py, train.py `--loss-weighting`)."""

    K_MIN, K_MAX = -5, 5
    B = 24

    # -- Hilfen: ein echter `_train_one_epoch`-Durchgang auf einem Mini-Netz ---------
    def _batch(self, seed=0, side_mix=False, subsample=False, value_w=False,
               rounds=None):
        from config import INPUT_SIZE, NUM_ACTIONS
        g = torch.Generator().manual_seed(seed)
        b = self.B
        net = _margin_net(k_min=self.K_MIN, k_max=self.K_MAX)
        planes = torch.rand(b, net.planes_channels, 6, 6, generator=g)
        states = torch.rand(b, INPUT_SIZE, generator=g) * 0.2
        tp = torch.rand(b, NUM_ACTIONS, generator=g)
        tp = tp / tp.sum(dim=1, keepdim=True)
        r = (torch.arange(b) % 5 + 1) if rounds is None else rounds
        m_star = torch.randint(-12, 13, (b,), generator=g).float()
        m_star = torch.where(m_star == 0, torch.ones_like(m_star), m_star)
        base = (planes, states, tp, torch.zeros(b, 1), torch.ones(b, NUM_ACTIONS),
                torch.full((b, 3), -1.0), torch.ones(b), torch.rand(b, 1, generator=g),
                r, torch.rand(b, 1, generator=g), torch.ones(b),
                torch.rand(b, generator=g), (m_star > 0).float(),
                torch.zeros(b, 4, dtype=torch.long), torch.zeros(b, 4), torch.zeros(b, 4))
        base = base + (m_star, torch.randint(-6, 7, (b,), generator=g).float())
        if side_mix:
            base = base + (torch.stack([torch.full((b,), 0.5), torch.rand(b, generator=g)], 1),)
        if subsample:
            base = base + ((torch.arange(b) % 4 == 0).float(),)
        if value_w:
            base = base + (torch.rand(b, generator=g) + 0.5,)
        return base

    @staticmethod
    def _dataset(side_mix=False, subsample=False, value_w=False):
        class _Ds:
            bitpacked = False
            margin_eff_final = torch.zeros(1)
        ds = _Ds()
        ds.margin_side_mix = torch.zeros(1) if side_mix else None
        ds.value_subsample_w = torch.zeros(1) if subsample else None
        ds.value_weights = torch.zeros(1) if value_w else None
        return ds

    def _setup(self, loss_weights=None):
        import train
        return train.LossSetup(
            exclude_round5=False, value_weight=0.2, points_weight=0.5, moon_loss_weight=1.0,
            mse_loss=torch.nn.MSELoss(),
            margin_dist=(self.K_MIN, self.K_MAX, True), loss_weights=loss_weights)

    def _run(self, mode, batches, ds, net_seed=11, lr=1e-3, opt_cls=torch.optim.Adam):
        """Ein Durchgang ueber `batches`; Rueckgabe (Netz, Gewichtsobjekt, Ergebnisdict)."""
        import train
        from loss_weighting import UncertaintyLossWeights
        torch.manual_seed(net_seed)
        net = _margin_net(k_min=self.K_MIN, k_max=self.K_MAX).train()
        lw = None
        if mode != "fixed":
            lw = UncertaintyLossWeights({"value": 0.2, "points": 0.5, "opp_points": 0.5},
                                        per_round=(mode == "uncertainty_heads_rounds"))
            opt = opt_cls([{"params": list(net.parameters())},
                           {"params": lw.parameters(), "weight_decay": 0.0}], lr=lr)
        else:
            opt = opt_cls(net.parameters(), lr=lr)
        out = train._train_one_epoch(net, batches, ds, opt, "cpu", "2d", len(batches), 0,
                                     self._setup(lw))
        return net, lw, out

    # -- Tests -----------------------------------------------------------------------
    def test_fixed_is_hand_weighted_sum_bit_exact(self):
        """fixed: Gesamtverlust == p + 0,2 v + 0,5 Punkte + 0,5 Gegnerpunkte, in float32
        Operation fuer Operation (bitgleich zur Bestandsformel)."""
        _, _, out = self._run("fixed", [self._batch(1, side_mix=True, subsample=True)],
                              self._dataset(side_mix=True, subsample=True))
        f = lambda x: torch.tensor(x, dtype=torch.float32)  # noqa: E731
        expect = (f(out["t_ploss"]) + 0.2 * f(out["t_vloss"]) + 0.5 * f(out["t_pointsloss"])
                  + 0.5 * f(out["t_opp_pointsloss"]))
        self.assertEqual(out["t_loss"], float(expect))

    def test_fixed_source_is_unchanged_expression(self):
        train = (REPO / "train.py").read_text(encoding="utf-8")
        # Die Summe steht in train_losses.compose_loss (Ausdruck unveraendert, nur eingerueckt).
        losses = (REPO / "engine" / "py" / "train_losses.py").read_text(encoding="utf-8")
        self.assertIn("    if _lw is None:\n"
                      "        loss = (p_loss + loss_setup.value_weight * v_loss\n"
                      "                + loss_setup.points_weight * points_loss\n"
                      "                + loss_setup.points_weight * opp_loss)", losses)
        # g2-b35: der Optimierer bekommt `_opt_params`; ausserhalb von Tuerme-Phase 2 sind das
        # unveraendert alle Parameter des Netzes.
        self.assertIn("else list(model.parameters()))", train)
        self.assertIn("        optimizer = optim.Adam(_opt_params, lr=effective_lr)", train)
        self.assertIn('loss_weighting="fixed"', train)

    def test_first_step_reproduces_hand_weights(self):
        """Start s = -ln(Handgewicht), s_r = 0: nach dem ersten Schritt stimmt das Netz mit
        fixed ueberein (bis auf float32-Rundung von exp(ln w)), fuer beide Arme. SGD statt Adam:
        Adam normiert Parameter mit Gradient ~0 (z. B. Key-Bias der Attention) auf volle
        Schrittweite und blaeht dort Rundungsrauschen auf."""
        batches = [self._batch(2, side_mix=True, subsample=True)]
        ds = self._dataset(side_mix=True, subsample=True)
        sgd = dict(lr=0.1, opt_cls=torch.optim.SGD)
        ref, _, _ = self._run("fixed", batches, ds, **sgd)
        for mode in ("uncertainty_heads", "uncertainty_heads_rounds"):
            net, _, _ = self._run(mode, batches, ds, **sgd)
            for (k, a), b in zip(ref.state_dict().items(), net.state_dict().values()):
                if a.is_floating_point():
                    self.assertTrue(torch.allclose(a, b, rtol=0, atol=1e-6), f"{mode}: {k}")

    def test_gradient_flows_into_s(self):
        from loss_weighting import UncertaintyLossWeights
        batches = [self._batch(s, side_mix=True, subsample=True) for s in range(3)]
        ds = self._dataset(side_mix=True, subsample=True)
        _, lw, out = self._run("uncertainty_heads_rounds", batches, ds)
        start = UncertaintyLossWeights({"value": 0.2, "points": 0.5, "opp_points": 0.5},
                                       per_round=True)
        self.assertTrue(torch.isfinite(torch.tensor(out["t_loss"])))
        self.assertFalse(torch.equal(lw.log_var.detach(), start.log_var.detach()))
        self.assertTrue(bool((lw.round_log_var.detach() != 0).all()), "alle Runden im Batch")
        w = lw.weights()
        self.assertEqual(set(w), {"value", "points", "opp_points", "value_by_round"})
        self.assertEqual(len(w["value_by_round"]), 5)

    def test_round_without_rows_contributes_nothing(self):
        """Batch ohne Runde 3: L_3 = 0, W_3 = 0, s_3 bekommt Gradient exakt 0 und bleibt 0."""
        from loss_weighting import UncertaintyLossWeights
        from margin_dist import margin_dist_loss_by_round, margin_dist_loss
        rounds = torch.tensor([1, 2, 4, 5] * (self.B // 4))
        b = self._batch(3, rounds=rounds)
        torch.manual_seed(4)
        logits = torch.randn(self.B, self.K_MAX - self.K_MIN + 1, requires_grad=True)
        m_star, m_now, out = b[16], b[17], b[12]
        l_r, w_r = margin_dist_loss_by_round(logits, m_star, m_now, out, self.K_MIN, self.K_MAX,
                                             True, rounds)
        self.assertEqual(float(w_r[2]), 0.0)
        self.assertEqual(float(l_r[2]), 0.0)
        lw = UncertaintyLossWeights({"value": 0.2, "points": 0.5}, per_round=True)
        term = lw.value_rounds_term(l_r, w_r)
        term.backward()
        self.assertEqual(float(lw.round_log_var.grad[2]), 0.0)
        self.assertTrue(bool((lw.round_log_var.grad[[0, 1, 3, 4]] != 0).all()))
        # s_r = 0: Rundenterm == Kopfterm auf dem Gesamtmittel.
        mean, _ = margin_dist_loss(logits, m_star, m_now, out, self.K_MIN, self.K_MAX, True)
        head = lw.head_term("value", mean)
        self.assertAlmostEqual(float(term), float(head), places=5)
        # Batch ganz ohne gewichtete Zeile: Term 0, kein NaN.
        z = lw.value_rounds_term(torch.zeros(5), torch.zeros(5))
        self.assertEqual(float(z), 0.0)

    def test_by_round_matches_mean_with_side_mix_and_subsample(self):
        """Verlust je Runde mit Beimischung (M1b) und Stichprobenmaske in rw (M1c):
        sum W_r L_r / sum W_r == margin_dist_loss mit denselben Argumenten; maskierte Zeilen
        zaehlen in W_r nicht."""
        from margin_dist import margin_dist_loss_by_round, margin_dist_loss
        b = self._batch(5, side_mix=True, subsample=True)
        torch.manual_seed(6)
        logits = torch.randn(self.B, self.K_MAX - self.K_MIN + 1)
        m_star, m_now, out, rounds, mix, sub = b[16], b[17], b[12], b[8], b[18], b[19]
        rw = (torch.rand(self.B) + 0.5) * sub
        l_r, w_r = margin_dist_loss_by_round(logits, m_star, m_now, out, self.K_MIN, self.K_MAX,
                                             True, rounds, rw, side_mix=mix)
        ref, w_ref = margin_dist_loss(logits, m_star, m_now, out, self.K_MIN, self.K_MAX, True,
                                      rw, side_mix=mix)
        self.assertAlmostEqual(float((l_r * w_r).sum() / w_r.sum()), float(ref), places=5)
        self.assertAlmostEqual(float(w_r.sum()), w_ref, places=4)
        for r in range(1, 6):
            self.assertAlmostEqual(float(w_r[r - 1]), float(rw[rounds == r].sum()), places=5)

    def test_train_step_with_side_mix_subsample_and_value_weight(self):
        """Beide Arme laufen durch `_train_one_epoch` mit allen drei angehaengten Feldern
        (Beimischung, Stichprobe, Wertgewicht par.5d)."""
        kw = dict(side_mix=True, subsample=True, value_w=True)
        batches = [self._batch(7, **kw), self._batch(8, **kw)]
        for mode in ("uncertainty_heads", "uncertainty_heads_rounds"):
            net, lw, out = self._run(mode, batches, self._dataset(**kw))
            self.assertTrue(torch.isfinite(torch.tensor(out["t_loss"])), mode)
            self.assertTrue(all(torch.isfinite(p).all() for p in net.parameters()), mode)

    def test_equilibrium_is_one_over_two_l(self):
        """Form exp(-s) L + s/2: Minimum bei exp(-s) = 1 / (2 L) (Kendall et al. 2018)."""
        from loss_weighting import UncertaintyLossWeights
        lw = UncertaintyLossWeights({"value": 1.0})
        opt = torch.optim.SGD(lw.parameters(), lr=0.5)
        for _ in range(500):
            opt.zero_grad()
            lw.head_term("value", torch.tensor(4.0)).backward()
            opt.step()
        self.assertAlmostEqual(lw.weights()["value"], 1.0 / 8.0, places=4)

    def test_init_weights_state_round_trip_and_guards(self):
        from loss_weighting import UncertaintyLossWeights
        lw = UncertaintyLossWeights({"value": 0.2, "points": 0.5}, per_round=True)
        w = lw.weights()
        self.assertAlmostEqual(w["value"], 0.2, places=6)
        self.assertAlmostEqual(w["points"], 0.5, places=6)
        self.assertEqual([round(x, 6) for x in w["value_by_round"]], [0.2] * 5)
        with torch.no_grad():
            lw.log_var += 0.3
            lw.round_log_var -= 0.1
        other = UncertaintyLossWeights({"value": 0.2, "points": 0.5}, per_round=True)
        other.load_state_dict(lw.state_dict())
        self.assertTrue(torch.equal(other.log_var, lw.log_var))
        self.assertTrue(torch.equal(other.round_log_var, lw.round_log_var))
        with self.assertRaises(ValueError):
            UncertaintyLossWeights({"value": 0.2, "points": 0.5}).load_state_dict(lw.state_dict())
        with self.assertRaises(ValueError):
            UncertaintyLossWeights({"value": 0.0})

    def test_train_validation_and_wiring(self):
        train = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertIn('if loss_weighting == "uncertainty_heads_rounds" and value_head != "margin":', train)
        self.assertIn('_resume_fingerprint["loss_weighting"] = loss_weighting', train)
        self.assertIn('_rs["loss_weights"] = loss_weights.state_dict()', train)
        self.assertIn('_epoch_entry["loss_weights"] = _lw_now', train)
        self.assertIn('checkpoint["loss_weighting"] = {', train)
        # Gegnerpunkte nur mit Kopf (sonst L = 0 und s ohne Untergrenze).
        self.assertIn('        if opp_points_head:\n            _lw_init["opp_points"] = _lw_init["points"]',
                      train)


class RoleWeightsTraining(unittest.TestCase):
    """Verlustgewichte je Rolle (g2-b32/g2-b33/g2-b35, PREREG_entity_g2_window.md "Zwei eigens
    trainierte Tuerme"): ein Verlust mit Gewicht 0 schickt keinen Gradienten, weder in seinen
    Kopf (grad None) noch in den Rumpf (Rumpf-Gradient unabhaengig von seinen Zielen), wird
    aber weiter gemessen. Echter `_train_one_epoch`-Durchgang auf dem Mini-Netz."""

    K_MIN, K_MAX = -5, 5
    B = 24
    TRUNK = ("conv.", "flat_branch.", "fusion.")
    _batch = LossWeighting._batch
    _dataset = staticmethod(LossWeighting._dataset)
    # Stellen im Basis-Tupel (train.py `_train_one_epoch`, Entpacken bei encoder "2d"):
    I_POLICY, I_POINTS, I_OPP, I_MSTAR = 2, 7, 9, 16

    def _grads(self, role, batch):
        """Ein Batch durch `_train_one_epoch` (SGD mit lr 0: Parameter bleiben, `.grad` bleibt
        der des Batches); Rueckgabe (Gradienten je Parametername, Ergebnisdict)."""
        import train
        torch.manual_seed(11)
        net = _margin_net(k_min=self.K_MIN, k_max=self.K_MAX).train()
        opt = torch.optim.SGD(net.parameters(), lr=0.0)
        setup = train.LossSetup(
            exclude_round5=False,
            value_weight=(0.2 if role is None else role.value),
            points_weight=(0.5 if role is None else role.points), moon_loss_weight=1.0,
            mse_loss=torch.nn.MSELoss(),
            margin_dist=(self.K_MIN, self.K_MAX, True), role_weights=role)
        out = train._train_one_epoch(net, [batch], self._dataset(), opt, "cpu", "2d", 1, 0, setup)
        grads = {n: (None if p.grad is None else p.grad.detach().clone())
                 for n, p in net.named_parameters()}
        return grads, out

    def _group(self, grads, prefixes):
        return {n: g for n, g in grads.items() if n.startswith(prefixes)}

    def _assert_dead(self, grads, prefix):
        group = self._group(grads, (prefix,))
        self.assertTrue(group, f"keine Parameter unter {prefix}")
        self.assertTrue(all(g is None for g in group.values()), f"{prefix} bekommt Gradient")

    def _assert_alive(self, grads, prefixes):
        group = self._group(grads, prefixes)
        self.assertTrue(group, f"keine Parameter unter {prefixes}")
        self.assertTrue(any(g is not None and bool((g != 0).any()) for g in group.values()),
                        f"{prefixes} bekommt keinen Gradienten")

    def _trunk_equal(self, a, b):
        ta, tb = self._group(a, self.TRUNK), self._group(b, self.TRUNK)
        return all((x is None and y is None) or (x is not None and y is not None and torch.equal(x, y))
                   for x, y in zip(ta.values(), tb.values()))

    @staticmethod
    def _perturb(batch, index, fn):
        b = list(batch)
        b[index] = fn(b[index])
        return tuple(b)

    def test_actor_points_policy_and_points_on_value_and_opp_off(self):
        """Policy + points an, Wert + opp_points aus (Klasse actor_points)."""
        import train
        role = train.RoleWeights(policy=1.0, value=0.0, points=0.5, opp_points=0.0)
        batch = self._batch(21)
        grads, out = self._grads(role, batch)
        self._assert_dead(grads, "value_head.")
        self._assert_dead(grads, "opp_points_head.")
        self._assert_alive(grads, ("policy_head.",))
        self._assert_alive(grads, ("points_head.",))
        self._assert_alive(grads, self.TRUNK)
        # Stillgelegte Verluste werden weiter gemessen.
        for k in ("t_vloss", "t_opp_pointsloss", "t_loss"):
            self.assertTrue(math.isfinite(out[k]) and out[k] != 0.0, k)
        # Rumpf-Gradient haengt nicht an den Zielen der stillgelegten Koepfe.
        other = self._perturb(self._perturb(batch, self.I_MSTAR, lambda t: -t),
                              self.I_OPP, lambda t: 1.0 - t)
        grads2, _ = self._grads(role, other)
        self.assertTrue(self._trunk_equal(grads, grads2))
        # Gegenprobe im Bestand (role None): dieselbe Stoerung bewegt den Rumpf-Gradienten.
        base, _ = self._grads(None, batch)
        base2, _ = self._grads(None, other)
        self.assertFalse(self._trunk_equal(base, base2))

    def test_critic_no_opp_value_and_points_on_policy_and_opp_off(self):
        """Wert + points an, Policy + opp_points aus (Klasse critic_no_opp_*)."""
        import train
        role = train.RoleWeights(policy=0.0, value=0.2, points=0.5, opp_points=0.0)
        batch = self._batch(22)
        grads, out = self._grads(role, batch)
        self._assert_dead(grads, "policy_head.")
        self._assert_dead(grads, "opp_points_head.")
        self._assert_alive(grads, ("value_head.",))
        self._assert_alive(grads, ("points_head.",))
        self._assert_alive(grads, self.TRUNK)
        self.assertTrue(math.isfinite(out["t_ploss"]) and out["t_ploss"] != 0.0)
        other = self._perturb(self._perturb(batch, self.I_POLICY, lambda t: t.flip(1)),
                              self.I_OPP, lambda t: 1.0 - t)
        grads2, _ = self._grads(role, other)
        self.assertTrue(self._trunk_equal(grads, grads2))
        base, _ = self._grads(None, batch)
        base2, _ = self._grads(None, other)
        self.assertFalse(self._trunk_equal(base, base2))

    def test_actor_and_critic(self):
        """g2-b32 (nur Policy) und g2-b33 (Wert, points, opp_points; Policy aus)."""
        import train
        batch = self._batch(23)
        grads, _ = self._grads(train.RoleWeights(1.0, 0.0, 0.0, 0.0), batch)
        for prefix in ("value_head.", "points_head.", "opp_points_head."):
            self._assert_dead(grads, prefix)
        self._assert_alive(grads, ("policy_head.",) + self.TRUNK)
        other = self._perturb(self._perturb(self._perturb(batch, self.I_MSTAR, lambda t: -t),
                                            self.I_OPP, lambda t: 1.0 - t),
                              self.I_POINTS, lambda t: 1.0 - t)
        self.assertTrue(self._trunk_equal(grads, self._grads(train.RoleWeights(1.0, 0.0, 0.0, 0.0),
                                                             other)[0]))
        grads, _ = self._grads(train.RoleWeights(0.0, 0.2, 0.5, 0.5), batch)
        self._assert_dead(grads, "policy_head.")
        for prefix in ("value_head.", "points_head.", "opp_points_head."):
            self._assert_alive(grads, (prefix,))

    def test_role_weighted_loss_function(self):
        import train
        p, v, pts, opp = (torch.tensor(x, requires_grad=True) for x in (1.5, 0.7, 0.3, 0.2))
        rw = train.RoleWeights(1.0, 0.2, 0.5, 0.5)
        got = train.role_weighted_loss(p, v, pts, opp, rw)
        self.assertAlmostEqual(float(got), 1.5 + 0.2 * 0.7 + 0.5 * 0.3 + 0.5 * 0.2, places=6)
        got = train.role_weighted_loss(p, v, pts, opp, train.RoleWeights(0.5, 0.0, 0.5, 0.0))
        self.assertAlmostEqual(float(got), 0.75 + 0.15, places=6)
        got.backward()
        self.assertIsNone(v.grad)
        self.assertIsNone(opp.grad)
        with self.assertRaises(ValueError):
            train.role_weighted_loss(p, v, pts, opp, train.RoleWeights(0.0, 0.0, 0.0, 0.0))

    def test_role_weights_error(self):
        import train
        ok = [(1.0, 0.0, 0.5, 0.0, True), (0.0, 0.2, 0.5, 0.0, True), (1.0, 0.0, 0.0, 0.0, True),
              (0.0, 0.0, 0.0, 0.5, True), (1.0, 0.2, 0.5, None, True), (0.0, 0.2, 0.5, None, False)]
        for pw, vw, ptw, ow, head in ok:
            self.assertIsNone(train.role_weights_error(pw, vw, ptw, ow, head, "fixed"),
                              (pw, vw, ptw, ow, head))
        bad = [((0.0, 0.0, 0.0, 0.0, True, "fixed"), "alle"),
               ((0.0, 0.0, 0.0, None, True, "fixed"), "alle"),
               ((0.0, 0.0, 0.0, None, False, "fixed"), "alle"),
               ((1.0, 0.2, 0.5, 0.0, False, "fixed"), "opp-points-head"),
               ((-1.0, 0.2, 0.5, None, True, "fixed"), ">= 0"),
               ((1.0, 0.2, 0.5, -0.5, True, "fixed"), ">= 0"),
               ((0.0, 0.2, 0.5, None, True, "uncertainty_heads"), "loss-weighting"),
               ((1.0, 0.0, 0.5, None, True, "uncertainty_heads"), "loss-weighting")]
        for args, needle in bad:
            err = train.role_weights_error(*args)
            self.assertIsNotNone(err, args)
            self.assertIn(needle, err, args)
        # Bestand (Defaults) unter selbstregelnden Gewichten bleibt erlaubt.
        self.assertIsNone(train.role_weights_error(1.0, 0.2, 0.5, None, True, "uncertainty_heads"))

    def test_train_wiring_source(self):
        text = (REPO / "train.py").read_text(encoding="utf-8")
        # Pruefung vor dem Datenaufbau (vor der RAM-Zeile, die direkt vor dem Laden steht).
        self.assertLess(text.index("_rw_err = role_weights_error("),
                        text.index("_sys_mem = _system_mem_info_gb()"))
        self.assertIn("        role_weights=role_weights,\n    )", text)
        self.assertIn("policy_weight=args.policy_weight, opp_points_weight=args.opp_points_weight", text)
        losses = (REPO / "engine" / "py" / "train_losses.py").read_text(encoding="utf-8")
        self.assertIn("        if loss_setup.role_weights is not None:\n"
                      "            loss = role_weighted_loss(", losses)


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


def _rb_net(mode, k_min=-5, k_max=5, leaf="p"):
    from neural_net import MosaicEntityNet
    from config import INPUT_SIZE
    return MosaicEntityNet(input_size=INPUT_SIZE, d_model=16, entity_layers=1, entity_heads=2,
                           opp_points_head=True, value_head_variant="margin",
                           margin_k_min=k_min, margin_k_max=k_max, margin_target="rest",
                           margin_leaf_mode=leaf, margin_round_blocks=mode)


class RoundBlocks(unittest.TestCase):
    """Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k): Rundenbloecke R1..R4 des
    Margin-Kopfs (`--margin-round-blocks leaf|feed`)."""

    K_MIN, K_MAX = -5, 5

    def setUp(self):
        # Batch-Hilfen der LossWeighting-Tests (gleiches Mini-Netz, gleiches Batch-Tupel).
        self.lw = LossWeighting("test_fixed_is_hand_weighted_sum_bit_exact")

    @staticmethod
    def _is_block(name):
        return name.startswith("margin_round_heads.")

    def _inputs(self, rounds, seed=0):
        from config import FLAT_ROUND_INDEX, FLAT_ROUND_SCALE
        b = self.lw._batch(seed, rounds=rounds)
        planes, states = b[0], b[1].clone()
        states[:, FLAT_ROUND_INDEX] = rounds.float() / FLAT_ROUND_SCALE
        return b, planes, states

    def _setup(self, mode):
        import train
        return train.LossSetup(
            exclude_round5=False, value_weight=0.2, points_weight=0.5, moon_loss_weight=1.0,
            mse_loss=torch.nn.MSELoss(),
            margin_dist=(self.K_MIN, self.K_MAX, True), margin_round_blocks=mode)

    def _batches(self, n=3, **kw):
        from config import FLAT_ROUND_INDEX, FLAT_ROUND_SCALE
        out = []
        for s in range(n):
            b = list(self.lw._batch(20 + s, **kw))
            b[1] = b[1].clone()
            b[1][:, FLAT_ROUND_INDEX] = b[8].float() / FLAT_ROUND_SCALE
            out.append(tuple(b))
        return out

    def _train(self, mode, batches, ds, net_seed=11, lr=1e-3):
        import train
        torch.manual_seed(net_seed)
        net = _rb_net(mode, self.K_MIN, self.K_MAX).train()
        opt = torch.optim.Adam(net.parameters(), lr=lr)
        out = train._train_one_epoch(net, batches, ds, opt, "cpu", "2d", len(batches), 0,
                                     self._setup(mode))
        return net, out

    # -- Bauform und Ausgaenge -------------------------------------------------------
    def test_output_names_are_additive(self):
        base = _rb_net("none").output_names()
        self.assertEqual(_rb_net("leaf").output_names(),
                         base + ["margin_round_logits", "margin_leaf_logits", "value_p_main",
                                 "value_eu_main"])
        self.assertEqual(_rb_net("feed").output_names(), base + ["margin_round_logits"])
        self.assertNotIn("margin_round_mode", _rb_net("none").state_dict())
        with self.assertRaises(ValueError):
            _rb_net("both")
        from neural_net import MosaicEntityNet
        from config import INPUT_SIZE
        with self.assertRaises(ValueError):
            MosaicEntityNet(input_size=INPUT_SIZE, d_model=16, entity_layers=1, entity_heads=2,
                            value_head_variant="wdl", margin_round_blocks="leaf")

    def test_leaf_init_of_shared_modules_equals_none(self):
        """Bloecke werden zuletzt angelegt: bei gleichem Seed starten Rumpf und alle Koepfe
        von A1 genau wie ohne Bloecke."""
        torch.manual_seed(3)
        a = _rb_net("none").state_dict()
        torch.manual_seed(3)
        b = _rb_net("leaf").state_dict()
        for k, v in a.items():
            self.assertTrue(torch.equal(v, b[k]), k)

    def test_leaf_routing_by_round(self):
        """A1: `value`/`value_p`/`value_eu` lesen in R1..R4 den Block der Runde, in R5 den
        Hauptausgang; *_main ist immer der Hauptausgang; Runde aus dem Flachvektor."""
        from neural_net import named_outputs
        rounds = torch.arange(24) % 5 + 1
        torch.manual_seed(5)
        net = _rb_net("leaf", self.K_MIN, self.K_MAX).eval()
        _, planes, states = self._inputs(rounds)
        with torch.no_grad():
            h = named_outputs(net, net(planes, states))
            bp, beu = net.margin_round_values(h["margin_round_logits"], states)
            _, main = net._margin_value(h["margin_logits"], states)
        self.assertTrue(torch.equal(net.round_from_flat(states).view(-1).long(), rounds))
        for i, r in enumerate(rounds.tolist()):
            if r <= 4:
                self.assertTrue(torch.equal(h["margin_leaf_logits"][i], h["margin_round_logits"][i, r - 1]))
                self.assertAlmostEqual(float(h["value_p"][i]), float(bp[i, r - 1]), places=6)
                self.assertAlmostEqual(float(h["value_eu"][i]), float(beu[i, r - 1]), places=6)
            else:
                self.assertTrue(torch.equal(h["margin_leaf_logits"][i], h["margin_logits"][i]))
            self.assertAlmostEqual(float(h["value"][i]), 2.0 * float(h["value_p"][i]) - 1.0, places=6)
        self.assertTrue(torch.equal(h["value_p_main"], main["value_p"]))
        self.assertTrue(torch.equal(h["value_eu_main"], main["value_eu"]))
        # Blattwert eu: `value` = 2 V_EU - 1 des gewaehlten Logits.
        net_eu = _rb_net("leaf", self.K_MIN, self.K_MAX, leaf="eu").eval()
        with torch.no_grad():
            he = named_outputs(net_eu, net_eu(planes, states))
        self.assertTrue(torch.allclose(he["value"], 2.0 * he["value_eu"] - 1.0, atol=1e-6))

    def test_feed_value_reads_main_head(self):
        from neural_net import named_outputs
        rounds = torch.arange(24) % 5 + 1
        net = _rb_net("feed", self.K_MIN, self.K_MAX).eval()
        _, planes, states = self._inputs(rounds)
        with torch.no_grad():
            h = named_outputs(net, net(planes, states))
            v, main = net._margin_value(h["margin_logits"], states)
        self.assertTrue(torch.equal(h["value"], v))
        self.assertTrue(torch.equal(h["value_p"], main["value_p"]))
        self.assertEqual(net.value_head[0].in_features, 512 + 4 * (self.K_MAX - self.K_MIN + 1))

    # -- Gradientenfluss ---------------------------------------------------------------
    def _block_loss(self, net, rounds, seed=0):
        from margin_dist import margin_round_block_loss
        from neural_net import named_outputs
        b, planes, states = self._inputs(rounds, seed)
        h = named_outputs(net, net(planes, states))
        l_r, w_r = margin_round_block_loss(h["margin_round_logits"], b[16], b[17], b[12],
                                           self.K_MIN, self.K_MAX, True, rounds)
        return l_r, w_r, h, b

    def test_blocks_give_no_gradient_to_trunk(self):
        """A1 und A2: der Blockverlust allein erreicht keinen Parameter ausserhalb der Bloecke
        (Rumpf, Hauptausgang, andere Koepfe: Gradient None oder exakt 0)."""
        rounds = torch.arange(24) % 5 + 1
        for mode in ("leaf", "feed"):
            net = _rb_net(mode, self.K_MIN, self.K_MAX).train()
            net.zero_grad()
            l_r, _, _, _ = self._block_loss(net, rounds)
            l_r.sum().backward()
            n_block = 0
            for name, p in net.named_parameters():
                if self._is_block(name):
                    n_block += int(p.grad is not None and bool((p.grad != 0).any()))
                else:
                    self.assertTrue(p.grad is None or bool((p.grad == 0).all()), f"{mode}: {name}")
            self.assertGreater(n_block, 0, mode)

    def test_feed_main_head_gives_no_gradient_to_blocks(self):
        """A2: der Verlust des Hauptausgangs (der die Rundenverteilungen liest) erreicht die
        Bloecke nicht, wohl aber Rumpf und Hauptausgang."""
        from margin_dist import margin_dist_loss
        rounds = torch.arange(24) % 5 + 1
        net = _rb_net("feed", self.K_MIN, self.K_MAX).train()
        net.zero_grad()
        _, _, h, b = self._block_loss(net, rounds)
        loss, _ = margin_dist_loss(h["margin_logits"], b[16], b[17], b[12], self.K_MIN,
                                   self.K_MAX, True)
        loss.backward()
        for name, p in net.named_parameters():
            if self._is_block(name):
                self.assertTrue(p.grad is None or bool((p.grad == 0).all()), name)
        self.assertTrue(bool((net.value_head[0].weight.grad != 0).any()))
        self.assertTrue(bool((net.conv.embed.weight.grad != 0).any()))

    def test_block_r_learns_only_from_round_r(self):
        """Nur Zeilen der Runde 2 und 5 im Batch: Gradient nur in Block 2 (Index 1); R5
        erreicht keinen Block."""
        rounds = torch.tensor([2, 5] * 12)
        net = _rb_net("leaf", self.K_MIN, self.K_MAX).train()
        net.zero_grad()
        l_r, w_r, _, _ = self._block_loss(net, rounds)
        self.assertEqual([float(x) > 0 for x in w_r], [False, True, False, False])
        l_r.sum().backward()
        for i, blk in enumerate(net.margin_round_heads):
            has = any(p.grad is not None and bool((p.grad != 0).any()) for p in blk.parameters())
            self.assertEqual(has, i == 1, f"Block {i + 1}")

    def test_block_loss_matches_per_round_hand_computation(self):
        """L_r == margin_dist_loss auf den Zeilen der Runde r mit den Logits von Block r,
        mit Beimischung und Stichprobenmaske (gleiche Argumente wie der Hauptausgang)."""
        from margin_dist import margin_round_block_loss, margin_dist_loss
        b = self.lw._batch(9, side_mix=True, subsample=True)
        torch.manual_seed(2)
        logits = torch.randn(self.lw.B, 4, self.K_MAX - self.K_MIN + 1)
        rounds, mix, sub = b[8], b[18], b[19]
        rw = (torch.rand(self.lw.B) + 0.5) * sub
        l_r, w_r = margin_round_block_loss(logits, b[16], b[17], b[12], self.K_MIN, self.K_MAX,
                                           True, rounds, rw, side_mix=mix)
        for r in range(1, 5):
            sel = rounds == r
            ref, w_ref = margin_dist_loss(logits[sel, r - 1], b[16][sel], b[17][sel], b[12][sel],
                                          self.K_MIN, self.K_MAX, True, rw[sel], side_mix=mix[sel])
            if w_ref > 0:
                self.assertAlmostEqual(float(l_r[r - 1]), float(ref), places=5)
            self.assertAlmostEqual(float(w_r[r - 1]), w_ref, places=4)

    # -- Trainingsschleife -------------------------------------------------------------
    def test_leaf_training_leaves_trunk_and_main_bit_identical(self):
        """A1 durch `_train_one_epoch` (Beimischung, Stichprobe, Wertgewicht): nach drei
        Adam-Schritten sind ALLE Parameter ausserhalb der Bloecke torch.equal zum Lauf
        ohne Bloecke -- die Bloecke aendern am Rumpf und am Hauptausgang nichts."""
        kw = dict(side_mix=True, subsample=True, value_w=True)
        batches = self._batches(3, **kw)
        ds = self.lw._dataset(**kw)
        ref, out_ref = self._train("none", batches, ds)
        net, out = self._train("leaf", batches, ds)
        ref_sd = ref.state_dict()
        for k, v in net.state_dict().items():
            if k.startswith("margin_round_"):
                continue
            self.assertTrue(torch.equal(v, ref_sd[k]), k)
        self.assertEqual(out_ref["t_round_block_loss"], 0)
        self.assertGreater(out["t_round_block_loss"], 0.0)
        self.assertEqual(out["t_ploss"], out_ref["t_ploss"])
        self.assertEqual(out["t_vloss"], out_ref["t_vloss"])

    def test_feed_trains_and_blocks_move(self):
        kw = dict(side_mix=True, subsample=True, value_w=True)
        batches = self._batches(2, **kw)
        torch.manual_seed(11)
        start = {k: v.clone() for k, v in _rb_net("feed", self.K_MIN, self.K_MAX).state_dict().items()}
        net, out = self._train("feed", batches, self.lw._dataset(**kw))
        self.assertTrue(torch.isfinite(torch.tensor(out["t_loss"])))
        moved = [k for k, v in net.state_dict().items()
                 if k.startswith("margin_round_heads.") and not torch.equal(v, start[k])]
        self.assertTrue(moved)

    def test_validation_reports_block_brier_per_round(self):
        import train
        kw = dict(side_mix=True)
        batches = self._batches(2, **kw)
        ds = self.lw._dataset(**kw)
        for mode in ("leaf", "feed"):
            torch.manual_seed(1)
            net = _rb_net(mode, self.K_MIN, self.K_MAX)
            v = train._validate_one_epoch(net, batches, ds, "cpu", "2d", self._setup(mode))
            rb = v["epoch_val_round_blocks"]
            self.assertEqual(rb["rounds"], [1, 2, 3, 4])
            self.assertTrue(all(x is not None and x >= 0.0 for x in rb["brier_block"]), mode)
            self.assertTrue(all(x is not None for x in rb["brier_main"]), mode)
            self.assertTrue(all(n > 0 for n in rb["n_brier"]), mode)
            self.assertTrue(all(x is not None for x in rb["val_loss_block"]), mode)
        none = train._validate_one_epoch(_rb_net("none", self.K_MIN, self.K_MAX), batches, ds,
                                         "cpu", "2d", self._setup("none"))
        self.assertIsNone(none["epoch_val_round_blocks"])

    # -- Checkpoint, Export, Pruefungen -----------------------------------------------
    def test_checkpoint_round_trip(self):
        from neural_net import build_model_from_checkpoint, margin_head_kwargs_from_state
        from config import INPUT_SIZE
        rounds = torch.tensor([1, 2, 3, 4, 5] * 2)
        for mode in ("leaf", "feed"):
            net = _rb_net(mode).eval()
            state = net.state_dict()
            self.assertEqual(margin_head_kwargs_from_state(state)["margin_round_blocks"], mode)
            model, _ = build_model_from_checkpoint({"model_state": state, "hidden_size": 512})
            model.eval()
            torch.manual_seed(1)
            planes = torch.rand(10, net.planes_channels, 6, 6)
            flat = torch.rand(10, INPUT_SIZE)
            flat[:, 0] = rounds.float() / 6.0
            with torch.no_grad():
                for ta, tb in zip(net(planes, flat), model(planes, flat)):
                    self.assertTrue(torch.equal(ta, tb), mode)

    def test_onnx_export_names_and_values(self):
        """Export ueber export_onnx._export_2d_graph-Muster (Namen aus output_names, Batch
        dynamisch); onnxruntime liest `value` gleich dem Torch-Wert, auch im Batch."""
        try:
            import onnxruntime as ort
        except ImportError:
            self.skipTest("kein onnxruntime")
        import tempfile
        from config import INPUT_SIZE
        rounds = torch.tensor([1, 2, 3, 4, 5, 3])
        net = _rb_net("leaf").eval()
        names = net.output_names()
        torch.manual_seed(4)
        planes = torch.rand(6, net.planes_channels, 6, 6)
        flat = torch.rand(6, INPUT_SIZE) * 0.2
        flat[:, 0] = rounds.float() / 6.0
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "rb.onnx")
            dyn = {"planes": {0: "batch"}, "state": {0: "batch"}}
            dyn.update({n: {0: "batch"} for n in names})
            torch.onnx.export(net, (planes[:1], flat[:1]), path, input_names=["planes", "state"],
                              output_names=names, dynamic_axes=dyn, opset_version=13,
                              dynamo=False)
            sess = ort.InferenceSession(path, providers=["CPUExecutionProvider"])
            self.assertEqual([o.name for o in sess.get_outputs()], names)
            res = sess.run(None, {"planes": planes.numpy(), "state": flat.numpy()})
        with torch.no_grad():
            ref = net(planes, flat)
        for n, a, b in zip(names, res, ref):
            self.assertTrue(torch.allclose(torch.from_numpy(a), b, atol=1e-5), n)

    def test_check_round_fields_aborts_on_mismatch(self):
        import train
        from config import INPUT_SIZE

        class _Ds:
            pass
        ds = _Ds()
        ds.rounds = torch.tensor([1, 2, 3, 4, 5], dtype=torch.int8)
        ds.states = torch.zeros(5, INPUT_SIZE, dtype=torch.float16)
        ds.states[:, 0] = (ds.rounds.float() / 6.0).half()
        train.check_round_fields(ds, None)          # fp16-Rundung wie im Cache: kein Abbruch
        ds.states[2, 0] = torch.tensor(4.0 / 6.0).half()
        with self.assertRaises(SystemExit):
            train.check_round_fields(ds, None)
        ds.states[2, 0] = torch.tensor(3.0 / 6.0).half()
        ds.rounds[0] = 0
        with self.assertRaises(SystemExit):
            train.check_round_fields(ds, None)

    def test_train_aborts_on_incompatible_flags(self):
        """Abbruch VOR dem Datenaufbau: ohne Margin-Kopf, mit --loss-weighting != fixed, mit
        Warmstart, mit unbekanntem Modus."""
        import train
        name = "zz-unittest-rblocks-never-written"
        cases = [dict(value_head="wdl", margin_round_blocks="leaf"),
                 dict(value_head="margin", margin_round_blocks="feed",
                      loss_weighting="uncertainty_heads"),
                 dict(value_head="margin", margin_round_blocks="leaf", load_version="x"),
                 dict(value_head="margin", margin_round_blocks="both")]
        for kw in cases:
            env = "1" if kw["value_head"] == "margin" else None
            with _Env(ENV, env), self.assertRaises(SystemExit) as cm:
                train.train(name, input_epoch=1, **kw)
            self.assertIn("margin-round-blocks", str(cm.exception), kw)

    def test_train_wiring_source(self):
        text = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertIn('    if margin_round_blocks != "none":\n'
                      '        _cli_args["margin_round_blocks"] = margin_round_blocks', text)
        self.assertIn('_resume_fingerprint["margin_round_blocks"] = margin_round_blocks', text)
        self.assertIn('checkpoint["margin_dist"]["round_blocks"] = margin_round_blocks', text)
        self.assertIn('_epoch_entry["round_blocks_val"] = epoch_val_round_blocks', text)
        self.assertIn('margin_round_blocks=args.margin_round_blocks', text)


class FlatRoundIndex(unittest.TestCase):
    """Stelle der Runde im Flachvektor (`config.FLAT_ROUND_INDEX`) an echten Records."""

    VAL_LIST = REPO / "data" / "window_entity_g1_k12_val.txt"

    def test_index_matches_state_round(self):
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
        from config import FLAT_ROUND_INDEX, FLAT_ROUND_SCALE
        with open(path, "rb") as fh:
            records = load_records_fh(fh)
        seen = set()
        for step in records[::7]:
            st = step["state"]
            x = state_to_tensor_rust(st)
            # fp16 wie im Cache
            v = float(torch.tensor(float(x[FLAT_ROUND_INDEX])).half())
            self.assertEqual(round(v * FLAT_ROUND_SCALE), int(st.get("round", 0)))
            seen.add(int(st.get("round", 0)))
        self.assertEqual(seen, {1, 2, 3, 4, 5})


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
