# Bericht zweite Maschine: g2-b45 auf der Urform (beide Seeds), Val-Auswertung, plus Zusatzlaeufe

Anweisung `tools/chains/entity_g2_b45_remote.md`, ausgefuehrt am 2026-12-08 im lokalen Klon nach Abschluss der Linie
g2-b68 (Bericht `entity_g2_b68_report.md`). Stand per Fast-Forward von `7f0497b` auf `ea9738a`. Kein A1, keine Arena.

## Ergebnis in einem Satz

g2-b45 (eigener Wert-Rumpfblock) liegt nach der registrierten Regel (Brier R3-R5 zeilengewichtet, Tessa-Val-Satz,
n = 178.308 Zeilen R3-R5) auf BEIDEN Seeds hinter dem Bezug g2-b65, auf Seed 1 deutlich, auf Seed 2 knapp; keiner der
Staende erreicht den Val-Bezug g2-b25sN_p_ep2.

## 1. Bester Stand je Seed (Quelle: `tools/chains/entity_g2_b65_remote_pick.py <N> --run <Lauf>`)

| Lauf | beste Epoche | Brier R3-R5 | Bezug g2-b25sN_p_ep2 |
| --- | --- | --- | --- |
| g2-b45s1 | ep2 | 0.16605 (ep1 0.16606) | 0.16076 |
| g2-b65s1 | ep2 | 0.16479 | 0.16076 |
| g2-b45s2 | ep1 | 0.16555 | 0.16179 |
| g2-b65s2 | ep2 | 0.16530 | 0.16179 |

Differenz b45 minus b65: Seed 1 +0.00126, Seed 2 +0.00025 (Einheit Brier, positiv = schlechter).

Brier je Runde R1..R5 am besten Stand (Artefakte `evaluations/artifacts/towers_val_eval_<Lauf>.json`):

| Lauf / Stand | R1 | R2 | R3 | R4 | R5 |
| --- | --- | --- | --- | --- | --- |
| g2-b45s1 ep2 | 0.2430 | 0.2285 | 0.2076 | 0.1695 | 0.1055 |
| g2-b65s1 ep2 | 0.2424 | 0.2276 | 0.2059 | 0.1683 | 0.1048 |
| g2-b45s2 ep1 | 0.2419 | 0.2276 | 0.2067 | 0.1689 | 0.1057 |
| g2-b65s2 ep2 | 0.2413 | 0.2282 | 0.2076 | 0.1689 | 0.1034 |

Verlauf: b45 kippt schneller als b65. Epoche 8: b45s1 0.18279 gegen b65s1 0.17178, b45s2 0.18234 gegen b65s2 0.17158.

## 2. Laufzeit (Manifest, `laufzeit.wanduhr_s`, 16 Threads, cuda)

| Lauf | Wanduhr s | Bezug g2-b65 |
| --- | --- | --- |
| g2-b45s1 | 2284.1 | 1659.1 |
| g2-b45s2 | 2318.6 | 1673.2 |

Keine Nebenlast waehrend der Trainings (nur ein Trockenlauf eines Skripts ohne Rechenlast waehrend Seed 2).

## 3. Pruefpunkte (Abschnitt 3 der Anweisung)

| Pruefpunkt | Ergebnis |
| --- | --- |
| Zeile "Eigener oberster Rumpfblock fuer den Wert (g2-b45, par.5c)" | ja |
| Kein Kaltstart; Wert-Fusion 512/512, Start `copy` | ja |
| Namenspfad `.cache_ff513b06368d.h5` (wie b68-Bericht; eigenes b65-Log nicht erhalten) | ja |
| Lernrate 1,5e-05, Cosine-T_max 12, 8 Epochen | ja |
| Manifest gegen g2-b65sN: `cli_args` nur `name` und `towers_value_block` verschieden, `mosaic_env` gleich (beide Seeds; dazu `python_constants`, `corpus_composition` gleich fuer Seed 2) | ja |

Hinweis: train.py exportiert am Laufende automatisch ONNX (`models/alphazero_g2-b45s*.onnx`, auch `_best`). Sie
liegen lokal, wurden nicht verwendet und nicht gespielt (Anweisung Abschnitt 5).

## 4. Zusatzlaeufe (Nutzer-Auftrag 2026-12-08 in der Sitzung der zweiten Maschine, NICHT registriert)

Skript `tools/chains/entity_g2_b45_extra_local.ps1` (nur lokal). Klasse `phase2_b45`, Basis g2-b35sN_p1_ep8,
Zwischenstaende in Epoche 1 bei 1/8 .. 7/8 (`--first-epoch-snapshots`).

- `g2-b45e1sN`: lr 1,5e-05. **Determinismus:** alle acht Epochenstaende sind in Brier je Runde und R3-R5 ziffernweise
  gleich zu g2-b45sN (beide Seeds) -- die Zwischenstaende stoeren das Training nicht.
- **Wo liegt das Minimum:** innerhalb Epoche 1 faellt der Brier R3-R5 fast monoton bis zum Epochenende
  (Seed 1: e1p12 0.16903 .. e1p88 0.16658, ep1 0.16606; Seed 2: 0.16913 .. 0.16610, ep1 0.16555). Das Minimum liegt
  also NICHT in Epoche 1, sondern an deren Ende bzw. bei Seed 1 flach ueber ep1/ep2. Der interne Val-Split
  (`value_val_brier`, Minimum ep1) und der Tessa-Satz sind hier nicht widerspruechlich, nur unterschiedlich fein.
- `g2-b45lr5sN`: lr 5e-05. Bester Epochenstand ep1 auf beiden Seeds: 0.16701 (s1) / 0.16600 (s2), also schlechter
  als lr 1,5e-05 (0.16605 / 0.16555). Zwischenstaende verrauschter (bester s2: e1p88 0.16579), ab ep2 steiler Anstieg
  (ep8 0.19950 / 0.19704).

Laufzeiten (Wanduhr s): e1s1 2288.4, e1s2 2280.7, lr5s1 2263.5, lr5s2 2318.9 -- Zwischenstaende kosten nichts Messbares.

## 5. Dateien zum Holen

`models/alphazero_g2-b45s*`, `models/manifest_train_g2-b45s*`, `evaluations/artifacts/towers_val_eval_g2-b45s*.json`;
fuer die Zusatzlaeufe dieselben Muster mit `g2-b45e1s*` und `g2-b45lr5s*`.
