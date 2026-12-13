# Auftrag zweite Maschine: g3 par.12b Stufe 2, Arme S, Z-d, E+ (Arenen)

Prereg: `evaluations/PREREG_entity_g3_experiment_plan.md` par.12b (Stufe 2 festgelegt, Bau und gemessenes f).
Nutzer 2026-12-13: Lauf auf die zweite Maschine ausgelagert; die Hauptmaschine wird anderweitig gebraucht.

## 1. Reihenfolge und Last

- Die Arenen sind CPU-Laeufe. Sie starten erst, wenn die S2-Sims-Stufe (t70-t73,
  `entity_g3_s2_sims_stage.ps1`) fertig ist: zwei CPU-Messungen gegeneinander sind verboten. Das Training
  g3-b09 auf der GPU darf weiterlaufen (GPU plus EIN CPU-Lauf).
- Seeds nacheinander, nie parallel: erst `-Seed 1`, dann `-Seed 2`.

## 2. Stand holen und Wheel bauen

1. Stand ueber die Freigabe holen, mindestens `6f68a246`. Die Engine hat neue Spec-Felder (`two_pass_symmetric`,
   `two_pass_max_depth`, Commit `5c78718f`): ein altes Wheel weist die Specs g2-b104/b105 ab.
2. Wheel neu bauen und installieren (wie gewohnt, `python -m maturin build --release`, dann `pip install`;
   nicht neben der laufenden S2-Arena).
3. Anker-Drift: `python -X utf8 -u tools/verify_frozen_heuristic.py --artifact-dir models/frozen_heuristics/hv4_anchor --out evaluations/artifacts/anchor_v2_drift_remote_20261213.json`.
   Erwartung GRUEN (1.763 Schritte); ROT: anhalten und melden.

## 3. Voraussetzungen pruefen

- Netze `models/alphazero_g2-b87s1_leafeu.onnx` und `..._g2-b87s2_leafeu.onnx` vorhanden (dieselben wie in Plan S).
- Specs `models/g2-b90sN.spec.json` (Seite A) und `models/g2-b104sN`, `g2-b105sN`, `g2-b106sN` (Seite B) aus git.
- Keine `MOSAIC_*`-Variable in der Shell ausser `MOSAIC_ENTITY_NATIVE` (die Kette bricht sonst ab).

## 4. Befehle (Terminal-Tab, ohne Pipe, ohne Umleitung)

Smoke zuerst (3 Paare je Arm):

```
pwsh -NoProfile -File tools/chains/entity_g3_two_pass_arms.ps1 -Seed 1 -Smoke
```

Pruefen: drei Smoke-Artefakte `evaluations/artifacts/smoke_two_pass_*`, je `spec_a` = g2-b90s1 und `spec_b` =
g2-b104s1 / g2-b105s1 / g2-b106s1, `sims_b` 400 / 400 / 720. Weicht etwas ab: anhalten. Danach:

```
pwsh -NoProfile -File tools/chains/entity_g3_two_pass_arms.ps1 -Seed 1
pwsh -NoProfile -File tools/chains/entity_g3_two_pass_arms.ps1 -Seed 2
```

`-Threads` bleibt 14 (die Suche ist sim-budgetiert, die Threadzahl aendert nur die Wanduhr; sie steht im
laufzeit-Block). Tags t50/t51 (S), t52/t53 (Z-d), t54/t55 (E+), Arena-Seeds 20261371 / 20261372, je 200 Paare
fester Laenge, Block 5. Status: `logs/g3_two_pass_arms_s<N>.status`. Hochrechnung aus dem Smoke der Hauptmaschine
(HERLEITUNG, nicht gemessen): rund 2 bis 3,5 Stunden je Seed.

## 5. Rueckmeldung

Fertige Artefakte (Arena plus rounds/columns/plate_points je Arm und Seed) bleiben im Baum drueben; die
Hauptmaschine liest sie ueber die Freigabe. Melden: Ende je Seed mit wanduhr_s, jede Abweichung, jeder Absturz.
Auswertung und Registrierung macht die Hauptmaschine.
