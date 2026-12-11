# -*- coding: utf-8 -*-
"""Code-Review #23b: die Dateigroesse steht im Block-Schluessel (file_cache_key.per_file_cache_key).

Eine ersetzte Korpusdatei gleichen Namens mit anderer Laenge darf den alten Block nicht mehr treffen;
`_block_path` liest die Groesse von der Platte.
"""
import os
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
for sub in ("engine/py", "tools", ""):
    p = os.path.join(ROOT, sub)
    if p not in sys.path:
        sys.path.insert(0, p)

import file_cache_key  # noqa: E402

KW = dict(value_target_variant="nortv", encoder="2d", conjunction_head=False, bootstrap_native=True)


class FileSizeInBlockKey(unittest.TestCase):
    def test_size_separates_keys(self):
        a = file_cache_key.per_file_cache_key("selfplay_x_0001.pkl", file_size=100, **KW)
        b = file_cache_key.per_file_cache_key("selfplay_x_0001.pkl", file_size=101, **KW)
        self.assertNotEqual(a, b)

    def test_size_is_required_and_checked(self):
        with self.assertRaises(TypeError):
            file_cache_key.per_file_cache_key("selfplay_x_0001.pkl", **KW)
        for bad in (-1, 1.5, True, "100"):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                file_cache_key.per_file_cache_key("selfplay_x_0001.pkl", file_size=bad, **KW)

    def test_block_path_reads_size_from_disk(self):
        from build_cache_incremental import _block_path
        kwargs = {"value_target_variant": "nortv", "encoder": "2d", "conjunction_head": False}
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "selfplay_x_0001.pkl")
            with open(f, "wb") as fh:
                fh.write(b"a" * 10)
            p1 = _block_path(d, "selfplay_x_0001.pkl", kwargs)
            with open(f, "wb") as fh:
                fh.write(b"a" * 11)
            p2 = _block_path(d, "selfplay_x_0001.pkl", kwargs)
        self.assertNotEqual(p1, p2)


if __name__ == "__main__":
    unittest.main()
