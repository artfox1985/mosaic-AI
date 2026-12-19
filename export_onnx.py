"""
Exportiert ein trainiertes Mosaic2DNet/MosaicEntityNet (.pth) nach ONNX für die
Rust-Inferenz.

  python export_onnx.py --version s100

Erzeugt models/alphazero_<version>.onnx mit ZWEI Graph-Eingaengen (`planes`
[batch,C,6,6], `state` [batch,F]) und dynamischer Batch-Achse. Die Ausgaenge
und ihre Reihenfolge nennt `model.output_names()` (neural_net.py): policy,
value, [moon], points, [points_dist], [value_wdl_logits], [opp_points].

K7 (PREREG_entity_search_generations.md par.6, 2026-11-30): die Engine liest
ALLE Ausgaenge per NAME (`net.rs::detect_core_outputs`); `moon` fehlt bei neuen
Netzen (kein Mondkopf), `ownership` und `endgame_margin` gibt es nicht mehr --
Alt-Checkpoints mit diesen Gewichten exportieren ohne sie (Hinweis beim Laden,
`neural_net.drop_retired_head_keys`). Der flache Zweig (`MosaicNet`) ist
entfernt; ein Flach-Checkpoint bricht mit Meldung ab.

Ast M (PREREG_entity_value_target.md, Bau M2): `--margin-leaf-mode p|eu` stellt beim
Margin-Kopf den Auslese-Puffer `margin_leaf_mode` vor dem Export um (`value` = 2 V - 1 mit
V = P(x > 0) bzw. 0,5 + E[u], neural_net.py `_margin_value`). Der Puffer waehlt nur die
Auslesung, die Gewichte bleiben unberuehrt. Ausgabe dann unter
models/alphazero_<version>_leaf<mode>.onnx, das Bestands-ONNX bleibt liegen.

par.5d (PREREG_entity_shared_base_towers.md, Form-Feld): `--margin-moments` haengt beim
Margin-Kopf die Ausgaenge `value_m1` = E[x] und `value_m2` = E[x^2] hinten an (Name
alphazero_<version>_moments[_leaf<mode>].onnx). Ohne den Schalter bleibt der Export bitgleich.
"""
import sys
import types
import argparse
from pathlib import Path

import torch

sys.path.insert(0, str(Path(__file__).resolve().parent / "engine" / "py"))
from neural_net import (Mosaic2DNet, encoder_from_state_dict,  # noqa: E402
                        is_entity_state_dict, entity_hparams_from_state, MosaicEntityNet,
                        checkpoint_model_kwargs, drop_retired_head_keys, MARGIN_LEAF_MODES,
                        input_rescale_from_checkpoint, INPUT_RESCALE_META_KEY, INPUT_RESCALE_V1,
                        policy_width_from_state, value_head_param_kwargs_from_state)
from entity_row_info import ROW_INFO_META_KEY, ROW_INFO_META_VALUE  # noqa: E402
import feature_formula as ff  # noqa: E402  (Formel 2, par.4i-h-11)
from tiling_module import split_combined_state  # noqa: E402
from config import INPUT_SIZE, NUM_ACTIONS, MODELS_DIR  # noqa: E402


class PartialLoadError(RuntimeError):
    """Der Checkpoint passt nicht vollstaendig auf das gebaute Modell.

    Bewusst eine `Exception` (kein SystemExit): der Auto-Export am Ende von
    `train.py` (Abschnitt 7) faengt `Exception` und meldet "ONNX-Export
    uebersprungen", der Trainingslauf endet dann regulaer (Snapshot, Laufzeit,
    Zwischenstand-Loeschung laufen weiter) -- es entsteht nur KEIN .onnx. Ein
    SystemExit wuerde dort vorbeifliegen und den Rest des Laufs abschneiden."""


