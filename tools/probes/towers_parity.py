"""g2-b35: Paritaet eines Tuerme-Netzes (PyTorch gegen ONNX ueber tract, im bisherigen Inferenzpfad
der Arena, und gegen die native Entity-Inferenz, Punkt 3).

evaluations/PREREG_entity_shared_base_towers.md par.5 ("Export, Paritaet; Inferenz zuerst ueber
tract"). Die Arena liest das ONNX aus tools/export_towers_onnx.py ueber tract (ohne
`MOSAIC_ENTITY_NATIVE`); genau dieser Pfad wird hier geprueft, ueber `mosaic_rust.onnx_eval`
(`Net::load_auto`, Kernausgaenge per Name). Vorbild: tools/probes/actor_critic_parity.py.

Je Zustand (echte Partien, Korpus wie `entity_native_margin_parity.py`):
1. tract gleich PyTorch (`MosaicEntityTowersNet`, Blattwert wie beim Export umgestellt):
   policy, value, value_p (Margin-Netz), points.
2. Gegenprobe, dass der Wert wirklich aus dem Wert-Turm kommt: derselbe Wert, gerechnet mit
   der POLICY-Fusion statt `value_fusion` (PyTorch, Kopie des Netzes), weicht vom tract-Wert ueber
   der Toleranz ab. Bei einem frisch warmgestarteten Netz (S2 = S3) schlaegt diese Gegenprobe
   zwangslaeufig fehl; geprueft werden fertig trainierte Staende. Weicht die Breite der
   Wert-Fusion von der Policy-Fusion ab (par.5b, g2-b37/g2-b38; Breite aus dem Checkpoint), passt
   die Policy-Fusion nicht in den Wert-Turm; dann rechnet die Gegenprobe mit einer neu
   initialisierten Wert-Fusion (`value_via_reset_value_fusion`), Name im Artefakt.
3. Nativ gleich PyTorch (`mosaic_rust.entity_native_eval_json`, erzwungen nativ, mit der
   Lade-Selbstpruefung gegen tract; seit 2026-12-04 kennt die native Entity-Inferenz die
   Tuerme-Bauform, `engine/src/entity_infer.rs` `EntityNet::load_towers` / `towers_forward`):
   policy, value, points, beim Margin-Kopf value_p/value_eu, bei A1 value_p_main/value_eu_main
   und der gelesene Rundenblock; die native Beschreibung beginnt mit "Tuerme[", kein
   opp_points. BIS 2026-12-04 stand hier die umgekehrte Pruefung "native lehnt ab"; sie ist mit
   dem nativen Tuerme-Pfad hinfaellig. Ein Wheel ohne diesen Pfad faellt hier durch (Meldung im
   Artefakt, Feld `native.fehler`). Die tract-Pruefungen 1/2 laufen weiter ohne den Schalter.
1b. par.5d (Form-Feld): traegt der Export `value_m1`/`value_m2` (`--margin-moments`), werden sie
   gegen PyTorch verglichen, RELATIV `|a - b| / max(1, |a|)` (Punkte^2 bis in die Tausende).
   Nativ stehen die Momente nicht in `entity_native_eval_json`; dort prueft sie die
   Lade-Selbstpruefung gegen tract (`net.rs` `max_abs_diff_rows`), die bei jedem Stueck laeuft.
3b. g2-b51 (par.5e, parametrischer Wertkopf): die 111 Logits rechnen Graph (tract) und native
   Inferenz aus 2 bzw. 3 Parametern; geprueft ueber value/value_p/value_eu wie bei Punkt 1/3,
   dazu muss die native Beschreibung `kopf=<logistic|logistic2>` tragen (beim freien Kopf
   keinen solchen Zusatz). Ein Export ohne Kennung `mosaic.value_head_param` wird nativ am
   Graphen erkannt (entity_infer.rs `value_head_form`).
3c. par.10 (parametrische A1-Rundenbloecke, g2-b55/g2-b56, tools/round_block_forms.py): jeder Block
   gibt 2 bzw. 3 Parameter aus, die K Logits rechnen Graph (tract) und native Inferenz. Geprueft
   ueber value/value_p/value_eu in den Runden 1-4 wie bei Punkt 1/3 (dort liest das Blatt den
   Block); die native Beschreibung muss `bloecke=<logistic|logistic2>` tragen (bei freien
   Bloecken keinen solchen Zusatz). Ohne Kennung `mosaic.round_block_param` erkennt die native
   Seite die Form an der Ausgangsbreite (entity_infer.rs `round_block_form`).
3d. g2-b45 (par.5c, eigener Rumpf-Block des Wert-Turms): die native Beschreibung muss
   `wert_block=...` tragen (ohne Block keinen solchen Zusatz; Kennung `mosaic.value_block` und
   Initializer `towers.value_conv_*` verlangt entity_infer.rs zusammen), und eine zweite
   Gegenprobe "ohne Wert-Block" (Wert-Fusion auf der Basis, PyTorch) muss vom tract-Wert ueber der
   Toleranz abweichen.
4. Das ONNX traegt keinen Ausgang `opp_points` (tract: `detect_opp_head` None) -- geprueft an
   den Ausgangsnamen der .sources.json des Exports.

Toleranz VOR der Messung: 1e-3 absolut je Ausgabewert (wie `actor_critic_parity.py`,
`entity_native_margin_parity.py` und `net.rs` ENTITY_NATIVE_SELFCHECK_TOL). Erwartung
(HERLEITUNG, ungemessen): Punkt 1 nahe 0, weil dieselben Gewichte rechnen; tract darf den Graphen
anders optimieren.

Aufruf (exklusiv, CPU; Dauer ungemessen, tract laedt das Netz je Zustand neu, nativ je Stueck
zu --chunk Zeilen):
    python -X utf8 -u tools/probes/towers_parity.py --version g2-b35s1_p2row_ep2 --leaf eu
Erwartet models/alphazero_<version>.pth und models/alphazero_<version>_leaf<leaf>.onnx
(tools/export_towers_onnx.py --margin-leaf-mode <leaf>); ohne --leaf das ONNX ohne Suffix.
"""
from __future__ import annotations

