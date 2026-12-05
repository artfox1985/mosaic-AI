"""Ende-zu-Ende-Probe des Form-Felds (PREREG_entity_shared_base_towers.md par.5d, Teil 2):
traegt ein Self-Play mit einem ONNX, das `value_m1`/`value_m2` exportiert, die Record-Felder
`root_margin_mean` / `root_margin_sq_mean`, und fehlen sie beim Bestandsexport?

Je Lauf (Etikett = Unterverzeichnis von --out-root, muss neu sein):
1. Abgeleitete Spec: die Basis-Spec (Default models/g2-b41s1.spec.json) mit allen Sims-Feldern
   (`node_kind_net_sims`, `r5_net_sims`) auf hoechstens --sims gedeckelt, sonst wortgleich; ohne
   Deckel setzte die Spec den Hauptentscheid auf 565 Sims und --sims wirkte dort nicht. Liegt im
   Laufverzeichnis.
2. `self_play.py --mode network` als Kindprozess (Ausgabe direkt durchgereicht, keine Pipe),
   `MOSAIC_DATA_DIR` = Laufverzeichnis, `MOSAIC_ENTITY_NATIVE` nach --native.
3. Records zaehlen: Schritte gesamt, Schritte mit `root_q`, `root_win_p`, `root_margin_mean`,
   `root_margin_sq_mean`; Bereich (min/max/Mittel) der zwei Felder; je Schritt
   `root_margin_sq_mean >= root_margin_mean^2` (Varianz nicht negativ, Toleranz 1e-6 relativ);
   Pearson-Korrelation von `root_margin_mean` mit `root_win_p - 0,5` und Vorzeichen-Gleichlauf.

Erwartung VOR dem Lauf: Momente-Lauf: Felder auf jedem Schritt mit `root_win_p` ausser denen,
deren Wurzel keinen Beitrag sammelte (Rundenuebergang, DFS-Blatt, R5-Loeser; dann fehlen sie);
Varianz nirgends negativ; Korrelation deutlich positiv (Schwelle hier 0,5, festgelegt vor dem
Lauf). Gegenprobe (Export ohne Schalter): kein einziger Schritt traegt eines der zwei Felder.

    python -X utf8 -u tools/probes/margin_moments_record_probe.py \
        --moments-model models/alphazero_g2-b35s1_p2row_ep1_moments_leafeu.onnx \
        --plain-model models/alphazero_g2-b41s1_leafeu.onnx
Ergebnis: evaluations/artifacts/margin_moments_record_probe.json.
"""
from __future__ import annotations

import argparse
import ctypes
import glob
import json
import math
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
sys.path.insert(0, str(ROOT / "tools"))

from corpus_io import load_records  # noqa: E402

FIELDS = ("root_q", "root_win_p", "root_margin_mean", "root_margin_sq_mean")
CORR_THRESHOLD = 0.5   # "deutlich positiv", festgelegt vor dem Lauf
VAR_REL_TOL = 1e-6


