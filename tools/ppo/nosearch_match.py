# -*- coding: utf-8 -*-
"""tools/ppo/nosearch_match.py -- gepaarte Partien zweier Netze OHNE Suche ueber BatchEnv.

Zweck: Staerkevergleich in der suchfreien Entity-Linie (PREREG_ppo_entity_training.md par.5 P1:
"Siegquote gegen das eingefrorene Startnetz, beide ohne Suche, gepaart, Blockgroesse 5"; erster
Einsatz par.2a, Gen1 `_brierbest` gegen Epoche 12).

Paarung: jeder Seed wird zweimal gespielt, A einmal auf Sitz 0 und einmal auf Sitz 1 (Startspieler
je Seed fest). Ein Paar = diese zwei Partien. Bloecke aus `--block-size` Paaren; Block-z ueber den
Siegeranteil von A je Block (`gating_block_z.block_z`), dazu Punkte und Margin auf Block-Ebene.

Zugwahl: `--temperature 0` (Default) = argmax ueber die legalen IDs, damit ist ein Paar
deterministisch; `> 0` = Sampling mit dieser Temperatur (Seed `--seed`).

Achtung, Tiling: BatchEnv entscheidet ALLE Phasen ueber die Policy, auch das Tiling. Netze aus
ueberwachtem Training haben fuer Tiling-IDs nie ein Policy-Ziel gesehen (Policy-Gewicht 0), ihre
Tiling-Wahl ist also ungelernt. Ein Vergleich zweier solcher Netze misst deshalb Drafting UND
ungelerntes Tiling. Seit der Zellen-ID (features.rs::tiling_cell_action_id) liegen die
Tiling-Platzierungen in BatchEnv phasenueberladen auf den Stein-IDs 10..225; ein Netz aus
ueberwachtem Training liest dort also seine Stein-Logits. Dasselbe gilt seit
features.rs::draw_stack_slot_action_id fuer die Stapelplatten-Wahl (Stein-IDs 10..171 statt der
trainierten IDs 355..390): ein solches Netz waehlt Platte und Slot nach dem Ziehen ungelernt.

Loeser-Arm und Tiling-Abweichung (2026-11-24, PREREG_ppo_entity_training.md par.5, P1-Tiling-
Befund): `--tiling-a solver` / `--tiling-b solver` laesst die Tiling-Entscheide dieser Seite vom
netzlosen Loeser treffen (`BatchEnv.solver_tiling_ids`, derselbe Loeser wie die Heuristik-Pfade);
Drafting bleibt beim Netz. Spielt eine Seite ihr Tiling selbst, zaehlt das Werkzeug je Runde, wie
oft ihr Tiling-Entscheid mit dem Loeser-Zug uebereinstimmt. Gezaehlt werden die HAUPT-Entscheide
(Platzierung, Chip-Reihe, Ende), nicht die Chip-Einzelwahlen der Chip-Stufe; bei punktgleichen
Loeser-Zuegen zaehlt nur der eine, den der Loeser waehlt (Gleichstaende werden als Abweichung
gezaehlt).

Tessa als Seite B (2026-11-24, PREREG_ppo_entity_training.md par.5, P3): `--b-tessa` macht B zu
Tessa MIT Suche (`--b` ist dann ihr ONNX, `--b-spec`, `--b-sims` 400, `--b-c-puct` 1,5 wie
`tools/paired_gating.py`). Tessas Entscheidungen laufen in BatchEnv ueber dieselben Funktionen wie
im Arena-Pfad (`BatchEnv.tessa_step`, engine/src/batch_env.rs `TessaSide`; Gleichheitstest
`tessa_on_both_seats_reproduces_net_vs_net_arena`). `--sprt` stoppt an den Wald-Schranken von
`tools/paired_gating.py` (p0 0,5, p1 0,65, alpha = beta = 0,05, LLR ueber informative Paare),
geprueft nach jedem vollen Block in Seed-Reihenfolge; Paare hinter dem Stopp-Block, die im selben
Stapel schon gespielt wurden, werden verworfen (ihr Ergebnis steht nicht im Artefakt).

1-Ply-Vorausschau (2026-11-24, PREREG_ppo_entity_training.md par.5, P3b): `--lookahead-a` laesst
A je Entscheidung alle legalen Zuege auf einer determinisierten Kopie anwenden
(`BatchEnv.lookahead_observations`) und waehlt argmax des Value-Kopfs auf der Folgestellung
(negiert, wenn dort der Gegner zieht; echtes Ergebnis bei Partieende), Gleichstand ueber den
Policy-Logit. In Startsetzung, Stapelzug und Chip-Stufe bleibt es bei Policy-argmax. Nur mit
Temperatur 0.

Rollouts zur Spielzeit (2026-11-28, PREREG_play_time_rollouts.md par.3): `--rollouts-a` laesst A
je Entscheidung unter seinen Top-k (`--rollout-top-k` 3) per gekoppelter Rollouts waehlen: je
Kandidat `--rollout-k` Welten (Klon aus Sicht von A, `BatchEnv.clone_from_env`, gleicher Welt-Seed
fuer alle Kandidaten), dann beide Seiten argmax mit A's Netz bis zum Ende in einer eigenen
Rollout-Umgebung (`--rollout-workers` Partien; Tessa-Sitze im Klon geloescht). Ohne Klon oder mit
weniger als 2 legalen IDs bleibt es bei argmax. Nur mit Temperatur 0.

`--log-games` schreibt je Partie das Engine-Log (`BatchEnv.game_log`) mit `names`, `side_names`,
`orientation`, `pair_index` in der Form von `tools/paired_gating.py --log-games`; damit lesen
`tools/plate_points_from_arena.py` und `tools/ppo/nosearch_standard_metrics.py` die
Standard-Kennzahlen je Modell.

    python -u tools/ppo/nosearch_match.py --a models/alphazero_X.pth --b models/alphazero_Y.pth \
        --pairs 1000 --out evaluations/artifacts/nosearch_X_vs_Y.json
"""
from __future__ import annotations

