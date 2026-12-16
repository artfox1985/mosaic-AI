# -*- coding: utf-8 -*-
"""tools/probes/search_decision_regret.py -- K8c Tessa-Regret der Suchentscheidung.

Vorregistriert: `evaluations/PREREG_entity_value_metric_validation.md` par.6c. Eingang sind
K8a-Artefakte (`tools/probes/value_tower_move_divergence.py`): je Stellung der Zug der
Arena-Suche mit Netz A, mit Netz B und mit Netz A unter einem zweiten Such-Seed. K8c gibt diesen
Entscheiden eine RICHTUNG, ohne eine einzige Partie zu spielen: jeder Val-Record traegt Tessas
eigene Suche an der Stellung (`policy`, `root_child_q`; completed-Q je Wurzelkind, Skala 0 bis 1
aus Sicht des Ziehenden, gleiche Reihenfolge wie `policy`, net_mcts.rs `root_completed_q_raw`).

Kennzahl je Stellung und Arm: g = max Q_Tessa - Q_Tessa(gewaehlter Zug). K8c(Arm) = Mittel von g.
Paar: D = K8c(B) - K8c(A); D > 0 heisst, B entscheidet nach Tessas Urteil schlechter. Kontrolle:
C = K8c(A, Such-Seed 2) - K8c(A, Such-Seed 1), Erwartung 0. SE mit Partie als Block.

Grundmenge: K8a-Stellungen in der HAUPTSTUFE mit `root_child_q`. Ausgeschlossen werden
Stellungen ohne `root_child_q` und Stellungen, an denen ein Entscheid nicht in Tessas Liste
steht (Unterstufen Stapel / Mond / Rueckgabe: die K8a-Engine entscheidet dort die Hauptstufe
neu). Einheit: Tessa-Suchwert, Siegwahrscheinlichkeits-Punkte je Entscheid.

Zuordnung Entscheid -> Tessas Liste: Port von `self_play::action_to_env_dict`
(engine/src/self_play.rs:330-422) fuer die fuenf Zugtypen, die K8a liefert; `moon_order` zaehlt
nicht (dieselbe Aktions-ID). Ein Stapelzug (`dome_stack`) wird dem ersten Schritt
`dome_stack_peek` zugeordnet.

Unbesuchte Wurzelkinder tragen `v_mix` statt eines eigenen Werts; sie sind im Record nicht
markiert. Naeherung: ein Q, das mindestens ein zweites Kind bitgleich traegt, gilt als `v_mix`.

Die Standard-Kennzahlen (CLAUDE.md) setzen gespielte Partien voraus; hier gibt es nur Entscheide.
Mitgefuehrt wird das Zugziel-Profil je Arm (Strafleiste, Reihe 1-3, Reihe 4-6, Kuppel, Chip);
Spalten, Plattenpunkte, eigene Punkte und Margin entfallen.

Aufruf:
  python -u tools/probes/search_decision_regret.py \
      --k8a evaluations/artifacts/value_move_divergence_*.json \
      --out evaluations/artifacts/search_decision_regret.json
"""
from __future__ import annotations

import argparse
import glob
import json
import random
import sys
import time
from collections import Counter, defaultdict
from datetime import datetime
from pathlib import Path

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from value_tower_move_divergence import action_without_moon_order, block_mean, canonical_action  # noqa: E402

