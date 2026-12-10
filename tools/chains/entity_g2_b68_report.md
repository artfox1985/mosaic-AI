# Bericht: entity_g2_b68_remote.md auf der zweiten Maschine (2026-12-07/08)

**Verdikt nach par.10:** g2-b68 gegen g2-b28 OFFEN. Gepoolt 80 Bloecke, Margin je Partie B-A +0,87
(SE 0,72, z 1,21). Beide Seeds positiv, keiner signifikant. Alle Laeufe exklusiv auf der zweiten Maschine;
Ergebnisse nur lokal.

## 0. Vorbedingungen
- HEAD `7f0497bc` (git rev-parse). Wheel `mosaic_rust-1.1.0` installiert 2026-12-07 18:38:03, gebaut 18:37:52
  nach Engine-Commit `b7189a8` (2026-12-06 23:16); seither nicht neu gebaut, also derselbe Stand wie bei t6.
  Die Gleichheitspruefung `arena_load_bytecheck_second_machine.json` (GLEICH) gilt weiter, keine Wiederholung.
- `tools/chains/entity_g2_towers_a1_arena.ps1` und `tools/probes/towers_arena_block_summary.py`: SHA256 lokal
  gleich `M:` (F467559946DC, 7CB1F3AF6B15), t7 lief also mit derselben Kette wie t6.
  `entity_g2_towers_a1.ps1`, `value_tower_move_divergence.py` und `round_block_probe.py` weichen von `M:` nur in
  den Zeilenenden ab (nach CRLF->LF-Normalisierung gleich).
- Von M: kopiert, SHA256 gleich der Quelle (gekuerzt):

  | Datei | Hash |
  | --- | --- |
  | models/alphazero_g2-b44as1_ep2.pth | C88DDDE849B4 |
  | models/alphazero_g2-b44as2_ep1.pth | C61B2CD10264 |
  | models/manifest_train_g2-b44as1_20261207_165121.json | 6129C240A3DF |
  | models/manifest_train_g2-b44as2_20261207_181100.json | 979BAB29BD26 |
  | evaluations/artifacts/towers_val_eval_g2-b44as1.json | FA64E2D3F809 |
  | evaluations/artifacts/towers_val_eval_g2-b44as2.json | 59D32872A83B |

- Stufenwahl (a, `g2-b44as1_ep2`, `g2-b44as2_ep1`) aus der Anweisung uebernommen, hier nicht nachgerechnet.

## 1. A1 (g2-b44asN -> g2-b68sN, -BlockLr 0.00005)
Trainings-Monolith `.cache_ff513b06368d.h5` bestaetigt (Log). Bekannte Warnung `MOSAIC_VAL_POOL` (Cache ohne,
jetzt `^selfplay_g1-b58-policy_`) wie beim b65-Lauf. 160.188 Blockparameter trainierbar, 3.744.463 eingefroren.
Kein Abbruch wegen Rezept/Manifest.

Paritaet s1 und s2 BESTANDEN (tract und nativ, `block_falsch` 0). Specs g2-b68sN und g2-b28sN bytegleich
(SHA256 9795128A7EC0...). Laufzeit Kette: s1 549 s (Sonde 522 s), s2 531 s (Sonde 504 s), GPU, exklusiv.

fruehstopp_je_block, Brier Block minus Haupt [95-%-KI]:

| Runde | s1 | s2 |
| --- | --- | --- |
| R1 | -0.00141 [-0.00255, -0.00034] | -0.00129 [-0.00241, -0.00015] |
| R2 | -0.00015 [-0.00097, +0.00066] | -0.00069 [-0.00136, +0.00003] |
| R3 | -0.00051 [-0.00163, +0.00054] | -0.00025 [-0.00117, +0.00063] |
| R4 | +0.00048 [-0.00021, +0.00116] | -0.00012 [-0.00058, +0.00033] |

Haupt-Brier R1-R4: s1 .24465 .23466 .21308 .16842; s2 .24410 .23384 .21208 .17005.

## 2. K8a (vor der Arena erfasst)
Anteil Stellungen mit anderem gewaehltem Zug @400; n = 100 Drafting-Stellungen je Runde (gesamt 500, aus 438
Partien), Grundmenge Tessa-Val-Satz. A/B = b28 gegen b68, A/A = Grundrauschen. `--threads 14` (wie t6,
Artefakt t6: 14). Laufzeit s1 731,9 s, s2 711,8 s, exklusiv.

| Runde | s1 A/B | s1 A/A | s2 A/B | s2 A/A |
| --- | --- | --- | --- | --- |
| R1 | 0.54 | 0.27 | 0.43 | 0.16 |
| R2 | 0.66 | 0.29 | 0.55 | 0.24 |
| R3 | 0.57 | 0.22 | 0.50 | 0.21 |
| R4 | 0.41 | 0.12 | 0.41 | 0.15 |
| R5 | 0.48 | 0.10 | 0.49 | 0.08 |
| gesamt | 0.532 (SE 0.022) | 0.200 (0.018) | 0.476 (0.021) | 0.168 (0.017) |

Zum Vergleich t6 (b67): gesamt A/B 0,514 / 0,500. Hinweis: bei b68 bewegt sich die Policy ueber die offene Basis
mit; K8a mischt hier Policy- und Wert-Wirkung (Prereg Zeile 532).

## 3. Arena t7 (A = g2-b28sN, B = g2-b68sN)
Je Seed 200 Paare = 400 Partien, 40 Bloecke, @400, c_puct 1,5, nativ, 14 Threads, sequential, Seed 20263101,
exklusiv.

