# head_warmstart.py
"""Nutzer-Auftrag 2026-08-11: gezielte Kopf-Teiluebernahme fuer train.py.

train.py wirft beim Warm-Start (`--load`) formabweichende Tensoren bisher
komplett weg -- sie starten dann zufaellig, auch wenn ein Teil der
Information eigentlich uebertragbar waere (siehe `skipped`-Filter kurz nach
dem Aufruf von `apply_head_warmstart()` in train.py::train()). Diese Datei
behandelt (seit K7, 2026-11-30, nur noch) den Fall opp_points_head <- points_head. Eigenes Modul
(statt inline in train.py), weil train.py bereits ueber der Datei-Groessen-
Ratsche (tools/check_conventions.py, Regel 1) liegt -- ein neuer, eigener
Baustein ist der von der Ratsche selbst vorgeschlagene Ausweg (a).
"""


def apply_head_warmstart(old_state: dict, new_state: dict, head_warmstart: bool = True) -> dict:
    """Teiluebernahme statt Zufall bei zwei Shape-Mismatches (Details in den
    Fall-Kommentaren unten). `head_warmstart=False` (train.py-Flag
    --no-head-warmstart) schaltet beides ab, `old_state` bleibt unveraendert
    -- fuer den A/B "Warmstart gegen Zufall". Default AN: beides ist ein
    reiner Startpunkt-Fix, kein neuer Freiheitsgrad -- das bisherige
    Wegwerfen formabweichender, aber inhaltlich uebertragbarer Zeilen war
    ein Bug, keine bewusste Wahl, also gilt der Fix standardmaessig. Bei
    passenden Formen (kein Mismatch in den betroffenen Keys) aendert diese
    Funktion nichts -- additiv und still im Normalfall.

    Mutiert und gibt `old_state` zurueck (Aufrufer kann das Rueckgabeobjekt
    verwenden, muss aber nicht -- Mutation in-place fuer bestehende Keys,
    neue Keys werden per `update()` ergaenzt)."""
    if not head_warmstart:
        return old_state

    # (a) opp_points_head <- points_head: BYTE-IDENTISCHE Architektur
    # (Linear-ReLU-Linear-Tanh, siehe neural_net.py MosaicNet/Mosaic2DNet
    # __init__, Kommentar "opp_points_head ... BYTE-IDENTISCHE Architektur
    # ... zu MosaicNet") und dieselbe Aufgabe (Punkteprognose aus derselben
    # Trunk-Repraesentation `shared`) -- nur die Kopf-DEUTUNG dreht sich von
    # "eigene Punkte" auf "Gegner-Punkte". ACHTUNG: der kopierte Kopf ist
    # beim ersten Forward-Pass SYSTEMATISCH FALSCH (er sagt die EIGENEN
    # Punkte voraus, wo Gegnerpunkte gefragt sind) -- kein Ersatz fuer
    # Training, nur ein informativerer Startpunkt als Zufall (die Eingabe-
    # Features sind dieselben, nur ihre Lesart muss sich drehen statt bei
    # Null zu beginnen). Greift nur, wenn der NEUE Kopf existiert und im
    # ALTEN Checkpoint komplett fehlt (sonst laueft der normale Warmstart-
    # Pfad ohnehin schon warm).
    opp_prefix, pts_prefix = "opp_points_head.", "points_head."
    new_opp_keys = [k for k in new_state if k.startswith(opp_prefix)]
    had_opp_before = any(k.startswith(opp_prefix) for k in old_state)
    if new_opp_keys and not had_opp_before:
        mirrored = {}
        for k in new_opp_keys:
            src = pts_prefix + k[len(opp_prefix):]
            src_v = old_state.get(src)
            if src_v is None or src_v.shape != new_state[k].shape:
                mirrored = None
                break
            mirrored[k] = src_v.clone()
        if mirrored:
            old_state.update(mirrored)
            print(f"   ↺ opp_points_head aus points_head gespiegelt ({len(mirrored)} "
                  f"Tensoren) -- startet SYSTEMATISCH FALSCH (sagt zunaechst eigene statt "
                  f"Gegner-Punkte voraus), aber informativer als Zufall; ersetzt kein "
                  f"Training.")
        else:
            print(f"   ↻ opp_points_head bleibt zufaellig initialisiert (points_head im "
                  f"alten Checkpoint fehlt oder passt nicht in der Form)")

    # (b) frueher: Teiluebernahme eines verbreiterten ownership_head
    # (Konjunktionen). Mit dem Kopf entfernt (K7, 2026-11-30).
    return old_state
