"""Dashboard-Vergleich aus Referee-Kanten gegen die EINGEFRORENE Tessa (`v35-b16_frozen`).

Anlass (Nutzer 2026-12-20): der Stand g3-b30 gegen Tessa (t106/t107, `PREREG_entity_net_tiling.md` par.4i-h-11)
lief ueber den Referee (`tools/frozen_referee_match.py`), nicht ueber die gepaarte Arena; der Vergleichskasten des
Dashboards las bisher nur `*_vs_tessa_live_*`-Artefakte mit Begleitdateien. Dieser Baustein liest die Summaries
von `tools/probes/referee_arena_summary.py` (`*_vs_v35-b16_frozen_s<seed>_summary.json`, mit Abschnitt `rounds`)
und liefert dieselbe Form wie `generate_dashboard.pool_comparison`, damit das Rendern unveraendert bleibt.

Grundmenge je Seed: die Partien der Summary (Seeds mit beiden Sitzordnungen); Einheit Punkte bzw. Anzahl je
Partie, Runden je Brett und Runde. Seite A ist die Entity-Seite (In-Process), Seite B die eingefrorene Tessa.
"""
from __future__ import annotations

import json
import math
import re
from pathlib import Path

OPPONENT_LABEL = "eingefrorene Tessa (v35-b16_frozen)"
SUMMARY_RE = re.compile(r"^(?:.*_)?(g(\d+)-b(\d+))s(\d)_vs_v35-b16_frozen_s(\d+)_summary\.json$")
ROUND_METRICS = ("net", "tiling_points", "special_points", "penalty", "floor_stones")
# Kennzahlen-Namen der Summary (`anchor_arena._metrics`) -> Namen des Dashboards; ohne Eintrag gleich.
METRIC_NAMES = {"max_hoehe": "spalten_max_hoehe", "teilspalten_ge3": "spalten_ge3",
                "teilspalten_ge4": "spalten_ge4"}


def _rank(model: str) -> tuple[int, int]:
    g = re.match(r"g(\d+)-b(\d+)", model)
    return int(g.group(1)), int(g.group(2))


def find_referee_edge(art_dir: Path) -> dict | None:
    """Neueste Referee-Kante gegen v35-b16_frozen: hoechste (Generation, b-Nummer), alle Seeds dazu."""
    if not art_dir.exists():
        return None
    models: dict[str, list[tuple[int, Path]]] = {}
    for p in art_dir.iterdir():
        m = SUMMARY_RE.match(p.name)
        if m:
            models.setdefault(m.group(1), []).append((int(m.group(4)), p))
    if not models:
        return None
    model = max(models, key=_rank)
    return {"model": model, "summaries": [p for _, p in sorted(models[model])]}


def _wmean(pairs):
    tot = sum(n for n, _, _ in pairs)
    mean = sum(n * m for n, m, _ in pairs) / tot
    se = math.sqrt(sum((n * s) ** 2 for n, _, s in pairs)) / tot
    return tot, mean, se


def pool_referee_edge(edge: dict) -> dict:
    """Seeds n-gewichtet gepoolt, Form wie `generate_dashboard.pool_comparison` (Entity = Seite A)."""
    docs = [json.loads(p.read_text(encoding="utf-8")) for p in edge["summaries"]]
    res = {"model": edge["model"], "opponent": OPPONENT_LABEL,
           "files": [p.name for p in edge["summaries"]], "companions": [],
           "n_games": sum(d["n_games"] for d in docs), "sprt": False, "n_unit": "Partien",
           "source_note": "Referee-Summaries (tools/probes/referee_arena_summary.py)"}
    n, m, se = _wmean([(d["n_games"], d["paired"]["mean"], d["paired"]["se"]) for d in docs])
    res["margin"] = {"n": n, "mean": m, "se": se}

    rounds: dict[str, dict[int, dict]] = {}
    for metric in ROUND_METRICS:
        for r in range(1, 6):
            vals = [(row["n_boards_per_side"], row["mean_a"], row["mean_b"], row["diff_a_minus_b"], row["se"])
                    for d in docs for row in d.get("rounds", {}).get("rows", [])
                    if row["metric"] == metric and row["round"] == r]
            if vals:
                nb = sum(v[0] for v in vals)
                rounds.setdefault(metric, {})[r] = {
                    "n": nb,
                    "entity": sum(v[0] * v[1] for v in vals) / nb,
                    "tessa": sum(v[0] * v[2] for v in vals) / nb,
                    "diff": sum(v[0] * v[3] for v in vals) / nb,
                    "se": math.sqrt(sum((v[0] * v[4]) ** 2 for v in vals)) / nb,
                }
    res["rounds"] = rounds

    def side_means(key_of_doc, rename=lambda k: k, skip=()):
        out: dict[str, float] = {}
        keys = {k for d in docs for k in key_of_doc(d)} - set(skip)
        for k in keys:
            vals = [(d["n_games"], key_of_doc(d)[k], 0.0) for d in docs if k in key_of_doc(d)]
            out[rename(k)] = _wmean(vals)[1]
        return out

    res["cols"] = {
        "entity": side_means(lambda d: d["kennzahlen"][d["side_a"]], lambda k: METRIC_NAMES.get(k, k)),
        "tessa": side_means(lambda d: d["kennzahlen"][d["side_b"]], lambda k: METRIC_NAMES.get(k, k)),
    }
    res["criteria"] = {
        "entity": side_means(lambda d: d["plate_points_mean"][d["side_a"]], skip=("gesamt",)),
        "tessa": side_means(lambda d: d["plate_points_mean"][d["side_b"]], skip=("gesamt",)),
    }
    res["totals"] = {
        "entity": {"platten_summe": side_means(lambda d: d["plate_points_mean"][d["side_a"]]).get("gesamt")},
        "tessa": {"platten_summe": side_means(lambda d: d["plate_points_mean"][d["side_b"]]).get("gesamt")},
    }
    return res


def prefer_referee(gate_model: str | None, edge: dict | None) -> bool:
    """Die Referee-Kante ersetzt den Tessa-Gate, wenn ihr Modell mindestens so neu ist."""
    return edge is not None and (gate_model is None or _rank(edge["model"]) >= _rank(gate_model))