def load_state_checked(model, state: dict, allow_partial: bool, label: str) -> None:
    """Checkpoint-Gewichte laden und das Ergebnis AUSWERTEN (Code-Review
    2026-09-26 #18).

    Bis dahin wurden Shape-Abweichungen herausgefiltert, `load_state_dict(
    strict=False)` lief, und das Ergebnis (fehlende und unerwartete Schluessel)
    wurde nicht angesehen: ein Kopf, der im Checkpoint anders aussah, startete
    ZUFAELLIG und wurde exportiert -- die Rust-Paritaetsreferenz (.ref.txt)
    entsteht aus demselben Modell und faengt das nicht. Jetzt drei Klassen:

    * Shape-Abweichung (Schluessel in beiden, Form verschieden) -> startet zufaellig,
    * im Modell, nicht im Checkpoint -> startet zufaellig,
    * im Checkpoint, nicht im Modell -> Gewichte fallen weg (ein Kopf fehlt im Export).

    Jede davon ist ein ABBRUCH (`PartialLoadError`), ausser mit
    `allow_partial=True` (CLI `--allow-partial-load`); dann das alte Verhalten
    mit vollstaendiger Liste auf der Konsole. Der gewollte Anwendungsfall dafuer
    sind Alt-Checkpoints aus der value-head-losen Zwischenphase (v1-v6), deren
    fehlende Koepfe zufaellig starten DUERFEN, weil die Suche sie nicht liest.
    Herleitung, ungemessen: aktuelle Checkpoints laden verlustfrei, weil
    `train.py` (Modellbau vor dem Warm-Start) und die Kopf-Erkennung hier
    dieselben Konstruktor-Argumente benutzen.
    """
    new_state = model.state_dict()
    skipped = [k for k in state if k in new_state and tuple(state[k].shape) != tuple(new_state[k].shape)]
    loadable = {k: v for k, v in state.items() if k not in skipped}
    missing = sorted(k for k in new_state if k not in state)
    unexpected = sorted(k for k in state if k not in new_state)
    problems = []
    if skipped:
        problems.append("Shape-Mismatch, startet zufaellig: "
                        + ", ".join(f"{k} (Checkpoint {tuple(state[k].shape)}, Modell "
                                    f"{tuple(new_state[k].shape)})" for k in skipped))
    if missing:
        problems.append("im Modell, nicht im Checkpoint, startet zufaellig: " + ", ".join(missing))
    if unexpected:
        problems.append("im Checkpoint, nicht im Modell, faellt weg: " + ", ".join(unexpected))
    if problems and not allow_partial:
        raise PartialLoadError(
            f"Export {label}: Checkpoint passt nicht vollstaendig auf das Modell -- ABBRUCH "
            f"(nur mit --allow-partial-load wird trotzdem exportiert):\n  - "
            + "\n  - ".join(problems))
    for p in problems:
        print(f"⚠️  --allow-partial-load ({label}): {p}")
    model.load_state_dict(loadable, strict=False)


