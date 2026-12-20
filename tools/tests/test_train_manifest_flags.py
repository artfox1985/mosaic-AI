# -*- coding: utf-8 -*-
"""Jedes argparse-Flag von train.py mit Verhaltenswirkung landet im Manifest (`_cli_args`).

Anlass (Audit 2026-09-06): `_cli_args` in train.py ist eine HAND-gepflegte Auswahl
(train.py, Kommentar "ein neues Flag MUSS hier eingetragen werden"); acht
Verhaltens-Flags fehlten, darunter --wdl-label-smooth und --no-head-warmstart.
Ein fehlendes Flag ist ein stiller Default im Lauf-Manifest (CLAUDE.md, Regel
"Lauf-Manifest gegen Referenz"). Dieser Test haelt die argparse-Flags gegen die
Schluessel des Dicts; Ausnahmen stehen NAMENTLICH mit Grund in EXCEPTIONS.

Rein textnah (Regex ueber train.py), kein Import von train.py, kein Wheel, kein
Korpus -- pre-commit-tauglich (< 50 ms).
"""
from __future__ import annotations

import re
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
TRAIN = REPO / "train.py"

# Flag -> Grund, warum es NICHT als eigener Manifest-Schluessel erscheinen muss.
EXCEPTIONS = {
    "no-early-stop": "Negation von early_stop (Schluessel 'early_stop')",
    "no-plot": "Negation von show_plot (Schluessel 'show_plot')",
    "no-snapshot": "Negation von snapshot (Schluessel 'snapshot')",
    "no-epoch-checkpoint": "Negation von epoch_checkpoint (Schluessel 'epoch_checkpoint')",
    "no-head-warmstart": "Negation von head_warmstart (Schluessel 'head_warmstart')",
    "resume": "Prozess-Schalter; das Manifest traegt die Fortsetzung im Block 'fortsetzung'",
    "margin-target": "Ast M: nur bei --value-head margin per _cli_args.update ins Manifest (train.py), damit Manifeste ohne Margin-Kopf unveraendert bleiben",
    "margin-leaf-mode": "Ast M: wie margin-target, per _cli_args.update nur bei --value-head margin",
    "margin-value-subsample-q": "M1c: wie margin-target, per _cli_args.update nur bei --value-head margin",
    "margin-value-subsample-q-by-round": "q je Runde: per _cli_args nur bei --value-head margin und gesetzt",
    "margin-form-sigma": "g2-b47 (par.5d): per _cli_args nur bei --value-head margin und gesetzt",
    "margin-form-sigma-by-round": "g2-b47 (par.5d): per _cli_args nur bei --value-head margin und gesetzt",
    "loss-weighting": "par.4k: per _cli_args nur, wenn != fixed (Manifeste der Bestandslaeufe bleiben unveraendert)",
    "margin-round-blocks": "par.4k A1/A2: per _cli_args nur, wenn != none (Manifeste der Bestandslaeufe bleiben unveraendert)",
    "loader-threads": "Lader-Umbau 2026-12-03: per _cli_args nur, wenn gesetzt (Manifeste der Bestandslaeufe bleiben unveraendert)",
    "prefetch-batches": "Lader-Umbau 2026-12-03: per _cli_args nur, wenn > 0 (Manifeste der Bestandslaeufe bleiben unveraendert)",
    "policy-weight": "Tuerme g2-b32/g2-b33: per _cli_args nur, wenn != 1.0 (Manifeste der Bestandslaeufe bleiben unveraendert)",
    "opp-points-weight": "Tuerme/g2-b35: per _cli_args nur, wenn gesetzt (Manifeste der Bestandslaeufe bleiben unveraendert)",
    "entity-architecture": "g2-b35: per _cli_args nur bei towers (Manifeste der Bestandslaeufe bleiben unveraendert)",
    "towers-phase": "g2-b35: wie entity-architecture, per _cli_args nur bei towers",
    "towers-value-width": "g2-b36..b38 (par.5b): per _cli_args nur bei towers, dann immer (wirksame Breite, auch ungesetzt)",
    "towers-value-init": "g2-b36..b38 (par.5b): wie towers-value-width, per _cli_args nur bei towers",
    "towers-value-head-hidden": "g2-b11 (par.5b): per _cli_args nur bei towers UND gesetzt (Manifeste von g2-b35..b38 bleiben unveraendert)",
    "input-rescale-v1":"g2-b13 Weg B: per _cli_args nur, wenn gesetzt (Manifeste der Bestandslaeufe bleiben unveraendert)",
    # Folgearme der Tuerme (par.5c-par.5e): per _cli_args.update(_followup_knobs) nur, wenn gesetzt
    "first-epoch-snapshots": "g2-b42: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "epoch-snapshots": "g2-b81: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "lr-schedule-start-epoch": "g2-b82/g2-b83 Stufe 2: per _cli_args.update(_followup_knobs) nur, wenn > 0",
    "towers-value-base-grad-scale": "g2-b44/g2-b46: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "towers-value-base-lr-scale": "g2-b44: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "towers-freeze-value-tower": "g2-b46: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "towers-value-block": "g2-b45: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "towers-value-head-param": "g2-b51: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "value-head-param": "g3-b09: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "margin-form-teacher": "g2-b49: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "margin-form-teacher-mu": "g2-b49: wie margin-form-teacher",
    "margin-form-teacher-source": "g2-b49: wie margin-form-teacher (mit Lehrer immer, auch 'same')",
    "margin-form-teacher-output": "g2-b49/g2-b62: wie margin-form-teacher (mit Lehrer immer, auch 'main')",
    "margin-form-teacher-scope": "par.5b g2-b82/g2-b83: per _cli_args.update(_followup_knobs) nur, wenn != form",
    "margin-form-search-mu": "g3 Faktor C: per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
    "weight-decay": "g3 Faktor E: per _cli_args.update(_followup_knobs) nur, wenn > 0",
    "entity-row-info": "Schritt B (par.4i-h-8): per _cli_args.update(_followup_knobs) nur, wenn gesetzt",
}


