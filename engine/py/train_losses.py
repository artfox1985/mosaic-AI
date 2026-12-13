# -*- coding: utf-8 -*-
"""Bausteine des Verlusts von `train._train_one_epoch` / `train._validate_one_epoch`.

Hier wohnt, WIE aus Netzausgabe und Ziel eine Zahl wird: `LossSetup`/`RoleWeights`, die
Verlustterme (Policy, Mond, Wert, Punkte, Gegnerpunkte), ihre Summe und die Validierungs-
Summen. `train.py` ist Ablaufsteuerung (Batch holen, Bausteine in fester Reihenfolge rufen,
Optimierer, Summen fuehren) und importiert die Namen zurueck, damit `train.LossSetup`,
`train.role_weighted_loss` usw. fuer Tests und Werkzeuge weiter greifen.

Entstanden als Refactor ohne Verhaltensaenderung (wortgleiche Operationen in gleicher
Reihenfolge, Trainingslauf bitgleich). Ein neuer Verlust-Arm kommt in ein EIGENES Modul
nach dem Muster von `policy_certainty.py` und wird hier nur eingehaengt (CLAUDE.md,
"Ausfuehrungsdateien wachsen nicht mit jedem Arm"), nicht in die Epochenschleifen.
"""
from __future__ import annotations

from dataclasses import dataclass

import torch
import torch.nn.functional as F

from config import MARGIN_ROUND_BLOCKS
from margin_dist import margin_dist_loss, margin_dist_loss_by_round, margin_round_block_loss
from neural_net import named_outputs, unpack_planes_batch, unpack_masks_batch
from policy_certainty import certainty_weight_factor


def plackett_luce_moon_loss(pred_moon, moon_targets):
    """Negative Log-Likelihood der DFS-Referenz-Reihenfolge unter einem
    Plackett-Luce-Modell über die 5 rohen Moon-Head-Scores (sequenzieller
    Softmax über die jeweils noch nicht platzierten, ursprünglich vorhandenen
    Farben – Rust-Pendant: net_mcts.rs::plackett_luce_prob, hier differenzierbar
    fürs Training). `moon_targets`: je Farbe der Rang (0=zuerst…4=zuletzt) oder
    -1 (Farbe nicht in der Restmenge dieses Samples). Gibt (B,) NLL zurück –
    Zeilen ohne jede gültige Farbe (kein Sonnenzug) liefern 0.
    Nutzt -1e9 statt -inf als Masken-Wert: nach der Max-Subtraktion in
    log_softmax bleibt eine vollständig maskierte Zeile ein wohldefiniertes
    Gleichverteilungs-Softmax (kein NaN), unabhängig davon ob ihr Beitrag
    später über `has_rank_t` verworfen wird."""
    present = moon_targets >= 0                      # (B,5) bool
    placed = torch.zeros_like(present)
    total_nll = torch.zeros(moon_targets.shape[0], device=moon_targets.device)
    for t in range(5):
        is_rank_t = present & (moon_targets == t)     # (B,5): genau 1 True je Zeile, falls Rang t existiert
        has_rank_t = is_rank_t.any(dim=1)
        avail = present & (~placed)
        masked_logits = pred_moon.masked_fill(~avail, -1e9)
        log_probs = F.log_softmax(masked_logits, dim=1)
        step_nll = -(log_probs * is_rank_t.float()).sum(dim=1)
        total_nll = total_nll + torch.where(has_rank_t, step_nll, torch.zeros_like(step_nll))
        placed = placed | is_rank_t
    return total_nll


def _unpack_optional_outputs(model, out_tuple):
    """Die OPTIONALEN Ausgaben von `model(...)`: `points_dist`-Logits (Task #12),
    `value_wdl_logits` (Task #34), `opp_points` (Task #28). Seit K7
    (2026-11-30) per NAME (`neural_net.named_outputs`), nicht mehr per Index
    hinter festen fuenf Ausgaengen -- `moon` ist optional, `ownership` und
    `endgame` gibt es nicht mehr. Gibt `(pred_points_logits,
    pred_value_wdl_logits, pred_opp_points)` zurueck, je `None` wenn nicht
    vorhanden."""
    heads = named_outputs(model, out_tuple)
    return heads.get("points_dist"), heads.get("value_wdl_logits"), heads.get("opp_points")


@dataclass(frozen=True)
class LossSetup:
    """Wie der Verlust gerechnet wird -- die Knoepfe, die BEIDE Epochen-
    Durchgaenge brauchen.

    Ein Buendel, kein Sammelbeutel: jedes Feld beantwortet dieselbe Frage
    ("wie wird aus Netzausgabe und Ziel eine Zahl?"). Ohne dieses Buendel
    haette `_train_one_epoch` 21 und `_validate_one_epoch` 20 Parameter --
    eine Naht, die so breit ist, ist keine.

    `frozen`, weil sich innerhalb eines Laufs keiner dieser Werte aendert;
    ein versehentliches Zuweisen im Durchgang faellt damit sofort auf.
    """
    exclude_round5: bool
    value_weight: float
    points_weight: float
    moon_loss_weight: float
    mse_loss: object
    # Ast M (`--value-head margin`, margin_dist.py): (k_min, k_max, residual) oder
    # None = AUS. Mit Wert haengen `margin_eff_final`/`margin_now` im Batch (hinter
    # `final_margin`, vor dem Wertgewicht), und der Wertverlust ist die
    # Kreuzentropie ueber die Margin-Bereiche.
    margin_dist: object = None
    # par.4k (`--loss-weighting`, loss_weighting.py): `UncertaintyLossWeights` oder
    # None = fixed. Bei None bleibt die Verlustsumme Operation fuer Operation die
    # bisherige (Handgewichte value_weight/points_weight).
    loss_weights: object = None
    # Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k, `--margin-round-blocks`):
    # "none" = Bestand (kein Blockverlust, Summe Operation fuer Operation die bisherige),
    # sonst Verlust der vier abgekoppelten Rundenbloecke mit Gewicht `value_weight` je Block.
    margin_round_blocks: str = "none"
    # g2-b47 (PREREG_entity_shared_base_towers.md par.5d, `--margin-form-sigma` bzw.
    # `--margin-form-sigma-by-round`): Glockenbreite des weichen Form-Ziels je Runde R1..R5
    # (Tupel aus fuenf Werten in Punkten; eine feste Breite steht fuenfmal darin) oder
    # None = hartes Form-Ziel, Bestand bitgleich (margin_dist.py bekommt `form_sigma=None`).
    margin_form_sigma_by_round: object = None
    # g2-b49 (PREREG_entity_shared_base_towers.md par.5d, `--margin-form-teacher`): (Tabelle der
    # Lehrer-Verteilungen [M, K] float16, mu) oder None = hartes Form-Ziel, Bestand bitgleich.
    # Die Tabelle gilt fuer den Datensatz, dessen `margin_form_teacher_ref` auf sie zeigt; die
    # Validierung bekommt deshalb ein eigenes Setup (`val_loss_setup`).
    margin_form_teacher: object = None
    # Geltungsbereich des Lehrer-Ziels (PREREG_entity_g2_window.md par.5b, ENTSCHEID 2026-12-08,
    # `--margin-form-teacher-scope`): "form" = Bestand (Lehrer nur in der Form, bitgleich),
    # "full" = mu * Bestandsverlust + (1 - mu) * Kreuzentropie gegen die ganze Lehrer-Verteilung.
    margin_form_teacher_scope: str = "form"
    # Verlustgewichte je Rolle (g2-b32/g2-b33/g2-b35, PREREG_entity_g2_window.md Absatz "Zwei
    # eigens trainierte Tuerme"): `RoleWeights` oder None = Bestand. Bei None bleibt die
    # Verlustsumme Operation fuer Operation die bisherige; mit Wert bildet
    # `role_weighted_loss` die Summe, und ein Term mit Gewicht 0 wird NICHT addiert (kein
    # Gradient, auch kein 0 * NaN), aber weiter berechnet und protokolliert.
    role_weights: object = None
    # g4 T4 (policy_certainty.py, `--policy-certainty-measure/-alpha`): (Mass, alpha) oder None =
    # Bestand, bitgleich (der Block unten wird dann ganz uebersprungen).
    policy_certainty: object = None


