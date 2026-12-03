# -*- coding: utf-8 -*-
"""Praegt einem vorhandenen Fenster-Cache den dateinamenbasierten Schluessel auf und benennt ihn um
(Nutzer 2026-12-03: "wir praegen den schluessel neu", die Caches muessen nicht neu gebaut werden).

Seit dem 2026-12-03 rechnet `corpus_dataset.window_cache_key` die Dateiliste als DATEINAMEN statt als volle
Pfade; derselbe Monolith hatte auf der zweiten Maschine (anderer Ordner) einen anderen Namen. Alle davor
gebauten Caches tragen den alten, pfadbasierten Schluessel und sind unter dem neuen nicht adressierbar.

Anders als `tools/stamp_cache_key.py` GLAUBT dieses Werkzeug der Kommandozeile nicht: es rechnet zuerst den
ALTEN Schluessel aus Dateiliste und Umgebung nach und praegt nur, wenn er mit dem in der Datei hinterlegten
vollen Schluessel uebereinstimmt. Damit ist belegt, dass Liste und Umgebung die des Bau-Laufs sind; der neue
Schluessel unterscheidet sich vom alten nur in der Schreibweise der Dateiliste.

Umgebung: dieselben Cache-Knoepfe wie beim Bau (MOSAIC_CARRIER_MANIFEST, MOSAIC_FEATURES_FROM_RUST, ...),
z.B. aus dem Rezept-env des Trainingslaufs. Ohne --write nur Pruefung und Bericht.

    python -X utf8 tools/migrate_cache_key_to_names.py --cache-file data/.cache_d8f5cca700e7.h5 \\
        --file-list data/window_entity_g2_train.txt --encoder 2d --value-target-variant nortv --write
"""
import argparse
import glob
import os
import pathlib
import sys

_ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "engine" / "py"))


def read_names(list_path):
    names = []
    for line in open(list_path, encoding="utf-8"):
        line = line.strip()
        if line and not line.startswith("#"):
            names.append(os.path.basename(line))
    return names


def candidate_lists(data_dir, names):
    """Dateilisten in den Schreibweisen, mit denen die Aufrufer den alten Schluessel gebildet haben:
    train.py (glob ueber os.path.join) und die Sonden (glob ueber pathlib)."""
    wanted = set(names)
    out = []
    for pattern in (os.path.join(data_dir, "*.pkl"), str(pathlib.Path(data_dir) / "*.pkl")):
        files = sorted(f for f in glob.glob(pattern) if os.path.basename(f) in wanted)
        if files not in out:
            out.append(files)
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--cache-file", required=True)
    ap.add_argument("--file-list", required=True, help="Dateiliste, ueber die der Cache gebaut wurde")
    ap.add_argument("--encoder", default="flat", choices=["flat", "2d"])
    ap.add_argument("--value-target-variant", default="default")
    ap.add_argument("--conjunction-head", action="store_true")
    ap.add_argument("--write", action="store_true", help="aufpraegen und umbenennen (sonst nur pruefen)")
    args = ap.parse_args()

    import h5py
    import corpus_dataset as cd
    from config import DATA_DIR

    names = read_names(args.file_list)
    with h5py.File(args.cache_file, "r") as hf:
        stored_full = hf.attrs.get(cd.CACHE_KEY_FULL_ATTR)
        stored_n = hf.attrs.get("mosaic_files_n")
    if stored_full is None:
        raise SystemExit(f"ABBRUCH: {args.cache_file} traegt keinen vollen Schluessel")
    stored_full = stored_full.decode() if isinstance(stored_full, bytes) else str(stored_full)

    kw = dict(value_target_variant=args.value_target_variant, encoder=args.encoder,
              conjunction_head=args.conjunction_head)
    legacy = None
    for files in candidate_lists(str(DATA_DIR), names):
        if len(files) != len(names):
            raise SystemExit(f"ABBRUCH: {len(names) - len(files)} Dateien der Liste fehlen in {DATA_DIR}")
        wk_old = cd.window_cache_key(str(DATA_DIR), files, _legacy_full_paths=True, **kw)
        if wk_old.key_full == stored_full:
            legacy = files
            break
    if legacy is None:
        raise SystemExit(f"ABBRUCH: alter Schluessel nicht reproduzierbar (Datei {stored_full[:12]}, "
                         f"{stored_n} Dateien); Liste oder Umgebung weichen vom Bau-Lauf ab")
    wk_new = cd.window_cache_key(str(DATA_DIR), legacy, **kw)
    target = os.path.join(os.path.dirname(os.path.abspath(args.cache_file)), f".cache_{wk_new.key}.h5")
    print(f"alter Schluessel {stored_full[:12]} bestaetigt ({len(legacy)} Dateien) -> neu {wk_new.key}")
    print(f"Ziel: {target}")
    if os.path.exists(target):
        raise SystemExit(f"ABBRUCH: {target} existiert schon")
    if not args.write:
        print("nur Pruefung (--write fehlt), nichts geaendert")
        return 0
    with h5py.File(args.cache_file, "r+") as hf:
        hf.attrs[cd.CACHE_KEY_ATTR] = wk_new.key
        hf.attrs[cd.CACHE_KEY_FULL_ATTR] = wk_new.key_full
        hf.attrs["mosaic_cache_key_names_from"] = stored_full
    os.rename(args.cache_file, target)
    print(f"umgepraegt und umbenannt: {target}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