PREREG = "PREREG_entity_value_metric_validation.md par.6c (K8c Tessa-Regret der Suchentscheidung)"
ROUNDS = (1, 2, 3, 4, 5)
ARMS = ("a", "b", "a2")
PERMUTATIONS = 100_000
PERMUTATION_SEED = 20261213
# Arena-Margin B minus A in Punkten je Partie und ihr z auf Block-Ebene, je Paar-Seed mit
# K8a-Artefakt. Fundstellen: par.6c derselben Prereg (dort mit Verweis je Zeile).
ARENA_REFERENCE = {
    "w1_s1": (-17.29, -21.7), "w1_s2": (-16.12, -19.8),
    "w4_s1": (-5.40, -5.03), "w4_s2": (0.47, 0.49),
    "t5_s1": (1.88, 2.38), "t5_s2": (1.17, 1.08),
    "t6_s1": (-2.03, -2.26), "t6_s2": (-1.00, -1.16),
    "t7_s1": (0.66, 0.75), "t7_s2": (1.09, 0.94),
    "t17_s1": (0.13, 0.16), "t17_s2": (2.55, 3.58),
    "t18_s3": (2.17, 2.34),
}
DECIDED_Z = 2.0
CONTRAST_PAIR = ("w4_s1", "w4_s2")


# ---------------------------------------------------------------------------
# Reine Bausteine (Tests in tools/tests/test_search_decision_regret.py)
# ---------------------------------------------------------------------------

def factory_position(factories: list[dict], factory_id) -> int | None:
    for i, f in enumerate(factories):
        if f.get("id") == factory_id:
            return i
    return None


def decision_to_env_action(decision: dict, factories: list[dict], dome_display: list[dict]) -> dict | None:
    """Engine-Zug (Feld `decision` aus K8a) -> agent_env-Dict ohne `moon_order`, wie es in
    `policy[].action` steht. None, wenn der Typ nicht abbildbar ist."""
    kind = decision.get("type")
    if kind == "stone":
        source, fid = decision.get("source"), decision.get("factory_id")
        if source == "LARGE_FACTORY_SUN":
            index = 4
        elif source in ("SMALL_FACTORY_MOON", "LARGE_FACTORY_MOON"):
            index = 5 if fid is None else factory_position(factories, fid)
        else:
            index = 0 if fid is None else factory_position(factories, fid)
        if index is None:
            return None
        return {"type": "stone", "factory_index": index, "color": decision["color"], "row": decision["row"]}
    if kind == "dome_display":
        ids = [t.get("id") for t in dome_display]
        if decision.get("tile_id") not in ids:
            return None
        return {"type": "choose_dome_slot", "display_index": ids.index(decision["tile_id"]),
                "slot_row": decision["slot_row"], "slot_col": decision["slot_col"]}
    if kind == "bonus_chip":
        index = factory_position(factories, decision.get("factory_id"))
        return None if index is None else {"type": "bonus_chip", "factory_index": index}
    if kind in ("dome_stack", "dome_stack_peek"):
        return {"type": "dome_stack_peek"}
    return None


def judge_table(policy: list[dict], root_child_q: list[float]) -> dict[str, float]:
    """Tessas Q je Aktion, Schluessel = kanonische Aktion ohne `moon_order`."""
    return {canonical_action(action_without_moon_order(e["action"])): float(q)
            for e, q in zip(policy, root_child_q)}


def repeated_values(values: list[float]) -> set[float]:
    """Werte, die mindestens zweimal bitgleich vorkommen (Naeherung fuer `v_mix`)."""
    return {v for v, n in Counter(values).items() if n >= 2}


def score_decision(decision: dict, fields: dict) -> dict | None:
    """Regret eines Entscheids gegen Tessas Suche. None, wenn der Zug nicht in Tessas Liste steht."""
    q = fields.get("root_child_q")
    if not q:
        return None
    env = decision_to_env_action(decision, fields["factories"], fields["dome_display"])
    if env is None:
        return None
    table = judge_table(fields["policy"], q)
    key = canonical_action(env)
    if key not in table:
        return None
    best, own = max(q), table[key]
    return {"regret": best - own, "on_best": own >= best, "on_repeated_value": own in repeated_values(q)}


def target_class(decision: dict) -> str:
    kind = decision.get("type")
    if kind == "stone":
        row = decision.get("row")
        if row is None or row < 0:
            return "strafleiste"
        return "reihe_1_3" if row <= 2 else "reihe_4_6"
    if kind in ("dome_display", "dome_stack", "dome_stack_peek"):
        return "kuppel"
    return "chip" if kind == "bonus_chip" else "sonstige"