@dataclass(frozen=True)
class RoleWeights:
    """Gewichte der vier Verluste, wie sie in die Summe eingehen (`role_weighted_loss`).

    policy: Faktor auf den Policy-Verlust (einschliesslich Mondterm, der auf `p_loss`
    addiert ist); value/points: die wirksamen Handgewichte (`--value-weight`/
    `--points-weight` bzw. config.py); opp_points: `--opp-points-weight`, ungesetzt
    gleich points (Bestand: Gegnerpunkte haengen am Punktegewicht)."""
    policy: float
    value: float
    points: float
    opp_points: float


def role_weighted_loss(p_loss, v_loss, points_loss, opp_loss, role_weights):
    """Gesamtverlust mit Rollengewichten (nur mit --loss-weighting fixed; train() bricht
    sonst ab). Ein Term mit Gewicht 0 wird uebersprungen: die Parameter, die nur er
    erreicht, bekommen grad None, der Rumpf bekommt von ihm nichts. Gewicht 1,0 beim Policy-
    Term multipliziert nicht (p_loss unveraendert). Alle Gewichte 0 ->
    ValueError (train() faengt das vorher mit Meldung ab)."""
    rw = role_weights
    terms = []
    if rw.policy != 0.0:
        terms.append(p_loss if rw.policy == 1.0 else rw.policy * p_loss)
    if rw.value != 0.0:
        terms.append(rw.value * v_loss)
    if rw.points != 0.0:
        terms.append(rw.points * points_loss)
    if rw.opp_points != 0.0:
        terms.append(rw.opp_points * opp_loss)
    if not terms:
        raise ValueError("role_weighted_loss: alle Verlustgewichte 0, nichts zu lernen")
    loss = terms[0]
    for t in terms[1:]:
        loss = loss + t
    return loss


def towers_phase1_self_weighting(towers_phase, policy_weight, value_weight, points_weight,
                                 opp_points_weight, loss_weighting: str) -> bool:
    """par.5b (PREREG_entity_shared_base_towers.md, "Verlustgewichte der Hilfskoepfe werden selbst
    eingestellt"): Tuerme Phase 1 mit selbstregelnden Gewichten. Die Policy bleibt Bezug mit
    Gewicht 1, das Wertgewicht bleibt 0 (S3 ruht, kein s fuer den Wert); selbstregelnd sind nur
    points und, mit Kopf, opp_points (Start s = -ln(Punktegewicht), loss_weighting.py). Nur je Kopf
    (`uncertainty_heads`), nicht je Runde (das braucht den Wertverlust); kein eigenes
    Gegnerpunkte-Gewicht (es startete sonst nicht am Punktegewicht)."""
    return (towers_phase == 1 and loss_weighting == "uncertainty_heads"
            and float(policy_weight) == 1.0 and opp_points_weight is None
            and float(value_weight) == 0.0 and float(points_weight) > 0.0)


def role_weights_error(policy_weight, value_weight, points_weight, opp_points_weight,
                       opp_points_head: bool, loss_weighting: str,
                       towers_phase=None):
    """Pruefung der Rollengewichte VOR dem Datenaufbau; Rueckgabe Fehlertext oder None.
    `value_weight`/`points_weight` sind die WIRKSAMEN Werte (nach config.py-Default),
    `opp_points_weight` None = folgt points (Bestand). `towers_phase` (None = kein Tuerme-Netz,
    Bestand) gibt die eine Ausnahme der Sperre unten frei: Tuerme Phase 1 mit Wertgewicht 0 und
    selbstregelnden Hilfskoepfen (`towers_phase1_self_weighting`)."""
    for name, w in (("--policy-weight", policy_weight), ("--opp-points-weight", opp_points_weight)):
        if w is not None and not (float(w) >= 0.0):
            return f"{name} {w!r} ungueltig, erlaubt ist >= 0."
    if opp_points_weight is not None and not opp_points_head:
        return "--opp-points-weight ohne --opp-points-head (Knopf ohne Wirkung)."
    opp_eff = float(points_weight) if opp_points_weight is None else float(opp_points_weight)
    deviates = (float(policy_weight) != 1.0 or opp_points_weight is not None
                or float(value_weight) == 0.0 or float(points_weight) == 0.0)
    if deviates and towers_phase1_self_weighting(towers_phase, policy_weight, value_weight,
                                                 points_weight, opp_points_weight, loss_weighting):
        deviates = False
    if loss_weighting != "fixed" and deviates:
        return ("--policy-weight/--opp-points-weight bzw. Gewicht 0 bei Wert oder Punkten "
                "laufen nur mit --loss-weighting fixed (die selbstregelnden Gewichte starten bei "
                "-ln(Handgewicht) und kennen kein Policy-Gewicht).")
    if (float(policy_weight) == 0.0 and float(value_weight) == 0.0 and float(points_weight) == 0.0
            and (opp_eff == 0.0 or not opp_points_head)):
        return "alle Verlustgewichte 0 (Policy, Wert, Punkte, Gegnerpunkte): nichts zu lernen."
    return None


