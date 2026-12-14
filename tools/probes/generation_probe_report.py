# -*- coding: utf-8 -*-
"""Auswertung der Erzeugungs-Sonde E/Z/S (PREREG_entity_g4_experiment_plan.md par.4b).

Liest die drei Arme der Kette `tools/chains/entity_g4_generation_probe.ps1` (je 100 Partien, gleiche Seeds,
Rezept `models/entity_g4_generation_probe.recipe.json`) und schreibt EIN Artefakt
(`evaluations/artifacts/g4_generation_probe.json`) mit `laufzeit`-Block.

Messgroessen (Grundmenge, Einheit, n stehen im Artefakt je Block):
  kosten      Wanduhr und s je Partie je Arm aus dem Lauf-Manifest (`laufzeit`), Verhaeltnis zu E; dazu Sims je
              Knotenart und Runde aus `search_sims.executed` (Anzahl der Suchen und Sims, NICHT Zeit: das ist
              die Grundmenge, auf die ein zweiter Pass je Blatt aufschlaegt). Aufteilung der ZEIT nach Ort
              (in der Suche / ausserhalb) nur, wenn die Profil-Artefakte von `tools/probes/selfplay_cost_profile.py`
              (`--profile-dir`) vorliegen; Knotenart und Runde liefert das Profil NICHT (profiling.rs kennt nur
              Messpunkte, keine Knotenarten).
  diversitaet distinkte Bretter zu Rundenbeginn (Anteil distinkter Kuppelbretter, je Arm und Runde),
              Neuheit gegen den Bezugsarm E (Anteil der Rundenanfangsbretter, die E nicht hat; Lesehilfe:
              dieselbe Zahl fuer die zweite gegen die erste Chunk-Haelfte von E), erste Abweichung der
              gespielten Zuege je Partie gegen die Bezugspartie (gleicher Seed), mittlere Entropie der
              Policy-Ziele. KL der Policy-Ziele gegen den Prior liegt NICHT in diesem Skript (braucht das Netz):
              `tools/probes/net_search_divergence.py`, Aufruf steht im Kettenskript.
  kennzahlen  die sechs Standard-Kennzahlen aus CLAUDE.md ueber `tools/corpus_sanity_check.py` (`auswerten`).

Aufruf (Auswertung, nach der Kette):
    python -X utf8 -u tools/probes/generation_probe_report.py [--profile-dir evaluations/artifacts]
Trockenlauf an vorhandenem Material (Smoke-Arme aus PREREG_entity_g3_window.md, ohne S):
    python -X utf8 -u tools/probes/generation_probe_report.py --arm E=g2-b90s1-smoke1pass --arm Z=g2-b90s1-smoke2pass
        --max-files 3 --out <Scratchpad>/dry.json
"""
from __future__ import annotations

import argparse
import glob
import json
import math
import re
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "engine" / "py"))
from corpus_io import load_records  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

PREREG = "PREREG_entity_g4_experiment_plan.md par.4b"
DEFAULT_ARMS = {
    "E": "g2-b90s1-g4probe-e",
    "Z": "g2-b90s1-g4probe-z",
    "S": "g2-b108s1-g4probe-s",
}
GENERATION_THREADS = 10  # wie Rezept (common.threads)


def game_key(gid: str) -> str:
    m = re.search(r"_c(\d+)_g(\d+)$", gid)
    if not m:
        raise SystemExit(f"ABBRUCH: game_id ohne _c<chunk>_g<idx>: {gid}")
    return f"c{int(m.group(1)):04d}_g{int(m.group(2)):04d}"


def arm_files(version: str, max_files: int | None) -> list[str]:
    files = sorted(glob.glob(str(ROOT / "data" / f"selfplay_{version}_*.pkl")))
    if not files:
        raise SystemExit(f"ABBRUCH: keine Dateien fuer {version}")
    return files[:max_files] if max_files else files


def load_games(files: list[str]) -> dict[str, list[dict]]:
    """game key -> Records in Dateireihenfolge (je Partie zusammenhaengend)."""
    games: dict[str, list[dict]] = defaultdict(list)
    for f in files:
        for r in load_records(f):
            games[game_key(r["game_id"])].append(r)
    return dict(games)


def latest_manifest(version: str) -> dict | None:
    cands = sorted(glob.glob(str(ROOT / "data" / f"manifest_{version}_*.json")))
    if not cands:
        return None
    m = json.loads(Path(cands[-1]).read_text(encoding="utf-8"))
    m["_datei"] = Path(cands[-1]).name
    return m