def _export_2d(version: str, ckpt: dict, opset: int, allow_partial_load: bool = False,
               margin_leaf_mode: str | None = None, margin_moments: bool = False) -> Path:
    """Task #11 Phase 2 (M2.1): 2D-Zweig (`Mosaic2DNet`) -- ZWEI ONNX-Graph-
    Inputs (`planes` [batch,76,6,6], `state` [batch,708]), Reihenfolge Planes
    ZUERST (muss zu `net.rs::InputLayout::PlanesPlusFlat`/`detect_layout`
    passen: Input 0 = Rang 4/Planes, Input 1 = Rang 2/Flat)."""
    # g2-b13 Weg B: Feld "input_rescale" (fehlt = "none") gegen den Marker im state_dict;
    # ein Widerspruch bricht ab. Die Fassung selbst kommt ueber `checkpoint_model_kwargs`
    # (Marker) in den Konstruktor, `load_state_checked` laedt danach streng genug, dass
    # eine Mischung nicht durchrutscht (Marker fehlt bzw. faellt weg).
    try:
        input_rescale_from_checkpoint(ckpt)
    except ValueError as e:
        raise PartialLoadError(f"Export {version}: {e}") from e
    # K7: Gewichte stillgelegter Koepfe (ownership, endgame) fallen mit Hinweis
    # weg, BEVOR `load_state_checked` sie als "faellt weg" zum Abbruch zaehlt.
    state = drop_retired_head_keys(ckpt["model_state"], f"{version}")
    # D3 (par.4i-h-5): Gesamtnetz = Basisnetz + Tiling-Modul; das Basisnetz wird wie bisher gebaut, das Modul
    # danach davorgesetzt (Engine-Eingang `state` ist dann die loeserfreie Breite).
    state, tiling_state = split_combined_state(state)
    in_size = state["flat_branch.0.weight"].shape[1]
    hs = state["flat_branch.0.weight"].shape[0]
    if in_size != INPUT_SIZE:
        print(f"⚠️  Modell-Input {in_size} ≠ config.INPUT_SIZE {INPUT_SIZE} — nutze Modellwert.")
    ph = state["policy_head.0.bias"].shape[0] if "policy_head.2.weight" in state else 0
    # Policy-Breite AUS DEM CHECKPOINT (S1 des Netz-Tilings, PREREG_entity_net_tiling.md
    # par.4i-b): seit NUM_ACTIONS 451 tragen alle Bestands-Checkpoints einen 415er-Kopf; mit
    # `config.NUM_ACTIONS` brach `load_state_checked` bei ihnen mit Shape-Mismatch ab. Die
    # Engine liest die Breite ohnehin aus dem ONNX (`net.rs::policy_width`).
    num_actions = policy_width_from_state(state)
    if num_actions != NUM_ACTIONS:
        print(f"ℹ️  Policy-Breite {num_actions} ≠ config.NUM_ACTIONS {NUM_ACTIONS}, nutze Modellwert.")
    if is_entity_state_dict(state):
        # Entity-Netz (PREREG_entity_attention_architecture.md, Arm `fs_entity`): gleiche
        # Eingaenge und Ausgaenge wie das 2D-Netz, nur der Raum-Zweig ist ein Token-Trunk.
        # Bauform aus den Gewichten (`entity_hparams_from_state`), Export unten unveraendert.
        hp = entity_hparams_from_state(state)
        planes_channels = hp["planes_channels"]
        conv_channels = hp["d_model"]
        conv_layers = hp["entity_layers"]
        model = MosaicEntityNet(input_size=in_size, num_actions=num_actions, hidden_size=hs,
                                policy_hidden=ph, **checkpoint_model_kwargs(state),
                                # g3-b09: parametrischer Hauptkopf aus dem Formpuffer; sonst leer
                                **value_head_param_kwargs_from_state(state), **hp)
        # Rundenkopf-Derivate am gemeinsamen Netz (PREREG_entity_round_result_heads.md par.10):
        # parametrische Rundenbloecke aus den Puffern `margin_round_heads.<r>.3.param_mode`; bei
        # freien Bloecken (Bestand) bleibt das Modell unveraendert und der Export byte-gleich.
        try:
            _round_block_forms().apply_round_block_form_from_state(model, state)
        except ValueError as e:
            raise PartialLoadError(f"Export {version}: {e}") from e
        ff.apply_marker_from_state(model, state)  # Marker-Puffer, sonst meldet load_state_checked einen unerwarteten Schluessel
        load_state_checked(model, state, allow_partial_load, f"{version} (entity)")
        model.eval()
        version = _apply_margin_moments(model, version, margin_moments)
        version = _apply_margin_leaf_mode(model, version, margin_leaf_mode)
        if tiling_state:
            model, in_size = _wrap_tiling_module(model, tiling_state)
        return _export_2d_graph(version, model, planes_channels, conv_channels, conv_layers,
                                in_size, hs, opset)
    planes_channels = state["conv.0.weight"].shape[1]
    conv_channels = state["conv.0.weight"].shape[0]
    # Anzahl Conv-Lagen aus den vorhandenen "conv.<3k>.weight"-Keys ableiten
    # (jede Lage = Conv2d+BatchNorm2d+ReLU -- Conv2d-Gewichte liegen bei
    # Index 0,3,6,... im `nn.Sequential`).
    conv_layers = sum(1 for k in state if k.startswith("conv.") and k.endswith(".weight")
                      and "running" not in k and int(k.split(".")[1]) % 3 == 0)

    model = Mosaic2DNet(input_size=in_size, num_actions=num_actions, hidden_size=hs, policy_hidden=ph,
                        planes_channels=planes_channels, conv_channels=conv_channels,
                        conv_layers=max(conv_layers, 1), **checkpoint_model_kwargs(state),
                        **value_head_param_kwargs_from_state(state))
    # Code-Review #18: siehe load_state_checked -- Abbruch statt stillem Zufallskopf.
    ff.apply_marker_from_state(model, state)
    load_state_checked(model, state, allow_partial_load, f"{version} (2d)")
    model.eval()
    version = _apply_margin_moments(model, version, margin_moments)
    version = _apply_margin_leaf_mode(model, version, margin_leaf_mode)
    return _export_2d_graph(version, model, planes_channels, conv_channels, conv_layers,
                            in_size, hs, opset)


