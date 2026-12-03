# Arbeitsanweisung: Basis-Training g2-b01s2_p auf der zweiten Maschine

Auftrag der Hauptsitzung vom 2026-12-03 (Nutzer: Seed 2 auf der zweiten Maschine). Seed 1 (`g2-b01s1_p`) ist
auf der Hauptmaschine fertig; dort laufen A1-Nachtraining und Arenen fuer Seed 1. Du machst Seed 2 komplett:
Basis-Training `g2-b01s2_p` (Stand VOR A1, `docs/generation_naming.md`), danach A1, Export, Paritaet,
Fortschrittsmarke gegen Tessa und Tor gegen g1-b58 (Abschnitt 5, Nutzer 2026-12-03: "a1 training fuer seed 2
und die arena spiele dann auf maschine 2 gleich mitlaufen"). Kein Commit, kein Push.

Regeln aus `docs/tessa_remote_generation.md` Abschnitt 0: die Freigabe der Hauptmaschine
(`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim Nutzer) wird NUR gelesen; gerechnet und geschrieben wird
ausschliesslich im lokalen Klon. `player_profiles.json` nie bearbeiten oder committen. CLAUDE.md des Klons gilt.

## 1. Vorbedingungen

- GPU frei, PyTorch sieht CUDA: `python -c "import torch; print(torch.cuda.is_available(), torch.cuda.get_device_name(0))"`.
- Keine andere Rechenlast auf dieser Maschine waehrend des Laufs (Schwarm-Erzeugung o. ae. vorher beenden
  oder den Nutzer fragen).
- Lokaler Klon auf Stand mindestens Commit `5f5b4de0` (`git pull` aus der Freigabe). Rezept
  `models/entity_g2_train.recipe.json` und `train.py` kommen damit ueber git.

## 2. Daten holen (aus der Freigabe in den lokalen Klon, gleiche relative Pfade)

| Datei | Groesse (Hauptmaschine) | Zweck |
| --- | --- | --- |
| `data/window_entity_g2.txt` | klein | Fensterliste, 2.600 Dateien |
| `data/policy_carrier_manifest_entity_g2.json` | klein | Traeger-Maske (Rezept-env `MOSAIC_CARRIER_MANIFEST`) |
| `data/.cache_6efe3bdace3a.h5` | 800 MB | Trainings-Monolith (Fenster minus Val, 2.560 Dateien); hiess bis 2026-12-03 `.cache_d8f5cca700e7.h5` (Schluessel ueber volle Pfade, siehe unten) |
| `engine/py/corpus_dataset.py`, `tools/migrate_cache_key_to_names.py` | klein | NUR solange der Schluessel-Umbau nicht ueber git kommt (siehe unten) |
| jede `.pkl` aus `data/window_entity_g2.txt`, die lokal fehlt | zusammen 2.515 MB | Fenster; fehlt ein Eintrag, bricht train.py ab (train.py:1661-1664) |
| `models/alphazero_g1-b58.pth` | 9,7 MB | Warmstart (`load: g1-b58`) |
| `models/manifest_train_g2-b01s1_p_20261203_110101.json` | klein | Referenz-Manifest fuer den Abgleich unten |
| die 150 `.pkl` aus `data/window_entity_g1_k12_val.txt` samt der Liste, soweit lokal fehlend | 156 MB | fester Tessa-Val-Satz fuer A1 |
| `data/.cache_2867d7ca9ff7.h5` | 46 MB | Val-Cache dieses Satzes unter der g2-Umgebung (A1 baut ihn absichtlich nicht selbst) |
| `models/alphazero_v35-b16_brierbest.onnx`, `models/v35-b16_brierbest.spec.json` | 11 MB | Tessa fuer die Fortschrittsmarke |
| `models/alphazero_g1-b58_leafeu.onnx`, `models/g1-b58.spec.json` | 9,7 MB | Gegner im Tor, Spec-Vorlage fuer g2-b01s2 |
| `tools/chains/entity_g2_b01s2_followup.ps1`, `tools/probes/round_block_probe.py` | klein | Folgekette (Abschnitt 5); NUR solange nicht ueber git |

Liegt eine Fenster-Datei lokal schon (Schwarm-Klassen sind hier erzeugt worden), Groesse gegen die Freigabe
pruefen statt blind zu ueberschreiben. Danach muessen alle 2.600 Eintraege lokal in `data/` liegen.

**Schluessel-Umbau 2026-12-03:** der Fenster-Schluessel enthielt bisher die VOLLEN Pfade der Dateiliste, derselbe
Monolith bekam auf dieser Maschine also einen anderen Namen als auf der Hauptmaschine, und train.py fand ihn nicht.
Seit dem Umbau (`corpus_dataset.window_cache_key`) gehen nur die Dateinamen ein; der Monolith heisst auf beiden
Maschinen `.cache_6efe3bdace3a.h5`. Steht der Umbau noch nicht im git-Stand der Freigabe (`git log -1` zeigt
keinen Commit mit "Dateinamen" im Titel), die beiden Code-Dateien aus der Tabelle direkt aus der Freigabe
kopieren und vor dem naechsten `git pull` mit `git checkout -- engine/py/corpus_dataset.py` und Loeschen der
Werkzeug-Datei zuruecksetzen. Eine lokal vorhandene `.cache_*.h5` mit dem Inhalt des Monolithen unter altem Namen
ist nicht nutzbar: den Monolithen unter dem NEUEN Namen kopieren, nicht umbenennen.

## 3. Start

Ohne Pipe, ohne Umleitung, als Hintergrundaufgabe oder im Terminal-Tab (Laufzeit auf der Hauptmaschine
3.257 s fuer Seed 1, dort mit CPU-Nebenlast):

```
python -X utf8 -u train.py --recipe models/entity_g2_train.recipe.json --class base --name g2-b01s2_p --seed 2
```

Abbruch: derselbe Befehl mit `--resume`.

## 4. Pruefungen gleich nach dem Start (sonst abbrechen und melden)

1. Log: `--file-list data/window_entity_g2.txt: 2600 Dateien als Fenster gesetzt`.
2. Log: `MOSAIC_VAL_POOL: Val-Split aus 200 von 2600 Kandidaten gezogen (40 Val-Dateien)`.
3. Log: `Namenspfad: '.cache_6efe3bdace3a.h5' -- Schluessel 6efe3bdace3a bestaetigt.` Ein anderer Schluessel
   heisst: anderes Fenster oder anderer Split; NICHT neu mergen, sondern melden.
4. Das neue `models/manifest_train_g2-b01s2_p_*.json` gegen das Referenz-Manifest diffen: in `cli_args`
   duerfen sich nur `name` und `seed` unterscheiden; `mosaic_env`, `recipe`, `python_constants` und
   `corpus_composition` muessen gleich sein. `engine_config` und `git_dirty` duerfen abweichen, wenn der
   Unterschied erklaert ist (Wheel-Stand der Maschine); dann im Bericht nennen.
   Die Warnung "Cache-Umgebung weicht ab: MOSAIC_VAL_POOL" ist bekannt und harmlos (auch bei Seed 1).

## 5. Folgekette: A1, Export, Paritaet, Arenen

Erst nach erfolgreichem Training und Bericht der `epoch_history`. Die Epoche des Brier-Minimums
(`value_val_brier`) ist das Argument (Seed 1: Epoche 2):

```
& .\tools\chains\entity_g2_b01s2_followup.ps1 -Epoch <N>
```

Im Terminal-Tab, ohne Pipe. Schritte: A1 (GPU, auf der Hauptmaschine 665 s), Export mit Blattwert E[u],
Paritaet nativ gegen PyTorch, Fortschrittsmarke gegen Tessa (Seed 20262003, eigene Spec `models/g2-b01s2.spec.json`
= Kopie von `g1-b58.spec.json`, SPRT, Deckel 50 Paare), Tor gegen g1-b58 (Seed 20262004, Deckel 200 Paare). Arenen
mit 14 Threads; waehrend der Arenen keine andere Last auf dieser Maschine. Bricht ein Schritt ab: Meldung lesen,
nicht improvisieren, melden.

## 6. Bericht an die Hauptsitzung (ueber den Nutzer)

- Training: Ende und Exit-Code, `epoch_history` je Epoche (`value_val_brier`, `value_val_loss`, `policy_val_loss`),
  Epoche des Brier-Minimums, `laufzeit` plus GPU-Name (andere Hardware, Wanduhr NICHT mit Seed 1 vergleichbar).
- A1: Zeilen `fruehstopp_je_block` R1-R4 aus dem Log bzw. `evaluations/artifacts/round_block_posttrain_g2-b01s2.json`.
- Arenen: Endstand, SPRT-Verdikt, Punkte je Seite und Margin aus den beiden `paired_*`-Artefakten.
- Alle Ergebnis-Dateien (Modelle, Manifeste, Artefakte unter `evaluations/artifacts/`) bleiben lokal liegen; die
  Hauptmaschine holt sie ueber die Freigabe dieser Maschine.