def _margin_form_sigma_rows(loss_setup, rounds, device):
    """g2-b47: Glockenbreite je Zeile [N] aus der Runde der Zeile, oder None (hartes Form-Ziel,
    Bestand). Runden ausserhalb 1..5 prueft train() vor dem Lauf (`--margin-form-sigma-by-round`);
    bei fester Breite stehen alle fuenf Werte gleich, die Kappung ist dann wirkungslos."""
    if loss_setup.margin_form_sigma_by_round is None:
        return None
    table = torch.tensor(loss_setup.margin_form_sigma_by_round, dtype=torch.float32, device=device)
    r = torch.as_tensor(rounds).reshape(-1).to(device).long()
    return table[(r - 1).clamp(0, table.numel() - 1)]


def _margin_form_teacher_rows(loss_setup, teacher_ref, device):
    """g2-b49: (Quellverteilung [B, K], mu [B], gueltig [B]) fuer `margin_dist` oder None
    (hartes Form-Ziel, Bestand). `teacher_ref` ist der Verweis aus dem Batch-Tupel."""
    if loss_setup.margin_form_teacher is None or teacher_ref is None:
        return None
    from margin_form_teacher import form_teacher_for_batch
    table, mu = loss_setup.margin_form_teacher
    # k_min fuer die Spiegelung am Spielerwechsel (Quelle next_round, margin_form_teacher.py).
    return form_teacher_for_batch(table, teacher_ref, mu, device, k_min=loss_setup.margin_dist[0])


# ── Bausteine von `_train_one_epoch` / `_validate_one_epoch` ────────────────
# Wortgleich aus den Epochenschleifen herausgeloest (Refactor ohne Verhaltensaenderung): gleiche
# Operationen, gleiche Reihenfolge, gleiche Operanden; die Schleifen in train.py rufen sie in der
# bisherigen Reihenfolge auf.

def split_batch_extras(batch, dataset, device, keep_value_subsample):
    """Trennt die angehaengten Zusatzfelder vom Batch-Tupel ab (von hinten nach vorn: Wertgewicht,
    Lehrer-Verweis, Stichprobenmaske, Seitenbeimischung, M* und m_now). Gibt `(batch, value_w,
    teacher_ref, value_sub, margin_mix, margin_eff, margin_now)` zurueck, je `None` ohne Feld.
    `keep_value_subsample` False (Validierung): die Stichprobenmaske wird nur abgeschnitten
    (M1c, in der Validierung nie gesetzt), nicht aufs Geraet gebracht."""
    # par.5d (PREREG_asymmetric_selfplay.md, MOSAIC_MASK_DICE_PHASE_VALUE):
    # das Wertgewicht steht HINTER der Endmarge, wird also zuerst abgetrennt.
    value_w = None
    if getattr(dataset, "value_weights", None) is not None:
        value_w = batch[-1]
        batch = batch[:-1]
    # g2-b49: Verweis auf die Lehrer-Verteilung, hinter der Stichprobenmaske, vor dem
    # Wertgewicht (corpus_dataset.py). Ohne Lehrer kein Zugriff (Bestand).
    teacher_ref = None
    if getattr(dataset, "margin_form_teacher_ref", None) is not None:
        teacher_ref = batch[-1]
        batch = batch[:-1]
    # M1b: (lambda, p_root) steht hinter m_now, vor dem Wertgewicht; nur nach
    # `prepare_margin_side_mix` (--value-head margin mit --value-target-lambda-by-round).
    # M1c: 0/1-Maske des Margin-Wertverlusts, hinter (lambda, p_root).
    value_sub = None
    if getattr(dataset, "value_subsample_w", None) is not None:
        if keep_value_subsample:
            value_sub = batch[-1].to(device).float().view(-1)
        batch = batch[:-1]
    margin_mix = None
    if getattr(dataset, "margin_side_mix", None) is not None:
        margin_mix = batch[-1].to(device).float()
        batch = batch[:-1]
    # Ast M: M* und m_now stehen hinter `final_margin`, vor dem Wertgewicht.
    margin_eff = margin_now = None
    if getattr(dataset, "margin_eff_final", None) is not None:
        margin_eff, margin_now = batch[-2].to(device).float(), batch[-1].to(device).float()
        batch = batch[:-2]
    return batch, value_w, teacher_ref, value_sub, margin_mix, margin_eff, margin_now


def prepare_base_batch(batch, dataset, device, encoder, pre_unpacked):
    """Basis-Tupel (nach `split_batch_extras`) entpacken und aufs Geraet bringen. Gibt `(planes,
    states, targets_p, targets_v, masks, moon_targets, pol_w, targets_points, rounds,
    targets_opp_points, opp_mask, targets_v_wdl, wdl_outcome)` zurueck; `moon_targets` und
    `rounds` bleiben wie im Bestand auf dem Quellgeraet (die Verbraucher holen sie selbst)."""
    # MosaicDataset liefert planes VORAN, dann das Basis-Tupel
    # (`corpus_dataset.py::MosaicDataset.__getitem__`). Die Felder
    # opp_points/WDL/Ranking existieren immer, werden nur ggf. nicht im
    # Loss genutzt (die Ranking-Felder gar nicht mehr: Arm entfernt). K7 (2026-11-30): ownership und endgame_margin/-mask
    # sind entfallen, der flache Encoder ebenso (encoder ist hier immer "2d").
    if encoder == "2d":
        (planes, states, targets_p, targets_v, masks, moon_targets, pol_w, targets_points,
         rounds, targets_opp_points, opp_mask,
         targets_v_wdl, wdl_outcome,
         _rank_ids, _rank_q, _rank_mask) = batch
        # RAM-Optimierung v21 (Bitpacking): liegt der Cache gepackt
        # vor (`dataset.bitpacked`, Standard seit diesem Feature),
        # kommt `planes` als [B,342]-Bytes statt [B,76,6,6] aus dem
        # DataLoader -- EINMAL pro Batch entpackt, NOCH VOR dem
        # Device-Move (Micro-Benchmark in neural_net.py zeigt diese
        # Reihenfolge als schnellsten Pfad, siehe
        # `unpack_planes_batch`-Kommentar). Alt-Cache/
        # MOSAIC_CACHE_NOPACK=1 -> `bitpacked=False`, `planes` ist
        # bereits [B,76,6,6] wie bisher, Aufruf entfaellt.
        if dataset.bitpacked and not pre_unpacked:
            planes = unpack_planes_batch(planes)
        # RAM-Optimierung v20: Cache liefert kompakte Typen (planes
        # uint8, states/policies fp16, masks uint8) -- Cast auf
        # float32 erst NACH dem Device-Move (billig, spart Transfer).
        # `.float()` ist fuer Alt-Caches in float32 ein No-op.
        planes = planes.to(device).float()
    else:
        raise ValueError(f"encoder={encoder!r}: nur '2d' (K7, flacher Encoder entfernt)")
    # RAM-Optimierung v21 (Bitpacking): masks-Entpacken analog zu
    # planes oben, UNABHAENGIG vom Encoder (masks gehoeren zum
    # Basis-Tupel, siehe MosaicDataset.__getitem__).
    if dataset.bitpacked and not pre_unpacked:
        masks = unpack_masks_batch(masks)
    states    = states.to(device).float()
    targets_p = targets_p.to(device).float()
    targets_v = targets_v.to(device)
    targets_points = targets_points.to(device)
    targets_opp_points = targets_opp_points.to(device)
    opp_mask = opp_mask.to(device)
    targets_v_wdl = targets_v_wdl.to(device)
    wdl_outcome = wdl_outcome.to(device)
    masks     = masks.to(device).float()
    pol_w     = pol_w.to(device)
    return (planes, states, targets_p, targets_v, masks, moon_targets, pol_w, targets_points,
            rounds, targets_opp_points, opp_mask, targets_v_wdl, wdl_outcome)


