"""Auslastung des Entity-Netzes je Schicht und Runde (Diagnose, ohne Training).

PREREG_entity_capacity_probe.md par.1, Absatz "Auslastungssonde des Entity-Netzes". Frage: traegt das Netz
(d_model 48, 2 Bloecke, 4 Koepfe; Groesse gesetzt als Abgleich zu Tessa,
PREREG_entity_attention_architecture.md:332-333) ungenutzte Kapazitaet? Nutzniesser: die Folgefragen
"zwei Tuerme mit halber Breite" und "kleinere Netze je Runde".

Vorhanden und warum nicht ausreichend: `MosaicEntityNet.analyze_capacity` (neural_net.py) misst nur
Flach-Zweig und Fusion, ohne Token-Rumpf, ohne Rang und ohne Rundentrennung; train.py Schritt 5b liest
dort `eff_rank`, den die Entity-Fassung nicht liefert (HERLEITUNG: der Schritt endet fuer Entity-Netze
in "Auslastungsanalyse uebersprungen"). Diese Sonde rechnet dieselbe Entropie-Rangformel mit (Feld
`eff_rank_sv`), damit die Zahlen vergleichbar bleiben.

Je Checkpoint:
1. Parameter je Baugruppe (Gleitkomma-Parameter, ohne Puffer).
2. Je Schicht und Runde R1-R5 (und gesamt), auf festen Val-Zeilen (je Runde hoechstens
   `--rows-per-round`, Seed fest, fuer alle Checkpoints dieselben Zeilen):
   tote Einheiten (nur ReLU: in keiner Zeile > 1e-6), nahezu konstante Einheiten (Standardabweichung
   unter 1e-3 mal Median der Standardabweichungen der Schicht), Teilnahmequote
   PR = (Summe lambda)^2 / Summe lambda^2 der Kovarianz, Zahl der Hauptkomponenten fuer 90 und 99 %
   Varianz, Entropie-Rang wie analyze_capacity.
   Schichten: Eingang des Rumpfs (Einbettung plus Position), Ausgang jedes Blocks und Abschluss-LN
   (Einheit = Merkmal, Stichprobe = Token, also Zeilen x 36), FFN-Mitte (ReLU, je Token), der
   abgeflachte Rumpf-Ausgang (36 x d, Stichprobe = Zeile), Flach-Zweig, Fusion 1 und 2, versteckte
   ReLU-Schicht von Policy-, Wert-, Punkte- und Rundenkoepfen (Stichprobe = Zeile).
Die Kovarianz wird gestreamt (Summen in float64), Speicher je Schicht k x k.

Umgebung und Val-Datensatz wie `tools/checkpoint_val_eval.py` (Umgebung aus `--train-manifest`, Cache
ueber den Namen, Abbruch ohne Cache).

Aufruf (exklusiv; Dauer ungemessen):
    python -X utf8 -u tools/probes/entity_capacity_probe.py \\
        --checkpoints models/alphazero_g2-b25s1_p_ep2.pth models/alphazero_g2-b25s1_p_ep7.pth ...
"""
from __future__ import annotations

import argparse
import json
import math
import os
import sys
import time
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
sys.path.insert(0, str(ROOT / "tools"))

import numpy as np  # noqa: E402

DEAD_EPS = 1e-6
CONST_REL = 1e-3
ROUNDS = (1, 2, 3, 4, 5)
DEFAULT_VAL_LIST = "data/window_entity_g1_k12_val.txt"
DEFAULT_ENV = "tools/chains/entity_g2_tessa_val_eval_env.json"


class CovAccumulator:
    """Gestreamte Momente einer Schicht: Zeilenzahl, Summe, Summe der aeusseren Produkte, Maximum je
    Einheit. Alles float64."""

    def __init__(self, k: int):
        self.k = k
        self.n = 0
        self.s = np.zeros(k, np.float64)
        self.ss = np.zeros((k, k), np.float64)
        self.mx = np.full(k, -np.inf, np.float64)

    def add(self, x: np.ndarray) -> None:
        x = np.asarray(x, np.float64).reshape(-1, self.k)
        if x.shape[0] == 0:
            return
        self.n += x.shape[0]
        self.s += x.sum(axis=0)
        self.ss += x.T @ x
        self.mx = np.maximum(self.mx, x.max(axis=0))

    def merge(self, other: "CovAccumulator") -> None:
        self.n += other.n
        self.s += other.s
        self.ss += other.ss
        self.mx = np.maximum(self.mx, other.mx)