| Seed | Siege A:B | Sweeps A/B/geteilt | Punkte A / B | Margin B-A je Partie | Laufzeit |
| --- | --- | --- | --- | --- | --- |
| s1 | 200:200 | 42/42/116 | 56,97 / 57,63 | +0,66 (SE 0,87, z 0,75) | 3.174,5 s, 7,94 s/Partie |
| s2 | 188:212 | 44/56/100 | 56,23 / 57,32 | +1,09 (SE 1,16, z 0,94) | 3.270,0 s, 8,17 s/Partie |
| gepoolt (80 Bloecke) | | | | **+0,87 (SE 0,72, z 1,21) OFFEN** | |

SPRT (Gating-Lesart, A besser mit 0,65?): End-LLR s1 -3,96, s2 -8,43, beide H0 = kein Beleg, dass b28 besser
ist. McNemar s1 p 1,00, s2 p 0,27.

Ausgabe `towers_arena_block_summary.py t7 g2-b68`, netto je Runde B-A (z):
- s1: R1 -0,12 (-0,96), R2 -0,17 (-0,62), R3 -0,33 (-0,78), R4 +0,53 (+0,91), R5 +0,87 (+1,43)
- s2: R1 -0,26 (-1,78), R2 +0,26 (+0,77), R3 +0,25 (+0,54), R4 +0,23 (+0,44), R5 +0,93 (+1,77)

Komponenten gesamt B-A (z): horizontal s1 -0,17 (-0,38), s2 +1,44 (+3,34); vertikal s1 -0,42 (-0,73),
s2 -0,07 (-0,14); Spezialpunkte s1 -0,12 (-0,52), s2 -0,03 (-0,12); Strafleiste s1 -0,22 (-0,46), s2 +0,42 (+1,07).

Standard-Kennzahlen je Seite (A / B), Mittel je Brett, n = 400 Bretter je Modell:

| Kennzahl | s1 | s2 |
| --- | --- | --- |
| volle Spalten | 0,99 / 0,96 | 1,03 / 0,99 |
| Spalten >= 4 | 2,31 / 2,32 | 2,31 / 2,37 |
| Spalten >= 3 | 3,38 / 3,40 | 3,23 / 3,35 |
| Reihenfuellung (Summe) | 18,21 / 18,09 | 17,93 / 18,26 |
| Strafleiste | 8,97 / 8,76 | 8,70 / 9,12 |
| Punkte | 56,97 / 57,63 | 56,23 / 57,32 |
| Plattenpunkte A-B [95-%-KI] | +0,12 [-0,59; 0,83] | +0,32 [-0,44; 1,07] |

Plattenpunkte je Kriterium (`towers_a1_t7_s{1,2}_plate_points.json`), gepaart A-B mit KI ohne 0:
Spezialfelder s1 -1,26 [-2,03; -0,49], s2 -0,91 [-1,65; -0,17] (b68 weniger Abzug); Eckplatten s1 +0,82
[+0,08; +1,56]; Mehrfarbige Felder s2 +1,44 [+0,28; +2,60] (beides fuer b28).

Ungepaarte Differenz nach par.10 (HERLEITUNG aus zwei Arenen, nicht gepaart gemessen): g2-b68 minus g2-b67
= +0,87 - (-1,52) = +2,39 Punkte Margin je Partie ("offene Basis im Spiel"). Die Spaltenluecke von b67
(volle Spalten ca. -0,2 je Brett in t6) ist bei b68 auf -0,03 / -0,04 geschrumpft.

## 4. Die zwei offenen Punkte vom b65-Lauf
1. **`gebremst: true` im K8a-Artefakt:** `tools/probes/value_tower_move_divergence.py:570` setzt
   `"gebremst": bool(args.nebenlast)`. Jeder nicht leere `--nebenlast`-Text, auch "keine, zweite Maschine", ergibt
   true. Fehler der Sonde, keine Nebenlast. Betrifft auch `value_move_divergence_t7_s{1,2}.json` (dort ebenfalls
   true, Laeufe exklusiv).
2. **"native Inferenz nicht anwendbar" in `sources.json`:** fest eingetragener Text in
   `tools/export_towers_onnx.py:239` (dazu Modul-Docstring Zeilen 12-19 und die Konsolenzeile "Inferenz nur
   tract"), veraltet. Die Engine erkennt das Tuerme-ONNX seit g2-b35 am Initializer `towers.conv.pos` und laedt es
   nativ (`engine/src/net.rs:1032`, `EntityNet::load_towers`; `entity_infer.rs:1430-1439`). Paritaet
   ("native Inferenz: ok") und Arena ("nativer Pfad aktiv: Tuerme[...]") belegen den nativen Pfad. Auch die
   `sources.json` von g2-b68s{1,2} tragen den alten Text.

Beides hier nicht korrigiert (Auftrag: nur messen).

## Artefakte (lokal, zweite Maschine)
- models/alphazero_g2-b68s{1,2}.pth, alphazero_g2-b68s{1,2}_leafeu.onnx (+ .ref.txt, .sources.json),
  models/g2-b68s{1,2}.spec.json
- evaluations/artifacts/round_block_posttrain_g2-b68s{1,2}.json, towers_parity_g2-b68s{1,2}_leafeu.json
- evaluations/artifacts/value_move_divergence_t7_s{1,2}.json
- evaluations/artifacts/towers_a1_t7_s{1,2}_* (Arena, rounds, columns, plate_points)

Lastlage: alle Laufzeiten exklusiv, keine Nebenlast.
