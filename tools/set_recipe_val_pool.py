# -*- coding: utf-8 -*-
"""Traegt MOSAIC_VAL_POOL (Regex genau der Dateien einer Val-Liste) ins env eines Trainingsrezepts ein.

Aufruf: python -X utf8 tools/set_recipe_val_pool.py --recipe models/entity_g4_train.recipe.json --val-list data/window_entity_g4_val.txt
Prueft, dass die Regex in der Fensterliste (--window) GENAU die Val-Dateien trifft. Ein vorhandener, abweichender Eintrag
wird nur mit --overwrite ersetzt.
"""
import argparse
import json
import re
import sys


def read_list(path: str) -> list[str]:
    with open(path, encoding="utf-8") as fh:
        return [ln.strip() for ln in fh if ln.strip() and not ln.lstrip().startswith("#")]


def pool_regex(names: list[str]) -> str:
    return "^(?:" + "|".join(re.escape(n) for n in sorted(names)) + ")$"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--recipe", required=True)
    ap.add_argument("--val-list", required=True)
    ap.add_argument("--window", default="data/window_entity_g4_52k.txt")
    ap.add_argument("--overwrite", action="store_true")
    a = ap.parse_args(argv)
    val, window = read_list(a.val_list), read_list(a.window)
    pool = pool_regex(val)
    hits = {n for n in window if re.search(pool, n)}
    if hits != set(val) or not val:
        print(f"FEHLER: Regex trifft {len(hits)} Dateien des Fensters, Val-Liste hat {len(val)}")
        return 2
    with open(a.recipe, encoding="utf-8") as fh:
        recipe = json.load(fh)
    old = recipe["env"].get("MOSAIC_VAL_POOL")
    if old not in (None, pool) and not a.overwrite:
        print("FEHLER: anderer MOSAIC_VAL_POOL steht schon im Rezept (--overwrite)")
        return 2
    recipe["env"]["MOSAIC_VAL_POOL"] = pool
    with open(a.recipe, "w", encoding="utf-8", newline="\n") as fh:
        json.dump(recipe, fh, indent=2, ensure_ascii=False)
        fh.write("\n")
    print(f"MOSAIC_VAL_POOL: {len(val)} Dateien -> {a.recipe}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
