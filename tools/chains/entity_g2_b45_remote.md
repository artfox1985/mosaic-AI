# Arbeitsanweisung: g2-b45 auf der Urform (beide Seeds) auf der zweiten Maschine

Auftrag der Hauptsitzung vom 2026-12-08 (Nutzer: Pipeline der zweiten Maschine nach g2-b68 / t7 fuellen; g2-b45
"wieder auf die urform"). g2-b45 gibt dem Wert-Turm einen eigenen obersten Rumpfblock (Kopie des letzten
Entity-Blocks, lernt in Phase 2 mit), Basis und Policy-Turm bleiben eingefroren. Die Klasse ist der Bezug g2-b65
plus genau dieser eine Punkt: Wert-Fusion 512 warm, Lernrate 1,5e-05, `lr_t_max` 12. Registriert in
`evaluations/PREREG_entity_shared_base_towers.md` par.5c, "g2-b45 AUF DER URFORM". Umfang hier: Training beider
Seeds und Val-Auswertung. KEIN A1, KEINE Arena, kein Commit, kein Push.

Regeln wie in `tools/chains/entity_g2_b65_remote.md` (Kopf): die Freigabe der Hauptmaschine
(`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim Nutzer) wird NUR gelesen; gerechnet und geschrieben wird
ausschliesslich im lokalen Klon. Bricht ein Schritt ab: Meldung lesen, nicht improvisieren, melden.

## 1. Reihenfolge und Vorbedingungen

- Erst NACH der Linie g2-b68 / K8a / t7 (`tools/chains/entity_g2_b68_remote.md`); nichts daneben.
- Git-Stand der Hauptmaschine ueber das Netzwerk ziehen: gebraucht wird der Commit, der
  `models/entity_g2_b45.recipe.json` auf die Urform stellt (Klasse `phase2_b45` ohne `towers_value_width` und ohne
  `towers_value_init`, mit `lr` 1.5e-05). Pruefen:

  ```
  python -c "import json;print(json.load(open('models/entity_g2_b45.recipe.json',encoding='utf-8'))['classes']['phase2_b45'])"
  ```

  Steht dort noch `towers_value_width` 128 oder `towers_value_init` cold: NICHT starten, Stand ist zu alt.
- Das Wheel wird fuer diesen Auftrag nicht gebraucht und NICHT neu gebaut (Training und Val-Auswertung laufen in
  Python). Engine-Quellen nur ueber git, nie als Datei aus der Freigabe.
- GPU frei, keine andere Rechenlast.

## 2. Dateien

Alles liegt vom Lauf g2-b65 schon lokal: Basis `models/alphazero_g2-b35sN_p1_ep8.pth`, Bezug der Val-Auswertung
`models/alphazero_g2-b25sN_p_ep2.pth`, Trainingsfenster, Traeger-Maske, Trainings-Monolith, Tessa-Val-Satz samt
Val-Cache. Nichts Neues zu holen. Fehlt doch etwas, meldet die Kette `fehlt: <Pfad>`; dann aus der Freigabe holen
(gleicher relativer Pfad) und melden, was es war.

## 3. Training und Val-Auswertung

Im Terminal-Tab, ohne Pipe, ohne Umleitung. Erst der Trockenlauf:

```
& .\tools\chains\entity_g2_value_arms.ps1 -Arm b45 -Seeds 1,2 -DryRun
```

Er muss je Seed genau diesen Trainingsbefehl drucken:
`python -X utf8 -u train.py --recipe models/entity_g2_b45.recipe.json --class phase2_b45 --name g2-b45sN --seed N --load g2-b35sN_p1_ep8`.
Dann der Lauf:

```
& .\tools\chains\entity_g2_value_arms.ps1 -Arm b45 -Seeds 1,2
```

Pruefpunkte am Trainingslog von Seed 1, VOR dem Weiterlaufen lassen (UNGEPRUEFT auf der Hauptmaschine: ein echter
Start mit 512 warm plus Wert-Block ist dort nicht gelaufen):

- Zeile "Eigener oberster Rumpfblock fuer den Wert (g2-b45, par.5c)" erscheint.
- KEINE Zeile "Kaltstart des Wert-Turms"; die Wert-Fusion meldet Breite 512 und warmen Start wie bei g2-b65.
- `Namenspfad` des Trainings-Monolithen ist derselbe wie bei deinem g2-b65-Lauf. Will train.py neu mergen oder
  nennt es einen anderen Schluessel: abbrechen und melden.
- Lernrate 1,5e-05, Cosine-T_max 12, 8 Epochen.
- Manifest gegen das von g2-b65 halten: `cli_args` duerfen sich nur in `name` und im Wert-Block unterscheiden,
  `mosaic_env` gar nicht. Jede andere Abweichung: abbrechen und melden.

Nach einem Abbruch: denselben Arm mit `-Seeds` und `-Step` neu starten (Kettenkopf); ein Zwischenstand wird mit
`--resume` fortgesetzt.

## 4. Bericht an die Hauptsitzung

- Je Seed: beste Epoche nach zeilengewichtetem Brier R3 bis R5 und der Wert dort, daneben der Wert deines
  g2-b65sN am besten Stand (aus `evaluations/artifacts/towers_val_eval_g2-b65sN.json`); Brier je Runde.
- Laufzeit je Seed (aus dem Manifest), Nebenlast falls vorhanden.
- Die Pruefpunkte aus Abschnitt 3 mit ja / nein.
- Ergebnis-Dateien bleiben lokal liegen; geholt werden `models/alphazero_g2-b45s*`,
  `models/manifest_train_g2-b45s*` und `evaluations/artifacts/towers_val_eval_g2-b45s*.json`.

## 5. Was danach kommt (PLAN, nicht Teil dieses Auftrags)

A1 und eine Arena gegen g2-b28sN brauchen die native Inferenz des Wert-Blocks; sie ist auf der Hauptmaschine im
Bau. Dafuer kommt eine eigene Anweisung mit neuem Engine-Commit, Wheel-Neubau, Gleichheitspruefung und eigener
Kennung. Bis dahin die g2-b45-Staende nicht exportieren und nicht spielen lassen.
