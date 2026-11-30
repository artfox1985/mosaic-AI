# -*- coding: utf-8 -*-
"""Prueft ein eingefrorenes Heuristik-Artefakt gegen seine Golden Probe.

Die Probe ist ein SELF-PLAY-Lauf (siehe `tools/freeze_heuristic.py`): das
Rezept steht im Manifest, der Lauf wird wiederholt und RECORD FUER RECORD
verglichen. Damit deckt die Pruefung Drafting, Tiling und Runde 5 ab -- nicht
nur die Drafting-Entscheidung wie die Welle-3-Probe der Netz-Champions.

ZWEI PRUEFMODI, und der Unterschied ist wichtig:

  (Default) mit dem AKTUELLEN Interpreter/Wheel
      Beantwortet: "erzeugt der heutige Stand noch dasselbe wie das Artefakt?"
      Das ist die Drift-Frage. Rot heisst nicht, dass das Artefakt kaputt ist,
      sondern dass der heutige Code sich davon entfernt hat.

  --venv  mit dem Wheel AUS dem Artefakt (eigene venv)
      Beantwortet: "spielt das Artefakt noch so, wie es eingefroren wurde?"
      Das ist die Konservierungs-Frage. Rot heisst: Umgebungsdrift (ORT, DLL,
      Interpreter) -- das Artefakt selbst ist unbrauchbar geworden.

Beide sind nuetzlich, aber sie beantworten NICHT dasselbe, und ein Bericht,
der sie vermengt, ist wertlos.

Verglichen wird ueber `corpus_io`, nicht auf Dateibytes: Korpusdateien werden
komprimiert geschrieben, und ein Byte-Diff meldete Unterschiede, die nichts
mit dem Verhalten zu tun haben. `game_id` traegt einen Zeitstempel und ist
ausgenommen (siehe `generator_repro_probe.IDENTITAETS_FELDER`).

Aufruf:
    python -X utf8 -u tools/verify_frozen_heuristic.py \\
        --artifact-dir models/frozen_heuristics/hv1_anchor
    python -X utf8 -u tools/verify_frozen_heuristic.py \\
        --artifact-dir models/frozen_heuristics/hv1_anchor --venv
"""
import argparse
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time

_ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

from corpus_io import load_records  # noqa: E402
from frozen_name_dialect import to_artifact_dialect  # noqa: E402
from generator_repro_probe import _first_divergence  # noqa: E402


def _venv_python(artifact: pathlib.Path) -> pathlib.Path:
    """Pfad zum Interpreter der Artefakt-venv (Windows- und POSIX-Form)."""
    for rel in ("venv/Scripts/python.exe", "venv/bin/python"):
        p = artifact / rel
        if p.exists():
            return p
    raise SystemExit(
        f"Keine venv in {artifact}. Mit --build-venv anlegen -- sie wird bewusst NICHT "
        "versioniert (33 MB, maschinenspezifische Pfade, aus dem Wheel neu herstellbar).")


def _build_venv(artifact: pathlib.Path) -> pathlib.Path:
    wheels = sorted(artifact.glob("*.whl"))
    if len(wheels) != 1:
        raise SystemExit(f"Erwarte GENAU ein Wheel in {artifact}, gefunden: {len(wheels)}")
    venv = artifact / "venv"
    if venv.exists():
        shutil.rmtree(venv)
    print(f"venv anlegen ...", flush=True)
    subprocess.run([sys.executable, "-m", "venv", str(venv)], check=True)
    py = _venv_python(artifact)
    print(f"Wheel installieren: {wheels[0].name}", flush=True)
    subprocess.run([str(py), "-m", "pip", "install", "--quiet", "--no-deps", str(wheels[0])],
                   check=True)
    # Der Self-Play-Treiber braucht mehr als das Wheel.
    subprocess.run([str(py), "-m", "pip", "install", "--quiet", "numpy"], check=True)
    return py


def _is_start_record(rec: dict) -> bool:
    return any((pe.get("action") or {}).get("is_start") for pe in rec.get("policy") or [])


