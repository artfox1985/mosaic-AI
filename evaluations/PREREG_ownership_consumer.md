<!-- STATUS: UEBERHOLT | Frage: Wie kommt der Ownership-Kopf als VERBRAUCHER in Drafting (Blatt-Shift ueber erwartete Plattenpunkte E_k) und Tiling (marginale Feldwerte einmal je Zug) -- und ab welcher Kopfguete darf er steuern? | Beleg: Vom eigenen Nachfolge-Strang ueberholt: der Verbraucher wurde gebaut (Tor A bestanden, PREREG_ownership_corpus par.10) und ueber PREREG_ownership_coupling / _conjunction_terms / _reachability_target in allen Formen negativ gemessen (par.14). Der hiesige ENTWURF-Stand ist Geschichte (festgestellt 2026-08-20). -->

# PREREG: Ownership-Kopf als Verbraucher in Drafting und Tiling

Stand 2026-08-13, ENTWURF (nichts hiervon ist gebaut — durchgehend Plan-Zeitform).

> **NACHTRAG 2026-08-16 — §2 und §3 sind GEBAUT** (Zeitform-Korrektur zum
> Absatz oben, der seit dem Entwurf steht). §2 (Drafting-Blattshift,
> `MOSAIC_OWNERSHIP_W`) mit Commit `8eabbdb`, §3 (Tiling, marginale Feldwerte,
> `MOSAIC_OWNERSHIP_TILING_W`) mit diesem Schritt. Beide Default 0 = aus.
> Eine Annahme aus §3 hat sich am Code NICHT bestätigt: die Wurzel-Ownership-
> Karte liegt zur Tiling-Zeit *nicht* "nach der Suche vor" — es gibt keinen
> Kanal von der Suche in die Tiling-Phase, und die Suche läuft ohnehin auf
> Drafting-Zuständen. Gebaut ist stattdessen EIN zusätzlicher Vorwärtspass je
> Tiling-Zug auf dem Wurzel-Zustand (`self_play.rs::ownership_tiling_marginals`);
> die harte Kostenbedingung "kein Netz-Aufruf je Kandidat" bleibt eingehalten.
> Offen bleiben §4 (Gegner-Hälfte) und Tor C (Regler-Sweep).
Nutzer-Auftrag: *"überleg dir dann auch schon mal wie wir den ownership head ins
drafting und tiling miteinbeziehen"*. Kontext: Zwei-Pole-Architektur
(PREREG_provocation.md) — Netz-Pol und Platten-Heuristik-Pol, der
Ownership-Verbraucher ist der RUNTIME-REGLER dazwischen.

## §1 Geprüfter Ist-Stand

- **Kopf-Layout** (neural_net.py:1836-1837, :2366-2367): 72 Binärausgaben =
  2 Spieler × 36 Kuppelfelder (3×3 Slots × 4 Felder), ego-perspektivisch —
  `[0:36]` ich, `[36:72]` Gegner, je Feld "am Spielende belegt?". Optionale
  Konjunktions-Erweiterung `--conjunction` (train.py:2046-2055): `[72:97]`
  konjunktive Wertungskriterien ich, `[97:122]` Gegner; die ADDITIVEN
  Kriterien 4 und 6 deckt schon der Randlayer.
- **Kopf ist blind**: Champion v21_2d_brierbest wurde mit `ownership_weight:
  null` → Config-Default 0,0 = "Kopf aus" trainiert
  (models/manifest_train_v21_2d_20260809_004805.json; train.py:2059).
  Die Gewichte des Kopfes sind untrainiert.
- **Kein Verbraucher**: ONNX-Ausgang 4 (ownership) wird engine-seitig nirgends
  gelesen (Befund der Architektur-Durchsicht; die fruehere "P4"-Nummerierung
  ist ausgemustert, Nutzer-Entscheid 2026-08-14 -- gemeint ist der
  Verbraucher-Bau dieser Prereg).
- **Vorbild-Muster**: Task #28 (`blended_leaf_win_prob`, net_mcts.rs:1775-1780) —
  Regler-Default 0 → Early-Out, byte-identisches Bestandsverhalten; Test
  net_mcts.rs:7545 sichert den Default.

## §2 Entwurf Verbraucher 1: Drafting (Blattbewertung)

Am Blatt liegt die Ownership-Karte des Netzes ohnehin vor (gleicher
Forward-Pass). Daraus würde je Kriterium eine ERWARTETE Plattenpunktzahl
berechnet:

    E_k = Σ_{Geometrie g von k} punkte_k · Π_{Feld f in g} p_own(f)

(für konjunktive Geometrien: Spalten k1, Diagonalen k2, Ecken k5, …;
die additiven k4/k6 direkt als Σ p·punkte). Einspeisung in DIESELBE
Shift-Form wie der Heuristik-Pol:

    shift += w_own · Σ_k gew_k · tanh(E_k / 50)

