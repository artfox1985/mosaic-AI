# -*- coding: utf-8 -*-
"""Waechter: die g2-Record-Felder aendern am Fenster-Cache nichts.

Anlass: `PREREG_entity_g2_window.md` par.7 (Record-Felder VOR der Erzeugung).
Die Engine schreibt seit 2026-12-01 additiv `tiling_choice` (Tiling-Records),
`root_win_p` und `search_sims` (Drafting-Records mit echter Suche), im
Zustand `pending_stage` (offene Zwischenstufe, F3) und
`hidden_bonus_chip_kinds` sowie je Spieler `spent_bonus_chips` (Teil e).
Hinter `MOSAIC_RECORD_PLAYED_ACTION=1` (par.4c) zusaetzlich `played_action` und
`teacher_action` an Drafting-Records. Seit 2026-12-10 (K3,
`PREREG_entity_deviation_excursion_benefit.md` par.9) `deviation`, `excursion_branch` und
`excursion_branch_site` in Partien mit Abweichung bzw. Ausflug.
Seit 2026-12-10 (K8, `PREREG_entity_g3_window.md` par.7) `game_seed` auf jedem Record und
`search_seed` an Drafting-Records.
Der Korpus-Leser muss sie tolerieren, und der Cache muss Byte fuer Byte derselbe bleiben -- sonst
waere ein g2-Korpus ein anderer Datensatz als derselbe Korpus ohne Felder.

Aufbau: EINE kurze Heuristik-Partie aus dem installierten Wheel
(`mosaic_rust.self_play_games`), daraus zwei Korpusdateien mit GLEICHEM
Namen: A ohne jedes neue Feld, B mit allen (die nur im
Netz-Self-Play entstehenden werden synthetisch ergaenzt). Beide Bauten
laufen im selben Ordner (der Schluessel haengt am Pfad der Dateiliste),
bekommen denselben Cache-Schluessel, und jeder Datensatz im HDF5-Cache ist
gleich.

Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import json
import os
import shutil
import sys
import tempfile
import unittest

import h5py
import numpy as np

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "engine", "py"))
sys.path.insert(0, _ROOT)

import corpus_dataset  # noqa: E402
from corpus_io import dump_records  # noqa: E402

NEW_RECORD_FIELDS = ("tiling_choice", "root_win_p", "search_sims", "played_action", "teacher_action",
                     "state_exact_fields", "deviation", "excursion_branch", "excursion_branch_site",
                     "game_seed", "search_seed")
NEW_STATE_FIELDS = ("pending_stage", "hidden_bonus_chip_kinds")
NEW_PLAYER_FIELDS = ("spent_bonus_chips",)
FILE_NAME = "selfplay_g2fields_test_20261201_0000_g1.pkl"


def _strip(rec):
    r = {k: v for k, v in rec.items() if k not in NEW_RECORD_FIELDS}
    if isinstance(r.get("state"), dict):
        st = {k: v for k, v in r["state"].items() if k not in NEW_STATE_FIELDS}
        st["players"] = [{k: v for k, v in p.items() if k not in NEW_PLAYER_FIELDS}
                         for p in st.get("players", [])]
        r["state"] = st
    return r


def _augment(rec, i):
    r = dict(rec)
    r.setdefault("tiling_choice", {"chooser": "solver"})
    r["root_win_p"] = 0.25 + 0.5 * ((i % 7) / 7.0)
    r["search_sims"] = {"node_kind": "main", "budget": 400, "executed": 400}
    # par.4c (MOSAIC_RECORD_PLAYED_ACTION=1): env-dicts aus der Maske des Records.
    va = r.get("valid_actions") or []
    if va:
        r["played_action"] = va[0]
        r["teacher_action"] = va[-1]
    # K3 (PREREG_entity_deviation_excursion_benefit.md par.9): Abweichstelle und
    # Abzweigstelle des Ausflugs, Bauform wie in der Engine.
    r["deviation"] = {"source": "wegc", "move": 5, "round": 1, "index": 5, "player": 0,
                      "rel": -1 if i < 3 else (0 if i == 3 else 1)}
    r["excursion_branch"] = {"main_game_id": "g0", "move": 9, "round": 2, "index": 1}
    if i == 4:
        r["excursion_branch_site"] = True
    # K8 (PREREG_entity_g3_window.md par.7): Seeds als reine Angabe, auch ueber 2^63.
    r["game_seed"] = 11400714819343477585
    r["search_seed"] = 18000000000000000000 + i
    st = dict(r["state"])
    st["pending_stage"] = {"dome_choice": None, "moon_order": None, "return_order": None}
    st.setdefault("hidden_bonus_chip_kinds", [1] * 10 + [0] * 5)
    st["players"] = [dict(p, spent_bonus_chips=p.get("spent_bonus_chips", [{"id": 0, "colors": ["blau"]}]))
                     for p in st["players"]]
    r["state"] = st
    return r


class TestG2RecordFieldsTolerated(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import mosaic_rust as mr  # Pflicht: ohne Wheel kein Beleg (nie leer gruen)
        raw = mr.self_play_games(n_games=1, base_sims=8, seed=20261201, num_threads=1,
                                 prefix="g2fields")
        steps = json.loads(raw)
        cls.steps = steps

    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="g2fields_")

    def tearDown(self):
        shutil.rmtree(self.root, ignore_errors=True)

    def _build(self, sub, records, encoder="flat"):
        """Baut den Cache im SELBEN Ordner (der Schluessel haengt am Pfad der
        Dateiliste) und legt das Ergebnis unter `sub` ab; der Ordner wird
        danach geleert, damit der zweite Bau nicht den ersten Cache findet."""
        d = os.path.join(self.root, "data")
        os.makedirs(d)
        dump_records(os.path.join(d, FILE_NAME), records)
        wk = corpus_dataset.window_cache_key(d)
        ds = corpus_dataset.MosaicDataset(d, encoder=encoder)
        kept = os.path.join(self.root, f"{sub}.h5")
        shutil.copyfile(ds.cache_path_h5, kept)
        del ds
        shutil.rmtree(d)
        return wk, kept

    def test_engine_writes_tiling_choice(self):
        """Die Engine schreibt das Feld wirklich (sonst prueft der Rest nichts)."""
        tiling = [s for s in self.steps
                  if (s.get("policy") or [{}])[0].get("action", {}).get("type")
                  in ("tiling", "use_chips", "end_tiling")]
        self.assertTrue(tiling, "Partie ohne Tiling-Records")
        self.assertTrue(all(s.get("tiling_choice", {}).get("chooser") == "solver" for s in tiling))

    def test_cache_identical_with_and_without_new_fields(self):
        for encoder in ("flat", "2d"):
            with self.subTest(encoder=encoder):
                self._check_identical(encoder)

    def _check_identical(self, encoder):
        plain = [_strip(s) for s in self.steps]
        rich = [_augment(s, i) for i, s in enumerate(self.steps)]
        wk_a, path_a = self._build(f"a_{encoder}", plain, encoder)
        wk_b, path_b = self._build(f"b_{encoder}", rich, encoder)
        self.assertEqual(wk_a.key, wk_b.key, "Cache-Schluessel haengt an Record-Feldern")
        with h5py.File(path_a, "r") as fa, h5py.File(path_b, "r") as fb:
            self.assertEqual(sorted(fa.keys()), sorted(fb.keys()))
            self.assertGreater(len(fa.keys()), 0)
            for k in fa.keys():
                a, b = fa[k][()], fb[k][()]
                self.assertEqual(a.shape, b.shape, k)
                self.assertTrue(np.array_equal(a, b, equal_nan=a.dtype.kind == "f"), f"Datensatz {k} weicht ab")


if __name__ == "__main__":
    unittest.main()
