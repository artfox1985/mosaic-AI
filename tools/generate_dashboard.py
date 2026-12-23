"""
tools/generate_dashboard.py -- erzeugt docs/dashboard.html, das Uebergabe-Dashboard
(Nachfolger von evaluations/STATUS.md, Nutzer-Auftrag 2026-12-14).

Alles kommt aus Quellen im Baum, nichts wird von Hand gepflegt:

- Prereg-Koepfe (Zeile 1 jeder evaluations/PREREG_*.md, Parser aus
  tools/generate_prereg_index.py): OFFEN = aktive Aufgabe, ENTSCHIEDEN /
  UEBERHOLT = abgeschlossen. Ein Verdikt registrieren (Kopf nachziehen)
  verschiebt die Aufgabe ohne Zutun in den Tab "Abgeschlossen".
- Ketten (tools/chains/*.ps1 und *_remote.md): Titel = erste Kommentarzeile,
  Prereg = erste `PREREG_<name>.md`-Nennung im Dateikopf, Statusdatei =
  `logs/<muster>.status`-Nennung im Text (Platzhalter wie `$Seed`, `<N>` werden
  zu Mustern). Eine neue Kette ist damit eine neue Aufgabe.
- Statusdateien logs/*.status ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit>
  [wanduhr_s <n>]", "FEHLER <Schritt> <Code> <Zeit>"). Die Dateien sind
  gitignoriert; das Dashboard zeigt den Stand der Maschine, auf der es erzeugt
  wurde. "laeuft" heisst: Statusdatei sagt laeuft, der Prozess wird NICHT geprueft.
- Arena-Artefakte evaluations/artifacts: der neueste Tessa-Gate je Entity-Modell
  (gate_/paired_<modell>sN_vs_tessa_live_s<seed>*.json) samt Begleitdateien
  (_columns, _rounds, _plate_points). Nichts wird gerechnet ausser n-gewichteten
  Mitteln ueber die Seeds.

CLI:
    python tools/generate_dashboard.py              # docs/dashboard.html schreiben
    python tools/generate_dashboard.py --watch 60   # alle 60 s neu schreiben
    python tools/generate_dashboard.py --stdout     # nur ausgeben
"""
from __future__ import annotations

import argparse
import datetime as dt
import html
import json
import math
import re
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO_ROOT / "tools"))

import generate_prereg_index as gpi  # noqa: E402
import dashboard_referee_edge as dre  # noqa: E402
import prereg_todo_line as ptl  # noqa: E402

OUT_PATH = REPO_ROOT / "docs" / "dashboard.html"
CHAINS_DIR = REPO_ROOT / "tools" / "chains"
LOGS_DIR = REPO_ROOT / "logs"
ARTIFACT_DIR = REPO_ROOT / "evaluations" / "artifacts"

FRESH_DAYS = 1  # Kette ohne Statusdatei zaehlt nur als "bereit", wenn juenger (Tage) und mit Prereg
DONE_MAX_ROWS = 30  # Tab "Abgeschlossen": nur die juengsten fertigen Laeufe (die Chronik steht in archive/history.md)
TRUNC_QUESTION = 170
TRUNC_EVIDENCE = 150