import argparse
import json
import math
import pathlib
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "ppo"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import numpy as np  # noqa: E402
import torch  # noqa: E402

import batch_env_api as api  # noqa: E402
import ppo_math as pm  # noqa: E402


def load_net(path: str, device):
    import neural_net
    ckpt = torch.load(path, map_location="cpu", weights_only=False)
    model, encoder = neural_net.build_model_from_checkpoint(ckpt)
    if encoder != "2d":
        raise SystemExit(f"{path}: Encoder {encoder!r}; BatchEnv liefert Planes+Flach (2d).")
    flat_in, planes_c = neural_net.model_input_widths(model, encoder)
    model.to(device).eval()
    return model, flat_in, planes_c


def env_flat_width(fa: int, fb: int, flat_blocks_for_width) -> int:
    """Flach-Breite der gemeinsamen Umgebung. Bei verschiedenen Breiten (z.B. 888 gegen 1790,
    Zwischenstufen-Block `engine/src/pending_stage.rs`) baut die Umgebung die BREITERE, und das
    schmalere Netz bekommt per Kuerzung genau seinen Bestandseingang -- erlaubt nur, wenn seine
    Zusatzbloecke ein Praefix der anderen sind (`BatchEnv.flat_blocks_for_width`); sonst laege an
    seinen Indizes ein anderer Block."""
    lo, hi = sorted((fa, fb))
    blo, bhi = list(flat_blocks_for_width(lo)), list(flat_blocks_for_width(hi))
    if bhi[:len(blo)] != blo:
        raise SystemExit(f"Flach-Breiten {fa} und {fb} nicht per Kuerzung vereinbar "
                         f"(Bloecke {blo} gegen {bhi})")
    return hi


def choose(model, ob, idx, n_actions, device, temperature, gen, flat_in):
    xp = torch.from_numpy(np.ascontiguousarray(ob.planes[idx])).to(device)
    xf = torch.from_numpy(np.ascontiguousarray(ob.flat[idx][:, :flat_in])).to(device)
    logits = model(xp, xf)[0]
    if logits.shape[1] < n_actions:
        pad = torch.full((logits.shape[0], n_actions - logits.shape[1]), pm.MASK_FILL,
                         device=logits.device, dtype=logits.dtype)
        logits = torch.cat([logits, pad], dim=1)
    mask = torch.from_numpy(ob.mask[idx]).to(device)
    if temperature <= 0:
        return logits.masked_fill(~mask, pm.MASK_FILL).argmax(dim=1).cpu().numpy()
    logp = pm.masked_log_probs(logits, mask, temperature)
    return torch.multinomial(logp.exp(), 1, generator=gen).squeeze(1).cpu().numpy()


def lookahead_value(model, out, kind, beta):
    """Wert der Folgestellung aus Sicht des dort Ziehenden. kind = "value": Value-Kopf (P3b);
    "margin": Punkte-Kopf minus beta mal opp_points-Kopf (Stufe M,
    PREREG_disagreement_search_teacher.md), Einheit Punkte * 0,01."""
    import neural_net
    heads = neural_net.named_outputs(model, out)  # K7: per Name, moon optional
    if kind == "value":
        return heads["value"].squeeze(-1)
    if "opp_points" not in heads:
        raise SystemExit("--lookahead-value margin braucht ein Netz mit opp_points-Kopf")
    return heads["points"].squeeze(-1) - beta * heads["opp_points"].squeeze(-1)


def lookahead_choose(model, env, ob, idx, n_actions, device, flat_in, salt, top_k=None, chunk=4096,
                     value_kind="value", margin_beta=1.0):
    """1-Ply-Vorausschau fuer die Partien `idx` (P3b). `top_k`: nur die k Kandidaten mit den
    hoechsten Policy-Logits kommen in Frage (P3b-k, vorregistriert 2026-11-24); None = alle.
    Rueckgabe: IDs je Partie (Policy-argmax, wo die Umgebung keine Kandidaten liefert) und die Zahl
    der Partien mit Vorausschau."""
    base = choose(model, ob, idx, n_actions, device, 0.0, None, flat_in)
    counts, ids, planes_b, flat_b, sign, term = env.lookahead_observations([int(i) for i in idx], salt)
    counts = np.asarray(counts, dtype=np.int64)
    if counts.sum() == 0:
        return base, 0
    ids = np.asarray(ids, dtype=np.int64)
    sign = np.asarray(sign, dtype=np.float32)
    term = np.asarray(term, dtype=np.float32)
    k = len(ids)
    # Policy-Logits (Gleichstand und Top-k), dieselbe Eingabe wie `choose`.
    xp = torch.from_numpy(np.ascontiguousarray(ob.planes[idx])).to(device)
    xf = torch.from_numpy(np.ascontiguousarray(ob.flat[idx][:, :flat_in])).to(device)
    logits = model(xp, xf)[0].float().cpu().numpy()
    allowed = np.ones(k, dtype=bool)
    if top_k is not None:
        pos = 0
        for g, c in enumerate(counts):
            if c > top_k:
                lg = logits[g, ids[pos:pos + c]]
                keep = np.argsort(-lg, kind="stable")[:top_k]
                mask = np.zeros(c, dtype=bool)
                mask[keep] = True
                allowed[pos:pos + c] = mask
            pos += c
    planes = np.frombuffer(planes_b, dtype="<f4").reshape(k, env.planes_channels, api.PLANE_H, api.PLANE_W)
    flat = np.frombuffer(flat_b, dtype="<f4").reshape(k, env.flat_width)
    values = np.zeros(k, dtype=np.float32)
    live = np.isnan(term)
    li = np.nonzero(live & allowed)[0]
    for a in range(0, li.size, chunk):
        sel = li[a:a + chunk]
        xpp = torch.from_numpy(np.ascontiguousarray(planes[sel])).to(device)
        xff = torch.from_numpy(np.ascontiguousarray(flat[sel][:, :flat_in])).to(device)
        values[sel] = lookahead_value(model, model(xpp, xff), value_kind, margin_beta).float().cpu().numpy()
    q = np.where(live, sign * values, term)
    q = np.where(allowed, q, -np.inf)
    out = base.copy()
    pos = 0
    used = 0
    for g, c in enumerate(counts):
        if c == 0:
            continue
        qi, ii = q[pos:pos + c], ids[pos:pos + c]
        best = qi.max()
        tied = ii[qi >= best - 1e-6]
        out[g] = tied[np.argmax(logits[g, tied])] if tied.size > 1 else tied[0]
        pos += c
        used += 1
    return out, used