def _wrap_tiling_module(model, tiling_state: dict):
    """D3: setzt das Tiling-Modul vor das geladene Basisnetz; gibt (Gesamtnetz, Engine-Breite) zurueck."""
    from tiling_module import CombinedTilingNet, is_cell_state, module_from_state
    if is_cell_state(tiling_state):
        # Zellform: ein reiner Python-Versuch, der native Pfad (entity_infer.rs) kennt sie nicht
        raise ValueError("Tiling-Modul je Feld (cells=1) ist nicht exportierbar: nur Python-Sonden")
    net = CombinedTilingNet(module_from_state(tiling_state), model, stage=2)
    net.load_state_dict(tiling_state, strict=False)
    net.eval()
    if net.uses_trunk:
        # trunk=1 ist ein reiner Python-Versuch: der native Pfad (entity_infer.rs) kennt den Rumpf-Eingang nicht
        raise ValueError("Tiling-Modul mit Rumpf-Eingang (trunk=1) ist nicht exportierbar: nur Python-Sonden")
    # torch.onnx benennt die Initializer nach `model.state_dict()`. `CombinedTilingNet.state_dict` gibt die
    # Basisschluessel OHNE Praefix zurueck (Checkpoint-Form); die Engine erkennt das Gesamtnetz aber an
    # `base.conv.pos` (`entity_infer.rs` TILING_BASE_PREFIX). Fuer den Export gilt die Modul-Fassung mit Praefixen.
    net.state_dict = types.MethodType(torch.nn.Module.state_dict, net)
    if net.extra_proj is not None:
        # Stabile Namen fuer den nativen Pfad (`entity_infer.rs`, `load_tiling_module`): ein `Linear` OHNE
        # Bias exportiert torch als MatMul mit anonymem Gewicht, MIT Bias als Gemm mit den benannten
        # Initializern `extra_proj.weight` / `extra_proj.bias`. Der Bias ist null, die Rechnung bleibt gleich.
        old = net.extra_proj
        lin = torch.nn.Linear(old.in_features, old.out_features, bias=True)
        with torch.no_grad():
            lin.weight.copy_(old.weight)
            lin.bias.zero_()
        net.extra_proj = lin
    return net, net.free_width


def _apply_margin_leaf_mode(model, version: str, margin_leaf_mode: str | None) -> str:
    """Stellt den Auslese-Puffer des Margin-Kopfs um und gibt den Ausgabenamen zurueck.
    None = Bestand (Name und Puffer unveraendert). Netz ohne Margin-Kopf: Abbruch."""
    if margin_leaf_mode is None:
        return version
    if margin_leaf_mode not in MARGIN_LEAF_MODES:
        raise SystemExit(f"❌ --margin-leaf-mode {margin_leaf_mode!r}, erlaubt: {MARGIN_LEAF_MODES}")
    if not hasattr(model, "margin_leaf_mode"):
        raise SystemExit(f"❌ {version}: kein Margin-Kopf, --margin-leaf-mode passt nicht.")
    old = MARGIN_LEAF_MODES[int(model.margin_leaf_mode)]
    model.margin_leaf_mode.fill_(MARGIN_LEAF_MODES.index(margin_leaf_mode))
    print(f"🔁 Margin-Blattwert {old!r} -> {margin_leaf_mode!r} (nur Auslesung)")
    return f"{version}_leaf{margin_leaf_mode}"


def _apply_margin_moments(model, version: str, margin_moments: bool) -> str:
    """par.5d (Form-Feld, PREREG_entity_shared_base_towers.md): schaltet beim Margin-Kopf die zwei
    Ausgaenge `value_m1`/`value_m2` (E[x], E[x^2] der Verteilung von `value_p`) fuer den Export
    ein und gibt den Ausgabenamen mit Suffix `_moments` zurueck (vor einem `_leaf<mode>`).
    False = Bestand (Name, Ausgaenge und Graph unveraendert). Netz ohne Margin-Kopf: Abbruch."""
    if not margin_moments:
        return version
    if getattr(model, "value_head_variant", None) != "margin":
        raise SystemExit(f"❌ {version}: kein Margin-Kopf, --margin-moments passt nicht.")
    model.export_margin_moments = True  # Instanzattribut, das Klassen-Default bleibt False
    print("🔁 Margin-Momente value_m1/value_m2 als Zusatzausgaenge (par.5d)")
    return f"{version}_moments"


