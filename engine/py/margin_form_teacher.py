"""g2-b49 (evaluations/PREREG_entity_shared_base_towers.md par.5d): Form-Ziel des Margin-Kopfs aus
einer zweiten Quelle, gemischt als mu * Form(echtes Ende) + (1 - mu) * Form(Quelle).

Quelle ist die Margin-Verteilung eines FESTEN Lehrers (Prereg: g2-b25sN Epoche 2):
* `same` (Stufe `a`): am selben Zustand;
* `next_round` (Stufe `b`): am ersten Zustand j der FOLGENDEN Runde derselben Partie, um die bis
  dahin verbuchte Margin verschoben. M* und m_now stehen aus Sicht des Spielers, der an der
  jeweiligen Zeile am Zug ist (`corpus_dataset.effective_margin_of_step`,
  `margin_now_of_step`); am Folgezustand kann das der andere Spieler sein. Mit
  s = sign(M*_i) * sign(M*_j) (+1 gleicher Spieler, -1 anderer; M* ist nie 0, Gleichstand nach
  `winner` auf +-1) gilt Rest_i = s * Rest_j + (s * m_now_j - m_now_i): die Lehrer-Verteilung
  wird fuer s = -1 gespiegelt und dann um s * round(m_now_j) - round(m_now_i) ganze Bereiche
  verschoben (m_now gerundet wie `margin_dist.margin_side_positive`). Zeilen ohne Folgerunde
  (Runde 5, oder die Runde r+1 fehlt in der Partie) haben keine Quelle und behalten das harte
  Ziel. KORREKTUR 2026-12-08: vorher fehlte s (Verschiebung ohne Vorzeichen, keine
  Spiegelung); an 8 Dateien des Fensters `window_entity_g2.txt` steht an 6.459 von 12.826
  Zeilen mit Folgerunde (50,4 Prozent) am Folgezustand der andere Spieler.
Stufe `c` (Form aus der Suche) braucht ein Record-Feld, das erst g3-Korpora tragen; nicht hier.

Bauform: die Lehrer-Verteilungen werden EINMAL vor dem Training fuer die benoetigten Zeilen
gerechnet (Tabelle [M, K] float16 auf der CPU; `same`: alle Zeilen, `next_round`: nur die
Rundenanfaenge). Je Zeile haengt der Datensatz einen Verweis (Tabellenzeile oder -1,
Verschiebung) an das Batch-Tupel (`MosaicDataset.margin_form_teacher_ref`); train.py holt damit
die Verteilung je Batch (`form_teacher_for_batch`). Ohne Lehrer bleibt alles Bestand.

Gespeichertes Feld (PREREG_entity_round_result_heads.md par.7, geteilt von g2-b49 `b` und
g2-b62): mit `store` legt `attach_teacher_form` die Tabelle neben dem Cache des Datensatzes ab
(`.teacher_form_<hash16>.pt`) und liest sie beim naechsten Lauf von dort. Schluessel ueber vollen
Fenster-Schluessel, Zeilenzahl, SHA256 des Lehrer-Checkpoints, Quelle, Raster, Zielgroesse,
MOSAIC_*-Umgebung und Version; beim Laden werden Schluessel, Material, Zeilenzahl und Zeilenliste
geprueft. Gespeichert werden nur die Lehrer-Verteilungen; Verweis, Verschiebung und Vorzeichen
rechnet `teacher_reference` jedes Mal neu (billig, und eine Korrektur dort entwertet keine Datei).
"""
from __future__ import annotations

import numpy as np
import torch

