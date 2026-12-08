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

g2-b47 (PREREG_entity_shared_base_towers.md par.5d, "weiches Form-Ziel"): mit
`form_sigma` (Glockenbreite je Zeile in Punkten) ist der Form-Term der Zerlegung eine
Kreuzentropie gegen eine Zielverteilung statt gegen den einen Zielbereich: Glocke um die
Mitte des Zielbereichs, ueber die Bereichskanten integriert (Gauss-CDF-Differenzen wie
der points-Kopf in train.py, `points_dist_loss`), auf die realisierte Seite beschnitten
und renormiert (`soft_form_target`). Der Seiten-Term bleibt unveraendert; das weiche
Ziel gibt es nur mit `side_mix`. `form_sigma=None` ist der Bestandspfad, bitgleich.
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


def _check_form_sigma(form_sigma, side_mix, form_teacher=None):
    """g2-b47: das weiche Form-Ziel ist nur ueber die Zerlegung (M1b) definiert; g2-b49 (Form-Ziel
    aus einer zweiten Quelle) ebenso, und beide schliessen sich aus (Kombination nicht
    registriert, PREREG_entity_shared_base_towers.md par.5d)."""
    if form_sigma is not None and side_mix is None:
        raise ValueError("form_sigma (weiches Form-Ziel, g2-b47) braucht side_mix: das weiche "
                         "Ziel ist nur ueber die zerlegte Kreuzentropie definiert "
                         "(--value-target-lambda-by-round setzen).")
    if form_teacher is not None:
        if side_mix is None:
            raise ValueError("form_teacher (g2-b49) braucht side_mix (zerlegte Kreuzentropie).")
        if form_sigma is not None:
            raise ValueError("form_teacher (g2-b49) und form_sigma (g2-b47) schliessen sich aus.")


FORM_TEACHER_SCOPES = ("form", "full")


def _check_form_teacher_scope(scope):
    """Geltungsbereich des Lehrer-Ziels (PREREG_entity_g2_window.md par.5b): "form" = Bestand,
    "full" = ganze Lehrer-Verteilung (`margin_dist_decomposed_ce`)."""
    if scope not in FORM_TEACHER_SCOPES:
        raise ValueError(f"form_teacher_scope {scope!r} unbekannt (erlaubt: {FORM_TEACHER_SCOPES}).")


def teacher_form_target(idx, side_mask, teacher_probs, mu, valid):
    """g2-b49 (PREREG_entity_shared_base_towers.md par.5d): Form-Ziel q [N, K] als Mischung
    mu * Form(echtes Ende) + (1 - mu) * Form(Quelle).

    Form(echtes Ende) = One-hot auf dem Zielbereich `idx` (das harte Form-Ziel des Bestands).
    Form(Quelle) = die Verteilung `teacher_probs` [N, K] der Quelle (bereits auf das Raster der
    Zeile gelegt), auf die realisierte Seite `side_mask` beschnitten und auf Summe 1
    renormiert, also wie das weiche Ziel von g2-b47 ohne Masse ueber die Sieg-Grenze.
    Zeilen ohne Quelle (`valid` False) oder ohne Quellmasse auf der Seite bekommen das harte
    Ziel. `mu` [N] oder Skalar. Gerechnet in float64, ohne Gradient (Ziel)."""
    with torch.no_grad():
        n, k = side_mask.shape
        device = side_mask.device
        dt = torch.float64
        onehot = F.one_hot(idx.reshape(-1).to(device).long(), k).to(dt)
        t = teacher_probs.to(device=device, dtype=dt).clamp(min=0.0)
        t = torch.where(side_mask.to(device), t, torch.zeros_like(t))
        mass = t.sum(dim=1, keepdim=True)
        ok = valid.reshape(-1, 1).to(device).bool() & (mass > 0.0)
        t = t / mass.clamp(min=1e-300)
        m = torch.as_tensor(mu, dtype=dt, device=device).reshape(-1, 1)
        mixed = m * onehot + (1.0 - m) * t
        return torch.where(ok, mixed, onehot)


