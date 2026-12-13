# Arbeitsanweisung: g3-b09 (parametrischer Wert-Hauptkopf, beide Seeds) auf der zweiten Maschine

Vom Koordinator am 2026-12-13 geschrieben. **Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist
`evaluations/PREREG_entity_g3_window.md` par.15 (Ast par.15, Entscheide par.15.5, Maschine E8: beide Seeds hier); bei
Widerspruch gilt die Prereg. Bauform wie `tools/chains/entity_g3_b06_b08_remote.md`; hier nur die Unterschiede.

Regeln wie dort: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben wird im lokalen Klon;
`player_profiles.json` nie anfassen; kein Commit. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit
Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

g3-b09 = g3-b01 (Fenster 26.000, kein Chip, kein Form-Ziel, kein Weight Decay), aber der Wert-HAUPTkopf ist
parametrisch (`value_head_param: logistic`, kalt), alles andere warm aus `g2-b87sN`. Zusaetzlich Zwischenstaende je
Viertel-Epoche (`epoch_snapshots 0.25,0.5,0.75`). Rezeptklasse `b09` in `models/entity_g3_train.recipe.json`, Cache
`data/.cache_g3_26k_chip0.h5` (liegt drueben seit g3-b03). Rundenbloecke (A1, Stufe 1/2), Export und Paritaet laufen
in der Kette wie bei b01.

Stufe 2 der Lernraten-Regel (g3-b10 ab dem Brier-besten Viertel-Stand) ist NICHT Teil dieses Auftrags; ob sie
laeuft, entscheidet die Auswertung auf der Hauptmaschine (par.15.3).

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer), Vorspulen per
   `git merge --ff-only <commit>`; vorher `git status --short` lesen und melden.
2. **Wheel:** kein Neubau noetig (`engine/src` seit dem letzten Stand drueben fuer diesen Lauf unveraendert; der
   parametrische Kopf wird nativ ueber die ONNX-Metadaten erkannt). Falls `git diff --stat <alt>..<neu> -- engine/src`
   etwas zeigt: anhalten und melden.
3. Vorhanden sein muessen: `models/alphazero_g2-b87s1.pth`, `models/alphazero_g2-b87s2.pth`,
   `data/.cache_g3_26k_chip0.h5`, `data/window_entity_g3_26k.txt`, `data/window_entity_g3_val.txt`. Fehlt etwas:
   melden, nicht selbst holen.
4. Es liegt noch nichts mit `g3-b09` unter `models/`.
5. Keine `MOSAIC_*`-Variablen in der Shell; keine andere GPU-Last. Ein CPU-Lauf daneben ist erlaubt; dann gelten die
   Laufzeiten als GEBREMST und werden so gemeldet.

## 3. Trockenlauf

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b09 -Seed 1 -DryRun
```

Erwartet: keine WARNUNG-Zeile, Klasse `b09`, Cache `data/.cache_g3_26k_chip0.h5`, `--load g2-b87s1`, Name
`g3-b09s1_p`, danach A1, Stufe 1, Stufe 2, Export `--margin-leaf-mode eu`, Paritaet, Spec-Kopie.

## 4. Lauf

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b09 -Seed 1 -NoMerge; if ($LASTEXITCODE -eq 0) { pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b09 -Seed 2 -NoMerge }
```

Beim Rumpf pruefen und melden:
- eine Startzeile zum parametrischen Kopf (`value_head_param logistic`); beim Warmstart neu nur `value_head.2.*` und
  `value_head.3.*` (plus ggf. der Marker `input_rescale_v1_marker`);
- `Features pro Zug: 888` (kein Chip) und der bestaetigte Cache-Schluessel;
- je Epoche drei Zwischenstaende `..._e<N>p25/p50/p75` zusaetzlich zu den Epochenstaenden;
- weder `g3 Faktor C` noch `g3 Faktor E` in der Startausgabe.
Bei der Paritaet: das Log meldet `kopf=logistic`.

## 5. Ruecktransport und Bericht

Wie b06/b08 Abschnitt 5, mit `g3-b09` statt `g3-b06`/`g3-b08`, und ZUSAETZLICH alle Viertel-Zwischenstaende
(`models/alphazero_g3-b09sN_p_e*p*.pth`), weil die Auswertung par.15.3 sie braucht. Den Cache NICHT in den
Ruecktransport. Bericht: Wanduhr je Schritt und je Seed, Endwerte der Epochen 1-4, Paritaet bestanden ja/nein, ob
daneben ein CPU-Lauf lief (dann GEBREMST).
