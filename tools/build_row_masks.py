# -*- coding: utf-8 -*-
"""tools/build_row_masks.py -- Zeilenmasken der zwei g4-Kontraste (Weg C, Ausflug).

Spezifikation: PREREG_entity_deviation_excursion_benefit.md par.10.6 (samt "Ausflug-Kontrast" und
"Baubedarf"), PREREG_entity_g4_experiment_plan.md par.12 Nr. 4, 6, 7.

Je Kontrast zwei .npy (uint8, eine Zahl je Zeile des Trainings-Monolithen, 0 = Gewicht 0):
- `wegc_without` (g4-b07): Records einer Weg-C-Partie hinter der Abweichstelle bis einschliesslich
  des 20. Drafting-Entscheids danach (tools/probes/deviation_novelty.py `assign_groups`, Gruppen
  `wegc_after_d1_5` und `wegc_after_d6_20`; Drafting-Entscheid = Zeile mit pol_w > 0). Die Stelle
  selbst gehoert nicht dazu.
- `wegc_with` (g4-b06): dieselbe Zeilenzahl je Schicht Runde x Policy-Zeile (pol_w > 0) x Wertzeile
  (Ausgang bekannt, Wertgewicht > 0), mit festem Seed aus allen Zeilen AUSSER dem Fenster gezogen.
- `excursion_without` (g4-b16): alle Records mit `excursion_branch`.
- `excursion_with` (g4-b15): ebenso geschichtet aus allen uebrigen Zeilen.

Zeile zu Record: `checkpoint_val_eval.file_row_ranges` (Zeilenbereich je Datei aus den
Datei-Bloecken, bitgleich gegen den Monolithen geprueft); Zeile i im Bereich = Record i der Datei.
Die Runde JEDES Records wird gegen die Cache-Zeile geprueft, Abweichung = harter Abbruch.

Die Liste (`--file-list`) ist die des Monolithen, also das Fenster OHNE Val. Die Namen der
Datei-Bloecke haengen an der Umgebung: `--recipe`/`--class` plus die im Monolithen gestempelte
Umgebung des Fuegens.

Aufruf:
    python -u tools/build_row_masks.py --cache data/.cache_g4_52k.h5 \\
        --file-list data/window_entity_g4_52k_train.txt \\
        --recipe models/entity_g4_train.recipe.json --class b01 \\
        --out-dir data/row_masks_g4_52k --workers 4

`--wegc-class <Klasse>` (g4-b06/b07 auf dem Fenster von g4-b18, Plan par.12j): nur diese Klasse stellt das Weg-C-Fenster.
Weg-C-Fenster anderer Klassen bleiben in BEIDEN Armen im Training und sind auch aus dem Vorrat der Kontrolle
ausgenommen. Dann wird nur der Weg-C-Kontrast gebaut.
"""
from __future__ import annotations

import argparse
import json
import multiprocessing as mp
import os
import re
import sys
import time
from collections import defaultdict
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parents[1]
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from row_mask import file_sha256  # noqa: E402

PREREG = "PREREG_entity_deviation_excursion_benefit.md par.10.6"
DEFAULT_SEED = 20261223
# Reihenfolge ist Teil des Seeds (Zufallsstrom je Kontrast).
CONTRASTS = ("wegc", "excursion")
WEGC_WINDOW_GROUPS = ("wegc_after_d1_5", "wegc_after_d6_20")
_CLASS_RE = re.compile(r"^selfplay_(.+?)_\d{8}_\d{4}")


def file_class(basename: str) -> str:
    m = _CLASS_RE.match(basename)
    return m.group(1) if m else "other"


def window_flags(records: list, decision_row) -> tuple[dict, dict]:
    """Fensterzugehoerigkeit je Record EINER Datei fuer beide Kontraste.

    decision_row[i]: Record i ist ein Drafting-Entscheid (pol_w > 0 im Cache)."""
    from deviation_dose_count import record_category
    from deviation_novelty import assign_groups

    groups, counts = assign_groups(records, list(decision_row))
    wegc = np.asarray([any(g in WEGC_WINDOW_GROUPS for g in gs) for gs in groups], dtype=np.bool_)
    exc = np.asarray([record_category(r).startswith("excursion") for r in records], dtype=np.bool_)
    return {"wegc": wegc, "excursion": exc}, counts


