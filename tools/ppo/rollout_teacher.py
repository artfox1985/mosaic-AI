# -*- coding: utf-8 -*-
"""Gekoppelte Geschwister-Rollouts als Lehrer im PPO (evaluations/PREREG_coupled_sibling_rollouts.md
par.3 R2). Ablauf wie die R1-Sonde (`tools/probes/sibling_rollout_probe.py`), aber innerhalb eines
Updates: Stellungen werden waehrend der Partien in eine eigene Rollout-Umgebung geparkt
(`BatchEnv.clone_from_env`), nach den Partien gespielt, und daraus entstehen

* Lehr-Zeilen: an trennscharfen Abweichungs-Stellungen die Kreuzentropie zum Rollout-Sieger;
* Wert-Zeilen: die Folgestellungen der Kandidaten mit dem Mittel der ungeklemmten Endstaende ueber
  die K Welten als Ziel des Punkte- und des Gegnerkopfs.
"""
from __future__ import annotations

import hashlib
import math

import numpy as np

import batch_env_api as api


def world_seed(base: int, update: int, state_id: int, world: int) -> int:
    h = hashlib.blake2b(f"{base}/{update}/{state_id}/{world}".encode(), digest_size=8).digest()
    return int.from_bytes(h, "little")


def select_teacher(values: np.ndarray):
    """values [top_k, K] (Margin aus Sicht des Ziehenden, Index 0 = Policy-argmax).
    Rueckgabe (best, disagree, separable): best = hoechstes Mittel (Gleichstand mit Index 0 zaehlt
    als Index 0), separable = Bester vor dem Zweiten um mehr als 2 SE ueber die K Welten (gepaart)."""
    means = values.mean(axis=1)
    best = int(np.argmax(means))
    if means[0] >= means[best]:
        best = 0
    order = np.argsort(-means, kind="stable")
    second = int(order[1]) if int(order[0]) == best else int(order[0])
    d = values[best] - values[second]
    K = values.shape[1]
    se = float(d.std(ddof=1)) / math.sqrt(K) if K > 1 else 0.0
    separable = bool(d.mean() > 2 * se) if se > 0 else bool(d.mean() > 0)
    return best, best != 0, separable


def observe_subset(env, indices) -> api.Observation:
    planes_b, flat_b, mask_b, to_move, phase, rnd, done = env.observe_subset([int(i) for i in indices])
    n = len(indices)
    return api.Observation(
        planes=np.frombuffer(planes_b, dtype="<f4").reshape(n, env.planes_channels, api.PLANE_H, api.PLANE_W),
        flat=np.frombuffer(flat_b, dtype="<f4").reshape(n, env.flat_width),
        mask=np.frombuffer(mask_b, dtype=np.uint8).reshape(n, env.num_actions).astype(bool),
        to_move=np.asarray(to_move, dtype=np.int64), phase=np.asarray(phase, dtype=np.int64),
        round=np.asarray(rnd, dtype=np.int64), done=np.asarray(done, dtype=bool))


def run_rollouts(env_r, argmax_fn, jobs, park_of, workers, seed, update, src_env=None, clear_tessa=False,
                 capture=None):
    """jobs: (state_id, action_id, world). Je Job Klon des Park-Slots in der Welt, Zug, dann beide
    Seiten argmax (argmax_fn(planes, flat, mask) -> IDs) bis zum Ende. Rueckgabe je Job:
    (Margin geklemmt aus Sicht des Ziehenden, eigener ungeklemmter Endstand, ungeklemmter Endstand
    des Gegners) und die Zahl abgeschnittener Partien.

    `src_env`: Quelle ist Partie `park_of[state_id]` dieser ANDEREN Umgebung (Klon direkt, ohne
    Park-Slot; Rollouts zur Spielzeit, PREREG_play_time_rollouts.md par.3). `clear_tessa`: nach dem
    Klon die Tessa-Sitze loeschen, damit argmax_fn beide Seiten spielt. `capture`: Liste; je Job mit
    Welt 0 wird (Job-Index, Planes, Flach, gleicher Ziehender danach, Partie zu Ende) der
    Folgestellung direkt nach dem Kandidaten-Zug angehaengt (Geschwister-Daten fuer den Kritiker)."""
    out = np.zeros((len(jobs), 3), dtype=np.float64)
    trunc = 0
    W = len(workers)
    for a in range(0, len(jobs), W):
        part = jobs[a:a + W]
        ws = np.asarray(workers[:len(part)], dtype=np.int64)
        for w, (sid, _aid, world) in zip(ws, part):
            ws_seed = world_seed(seed, update, sid, world)
            ok = (env_r.clone_from_env(src_env, int(park_of[sid]), int(w), ws_seed) if src_env is not None
                  else env_r.clone_into(int(park_of[sid]), int(w), ws_seed))
            if not ok:
                raise RuntimeError(f"Slot {park_of[sid]} laesst keinen Klon zu")
        if clear_tessa:
            env_r.clear_tessa_seats([int(w) for w in ws])
        movers = observe_subset(env_r, ws).to_move.copy()
        env_r.step_subset([int(w) for w in ws], [int(aid) for _, aid, _ in part])
        if capture is not None:
            ob1 = observe_subset(env_r, ws)
            # Potential beider Seiten nach dem Kandidatenzug, Sicht des Ziehenden an der Wurzel, wie im
            # PPO-Rezept (alpha 1,0, faellige Strafe, Huelle 0,25; PREREG_entity_closeout_arms.md, 1e).
            pot = np.asarray(env_r.potentials(1.0, True, False, 0.25), dtype=np.float32).reshape(-1, 2)
            for j, (_sid, _aid, world) in enumerate(part):
                if world == 0:
                    w = int(ws[j])
                    mv = int(movers[j])
                    capture.append((a + j, ob1.planes[j].astype(np.float16), ob1.flat[j].astype(np.float16),
                                    bool(ob1.to_move[j] == movers[j]), bool(ob1.done[j]),
                                    float(pot[w, mv]), float(pot[w, 1 - mv])))
        steps = 0
        while True:
            ob = observe_subset(env_r, ws)
            live = np.nonzero(~ob.done)[0]
            if live.size == 0:
                break
            ids = argmax_fn(ob.planes[live], ob.flat[live], ob.mask[live])
            env_r.step_subset([int(w) for w in ws[live]], [int(x) for x in ids])
            steps += 1
            if steps > 2_000:
                raise RuntimeError("Rollouts enden nicht (2.000 Schritte)")
        sc = np.asarray(env_r.scores(), dtype=np.int64).reshape(-1, 2)
        su = np.asarray(env_r.scores_unclamped(), dtype=np.float64).reshape(-1, 2)
        tr = np.asarray(env_r.truncated(), dtype=bool)
        for j, (w, m) in enumerate(zip(ws, movers)):
            out[a + j] = (sc[w, m] - sc[w, 1 - m], su[w, m], su[w, 1 - m])
            trunc += int(tr[w])
    return out, trunc
