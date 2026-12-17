# -*- coding: utf-8 -*-
"""Zeilengewicht je Herkunftsdatei (PREREG_entity_net_tiling.md par.4i-h-4 Punkt 3f, Arm g3-b28).

Frage: Zeilen bestimmter Dateien (DAgger-Dateien) sollen im TRAININGS-Split einen festen ANTEIL der
Gewichtssumme tragen, ohne die Dateiliste zu kuerzen (Wiederholung in der Liste bricht
`tools/build_cache_incremental.py` ab: doppelte Eintraege) und ohne Oversampling.

Option in train.py: `--file-weight-share REGEX=ANTEIL` (z.B. `selfplay_g3-b20s1-dagger-r1_=0.2`). Zeilen,
deren Herkunftsdatei (Basename) auf REGEX passt (re.search), bekommen den Faktor k; alle anderen 1. k folgt
aus den ZEILENZAHLEN: n_match Zeilen von n gesamt, Anteil a:

    k * n_match / (k * n_match + (n - n_match)) = a   =>   k = a * (n - n_match) / ((1 - a) * n_match)

Wirkung (Belege in tools/tests/test_file_row_weight.py und im Bericht zum Bau): der Faktor wird in zwei
Zeilengewichte des Trainings-Datensatzes multipliziert, die train.py ohnehin liest:
  * `policy_weights` (pol_w): Policy-Verlust `sum(ce*w)/sum(w)` (engine/py/train_losses.py:342-347);
  * `value_weights` (wird zu `rw`, train_losses.py:351-360): Margin-/Wert-Verlust, Rundenbloecke,
    Punkte- und Gegnerpunkte-Verlust, je als gewichtetes Mittel (Nenner = Gewichtssumme).
Der Moon-Term (add_moon_term) ist ein ungewichtetes Mittel und bleibt unberuehrt.
Validierung bleibt ungewichtet: der Val-Datensatz ist ein eigenes MosaicDataset (train.py), dieses Modul
sieht nur den Trainings-Datensatz.

Herkunftsdatei je Zeile: der zusammengefuegte Cache traegt sie nicht. `tools/build_cache_incremental.py
--merge-out` schreibt daher neben den Cache eine Beilage `<cache>.filerows.json` (Dateinamen in
Merge-Reihenfolge = sortiert, Zeilenzahl je Datei, aus den Datei-Bloecken). Beim Anwenden wird geprueft:
Dateinamen der Beilage == sortierte Basenamen des Trainings-Splits, Summe der Zeilen == len(Datensatz).

Default aus (Option None) heisst: kein Aufruf wirkt, nichts wird gelesen.
"""
from __future__ import annotations

import json
import os
import re

SIDECAR_SUFFIX = ".filerows.json"


def parse_share_spec(spec):
    """`REGEX=ANTEIL` -> (kompilierter Regex, Anteil). Der Anteil steht hinter dem LETZTEN '='."""
    if "=" not in spec:
        raise ValueError(f"--file-weight-share {spec!r}: erwartet REGEX=ANTEIL")
    rx_text, share_text = spec.rsplit("=", 1)
    try:
        share = float(share_text)
    except ValueError:
        raise ValueError(f"--file-weight-share {spec!r}: ANTEIL {share_text!r} ist keine Zahl") from None
    if not (0.0 < share < 1.0):
        raise ValueError(f"--file-weight-share {spec!r}: ANTEIL muss in (0, 1) liegen, nicht {share}")
    if not rx_text:
        raise ValueError(f"--file-weight-share {spec!r}: REGEX ist leer")
    try:
        return re.compile(rx_text), share
    except re.error as e:
        raise ValueError(f"--file-weight-share {spec!r}: REGEX ungueltig ({e})") from None


def file_weight_config_error(spec, cache_file):
    """Vorab-Pruefung VOR dem Datenaufbau: None = in Ordnung (auch ohne Option), sonst Meldung."""
    if spec is None:
        return None
    try:
        parse_share_spec(spec)
    except ValueError as e:
        return str(e)
    if cache_file is None:
        return ("--file-weight-share braucht --cache-file (die Zeilen-je-Datei-Beilage "
                f"`<cache>{SIDECAR_SUFFIX}` gehoert zum vorab gebauten Cache)")
    if os.environ.get("MOSAIC_MASK_DICE_PHASE_VALUE") != "1":
        return ("--file-weight-share braucht MOSAIC_MASK_DICE_PHASE_VALUE=1 (das Feld value_weights "
                "traegt das Gewicht der Wert-artigen Verluste)")
    return None