def policy_loss(pred_p, masks, targets_p, pol_w, rounds, loss_setup, device, apply_certainty):
    """Policy-Verlust mit Maske. Gibt `(p_loss, rw)` zurueck; `rw` ist das Zeilengewicht
    (--exclude-round5) oder None und geht in die Wert-artigen Verluste weiter.
    `apply_certainty` True nur im Training (g4 T4), die Validierung gewichtet nicht."""
    # Policy Loss mit Masking:
    # Illegale Aktionen aus pred_p rausrechnen, dann renormalisieren
    masked_logits = pred_p + (masks - 1) * 1e9   # illegale Aktionen auf -inf
    log_probs = F.log_softmax(masked_logits, dim=1)

    per_sample_ce = -torch.sum(targets_p * log_probs, dim=1)   # (B,)
    # Policy-Loss NUR auf echten Drafting-Schritten (pol_w=1); Tiling/Start-
    # One-Hot-Steps (pol_w=0) macht der DFS-Solver -- sie wuerden sonst den
    # Policy-Head mit Tiling-Aktionen fluten und die Drafting-Priors ruinieren.
    # Task #15 B (2026-07-28): Runde-5-Samples optional komplett aus
    # dem Loss nehmen. Das Netz wird in Runde 5 NIE konsultiert
    # (net_mcts.rs:2265 bypassed den Suchpfad zu round5::choose_action,
    # der R4-Bootstrap nutzt round5::exact_round5_outcome) -- ~17% der
    # Value- und ~15% der Policy-Samples gehen dort in Entscheidungen,
    # die ein exakter Alpha-Beta-Solver trifft. Praezedenzfall: pol_w=0
    # fuer Tiling-Schritte, weil das der DFS-Solver macht.
    rw = (rounds.to(device) != 5).float() if loss_setup.exclude_round5 else None

    w = pol_w if rw is None else pol_w * rw

    # g4 T4: Gewichtung nach Zielsicherheit (policy_certainty.py), nur im Training.
    if apply_certainty and loss_setup.policy_certainty is not None:
        w = w * certainty_weight_factor(targets_p, masks, w, *loss_setup.policy_certainty)
    p_loss = (per_sample_ce * w).sum() / w.sum().clamp(min=1e-6)
    return p_loss, rw


def fold_value_weight(rw, value_w, device):
    """par.5d: Wertmaske der Wuerfelphase. Faltet das Wertgewicht in `rw`,
    NACHDEM das Policy-Gewicht `w` gebildet ist -- ab hier wirkt `rw` nur
    noch auf die Wert-artigen Verluste (Wert/WDL, Margen-Schwellen, Punkte,
    Gegnerpunkte), genau der Weg von --exclude-round5. Ohne Feld `None`,
    `rw` bleibt unberuehrt (Bestand byte-identisch)."""
    if value_w is not None:
        _vw = value_w.to(device).float().view(-1)
        rw = _vw if rw is None else rw * _vw
    return rw


def row_weight_columns(rw):
    """`(rw2, denom)`: Zeilengewicht als Spalte und seine Summe (>= 1e-6), je None ohne `rw`."""
    rw2 = rw.view(-1, 1) if rw is not None else None
    denom = rw2.sum().clamp(min=1e-6) if rw2 is not None else None
    return rw2, denom


def add_moon_term(p_loss, pred_moon, moon_targets, loss_setup, device):
    """Moon-Order Loss direkt zu Policy-Loss, seit --moon-loss-weight mit
    EINEM Hyperparameter (Default 1.0 = Bestandsverhalten). Gibt das neue `p_loss` zurueck."""
    # Plackett-Luce-NLL statt MSE-auf-Raengen: der moon_order_head liefert
    # jetzt echte Praeferenz-SCORES, die net_mcts.rs zur Suchzeit direkt als
    # P(Order)-Verteilung nutzt (statt einer blossen Rang-Regression).
    #
    # Warum abschaltbar (PREREG_implementation_review_unprimed.md Befund 2,
    # 2026-08-20): `moon_order_target` ist ein belegter No-Op --
    # `self_play.rs:678-685` bewertet alle Permutationen mit
    # `solve_round_final_score`, das nur `players[pi]` liest, waehrend die
    # Mondreihenfolge in `state.factories` lebt; alle Permutationen scoren
    # identisch, `perms[0]` (rohe Beutelreihenfolge) gewinnt. Der Kopf
    # trainiert also auf Rauschen und zieht dabei laut Task #38 potenziell
    # ~1/3 des Policy-Gradienten.
    #
    # Bei Gewicht 0.0 wird der Term GANZ uebersprungen (keine
    # 5-Schritt-Schleife) -- NICHT wegen NaN-Gefahr. GEPRUEFT 2026-08-30 an
    # einem Batch ohne jeden Sonnenzug: `plackett_luce_moon_loss` selbst
    # liefert dort saubere Nullen (sie maskiert mit -1e9 statt -inf, eine
    # vollstaendig maskierte Zeile bleibt ein wohldefiniertes
    # Gleichverteilungs-Softmax, und `torch.where(has_rank_t, ...)`
    # verwirft ihren Beitrag). NaN entsteht erst aus `.mean()` einer LEEREN
    # Auswahl -- und genau davor steht seit jeher der `sun_mask.any()`-
    # Guard unten. Die Falle ist also real nur OHNE diesen Guard; das
    # Ueberspringen bei 0.0 ist eine Kosten-, keine Korrektheitsmassnahme.
    # K7: ohne Mondkopf (Default neuer Netze) gibt es keinen Mondverlust.
    if loss_setup.moon_loss_weight > 0.0 and pred_moon is not None:
        moon_targets = moon_targets.to(device)
        # BUGFIX: sun_mask pruefte zuvor nur Spalte 0 (blau) auf >=0 -- das
        # schloss gueltige Sonnenzug-Samples aus, deren Restfarben blau nicht
        # enthielten (z.B. remaining=[gelb,rot]), und verzerrte den Loss
        # systematisch zugunsten blau-haltiger Samples. Jetzt: irgendeine Spalte.
        sun_mask = (moon_targets >= 0).any(dim=1)
        if sun_mask.any():
            moon_nll = plackett_luce_moon_loss(pred_moon, moon_targets)
            p_loss = p_loss + loss_setup.moon_loss_weight * moon_nll[sun_mask].mean()
    return p_loss