def layer_metrics(acc: CovAccumulator, is_relu: bool) -> dict:
    """Kennzahlen aus den Momenten. Grundmenge: die `acc.n` Stichproben; Einheit je Feld im Namen."""
    k = acc.k
    if acc.n < 2:
        return {"n_samples": acc.n, "n_units": k, "fehler": "zu wenige Stichproben"}
    mean = acc.s / acc.n
    cov = acc.ss / acc.n - np.outer(mean, mean)
    cov = (cov + cov.T) / 2
    var = np.clip(np.diag(cov), 0.0, None)
    std = np.sqrt(var)
    positive = std[std > 0]
    med = float(np.median(positive)) if positive.size else 0.0
    near_const = int(np.sum(std <= CONST_REL * med)) if med > 0 else k
    lam = np.clip(np.linalg.eigvalsh(cov)[::-1], 0.0, None)
    total = float(lam.sum())
    out = {"n_samples": int(acc.n), "n_units": k,
           "dead": int(np.sum(acc.mx <= DEAD_EPS)) if is_relu else None,
           "near_constant": near_const}
    if total <= 0:
        out.update({"participation_ratio": 0.0, "n_pc_90": 0, "n_pc_99": 0, "eff_rank_sv": 0.0})
    else:
        cum = np.cumsum(lam) / total
        sv = np.sqrt(lam[lam > 1e-12 * lam[0]])
        p = sv / sv.sum()
        out.update({
            "participation_ratio": float(total ** 2 / float(np.sum(lam ** 2))),
            "n_pc_90": int(np.searchsorted(cum, 0.90) + 1),
            "n_pc_99": int(np.searchsorted(cum, 0.99) + 1),
            "eff_rank_sv": float(math.exp(-float(np.sum(p * np.log(p))))),
        })
    for f in ("dead", "near_constant", "participation_ratio", "n_pc_90", "n_pc_99", "eff_rank_sv"):
        v = out.get(f)
        if v is not None:
            out[f + "_frac"] = float(v) / k
    return out


def parameter_groups(model) -> dict:
    """Gleitkomma-Parameter je Baugruppe (Puffer nicht gezaehlt)."""
    groups: dict[str, int] = {}
    for name, p in model.named_parameters():
        parts = name.split(".")
        if parts[0] == "conv":
            if parts[1] == "blocks":
                g = f"trunk.block{parts[2]}"
            elif parts[1] in ("embed", "pos"):
                g = "trunk.embed_pos"
            else:
                g = f"trunk.{parts[1]}"
        else:
            g = parts[0]
        groups[g] = groups.get(g, 0) + int(p.numel())
    groups["total"] = sum(v for k, v in groups.items())
    return groups


def capture_specs(model) -> list[tuple[str, object, str, bool]]:
    """(Schichtname, Modul, Art, ist_relu). Art: 'out' = Ausgang, 'in' = Eingang des Moduls,
    'trunk_flat' = Ausgang der Abschluss-LN abgeflacht je Zeile."""
    import torch.nn as nn
    specs = [("trunk.input", model.conv.blocks[0], "in", False)]
    for i, blk in enumerate(model.conv.blocks):
        specs.append((f"trunk.block{i}.ffn_hidden", blk.ffn[1], "out", True))
        specs.append((f"trunk.block{i}.out", blk, "out", False))
    specs.append(("trunk.norm", model.conv.norm, "out", False))
    specs.append(("trunk.flat", model.conv.norm, "trunk_flat", False))
    for prefix in ("flat_branch", "fusion", "policy_head", "value_head", "points_head", "opp_points_head"):
        mod = getattr(model, prefix, None)
        if mod is None:
            continue
        relus = [(i, m) for i, m in enumerate(mod) if isinstance(m, nn.ReLU)]
        for j, (i, m) in enumerate(relus):
            label = f"{prefix}.relu{j + 1}" if len(relus) > 1 else f"{prefix}.relu"
            specs.append((label, m, "out", True))
    for b, head in enumerate(getattr(model, "margin_round_heads", None) or []):
        for i, m in enumerate(head):
            if isinstance(m, nn.ReLU):
                specs.append((f"round_block{b + 1}.relu", m, "out", True))
    return specs


