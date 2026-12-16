# -*- coding: utf-8 -*-
"""DAgger Variante A (evaluations/PREREG_entity_net_tiling.md par.4i-h-4 Punkt 3a):
Nachtraining mit NUR den vorderen Schichten; der Rest des Netzes ist eingefroren.

STAND DER BAUFORM (Regel 0): die Prereg nennt "Eingang und Fusion" und legt keine Parameternamen
fest. Gebaut ist eine allgemeine Auswahl ueber die Namensanfaenge der Parametergruppen (Option
`--trainable-groups`, Komma-Liste); welche Liste Variante A WIRKLICH ist, entscheidet die
Registrierung der Runde 1. Vorschlag nach dem Namensplan von MosaicEntityNet (geprueft an
`models/alphazero_g3-b20s1.pth` per `load_state_dict` strict, 2026-12-16): `flat_branch,fusion`.

Zahlen (Einheit: Parameter, Grundmenge: `model.named_parameters()` des g3-b20-Netzes, 2.386.307 gesamt):
  conv 43.584 | flat_branch 425.472 | fusion 1.411.072 | policy_head 247.235 | value_head 32.962
  points_head 32.897 | opp_points_head 32.897 | margin_round_heads 160.188
- "flat_branch,fusion": 1.836.544 trainierbar, 549.763 eingefroren (Rumpf conv + alle Koepfe).
  A unterscheidet sich von B (volles Nachtraining) damit nur durch den gefrorenen Token-Rumpf
  (`conv`, 43.584) und die Koepfe (506.179); die Mehrheit der Parameter (77 Prozent) lernt mit.
- "flat_branch": 425.472 trainierbar, 1.960.835 eingefroren (engere Variante, gleiche Option).
Eingang im Sinne von "Schichten vor der Fusion" ist `conv` (Zell-Token-Rumpf) UND `flat_branch`;
`--trainable-groups conv,flat_branch,fusion` waere die weiteste Lesart ohne Koepfe.

Eingefroren heisst zweierlei:
1. `requires_grad = False` auf jedem Parameter, dessen Name nicht mit einem gelisteten Namensanfang
   beginnt (Grenze am Punkt: "fusion" trifft "fusion.0.weight", nicht "fusionx.w"). Der Optimierer
   bekommt in train.py weiter alle Parameter; ein Parameter ohne Gradient (`grad is None`) wird von
   Adam und AdamW uebersprungen, auch sein Weight Decay (AdamW zieht den Zerfall erst in `_init_group`
   fuer Parameter mit Gradient; mit torch 2.12.0 im Test `test_adamw_weight_decay_skips_frozen`
   belegt). Voraussetzung: `zero_grad` setzt Gradienten auf None oder sie waren nie da, hier nie da.
2. BatchNorm in eingefrorenen Teilen darf seine Laufstatistik nicht fortschreiben (Parameter ohne
   Gradient schuetzen `running_mean/var` NICHT: sie werden im Vorwaertslauf des Trainingsmodus
   veraendert). train.py ruft `model.train()` nach jeder Validierung erneut auf (train.py:772), ein
   einmaliges `eval()` waere also sofort wieder weg. Darum haengt `apply_trainable_groups` an jedes
   eingefrorene BatchNorm einen forward-pre-Hook, der es VOR jedem Vorwaertslauf in den eval-Modus
   setzt: unabhaengig davon, wer `train()` ruft, ohne Eingriff an der Trainingsschleife. Der Hook ist
   eine Modulfunktion (kopier- und picklebar), und er aendert kein state_dict.
   Im g3-b20-Netz gibt es zwei BatchNorm (`flat_branch.1`, `fusion.1`); bei "flat_branch,fusion"
   sind beide trainierbar, der Hook greift erst bei engeren Listen (z.B. "flat_branch" friert
   `fusion.1` ein).

Ohne die Option (None) wird nichts aufgerufen: bitgleich zum Bestand (Test
`test_none_changes_nothing`). Torch ist die einzige Abhaengigkeit.
"""
from __future__ import annotations

import re

import torch
from torch.nn.modules.batchnorm import _BatchNorm

_PREFIX_RE = re.compile(r"^[A-Za-z0-9_]+(\.[A-Za-z0-9_]+)*$")
_HOOK_MARK = "_dagger_freeze_hook"


def parse_groups(spec: str) -> list[str]:
    return [g.strip() for g in spec.split(",")]


def trainable_groups_config_error(spec) -> str | None:
    """Fehlertext oder None. None (Bestand) ist gueltig; sonst Komma-Liste von Namensanfaengen."""
    if spec is None:
        return None
    if not isinstance(spec, str) or not spec.strip():
        return f"--trainable-groups {spec!r}: Komma-Liste von Parametergruppen erwartet."
    groups = parse_groups(spec)
    for g in groups:
        if not _PREFIX_RE.match(g):
            return (f"--trainable-groups {spec!r}: {g!r} ist kein Namensanfang "
                    f"(erwartet z.B. 'flat_branch,fusion').")
    if len(set(groups)) != len(groups):
        return f"--trainable-groups {spec!r}: doppelter Eintrag."
    return None


def _matches(name: str, prefix: str) -> bool:
    return name == prefix or name.startswith(prefix + ".")


def _force_eval(module, _args):
    """forward-pre-Hook: haelt ein eingefrorenes BatchNorm im eval-Modus, auch nach model.train()."""
    if module.training:
        module.eval()


def apply_trainable_groups(model: torch.nn.Module, spec: str) -> dict:
    """Friert jeden Parameter ein, dessen Name zu keinem Namensanfang aus `spec` gehoert.
    Wirft ValueError bei ungueltiger Liste, bei einem Namensanfang ohne Treffer und wenn nichts
    eingefroren wuerde. Rueckgabe: Zusammenfassung fuer das Manifest."""
    err = trainable_groups_config_error(spec)
    if err is not None or spec is None:
        raise ValueError(err or "spec None: nichts anzuwenden")
    groups = parse_groups(spec)
    counts = {g: 0 for g in groups}
    trainable = frozen = 0
    for name, p in model.named_parameters():
        hit = [g for g in groups if _matches(name, g)]
        for g in hit:
            counts[g] += p.numel()
        if hit:
            trainable += p.numel()
        else:
            p.requires_grad_(False)
            frozen += p.numel()
    empty = [g for g, n in counts.items() if n == 0]
    if empty:
        raise ValueError(f"--trainable-groups: kein Parameter beginnt mit {empty} "
                         f"(Gruppen im Netz: {sorted({n.split('.')[0] for n, _ in model.named_parameters()})}).")
    if frozen == 0:
        raise ValueError(f"--trainable-groups {spec!r} friert nichts ein.")
    frozen_bn = []
    for mname, m in model.named_modules():
        if isinstance(m, _BatchNorm) and not any(_matches(mname, g) for g in groups):
            if not getattr(m, _HOOK_MARK, False):
                m.register_forward_pre_hook(_force_eval)
                setattr(m, _HOOK_MARK, True)
            m.eval()
            frozen_bn.append(mname)
    return {"trainable_params": trainable, "frozen_params": frozen, "groups": counts,
            "frozen_batchnorm": frozen_bn}
