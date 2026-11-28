# -*- coding: utf-8 -*-
"""PPO-Schleife fuer das Entity-Netz (evaluations/PREREG_ppo_entity_training.md par.3 Punkte 2-4).

Ablauf je Update:
  1. Rollout: `n_envs` Partien in `mosaic_rust.BatchEnv` von Anfang bis Ende. Je Zug EIN
     gebuendelter Netzaufruf je beteiligtem Netz auf der GPU (PyTorch, kein tract), illegale
     IDs maskiert, Aktion aus der Policy gesampelt. Keine Suche (par.4).
  2. Gegner: je Partie entweder Self-Play (beide Sitze lernen) oder ein Gegner aus dem Pool
     (Startnetz plus fruehere PPO-Staende; nur der Lernsitz lernt). Tessa mit Suche ist KEIN
     Trainingsgegner (par.3 Punkt 4).
  3. GAE je Spieler-Trajektorie (die eigenen Entscheidungen eines Sitzes in Reihenfolge),
     Belohnung +1/-1 nur nach der letzten eigenen Entscheidung, Baseline = Value-Kopf
     (WDL -> 2*p_sieg - 1, siehe ppo_math.py). Abgeschnittene Partien fallen heraus.
  4. Update: Clip-Ziel, Value-Verlust (WDL: weiche Kreuzentropie), Entropie-Term, KL-Anker zur
     eingefrorenen Startpolicy mit abnehmendem Gewicht (par.3 Punkt 3, Plan konfigurierbar).
  5. Checkpoint, Pool-Schnappschuss, Manifest mit `laufzeit`-Block (CLAUDE.md).

Netz-Modus: `model.eval()` auch im Update. Damit sind Rollout- und Update-Logits bei gleichen
Gewichten bitgleich (Verhaeltnis exakt 1 vor dem ersten Schritt); Dropout/BatchNorm-Statistik
werden dafuer nicht trainiert. Andere Koepfe (Punkte, Ownership, Mond ...) bekommen keinen
Verlust; sie driften mit dem geteilten Rumpf (keine neuen Koepfe, par.4).

Aufruf (Beispiel, NICHT gestartet):
    python -u tools/ppo/ppo_train.py --start-checkpoint models/alphazero_entity-g1_brierbest.pth \
        --out-dir models/ppo_p1 --n-envs 128 --updates 50
    python -u tools/ppo/ppo_train.py --recipe models/ppo_p1.recipe.json

Bezeichner englisch, Kommentare deutsch (CLAUDE.md).
"""
from __future__ import annotations

import argparse
import concurrent.futures
import copy
import math
import hashlib
import json
import os
import pathlib
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "ppo"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from recipe_config import apply_recipe_env_from_argv, apply_to_parser, manifest_block  # noqa: E402

TOOL_NAME = "ppo_train"
STYLE_COLUMNS = 2  # Arm B: margin_beta, Huellengewicht (am Ende der Flach-Eingabe)
TESSA = -2  # Gegnerart: Tessa mit Suche (eigene BatchEnv, P4)
SELF_PLAY = -1