def plain_value_loss(loss_setup, pred_v, pred_value_wdl_logits, targets_v, targets_v_wdl,
                     rw, rw2, denom):
    """Wertverlust ohne Margin-Kopf (WDL-BCE bzw. MSE), Training und Validierung gleich."""
    # Task #34: bei aktivem WDL-Kopf ist der Value-Verlust eine
    # Kreuzentropie mit WEICHEN Labels statt MSE (siehe
    # VALUE_SCHEMA_VERSION=16-Kommentar in neural_net.py). Ein
    # 2-Logit-Softmax reduziert algebraisch auf BCEWithLogits der
    # Logit-DIFFERENZ gegen die Ziel-Wahrscheinlichkeit `targets_v_wdl`
    # -- numerisch identisch zur kategorialen Kreuzentropie
    # -log(softmax)[y], aber stabiler (kein manuelles log(softmax)).
    # ACHTUNG (STATUS.md "val_combined"-Falle): diese Loss-GROESSE hat
    # eine ANDERE Einheit als die MSE des tanh-Arms -- `val_combined`
    # ist damit NUR arm-INTERN fuer die Checkpoint-Auswahl vergleichbar,
    # NICHT zwischen tanh- und wdl-Laeufen.
    if pred_value_wdl_logits is not None:
        logit_diff = pred_value_wdl_logits[:, 1] - pred_value_wdl_logits[:, 0]
        v_wdl_target = targets_v_wdl.view(-1)
        if rw is None:
            v_loss = F.binary_cross_entropy_with_logits(logit_diff, v_wdl_target)
        else:
            v_bce = F.binary_cross_entropy_with_logits(logit_diff, v_wdl_target, reduction="none")
            v_loss = (v_bce.view(-1, 1) * rw2).sum() / denom
    elif rw is None:
        v_loss = loss_setup.mse_loss(pred_v, targets_v)
    else:
        v_loss = (((pred_v - targets_v) ** 2) * rw2).sum() / denom
    return v_loss


def train_value_loss(loss_setup, heads, pred_v, pred_value_wdl_logits, targets_v, targets_v_wdl,
                     wdl_outcome, rw, rw2, denom, margin_eff, margin_now, margin_mix, value_sub,
                     rounds, teacher_ref, device):
    """Wertverlust des Trainings. Gibt `(v_loss, v_loss_r, v_w_r, rb_loss)` zurueck; `v_loss_r`/
    `v_w_r` nur mit Margin-Kopf und selbstregelnd je Runde, `rb_loss` nur mit
    `--margin-round-blocks`, sonst je None."""
    v_loss_r = v_w_r = rb_loss = None
    if loss_setup.margin_dist is not None:
        # Ast M (par.4j): Kreuzentropie ueber die Margin-Bereiche gegen M* bzw.
        # den Rest M* - m_now, maskiert mit wdl_outcome >= 0 und gewichtet mit
        # `rw` wie der hard-only-Zweig darunter. M1b: mit `margin_mix`
        # zerlegte Kreuzentropie (Seite gegen root_q gemischt, lambda je Runde);
        # ohne (None) der M1-Verlust unveraendert.
        _mk_min, _mk_max, _m_resid = loss_setup.margin_dist
        # M1c: die Stichprobenmaske wirkt NUR hier (Policy und andere Koepfe
        # behalten `rw`), als 0/1-Faktor ohne Hochskalierung; Nenner bleibt die
        # maskierte Gewichtssumme wie im Bestand.
        _rw_m = rw
        if value_sub is not None:
            _rw_m = value_sub if rw is None else rw * value_sub
        # g2-b47: Glockenbreite des weichen Form-Ziels je Zeile (None = hartes Ziel, Bestand).
        _form_sigma = _margin_form_sigma_rows(loss_setup, rounds, device)
        # g2-b49: Form-Ziel aus dem Lehrer (None = Bestand).
        _form_teacher = _margin_form_teacher_rows(loss_setup, teacher_ref, device)
        if loss_setup.loss_weights is not None and loss_setup.loss_weights.per_round:
            # par.4k selbstregelnd je Runde: Verlust je Runde (gleiche Maske, Beimischung
            # und Stichprobe); `v_loss` ist das Gesamtmittel daraus, nur fuers Logging.
            v_loss_r, v_w_r = margin_dist_loss_by_round(
                heads["margin_logits"], margin_eff, margin_now, wdl_outcome,
                _mk_min, _mk_max, _m_resid, rounds, _rw_m, side_mix=margin_mix,
                form_sigma=_form_sigma, form_teacher=_form_teacher,
                form_teacher_scope=loss_setup.margin_form_teacher_scope)
            v_loss = (v_loss_r * v_w_r).sum() / v_w_r.sum().clamp(min=1e-6)
        else:
            v_loss, _ = margin_dist_loss(heads["margin_logits"], margin_eff, margin_now,
                                         wdl_outcome, _mk_min, _mk_max, _m_resid, _rw_m,
                                         side_mix=margin_mix, form_sigma=_form_sigma,
                                         form_teacher=_form_teacher,
                                         form_teacher_scope=loss_setup.margin_form_teacher_scope)
        # A1/A2 (par.4k): Block r lernt nur aus Zeilen der Runde r, mit demselben Ziel,
        # derselben Maske, Beimischung und Stichprobe wie der Hauptausgang (`_rw_m`);
        # Summe der Rundenmittel, Gewicht in `compose_loss` value_weight je Block. Die Bloecke
        # rechnen auf `shared.detach()` -- kein Gradient in den Rumpf.
        if loss_setup.margin_round_blocks != "none":
            rb_loss_r, _ = margin_round_block_loss(
                heads["margin_round_logits"], margin_eff, margin_now, wdl_outcome,
                _mk_min, _mk_max, _m_resid, rounds, _rw_m, side_mix=margin_mix,
                form_sigma=_form_sigma, form_teacher=_form_teacher,
                form_teacher_scope=loss_setup.margin_form_teacher_scope)
            rb_loss = rb_loss_r.sum()
    else:
        v_loss = plain_value_loss(loss_setup, pred_v, pred_value_wdl_logits, targets_v,
                                  targets_v_wdl, rw, rw2, denom)
    return v_loss, v_loss_r, v_w_r, rb_loss


