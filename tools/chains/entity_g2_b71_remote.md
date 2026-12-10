# Arbeitsanweisung: A1 als g2-b71 (beide Seeds), K8a und Arena t8 auf der zweiten Maschine

**ZURUECKGEZOGEN am 2026-12-08 (Nutzer: alle Tuerme-Aeste zurueckgestellt,
`evaluations/PREREG_entity_shared_base_towers.md` par.13). NICHT ausfuehren.** Der Text bleibt als Vorlage fuer eine
spaetere Wiederaufnahme stehen.

Auftrag der Hauptsitzung vom 2026-12-08 (Nutzer: *"schau sie dir an und schreib dann die anweisung fuer a1 und
arena"*). g2-b45 (Urform mit eigenem Wert-Rumpfblock, Basis eingefroren) ist von dir trainiert und berichtet
(`tools/chains/entity_g2_b45_report.md`). Jetzt wird daraus per A1 g2-b71sN; danach K8a und die Arena t8 gegen
g2-b28sN. Registriert in `evaluations/PREREG_entity_shared_base_towers.md` par.5c, "g2-b45 NACH A1: g2-b71 / t8".
Kein Training ausser A1, kein Commit, kein Push.

Regeln wie in `tools/chains/entity_g2_b65_remote.md` (Kopf): die Freigabe der Hauptmaschine
(`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim Nutzer) wird NUR gelesen; gerechnet und geschrieben wird
ausschliesslich im lokalen Klon. Bricht ein Schritt ab: Meldung lesen, nicht improvisieren, melden.

## 1. Vorbedingungen: neuer Engine-Stand, neues Wheel

- Git-Stand der Hauptmaschine ueber das Netzwerk ziehen. Gebraucht wird der Commit `f93cfbe4` (native Inferenz des
  Wert-Blocks, `engine/src/entity_infer.rs`) oder ein spaeterer. Pruefen:

  ```
  git log -1 --format=%h -- engine/src
  ```

  Zeigt das noch `b7189a85`: NICHT weitermachen, Stand ist zu alt. Engine-Quellen nur ueber git, nie als Datei aus
  der Freigabe.
- Wheel neu bauen und installieren (aus `engine/`, ohne Pipe, nichts daneben):

  ```
  python -m maturin build --release
  python -m pip install --force-reinstall --no-deps <die eben erzeugte Datei unter target/wheels>
  ```

- **Gleichheitspruefung der Arena wiederholen** (Pflicht nach jedem Wheel-Neubau): Befehl aus
  `tools/chains/entity_g2_b65_remote.md` Abschnitt 6, nur mit neuem Ausgabenamen
  `--out evaluations/artifacts/arena_load_bytecheck_second_machine_f93cfbe4.json`. Das alte Artefakt nicht
  ueberschreiben. GLEICH: weiter. VERSCHIEDEN: keine Arena, erste abweichende Stelle melden; A1 und K8a duerfen
  trotzdem laufen.
- Keine andere Rechenlast waehrend A1, K8a und Arena. Die Zusatzlaeufe (`g2-b45e1sN`, `g2-b45lr5sN`) sind nicht
  Teil dieses Auftrags und gehen in keine Arena.

## 2. Gewaehlte Staende (aus deinem Bericht, Abschnitt 1)

Regel wie bei g2-b67 / g2-b68: je Seed die Epoche mit dem kleinsten zeilengewichteten Brier R3 bis R5 (n 178.308
Val-Zeilen, Tessa-Val-Satz).

| Seed | Quelle | Brier R3 bis R5 | Bezug g2-b65sN |
| --- | --- | --- | --- |
| 1 | `g2-b45s1_ep2` | 0,16605 (Epoche 1: 0,16606) | 0,16479 |
| 2 | `g2-b45s2_ep1` | 0,16555 | 0,16530 |

Standwahl und Werte von g2-b45 sind auf der Hauptmaschine an den geholten Artefakten nachgelesen (2026-12-08).
Vor dem Start trotzdem an `evaluations/artifacts/towers_val_eval_g2-b45s{1,2}.json` nachlesen, dass diese zwei Epochen das
Minimum tragen. Weicht es ab: nicht starten, melden.

## 3. Dateien

Alles liegt lokal: die zwei Quellen, ihre Trainings-Manifeste `models/manifest_train_g2-b45sN_<Datum>_<Zeit>.json`
(die A1-Kette verlangt sie), Trainingsliste, Val-Satz, Val-Cache von A1, g2-b28-Modelle und Specs. Meldet die Kette
`fehlt: <Pfad>`: aus der Freigabe holen (gleicher relativer Pfad) und melden, was es war.

## 4. A1: aus g2-b45sN wird g2-b71sN

Je Seed, nacheinander, im Terminal-Tab, ohne Pipe. `-BlockLr 0.00005` ist Pflicht (sonst erben die Bloecke die
1,5e-05 des Rezepts):

```
& .\tools\chains\entity_g2_towers_a1.ps1 -Source g2-b45s1_ep2 -Version g2-b71s1 -Recipe models/entity_g2_b45.recipe.json -RecipeClass phase2_b45 -Seed 1 -BlockLr 0.00005
& .\tools\chains\entity_g2_towers_a1.ps1 -Source g2-b45s2_ep1 -Version g2-b71s2 -Recipe models/entity_g2_b45.recipe.json -RecipeClass phase2_b45 -Seed 2 -BlockLr 0.00005
```

Vorher jeweils mit `-DryRun`. Pruefpunkte, Seed 1 VOR Seed 2:

- **UNGEPRUEFT:** A1 auf einem Stand mit Wert-Block ist noch nie gelaufen. Erwartet: das Werkzeug baut das Netz aus
  Rezept und Manifest mit dem Block und friert ihn mit dem Rumpf ein. Bricht es beim Laden ab (fehlende oder
  ueberzaehlige Schluessel `value_conv_block.*` / `value_conv_norm.*`): nicht reparieren, melden.
- Der Export der Kette meldet `metadata_props mosaic.value_block=1 geschrieben (g2-b45)`.
- Die Paritaet der Kette meldet `Wert-Block (g2-b45): True, nativ erkannt: True`, in der Zeile "nativer Pfad aktiv"
  steht `wert_block=ffn96` und `rundenbloecke=true`, am Ende `Paritaet BESTANDEN`. Fehlt eines davon: keine K8a,
  keine Arena, melden. (Auf der Hauptmaschine geprueft am 2026-12-08: Export und Paritaet eines g2-b45-Standes OHNE
  A1 bestehen, groesste Abweichung nativ gegen torch 5,7e-05 in den Policy-Logits, n = 120 Zustaende.)
- Danach pruefen, dass `models/g2-b71sN.spec.json` bytegleich zu `models/g2-b28sN.spec.json` ist (`Get-FileHash`).

## 5. Zugabweichung K8a (VOR der Arena, je Seed)

```
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s1_leafeu.onnx --model-b models/alphazero_g2-b71s1_leafeu.onnx --spec models/g2-b28s1.spec.json --nebenlast "keine, zweite Maschine" --out evaluations/artifacts/value_move_divergence_t8_s1.json
python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g2-b28s2_leafeu.onnx --model-b models/alphazero_g2-b71s2_leafeu.onnx --spec models/g2-b28s2.spec.json --nebenlast "keine, zweite Maschine" --out evaluations/artifacts/value_move_divergence_t8_s2.json
```

Gleiche Thread-Zahl wie bei t6 und t7 (14). Den Wert VOR dem Blick auf das Arena-Ergebnis notieren.

## 6. Arena t8

Nur nach GLEICH aus Abschnitt 1. Je Seed nacheinander, im Terminal-Tab, ohne Pipe; nichts daneben. Kandidat ist
Seite B (Margin B minus A):

```
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t8 -A g2-b28s1 -B g2-b71s1 -Seed 1
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t8 -A g2-b28s2 -B g2-b71s2 -Seed 2
```

Vorher jeweils mit `-DryRun`. Vorgaben der Kette NICHT aendern (200 Paare, @400, Blockgroesse 5, nativ,
14 Threads, `sequential`). Danach:

```
python -X utf8 tools/probes/towers_arena_block_summary.py t8 g2-b71
```

## 7. Bericht an die Hauptsitzung

- Wheel: Engine-Commit, Gleichheitspruefung GLEICH oder VERSCHIEDEN mit Laufzeit je Partie.
- A1: Zeilen `fruehstopp_je_block` R1 bis R4, die Pruefpunkte aus Abschnitt 4 mit ja / nein, Laufzeit.
- K8a: Anteil A gegen B und A gegen A je Runde und gesamt, Laufzeit, Thread-Zahl.
- Arena: Ausgabe von `towers_arena_block_summary.py` (gepoolte Margin, z, je Runde), Punkte je Seite, Laufzeit.
- Ergebnis-Dateien bleiben lokal liegen; geholt werden `models/alphazero_g2-b71s*`, `models/g2-b71s*.spec.json` und
  unter `evaluations/artifacts/` alles mit `g2-b71`, `towers_a1_t8_`, `value_move_divergence_t8_`,
  `arena_load_bytecheck_second_machine_f93cfbe4`.