def build_parser() -> argparse.ArgumentParser:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--start-checkpoint", required=True,
                    help="Startnetz (.pth, MosaicEntityNet oder Mosaic2DNet), z.B. die erste Generation")
    ap.add_argument("--out-dir", required=True, help="Zielordner fuer Checkpoints, Pool und Manifest")
    ap.add_argument("--resume", default=None, help="PPO-Checkpoint, ab dem weitergelaufen wird")
    # Umfang
    ap.add_argument("--n-envs", type=int, default=128, help="Partien je Rollout (= je Update)")
    ap.add_argument("--updates", type=int, default=100)
    ap.add_argument("--env-threads", type=int, default=0, help="rayon-Threads der Umgebung, 0 = alle")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--device", default="auto", help="auto | cuda | cpu")
    # PPO
    ap.add_argument("--lr", type=float, default=2e-5, help="Adam-LR (Feinabstimmung, ungetunter Startwert)")
    ap.add_argument("--lr-schedule", choices=["constant", "cosine"], default="constant",
                    help="cosine: lr faellt ueber die Updates DIESES Laufs (Start bis --updates) von --lr auf "
                         "--lr-end (PREREG_entity_closeout_arms.md, Arm D); constant laesst die Lernrate unberuehrt")
    ap.add_argument("--lr-end", type=float, default=2e-6)
    ap.add_argument("--ppo-epochs", type=int, default=4)
    ap.add_argument("--minibatch-size", type=int, default=2048)
    ap.add_argument("--clip", type=float, default=0.2)
    ap.add_argument("--gamma", type=float, default=1.0)
    ap.add_argument("--gae-lambda", type=float, default=0.95)
    ap.add_argument("--value-coef", type=float, default=0.5)
    ap.add_argument("--entropy-coef", type=float, default=0.01)
    ap.add_argument("--max-grad-norm", type=float, default=1.0)
    ap.add_argument("--temperature", type=float, default=1.0, help="Sampling-Temperatur der Lernpolicy")
    ap.add_argument("--opponent-temperature", type=float, default=1.0)
    ap.add_argument("--temperature-tiling", type=float, default=None,
                    help="Temperatur der Lernpolicy im Tiling (sonst --temperature); Sampling, Update "
                         "und KL-Anker nehmen je Entscheid dieselbe Phasen-Temperatur")
    ap.add_argument("--temperature-other", type=float, default=None,
                    help="Temperatur der Lernpolicy in allen anderen Phasen (sonst --temperature)")
    ap.add_argument("--target-kl", type=float, default=0.0,
                    help="Epochen-Abbruch, sobald approx_kl > 1,5 * target_kl; 0 = aus")
    ap.add_argument("--no-normalize-advantages", dest="normalize_advantages", action="store_false")
    # KL-Anker
    ap.add_argument("--kl-schedule", choices=["constant", "linear", "exponential"], default="linear")
    ap.add_argument("--kl-coef-start", type=float, default=0.1)
    ap.add_argument("--kl-coef-end", type=float, default=0.0)
    ap.add_argument("--kl-decay-updates", type=int, default=50)
    ap.add_argument("--kl-half-life-updates", type=float, default=20.0)
    ap.add_argument("--kl-direction", choices=["ref_to_policy", "policy_to_ref"], default="ref_to_policy")
    # Gegnerpool
    ap.add_argument("--self-play-fraction", type=float, default=0.5,
                    help="Anteil der Partien Lernnetz gegen sich selbst (beide Sitze lernen)")
    ap.add_argument("--pool-size", type=int, default=8, help="Hoechstzahl PPO-Schnappschuesse im Pool (plus Startnetz)")
    # PREREG_entity_closeout_arms.md, Arme S und O.
    ap.add_argument("--style-opponent-frac", type=float, default=0.0,
                    help="Arm S: Anteil der Pool-Partien mit Stil-Gegner; der Gegner waehlt im Drafting unter den "
                         "knappen Top-3 (p >= --style-near-tie mal p1) nach einem je Partie festen Reihenvorzug "
                         "(lang oder kurz); 0 = aus")
    ap.add_argument("--style-near-tie", type=float, default=0.5)
    ap.add_argument("--style-inputs", action="store_true",
                    help="Arm B: das Netz hat zwei Zusatzspalten am Ende der Flach-Eingabe (margin_beta, Huellengewicht, "
                         "tools/ppo/add_style_inputs.py); je Partie aus --style-betas und --style-hulls ausgewuerfelt, "
                         "Belohnung je Partie mit diesen Werten")
    ap.add_argument("--style-betas", default="0,0.5,1,1.5")
    ap.add_argument("--style-hulls", default="0,0.25,0.5")
    ap.add_argument("--learn-opponent-moves", action="store_true",
                    help="Arm O: Zuege der Pool-Schnappschuesse gehen ins Update; Referenz im PPO-Verhaeltnis ist die "
                         "Verhaltens-logp des Schnappschusses (bei Gegner-Temperatur), Wert vom aktuellen Kritiker")
    ap.add_argument("--pool-snapshot-every", type=int, default=10)
    ap.add_argument("--checkpoint-every", type=int, default=10)
    # Umgebung
    ap.add_argument("--no-skip-forced", dest="skip_forced", action="store_false",
                    help="auch Entscheidungen mit genau einer legalen ID an die Policy geben")
    ap.add_argument("--no-extended-nodes", dest="extended_nodes", action="store_false",
                    help="Mond-/Rueckgabeknoten aus (nur fuer 406er-Netze)")
    ap.add_argument("--start-by-hand-rule", dest="start_by_policy", action="store_false",
                    help="Startsetzung per Handregel statt per Policy")
    ap.add_argument("--progress-every", type=int, default=100, help="Fortschrittszeile alle N Rollout-Schritte")
    # P4 (PREREG_ppo_entity_training.md par.5): Tessa als fester Gegner, Ausfluege.
    ap.add_argument("--tessa-games", type=int, default=0,
                    help="Partien je Update gegen Tessa (eigene BatchEnv, Teil von --n-envs); 0 = aus")
    ap.add_argument("--tessa-model", default="models/alphazero_v35-b16_brierbest.onnx")
    ap.add_argument("--tessa-spec", default="models/v35-b16_brierbest.spec.json")
    ap.add_argument("--tessa-sims", type=int, default=400)
    ap.add_argument("--tessa-c-puct", type=float, default=1.5)
    # P5 (PREREG_ppo_entity_training.md par.5): Belohnung eigene Punkte mit Plattenpotential.
    ap.add_argument("--reward", choices=["win", "points", "margin"], default="win",
                    help="win = +1/-1 am Ende (P1-P4); points = je Entscheid Aenderung von eigenen Punkten "
                         "ungeklemmt plus Plattenpotential, Kritiker = Punkte-Kopf (P5); margin = wie points "
                         "minus beta mal dasselbe fuer den Gegner (ohne Huellenterm), Kritiker = Punkte-Kopf "
                         "minus beta mal opp_points-Kopf (PREREG_disagreement_search_teacher.md, Stufe M)")
    ap.add_argument("--margin-beta", type=float, default=1.0,
                    help="Gewicht der Gegnerpunkte im Margin-Modus (1,0 = Nullsumme)")
    ap.add_argument("--points-scale", type=float, default=0.01, help="Skalierung der Punkte-Belohnung (P5)")
    ap.add_argument("--potential-alpha", type=float, default=1.0,
                    help="Exponent des Plattenpotentials (scoring_progress_alpha, P5)")
    ap.add_argument("--potential-round", choices=["none", "penalty", "estimate"], default="none",
                    help="Rundenanteil im P5-Potential: none = nur Punkte+Platten (Rauchtest 1); penalty = "
                         "am Rundenende faellige Strafe sofort; estimate = Rundenprojektion der Engine "
                         "(estimated_score: Strafe + Tiling-Punkte voller Musterreihen + unplatzierbare Reihen)")
    ap.add_argument("--potential-round-weights", default=None,
                    help="JSON-Datei mit Gewichten je Runde {runde: {const, plates, rest, hull}}: Potential = "
                         "Stand + const + plates*Plattenfortschritt + rest*Rundenprojektion + hull*Huelle (Huelle "
                         "nur beim Lernenden); ersetzt --potential-round/--potential-hull-w (Arm W, "
                         "PREREG_entity_closeout_arms.md, Gewichte aus tools/probes/potential_weight_fit.py)")
    ap.add_argument("--potential-hull-w", type=float, default=0.0,
                    help="Huellenterm im P5-Potential in Punkten je Stein: hull_w * 62 * H(brett), "
                         "bestpassendes Dreieck ab Spalte 1 oder 6 plus zweite Zelle in Zeile 6 "
                         "(envelope_score_in, Row6Pair); 0 = aus")
    ap.add_argument("--critic-warmup-updates", type=int, default=0,
                    help="erste N Updates dieses Laufs nur Kritiker-Verlust, Policy eingefroren (P5)")
    ap.add_argument("--excursion-prob", type=float, default=0.0,
                    help="Wahrscheinlichkeit je Lern-Entscheid fuer einen zufaelligen legalen Zug (nur Value-Ziel)")
    ap.add_argument("--excursion-trace-cut", action="store_true",
                    help="GAE-Spur an jedem Ausflug abschneiden (Entscheide davor stuetzen sich auf den Wert der "
                         "Ausflugsstellung) und den Ausflugs-Entscheid selbst aus dem Value-Verlust nehmen; "
                         "aus = P4-Verhalten (PREREG_critic_excursions.md)")
    # R2 (PREREG_coupled_sibling_rollouts.md par.3): gekoppelte Geschwister-Rollouts als Lehrer.
    ap.add_argument("--rollout-teacher-overflow-only", action="store_true",
                    help="Arm G (PREREG_entity_closeout_arms.md): nur Drafting-Stellungen parken, deren Policy-argmax "
                         "ueberlaeuft; --rollout-teacher-prob gilt dann innerhalb dieser Menge")
    ap.add_argument("--rollout-teacher-prob", type=float, default=0.0,
                    help="Anteil der Lern-Entscheide (Drafting/Tiling, >= top-k legale IDs), an denen die Top-k "
                         "der Policy in K gemeinsamen Welten zu Ende gespielt werden; 0 = aus")
    ap.add_argument("--rollout-teacher-k", type=int, default=8, help="Welten je Kandidat")
    ap.add_argument("--rollout-teacher-top-k", type=int, default=3)
    ap.add_argument("--rollout-teacher-weight", type=float, default=1.0,
                    help="Gewicht der Kreuzentropie je Lehr-Stellung, relativ zu einem PPO-Entscheid")
    ap.add_argument("--rollout-teacher-park", type=int, default=600, help="Park-Slots je Update (Obergrenze)")
    ap.add_argument("--rollout-teacher-workers", type=int, default=2400, help="Rollout-Partien je Stapel")
    ap.add_argument("--no-rollout-teacher-value", dest="rollout_teacher_value", action="store_false",
                    help="Geschwister-Returns NICHT als Wertziele der Folgestellungen nutzen")
    return ap


def sha256_of(path: pathlib.Path) -> str | None:
    try:
        h = hashlib.sha256()
        with open(path, "rb") as fh:
            for chunk in iter(lambda: fh.read(1 << 20), b""):
                h.update(chunk)
        return h.hexdigest()
    except OSError:
        return None


def write_json_atomic(path: pathlib.Path, obj) -> None:
    tmp = path.with_suffix(path.suffix + ".tmp")
    with open(tmp, "w", encoding="utf-8") as fh:
        json.dump(obj, fh, indent=1, ensure_ascii=False)
    os.replace(tmp, path)