TEACHER_SOURCES = ("same", "next_round")
# Version der gespeicherten Lehrer-Tabelle (`attach_teacher_form` mit `store`); steht im
# Schluesselmaterial, eine neue Bauform entwertet alte Dateien damit von selbst.
TEACHER_TABLE_VERSION = 1
# Lehrer-Ausgang (Nutzer-Entscheid 2026-12-08, "sollten schon die rundenbloecke sein"):
# * `main`: `margin_logits` = Hauptkopf (Bestand, bitgleich);
# * `round_blocks`: `margin_leaf_logits` = was der Stand im Spiel am Blatt liest, also Block r
#   fuer eine Zeile der Runde r = 1..4 und der Hauptkopf in R5 (bzw. bei unlesbarer Runde),
#   `Mosaic2DNet.margin_leaf_logits` (engine/py/neural_net.py), Runde aus dem Flachvektor der
#   Tabellenzeile. Nur fuer Lehrer mit A1-Bloecken (`margin_round_blocks == "leaf"`).
TEACHER_OUTPUTS = ("main", "round_blocks")
_TEACHER_OUTPUT_HEAD = {"main": "margin_logits", "round_blocks": "margin_leaf_logits"}


def check_teacher_output(teacher, output: str) -> str | None:
    """Fehlertext oder None. `round_blocks` ohne A1-Bloecke ist ein Fehler, kein Rueckfall."""
    if output not in TEACHER_OUTPUTS:
        return f"Lehrer-Ausgang {output!r} unbekannt (erlaubt: {TEACHER_OUTPUTS})"
    if output == "round_blocks" and getattr(teacher, "margin_round_blocks", "none") != "leaf":
        return ("Lehrer-Ausgang 'round_blocks' verlangt einen Lehrer mit A1-Rundenbloecken "
                f"(margin_round_blocks 'leaf'), dieser hat "
                f"{getattr(teacher, 'margin_round_blocks', 'none')!r}")
    return None


def next_round_rows(game_index, rounds) -> torch.Tensor:
    """[N] int64: Index der ersten Zeile der Runde r+1 derselben Partie, sonst -1. Verlangt
    zusammenhaengende Partien mit nicht fallender Runde (Record-Reihenfolge, wie
    `margin_dist.value_subsample_mask_by_round`)."""
    g = torch.as_tensor(game_index).reshape(-1).long().numpy()
    r = torch.as_tensor(rounds).reshape(-1).long().numpy()
    n = g.size
    if n != r.size:
        raise ValueError("game_index und rounds verschieden lang")
    out = np.full(n, -1, dtype=np.int64)
    if n == 0:
        return torch.from_numpy(out)
    grp = g * 8 + r
    if n > 1 and bool((grp[1:] < grp[:-1]).any()):
        raise ValueError("(Partie, Runde) muss nicht fallend sein (zusammenhaengende Gruppen)")
    starts = np.flatnonzero(np.r_[True, grp[1:] != grp[:-1]])
    sizes = np.diff(np.r_[starts, n])
    g_s, r_s = g[starts], r[starts]
    nxt = np.full(starts.size, -1, dtype=np.int64)
    if starts.size > 1:
        follows = (g_s[1:] == g_s[:-1]) & (r_s[1:] == r_s[:-1] + 1)
        nxt[:-1] = np.where(follows, starts[1:], -1)
    out[:] = np.repeat(nxt, sizes)
    return torch.from_numpy(out)


