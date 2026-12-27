"""Streuung zwischen Trainings-Seeds gegen Blockrauschen, aus vorhandenen Arena-Artefakten.

Gruppiert Artefakte mit per_pair_scores nach Name (Seed-Ziffer 1/2 neutralisiert), rechnet je Seed
Margin je Partie B-A auf Blockebene (5 Paare), Differenz der Seeds, deren z, und eine
Momentenschaetzung tau^2 = (d^2 - se_d^2) / 2 je Arena. Dazu eine Likelihood-Schaetzung mit
Profil-Intervall (Modell d ~ N(0, se_d^2 + 2 tau^2)) und je Arena das gepoolte z mit Seed-Anteil.

Aufruf: arena_seed_variance.py <artifacts> [--name-pattern REGEX] [--neutralize-run-tag] [--out JSON]
  --name-pattern        Regex auf den Dateinamen (Standard: die Arenen von g2, wie bisher).
  --neutralize-run-tag  setzt _t<Zahl>_ im Schluessel gleich; noetig, wo die Seeds einer Zelle
                        verschiedene Laufnummern tragen (g3, g4), falsch bei towers_a1_t<N>_s<Seed>.
  --out                 schreibt Tabelle, Kennwerte und Laufzeit als JSON.
"""
import argparse, glob, json, math, os, re, statistics, time

started_wall, started_cpu = time.time(), time.process_time()

BLOCK = 5
DEFAULT_NAME_PATTERN = r"^(towers_a1_t|value_swap_w|paired_)"
parser = argparse.ArgumentParser()
parser.add_argument("art")
parser.add_argument("--name-pattern", default=DEFAULT_NAME_PATTERN)
parser.add_argument("--neutralize-run-tag", action="store_true")
parser.add_argument("--out")
args = parser.parse_args()
art = args.art
name_pattern = re.compile(args.name_pattern)


def chi2_sf(x, df):
    """Obere Restwahrscheinlichkeit der chi^2-Verteilung (Reihe der unvollstaendigen Gammafunktion)."""
    a, half = df / 2.0, x / 2.0
    if half <= 0:
        return 1.0
    term = total = 1.0 / a
    n = a
    for _ in range(10000):
        n += 1.0
        term *= half / n
        total += term
        if term < total * 1e-14:
            break
    lower = total * math.exp(-half + a * math.log(half) - math.lgamma(a))
    return max(0.0, 1.0 - lower)


groups = {}
side_names = {}
for path in glob.glob(os.path.join(art, "*.json")):
    name = os.path.basename(path)
    if "ABORTED" in name or "partial" in name:
        continue
    if not name_pattern.search(name):
        continue
    if "vs_tessa" in name or "paired_gate" in name:
        continue
    seeds = set(re.findall(r"g\d-b\d+[a-z]?s([12])", name)) | set(re.findall(r"_s([12])_", name))
    if len(seeds) != 1:
        continue
    seed = seeds.pop()
    key = re.sub(r"(g\d-b\d+[a-z]?)s[12]", r"\1sX", name)
    key = re.sub(r"_s[12]_", "_sX_", key)
    key = re.sub(r"_s202\d+", "", key)
    if args.neutralize_run_tag:
        key = re.sub(r"_t\d+_", "_tX_", key)
    try:
        data = json.load(open(path, encoding="utf-8"))
    except Exception:
        continue
    pairs = data.get("per_pair_scores") if isinstance(data, dict) else None
    if not pairs or len(pairs) < 200:
        continue
    pm = [(p["b_score"] - p["a_score"]) / 2 for p in pairs]
    n = len(pm) // BLOCK * BLOCK
    blocks = [sum(pm[i:i + BLOCK]) / BLOCK for i in range(0, n, BLOCK)]
    m = statistics.mean(blocks)
    se = statistics.stdev(blocks) / math.sqrt(len(blocks))
    groups.setdefault(key, {})[seed] = (m, se, len(blocks), statistics.stdev(blocks), name)
    for side in ("name_a", "name_b"):
        side_names.setdefault(key, {})[side] = re.sub(r"s[12](?![0-9])", "sX", str(data.get(side, "")), count=1)