def write_input_rescale_metadata(onnx_path: Path, model) -> bool:
    """g2-b13 Weg B: Kennung der Eingangsfassung in `ModelProto.metadata_props`
    (Lesestelle `engine/src/input_rescale.rs` `scaling_from_metadata`). Nur bei v1:
    Eintrag `mosaic.input_rescale` = `v1`, Datei neu geschrieben. Ohne Flag NICHTS
    (die Datei bleibt so, wie `torch.onnx.export` sie schrieb; Bestands-ONNX bleiben
    byte-gleich). Gibt zurueck, ob geschrieben wurde."""
    if not getattr(model, "input_rescale_v1", False):
        return False
    import onnx  # nur fuer v1-Netze gebraucht
    proto = onnx.load(str(onnx_path))
    if any(p.key == INPUT_RESCALE_META_KEY for p in proto.metadata_props):
        # Rust bricht bei doppeltem Schluessel ab; torch schreibt ihn nie, also Abbruch.
        raise PartialLoadError(f"{onnx_path.name}: {INPUT_RESCALE_META_KEY} steht schon im Export")
    entry = proto.metadata_props.add()
    entry.key = INPUT_RESCALE_META_KEY
    entry.value = INPUT_RESCALE_V1
    onnx.save(proto, str(onnx_path))
    print(f"🏷️  metadata_props {INPUT_RESCALE_META_KEY}={INPUT_RESCALE_V1} geschrieben")
    return True


def write_feature_formula_metadata(onnx_path: Path, model) -> bool:
    """Formel 2 (par.4i-h-11): Eintrag `mosaic.feature_formula` = `2` in `ModelProto.metadata_props`, NUR wenn das
    Modell den Marker-Puffer traegt (`feature_formula.model_formula`; Lesestelle `engine/src/feature_formula.rs`).
    Formel 1: NICHTS, Bestands-ONNX bleiben byte-gleich. Gibt zurueck, ob geschrieben wurde."""
    if ff.model_formula(model) != 2:
        return False
    import onnx
    proto = onnx.load(str(onnx_path))
    if any(p.key == ff.META_KEY for p in proto.metadata_props):
        raise PartialLoadError(f"{onnx_path.name}: {ff.META_KEY} steht schon im Export")
    entry = proto.metadata_props.add()
    entry.key = ff.META_KEY
    entry.value = ff.META_VALUE
    onnx.save(proto, str(onnx_path))
    print(f"🏷️  metadata_props {ff.META_KEY}={ff.META_VALUE} geschrieben")
    return True


def write_entity_row_info_metadata(onnx_path: Path, model) -> bool:
    """Schritt B (par.4i-h-8): Eintrag `mosaic.entity_row_info` = `v1` in `ModelProto.metadata_props`, NUR bei
    Reihen-Info am Zell-Token (Lesestelle `engine/src/entity_infer.rs` `ROW_INFO_META_KEY`; der native Pfad
    legt davon die Einbettungsbreite C+16 fest). Ohne Knopf NICHTS, Bestands-ONNX bleiben byte-gleich."""
    if not getattr(model, "entity_row_info", False):
        return False
    import onnx
    proto = onnx.load(str(onnx_path))
    if any(p.key == ROW_INFO_META_KEY for p in proto.metadata_props):
        raise PartialLoadError(f"{onnx_path.name}: {ROW_INFO_META_KEY} steht schon im Export")
    entry = proto.metadata_props.add()
    entry.key = ROW_INFO_META_KEY
    entry.value = ROW_INFO_META_VALUE
    onnx.save(proto, str(onnx_path))
    print(f"🏷️  metadata_props {ROW_INFO_META_KEY}={ROW_INFO_META_VALUE} geschrieben")
    return True


def _round_block_forms():
    """`tools/round_block_forms.py` (Blockformen der Rundenbloecke), spaet geladen: der Export des
    Bestands braucht das Modul nur fuer die Erkennung der Blockform."""
    tools_dir = str(Path(__file__).resolve().parent / "tools")
    if tools_dir not in sys.path:
        sys.path.insert(0, tools_dir)
    import round_block_forms
    return round_block_forms


