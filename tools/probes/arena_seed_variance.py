"""Streuung zwischen Trainings-Seeds gegen Blockrauschen, aus vorhandenen Arena-Artefakten.

Gruppiert Artefakte mit per_pair_scores nach Name (Seed-Ziffer 1/2 neutralisiert), rechnet je Seed
Margin je Partie B-A auf Blockebene (5 Paare), Differenz der Seeds, deren z, und eine
Momentenschaetzung tau^2 = (d^2 - se_d^2) / 2 je Arena.
"""
import glob, json, math, os, re, statistics, sys

BLOCK = 5
art = sys.argv[1]
groups = {}
for path in glob.glob(os.path.join(art, "*.json")):
    name = os.path.basename(path)
    if "ABORTED" in name or "partial" in name:
        continue
    if not (name.startswith("towers_a1_t") or name.startswith("value_swap_w") or name.startswith("paired_")):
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

rows = []
for key, g in sorted(groups.items()):
    if set(g) != {"1", "2"}:
        continue
    (m1, se1, b1, sd1, n1), (m2, se2, b2, sd2, n2) = g["1"], g["2"]
    d = m1 - m2
    sed = math.hypot(se1, se2)
    rows.append((key, m1, se1, b1, m2, se2, b2, d, sed, d / sed, (d * d - sed * sed) / 2, (sd1 + sd2) / 2))

print(f"{'Arena':70s} {'s1':>14s} {'s2':>14s} {'d':>6s} {'z_d':>6s}")
for r in rows:
    print(f"{r[0][:70]:70s} {r[1]:6.2f}({r[2]:.2f},{r[3]}) {r[4]:6.2f}({r[5]:.2f},{r[6]}) {r[7]:6.2f} {r[9]:6.2f}")
k = len(rows)
chi2 = sum(r[9] ** 2 for r in rows)
tau2 = statistics.mean(r[10] for r in rows)
sdb = statistics.mean(r[11] for r in rows)
print(f"\nk = {k} Arenen mit beiden Seeds")
print(f"Summe z_d^2 = {chi2:.1f} (Erwartung ohne Seed-Streuung {k}, chi2 df {k})")
print(f"Anteil |z_d| > 1,96: {sum(abs(r[9]) > 1.96 for r in rows)}/{k} (Erwartung ohne Seed-Streuung 5 %)")
print(f"tau^2 (Momente) = {tau2:.2f}, tau = {math.sqrt(max(tau2, 0)):.2f} Punkte je Partie")
print(f"mittlere Block-SD = {sdb:.2f} Punkte je Partie (Block = 5 Paare)")
for S, N in ((2, 40), (4, 20), (8, 10)):
    var = max(tau2, 0) / S + sdb ** 2 / (S * N)
    print(f"  {S} Seeds x {N} Bloecke: SE gepoolt = {math.sqrt(var):.2f}  (davon Seed-Anteil {max(tau2,0)/S/var:.0%})")