def argparse_flags(text: str) -> list[str]:
    return re.findall(r'add_argument\(\s*"--([a-z0-9\-]+)"', text)


def manifest_keys(text: str) -> set[str]:
    start = text.index("_cli_args = {")
    end = text.index("\n    }\n", start)  # Ende des Dict-Literals
    # Mehrere Schluessel je Zeile sind ueblich ("name": ..., "load": ...); Kommentarzeilen raus.
    body = "\n".join(ln for ln in text[start:end].splitlines() if not ln.lstrip().startswith("#"))
    return set(re.findall(r'"([a-z_0-9]+)":', body))


class TrainManifestFlags(unittest.TestCase):
    def setUp(self):
        self.text = TRAIN.read_text(encoding="utf-8")

    def test_every_flag_is_in_manifest_or_named_exception(self):
        flags = argparse_flags(self.text)
        keys = manifest_keys(self.text)
        self.assertGreater(len(flags), 30, "argparse-Flags nicht gefunden -- Regex pruefen")
        self.assertGreater(len(keys), 30, "_cli_args nicht gefunden -- Anker pruefen")
        missing = [f for f in flags if f.replace("-", "_") not in keys and f not in EXCEPTIONS]
        self.assertEqual(missing, [], f"Flags ohne Manifest-Schluessel (in _cli_args eintragen oder mit Grund in EXCEPTIONS): {missing}")

    def test_exceptions_still_exist_as_flags(self):
        flags = set(argparse_flags(self.text))
        stale = sorted(f for f in EXCEPTIONS if f not in flags)
        self.assertEqual(stale, [], f"EXCEPTIONS nennt Flags, die es nicht mehr gibt: {stale}")

    def test_followup_knobs_written_only_when_set(self):
        """par.5c-par.5e: die Folgearm-Knoepfe gehen nur gesetzt in Manifest, Fingerabdruck und
        Checkpoint (ein leeres Dict laesst alle drei bitgleich zum Bestand)."""
        for snippet in ('_cli_args.update(_followup_knobs)',
                        '_resume_fingerprint.update(_followup_knobs)',
                        'if _followup_knobs:\n',
                        '_followup_knobs = {}\n'):
            self.assertIn(snippet, self.text)


if __name__ == "__main__":
    unittest.main()
