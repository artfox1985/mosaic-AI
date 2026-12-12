# Arbeitsanweisung: Tor-Arenen g3-b01 gegen Tessa und gegen den g3-Erzeuger (zweite Maschine)

Vom Koordinator am 2026-12-13 geschrieben (Nutzer: *"ich geb der zweitmaschine noch mit dass ich eine arena tor gegen
tessa und den g3 erzeuger will mit g3 b01. fruehstopp erlaubt"*). **Gestartet wird erst, wenn der Nutzer den Auftrag
freigibt.**

Regeln wie in den frueheren Anweisungen: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne
Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Vier gepaarte Arenen, beide Seeds der Zelle g3-b01 (Plan T, Fenster 26.000, alle Faktoren aus), Seite A der
Kandidat, Seite B der Gegner:

| Lauf | Seite A | Seite B | Seed |
| --- | --- | --- | --- |
| T1 | g3-b01s1 | tessa_live | 20268713 |
| T2 | g3-b01s2 | tessa_live | 20268723 |
| G1 | g3-b01s1 | g2-b90s1 (g3-Erzeuger s1) | 20261331 |
| G2 | g3-b01s2 | g2-b90s2 (g3-Erzeuger s2) | 20261332 |

- **Tessa-Seeds = die Seeds der Arena g2-b87 gegen Tessa** (`tools/chains/entity_g2_b87_tessa_report.md`): gleiche
  Partie-Seeds, gleicher Aufbau, damit ist T1/T2 direkt neben `paired_g2-b87sN_vs_tessa_live_s<seed>_fixed200.json`
  lesbar (gleicher Gegner, gleiche Startbedingungen, Netz eine Generation weiter).
- **Erzeuger-Seeds** 20261331 / 20261332 vor dem Schreiben im Baum als frei geprueft (git grep, Artefaktnamen).
- **Specs:** g3-b01sN traegt die Spec von g2-b87sN (Kopie aus der Kette, bytegleich, geprueft), ungestaucht wie alle
  Plan-T-Netze; der Erzeuger traegt seine gestauchte Spec `models/g2-b90sN.spec.json`. Keine Seite traegt
  `single_pass_other_val` oder `tree_reuse`: beide Seiten zwei Paesse, kein Reuse, wie in der g2-b87-Tessa-Arena.
  Abweichung von E5 (Einpass in den Plan-T-Arenen, sofern Plan S Faktor B nicht verliert): dieses Tor ist ein
  eigener Auftrag des Nutzers, Vergleichbarkeit mit der g2-b87-Arena geht vor; Plan S laeuft erst.
- **Fruehstopp erlaubt** (Nutzer): SPRT des Werkzeugs (p0 0,5, p1 0,65, alpha = beta 0,05, `tools/paired_gating.py`
  Konstanten), Deckel 200 Paare. Also OHNE `--fixed-length`.

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer). Vorspulen nur per
   `git merge --ff-only <commit>` aus der Freigabe; vorher `git status --short` lesen und mit dem Ergebnis melden.
2. **Kein Wheel-Bau.**
3. **Dateien aus der Freigabe kopieren, Pruefsummen vergleichen:** `data/g3_b01_gate_remote_transfer.sha256`
   (8 Zeilen, Format `sha256 *pfad`): die zwei `alphazero_g3-b01sN_leafeu.onnx` mit `.ref.txt`, die zwei Specs
   `models/g3-b01sN.spec.json`, die zwei Paritaetsartefakte. Jede Abweichung: anhalten.
4. **Liegen schon drueben (pruefen, nicht kopieren):** `models/alphazero_v35-b16_brierbest.onnx` mit
   `models/v35-b16_brierbest.spec.json` (Tessa), `models/alphazero_g2-b87sN_leafeu.onnx` (beide Seeds, aus der
   g2-b87-Tessa-Arena), `models/g2-b90sN.spec.json` (im Git). Fehlt etwas: melden.
5. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell ausser `MOSAIC_ENTITY_NATIVE=1`.
6. **Neben einem Training erlaubt** (GPU plus EIN CPU-Auftrag, `CLAUDE.md`): laeuft drueben g3-b05 oder g3-b07, darf
   die Arena daneben laufen; die Laufzeit gilt dann als GEBREMST und wird so gemeldet. Zwei Arenen gleichzeitig: nein.

## 3. Befehle (nacheinander, T1, T2, G1, G2)

Je Lauf (`$a` = g3-b01sN, `$b` Gegnername, `$ma`/`$mb` Modelle, `$sa`/`$sb` Specs, `$s` Seed):

```
$env:MOSAIC_ENTITY_NATIVE = "1"
python -X utf8 -u tools/paired_gating.py --model-a $ma --model-b $mb --name-a $a --name-b $b --spec-a $sa --spec-b $sb --max-pairs 200 --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed $s --threads 14 --board-calls sequential --log-games --no-promote-winner --out evaluations/artifacts/gate_<a>_vs_<b>_s<seed>.json
```

- T: `--model-b models/alphazero_v35-b16_brierbest.onnx --name-b tessa_live --spec-b models/v35-b16_brierbest.spec.json`
- G: `--model-b models/alphazero_g2-b87sN_leafeu.onnx --name-b g2-b90sN --spec-b models/g2-b90sN.spec.json`
- Seite A immer `--model-a models/alphazero_g3-b01sN_leafeu.onnx --spec-a models/g3-b01sN.spec.json`.

Danach je Artefakt die drei Auswertungen wie bei der g2-b87-Tessa-Arena: `tools/probes/arena_round_breakdown.py`,
`tools/probes/arena_column_probe.py --artifact`, `tools/plate_points_from_arena.py --block 5`.

## 4. Was zurueckgemeldet wird

- Je Lauf: Paare bis zum Stopp, SPRT-Entscheid (oder Deckel), Siegquote, Margin je Partie, `laufzeit` aus dem
  Artefakt (GEBREMST ja/nein).
- Die Artefakte bleiben in `evaluations/artifacts/` des Klons; der Koordinator kopiert sie aus der Freigabe.
- Lesart (vorab): der SPRT-Entscheid ist das Tor; Margin und die sechs Standard-Kennzahlen werden berichtet. Bei
  Fruehstopp ist n kleiner als 200 Paare: die Margin-Zahl traegt dann ein entsprechend breiteres Intervall.