def write_round_block_param_metadata(onnx_path: Path, model) -> bool:
    """Rundenkopf-Derivate am gemeinsamen Netz: Eintrag `mosaic.round_block_param` = "logistic" /
    "logistic2" in `ModelProto.metadata_props`, NUR bei parametrischen Rundenbloecken
    (`model.round_block_param`). Freie Bloecke: NICHTS, die Datei bleibt wie `torch.onnx.export`
    sie schrieb. Lesestelle `engine/src/entity_infer.rs` (`ROUND_BLOCK_PARAM_META_KEY`). Gibt
    zurueck, ob geschrieben wurde."""
    mode = getattr(model, "round_block_param", None)
    if mode is None:
        return False
    import onnx
    key = _round_block_forms().ROUND_BLOCK_PARAM_META_KEY
    proto = onnx.load(str(onnx_path))
    if any(p.key == key for p in proto.metadata_props):
        raise PartialLoadError(f"{onnx_path.name}: {key} steht schon im Export")
    entry = proto.metadata_props.add()
    entry.key = key
    entry.value = mode
    onnx.save(proto, str(onnx_path))
    print(f"🏷️  metadata_props {key}={mode} geschrieben")
    return True


VALUE_HEAD_PARAM_META_KEY = "mosaic.value_head_param"


def write_value_head_param_metadata(onnx_path: Path, model) -> bool:
    """g3-b09: Eintrag `mosaic.value_head_param` = "logistic" / "logistic2" in
    `ModelProto.metadata_props`, NUR beim parametrischen Wert-Hauptkopf (`model.value_head_param`),
    wie `tools/export_towers_onnx.py` an den Tuermen (Lesestelle `engine/src/entity_infer.rs`
    `VALUE_HEAD_PARAM_META_KEY`). Freier Kopf: NICHTS, die Datei bleibt wie `torch.onnx.export` sie
    schrieb. Gibt zurueck, ob geschrieben wurde."""
    mode = getattr(model, "value_head_param", None)
    if mode is None:
        return False
    import onnx
    proto = onnx.load(str(onnx_path))
    if any(p.key == VALUE_HEAD_PARAM_META_KEY for p in proto.metadata_props):
        raise PartialLoadError(f"{onnx_path.name}: {VALUE_HEAD_PARAM_META_KEY} steht schon im Export")
    entry = proto.metadata_props.add()
    entry.key = VALUE_HEAD_PARAM_META_KEY
    entry.value = mode
    onnx.save(proto, str(onnx_path))
    print(f"🏷️  metadata_props {VALUE_HEAD_PARAM_META_KEY}={mode} geschrieben")
    return True


def _export_2d_graph(version, model, planes_channels, conv_channels, conv_layers, in_size, hs,
                     opset) -> Path:
    """Gemeinsamer Export-Teil fuer 2D- und Entity-Netze: Ausgangsnamen, ONNX-Graph mit den
    Eingaengen `planes` und `state`, Referenz-Ein/Ausgabe fuer die Rust-Paritaet."""

    # K7: Namen und Reihenfolge aus dem Modell selbst (eine Quelle mit `forward`).
    out_names = model.output_names()
    # JEDE Ein-/Ausgabe muss in dynamic_axes stehen -- fehlt ein Eintrag, backt
    # der Export eine FESTE Batch-Dimension ein (bricht net.rs::eval_pair).
    dyn_axes = {"planes": {0: "batch"}, "state": {0: "batch"}}
    dyn_axes.update({n: {0: "batch"} for n in out_names})

    dummy_planes = torch.zeros(1, planes_channels, 6, 6, dtype=torch.float32)
    dummy_flat = torch.zeros(1, in_size, dtype=torch.float32)
    out = MODELS_DIR / f"alphazero_{version}.onnx"
    torch.onnx.export(
        model, (dummy_planes, dummy_flat), str(out),
        input_names=["planes", "state"],
        output_names=out_names,
        dynamic_axes=dyn_axes,
        opset_version=opset,
        dynamo=False,
    )
    write_input_rescale_metadata(out, model)
    write_feature_formula_metadata(out, model)
    write_entity_row_info_metadata(out, model)
    write_round_block_param_metadata(out, model)
    write_value_head_param_metadata(out, model)
    if isinstance(model, MosaicEntityNet):
        # Beim Entity-Netz tragen die Parameter d_model und Blockzahl (siehe Aufrufer).
        print(f"✅ Exportiert (entity): {out}  (planes_channels={planes_channels}, "
              f"d_model={conv_channels}, entity_layers={conv_layers}, flat_input={in_size}, "
              f"hidden={hs}, opset={opset})")
    else:
        print(f"✅ Exportiert (2d): {out}  (planes_channels={planes_channels}, conv_channels={conv_channels}, "
              f"conv_layers={conv_layers}, flat_input={in_size}, hidden={hs}, opset={opset})")

    # Referenz-Ein/Ausgabe für die Rust-Paritätsprüfung (deterministisch,
    # analog zum Flach-Zweig -- ZWEI Input-Bloecke statt einem).
    torch.manual_seed(0)
    xp = torch.rand(1, planes_channels, 6, 6, dtype=torch.float32)
    xf = torch.rand(1, in_size, dtype=torch.float32)
    with torch.no_grad():
        heads = dict(zip(out_names, model(xp, xf)))
    ref = MODELS_DIR / f"alphazero_{version}.onnx.ref.txt"
    with open(ref, "w") as f:
        f.write("# input_planes\n" + " ".join(f"{z:.6f}" for z in xp.flatten().tolist()) + "\n")
        f.write("# input_state\n" + " ".join(f"{z:.6f}" for z in xf[0].tolist()) + "\n")
        # K7: `moon` nur, wenn der Kopf existiert (Reihenfolge wie bisher).
        for name in ("policy", "value", "moon", "points"):
            if name in heads:
                f.write(f"# {name}\n" + " ".join(f"{z:.6f}" for z in heads[name][0].tolist()) + "\n")
    print(f"📎 Referenz für Rust-Parität: {ref}")
    return out


