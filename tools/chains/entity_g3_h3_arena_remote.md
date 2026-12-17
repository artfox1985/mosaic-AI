# Arbeitsanweisung: Arm H3 (Loeser-Ziel-Kopf, Rumpfstand Epoche 4) auf der zweiten Maschine

**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt; die Reihenfolge neben H1 und der Ketten-Pruefung D3 legt
der Koordinator fest.** Quelle: `evaluations/PREREG_entity_solver_target_head.md` par.11 (Abnahme festgelegt vor dem
Lauf), Hebel 3 in `evaluations/PREREG_entity_net_tiling.md` par.4i-h-5. Kette: `tools/chains/entity_g3_b29_arena.ps1`.
Verbindung und Regeln wie in `tools/chains/entity_g3_b20_arena_remote.md`: die Freigabe der HAUPTMASCHINE wird NUR
gelesen, gerechnet und geschrieben wird im lokalen Arbeitsordner der ZWEITMASCHINE; `player_profiles.json` nie anfassen;
kein Commit; kein `git pull`. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch
und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

g3-b29sN ist das Netz ohne die 92 Loeser-Eingaenge (798er-Eingabe) auf dem Rumpf von g3-b19sN, Epoche 4, mit den
Folgestufen wie bei g3-b19 (Blockstufen auf der HAUPTMASCHINE am 2026-12-17, Paritaet in beiden Seeds bestanden). Vier
Arenen, 200 Paare fester Laenge, Block 5, nativ, zwei Paesse roh, @400:

| Lauf | Befehl | Tag | Arena-Seed | Seite B / Seite A | Status-Datei |
| --- | --- | --- | --- | --- | --- |
| Arena 1, Seed 1 | `-Seed 1 -Ref b14` | t98 | 20261438 | g3-b29s1 ohne ST / g3-b14s1 | `logs/g3_b29_vs_b14_arena_s1.status` |
| Arena 1, Seed 2 | `-Seed 2 -Ref b14` | t99 | 20261439 | g3-b29s2 ohne ST / g3-b14s2 | `logs/g3_b29_vs_b14_arena_s2.status` |
| Arena 2, Seed 1 | `-Seed 1 -Ref b18` | t100 | 20261433 (wie t91) | g3-b29s1 mit ST / g3-b18s1 | `logs/g3_b29_vs_b18_arena_s1.status` |
| Arena 2, Seed 2 | `-Seed 2 -Ref b18` | t101 | 20261434 (wie t92) | g3-b29s2 mit ST / g3-b18s2 | `logs/g3_b29_vs_b18_arena_s2.status` |

Tags t98-t101 und Arena-Seeds 20261438/39 am 2026-12-17 gegrept (Kopf der Kette). Arena 2 nutzt mit Absicht die
Arena-Seeds von t91/t92, damit sie je Block gepaart gelesen werden kann.

## 2. Vorbedingungen

1. **Stand holen** (kein `git pull`): im Klon `git status --short` lesen und melden, dann den Commit, der DIESE Anweisung
   enthaelt (Hash nennt der Nutzer), aus der Freigabe holen und nur vorspulen: `git merge --ff-only <commit>`. Danach:

   ```
   Test-Path tools/chains/entity_g3_b29_arena.ps1
   ```

   Gefordert: `True`. Sonst anhalten und melden. **Verweigert `git merge --ff-only`**: anhalten und melden; lokale
   Aenderungen NICHT verwerfen, nicht stashen, nicht zuruecksetzen.
2. **Engine geaendert?** `git diff --stat <Stand vor dem Vorspulen> HEAD -- engine` lesen. Leer: das Wheel der letzten
   Laeufe bleibt. Nicht leer: Wheel neu bauen und Anker-Drift wiederholen wie in `entity_g3_b20_arena_remote.md`
   Abschnitt 2, Schritte 2 und 3; ROT = anhalten und melden. Nicht neben einer laufenden Arena bauen.
3. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1 selbst).
4. **Ein CPU-Auftrag zur Zeit:** nicht neben H1, der Ketten-Pruefung D3, DAgger-Erzeugung oder einer anderen Arena (die
   Kette bricht dann ab).

## 3. Dateien aus der Freigabe holen, Pruefsummen vergleichen