def shift_teacher_probs(probs, shift, sign=None, k_min=None):
    """g2-b49 Quelle `b`: Verteilung [N, K] um `shift` [N] ganze Bereiche nach oben schieben
    (Rest-Margin des Folgezustands plus die bis dahin verbuchte Margin = Rest-Margin des
    Zustands). Was ueber den Rand faellt, sammelt sich im Randbereich (Raender offen wie die
    Zielbereiche). shift = 0 laesst die Zeile unveraendert.

    `sign` [N] (+1/-1) oder None: Perspektivwechsel. Ist am Folgezustand der andere Spieler am
    Zug, steht die Lehrer-Verteilung aus SEINER Sicht; Bereich j (Wert v = k_min + j) geht dann
    nach -v + shift. Allgemein: Ziel-Wert = sign * v + shift, Ziel-Bereich = Ziel-Wert - k_min
    (bei sign = +1 also j + shift wie ohne `sign`). Mit `sign` ist `k_min` Pflicht. None =
    Rechenweg ohne Spiegelung, unveraendert."""
    probs = probs.float()
    n, k = probs.shape
    s = torch.as_tensor(shift).reshape(-1, 1).to(probs.device).long()
    j = torch.arange(k, device=probs.device).view(1, -1)
    if sign is None:
        dest = (j + s).clamp(0, k - 1)
    else:
        if k_min is None:
            raise ValueError("shift_teacher_probs: sign braucht k_min")
        sg = torch.as_tensor(sign).reshape(-1, 1).to(probs.device).long()
        if bool(((sg != 1) & (sg != -1)).any()):
            raise ValueError("shift_teacher_probs: sign nur +1 oder -1")
        km = int(k_min)
        dest = (sg * (j + km) + s - km).clamp(0, k - 1)
    out = torch.zeros_like(probs)
    out.scatter_add_(1, dest, probs)
    return out


def margin_dist_loss(logits, margin_eff_final, margin_now, wdl_outcome, k_min: int, k_max: int,
                     residual: bool, rw=None, side_mix=None, form_sigma=None, form_teacher=None,
                     form_teacher_scope="form"):
    """(Verlust, Gewichtssumme). `rw` [N] oder None.

    `side_mix` [N, 2] = (lambda je Zeile, p_root = Wurzel-Siegwahrscheinlichkeit der
    Suche in [0,1]) oder None. None = Kreuzentropie wie in M1 (Bestandspfad, unveraendert).
    Mit Wert: zerlegte Kreuzentropie nach M1b (`margin_dist_decomposed_ce`).
    `form_sigma` [N] (Punkte) oder None: weiches Form-Ziel (g2-b47), nur mit `side_mix`.
    `form_teacher` = (Quellverteilung [N, K], mu [N], gueltig [N]) oder None (g2-b49).
    `form_teacher_scope` "form" (Bestand) oder "full" (`margin_dist_decomposed_ce`)."""
    _check_form_sigma(form_sigma, side_mix, form_teacher)
    idx, valid = margin_target_bins(margin_eff_final, margin_now, wdl_outcome, k_min, k_max,
                                    residual)
    idx = idx.to(logits.device)
    valid = valid.to(logits.device)
    if side_mix is None:
        ce = F.cross_entropy(logits, idx, reduction="none")
    else:
        ce = margin_dist_decomposed_ce(logits, idx, margin_now, k_min, k_max, residual,
                                       side_mix.to(logits.device), form_sigma=form_sigma,
                                       form_teacher=form_teacher,
                                       form_teacher_scope=form_teacher_scope)
    w = valid if rw is None else valid * rw.reshape(-1).to(logits.device).float()
    w_sum = w.sum()
    return (ce * w).sum() / w_sum.clamp(min=1e-6), float(w_sum.item())


