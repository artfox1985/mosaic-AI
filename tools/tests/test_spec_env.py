"""Waechter fuer die EINE Spec-Feld-Abbildung (Durchsicht 2026-09-21, par.8h Fund 6).

Anlass: die Abbildung Spec-Feld -> Env-Knopf stand zweimal wortgleich im Baum
(`server.py`, `tools/claude_play.py`), `tools/oracle_metrics.py` bezog sie ueber
einen Import aus `claude_play` -- und alle drei lagen ZWOELF Felder hinter
`net_mcts.rs::KNOWN_FIELDS`. Fuenf davon sind echte Suchknoepfe mit eigenem
Env-Namen (K6, Mondstapel-Skalierung, Rundenuebergang, Tiling-Stichentscheid).

Registriert wurde keine falsche Zahl: die neun A/B-Specs, die diese Felder
tragen, liefen ausnahmslos ueber `paired_gating`, also ueber den RUST-Leser, der
alle Felder kennt. Gefaehrlich war es fuer `oracle_metrics`, das A/B als zwei
Laeufe mit verschiedenen `--spec`-Dateien faehrt: ein nicht abgebildetes Feld
haette dort zwei IDENTISCHE Arme ergeben, ohne dass die Zahlen es zeigen.

**Der zentrale Test ist `test_every_known_field_is_decided`.** Er liest
`KNOWN_FIELDS` aus dem Rust-Code und verlangt fuer jedes Feld eine ENTSCHEIDUNG:
abgebildet oder ausdruecklich begruendet nicht abgebildet. Damit kann die Liste
nicht mehr still auseinanderlaufen -- genau das ist zwoelfmal passiert.

Bezeichner englisch (CLAUDE.md 2026-08-24), Inhaltssprache deutsch.
"""

import pathlib
import re
import sys
import unittest

_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))

from spec_env import (  # noqa: E402
    OLDER_WHEEL_ENV,
    REMOVED_ENVELOPE_WEIGHTS,
    REMOVED_FIELDS,
    REMOVED_ROUND_TRANSITION_LEAF_FIELD,
    REMOVED_SEARCH_WEIGHTS,
    REMOVED_UNREAD_FIELDS,
    SPEC_TO_ENV,
    UNMAPPED_ON_PURPOSE,
    apply_spec_env,
    env_text,
)

_NET_MCTS = _ROOT / "engine" / "src" / "net_mcts" / "search_config.rs"  # SearchConfig::from_spec_file
_KNOB_REGISTRY = _ROOT / "engine" / "src" / "knob_registry.rs"


def known_fields() -> list[str]:
    """`KNOWN_FIELDS` aus dem Rust-Quelltext -- die einzige Wahrheit darueber,
    welche Felder eine Spec tragen darf (`net_mcts.rs` weist alle anderen ab)."""
    text = _NET_MCTS.read_text(encoding="utf-8")
    m = re.search(r"const KNOWN_FIELDS: &\[&str\] = &\[(.*?)\];", text, re.S)
    assert m, "KNOWN_FIELDS nicht gefunden -- hat sich net_mcts.rs geaendert?"
    return re.findall(r'"([a-z0-9_]+)"', m.group(1))


class TheMappingTracksTheRustContract(unittest.TestCase):
    def test_every_known_field_is_decided(self):
        """DER Test: jedes Spec-Feld ist abgebildet ODER begruendet ausgenommen."""
        # Ohne diese Lesestelle waeren alle Tests dieser Klasse leere Behauptungen.
        self.assertGreater(len(known_fields()), 20, "KNOWN_FIELDS nicht lesbar")
        undecided = [f for f in known_fields()
                     if f not in SPEC_TO_ENV and f not in UNMAPPED_ON_PURPOSE]
        self.assertEqual(undecided, [], (
            "Spec-Felder ohne Entscheidung: entweder in SPEC_TO_ENV aufnehmen "
            "oder in UNMAPPED_ON_PURPOSE mit Grund eintragen (spec_env.py)."
        ))

    def test_mapping_invents_no_fields(self):
        """Die andere Richtung: ein Env-Knopf fuer ein Feld, das Rust abweist,
        waere eine Spec, die gar nicht ladbar ist."""
        invented = sorted(set(SPEC_TO_ENV) - set(known_fields()))
        self.assertEqual(invented, [])

    def test_older_wheel_fields_are_gone_from_the_live_engine(self):
        self.assertEqual(sorted(set(OLDER_WHEEL_ENV) & set(known_fields())), [])
        self.assertEqual(sorted(set(OLDER_WHEEL_ENV) & set(SPEC_TO_ENV)), [])

    def test_exceptions_are_real_fields(self):
        """Eine Ausnahme fuer ein Feld, das es nicht gibt, ist toter Text."""
        invented = sorted(set(UNMAPPED_ON_PURPOSE) - set(known_fields()))
        self.assertEqual(invented, [])

    def test_env_names_exist_in_the_knob_registry(self):
        """Ein Env-Name mit Tippfehler setzt eine Variable, die niemand liest."""
        registry = _KNOB_REGISTRY.read_text(encoding="utf-8")
        missing = sorted(e for e in SPEC_TO_ENV.values() if f'"{e}"' not in registry)
        self.assertEqual(missing, [])


