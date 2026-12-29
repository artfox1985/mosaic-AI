"""Zwei Engine-Wheels gegeneinander: gleiche Partien? Und wie viel Wanduhr je Partie?

Schritt 3 und 4 von `evaluations/PREREG_native_kernel_wallclock.md` par.5. Reihenfolge alt, neu, neu, alt, jeder Lauf ein eigener
Prozess mit dem Wheel aus `--old-dir` bzw. `--new-dir` (per `pip install --target` entpackt, das installierte bleibt unberuehrt).
Self-Play ueber `selfplay_cost_profile.py` (Records verglichen ohne `game_id`), Arena ueber `arena_load_bytecheck.py` (Vergleich
gegen das Referenz-Artefakt). Exklusiv fahren. Status in `logs/wheel_ab_wallclock.status`.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STATUS = ROOT / "logs" / "wheel_ab_wallclock.status"
ART = ROOT / "evaluations" / "artifacts"
ORDER = ("old", "new", "new", "old")
SELFPLAY_ENV = ("MOSAIC_SINGLE_PASS_OTHER_VAL=0", "MOSAIC_RECORD_PLAYED_ACTION=1", "MOSAIC_DEVIATE_MIN_LEGAL=3")


def run(cmd: list[str], engine_dir: Path, ok_codes: tuple[int, ...] = (0,)) -> int:
    env = {k: v for k, v in os.environ.items() if not k.startswith("MOSAIC_")}
    env["PYTHONPATH"] = str(engine_dir)
    env["MOSAIC_ENTITY_NATIVE"] = "1"
    seen = subprocess.run([sys.executable, "-c", "import mosaic_rust; print(mosaic_rust.__file__)"], env=env, cwd=ROOT,
                          capture_output=True, text=True, check=True).stdout.strip()
    if not Path(seen).is_relative_to(engine_dir):
        raise SystemExit(f"ABBRUCH: Engine nicht aus {engine_dir}: {seen}")
    code = subprocess.run([sys.executable, "-X", "utf8", "-u", *cmd], env=env, cwd=ROOT).returncode
    if code not in ok_codes:
        raise SystemExit(f"ABBRUCH: Code {code} bei {cmd[0]}")
    return code


def compare_records(a: Path, b: Path) -> dict:
    """Zeilenweise, ohne `game_id` (traegt das Lauf-Etikett)."""
    n, differing, first = 0, 0, None
    with a.open(encoding="utf-8") as fa, b.open(encoding="utf-8") as fb:
        while True:
            la, lb = fa.readline(), fb.readline()
            if not la and not lb:
                break
            if not la or not lb:
                return {"gleich": False, "records": n, "grund": "verschieden viele Records"}
            ra, rb = json.loads(la), json.loads(lb)
            ra.pop("game_id", None)
            rb.pop("game_id", None)
            if ra != rb:
                differing += 1
                first = first or {"record": n, "felder": sorted(k for k in ra.keys() | rb.keys() if ra.get(k) != rb.get(k))}
            n += 1
    return {"gleich": differing == 0 and n > 0, "records": n, "ungleich": differing, "erste_abweichung": first}


def summarize(seconds: list[float]) -> dict:
    old = [s for s, side in zip(seconds, ORDER) if side == "old"]
    new = [s for s, side in zip(seconds, ORDER) if side == "new"]
    return {"alt": old, "neu": new, "faktor_alt_durch_neu": sum(old) / sum(new),
            "spanne_alt_rel": abs(old[0] - old[1]) / (sum(old) / 2), "spanne_neu_rel": abs(new[0] - new[1]) / (sum(new) / 2)}


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--old-dir", required=True, type=Path)
    ap.add_argument("--new-dir", required=True, type=Path)
    ap.add_argument("--work-dir", required=True, type=Path, help="Ablage der Record-Dumps (gross, nicht im Repo)")
    ap.add_argument("--label", required=True)
    ap.add_argument("--games", type=int, default=50)
    ap.add_argument("--pairs", type=int, default=10)
    ap.add_argument("--skip-arena", action="store_true", help="nur Self-Play (Wiederholung bei gestoerter Zeitmessung)")
    ap.add_argument("--reference", default="g4_b04ch_t179_p2_g4-b04s2-env00_vs_g4-b20s2-env00_s20261523_fixed200.json")
    args = ap.parse_args()
    dirs = {"old": args.old_dir.resolve(), "new": args.new_dir.resolve()}
    spec = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
    t0 = time.monotonic()
    selfplay, dumps, arena = [], [], []
    for i, side in enumerate(ORDER):
        STATUS.write_text(f"laeuft Self-Play {i + 1}/4 ({side}) seit {time.strftime('%Y-%m-%dT%H:%M:%S')}\n", encoding="utf-8")
        label, dump = f"{args.label}_{i + 1}_{side}", args.work_dir / f"records_{i + 1}_{side}.jsonl"
        cmd = ["tools/probes/selfplay_cost_profile.py", "--model", "models/alphazero_g4-b20s1_moments_leafeu.onnx",
               "--spec", "models/g5_generation.spec.json", "--label", label, "--games", str(args.games), "--chunk", "50",
               "--threads", "10", "--seed", "20500000", "--native", "--dump-records", str(dump)]
        for kv in SELFPLAY_ENV:
            cmd += ["--env", kv]
        run(cmd, dirs[side])
        prof = json.loads((ART / f"selfplay_cost_profile_{label}.json").read_text(encoding="utf-8"))
        selfplay.append({"seite": side, "s_je_partie": prof["s_je_partie_wanduhr"], "thread_s_je_partie": prof["s_je_partie_threadzeit"],
                         "je_netz": prof["je_netz"], "laufzeit": prof["laufzeit"]})
        dumps.append(dump)
    record_checks = [compare_records(dumps[0], d) for d in dumps[1:]]
    for i, side in enumerate(() if args.skip_arena else ORDER):
        STATUS.write_text(f"laeuft Arena {i + 1}/4 ({side}) seit {time.strftime('%Y-%m-%dT%H:%M:%S')}\n", encoding="utf-8")
        out = ART / f"{args.label}_arena_{i + 1}_{side}.json"
        run(["tools/probes/arena_load_bytecheck.py", "--reference", str(ART / args.reference),
             "--model-a", "models/alphazero_g4-b04s2_leafeu.onnx", "--model-b", "models/alphazero_g4-b20s2_leafeu.onnx",
             "--name-a", "g4-b04s2-env00", "--name-b", "g4-b20s2-env00", "--spec-a", spec, "--spec-b", spec,
             "--sims", "400", "--c-puct", "1.5", "--seed", "20261523", "--threads", "14", "--board-calls", "sequential",
             "--pairs", str(args.pairs), "--load-label", f"exklusiv, Wheel {side}", "--out", str(out)], dirs[side], (0, 1))
        rep = json.loads(out.read_text(encoding="utf-8"))
        arena.append({"seite": side, "verdict": rep["verdict"], "laufzeit": rep["rerun_laufzeit"]})
    report = {
        "auftrag": "PREREG_native_kernel_wallclock.md par.5, Schritt 3 und 4", "reihenfolge": ORDER,
        "self_play": {"partien_je_lauf": args.games, "laeufe": selfplay, "records_gegen_lauf_1": record_checks,
                      "wanduhr_s_je_partie": summarize([x["s_je_partie"] for x in selfplay])},
        "arena": {"partien_je_lauf": 2 * args.pairs, "referenz": args.reference, "laeufe": arena,
                  "wanduhr_s_je_partie": summarize([x["laufzeit"]["s_je_partie"] for x in arena]) if arena else None},
        "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1), "cpu_s": None, "threads": "10 Self-Play, 14 Arena", "s_je_partie": None},
    }
    (ART / f"{args.label}_summary.json").write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({"records": record_checks, "self_play": report["self_play"]["wanduhr_s_je_partie"],
                      "arena": [x["verdict"] for x in arena], "arena_s": report["arena"]["wanduhr_s_je_partie"]},
                     indent=1, ensure_ascii=False), flush=True)
    STATUS.write_text(f"fertig {time.strftime('%Y-%m-%dT%H:%M:%S')}\n", encoding="utf-8")


if __name__ == "__main__":
    main()