- `w_own` = neuer Knopf `MOSAIC_OWNERSHIP_W`, Default 0,0 (Early-Out,
  byte-identisch — Task-#28-Muster). Das ist der Zwei-Pole-Regler.
- `gew_k` teilt sich die 8-wertige Semantik mit MOSAIC_WERTUNG_SHAPING_W.
- Unterschied zum Heuristik-Pol: `wertung_progress_per_kriterium` misst den
  IST-Fortschritt, E_k die vom Netz PROGNOSTIZIERTE Vollendung — das Produkt
  Π p bestraft tote Spalten (ein Feld p≈0 → E≈0) von selbst; genau die
  Zielwechsel-Logik, die der Spaltenbauer in Runde 4 als Buchhaltung
  nachbauen muss.

## §3 Entwurf Verbraucher 2: Tiling (Wurzel, einmal je Zug)

Der Tiling-Solver darf keinen Netz-Aufruf je Kandidat kosten. Stattdessen:
aus der WURZEL-Ownership-Karte (liegt nach der Suche vor) einmalig je Zug
marginale Feldwerte ableiten:

    wert(f) = Σ_k gew_k · [E_k mit p_own(f):=1] − E_k

(für konjunktive Geometrien = punkte_k · Π über die ÜBRIGEN Felder — der Wert
eines Feldes steigt, je voller seine Spalte/Diagonale schon ist). Diese
36 Feldwerte gingen als KOMPLEMENT in `best_first_step_platten_valued`
(tiling_solver.rs) ein, analog `zellen_wert` im Spaltenbauer — Routing zu
Feldern, deren Geometrien das Netz für vollendbar hält.

## §4 Gegner-Hälfte → Störungs-Baustein

`[36:72]` liefert E_k^gegner gratis. Der Störungs-Baustein (Farbzählung,
domain_knowledge.md §4) bekäme damit ein gelerntes Komplement: Drafting-Malus
proportional zum marginalen Feldwert des GEGNERS für die gezogene Farbe.
Eigenes Gewicht, eigener Arm — nicht mit der Eigen-Hälfte verrechnen.

## §5 Reihenfolge und Tore (vorab festgelegt)

1. **Generator zuerst** (läuft, Spalten-Runde 4): ohne plattenreiche Partien
   lernt der Kopf die Geometrien nie — im Bestandskorpus schafft das Netz
   ~0,3 Spalten/Partie.
2. **Kopf trainieren**: `ownership_weight > 0` + `--conjunction` auf dem
   Zwei-Pole-Korpus (Netz-Pol + Heuristik-Pol + Streuung).
3. **Tor A — Kopfgüte VOR Verbraucher-Bau**: Brier/AUC je Feld auf
   Held-out-plattenreichen Partien gegen die Basisrate; zusätzlich E_k gegen
   tatsächliche Plattenpunkte (Rangkorrelation je Kriterium). Ein blinder
   Kopf darf nicht steuern.
4. **Tor B — Bestandsschutz**: `w_own=0` byte-identisch (Test wie
   net_mcts.rs:7545); Heuristik-Anker unberührt.
5. **Tor C — Regler-Sweep**: w_own-Raster in der Arena, Messgrößen
   Plattenpunkte je Kriterium + Endstand-Marge (die Nutzer-Zielgröße),
   Block-Ebene, Orakel-Schwellen aus PREREG_provocation.md.
6. Verdrahtung (net.rs Ausgang 4 durch tract/ORT/Batcher reichen) kann
   VOR dem Training gebaut werden — Verbraucher tot bei Default 0.

## §6 Offene Punkte

- Exakte Feld-Indexierung `[0:36]` ↔ Slot/Feld-Koordinaten vor dem Bau aus
  dem Label-Bauer (`_ownership_from_dome`, neural_net.py:882) ablesen, nicht
  herleiten.
- Kriterium 7 (farbenreiche Reihen) kann laut neural_net.py:954 NICHT aus
  ownership kommen — bleibt beim Heuristik-Pol. k0/k7 sind ohnehin
  "verteidigen, nie anstreben" (Nutzer-Entscheid).
- Kalibrierung der tanh-Skala (50) für E_k prüfen — E_k ist punkteskaliert
  wie P_term, sollte passen; messen statt annehmen.


## SCHLIESSUNGS-NACHTRAG (2026-08-20)

Status auf **UEBERHOLT** gesetzt (Nutzer-Durchsicht der offenen Registrierungen). Begruendung: Vom eigenen Nachfolge-Strang ueberholt: der Verbraucher wurde gebaut (Tor A bestanden, PREREG_ownership_corpus par.10) und ueber PREREG_ownership_coupling / _conjunction_terms / _reachability_target in allen Formen negativ gemessen (par.14). Der hiesige ENTWURF-Stand ist Geschichte (festgestellt 2026-08-20).

## Rueckbau Wertungs-/Ownership-Shaping (2026-12-20)

Entfernt auf Nutzer-Anweisung ("Schritt 7 starten", Rueckbauplan `docs/test_review_2026-12-19/dead_arm_removal_plan.md`, Schritt 7): das Wertungs-EGO-Shaping samt Partie-Streuung und Rundenprofil (`MOSAIC_WERTUNG_SHAPING_W`, `_ALPHA`, `_ROUND_GAIN`, `_FLOOR_W`, `_SCALE_PROFILE`, `_STREUUNG_MAX`), `MOSAIC_TILING_W`, der Ownership-Verbraucher an Blatt UND Tiling (`MOSAIC_OWNERSHIP_W`, `_GEW`, `_SCALE`, `_CONJ`, `MOSAIC_OWNERSHIP_TILING_W`), der plattenbewusste Tiling-Zweig (`MOSAIC_TILING_PLATTEN_W`, `_GEW`), die Freischalt-Shaping-Knoepfe (`MOSAIC_UNLOCK_SHAPING_W`, `_BETA`) und die zwei PyO3-Diagnosefunktionen `scoring_shaping_e_json`, `ownership_ek_plate_points_json`. Die Verdikte dieser Prereg bleiben unberuehrt; die Sonden, die diese Knoepfe setzten, sind gegenstandslos. Es bleiben: Strafleisten- und Langreihen-Shaping, `unlock_progress_beta` (K6), der Ownership-KOPF (Netz-Ausgabe, Labels) und `scoring_progress` (Elo-Anker).
