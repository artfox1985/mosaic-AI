"""Akteur und Kritiker aus zwei fertigen Entity-Netzen als EIN ONNX (g2-b30,
PREREG_entity_g2_window.md par.5b, Absatz "g2-b30: Akteur und Kritiker aus zwei fertigen Netzen").

Ein Graph mit den ueblichen Eingaengen `planes` und `state` und den Ausgaengen des
KRITIKERS in dessen Reihenfolge (`output_names()`); nur der Ausgang `policy` kommt aus
dem AKTEUR. Alle Wert-Ausgaenge (`value`, `value_p`, `value_eu`, Margin-Logits,
A1-Bloecke), dazu `points` und `opp_points`, kommen aus dem Kritiker. Kein Training,
keine Gewichtsaenderung: beide Netze laufen je Blatt vollstaendig (doppelte Inferenz).

Der Exportweg ist der von `export_onnx.py` (`load_state_checked`, `_apply_margin_leaf_mode`,
`_export_2d_graph`); `export_onnx.py` selbst bleibt unveraendert, weil `train.py` es am Ende
jedes Trainings frisch importiert und hier ein laufender Sweep mitliest.

Inferenzpfad: die Engine liest ein solches ONNX nur ueber tract. Die native Entity-Inferenz
erkennt ein Entity-Netz am Initializer `conv.pos` (`entity_infer.rs` `onnx_is_entity`); hier
heissen die Gewichte `actor.*` und `critic.*`, ein Lauf mit `MOSAIC_ENTITY_NATIVE=1` fiele fuer
dieses Netz STILL auf tract zurueck (`net.rs` `build_entity_native` gibt dann `None`), waehrend
die Einzelnetze nativ liefen. Arenen mit diesem Netz laufen deshalb auf BEIDEN Seiten ohne den
Schalter (Kette `tools/chains/entity_g2_b30.ps1`, geloescht 2026-12-11, Git-Historie).

Aufruf (Rechenlast: CPU, rund eine Minute, ungemessen):
    python -X utf8 tools/export_actor_critic_onnx.py --actor g2-b25s1 --critic g2-b28s1 \\
        --version g2-b30s1 --margin-leaf-mode eu
Ergebnis: models/alphazero_<version>_leaf<mode>.onnx, .onnx.ref.txt und .onnx.sources.json
(Herkunft: beide Checkpoints mit SHA256).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

import torch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))

from export_onnx import (PartialLoadError, _apply_margin_leaf_mode, _apply_margin_moments,  # noqa: E402
                         _export_2d_graph, load_state_checked)
from neural_net import (MosaicEntityNet, checkpoint_model_kwargs, drop_retired_head_keys,  # noqa: E402
                        entity_hparams_from_state, input_rescale_from_checkpoint,
                        is_entity_state_dict, named_outputs, policy_width_from_state)
from shared_items import is_shared_items_state  # noqa: E402
from config import MODELS_DIR  # noqa: E402


class ActorCriticNet(torch.nn.Module):
    """Zwei vollstaendige Entity-Netze nebeneinander: `policy` vom Akteur, alles andere vom
    Kritiker. Ausgangsnamen und Reihenfolge des Kritikers (die Engine liest per Name,
    `net.rs` `output_core_indices`)."""

    def __init__(self, actor: MosaicEntityNet, critic: MosaicEntityNet):
        super().__init__()
        problems = compatibility_problems(actor, critic)
        if problems:
            raise ValueError("Akteur und Kritiker passen nicht zusammen: " + "; ".join(problems))
        self.actor = actor
        self.critic = critic
        self.input_size = critic.input_size

    def output_names(self) -> list[str]:
        return self.critic.output_names()

    def forward(self, x_planes, x_flat=None):
        actor_heads = named_outputs(self.actor, self.actor(x_planes, x_flat))
        critic_out = self.critic(x_planes, x_flat)
        names = self.critic.output_names()
        return tuple(actor_heads["policy"] if n == "policy" else o for n, o in zip(names, critic_out))


def compatibility_problems(actor, critic) -> list[str]:
    """Gleiche Eingaenge, gleiche Policy-Breite, keine Eingangsskalierung (g2-b13), beide
    Entity-Netze. Leere Liste = passt."""
    problems = []
    for role, net in (("Akteur", actor), ("Kritiker", critic)):
        if not isinstance(net, MosaicEntityNet):
            problems.append(f"{role} ist kein MosaicEntityNet")
        if getattr(net, "input_rescale_v1", False):
            problems.append(f"{role} traegt input_rescale v1 (nicht vorgesehen)")
    if actor.input_size != critic.input_size:
        problems.append(f"Flachbreite {actor.input_size} gegen {critic.input_size}")
    if actor.conv.in_channels != critic.conv.in_channels:
        problems.append(f"Planes-Kanaele {actor.conv.in_channels} gegen {critic.conv.in_channels}")
    pa = actor.policy_head[-1].out_features
    pc = critic.policy_head[-1].out_features
    if pa != pc:
        problems.append(f"Policy-Breite {pa} gegen {pc}")
    return problems


def load_entity_model(version: str, allow_partial_load: bool = False):
    """Baut ein MosaicEntityNet aus models/alphazero_<version>.pth wie der Entity-Zweig von
    `export_onnx._export_2d` (gleiche Konstruktor-Argumente, gleiche strenge Ladepruefung)."""
    pth = MODELS_DIR / f"alphazero_{version}.pth"
    if not pth.exists():
        raise SystemExit(f"ABBRUCH: Modell nicht gefunden: {pth}")
    ckpt = torch.load(str(pth), map_location="cpu", weights_only=False)
    try:
        input_rescale_from_checkpoint(ckpt)
    except ValueError as e:
        raise PartialLoadError(f"{version}: {e}") from e
    state = drop_retired_head_keys(ckpt["model_state"], version)
    if not is_entity_state_dict(state):
        raise SystemExit(f"ABBRUCH: {pth.name} ist kein Entity-Netz")
    if is_shared_items_state(state):
        raise SystemExit(f"ABBRUCH: {pth.name} traegt gemeinsame Gewichte (shared_items); hier nicht vorgesehen")
    in_size = state["flat_branch.0.weight"].shape[1]
    hs = state["flat_branch.0.weight"].shape[0]
    ph = state["policy_head.0.bias"].shape[0] if "policy_head.2.weight" in state else 0
    hp = entity_hparams_from_state(state)
    model = MosaicEntityNet(input_size=in_size, num_actions=policy_width_from_state(state), hidden_size=hs,
                            policy_hidden=ph, **checkpoint_model_kwargs(state), **hp)
    load_state_checked(model, state, allow_partial_load, f"{version} (entity)")
    model.eval()
    return model, hp, pth


def build_actor_critic(actor_version: str, critic_version: str, margin_leaf_mode: str | None,
                       margin_moments: bool = False):
    """Akteur und Kritiker laden, Blattwert des Kritikers umstellen (wie `--margin-leaf-mode`
    beim Einzelexport), zusammenstecken. Gibt (Netz, Hyperparameter des Kritikers, Pfade).
    `margin_moments` (par.5d): Ausgaenge value_m1/value_m2 des Kritikers; Default aus."""
    actor, _hp_a, actor_pth = load_entity_model(actor_version)
    critic, hp_c, critic_pth = load_entity_model(critic_version)
    # Nur der Kritiker liefert Werte; der Puffer des Akteurs bleibt, er wird nicht gelesen.
    _apply_margin_moments(critic, critic_version, margin_moments)
    _apply_margin_leaf_mode(critic, critic_version, margin_leaf_mode)
    net = ActorCriticNet(actor, critic)
    net.eval()
    return net, hp_c, actor_pth, critic_pth


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def export(actor_version: str, critic_version: str, version: str, margin_leaf_mode: str | None,
           opset: int = 13, margin_moments: bool = False) -> Path:
    net, hp, actor_pth, critic_pth = build_actor_critic(actor_version, critic_version, margin_leaf_mode,
                                                        margin_moments)
    out_version = f"{version}_moments" if margin_moments else version
    out_version = f"{out_version}_leaf{margin_leaf_mode}" if margin_leaf_mode else out_version
    out = _export_2d_graph(out_version, net, hp["planes_channels"], hp["d_model"], hp["entity_layers"],
                           net.input_size, net.critic.flat_branch[0].out_features, opset)
    sources = {
        "bauform": "ActorCriticNet: policy vom Akteur, alle anderen Ausgaenge vom Kritiker",
        "akteur": {"version": actor_version, "checkpoint": actor_pth.relative_to(ROOT).as_posix(),
                   "sha256": sha256(actor_pth)},
        "kritiker": {"version": critic_version, "checkpoint": critic_pth.relative_to(ROOT).as_posix(),
                     "sha256": sha256(critic_pth), "margin_leaf_mode": margin_leaf_mode},
        "ausgaenge": net.output_names(),
        "inferenzpfad": "nur tract (kein Initializer conv.pos, native Inferenz nicht anwendbar)",
        "onnx_sha256": sha256(out),
    }
    side = out.with_name(out.name + ".sources.json")
    side.write_text(json.dumps(sources, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Herkunft: {side}", flush=True)
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description="Akteur (policy) und Kritiker (Wert) aus zwei .pth als ein ONNX")
    ap.add_argument("--actor", required=True, help="Version des Akteurs, z.B. g2-b25s1")
    ap.add_argument("--critic", required=True, help="Version des Kritikers, z.B. g2-b28s1")
    ap.add_argument("--version", required=True, help="Name des Ergebnisses, z.B. g2-b30s1")
    ap.add_argument("--margin-leaf-mode", choices=["p", "eu"], default=None,
                    help="Blattwert des Kritikers wie export_onnx.py --margin-leaf-mode")
    ap.add_argument("--opset", type=int, default=13)
    ap.add_argument("--margin-moments", action="store_true",
                    help="wie export_onnx.py --margin-moments (Kritiker, par.5d); Default aus")
    args = ap.parse_args()
    try:
        export(args.actor, args.critic, args.version, args.margin_leaf_mode, args.opset,
               margin_moments=args.margin_moments)
    except PartialLoadError as e:
        raise SystemExit(f"ABBRUCH: {e}")


if __name__ == "__main__":
    main()
