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
    "margin-value-subsample-unit": "g2-b31: per _cli_args nur bei --value-head margin und != row (Manifeste der Bestandslaeufe bleiben unveraendert)",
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

    def test_exception_targets_exist(self):
        keys = manifest_keys(self.text)
        for flag, reason in EXCEPTIONS.items():
            m = re.search(r"Schluessel '([a-z_]+)'", reason)
            if m:
                self.assertIn(m.group(1), keys, f"{flag}: Zielschluessel '{m.group(1)}' fehlt in _cli_args")

    def test_loss_weighting_written_when_set(self):
        """par.4k: --loss-weighting steht nicht im Dict-Literal, sondern wird bei != fixed
        nachgetragen (Muster margin-value-subsample-q-by-round)."""
        self.assertIn('if loss_weighting != "fixed":\n        _cli_args["loss_weighting"] = loss_weighting',
                      self.text)

    def test_margin_round_blocks_written_when_set(self):
        """par.4k A1/A2: --margin-round-blocks wird bei != none nachgetragen (Muster loss-weighting)."""
        self.assertIn('if margin_round_blocks != "none":\n'
                      '        _cli_args["margin_round_blocks"] = margin_round_blocks',
                      self.text)

    def test_role_weights_and_subsample_unit_written_when_set(self):
        """Rollengewichte und Stichproben-Einheit (g2-b31..b35): nur abweichend vom Default
        im Manifest, im Fingerabdruck und (Einheit) im Checkpoint-Feld."""
        for snippet in (
                'if float(policy_weight) != 1.0:\n        _cli_args["policy_weight"] = float(policy_weight)',
                'if opp_points_weight is not None:\n        _cli_args["opp_points_weight"] = float(opp_points_weight)',
                'if margin_value_subsample_unit != "row":\n'
                '            _cli_args["margin_value_subsample_unit"] = margin_value_subsample_unit',
                '_resume_fingerprint["policy_weight"] = float(policy_weight)',
                '_resume_fingerprint["opp_points_weight"] = float(opp_points_weight)',
                '_resume_fingerprint["margin_value_subsample_unit"] = margin_value_subsample_unit',
                'checkpoint["margin_dist"]["value_subsample_unit"] = margin_value_subsample_unit'):
            self.assertIn(snippet, self.text)

    def test_towers_written_when_set(self):
        """g2-b35: Bauform und Phase nur bei towers in Manifest, Fingerabdruck und Checkpoint."""
        for snippet in (
                'if towers:\n        _cli_args["entity_architecture"] = entity_architecture\n'
                '        _cli_args["towers_phase"] = int(towers_phase)',
                '_resume_fingerprint["entity_architecture"] = entity_architecture',
                '_resume_fingerprint["towers_phase"] = int(towers_phase)',
                'checkpoint["entity_architecture"] = entity_architecture',
                'checkpoint["towers_phase"] = int(towers_phase)',
                'entity_architecture=args.entity_architecture, towers_phase=args.towers_phase'):
            self.assertIn(snippet, self.text)

    def test_towers_value_width_and_init_written(self):
        """par.5b: wirksame Breite der Wert-Fusion und Start des Wert-Turms bei towers in
        Manifest, Fingerabdruck, Epochen- und End-Checkpoint; Weitergabe aus argparse."""
        for snippet in (
                '_cli_args["towers_value_width"] = _towers_value_width_eff',
                '_cli_args["towers_value_init"] = towers_value_init',
                '_resume_fingerprint["towers_value_width"] = _towers_value_width_eff',
                '_resume_fingerprint["towers_value_init"] = towers_value_init',
                'VALUE_WIDTH_FIELD: int(model.value_width), "towers_value_init": towers_value_init',
                'checkpoint[VALUE_WIDTH_FIELD] = int(model.value_width)',
                'checkpoint["towers_value_init"] = towers_value_init',
                'towers_value_width=args.towers_value_width, towers_value_init=args.towers_value_init'):
            self.assertIn(snippet, self.text)

    def test_towers_value_head_hidden_written_only_when_set(self):
        """g2-b11 (par.5b): der Knopf erscheint in Manifest und Fingerabdruck NUR, wenn gesetzt
        (Default None = Bestand: Manifest und Resume-Fingerabdruck von g2-b35..b38 bitgleich),
        und kommt aus argparse in train()."""
        for snippet in (
                '        if towers_value_head_hidden is not None:\n'
                '            _cli_args["towers_value_head_hidden"] = int(towers_value_head_hidden)',
                '        if towers_value_head_hidden is not None:\n'
                '            _resume_fingerprint["towers_value_head_hidden"] = int(towers_value_head_hidden)',
                'towers_value_head_hidden=args.towers_value_head_hidden',
                'towers_value_init="copy", towers_value_head_hidden=None,'):
            self.assertIn(snippet, self.text)
        # Keine unbedingte Zuweisung (sie aenderte Manifest/Fingerabdruck laufender Arme).
        self.assertEqual(self.text.count('_cli_args["towers_value_head_hidden"]'), 1)
        self.assertEqual(self.text.count('_resume_fingerprint["towers_value_head_hidden"]'), 1)
        # Kein Checkpoint-Feld: die Breite steht nur in den Gewichten.
        self.assertNotIn('checkpoint["towers_value_head_hidden"]', self.text)

    def test_followup_knobs_written_only_when_set(self):
        """par.5c-par.5e: die Folgearm-Knoepfe gehen nur gesetzt in Manifest, Fingerabdruck und
        Checkpoint (ein leeres Dict laesst alle drei bitgleich zum Bestand)."""
        for snippet in ('_cli_args.update(_followup_knobs)',
                        '_resume_fingerprint.update(_followup_knobs)',
                        'if _followup_knobs:\n',
                        '_followup_knobs = {}\n'):
            self.assertIn(snippet, self.text)

    def test_lr_schedule_start_epoch_written_only_when_set(self):
        """g2-b82/g2-b83 Stufe 2: der Versatz geht nur bei K > 0 in die Folgearm-Knoepfe
        (K = 0: Manifest, Fingerabdruck und Checkpoint bitgleich zum Bestand)."""
        self.assertIn('    if lr_schedule_start_epoch:\n'
                      '        _followup_knobs["lr_schedule_start_epoch"] = lr_start_epoch_knob_value(lr_schedule_start_epoch)',
                      self.text)
        self.assertEqual(self.text.count('_followup_knobs["lr_schedule_start_epoch"]'), 1)

    def test_margin_form_teacher_scope_written_only_when_full(self):
        """par.5b (ENTSCHEID 2026-12-08): der Geltungsbereich geht nur bei != form in die
        Folgearm-Knoepfe (form: Manifest, Fingerabdruck und Checkpoint bitgleich zum Bestand)."""
        self.assertIn('        if margin_form_teacher_scope != "form":\n'
                      '            _followup_knobs["margin_form_teacher_scope"] = margin_form_teacher_scope',
                      self.text)
        self.assertEqual(self.text.count('_followup_knobs["margin_form_teacher_scope"]'), 1)
        self.assertIn('margin_form_teacher_scope=args.margin_form_teacher_scope', self.text)

    def test_opp_points_head_with_towers_adds_no_new_manifest_key(self):
        """g2-b39 benutzt das vorhandene --opp-points-head (Manifest-Schluessel immer im Literal,
        Fingerabdruck nur bei True); fuer g2-b35..b38 (False) aendert sich nichts."""
        self.assertIn('"opp_points_head": opp_points_head,', self.text)
        self.assertIn('("opp_points_head", bool(opp_points_head), False),', self.text)


if __name__ == "__main__":
    unittest.main()