def wilson(k: int, n: int, z: float = 1.96) -> list[float] | None:
    if n == 0:
        return None
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return [round(c - h, 4), round(c + h, 4)]


def pct(v, q):
    return float(np.percentile(v, q)) if len(v) else None


# --------------------------------------------------------------------- Kosten


def cost_block(arms: dict, games: dict, manifests: dict) -> dict:
    out: dict = {"grundmenge": "Partien je Arm (Manifest), Suchen je Partie (Records mit search_sims)",
                 "einheit": "s Wanduhr je Partie; Suchen und Sims je Partie", "arme": {}}
    base = None
    for name in arms:
        m = manifests.get(name)
        lz = (m or {}).get("laufzeit") or {}
        a = {"manifest": (m or {}).get("_datei"),
             "wanduhr_s": lz.get("wanduhr_s"), "s_je_partie": lz.get("s_je_partie"),
             "partien": lz.get("partien"), "zuege": lz.get("zuege"),
             "threads": lz.get("threads"),
             "s_je_zug": (lz["wanduhr_s"] / lz["zuege"]) if lz.get("wanduhr_s") and lz.get("zuege") else None,
             "mosaic_env": (m or {}).get("mosaic_env")}
        n_games = len(games[name])
        by = defaultdict(lambda: [0, 0])  # (knotenart, runde) -> [suchen, sims]
        n_search = 0
        for recs in games[name].values():
            for r in recs:
                ss = r.get("search_sims")
                if not ss:
                    continue
                key = (ss.get("node_kind"), (r.get("state") or {}).get("round"))
                by[key][0] += 1
                by[key][1] += ss.get("executed") or 0
                n_search += 1
        a["records_mit_search_sims"] = n_search
        a["sims_je_partie"] = sum(v[1] for v in by.values()) / max(1, n_games) if n_search else None
        a["suchen_je_partie"] = n_search / max(1, n_games) if n_search else None
        a["sims_je_knotenart_runde"] = {f"{k[0]}|R{k[1]}": {"suchen_je_partie": v[0] / max(1, n_games),
                                                             "sims_je_partie": v[1] / max(1, n_games)}
                                        for k, v in sorted(by.items(), key=lambda kv: (str(kv[0][0]), kv[0][1] or 0))}
        out["arme"][name] = a
        if name == "E":
            base = a
    if base and base.get("s_je_partie"):
        for name, a in out["arme"].items():
            a["verhaeltnis_s_je_partie_zu_E"] = (a["s_je_partie"] / base["s_je_partie"]) if a.get("s_je_partie") else None
    return out