import argparse
import copy
import json
import os
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import numpy as np  # noqa: E402
import torch  # noqa: E402

import mosaic_rust as mr  # noqa: E402
from config import FLAT_ROUND_INDEX, FLAT_ROUND_SCALE  # noqa: E402
from entity_infer_parity_bench import CORPUS_GLOB, collect_states, features_for  # noqa: E402
from entity_native_margin_parity import max_abs, widen_features  # noqa: E402
from export_onnx import _apply_margin_leaf_mode  # noqa: E402
from export_towers_onnx import load_towers_model  # noqa: E402
from neural_net import named_outputs  # noqa: E402

TOLERANCE = 1e-3
MARGIN_FIELDS = ("value_p", "value_eu", "value_p_main", "value_eu_main")
# par.5d (Form-Feld): die zwei Margin-Momente, Plaetze 2 und 3 der tract-Wertzeile
# `[value, value_p, value_m1, value_m2]` (engine/src/net.rs `interleave_value_p_moments`).
MOMENT_FIELDS = ("value_m1", "value_m2")


def max_rel(a, b) -> float:
    """Wie `max_abs`, aber relativ `|a - b| / max(1, |a|)`, a = Referenz (PyTorch); dieselbe
    Form wie die native Lade-Selbstpruefung fuer die Momente (`net.rs` `max_abs_diff_rows`):
    Punkte^2 bis in die Tausende, absolut laege schon die f32-Rundung ueber 1e-3."""
    a = np.asarray(a, np.float64).reshape(-1)
    b = np.asarray(b, np.float64).reshape(-1)
    if a.shape != b.shape:
        return float("inf")
    d = np.abs(a - b) / np.maximum(1.0, np.abs(a))
    return float("inf") if np.isnan(d).any() else float(d.max())


