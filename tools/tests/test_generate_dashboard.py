# -*- coding: utf-8 -*-
"""Waechter fuer `tools/generate_dashboard.py`.

Grundmenge jedes Tests ist ein eigener tmp-Baum (Preregs, Ketten, logs,
Artefakte), nie der echte Projektbaum: ein Test, der vom Repo-Stand abhaengt,
ist eine Momentaufnahme. Stil unittest (der pre-push-Hook laeuft
`unittest discover -s tools/tests`, pytest ist nicht installiert).
"""
from __future__ import annotations

import datetime as dt
import json
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import generate_dashboard as gd  # noqa: E402

NOW = dt.datetime(2026, 12, 14, 12, 0, 0)


def write_prereg(ev: Path, key: str, status: str, question: str = "Frage?", extra: str = "") -> None:
    (ev / f"PREREG_{key}.md").write_text(
        f"<!-- STATUS: {status} | Frage: {question} | Beleg: Beleg. -->\n{extra}\n", encoding="utf-8")


def write_chain(ch: Path, name: str, prereg: str, status_ref: str, age_s: float = 3600) -> Path:
    p = ch / name
    p.write_text(f"# Lauf {name}\n# (evaluations/PREREG_{prereg}.md par.1)\n$s = \"{status_ref}\"\n",
                 encoding="utf-8")
    ts = NOW.timestamp() - age_s
    os.utime(p, (ts, ts))
    return p


def write_gate(art: Path, model: str, seed: str, entity_margin: float) -> None:
    ent, tes = f"{model}s1", "tessa_live"
    main = f"gate_{ent}_vs_tessa_live_s{seed}.json"
    stat = lambda m: {"n": 10, "mittel": m, "se": 1.0}  # noqa: E731
    (art / main).write_text(json.dumps({"n_games_total": 10, "sprt_verdict": ent}), encoding="utf-8")
    plate = {"aufruf": {"kuerzel": [main]}, "modell_reports": {main: {"modelle": {
        ent: {"marge": stat(entity_margin), "punkte": stat(60.0), "je_kriterium": {"Eckplatten": stat(9.0)}},
        tes: {"marge": stat(-entity_margin), "punkte": stat(55.0), "je_kriterium": {"Eckplatten": stat(10.0)}}}}}}
    cols = {"artefakt": main, "arme": {"(einarmig)": {"seiten": {
        ent: {"n": 10, "volle_spalten": 1.0, "kennzahlen_mittel": {"strafleiste_gesamt": 9.0}},
        tes: {"n": 10, "volle_spalten": 0.8, "kennzahlen_mittel": {"strafleiste_gesamt": 7.0}}}}}}
    # mean im Artefakt = B (Tessa) minus A (Entity)
    rows = [{"metric": "net", "round": r, "mean": -2.0, "se": 0.5, "z": -4.0, "mean_a": 1.0,
             "mean_b": -1.0, "n_boards_per_side": 10} for r in range(1, 6)]
    rnd = {"inputs": [main], "reports": [{"name_a": [ent], "name_b": [tes], "rows": rows}]}
    for kind, obj in (("plate_points", plate), ("columns", cols), ("rounds", rnd)):
        (art / f"gate_{ent}_vs_tessa_live_s{seed}_{kind}.json").write_text(json.dumps(obj), encoding="utf-8")