def cost_location(arms: dict, profile_dir: Path | None) -> dict:
    """Ort des Mehrpreises aus den Profil-Artefakten (selfplay_cost_profile.py), je Arm in Thread-Sekunden je Partie.
    'In der Suche' = gumbel_search_ns (aeusserste Suchen, verschachtelte nicht doppelt); 'ausserhalb' = total_selfplay_ns
    minus gumbel_search_ns (Bootstrap-Labels, Rundenuebergang, Tiling-Entscheid, Records, Rest der Partieschleife)."""
    out: dict = {"quelle": "tools/probes/selfplay_cost_profile.py (MOSAIC_PROFILE_SELFPLAY), Artefakte selfplay_cost_profile_g4probe-<arm>.json",
                 "einheit": "Thread-Sekunden je Partie (Summe ueber Threads, NICHT Wanduhr)", "arme": {}}
    if profile_dir is None:
        out["hinweis"] = "kein --profile-dir: Profil nicht gelaufen"
        return out
    for name in arms:
        p = profile_dir / f"selfplay_cost_profile_g4probe-{name.lower()}.json"
        if not p.exists():
            out["arme"][name] = None
            continue
        j = json.loads(p.read_text(encoding="utf-8"))
        raw = j["profil_roh"]
        n = max(1, j["partien"])
        tot = raw["total_selfplay_ns"] / 1e9 / n
        srch = raw["gumbel_search_ns"] / 1e9 / n
        out["arme"][name] = {
            "partien": j["partien"], "datei": p.name, "wanduhr_s_je_partie": j.get("s_je_partie_wanduhr"),
            "threadzeit_s_je_partie": tot, "in_suche_s": srch, "ausserhalb_s": tot - srch,
            "netz_inferenz_gesamt_s": raw["net_inference_ns"] / 1e9 / n,
            "netz_inferenz_in_suche_s": raw["net_inference_inside_search_ns"] / 1e9 / n,
            "netz_inferenz_ausserhalb_s": (raw["net_inference_ns"] - raw["net_inference_inside_search_ns"]) / 1e9 / n,
            "bootstrap_value_s": raw["bootstrap_value_ns"] / 1e9 / n,
            "bootstrap_value_in_suche_s": raw["bootstrap_value_inside_search_ns"] / 1e9 / n,
            "netz_aufrufe_je_partie": j.get("netz_aufrufe_je_partie"),
        }
    e = out["arme"].get("E")
    if e:
        for name in ("Z", "S"):
            a = out["arme"].get(name)
            if not a:
                continue
            d_tot = a["threadzeit_s_je_partie"] - e["threadzeit_s_je_partie"]
            d_in = a["in_suche_s"] - e["in_suche_s"]
            d_out = a["ausserhalb_s"] - e["ausserhalb_s"]
            out[f"mehrpreis_{name}_minus_E"] = {
                "threadzeit_s": d_tot, "in_suche_s": d_in, "ausserhalb_s": d_out,
                "anteil_ausserhalb": (d_out / d_tot) if d_tot > 0 else None,
                "w3_kosten_gegen_E_herleitung": ((e["threadzeit_s_je_partie"] + d_in) / e["threadzeit_s_je_partie"]),
                "w3_hinweis": ("HERLEITUNG: zwei Paesse nur in der Suche (Spec single_pass_other_val 0), Labels Einpass "
                               "(Umgebung 1) = absichtlich Suche != Labels (net_mcts.rs:861); Kosten = E + Mehrpreis IN der Suche. "
                               "Setzt voraus, dass der Mehrpreis ausserhalb allein von den Label-Pfaden kommt."),
            }
    return out


# ---------------------------------------------------------------- Diversitaet


GRAINS = ("slots", "plates", "full")


def canon_board(state: dict, grain: str = "full") -> str:
    """Kanonische Form der Kuppelbretter beider Seiten (Plaetze 3x3 zeilenweise). Drei Feinheiten wie im frueheren
    state_novelty_probe: `slots` (nur welche Plaetze belegt), `plates` (+ Platten-ID), `full` (+ gelegte Farben je Feld).
    `full` ist ab Runde 2 praktisch immer distinkt (Saettigung), die groeberen Feinheiten tragen die Aussage."""
    parts = []
    for p in state.get("players", []):
        grid = p.get("dome_grid") or []
        cells = []
        for row in grid:
            for c in row:
                if not c:
                    cells.append("-")
                elif grain == "slots":
                    cells.append("#")
                elif grain == "plates":
                    cells.append(str(c.get("id")))
                else:
                    cells.append(f"{c.get('id')}:" + ",".join(str(s.get("filled")) for s in c.get("spaces", [])))
        parts.append("|".join(cells))
    return "##".join(parts)


def round_start_boards(recs: list[dict], grain: str = "full") -> dict[int, str]:
    seen: dict[int, str] = {}
    for r in recs:
        st = r.get("state") or {}
        rd = st.get("round")
        if rd is not None and rd not in seen:
            seen[rd] = canon_board(st, grain)
    return seen


def played_key(r: dict) -> str:
    pa = r.get("played_action")
    if pa is not None:
        return json.dumps(pa, sort_keys=True, ensure_ascii=False)
    pol = r.get("policy") or []
    if not pol:
        return "?"
    best = max(pol, key=lambda e: e.get("prob", 0.0))
    return "argmax:" + json.dumps(best.get("action"), sort_keys=True, ensure_ascii=False)


def first_deviation(a: list[dict], b: list[dict]) -> tuple[int | None, int | None]:
    """(Record-Index, Runde) der ersten Abweichung der gespielten Zuege, oder (None, None), wenn bis zur kuerzeren
    Laenge gleich UND gleich lang."""
    for i, (ra, rb) in enumerate(zip(a, b)):
        if played_key(ra) != played_key(rb):
            return i, (ra.get("state") or {}).get("round")
    if len(a) != len(b):
        return min(len(a), len(b)), None
    return None, None