def upgrade_start_records_k1(records: list) -> int:
    """Rechnet Start-Records einer Probe aus der Zeit VOR K1 ins heutige Format um.

    K1 (`evaluations/PREREG_entity_search_generations.md` par.3, 2026-11-30): die
    erste Startplatte setzt der Nicht-Startspieler; sein Record traegt seitdem
    `player` = Setzender und den Zustand aus seiner Sicht
    (`state.current_player` = Setzender). Vorher trugen BEIDE Start-Records einer
    Partie den Startspieler. Erkennung des Altformats: die ersten zwei
    Start-Records einer Partie (gleiche `game_id`) haben denselben `player`.
    Dann wird im ersten `player` und `state.current_player` auf den anderen
    Spieler gesetzt. Die Zuege selbst bleiben unberuehrt; alles andere wird
    weiter streng verglichen. Nur im Drift-Modus anwenden: im --venv-Modus
    schreibt das Artefakt-Wheel selbst noch das Altformat. Rueckgabe: Zahl der
    umgerechneten Records.
    """
    first_by_game: dict = {}
    pairs = []
    for i, rec in enumerate(records):
        if not _is_start_record(rec):
            continue
        gid = rec.get("game_id")
        if gid not in first_by_game:
            first_by_game[gid] = i
        elif first_by_game[gid] is not None:
            pairs.append((first_by_game[gid], i))
            first_by_game[gid] = None
    n = 0
    for i, j in pairs:
        a, b = records[i], records[j]
        if a.get("player") is not None and a.get("player") == b.get("player"):
            placer = 1 - int(a["player"])
            a["player"] = placer
            a["state"]["current_player"] = placer
            n += 1
    return n


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--artifact-dir", required=True)
    ap.add_argument("--venv", action="store_true",
                    help="mit dem Wheel AUS dem Artefakt pruefen (Konservierungs-Frage)")
    ap.add_argument("--build-venv", action="store_true",
                    help="die venv vorher neu anlegen (impliziert --venv)")
    ap.add_argument("--out", default=None)
    a = ap.parse_args()

    artifact = pathlib.Path(a.artifact_dir)
    manifest = json.loads((artifact / "manifest.json").read_text(encoding="utf-8"))
    recipe = manifest["golden_probe"]["rezept"]
    spec = json.loads((artifact / "spec.json").read_text(encoding="utf-8"))

    # Die Variante kommt aus der SPEC des Artefakts, nicht aus dem Aufruf.
    # Genau das ist der Punkt der Kapselung -- und der Fehler vom 2026-08-26
    # (Rezept dokumentiert, Aufruf hat es nicht mitgenommen) kann hier nicht
    # mehr passieren. Gegenprobe trotzdem, weil zwei Quellen zwei Wahrheiten
    # sind: Spec und Rezept muessen uebereinstimmen.
    if spec["heuristik_variante"] != recipe["heuristik_variante"]:
        raise SystemExit(
            f"Artefakt widerspruechlich: spec.json sagt "
            f"'{spec['heuristik_variante']}', das Probe-Rezept sagt "
            f"'{recipe['heuristik_variante']}'. Kein Lauf, bis das geklaert ist.")

    if a.build_venv:
        py = _build_venv(artifact)
        a.venv = True
    elif a.venv:
        py = _venv_python(artifact)
    else:
        py = pathlib.Path(sys.executable)
    run_mode = "Artefakt-venv (Konservierung)" if a.venv else "aktueller Interpreter (Drift)"
    print(f"Pruefmodus: {run_mode}\n  Interpreter: {py}", flush=True)

    # NAMENS-DIALEKT (Umbenennung 2026-08-28, tools/frozen_name_dialect.py):
    # im venv-Modus laeuft das MITGELIEFERTE Wheel des Artefakts. Kennt es die
    # neuen Namen noch nicht (Manifest ohne `name_dialect: "hv"`), wird der
    # kanonische Name genau hier, an der Prozessgrenze, zurueckuebersetzt --
    # EINMAL und deterministisch, kein stiller zweiter Versuch.
    # Im Drift-Modus laeuft das AKTUELLE Wheel, und das kennt nur die neuen
    # Namen; der kanonische geht also unveraendert hinein.
    canonical_variant = spec["heuristik_variante"]
    variant_on_the_wire = (to_artifact_dialect(canonical_variant, manifest)
                           if a.venv else canonical_variant)
    if variant_on_the_wire != canonical_variant:
        print(f"  Namens-Dialekt: {canonical_variant!r} -> {variant_on_the_wire!r} "
              "(Wheel vor der Umbenennung)", flush=True)

    t0 = time.monotonic()
    with tempfile.TemporaryDirectory(prefix="frozen_verify_") as tmp:
        cmd = [str(py), "-X", "utf8", "-u", str(_ROOT / "self_play.py"),
               "--mode", recipe["mode"], "--games", str(recipe["games"]),
               "--sims", str(recipe["sims"]), "--version", recipe["version"],
               "--threads", str(recipe["threads"]), "--chunk", str(recipe["chunk"]),
               "--per-file", str(recipe["per_file"]), "--seed", str(recipe["seed"]),
               "--c-puct", str(recipe["c_puct"]),
               "--tau-argmax-from-move", str(recipe["tau_argmax_from_move"]),
               "--heuristik-variante", variant_on_the_wire]
        if recipe.get("model"):
            cmd += ["--model", str(artifact / recipe["model"])]
        env = dict(os.environ, MOSAIC_DATA_DIR=tmp)
        r = subprocess.run(cmd, cwd=str(_ROOT), env=env, text=True, encoding="utf-8",
                           capture_output=True)
        if r.returncode != 0:
            print(r.stdout[-2000:], file=sys.stderr)
            print(r.stderr[-2000:], file=sys.stderr)
            raise SystemExit(f"Wiederholungslauf fehlgeschlagen (Code {r.returncode}).")

        new = sorted(pathlib.Path(tmp).glob("*.pkl"))
        ref = sorted((artifact / "golden_probe").glob("*.pkl"))
        if len(new) != len(ref):
            raise SystemExit(f"Dateizahl verschieden: Probe {len(ref)}, Lauf {len(new)}.")

        findings, all_same = [], True
        for rf, nf in zip(ref, new):
            ra, rb = load_records(rf), load_records(nf)
            # Nutzer-Entscheid 2026-11-30 (K1, "Altformat umrechnen"): die Probe stammt
            # von vor K1; ihre Start-Records werden ins heutige Format umgerechnet und
            # danach streng verglichen. Nicht im --venv-Modus (Altformat-Wheel).
            upgraded = 0 if a.venv else upgrade_start_records_k1(ra)
            if upgraded:
                print(f"    K1: {upgraded} Start-Records der Probe ins heutige Format umgerechnet",
                      flush=True)
            # Nutzer-Entscheid 2026-09-13 ("Vorschlag d umsetzen"): der Vergleich ist
            # aufwaerts-tolerant. Felder, die der NEUE Lauf zusaetzlich schreibt und
            # die der eingefrorenen Probe fehlen, sind ein additiver Zuwachs und
            # kippen die Pruefung nicht mehr -- sie werden hier aber NAMENTLICH
            # protokolliert, damit der Zuwachs nie still bleibt. Ein fehlendes oder
            # inhaltlich geaendertes Feld bleibt ROT.
            added = []
            div = _first_divergence(ra, rb, added=added)
            same = div is None and len(ra) == len(rb)
            all_same &= same
            added_fields = sorted(set(added))
            findings.append({"probe": rf.name, "schritte": len(ra), "identisch": same,
                            "erste_abweichung": None if div is None else
                            {"schritt": div[0], "feld": div[1]},
                            "k1_start_records_umgerechnet": upgraded,
                            "additive_felder_im_neuen_lauf": added_fields})
            print(f"  {'IDENTISCH ' if same else 'ABWEICHUNG'} {rf.name}  {len(ra)} Schritte",
                  flush=True)
            if added_fields:
                print(f"    additiv hinzugekommen (ignoriert, nicht ROT): {', '.join(added_fields)}",
                      flush=True)

    out = {
        "artefakt": str(artifact).replace("\\", "/"),
        "variante": spec["heuristik_variante"],
        "name_dialect": manifest.get("name_dialect", "legacy"),
        "modus": run_mode,
        "verdikt": "GRUEN" if all_same else "ROT",
        "dateien": findings,
        "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1), "cpu_s": None,
                     "threads": recipe["threads"], "s_je_partie": None},
    }
    target = pathlib.Path(a.out or f"evaluations/artifacts/frozen_verify_{artifact.name}.json")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8", newline="\n")

    print(f"\n{out['verdikt']}: {sum(b['identisch'] for b in findings)}/{len(findings)} Dateien "
          f"Feld fuer Feld gleich ({run_mode})")
    print(f"Artefakt: {target}")
    return 0 if all_same else 1


if __name__ == "__main__":
    raise SystemExit(main())