def teacher_reference(dataset, source: str):
    """(benoetigte Zeilen [M] int64, Verweis [N, 3] int64 = (Tabellenzeile oder -1,
    Verschiebung, Vorzeichen s)). Braucht `rounds`, `margin_eff_final`, `margin_now` im
    Datensatz. s = +1, wenn an der Zeile und am Folgezustand derselbe Spieler am Zug ist, sonst
    -1 (aus sign(M*), Modulkopf); Zeilen ohne Quelle oder mit unbekanntem M* tragen s = +1."""
    from margin_dist import reconstruct_game_index
    if source not in TEACHER_SOURCES:
        raise ValueError(f"Lehrer-Quelle {source!r} unbekannt (erlaubt: {TEACHER_SOURCES})")
    if getattr(dataset, "margin_eff_final", None) is None:
        raise ValueError("Lehrer-Form-Ziel ohne Feld 'margin_eff_final' (MOSAIC_CACHE_MARGIN_DIST)")
    n = len(dataset.margin_eff_final)
    if source == "same":
        rows = torch.arange(n, dtype=torch.long)
        ref = torch.stack([rows, torch.zeros(n, dtype=torch.long), torch.ones(n, dtype=torch.long)],
                          dim=1)
        return rows, ref
    if dataset.game_index is None:
        dataset.game_index = reconstruct_game_index(dataset.rounds, dataset.margin_eff_final)
    j = next_round_rows(dataset.game_index, dataset.rounds)
    has = j >= 0
    rows = torch.unique(j[has])
    pos = torch.full((n,), -1, dtype=torch.long)
    pos[has] = torch.searchsorted(rows, j[has])
    m_now = torch.round(dataset.margin_now.reshape(-1).double())
    m_star = torch.as_tensor(dataset.margin_eff_final).reshape(-1).double()
    sign = torch.ones(n, dtype=torch.long)
    jj = j[has]
    both = torch.isfinite(m_star[has]) & torch.isfinite(m_star[jj])
    s_has = torch.where(both & ((m_star[has] > 0) != (m_star[jj] > 0)),
                        torch.full_like(jj, -1), torch.ones_like(jj))
    sign[has] = s_has
    shift = torch.zeros(n, dtype=torch.long)
    shift[has] = (s_has.double() * m_now[jj] - m_now[has]).long()
    return rows, torch.stack([pos, shift, sign], dim=1)


def check_teacher_compatible(teacher, k_min: int, k_max: int, residual: bool) -> str | None:
    """Fehlertext oder None: der Lehrer muss ein Margin-Kopf mit demselben Raster und derselben
    Zielgroesse (Rest bzw. Endmargin) sein, sonst passen seine Bereiche nicht auf die der Zeile."""
    if getattr(teacher, "value_head_variant", None) != "margin":
        return "Lehrer hat keinen Margin-Kopf"
    ks = teacher.margin_k_range
    if int(ks[0]) != int(k_min) or int(ks[-1]) != int(k_max):
        return f"Lehrer-Raster {int(ks[0])}..{int(ks[-1])}, Schueler {k_min}..{k_max}"
    if bool(int(teacher.margin_residual)) != bool(residual):
        return "Lehrer und Schueler sagen verschiedene Zielgroessen voraus (Rest gegen Endmargin)"
    return None


