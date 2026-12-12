# Arbeitsanweisung: Plan-T-Zelle g3-b05 (beide Seeds) auf der zweiten Maschine

Vom Koordinator am 2026-12-12 geschrieben (Nutzer: *"ja ist gut, cache kann auch die zweitmaschine machen"*).
**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist
`evaluations/PREREG_entity_g3_experiment_plan.md` (par.3 Zellentabelle, par.8, Phase 3); bei Widerspruch gilt die
Prereg. Bauform wie `tools/chains/entity_g3_b03_remote.md` (dort abgeschlossen 2026-12-12); hier nur die Unterschiede
und was neu dazukommt.

Regeln wie dort: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben wird im lokalen Klon;
`player_profiles.json` nie anfassen; kein Commit. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit
Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

g3-b05 = Fenster 26.000, Faktor C aus, **D an** (Chip-Gedaechtnis, Eingang 920, Rezept-Umgebung
`MOSAIC_CHIP_MEMORY_FEATURES=1`), E an (`weight_decay` 1e-4, AdamW); Rezeptklasse `b05` in
`models/entity_g3_train.recipe.json`. Beide Seeds HIER, nacheinander. **Neu gegenueber b03:** der Cache
`data/.cache_g3_26k_chip1.h5` existiert noch nirgends. Die Kette baut ihn drueben selbst (Schritt 1 von
`tools/chains/entity_g3_plan_t.ps1`): fehlende Datei-Bloecke aus den Pkl-Dateien der Trainingsliste bauen, dann
zusammenfuegen. Deshalb diesmal OHNE `-NoMerge`.

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer). Vorspulen per
   `git merge --ff-only <commit>` aus der Freigabe der Hauptmaschine; vorher `git status --short` lesen und
   **die Liste mit dem Bericht melden**: die Manifeste von b03 tragen `git_dirty: true` auf `f01a52a5`, welche Dateien
   drueben lokal abweichen, ist hier nicht bekannt. Bricht das Vorspulen ab: nichts zuruecksetzen, nichts stashen,
   anhalten, melden.
2. Kein Wheel-Bau (wie b03: `engine/src` unveraendert).
3. **Daten:** keine neuen Dateien. Alle 2.600 Eintraege aus `data/window_entity_g3_26k.txt` liegen seit b03 drueben;
   pruefen, dass sie noch vollstaendig sind. Der Paritaets-Korpus fuer Chip-Netze ist
   `data/selfplay_g2-b90s1-dice-v2-r1_*.pkl` (die Kette setzt `--corpus-glob` selbst, weil der Vorgabe-Korpus keine
   `hidden_bonus_chip_kinds` traegt); die 100 Dateien der ersten Haelfte liegen drueben seit b03.
4. Es darf noch nichts mit `g3-b05` unter `models/` liegen und `data/.cache_g3_26k_chip1.h5` darf noch nicht liegen.
5. Keine `MOSAIC_*`-Variablen in der Shell; keine andere GPU- oder CPU-Last (der Blockbau ist Volllast).
6. Plattenplatz: der gefuegte Cache ohne Chip ist 864 MB gross; der mit Chip und die 2.500 Bloecke darunter werden
   aehnlich gross erwartet (HERLEITUNG, nicht gemessen). Freien Platz vorher melden.

## 3. Trockenlauf

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b05 -Seed 1 -DryRun
```

Erwartet: keine WARNUNG-Zeile, `Chip-Gedaechtnis True`, Cache `data/.cache_g3_26k_chip1.h5`, `Cache fehlt: True`,
die Umgebung des Fuegens mit `MOSAIC_CHIP_MEMORY_FEATURES=1`, die Paritaet mit
`--corpus-glob data/selfplay_g2-b90s1-dice-v2-r1_*.pkl`.

## 4. Lauf

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b05 -Seed 1; if ($LASTEXITCODE -eq 0) { pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b05 -Seed 2 }
```

Seed 1 baut den Cache (Schritt `cache` in `logs/g3_plan_t_g3-b05s1.status`, Fortschritt im Terminal), Seed 2 findet
ihn fertig vor. Das Fuegen nutzt 4 Worker (fest in der Kette).

Beim Rumpf pruefen und melden:
- `Features pro Zug: 920` (nicht 890) und `--cache-file: 'data/.cache_g3_26k_chip1.h5' -- Schluessel ... bestaetigt
  (2500 Dateien, 4815865 Zustaende)`. Den Schluessel melden; die Hauptmaschine kennt ihn noch nicht. Andere
  Zeilenzahl als 4.815.865: anhalten, melden.
- die Startzeile `g3 Faktor E: AdamW, Weight Decay 0.0001`; eine Zeile `g3 Faktor C` darf diesmal NICHT erscheinen.
- die Warnung zu `MOSAIC_VAL_POOL` ist erwartet (wie bei b03).

## 5. Ruecktransport und Bericht

Wie b03 Abschnitt 5, mit `g3-b05` statt `g3-b03`; dazu das Artefakt `evaluations/artifacts/cache_build_incremental.json`
des Fuegens (Laufzeit, Blockzahl). Den Cache selbst nicht zuruecklegen, die Hauptmaschine holt ihn bei Bedarf. Die
Hauptmaschine holt die Dateien selbst aus der Freigabe (Nutzer 2026-12-12) und prueft sie per sha256 gegen das Original.

Bericht: `git status --short` vom Vorspulen, Wanduhr je Schritt und je Seed (Cache-Bau gesondert), Cache-Schluessel,
Endwerte der Epochen 1-4, Paritaet bestanden ja/nein.