def native_rows(onnx_path: str, feats: np.ndarray, chunk: int) -> tuple[list, str]:
    """`entity_native_eval_json` in Stuecken (erzwungen nativ, je Stueck Neuladen samt
    Lade-Selbstpruefung gegen tract); gibt (Zeilen, Beschreibung des nativen Netzes)."""
    rows: list = []
    desc = ""
    n = feats.shape[0]
    for start in range(0, n, chunk):
        part = feats[start:start + chunk]
        res = json.loads(mr.entity_native_eval_json(onnx_path, part.reshape(-1).tolist(), part.shape[0]))
        rows.extend(res["rows"])
        desc = res["native"]
        print(f"  nativ: {len(rows)}/{n}", flush=True)
    return rows, desc


def native_checks(rows: list, heads: dict, flats: torch.Tensor) -> tuple[dict, list, dict]:
    """Punkt 3: native Zeilen gegen PyTorch. Gibt (Abweichungen, Fehler, A1-Bloecke)."""
    errors: list = []
    is_margin = "margin_logits" in heads
    if is_margin and any(r["margin"] is None for r in rows):
        errors.append("nativ ohne Margin-Wertgroessen bei Margin-Netz")
    if not is_margin and any(r["margin"] is not None for r in rows):
        errors.append("nativ meldet Margin-Wertgroessen bei Nicht-Margin-Netz")
    if any(r["opp_points"] is not None for r in rows):
        errors.append("nativ meldet opp_points, das Tuerme-Netz hat keinen solchen Kopf")
    if errors:
        return {}, errors, {}
    checks = {
        "nativ_gleich_torch_policy": max_abs([r["policy"] for r in rows], heads["policy"]),
        "nativ_gleich_torch_value": max_abs([r["value"] for r in rows], heads["value"].reshape(-1)),
        "nativ_gleich_torch_points": max_abs([r["points"] for r in rows], heads["points"].reshape(-1)),
        "nativ_gleich_tract_value": max_abs([r["value"] for r in rows], [r["tract_value"] for r in rows]),
    }
    block: dict = {}
    if is_margin:
        for f in MARGIN_FIELDS:
            if f in heads:
                checks[f"nativ_gleich_torch_{f}"] = max_abs([r["margin"][f] for r in rows], heads[f].reshape(-1))
        if "value_p_main" in heads:
            rounds = np.round(flats[:, FLAT_ROUND_INDEX].numpy() * FLAT_ROUND_SCALE).astype(int)
            want_block = [int(r) if 1 <= r <= 4 else None for r in rounds]
            got_block = [r["margin"]["round_block"] for r in rows]
            block = {"block_falsch": int(sum(1 for a, b in zip(want_block, got_block) if a != b)),
                     "zeilen_je_block": {str(k): int(sum(1 for b in got_block if b == k))
                                         for k in (1, 2, 3, 4, None)}}
    return checks, errors, block


def tract_rows(onnx_path: str, feats: np.ndarray) -> dict:
    """Je Zeile `onnx_eval` (tract, MOSAIC_ENTITY_NATIVE nicht gesetzt): policy, Wertzeile
    (bei Margin-Netzen `[value, value_p]`), points."""
    pol, val, pts = [], [], []
    n = feats.shape[0]
    for i, row in enumerate(feats):
        p, v, _m, pt = mr.onnx_eval(onnx_path, row.tolist())
        pol.append(p)
        val.append(v)
        pts.append(pt)
        if (i + 1) % 25 == 0 or i + 1 == n:
            print(f"  tract: {i + 1}/{n}", flush=True)
    return {"policy": np.asarray(pol, np.float64), "value": np.asarray(val, np.float64),
            "points": np.asarray(pts, np.float64)}


