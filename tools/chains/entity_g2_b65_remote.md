# Arbeitsanweisung: g2-b65 (beide Seeds), A1 als g2-b67 und Arena t6 auf der zweiten Maschine

Auftrag der Hauptsitzung vom 2026-12-07 (Nutzer: Anweisung schreiben, Arenen sollen dort auch laufen). Auf der
Hauptmaschine laufen die Trainingskette g2-b44a / g2-b44b und Arenen; g2-b65 steht dort am Ende der Kette. Du machst
die Linie g2-b65 komplett: Training beider Seeds, Val-Auswertung, Wahl des besten Stands, A1 (ergibt g2-b67sN),
Zugabweichung K8a, Arena t6 gegen g2-b28sN. Registriert in `evaluations/PREREG_entity_shared_base_towers.md` par.5c
(g2-b65) und par.10 "URFORM-STAENDE NACH A1" (g2-b67, t6). Kein Commit, kein Push.

Regeln aus `docs/tessa_remote_generation.md` Abschnitt 0: die Freigabe der Hauptmaschine
(`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim Nutzer) wird NUR gelesen; gerechnet und geschrieben wird
ausschliesslich im lokalen Klon. `player_profiles.json` nie bearbeiten oder committen. CLAUDE.md des Klons gilt.
Bricht ein Schritt ab: Meldung lesen, nicht improvisieren, melden.

## 1. Vorbedingungen

- Git-Stand der Hauptmaschine ueber das Netzwerk ziehen, mindestens Commit `7f0497bc` (bringt
  `models/entity_g2_b65.recipe.json` und den Arm `b65` in `tools/chains/entity_g2_value_arms.ps1`).
- **Engine-Quellen NUR ueber git, nie als Datei aus der Freigabe kopieren.** Im Arbeitsbaum der Hauptmaschine liegt
  ein unfertiger, nicht kompilierter Umbau in `engine/src/` (Kalibrierungs-Arena); er gehoert nicht in dein Wheel.
- Wheel auf dem Stand des letzten Engine-Commits `b7189a85` (`git log -1 -- engine/src` zeigt ihn). Ist das
  installierte Wheel aelter als dieser Commit oder unklar, neu bauen (aus `engine/`, ohne Pipe):

  ```
  python -m maturin build --release
  python -m pip install --force-reinstall --no-deps <die eben erzeugte Datei unter target/wheels>
  ```

- GPU frei, PyTorch sieht CUDA. Keine andere Rechenlast waehrend Training, K8a und Arena.

## 2. Dateien holen (aus der Freigabe in den lokalen Klon, gleiche relative Pfade)

Vieles liegt von g2-b25 / g2-b28 schon lokal; dann Groesse gegen die Freigabe pruefen statt blind ueberschreiben.

| Datei | Groesse (Hauptmaschine) | Zweck |
| --- | --- | --- |
| `data/window_entity_g2.txt`, `data/window_entity_g2_train.txt`, samt aller dort genannten `.pkl` | Listen klein | Trainingsfenster; A1 liest die Trainingsliste |
| `data/policy_carrier_manifest_entity_g2_pdose2000.json` | klein | Traeger-Maske (Rezept-env) |
| Trainings-Monolith `data/.cache_<Schluessel>.h5` | siehe unten | wie bei g2-b28 |
| `data/window_entity_g1_k12_val.txt` samt der 150 `.pkl` | 156 MB | fester Tessa-Val-Satz (Val-Auswertung, A1, K8a) |
| `data/.cache_eb9c542319c1.h5` | 47,9 MB | Val-Cache der Val-Auswertung |
| `data/.cache_fc527bedb0b2.h5` | 47,9 MB | Val-Cache von A1 |
| `models/alphazero_g2-b35s1_p1_ep8.pth`, `models/alphazero_g2-b35s2_p1_ep8.pth` | je 15,0 MB | Basis (`--load`) |
| `models/alphazero_g2-b25s1_p_ep2.pth`, `models/alphazero_g2-b25s2_p_ep2.pth` | je 9,1 MB | Bezug der Val-Auswertung |
| `models/manifest_train_g2-b35s1_p2row_20261205_020522.json` | klein | Referenz-Manifest (Abschnitt 4) |
| `models/alphazero_g2-b28s1_leafeu.onnx`, `models/alphazero_g2-b28s2_leafeu.onnx`, `models/g2-b28s1.spec.json`, `models/g2-b28s2.spec.json` | je 9,7 MB | Arena-Gegner und Spec-Vorlage |
| `evaluations/artifacts/entity_native_margin_parity_g2-b28s1.json`, `..._g2-b28s2.json` | klein | Paritaetsbeleg des Gegners (die Arena-Kette verlangt ihn) |
| `models/alphazero_g2-b53s1_leafeu.onnx`, `models/alphazero_g2-b53s1_leafeu.onnx.sources.json`, `models/g2-b53s1.spec.json` | 10,8 MB | nur fuer die Gleichheitspruefung (Abschnitt 6) |
| `evaluations/artifacts/towers_a1_t3_s1_g2-b28s1_vs_g2-b53s1_s20263101_fixed200.json` | 7,2 MB | Bezugs-Arena der Gleichheitspruefung |

**Trainings-Monolith:** sein Name steht im Trainingslog in der Zeile `Namenspfad: '.cache_<Schluessel>.h5'`. Erwartet
wird `data/.cache_ff513b06368d.h5` (840 MB, so in `tools/chains/entity_g2_b28_remote.md`; fuer g2-b65 NICHT am Log
nachgelesen). Nennt das Log einen anderen Schluessel oder will train.py neu mergen: abbrechen und melden.

## 3. Training und Val-Auswertung

Im Terminal-Tab, ohne Pipe, ohne Umleitung:

```
& .\tools\chains\entity_g2_value_arms.ps1 -Arm b65 -Seeds 1,2
```

Die Kette trainiert `g2-b65s1` und `g2-b65s2` (Klasse `phase2_b65`: Wert-Fusion 512 warm, Basis eingefroren,
Lernrate 1,5e-05, 8 Epochen) und schreibt danach `evaluations/artifacts/towers_val_eval_g2-b65sN.json`. Auf der
Hauptmaschine dauerte eine Phase 2 dieser Bauform 34 min allein (andere Hardware, nicht uebertragbar).

## 4. Pruefungen gleich nach dem Start (sonst abbrechen und melden)

1. Log nennt die Wert-Fusion mit Breite 512, Start `copy`, Lernrate des Wert-Turms 1,5e-05 und Cosine-T_max 12.
2. Log: `Namenspfad` wie in Abschnitt 2.
3. Das neue `models/manifest_train_g2-b65s1_*.json` gegen das Referenz-Manifest diffen: in `cli_args` duerfen sich
   nur `name` und `lr` unterscheiden; `mosaic_env`, `python_constants` und `corpus_composition` muessen gleich
   sein. `recipe` nennt die andere Rezeptdatei und Klasse. `engine_config` und `git_dirty` duerfen abweichen, wenn
   der Unterschied erklaert ist; dann im Bericht nennen.

## 5. Bester Stand je Seed

Registrierte Regel (par.10): kleinster zeilengewichteter Brier ueber R3 bis R5 auf dem Tessa-Val-Satz. Ablesen:

```
python -X utf8 tools/chains/entity_g2_b65_remote_pick.py 1
python -X utf8 tools/chains/entity_g2_b65_remote_pick.py 2
```

Das Skript (aus der Freigabe kopieren, falls es nicht ueber git kommt) druckt je Epoche n, Brier R1 bis R5, den
gewichteten Brier R3 bis R5 und die gewaehlte Epoche `<E>`. Es waehlt nur, es aendert nichts.

## 6. Gleichheitspruefung der Arena (VOR jeder Arena, einmalig)

Frage: spielt diese Maschine mit ihrem Wheel dieselben Partien wie die Hauptmaschine? Die ersten 10 Paare der
Arena t3 Seed 1 werden nachgespielt und Feld fuer Feld verglichen (CPU-Volllast, nichts daneben):

```
$env:MOSAIC_ENTITY_NATIVE = "1"
python -X utf8 -u tools/probes/arena_load_bytecheck.py --reference evaluations/artifacts/towers_a1_t3_s1_g2-b28s1_vs_g2-b53s1_s20263101_fixed200.json --model-a models/alphazero_g2-b28s1_leafeu.onnx --model-b models/alphazero_g2-b53s1_leafeu.onnx --name-a g2-b28s1 --name-b g2-b53s1 --spec-a models/g2-b28s1.spec.json --spec-b models/g2-b53s1.spec.json --sims 400 --c-puct 1.5 --seed 20263101 --threads 14 --board-calls sequential --pairs 10 --load-label "zweite Maschine, exklusiv" --out evaluations/artifacts/arena_load_bytecheck_second_machine.json
```

- **GLEICH:** weiter mit Abschnitt 7.
- **VERSCHIEDEN:** keine Arena starten. Die erste abweichende Stelle aus der Ausgabe melden; Training, A1 und K8a
  duerfen trotzdem laufen. Ob eine Arena mit anderem Wheel oder anderer Gleitkomma-Rechnung zaehlt, entscheidet
  der Nutzer. UNGEPRUEFT: ob native Inferenz auf einer anderen CPU ueberhaupt bitgleich rechnet.

## 7. A1: aus g2-b65sN wird g2-b67sN

Je Seed, nacheinander, im Terminal-Tab (GPU; auf der Hauptmaschine 792 s allein). `-BlockLr 0.00005` ist Pflicht,
sonst erben die Bloecke die kleine Lernrate des Rezepts:

```
& .\tools\chains\entity_g2_towers_a1.ps1 -Source g2-b65s1_ep<E> -Version g2-b67s1 -Recipe models/entity_g2_b65.recipe.json -RecipeClass phase2_b65 -Seed 1 -BlockLr 0.00005
& .\tools\chains\entity_g2_towers_a1.ps1 -Source g2-b65s2_ep<E> -Version g2-b67s2 -Recipe models/entity_g2_b65.recipe.json -RecipeClass phase2_b65 -Seed 2 -BlockLr 0.00005
```

Vorher jeweils mit `-DryRun`. Die Kette macht A1, Export mit Blatt eu, Paritaet (tract und nativ) und legt
`models/g2-b67sN.spec.json` als Kopie der Spec von g2-b28sN an. Danach pruefen, dass beide Specs bytegleich sind
(`Get-FileHash models\g2-b67s1.spec.json, models\g2-b28s1.spec.json`).

## 8. Zugabweichung K8a (VOR der Arena, je Seed)

Vorstufe der eigenen Kennzahl (Nutzer 2026-12-07); der Wert wird vor dem Arena-Ergebnis festgehalten. CPU-Lauf,
nichts daneben:

```
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s1_leafeu.onnx --model-b models/alphazero_g2-b67s1_leafeu.onnx --spec models/g2-b28s1.spec.json --nebenlast "keine, zweite Maschine" --out evaluations/artifacts/value_move_divergence_t6_s1.json
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s2_leafeu.onnx --model-b models/alphazero_g2-b67s2_leafeu.onnx --spec models/g2-b28s2.spec.json --nebenlast "keine, zweite Maschine" --out evaluations/artifacts/value_move_divergence_t6_s2.json
```

n 500 Drafting-Stellungen (100 je Runde), Grundmenge Stellungen des Tessa-Val-Satzes, Einheit Anteil der Stellungen
mit verschiedenem gewaehltem Zug, @400. `--threads` (Default 6 Prozesse) darf an die Kernzahl angepasst werden; den
Wert im Bericht nennen. UNGEPRUEFT: ob das Werkzeug die Rundenbloecke von g2-b67 so laedt wie die Arena (HERLEITUNG:
ja, es waehlt den Zug ueber dieselbe Auswahl-Funktion). Bricht es ab, melden und mit Abschnitt 9 weitermachen.

## 9. Arena t6 (nur nach GLEICH in Abschnitt 6)

Je Seed nacheinander, im Terminal-Tab, ohne Pipe; nichts daneben. Kandidat ist Seite B (Margin B minus A):

```
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t6 -A g2-b28s1 -B g2-b67s1 -Seed 1
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t6 -A g2-b28s2 -B g2-b67s2 -Seed 2
```

Vorher jeweils mit `-DryRun`. Feste 200 Paare, @400, c_puct 1,5, Blockgroesse 5, native Inferenz, 14 Threads,
`sequential` (alles Vorgaben der Kette; NICHT aendern, sonst ist t6 nicht mit t1 bis t5 vergleichbar). Nach einem
Abbruch derselbe Befehl mit `-Resume` (bisher nur per Trockenlauf geprueft). Danach:

```
python -X utf8 tools/probes/towers_arena_block_summary.py t6 g2-b67
```

## 10. Bericht an die Hauptsitzung (ueber den Nutzer)

- Training: Exit-Code, je Seed und Epoche `value_val_brier` und `policy_val_loss`, gewaehlte Epoche `<E>` mit der
  Ausgabe aus Abschnitt 5, `laufzeit` plus GPU-Name.
- Gleichheitspruefung: GLEICH oder VERSCHIEDEN, mit Laufzeit je Partie.
- A1: Zeilen `fruehstopp_je_block` R1 bis R4, Paritaet bestanden ja/nein.
- K8a: Anteil A gegen B und Rauschboden je Runde, VOR dem Blick auf das Arena-Ergebnis notiert.
- Arena: Ausgabe von `towers_arena_block_summary.py` (gepoolte Margin, z, je Runde), Punkte je Seite, Laufzeit.
- Jede Laufzeit mit Lastlage (exklusiv oder was daneben lief). Alle Ergebnis-Dateien bleiben lokal liegen; die
  Hauptmaschine holt sie ueber die Freigabe dieser Maschine: `models/alphazero_g2-b65s*`, `models/alphazero_g2-b67s*`,
  `models/g2-b67s*.spec.json`, `models/manifest_train_g2-b65s*`, und unter `evaluations/artifacts/` alles mit
  `g2-b65`, `g2-b67`, `towers_a1_t6_`, `value_move_divergence_t6_`, `arena_load_bytecheck_second_machine`.