def policy_entropy(recs: list[dict]) -> list[float]:
    out = []
    for r in recs:
        pol = r.get("policy") or []
        if len(pol) < 2 or r.get("policy_target_valid") is False:
            continue
        p = np.array([max(0.0, e.get("prob", 0.0)) for e in pol], dtype=float)
        s = p.sum()
        if s <= 0:
            continue
        p /= s
        out.append(float(-(p[p > 0] * np.log(p[p > 0])).sum()))
    return out


def diversity_block(games: dict) -> dict:
    out: dict = {"grundmenge": "Partien je Arm (gleiche Seeds), Rundenanfangsbretter (erster Record je Runde)",
                 "einheit": "Anteile je Runde und Feinheit; Records", "arme": {}, "erste_abweichung": {}, "neuheit_gegen_E": {}}
    for name, g in games.items():
        ent = [e for recs in g.values() for e in policy_entropy(recs)]
        arm = {"partien": len(g), "distinkte_bretter": {}}
        for grain in GRAINS:
            per_round: dict[int, list[str]] = defaultdict(list)
            for recs in g.values():
                for rd, b in round_start_boards(recs, grain).items():
                    per_round[rd].append(b)
            arm["distinkte_bretter"][grain] = {f"R{rd}": {"n": len(v), "distinkt": len(set(v)),
                                                          "anteil": len(set(v)) / len(v)}
                                               for rd, v in sorted(per_round.items())}
        arm["policy_ziel_entropie_nat"] = {"n_records": len(ent), "mittel": float(np.mean(ent)) if ent else None,
                                           "p50": pct(ent, 50), "p90": pct(ent, 90)}
        out["arme"][name] = arm
    if "E" in games:
        keys_e = sorted(games["E"])
        half = len(keys_e) // 2
        for grain in GRAINS:
            eset: dict[int, set] = defaultdict(set)
            for recs in games["E"].values():
                for rd, b in round_start_boards(recs, grain).items():
                    eset[rd].add(b)
            for name, g in games.items():
                if name == "E":
                    continue
                row = {}
                for rd in sorted(eset):
                    vals = [round_start_boards(recs, grain).get(rd) for recs in g.values()]
                    vals = [v for v in vals if v is not None]
                    k = sum(1 for v in vals if v not in eset[rd])
                    row[f"R{rd}"] = {"n": len(vals), "neu_gegen_E": k, "anteil": k / len(vals) if vals else None,
                                     "ci95": wilson(k, len(vals))}
                out["neuheit_gegen_E"].setdefault(name, {})[grain] = row
            # Lesehilfe: dieselbe Groesse fuer E selbst, zweite gegen erste Chunk-Haelfte (n halb)
            a_set: dict[int, set] = defaultdict(set)
            for k_ in keys_e[:half]:
                for rd, b in round_start_boards(games["E"][k_], grain).items():
                    a_set[rd].add(b)
            row = {}
            for rd in sorted(a_set):
                vals = [round_start_boards(games["E"][k_], grain).get(rd) for k_ in keys_e[half:]]
                vals = [v for v in vals if v is not None]
                k = sum(1 for v in vals if v not in a_set[rd])
                row[f"R{rd}"] = {"n": len(vals), "neu_gegen_erste_haelfte": k, "anteil": k / len(vals) if vals else None}
            out["neuheit_gegen_E"].setdefault("_lesehilfe_E_zweite_gegen_erste_haelfte", {})[grain] = row
    # erste Abweichung
    pairs = [("Z", "E"), ("S", "E"), ("S", "Z")]
    for x, ref in pairs:
        if x not in games or ref not in games:
            continue
        common = sorted(set(games[x]) & set(games[ref]))
        idx, rds = [], []
        n_same = 0
        for k in common:
            i, rd = first_deviation(games[ref][k], games[x][k])
            if i is None:
                n_same += 1
            else:
                idx.append(i)
                rds.append(rd)
        out["erste_abweichung"][f"{x}_gegen_{ref}"] = {
            "n_paare": len(common), "identisch": n_same,
            "anteil_abweichend": (len(common) - n_same) / len(common) if common else None,
            "record_index_p25_p50_p75": [pct(idx, 25), pct(idx, 50), pct(idx, 75)] if idx else None,
            "runde_der_abweichung": dict(sorted(Counter(r for r in rds if r is not None).items())),
            "einheit": "Record-Index in der Partie (jeder Entscheid, auch Kuppel und Tiling, ein Record)",
        }
    return out