class ActivationRecorder:
    """Haengt Hooks an die Schichten von `capture_specs` und sammelt je Schicht und Runde die Momente.
    Die Runde der laufenden Zeilen setzt der Aufrufer vor jedem Vorwaertslauf (`set_rounds`)."""

    def __init__(self, model):
        self.specs = capture_specs(model)
        self.acc: dict[str, dict[int, CovAccumulator]] = {}
        self.relu = {name: is_relu for name, _m, _kind, is_relu in self.specs}
        self.rounds = None
        self.handles = []
        for name, mod, kind, _r in self.specs:
            if kind == "in":
                self.handles.append(mod.register_forward_pre_hook(self._pre_hook(name)))
            else:
                self.handles.append(mod.register_forward_hook(self._hook(name, kind)))

    def set_rounds(self, rounds: np.ndarray) -> None:
        self.rounds = np.asarray(rounds).reshape(-1)

    def _record(self, name: str, t, kind: str) -> None:
        a = t.detach().float().cpu().numpy()
        b = a.shape[0]
        if kind == "trunk_flat":
            a = a.reshape(b, -1)
        per_row = a.reshape(b, -1, a.shape[-1]) if kind != "trunk_flat" else a.reshape(b, 1, -1)
        k = per_row.shape[-1]
        layer = self.acc.setdefault(name, {})
        for r in ROUNDS:
            sel = self.rounds == r
            if not sel.any():
                continue
            layer.setdefault(r, CovAccumulator(k)).add(per_row[sel].reshape(-1, k))

    def _hook(self, name, kind):
        def fn(_mod, _inp, out):
            self._record(name, out, kind)
        return fn

    def _pre_hook(self, name):
        def fn(_mod, inp):
            self._record(name, inp[0], "in")
        return fn

    def remove(self) -> None:
        for h in self.handles:
            h.remove()

    def metrics(self) -> dict:
        out = {}
        for name, by_round in self.acc.items():
            res = {f"R{r}": layer_metrics(a, self.relu[name]) for r, a in sorted(by_round.items())}
            if by_round:
                k = next(iter(by_round.values())).k
                total = CovAccumulator(k)
                for a in by_round.values():
                    total.merge(a)
                res["all_rounds"] = layer_metrics(total, self.relu[name])
            out[name] = res
        return out


