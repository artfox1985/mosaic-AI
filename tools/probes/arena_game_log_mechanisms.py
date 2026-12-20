"""Lesende Auswertung von Arena-Partielogs: wo bleiben Punkte liegen? Kein Engine-Aufruf."""
import json, re, sys, statistics as st
from collections import defaultdict

RND = re.compile(r"^\[R(\d)\] (.*)$")
TIL = re.compile(r"^🎯 (.+?): \+(\d+) Pkt \(Reihe (\d) ")
SPC = re.compile(r"^⭐ (.+?): \+(\d+) Spezial")
PEN = re.compile(r"^(.+?): Strafe -(\d+) Pkt → (-?\d+) Gesamt$")
DRW = re.compile(r"^📦 (.+?): \d+\. Kachel vom Stapel gezogen .*?−(\d+) Pkt")
DRF = re.compile(r"^(?:☀️|🌙)\s+(.+?): (\d+) ?(?:\([^)]*\))?× (\S+) von .*? → (?:Reihe (\d) \[(\d)/(\d)\]|(Strafleiste))")
FIN = re.compile(r"^🏆 (.+?): Endwertung (-?\d+) Pkt")
STS = re.compile(r"^❖ (.+?): Startspielerstein")
OVF = re.compile(r"^⚠️\s+(.+?): (\d+) Stein\(e\) → Turm")


def parse(g):
    names = g["names"]; sides = g["side_names"]
    m = {names[i]: sides[i] for i in range(2)}
    B = {s: dict(til=[0]*6, spc=[0]*6, pen=[0]*6, drw=[0]*6, fin=0, floor_drafts=[0]*6, floor_draft_tiles=[0]*6,
                 start=[0]*6, rows={}, stranded_end=0, full_unplaced=[0]*6, partial_carry=[0]*6, tower=[0]*6,
                 drafts=[0]*6, placed_rows=[set() for _ in range(6)]) for s in sides}
    cur = 1
    for line in g["log"]:
        mm = RND.match(line)
        if not mm:
            continue
        r = int(mm.group(1)); t = mm.group(2)
        if r != cur:
            for s in sides:  # Rundenwechsel: was liegt noch in den Reihen?
                for row, (a, b) in B[s]["rows"].items():
                    if a > 0 and a == b:
                        B[s]["full_unplaced"][cur] += 1
                    elif a > 0:
                        B[s]["partial_carry"][cur] += a
            cur = r
        x = TIL.match(t)
        if x and x.group(1) in m:
            s = m[x.group(1)]; B[s]["til"][r] += int(x.group(2)); B[s]["rows"][int(x.group(3))] = (0, 0); continue
        x = SPC.match(t)
        if x and x.group(1) in m:
            B[m[x.group(1)]]["spc"][r] += int(x.group(2)); continue
        x = PEN.match(t)
        if x and x.group(1) in m:
            B[m[x.group(1)]]["pen"][r] += int(x.group(2)); continue
        x = DRW.match(t)
        if x and x.group(1) in m:
            B[m[x.group(1)]]["drw"][r] += int(x.group(2)); continue
        x = DRF.match(t)
        if x and x.group(1) in m:
            s = m[x.group(1)]; B[s]["drafts"][r] += 1
            if x.group(7):
                B[s]["floor_drafts"][r] += 1; B[s]["floor_draft_tiles"][r] += int(x.group(2))
            else:
                B[s]["rows"][int(x.group(4))] = (int(x.group(5)), int(x.group(6)))
            continue
        x = FIN.match(t)
        if x and x.group(1) in m:
            B[m[x.group(1)]]["fin"] = int(x.group(2)); continue
        x = STS.match(t)
        if x and x.group(1) in m:
            B[m[x.group(1)]]["start"][r] = 1; continue
        x = OVF.match(t)
        if x and x.group(1) in m:
            B[m[x.group(1)]]["tower"][r] += int(x.group(2)); continue
    for s in sides:
        for row, (a, b) in B[s]["rows"].items():
            if a > 0 and a == b:
                B[s]["full_unplaced"][5] += 1
            if a > 0:
                B[s]["stranded_end"] += a
    for i, s in enumerate(sides):
        B[s]["score"] = g["scores"][i]; B[s]["floor"] = g["floor_per_round"][i]
        B[s]["first"] = 1 if g["first_player"] == i else 0
    return B


