# Arbeitsauftrag zweite Maschine: g2-b07 (Austausch der aeltesten Aera), Training beider Seeds

Auftrag der Hauptsitzung vom 2026-12-08 (Nutzer: *"mach stufe 2 und g2-b07 bereit fuer die zweitmaschine"*).
Registriert in `evaluations/PREREG_entity_g3_window.md` par.11 A (Zeile der Armtabelle, Absatz "Zu g2-b07", Leseregel
vom 2026-12-08). Laeuft NACH `tools/chains/entity_g2_stage2_stage3_remote.md` (Stufe 2, Stufe 3, Arenen t15 / t16).

**Diese Anweisung aus der Freigabe der Hauptmaschine lesen** (`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim Nutzer).
Die Freigabe wird NUR gelesen; gerechnet und geschrieben wird ausschliesslich im lokalen Klon. Kein Commit, kein
Push, kein Bau am Wheel. `player_profiles.json` nie anfassen. Bei jedem Abbruch: Meldung woertlich festhalten, nicht
reparieren, anhalten.

## 1. Worum es geht

g2-b07 ist g2-b01 mit EINER Aenderung am Fenster: die aelteste Aera (400 Schwarm-Dateien von v34-b01, 4.000 Partien)
ist ersetzt durch gleich viele normale Schwarm-Partien des Erzeugers (400 Dateien `selfplay_g1-b58-value-plain`,
auf dieser Maschine erzeugt). Frage: traegt der Altbestand noch, bei gleicher Menge? Hier wird nur TRAINIERT, beide
Seeds, 8 Epochen wie g2-b01. Kein A1, kein Export, keine Arena: gelesen wird offline auf der Hauptmaschine, eine
Arena gibt es nur bei einem Unterschied und nur auf Nutzer-Entscheid.

## 2. Vorbedingungen

- Git-Stand wie in `entity_g2_stage2_stage3_remote.md` Abschnitt 2 (Klon enthaelt `01c7e0b5`); Wheel unveraendert.
- Die 400 Dateien `data/selfplay_g1-b58-value-plain_*.pkl` liegen lokal (hier erzeugt). Fehlen welche: nicht von
  der Hauptmaschine holen, melden.
- `data/window_entity_g2.txt`, `data/window_entity_g2_val.txt` (falls vorhanden), alle 2.600 Fenster-`.pkl`,
  `data/policy_carrier_manifest_entity_g2.json` und `models/alphazero_g1-b58.pth` liegen seit g2-b01s2 lokal.
- Neben dem Training keine Arena und kein zweites Training starten.

An der Freigabe der zweiten Maschine gelesen (2026-12-08): 400 Dateien `selfplay_g1-b58-value-plain_*.pkl`;
`data/window_entity_g2.txt` mit 2.600 Dateien, alle lokal vorhanden, darunter 400 der aeltesten Aera (v34-b01
`value-deviate-s400-k12` / `value-excursion-s400-k12`) und 200 `selfplay_g1-b58-policy_` (daher im Log "Val-Split
aus 200 von 2600"); die Liste ist bis auf Zeilenenden gleich der der Hauptmaschine. `models/alphazero_g1-b58.pth`,
`data/policy_carrier_manifest_entity_g2.json` (ohne `value-plain`) und der Monolith `data/.cache_6efe3bdace3a.h5`
von g2-b01 liegen dort. `data/window_entity_g2_val.txt` gibt es dort NICHT; das ist in Ordnung, das Fensterwerkzeug
prueft diese Datei nur, wenn sie existiert (`tools/build_window_entity_g2_b07.py` Zeile 95), und rechnet den
Val-Split sonst aus dem g2-Fenster nach. Das Rezept `entity_g2_b07` unterscheidet sich von `entity_g2_train`
(g2-b01) nur in `file_list` (geprueft).

## 3. Dateien aus der Freigabe holen

Gleicher relativer Pfad, nur lesen, danach `Get-FileHash` (SHA256) gegen die Quelle; liegt eine Zieldatei lokal
schon, NICHT ueberschreiben, sondern melden.

| Datei | Zweck |
| --- | --- |
| `tools/build_window_entity_g2_b07.py` | baut die Fensterliste (in keinem Commit bis `01c7e0b5`) |
| `models/entity_g2_b07.recipe.json` | Rezept = g2-b01, nur andere Fensterliste (ebenso) |

## 4. Fensterliste bauen

```
python -X utf8 tools/build_window_entity_g2_b07.py --check
python -X utf8 tools/build_window_entity_g2_b07.py
```

Das Werkzeug ist NEU und auf der Hauptmaschine nicht gelaufen (dort ist die Maschine belegt); `--check` ist seine
Abnahme. Erwartete Ausgabe: `2600 Dateien im g2-Fenster, 400 der aeltesten Aera entfernt, 400 Ersatzdateien
value-plain, Fenster 2600` und `Val-Split nachgerechnet: dieselben 40 Dateien wie g2-b01`. Bei `ABBRUCH`: nichts
von Hand anpassen, melden. Geschrieben werden `data/window_entity_g2_b07.txt`, `_b07_train.txt`, `_b07_val.txt`.

## 5. Training, je Seed (erst s1, dann s2)

Im Terminal-Tab, ohne Pipe und ohne Umleitung:

```
python -X utf8 -u train.py --recipe models/entity_g2_b07.recipe.json --class base --name g2-b07s1_p --seed 1
python -X utf8 -u train.py --recipe models/entity_g2_b07.recipe.json --class base --name g2-b07s2_p --seed 2
```

Abbruch: derselbe Befehl mit `--resume`. Pruefungen gleich nach dem Start (sonst abbrechen und melden):

1. Log `2600 Dateien als Fenster gesetzt` und `Val-Split aus 200 von 2600 Kandidaten gezogen (40 Val-Dateien)`.
2. Der Cache-Schluessel ist NEU (anderes Fenster), also verschieden von `6efe3bdace3a`; Schluessel im Bericht
   nennen. Beim ersten Seed baut `train.py` die Block-Caches der 400 Ersatzdateien und fuegt den Monolithen neu
   zusammen (Dauer hier nicht gemessen, im Bericht nennen); der zweite Seed muss DENSELBEN Schluessel bestaetigen
   und darf nicht neu bauen.
3. Manifest gegen das von g2-b01s2 auf dieser Maschine diffen (`models/manifest_train_g2-b01s2_p_*.json`): in
   `cli_args` duerfen sich nur `name`, `seed`, `recipe` und `file_list` unterscheiden, `mosaic_env` muss gleich
   sein. In `policy_carriers` (bzw. der Traeger-Zeile im Log) darf KEINE Datei `value-plain` als Policy-Traeger
   stehen: die Ersatzklasse traegt wie die ersetzte nur Wertziele.

## 6. Bericht

In eine NEUE Datei `tools/chains/entity_g2_b07_report.md`:

- Ausgabe des Fensterwerkzeugs woertlich; Hash der drei Listen;
- je Seed: die drei Pruefungen aus Abschnitt 5, Cache-Schluessel, Dauer des Cache-Baus, `epoch_history` je Epoche
  (`policy_val_loss`, `value_val_brier`, `value_val_loss`, Train-Verluste), Epoche des Brier-Minimums, `laufzeit`
  mit GPU-Name, Nebenlast ja / nein.

Lesung (steht fest, nicht hier entscheiden; `PREREG_entity_g3_window.md` par.11 A): offline auf dem Tessa-Val-Satz
gegen g2-b01sN, gepaart je Zustand, auf der Hauptmaschine.

## 7. Danach

STOPP. Alles bleibt lokal liegen; geholt werden `models/alphazero_g2-b07s*`, `models/manifest_train_g2-b07s*`, die
drei Listen `data/window_entity_g2_b07*.txt` und der Bericht. Kein weiterer Arm ohne neue Anweisung der Hauptsitzung.

Nachtrag 2026-12-08/09 (Nutzer: Reihenfolge Stufe 2/3, g2-b07, dann g2-b87s3; g2-b07 wurde vor den Rest von
Stufe 3 gezogen): nach dem Bericht von g2-b07 zuerst `tools/chains/entity_g2_stage2_stage3_remote.md` Abschnitt 6a
(Korrektur, vier A1 g2-b84sN / g2-b85sN, Arenen t15 und t16 mit beiden Seeds) aus der Freigabe der Hauptmaschine lesen und abarbeiten, danach
`tools/chains/entity_g2_b87_seed3_remote.md`, beginnend mit dem Vorspulen auf `be26f1cb` (dort Abschnitt 2.1).