rows = []
for key, g in sorted(groups.items()):
    if set(g) != {"1", "2"}:
        continue
    (m1, se1, b1, sd1, n1), (m2, se2, b2, sd2, n2) = g["1"], g["2"]
    d = m1 - m2
    sed = math.hypot(se1, se2)
    pooled_mean = (m1 * b1 + m2 * b2) / (b1 + b2)
    pooled_se = math.sqrt(se1 * se1 * b1 * b1 + se2 * se2 * b2 * b2) / (b1 + b2)
    rows.append((key, m1, se1, b1, m2, se2, b2, d, sed, d / sed, (d * d - sed * sed) / 2, (sd1 + sd2) / 2,
                 pooled_mean, pooled_se))
if not rows:
    raise SystemExit("keine Arena mit beiden Seeds gefunden")

print(f"{'Arena':70s} {'s1':>14s} {'s2':>14s} {'d':>6s} {'z_d':>6s}")
for r in rows:
    print(f"{r[0][:70]:70s} {r[1]:6.2f}({r[2]:.2f},{r[3]}) {r[4]:6.2f}({r[5]:.2f},{r[6]}) {r[7]:6.2f} {r[9]:6.2f}")
k = len(rows)
chi2 = sum(r[9] ** 2 for r in rows)
tau2 = statistics.mean(r[10] for r in rows)
sdb = statistics.mean(r[11] for r in rows)
print(f"\nk = {k} Arenen mit beiden Seeds")
print(f"Summe z_d^2 = {chi2:.1f} (Erwartung ohne Seed-Streuung {k}, chi2 df {k}, p = {chi2_sf(chi2, k):.3f})")
print(f"Anteil |z_d| > 1,96: {sum(abs(r[9]) > 1.96 for r in rows)}/{k} (Erwartung ohne Seed-Streuung 5 %)")
print(f"tau^2 (Momente) = {tau2:.2f}, tau = {math.sqrt(max(tau2, 0)):.2f} Punkte je Partie")
print(f"mittlere Block-SD = {sdb:.2f} Punkte je Partie (Block = 5 Paare)")
for S, N in ((2, 40), (4, 20), (8, 10)):
    var = max(tau2, 0) / S + sdb ** 2 / (S * N)
    print(f"  {S} Seeds x {N} Bloecke: SE gepoolt = {math.sqrt(var):.2f}  (davon Seed-Anteil {max(tau2,0)/S/var:.0%})")


def log_likelihood(t2):
    return -0.5 * sum(math.log(r[8] ** 2 + 2 * t2) + r[7] ** 2 / (r[8] ** 2 + 2 * t2) for r in rows)


grid = [i * 0.005 for i in range(0, 4001)]
ll = [log_likelihood(t2) for t2 in grid]
best = max(range(len(grid)), key=ll.__getitem__)
inside = [grid[i] for i in range(len(grid)) if 2 * (ll[best] - ll[i]) <= 3.84]
print(f"tau^2 (Likelihood) = {grid[best]:.2f}, Profil-Intervall 95 % [{min(inside):.2f}; {max(inside):.2f}], "
      f"als tau [{math.sqrt(min(inside)):.2f}; {math.sqrt(max(inside)):.2f}]")
print(f"  Likelihood-Quotient gegen tau^2 = 0: {2 * (ll[best] - ll[0]):.2f} (Schwelle 3,84; am Rand eher 2,71)")

tau2_readings = [("0", 0.0), ("Momente", max(tau2, 0)), ("Likelihood", grid[best]), ("obere Grenze", max(inside))]
print("\nGepooltes z je Arena (beide Seeds, B-A), SE = Wurzel(SE_block^2 + tau^2 / 2):")
print(f"{'Arena':70s} {'Mittel':>7s} " + " ".join(f"{label[:12]:>12s}" for label, _ in tau2_readings))
for r in rows:
    zs = " ".join(f"{r[12] / math.sqrt(r[13] ** 2 + t2 / 2):12.2f}" for _, t2 in tau2_readings)
    print(f"{r[0][:70]:70s} {r[12]:7.2f} {zs}")

