# -*- coding: utf-8 -*-
"""Ast M (evaluations/PREREG_entity_search_generations.md par.4j): Verlust des
Margin-Verteilungs-Kopfs (`Mosaic2DNet` mit `value_head_variant="margin"`).

Ziel je Zustand: der Bereich k, in den die Zielgroesse faellt.
  * Rest-Kopf (`residual=True`):  Rest = M* - m_now,
  * Endmargin-Kopf (`residual=False`): M* selbst.
M* = effektive Endmargin aus den geklemmten `scores`, Gleichstand nach `winner`
auf +-1 (`corpus_dataset.effective_margin_of_step`); m_now = verbuchte Margin des
Record-Zustands (`corpus_dataset.margin_now_of_step`). Beide stehen unter
`MOSAIC_CACHE_MARGIN_DIST=1` im Cache (`margin_eff_final`, `margin_now`).

Bereiche ganze Punkte k_min..k_max, Breite 1, Raender OFFEN: was jenseits liegt,
faellt in den aeussersten Bereich. Verlust = Kreuzentropie der Logits gegen den
Zielbereich, maskiert mit `wdl_outcome >= 0` UND endlichem M*, gewichtet mit `rw`
(Wertgewicht par.5d, ggf. Runden-Maske) wie der hard-only-Zweig des WDL-Kopfs in
train.py (Nenner = maskierte Gewichtssumme, Audit-F3).

M1b (PREREG_entity_value_target.md par.4j, "Suchwert-Beimischung"): mit `side_mix`
wird die Kreuzentropie zerlegt (Seite gegen root_q gemischt, Form am echten Ende),
`margin_dist_decomposed_ce`. Ohne `side_mix` bleibt der M1-Pfad unveraendert.
"""
import torch
import torch.nn.functional as F


def margin_target_bins(margin_eff_final, margin_now, wdl_outcome, k_min: int, k_max: int,
                       residual: bool):
    """(Bereichsindex [N] long, gueltig [N] float). Ungueltige Zeilen bekommen Index 0
    (beliebig, die Maske nimmt sie heraus)."""
    m_star = margin_eff_final.reshape(-1).float()
    valid = torch.isfinite(m_star) & (wdl_outcome.reshape(-1) >= 0.0)
    target = m_star - margin_now.reshape(-1).float() if residual else m_star
    target = torch.where(valid, target, torch.zeros_like(target))
    idx = (torch.round(target).clamp(float(k_min), float(k_max)) - float(k_min)).long()
    return idx, valid.float()


def margin_dist_loss(logits, margin_eff_final, margin_now, wdl_outcome, k_min: int, k_max: int,
                     residual: bool, rw=None, side_mix=None):
    """(Verlust, Gewichtssumme). `rw` [N] oder None.

    `side_mix` [N, 2] = (lambda je Zeile, p_root = Wurzel-Siegwahrscheinlichkeit der
    Suche in [0,1]) oder None. None = Kreuzentropie wie in M1 (Bestandspfad, unveraendert).
    Mit Wert: zerlegte Kreuzentropie nach M1b (`margin_dist_decomposed_ce`)."""
    idx, valid = margin_target_bins(margin_eff_final, margin_now, wdl_outcome, k_min, k_max,
                                    residual)
    idx = idx.to(logits.device)
    valid = valid.to(logits.device)
    if side_mix is None:
        ce = F.cross_entropy(logits, idx, reduction="none")
    else:
        ce = margin_dist_decomposed_ce(logits, idx, margin_now, k_min, k_max, residual,
                                       side_mix.to(logits.device))
    w = valid if rw is None else valid * rw.reshape(-1).to(logits.device).float()
    w_sum = w.sum()
    return (ce * w).sum() / w_sum.clamp(min=1e-6), float(w_sum.item())


def margin_side_positive(margin_now, k_min: int, k_max: int, residual: bool, n: int, device,
                         dtype=torch.float32):
    """[N, K] bool: Bereich k liegt auf der Siegseite, x_k > 0 mit x_k = m_now + k
    (Rest-Kopf, m_now gerundet wie `MosaicEntityNet.margin_now_from_flat`) bzw. x_k = k
    (Endmargin-Kopf). Der Bereich x_k = 0 zaehlt hier zur Verlustseite (harte Zerlegung);
    er ist nie Zielbereich, solange M* != 0 ist und nicht am Rand gekappt wird."""
    ks = torch.arange(k_min, k_max + 1, device=device, dtype=dtype).view(1, -1)
    if residual:
        x = ks + torch.round(margin_now.reshape(-1, 1).to(device=device, dtype=dtype))
    else:
        x = ks.expand(n, -1)
    return x > 0