# ---------------------------------------------------------------- CPU-Zeit der Kindprozesse
class _JobAccounting:
    """Windows: Job-Objekt um den Kindprozess; die Chunk-Prozesse von self_play.py (mp.Process)
    erben den Job, die Abrechnung summiert Nutzer- und Kernelzeit aller. Anderswo, oder wenn
    die API scheitert: `cpu_s()` = None (eine plausible falsche Zahl ist schlechter als keine)."""

    class _Basic(ctypes.Structure):
        _fields_ = [("TotalUserTime", ctypes.c_int64), ("TotalKernelTime", ctypes.c_int64),
                    ("ThisPeriodTotalUserTime", ctypes.c_int64),
                    ("ThisPeriodTotalKernelTime", ctypes.c_int64),
                    ("TotalPageFaultCount", ctypes.c_uint32), ("TotalProcesses", ctypes.c_uint32),
                    ("ActiveProcesses", ctypes.c_uint32), ("TotalTerminatedProcesses", ctypes.c_uint32)]

    def __init__(self, proc: subprocess.Popen):
        self.job = None
        self.error = None
        if os.name != "nt":
            self.error = "kein Windows: Job-Abrechnung nicht verfuegbar"
            return
        try:
            k32 = ctypes.WinDLL("kernel32", use_last_error=True)
            k32.CreateJobObjectW.restype = ctypes.c_void_p
            k32.OpenProcess.restype = ctypes.c_void_p
            job = k32.CreateJobObjectW(None, None)
            h = k32.OpenProcess(0x0001 | 0x0100 | 0x0400, False, proc.pid)  # TERMINATE|SET_QUOTA|QUERY
            if not job or not h or not k32.AssignProcessToJobObject(ctypes.c_void_p(job), ctypes.c_void_p(h)):
                self.error = f"AssignProcessToJobObject gescheitert (Fehler {ctypes.get_last_error()})"
                return
            self.k32, self.job = k32, job
        except Exception as e:  # noqa: BLE001
            self.error = f"Job-Objekt: {e}"

    def cpu_s(self):
        if self.job is None:
            return None
        info = self._Basic()
        ok = self.k32.QueryInformationJobObject(ctypes.c_void_p(self.job), 1, ctypes.byref(info),
                                                ctypes.sizeof(info), None)
        if not ok:
            self.error = f"QueryInformationJobObject gescheitert (Fehler {ctypes.get_last_error()})"
            return None
        return (info.TotalUserTime + info.TotalKernelTime) / 1e7, int(info.TotalProcesses)


# ---------------------------------------------------------------- Lauf
def derived_spec(base: Path, sims: int, out: Path) -> dict:
    spec = json.loads(base.read_text(encoding="utf-8"))
    capped = {}
    if isinstance(spec.get("node_kind_net_sims"), dict):
        for k, v in spec["node_kind_net_sims"].items():
            if int(v) > sims:
                capped[f"node_kind_net_sims.{k}"] = [int(v), sims]
                spec["node_kind_net_sims"][k] = sims
    if "r5_net_sims" in spec and int(spec["r5_net_sims"]) > sims:
        capped["r5_net_sims"] = [int(spec["r5_net_sims"]), sims]
        spec["r5_net_sims"] = sims
    out.write_text(json.dumps(spec, indent=2), encoding="utf-8")
    return capped