def check_rounds(name: str, record_rounds: np.ndarray, cache_rounds: np.ndarray) -> None:
    if record_rounds.shape != cache_rounds.shape:
        raise SystemExit(f"ABBRUCH: {name}: {record_rounds.size} Records, Cache-Bereich {cache_rounds.size}")
    bad = np.flatnonzero(record_rounds != cache_rounds)
    if bad.size:
        i = int(bad[0])
        raise SystemExit(f"ABBRUCH: {name}: Runde weicht in {bad.size} Zeilen vom Cache ab, zuerst "
                         f"Record {i} (Record R{record_rounds[i]}, Cache R{cache_rounds[i]})")


def stratum_codes(rounds: np.ndarray, decision: np.ndarray, value_row: np.ndarray) -> np.ndarray:
    """Schicht je Zeile: Runde x Policy-Zeile (pol_w > 0) x Wertzeile."""
    return rounds.astype(np.int64) * 4 + 2 * decision.astype(np.int64) + value_row.astype(np.int64)


def stratum_label(code: int) -> str:
    return f"R{code // 4}|policy{(code // 2) % 2}|value{code % 2}"


def draw_control(window: np.ndarray, rounds: np.ndarray, decision: np.ndarray, value_row: np.ndarray,
                 rng, blocked: np.ndarray | None = None) -> np.ndarray:
    """Je Schicht (Runde, Policy-Zeile, Wertzeile) so viele Zeilen ausserhalb des Fensters, wie das
    Fenster dort hat (ohne Zuruecklegen). Damit verlieren beide Arme je Runde gleich viele Zeilen,
    Policy-Zeilen und Wertzeilen. `blocked`: Zeilen, die ausserdem nicht gezogen werden duerfen."""
    outside = ~window if blocked is None else ~(window | blocked)
    codes = stratum_codes(rounds, decision, value_row)
    wanted = [(int(k), int((window & (codes == k)).sum())) for k in np.unique(codes[window])]
    pools = {k: np.flatnonzero(outside & (codes == k)) for k, _ in wanted}
    short = [f"{stratum_label(k)}: gebraucht {need}, Vorrat {pools[k].size}"
             for k, need in wanted if pools[k].size < need]
    if short:
        raise SystemExit("ABBRUCH: Vorrat ausserhalb des Fensters reicht nicht: " + "; ".join(short))
    control = np.zeros(window.shape, dtype=np.bool_)
    for k, need in wanted:
        control[rng.choice(pools[k], size=need, replace=False)] = True
    return control


def _scan_file(job):
    """Worker: eine Datei lesen. Gibt (name, Runden, Fensterflags, Zaehler) zurueck."""
    name, path, decision_row = job
    from corpus_io import load_records

    records = load_records(path)
    if len(records) != decision_row.size:
        raise SystemExit(f"ABBRUCH: {name}: {len(records)} Records, Cache-Bereich {decision_row.size}")
    rounds = np.asarray([r["state"].get("round", 0) for r in records], dtype=np.int64)
    # Ein Traeger-Manifest nullt pol_w ganzer Dateien; dann waere der Abstand in Entscheiden falsch.
    if not decision_row.any() and any(r["state"].get("phase") == "drafting" and "deviation" in r
                                      for r in records):
        raise SystemExit(f"ABBRUCH: {name}: Partien mit Abweichung, aber keine Zeile mit pol_w > 0")
    flags, counts = window_flags(records, decision_row)
    return name, rounds, flags, counts