def rollout_choose(model, env, env_r, ob, idx, n_actions, device, flat_in, seed, counter, top_k, n_worlds,
                   stats, sib_log=None):
    """Rollouts zur Spielzeit (PREREG_play_time_rollouts.md par.3): je Partie in `idx` die Top-k
    der Policy (Index 0 = argmax), je Kandidat `n_worlds` gekoppelte Welten (gleicher Welt-Seed fuer
    alle Kandidaten), im Klon erst der Kandidat, dann beide Seiten argmax mit `model` bis zum Ende.
    Wahl: hoechstes Mittel der geklemmten Margin aus Sicht des Ziehenden (Gleichstand = argmax,
    `rollout_teacher.select_teacher`). Ohne Klon (Stapelzug, Chip-Stufe, Startsetzung) oder mit
    weniger als 2 legalen IDs: argmax. `counter` = laufender Entscheidungszaehler (Welt-Seeds);
    Rueckgabe IDs und der neue Zaehler. `sib_log` (dict von Listen oder None): Geschwister-Daten je
    Kandidat (Folgestellung in Welt 0, Werte aller Welten) fuer die Offline-Pruefung des Kritikers
    (PREREG_play_time_rollouts.md par.3)."""
    import rollout_teacher as rt
    xp = torch.from_numpy(np.ascontiguousarray(ob.planes[idx])).to(device)
    xf = torch.from_numpy(np.ascontiguousarray(ob.flat[idx][:, :flat_in])).to(device)
    logits = model(xp, xf)[0].float().cpu().numpy()
    mask = ob.mask[idx]
    if logits.shape[1] < n_actions:
        logits = np.concatenate([logits, np.full((logits.shape[0], n_actions - logits.shape[1]),
                                                 pm.MASK_FILL, dtype=logits.dtype)], axis=1)
    masked = np.where(mask, logits, -np.inf)
    out = masked.argmax(axis=1).astype(np.int64)
    states, cands = [], []
    for j, g in enumerate(idx):
        legal = np.nonzero(mask[j])[0]
        if legal.size < 2:
            continue
        if not env_r.clone_from_env(env, int(g), 0, 0):
            stats["no_clone"] += 1
            continue
        order = legal[np.argsort(-masked[j, legal], kind="stable")][:top_k]
        if order.size < 2:
            continue  # top_k 1: nur der Klon-Test laeuft (Abnahme par.3 b), Zug bleibt argmax
        states.append(j)
        cands.append(order)
    if not states:
        return out, counter
    jobs, park_of = [], {}
    for s_pos, (j, cand) in enumerate(zip(states, cands)):
        sid = counter + s_pos
        park_of[sid] = int(idx[j])
        for aid in cand:
            for w in range(n_worlds):
                jobs.append((sid, int(aid), w))

    def argmax_fn(planes, flat, m):
        pp = torch.from_numpy(np.ascontiguousarray(planes)).to(device)
        ff = torch.from_numpy(np.ascontiguousarray(flat[:, :flat_in])).to(device)
        lg = model(pp, ff)[0]
        if lg.shape[1] < n_actions:
            lg = torch.cat([lg, torch.full((lg.shape[0], n_actions - lg.shape[1]), pm.MASK_FILL,
                                           device=lg.device, dtype=lg.dtype)], dim=1)
        return lg.masked_fill(~torch.from_numpy(m).to(device), pm.MASK_FILL).argmax(dim=1).cpu().numpy()

    cap = [] if sib_log is not None else None
    res, trunc = rt.run_rollouts(env_r, argmax_fn, jobs, park_of, list(range(env_r.num_games)), seed, 0,
                                 src_env=env, clear_tessa=True, capture=cap)
    if cap is not None:
        cap_of = {c[0]: c for c in cap}
    pos = 0
    for s_pos, (j, cand) in enumerate(zip(states, cands)):
        n = len(cand) * n_worlds
        values = res[pos:pos + n, 0].reshape(len(cand), n_worlds)
        if sib_log is not None:
            sid = counter + s_pos
            for r, aid in enumerate(cand):
                c = cap_of[pos + r * n_worlds]
                sib_log["state"].append(sid)
                sib_log["rank"].append(r)
                sib_log["action"].append(int(aid))
                sib_log["phase"].append(int(ob.phase[idx[j]]))
                sib_log["round"].append(int(ob.round[idx[j]]))
                sib_log["planes"].append(c[1])
                sib_log["flat"].append(c[2])
                sib_log["same_mover"].append(c[3])
                sib_log["done"].append(c[4])
                sib_log["pot_own"].append(c[5])
                sib_log["pot_opp"].append(c[6])
                sib_log["margin"].append(res[pos + r * n_worlds:pos + (r + 1) * n_worlds, 0].astype(np.float32))
                sib_log["own"].append(res[pos + r * n_worlds:pos + (r + 1) * n_worlds, 1].astype(np.float32))
                sib_log["opp"].append(res[pos + r * n_worlds:pos + (r + 1) * n_worlds, 2].astype(np.float32))
        pos += n
        best, disagree, _sep = rt.select_teacher(values)
        out[j] = int(cand[best])
        stats["with"] += 1
        stats["deviate"] += int(disagree)
    stats["rollouts"] += len(jobs)
    stats["truncated"] += int(trunc)
    return out, counter + len(states)