def points_loss_fn(loss_setup, pred_points, targets_points, rw, rw2, denom):
    """Punkte-Verlust: MSE auf dem Erwartungswert (der Verteilungs-Kopf, Task #12, ist
    entfernt; config.POINTS_DIST_BINS ist 0, train() bricht sonst ab). Training und
    Validierung gleich."""
    if rw is None:
        points_loss = loss_setup.mse_loss(pred_points, targets_points)
    else:
        points_loss = (((pred_points - targets_points) ** 2) * rw2).sum() / denom
    return points_loss


def opp_points_loss_fn(pred_opp_points, targets_opp_points, opp_mask, rw2, device):
    """Task #28 (PREREG_task28_aggression.md "Minimal-invasiver Zuschnitt" Punkt 2):
    Opp-Punkte-Aux-Loss, NUR wenn der additive Kopf aktiv ist (`pred_opp_points` nicht None,
    sonst eine 0). MSE, maskiert mit `opp_mask` (0 bei unvollstaendigen Partien ODER einem
    Alt-Cache ohne das Feld -- kein erfundener Zielwert geht in den Loss ein) UND mit `rw2`
    (--exclude-round5), falls aktiv. Geht NICHT in `val_combined`/die Checkpoint-Auswahl ein."""
    opp_loss = torch.zeros((), device=device)
    if pred_opp_points is not None:
        opp_w = opp_mask.view(-1, 1) if rw2 is None else opp_mask.view(-1, 1) * rw2
        opp_denom = opp_w.sum().clamp(min=1e-6)
        opp_loss = (((pred_opp_points - targets_opp_points) ** 2) * opp_w).sum() / opp_denom
    return opp_loss


def compose_loss(loss_setup, p_loss, v_loss, points_loss, opp_loss, v_loss_r, v_w_r, rb_loss):
    """Gesamtverlust des Trainings: feste Summe, Rollengewichte oder selbstregelnde Gewichte
    (Kendall, `loss_weights`, auch je Runde), danach der Rundenbloecke-Term."""
    _lw = loss_setup.loss_weights
    if _lw is None:
        loss = (p_loss + loss_setup.value_weight * v_loss
                + loss_setup.points_weight * points_loss
                + loss_setup.points_weight * opp_loss)
        # Rollengewichte (g2-b32/g2-b33/g2-b35): ersetzen die Summe darueber, die damit
        # Zeichen fuer Zeichen der Bestandsausdruck bleibt (Test
        # test_fixed_source_is_unchanged_expression). Ohne Knopf (None) kein Eingriff.
        if loss_setup.role_weights is not None:
            loss = role_weighted_loss(p_loss, v_loss, points_loss, opp_loss,
                                      loss_setup.role_weights)
    else:
        # par.4k selbstregelnd: je Kopf exp(-s) L + s/2 (loss_weighting.py), Policy
        # mit festem Gewicht. Gegnerpunkte nur, wenn der
        # Kopf existiert (sonst zoege L = 0 das s ohne Grenze nach unten).
        if _lw.per_round:
            _v_term = _lw.value_rounds_term(v_loss_r, v_w_r)
        elif "value" in _lw.head_names:
            _v_term = _lw.head_term("value", v_loss)
        else:
            # Tuerme Phase 1 (par.5b): Wertgewicht 0, kein s fuer den Wert, der Wertverlust
            # wird nicht addiert (S3 ruht), aber weiter gemessen.
            _v_term = None
        if _v_term is None:
            loss = p_loss + _lw.head_term("points", points_loss)
        else:
            loss = p_loss + _v_term + _lw.head_term("points", points_loss)
        if "opp_points" in _lw.head_names:
            loss = loss + _lw.head_term("opp_points", opp_loss)
    # A1/A2: Blockverlust nur mit Knopf addiert (ohne bleibt die Summe die bisherige).
    if loss_setup.margin_round_blocks != "none":
        loss = loss + loss_setup.value_weight * rb_loss
    return loss


# ── Validierung ─────────────────────────────────────────────────────────────

