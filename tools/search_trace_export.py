"""Such-Trace je Zug einer geloggten Partie exportieren, fuer docs/entity_search_walkthrough.html.

Ablauf: `analyze_game_log.py --no-oracle --dump-states <jsonl>` schreibt den Zustand an
jedem Entscheidungspunkt; dieses Skript ruft darauf `mosaic_rust.net_search_state_json_trace`
(collect_trace=true) und schreibt die Gumbel-Traces als eine JSON-Liste, die die
Seite direkt laedt.

WICHTIG (Regel 0): das ist eine NEUSUCHE am rekonstruierten Zustand, nicht der
Original-Trace der Partie. Netz, Sims und Seed koennen von der Partie abweichen;
das Log traegt keinen Trace. Je Zug steht deshalb der im Log GESPIELTE Zug daneben
(`played`), damit sichtbar ist, wo die Neusuche abweicht. Runde 5 (exakter Loeser,
kein Netzbaum) und Zustaende ohne Wahl (< 2 Aktionen) werden uebersprungen.
Die Traces kommen aus dem reinen Lesepfad (`collect_trace`), er aendert keine Spiellogik.

Beispiel:
    python tools/analyze_game_log.py --log <log> --no-oracle --dump-states states.jsonl --out a.md
    python -u tools/search_trace_export.py --states states.jsonl --model models/<netz>.onnx --out trace.json
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np
import mosaic_rust

# Zusatzausgaenge im ONNX-Graphen des Entity-Netzes (Namen aus dem Graphen gelesen, nicht geraten).
EXTRA_NODES = ["/conv/embed/Add"] + [f"/conv/blocks.{b}/{k}" for b in range(8) for k in ("attn/Softmax", "Add_1")]


# Tensoren des Turm-Netzes (Namen aus dem ONNX-Graphen von g3-b18 gelesen, 2026-12-18).
GRAPH_TENSORS = {
    "tok": "/conv/norm/Add_1_output_0", "cat": "/Concat_output_0",
    "fb": "/flat_branch/flat_branch.2/Relu_output_0",
    "f1": "/fusion/fusion.2/Relu_output_0", "f2": "/fusion/fusion.4/Relu_output_0",
    "ph": "/policy_head/policy_head.1/Relu_output_0", "vh": "/value_head/value_head.1/Relu_output_0",
    "vp": "/value_head/value_head.2/Gemm_output_0",
}
GRAPH_WEIGHTS = ["fusion.0.weight", "fusion.0.bias", "fusion.1.weight", "fusion.1.bias", "fusion.1.running_mean",
                 "fusion.1.running_var", "fusion.3.weight", "fusion.3.bias", "policy_head.0.weight",
                 "policy_head.0.bias", "policy_head.2.weight", "value_head.0.weight", "value_head.0.bias",
                 "value_head.2.weight"]


class Probe:
    """Aktivierungen des Netzes am Wurzelzustand eines Zuges (onnxruntime, ein Zustand je Aufruf).

    Geprueft 2026-12-18 an 3 Zustaenden gegen `mosaic_rust.entity_native_eval_json`: Value-Abweichung
    <= 2e-6, Policy <= 2e-5. Der Flachvektor ist das PREFIX von `state_features_from_json` in
    Modellbreite (so liest auch die Engine, siehe features.rs net::split_planes_flat_batch_src).
    Token i = Zelle (i // 6, i % 6) des 6x6-Brettes (an Zelle (2,4) -> Token 16 geprueft).
    """

    def __init__(self, model: str):
        import onnx
        import onnxruntime as ort
        m = onnx.load(model)
        if any(p.key == "mosaic.shared_items" for p in m.metadata_props):
            raise SystemExit(f"{model}: Netz mit gemeinsamen Gewichten, die Beitraege je Zug sind hier nicht umgesetzt")
        self.names = {}
        for n in m.graph.node:
            if n.name in EXTRA_NODES:
                self.names[n.name] = n.output[0]
                m.graph.output.append(onnx.ValueInfoProto(name=n.output[0]))
        self.n_blocks = sum(1 for k in self.names if k.endswith("attn/Softmax"))
        from onnx import numpy_helper
        outs = {n.output[0] for n in m.graph.node}
        init = {i.name: numpy_helper.to_array(i) for i in m.graph.initializer}
        self.gw = None
        if all(t in outs for t in GRAPH_TENSORS.values()) and all(w in init for w in GRAPH_WEIGHTS):
            self.gw = {w: init[w].astype(np.float64) for w in GRAPH_WEIGHTS}
            bn = next(n for n in m.graph.node if n.name == "/fusion/fusion.1/BatchNormalization")
            self.gw["eps"] = next((a.f for a in bn.attribute if a.name == "epsilon"), 1e-5)
            for t in GRAPH_TENSORS.values():
                m.graph.output.append(onnx.ValueInfoProto(name=t))
        # Conv-Netze (z.B. Tessa): keine Tokens. Ersatz: die Relu-Ausgaenge der Trunk-Convs
        # (`/conv/conv.N/Relu`, Form [1,C,6,6]); je Zelle die L2-Norm ueber die Kanaele.
        self.conv_names = []
        if not self.names:
            for n in m.graph.node:
                if n.op_type == "Relu" and n.name.startswith("/conv/conv."):
                    self.conv_names.append(n.output[0])
                    m.graph.output.append(onnx.ValueInfoProto(name=n.output[0]))
        self.sess = ort.InferenceSession(m.SerializeToString(), providers=["CPUExecutionProvider"])
        shp = {i.name: i.shape for i in self.sess.get_inputs()}
        self.c, self.flat_n = shp["planes"][1], shp["state"][1]
        self.out_names = [o.name for o in self.sess.get_outputs()]
        self.graph_ok = False

    def flat_for(self, sj, fl):
        """Flachvektor in Modellbreite. Wie `features::append_flat_blocks`: Basis (888), dann
        Chip-Gedaechtnis (30), dann Buchung (2). Nur diese Breiten sind gebaut (888, 890, 918, 920);
        jede andere (Angebot-Bedarf, Stufe) bricht laut ab statt zu raten."""
        n = self.flat_n
        v = list(fl)[:888]
        booking = n in (890, 920)
        chip = (n - (2 if booking else 0)) == 918
        if n != 888 and not (booking or chip):
            raise SystemExit(f"ABBRUCH: Flach-Breite {n} nicht unterstuetzt (888/890/918/920)")
        if chip:
            v += list(mosaic_rust.chip_memory_values_from_json(sj))
        if booking:
            v += list(mosaic_rust.margin_booked_values_from_json(sj))
        assert len(v) == n, (len(v), n)
        return np.asarray(v, np.float32).reshape(1, -1)

    def _run(self, planes, flat):
        r = self.sess.run(None, {"planes": planes, "state": flat})
        return dict(zip(self.out_names, r))

    @staticmethod
    def _r(a, nd=3):
        return np.round(np.asarray(a, dtype=np.float64), nd).tolist()

    def activations(self, state: dict) -> dict:
        sj = json.dumps(state)
        pl, _ = mosaic_rust.state_planes_from_json(sj)
        fl = mosaic_rust.state_features_from_json(sj)
        planes = np.asarray(pl, np.float32).reshape(1, 79, 6, 6)[:, : self.c]
        flat = self.flat_for(sj, fl)
        base = self._run(planes, flat)
        o = self.names
        res = {"net_value": float(base["value"][0, 0]),
               "input_ego": self._r(planes[0, 0:16].sum(0).reshape(36), 2),
               "input_opp": self._r(planes[0, 16:32].sum(0).reshape(36), 2),
               "blocks": []}
        if "/conv/embed/Add" in o:
            res["embed_norm"] = self._r(np.linalg.norm(base[o["/conv/embed/Add"]][0], axis=1))
        res["conv"] = [self._r(np.linalg.norm(base[n][0], axis=0).reshape(36)) for n in self.conv_names]
        for b in range(self.n_blocks):
            att = base[o[f"/conv/blocks.{b}/attn/Softmax"]][0]  # [heads, query, key]
            res["blocks"].append({
                "norm": self._r(np.linalg.norm(base[o[f"/conv/blocks.{b}/Add_1"]][0], axis=1)),
                "attn_in": self._r(att.mean(axis=(0, 1))),  # Aufmerksamkeit, die Token k erhaelt
                "attn": self._r(att, 3)})
        # Okklusion: alle Kanaele einer Zelle auf 0; Aenderung von Value und Policy (Gesamtvariation
        # ueber die Softmax aller Policy-Logits, UNmaskiert) gegenueber dem Original.
        def sm(z):
            e = np.exp(z - z.max()); return e / e.sum()
        p0 = sm(base["policy"][0].astype(np.float64))
        dv, dp = [], []
        for i in range(36):
            q = planes.copy(); q[0, :, i // 6, i % 6] = 0.0
            r = self._run(q, flat)
            dv.append(float(r["value"][0, 0] - base["value"][0, 0]))
            dp.append(0.5 * float(np.abs(sm(r["policy"][0].astype(np.float64)) - p0).sum()))
        res["occl_value"], res["occl_policy"] = self._r(dv, 4), self._r(dp, 4)
        if self.gw is not None:
            res["graph"] = self.graph_data(base, planes)
        return res

    def graph_data(self, base, planes, k1=16, k2=16, kp=12, kv=8, top_in=3):
        """Signalweg durch die Turm-Schichten mit echten Beitraegen (Gewicht x Aktivierung).

        Beitrag eines Eingangs zu einer Einheit = W[u, k] * x[k] (Schicht fusion.0 zusaetzlich mit
        dem BatchNorm-Faktor gamma/sqrt(var+eps) der Einheit, damit das Vorzeichen zum Ausgang
        vor der Relu passt). Je Zieleinheit werden nur die `top_in` staerksten Quellen gespeichert.
        Einheiten je Schicht: die mit der groessten Aktivierung (Auswahl, nicht alle)."""
        g, w = GRAPH_TENSORS, self.gw
        a = {k: base[v][0].astype(np.float64) for k, v in g.items()}
        tok, cat = a["tok"], a["cat"]
        assert np.allclose(cat[:1728].reshape(36, 48), tok, atol=1e-5), "Token-Reihenfolge im Concat"
        sc = w["fusion.1.weight"] / np.sqrt(w["fusion.1.running_var"] + w["eps"])
        pre1 = sc * (w["fusion.0.weight"] @ cat + w["fusion.0.bias"] - w["fusion.1.running_mean"]) + w["fusion.1.bias"]
        assert np.allclose(np.maximum(pre1, 0), a["f1"], atol=1e-4), "fusion.0 Zerlegung"
        assert np.allclose(np.maximum(w["fusion.3.weight"] @ a["f1"] + w["fusion.3.bias"], 0), a["f2"], atol=1e-4)
        assert np.allclose(np.maximum(w["policy_head.0.weight"] @ a["f2"] + w["policy_head.0.bias"], 0), a["ph"], atol=1e-4)
        assert np.allclose(np.maximum(w["value_head.0.weight"] @ a["f2"] + w["value_head.0.bias"], 0), a["vh"], atol=1e-4)
        top = lambda x, k: np.argsort(-x)[:k]
        u1, u2, up, uv = top(a["f1"], k1), top(a["f2"], k2), top(a["ph"], kp), top(a["vh"], kv)

        def best(c, n):  # c: [Quellen, Ziele] -> je Ziel die n staerksten Quellen
            out = []
            for j in range(c.shape[1]):
                for i in np.argsort(-np.abs(c[:, j]))[:n]:
                    out.append([int(i), j, round(float(c[i, j]), 4)])
            return out
        W0 = w["fusion.0.weight"][u1] * sc[u1][:, None]                      # [k1, 2240]
        ctok = (W0[:, :1728] * cat[:1728]).reshape(k1, 36, 48).sum(2).T         # [36, k1]
        cfl = (W0[:, 1728:] * cat[1728:]).sum(1)                                # [k1]
        c12 = (w["fusion.3.weight"][np.ix_(u2, u1)] * a["f1"][u1][None, :]).T  # [k1, k2]
        c2p = (w["policy_head.0.weight"][np.ix_(up, u2)] * a["f2"][u2][None, :]).T  # [k2, kp]
        c2v = (w["value_head.0.weight"][np.ix_(uv, u2)] * a["f2"][u2][None, :]).T   # [k2, kv]
        logits = base["policy"][0].astype(np.float64)
        lid = int(np.argmax(logits))
        e = np.exp(logits - logits.max())
        cpl = w["policy_head.2.weight"][lid, up] * a["ph"][up]                 # [kp]
        cvp = (w["value_head.2.weight"][:, uv] * a["vh"][uv][None, :]).T       # [kv, 2]
        r = self._r
        return {
            "input_norm": r(np.linalg.norm(planes[0], axis=0).reshape(36)),
            "final_norm": r(np.linalg.norm(tok, axis=1)),
            "flat_branch_mean": r(a["fb"].mean()),
            "f1": {"ids": u1.tolist(), "act": r(a["f1"][u1])},
            "f2": {"ids": u2.tolist(), "act": r(a["f2"][u2])},
            "ph": {"ids": up.tolist(), "act": r(a["ph"][up])},
            "vh": {"ids": uv.tolist(), "act": r(a["vh"][uv])},
            "e_tok_f1": best(ctok, top_in), "e_flat_f1": r(cfl, 4),
            "e_f1_f2": best(c12, top_in), "e_f2_ph": best(c2p, top_in), "e_f2_vh": best(c2v, top_in),
            "e_ph_logit": r(cpl, 4), "e_vh_vp": [[int(i), int(j), round(float(cvp[i, j]), 4)] for i in range(kv) for j in range(2)],
            "logit": {"id": lid, "value": round(float(logits[lid]), 3), "prob": round(float(e[lid] / e.sum()), 4)},
            "value_params": r(a["vp"], 4),
            "note": "Beitraege vor der Relu; Auswahl = Einheiten mit groesster Aktivierung",
        }


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--states", required=True, help="JSONL aus analyze_game_log.py --dump-states")
    ap.add_argument("--model", required=True, help="ONNX-Netz fuer die Neusuche")
    ap.add_argument("--sims", type=int, default=100)
    ap.add_argument("--c-puct", type=float, default=1.5)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--spec", default=None, help="optional: Spec der gemessenen Seite (spec.json)")
    ap.add_argument("--out", required=True)
    ap.add_argument("--limit", type=int, default=None, help="nur die ersten N Zustaende")
    ap.add_argument("--no-activations", action="store_true", help="ohne Heatmap-Daten (kleinere Datei)")
    args = ap.parse_args()

    rows = [json.loads(line) for line in Path(args.states).read_text(encoding="utf-8").splitlines() if line.strip()]
    if args.limit:
        rows = rows[: args.limit]
    probe = None if args.no_activations else Probe(args.model)
    steps, skipped = [], {"runde5": 0, "keine_wahl": 0, "fehler": 0}
    t0 = time.time()
    for n, row in enumerate(rows, 1):
        if row["round"] >= 5:
            skipped["runde5"] += 1
            continue
        kwargs = dict(sims=args.sims, c_puct=args.c_puct, seed=args.seed * 100003 + row["turn"])
        if args.spec:
            kwargs["spec"] = args.spec
        try:
            res = json.loads(mosaic_rust.net_search_state_json_trace(
                json.dumps(row["state"]), args.model, **kwargs))
        except Exception as e:  # defensiv: ein kaputter Zustand soll den Export nicht kippen
            skipped["fehler"] += 1
            print(f"  Zug {row['turn']}: Fehler {e}", flush=True)
            continue
        trace = res.get("gumbel_trace")
        if not trace or not trace.get("top_m_selection"):
            skipped["keine_wahl"] += 1
            continue
        for ph in trace.get("phases", []):  # Nachfolgezustaende sind gross und fuer die Seite unnoetig
            for c in ph.get("candidates", []):
                c.pop("successor_state_json", None)
        steps.append({
            "label": f"Zug {row['turn']}",
            "round": row["round"],
            "player": f"Spieler {row['player']}",
            "sims": res.get("simulations", args.sims),
            "kind": row.get("kind"),
            "played": row.get("played"),
            "root_value": res.get("root_value"),
            **trace,
        })
        if probe is not None:
            steps[-1]["activations"] = probe.activations(row["state"])
        print(f"  {n}/{len(rows)} Zustaende, {len(steps)} Traces, {time.time() - t0:.0f}s", flush=True)

    out = {"meta": {"source": "Neusuche am rekonstruierten Zustand, kein Original-Trace",
                    "model": Path(args.model).name, "sims": args.sims, "seed": args.seed,
                    "skipped": skipped, "wanduhr_s": round(time.time() - t0, 1)},
           "steps": steps}
    Path(args.out).write_text(json.dumps(out, ensure_ascii=False), encoding="utf-8")
    print(f"geschrieben: {args.out} ({len(steps)} Zuege, uebersprungen {skipped})", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
