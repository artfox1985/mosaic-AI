# Arbeitsanweisung: Plan-T-Zellen g3-b06 und g3-b08 (je beide Seeds) auf der zweiten Maschine

Vom Koordinator am 2026-12-13 geschrieben (Nutzer: *"Ja, schreiben"* auf den Vorschlag, die beiden 52k-Zellen mit
Chip-Gedaechtnis drueben zu trainieren). **Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist
`evaluations/PREREG_entity_g3_experiment_plan.md` (par.3 Zellentabelle, Phase 4); bei Widerspruch gilt die Prereg.
Bauform wie `tools/chains/entity_g3_b05_remote.md` (Cache drueben bauen) und `entity_g3_b07_remote.md` (zweite Zelle
auf demselben Cache); hier nur die Unterschiede.

Regeln wie dort: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben wird im lokalen Klon;
`player_profiles.json` nie anfassen; kein Commit. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit
Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden. Regel der Prereg: beide
Seeds einer Zelle auf DIESER Maschine.

## 1. Worum es geht

| Zelle | Fenster | C (`margin_form_search_mu`) | D (Chip, Eingang 920) | E (`weight_decay`) | Rezeptklasse |
|---|---|---|---|---|---|
| g3-b06 | 52.000 | aus | an | aus | `b06` |
| g3-b08 | 52.000 | 0,3 | an | 1e-4 (AdamW) | `b08` |

Beide nutzen `data/.cache_g3_52k_chip1.h5` (Rezept `models/entity_g3_train.recipe.json`). Dieser Cache existiert
noch nirgends; b06s1 baut ihn (Schritt 1 der Kette, also OHNE `-NoMerge`), b06s2, b08s1 und b08s2 finden ihn fertig
vor (`-NoMerge`). Die 2.500 Chip-Bloecke der 26k-Haelfte liegen drueben seit b05; gebaut werden nur die fehlenden
(HERLEITUNG aus der Bauform von `tools/build_cache_incremental.py`: Blocks je Datei, nicht gemessen fuer diesen Fall).

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer), Vorspulen per
   `git merge --ff-only <commit>` wie bei b05; vorher `git status --short` lesen und melden.
2. Kein Wheel-Bau (`engine/src` unveraendert).
3. **Dateien aus der Freigabe kopieren, Pruefsummen vergleichen:** `data/g3_b06_b08_remote_transfer.sha256`,
   1.402 Zeilen (sha256, Bytes, Pfad), zusammen 1.548.554.549 Byte: die zwei Listen
   `data/window_entity_g3_52k.txt` und `data/window_entity_g3_52k_train.txt` und die 1.400 Pkl-Dateien der
   52k-Liste, die drueben noch fehlen (am 2026-12-13 gegen die Freigabe der zweiten Maschine abgeglichen: 550
   `g2-b90s1-policy`, 350 `g2-b90s1-excursion`, 200 `g1-b58-g3-excursion`, 200 `g1-b58-g3-policy`, 100
   `g2-b90s1-dice-v2-r1`). Jede Abweichung: anhalten. Danach pruefen: alle 5.200 Eintraege aus
   `data/window_entity_g3_52k.txt` existieren unter `data/`. `data/window_entity_g3_val.txt` liegt seit b03 drueben.
4. Es liegt noch nichts mit `g3-b06` oder `g3-b08` unter `models/`, und `data/.cache_g3_52k_chip1.h5` liegt nicht.
5. Keine `MOSAIC_*`-Variablen in der Shell; keine andere GPU-Last. Der Blockbau in b06s1 ist CPU-Volllast; laeuft
   drueben gerade Plan S Seed 2 (`tools/chains/entity_g3_plan_s_remote.md`), wartet der Blockbau, bis Plan S fertig
   ist (zwei CPU-Messungen nie gegeneinander). Das Training selbst darf neben Plan S laufen (GPU plus EIN CPU-Lauf);
   dessen Laufzeiten gelten dann als GEBREMST und werden so gemeldet.
6. Plattenplatz: der gefuegte 26k-Cache mit Chip ist drueben gemessen (Groesse melden); der 52k-Cache wird rund
   doppelt so gross erwartet (HERLEITUNG). Freien Platz vorher melden.

## 3. Trockenlauf

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b06 -Seed 1 -DryRun
```

Erwartet: keine WARNUNG-Zeile, `Fenster 52k, Chip-Gedaechtnis True`, Cache `data/.cache_g3_52k_chip1.h5`,
`Cache fehlt: True`, Fuegen mit `MOSAIC_CHIP_MEMORY_FEATURES=1` und `--file-list data/window_entity_g3_52k_train.txt`,
Paritaet mit `--corpus-glob data/selfplay_g2-b90s1-dice-v2-r1_*.pkl`.

## 4. Lauf

Zelle b06 (Seed 1 baut den Cache):

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b06 -Seed 1; if ($LASTEXITCODE -eq 0) { pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b06 -Seed 2 -NoMerge }
```

Danach Zelle b08 (Cache fertig):

```
pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b08 -Seed 1 -NoMerge; if ($LASTEXITCODE -eq 0) { pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b08 -Seed 2 -NoMerge }
```

Beim Rumpf pruefen und melden:
- `Features pro Zug: 920` und `--cache-file: 'data/.cache_g3_52k_chip1.h5' -- Schluessel ... bestaetigt`. Die
  Zustandszahl der 52k-Liste ohne Chip ist auf der Hauptmaschine 9.820.780 (Manifeste g3-b02sN, `samples`); mit Chip
  wird dieselbe Zahl erwartet (die Chip-Spalten aendern die Zeilen nicht, HERLEITUNG). Schluessel und Zahl melden.
- b06: weder `g3 Faktor C` noch `g3 Faktor E` darf in der Startausgabe stehen.
- b08: `g3 Faktor C: Form-Ziel aus der Suche, mu 0.3` UND eine Zeile `g3 Faktor E` mit 1e-4.
- die Warnung zu `MOSAIC_VAL_POOL` ist erwartet.

## 5. Ruecktransport und Bericht

Wie b03 Abschnitt 5, mit `g3-b06` und `g3-b08` statt `g3-b03`. Die Hauptmaschine holt die Dateien selbst aus der
Freigabe und prueft sie per sha256. Den 52k-Chip-Cache NICHT in den Ruecktransport. Bericht: Wanduhr je Schritt und je
Seed (Cache-Bau getrennt), Cache-Schluessel, Endwerte der Epochen 1-4, Paritaet bestanden ja/nein, ob Plan S daneben
lief (dann GEBREMST).