def evaluate_artifact(k8a_rows: list[dict], positions: dict) -> tuple[list[dict], dict]:
    """Je K8a-Stellung die drei Regrets; dazu die Ausschluesse nach Grund und Knotenart."""
    rows, excluded = [], Counter()
    for r in k8a_rows:
        fields = positions[r["pos"]]
        if not fields.get("root_child_q"):
            excluded["ohne_root_child_q"] += 1
            continue
        scores = {arm: score_decision(r["decision"][arm], fields) for arm in ARMS}
        if any(s is None for s in scores.values()):
            excluded[f"nicht_in_tessas_liste:{r.get('node_kind')}"] += 1
            continue
        rows.append({"pos": r["pos"], "round": r["round"], "game_id": r["game_id"], "node_kind": r.get("node_kind"),
                     "regret": {arm: scores[arm]["regret"] for arm in ARMS},
                     "on_best": {arm: scores[arm]["on_best"] for arm in ARMS},
                     "on_repeated_value": {arm: scores[arm]["on_repeated_value"] for arm in ARMS},
                     "target": {arm: target_class(r["decision"][arm]) for arm in ARMS}})
    return rows, dict(excluded)


def _with_z(cell: dict) -> dict:
    cell["z"] = cell["mittel"] / cell["se"] if cell["mittel"] is not None and cell["se"] else None
    return cell


def summarize_rows(rows: list[dict]) -> dict:
    """K8c je Arm, D = b - a und Kontrolle C = a2 - a, je Runde und gesamt (Block = Partie)."""
    out = {}
    groups = {f"R{r}": [x for x in rows if x["round"] == r] for r in ROUNDS}
    groups["gesamt"] = rows
    for key, rs in groups.items():
        blocks = [x["game_id"] for x in rs]
        cell = {"n_stellungen": len(rs), "n_partien": len(set(blocks))}
        for arm in ARMS:
            cell[f"k8c_{arm}"] = block_mean([x["regret"][arm] for x in rs], blocks)
            cell[f"anteil_bester_zug_{arm}"] = block_mean([float(x["on_best"][arm]) for x in rs], blocks)["mittel"]
            cell[f"anteil_v_mix_{arm}"] = block_mean([float(x["on_repeated_value"][arm]) for x in rs], blocks)["mittel"]
            n = len(rs)
            cell[f"zugziel_{arm}"] = {k: v / n for k, v in sorted(Counter(x["target"][arm] for x in rs).items())} if n else {}
        cell["d_b_minus_a"] = _with_z(block_mean([x["regret"]["b"] - x["regret"]["a"] for x in rs], blocks))
        cell["kontrolle_a2_minus_a"] = _with_z(block_mean([x["regret"]["a2"] - x["regret"]["a"] for x in rs], blocks))
        out[key] = cell
    return out


def contrast(rows_first: list[dict], rows_second: list[dict]) -> dict:
    """D(erstes Artefakt) - D(zweites), gepaart ueber dieselben Stellungen, Block = Partie."""
    second = {x["pos"]: x for x in rows_second}
    values, blocks = [], []
    for x in rows_first:
        y = second.get(x["pos"])
        if y is None:
            continue
        values.append((x["regret"]["b"] - x["regret"]["a"]) - (y["regret"]["b"] - y["regret"]["a"]))
        blocks.append(x["game_id"])
    return _with_z(block_mean(values, blocks))


def _ranks(xs: list[float]) -> list[float]:
    order = sorted(range(len(xs)), key=lambda i: xs[i])
    ranks = [0.0] * len(xs)
    i = 0
    while i < len(order):
        j = i
        while j + 1 < len(order) and xs[order[j + 1]] == xs[order[i]]:
            j += 1
        for k in range(i, j + 1):
            ranks[order[k]] = (i + j) / 2 + 1
        i = j + 1
    return ranks


