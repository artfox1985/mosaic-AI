"""g2-b49 (evaluations/PREREG_entity_shared_base_towers.md par.5d): Form-Ziel des Margin-Kopfs aus
einer zweiten Quelle, gemischt als mu * Form(echtes Ende) + (1 - mu) * Form(Quelle).

Quelle ist die Margin-Verteilung eines FESTEN Lehrers (Prereg: g2-b25sN Epoche 2):
* `same` (Stufe `a`): am selben Zustand;
* `next_round` (Stufe `b`): am ersten Zustand der FOLGENDEN Runde derselben Partie, um die bis
  dahin verbuchte Margin verschoben (Verschiebung = round(m_now Folgezustand) - round(m_now
  Zustand), in ganzen Bereichen; m_now gerundet wie `margin_dist.margin_side_positive`). Zeilen
  ohne Folgerunde (Runde 5, oder die Runde r+1 fehlt in der Partie) haben keine Quelle und
  behalten das harte Ziel.
Stufe `c` (Form aus der Suche) braucht ein Record-Feld, das erst g3-Korpora tragen; nicht hier.

Bauform: die Lehrer-Verteilungen werden EINMAL vor dem Training fuer die benoetigten Zeilen
gerechnet (Tabelle [M, K] float16 auf der CPU; `same`: alle Zeilen, `next_round`: nur die
Rundenanfaenge). Je Zeile haengt der Datensatz einen Verweis (Tabellenzeile oder -1,
Verschiebung) an das Batch-Tupel (`MosaicDataset.margin_form_teacher_ref`); train.py holt damit
die Verteilung je Batch (`form_teacher_for_batch`). Ohne Lehrer bleibt alles Bestand.
"""
from __future__ import annotations

import numpy as np
import torch

TEACHER_SOURCES = ("same", "next_round")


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
    """(benoetigte Zeilen [M] int64, Verweis [N, 2] int64 = (Tabellenzeile oder -1,
    Verschiebung)). Braucht `rounds`, `margin_eff_final`, `margin_now` im Datensatz."""
    from margin_dist import reconstruct_game_index
    if source not in TEACHER_SOURCES:
        raise ValueError(f"Lehrer-Quelle {source!r} unbekannt (erlaubt: {TEACHER_SOURCES})")
    if getattr(dataset, "margin_eff_final", None) is None:
        raise ValueError("Lehrer-Form-Ziel ohne Feld 'margin_eff_final' (MOSAIC_CACHE_MARGIN_DIST)")
    n = len(dataset.margin_eff_final)
    if source == "same":
        rows = torch.arange(n, dtype=torch.long)
        ref = torch.stack([rows, torch.zeros(n, dtype=torch.long)], dim=1)
        return rows, ref
    if dataset.game_index is None:
        dataset.game_index = reconstruct_game_index(dataset.rounds, dataset.margin_eff_final)
    j = next_round_rows(dataset.game_index, dataset.rounds)
    has = j >= 0
    rows = torch.unique(j[has])
    pos = torch.full((n,), -1, dtype=torch.long)
    pos[has] = torch.searchsorted(rows, j[has])
    m_now = torch.round(dataset.margin_now.reshape(-1).double())
    shift = torch.zeros(n, dtype=torch.long)
    shift[has] = (m_now[j[has]] - m_now[has]).long()
    return rows, torch.stack([pos, shift], dim=1)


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
                           progress_every: int = 0) -> torch.Tensor:
    """Margin-Verteilung des Lehrers (Softmax von `margin_logits`) fuer die Zeilen `rows`,
    [M, K] float16 auf der CPU. Eingaben wie im Training (`get_batch`, planes entpackt)."""
    from neural_net import named_outputs, unpack_planes_batch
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
            out.append(torch.softmax(heads["margin_logits"].float(), dim=-1).half().cpu())
            if progress_every and (i0 // batch_size) % progress_every == 0:
                print(f"   Lehrer-Verteilungen: {min(i0 + batch_size, m):,}/{m:,} Zeilen", flush=True)
    if not out:
        k = int(teacher.margin_k_range.numel())
        return torch.zeros(0, k, dtype=torch.float16)
    return torch.cat(out, dim=0)


def attach_teacher_form(dataset, teacher, source: str, device, batch_size: int = 4096,
                        progress_every: int = 0):
    """Rechnet die Lehrer-Tabelle und setzt `dataset.margin_form_teacher_ref`. Rueckgabe
    (Tabelle [M, K] float16, Anteil der Zeilen mit Quelle)."""
    rows, ref = teacher_reference(dataset, source)
    table = teacher_probs_for_rows(teacher, dataset, rows, device, batch_size, progress_every)
    dataset.margin_form_teacher_ref = ref.contiguous()
    n = ref.shape[0]
    frac = float((ref[:, 0] >= 0).float().mean().item()) if n else 0.0
    return table, frac


def form_teacher_for_batch(table, ref_batch, mu: float, device):
    """(Verteilung [B, K] float32, mu [B], gueltig [B] bool) fuer `margin_dist` (form_teacher)."""
    from margin_dist import shift_teacher_probs
    ref_batch = torch.as_tensor(ref_batch).long()
    pos, shift = ref_batch[:, 0], ref_batch[:, 1]
    valid = pos >= 0
    probs = table[pos.clamp(min=0)].float()
    probs = torch.where(valid.view(-1, 1), probs, torch.zeros_like(probs))
    if bool((shift != 0).any()):
        probs = shift_teacher_probs(probs, shift)
    b = probs.shape[0]
    return (probs.to(device), torch.full((b,), float(mu), device=device), valid.to(device))
