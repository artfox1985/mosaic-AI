"""Export eines Tuerme-Netzes (g2-b35, evaluations/PREREG_entity_shared_base_towers.md par.3/par.5)
nach ONNX fuer die tract-Inferenz der Engine.

Ein Graph mit den ueblichen Eingaengen `planes` und `state` und den Ausgaengen von
`MosaicEntityTowersNet.output_names()`: policy, value, points, [points_dist],
[value_wdl_logits], beim Margin-Kopf margin_logits/value_p/value_eu, bei A1 die Rundenausgaenge,
mit `--margin-moments` (par.5d) zuletzt value_m1/value_m2;
KEIN `opp_points`, kein `moon`. Die Engine liest alle Ausgaenge per Name
(`engine/src/net.rs` `output_core_indices`: policy, value, points Pflicht; `opp_points` optional,
`detect_opp_head` gibt dann None).

Inferenzpfad NUR tract. Das Netz steckt beim Export in einer Huelle (`TowersExportWrapper`,
Attribut `towers`), damit alle Initializer `towers.*` heissen und keiner `conv.pos`: die native
Entity-Inferenz erkennt ein Netz an genau diesem Initializer (`engine/src/entity_infer.rs`
`onnx_is_entity`) und kennt die Tuerme-Bauform nicht (sie laese den Wert ueber `fusion`, den
Policy-Turm, und den points-Kopf mit der falschen Eingangsbreite). Ohne `conv.pos` gibt
`net.rs` `build_entity_native` None zurueck: unter `MOSAIC_ENTITY_NATIVE=1` laeuft dieses Netz
STILL ueber tract, `Net::load_auto_forcing_native` lehnt es ab. Arenen mit diesem Netz laufen
deshalb auf BEIDEN Seiten ohne den Schalter (Muster g2-b30). Die Annahme, dass torch.onnx die
Initializer unter ihrem Modulpfad ablegt, ist dieselbe wie beim Akteur/Kritiker-Export
(`net.rs` sucht dort `actor.conv.pos`); geprueft wird sie in tools/probes/towers_parity.py
(Punkt "native lehnt ab") und im Test `test_entity_towers_net.py` (mit onnx; im Test-Review 2026-12-19 entfernt).

Der Exportweg ist der von `export_onnx.py` (`load_state_checked`, `_apply_margin_leaf_mode`,
`_export_2d_graph`); `export_onnx.py` selbst bleibt unveraendert. train.py ruft `export` hier am
Ende eines Tuerme-Trainings auf (`_onnx_exporter`).

Aufruf (Rechenlast: CPU, Dauer ungemessen):
    python -X utf8 tools/export_towers_onnx.py --version g2-b35s1_p2row_ep2 --margin-leaf-mode eu
Ergebnis: models/alphazero_<version>[_leaf<mode>].onnx, .onnx.ref.txt und .onnx.sources.json.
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
from neural_net import (checkpoint_model_kwargs, drop_retired_head_keys,  # noqa: E402
                        entity_architecture_from_checkpoint, entity_hparams_from_state,
                        input_rescale_from_checkpoint, policy_width_from_state,
                        ENTITY_ARCHITECTURE_TOWERS)
from entity_towers_net import (MosaicEntityTowersNet, towers_model_kwargs_from_state,  # noqa: E402
                               towers_state_without_training_only_heads,
                               towers_value_head_hidden_from_state, towers_value_width_from_checkpoint)
from config import MODELS_DIR  # noqa: E402

# Praefix aller Initializer im Export; darf nicht leer sein (siehe Modulkopf).
EXPORT_PREFIX = "towers"
# g2-b51 (par.5e): Kennung der Kopfform in `ModelProto.metadata_props`; Lesestelle
# engine/src/entity_infer.rs `VALUE_HEAD_PARAM_META_KEY` / `value_head_form`. Der Puffer
# `value_head.3.param_mode` erreicht das ONNX nicht (im Graphen ungenutzt).
VALUE_HEAD_PARAM_META_KEY = "mosaic.value_head_param"
# g2-b45 (par.5c): Kennung des eigenen Rumpf-Blocks des Wert-Turms; Lesestelle
# engine/src/entity_infer.rs `VALUE_BLOCK_META_KEY` / `VALUE_BLOCK_META_VALUE`.
VALUE_BLOCK_META_KEY = "mosaic.value_block"
VALUE_BLOCK_META_VALUE = "1"
# par.10 (PREREG_entity_shared_base_towers.md, g2-b55/g2-b56): Kennung der Form der A1-Rundenbloecke
# (`round_block_forms.ROUND_BLOCK_PARAM_META_KEY`); Lesestelle engine/src/entity_infer.rs
# `ROUND_BLOCK_PARAM_META_KEY` / `round_block_form`. Geschrieben NUR bei parametrischen Bloecken.
# Per Dateipfad geladen wie dieses Modul selbst in train.py (`_onnx_exporter`): tools/ kommt nicht in
# den Suchpfad des Trainingsprozesses.


def _load_round_block_forms():
    if "round_block_forms" in sys.modules:
        return sys.modules["round_block_forms"]
    import importlib.util
    spec = importlib.util.spec_from_file_location("round_block_forms",
                                                  Path(__file__).resolve().parent / "round_block_forms.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


_round_block_forms = _load_round_block_forms()
ROUND_BLOCK_PARAM_META_KEY = _round_block_forms.ROUND_BLOCK_PARAM_META_KEY
apply_round_block_form_from_state = _round_block_forms.apply_round_block_form_from_state


def _add_metadata_entry(onnx_path: Path, key: str, value: str) -> None:
    """Einen Eintrag in `metadata_props` anhaengen; ein schon vorhandener Schluessel ist ein
    Abbruch (Rust bricht bei doppeltem Schluessel ab, torch schreibt ihn nie)."""
    import onnx  # nur fuer g2-b51/par.10-Netze gebraucht
    proto = onnx.load(str(onnx_path))
    if any(p.key == key for p in proto.metadata_props):
        raise PartialLoadError(f"{onnx_path.name}: {key} steht schon im Export")
    entry = proto.metadata_props.add()
    entry.key = key
    entry.value = str(value)
    onnx.save(proto, str(onnx_path))


def write_value_head_param_metadata(onnx_path: Path, model) -> bool:
    """g2-b51: Eintrag `mosaic.value_head_param` = "logistic" / "logistic2", NUR beim
    parametrischen Wertkopf (`model.value_head_param`). Ohne ihn NICHTS (Bestands-ONNX bleiben
    byte-gleich). Gibt zurueck, ob geschrieben wurde."""
    mode = getattr(model, "value_head_param", None)
    if mode is None:
        return False
    _add_metadata_entry(onnx_path, VALUE_HEAD_PARAM_META_KEY, mode)
    print(f"   metadata_props {VALUE_HEAD_PARAM_META_KEY}={mode} geschrieben (g2-b51)", flush=True)
    return True


def write_value_block_metadata(onnx_path: Path, model) -> bool:
    """g2-b45 (par.5c): Eintrag `mosaic.value_block` = "1", NUR bei einem Netz mit eigenem
    Rumpf-Block des Wert-Turms (`model.has_value_block`). Ohne Block NICHTS (Bestands-ONNX bleiben
    byte-gleich). Die native Inferenz verlangt Kennung und Initializer `towers.value_conv_*`
    zusammen (engine/src/entity_infer.rs `VALUE_BLOCK_META_KEY`). Gibt zurueck, ob geschrieben
    wurde."""
    if not getattr(model, "has_value_block", False):
        return False
    _add_metadata_entry(onnx_path, VALUE_BLOCK_META_KEY, VALUE_BLOCK_META_VALUE)
    print(f"   metadata_props {VALUE_BLOCK_META_KEY}={VALUE_BLOCK_META_VALUE} geschrieben (g2-b45)", flush=True)
    return True


def write_round_block_param_metadata(onnx_path: Path, model) -> bool:
    """par.10: Eintrag `mosaic.round_block_param` = "logistic" / "logistic2", NUR bei
    parametrischen Rundenbloecken (`model.round_block_param`, gesetzt von
    `round_block_forms.make_round_blocks_parametric`). Freie Bloecke: NICHTS (Bestands-ONNX bleiben
    byte-gleich). Der Graph liefert in beiden Faellen K Logits je Block (`margin_round_logits`);
    die Kennung braucht nur die native Inferenz, die die Blockgewichte selbst rechnet. Gibt
    zurueck, ob geschrieben wurde."""
    mode = getattr(model, "round_block_param", None)
    if mode is None:
        return False
    _add_metadata_entry(onnx_path, ROUND_BLOCK_PARAM_META_KEY, mode)
    print(f"   metadata_props {ROUND_BLOCK_PARAM_META_KEY}={mode} geschrieben (par.10)", flush=True)
    return True


class TowersExportWrapper(torch.nn.Module):
    """Huelle um ein `MosaicEntityTowersNet` fuer den Export: gleiche Ein- und Ausgaenge,
    Parameter unter `towers.*`. Traegt die Attribute, die `_export_2d_graph` und
    `write_input_rescale_metadata` lesen (`output_names`, `input_size`, `input_rescale_v1`)."""

    def __init__(self, net: MosaicEntityTowersNet):
        super().__init__()
        if not isinstance(net, MosaicEntityTowersNet):
            raise TypeError("TowersExportWrapper erwartet ein MosaicEntityTowersNet")
        setattr(self, EXPORT_PREFIX, net)
        self.input_size = net.input_size
        self.input_rescale_v1 = bool(getattr(net, "input_rescale_v1", False))

    @property
    def net(self) -> MosaicEntityTowersNet:
        return getattr(self, EXPORT_PREFIX)

    def output_names(self) -> list[str]:
        return self.net.output_names()

    def forward(self, x_planes, x_flat=None):
        return self.net(x_planes, x_flat)


def build_towers_model(ckpt: dict, label: str, allow_partial_load: bool = False):
    """Baut ein `MosaicEntityTowersNet` aus einem geladenen Checkpoint-Dict, mit derselben
    strengen Ladepruefung wie `export_onnx._export_2d` (`load_state_checked`). Gibt (Modell,
    Entity-Hyperparameter) zurueck, Modell im eval-Modus."""
    try:
        input_rescale_from_checkpoint(ckpt)
        arch = entity_architecture_from_checkpoint(ckpt)
    except ValueError as e:
        raise PartialLoadError(f"{label}: {e}") from e
    if arch != ENTITY_ARCHITECTURE_TOWERS:
        raise PartialLoadError(f"{label}: kein Tuerme-Checkpoint (Bauform {arch!r}); "
                               f"gemeinsame Netze exportiert export_onnx.py")
    try:
        # par.5b: Breite der Wert-Fusion aus dem Checkpoint (Gewichte gegen Feld).
        value_width = towers_value_width_from_checkpoint(ckpt)
    except ValueError as e:
        raise PartialLoadError(f"{label}: {e}") from e
    state = drop_retired_head_keys(ckpt["model_state"], label)
    # g2-b39 (par.5b): der opp_points-Kopf existiert NUR im Training; der Export baut das Netz
    # ohne ihn (kein Ausgang `opp_points`, die Inferenz rechnet ihn nicht). Ohne solchen Kopf
    # bleibt der Weg unveraendert.
    state, dropped = towers_state_without_training_only_heads(state)
    if dropped:
        print(f"   {label}: Nur-Trainings-Kopf opp_points weggelassen ({len(dropped)} Tensoren, "
              f"g2-b39), kein Ausgang opp_points im Export", flush=True)
    in_size = state["flat_branch.0.weight"].shape[1]
    hs = state["flat_branch.0.weight"].shape[0]
    ph = state["policy_head.0.bias"].shape[0] if "policy_head.2.weight" in state else 0
    hp = entity_hparams_from_state(state)
    model = MosaicEntityTowersNet(input_size=in_size, num_actions=policy_width_from_state(state), hidden_size=hs,
                                  policy_hidden=ph, value_width=value_width,
                                  # g2-b11: Breite des Wert-Hauptkopfs aus den Gewichten (Bestand 64)
                                  value_head_hidden=towers_value_head_hidden_from_state(state),
                                  # g2-b45/g2-b51: aus den Gewichten, fuer den Bestand leer
                                  **towers_model_kwargs_from_state(state),
                                  **checkpoint_model_kwargs(state), **hp)
    # par.10: parametrische Rundenbloecke aus den Puffern `margin_round_heads.<r>.3.param_mode`;
    # bei freien Bloecken (Bestand) unveraendert.
    try:
        apply_round_block_form_from_state(model, state)
    except ValueError as e:
        raise PartialLoadError(f"{label}: {e}") from e
    load_state_checked(model, state, allow_partial_load, f"{label} (towers)")
    model.eval()
    return model, hp


def load_towers_model(version: str, allow_partial_load: bool = False):
    """models/alphazero_<version>.pth -> (Modell, Hyperparameter, Pfad)."""
    pth = MODELS_DIR / f"alphazero_{version}.pth"
    if not pth.exists():
        raise SystemExit(f"ABBRUCH: Modell nicht gefunden: {pth}")
    ckpt = torch.load(str(pth), map_location="cpu", weights_only=False)
    model, hp = build_towers_model(ckpt, version, allow_partial_load)
    return model, hp, pth


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def export(version: str, opset: int = 13, allow_partial_load: bool = False,
           margin_leaf_mode: str | None = None, margin_moments: bool = False) -> Path:
    """Signatur wie `export_onnx.export` (train.py ruft `export(version)`). `margin_moments`
    (par.5d): Ausgaenge `value_m1`/`value_m2` anhaengen, Name `<version>_moments[_leaf<mode>]`;
    Default aus = Export bitgleich zum Bestand."""
    model, hp, pth = load_towers_model(version, allow_partial_load)
    out_version = _apply_margin_moments(model, version, margin_moments)
    out_version = _apply_margin_leaf_mode(model, out_version, margin_leaf_mode)
    wrapper = TowersExportWrapper(model).eval()
    out = _export_2d_graph(out_version, wrapper, hp["planes_channels"], hp["d_model"],
                           hp["entity_layers"], model.input_size, model.flat_branch[0].out_features,
                           opset)
    head_param_written = write_value_head_param_metadata(out, model)
    block_param_written = write_round_block_param_metadata(out, model)
    value_block_written = write_value_block_metadata(out, model)
    print(f"   (Bauform towers, g2-b35: Initializer unter '{EXPORT_PREFIX}.*', Inferenz nur tract)",
          flush=True)
    sources = {
        "bauform": "MosaicEntityTowersNet (g2-b35): S1 Rumpf + Flach-Zweig + points, S2 fusion + "
                   "policy, S3 value_fusion + Wert-Seite",
        "checkpoint": {"version": version, "pfad": pth.relative_to(ROOT).as_posix(),
                       "sha256": sha256(pth)},
        "margin_leaf_mode": margin_leaf_mode,
        "wert_fusion_breite": int(model.value_width),
        "ausgaenge": wrapper.output_names(),
        "initializer_praefix": f"{EXPORT_PREFIX}.",
        "inferenzpfad": "nur tract (kein Initializer conv.pos, native Inferenz nicht anwendbar)",
        "onnx_sha256": sha256(out),
    }
    if margin_moments:  # nur mit Schalter, die Herkunftsdatei des Bestands bleibt gleich
        sources["margin_moments"] = "value_m1 = E[x], value_m2 = E[x^2] (par.5d)"
    if head_param_written:  # nur g2-b51, die Herkunftsdatei des Bestands bleibt gleich
        sources["value_head_param"] = str(model.value_head_param)
    if block_param_written:  # nur par.10, die Herkunftsdatei des Bestands bleibt gleich
        sources["round_block_param"] = str(model.round_block_param)
    if value_block_written:  # nur g2-b45, die Herkunftsdatei des Bestands bleibt gleich
        sources["value_block"] = ("eigener Rumpf-Block des Wert-Turms (value_conv_block + value_conv_norm, "
                                  "liest die Tokens vor dem letzten Rumpf-Block), Kennung "
                                  f"{VALUE_BLOCK_META_KEY}={VALUE_BLOCK_META_VALUE}")
    side = out.with_name(out.name + ".sources.json")
    side.write_text(json.dumps(sources, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Herkunft: {side}", flush=True)
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description="Tuerme-Netz (g2-b35) .pth -> ONNX (tract)")
    ap.add_argument("--version", required=True, help="z.B. g2-b35s1_p2row_ep2")
    ap.add_argument("--opset", type=int, default=13)
    ap.add_argument("--allow-partial-load", action="store_true",
                    help="wie export_onnx.py: auch exportieren, wenn der Checkpoint nicht vollstaendig "
                         "passt (betroffene Teile starten ZUFAELLIG). Fuer Tuerme-Netze nicht vorgesehen.")
    ap.add_argument("--margin-leaf-mode", choices=["p", "eu"], default=None,
                    help="Blattwert des Margin-Kopfs wie export_onnx.py --margin-leaf-mode")
    ap.add_argument("--margin-moments", action="store_true",
                    help="wie export_onnx.py --margin-moments: Ausgaenge value_m1/value_m2 anhaengen "
                         "(par.5d), Name alphazero_<version>_moments[_leaf<mode>].onnx; Default aus")
    args = ap.parse_args()
    try:
        export(args.version, args.opset, allow_partial_load=args.allow_partial_load,
               margin_leaf_mode=args.margin_leaf_mode, margin_moments=args.margin_moments)
    except PartialLoadError as e:
        raise SystemExit(f"ABBRUCH: {e}")


if __name__ == "__main__":
    main()