ISO_RE = re.compile(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d")
WALL_RE = re.compile(r"wanduhr_s\s+([0-9.]+)")
PREREG_REF_RE = re.compile(r"PREREG_([A-Za-z0-9_]+)\.md")
STATUS_REF_RE = re.compile(r"logs/([\w\-\$\(\)<>\{\}\.]+?)\.status")
PLACEHOLDER_RE = re.compile(r"\$\([^)]*\)|\$\{[^}]*\}|\$\w+|<[^>]+>|\{[^}]*\}")

# Teile des Tessa-Vergleichs und die Stichwoerter, mit denen ein Prereg-Kopf
# (Name + Frage + Beleg) einem Teil zugeordnet wird. Absichtlich eng gehalten.
PART_KEYWORDS = {
    "runde2": r"Runde 2|\bR2\b",
    "runde3": r"Runde 3|\bR3\b",
    "runde4": r"Runde 4|\bR4\b",
    "runde5": r"Runde 5|\bR5\b|round5",
    "reihen": r"Musterreihe|Reihenauslastung|Reihen-Praeferenz|lange Reihe|long.?row",
    "spalten": r"Spalte|column",
    "strafleiste": r"Strafleiste",
    "platten": r"Wertungsplatte|Plattenpunkt|Spezialfeld|plate",
    "tiling": r"[Tt]iling",
}
TEAM_TAG_RE = re.compile(r"<!--\s*DASHBOARD:\s*teile\s*=\s*([\w,\s]+?)\s*-->")
# Zeile 2 oder 3 einer Prereg: Restaufgaben, durch Semikolon getrennt (kein "|" und kein "-->")
TODO_RE = ptl.TODO_RE
# Weg 1: Stichwort im Kopf (nur wenn keine OFFEN-Zeile da ist); "Nutzer-Entscheid <Datum>" ist schon entschieden
USER_WAIT_RE = re.compile(r"beim Nutzer|Nutzer-Entscheid(?!\s*\d{4})|Nutzer-Wort")
# Ein OFFEN-Punkt wartet auf den Nutzer nur, wenn er es sagt (tools/prereg_todo_line.py, USER_WAIT_ITEM_RE).


# --------------------------------------------------------------------------
# Quellen: Preregs, Ketten, Statusdateien
# --------------------------------------------------------------------------

@dataclass
class Prereg:
    key: str          # ohne PREREG_ und .md
    file: str
    status: str
    question: str
    evidence: str
    parts: set = field(default_factory=set)
    todos: list = field(default_factory=list)
    user_wait: str = ""   # "" | "explizit" (OFFEN-Zeile) | "Stichwort" (Kopf)
    todo_problems: list = field(default_factory=list)  # Befunde der Hygiene-Pruefung (prereg_todo_line)


@dataclass
class StatusFile:
    name: str         # Dateiname ohne .status
    state: str        # laeuft / fertig / FEHLER / ABGEBROCHEN / wartet / pausiert / unbekannt
    step: str
    when: str
    wall_s: float | None
    raw: str
    mtime: float = 0.0   # Aenderungszeit der Statusdatei (verwaiste Status altern damit)


@dataclass
class Chain:
    file: str
    title: str
    prereg: str | None
    machine: str
    patterns: list
    mtime: float
    statuses: list = field(default_factory=list)


def load_preregs(eval_dir: Path | None = None) -> dict[str, Prereg]:
    eval_dir = eval_dir or gpi.PREREG_DIR
    result: dict[str, Prereg] = {}
    for p in sorted(eval_dir.glob("PREREG_*.md")):
        if p.name == "PREREG_INDEX.md":
            continue
        text = p.read_text(encoding="utf-8", errors="replace")
        parsed = gpi.parse_status_header(text)
        if parsed is None:
            continue
        status, question, evidence = parsed
        key = p.name[len("PREREG_"):-len(".md")]
        pr = Prereg(key, p.name, status, question, evidence)
        top = "\n".join(text.split("\n", 4)[1:4])  # Zeilen 2 bis 4, die Zeile 1 traegt den Kopf
        pr.parts = detect_parts(key + " " + question + " " + evidence, top)
        items = ptl.parse_todo_items(top)
        if items is not None:
            pr.todos = [t for t in items if not ptl.is_none_item(t)]
            pr.todo_problems = ptl.lint_todo_items(status, items)
            if status == "OFFEN" and any(ptl.item_waits_for_user(t) for t in pr.todos):
                pr.user_wait = "explizit"
        elif status == "OFFEN" and USER_WAIT_RE.search(question + " " + evidence):
            pr.user_wait = "Stichwort"
        result[key] = pr
    return result


def detect_parts(head_text: str, file_head: str) -> set:
    m = TEAM_TAG_RE.search(file_head)
    if m:
        return {t.strip() for t in m.group(1).split(",") if t.strip()}
    return {k for k, rx in PART_KEYWORDS.items() if re.search(rx, head_text)}


def parse_status(name: str, text: str) -> StatusFile:
    raw = " ".join(text.split())
    first = raw.split(" ", 1)[0] if raw else ""
    state = first if first in ("laeuft", "fertig", "FEHLER", "ABGEBROCHEN", "wartet", "pausiert") else "unbekannt"
    m = ISO_RE.search(raw)
    w = WALL_RE.search(raw)
    step = ""
    if state in ("laeuft", "FEHLER", "ABGEBROCHEN"):
        rest = raw.split(" ", 1)[1] if " " in raw else ""
        step = rest.split(" seit ")[0] if state == "laeuft" else rest
        step = ISO_RE.sub("", step).strip()
    return StatusFile(name, state, step, m.group(0) if m else "",
                      float(w.group(1)) if w else None, raw)


def load_statuses(logs_dir: Path | None = None) -> list[StatusFile]:
    logs_dir = logs_dir or LOGS_DIR
    out = []
    for p in sorted(logs_dir.glob("*.status")):
        try:
            st = parse_status(p.stem, p.read_text(encoding="utf-8", errors="replace"))
            st.mtime = p.stat().st_mtime
            out.append(st)
        except OSError:
            continue
    return out


def status_pattern(ref: str) -> tuple[re.Pattern, int] | None:
    """Statusdatei-Nennung (mit Platzhaltern) -> (Regex, Laenge des festen Teils)."""
    parts = PLACEHOLDER_RE.split(ref)
    literal = sum(len(x) for x in parts)
    if literal < 4:
        return None
    return re.compile(".+".join(re.escape(x) for x in parts)), literal


def resolve_constants(ref: str, text: str) -> str:
    """Setzt in eine Statusdatei-Nennung die Skript-Konstanten ein (`$prefix = "g4_wcheck"`, genau eine Zuweisung).
    Ohne das wird `logs/$($prefix)_arena_s$Seed.status` zu `.+_arena_s.+` und zieht JEDE Arena-Statusdatei an.
    Variablen im Wert (`"g4_$Cell"`) bleiben Platzhalter."""
    for name in set(re.findall(r"\$\(?\$?(\w+)", ref)):
        values = re.findall(rf'^[ \t]*\${name}[ \t]*=[ \t]*"([^"\n]*)"[ \t]*$', text, re.M)
        if len(values) == 1:
            # `$Cell` im Wert abgrenzen, sonst liest der Platzhalter `$Cell_arena_s` als EINEN Namen
            values = [re.sub(r"\$(\w+)", r"$($\1)", values[0])]
            ref = re.sub(rf"\$\(\${name}\)|\${name}\b", lambda _m: values[0], ref)
    return ref


def load_chains(chains_dir: Path | None = None) -> list[Chain]:
    chains_dir = chains_dir or CHAINS_DIR
    out = []
    for p in sorted(chains_dir.iterdir()):
        remote = p.name.endswith("_remote.md")
        if not (p.suffix == ".ps1" or remote):
            continue
        text = p.read_text(encoding="utf-8", errors="replace")
        lines = text.splitlines()
        title = ""
        for ln in lines[:6]:
            s = ln.strip().lstrip("#").strip()
            if s:
                title = s
                break
        head = "\n".join(lines[:40])
        m = PREREG_REF_RE.search(head) or PREREG_REF_RE.search(text)
        patterns = []
        seen = set()
        for ref in STATUS_REF_RE.findall(text):
            pat = status_pattern(resolve_constants(ref, text))
            if pat and pat[0].pattern not in seen:
                seen.add(pat[0].pattern)
                patterns.append((pat[0], pat[1], text.find(ref)))
        out.append(Chain(
            file=p.name, title=title[:150], prereg=m.group(1) if m else None,
            machine="zweite Maschine" if remote else "Hauptmaschine",
            patterns=patterns, mtime=p.stat().st_mtime))
    return out


def assign_statuses(chains: list[Chain], statuses: list[StatusFile]) -> list[StatusFile]:
    """Haengt jede Statusdatei an die Kette(n) mit dem laengsten festen Musterteil. Nennen mehrere Ketten
    die Datei gleich genau (typisch: Skript und `_remote.md`-Anweisung desselben Laufs), bekommt sie JEDE
    davon; sonst stuende die andere als "bereit, noch keine Statusdatei" im Dashboard, obwohl der Lauf
    fertig ist. Je Kette zaehlt ihre beste Nennung. Rueckgabe: Dateien ohne Kette."""
    orphans = []
    for st in statuses:
        best_lit, winners = None, []
        for ch in chains:
            lits = [lit for rx, lit, pos in ch.patterns if rx.fullmatch(st.name)]
            if not lits:
                continue
            lit = max(lits)
            if best_lit is None or lit > best_lit:
                best_lit, winners = lit, [ch]
            elif lit == best_lit:
                winners.append(ch)
        if winners:
            for ch in winners:
                ch.statuses.append(st)
        else:
            orphans.append(st)
    return orphans


# --------------------------------------------------------------------------
# Aufgaben ableiten
# --------------------------------------------------------------------------

@dataclass
class Task:
    chain: Chain | None
    title: str
    prereg: str | None
    machine: str
    active: bool
    statuses: list
    note: str = ""

    @property
    def newest(self) -> str:
        return max((s.when for s in self.statuses), default="")


def build_tasks(chains: list[Chain], orphans: list[StatusFile], now: dt.datetime) -> list[Task]:
    tasks = []
    for ch in chains:
        if ch.statuses:
            active = any(s.state != "fertig" for s in ch.statuses)
            tasks.append(Task(ch, ch.title, ch.prereg, ch.machine, active, ch.statuses))
        else:
            age_d = (now.timestamp() - ch.mtime) / 86400
            if age_d <= FRESH_DAYS and ch.prereg:
                note = ("Status liegt auf der zweiten Maschine" if ch.machine == "zweite Maschine"
                        else "bereit, noch keine Statusdatei")
                tasks.append(Task(ch, ch.title, ch.prereg, ch.machine, True, [], note))
    for st in orphans:
        # Ohne Kette schreibt niemand mehr in die Statusdatei: unveraendert seit mehr als FRESH_DAYS heisst
        # verwaist (Kette geloescht oder Lauf verlassen), nicht aktiv. Sie wandert nach "Abgeschlossen".
        stale = st.mtime and (now.timestamp() - st.mtime) / 86400 > FRESH_DAYS
        active = st.state != "fertig" and not stale
        note = "Statusdatei ohne Kette" + (", verwaist" if stale and st.state != "fertig" else "")
        tasks.append(Task(None, st.name, None, "Hauptmaschine", active, [st], note))
    return tasks


# --------------------------------------------------------------------------
# Tessa gegen Entity-Linie: Arena-Artefakte
# --------------------------------------------------------------------------

# Praefix frei: gate_/paired_ (Tor-Arenen) oder ein Ketten-Praefix wie g3_b06_tessa_t78_ (Ketten-Arenen gegen Tessa)
GATE_RE = re.compile(r"^(?:.*_)?(g(\d+)-b(\d+))s(\d)_vs_tessa_live_s(\d+).*\.json$")
COMPANION_KINDS = ("columns", "rounds", "plate_points")


def find_companion(art_dir: Path, main: Path, model: str, seed_tag: str, kind: str) -> Path | None:
    cands = sorted(p for p in art_dir.glob("*.json")
                   if kind in p.name and model in p.name and seed_tag in p.name and p != main)
    for p in cands:
        with p.open("rb") as fh:
            head = fh.read(8000).decode("utf-8", errors="replace")
        if main.name in head:
            return p
    return None


def _wmean(pairs):
    """[(n, mean, se)] -> (n, gewichtetes Mittel, se des Mittels)."""
    tot = sum(n for n, _, _ in pairs)
    if not tot:
        return 0, float("nan"), float("nan")
    mean = sum(n * m for n, m, _ in pairs) / tot
    se = math.sqrt(sum((n * s) ** 2 for n, _, s in pairs)) / tot
    return tot, mean, se


def load_seed(art_dir: Path, main: Path, entity: str, model: str, seed_tag: str) -> dict:
    d = json.loads(main.read_text(encoding="utf-8"))
    out = {"main": main.name, "entity": entity, "n_games": d.get("n_games_total"),
           "sprt": None if d.get("fixed_length") else d.get("sprt_verdict")}
    plate = find_companion(art_dir, main, model, seed_tag, "plate_points")
    cols = find_companion(art_dir, main, model, seed_tag, "columns")
    rnds = find_companion(art_dir, main, model, seed_tag, "rounds")
    out["companions"] = [p.name for p in (plate, cols, rnds) if p]
    if plate:
        pj = json.loads(plate.read_text(encoding="utf-8"))
        rep = next(iter(pj["modell_reports"].values()))["modelle"]
        out["plate"] = {side: rep[side] for side in rep if side == entity or side == "tessa_live"}
    if cols:
        cj = json.loads(cols.read_text(encoding="utf-8"))
        arm = next(iter(cj["arme"].values()))
        out["cols"] = {s: {"n": v["n"], "volle_spalten": v["volle_spalten"], **v["kennzahlen_mittel"]}
                       for s, v in arm["seiten"].items()}
    if rnds:
        rj = json.loads(rnds.read_text(encoding="utf-8"))
        rep = rj["reports"][0]
        # B = Tessa, A = Entity (Etikett "tessa_live gegen <entity>"); mean = B minus A
        rows = {}
        a_is_entity = entity in rep["name_a"]
        for r in rep["rows"]:
            rows[(r["metric"], r["round"])] = r
        out["rounds"] = {"rows": rows, "a_is_entity": a_is_entity}
    return out


def find_entity_comparison(art_dir: Path | None = None) -> dict | None:
    """Neuester Tessa-Gate: hoechste (Generation, b-Nummer) mit mindestens einem Seed."""
    art_dir = art_dir or ARTIFACT_DIR
    if not art_dir.exists():
        return None
    models: dict[str, list] = {}
    for p in art_dir.iterdir():
        m = GATE_RE.match(p.name)
        if m and not re.search(r"_(columns|rounds|plate_points|chips)", p.name):
            models.setdefault(m.group(1), []).append((int(m.group(4)), m.group(5), p))
    if not models:
        return None

    def rank(k):
        g = re.match(r"g(\d+)-b(\d+)", k)
        return int(g.group(1)), int(g.group(2))

    model = max(models, key=rank)
    seeds = []
    for sn, seed, p in sorted(models[model]):
        seeds.append(load_seed(art_dir, p, f"{model}s{sn}", f"{model}s{sn}", "s" + seed))
    return {"model": model, "seeds": seeds}


def pool_comparison(cmp_: dict) -> dict:
    """Mittel ueber die Seeds, n-gewichtet. Alle Werte: Entity und Tessa getrennt."""
    seeds = cmp_["seeds"]
    res = {"model": cmp_["model"], "files": [s["main"] for s in seeds],
           "companions": [c for s in seeds for c in s["companions"]],
           "n_games": sum(s["n_games"] or 0 for s in seeds),
           "sprt": any(s["sprt"] for s in seeds)}

    # Margin gesamt (Entity minus Tessa), Punkte je Partie
    pm = [(s["plate"][s["entity"]]["marge"]["n"], s["plate"][s["entity"]]["marge"]["mittel"],
           s["plate"][s["entity"]]["marge"]["se"]) for s in seeds if "plate" in s]
    if pm:
        n, m, se = _wmean(pm)
        res["margin"] = {"n": n, "mean": m, "se": se}

    # je Runde (Entity minus Tessa)
    rounds = {}
    for metric in ("net", "tiling_points", "special_points", "penalty"):
        for r in range(1, 6):
            vals = []
            for s in seeds:
                rr = s.get("rounds")
                row = rr and rr["rows"].get((metric, r))
                if row:
                    # mean im Artefakt = B minus A; Entity minus Tessa wird direkt aus den Seitenmitteln gebildet
                    ent = row["mean_a"] if rr["a_is_entity"] else row["mean_b"]
                    tes = row["mean_b"] if rr["a_is_entity"] else row["mean_a"]
                    vals.append((row["n_boards_per_side"], ent, tes, ent - tes, row["se"]))
            if vals:
                n = sum(v[0] for v in vals)
                res_r = rounds.setdefault(metric, {})
                res_r[r] = {
                    "n": n,
                    "entity": sum(v[0] * v[1] for v in vals) / n,
                    "tessa": sum(v[0] * v[2] for v in vals) / n,
                    "diff": sum(v[0] * v[3] for v in vals) / n,
                    "se": math.sqrt(sum((v[0] * v[4]) ** 2 for v in vals)) / n,
                }
    res["rounds"] = rounds

    # Kennzahlen aus den Spalten-Artefakten (n-gewichtetes Mittel der Seed-Mittel)
    cols: dict[str, dict[str, float]] = {"entity": {}, "tessa": {}}
    for who in ("entity", "tessa"):
        keys = set()
        for s in seeds:
            side = s["entity"] if who == "entity" else "tessa_live"
            keys |= set(s.get("cols", {}).get(side, {}))
        for k in keys - {"n"}:
            vals = []
            for s in seeds:
                side = s["entity"] if who == "entity" else "tessa_live"
                c = s.get("cols", {}).get(side)
                if c and isinstance(c.get(k), (int, float)):
                    vals.append((c["n"], c[k], 0.0))
            if vals:
                cols[who][k] = _wmean(vals)[1]
    res["cols"] = cols

    # Punkte je Wertungsplatten-Kriterium (Mittel je Partie, in denen aktiv)
    plate: dict[str, dict[str, float]] = {"entity": {}, "tessa": {}}
    for who in ("entity", "tessa"):
        crit = set()
        for s in seeds:
            side = s["entity"] if who == "entity" else "tessa_live"
            crit |= set(s.get("plate", {}).get(side, {}).get("je_kriterium", {}))
        for c in crit:
            vals = []
            for s in seeds:
                side = s["entity"] if who == "entity" else "tessa_live"
                v = s.get("plate", {}).get(side, {}).get("je_kriterium", {}).get(c)
                if v:
                    vals.append((v["n"], v["mittel"], v["se"]))
            if vals:
                plate[who][c] = _wmean(vals)[1]
    res["criteria"] = plate
    for who, key in (("entity", "entity"), ("tessa", "tessa")):
        for field_, label in (("punkte", "punkte"), ("boden", "boden"), ("platten", "platten_summe"),
                              ("plazierung", "tiling_summe"), ("spezial_bonus", "spezial_bonus")):
            vals = []
            for s in seeds:
                side = s["entity"] if who == "entity" else "tessa_live"
                v = s.get("plate", {}).get(side, {}).get(field_)
                if v:
                    vals.append((v["n"], v["mittel"], v["se"]))
            if vals:
                res.setdefault("totals", {}).setdefault(who, {})[label] = _wmean(vals)[1]
    return res


# --------------------------------------------------------------------------
# HTML
# --------------------------------------------------------------------------

def esc(s) -> str:
    return html.escape(str(s), quote=True)


def trunc(s: str, n: int) -> str:
    s = " ".join(s.split())
    return s if len(s) <= n else s[: n - 1].rstrip() + "..."


def fmt(v, nd=2, sign=False) -> str:
    if v is None or (isinstance(v, float) and math.isnan(v)):
        return "-"
    return f"{v:+.{nd}f}" if sign else f"{v:.{nd}f}"


def fmt_time(iso: str) -> str:
    return iso.replace("T", " ")[:16] if iso else ""


def badge(state: str) -> str:
    cls = {"laeuft": "run", "FEHLER": "err", "fertig": "ok"}.get(state, "idle")
    label = {"laeuft": "laeuft", "FEHLER": "FEHLER", "fertig": "fertig", "ABGEBROCHEN": "abgebrochen"}.get(state, state)
    return f'<span class="b {cls}">{esc(label)}</span>'


def short_names(statuses: list[StatusFile]) -> dict[str, str]:
    names = [s.name for s in statuses]
    if len(names) < 2:
        return {n: n for n in names}
    pre = 0
    while all(len(n) > pre and n[pre] == names[0][pre] for n in names):
        pre += 1
    pre = names[0].rfind("_", 0, pre) + 1 if pre else 0
    return {n: n[pre:] or n for n in names}


def task_rows(tasks: list[Task]) -> str:
    rows = []
    for t in tasks:
        sts = t.statuses
        sn = short_names(sts)
        chips = []
        for s in sorted(sts, key=lambda x: x.name):
            extra = []
            if s.step:
                extra.append(s.step)
            if s.when:
                extra.append(fmt_time(s.when))
            if s.wall_s is not None and s.state == "fertig":
                extra.append(f"{s.wall_s / 3600:.1f} h")
            tip = esc(f"logs/{s.name}.status: {s.raw}")
            chips.append(f'<span class="chip" title="{tip}">{badge(s.state)} {esc(sn[s.name])}'
                         f'<i>{esc(" · ".join(extra))}</i></span>')
        if not chips and t.note:
            chips.append(f'<span class="chip">{badge("bereit")} <i>{esc(t.note)}</i></span>')
        src = esc(t.chain.file) if t.chain else "-"
        rows.append(
            f'<div class="task"><div class="tt">{esc(trunc(t.title, 110))}</div>'
            f'<div class="tm">{esc(t.machine)} · <code>{src}</code></div>'
            f'<div class="chips">{"".join(chips)}</div></div>')
    return "".join(rows)


def prereg_link(pr: Prereg) -> str:
    return f'<a href="../evaluations/{esc(pr.file)}"><code>{esc(pr.key)}</code></a>'


def user_badge(p: Prereg) -> str:
    if not p.user_wait:
        return ""
    tip = "aus der OFFEN-Zeile" if p.user_wait == "explizit" else "Stichwort im Prereg-Kopf, nicht bestaetigt"
    return f' <span class="b user" title="{tip}">wartet auf Nutzer{"" if p.user_wait == "explizit" else " ?"}</span>'


def todo_list(p: Prereg) -> str:
    if not p.todos:
        return ""
    warn = ""
    if p.todo_problems:
        warn = (f' <span class="b err" title="{esc(" | ".join(p.todo_problems))}">OFFEN-Zeile unsauber '
                f'({len(p.todo_problems)})</span>')
    return warn + "<ul class=\"todo\">" + "".join(f"<li>{esc(trunc(t, 200))}</li>" for t in p.todos) + "</ul>"


def render_active(preregs, tasks) -> str:
    by_prereg: dict[str | None, list[Task]] = {}
    for t in tasks:
        by_prereg.setdefault(t.prereg, []).append(t)
    open_preregs = [p for p in preregs.values() if p.status == "OFFEN"]
    with_task, without = [], []
    for p in sorted(open_preregs, key=lambda x: x.key):
        act = [t for t in by_prereg.get(p.key, []) if t.active]
        (with_task if (act or p.todos or p.user_wait) else without).append((p, act))
    # laufende zuerst, Fehler ganz oben
    def urgency(item):
        sts = [s.state for t in item[1] for s in t.statuses]
        return (0 if "FEHLER" in sts else 1 if "laeuft" in sts else 2 if item[0].todos else 3, item[0].key)
    with_task.sort(key=urgency)

    out = []
    for p, act in with_task:
        out.append(
            f'<section class="card"><h3>{prereg_link(p)}{user_badge(p)}</h3>'
            f'<p class="q">{esc(trunc(p.question, TRUNC_QUESTION))}</p>{todo_list(p)}{task_rows(act)}</section>')
    loose = [t for t in by_prereg.get(None, []) + [t for k, v in by_prereg.items()
             if k is not None and k not in preregs for t in v] if t.active]
    if loose:
        out.append(f'<section class="card"><h3>ohne Prereg</h3>{task_rows(loose)}</section>')
    if without:
        items = "".join(
            f'<li>{prereg_link(p)} <span class="q">{esc(trunc(p.question, 120))}</span></li>'
            for p, _ in without)
        out.append(f'<details class="card"><summary>{len(without)} offene Preregs ohne laufende Aufgabe</summary>'
                   f'<ul>{items}</ul></details>')
    if not out:
        out.append('<p class="q">Keine aktiven Aufgaben.</p>')
    return "".join(out)


def render_done(preregs, tasks) -> str:
    done_all = sorted((t for t in tasks if not t.active), key=lambda t: t.newest, reverse=True)
    done_tasks = done_all[:DONE_MAX_ROWS]
    out = [f'<h2>Fertige Laeufe (die letzten {len(done_tasks)} von {len(done_all)})</h2>']
    if done_tasks:
        rows = []
        for t in done_tasks:
            pr = preregs.get(t.prereg)
            link = prereg_link(pr) if pr else "-"
            wall = sum(s.wall_s or 0 for s in t.statuses) / 3600
            rows.append(
                f'<tr><td>{esc(fmt_time(t.newest))}</td><td>{esc(trunc(t.title, 100))}</td>'
                f'<td>{len(t.statuses)}</td><td>{wall:.1f}</td><td>{esc(t.machine)}</td><td>{link}</td></tr>')
        out.append('<table><tr><th>zuletzt</th><th>Kette</th><th>Laeufe</th><th>Wanduhr h</th>'
                   '<th>Maschine</th><th>Prereg</th></tr>' + "".join(rows) + "</table>")
    else:
        out.append('<p class="q">Keine.</p>')
    for status, title in (("ENTSCHIEDEN", "Entschiedene Preregs"), ("UEBERHOLT", "Ueberholte Preregs")):
        items = sorted((p for p in preregs.values() if p.status == status), key=lambda x: x.key)
        rows = "".join(
            f'<tr><td>{prereg_link(p)}</td><td>{esc(trunc(p.question, 110))}</td>'
            f'<td>{esc(trunc(p.evidence, TRUNC_EVIDENCE))}</td></tr>' for p in items)
        out.append(f'<h2>{title} ({len(items)})</h2><table><tr><th>Prereg</th><th>Frage</th>'
                   f'<th>Beleg</th></tr>{rows}</table>')
    return "".join(out)


def part_chips(part: str, preregs: dict[str, Prereg], running: set[str]) -> str:
    keys = sorted(p.key for p in preregs.values() if p.status == "OFFEN" and part in p.parts)
    return "".join(
        f'<a class="pc {"live" if k in running else ""}" href="../evaluations/{esc(preregs[k].file)}" '
        f'title="{esc(trunc(preregs[k].question, 140))}">{esc(k.replace("entity_", ""))}</a>'
        for k in keys[:4]) + (f'<span class="pc more">+{len(keys) - 4}</span>' if len(keys) > 4 else "")


def render_rounds_svg(pc: dict) -> str:
    net = pc["rounds"].get("net", {})
    if not net:
        return ""
    w, h, pad = 520, 190, 34
    amp = max(abs(v["diff"]) + 1.96 * v["se"] for v in net.values()) or 1.0
    amp *= 1.1
    zero = h / 2
    scale = (h / 2 - 22) / amp
    bw = (w - 2 * pad) / 5
    parts = [f'<svg viewBox="0 0 {w} {h}" role="img" aria-label="Margin je Runde, Entity minus Tessa">',
             f'<line x1="{pad}" x2="{w - pad // 2}" y1="{zero}" y2="{zero}" class="ax"/>']
    for r in range(1, 6):
        v = net.get(r)
        x = pad + (r - 1) * bw + bw * 0.2
        parts.append(f'<text x="{x + bw * 0.3}" y="{h - 4}" class="lb" text-anchor="middle">R{r}</text>')
        if not v:
            continue
        top = zero - max(v["diff"], 0) * scale
        height = abs(v["diff"]) * scale
        cls = "pos" if v["diff"] >= 0 else "neg"
        parts.append(f'<rect x="{x}" y="{top if v["diff"] >= 0 else zero}" width="{bw * 0.6}" '
                     f'height="{max(height, 0.5)}" class="{cls}"><title>R{r}: {fmt(v["diff"], 2, True)} '
                     f'(se {fmt(v["se"])}, n {v["n"]} Bretter je Seite)</title></rect>')
        lo, hi = v["diff"] - 1.96 * v["se"], v["diff"] + 1.96 * v["se"]
        cx = x + bw * 0.3
        parts.append(f'<line x1="{cx}" x2="{cx}" y1="{zero - hi * scale}" y2="{zero - lo * scale}" class="wh"/>')
        ty = zero - hi * scale - 4 if v["diff"] >= 0 else zero - lo * scale + 11
        parts.append(f'<text x="{cx}" y="{ty}" class="vl" text-anchor="middle">{fmt(v["diff"], 2, True)}</text>')
    parts.append("</svg>")
    return "".join(parts)


def render_compare(pc: dict | None, preregs, running: set[str]) -> str:
    if pc is None:
        return '<section class="hero"><h2>Tessa gegen Entity-Linie</h2><p class="q">Kein Tessa-Gate-Artefakt gefunden.</p></section>'
    mg = pc.get("margin")
    head = ""
    if mg:
        z = mg["mean"] / mg["se"] if mg["se"] else float("nan")
        head = (f'<div class="big"><span>{fmt(mg["mean"], 2, True)}</span> Punkte je Partie, '
                f'Entity <b>{esc(pc["model"])}</b> minus {esc(pc.get("opponent", "Tessa"))}'
                f'<small>se {fmt(mg["se"])}, z {fmt(z, 1)}, n {mg["n"]} {esc(pc.get("n_unit", "Bretter"))} (beide Seeds)'
                f'{", SPRT-Fruehstopp: Quote als Staerkeschaetzer verzerrt" if pc["sprt"] else ""}</small></div>')
    rnd = pc["rounds"]
    rrows = []
    for metric, label, part in (("net", "Margin je Runde", None), ("tiling_points", "Tiling-Punkte", "tiling"),
                                ("special_points", "Spezial-Punkte", "platten"), ("penalty", "Rundenstrafe", "strafleiste"),
                                ("floor_stones", "Steine Strafleiste", "strafleiste")):
        if metric not in rnd:
            continue
        flip = metric in ("penalty", "floor_stones")  # weniger Strafe ist besser: Vorzeichen der Farbe drehen
        cells = "".join(f'<td class="{"pos" if (rnd[metric][r]["diff"] >= 0) != flip else "neg"}">'
                        f'{fmt(rnd[metric][r]["diff"], 2, True)}</td>' if r in rnd[metric] else "<td>-</td>"
                        for r in range(1, 6))
        chips = part_chips(part, preregs, running) if part else ""
        rrows.append(f"<tr><th>{label}</th>{cells}<td>{chips}</td></tr>")
    round_tbl = (f'<table class="cmp"><tr><th>Entity minus {esc(pc.get("opponent", "Tessa"))}</th>' + "".join(f"<th>R{r}</th>" for r in range(1, 6))
                 + "<th>wird bearbeitet in</th></tr>" + "".join(rrows) + "</table>")
    round_chips = "".join(f'<div class="rc"><b>R{r}</b>{part_chips(f"runde{r}", preregs, running)}</div>'
                          for r in range(2, 6) if any(f"runde{r}" in p.parts for p in preregs.values() if p.status == "OFFEN"))

    c_e, c_t = pc["cols"]["entity"], pc["cols"]["tessa"]
    tot = pc.get("totals", {})
    def row(label, key, src_e, src_t, part, nd=2, lower_better=False, is_difference=False):
        e, t = src_e.get(key), src_t.get(key)
        if e is None or t is None:
            return ""
        # Eine Groesse, die selbst schon Entity minus Gegner ist (Margin), wird nicht noch einmal
        # differenziert: e - t waere die doppelte Margin.
        d = e if is_difference else e - t
        return (f'<tr><th>{label}</th><td>{fmt(t, nd)}</td><td>{fmt(e, nd)}</td>'
                f'<td class="{"pos" if (d >= 0) != lower_better else "neg"}">{fmt(d, nd, True)}</td>'
                f'<td>{part_chips(part, preregs, running) if part else ""}</td></tr>')
    te, tt = tot.get("entity", {}), tot.get("tessa", {})
    krows = [
        row("1 Zeilenfuellung (Summe)", "zeilen_fuellung_summe", c_e, c_t, "reihen"),
        row("1 Zeilen voll", "zeilen_voll", c_e, c_t, "reihen"),
        row("1 lange Reihen vollendet", "lange_reihen_vollendet", c_e, c_t, "reihen"),
        row("1 lange Reihen begonnen", "lange_reihen_begonnen", c_e, c_t, "reihen"),
        row("2 volle Spalten", "volle_spalten", c_e, c_t, "spalten"),
        row("2 Spalten &gt;= 4", "spalten_ge4", c_e, c_t, "spalten"),
        row("2 Spalten &gt;= 3", "spalten_ge3", c_e, c_t, "spalten"),
        row("2 max. Spaltenhoehe", "spalten_max_hoehe", c_e, c_t, "spalten"),
        row("3 Strafleiste gesamt", "strafleiste_gesamt", c_e, c_t, "strafleiste", lower_better=True),
        row("3 Strafpunkte (negativ)", "strafpunkte", c_e, c_t, "strafleiste"),
        row("1 Tiling-Platzierungen (Steine)", "reihen", c_e, c_t, "reihen"),
    ]
    for crit in sorted(pc["criteria"]["entity"]):
        krows.append(row(f"4 Platte: {esc(crit)}", crit, pc["criteria"]["entity"], pc["criteria"]["tessa"], "platten"))
    krows += [
        row("5 eigene Punkte", "punkte", c_e, c_t, None),
        row("6 Margin zum Gegner", "margin", c_e, c_t, None, is_difference=True),
    ]
    kpi = ('<table class="cmp"><tr><th>Kennzahl (je Partie)</th><th>Tessa</th><th>Entity</th><th>Entity-Tessa</th>'
           '<th>wird bearbeitet in</th></tr>' + "".join(x for x in krows if x) + "</table>")
    source = pc.get("source_note", "Begleitdateien (_plate_points, _columns, _rounds)")
    foot = (f'Quelle: {esc(", ".join(pc["files"]))} und {esc(source)} in '
            f'evaluations/artifacts. Grundmenge: Bretter je Seite und Seed ({pc["n_games"]} Partien), '
            f'Einheit: Punkte bzw. Anzahl je Partie, Runden je Brett und Runde. Mittel ueber die Seeds n-gewichtet. Gruen = Entity besser (bei Strafe: weniger). '
            f'Zuordnung zu Preregs: Stichwort im Prereg-Kopf oder Zeile-2-Tag '
            f'<code>&lt;!-- DASHBOARD: teile=tiling,spalten --&gt;</code>; gruen = Lauf aktiv.')
    return (f'<section class="hero"><h2>Tessa gegen Entity-Linie</h2>{head}'
            f'<div class="two"><div>{render_rounds_svg(pc)}<div class="rcs">{round_chips}</div></div>'
            f'<div>{round_tbl}</div></div>{kpi}<p class="foot">{foot}</p></section>')


CSS = """
:root{--bg:#fafaf8;--fg:#1d1d1b;--mu:#6b6b66;--card:#fff;--bd:#dddcd6;--pos:#2a7d55;--neg:#b5452f;--acc:#2f5fa8;
--run:#2f5fa8;--err:#b5452f;--ok:#2a7d55}
@media(prefers-color-scheme:dark){:root{--bg:#161615;--fg:#eceae4;--mu:#9a9992;--card:#1f1f1d;--bd:#3a3935;
--pos:#58c08c;--neg:#e0826b;--acc:#7da7e6;--run:#7da7e6;--err:#e0826b;--ok:#58c08c}}
*{box-sizing:border-box}body{margin:0;font:14px/1.45 system-ui,Segoe UI,sans-serif;background:var(--bg);color:var(--fg)}
main{max-width:1180px;margin:0 auto;padding:16px}
header{display:flex;justify-content:space-between;align-items:baseline;flex-wrap:wrap;gap:8px}
h1{font-size:20px;margin:0}h2{font-size:16px;margin:18px 0 8px}h3{font-size:14px;margin:0 0 4px}
.mu,.q,.foot,small{color:var(--mu)}.foot{font-size:12px}small{display:block;font-size:12px}
nav{display:flex;gap:4px;margin:12px 0;border-bottom:1px solid var(--bd)}
nav button{background:none;border:0;padding:8px 14px;font:inherit;color:var(--mu);cursor:pointer;border-bottom:2px solid transparent}
nav button.on{color:var(--fg);border-color:var(--acc)}
.card,.hero{background:var(--card);border:1px solid var(--bd);border-radius:8px;padding:12px 14px;margin:0 0 10px}
.task{border-top:1px solid var(--bd);padding:6px 0}.task:first-of-type{margin-top:6px}
.tt{font-weight:600}.tm{font-size:12px;color:var(--mu)}
.chips{display:flex;flex-wrap:wrap;gap:4px 8px;margin-top:4px}
.chip{font-size:12px;border:1px solid var(--bd);border-radius:12px;padding:1px 8px}.chip i{color:var(--mu);font-style:normal;margin-left:6px}
.b{font-size:11px;font-weight:600;border-radius:4px;padding:0 5px;color:#fff;background:var(--mu)}
.b.user{background:#b8860b}ul.todo{margin:4px 0;padding-left:18px}.b.run{background:var(--run)}.b.err{background:var(--err)}.b.ok{background:var(--ok)}
code{font-size:12px}a{color:var(--acc);text-decoration:none}a:hover{text-decoration:underline}
table{border-collapse:collapse;width:100%;font-size:13px;margin:6px 0}th,td{padding:3px 8px;border-bottom:1px solid var(--bd);text-align:right}
th:first-child,td:first-child{text-align:left}td:last-child,.cmp th:last-child{text-align:left}
th{font-weight:600;color:var(--mu)}.cmp th:first-child{color:var(--fg);font-weight:500}
.pos{color:var(--pos)}.neg{color:var(--neg)}
.big{font-size:15px;margin:2px 0 10px}.big span{font-size:30px;font-weight:700;color:var(--acc);margin-right:6px}
.two{display:grid;grid-template-columns:minmax(260px,520px) 1fr;gap:16px;align-items:start}
@media(max-width:820px){.two{grid-template-columns:1fr}}
svg{width:100%;height:auto}svg .ax{stroke:var(--mu);stroke-width:1}svg .wh{stroke:var(--fg);stroke-width:1.4}
svg rect.pos{fill:var(--pos)}svg rect.neg{fill:var(--neg)}svg .lb{fill:var(--mu);font-size:11px}svg .vl{fill:var(--fg);font-size:11px}
.pc{display:inline-block;font-size:11px;border:1px solid var(--bd);border-radius:10px;padding:0 6px;margin:1px 2px;color:var(--mu)}
.pc.live{border-color:var(--ok);color:var(--ok)}.rcs{display:flex;flex-wrap:wrap;gap:2px 10px;font-size:12px}
.rc b{margin-right:4px}details summary{cursor:pointer}ul{margin:6px 0;padding-left:18px}li{margin:2px 0}
.tab{display:none}.tab.on{display:block}
"""

JS = """
(function(){var bs=document.querySelectorAll('nav button'),ts=document.querySelectorAll('.tab');
function show(id){bs.forEach(function(b){b.classList.toggle('on',b.dataset.t===id)});
ts.forEach(function(t){t.classList.toggle('on',t.id===id)});history.replaceState(null,'','#'+id)}
bs.forEach(function(b){b.onclick=function(){show(b.dataset.t)}});
show(location.hash==='#done'?'done':'active');})();
"""


def render_page(preregs, tasks, pc, now: dt.datetime) -> str:
    running = {t.prereg for t in tasks if t.active and t.prereg and any(s.state == "laeuft" for s in t.statuses)}
    n_open = sum(1 for p in preregs.values() if p.status == "OFFEN")
    n_act = sum(1 for t in tasks if t.active)
    n_run = sum(1 for t in tasks for s in t.statuses if s.state == "laeuft")
    n_err = sum(1 for t in tasks for s in t.statuses if s.state == "FEHLER")
    n_user = sum(1 for p in preregs.values() if p.status == "OFFEN" and p.user_wait)
    err = f', <span class="neg">{n_err} FEHLER</span>' if n_err else ""
    body = (
        f'<header><h1>Mosaic-AI Dashboard</h1><span class="mu">Stand {now:%Y-%m-%d %H:%M} · '
        f'{n_open} offene Preregs · {n_user} wartet auf Nutzer · {n_act} aktive Ketten · {n_run} laufende Laeufe{err}</span></header>'
        f'<nav><button data-t="active">Aktiv</button><button data-t="done">Abgeschlossen</button></nav>'
        f'<div id="active" class="tab on">{render_compare(pc, preregs, running)}'
        f'<h2>Aktive Aufgaben je Prereg</h2>{render_active(preregs, tasks)}</div>'
        f'<div id="done" class="tab">{render_done(preregs, tasks)}</div>'
        f'<p class="foot">Erzeugt von tools/generate_dashboard.py aus Prereg-Koepfen, tools/chains, logs/*.status '
        f'(Prozess nicht geprueft) und Arena-Artefakten. Nicht von Hand editieren.</p>')
    return (f'<!DOCTYPE html><html lang="de"><head><meta charset="utf-8">'
            f'<meta name="viewport" content="width=device-width,initial-scale=1"><title>Mosaic-AI Dashboard</title>'
            f'<style>{CSS}</style></head><body><main>{body}</main><script>{JS}</script></body></html>\n')


def build(now: dt.datetime | None = None) -> str:
    now = now or dt.datetime.now()
    preregs = load_preregs()
    chains = load_chains()
    orphans = assign_statuses(chains, load_statuses())
    tasks = build_tasks(chains, orphans, now)
    cmp_ = find_entity_comparison(ARTIFACT_DIR)
    # Referee-Kanten gegen die eingefrorene Tessa (t106/t107 ff.) ersetzen den Gate, wenn ihr Modell neuer ist.
    edge = dre.find_referee_edge(ARTIFACT_DIR)
    if dre.prefer_referee(cmp_["model"] if cmp_ else None, edge):
        pc = dre.pool_referee_edge(edge)
    else:
        pc = pool_comparison(cmp_) if cmp_ else None
    return render_page(preregs, tasks, pc, now)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1])
    ap.add_argument("--watch", type=int, metavar="SEKUNDEN", help="alle N Sekunden neu schreiben")
    ap.add_argument("--stdout", action="store_true", help="nicht schreiben, ausgeben")
    ap.add_argument("--quiet", action="store_true")
    args = ap.parse_args()
    while True:
        page = build()
        if args.stdout:
            sys.stdout.buffer.write(page.encode("utf-8"))
        else:
            old = OUT_PATH.read_text(encoding="utf-8") if OUT_PATH.exists() else ""
            # der Stand-Zeitstempel allein ist keine Aenderung (kein Commit-Rauschen)
            strip = lambda t: re.sub(r"Stand \d{4}-\d\d-\d\d \d\d:\d\d", "Stand", t)
            if strip(old) != strip(page):
                OUT_PATH.parent.mkdir(parents=True, exist_ok=True)
                OUT_PATH.write_text(page, encoding="utf-8", newline="\n")
                if not args.quiet:
                    print(f"{OUT_PATH} geschrieben.")
            elif not args.quiet:
                print(f"{OUT_PATH} war bereits auf Stand.")
        if not args.watch:
            return 0
        time.sleep(args.watch)


if __name__ == "__main__":
    sys.exit(main())