def teacher_probs_for_rows(teacher, dataset, rows, device, batch_size: int = 4096,
                           progress_every: int = 0, output: str = "main") -> torch.Tensor:
    """Margin-Verteilung des Lehrers fuer die Zeilen `rows`, [M, K] float16 auf der CPU.
    Eingaben wie im Training (`get_batch`, planes entpackt). `output` (TEACHER_OUTPUTS): `main` =
    Softmax von `margin_logits` (Bestand), `round_blocks` = Softmax von `margin_leaf_logits`
    (Block der Runde der Zeile, R5 Hauptkopf)."""
    from neural_net import named_outputs, unpack_planes_batch
    err = check_teacher_output(teacher, output)
    if err is not None:
        raise ValueError(err)
    head = _TEACHER_OUTPUT_HEAD[output]
    teacher.eval()
    out = []
    m = int(rows.numel())
    with torch.no_grad():
        for i0 in range(0, m, batch_size):
            idx = rows[i0:i0 + batch_size]
            batch = dataset.get_batch(idx)
            planes, states = batch[0], batch[1]
            if dataset.bitpacked:
                planes = unpack_planes_batch(planes)
            heads = named_outputs(teacher, teacher(planes.to(device).float(), states.to(device).float()))
            if head not in heads:
                raise ValueError(f"Lehrer liefert keinen Ausgang {head!r} (Ausgang {output!r})")
            out.append(torch.softmax(heads[head].float(), dim=-1).half().cpu())
            if progress_every and (i0 // batch_size) % progress_every == 0:
                print(f"   Lehrer-Verteilungen: {min(i0 + batch_size, m):,}/{m:,} Zeilen", flush=True)
    if not out:
        k = int(teacher.margin_k_range.numel())
        return torch.zeros(0, k, dtype=torch.float16)
    return torch.cat(out, dim=0)


def file_sha256(path) -> str:
    """SHA256 einer Datei (Lehrer-Checkpoint), hex."""
    import hashlib
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def teacher_table_material(window_key_full: str, n_rows: int, teacher_sha256: str, source: str,
                           k_min: int, k_max: int, residual: bool, env_fingerprint: str,
                           teacher_output: str = "main") -> dict:
    """Schluesselmaterial der gespeicherten Lehrer-Tabelle. Alles, wovon die Tabelle abhaengt:
    der Datensatz (voller Fenster-Schluessel UND Zeilenzahl), der Lehrer (SHA256 des
    Checkpoints) und sein Ausgang (`main` / `round_blocks`), die Quelle (welche Zeilen), das
    Raster und die Zielgroesse, die MOSAIC_*-Umgebung (`corpus_dataset.mosaic_env_fingerprint`,
    ungefiltert: ein harmloser Unterschied kostet nur eine Neuberechnung) und die Version dieser
    Bauform."""
    return {"version": TEACHER_TABLE_VERSION, "window_key_full": str(window_key_full),
            "n_rows": int(n_rows), "teacher_sha256": str(teacher_sha256), "source": str(source),
            "k_min": int(k_min), "k_max": int(k_max), "residual": bool(residual),
            "env_fingerprint": str(env_fingerprint), "teacher_output": str(teacher_output)}


def teacher_table_digest(material: dict) -> str:
    import hashlib
    import json
    return hashlib.sha256(json.dumps(material, sort_keys=True).encode("utf-8")).hexdigest()


def teacher_table_path(dataset, digest: str) -> str:
    """Ablage neben dem Cache des Datensatzes: `<Ordner des Caches>/.teacher_form_<hash16>.pt`."""
    import os
    return os.path.join(os.path.dirname(os.path.abspath(dataset.cache_path_h5)),
                        f".teacher_form_{digest[:16]}.pt")


def _load_teacher_table(path: str, material: dict, digest: str, rows, k: int):
    """Liest eine gespeicherte Tabelle und prueft Schluessel, Material, Zeilenzahl und die
    Zeilenliste. Jede Abweichung ist ein harter Fehler (kein stilles Ueberschreiben)."""
    stored = torch.load(path, map_location="cpu", weights_only=True)
    problems = []
    if stored.get("key") != digest:
        problems.append(f"Schluessel {stored.get('key')!r} statt {digest!r}")
    if stored.get("material") != material:
        problems.append("Schluesselmaterial weicht ab")
    if int(stored.get("n_rows", -1)) != int(material["n_rows"]):
        problems.append(f"Zeilenzahl {stored.get('n_rows')} statt {material['n_rows']}")
    s_rows, table = stored.get("rows"), stored.get("table")
    if s_rows is None or not torch.equal(s_rows.long(), rows.long()):
        problems.append("Zeilenliste weicht ab")
    if table is None or tuple(table.shape) != (int(rows.numel()), int(k)):
        problems.append(f"Tabellenform {None if table is None else tuple(table.shape)} statt "
                        f"{(int(rows.numel()), int(k))}")
    if problems:
        raise ValueError(f"Lehrer-Tabelle {path} passt nicht: " + "; ".join(problems)
                         + " (nicht ueberschrieben; Datei pruefen oder entfernen lassen)")
    return table.to(torch.float16)


def _save_teacher_table(path: str, material: dict, digest: str, rows, table) -> None:
    import os
    tmp = path + ".tmp"
    torch.save({"key": digest, "material": material, "n_rows": int(material["n_rows"]),
                "rows": rows.long().contiguous(), "table": table.to(torch.float16).contiguous()}, tmp)
    os.replace(tmp, path)


def attach_teacher_form(dataset, teacher, source: str, device, batch_size: int = 4096,
                        progress_every: int = 0, store: dict | None = None, output: str = "main"):
    """Rechnet die Lehrer-Tabelle und setzt `dataset.margin_form_teacher_ref`. Rueckgabe
    (Tabelle [M, K] float16, Anteil der Zeilen mit Quelle, Ablage-Bericht oder None).
    `output` = Lehrer-Ausgang (TEACHER_OUTPUTS), steht im Schluessel der gespeicherten Tabelle.

    `store` None = nur im Speicher (Bestand). Sonst dict mit `teacher_sha256`, `k_min`, `k_max`,
    `residual`: die Tabelle wird neben dem Cache des Datensatzes abgelegt
    (`teacher_table_path`) bzw. von dort gelesen, wenn Schluessel und Zeilenzahl passen. Der
    Fenster-Schluessel des Datensatzes selbst bleibt unberuehrt (gelesen aus
    `dataset.window_cache_key_full`)."""
    if output not in TEACHER_OUTPUTS:
        raise ValueError(f"Lehrer-Ausgang {output!r} unbekannt (erlaubt: {TEACHER_OUTPUTS})")
    rows, ref = teacher_reference(dataset, source)
    info = None
    if store is None:
        table = teacher_probs_for_rows(teacher, dataset, rows, device, batch_size, progress_every,
                                       output=output)
    else:
        import os
        from corpus_dataset import mosaic_env_fingerprint
        wk_full = getattr(dataset, "window_cache_key_full", None)
        if not wk_full or getattr(dataset, "cache_path_h5", None) is None:
            raise ValueError("Lehrer-Tabelle speichern: Datensatz ohne Fenster-Schluessel/Cache-Pfad")
        n = int(ref.shape[0])
        material = teacher_table_material(wk_full, n, store["teacher_sha256"], source,
                                          store["k_min"], store["k_max"], store["residual"],
                                          mosaic_env_fingerprint(), teacher_output=output)
        digest = teacher_table_digest(material)
        path = teacher_table_path(dataset, digest)
        k = int(store["k_max"]) - int(store["k_min"]) + 1
        if os.path.exists(path):
            table = _load_teacher_table(path, material, digest, rows, k)
            status = "geladen"
        else:
            table = teacher_probs_for_rows(teacher, dataset, rows, device, batch_size, progress_every,
                                           output=output)
            if tuple(table.shape) != (int(rows.numel()), k):
                raise ValueError(f"Lehrer-Tabelle hat Form {tuple(table.shape)}, erwartet "
                                 f"{(int(rows.numel()), k)}")
            _save_teacher_table(path, material, digest, rows, table)
            status = "gerechnet und gespeichert"
        info = {"path": path, "key": digest, "status": status, "material": material,
                "output": output}
    dataset.margin_form_teacher_ref = ref.contiguous()
    n = ref.shape[0]
    frac = float((ref[:, 0] >= 0).float().mean().item()) if n else 0.0
    return table, frac, info


def form_teacher_for_batch(table, ref_batch, mu: float, device, k_min=None):
    """(Verteilung [B, K] float32, mu [B], gueltig [B] bool) fuer `margin_dist` (form_teacher).
    `ref_batch` [B, 2] (Tabellenzeile, Verschiebung) oder [B, 3] mit Vorzeichen s
    (`teacher_reference`); traegt eine Zeile s = -1, wird gespiegelt, dann ist `k_min` (unterster
    Bereich des Rasters) Pflicht."""
    from margin_dist import shift_teacher_probs
    ref_batch = torch.as_tensor(ref_batch).long()
    pos, shift = ref_batch[:, 0], ref_batch[:, 1]
    sign = ref_batch[:, 2] if ref_batch.shape[1] > 2 else None
    valid = pos >= 0
    probs = table[pos.clamp(min=0)].float()
    probs = torch.where(valid.view(-1, 1), probs, torch.zeros_like(probs))
    if sign is not None and bool((sign != 1).any()):
        if k_min is None:
            raise ValueError("form_teacher_for_batch: Spiegelung (s = -1) braucht k_min")
        probs = shift_teacher_probs(probs, shift, sign=sign, k_min=k_min)
    elif bool((shift != 0).any()):
        probs = shift_teacher_probs(probs, shift)
    b = probs.shape[0]
    return (probs.to(device), torch.full((b,), float(mu), device=device), valid.to(device))