def spearman(xs: list[float], ys: list[float]) -> float | None:
    n = len(xs)
    if n < 3:
        return None
    rx, ry = _ranks(xs), _ranks(ys)
    mx, my = sum(rx) / n, sum(ry) / n
    sxy = sum((a - mx) * (b - my) for a, b in zip(rx, ry))
    sxx = sum((a - mx) ** 2 for a in rx)
    syy = sum((b - my) ** 2 for b in ry)
    return sxy / (sxx * syy) ** 0.5 if sxx > 0 and syy > 0 else None


def permutation_p_negative(xs: list[float], ys: list[float], n_perm: int = PERMUTATIONS,
                           seed: int = PERMUTATION_SEED) -> float | None:
    """Einseitiges p fuer "Rangkorrelation so negativ wie beobachtet oder negativer"."""
    observed = spearman(xs, ys)
    if observed is None:
        return None
    rng = random.Random(seed)
    shuffled, hits = list(ys), 0
    for _ in range(n_perm):
        rng.shuffle(shuffled)
        rho = spearman(xs, shuffled)
        if rho is not None and rho <= observed + 1e-12:
            hits += 1
    return (hits + 1) / (n_perm + 1)


def check_rule(per_artifact: dict, w4_contrast: dict | None, n_perm: int = PERMUTATIONS) -> dict:
    """Pruefregel par.6c, Punkte 1 bis 4, auf den Gesamt-Zellen der Artefakte."""
    controls = {tag: v["gesamt"]["kontrolle_a2_minus_a"]["z"] for tag, v in per_artifact.items()}
    # z None = Differenz an jeder Stellung gleich (SE 0), also kein Ausschlag.
    quiet = sum(1 for z in controls.values() if z is None or abs(z) < 2.0)
    table, d_values, margins = [], [], []
    for tag, (margin, arena_z) in ARENA_REFERENCE.items():
        if tag not in per_artifact:
            continue
        d = per_artifact[tag]["gesamt"]["d_b_minus_a"]
        decided = abs(arena_z) >= DECIDED_Z
        sign_ok = d["mittel"] is not None and d["mittel"] * margin < 0
        table.append({"paar_seed": tag, "arena_margin_b_minus_a": margin, "arena_z": arena_z, "entschieden": decided,
                      "d": d["mittel"], "d_se": d["se"], "d_z": d["z"], "vorzeichen_passt": sign_ok})
        d_values.append(d["mittel"])
        margins.append(margin)
    decided_rows = [t for t in table if t["entschieden"]]
    matches = sum(1 for t in decided_rows if t["vorzeichen_passt"])
    small = [(t["d"], t["arena_margin_b_minus_a"]) for t in table if not t["paar_seed"].startswith("w1_")]
    point1 = quiet >= len(controls) - 1
    point2 = "bestanden" if decided_rows and matches == len(decided_rows) else (
        "offen" if decided_rows and matches == len(decided_rows) - 1 else "durchgefallen")
    point3 = bool(w4_contrast and w4_contrast.get("z") is not None and w4_contrast["mittel"] > 0
                  and w4_contrast["z"] >= 2.0)
    return {
        "punkt1_kontrolle": {"n_artefakte": len(controls), "n_abs_z_unter_2": quiet, "z_je_artefakt": controls,
                             "erfuellt": point1},
        "punkt2_richtung": {"n_entschieden": len(decided_rows), "n_vorzeichen_passt": matches, "urteil": point2},
        "punkt3_w4": {"kontrast_d_s1_minus_d_s2": w4_contrast, "erfuellt": point3},
        "punkt4_aufloesung": {
            "alle": {"n": len(d_values), "spearman": spearman(d_values, margins),
                     "p_einseitig": permutation_p_negative(d_values, margins, n_perm)},
            "ohne_w1": {"n": len(small), "spearman": spearman([s[0] for s in small], [s[1] for s in small]),
                        "p_einseitig": permutation_p_negative([s[0] for s in small], [s[1] for s in small], n_perm)},
        },
        "tabelle": table,
        "k8c_bestanden": bool(point1 and point2 == "bestanden" and point3),
    }