def export(version: str, opset: int = 13, allow_partial_load: bool = False,
           margin_leaf_mode: str | None = None, margin_moments: bool = False) -> Path:
    """`allow_partial_load` (Code-Review #18): Default False = ein Checkpoint,
    der nicht vollstaendig auf das Modell passt, wirft `PartialLoadError`
    statt mit Zufallskopf zu exportieren (siehe `load_state_checked`)."""
    pth = MODELS_DIR / f"alphazero_{version}.pth"
    if not pth.exists():
        raise SystemExit(f"❌ Modell nicht gefunden: {pth}")

    ckpt = torch.load(str(pth), map_location="cpu")
    encoder = encoder_from_state_dict(ckpt["model_state"])
    if encoder != "2d":
        raise SystemExit(f"❌ {pth.name} ist ein Flach-Checkpoint (MosaicNet) -- der flache "
                         f"Encoder ist seit K7 (2026-11-30) entfernt.")
    return _export_2d(version, ckpt, opset, allow_partial_load, margin_leaf_mode, margin_moments)


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description="Mosaic2DNet/MosaicEntityNet .pth → ONNX")
    ap.add_argument("--version", required=True, help="z.B. s100")
    ap.add_argument("--opset", type=int, default=13)
    ap.add_argument("--allow-partial-load", action="store_true",
                    help="Code-Review #18: auch exportieren, wenn der Checkpoint nicht "
                         "vollstaendig auf das Modell passt (Shape-Abweichung, fehlende oder "
                         "ueberzaehlige Schluessel) -- betroffene Teile starten dann ZUFAELLIG. "
                         "Nur fuer Alt-Checkpoints mit bekannt fehlenden Koepfen. Ohne das Flag: "
                         "Abbruch mit vollstaendiger Liste.")
    ap.add_argument("--margin-leaf-mode", choices=list(MARGIN_LEAF_MODES), default=None,
                    help="Margin-Kopf: Auslesung von `value` beim Export umstellen (p = P(x > 0), "
                         "eu = 0,5 + E[u]); Ausgabe alphazero_<version>_leaf<mode>.onnx. "
                         "Default: Bestand.")
    ap.add_argument("--margin-moments", action="store_true",
                    help="par.5d: Margin-Kopf zusaetzlich mit den Ausgaengen value_m1 = E[x] und "
                         "value_m2 = E[x^2] (x = Endmargin in Punkten aus Sicht des Ziehenden); "
                         "Ausgabe alphazero_<version>_moments[_leaf<mode>].onnx. Default aus: Export "
                         "bitgleich zum Bestand.")
    args = ap.parse_args()
    try:
        export(args.version, args.opset, allow_partial_load=args.allow_partial_load,
               margin_leaf_mode=args.margin_leaf_mode, margin_moments=args.margin_moments)
    except PartialLoadError as e:
        raise SystemExit(f"❌ {e}")
