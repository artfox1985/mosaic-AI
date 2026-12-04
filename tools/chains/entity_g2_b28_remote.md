# Arbeitsanweisung: g2-b28 (g2-b25 Epoche 2 mit A1) auf der zweiten Maschine

Auftrag der Hauptsitzung vom 2026-12-03 (Nutzer: *"bereite mir die arbeitsanweisung fuer die zweite maschine fuer b28
vor"*). Arm und Regeln: `evaluations/PREREG_entity_g2_window.md` par.5b, Zeile g2-b28, und `evaluations/PREREG_entity_g2_carrier_mask_arena.md` par.4, Absatz "Arena g2-b28 gegen
g2-b01". Frage: traegt der Wegfall der Traeger-Maske ALLEIN in der Arena, an einem Stand ohne Wertverlust? Die Arena
g2-b25 gegen g2-b01 vermengt die Maske mit der Policy-Epoche 7, an der der Brier 0,007 bis 0,009 ueber g2-b01 liegt.

Regeln wie `tools/chains/entity_g2_b25_remote.md`: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und
geschrieben wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit, kein Push; waehrend A1 und Arena
keine andere Last auf dieser Maschine. **Reihenfolge: erst nach der Arena g2-b25 gegen g2-b01** (beide Seeds), nicht
parallel dazu.

## 1. Stand holen

- Den Stand der Hauptmaschine ueber das Netzwerk ziehen, kein `git pull` (Nutzer 2026-12-03). Gebraucht werden
  daraus `tools/chains/entity_g2_b28_remote.ps1` und diese Datei.
- Kein neues Datenpaket. Gebraucht wird nur, was von g2-b25/g2-b26 lokal liegt:

| Datei | Zweck | Stand |
| --- | --- | --- |
| `models/alphazero_g2-b25sN_p_ep2.pth` (N = 1, 2) | Basis von g2-b28 | Epochen-Checkpoints des b25-Trainings; ob sie noch liegen, ist von der Hauptmaschine aus UNGEPRUEFT |
| `models/manifest_train_g2-b25sN_p_*.json`, `models/entity_g2_b25.recipe.json` | Umgebung von A1 | wie bei g2-b26 |
| `data/.cache_ff513b06368d.h5`, `data/.cache_fc527bedb0b2.h5` | Trainings-Monolith und Val-Cache von A1 | wie bei g2-b26 |
| `models/alphazero_g2-b25sN.pth`, `models/alphazero_g2-b01sN.pth` | Offline-Vergleich | A1-Netze; g2-b01s1 stammt von der Hauptmaschine |
| `models/alphazero_g2-b01sN_leafeu.onnx`, `models/g2-b01sN.spec.json`, `models/g2-b25sN.spec.json` | Arena | wie fuer die Arena g2-b25 gegen g2-b01 |

**Fehlt ein `_p_ep2`-Checkpoint: NICHT neu trainieren, melden.** Der Ersatz laut Prereg (g2-b20sN, gleiches Rezept
mit 2 Epochen) ist ein Entscheid der Hauptsitzung, weil er die Identitaet des Arms aendert.

## 2. Bau und Offline-Vergleich, je Seed (erst s1, dann s2)

Im Terminal-Tab, ohne Pipe und ohne Umleitung:

```
& .\tools\chains\entity_g2_b28_remote.ps1 -Seed 1 -NoArena
```

Das Skript gibt die `epoch_history` von g2-b25sN aus, legt `models/g2-b28sN.spec.json` an (Kopie der b25-Spec) und
faehrt A1 auf `_p_ep2` (Umgebung wie A1 von g2-b25: Rezept `entity_g2_b25`, eigenes b25-Manifest, kein
`--train-manifest`), Export E[u], Paritaet und den Offline-Vergleich auf dem Tessa-Val-Satz gegen die A1-Netze
g2-b01sN und g2-b25sN (Pruefhaelfte und alle Dateien).

Pruefungen (sonst anhalten und melden, nichts reparieren):
1. Ausgabe "g2-b28 laeuft auf Epoche 2"; die Zeile der Epoche 2 zeigt s1 policy_val 1,2972 / brier 0,18474, s2
   1,2982 / 0,18399 (Werte der Hauptmaschine aus den Manifesten).
2. A1-Abnahme wie bei g2-b25: in `round_block_posttrain_g2-b28sN.json` keine Runde R1-R4 mit Block schlechter als
   Hauptkopf (KI ganz ueber 0). Trifft das zu, Arena NICHT starten, melden.
3. Paritaet des Exports bestanden.
4. Im A1-Artefakt `train_manifest` = Manifest von g2-b25sN, `val_cache` = `data/.cache_fc527bedb0b2.h5`, `n` wie
   bei g2-b25 (4.916.099 Trainingszeilen, Pruefhaelfte R1-R4 126.918 Zeilen, 75 Dateien).

## 3. Arena gegen g2-b01, je Seed

```
& .\tools\chains\entity_g2_b28_remote.ps1 -Seed 1 -ArenaOnly
```

A = g2-b01sN (A1-Netz), B = g2-b28sN, gespiegelt, @400, c_puct 1,5, Blockgroesse 5, Basis-Seed 20263101,
`MOSAIC_ENTITY_NATIVE=1`, **feste 200 Paare ohne SPRT-Stopp** (`--fixed-length`), 14 Threads (anderer Wert:
`-Threads`, im Bericht nennen). Danach Spalten-Kennzahlen und Plattenpunkte. Abbruch: den `paired_gating`-Befehl aus
dem Skript mit `--resume` wiederholen, die fertigen Bloecke bleiben.

Wer beide Schritte am Stueck fahren will, laesst die Schalter weg; die A1-Abnahme (Pruefung 2) muss dann vor dem
Lesen der Arena nachgeholt werden.

## 4. Bericht an die Hauptsitzung (ueber den Nutzer)

- `round_block_posttrain_g2-b28sN.json`, `entity_native_margin_parity_g2-b28sN.json`.
- `b28sN_vs_b01_b25_tessa_eval.json` und die vier Paar-Artefakte `b28sN_vs_b01_pairs_*.json`,
  `b28sN_vs_b25_pairs_*.json`.
- `paired_g2-b01sN_vs_g2-b28sN_s20263101_fixed200.json`, `arena_columns_b28sN_s20263101.json`,
  `plate_points_b28sN_s20263101.json`; dazu Laufzeit, Threads und ob etwas nebenher lief.
- Alles bleibt lokal liegen; die Hauptmaschine holt es ueber die Freigabe dieser Maschine. Auswertung (Margin B minus
  A gepoolt ueber 80 Bloecke, zweite Lesung gegen g2-b25, sechs Kennzahlen) macht die Hauptsitzung.