def mean(v):
    return sum(v) / len(v) if v else float("nan")


def report(label, files, focus):
    boards = defaultdict(list); games = []
    for f in files:
        d = json.load(open(f, encoding="utf-8"))
        for g in d["games"]:
            B = parse(g); sides = g["side_names"]
            other = [s for s in sides if s != focus]
            if focus not in sides or not other:
                continue
            games.append((B[focus], B[other[0]]))
            boards["focus"].append(B[focus]); boards["other"].append(B[other[0]])
    n = len(games)
    print(f"== {label}: n = {n} Partien, Fokus {focus}")
    for who in ("focus", "other"):
        bs = boards[who]
        pen = [sum(b["pen"]) for b in bs]
        cat = [max(b["pen"]) for b in bs]
        allr = [p for b in bs for p in b["pen"][1:]]
        tot = sum(allr)
        big = sum(p for p in allr if p >= 8)
        print(f"  [{who}] Strafe je Brett {mean(pen):.2f}; je Runde R1-5 " + " ".join(f"{mean([b['pen'][r] for b in bs]):.2f}" for r in range(1, 6)))
        print(f"     Anteil der Strafpunkte aus Runden mit Strafe >= 8: {big/tot:.2f}; Anteil Brett-Runden mit >= 8: {sum(1 for p in allr if p>=8)/len(allr):.3f}; Bretter mit mind. einer: {sum(1 for c in cat if c>=8)/len(bs):.2f}")
        print(f"     Strafe >= 8 je Runde (Anteil Bretter) " + " ".join(f"{mean([1 if b['pen'][r]>=8 else 0 for b in bs]):.3f}" for r in range(1, 6)))
        print(f"     Strafleisten-Steine je Runde " + " ".join(f"{mean([b['floor'][r-1] for b in bs]):.2f}" for r in range(1, 6)) + f" ; davon per direktem Strafleisten-Zug " + " ".join(f"{mean([b['floor_draft_tiles'][r] for b in bs]):.2f}" for r in range(1, 6)))
        print(f"     direkte Strafleisten-Zuege je Runde " + " ".join(f"{mean([b['floor_drafts'][r] for b in bs]):.2f}" for r in range(1, 6)) + " ; Turm-Steine (Leiste voll) " + " ".join(f"{mean([b['tower'][r] for b in bs]):.2f}" for r in range(1, 6)))
        print(f"     volle Reihen NICHT gelegt am Rundenende R1-5 " + " ".join(f"{mean([b['full_unplaced'][r] for b in bs]):.3f}" for r in range(1, 6)) + f" ; angefangene Steine uebertragen R1-4 " + " ".join(f"{mean([b['partial_carry'][r] for b in bs]):.2f}" for r in range(1, 5)))
        print(f"     Steine in Reihen bei Partieende (verloren) {mean([b['stranded_end'] for b in bs]):.2f}; Stapelzug-Kosten je Brett {mean([sum(b['drw']) for b in bs]):.2f}; Startstein je Runde " + " ".join(f"{mean([b['start'][r] for b in bs]):.2f}" for r in range(1, 6)))
        print(f"     Tiling {mean([sum(b['til']) for b in bs]):.2f} Spezial {mean([sum(b['spc']) for b in bs]):.2f} Endwertung {mean([b['fin'] for b in bs]):.2f} Punkte {mean([b['score'] for b in bs]):.2f}")
    # Margin-Verteilung und Zerlegung nach Sieg / Niederlage
    dm = [a["score"] - b["score"] for a, b in games]
    q = st.quantiles(dm, n=10)
    print(f"  Margin Fokus: Mittel {mean(dm):.2f} SD {st.pstdev(dm):.1f} Dezile " + " ".join(f"{x:.0f}" for x in q))
    for name, sel in (("Niederlagen", [i for i, x in enumerate(dm) if x < 0]), ("Siege", [i for i, x in enumerate(dm) if x > 0])):
        if not sel:
            continue
        comp = {}
        for k, fn in (("til", lambda b: sum(b["til"])), ("spc", lambda b: sum(b["spc"])), ("pen", lambda b: -sum(b["pen"])),
                      ("drw", lambda b: -sum(b["drw"])), ("fin", lambda b: b["fin"])):
            comp[k] = mean([fn(games[i][0]) - fn(games[i][1]) for i in sel])
        print(f"  {name}: n {len(sel)} Margin {mean([dm[i] for i in sel]):.2f} | Tiling {comp['til']:+.2f} Spezial {comp['spc']:+.2f} Strafe {comp['pen']:+.2f} Stapel {comp['drw']:+.2f} Endwertung {comp['fin']:+.2f}")
    # Katastrophenrunde
    for who, idx in (("Fokus", 0), ("Gegner", 1)):
        sel = [i for i, gm in enumerate(games) if max(gm[idx]["pen"]) >= 8]
        rest = [i for i in range(n) if i not in set(sel)]
        if sel and rest:
            print(f"  {who} hat eine Runde mit Strafe >= 8: n {len(sel)} ({len(sel)/n:.2f}), Margin Fokus {mean([dm[i] for i in sel]):+.2f}; sonst {mean([dm[i] for i in rest]):+.2f}")
    # Anzugsvorteil
    f1 = [dm[i] for i, gm in enumerate(games) if gm[0]["first"]]; f0 = [dm[i] for i, gm in enumerate(games) if not gm[0]["first"]]
    print(f"  Margin Fokus als Startspieler R1 {mean(f1):+.2f} (n {len(f1)}), sonst {mean(f0):+.2f} (n {len(f0)})")
    # Korrelation Rundensaldo-Differenz mit Endmargin
    for r in range(1, 6):
        d = [(a["til"][r] + a["spc"][r] - a["pen"][r] - a["drw"][r]) - (b["til"][r] + b["spc"][r] - b["pen"][r] - b["drw"][r]) for a, b in games]
        mu = mean(d); cov = mean([(x - mu) * (y - mean(dm)) for x, y in zip(d, dm)])
        print(f"   R{r}: Roh-Saldo-Differenz Mittel {mu:+.2f} SD {st.pstdev(d):.1f}, Anteil an der Margin-Varianz (Kovarianz/Var) {cov/st.pvariance(dm):.2f}")
    d = [a["fin"] - b["fin"] for a, b in games]; mu = mean(d); cov = mean([(x - mu) * (y - mean(dm)) for x, y in zip(d, dm)])
    print(f"   Endwertung: Differenz Mittel {mu:+.2f} SD {st.pstdev(d):.1f}, Anteil {cov/st.pvariance(dm):.2f}")


if __name__ == "__main__":
    A = "evaluations/artifacts/"
    report("g3-b08s1 gegen g2-b87s1", [A + "plan_t_t41_p2_g3-b08s1_vs_g2-b87s1_s20261351_fixed200.json", A + "plan_t_t41_p2_g3-b08s1_vs_g2-b87s1_s20261352_fixed200.json"], "g3-b08s1")
    report("g3-b08s2 gegen g2-b87s2", [A + "plan_t_t49_p2_g3-b08s2_vs_g2-b87s2_s20261353_fixed200.json", A + "plan_t_t49_p2_g3-b08s2_vs_g2-b87s2_s20261354_fixed200.json"], "g3-b08s2")
    report("g2-b87s1 gegen Tessa", [A + "paired_g2-b87s1_vs_tessa_live_s20268713_fixed200.json"], "g2-b87s1")
    report("g2-b87s2 gegen Tessa", [A + "paired_g2-b87s2_vs_tessa_live_s20268723_fixed200.json"], "g2-b87s2")
    report("g3-b01s2 gegen Tessa (Tor)", [A + "gate_g3-b01s2_vs_tessa_live_s20268723.json"], "g3-b01s2")