def run_selfplay(label: str, model: str, args) -> dict:
    run_dir = ROOT / args.out_root / label
    run_dir.mkdir(parents=True, exist_ok=False)  # nie in ein vorhandenes Verzeichnis
    spec_path = run_dir / f"spec_sims{args.sims}.json"
    capped = derived_spec(ROOT / args.spec, args.sims, spec_path)
    cmd = [sys.executable, "-X", "utf8", "-u", "self_play.py", "--mode", "network", "--model", model,
           "--spec", spec_path.relative_to(ROOT).as_posix(), "--sims", str(args.sims),
           "--games", str(args.games), "--version", f"probe-{label}", "--threads", str(args.threads),
           "--chunk", str(args.chunk), "--per-file", str(args.games), "--seed", str(args.seed)]
    env = dict(os.environ)
    env.update({"MOSAIC_DATA_DIR": str(run_dir), "MOSAIC_ENTITY_NATIVE": str(args.native),
                "MOSAIC_R5_NET_SOLVER": "0", "PYTHONIOENCODING": "utf-8"})
    print(f"=== Lauf {label}: {' '.join(cmd)}", flush=True)
    t0 = time.time()
    proc = subprocess.Popen(cmd, cwd=str(ROOT), env=env)
    acct = _JobAccounting(proc)
    rc = proc.wait()
    wall = time.time() - t0
    cpu = acct.cpu_s()
    if rc != 0:
        raise SystemExit(f"ABBRUCH: self_play.py endete mit {rc} (Lauf {label})")
    files = sorted(glob.glob(str(run_dir / "selfplay_*.pkl")))
    recs = []
    for f in files:
        recs.extend(load_records(f))
    stats = count_fields(recs)
    games = len({r.get("game_id") for r in recs if r.get("game_id") is not None})
    print(f"  {label}: {len(files)} Datei(en), {len(recs)} Schritte, {games} Partien (game_id), "
          f"Felder {stats['schritte_mit']}", flush=True)
    return {
        "modell": model,
        "verzeichnis": run_dir.relative_to(ROOT).as_posix(),
        "dateien": [Path(f).relative_to(ROOT).as_posix() for f in files],
        "spec_basis": args.spec, "spec_abgeleitet": spec_path.relative_to(ROOT).as_posix(),
        "spec_gedeckelt": capped,
        "aufruf": cmd[3:],
        "env": {"MOSAIC_ENTITY_NATIVE": str(args.native), "MOSAIC_R5_NET_SOLVER": "0"},
        "partien_game_id": games,
        **stats,
        "laufzeit": {"wanduhr_s": round(wall, 1),
                     "cpu_s": round(cpu[0], 1) if cpu else None,
                     "cpu_s_hinweis": (f"Job-Abrechnung ueber {cpu[1]} Prozesse (self_play.py samt Chunk-Kindern)"
                                       if cpu else f"nicht gemessen: {acct.error}"),
                     "threads": args.threads,
                     "s_je_partie": round(wall / max(1, args.games), 2)},
    }