# ---------------------------------------------------------------------------
# Daten
# ---------------------------------------------------------------------------

def artifact_tag(path: str) -> str:
    name = Path(path).name
    return name[len("value_move_divergence_"):-len(".json")] if name.startswith("value_move_divergence_") else Path(path).stem


def load_positions(k8a_rows: list[dict], data_dir: Path, cache: Path | None, t_start: float) -> tuple[dict, bool]:
    """Tessas Suchfelder je K8a-Stellung, Schluessel `pos`. Mit `cache` einmal gelesen und abgelegt."""
    if cache is not None and cache.exists():
        stored = json.loads(cache.read_text(encoding="utf-8"))
        positions = {int(p["pos"]): p for p in stored}
        if all(r["pos"] in positions and (positions[r["pos"]]["file"], positions[r["pos"]]["idx"]) == (r["file"], r["idx"])
               for r in k8a_rows):
            return positions, True
    import corpus_io
    by_file = defaultdict(list)
    for r in k8a_rows:
        by_file[r["file"]].append(r)
    positions = {}
    for i, (name, items) in enumerate(sorted(by_file.items())):
        records = corpus_io.load_records(data_dir / name)
        for r in items:
            rec = records[r["idx"]]
            state = rec["state"]
            positions[r["pos"]] = {"pos": r["pos"], "file": name, "idx": r["idx"], "policy": rec.get("policy"),
                                   "root_child_q": rec.get("root_child_q"),
                                   "factories": [{"id": f.get("id")} for f in state.get("factories") or []],
                                   "dome_display": [{"id": t.get("id")} for t in state.get("dome_display") or []]}
        if (i + 1) % 25 == 0 or i + 1 == len(by_file):
            print(f"[lesen] {i + 1}/{len(by_file)} Val-Dateien, {time.time() - t_start:.0f} s", flush=True)
    if cache is not None:
        cache.parent.mkdir(parents=True, exist_ok=True)
        cache.write_text(json.dumps(list(positions.values()), ensure_ascii=False), encoding="utf-8")
    return positions, False


def _fmt_z(z) -> str:
    """z ist None, wenn die Differenz an jeder Stellung gleich ist (SE 0)."""
    return "n/a" if z is None else f"{z:+.2f}"