def margin_dist_loss_by_round(logits, margin_eff_final, margin_now, wdl_outcome, k_min: int,
                              k_max: int, residual: bool, rounds, rw=None, side_mix=None,
                              num_rounds: int = 5, form_sigma=None, form_teacher=None,
                              form_teacher_scope="form"):
    """par.4k "selbstregelnd je Runde" (PREREG_entity_value_target.md): Verlust je Runde.

    Rueckgabe (L_r [R], W_r [R]): L_r = Mittel des Zeilenverlusts (gleiche Kreuzentropie,
    Maske und Gewichtung wie `margin_dist_loss`, also auch mit `side_mix` und einer
    Stichprobenmaske in `rw`) ueber die Zeilen der Runde r = 1..R, W_r = deren
    Gewichtssumme. Runden ohne gewichtete Zeile haben W_r = 0 und L_r = 0. Zeilen mit
    Runde ausserhalb 1..R fallen heraus (train.py prueft vor dem Lauf, dass es keine gibt).
    Das Gesamtmittel von `margin_dist_loss` ist sum_r W_r L_r / sum_r W_r.
    `form_sigma` wie bei `margin_dist_loss` (g2-b47, je Zeile, nur mit `side_mix`);
    `form_teacher` und `form_teacher_scope` ebenso (g2-b49, par.5b)."""
    _check_form_sigma(form_sigma, side_mix, form_teacher)
    idx, valid = margin_target_bins(margin_eff_final, margin_now, wdl_outcome, k_min, k_max,
                                    residual)
    idx = idx.to(logits.device)
    valid = valid.to(logits.device)
    if side_mix is None:
        ce = F.cross_entropy(logits, idx, reduction="none")
    else:
        ce = margin_dist_decomposed_ce(logits, idx, margin_now, k_min, k_max, residual,
                                       side_mix.to(logits.device), form_sigma=form_sigma,
                                       form_teacher=form_teacher,
                                       form_teacher_scope=form_teacher_scope)
    w = valid if rw is None else valid * rw.reshape(-1).to(logits.device).float()
    r = torch.as_tensor(rounds).reshape(-1).to(logits.device).long()
    ks = torch.arange(1, num_rounds + 1, device=logits.device).view(1, -1)
    onehot = (r.view(-1, 1) == ks).to(ce.dtype)                       # [N, R]
    w_r = (w.view(-1, 1) * onehot).sum(dim=0)
    l_r = ((ce * w).view(-1, 1) * onehot).sum(dim=0) / w_r.clamp(min=1e-6)
    return l_r, w_r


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


def soft_form_target(idx, side_mask, sigma):
    """g2-b47 (PREREG_entity_shared_base_towers.md par.5d): weiches Form-Ziel q [N, K].

    Bereich j (0..K-1) hat Breite 1 Punkt, Mitte j, Kanten j - 0,5 und j + 0,5; der unterste
    Bereich ist nach unten, der oberste nach oben OFFEN (wie die Zielbereiche,
    `margin_target_bins`). Roh: q_j = Phi((j + 0,5 - idx) / sigma) - Phi((j - 0,5 - idx) / sigma),
    eine Glocke um die Mitte des (ggf. am Rand gekappten) Zielbereichs `idx`. Danach auf
    `side_mask` beschnitten (die realisierte Seite des Zielbereichs) und auf Summe 1
    renormiert: keine Masse ueber die Sieg-Grenze. Der Zielbereich liegt immer auf seiner
    Seite, die Summe ist also > 0.
    Zeilen mit sigma <= 0 bekommen das harte Ziel (One-hot auf idx).

    `idx` [N] long, `side_mask` [N, K] bool, `sigma` [N] (Punkte). Gerechnet in float64;
    rechts der Mitte ueber die gespiegelte CDF (Phi(-a) - Phi(-b)), damit die Differenz
    zweier Werte nahe 1 nicht ausloescht. Rueckgabe float64, ohne Gradient (Ziel)."""
    with torch.no_grad():
        n, k = side_mask.shape
        device = side_mask.device
        dt = torch.float64
        c = idx.reshape(-1, 1).to(device=device, dtype=dt)
        s = torch.as_tensor(sigma).reshape(-1, 1).to(device=device, dtype=dt)
        hard = s <= 0.0
        s_safe = torch.where(hard, torch.ones_like(s), s)
        j = torch.arange(k, device=device, dtype=dt).view(1, -1)
        z_lo = (j - 0.5 - c) / s_safe
        z_hi = (j + 0.5 - c) / s_safe
        # Offene Raender: unterste Kante -inf, oberste +inf.
        z_lo[:, 0] = -float("inf")
        z_hi[:, -1] = float("inf")
        ndtr = torch.special.ndtr
        right = j > c
        q = torch.where(right, ndtr(-z_lo) - ndtr(-z_hi), ndtr(z_hi) - ndtr(z_lo))
        q = torch.where(side_mask.to(device), q.clamp(min=0.0), torch.zeros_like(q))
        q = q / q.sum(dim=1, keepdim=True).clamp(min=1e-300)
        onehot = F.one_hot(idx.reshape(-1).to(device).long(), k).to(dt)
        return torch.where(hard, onehot, q)