def margin_dist_decomposed_ce(logits, idx, margin_now, k_min: int, k_max: int, residual: bool,
                              side_mix):
    """M1b (PREREG_entity_value_target.md par.4j, "Suchwert-Beimischung"): Verlust je Zeile [N].

    Die Kreuzentropie -log p_t zerfaellt exakt in
      (i)  -log P(S_t)                     (Seite S_t des Zielbereichs t) und
      (ii) -(log p_t - log P(S_t))         (Form innerhalb der realisierten Seite).
    (i) ist die binaere Kreuzentropie von V_P = P(x > 0) gegen y = 1[t auf der Siegseite].
    Beigemischt wird nur dort: Ziel s = lambda * y + (1 - lambda) * p_root; (ii) bleibt am
    echten Ende. Bei lambda = 1 ist die Summe gleich der Kreuzentropie.
    Zeilen, deren Bereichsraster nur EINE Seite hat (|m_now| jenseits des Rands), bekommen
    s = y: die andere Seite hat dort keine Masse, die das Ziel tragen koennte.
    y ist die Seite des (ggf. am Rand gekappten) Zielbereichs, damit die Zerlegung exakt
    bleibt; ohne Kappung ist sie gleich dem Sieg (Vorzeichen von M*)."""
    n = logits.shape[0]
    pos = margin_side_positive(margin_now, k_min, k_max, residual, n, logits.device,
                               logits.dtype)
    neg = ~pos
    logz = torch.logsumexp(logits, dim=-1)
    # Endlicher Fuellwert statt -inf: eine leere Seite gaebe sonst NaN im Gradienten,
    # auch wenn ihr Koeffizient 0 ist.
    fill = -1e30
    log_pos = torch.logsumexp(logits.masked_fill(neg, fill), dim=-1) - logz
    log_neg = torch.logsumexp(logits.masked_fill(pos, fill), dim=-1) - logz
    y_bool = pos.gather(1, idx.view(-1, 1)).view(-1)
    y = y_bool.to(logits.dtype)
    lam = side_mix[:, 0].to(logits.dtype)
    p_root = side_mix[:, 1].to(logits.dtype)
    s = lam * y + (1.0 - lam) * p_root
    s = torch.where(pos.any(dim=1) & neg.any(dim=1), s, y)
    # Koeffizient 0 -> Term exakt 0 (kein 0 * Fuellwert).
    bce = -(torch.where(s > 0, s * log_pos, torch.zeros_like(s))
            + torch.where(s < 1, (1.0 - s) * log_neg, torch.zeros_like(s)))
    log_pt = logits.gather(1, idx.view(-1, 1)).view(-1) - logz
    log_side = torch.where(y_bool, log_pos, log_neg)
    return bce - (log_pt - log_side)


# ---------------------------------------------------------------------------
# M1c (PREREG_entity_value_target.md par.4j, "Wertverlust auf einer Stichprobe der
# Zustaende je Partie"): der Margin-Wertverlust zaehlt je Partie nur einen Anteil q
# der Zustaende, deterministisch je (Partie, Epoche, Seed), jede Epoche neu gezogen.
# ---------------------------------------------------------------------------