# Haengt die Ueberstreuung an EINER Arena (wie w4 in g2)? Kennwerte ohne die mit dem groessten |z_d|.
largest = max(rows, key=lambda r: abs(r[9]))
rest = [r for r in rows if r is not largest]
leave_one_out = None
if len(rest) >= 2:
    leave_one_out = {
        "without": largest[0],
        "k": len(rest),
        "sum_z2": sum(r[9] ** 2 for r in rest),
        "tau2_moments": statistics.mean(r[10] for r in rest),
    }
    leave_one_out["p"] = chi2_sf(leave_one_out["sum_z2"], len(rest))
    print(f"\nOhne die Arena mit dem groessten |z_d| ({largest[0][:50]}): k = {len(rest)}, "
          f"Summe z_d^2 = {leave_one_out['sum_z2']:.1f} (p = {leave_one_out['p']:.3f}), "
          f"tau^2 (Momente) = {leave_one_out['tau2_moments']:.2f}")
shared_groups = []

# Arenen mit gemeinsamer Seite teilen sich deren Netze: ihre d sind nicht unabhaengig. Je Gruppe das
# Mittel der d (gemeinsamer Anteil, z.B. Seed-Abstand der Referenz) und die Streuung um dieses Mittel
# (Anteil des Arms), tau^2_Arm = (s^2 - mittleres se_d^2) / 2.
print("\nGruppen mit gemeinsamer Seite (mindestens 2 Arenen):")
for side in ("name_a", "name_b"):
    shared = {}
    for r in rows:
        shared.setdefault(side_names.get(r[0], {}).get(side, ""), []).append(r)
    for shared_name, members in sorted(shared.items()):
        if not shared_name or len(members) < 2:
            continue
        ds = [r[7] for r in members]
        mean_d = statistics.mean(ds)
        se_mean = math.sqrt(sum(r[8] ** 2 for r in members)) / len(members)
        noise = statistics.mean(r[8] ** 2 for r in members)
        arm_tau2 = (statistics.variance(ds) - noise) / 2
        shared_groups.append({"side": side, "name": shared_name, "k": len(members), "mean_d": mean_d,
                              "se_mean_d": se_mean, "variance_d": statistics.variance(ds), "noise": noise,
                              "arm_tau2": arm_tau2})
        print(f"  {side[-1].upper()} = {shared_name:24s} k {len(members):2d}  Mittel d {mean_d:6.2f} (SE {se_mean:.2f}, "
              f"z {mean_d / se_mean:5.2f})  Varianz der d {statistics.variance(ds):.2f} gegen Rauschen {noise:.2f}, "
              f"tau^2 des Arms {arm_tau2:5.2f}")

if args.out:
    result = {
        "probe": "arena_seed_variance",
        "name_pattern": args.name_pattern,
        "neutralize_run_tag": args.neutralize_run_tag,
        "einheit": "Punkte Margin je Partie, B minus A; Grundmenge Arenen mit beiden Seeds; Block = 5 Paare",
        "k": k,
        "sum_z2": chi2,
        "p_chi2": chi2_sf(chi2, k),
        "tau2_moments": tau2,
        "tau2_likelihood": grid[best],
        "tau2_profile_interval_95": [min(inside), max(inside)],
        "likelihood_ratio_vs_zero": 2 * (ll[best] - ll[0]),
        "mean_block_sd": sdb,
        "leave_one_out": leave_one_out,
        "shared_side_groups": shared_groups,
        "arenas": [
            {"key": r[0], "seed1_mean": r[1], "seed1_se": r[2], "seed1_blocks": r[3], "seed2_mean": r[4],
             "seed2_se": r[5], "seed2_blocks": r[6], "d": r[7], "se_d": r[8], "z_d": r[9], "pooled_mean": r[12],
             "pooled_se_block": r[13],
             "pooled_z_by_tau2": {label: r[12] / math.sqrt(r[13] ** 2 + t2 / 2) for label, t2 in tau2_readings}}
            for r in rows
        ],
        "laufzeit": {"wanduhr_s": round(time.time() - started_wall, 2),
                     "cpu_s": round(time.process_time() - started_cpu, 2), "threads": 1, "s_je_partie": None},
    }
    with open(args.out, "w", encoding="utf-8") as handle:
        json.dump(result, handle, indent=1, ensure_ascii=False)
    print(f"\ngeschrieben: {args.out}")
