# -*- coding: utf-8 -*-
"""Chip-Punkte-Zerlegung: Tiling-Punkte je Brett und Runde gegen Chip-Komplettierungen.

Quelle: [tiling_s0]-Zeile (r<n>:points,chip_steps,chips_spent,chips_held,...), Brett->Modell ueber side_names.
Grundmenge: Brett-Runden je Modell. Einheit: Tiling-Punkte der Runde.
Steigung = Punkte je Chip-Komplettierung, innerhalb Brett (Brett-Mittel abgezogen), je Rundengruppe.
BESCHREIBEND, nicht kausal: wer Chips einsetzt, hat meist auch das vollere Brett (PREREG_entity_net_tiling.md
par.4i-h-6). Die Steigung ueber R1-5 vermischt den Rundenanstieg; tragend ist der Vergleich k=1 gegen k=0 je Runde.

Aufruf (aus dem Repo-Wurzelverzeichnis):
    python -X utf8 tools/probes/chip_round_points.py
"""
import json, re, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from analyze_game_log import ROUND_PREFIX  # noqa

S0_ROUND = re.compile(r"\br(?P<r>\d+):(?P<vals>[-\d,]+)")
S0_BOARD = re.compile(r"\bp(?P<p>[01]) s0=(?P<flag>[01]) (?P<rest>.*?)(?= \| p[01] s0=|$)")


def parse(text):
    body = text.split("[tiling_s0]", 1)[1]
    out = {}
    for mb in S0_BOARD.finditer(body):
        out[int(mb.group("p"))] = {int(m.group("r")): [int(v) for v in m.group("vals").split(",")]
                                   for m in S0_ROUND.finditer(mb.group("rest"))}
    return out


def collect(path):
    a = json.load(open(path, encoding="utf-8"))
    rows = []  # (model, board_id, round, points, chip_steps, spent, final_score)
    for gi, g in enumerate(a["games"]):
        sn = g.get("side_names")
        if not (isinstance(sn, list) and len(sn) == 2):
            continue
        s0 = None
        for raw in g.get("log") or []:
            m = ROUND_PREFIX.match(raw)
            text = m.group(2) if m else raw
            if "[tiling_s0]" in text:
                s0 = parse(text)
        if not s0:
            continue
        sc = g.get("scores")
        for b in (0, 1):
            for r, v in s0.get(b, {}).items():
                rows.append((sn[b], f"{path.name}:{gi}:{b}", r, v[0], v[1], v[2],
                             sc[b] if isinstance(sc, list) else None))
    return rows


def slope(pairs):
    n = len(pairs)
    if n < 3:
        return float("nan"), n
    mx = sum(x for x, _ in pairs) / n
    my = sum(y for _, y in pairs) / n
    sxx = sum((x - mx) ** 2 for x, _ in pairs)
    sxy = sum((x - mx) * (y - my) for x, y in pairs)
    return (sxy / sxx if sxx else float("nan")), n


def report(rows, label):
    print(f"\n=== {label} ===")
    models = sorted({r[0] for r in rows})
    for mod in models:
        rs = [r for r in rows if r[0] == mod]
        boards = {}
        for r in rs:
            boards.setdefault(r[1], []).append(r)
        print(f"-- {mod}: {len(boards)} Bretter")
        for grp, rset in (("R1-4", (1, 2, 3, 4)), ("R5", (5,)), ("R1-5", (1, 2, 3, 4, 5))):
            # innerhalb Brett: Abweichung vom Brett-Mittel ueber die Gruppe
            pairs = []
            for b, br in boards.items():
                sel = [x for x in br if x[2] in rset]
                if len(sel) < 2:
                    continue
                mx = sum(x[4] for x in sel) / len(sel)
                my = sum(x[3] for x in sel) / len(sel)
                pairs += [(x[4] - mx, x[3] - my) for x in sel]
            s_w, n_w = slope(pairs)
            raw = [(x[4], x[3]) for x in rs if x[2] in rset]
            s_r, n_r = slope(raw)
            comp = sum(x[4] for x in rs if x[2] in rset) / max(1, len(boards))
            pts = sum(x[3] for x in rs if x[2] in rset) / max(1, len(boards))
            print(f"   {grp}: Kompl./Brett {comp:.2f}, Tiling-Pkt/Brett {pts:.1f}, "
                  f"Steigung roh {s_r:.2f} (n {n_r}), innerhalb Brett {s_w:.2f} (n {n_w})")
        for r in (1, 2, 3, 4, 5):
            sel = [x for x in rs if x[2] == r]
            by_k = {}
            for x in sel:
                by_k.setdefault(min(x[4], 3), []).append(x[3])
            print(f"   R{r}: " + ", ".join(f"k={k}{'+' if k == 3 else ''}: {sum(v)/len(v):.1f} Pkt (n {len(v)})"
                                         for k, v in sorted(by_k.items())))


if __name__ == "__main__":
    art = Path(__file__).resolve().parents[2] / "evaluations" / "artifacts"
    sets = {
        "g3-b06 gegen Tessa (t78+t79)": ["g3_b06_tessa_t78_g3-b06s1_vs_tessa_live_s20261397_fixed200.json"],
        "g3-b18 gegen g3-b06 (t81)": ["g3_b18_t81_p2_g3-b18s1_vs_g3-b06s1_s20261399_fixed200.json"],
    }
    for f in art.glob("g3_b06_tessa_t79_*_fixed200.json"):
        sets["g3-b06 gegen Tessa (t78+t79)"].append(f.name)
    for f in art.glob("g3_b18_t82_*_fixed200.json"):
        sets["g3-b18 gegen g3-b06 (t81)"].append(f.name)
    for label, files in sets.items():
        rows = []
        for fn in files:
            rows += collect(art / fn)
        report(rows, label + " | Dateien: " + ", ".join(files))
