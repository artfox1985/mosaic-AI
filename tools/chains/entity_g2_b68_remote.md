# Arbeitsanweisung: A1 als g2-b68 (beide Seeds), K8a und Arena t7 auf der zweiten Maschine

Auftrag der Hauptsitzung vom 2026-12-07 (Nutzer: wieder eine Arbeitsanweisung fuer die zweite Maschine). Die Linie
g2-b65 / g2-b67 / t6 ist von dir geliefert und ausgewertet (g2-b67 verliert gegen g2-b28, gepoolt -1,52 Punkte
Margin, z -2,44). Jetzt folgt die zweite registrierte Linie: g2-b44 (Urform, Basis offen, 1,5e-05) ist auf der
Hauptmaschine trainiert; du machst daraus per A1 g2-b68sN, misst K8a und spielst die Arena t7 gegen g2-b28sN.
Registriert in `evaluations/PREREG_entity_shared_base_towers.md` par.10 "URFORM-STAENDE NACH A1". Kein Training,
kein Commit, kein Push.

Regeln wie in `tools/chains/entity_g2_b65_remote.md` (Kopf): die Freigabe der Hauptmaschine
(`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim Nutzer) wird NUR gelesen; gerechnet und geschrieben wird
ausschliesslich im lokalen Klon. Bricht ein Schritt ab: Meldung lesen, nicht improvisieren, melden.

## 1. Vorbedingungen

- Git-Stand und Wheel UNVERAENDERT gegenueber dem Lauf von t6 (Commit `7f0497bc`, Wheel auf Engine-Commit
  `b7189a85`). Die Gleichheitspruefung der Arena (GLEICH, `arena_load_bytecheck_second_machine.json`) gilt nur fuer
  dieses Wheel. Ist seither das Wheel neu gebaut oder ein Engine-Commit gezogen worden: Gleichheitspruefung aus
  Abschnitt 6 der alten Anweisung wiederholen, bei VERSCHIEDEN keine Arena.
- Keine andere Rechenlast waehrend A1, K8a und Arena.

## 2. Gewaehlte Stufe und Staende (auf der Hauptmaschine abgelesen)

Regel par.10: je Seed die Epoche mit dem kleinsten zeilengewichteten Brier R3 bis R5 (n 178.308 Val-Zeilen,
Tessa-Val-Satz); die Stufe mit dem kleineren Mittel beider Seeds geht in die Arena.

| Stufe | Seed 1 | Seed 2 | Mittel |
| --- | --- | --- | --- |
| g2-b44a | Epoche 2: 0,16327 | Epoche 1: 0,16379 | 0,16353 |
| g2-b44b | Epoche 2: 0,16448 | Epoche 2: 0,16491 | 0,16470 |

Abstand 0,00117, also ueber der Schwelle 0,001: **Stufe a**. Quellen: `g2-b44as1_ep2` und `g2-b44as2_ep1`.

## 3. Dateien holen (aus der Freigabe in den lokalen Klon, gleiche relative Pfade)

| Datei | Groesse (Hauptmaschine) | Zweck |
| --- | --- | --- |
| `models/alphazero_g2-b44as1_ep2.pth` | 15,0 MB | A1-Quelle Seed 1 |
| `models/alphazero_g2-b44as2_ep1.pth` | 15,0 MB | A1-Quelle Seed 2 |
| `models/manifest_train_g2-b44as1_20261207_165121.json` | klein | Trainings-Manifest der Quelle (die A1-Kette verlangt es) |
| `models/manifest_train_g2-b44as2_20261207_181100.json` | klein | dasselbe fuer Seed 2 |
| `evaluations/artifacts/towers_val_eval_g2-b44as1.json`, `..._g2-b44as2.json` | klein | Beleg der Standwahl |

Alles andere (Trainingsliste, Val-Satz, Val-Cache von A1, g2-b28-Modelle, Specs, Paritaetsbelege) liegt vom Lauf
g2-b67 / t6 schon lokal. `models/entity_g2_b44.recipe.json` kommt aus git (Commit `7f0497bc`).

**Zeilenenden des Rezepts (geprueft 2026-12-07):** `models/entity_g2_b44.recipe.json` ist auf beiden Maschinen
bis auf die Zeilenenden gleich, der SHA256 also verschieden; das Manifest der Quelle traegt den SHA256 der
Hauptmaschine. Das stoert A1 nicht: die Kette vergleicht nur Pfad, Klasse und Seed des Manifests
(`tools/chains/entity_g2_towers_a1.ps1` Zeilen 74-79), `tools/probes/round_block_probe.py` vergleicht Rezeptwerte
und Rezept-Umgebung (`recipe_settings`, Zeilen 605-643) und enthaelt keinen Hash-Vergleich. Bricht A1 trotzdem mit
"Rezept und Trainings-Manifest des Checkpoints weichen ab" ab: NICHT am Manifest oder Rezept drehen, melden.
`mosaic_env`, `python_constants`, `corpus_composition` und `engine_config` der beiden g2-b44a-Manifeste sind gleich
denen deines g2-b65-Laufs; Trainings-Monolith und Val-Cache von A1 sind also dieselben wie bei g2-b67.

## 4. A1: aus g2-b44asN wird g2-b68sN

Je Seed, nacheinander, im Terminal-Tab, ohne Pipe. `-BlockLr 0.00005` ist Pflicht:

```
& .\tools\chains\entity_g2_towers_a1.ps1 -Source g2-b44as1_ep2 -Version g2-b68s1 -Recipe models/entity_g2_b44.recipe.json -RecipeClass phase2_b44a -Seed 1 -BlockLr 0.00005
& .\tools\chains\entity_g2_towers_a1.ps1 -Source g2-b44as2_ep1 -Version g2-b68s2 -Recipe models/entity_g2_b44.recipe.json -RecipeClass phase2_b44a -Seed 2 -BlockLr 0.00005
```

Vorher jeweils mit `-DryRun`. UNGEPRUEFT: A1 auf einem Stand mit OFFENER Basis (der Rumpf weicht vom
Phase-1-Stand ab; A1 friert ihn ein). Das Tor ist die Paritaetspruefung der Kette: besteht sie nicht, keine
Arena, melden. Danach pruefen, dass `models/g2-b68sN.spec.json` bytegleich zu `models/g2-b28sN.spec.json` ist
(`Get-FileHash`).

## 5. Zugabweichung K8a (VOR der Arena, je Seed)

```
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s1_leafeu.onnx --model-b models/alphazero_g2-b68s1_leafeu.onnx --spec models/g2-b28s1.spec.json --nebenlast "keine, zweite Maschine" --out evaluations/artifacts/value_move_divergence_t7_s1.json
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s2_leafeu.onnx --model-b models/alphazero_g2-b68s2_leafeu.onnx --spec models/g2-b28s2.spec.json --nebenlast "keine, zweite Maschine" --out evaluations/artifacts/value_move_divergence_t7_s2.json
```

Gleiche Thread-Zahl wie bei t6 (14), damit die Laeufe vergleichbar bleiben. Den Wert VOR dem Blick auf das
Arena-Ergebnis notieren.

## 6. Arena t7

Je Seed nacheinander, im Terminal-Tab, ohne Pipe; nichts daneben. Kandidat ist Seite B (Margin B minus A):

```
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t7 -A g2-b28s1 -B g2-b68s1 -Seed 1
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t7 -A g2-b28s2 -B g2-b68s2 -Seed 2
```

Vorher jeweils mit `-DryRun`. Vorgaben der Kette NICHT aendern (200 Paare, @400, Blockgroesse 5, nativ,
14 Threads, `sequential`). Danach:

```
python -X utf8 tools/probes/towers_arena_block_summary.py t7 g2-b68
```

## 7. Bericht an die Hauptsitzung

- A1: Zeilen `fruehstopp_je_block` R1 bis R4, Paritaet bestanden ja/nein, Laufzeit.
- K8a: Anteil A gegen B und A gegen A je Runde und gesamt, Laufzeit, Thread-Zahl.
- Arena: Ausgabe von `towers_arena_block_summary.py` (gepoolte Margin, z, je Runde), Punkte je Seite, Laufzeit.
- Zwei offene Punkte vom letzten Lauf bitte mit klaeren: warum das K8a-Artefakt `gebremst` true traegt, obwohl
  die Nebenlast "keine" war, und warum `sources.json` von g2-b67 "native Inferenz nicht anwendbar" sagt, waehrend
  Paritaet und Arena nativ liefen.
- Ergebnis-Dateien bleiben lokal liegen; geholt werden `models/alphazero_g2-b68s*`, `models/g2-b68s*.spec.json` und
  unter `evaluations/artifacts/` alles mit `g2-b68`, `towers_a1_t7_`, `value_move_divergence_t7_`.
