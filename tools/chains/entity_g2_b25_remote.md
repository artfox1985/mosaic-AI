# Arbeitsanweisung: g2-b25 (ohne Traeger-Maske, 8 Epochen) auf der zweiten Maschine

Auftrag der Hauptsitzung vom 2026-12-03 (Nutzer: *"bereit mir vor dem chip paket, b25 noch auf der zweiten maschine
vor"*). Arm und Regeln: `evaluations/PREREG_entity_g2_window.md` par.5b (Zeile g2-b25 und Absatz darunter).
**Freigegeben 2026-12-03:** die Tessa-Auswertung erfuellt die Leseregel "Maske faellt" (par.7b ERGEBNIS).
**Vorher `git pull`:** der Cache-Schluessel nimmt seit Commit 085e6626 nur noch Dateinamen; ein aelterer Stand
rechnet auf dieser Maschine einen anderen Schluessel und wuerde neu mergen. Danach folgt auf dieser Maschine das Paket g2-b13/b14/S1.

Regeln wie `tools/chains/entity_g2_b01s2_remote.md`: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und
geschrieben wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit, kein Push; waehrend Training und
Arenen keine andere Last auf dieser Maschine.

## 1. Stand holen

- `git pull` aus der Freigabe, sobald die Hauptsitzung die Commits gemacht hat (Rezept
  `models/entity_g2_b25.recipe.json` und diese Kette kommen damit ueber git). Bis dahin beide Dateien plus
  `tools/chains/entity_g2_b25_followup.ps1` direkt aus der Freigabe kopieren.
- Daten (gleiche relative Pfade; was von g2-b01s2 schon lokal liegt, nicht neu holen):

| Datei | Groesse (Hauptmaschine) | Zweck |
| --- | --- | --- |
| `data/policy_carrier_manifest_entity_g2_pdose2000.json` | 131 KB | Manifest "alle Fenster-Dateien tragen Policy" |
| `data/.cache_ff513b06368d.h5` | 840 MB | Trainings-Monolith dieses Manifests (von g2-b20 gebaut; Schluessel 2026-12-03 nachgerechnet: Trainingsliste unter der Umgebung von g2-b20 ergibt ff513b06368d, Kontrolle g2-b01 ergibt dessen 6efe3bdace3a) |
| `data/.cache_caf6bcd32630.h5` | 13 MB | g2-Val-Cache (40 Dateien) unter demselben Manifest (ebenso nachgerechnet) |
| `data/window_entity_g2.txt`, alle 2.600 Fenster-`.pkl`, `models/alphazero_g1-b58.pth` | | liegen seit g2-b01s2 lokal |
| Tessa-Val-Satz, `data/.cache_2867d7ca9ff7.h5`, Tessa- und g1-b58-ONNX samt Specs | | liegen seit g2-b01s2 lokal (A1 und Arenen) |

## 2. Training, je Seed (erst s1, dann s2)

Ohne Pipe, ohne Umleitung, im Terminal-Tab:

```
python -X utf8 -u train.py --recipe models/entity_g2_b25.recipe.json --class base --name g2-b25s1_p --seed 1
```

Abbruch: derselbe Befehl mit `--resume`. Pruefungen gleich nach dem Start (sonst abbrechen und melden):
1. Log `2600 Dateien als Fenster gesetzt` und `Val-Split aus 200 von 2600 Kandidaten gezogen (40 Val-Dateien)`.
2. Log `Namenspfad: '.cache_ff513b06368d.h5' -- Schluessel ff513b06368d bestaetigt.` Ein anderer Schluessel: NICHT
   neu mergen, melden.
3. Manifest gegen `models/manifest_train_g2-b01s1_p_20261203_110101.json` diffen: in `cli_args` duerfen sich nur
   `name`, `seed` und `recipe` unterscheiden, in `mosaic_env` nur `MOSAIC_CARRIER_MANIFEST`.

## 3. Folgekette je Seed

```
& .\tools\chains\entity_g2_b25_followup.ps1 -Seed 1
```

Liest die Policy-val-beste Epoche aus dem Manifest (gibt alle Epochen mit Policy-Val und Brier aus), dann A1,
Export, Paritaet, Fortschrittsmarke gegen Tessa (Seed 20262513 bzw. 20262523, Deckel 50 Paare) und Tor gegen g1-b58
(Seed 20262514 bzw. 20262524, Deckel 200 Paare), Arenen mit 14 Threads.

## 3b. g2-b26 = Verfahren von g2-b10 auf den b25-Checkpoints (beide Seeds)

Arm g2-b26 (`PREREG_entity_g2_window.md` par.5b, Zeile g2-b26 und Absatz "Kopplung mit g2-b10"), Verfahren wie g2-b10: Rumpf der Policy-val-besten Epoche
eingefroren, Wert-Hauptkopf samt A1-Bloecken neu (`tools/probes/round_block_probe.py --retrain-main-head`, Bau
2026-12-03). **Kopplung:** liegt in der `epoch_history` von g2-b25sN die Epoche mit der kleinsten
`policy_val_loss` SPAETER als die mit dem kleinsten `value_val_brier`, laeuft b26 auf dem b25-Checkpoint dieser
Policy-Epoche. b26 laeuft auf BEIDEN Seeds (Nutzer 2026-12-03), auch wenn beide Minima in derselben Epoche liegen (dann gleicher Rumpf wie A1, neuer Hauptkopf; die 2x2-Diagnose in par.5b braucht die Zelle). **Rueckrichtung** (Policy-Minimum VOR dem Brier-Minimum, Schranke in par.5b): b26 laeuft trotzdem als Zelle der 2x2-Diagnose, aber auf dem Rumpf der Policy-Epoche wie im Befehl; beide Epochen und `epoch_history` mit zurueckmelden. **Umgebung:** `--train-manifest` zeigt auf das Manifest von g2-b01 DESSELBEN Seeds (beide liegen per git in `models/`), nicht auf das von g2-b25: mit dem b25-Manifest bricht die Sonde gegen das Rezept ab (Traeger-Manifest pdose2000), mit dem b25-Rezept fehlte der Tessa-Val-Cache. Das Traeger-Manifest setzt nur das Policy-Gewicht, b26 trainiert nur Wert; die Folgekette macht dasselbe fuer A1. Je Seed, nach der Folgekette:

```
python -X utf8 -u tools/probes/round_block_probe.py --checkpoint models/alphazero_g2-b25sN_p_epE.pth --recipe models/entity_g2_train.recipe.json --recipe-class base --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --retrain-main-head --main-head-init checkpoint --seed N --train-manifest models/manifest_train_g2-b01sN_p_<Zeitstempel>.json --out evaluations/artifacts/round_block_probe_g2-b26sN.json --save-checkpoint models/alphazero_g2-b26sN.pth --save-version g2-b26sN --device cuda
python -X utf8 export_onnx.py --version g2-b26sN --margin-leaf-mode eu
python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints models/alphazero_g2-b26sN.pth --out evaluations/artifacts/entity_native_margin_parity_g2-b26sN.json
```

(`N` = Seed, `E` = Policy-val-beste Epoche, die die Folgekette ausgibt.) Erstlauf der Sonde mit dem neuen Schalter:
bricht sie ab (etwa an der Nachrechnungskontrolle des Hauptkopfs, Toleranz 1e-4), NICHT reparieren, Log melden.
Arenen fuer b26 erst nach Ruecksprache. Name NIE g2-b10sN: g2-b10 ist der Arm auf g2-b01 (Hauptmaschine).

## 4. Bericht an die Hauptsitzung (ueber den Nutzer)

- `epoch_history` je Epoche (`policy_val_loss`, `value_val_brier`, `value_val_loss`, Train-Verluste), gewaehlte
  Epoche, Epoche des Brier-Minimums, `laufzeit` mit GPU-Name.
- A1 (`round_block_posttrain_g2-b25sN.json`), Paritaet, beide Arenen (Endstand, SPRT, Punkte, Margin).
- Falls 3b gelaufen: `round_block_probe_g2-b26sN.json` (Block `main_head`, beste Epochen) und die Paritaet von g2-b26sN.
- Alles bleibt lokal liegen; die Hauptmaschine holt es ueber die Freigabe dieser Maschine.