class _CacheView:
    """Die Felder des Monolithen, die `file_row_ranges` und der Maskenbauer lesen."""

    def __init__(self, path):
        import h5py
        import torch

        with h5py.File(path, "r") as hf:
            self.rounds = torch.from_numpy(hf["rounds"][:])
            self.wdl_outcome = torch.from_numpy(hf["wdl_outcome"][:])
            self.values = torch.from_numpy(hf["values"][:])
            self.policy_weights = torch.from_numpy(hf["policy_weights"][:])
            self.value_weights = torch.from_numpy(hf["value_weights"][:]) if "value_weights" in hf else None
            attrs = dict(hf.attrs)
        self.cache_key = attrs.get("mosaic_cache_key")
        self.files_n = attrs.get("mosaic_files_n")
        if self.cache_key is not None and not isinstance(self.cache_key, str):
            self.cache_key = self.cache_key.decode()

    def __len__(self):
        return int(self.values.shape[0])


def apply_recipe_environment(recipe_path: str, class_name: str | None) -> tuple[dict, dict]:
    """`env` des Rezepts setzen (vor dem ersten neural_net-Import). Abweichende Shell-Werte brechen ab."""
    from recipe_config import load_recipe, resolve

    args, env = resolve(load_recipe(recipe_path), class_name)
    conflicts = [f"{k}: Umgebung={os.environ[k]!r}, Rezept={v!r}"
                 for k, v in env.items() if k in os.environ and os.environ[k] != str(v)]
    if conflicts:
        raise SystemExit("ABBRUCH: MOSAIC_*-Umgebung weicht vom Rezept ab:\n   " + "\n   ".join(conflicts))
    for k, v in env.items():
        os.environ[k] = str(v)
    return args, env


def apply_cache_environment(cache_path: str) -> list:
    """Zusaetzlich die Umgebung, mit der der Monolith gefuegt wurde (Attribut
    `mosaic_env_fingerprint`). Sie traegt Cache-Knoepfe, die nicht im Rezept stehen (z.B.
    MOSAIC_CACHE_MARGIN_DIST) und in die Namen der Datei-Bloecke eingehen."""
    import h5py

    with h5py.File(cache_path, "r") as hf:
        raw = hf.attrs.get("mosaic_env_fingerprint", "")
    raw = raw if isinstance(raw, str) else raw.decode()
    applied = []
    for item in raw.split(";"):
        key, sep, value = item.partition("=")
        if not sep or not key.startswith("MOSAIC_"):
            continue
        if key in os.environ and os.environ[key] != value:
            raise SystemExit(f"ABBRUCH: {key}: Umgebung/Rezept={os.environ[key]!r}, Cache={value!r}")
        if key not in os.environ:
            os.environ[key] = value
            applied.append(key)
    return applied


def check_training_weights(cache_path: str) -> None:
    """Die Schichten zaehlen `policy_weights` und `value_weights` des Monolithen; beide haengen an
    diesen zwei Knoepfen, also muss der Monolith mit ihnen gefuegt sein."""
    import h5py

    with h5py.File(cache_path, "r") as hf:
        raw = hf.attrs.get("mosaic_env_fingerprint", "")
        has_value_w = "value_weights" in hf
    raw = raw if isinstance(raw, str) else raw.decode()
    items = set(raw.split(";"))
    missing = [k for k in ("MOSAIC_IGNORE_POLICY_TARGET_VALID", "MOSAIC_MASK_DICE_PHASE_VALUE")
               if f"{k}=1" not in items]
    if missing or not has_value_w:
        raise SystemExit(f"ABBRUCH: {cache_path} nicht mit den Trainingsgewichten gefuegt: fehlt {missing}, "
                         f"Feld value_weights vorhanden: {has_value_w}")