def value_via_policy_fusion(model, planes, flats) -> np.ndarray:
    """Gegenprobe: `value` eines Netzes, dessen Wert-Turm die Gewichte der Policy-Fusion traegt."""
    probe = copy.deepcopy(model).eval()
    probe.value_fusion.load_state_dict(probe.fusion.state_dict())
    with torch.no_grad():
        return named_outputs(probe, probe(planes, flats))["value"].numpy().astype(np.float64).reshape(-1)


# Seed der Ersatz-Gegenprobe (Wert-Fusion neu initialisiert), fest vor der Messung.
CONTRAST_RESET_SEED = 0


def value_via_reset_value_fusion(model, planes, flats) -> np.ndarray:
    """Ersatz-Gegenprobe fuer eine Wert-Fusion, deren Breite von der Policy-Fusion abweicht
    (par.5b, g2-b37/g2-b38: die Policy-Fusion passt dort nicht in den Wert-Turm): `value` eines
    Netzes, dessen Wert-Fusion neu initialisiert ist (`reset_parameters`, BatchNorm-Statistik neu,
    eigener RNG mit festem Seed, der globale bleibt unberuehrt). Liest tract den Wert-Turm, muss
    der tract-Wert davon abweichen."""
    probe = copy.deepcopy(model).eval()
    with torch.random.fork_rng(devices=[]):
        torch.manual_seed(CONTRAST_RESET_SEED)
        for m in probe.value_fusion.modules():
            if hasattr(m, "reset_parameters"):
                m.reset_parameters()
            if hasattr(m, "reset_running_stats"):
                m.reset_running_stats()
    with torch.no_grad():
        return named_outputs(probe, probe(planes, flats))["value"].numpy().astype(np.float64).reshape(-1)


def value_without_value_block(model, planes, flats) -> np.ndarray:
    """g2-b45, Gegenprobe zum Wert-Block: `value` desselben Netzes, dessen Wert-Fusion die Basis
    liest statt der Tokens des Wert-Blocks (`has_value_block` aus, Kopie). Rechnet tract den Block,
    muss der tract-Wert davon abweichen."""
    probe = copy.deepcopy(model).eval()
    probe.has_value_block = False
    with torch.no_grad():
        return named_outputs(probe, probe(planes, flats))["value"].numpy().astype(np.float64).reshape(-1)