def sample_rows(rounds: np.ndarray, per_round: int, seed: int) -> tuple[np.ndarray, dict]:
    """Je Runde 1-5 hoechstens `per_round` Zeilen, gleichverteilt ohne Zuruecklegen, sortiert."""
    rng = np.random.default_rng(seed)
    picked, counts = [], {}
    for r in ROUNDS:
        idx = np.flatnonzero(rounds == r)
        take = idx if idx.size <= per_round else rng.choice(idx, size=per_round, replace=False)
        picked.append(np.sort(take))
        counts[f"R{r}"] = {"verfuegbar": int(idx.size), "gezogen": int(take.size)}
    counts["ausserhalb_R1_R5"] = int(np.sum(~np.isin(rounds, ROUNDS)))
    return np.sort(np.concatenate(picked)), counts


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--checkpoints", nargs="+", required=True)
    ap.add_argument("--val-list", default=DEFAULT_VAL_LIST)
    ap.add_argument("--train-manifest", default=DEFAULT_ENV,
                    help="Quelle der MOSAIC_*-Umgebung (wie checkpoint_val_eval.py)")
    ap.add_argument("--rows-per-round", type=int, default=4000)
    ap.add_argument("--seed", type=int, default=20261204)
    ap.add_argument("--batch-size", type=int, default=512)
    ap.add_argument("--device", default=None, choices=["cuda", "cpu"])
    ap.add_argument("--threads", type=int, default=None)
    ap.add_argument("--out", default="evaluations/artifacts/entity_capacity_probe.json")
    args = ap.parse_args()
    t_wall0, t_cpu0 = time.monotonic(), time.process_time()

    # 1. Umgebung VOR jedem Projekt-Import (Bauform checkpoint_val_eval.py)
    from checkpoint_val_eval import read_list, resolve_env_and_recipe
    env_report, recipe, recipe_source, _manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=args.train_manifest, margin_fields=False))
    data_encoder = "2d" if recipe["encoder"] == "entity" else recipe["encoder"]

    import glob
    import torch
    import corpus_dataset
    from config import DATA_DIR
    from neural_net import build_model_from_checkpoint, unpack_planes_batch
    from runtime_block import laufzeit_block

    if args.threads:
        torch.set_num_threads(args.threads)
    device = torch.device(args.device or ("cuda" if torch.cuda.is_available() else "cpu"))

    # 2. Val-Datensatz wie checkpoint_val_eval.py (Cache ueber den Namen, kein Neubau)
    wanted = read_list(args.val_list)
    have = {os.path.basename(f): f for f in glob.glob(str(DATA_DIR / "*.pkl"))}
    missing = [n for n in wanted if n not in have]
    if missing:
        raise SystemExit(f"ABBRUCH: {len(missing)} Val-Dateien fehlen in data/, z.B. {missing[:3]}")
    val_files = sorted(have[n] for n in wanted)
    wk = corpus_dataset.window_cache_key(
        str(DATA_DIR), val_files, value_target_variant=recipe["value_target_variant"],
        encoder=data_encoder, conjunction_head=bool(recipe.get("conjunction_head", False)),
        moon_target_source=recipe["moon_target_source"])
    cache_path = DATA_DIR / f".cache_{wk.key}.h5"
    if not cache_path.exists():
        raise SystemExit(f"ABBRUCH: Val-Cache {cache_path.name} fehlt (Umgebung weicht ab?); kein Neubau")
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                      value_target_variant=recipe["value_target_variant"],
                                      encoder=data_encoder,
                                      conjunction_head=bool(recipe.get("conjunction_head", False)),
                                      moon_target_source=recipe["moon_target_source"])
    all_rounds = ds.rounds.numpy().astype(int).reshape(-1)
    rows, counts = sample_rows(all_rounds, args.rows_per_round, args.seed)
    print(f"Val: {len(val_files)} Dateien, {len(ds):,} Zeilen, gezogen {rows.size:,} ({counts}), "
          f"Geraet {device.type}", flush=True)

    results = []
    for ci, cp in enumerate(args.checkpoints, 1):
        t_c0 = time.monotonic()
        print(f"[{ci}/{len(args.checkpoints)}] {cp}", flush=True)
        ckpt = torch.load(str(ROOT / cp), map_location="cpu", weights_only=False)
        model, _enc = build_model_from_checkpoint(ckpt)
        if not hasattr(model.conv, "blocks"):
            raise SystemExit(f"ABBRUCH: {cp} ist kein Entity-Netz")
        model.to(device).eval()
        rec = ActivationRecorder(model)
        n_batches = math.ceil(rows.size / args.batch_size)
        with torch.no_grad():
            for bi in range(n_batches):
                idx = torch.as_tensor(rows[bi * args.batch_size:(bi + 1) * args.batch_size], dtype=torch.long)
                batch = ds.get_batch(idx)
                planes, states = batch[0], batch[1]
                if ds.bitpacked:
                    planes = unpack_planes_batch(planes)
                rec.set_rounds(all_rounds[idx.numpy()])
                model(planes.to(device).float(), states.to(device).float())
                if (bi + 1) % 10 == 0 or bi + 1 == n_batches:
                    print(f"  Batch {bi + 1}/{n_batches}", flush=True)
        rec.remove()
        metrics = rec.metrics()
        params = parameter_groups(model)
        results.append({"checkpoint": cp, "version": ckpt.get("version"), "epochs": ckpt.get("epochs"),
                        "parameter": params, "schichten": metrics,
                        "sekunden": round(time.monotonic() - t_c0, 1)})
        for name in ("trunk.flat", "fusion.relu1", "fusion.relu2", "value_head.relu", "policy_head.relu"):
            m = metrics.get(name, {}).get("all_rounds")
            if m and "participation_ratio" in m:
                print(f"  {name}: Einheiten {m['n_units']}, tot {m['dead']}, PR {m['participation_ratio']:.1f}, "
                      f"PC90 {m['n_pc_90']}, PC99 {m['n_pc_99']}", flush=True)
        print(f"  Parameter gesamt {params['total']:,}", flush=True)

    out = {
        "auftrag": "PREREG_entity_capacity_probe.md par.1, Auslastungssonde des Entity-Netzes (Diagnose)",
        "val": {"liste": args.val_list, "dateien": len(val_files), "zeilen_gesamt": len(ds),
                "cache": cache_path.name, "zeilen_je_runde": counts, "seed": args.seed},
        "umgebung": {"quelle": recipe_source, **env_report},
        "grundmenge": "gezogene Val-Zeilen je Runde (Runde aus ds.rounds); Token-Schichten zaehlen "
                      "Zeilen x 36 Token als Stichproben, alle anderen Zeilen",
        "einheit": "dead/near_constant: Zahl der Einheiten; participation_ratio, n_pc_90/99, eff_rank_sv: "
                   "Dimensionen; *_frac: Anteil an n_units",
        "schwellen": {"dead_eps": DEAD_EPS, "near_constant_rel_to_median_std": CONST_REL},
        "ergebnisse": results,
        "laufzeit": laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=torch.get_num_threads()),
    }
    Path(ROOT / args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    os.chdir(ROOT)
    sys.exit(main())