def _rel(p) -> str:
    try:
        return Path(p).resolve().relative_to(_ROOT).as_posix()
    except ValueError:
        return Path(p).name


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--k8a", required=True, nargs="+", help="K8a-Artefakte (value_move_divergence_*.json), auch als Muster")
    ap.add_argument("--out", required=True)
    ap.add_argument("--data-dir", default=str(_ROOT / "data"))
    ap.add_argument("--cache", default=None, help="Zwischenspeicher der Tessa-Suchfelder je Stellung (JSON)")
    ap.add_argument("--nebenlast", default="", help="Beschreibung der Nebenlast (leer = exklusiv)")
    args = ap.parse_args(argv)

    t_start, cpu0 = time.time(), time.process_time()
    paths = sorted({p for pattern in args.k8a for p in (glob.glob(pattern) or [pattern])})
    artifacts = {artifact_tag(p): json.loads(Path(p).read_text(encoding="utf-8")) for p in paths}
    print(f"[plan] {len(artifacts)} K8a-Artefakte: {', '.join(artifacts)}", flush=True)
    all_rows = {}
    for k8a in artifacts.values():
        for r in k8a["stellungen"]:
            known = all_rows.setdefault(r["pos"], r)
            if (known["file"], known["idx"]) != (r["file"], r["idx"]):
                raise SystemExit(f"Stichproben der Artefakte verschieden an pos {r['pos']}")
    positions, cache_hit = load_positions(list(all_rows.values()), Path(args.data_dir),
                                          Path(args.cache) if args.cache else None, t_start)

    per_artifact, rows_by_tag = {}, {}
    for tag, k8a in artifacts.items():
        rows, excluded = evaluate_artifact(k8a["stellungen"], positions)
        rows_by_tag[tag] = rows
        cfg = k8a.get("konfiguration") or {}
        per_artifact[tag] = {"model_a": _rel(cfg.get("model_a", "")), "model_b": _rel(cfg.get("model_b", "")),
                             "spec": _rel(cfg.get("spec", "")), "ausgeschlossen": excluded, **summarize_rows(rows)}
        g = per_artifact[tag]["gesamt"]
        print(f"[{tag}] n={g['n_stellungen']} K8c a={g['k8c_a']['mittel']:.4f} b={g['k8c_b']['mittel']:.4f} "
              f"D={g['d_b_minus_a']['mittel']:+.4f} (z {_fmt_z(g['d_b_minus_a']['z'])}) "
              f"C={g['kontrolle_a2_minus_a']['mittel']:+.4f} (z {_fmt_z(g['kontrolle_a2_minus_a']['z'])})", flush=True)

    first, second = CONTRAST_PAIR
    w4 = contrast(rows_by_tag[first], rows_by_tag[second]) if first in rows_by_tag and second in rows_by_tag else None
    rule = check_rule(per_artifact, w4)
    wall = time.time() - t_start
    n_positions = len(all_rows)
    result = {
        "prereg": PREREG,
        "werkzeug": "tools/probes/search_decision_regret.py",
        "gestartet": datetime.fromtimestamp(t_start).isoformat(timespec="seconds"),
        "konfiguration": {"k8a": [_rel(p) for p in paths], "cache_treffer": cache_hit,
                          "permutationen": PERMUTATIONS, "permutations_seed": PERMUTATION_SEED},
        "kennzahl_definition": {
            "k8c": "Mittel ueber Stellungen von max Q_Tessa - Q_Tessa(Zug des Arms); Q = root_child_q des Val-Records",
            "d_b_minus_a": "K8c(B) - K8c(A) je Stellung gepaart, SE mit Partie als Block; > 0 = B schlechter",
            "kontrolle_a2_minus_a": "K8c(A, Such-Seed 2) - K8c(A, Such-Seed 1); Erwartung 0",
            "grundmenge": "K8a-Stellungen mit root_child_q, an denen alle drei Entscheide in Tessas Liste stehen",
            "einheit": "Tessa-Suchwert, Siegwahrscheinlichkeits-Punkte je Entscheid",
            "anteil_v_mix": "Entscheid traegt ein Q, das ein zweites Wurzelkind bitgleich traegt (unbesucht)",
        },
        "standard_kennzahlen": "entfallen: keine Partien, nur Entscheide auf gespeicherten Stellungen; "
                               "ersatzweise Zugziel-Profil je Arm (zugziel_*)",
        "pruefregel": rule,
        "artefakte": per_artifact,
        "nebenlast": args.nebenlast or "keine angegeben",
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - cpu0, 1), "threads": 1,
                     "s_je_partie": None, "n_stellungen": n_positions,
                     "s_je_stellung": round(wall / n_positions, 3) if n_positions else None,
                     "gebremst": bool(args.nebenlast)},
        "stellungen": rows_by_tag,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = out.with_suffix(out.suffix + ".tmp")
    tmp.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    tmp.replace(out)
    p1, p2, p3 = rule["punkt1_kontrolle"], rule["punkt2_richtung"], rule["punkt3_w4"]
    print(f"[regel] 1 Kontrolle {p1['n_abs_z_unter_2']}/{p1['n_artefakte']} | 2 Richtung "
          f"{p2['n_vorzeichen_passt']}/{p2['n_entschieden']} ({p2['urteil']}) | 3 W4 {p3['kontrast_d_s1_minus_d_s2']} "
          f"| bestanden: {rule['k8c_bestanden']}", flush=True)
    print(f"[fertig] {out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