def contrast_value(model, planes, flats) -> tuple[str, np.ndarray]:
    """Gegenprobe je Breite: gleiche Breite wie die Policy-Fusion -> Bestand (Wert ueber die
    Policy-Fusion); sonst die Ersatz-Gegenprobe. Rueckgabe (Name, Werte)."""
    if int(model.value_width) == int(model.fusion[0].out_features):
        return "wert_gegen_policy_fusion", value_via_policy_fusion(model, planes, flats)
    return "wert_gegen_neu_initialisierte_wert_fusion", value_via_reset_value_fusion(model, planes, flats)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--version", required=True, help="Tuerme-Stand, z.B. g2-b35s1_p2row_ep2 (.pth)")
    ap.add_argument("--leaf", default=None, choices=["p", "eu"],
                    help="Blattwert wie beim Export (ONNX alphazero_<version>_leaf<leaf>.onnx)")
    ap.add_argument("--n-states", type=int, default=120)
    ap.add_argument("--per-file", type=int, default=12)
    ap.add_argument("--corpus-glob", default=CORPUS_GLOB)
    ap.add_argument("--chunk", type=int, default=40, help="Zeilen je Aufruf der nativen Auswertung (Punkt 3)")
    ap.add_argument("--moments", action="store_true",
                    help="par.5d: ONNX mit den Margin-Momenten (alphazero_<version>_moments[_leaf<leaf>].onnx, "
                         "tools/export_towers_onnx.py --margin-moments). Die Momente werden verglichen, "
                         "sobald die Ausgangsnamen des Exports sie tragen, auch ohne diesen Schalter.")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    if args.chunk < 1:
        raise SystemExit("ABBRUCH: --chunk muss >= 1 sein")
    if os.environ.get("MOSAIC_ENTITY_NATIVE", "").strip() == "1":
        raise SystemExit("ABBRUCH: MOSAIC_ENTITY_NATIVE=1 gesetzt; die Arena dieses Arms laeuft ueber tract, "
                         "die Paritaet muss denselben Pfad pruefen")
    t_wall = time.time()
    t_cpu = time.process_time()
    onnx_version = f"{args.version}_moments" if args.moments else args.version
    onnx_version = f"{onnx_version}_leaf{args.leaf}" if args.leaf else onnx_version
    onnx = f"models/alphazero_{onnx_version}.onnx"
    if not (ROOT / onnx).exists():
        raise SystemExit(f"ABBRUCH: fehlt {onnx} (tools/export_towers_onnx.py)")
    sources_path = ROOT / (onnx + ".sources.json")
    out_names = (json.loads(sources_path.read_text(encoding="utf-8")).get("ausgaenge")
                 if sources_path.exists() else None)
    # par.5d: Momente vergleichen, wenn der Export sie traegt (Ausgangsnamen der .sources.json).
    has_moments = out_names is not None and all(n in out_names for n in MOMENT_FIELDS)
    if args.moments and not has_moments:
        raise SystemExit(f"ABBRUCH: --moments, aber {onnx} traegt laut .sources.json nicht "
                         f"{MOMENT_FIELDS} ({out_names})")

    model, _hp, _pth = load_towers_model(args.version)
    _apply_margin_leaf_mode(model, args.version, args.leaf)
    model.export_margin_moments = has_moments  # PyTorch liefert die Momente wie der Export
    model.eval()

    print(f"Zustaende sammeln ({args.n_states}) ...", flush=True)
    states = collect_states(args.n_states, args.per_file, args.corpus_glob)
    feats, phases = features_for(states)
    n_planes_values = feats.shape[1] - len(mr.state_features_from_json(json.dumps(states[0])))
    feats = widen_features(feats, states, n_planes_values, model.input_size)
    print(f"  {feats.shape[0]} Zustaende, Phasen {phases}, Merkmalsbreite {feats.shape[1]}", flush=True)

    c = model.conv.in_channels
    planes = torch.from_numpy(feats[:, : c * 36].reshape(-1, c, 6, 6).copy())
    flats = torch.from_numpy(feats[:, n_planes_values: n_planes_values + model.input_size].copy())
    with torch.no_grad():
        heads = {k: v.numpy().astype(np.float64) for k, v in named_outputs(model, model(planes, flats)).items()}

    rows = tract_rows(onnx, feats)
    torch_value = heads["value"].reshape(-1)
    checks = {
        "tract_gleich_torch_policy": max_abs(rows["policy"], heads["policy"]),
        "tract_gleich_torch_value": max_abs(rows["value"][:, 0], torch_value),
        "tract_gleich_torch_points": max_abs(rows["points"].reshape(-1), heads["points"].reshape(-1)),
    }
    if "value_p" in heads and rows["value"].shape[1] > 1:
        checks["tract_gleich_torch_value_p"] = max_abs(rows["value"][:, 1], heads["value_p"].reshape(-1))
    # par.5d: Momente auf den Plaetzen 2/3 der tract-Wertzeile, relativ (siehe `max_rel`).
    moments_info = None
    if has_moments:
        if rows["value"].shape[1] != 4:
            checks["tract_wertzeile_mit_momenten_breite_4"] = float("inf")
        else:
            for j, f in enumerate(MOMENT_FIELDS, start=2):
                checks[f"tract_gleich_torch_{f}_rel"] = max_rel(heads[f].reshape(-1), rows["value"][:, j])
            m1 = heads["value_m1"].reshape(-1)
            m2 = heads["value_m2"].reshape(-1)
            moments_info = {
                "value_m1_torch": {"min": float(m1.min()), "max": float(m1.max()), "mittel": float(m1.mean())},
                "value_m2_torch": {"min": float(m2.min()), "max": float(m2.max()), "mittel": float(m2.mean())},
                "varianz_negativ_zeilen": int(np.sum(m2 - m1 * m1 < -1e-6 * np.maximum(1.0, m2))),
                "einheit": "value_m1 Punkte, value_m2 Punkte^2; x = Endmargin aus Sicht des Ziehenden",
            }
    elif rows["value"].shape[1] > 2:
        checks["tract_wertzeile_ohne_momenten_namen_breiter_als_2"] = float("inf")
    _contrast_name, _contrast_values = contrast_value(model, planes, flats)
    contrast = {_contrast_name: max_abs(rows["value"][:, 0], _contrast_values)}
    # g2-b45: mit Wert-Block zusaetzlich die Gegenprobe "ohne Block" (tract muss den Block rechnen).
    has_value_block = bool(getattr(model, "has_value_block", False))
    if has_value_block:
        contrast["wert_gegen_basis_ohne_wert_block"] = max_abs(rows["value"][:, 0],
                                                               value_without_value_block(model, planes, flats))
    # Punkt 3: nativ gegen PyTorch (erzwungen nativ, unabhaengig von MOSAIC_ENTITY_NATIVE).
    print(f"Native Auswertung {onnx} ...", flush=True)
    try:
        nrows, native_desc = native_rows(onnx, feats, args.chunk)
        n_checks, n_errors, n_block = native_checks(nrows, heads, flats)
        native = {"geladen": True, "beschreibung": native_desc, "fehler": n_errors,
                  "pruefungen": n_checks, "a1_bloecke": n_block or None}
    except Exception as e:  # noqa: BLE001 -- Ablehnung/Ladefehler: Meldung ins Artefakt, Punkt 3 gerissen
        native = {"geladen": False, "beschreibung": None, "fehler": [str(e)[:400]],
                  "pruefungen": {}, "a1_bloecke": None}
    # g2-b51 (par.5e): parametrischer Wertkopf. Die native Beschreibung muss die Kopfform nennen
    # (`kopf=<mode>`, engine/src/entity_infer.rs `describe`); beim freien Kopf darf sie keine
    # nennen. Die Logits selbst prueft value/value_p/value_eu oben (nativ und tract gegen torch).
    head_param = getattr(model, "value_head_param", None)
    desc = native["beschreibung"] or ""
    head_form_ok = (f"kopf={head_param}" in desc) if head_param else ("kopf=" not in desc)
    # par.10: parametrische Rundenbloecke (`round_block_forms`, gesetzt beim Laden aus dem
    # state_dict); die native Beschreibung nennt sie als `bloecke=<mode>`.
    block_param = getattr(model, "round_block_param", None)
    # Ganze Woerter vergleichen: "rundenbloecke=true" steht in jeder A1-Beschreibung und enthaelt
    # "bloecke=" als Teilstring; "bloecke=logistic" waere Teilstring von "bloecke=logistic2".
    desc_tokens = desc.replace("(", " ").replace(")", " ").split()
    block_form_ok = ((f"bloecke={block_param}" in desc_tokens) if block_param
                     else not any(t.startswith("bloecke=") for t in desc_tokens))
    # g2-b45: die native Beschreibung nennt den Wert-Block (`wert_block=...`, entity_infer.rs
    # `describe`) genau bei Netzen mit Block.
    value_block_ok = any(t.startswith("wert_block=") for t in desc_tokens) == has_value_block
    native_ok = (native["geladen"] and not native["fehler"] and head_form_ok and block_form_ok
                 and value_block_ok
                 and (native["beschreibung"] or "").startswith("Tuerme[")
                 and "opp=false" in (native["beschreibung"] or "")
                 and all(v <= TOLERANCE for v in native["pruefungen"].values())
                 and (native["a1_bloecke"] or {}).get("block_falsch", 0) == 0)
    names_ok = out_names is not None and "opp_points" not in out_names and all(
        n in out_names for n in ("policy", "value", "points"))

    passed = (all(v <= TOLERANCE for v in checks.values())
              and all(v > TOLERANCE for v in contrast.values())
              and native_ok and names_ok)
    for k, v in checks.items():
        print(f"  {k}: {v:.3e} {'ok' if v <= TOLERANCE else 'GERISSEN'}", flush=True)
    for k, v in contrast.items():
        print(f"  Gegenprobe {k}: {v:.3e} {'ok' if v > TOLERANCE else 'GERISSEN (Wert aus dem Policy-Turm?)'}",
              flush=True)
    for k, v in native["pruefungen"].items():
        print(f"  {k}: {v:.3e} {'ok' if v <= TOLERANCE else 'GERISSEN'}", flush=True)
    if native["a1_bloecke"]:
        print(f"  A1-Bloecke nativ: {json.dumps(native['a1_bloecke'])}", flush=True)
    print(f"  Kopfform: {head_param or 'frei'}, nativ erkannt: {head_form_ok}", flush=True)
    print(f"  Blockform: {block_param or 'frei'}, nativ erkannt: {block_form_ok}", flush=True)
    print(f"  Wert-Block (g2-b45): {has_value_block}, nativ erkannt: {value_block_ok}", flush=True)
    print(f"  native Inferenz: {'ok' if native_ok else 'GERISSEN'} ({native['beschreibung']})", flush=True)
    for e in native["fehler"]:
        print(f"  FEHLER nativ: {e}", flush=True)
    print(f"  Ausgangsnamen ohne opp_points: {names_ok} ({out_names})", flush=True)

    wall = time.time() - t_wall
    out = {
        "auftrag": "PREREG_entity_shared_base_towers.md par.5, g2-b35: Paritaet PyTorch gegen tract und nativ",
        "stand": args.version,
        "onnx": onnx,
        "ausgaenge": out_names,
        "wert_fusion_breite": int(model.value_width),
        # g2-b51: Kopfform aus dem Checkpoint (None = freie Logits) und ob nativ erkannt.
        "value_head_param": head_param,
        "kopfform_nativ_erkannt": bool(head_form_ok),
        # par.10: Form der Rundenbloecke aus dem Checkpoint (None = freie Logits oder keine Bloecke).
        "round_block_param": block_param,
        "blockform_nativ_erkannt": bool(block_form_ok),
        # g2-b45: eigener Rumpf-Block des Wert-Turms und ob nativ erkannt.
        "value_block": has_value_block,
        "wert_block_nativ_erkannt": bool(value_block_ok),
        "inferenzpfad": "Punkte 1/2 tract (mosaic_rust.onnx_eval, MOSAIC_ENTITY_NATIVE nicht 1); Punkt 3 nativ "
                        "(mosaic_rust.entity_native_eval_json, erzwungen, Batch 1 je Zeile)",
        "zustaende": {"n": int(feats.shape[0]), "phasen": phases,
                      "grundmenge": f"Records des Korpus {args.corpus_glob}, hoechstens {args.per_file} je Datei"},
        "toleranz_abs": TOLERANCE,
        "einheit": "max. absolute Abweichung je Ausgabewert ueber alle Zustaende "
                   "(value: 2V-1, value_p: V in [0,1], policy: Logit, points: tanh-Skala)",
        "pruefungen": checks,
        "momente": moments_info,
        "gegenproben": contrast,
        "native": native,
        "native_ok": bool(native_ok),
        "ausgangsnamen_ok": bool(names_ok),
        "bestanden": bool(passed),
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - t_cpu, 1),
                     "threads": torch.get_num_threads(), "s_je_partie": None,
                     "hinweis": "keine Partien; ein ONNX je Zustand in tract, dazu PyTorch, dazu nativ in "
                                f"Stuecken zu {args.chunk} Zeilen mit Neuladen je Stueck"},
    }
    path = args.out or f"evaluations/artifacts/towers_parity_{onnx_version}.json"
    Path(ROOT / path).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Paritaet {'BESTANDEN' if passed else 'GERISSEN'}, Artefakt {path}", flush=True)
    if not passed:
        sys.exit(1)


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