Die Netze von g3-b29 und g3-b14 sind neu auf dieser Maschine (g3-b18 liegt seit t89-t92 dort, hier nur zum Vergleich).
Aus `\\HAUPTMASCHINE\mosaic-AI\models` nach `models\` im Arbeitsordner kopieren (`robocopy <Quelle> models <Dateiname>`).
SHA-256, auf der HAUPTMASCHINE am 2026-12-17 berechnet:

| Datei (unter `models/`) | SHA-256 |
| --- | --- |
| `alphazero_g3-b29s1_leafeu.onnx` | `596bdd1dc38cc340c71ce00a5cb93ef0c915224ffed2e27f3b27af9d9b37d033` |
| `alphazero_g3-b29s2_leafeu.onnx` | `01f3d8da6e546ef963f95bbc25078abd3df5f2e93a990762db5730aac0e72b06` |
| `alphazero_g3-b14s1_leafeu.onnx` | `fa5818a8cb6fcd8b6f4529aa7e6640ef10cb516609065900907ba25fbb4f2cc7` |
| `alphazero_g3-b14s2_leafeu.onnx` | `a2c0a079977a614c96822650030e98a05f3c45480d39b0dac2f35b090c25c434` |
| `alphazero_g3-b18s1_leafeu.onnx` | `309b51e70b4d845c9e0ff2fe4cdc0129c7a439e48082d4025bfd9429e95d349d` |
| `alphazero_g3-b18s2_leafeu.onnx` | `7bed7c238a50b294a291dc90c40e44ca46f50db4728bc697f66d31075d466b71` |
| `g3-b29s1.spec.json`, `g3-b29s2.spec.json`, `g3-b14s1.spec.json`, `g3-b14s2.spec.json`, `g3-b18s1.spec.json`, `g3-b18s2.spec.json` | je `9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1` |

Alle sechs Specs sind byte-gleich. Pruefbefehl, im Arbeitsordner:

```
Get-FileHash models\alphazero_g3-b29s1_leafeu.onnx, models\alphazero_g3-b29s2_leafeu.onnx, models\alphazero_g3-b14s1_leafeu.onnx, models\alphazero_g3-b14s2_leafeu.onnx, models\alphazero_g3-b18s1_leafeu.onnx, models\alphazero_g3-b18s2_leafeu.onnx, models\g3-b29s1.spec.json, models\g3-b29s2.spec.json, models\g3-b14s1.spec.json, models\g3-b14s2.spec.json, models\g3-b18s1.spec.json, models\g3-b18s2.spec.json | Format-Table Hash, Path
```

Abweichung: anhalten.

## 4. Laeufe

Erst je Lauf ein Trockenlauf (schreibt nichts), Befehlszeile lesen: Tag, Arena-Seed und `ST-B` (0 bei `-Ref b14`, 1 bei
`-Ref b18`) muessen Abschnitt 1 entsprechen.

```
pwsh -NoProfile -File tools/chains/entity_g3_b29_arena.ps1 -Seed 1 -Ref b14 -DryRun
```

Dann je Lauf ein eigener Terminal-Tab, NACHEINANDER (Arena 1 zuerst), ohne Pipe, ohne Umleitung, mit Waechter auf die
Status-Datei:

```
pwsh -NoProfile -File tools/chains/entity_g3_b29_arena.ps1 -Seed 1 -Ref b14
```

```
pwsh -NoProfile -File tools/chains/entity_g3_b29_arena.ps1 -Seed 2 -Ref b14
```

```
pwsh -NoProfile -File tools/chains/entity_g3_b29_arena.ps1 -Seed 1 -Ref b18
```

```
pwsh -NoProfile -File tools/chains/entity_g3_b29_arena.ps1 -Seed 2 -Ref b18
```

Nach dem Start von `-Seed 1 -Ref b18` die Spec-Kopie `evaluations/artifacts/g3_b29_vs_b18_specs/p2_g3-b29s1.spec.json`
oeffnen und melden: `tiling_leaf_enumeration` 1, `single_pass_other_val` 0.

## 5. Rueckweg

Die Artefakte bleiben auf der ZWEITMASCHINE; die HAUPTMASCHINE liest sie ueber die Freigabe (nur Lesen). Je Lauf
(`<ref>`, `<tag>`, `<seed>` aus Abschnitt 1, `<N>` Seed):

- `evaluations/artifacts/g3_b29_vs_<ref>_<tag>_p2_g3-b29s<N>_vs_g3-<ref>s<N>_s<seed>_fixed200.json` (enthaelt `laufzeit`)
- `evaluations/artifacts/g3_b29_vs_<ref>_<tag>_p2_g3-b29s<N>_s<seed>_rounds.json`, `_columns.json`,
  `_plate_points.json`, `_chips.json`
- Spec-Kopien `evaluations/artifacts/g3_b29_vs_<ref>_specs/` und Status-Datei `logs/g3_b29_vs_<ref>_arena_s<N>.status`

Vorher schreibt die ZWEITMASCHINE eine Pruefsummenliste aller dieser Dateien in den Arbeitsordner:

```
Get-FileHash evaluations/artifacts/g3_b29_vs_* , evaluations/artifacts/g3_b29_vs_b14_specs/* , evaluations/artifacts/g3_b29_vs_b18_specs/* | ForEach-Object { "$($_.Hash.ToLower())  $((Resolve-Path -Relative $_.Path))" } | Set-Content evaluations/artifacts/g3_b29_arenas.sha256
```

Die HAUPTMASCHINE vergleicht nach dem Kopieren gegen diese Liste. Zurueckzumelden je Lauf: Ergebniszeile, `laufzeit`,
GEBREMST ja/nein.

## 6. Leseregel (aus par.11, festgelegt vor dem Lauf, Auswertung auf der HAUPTMASCHINE)

- **Arena 1 (t98/t99):** gepoolte Margin B-A ueber 80 Bloecke positiv mit z >= 2 = der Kopf traegt mit staerkerem
  Signal. Sonst NICHT getragen; dann gilt die zweite Erklaerung (Information wird nicht genutzt), der Kopf ist als Hebel
  erledigt.
- **Arena 2 (t100/t101):** Bericht, kein Tor. Gepaart je Block gegen t91/t92 (g3-b20sN mit ST, gleiche Seite A, gleiche
  Arena-Seeds): je Block Margin(t100/t101) minus Margin(t91/t92), Mittel und SE ueber die gepoolten 80 Bloecke, wie H1
  und H2.

## 7. Laufzeit (HERLEITUNG, keine Messung)

t91/t92 (gleiche Bauform, ST auf Seite B) brauchten auf dieser Maschine 2.614 / 2.580 s (16 Threads). Arena 1 ohne ST
sollte darunter liegen (nicht gemessen). Alle vier Laeufe zusammen grob 2,5-3 h. Gemessen wird im Lauf (`laufzeit`).