def reconstruct_game_index(rounds, margin_eff_final):
    """Partieindex je Zeile [N] int64, aus der Zeilenreihenfolge rekonstruiert.

    Der Cache traegt keine `game_id`. Er legt die Zeilen aber in Dateireihenfolge und je
    Datei in Record-Reihenfolge ab (Record-Schleife ohne `continue` im Cache-Bau,
    corpus_dataset.py; Bloecke werden in sortierter Dateireihenfolge aneinandergehaengt,
    tools/build_cache_parallel.py `merge`). Neue Partie, wo
      * die Runde faellt (Partie endet in Runde 5, die naechste beginnt frueher), ODER
      * |M*| sich aendert (M* steht an jedem Record der Partie, nur das Vorzeichen haengt
        am Spieler); NaN (unbekannter Ausgang) gegen NaN zaehlt als gleich, NaN gegen
        endlich als Wechsel.
    Zwei aufeinanderfolgende Partien mit gleichem |M*|, deren zweite nicht frueher
    beginnt, verschmelzen (fuer die Entkorrelation harmlos: etwas weniger gezogene
    Zustaende). Wie oft das passiert, misst tools/probes/game_boundary_heuristic_probe.py."""
    r = torch.as_tensor(rounds).reshape(-1).long()
    m = torch.as_tensor(margin_eff_final).reshape(-1).double().abs()
    n = r.numel()
    if n == 0:
        return torch.zeros(0, dtype=torch.long)
    fin = torch.isfinite(m)
    new = torch.zeros(n, dtype=torch.bool)
    round_drop = r[1:] < r[:-1]
    fin_change = fin[1:] != fin[:-1]
    both_fin = fin[1:] & fin[:-1]
    mag_change = both_fin & (m[1:] != m[:-1])
    new[1:] = round_drop | fin_change | mag_change
    return torch.cumsum(new.long(), dim=0)


_MASK64 = (1 << 64) - 1


def _splitmix64(x):
    """splitmix64 auf einem uint64-numpy-Array (Ueberlauf ist gewollt)."""
    import numpy as np
    with np.errstate(over="ignore"):
        x = (x + np.uint64(0x9E3779B97F4A7C15)) & np.uint64(_MASK64)
        x = ((x ^ (x >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)) & np.uint64(_MASK64)
        x = ((x ^ (x >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)) & np.uint64(_MASK64)
        return x ^ (x >> np.uint64(31))


def _hash_u01(*parts):
    """Gleichverteilte Zahl in [0,1) je Element, deterministisch aus den Teilen
    (int64-Arrays gleicher Form oder Skalare)."""
    import numpy as np
    arrays = [np.asarray(p, dtype=np.int64) for p in parts]
    h = np.zeros(np.broadcast(*arrays).shape, dtype=np.uint64)
    for a in arrays:
        h = _splitmix64(h ^ a.astype(np.uint64))  # int64 -> uint64: Zweierkomplement
    return (h >> np.uint64(11)).astype(np.float64) / float(1 << 53)


def value_subsample_mask(game_index, q: float, epoch: int, seed: int):
    """Maske [N] float32 (1 = Zeile zaehlt im Margin-Wertverlust dieser Epoche).

    Je Partie g mit n_g Zeilen werden k_g = floor(q * n_g + u_g) Zeilen gezogen
    (u_g gleichverteilt aus (g, Epoche, Seed): Erwartungswert genau q * n_g, auch wenn
    q * n_g < 1), und zwar die k_g mit dem kleinsten Schluessel hash(g, Position in der
    Partie, Epoche, Seed). Keine Hochskalierung: die Maske ist 0/1.
    q = 1 ergibt ueberall 1 (train.py ruft die Funktion bei q = 1 gar nicht auf)."""
    import numpy as np
    if not (0.0 < q <= 1.0):
        raise ValueError(f"q={q!r} ausserhalb (0, 1]")
    g = torch.as_tensor(game_index).reshape(-1).long().numpy()
    n = g.size
    if n == 0 or q >= 1.0:
        return torch.ones(n, dtype=torch.float32)
    if n > 1 and bool((g[1:] < g[:-1]).any()):
        raise ValueError("game_index muss nicht fallend sein (zusammenhaengende Partien)")
    starts = np.flatnonzero(np.r_[True, g[1:] != g[:-1]])
    sizes = np.diff(np.r_[starts, n])
    pos = np.arange(n) - np.repeat(starts, sizes)
    salt_k, salt_row = 0x6B67, 0x726F77
    u_g = _hash_u01(g[starts], int(epoch), int(seed), salt_k)
    k_g = np.floor(q * sizes + u_g).astype(np.int64)
    key = _hash_u01(g, pos, int(epoch), int(seed), salt_row)
    order = np.lexsort((key, g))           # je Partie nach Schluessel aufsteigend
    rank = np.empty(n, dtype=np.int64)
    rank[order] = np.arange(n) - np.repeat(starts, sizes)
    take = rank < np.repeat(k_g, sizes)
    return torch.from_numpy(take.astype(np.float32))