def mean_se(xs):
    n = len(xs)
    m = sum(xs) / n
    if n < 2:
        return m, None
    sd = math.sqrt(sum((x - m) ** 2 for x in xs) / (n - 1))
    return m, sd / math.sqrt(n)


def main(argv=None) -> int:
    from gating_block_z import block_z
    from runtime_block import laufzeit_block
    import mosaic_rust

    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--a", required=True, help="Checkpoint A (.pth)")
    ap.add_argument("--b", required=True, help="Checkpoint B (.pth), mit --b-tessa Tessas ONNX")
    ap.add_argument("--b-tessa", action="store_true",
                    help="B ist Tessa MIT Suche (BatchEnv.tessa_step), --b ist ihr ONNX")
    ap.add_argument("--b-spec", default=None, help="Spec-Datei fuer Tessa (mit --b-tessa) bzw. die Heuristik "
                                                   "(mit --b-heuristic)")
    ap.add_argument("--b-heuristic", action="store_true",
                    help="B ist die netzlose Heuristik wie das Anker-Artefakt (BatchEnv.load_heuristic: "
                         "Startregel, Heuristik-Suche, Loeser-Tiling); --b ist nur Name/Platzhalter, "
                         "--b-spec die Spec (hv4_anchor/spec.json); PREREG_critic_excursions.md par.3a")
    ap.add_argument("--b-heuristic-sims", type=int, default=150, help="Basis-Sims der Heuristik (Anker: 150)")
    ap.add_argument("--b-heuristic-c", type=float, default=0.3, help="c der Heuristik-Suche (Anker: 0,3)")
    ap.add_argument("--b-sims", type=int, default=400, help="Tessas Sims (mit --b-tessa)")
    ap.add_argument("--b-c-puct", type=float, default=1.5, help="Tessas c_puct (mit --b-tessa)")
    ap.add_argument("--a-tessa-phases", default="",
                    help="Phasentausch (P3c, mit --b-tessa): Phasen, die Tessa fuer A spielt (start,drafting,tiling)")
    ap.add_argument("--lookahead-a", action="store_true",
                    help="1-Ply-Vorausschau ueber den Value-Kopf fuer A (P3b), nur mit Temperatur 0")
    ap.add_argument("--lookahead-value", choices=["value", "margin"], default="value",
                    help="Wert der Folgestellung: value = Value-Kopf (P3b); margin = Punkte-Kopf minus "
                         "beta mal opp_points-Kopf. Endstellungen zaehlen in beiden Faellen +-1 (Sieg/Niederlage), "
                         "im Margin-Modus also wie +-100 Punkte Margin")
    ap.add_argument("--lookahead-margin-beta", type=float, default=1.0)
    ap.add_argument("--lookahead-top-k", type=int, default=None,
                    help="P3b-k: Vorausschau nur unter den k Zuegen mit den hoechsten Policy-Logits")
    ap.add_argument("--lookahead-phases", default="drafting,tiling",
                    help="Diagnose: Phasen mit Vorausschau (drafting, tiling); Default beide wie vorregistriert")
    ap.add_argument("--rollouts-a", action="store_true",
                    help="A waehlt unter seinen Top-k per gekoppelter Rollouts (PREREG_play_time_rollouts.md)")
    ap.add_argument("--rollout-top-k", type=int, default=3)
    ap.add_argument("--rollout-k", type=int, default=8, help="Welten je Kandidat")
    ap.add_argument("--rollout-workers", type=int, default=2400, help="Rollout-Partien je Stapel")
    ap.add_argument("--rollout-phases", default="drafting,tiling")
    ap.add_argument("--rollout-sibling-log", default=None,
                    help="npz-Datei: Geschwister-Daten je Kandidat (Folgestellung Welt 0, Werte aller Welten)")
    ap.add_argument("--sprt", action="store_true",
                    help="Fruehstopp an den SPRT-Schranken von tools/paired_gating.py, je Block geprueft")
    ap.add_argument("--pairs", type=int, default=1000, help="Paare (Vielfaches von --block-size)")
    ap.add_argument("--block-size", type=int, default=5)
    ap.add_argument("--n-envs", type=int, default=512, help="Partien je Rollout-Stapel (gerade)")
    ap.add_argument("--seed", type=int, default=20265401)
    ap.add_argument("--temperature", type=float, default=0.0)
    ap.add_argument("--temperature-tiling", type=float, default=None,
                    help="eigene Temperatur fuer die Tiling-Phase (sonst --temperature)")
    ap.add_argument("--temperature-other", type=float, default=None,
                    help="eigene Temperatur fuer alle anderen Phasen (sonst --temperature)")
    ap.add_argument("--b-temperature", type=float, default=None,
                    help="Temperatur fuer B in allen Phasen; ohne Angabe gelten fuer B dieselben "
                         "Werte wie fuer A")
    ap.add_argument("--threads", type=int, default=0, help="rayon-Threads der Umgebung, 0 = alle")
    ap.add_argument("--device", default="auto")
    ap.add_argument("--tiling-a", choices=["net", "solver"], default="net",
                    help="Tiling von A: Netz (Default) oder netzloser Loeser")
    ap.add_argument("--tiling-b", choices=["net", "solver"], default="net",
                    help="Tiling von B: Netz (Default) oder netzloser Loeser")
    ap.add_argument("--name-a", default=None, help="Modellname von A im Partie-Log (Default: Dateiname)")
    ap.add_argument("--name-b", default=None, help="Modellname von B im Partie-Log (Default: Dateiname)")
    ap.add_argument("--log-games", action="store_true",
                    help="Engine-Log je Partie ins Artefakt (Standard-Kennzahlen)")
    ap.add_argument("--a-style", default=None,
                    help="Arm B (PREREG_entity_closeout_arms.md): A hat zwei Stil-Spalten am Ende der Flach-Eingabe; "
                         "Werte 'beta,huelle' (z.B. 1.0,0.25), die Umgebung liefert die Breite ohne sie")
    ap.add_argument("--log-critic", action="store_true",
                    help="je Entscheid jeder Netz-Seite Punkte- und Gegner-Kopf (Sicht des Ziehenden, mal 100) "
                         "mitschreiben, dazu die ungeklemmten Endstaende; Datei <out>_critic.npz "
                         "(PREREG_base_and_specialist.md par.3)")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    if args.b_heuristic:
        if args.b_tessa:
            raise SystemExit("--b-heuristic und --b-tessa schliessen sich aus")
        # Dieselbe Umgebungs-Seite wie Tessa (BatchEnv.tessa_step), nur netzlos geladen.
        args.b_tessa = True
    if args.pairs % args.block_size:
        raise SystemExit(f"--pairs {args.pairs} ist kein Vielfaches von --block-size {args.block_size}")
    if args.n_envs % 2:
        raise SystemExit("--n-envs muss gerade sein (je Seed zwei Partien)")

    if args.lookahead_a and (args.temperature or args.temperature_tiling or args.temperature_other
                             or args.tiling_a != "net"):
        raise SystemExit("--lookahead-a nur mit Temperatur 0 und eigenem Tiling (--tiling-a net)")
    lookahead_decisions = {"with": 0, "without": 0}
    if args.rollouts_a and (args.lookahead_a or args.temperature or args.temperature_tiling
                            or args.temperature_other or args.tiling_a != "net" or args.a_tessa_phases):
        raise SystemExit("--rollouts-a nur mit Temperatur 0, eigenem Tiling und ohne Vorausschau/Phasentausch")
    if args.rollouts_a and (args.rollout_top_k < 1 or args.rollout_k < 2):
        raise SystemExit("--rollout-top-k >= 1 und --rollout-k >= 2")
    rollout_stats = {"with": 0, "deviate": 0, "no_clone": 0, "rollouts": 0, "truncated": 0}
    rollout_counter = 0
    env_r = None
    sib_keys = ("state", "rank", "action", "phase", "round", "planes", "flat", "same_mover", "done",
                "margin", "own", "opp", "pot_own", "pot_opp")
    sib_log = {k: [] for k in sib_keys} if (args.rollouts_a and args.rollout_sibling_log) else None
    t_tiling = args.temperature if args.temperature_tiling is None else args.temperature_tiling
    t_other = args.temperature if args.temperature_other is None else args.temperature_other
    b_tiling = t_tiling if args.b_temperature is None else args.b_temperature
    b_other = t_other if args.b_temperature is None else args.b_temperature
    t0, c0 = time.monotonic(), time.process_time()
    device = torch.device("cuda" if (args.device == "auto" and torch.cuda.is_available())
                          else ("cpu" if args.device == "auto" else args.device))
    gen = torch.Generator(device=device)
    gen.manual_seed(args.seed)
    net_a, fa, pa = load_net(args.a, device)
    a_style = None
    if args.a_style:
        a_style = np.array([float(x) for x in args.a_style.split(",")], dtype=np.float32)
        if a_style.size != 2:
            raise SystemExit("--a-style braucht genau zwei Werte: beta,huelle")
        if args.rollouts_a or args.lookahead_a:
            raise SystemExit("--a-style nicht mit Rollouts oder Vorausschau")
    # Umgebungsbreite von A ohne Stil-Spalten; das Netz bekommt sie nach `observe` angehaengt, `fa` bleibt
    # die Netzbreite (Kuerzung in `choose`).
    fa_env = fa - (a_style.size if a_style is not None else 0)
    if args.b_tessa:
        if args.tiling_b != "net" or args.b_temperature is not None:
            raise SystemExit("--b-tessa vertraegt weder --tiling-b noch --b-temperature")
        net_b, fb = None, None
        fe = fa_env
    else:
        net_b, fb, pb = load_net(args.b, device)
        if pa != pb:
            raise SystemExit(f"Planes-Kanaele verschieden: A {pa}, B {pb}")
        fe = env_flat_width(fa_env, fb, mosaic_rust.BatchEnv.flat_blocks_for_width)
    phase_bits = {"start": 1, "drafting": 2, "tiling": 4}
    a_mask = 0
    for ph in [x for x in args.a_tessa_phases.split(",") if x]:
        if ph not in phase_bits:
            raise SystemExit(f"--a-tessa-phases: unbekannte Phase {ph!r}")
        a_mask |= phase_bits[ph]
    if a_mask and not args.b_tessa:
        raise SystemExit("--a-tessa-phases braucht --b-tessa")
    if args.sprt:
        from paired_gating import SPRT_ALPHA, SPRT_BETA, SPRT_P0, SPRT_P1, sprt_bounds, sprt_llr_delta
        sprt_lo, sprt_hi = sprt_bounds(SPRT_ALPHA, SPRT_BETA)
    sprt_state = {"llr": 0.0, "decision": None, "stop_block": None, "blocks_seen": 0}
    name_a = args.name_a or pathlib.Path(args.a).stem
    name_b = args.name_b or pathlib.Path(args.b).stem
    if name_a == name_b:
        name_a, name_b = name_a + "@A", name_b + "@B"
    chip_ids = np.array(list(api.CHIP_PICK_ID_RANGE) + [api.CHIP_FINISH_ACTION_ID])
    # Uebereinstimmung mit dem Loeser je Seite und Runde: [Entscheide, davon gleich dem Loeser-Zug]
    agree = {"a": {}, "b": {}}
    games_log = []
    critic_log = {"game": [], "side": [], "round": [], "phase": [], "pred_own": [], "pred_opp": []}
    critic_final = {"game": [], "a_seat": [], "final_a": [], "final_b": []}

    seeds_all = [args.seed * 1_000_003 + i for i in range(args.pairs)]
    per_pair = []  # je Paar: A-Siege (0..2), A-Punkte, B-Punkte, A-Margin, abgeschnitten
    env = None
    for start in range(0, args.pairs, args.n_envs // 2):
        chunk = seeds_all[start:start + args.n_envs // 2]
        n = 2 * len(chunk)
        if env is None or env.num_games != n:
            env = mosaic_rust.BatchEnv(n, planes_channels=pa, flat_width=fe, threads=args.threads)
            api.check_phase_codes(env)
            if args.b_heuristic:
                env.load_heuristic(args.b_spec, args.b_heuristic_sims, args.b_heuristic_c)
            elif args.b_tessa:
                env.load_tessa(args.b, args.b_spec, args.b_sims, args.b_c_puct)
        if args.rollouts_a and env_r is None:
            env_r = mosaic_rust.BatchEnv(args.rollout_workers, planes_channels=pa, flat_width=fe, threads=args.threads)
        seeds = [s for s in chunk for _ in (0, 1)]
        first = [s % 2 for s in seeds]
        a_seat = np.array([0, 1] * len(chunk), dtype=np.int64)
        if args.b_tessa and a_mask:
            # Phasentausch (P3c): beide Sitze Tessa, A nur in seinen Masken-Phasen.
            masks = [[a_mask, 7] if int(x) == 0 else [7, a_mask] for x in a_seat]
            env.reset_games(list(range(n)), seeds, first, [2] * n, masks)
        elif args.b_tessa:
            env.reset_games(list(range(n)), seeds, first, [int(1 - x) for x in a_seat])
        else:
            env.reset(seeds, first)
        n_actions = env.num_actions
        loop_steps = 0
        while True:
            ob = api.observe(env)
            if a_style is not None:
                ob.flat = np.concatenate([ob.flat, np.tile(a_style, (ob.flat.shape[0], 1))], axis=1)
            live = ~ob.done
            if not live.any():
                break
            actions = np.full(n, -1, dtype=np.int64)
            is_tiling = ob.phase == api.PHASE_TILING
            chip_stage = ob.mask[:, chip_ids].any(axis=1)
            tessa_tm = (np.asarray(env.tessa_to_move_all(), dtype=bool) if args.b_tessa
                        else np.zeros(n, dtype=bool))
            sides = [("a", net_a, live & (ob.to_move == a_seat) & ~tessa_tm, t_tiling, t_other, fa, args.tiling_a)]
            if not args.b_tessa:
                sides.append(("b", net_b, live & (ob.to_move != a_seat), b_tiling, b_other, fb, args.tiling_b))
            with torch.no_grad():
                for side, model, sel, tt, to, fw, mode in sides:
                    idx_til = np.nonzero(sel & is_tiling)[0]
                    if mode == "solver":
                        if idx_til.size:
                            sol = np.asarray(env.solver_tiling_ids([int(i) for i in idx_til]), dtype=np.int64)
                            if (sol < 0).any():
                                bad = [int(i) for i in idx_til[sol < 0][:3]]
                                raise SystemExit(f"Loeser ohne legale ID in Partie(n) {bad}")
                            actions[idx_til] = sol
                    elif idx_til.size:
                        if side == "a" and args.rollouts_a and "tiling" in args.rollout_phases:
                            actions[idx_til], rollout_counter = rollout_choose(
                                model, env, env_r, ob, idx_til, n_actions, device, fw, args.seed, rollout_counter,
                                args.rollout_top_k, args.rollout_k, rollout_stats, sib_log)
                        elif side == "a" and args.lookahead_a and "tiling" in args.lookahead_phases:
                            actions[idx_til], used = lookahead_choose(model, env, ob, idx_til, n_actions, device,
                                                                      fw, args.seed, args.lookahead_top_k,
                                                                  value_kind=args.lookahead_value,
                                                                  margin_beta=args.lookahead_margin_beta)
                            lookahead_decisions["with"] += used
                            lookahead_decisions["without"] += int(idx_til.size) - used
                        else:
                            actions[idx_til] = choose(model, ob, idx_til, n_actions, device, tt, gen, fw)
                        main_idx = idx_til[~chip_stage[idx_til]]
                        if main_idx.size:
                            sol = np.asarray(env.solver_tiling_ids([int(i) for i in main_idx]), dtype=np.int64)
                            for g, sid in zip(main_idx, sol):
                                cell = agree[side].setdefault(str(int(ob.round[g])), [0, 0])
                                cell[0] += 1
                                cell[1] += int(sid == actions[g])
                    idx = np.nonzero(sel & ~is_tiling)[0]
                    if idx.size:
                        if side == "a" and args.rollouts_a and "drafting" in args.rollout_phases:
                            actions[idx], rollout_counter = rollout_choose(
                                model, env, env_r, ob, idx, n_actions, device, fw, args.seed, rollout_counter,
                                args.rollout_top_k, args.rollout_k, rollout_stats, sib_log)
                        elif side == "a" and args.lookahead_a and "drafting" in args.lookahead_phases:
                            actions[idx], used = lookahead_choose(model, env, ob, idx, n_actions, device, fw,
                                                                  args.seed, args.lookahead_top_k,
                                                                  value_kind=args.lookahead_value,
                                                                  margin_beta=args.lookahead_margin_beta)
                            lookahead_decisions["with"] += used
                            lookahead_decisions["without"] += int(idx.size) - used
                        else:
                            actions[idx] = choose(model, ob, idx, n_actions, device, to, gen, fw)
                    if args.log_critic:
                        # Eigener Vorwaertslauf nach der Zugwahl; aendert weder Zug noch Umgebung noch `gen`.
                        lidx = np.nonzero(sel)[0]
                        if lidx.size:
                            xp = torch.from_numpy(np.ascontiguousarray(ob.planes[lidx])).to(device)
                            xf = torch.from_numpy(np.ascontiguousarray(ob.flat[lidx][:, :fw])).to(device)
                            import neural_net
                            heads_c = neural_net.named_outputs(model, model(xp, xf))
                            opp_c = heads_c["opp_points"]
                            critic_log["game"].append(2 * start + lidx)
                            critic_log["side"].append(np.full(lidx.size, 0 if side == "a" else 1))
                            critic_log["round"].append(ob.round[lidx].astype(np.int64))
                            critic_log["phase"].append(ob.phase[lidx].astype(np.int64))
                            critic_log["pred_own"].append(heads_c["points"].squeeze(-1).float().cpu().numpy() * 100.0)
                            critic_log["pred_opp"].append(opp_c.squeeze(-1).float().cpu().numpy() * 100.0)
            api.step(env, actions)
            if args.rollouts_a:
                loop_steps += 1
                if loop_steps % 25 == 0:
                    print(f"[rollouts] Stapel ab Paar {start}: {loop_steps} Schritte, {int(live.sum())} Partien offen, "
                          f"{rollout_stats['with']} Entscheide mit Rollouts, {time.monotonic() - t0:.0f} s", flush=True)
            if args.b_tessa:
                # Erst nach `step`: dort sind Tessas Partien mit -1 uebersprungen; danach waere in
                # ihnen schon wieder A am Zug.
                idx_t = np.nonzero(live & tessa_tm)[0]
                if idx_t.size:
                    env.tessa_step([int(i) for i in idx_t])
        winners = np.asarray(env.winners(), dtype=np.int64)
        scores = np.asarray(env.scores(), dtype=np.int64).reshape(n, 2)
        trunc = np.asarray(env.truncated(), dtype=bool)
        errs = [e for e in env.errors() if e]
        if errs:
            raise SystemExit(f"Umgebungsfehler: {errs[:3]}")
        if args.log_critic:
            su = np.asarray(env.scores_unclamped(), dtype=np.int64).reshape(n, 2)
            for g in range(n):
                sa = int(a_seat[g])
                critic_final["game"].append(2 * start + g)
                critic_final["a_seat"].append(sa)
                critic_final["final_a"].append(int(su[g, sa]))
                critic_final["final_b"].append(int(su[g, 1 - sa]))
        if args.log_games:
            floor = np.asarray(env.floor_penalties(), dtype=np.int64).reshape(n, 2)
            for g in range(n):
                sa = int(a_seat[g])
                side_names = [name_a, name_b] if sa == 0 else [name_b, name_a]
                games_log.append({
                    "game_seed": int(seeds[g]), "first_player": int(first[g]), "names": ["P1", "P2"],
                    "side_names": side_names, "orientation": "A0" if sa == 0 else "A1",
                    "pair_index": start + g // 2, "board0_name": side_names[0],
                    "scores": [int(scores[g, 0]), int(scores[g, 1])], "winner": int(winners[g]),
                    "total_floor": [int(floor[g, 0]), int(floor[g, 1])],
                    "truncated": bool(trunc[g]), "log": list(env.game_log(g)),
                })
        for k in range(len(chunk)):
            wins = pts_a = pts_b = 0
            for g in (2 * k, 2 * k + 1):
                sa = int(a_seat[g])
                wins += int(winners[g] == sa)
                pts_a += int(scores[g, sa])
                pts_b += int(scores[g, 1 - sa])
            per_pair.append({"seed": chunk[k], "a_wins": wins, "a_points": pts_a / 2,
                             "b_points": pts_b / 2, "a_margin": (pts_a - pts_b) / 2,
                             "truncated": bool(trunc[2 * k] or trunc[2 * k + 1])})
        if args.sprt and sprt_state["decision"] is None:
            # Volle Bloecke in Seed-Reihenfolge, die noch nicht gewertet sind.
            bs_ = args.block_size
            for b in range(sprt_state["blocks_seen"], len(per_pair) // bs_):
                for p in per_pair[b * bs_:(b + 1) * bs_]:
                    if p["a_wins"] == 2:
                        sprt_state["llr"] += sprt_llr_delta(True, SPRT_P0, SPRT_P1)
                    elif p["a_wins"] == 0:
                        sprt_state["llr"] += sprt_llr_delta(False, SPRT_P0, SPRT_P1)
                sprt_state["blocks_seen"] = b + 1
                if sprt_state["llr"] >= sprt_hi or sprt_state["llr"] <= sprt_lo:
                    upper = sprt_state["llr"] >= sprt_hi
                    sprt_state["decision"] = "H1 (obere Schranke)" if upper else "H0 (untere Schranke)"
                    sprt_state["stop_block"] = b + 1
                    del per_pair[(b + 1) * bs_:]
                    # Auch die Partie-Logs der verworfenen Paare (sonst laesen die
                    # Standard-Kennzahlen eine andere Grundmenge als die Wertung; so am
                    # 2026-11-24 in der P3-Diagnose passiert).
                    games_log[:] = [g for g in games_log if g["pair_index"] < len(per_pair)]
                    break
        done_pairs = len(per_pair)
        aw = sum(p["a_wins"] for p in per_pair)
        llr_txt = f", LLR {sprt_state['llr']:+.3f}" if args.sprt else ""
        print(f"[match] {done_pairs}/{args.pairs} Paare, A {aw}:{2 * done_pairs - aw} B{llr_txt}, "
              f"{time.monotonic() - t0:.0f} s", flush=True)
        if sprt_state["decision"] is not None:
            print(f"[match] SPRT-Stopp nach Block {sprt_state['stop_block']}: {sprt_state['decision']}",
                  flush=True)
            break

    bs = args.block_size
    blocks = [per_pair[i:i + bs] for i in range(0, len(per_pair), bs)]
    shares = [sum(p["a_wins"] for p in b) / (2 * bs) for b in blocks]
    bz = block_z(shares)
    blk = lambda key: mean_se([sum(p[key] for p in b) / bs for b in blocks])
    a_wins = sum(p["a_wins"] for p in per_pair)
    n_games = 2 * len(per_pair)
    m_margin, se_margin = blk("a_margin")
    m_pa, se_pa = blk("a_points")
    m_pb, se_pb = blk("b_points")
    result = {
        "tool": "nosearch_match", "a": args.a, "b": args.b, "pairs": len(per_pair),
        "games": n_games, "block_size": bs, "seed": args.seed,
        "flat_width": {"a": fa, "b": fb, "env": fe}, "temperature": args.temperature,
        "temperature_tiling": t_tiling, "temperature_other": t_other,
        "b_temperature_tiling": b_tiling, "b_temperature_other": b_other,
        "a_wins": a_wins, "b_wins": n_games - a_wins, "a_share": a_wins / n_games,
        "block_z": bz, "a_points": [m_pa, se_pa], "b_points": [m_pb, se_pb],
        "a_margin": [m_margin, se_margin],
        "truncated_pairs": sum(p["truncated"] for p in per_pair),
        "tiling_a": args.tiling_a, "tiling_b": args.tiling_b, "name_a": name_a, "name_b": name_b,
        "solver_agreement": {side: {"by_round": {r: {"decisions": v[0], "same_as_solver": v[1],
                                                       "share": v[1] / v[0] if v[0] else None}
                                                   for r, v in sorted(agree[side].items())},
                                    "decisions": sum(v[0] for v in agree[side].values()),
                                    "same_as_solver": sum(v[1] for v in agree[side].values())}
                             for side in ("a", "b")},
        "rollouts_a": ({"phases": args.rollout_phases, "top_k": args.rollout_top_k, "k": args.rollout_k,
                        "workers": args.rollout_workers, "sibling_log": args.rollout_sibling_log, **rollout_stats} if args.rollouts_a else None),
        "lookahead_a": ({"phases": args.lookahead_phases, "top_k": args.lookahead_top_k, "value": args.lookahead_value,
                         "margin_beta": args.lookahead_margin_beta, "decisions_with": lookahead_decisions["with"],
                         "decisions_without": lookahead_decisions["without"]} if args.lookahead_a else None),
        "a_tessa_phases": args.a_tessa_phases or None,
        "b_tessa": ({"model": args.b, "spec": args.b_spec, "sims": args.b_sims, "c_puct": args.b_c_puct}
                    if args.b_tessa and not args.b_heuristic else None),
        "b_heuristic": ({"spec": args.b_spec, "sims": args.b_heuristic_sims, "c": args.b_heuristic_c}
                        if args.b_heuristic else None),
        "sprt": ({"p0": SPRT_P0, "p1": SPRT_P1, "alpha": SPRT_ALPHA, "beta": SPRT_BETA,
                  "bounds": [sprt_lo, sprt_hi], "llr": sprt_state["llr"],
                  "decision": sprt_state["decision"] or "keine (Deckel --pairs)",
                  "stop_block": sprt_state["stop_block"]} if args.sprt else None),
        "per_pair": per_pair,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=args.threads, n_games=n_games),
    }
    if args.log_games:
        result["games"] = games_log
    critic_path = None
    if args.log_critic and critic_log["game"]:
        critic_path = pathlib.Path(args.out).with_name(pathlib.Path(args.out).stem + "_critic.npz")
        result["critic_log"] = {"file": str(critic_path).replace("\\", "/"), "decisions": int(sum(
            len(x) for x in critic_log["game"])), "games": len(critic_final["game"]),
            "unit": "Punkte (Kopf-Ausgabe mal 100), Sicht der ziehenden Seite; Endstaende ungeklemmt"}
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1), encoding="utf-8")
    if critic_path is not None:
        np.savez_compressed(critic_path, **{k: np.concatenate(v) for k, v in critic_log.items()},
                            **{"final_" + k if not k.startswith("final") else k: np.asarray(v)
                               for k, v in critic_final.items()})
        print(f"Kritiker-Log: {result['critic_log']['decisions']} Entscheide in {critic_path}", flush=True)
    if sib_log is not None and sib_log["state"]:
        sib_path = pathlib.Path(args.rollout_sibling_log)
        sib_path.parent.mkdir(parents=True, exist_ok=True)
        np.savez_compressed(sib_path, **{k: np.stack(v) if k in ("planes", "flat", "margin", "own", "opp")
                                         else np.asarray(v) for k, v in sib_log.items()})
        print(f"Geschwister-Daten: {len(sib_log['state'])} Kandidaten in {sib_path}", flush=True)
    print(f"ERGEBNIS A {a_wins}:{n_games - a_wins} B ({a_wins / n_games:.4f}), Block-z "
          f"{bz['z']:+.2f} ueber {bz['blocks']} Bloecke; Punkte A {m_pa:.2f} B {m_pb:.2f}, "
          f"Margin A {m_margin:+.2f} +- {se_margin:.2f} (Block-SE); abgeschnitten "
          f"{result['truncated_pairs']}; Artefakt {out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