class EnvText(unittest.TestCase):
    def test_a_list_becomes_comma_separated(self):
        self.assertEqual(env_text([1.0, 0.92, 0.0]), "1.0,0.92,0.0")


class ApplySpecEnv(unittest.TestCase):
    def test_sets_mapped_fields(self):
        env = {}
        report = apply_spec_env({"floor_shaping_w": 20.0}, environ=env)
        self.assertEqual(env["MOSAIC_FLOOR_SHAPING_W"], "20.0")
        self.assertEqual(report["gesetzt"], ["MOSAIC_FLOOR_SHAPING_W=20.0"])

    def test_unmapped_fields_are_reported_apart(self):
        """(Fall, Spec, erwartete `unbekannt`-Liste, erwartete Namen in `uebergangen`).
        Der Fall, der still war: ein Feld ohne Knopf wirkt nicht -- `unbekannt` ist
        laut, eine begruendete Ausnahme steht getrennt in `uebergangen`."""
        cases = [
            ("deliberate_exception", {"heuristik_variante": "hv1"}, [], ["heuristik_variante"]),
            ("unknown_field", {"erfundenes_feld": 1}, ["erfundenes_feld"], []),
        ]
        for case, spec, want_unknown, want_skipped in cases:
            with self.subTest(case=case):
                report = apply_spec_env(spec, environ={})
                self.assertEqual(report["unbekannt"], want_unknown)
                self.assertEqual(len(report["uebergangen"]), len(want_skipped))
                for name, entry in zip(want_skipped, report["uebergangen"]):
                    self.assertIn(name, entry)

    def test_removed_envelope_is_harmless_at_weight_zero_and_an_error_otherwise(self):
        """Bestehende Specs tragen die Felder weiter: bei Gewicht 0 setzen sie nichts, sonst laeuft kein Arm still ohne."""
        zero = {k: 0.0 for k in REMOVED_ENVELOPE_WEIGHTS} | {"envelope_hull_form": 2, "special_row6_w": 1.0}
        env = {}
        report = apply_spec_env(zero, environ=env)
        self.assertEqual((env, report["gesetzt"], report["unbekannt"]), ({}, [], []))
        self.assertEqual(len(report["uebergangen"]), len(zero))
        for field in REMOVED_ENVELOPE_WEIGHTS:
            with self.subTest(field=field), self.assertRaises(ValueError):
                apply_spec_env(zero | {field: 0.5}, environ={})

    def test_removed_search_fields_are_harmless_and_active_weights_are_an_error(self):
        """Felder ohne Wirkung setzen nichts, mit jedem Wert; ausgebaute Gewichte laden nur mit 0."""
        spec = {k: 1 for k in REMOVED_UNREAD_FIELDS} | {k: 0 for k in REMOVED_SEARCH_WEIGHTS}
        env = {}
        report = apply_spec_env(spec, environ=env)
        self.assertEqual((env, report["gesetzt"], report["unbekannt"]), ({}, [], []))
        self.assertEqual(len(report["uebergangen"]), len(spec))
        for field in REMOVED_SEARCH_WEIGHTS:
            with self.subTest(field=field), self.assertRaises(ValueError):
                apply_spec_env({field: 0.25}, environ={})

    def test_existing_environment_against_the_spec(self):
        """(Fall, Kwargs, erwarteter Wert in der Umgebung, erwartete Meldung `gesetzt`,
        erwartete Zahl `ueberstimmt`; None = nicht geprueft). Mit `respect_existing`
        sticht ein selbst gesetzter Knopf die Spec (so macht es die GUI); ohne ist die
        Spec die Quelle (so brauchen es die Werkzeuge, die je Lauf EINE Spec fahren)."""
        cases = [
            ("existing_environment_wins_when_asked", {"respect_existing": True}, "99", [], 1),
            ("spec_wins_by_default", {}, "20.0", None, None),
        ]
        for case, kwargs, want_value, want_set, want_overruled in cases:
            with self.subTest(case=case):
                env = {"MOSAIC_FLOOR_SHAPING_W": "99"}
                report = apply_spec_env({"floor_shaping_w": 20.0}, environ=env, **kwargs)
                self.assertEqual(env["MOSAIC_FLOOR_SHAPING_W"], want_value)
                if want_set is not None:
                    self.assertEqual(report["gesetzt"], want_set)
                if want_overruled is not None:
                    self.assertEqual(len(report["ueberstimmt"]), want_overruled)


class TheNineAbSpecsInTheTreeAreFullyMapped(unittest.TestCase):
    """Die Probe aufs Exempel: genau diese Dateien haetten zwei gleiche Arme
    ergeben, waere eine von ihnen durch `oracle_metrics` gelaufen."""

    def test_no_ab_spec_carries_an_unmapped_field(self):
        import json
        affected = {}
        for p in sorted((_ROOT / "models").glob("*.spec.json")):
            try:
                spec = json.loads(p.read_text(encoding="utf-8"))
            except (OSError, ValueError):
                continue
            if not isinstance(spec, dict):
                continue
            undecided = [k for k in spec
                         if k not in SPEC_TO_ENV and k not in UNMAPPED_ON_PURPOSE and k not in REMOVED_FIELDS
                         and k not in OLDER_WHEEL_ENV]
            if undecided:
                affected[p.name] = undecided
        self.assertEqual(affected, {})