def count_fields(recs: list) -> dict:
    with_ = {f: sum(1 for r in recs if r.get(f) is not None) for f in FIELDS}
    both = [r for r in recs if r.get("root_margin_mean") is not None and r.get("root_margin_sq_mean") is not None]
    out = {"schritte": len(recs), "schritte_mit": with_,
           "momente_nur_einzeln": sum(1 for r in recs if (r.get("root_margin_mean") is None)
                                      != (r.get("root_margin_sq_mean") is None)),
           "momente_ohne_root_win_p": sum(1 for r in both if r.get("root_win_p") is None),
           "root_win_p_ohne_momente": sum(1 for r in recs if r.get("root_win_p") is not None
                                          and r.get("root_margin_mean") is None)}
    if not both:
        return out
    m1 = [float(r["root_margin_mean"]) for r in both]
    m2 = [float(r["root_margin_sq_mean"]) for r in both]
    neg = [i for i, (a, b) in enumerate(zip(m1, m2)) if b - a * a < -VAR_REL_TOL * max(1.0, b)]
    rng = lambda v: {"min": min(v), "max": max(v), "mittel": sum(v) / len(v)}  # noqa: E731
    out["root_margin_mean"] = rng(m1)
    out["root_margin_sq_mean"] = rng(m2)
    var = [b - a * a for a, b in zip(m1, m2)]
    out["varianz"] = {**rng(var), "negativ_schritte": len(neg), "toleranz_rel": VAR_REL_TOL}
    pairs = [(float(r["root_margin_mean"]), float(r["root_win_p"]) - 0.5) for r in both
             if r.get("root_win_p") is not None]
    if len(pairs) >= 3:
        xs, ys = zip(*pairs)
        mx, my = sum(xs) / len(xs), sum(ys) / len(ys)
        sxy = sum((a - mx) * (b - my) for a, b in pairs)
        sxx = sum((a - mx) ** 2 for a in xs)
        syy = sum((b - my) ** 2 for b in ys)
        corr = sxy / math.sqrt(sxx * syy) if sxx > 0 and syy > 0 else float("nan")
        agree = sum(1 for a, b in pairs if a != 0 and b != 0 and (a > 0) == (b > 0))
        nonzero = sum(1 for a, b in pairs if a != 0 and b != 0)
        out["korrelation_mean_gegen_win_p_minus_halb"] = {
            "n": len(pairs), "pearson": corr, "vorzeichen_gleich": agree, "vorzeichen_n": nonzero,
            "schwelle": CORR_THRESHOLD}
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--moments-model", required=True, help="ONNX mit value_m1/value_m2")
    ap.add_argument("--plain-model", required=True, help="Gegenprobe: ONNX ohne die zwei Ausgaenge")
    ap.add_argument("--spec", default="models/g2-b41s1.spec.json")
    ap.add_argument("--games", type=int, default=4)
    ap.add_argument("--sims", type=int, default=50)
    ap.add_argument("--threads", type=int, default=4)
    ap.add_argument("--chunk", type=int, default=1)
    ap.add_argument("--seed", type=int, default=20279100)
    ap.add_argument("--native", type=int, choices=[0, 1], default=1,
                    help="MOSAIC_ENTITY_NATIVE der Self-Plays (1 = native Inferenz mit Lade-Selbstpruefung)")
    ap.add_argument("--out-root", default="data/probe_margin_moments")
    ap.add_argument("--tag", default="", help="Zusatz an den Laufetiketten (neue Verzeichnisse)")
    ap.add_argument("--out", default="evaluations/artifacts/margin_moments_record_probe.json")
    args = ap.parse_args()
    t_wall, t_cpu = time.time(), time.process_time()
    sfx = f"_{args.tag}" if args.tag else ""
    runs = {
        "moments": run_selfplay(f"moments_native{args.native}{sfx}", args.moments_model, args),
        "plain": run_selfplay(f"plain_native{args.native}{sfx}", args.plain_model, args),
    }
    mo, pl = runs["moments"], runs["plain"]
    corr = (mo.get("korrelation_mean_gegen_win_p_minus_halb") or {}).get("pearson", float("nan"))
    verdict = {
        "momente_lauf_traegt_felder": mo["schritte_mit"]["root_margin_mean"] > 0
        and mo["momente_nur_einzeln"] == 0,
        "varianz_nirgends_negativ": (mo.get("varianz") or {}).get("negativ_schritte", 1) == 0,
        "korrelation_deutlich_positiv": bool(corr == corr and corr > CORR_THRESHOLD),
        "gegenprobe_ohne_felder": pl["schritte_mit"]["root_margin_mean"] == 0
        and pl["schritte_mit"]["root_margin_sq_mean"] == 0,
    }
    verdict["bestanden"] = all(verdict.values())
    for k, v in verdict.items():
        print(f"  {k}: {v}", flush=True)
    wall = time.time() - t_wall
    games = sum(r["partien_game_id"] for r in runs.values())
    cpus = [r["laufzeit"]["cpu_s"] for r in runs.values()]
    out = {
        "auftrag": "PREREG_entity_shared_base_towers.md par.5d, Teil 2: Record-Felder root_margin_mean / "
                   "root_margin_sq_mean Ende zu Ende ueber das installierte Wheel",
        "grundmenge": "alle Schritte (Records) der Self-Play-Dateien je Lauf; Einheit root_margin_mean "
                      "Punkte, root_margin_sq_mean Punkte^2, root_win_p Wahrscheinlichkeit",
        "laeufe": runs,
        "urteil": verdict,
        "laufzeit": {"wanduhr_s": round(wall, 1),
                     "cpu_s": round(sum(cpus) + time.process_time() - t_cpu, 1) if all(c is not None for c in cpus)
                     else None,
                     "threads": args.threads,
                     "s_je_partie": round(wall / max(1, games), 2),
                     "hinweis": "zwei Self-Plays nacheinander plus Auswertung; je Lauf eigener Block in laeufe"},
    }
    (ROOT / args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Probe {'BESTANDEN' if verdict['bestanden'] else 'GERISSEN'}, Artefakt {args.out}", flush=True)
    if not verdict["bestanden"]:
        sys.exit(1)


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