def main(argv=None) -> int:
    pre = apply_recipe_env_from_argv(argv, tool=TOOL_NAME)
    parser = build_parser()
    args, overrides = apply_to_parser(parser, argv, pre["recipe"] if pre else None,
                                      pre["class"] if pre else None, tool=TOOL_NAME)

    # Engine-, torch- und Netz-Importe erst NACH dem Rezept-Env (recipe_config.apply_env).
    import numpy as np
    import torch

    import batch_env_api as api
    import mosaic_rust
    import neural_net
    import ppo_math as pm
    from runtime_block import laufzeit_block  # konvention-ok: Pflichtblock-Helfer aus tools/

    t0_wall, t0_cpu = time.monotonic(), time.process_time()
    out_dir = pathlib.Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    device = torch.device("cuda" if (args.device == "auto" and torch.cuda.is_available())
                          else ("cpu" if args.device == "auto" else args.device))
    torch.manual_seed(args.seed)
    rng = np.random.default_rng(args.seed)

    # --- Startnetz ---------------------------------------------------------
    start_path = pathlib.Path(args.start_checkpoint)
    start_ckpt = torch.load(str(start_path), map_location="cpu", weights_only=False)
    ref_model, encoder = neural_net.build_model_from_checkpoint(start_ckpt)
    if encoder != "2d":
        raise SystemExit(f"Startnetz hat Encoder {encoder!r}; BatchEnv liefert Planes+Flach (2d).")
    flat_in, planes_c = neural_net.model_input_widths(ref_model, encoder)
    policy_width = int(ref_model.policy_head[-1].out_features)
    ref_model.to(device).eval()
    for p in ref_model.parameters():
        p.requires_grad_(False)
    model = copy.deepcopy(ref_model)
    for p in model.parameters():
        p.requires_grad_(True)
    model.eval()
    wdl_index = (5 + (1 if model.points_dist_bins > 0 else 0)) if model.value_head_variant == "wdl" else None
    meta = {k: v for k, v in start_ckpt.items() if k not in ("model_state", "optimizer_state")}
    del start_ckpt

    round_w = None
    if args.potential_round_weights:
        if args.style_inputs or args.potential_round != "none" or args.potential_hull_w != 0:
            raise SystemExit("--potential-round-weights ersetzt --potential-round/--potential-hull-w und "
                             "vertraegt --style-inputs nicht (im Aufruf --potential-round none --potential-hull-w 0)")
        rw = json.loads(pathlib.Path(args.potential_round_weights).read_text(encoding="utf-8"))
        round_w = np.zeros((6, 4), dtype=np.float32)  # Index Runde 1..5; Spalten const, plates, rest, hull
        for rk in range(1, 6):
            w = rw[str(rk)]
            round_w[rk] = [w["const"], w["plates"], w["rest"], w["hull"]]
        print(f"Potential-Gewichte je Runde aus {args.potential_round_weights}: {round_w[1:].tolist()}", flush=True)

    n_tessa = int(args.tessa_games)
    n_main = args.n_envs - n_tessa
    if n_tessa < 0 or n_main < 2:
        raise SystemExit(f"--tessa-games {n_tessa} passt nicht zu --n-envs {args.n_envs}")
    if not 0.0 <= args.excursion_prob < 1.0:
        raise SystemExit("--excursion-prob muss in [0, 1) liegen")

    def make_env(n_games):
        e = mosaic_rust.BatchEnv(n_games, planes_channels=planes_c,
                                 flat_width=flat_in - (STYLE_COLUMNS if args.style_inputs else 0),
                                 skip_forced=args.skip_forced, extended_nodes=args.extended_nodes,
                                 start_by_policy=args.start_by_policy, record_applied=False,
                                 threads=args.env_threads)
        api.check_phase_codes(e)
        return e

    env = make_env(n_main)
    env_t = None
    if n_tessa:
        env_t = make_env(n_tessa)
        env_t.load_tessa(args.tessa_model, args.tessa_spec, args.tessa_sims, args.tessa_c_puct)
    tessa_pool = concurrent.futures.ThreadPoolExecutor(max_workers=1) if n_tessa else None
    n_actions = env.num_actions
    if policy_width < n_actions and (args.extended_nodes or policy_width < 406):
        raise SystemExit(f"Policy-Breite {policy_width} < {n_actions}: nur mit --no-extended-nodes "
                         f"und Breite >= 406 spielbar.")

    def to_device(x):
        if isinstance(x, np.ndarray):
            x = torch.from_numpy(np.ascontiguousarray(x))
        return x.to(device, non_blocking=True)

    t_tiling = args.temperature if args.temperature_tiling is None else args.temperature_tiling
    t_other = args.temperature if args.temperature_other is None else args.temperature_other
    if t_tiling <= 0 or t_other <= 0:
        raise SystemExit("Temperaturen muessen > 0 sein (PPO braucht eine stochastische Policy).")

    def phase_temperature(phase) -> torch.Tensor:
        """Temperatur je Entscheid aus seiner Phase (Tiling oder sonst), als Tensor [B]."""
        ph = np.asarray(phase)
        return torch.from_numpy(np.where(ph == api.PHASE_TILING, t_tiling, t_other).astype(np.float32))

    # Margin-Modus (Stufe M): alles aus dem Punkte-Modus, dazu dieselbe Rechnung fuer den Gegner.
    points_mode = args.reward in ("points", "margin")
    margin_mode = args.reward == "margin"
    opp_index = None
    if margin_mode:
        if not getattr(model, "has_opp_points_head", False):
            raise SystemExit("--reward margin braucht ein Netz mit opp_points-Kopf")
        # opp_points ist der letzte Output, nur ein endgame-Kopf haengt noch dahinter (neural_net.py).
        opp_index = -2 if getattr(model, "has_endgame_head", False) else -1

    # R2-Rollout-Lehrer: eigene Umgebung mit Park-Slots (0..park-1) und Rollout-Partien dahinter.
    teacher_on = args.rollout_teacher_prob > 0
    env_r = None
    if teacher_on:
        import rollout_teacher as rt
        if not margin_mode or n_tessa:
            raise SystemExit("--rollout-teacher-prob nur mit --reward margin und ohne Tessa-Partien")
        if args.rollout_teacher_top_k < 2 or args.rollout_teacher_k < 2:
            raise SystemExit("--rollout-teacher-top-k und --rollout-teacher-k muessen >= 2 sein")
        env_r = make_env(args.rollout_teacher_park + args.rollout_teacher_workers)
        r_workers = list(range(args.rollout_teacher_park, args.rollout_teacher_park + args.rollout_teacher_workers))

    def net_forward(net, planes, flat):
        """(logits [B, A], value [B], aux); Logits auf A gepolstert. aux = wdl_logits [B, 2] oder None
        (Sieg-Modus), None (Punkte-Modus), opp_points-Vorhersage [B] (Margin-Modus).
        `planes`/`flat` als numpy-Array oder CPU-Tensor."""
        xp = to_device(planes)
        xf = to_device(flat)
        out = net(xp, xf)
        logits = out[0]
        if logits.shape[1] < n_actions:
            pad = torch.full((logits.shape[0], n_actions - logits.shape[1]), pm.MASK_FILL,
                             device=logits.device, dtype=logits.dtype)
            logits = torch.cat([logits, pad], dim=1)
        wdl = out[wdl_index] if wdl_index is not None else None
        if points_mode:
            # P5: Kritiker = Punkte-Kopf (Ausgabe 3), Vorhersage des eigenen Endstands * points_scale.
            opp = out[opp_index].squeeze(-1) if (opp_index is not None
                                                  and getattr(net, "has_opp_points_head", False)) else None
            return logits, out[3].squeeze(-1), opp
        return logits, out[1].squeeze(-1), wdl

    optimizer = torch.optim.Adam(model.parameters(), lr=args.lr)

    # --- Gegnerpool --------------------------------------------------------
    pool = [{"name": "start", "model": ref_model, "path": str(start_path)}]
    update_start = 0
    games_total = 0
    history: list[dict] = []

    def add_snapshot(update_idx: int) -> None:
        snap = copy.deepcopy(model).eval()
        for p in snap.parameters():
            p.requires_grad_(False)
        path = out_dir / f"pool_u{update_idx:05d}.pth"
        save_checkpoint(path, update_idx, include_optimizer=False)
        pool.append({"name": f"u{update_idx:05d}", "model": snap, "path": str(path)})
        while len(pool) > args.pool_size + 1:
            pool.pop(1)  # aeltester PPO-Stand; das Startnetz (Index 0) bleibt immer

    def save_checkpoint(path: pathlib.Path, update_idx: int, include_optimizer: bool) -> None:
        payload = dict(meta)
        payload["model_state"] = {k: v.detach().cpu() for k, v in model.state_dict().items()}
        payload["version"] = f"ppo_{out_dir.name}_u{update_idx:05d}"
        payload["ppo"] = {"update": update_idx, "games_total": games_total,
                          "start_checkpoint": str(start_path),
                          "pool": [{"name": e["name"], "path": e["path"]} for e in pool]}
        if include_optimizer:
            payload["optimizer_state"] = optimizer.state_dict()
        tmp = path.with_suffix(".pth.tmp")
        torch.save(payload, str(tmp))
        os.replace(str(tmp), str(path))

    if args.resume:
        rc = torch.load(args.resume, map_location="cpu", weights_only=False)
        model.load_state_dict(rc["model_state"])
        if "optimizer_state" in rc:
            optimizer.load_state_dict(rc["optimizer_state"])
        update_start = int(rc["ppo"]["update"]) + 1
        games_total = int(rc["ppo"].get("games_total", 0))
        for e in rc["ppo"].get("pool", [])[1:]:
            pc = torch.load(e["path"], map_location="cpu", weights_only=False)
            snap = copy.deepcopy(ref_model)
            snap.load_state_dict(pc["model_state"])
            snap.to(device).eval()
            pool.append({"name": e["name"], "model": snap, "path": e["path"]})
        manifest_old = out_dir / "ppo_manifest.json"
        if manifest_old.exists():
            history = json.loads(manifest_old.read_text(encoding="utf-8")).get("updates", [])
        print(f"Fortsetzung ab Update {update_start}, Pool {[e['name'] for e in pool]}", flush=True)

    # Partien DIESES Laufs (bei --resume traegt games_total die ganze Kette): Nenner fuer s_je_partie.
    games_at_start = games_total
    recipe_block = manifest_block(pre["recipe"], None, pre["class"], overrides) if pre else None
    env_time = net_time = upd_time = 0.0

    def write_manifest(status: str) -> None:
        write_json_atomic(out_dir / "ppo_manifest.json", {
            "tool": TOOL_NAME,
            "status": status,
            "prereg": "evaluations/PREREG_ppo_entity_training.md",
            "args": vars(args),
            "recipe": recipe_block,
            "start_checkpoint": {"path": str(start_path), "sha256": sha256_of(start_path)},
            "model": {"planes_channels": planes_c, "flat_width": flat_in, "policy_width": policy_width,
                      "value_head_variant": model.value_head_variant, "device": str(device)},
            "pool": [{"name": e["name"], "path": e["path"]} for e in pool],
            "games_total": games_total,
            "time_split_s": {"env": round(env_time, 1), "net": round(net_time, 1), "update": round(upd_time, 1)},
            "updates": history,
            "laufzeit": laufzeit_block(t0_wall, cpu_start=t0_cpu, threads=args.env_threads,
                                       n_games=(games_total - games_at_start) or None),
        })

    # --- Hauptschleife -----------------------------------------------------
    for update in range(update_start, args.updates):
        t_upd = time.monotonic()
        n = args.n_envs
        seeds = [int(args.seed) * 1_000_003 + update * n + i for i in range(n)]
        first_players = [i % 2 for i in range(n)]
        # Partien 0..n_main-1 in `env`, n_main..n-1 in `env_t` (Tessa); globale Indizes durchgehend.
        opp_kind = np.where(rng.random(n) < args.self_play_fraction, SELF_PLAY,
                            rng.integers(0, len(pool), size=n))
        opp_kind[n_main:] = TESSA
        learner_seat = rng.integers(0, 2, size=n)
        # Arm S: Stil je Pool-Partie (-1 = keiner, 0 = lange Reihen, 1 = kurze); eigener Zufallsstrom,
        # damit der Hauptstrom ohne den Schalter unveraendert bleibt.
        if args.style_inputs:
            brng = np.random.default_rng([int(args.seed), int(update), 11])
            betas = np.array([float(x) for x in args.style_betas.split(",")], dtype=np.float32)
            hulls = np.array([float(x) for x in args.style_hulls.split(",")], dtype=np.float32)
            style_beta = betas[brng.integers(0, betas.size, size=n)]
            style_hull = hulls[brng.integers(0, hulls.size, size=n)]
        opp_style = np.full(n, -1, dtype=np.int64)
        style_stats = {"same": 0, "deviate": 0}
        opp_learn_stats = {"decisions": 0}
        if args.style_opponent_frac > 0:
            srng = np.random.default_rng([int(args.seed), int(update), 7])
            on = (opp_kind >= 0) & (srng.random(n) < args.style_opponent_frac)
            opp_style[on] = srng.integers(0, 2, size=int(on.sum()))
        t = time.monotonic()
        env.reset(seeds[:n_main], first_players[:n_main])
        if n_tessa:
            env_t.reset_games(list(range(n_tessa)), seeds[n_main:], first_players[n_main:],
                              [int(1 - x) for x in learner_seat[n_main:]])
        env_time += time.monotonic() - t

        rec_planes, rec_flat, rec_mask = [], [], []
        rec_action, rec_logp, rec_value, rec_game, rec_seat, rec_phase = [], [], [], [], [], []
        rec_exc = []
        rec_pot = []
        rec_pot_opp, rec_value_opp = [], []  # Margin-Modus: Gegnersicht je Lern-Entscheid
        outcome = np.zeros((n, 2), dtype=np.float32)
        steps = 0
        tessa_wait = 0.0
        model.eval()
        park = []   # R2: geparkte Stellungen dieses Updates (Slot = Listenindex in env_r)
        teach_stats = {"parked": 0, "no_clone": 0, "dropped_park_full": 0}
        teach_rng = np.random.default_rng([int(args.seed), int(update), 0x7EAC]) if teacher_on else None

        def act(e, offset, n_e):
            """Ein Schritt in Umgebung `e` (Partien offset..offset+n_e-1): Lern- und Pool-Zuege,
            Tessas Partien mit -1. Rueckgabe: Beobachtung (vor dem Schritt) und Lebend-Maske."""
            nonlocal env_time, net_time
            tt = time.monotonic()
            ob = api.observe(e)
            env_time += time.monotonic() - tt
            live = ~ob.done
            if not live.any():
                return ob, live
            g = np.arange(offset, offset + n_e)
            if args.style_inputs:
                ob.flat = np.concatenate([ob.flat, np.stack([style_beta[g], style_hull[g]], axis=1)], axis=1)
            pot = np.asarray(e.potentials(args.potential_alpha, args.potential_round == "penalty",
                                           args.potential_round == "estimate", args.potential_hull_w), dtype=np.float32).reshape(n_e, 2) \
                if points_mode else None
            if round_w is not None and points_mode:
                # Arm W: Bestandteile wie potential_weight_fit.py, je Runde gewichtet.
                sc = np.asarray(e.scores_unclamped(), dtype=np.float32).reshape(n_e, 2)
                base = np.asarray(e.potentials(args.potential_alpha, False, False, 0.0), dtype=np.float32).reshape(n_e, 2)
                est = np.asarray(e.potentials(args.potential_alpha, False, True, 0.0), dtype=np.float32).reshape(n_e, 2)
                hl = np.asarray(e.potentials(args.potential_alpha, False, False, 1.0), dtype=np.float32).reshape(n_e, 2)
                r = np.clip(ob.round.astype(np.int64), 1, 5)
                pot_w_opp = (sc + round_w[r, 0][:, None] + round_w[r, 1][:, None] * (base - sc)
                             + round_w[r, 2][:, None] * (est - base))
                pot = pot_w_opp + round_w[r, 3][:, None] * (hl - base)
            if args.style_inputs and points_mode:
                # Das Potential ist linear im Huellengewicht (batch_env.rs, GameSlot::potential).
                p0 = np.asarray(e.potentials(args.potential_alpha, args.potential_round == "penalty",
                                             args.potential_round == "estimate", 0.0), dtype=np.float32).reshape(n_e, 2)
                p1 = np.asarray(e.potentials(args.potential_alpha, args.potential_round == "penalty",
                                             args.potential_round == "estimate", 1.0), dtype=np.float32).reshape(n_e, 2)
                pot = p0 + style_hull[g][:, None] * (p1 - p0)
            # Gegner-Potential ohne Huellenterm (die Huelle lenkt nur den Lernenden).
            pot_opp = (np.asarray(e.potentials(args.potential_alpha, args.potential_round == "penalty",
                                               args.potential_round == "estimate", 0.0),
                                  dtype=np.float32).reshape(n_e, 2) if args.potential_hull_w != 0 else pot) \
                if margin_mode else None
            if round_w is not None and margin_mode:
                pot_opp = pot_w_opp
            actions = np.full(n_e, -1, dtype=np.int64)
            is_learner = live & ((opp_kind[g] == SELF_PLAY) | (ob.to_move == learner_seat[g]))
            tt = time.monotonic()
            with torch.no_grad():
                idx = np.nonzero(is_learner)[0]
                if idx.size:
                    mask_t = torch.from_numpy(ob.mask[idx]).to(device)
                    logits, value, aux = net_forward(model, ob.planes[idx], ob.flat[idx])
                    logp_all = pm.masked_log_probs(logits, mask_t, phase_temperature(ob.phase[idx]))
                    a = torch.distributions.Categorical(logits=logp_all).sample()
                    a_np = a.cpu().numpy()
                    exc = np.zeros(idx.size, dtype=bool)
                    if args.excursion_prob > 0:
                        exc = rng.random(idx.size) < args.excursion_prob
                        if exc.any():
                            a_np[exc] = api.random_legal_actions(ob.mask[idx][exc], rng)
                    logp = logp_all.gather(1, torch.from_numpy(a_np).to(device).unsqueeze(1)).squeeze(1)
                    if teacher_on and e is env:
                        # R2: Stellung VOR dem Zug parken; Top-k aus den Logits (temperaturunabhaengig),
                        # Index 0 = Policy-argmax.
                        tk = args.rollout_teacher_top_k
                        ph = ob.phase[idx]
                        cand = np.nonzero(((ph == api.PHASE_DRAFTING) | (ph == api.PHASE_TILING))
                                          & (ob.mask[idx].sum(axis=1) >= tk))[0]
                        if cand.size and args.rollout_teacher_overflow_only:
                            # Arm G: nur Drafting-Stellungen, deren Policy-argmax ueberlaeuft
                            # (BatchEnv.drafting_overflow, Engine wendet den Zug auf einer Kopie an).
                            cand = cand[ph[cand] == api.PHASE_DRAFTING]
                            if cand.size:
                                lg_c = logits[cand].masked_fill(~mask_t[cand], pm.MASK_FILL)
                                amax = lg_c.argmax(dim=1).cpu().numpy()
                                ovf = np.asarray(env.drafting_overflow([int(idx[j]) for j in cand],
                                                                      [int(x) for x in amax]), dtype=bool)
                                teach_stats["overflow_states"] = teach_stats.get("overflow_states", 0) + int(ovf.sum())
                                cand = cand[ovf]
                        if cand.size:
                            cand = cand[teach_rng.random(cand.size) < args.rollout_teacher_prob]
                        if cand.size:
                            lg_m = logits.masked_fill(~mask_t, pm.MASK_FILL).float().cpu().numpy()
                            for j in cand:
                                if len(park) >= args.rollout_teacher_park:
                                    teach_stats["dropped_park_full"] += 1
                                    continue
                                gi = int(idx[j])
                                if not env_r.clone_from_env(env, gi, len(park),
                                                            rt.world_seed(args.seed, update, len(park), -1)):
                                    teach_stats["no_clone"] += 1
                                    continue
                                top = np.argsort(-lg_m[j], kind="stable")[:tk]
                                park.append({"planes": ob.planes[gi].copy(), "flat": ob.flat[gi].copy(),
                                             "mask": ob.mask[gi].copy(), "phase": int(ob.phase[gi]),
                                             "top": [int(x) for x in top]})
                    actions[idx] = a_np
                    rec_planes.append(ob.planes[idx])  # Fancy-Index kopiert bereits
                    rec_flat.append(ob.flat[idx])
                    rec_mask.append(ob.mask[idx])
                    rec_action.append(a_np)
                    rec_logp.append(logp.cpu().numpy())
                    rec_value.append(value.float().cpu().numpy())
                    rec_game.append(idx + offset)
                    rec_seat.append(ob.to_move[idx])
                    rec_phase.append(ob.phase[idx])
                    rec_exc.append(exc)
                    if points_mode:
                        rec_pot.append(pot[idx, ob.to_move[idx]])
                    if margin_mode:
                        rec_pot_opp.append(pot_opp[idx, 1 - ob.to_move[idx]])
                        rec_value_opp.append(aux.float().cpu().numpy())
                opp_live = live & ~is_learner & (opp_kind[g] != TESSA)
                for k in np.unique(opp_kind[g][opp_live]):
                    kidx = np.nonzero(opp_live & (opp_kind[g] == k))[0]
                    mask_t = torch.from_numpy(ob.mask[kidx]).to(device)
                    logits, _, _ = net_forward(pool[int(k)]["model"], ob.planes[kidx], ob.flat[kidx])
                    logp_all = pm.masked_log_probs(logits, mask_t, args.opponent_temperature)
                    a_opp = torch.distributions.Categorical(logits=logp_all).sample().cpu().numpy()
                    styled = np.zeros(kidx.size, dtype=bool)
                    if args.style_opponent_frac > 0:
                        st = opp_style[g[kidx]]
                        cand_rows = np.nonzero((st >= 0) & (ob.phase[kidx] == api.PHASE_DRAFTING))[0]
                        if cand_rows.size:
                            pr = logp_all[cand_rows].exp().float().cpu().numpy()
                            for j, pj in zip(cand_rows, pr):
                                top = np.argsort(-pj, kind="stable")[:3]
                                near = [int(t) for t in top if pj[t] > 0 and pj[t] >= args.style_near_tie * pj[top[0]]
                                        and 10 <= int(t) <= 273]
                                if len(near) < 2:
                                    continue
                                # Stein-ID 10 + Farbe*48 + (Reihe+1)*6 + Quelle (features.rs:2175-2179);
                                # Reihe+1 = 0 ist die Strafleiste, 1..6 die Musterreihen.
                                r_ids = [((t - 10) % 48) // 6 for t in near]
                                if st[j] == 0:   # lange Reihen
                                    score = r_ids
                                else:            # kurze Reihen, Strafleiste zuletzt
                                    score = [(7 - r) if r >= 1 else -1 for r in r_ids]
                                best = near[int(np.argmax(score))]
                                styled[j] = best != int(a_opp[j])
                                a_opp[j] = best
                                style_stats["deviate" if styled[j] else "same"] += 1
                    actions[kidx] = a_opp
                    if args.learn_opponent_moves:
                        lrn = np.nonzero(~styled)[0]
                        if lrn.size:
                            sub = kidx[lrn]
                            logp_b = logp_all[lrn].gather(1, torch.from_numpy(a_opp[lrn]).to(device).unsqueeze(1)).squeeze(1)
                            _, value_c, aux_c = net_forward(model, ob.planes[sub], ob.flat[sub])
                            rec_planes.append(ob.planes[sub])
                            rec_flat.append(ob.flat[sub])
                            rec_mask.append(ob.mask[sub])
                            rec_action.append(a_opp[lrn])
                            rec_logp.append(logp_b.cpu().numpy())
                            rec_value.append(value_c.float().cpu().numpy())
                            rec_game.append(sub + offset)
                            rec_seat.append(ob.to_move[sub])
                            rec_phase.append(ob.phase[sub])
                            rec_exc.append(np.zeros(sub.size, dtype=bool))
                            if points_mode:
                                rec_pot.append(pot[sub, ob.to_move[sub]])
                            if margin_mode:
                                rec_pot_opp.append(pot_opp[sub, 1 - ob.to_move[sub]])
                                rec_value_opp.append(aux_c.float().cpu().numpy())
                            opp_learn_stats["decisions"] += int(sub.size)
            net_time += time.monotonic() - tt
            tt = time.monotonic()
            rewards, _done, finished = api.step(e, actions)
            env_time += time.monotonic() - tt
            outcome[g[finished]] = rewards[finished]
            return ob, live

        main_live = True
        tessa_future = None
        tessa_live = n_tessa > 0
        while main_live or tessa_live or tessa_future is not None:
            if tessa_future is not None and (tessa_future.done() or not main_live):
                tw = time.monotonic()
                t_idx, (t_rew, _t_done, t_fin) = tessa_future.result()
                tessa_wait += time.monotonic() - tw
                tessa_future = None
                t_rew = np.asarray(t_rew, dtype=np.float32).reshape(-1, 2)
                for j, gi in enumerate(t_idx):
                    if t_fin[j]:
                        outcome[n_main + gi] = t_rew[j]
            if tessa_live and tessa_future is None:
                ob_t, live_t = act(env_t, n_main, n_tessa)
                tessa_live = bool(live_t.any())
                if tessa_live:
                    # Tessa am Zug in den vor `step` lebenden Partien, deren Zug -1 war (unveraendert).
                    gt = np.arange(n_main, n)
                    t_idx = [int(i) for i in np.nonzero(live_t & (ob_t.to_move != learner_seat[gt])
                                                        & (opp_kind[gt] == TESSA))[0]]
                    if t_idx:
                        tessa_future = tessa_pool.submit(lambda ix=t_idx: (ix, env_t.tessa_step(ix)))
                    # Partien, die gerade beendet wurden, faengt die naechste Beobachtung ab.
            if main_live:
                _ob, live_m = act(env, 0, n_main)
                main_live = bool(live_m.any())
                steps += 1
                if args.progress_every and steps % args.progress_every == 0:
                    print(f"  u{update} Schritt {steps}: {int(live_m.sum())}/{n_main} Partien laufen"
                          + (f", Tessa-Partien laufen" if tessa_live else ""), flush=True)
            elif tessa_future is not None:
                tessa_future.result()  # blockiert bis fertig; ausgewertet am Schleifenanfang

        truncated = np.asarray(env.truncated(), dtype=bool)
        scores = np.asarray(env.scores(), dtype=np.int64).reshape(n_main, 2)
        final_unclamped = np.asarray(env.scores_unclamped(), dtype=np.float32).reshape(n_main, 2)
        if n_tessa:
            terrs = [x for x in env_t.errors() if x]
            if terrs:
                raise SystemExit(f"Fehler in Tessa-Partien: {terrs[:3]}")
            truncated = np.concatenate([truncated, np.asarray(env_t.truncated(), dtype=bool)])
            scores = np.concatenate([scores, np.asarray(env_t.scores(), dtype=np.int64).reshape(n_tessa, 2)])
            final_unclamped = np.concatenate([final_unclamped, np.asarray(env_t.scores_unclamped(),
                                                                          dtype=np.float32).reshape(n_tessa, 2)])
        games_total += n

        # --- R2: Geschwister-Rollouts der geparkten Stellungen ----------------
        extra = None
        if teacher_on and park:
            t_r = time.monotonic()
            P, K, TK = len(park), args.rollout_teacher_k, args.rollout_teacher_top_k

            def argmax_fn(planes, flat, mask):
                out = []
                with torch.no_grad():
                    for a in range(0, len(planes), 4096):
                        lg, _, _ = net_forward(model, planes[a:a + 4096], flat[a:a + 4096])
                        m = torch.from_numpy(np.ascontiguousarray(mask[a:a + 4096])).to(device)
                        out.append(lg.masked_fill(~m, pm.MASK_FILL).argmax(dim=1).cpu().numpy())
                return np.concatenate(out)

            jobs = [(s, aid, w) for s in range(P) for aid in park[s]["top"] for w in range(K)]
            res, r_trunc = rt.run_rollouts(env_r, argmax_fn, jobs, list(range(P)), r_workers, args.seed, update)
            res = res.reshape(P, TK, K, 3)
            ex = {"planes": [], "flat": [], "mask": [], "phase": [], "act": [], "val": [], "teach": [],
                  "own": [], "opp": []}
            n_dis = n_sep = 0
            for s in range(P):
                best, dis, sep = rt.select_teacher(res[s, :, :, 0])
                n_dis += int(dis)
                n_sep += int(dis and sep)
                if dis and sep:
                    p_ = park[s]
                    ex["planes"].append(p_["planes"]); ex["flat"].append(p_["flat"]); ex["mask"].append(p_["mask"])
                    ex["phase"].append(p_["phase"]); ex["act"].append(p_["top"][best])
                    ex["val"].append(False); ex["teach"].append(True); ex["own"].append(0.0); ex["opp"].append(0.0)
            n_teach = len(ex["act"])
            if args.rollout_teacher_value:
                counts_l, ids_l, planes_b, flat_b, sign_l, term_l = env_r.lookahead_observations(
                    list(range(P)), int(args.seed) ^ int(update))
                ids_l = np.asarray(ids_l, dtype=np.int64)
                kk = len(ids_l)
                sp = np.frombuffer(planes_b, dtype="<f4").reshape(kk, env_r.planes_channels, api.PLANE_H, api.PLANE_W)
                sf = np.frombuffer(flat_b, dtype="<f4").reshape(kk, env_r.flat_width)
                sign_l = np.asarray(sign_l, dtype=np.float32)
                term_l = np.asarray(term_l, dtype=np.float32)
                one = np.zeros(n_actions, dtype=bool)
                one[0] = True   # Wert-Zeilen: eine Schein-ID, damit Policy-Terme endlich und wirkungslos sind
                pos = 0
                for s, c in enumerate(counts_l):
                    for j in range(pos, pos + c):
                        aid = int(ids_l[j])
                        if aid not in park[s]["top"] or not np.isnan(term_l[j]):
                            continue
                        ci = park[s]["top"].index(aid)
                        own_m, opp_m = res[s, ci, :, 1].mean(), res[s, ci, :, 2].mean()
                        if sign_l[j] < 0:   # dort zieht der Gegner: Sichten tauschen
                            own_m, opp_m = opp_m, own_m
                        ex["planes"].append(sp[j].copy()); ex["flat"].append(sf[j].copy()); ex["mask"].append(one)
                        ex["phase"].append(api.PHASE_DRAFTING); ex["act"].append(0)
                        ex["val"].append(True); ex["teach"].append(False)
                        ex["own"].append(float(own_m)); ex["opp"].append(float(opp_m))
                    pos += c
            extra = ex if ex["act"] else None
            teach_stats.update({"parked": P, "rollouts": len(jobs), "rollouts_truncated": int(r_trunc),
                                "disagree": n_dis, "teacher_rows": n_teach,
                                "value_rows": len(ex["act"]) - n_teach,
                                "wall_s": round(time.monotonic() - t_r, 1)})

        # --- GAE je (Partie, Sitz) ----------------------------------------
        game_arr = np.concatenate(rec_game) if rec_game else np.zeros(0, dtype=np.int64)
        seat_arr = np.concatenate(rec_seat) if rec_seat else np.zeros(0, dtype=np.int64)
        value_arr = np.concatenate(rec_value) if rec_value else np.zeros(0, dtype=np.float32)
        exc_arr = np.concatenate(rec_exc) if rec_exc else np.zeros(0, dtype=bool)
        pot_arr = (np.concatenate(rec_pot) if rec_pot else np.zeros(0, dtype=np.float32)) * args.points_scale
        if points_mode:
            # Kritiker: Punkte-Kopf sagt Endstand*scale voraus; Restertrag V(t) = Vorhersage - P(t)*scale.
            value_arr = value_arr - pot_arr
        if margin_mode:
            pot_opp_arr = np.concatenate(rec_pot_opp).astype(np.float32) * args.points_scale \
                if rec_pot_opp else np.zeros(0, dtype=np.float32)
            value_opp_arr = (np.concatenate(rec_value_opp) if rec_value_opp
                             else np.zeros(0, dtype=np.float32)) - pot_opp_arr
            ret_opp_arr = np.zeros(len(game_arr), dtype=np.float32)
        after_exc = np.zeros(len(game_arr), dtype=bool)
        adv_arr = np.zeros(len(game_arr), dtype=np.float32)
        ret_arr = np.zeros(len(game_arr), dtype=np.float32)
        keep = np.zeros(len(game_arr), dtype=bool)
        order = np.argsort(game_arr * 2 + seat_arr, kind="stable")  # stabil: Zugreihenfolge bleibt
        key_sorted = (game_arr * 2 + seat_arr)[order]
        boundaries = np.flatnonzero(np.diff(key_sorted)) + 1
        for chunk in np.split(order, boundaries):
            if chunk.size == 0:
                continue
            g, s = int(game_arr[chunk[0]]), int(seat_arr[chunk[0]])
            if truncated[g]:
                continue
            cut_c = exc_arr[chunk] if args.excursion_trace_cut else None
            if points_mode:
                p_c = pot_arr[chunk].astype(np.float64)
                rew = np.empty(len(chunk), dtype=np.float64)
                rew[:-1] = p_c[1:] - p_c[:-1]
                rew[-1] = float(final_unclamped[g, s]) * args.points_scale - p_c[-1]
                adv, ret = pm.compute_gae(rew, value_arr[chunk].astype(np.float64), 0.0, args.gamma, args.gae_lambda,
                                          cut_c)
                if margin_mode:
                    # GAE ist linear in Belohnung und Wert: GAE(eigen - beta*gegner) = GAE_eigen - beta*GAE_gegner.
                    q_c = pot_opp_arr[chunk].astype(np.float64)
                    rew_o = np.empty(len(chunk), dtype=np.float64)
                    rew_o[:-1] = q_c[1:] - q_c[:-1]
                    rew_o[-1] = float(final_unclamped[g, 1 - s]) * args.points_scale - q_c[-1]
                    adv_o, ret_o = pm.compute_gae(rew_o, value_opp_arr[chunk].astype(np.float64), 0.0,
                                                  args.gamma, args.gae_lambda, cut_c)
                    adv = adv - (float(style_beta[g]) if args.style_inputs else args.margin_beta) * adv_o
                    ret_opp_arr[chunk] = ret_o
            else:
                adv, ret = pm.terminal_trajectory_gae(value_arr[chunk], float(outcome[g, s]),
                                                      args.gamma, args.gae_lambda)
            after_exc[chunk[1:]] = exc_arr[chunk[:-1]]
            adv_arr[chunk] = adv
            ret_arr[chunk] = ret
            keep[chunk] = True

        # --- Update --------------------------------------------------------
        t = time.monotonic()
        if args.lr_schedule == "cosine":
            span = max(1, args.updates - 1 - update_start)
            frac = min(1.0, (update - update_start) / span)
            lr_now = args.lr_end + 0.5 * (args.lr - args.lr_end) * (1.0 + math.cos(math.pi * frac))
            for pg in optimizer.param_groups:
                pg["lr"] = lr_now
        klw = pm.kl_weight(update, args.kl_schedule, args.kl_coef_start, args.kl_coef_end,
                           args.kl_decay_updates, args.kl_half_life_updates)
        sel = np.flatnonzero(keep)
        planes_all = torch.from_numpy(np.concatenate(rec_planes)[sel]) if sel.size else None
        flat_all = torch.from_numpy(np.concatenate(rec_flat)[sel]) if sel.size else None
        mask_all = torch.from_numpy(np.concatenate(rec_mask)[sel]) if sel.size else None
        act_all = torch.from_numpy(np.concatenate(rec_action)[sel]) if sel.size else None
        temp_all = phase_temperature(np.concatenate(rec_phase)[sel]) if sel.size else None
        logp_old_all = torch.from_numpy(np.concatenate(rec_logp)[sel]) if sel.size else None
        adv_all = torch.from_numpy(adv_arr[sel]) if sel.size else None
        ret_all = torch.from_numpy(ret_arr[sel]) if sel.size else None
        pol_all = torch.from_numpy(~exc_arr[sel]) if sel.size else None
        # Value-Maske: mit Spur-Schnitt lernt der Kritiker nicht aus dem Ausflugs-Entscheid selbst
        # (sein Return gehoert zum Zufallszug, nicht zur Policy), wohl aber aus allem danach.
        val_all = (torch.from_numpy(~exc_arr[sel]) if args.excursion_trace_cut
                   else torch.ones(sel.size, dtype=torch.bool)) if sel.size else None
        pot_all = torch.from_numpy(pot_arr[sel].astype(np.float32)) if (sel.size and points_mode) else None
        opp_target_all = torch.from_numpy((ret_opp_arr + pot_opp_arr)[sel].astype(np.float32)) \
            if (sel.size and margin_mode) else None
        teach_all = None
        if extra is not None and sel.size:
            # R2-Zeilen anhaengen: Lehr-Zeilen (nur Kreuzentropie) und Wert-Zeilen (nur Kritiker).
            ne = len(extra["act"])
            planes_all = torch.cat([planes_all, torch.from_numpy(np.stack(extra["planes"]))])
            flat_all = torch.cat([flat_all, torch.from_numpy(np.stack(extra["flat"]))])
            mask_all = torch.cat([mask_all, torch.from_numpy(np.stack(extra["mask"]))])
            act_all = torch.cat([act_all, torch.tensor(extra["act"], dtype=act_all.dtype)])
            temp_all = torch.cat([temp_all, phase_temperature(np.asarray(extra["phase"]))])
            logp_old_all = torch.cat([logp_old_all, torch.zeros(ne, dtype=logp_old_all.dtype)])
            adv_all = torch.cat([adv_all, torch.zeros(ne, dtype=adv_all.dtype)])
            ret_all = torch.cat([ret_all, torch.zeros(ne, dtype=ret_all.dtype)])
            pol_all = torch.cat([pol_all, torch.zeros(ne, dtype=torch.bool)])
            val_all = torch.cat([val_all, torch.tensor(extra["val"], dtype=torch.bool)])
            pot_all = torch.cat([pot_all, torch.tensor(extra["own"], dtype=torch.float32) * args.points_scale])
            opp_target_all = torch.cat([opp_target_all,
                                        torch.tensor(extra["opp"], dtype=torch.float32) * args.points_scale])
            teach_all = torch.cat([torch.zeros(sel.size, dtype=torch.bool), torch.tensor(extra["teach"], dtype=torch.bool)])
        n_rows = int(planes_all.shape[0]) if sel.size else 0
        warmup = update < update_start + args.critic_warmup_updates
        sums = {"policy_loss": 0.0, "value_loss": 0.0, "entropy": 0.0, "kl_anchor": 0.0,
                "clipfrac": 0.0, "approx_kl": 0.0}
        n_mb = 0
        early_stop_epoch = None
        if sel.size:
            if args.normalize_advantages:
                # Statistik nur ueber Policy-Entscheide (Ausfluege gehen nicht in den Policy-Verlust).
                adv_pol = pm.normalize(adv_all[pol_all]) if bool(pol_all.any()) else adv_all[pol_all]
                adv_all = adv_all.clone()
                adv_all[pol_all] = adv_pol
            for epoch in range(args.ppo_epochs):
                perm = torch.randperm(n_rows)
                epoch_kl, epoch_mb = 0.0, 0
                for start in range(0, n_rows, args.minibatch_size):
                    mb = perm[start:start + args.minibatch_size]
                    mask_mb = mask_all[mb].to(device)
                    logits, value, wdl = net_forward(model, planes_all[mb], flat_all[mb])
                    temp_mb = temp_all[mb]
                    logp_all = pm.masked_log_probs(logits, mask_mb, temp_mb)
                    act_mb = act_all[mb].to(device)
                    logp_new = logp_all.gather(1, act_mb.unsqueeze(1)).squeeze(1)
                    pm_mb = pol_all[mb].to(device)
                    if bool(pm_mb.any()):
                        pol_loss, diag = pm.clipped_policy_loss(logp_new[pm_mb], logp_old_all[mb].to(device)[pm_mb],
                                                                adv_all[mb].to(device)[pm_mb], args.clip)
                    else:
                        pol_loss, diag = logp_new.sum() * 0.0, {"clipfrac": 0.0, "approx_kl": 0.0}
                    if teach_all is not None:
                        tm = teach_all[mb].to(device)
                        if bool(tm.any()):
                            # R2: Kreuzentropie zum Rollout-Sieger; je Lehr-Stellung Gewicht
                            # rollout_teacher_weight relativ zu einem PPO-Entscheid.
                            n_p, n_t = int(pm_mb.sum()), int(tm.sum())
                            ce_sum = -logp_new[tm].sum()
                            pol_loss = (pol_loss * n_p + args.rollout_teacher_weight * ce_sum) / (n_p + n_t)
                    ret_mb = ret_all[mb].to(device)
                    vm = val_all[mb].to(device)
                    if not bool(vm.any()):
                        v_loss = value.sum() * 0.0
                    elif points_mode:
                        # Ziel des Punkte-Kopfs: Endstand*scale = Restertrag + P(t)*scale.
                        v_loss = pm.scalar_value_loss(value[vm], (ret_mb + pot_all[mb].to(device))[vm])
                        if margin_mode:
                            # Margin-Modus: opp_points-Kopf sagt den Gegner-Endstand*scale voraus.
                            v_loss = v_loss + pm.scalar_value_loss(wdl[vm], opp_target_all[mb].to(device)[vm])
                    else:
                        v_loss = (pm.wdl_value_loss(wdl[vm], ret_mb[vm]) if wdl is not None
                                  else pm.scalar_value_loss(value[vm], ret_mb[vm]))
                    ent = pm.masked_entropy(logp_all, mask_mb).mean()
                    with torch.no_grad():
                        ref_logits, _, _ = net_forward(ref_model, planes_all[mb], flat_all[mb])
                        logp_ref = pm.masked_log_probs(ref_logits, mask_mb, temp_mb)
                    kl = pm.anchor_kl(logp_all, logp_ref, mask_mb, args.kl_direction).mean()
                    if warmup:
                        loss = args.value_coef * v_loss  # P5-Aufwaermphase: nur der Kritiker lernt
                    else:
                        loss = pol_loss + args.value_coef * v_loss - args.entropy_coef * ent + klw * kl
                    optimizer.zero_grad(set_to_none=True)
                    loss.backward()
                    torch.nn.utils.clip_grad_norm_(model.parameters(), args.max_grad_norm)
                    optimizer.step()
                    sums["policy_loss"] += pol_loss.item()
                    sums["value_loss"] += v_loss.item()
                    sums["entropy"] += ent.item()
                    sums["kl_anchor"] += kl.item()
                    sums["clipfrac"] += diag["clipfrac"]
                    sums["approx_kl"] += diag["approx_kl"]
                    n_mb += 1
                    epoch_kl += diag["approx_kl"]
                    epoch_mb += 1
                if args.target_kl > 0 and epoch_mb and epoch_kl / epoch_mb > 1.5 * args.target_kl:
                    early_stop_epoch = epoch
                    break
        upd_time += time.monotonic() - t

        # --- Kennzahlen -----------------------------------------------------
        phase_arr = np.concatenate(rec_phase) if rec_phase else np.zeros(0, dtype=np.int64)
        act_arr = np.concatenate(rec_action) if rec_action else np.zeros(0, dtype=np.int64)
        valid = ~truncated
        learner_scores = scores[np.arange(n), learner_seat]
        opp_scores = scores[np.arange(n), 1 - learner_seat]
        vs_pool = {}
        for k, e in enumerate(pool):
            gsel = valid & (opp_kind == k)
            if gsel.any():
                wins = (outcome[np.arange(n), learner_seat][gsel] > 0).sum()
                vs_pool[e["name"]] = {"games": int(gsel.sum()), "wins": int(wins)}
        if n_tessa:
            gsel = valid & (opp_kind == TESSA)
            if gsel.any():
                wins = (outcome[np.arange(n), learner_seat][gsel] > 0).sum()
                vs_pool["tessa"] = {"games": int(gsel.sum()), "wins": int(wins),
                                    "learner_points": float(learner_scores[gsel].mean()),
                                    "tessa_points": float(opp_scores[gsel].mean())}

        def explained_variance(msk):
            msk = msk & keep
            if msk.sum() < 2:
                return None
            r = ret_arr[msk]
            var_r = float(np.var(r))
            return None if var_r <= 0 else 1.0 - float(np.var(r - value_arr[msk])) / var_r

        value_diag = {
            "explained_variance": explained_variance(np.ones(len(game_arr), dtype=bool)),
            "explained_variance_tessa_games": explained_variance(opp_kind[game_arr] == TESSA) if n_tessa else None,
            "explained_variance_after_excursion": explained_variance(after_exc),
            "explained_variance_opp": (
                None if not margin_mode or keep.sum() < 2 or float(np.var(ret_opp_arr[keep])) <= 0
                else 1.0 - float(np.var(ret_opp_arr[keep] - value_opp_arr[keep])) / float(np.var(ret_opp_arr[keep]))),
            "excursions": int(exc_arr.sum()),
            "excursion_share": float(exc_arr.mean()) if len(exc_arr) else None,
            "decisions_after_excursion": int(after_exc.sum()),
        }
        stats = json.loads(env.stats_json())
        row = {
            "update": update,
            "games": n,
            "truncated": int(truncated.sum()),
            "learner_decisions": int(len(game_arr)),
            "learner_decisions_tiling": int((phase_arr == api.PHASE_TILING).sum()),
            # Davon Chip-Einzelentscheide (Chip-Art oder Abschluss, nur in der Chip-Zwischenstufe legal).
            "learner_decisions_chip_stage": int(((phase_arr == api.PHASE_TILING) & np.isin(
                act_arr, list(api.CHIP_PICK_ID_RANGE) + [api.CHIP_FINISH_ACTION_ID])).sum()),
            "trained_decisions": int(sel.size),
            "kl_weight": klw,
            "lr": float(optimizer.param_groups[0]["lr"]),
            "style_opponent": ({"games": int((opp_style >= 0).sum()), **style_stats}
                               if args.style_opponent_frac > 0 else None),
            "opponent_moves_learned": (opp_learn_stats["decisions"] if args.learn_opponent_moves else None),
            "early_stop_epoch": early_stop_epoch,
            **{k: (v / n_mb if n_mb else None) for k, v in sums.items()},
            "vs_pool": vs_pool,
            "value_diag": value_diag,
            "reward": args.reward,
            "critic_warmup": bool(warmup),
            "learner_points_unclamped_mean": float(final_unclamped[np.arange(n), learner_seat][valid].mean())
            if valid.any() else None,
            "tessa_wait_s": round(tessa_wait, 1),
            # Kennzahlen 5 und 6 (CLAUDE.md Messbericht), Lernsitz, nur nicht abgeschnittene Partien.
            "learner_points_mean": float(learner_scores[valid].mean()) if valid.any() else None,
            "learner_margin_mean": float((learner_scores - opp_scores)[valid].mean()) if valid.any() else None,
            "env_decisions_mean": float(np.mean(stats["decisions"])),
            "env_forced_mean": float(np.mean(stats["forced"])),
            "env_id_collisions_total": int(np.sum(stats["id_collisions"])),
            "env_tiling_id_collisions_total": int(np.sum(stats["tiling_id_collisions"])),
            "env_stack_slot_id_collisions_total": int(np.sum(stats["stack_slot_id_collisions"])),
            # Stapel-Wahl-Zustaende je Zahl gezogener Platten (Index 0..18), beide Sitze.
            "env_stack_slot_states_by_drawn": np.sum(np.asarray(stats["stack_slot_states_by_drawn"]), axis=0).tolist(),
            # Ziehungen (DrawStackPeek, beide Sitze), davon aus eigenem bzw. fremdem bekannten
            # Rueckgabeblock (eigene: Vorderseite vor "stop" sichtbar, engine/src/pending_stage.rs).
            "env_stack_draws": int(np.sum(stats["stack_draws"])),
            "env_stack_draws_own_block": int(np.sum(stats["stack_draws_own_block"])),
            "env_stack_draws_foreign_block": int(np.sum(stats["stack_draws_foreign_block"])),
            # Chip-Zwischenstufe (beide Sitze): Einzelwahlen (inkl. erzwungener), Abschluesse,
            # angewandte Allokationen und davon nicht gierige (engine/src/batch_env.rs).
            "env_chip_picks": int(np.sum(stats["chip_picks"])),
            "env_chip_finishes": int(np.sum(stats["chip_finishes"])),
            "env_chip_allocations_applied": int(np.sum(stats["chip_allocations_applied"])),
            "env_chip_allocations_non_greedy": int(np.sum(stats["chip_allocations_non_greedy"])),
            "rollout_steps": steps,
            "tessa_games": n_tessa,
            "rollout_teacher": teach_stats if teacher_on else None,
            "wall_s": round(time.monotonic() - t_upd, 1),
        }
        history.append(row)
        pool_txt = ", ".join(f"{k}:{v['wins']}/{v['games']}" for k, v in vs_pool.items())
        print(f"Update {update}: {n} Partien ({row['truncated']} abgeschnitten), "
              f"{row['trained_decisions']} Entscheide, KL-Gewicht {klw:.4f}, "
              f"pol {row['policy_loss']}, val {row['value_loss']}, ent {row['entropy']}, "
              f"kl {row['kl_anchor']}, approx_kl {row['approx_kl']}, gegen Pool [{pool_txt}], "
              + (f"Lehrer {teach_stats.get('teacher_rows', 0)}/{teach_stats['parked']}, " if teacher_on else "")
              + f"{row['wall_s']} s", flush=True)

        if args.pool_snapshot_every and (update + 1) % args.pool_snapshot_every == 0:
            add_snapshot(update)
        if args.checkpoint_every and (update + 1) % args.checkpoint_every == 0:
            save_checkpoint(out_dir / f"ppo_u{update:05d}.pth", update, include_optimizer=True)
        write_manifest("running")

    save_checkpoint(out_dir / "ppo_final.pth", max(args.updates - 1, 0), include_optimizer=True)
    write_manifest("done")
    print(f"Fertig: {games_total} Partien, Manifest {out_dir / 'ppo_manifest.json'}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