class ValRoundBlocks:
    """A1/A2 (par.4k): Summen je Rundenblock (R1..R4) der Validierung, rein deskriptiv, nur mit
    `--margin-round-blocks` befuellt (float64-Summen wie im Bestand)."""

    def __init__(self):
        self.n_blocks = MARGIN_ROUND_BLOCKS
        _nb = self.n_blocks
        self.val_loss_sum = torch.zeros(_nb, dtype=torch.float64)
        self.val_w = torch.zeros(_nb, dtype=torch.float64)
        self.brier_block, self.brier_main, self.brier_n = [0.0] * _nb, [0.0] * _nb, [0] * _nb

    def update(self, model, loss_setup, vheads, margin_eff, margin_now, wdl_outcome, rounds, rw,
               margin_mix, form_sigma, form_teacher, states, device):
        # A1/A2 (par.4k): Bloecke je Runde, rein deskriptiv (nicht Teil von
        # val_combined): Val-Verlust wie im Training und Brier des Blocks
        # gegen den Hauptausgang derselben Runde. Brier-Maske wie
        # `epoch_val_brier` (wdl_outcome >= 0, ohne Wertgewicht), Blattwert
        # nach `margin_leaf_mode` wie `value`.
        _mk_min, _mk_max, _m_resid = loss_setup.margin_dist
        _rb_l, _rb_w = margin_round_block_loss(
            vheads["margin_round_logits"], margin_eff, margin_now,
            wdl_outcome, _mk_min, _mk_max, _m_resid, rounds, rw,
            side_mix=margin_mix, form_sigma=form_sigma,
            form_teacher=form_teacher,
            form_teacher_scope=loss_setup.margin_form_teacher_scope)
        self.val_loss_sum += (_rb_l * _rb_w).double().cpu()
        self.val_w += _rb_w.double().cpu()
        _bp, _be = model.margin_round_values(vheads["margin_round_logits"], states)
        _leaf_p = int(model.margin_leaf_mode) == 0
        _bv = _bp if _leaf_p else _be                              # [B, 4]
        # Hauptausgang: in A1 unter *_main (value_p/value_eu lesen dort
        # die Bloecke), in A2 unter value_p/value_eu selbst.
        _key = "value_p" if _leaf_p else "value_eu"
        _mv = vheads.get(_key + "_main", vheads[_key])
        _out = wdl_outcome.view(-1)
        _okm = (_out >= 0.0)
        _rr = rounds.to(device).view(-1).long()
        for _i in range(_bv.shape[1]):
            _sel = _okm & (_rr == _i + 1)
            if bool(_sel.any()):
                _y = _out[_sel].clamp(min=0.0)
                self.brier_block[_i] += float(((_bv[_sel, _i] - _y) ** 2).double().sum())
                self.brier_main[_i] += float(((_mv.view(-1)[_sel] - _y) ** 2).double().sum())
                self.brier_n[_i] += int(_sel.sum())

    def summary(self):
        # Je Block r = Runde r: n = Zeilen der Runde mit wdl_outcome >= 0, Einheit
        # mittlerer quadratischer Fehler je Zustand; None ohne Zeile.
        _nb = self.n_blocks
        rb_brier_block, rb_brier_main, rb_brier_n = self.brier_block, self.brier_main, self.brier_n
        rb_val_loss_sum, rb_val_w = self.val_loss_sum, self.val_w
        return {
            "rounds": [i + 1 for i in range(_nb)],
            "brier_block": [rb_brier_block[i] / rb_brier_n[i] if rb_brier_n[i] else None
                            for i in range(_nb)],
            "brier_main": [rb_brier_main[i] / rb_brier_n[i] if rb_brier_n[i] else None
                           for i in range(_nb)],
            "n_brier": list(rb_brier_n),
            "val_loss_block": [float(rb_val_loss_sum[i] / rb_val_w[i]) if rb_val_w[i] > 0
                               else None for i in range(_nb)],
        }


def val_value_loss(model, loss_setup, vheads, v_pred_v, v_pred_value_wdl_logits, v_targets_v,
                   v_targets_v_wdl, v_wdl_outcome, v_rw, v_rw2, v_den, v_margin_eff, v_margin_now,
                   v_margin_mix, v_rounds, v_teacher_ref, v_states, round_blocks, device):
    """Wertverlust der Validierung. `v_rw2`/`v_den` aus `row_weight_columns(v_rw)`. Mit
    `--margin-round-blocks` fuellt er nebenbei `round_blocks` (`ValRoundBlocks`)."""
    # Task #12, WICHTIG: der VALIDIERUNGS-Punkteverlust bleibt
    # auch bei aktivem Verteilungs-Kopf MSE auf dem
    # ERWARTUNGSWERT -- absichtlich NICHT die Kreuzentropie des
    # Trainings. Grund: `val_combined` ist zugleich die
    # Auswahlmetrik fuer den besten Checkpoint. Waere sie in den
    # beiden A/B-Armen eine andere GROESSE, waeren die Arme nicht
    # vergleichbar -- genau der Fehler, der am 2026-07-28 beim
    # lr1e5-Arm beinahe zur falschen Entscheidung gefuehrt haette
    # (siehe STATUS.md "Seed-Sweep", Abschnitt val_combined).
    # Task #34: der VALIDIERUNGS-Value-Verlust folgt (anders
    # als der Punkte-Verlust) bewusst DEMSELBEN Loss wie
    # das Training des jeweiligen Arms (MSE fuer 'tanh', BCE
    # fuer 'wdl') -- die STATUS.md-Vorgabe akzeptiert
    # ausdruecklich, dass `val_combined` dadurch zwischen den
    # Armen NICHT vergleichbar ist (nur armintern zur
    # Checkpoint-Auswahl). Der arm-uebergreifend
    # vergleichbare Wert ist der Brier-Score.
    if loss_setup.margin_dist is not None:
        # Ast M: Val-Verlust = derselbe Verlust wie im Training.
        _mk_min, _mk_max, _m_resid = loss_setup.margin_dist
        # g2-b47: Glockenbreite je Zeile aus der Val-Runde, wie im Training.
        _v_form_sigma = _margin_form_sigma_rows(loss_setup, v_rounds, device)
        _v_form_teacher = _margin_form_teacher_rows(loss_setup, v_teacher_ref, device)
        v_v_loss, _ = margin_dist_loss(vheads["margin_logits"], v_margin_eff,
                                       v_margin_now, v_wdl_outcome, _mk_min, _mk_max,
                                       _m_resid, v_rw, side_mix=v_margin_mix,
                                       form_sigma=_v_form_sigma,
                                       form_teacher=_v_form_teacher,
                                       form_teacher_scope=loss_setup.margin_form_teacher_scope)
        if loss_setup.margin_round_blocks != "none":
            round_blocks.update(model, loss_setup, vheads, v_margin_eff, v_margin_now,
                                v_wdl_outcome, v_rounds, v_rw, v_margin_mix, _v_form_sigma,
                                _v_form_teacher, v_states, device)
    else:
        v_v_loss = plain_value_loss(loss_setup, v_pred_v, v_pred_value_wdl_logits, v_targets_v,
                                    v_targets_v_wdl, v_rw, v_rw2, v_den)
    return v_v_loss