def margin_dist_decomposed_ce(logits, idx, margin_now, k_min: int, k_max: int, residual: bool,
                              side_mix, form_sigma=None, form_teacher=None,
                              form_teacher_scope="form"):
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
    bleibt; ohne Kappung ist sie gleich dem Sieg (Vorzeichen von M*).

    g2-b47: mit `form_sigma` [N] (Punkte) wird (ii) zur Kreuzentropie gegen das weiche Ziel
    q = `soft_form_target(idx, Seite S_t, form_sigma)`:
      (ii') -sum_k q_k * (log p_k - log P(S_t)),
    q ist nur auf S_t positiv und summiert dort zu 1. Bei sigma <= 0 ist q One-hot und
    (ii') gleich (ii). `form_sigma=None` = Bestandspfad.

    g2-b49: mit `form_teacher` = (Quellverteilung [N, K], mu [N], gueltig [N]) ist q =
    `teacher_form_target` (mu * One-hot + (1 - mu) * Quelle auf S_t); sonst wie g2-b47.

    `form_teacher_scope` (PREREG_entity_g2_window.md par.5b, ENTSCHEID 2026-12-08): "form" =
    Bestand wie oben (Lehrer nur in der Form, Rechenweg unveraendert). "full" (nur mit
    `form_teacher` wirksam): je Zeile
      mu * L_bestand + (1 - mu) * CE_T,
    L_bestand = zerlegter Verlust OHNE Lehrer (Seiten-Term gegen s plus Form-Term gegen das harte
    Ziel), CE_T = -sum_k T_k * log p_k ueber ALLE Bereiche gegen die unbeschnittene
    Lehrer-Verteilung T (keine Seiten-Maske, keine Renormierung; T_k = 0 -> Term exakt 0).
    Zeilen ohne gueltigen Lehrer-Eintrag bekommen L_bestand."""
    _check_form_teacher_scope(form_teacher_scope)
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
    log_side = torch.where(y_bool, log_pos, log_neg)
    if form_teacher is not None and form_teacher_scope == "full":
        # par.5b ENTSCHEID 2026-12-08: Lehrer ueber die GANZE Verteilung, nicht nur die Form.
        log_pt = logits.gather(1, idx.view(-1, 1)).view(-1) - logz
        base = bce - (log_pt - log_side)
        _t_probs, _t_mu, _t_valid = form_teacher
        t = _t_probs.to(device=logits.device, dtype=logits.dtype).clamp(min=0.0)
        log_p = logits - logz.view(-1, 1)
        # Koeffizient 0 -> Term exakt 0 (kein 0 * log p).
        ce_t = -torch.where(t > 0, t * log_p, torch.zeros_like(log_p)).sum(dim=1)
        mu = torch.as_tensor(_t_mu, dtype=logits.dtype, device=logits.device).reshape(-1)
        mu = mu.expand(n) if mu.numel() == 1 else mu
        mixed = mu * base + (1.0 - mu) * ce_t
        ok = torch.as_tensor(_t_valid, device=logits.device).reshape(-1).bool()
        return torch.where(ok, mixed, base)
    if form_sigma is None and form_teacher is None:
        log_pt = logits.gather(1, idx.view(-1, 1)).view(-1) - logz
        return bce - (log_pt - log_side)
    # g2-b47: weiches Form-Ziel, beschnitten auf die realisierte Seite S_t.
    side_t = torch.where(y_bool.view(-1, 1), pos, neg)
    if form_teacher is not None:  # g2-b49
        _t_probs, _t_mu, _t_valid = form_teacher
        q = teacher_form_target(idx, side_t, _t_probs, _t_mu, _t_valid).to(logits.dtype)
    else:
        q = soft_form_target(idx, side_t, form_sigma).to(logits.dtype)
    log_p = logits - logz.view(-1, 1)
    # Koeffizient 0 -> Term exakt 0 (kein 0 * log p der Gegenseite).
    terms = torch.where(q > 0, q * (log_p - log_side.view(-1, 1)), torch.zeros_like(log_p))
    return bce - terms.sum(dim=1)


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


def value_subsample_mask_by_game(game_index, period: int, epoch: int, seed: int):
    """Maske [N] float32 auf PARTIE-Ebene (g2-b31, evaluations/PREREG_entity_g2_window.md,
    Absatz "g2-b31: Wert-Unterstichprobe auf Partie-Ebene").

    Jede Partie g traegt den Margin-Wertverlust mit ALLEN ihren Zeilen in genau jeder
    `period`-ten Epoche, sonst mit keiner: Zeile zaehlt, wenn
    epoch % period == offset_g, offset_g = floor(hash(g, Seed) * period). Der Versatz haengt
    NICHT an der Epoche, darum ist jede Partie in `period` aufeinanderfolgenden Epochen genau
    einmal dran (in 8 Epochen bei period 4 genau 2-mal). `epoch` zaehlt wie in train.py
    (0-basiert, `for epoch in range(start_epoch, epochs)`); die Zaehlung ist fuer die
    Eigenschaft "genau einmal je period Epochen" gleichgueltig, sie legt nur fest, WELCHE
    Partien in einer gegebenen Epoche dran sind. period = 1 ergibt ueberall 1."""
    import numpy as np
    if isinstance(period, bool) or int(period) != period or int(period) < 1:
        raise ValueError(f"period={period!r}: ganze Zahl >= 1 erwartet")
    period = int(period)
    g = torch.as_tensor(game_index).reshape(-1).long().numpy()
    n = g.size
    if n == 0 or period == 1:
        return torch.ones(n, dtype=torch.float32)
    salt_game = 0x67616D65  # eigenes Salz, unabhaengig von den Zeilen-Masken
    offset = np.floor(_hash_u01(g, int(seed), salt_game) * period).astype(np.int64)
    offset = np.minimum(offset, period - 1)  # Schutz gegen u = 1 - eps bei Rundung
    take = offset == (int(epoch) % period)
    return torch.from_numpy(take.astype(np.float32))


def value_subsample_mask_by_round(game_index, rounds, q_by_round, epoch: int, seed: int):
    """Maske [N] float32 wie `value_subsample_mask`, aber mit einem q je Runde
    (PREREG_entity_value_target.md par.4j, "q je Runde", Nutzer 2026-12-01).

    Gezogen wird je Gruppe (Partie, Runde): k = floor(q_r * n_(g,r) + u), u aus
    (Gruppe, Epoche, Seed); Zeilen einer Runde mit q_r = 1 zaehlen alle. Die Gruppen
    muessen zusammenhaengen: innerhalb einer Partie steigen die Runden nicht ab
    (Zeilen in Record-Reihenfolge). Runden ausserhalb 1..5 -> Fehler."""
    import numpy as np
    qs = [float(x) for x in q_by_round]
    if len(qs) != 5:
        raise ValueError(f"q je Runde braucht 5 Werte (R1..R5), nicht {len(qs)}")
    for x in qs:
        if not (0.0 < x <= 1.0):
            raise ValueError(f"q je Runde: {x!r} ausserhalb (0, 1]")
    g = torch.as_tensor(game_index).reshape(-1).long().numpy()
    r = torch.as_tensor(rounds).reshape(-1).long().numpy()
    n = g.size
    if n != r.size:
        raise ValueError("game_index und rounds verschieden lang")
    if n == 0:
        return torch.ones(0, dtype=torch.float32)
    if bool(((r < 1) | (r > 5)).any()):
        raise ValueError("q je Runde: Runden ausserhalb 1..5")
    grp = g * 8 + r
    if n > 1 and bool((grp[1:] < grp[:-1]).any()):
        raise ValueError("(Partie, Runde) muss nicht fallend sein (zusammenhaengende Gruppen)")
    starts = np.flatnonzero(np.r_[True, grp[1:] != grp[:-1]])
    sizes = np.diff(np.r_[starts, n])
    pos = np.arange(n) - np.repeat(starts, sizes)
    q_grp = np.asarray(qs, dtype=np.float64)[r[starts] - 1]
    salt_k, salt_row = 0x6B6752, 0x726F7752
    u_grp = _hash_u01(grp[starts], int(epoch), int(seed), salt_k)
    k_grp = np.where(q_grp >= 1.0, sizes, np.floor(q_grp * sizes + u_grp)).astype(np.int64)
    key = _hash_u01(grp, pos, int(epoch), int(seed), salt_row)
    order = np.lexsort((key, grp))
    rank = np.empty(n, dtype=np.int64)
    rank[order] = np.arange(n) - np.repeat(starts, sizes)
    take = rank < np.repeat(k_grp, sizes)
    return torch.from_numpy(take.astype(np.float32))


# ---------------------------------------------------------------------------
# Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k): Rundenbloecke R1..R4 des
# Margin-Kopfs (`Mosaic2DNet` mit `margin_round_blocks` != "none").
# ---------------------------------------------------------------------------

def margin_round_block_loss(round_logits, margin_eff_final, margin_now, wdl_outcome, k_min: int,
                            k_max: int, residual: bool, rounds, rw=None, side_mix=None,
                            form_sigma=None, form_teacher=None, form_teacher_scope="form"):
    """Verlust der Rundenbloecke. `round_logits` [N, B, K] (B = Zahl der Bloecke, Block b
    gehoert zu Runde b + 1).

    Rueckgabe (L_b [B], W_b [B]): Block b sieht NUR Zeilen seiner Runde; L_b = Mittel des
    Zeilenverlusts dort, mit derselben Kreuzentropie, Maske, Beimischung (`side_mix`) und
    Gewichtung (`rw`, also auch Wertgewicht und Stichprobenmaske) wie der Hauptausgang
    (`margin_dist_loss_by_round`). Zeilen anderer Runden (R5) tragen nichts bei; ein Block
    ohne Zeile im Batch hat L_b = 0 und W_b = 0. Je Zeile wird der Block ihrer Runde
    ausgewaehlt, damit die Kreuzentropie nur einmal je Zeile gerechnet wird; Gradient
    bekommt nur dieser Block. `form_sigma` je Zeile wie beim Hauptausgang (g2-b47)."""
    n, nb, _ = round_logits.shape
    r = torch.as_tensor(rounds).reshape(-1).to(round_logits.device).long()
    pick = (r - 1).clamp(0, nb - 1)
    logits = round_logits[torch.arange(n, device=round_logits.device), pick]
    return margin_dist_loss_by_round(logits, margin_eff_final, margin_now, wdl_outcome, k_min,
                                     k_max, residual, r, rw=rw, side_mix=side_mix,
                                     num_rounds=nb, form_sigma=form_sigma,
                                     form_teacher=form_teacher,
                                     form_teacher_scope=form_teacher_scope)