class DashboardTest(unittest.TestCase):
    def setUp(self):
        tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, tmp, True)
        self.ev, self.ch, self.lg = tmp / "evaluations", tmp / "chains", tmp / "logs"
        self.art = self.ev / "artifacts"
        for d in (self.ev, self.ch, self.lg, self.art):
            d.mkdir(parents=True)
        for obj, name, val in ((gd.gpi, "PREREG_DIR", self.ev), (gd, "CHAINS_DIR", self.ch),
                               (gd, "LOGS_DIR", self.lg), (gd, "ARTIFACT_DIR", self.art)):
            patcher = mock.patch.object(obj, name, val)
            patcher.start()
            self.addCleanup(patcher.stop)

    def tasks(self):
        chains = gd.load_chains()
        return gd.build_tasks(chains, gd.assign_statuses(chains, gd.load_statuses()), NOW)

    def page(self, tasks=(), pc=None):
        return gd.render_page(gd.load_preregs(), list(tasks), pc, NOW)

    def test_script_constant_in_status_name_is_resolved(self):
        """`$prefix` des Skripts wird eingesetzt; eine Arena-Kette zieht nicht die Status aller Arenen an."""
        for file, prefix in (("a.ps1", "g4_wcheck"), ("b.ps1", "g4_$Cell"), ("c.ps1", "g3_b31st")):
            (self.ch / file).write_text(f'# Titel PREREG_x.md\n$prefix = "{prefix}"\n'
                                        '$status = "logs/$($prefix)_arena_s$Seed.status"\n', encoding="utf-8")
        for name in ("g4_wcheck_arena_s1", "g4_b01_arena_s1", "g3_b31st_arena_s2", "g3_b14_arena_s1"):
            (self.lg / f"{name}.status").write_text("fertig 2026-12-23T01:00:00", encoding="utf-8")
        chains = gd.load_chains()
        orphans = gd.assign_statuses(chains, gd.load_statuses())
        got = {c.file: [s.name for s in c.statuses] for c in chains}
        self.assertEqual(got, {"a.ps1": ["g4_wcheck_arena_s1"], "b.ps1": ["g4_b01_arena_s1"], "c.ps1": ["g3_b31st_arena_s2"]})
        self.assertEqual([s.name for s in orphans], ["g3_b14_arena_s1"])
        self.assertEqual(gd.parse_status("x", "wartet auf y seit 2026-12-23T01:00:00").state, "wartet")

    def test_status_parsing(self):
        """`parse_status` (Zeilenvarianten) und `status_pattern` (Platzhalter): reine Funktionen."""
        with self.subTest(case="parse_laeuft"):
            r = gd.parse_status("x", "laeuft cache seit 2026-12-14T20:56:45\n")
            self.assertEqual((r.state, r.step, r.when), ("laeuft", "cache", "2026-12-14T20:56:45"))
        with self.subTest(case="parse_fertig"):
            f = gd.parse_status("x", "fertig 2026-12-14T09:31:24 wanduhr_s 5052.4")
            self.assertEqual((f.state, f.wall_s), ("fertig", 5052.4))
        with self.subTest(case="parse_fehler"):
            e = gd.parse_status("x", "FEHLER divergenz 1 2026-12-14T18:59:07")
            self.assertTrue(e.state == "FEHLER" and "divergenz" in e.step)
        with self.subTest(case="parse_empty"):
            self.assertEqual(gd.parse_status("x", "").state, "unbekannt")
        with self.subTest(case="pattern_placeholder"):
            rx, _ = gd.status_pattern("g3_b14_s$Seed")
            self.assertTrue(rx.fullmatch("g3_b14_s1"))
            self.assertFalse(rx.fullmatch("g3_b15_s1"))
        with self.subTest(case="pattern_only_placeholder"):
            self.assertIsNone(gd.status_pattern("$name"))  # nur Platzhalter: kein Muster

    def test_new_chain_is_task_and_finish_moves_it(self):
        write_prereg(self.ev, "alpha", "OFFEN", "Frage alpha")
        write_chain(self.ch, "run_a.ps1", "alpha", "logs/run_a_s$Seed.status")
        st = self.lg / "run_a_s1.status"
        st.write_text("laeuft rumpf seit 2026-12-14T10:00:00", encoding="utf-8")
        active, done = self.page(self.tasks()).split('id="active"')[1].split('id="done"')
        self.assertIn("run_a.ps1", active)
        self.assertNotIn("run_a.ps1", done)
        # Lauf wird fertig: wandert in den Tab "Abgeschlossen", ohne dass jemand etwas pflegt
        st.write_text("fertig 2026-12-14T11:00:00 wanduhr_s 3600", encoding="utf-8")
        active, done = self.page(self.tasks()).split('id="active"')[1].split('id="done"')
        self.assertNotIn("run_a.ps1", active.split("Aktive Aufgaben")[1])
        self.assertIn("Lauf run_a.ps1", done)

    def test_verdict_moves_prereg_to_done_tab(self):
        write_prereg(self.ev, "beta", "OFFEN", "Frage beta")
        before = self.page().split('id="done"')
        self.assertIn("Frage beta", before[0])
        write_prereg(self.ev, "beta", "ENTSCHIEDEN", "Frage beta")
        after = self.page().split('id="done"')
        self.assertNotIn("Frage beta", after[0].split("Aktive Aufgaben")[1])
        self.assertIn("Frage beta", after[1])

    def test_chain_without_status_only_when_fresh_and_with_prereg(self):
        write_prereg(self.ev, "gamma", "OFFEN")
        write_chain(self.ch, "fresh.ps1", "gamma", "logs/fresh_s$Seed.status")
        write_chain(self.ch, "old.ps1", "gamma", "logs/old_s$Seed.status", age_s=5 * 86400)
        (self.ch / "helper.ps1").write_text("# Hilfsskript ohne Prereg\n", encoding="utf-8")
        os.utime(self.ch / "helper.ps1", (NOW.timestamp() - 60,) * 2)
        self.assertEqual({t.chain.file for t in self.tasks()}, {"fresh.ps1"})

    def test_status_file_goes_to_longest_literal_match(self):
        write_prereg(self.ev, "delta", "OFFEN")
        write_chain(self.ch, "wide.ps1", "delta", "logs/g3_$name.status")
        write_chain(self.ch, "narrow.ps1", "delta", "logs/g3_plan_t_$name.status")
        (self.lg / "g3_plan_t_x.status").write_text("fertig 2026-12-14T01:00:00", encoding="utf-8")
        chains = gd.load_chains()
        gd.assign_statuses(chains, gd.load_statuses())
        self.assertEqual({c.file: len(c.statuses) for c in chains}, {"narrow.ps1": 1, "wide.ps1": 0})

    def test_comparison_picks_newest_model_and_pools_seeds(self):
        write_gate(self.art, "g2-b87", "20268713", 1.0)
        write_gate(self.art, "g3-b01", "20268713", 4.0)
        cmp_ = gd.find_entity_comparison()
        self.assertEqual(cmp_["model"], "g3-b01")
        pc = gd.pool_comparison(cmp_)
        self.assertAlmostEqual(pc["margin"]["mean"], 4.0)
        self.assertAlmostEqual(pc["rounds"]["net"][3]["diff"], 2.0)  # Entity minus Tessa
        self.assertAlmostEqual(pc["cols"]["entity"]["strafleiste_gesamt"], 9.0)
        self.assertAlmostEqual(pc["criteria"]["tessa"]["Eckplatten"], 10.0)
        self.assertTrue(pc["sprt"])

    def test_page_has_tabs_comparison_and_no_em_dash(self):
        write_prereg(self.ev, "eps", "OFFEN", "Strafleiste senken")
        write_gate(self.art, "g3-b01", "20268713", 4.0)
        pc = gd.pool_comparison(gd.find_entity_comparison())
        page = self.page(pc=pc)
        self.assertIn('data-t="active"', page)
        self.assertIn('data-t="done"', page)
        self.assertIn("Tessa gegen Entity-Linie", page)
        self.assertIn("+4.00", page)
        self.assertNotIn("\u2014", page)
        # Teil "strafleiste" wird dem Prereg per Stichwort zugeordnet
        self.assertIn('href="../evaluations/PREREG_eps.md"', page.split("Aktive Aufgaben")[0])

    def test_open_line_makes_prereg_active_and_marks_user_wait(self):
        write_prereg(self.ev, "eta", "OFFEN", "Frage eta",
                     extra="<!-- OFFEN: Messung laeuft; Verdikt beim Nutzer -->")
        write_prereg(self.ev, "theta", "OFFEN", "Frage theta ohne Zeile")
        pr = gd.load_preregs()
        self.assertEqual(pr["eta"].todos, ["Messung laeuft", "Verdikt beim Nutzer"])
        self.assertEqual(pr["eta"].user_wait, "explizit")
        active = self.page().split('id="active"')[1].split('id="done"')[0]
        card, rest = active.split("offene Preregs ohne laufende Aufgabe")[0], active
        self.assertIn("Messung laeuft", card)
        self.assertIn("wartet auf Nutzer", card)
        self.assertIn("theta", active.split("ohne laufende Aufgabe")[1])  # eingeklappt

    def test_prereg_side_rules(self):
        """Nebenregeln von `load_preregs`: explizites DASHBOARD-Tag und Nutzer-Wartekennzeichen."""
        write_prereg(self.ev, "zeta", "OFFEN", "Strafleiste senken",
                     extra="<!-- DASHBOARD: teile=spalten,tiling -->")
        write_prereg(self.ev, "iota", "OFFEN", "Frage", extra="")
        (self.ev / "PREREG_kappa.md").write_text(
            "<!-- STATUS: OFFEN | Frage: F | Beleg: Verdikt liegt beim Nutzer. -->\n", encoding="utf-8")
        (self.ev / "PREREG_lambda.md").write_text(
            "<!-- STATUS: OFFEN | Frage: F | Beleg: Nutzer-Entscheid 2026-12-11 gefallen. -->\n", encoding="utf-8")
        pr = gd.load_preregs()
        cases = [
            ("explicit_dashboard_tag_overrides_keywords", pr["zeta"].parts, {"spalten", "tiling"}),
            ("user_wait_keyword", pr["kappa"].user_wait, "Stichwort"),
            ("user_wait_not_for_dated_decisions", pr["lambda"].user_wait, ""),
            ("user_wait_empty_without_keyword", pr["iota"].user_wait, ""),
        ]
        for name, got, expected in cases:
            with self.subTest(case=name):
                self.assertEqual(got, expected)

    def test_no_artifacts_still_renders(self):
        self.assertIn("Kein Tessa-Gate-Artefakt", self.page())


if __name__ == "__main__":
    unittest.main()