class ValAccumulator:
    """Laufende Summen der Validierung (Verluste, R2-Summen, Brier, Gegnerpunkte); `finalize()`
    liefert die Epochenkennzahlen. Wortgleich die bisherigen Summen aus `_validate_one_epoch`."""

    def __init__(self):
        self.val_ploss_sum, self.val_vloss_sum, self.val_pointsloss_sum, self.val_batches = 0.0, 0.0, 0.0, 0
        self.val_opp_pointsloss_sum, self.val_opp_batches = 0.0, 0  # Task #28, nur relevant wenn opp_points_head aktiv
        self.v_sum, self.v_sumsq, self.v_sqerr_sum, self.n_v = 0.0, 0.0, 0.0, 0
        self.pts_sum, self.pts_sumsq, self.pts_sqerr_sum, self.n_pts = 0.0, 0.0, 0.0, 0
        self.opp_sum, self.opp_sumsq, self.opp_sqerr_sum, self.n_opp = 0.0, 0.0, 0.0, 0
        self.brier_sqerr_sum, self.n_brier = 0.0, 0  # Task #34

    def add_batch(self, loss_setup, v_p_loss, v_v_loss, v_points_loss, v_pred_v,
                  v_pred_value_wdl_logits, v_targets_v, v_targets_v_wdl, v_wdl_outcome,
                  v_pred_points, v_targets_points, v_pred_opp_points, v_targets_opp_points,
                  v_opp_mask):
        self.val_ploss_sum += v_p_loss.item()
        self.val_vloss_sum += v_v_loss.item()
        self.val_pointsloss_sum += v_points_loss.item()
        self.val_batches += 1

        # Task #34: R² auf der ARM-EIGENEN Groesse -- 'tanh'
        # bleibt byte-identisch (targets_v/pred_v, [-1,1]-Marge),
        # 'wdl' vergleicht auf der [0,1]-Wahrscheinlichkeitsskala
        # (P(Sieg) = (v_pred_v+1)/2 gegen targets_v_wdl) -- dieselben
        # Groessen wie der Loss, daher intern konsistent, aber
        # NICHT direkt mit dem 'tanh'-R² vergleichbar (andere
        # Zielgroesse).
        if v_pred_value_wdl_logits is not None or loss_setup.margin_dist is not None:
            v_p_win = (v_pred_v + 1.0) * 0.5
            self.v_sum += v_targets_v_wdl.sum().item()
            self.v_sumsq += (v_targets_v_wdl ** 2).sum().item()
            self.v_sqerr_sum += ((v_targets_v_wdl - v_p_win) ** 2).sum().item()
            self.n_v += v_targets_v_wdl.numel()
        else:
            self.v_sum += v_targets_v.sum().item()
            self.v_sumsq += (v_targets_v ** 2).sum().item()
            self.v_sqerr_sum += ((v_targets_v - v_pred_v) ** 2).sum().item()
            self.n_v += v_targets_v.numel()

        # Task #34 (STATUS.md "gib pro Epoche eine Value-
        # KALIBRIERUNGSKENNZAHL aus, die zwischen Armen
        # vergleichbar ist"): Brier-Score von P(Sieg)=(pred_v+1)/2
        # gegen den ROHEN, UNGEBLENDETEN tatsaechlichen Ausgang
        # (`wdl_outcome`, -1 = unbekannt/maskiert) -- UNABHAENGIG
        # vom Arm, weil `pred_v` in BEIDEN Armen auf derselben
        # [-1,1]-Position/Skala liegt (siehe forward()-Kommentar in
        # neural_net.py). Anders als `targets_v`/`targets_v_wdl`
        # (beide TD-geblendet) ist `wdl_outcome` NICHT geblendet --
        # genau deshalb ist dieser Wert arm-uebergreifend
        # vergleichbar, waehrend val_vloss/value_r2 es nicht sind.
        brier_p_win = (v_pred_v + 1.0) * 0.5
        brier_mask = (v_wdl_outcome >= 0.0).float()
        brier_n_batch = brier_mask.sum().item()
        if brier_n_batch > 0:
            self.brier_sqerr_sum += (((brier_p_win - v_wdl_outcome.clamp(min=0.0)) ** 2)
                                     * brier_mask).sum().item()
            self.n_brier += brier_n_batch

        self.pts_sum += v_targets_points.sum().item()
        self.pts_sumsq += (v_targets_points ** 2).sum().item()
        self.pts_sqerr_sum += ((v_targets_points - v_pred_points) ** 2).sum().item()
        self.n_pts += v_targets_points.numel()

        # Task #28: Val-MSE + R² NUR ueber die tatsaechlich
        # gemaskten (opp_mask==1) Samples -- analog zum
        # Ownership-Loss-Muster, NICHT die volle Val-Menge (sonst
        # verwaesserte ein Alt-Cache-Anteil ohne das Feld die
        # Kennzahl mit erfundenen Nullen).
        if v_pred_opp_points is not None:
            opp_m = v_opp_mask.view(-1, 1)
            opp_n_batch = opp_m.sum().item()
            if opp_n_batch > 0:
                opp_batch_loss = (((v_targets_opp_points - v_pred_opp_points) ** 2)
                                  * opp_m).sum() / opp_m.sum().clamp(min=1e-6)
                self.val_opp_pointsloss_sum += opp_batch_loss.item()
                self.val_opp_batches += 1
                self.opp_sum += (v_targets_opp_points * opp_m).sum().item()
                self.opp_sumsq += ((v_targets_opp_points ** 2) * opp_m).sum().item()
                self.opp_sqerr_sum += (((v_targets_opp_points - v_pred_opp_points) ** 2)
                                       * opp_m).sum().item()
                self.n_opp += opp_n_batch

    def finalize(self):
        """Epochenkennzahlen als Dict (Schluessel wie die Rueckgabe von `_validate_one_epoch`,
        ohne `epoch_val_round_blocks`)."""
        epoch_val_ploss = self.val_ploss_sum / max(self.val_batches, 1)
        epoch_val_vloss = self.val_vloss_sum / max(self.val_batches, 1)
        epoch_val_pointsloss = self.val_pointsloss_sum / max(self.val_batches, 1)
        epoch_val_opp_pointsloss = (self.val_opp_pointsloss_sum / self.val_opp_batches
                                    if self.val_opp_batches > 0 else None)

        def _r2(sum_y, sumsq_y, sqerr, n):
            if n == 0:
                return None
            ss_tot = sumsq_y - (sum_y ** 2) / n
            if ss_tot <= 1e-9:  # entartet: Val-Targets praktisch konstant
                return None
            return 1.0 - sqerr / ss_tot

        return {
            "epoch_val_ploss": epoch_val_ploss,
            "epoch_val_vloss": epoch_val_vloss,
            "epoch_val_pointsloss": epoch_val_pointsloss,
            "epoch_val_value_r2": _r2(self.v_sum, self.v_sumsq, self.v_sqerr_sum, self.n_v),
            "epoch_val_points_r2": _r2(self.pts_sum, self.pts_sumsq, self.pts_sqerr_sum, self.n_pts),
            "epoch_val_opp_pointsloss": epoch_val_opp_pointsloss,
            "epoch_val_opp_points_r2": _r2(self.opp_sum, self.opp_sumsq, self.opp_sqerr_sum, self.n_opp),
            "epoch_val_brier": self.brier_sqerr_sum / self.n_brier if self.n_brier > 0 else None,
        }