# ------------------------------------------------------------------------ main


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--arm", action="append", default=[], help="NAME=VERSION (Default E, Z, S der Sonde)")
    ap.add_argument("--max-files", type=int, default=None, help="Trockenlauf: nur die ersten N Dateien je Arm")
    ap.add_argument("--profile-dir", default=None, help="Verzeichnis mit selfplay_cost_profile_g4probe-<arm>.json")
    ap.add_argument("--side-load", default="", help="Nebenlast beim Start der Erzeugung (Text, von der Kette)")
    ap.add_argument("--out", default="evaluations/artifacts/g4_generation_probe.json")
    args = ap.parse_args()

    t0 = time.monotonic()
    arms = dict(DEFAULT_ARMS)
    if args.arm:
        arms = {}
        for kv in args.arm:
            k, _, v = kv.partition("=")
            arms[k.strip().upper()] = v.strip()
    files = {n: arm_files(v, args.max_files) for n, v in arms.items()}
    games = {}
    for n in arms:
        print(f"lade {n}: {len(files[n])} Dateien", flush=True)
        games[n] = load_games(files[n])
        print(f"  {n}: {len(games[n])} Partien, {sum(len(v) for v in games[n].values())} Records", flush=True)
    manifests = {n: latest_manifest(v) for n, v in arms.items()}

    res: dict = {"auftrag": PREREG, "arme": arms, "dateien_je_arm": {n: len(f) for n, f in files.items()},
                 "trockenlauf": bool(args.max_files)}
    res["kosten"] = cost_block(arms, games, manifests)
    res["kosten_ort"] = cost_location(arms, Path(args.profile_dir) if args.profile_dir else None)
    res["diversitaet"] = diversity_block(games)
    print("Kennzahlen (corpus_sanity_check) ...", flush=True)
    import corpus_sanity_check as csc  # noqa: E402
    res["kennzahlen"] = {}
    for n, v in arms.items():
        res["kennzahlen"][n] = csc.auswerten(str(ROOT / "data"), pattern=f"selfplay_{v}_*.pkl", files=files[n])
    # Kennzahl 6 (Margin): je Seite per Konstruktion 0 im Mittel, darum zusaetzlich der Betrag je Partie
    res["margin_betrag"] = {}
    for n, g in games.items():
        mb = []
        for recs in g.values():
            last = next((r for r in reversed(recs) if r.get("winner") is not None and r.get("scores")), None)
            if last:
                mb.append(abs(last["scores"][0] - last["scores"][1]))
        res["margin_betrag"][n] = {"n_partien": len(mb), "mittel": float(np.mean(mb)) if mb else None,
                                   "einheit": "Punkte, |Differenz der Endstaende| je Partie"}
    res["kennzahlen_hinweis"] = ("Quelle: letzter Record je Partie (score_geo, scoring_tile_points aus dem Endzustand); "
                                 "n = Partien je Arm, Einheit je Partie und Seite; Margin je Seite per Konstruktion 0 im Mittel "
                                 "(beide Seiten dasselbe Netz).")
    gen_wall = sum((m or {}).get("laufzeit", {}).get("wanduhr_s") or 0 for m in manifests.values())
    gen_games = sum(((m or {}).get("laufzeit", {}).get("partien") or len(games[n])) for n, m in manifests.items())
    res["gebremst_nebenlast"] = args.side_load or None
    res["laufzeit"] = {"wanduhr_s": round(gen_wall, 1), "cpu_s": None, "threads": GENERATION_THREADS,
                       "s_je_partie": round(gen_wall / gen_games, 3) if gen_games else None,
                       "bedeutung": "Erzeugung aller Arme (Summe der Manifest-Wanduhren), nicht diese Auswertung"}
    res["laufzeit_auswertung"] = laufzeit_block(t0, cpu_start=None, threads=1, n_games=sum(len(g) for g in games.values()))

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(res, indent=2, ensure_ascii=False, default=float), encoding="utf-8", newline="\n")
    print(f"Artefakt: {out}", flush=True)
    for n, a in res["kosten"]["arme"].items():
        print(f"  {n}: {a['s_je_partie']} s je Partie, Verhaeltnis zu E {a.get('verhaeltnis_s_je_partie_zu_E')}, "
              f"Sims je Partie {a['sims_je_partie']}", flush=True)
    for k, v in res["diversitaet"]["erste_abweichung"].items():
        print(f"  erste Abweichung {k}: {v['anteil_abweichend']:.3f} abweichend, Record-Index P25/50/75 "
              f"{v['record_index_p25_p50_p75']}", flush=True)


if __name__ == "__main__":
    main()