def build(cache_path, file_list_path, data_dir, out_dir, *, seed, workers, value_target_variant,
          allow_missing_blocks, wegc_class=None) -> dict:
    """Masken bauen und schreiben; gibt das Artefakt (ohne `laufzeit`) zurueck."""
    from build_cache_incremental import _block_path, _load_file_list
    from checkpoint_val_eval import file_row_ranges

    t0 = time.monotonic()
    names = _load_file_list(file_list_path)
    paths = [os.path.join(data_dir, n) for n in names]
    missing = [n for n, p in zip(names, paths) if not os.path.exists(p)]
    if missing:
        raise SystemExit(f"ABBRUCH: {len(missing)} Dateien fehlen in {data_dir}, z.B. {missing[:3]}")
    ds = _CacheView(cache_path)
    if ds.files_n is not None and int(ds.files_n) != len(names):
        raise SystemExit(f"ABBRUCH: Cache aus {int(ds.files_n)} Dateien, Liste hat {len(names)}")
    print(f"   Cache {cache_path}: {len(ds):,} Zeilen; Liste {len(names)} Dateien", flush=True)

    kwargs = {"value_target_variant": value_target_variant, "encoder": "2d"}
    n_without_block = sum(not os.path.exists(_block_path(data_dir, n, kwargs)) for n in names)
    if n_without_block and not allow_missing_blocks:
        raise SystemExit(f"ABBRUCH: zu {n_without_block} Dateien liegt kein Datei-Block (Rezept/Klasse "
                         f"richtig?). --allow-missing-blocks zaehlt sie seriell aus den .pkl.")
    ranges, align = file_row_ranges(paths, ds, kwargs, data_dir)
    print(f"   Zeilenbereiche je Datei geprueft ({time.monotonic() - t0:.0f} s)", flush=True)

    rounds = ds.rounds.numpy().reshape(-1).astype(np.int64)
    decision = ds.policy_weights.numpy().reshape(-1) > 0
    value_row = ds.wdl_outcome.numpy().reshape(-1) >= 0
    if ds.value_weights is not None:
        value_row &= ds.value_weights.numpy().reshape(-1) > 0

    n = len(ds)
    window = {c: np.zeros(n, dtype=np.bool_) for c in CONTRASTS}
    class_of_row = np.empty(n, dtype=np.int32)
    classes: list = []
    counts: dict = defaultdict(int)
    jobs = [(b, p, decision[a:z]) for (b, a, z), p in zip(ranges, paths)]
    pool = mp.Pool(min(workers, len(jobs))) if workers > 1 else None
    try:
        results = pool.imap(_scan_file, jobs) if pool is not None else map(_scan_file, jobs)
        for i, ((name, a, z), (rname, rec_rounds, flags, file_counts)) in enumerate(zip(ranges, results), 1):
            if rname != name:
                raise SystemExit(f"ABBRUCH: Reihenfolge der Worker-Ergebnisse: {rname} statt {name}")
            check_rounds(name, rec_rounds, rounds[a:z])
            for c in CONTRASTS:
                window[c][a:z] = flags[c]
            label = file_class(name)
            if label not in classes:
                classes.append(label)
            class_of_row[a:z] = classes.index(label)
            for k, v in file_counts.items():
                counts[k] += v
            if i % 100 == 0 or i == len(ranges):
                print(f"   {i}/{len(ranges)} Dateien gelesen ({time.monotonic() - t0:.0f} s)", flush=True)
    finally:
        if pool is not None:
            pool.terminate()
            pool.join()

    strata = stratum_codes(rounds, decision, value_row)
    selected, blocked = CONTRASTS, None
    if wegc_class is not None:
        if wegc_class not in classes:
            raise SystemExit(f"ABBRUCH: Klasse {wegc_class} nicht im Fenster, vorhanden: {classes}")
        own = class_of_row == classes.index(wegc_class)
        blocked = window["wegc"] & ~own
        window["wegc"] = window["wegc"] & own
        selected = ("wegc",)

    def tally(mask: np.ndarray) -> dict:
        def three(sel):
            return {"rows": int(sel.sum()), "policy_rows": int((sel & decision).sum()),
                    "value_rows": int((sel & value_row).sum())}

        codes, n_per = np.unique(strata[mask], return_counts=True)
        out = {"total": three(mask),
               "by_stratum": {stratum_label(int(k)): int(v) for k, v in zip(codes, n_per)},
               "by_round": {f"R{r}": three(mask & (rounds == r)) for r in np.unique(rounds).tolist()},
               "by_class": {}}
        for k, label in enumerate(classes):
            sel = mask & (class_of_row == k)
            out["by_class"][label] = {
                **three(sel),
                "by_round": {f"R{r}": int((sel & (rounds == r)).sum()) for r in np.unique(rounds).tolist()}}
        return out

    out_path = Path(out_dir)
    out_path.mkdir(parents=True, exist_ok=True)
    contrasts = {}
    for ci, c in enumerate(CONTRASTS):
        if c not in selected:
            continue
        if not window[c].any():
            raise SystemExit(f"ABBRUCH: Kontrast {c}: keine einzige Fensterzeile, Fensterregel pruefen")
        control = draw_control(window[c], rounds, decision, value_row, np.random.default_rng([seed, ci]), blocked)
        arms = {}
        for arm, dropped in (("without", window[c]), ("with", control)):
            path = out_path / f"{c}_{arm}.npy"
            np.save(path, (~dropped).astype(np.uint8))
            arms[arm] = {"file": path.name, "sha256": file_sha256(path), "zeroed": tally(dropped)}
        contrasts[c] = arms
        print(f"   {c}: {arms['without']['zeroed']['total']} je Fenster-Arm, Kontrolle "
              f"{arms['with']['zeroed']['total']}", flush=True)

    return {"tool": "tools/build_row_masks.py", "prereg": PREREG,
            "created": datetime.now().isoformat(timespec="seconds"),
            "grundmenge": "Zeilen des Trainings-Monolithen (Records der Dateien der Liste)",
            "einheit": "Zeilen; policy_rows = pol_w > 0, value_rows = wdl_outcome >= 0 und Wertgewicht > 0",
            "cache": Path(cache_path).name, "cache_key": ds.cache_key,
            "file_list": Path(file_list_path).name, "file_list_sha256": file_sha256(file_list_path),
            "seed": seed, "n_files": len(names), "n_rows": n,
            "all_rows": tally(np.ones(n, dtype=np.bool_)),
            "wegc_class": wegc_class, "blocked_rows": None if blocked is None else tally(blocked),
            "game_counts": dict(counts), "alignment": align, "contrasts": contrasts}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--cache", required=True, help="Trainings-Monolith (.h5)")
    ap.add_argument("--file-list", required=True, help="Dateiliste des Monolithen (Fenster ohne Val)")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--recipe", default="models/entity_g4_train.recipe.json")
    ap.add_argument("--class", dest="recipe_class", default="b01")
    ap.add_argument("--out-dir", required=True)
    ap.add_argument("--seed", type=int, default=DEFAULT_SEED)
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--allow-missing-blocks", action="store_true")
    ap.add_argument("--wegc-class", default=None, help="nur diese Klasse stellt das Weg-C-Fenster (Plan par.12j)")
    args = ap.parse_args(argv)

    from runtime_block import laufzeit_block  # konvention-ok: Artefakt-Feldname aus CLAUDE.md

    t0, c0 = time.monotonic(), time.process_time()
    # Pfade der Aufrufzeile gelten relativ zur Projektwurzel.
    os.chdir(_ROOT)
    print(f"== build_row_masks ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    recipe_args, env = apply_recipe_environment(args.recipe, args.recipe_class)
    cache_env = apply_cache_environment(args.cache)
    check_training_weights(args.cache)
    art = build(args.cache, args.file_list, args.data_dir, args.out_dir, seed=args.seed,
                workers=args.workers, value_target_variant=recipe_args["value_target_variant"],
                allow_missing_blocks=args.allow_missing_blocks, wegc_class=args.wegc_class)
    art["recipe"] = {"file": Path(args.recipe).name, "class": args.recipe_class,
                     "env_keys": sorted(env), "env_keys_from_cache": cache_env}
    art["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=args.workers,
                                     n_units=art["n_files"], unit="datei")
    art["laufzeit"]["cpu_s_hinweis"] = "nur Elternprozess, Worker sind eigene Prozesse"
    out = Path(args.out_dir) / "row_masks.json"
    out.write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"== fertig: {out}, {time.monotonic() - t0:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
