"""Zweite Lesung: Startstein-Wert und Anatomie der Strafleisten-Steine. Nur Logs."""
import json, re, statistics as st
from collections import defaultdict

RND = re.compile(r"^\[R(\d)\] (.*)$")
TIL = re.compile(r"^🎯 (.+?): \+(\d+) Pkt \(Reihe (\d) ")
SPC = re.compile(r"^⭐ (.+?): \+(\d+) Spezial")
PEN = re.compile(r"^(.+?): Strafe -(\d+) Pkt")
DRW = re.compile(r"^📦 (.+?): \d+\. Kachel vom Stapel gezogen .*?−(\d+) Pkt")
DRF = re.compile(r"^(☀️|🌙)\s+(.+?): (\d+) ?(?:\([^)]*\))?× (\S+) von .*? → (?:Reihe (\d) \[(\d)/(\d)\]|(Strafleiste))")
STS = re.compile(r"^❖ (.+?): Startspielerstein")


def mean(v):
    return sum(v) / len(v) if v else float("nan")


def se(v):
    return st.stdev(v) / len(v) ** 0.5 if len(v) > 1 else float("nan")


def parse(g):
    names = g["names"]; sides = g["side_names"]; m = {names[i]: sides[i] for i in range(2)}
    R = {s: {r: dict(net=0, start=0, drafts=[], pen=0) for r in range(1, 6)} for s in sides}
    rows = {s: {} for s in sides}
    for line in g["log"]:
        mm = RND.match(line)
        if not mm:
            continue
        r = int(mm.group(1)); t = mm.group(2)
        x = TIL.match(t)
        if x and x.group(1) in m:
            s = m[x.group(1)]; R[s][r]["net"] += int(x.group(2)); rows[s][int(x.group(3))] = 0; continue
        x = SPC.match(t)
        if x and x.group(1) in m:
            R[m[x.group(1)]][r]["net"] += int(x.group(2)); continue
        x = PEN.match(t)
        if x and x.group(1) in m:
            R[m[x.group(1)]][r]["net"] -= int(x.group(2)); R[m[x.group(1)]][r]["pen"] += int(x.group(2)); continue
        x = DRW.match(t)
        if x and x.group(1) in m:
            R[m[x.group(1)]][r]["net"] -= int(x.group(2)); continue
        x = STS.match(t)
        if x and x.group(1) in m:
            R[m[x.group(1)]][r]["start"] = 1; continue
        x = DRF.match(t)
        if x and x.group(2) in m:
            s = m[x.group(2)]; k = int(x.group(3)); phase = "sun" if x.group(1).startswith("☀") else "moon"
            if x.group(8):
                R[s][r]["drafts"].append((k, k, "floor", phase))
            else:
                row = int(x.group(5)); a = int(x.group(6)); prev = rows[s].get(row, 0)
                over = max(0, k - (a - prev)); rows[s][row] = a
                R[s][r]["drafts"].append((k, over, "row", phase))
    return R


def report(label, files, focus):
    G = []
    for f in files:
        d = json.load(open(f, encoding="utf-8"))
        for g in d["games"]:
            R = parse(g); o = [s for s in g["side_names"] if s != focus][0]
            G.append((R[focus], R[o]))
    print(f"== {label}: n {len(G)} Partien, Fokus {focus}")
    # Startstein: Saldo-Differenz der Folgerunde, je nachdem wer ihn in Runde r nahm
    for r in range(1, 5):
        took = [(a[r + 1]["net"] - b[r + 1]["net"]) for a, b in G if a[r]["start"]]
        nott = [(a[r + 1]["net"] - b[r + 1]["net"]) for a, b in G if b[r]["start"]]
        print(f"  Startstein in R{r} beim Fokus: n {len(took)} Folgerunden-Saldo {mean(took):+.2f} (SE {se(took):.2f}); beim Gegner: n {len(nott)} {mean(nott):+.2f} (SE {se(nott):.2f}); Unterschied {mean(took)-mean(nott):+.2f}")
    for who, idx in (("Fokus", 0), ("Gegner", 1)):
        tot = defaultdict(float); n_br = 0
        last_share = []; cat = dict(n=0, direct=0, over=0, last1=0, last2=0, tiles=0, maxgrp=[])
        for gm in G:
            for r in range(2, 6):
                br = gm[idx][r]; dr = br["drafts"]
                fl = [d[1] for d in dr]; total = sum(fl)
                n_br += 1
                tot["tiles"] += total
                tot["direct"] += sum(d[1] for d in dr if d[2] == "floor")
                tot["over"] += sum(d[1] for d in dr if d[2] == "row")
                tot["last1"] += sum(fl[-1:]); tot["last2"] += sum(fl[-2:]); tot["moon"] += sum(d[1] for d in dr if d[3] == "moon")
                tot["ndr"] += len(dr)
                if br["pen"] >= 8:
                    cat["n"] += 1; cat["tiles"] += total
                    cat["direct"] += sum(d[1] for d in dr if d[2] == "floor"); cat["over"] += sum(d[1] for d in dr if d[2] == "row")
                    cat["last1"] += sum(fl[-1:]); cat["last2"] += sum(fl[-2:]); cat["maxgrp"].append(max(fl) if fl else 0)
        T = tot["tiles"]
        print(f"  [{who}] R2-R5: Strafleisten-Steine aus Zuegen je Brett-Runde {T/n_br:.2f}; Anteil direkt {tot['direct']/T:.2f}, Ueberlauf aus Reihenzug {tot['over']/T:.2f}; im letzten eigenen Zug der Runde {tot['last1']/T:.2f}, in den letzten zwei {tot['last2']/T:.2f}; in der Mond-Phase {tot['moon']/T:.2f}; Zuege je Brett-Runde {tot['ndr']/n_br:.1f}")
        if cat["n"]:
            C = cat["tiles"]
            print(f"     Runden mit Strafe >= 8: n {cat['n']}, Steine {C/cat['n']:.1f}; direkt {cat['direct']/C:.2f}, Ueberlauf {cat['over']/C:.2f}; letzter Zug {cat['last1']/C:.2f}, letzte zwei {cat['last2']/C:.2f}; groesster Einzelzug Mittel {mean(cat['maxgrp']):.1f} Steine")


def main():
    """Ohne Argumente: die vier Arenen des Lageberichts g3. Mit Argumenten: FOKUS-SEITE DATEI [DATEI ...]."""
    import sys
    if len(sys.argv) > 2:
        report(" + ".join(sys.argv[2:]), sys.argv[2:], sys.argv[1])
        return
    A = "evaluations/artifacts/"
    report("g3-b08 gegen g2-b87 (s1)", [A + "plan_t_t41_p2_g3-b08s1_vs_g2-b87s1_s20261351_fixed200.json", A + "plan_t_t41_p2_g3-b08s1_vs_g2-b87s1_s20261352_fixed200.json"], "g3-b08s1")
    report("g3-b08 gegen g2-b87 (s2)", [A + "plan_t_t49_p2_g3-b08s2_vs_g2-b87s2_s20261353_fixed200.json", A + "plan_t_t49_p2_g3-b08s2_vs_g2-b87s2_s20261354_fixed200.json"], "g3-b08s2")
    report("g2-b87s1 gegen Tessa", [A + "paired_g2-b87s1_vs_tessa_live_s20268713_fixed200.json"], "g2-b87s1")
    report("g2-b87s2 gegen Tessa", [A + "paired_g2-b87s2_vs_tessa_live_s20268723_fixed200.json"], "g2-b87s2")


if __name__ == "__main__":
    main()
