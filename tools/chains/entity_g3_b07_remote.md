# Arbeitsanweisung: Plan-T-Zelle g3-b07 (beide Seeds) auf der zweiten Maschine

Vom Koordinator am 2026-12-12 geschrieben (Nutzer: *"bereite sie fuer die zweitmaschine vor. diese maschine hier geht
nach der g3 erzeugung in die pause"*). **Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist
`evaluations/PREREG_entity_g3_experiment_plan.md` (par.3 Zellentabelle, Phase 3); bei Widerspruch gilt die Prereg.
Laeuft NACH g3-b05 (`tools/chains/entity_g3_b05_remote.md`) und nutzt den Chip-Cache, den b05 drueben baut. Regeln
wie dort.

## 1. Worum es geht

g3-b07 = Fenster 26.000, **C an** (`margin_form_search_mu` 0,3), **D an** (Chip-Gedaechtnis, Eingang 920,
`MOSAIC_CHIP_MEMORY_FEATURES=1` aus dem Rezept), **E aus** (kein Weight Decay); Rezeptklasse `b07` in
`models/entity_g3_train.recipe.json`, Cache `data/.cache_g3_26k_chip1.h5` wie b05. Beide Seeds hier, nacheinander.

## 2. Vorbedingungen

1. g3-b05 ist mit beiden Seeds `fertig` (`logs/g3_plan_t_g3-b05s1.status`, `..._g3-b05s2.status`), und
   `data/.cache_g3_26k_chip1.h5` liegt (von b05s1 gebaut). Fehlt der Cache: anhalten, melden (nicht neu bauen
   lassen, ohne dass der Bericht von b05 da ist).
2. Git-Stand: der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer), Vorspulen wie bei b05.
3. Keine neuen Daten; nichts mit `g3-b07` unter `models/`; keine `MOSAIC_*`-Variablen in der Shell; keine andere Last.

## 3. Trockenlauf

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b07 -Seed 1 -NoMerge -DryRun
```

Erwartet: keine WARNUNG-Zeile, `Chip-Gedaechtnis True`, `Cache fehlt: False`, Paritaet mit
`--corpus-glob data/selfplay_g2-b90s1-dice-v2-r1_*.pkl`.

## 4. Lauf

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b07 -Seed 1 -NoMerge; if ($LASTEXITCODE -eq 0) { pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b07 -Seed 2 -NoMerge }
```

Beim Rumpf pruefen und melden:
- `Features pro Zug: 920`, Cache-Schluessel gleich dem von b05 (`... bestaetigt (2500 Dateien, 4815865 Zustaende)`).
- die Startzeile `g3 Faktor C: Form-Ziel aus der Suche, mu 0.3`; eine Zeile `g3 Faktor E` darf NICHT erscheinen.
- die Warnung zu `MOSAIC_VAL_POOL` ist erwartet.

## 5. Ruecktransport und Bericht

Wie b03 Abschnitt 5, mit `g3-b07` statt `g3-b03`. Die Hauptmaschine holt die Dateien selbst aus der Freigabe und
prueft sie per sha256. Bericht: Wanduhr je Schritt und je Seed, Cache-Schluessel, Endwerte der Epochen 1-4,
Paritaet bestanden ja/nein.