def factor_for_share(n_match, n_total, share):
    """Faktor k, mit dem n_match von n_total Zeilen den Anteil `share` der Gewichtssumme tragen."""
    if n_match <= 0:
        raise ValueError("kein Zeile passt auf den REGEX (Faktor undefiniert)")
    if n_match >= n_total:
        raise ValueError("alle Zeilen passen auf den REGEX (kein Rest, Anteil nicht einstellbar)")
    return share * (n_total - n_match) / ((1.0 - share) * n_match)


def row_factors(names, rows, rx, share):
    """Dict `k`, `match` (je Datei, passt der REGEX), `n_files`, `n_match_files`, `n_match_rows`, `n_rows`;
    die Zeilenmaske baut `apply_file_weight_share` daraus."""
    if len(names) != len(rows):
        raise ValueError("Namen und Zeilenzahlen verschieden lang")
    match = [bool(rx.search(n)) for n in names]
    n_rows = int(sum(rows))
    n_match_rows = int(sum(r for r, m in zip(rows, match) if m))
    k = factor_for_share(n_match_rows, n_rows, share)
    return {"k": k, "match": match, "n_files": len(names), "n_match_files": int(sum(match)),
            "n_match_rows": n_match_rows, "n_rows": n_rows}


def sidecar_path(cache_file):
    return str(cache_file) + SIDECAR_SUFFIX


def write_file_rows_sidecar(names, rows, cache_file):
    """Beilage zum zusammengefuegten Cache (von `build_cache_incremental --merge-out`)."""
    with open(sidecar_path(cache_file), "w", encoding="utf-8", newline="\n") as fh:
        json.dump({"files": list(names), "rows": [int(r) for r in rows]}, fh)


def read_file_rows_sidecar(cache_file):
    path = sidecar_path(cache_file)
    if not os.path.exists(path):
        raise SystemExit(f"--file-weight-share: Beilage fehlt: {path} (Cache mit der aktuellen "
                         f"tools/build_cache_incremental.py --merge-out neu fuegen)")
    with open(path, encoding="utf-8") as fh:
        d = json.load(fh)
    return d["files"], d["rows"]


def apply_file_weight_share(dataset, spec, train_files, cache_file):
    """Einsatzstelle in train.py: multipliziert k auf `policy_weights` und `value_weights` der passenden
    Zeilen des Trainings-Datensatzes (in place) und gibt den Bericht (fuers Manifest) zurueck. Ohne Option
    (spec None) None und kein Eingriff."""
    import torch
    if spec is None:
        return None
    rx, share = parse_share_spec(spec)
    names, rows = read_file_rows_sidecar(cache_file)
    want = sorted(os.path.basename(f) for f in train_files)
    if list(names) != want:
        raise SystemExit(f"--file-weight-share: Dateien der Beilage ({len(names)}) != Trainings-Split "
                         f"({len(want)}); Beilage und Fenster gehoeren nicht zusammen")
    if int(sum(rows)) != len(dataset):
        raise SystemExit(f"--file-weight-share: Beilage zaehlt {int(sum(rows))} Zeilen, Datensatz hat {len(dataset)}")
    if getattr(dataset, "value_weights", None) is None:
        raise SystemExit("--file-weight-share: Datensatz ohne Feld value_weights (MOSAIC_MASK_DICE_PHASE_VALUE=1?)")
    info = row_factors(names, rows, rx, share)
    per_row = torch.cat([torch.full((int(r),), info["k"] if m else 1.0, dtype=torch.float32)
                         for r, m in zip(rows, info["match"])])
    sel = torch.cat([torch.full((int(r),), bool(m), dtype=torch.bool) for r, m in zip(rows, info["match"])])
    report = {"spec": spec, "share_target": share, "k": info["k"], "n_files": info["n_files"],
              "n_match_files": info["n_match_files"], "n_match_rows": info["n_match_rows"], "n_rows": info["n_rows"]}
    for name in ("policy_weights", "value_weights"):
        w = getattr(dataset, name)
        before = float(w[sel].double().sum() / w.double().sum().clamp(min=1e-12))
        setattr(dataset, name, (w.float() * per_row).to(w.dtype))
        w2 = getattr(dataset, name)
        report[f"share_of_{name}_sum"] = {"before": before, "after": float(w2[sel].double().sum() / w2.double().sum().clamp(min=1e-12))}
    print(f"⚖️  --file-weight-share {spec}: {info['n_match_rows']:,} von {info['n_rows']:,} Zeilen "
          f"({info['n_match_files']} Dateien) bekommen Faktor k={info['k']:.4f}; Anteil an der Gewichtssumme "
          f"policy_weights {report['share_of_policy_weights_sum']['before']:.4f} -> "
          f"{report['share_of_policy_weights_sum']['after']:.4f}, value_weights "
          f"{report['share_of_value_weights_sum']['before']:.4f} -> {report['share_of_value_weights_sum']['after']:.4f}",
          flush=True)
    return report
