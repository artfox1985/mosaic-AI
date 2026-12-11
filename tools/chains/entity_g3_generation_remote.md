# Arbeitsanweisung: Erzeugung g3 auf der zweiten Maschine

Vom Koordinator am 2026-12-11 geschrieben (Nutzer: *"du kannst auch bereits beginnen den arbeitsauftrag fuer die
zweitmaschine zu schreiben"*). **Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist `evaluations/PREREG_entity_g3_window.md` par.13 (Fenster) und par.13.4 (Vorbedingungen); bei
Widerspruch gilt die Prereg.

Regeln wie in den frueheren Anweisungen: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit; waehrend der Erzeugung keine andere Last.
Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung:
anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Das g3-Fenster besteht aus 52.000 Partien mit voller Suche und Policy-Ziel (par.13.2, Aufteilung vom 2026-12-10):
g2-b87 40.000 (s1 / s2 je zur Haelfte; Wuerfel 4.000, normal 8.000, Ausflug 14.000, Weg C 14.000), g1-b58 8.000,
Tessa 4.000. Erzeuger sind `g2-b87s1` und `g2-b87s2`, jeder mit eigener Stauchung (Specs `models/g2-b90s1.spec.json`
/ `models/g2-b90s2.spec.json`).

- **Anteil dieser Maschine (Nutzer 2026-12-11: *"ja plan mal die haelfte"*): die Haelfte von `g2-b87s2`, 20.000
  Partien**, Klassen `s2-policy` 11.000, `s2-dice` 2.000, `s2-excursion` 7.000 aus `models/entity_g3_generation.recipe.json`.
  Die Hauptmaschine erzeugt `g2-b87s1`, g1-b58 und Tessa.
- **Kosten:** auf der Hauptmaschine 3,13 s je Partie (Erzeugungsform, Einpass, 100 Partien, 10 Threads, gemessen
  2026-12-11 nach einem Neustart; die frueheren 5,95 s waren gebremst). 20.000 Partien rund 17 Stunden dort
  (HERLEITUNG); auf dieser Maschine haengt es an deren Kernen, gemessen wird im Probe-Chunk von Abschnitt 3.

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der `models/entity_g3_generation.recipe.json` und diese Anweisung enthaelt (Hash
   nennt der Nutzer beim Uebergeben; er schliesst den Merge `e1008d37`, `NUM_ACTIONS` 451, ein). Vorspulen nur gezielt per
   `git merge --ff-only <commit>` aus der Freigabe der Hauptmaschine; vorher `git status --short` lesen. Bricht das
   Vorspulen an lokal geaenderten oder ungetrackten Dateien ab: nichts zuruecksetzen, nichts stashen, anhalten,
   melden (die Liste der lokalen Aenderungen drueben ist hier nicht bekannt).
2. **Wheel: drueben SELBST BAUEN (Nutzer 2026-12-11: *"selber bauen"*).** Das Wheel drueben (Stand laut letzter
   Meldung `f93cfbe4`) traegt weder `NUM_ACTIONS` 451 noch die Record-Felder `deviation`, `excursion_branch`,
   `excursion_branch_site`, `game_seed`, `search_seed` (`PREREG_entity_g3_window.md` par.13.1, Pflicht-Felder).
   Nach dem Vorspulen aus `engine/` bauen (`python -m maturin build --release`, Wheel installieren, ohne Pipe),
   danach Anker-Invarianz drueben (`/mosaic-anchor-invariance`, Drift-Pruefung gegen `hv4_anchor`). ROT: anhalten,
   melden. Gleichheit mit der Hauptmaschine pruefen Abschnitt 3 (Reproduktion), nicht die Wheel-Pruefsumme.
3. **Dateien aus der Freigabe nach `models/` bzw. `data/probe_g3_ref/` kopieren (nicht im Repo), Pruefsumme
   vergleichen** (`Get-FileHash -Algorithm SHA256`); weicht eine ab: anhalten, melden.
   - `models/alphazero_g2-b87s2_moments_leafeu.onnx`, 9.721.806 Byte, sha256
     `2f38403873a178b8921495da89114f8c75750bf2edd45e6ff5bf72d61814325f`
   - `models/g2-b90s2.spec.json` liegt im Repo; sha256 zur Kontrolle
     `b8ef314b969cef69d635fa9fe977b8ea2c5d6616fa9f3b2b8c5a289a6c41dfa0`
   - Referenzdateien der drei Klassen (je 10 Partien, Basis-Seed der Klasse, chunk 10), Liste mit Pruefsummen in
     Abschnitt 3.
4. Es darf noch nichts mit den Praefixen `selfplay_g2-b90s2-` oder `selfplay_g3ref-` unter `data/` liegen.
   Liegt etwas: nicht ueberschreiben, melden.
5. In der Shell duerfen keine `MOSAIC_*`-Variablen gesetzt sein (`Get-ChildItem Env:MOSAIC_*`); die Umgebung kommt
   aus dem Rezept.
6. Eigene Inferenz: beim Start muss `[entity_infer] nativer Pfad aktiv` erscheinen; fehlt die Zeile, melden, bevor
   die Erzeugung startet.

## 3. Reproduktions- und Feldpruefung VOR der Erzeugung

Wie `docs/tessa_remote_generation.md` Abschnitt 2.2: ein Probe-Chunk mit denselben Seeds wie die Referenz der
Hauptmaschine, dann `tools/probes/generator_repro_probe.py` gegen die Referenzdatei. GRUEN = identisch (ausgenommen
`game_id`, `state.log`, `state.dome_pool_view`). Zusaetzlich am Probe-Chunk ZAEHLEN, dass jedes Pflicht-Feld aus
par.13.1 in jedem Record steht, und die Sekunden je Partie aus dem Manifest ablesen. Befehle je Klasse
`<k>` in `s2-policy`, `s2-dice`, `s2-excursion`:

```
python -X utf8 -u self_play.py --recipe models/entity_g3_generation.recipe.json --class <k> --games 10 --chunk 10 --version g3ref-<k>
python -X utf8 -u tools/probes/generator_repro_probe.py --referenz data/probe_g3_ref/<Referenzdatei> --neu data/<neue Datei g10> --out evaluations/artifacts/g3_remote_repro_<k>.json
```

Referenzdateien (aus der Freigabe nach `data/probe_g3_ref/`; bei s2-excursion zwei Dateien, g10 und g20, beide vergleichen):

   - `selfplay_g3ref-s2-dice_20261211_1550_g10.pkl`, 1186510 Byte, sha256 `caaf302f41128bb9a6ad04591a560dd75be4054b644dd146d08cca6c2c457f5f`
   - `selfplay_g3ref-s2-excursion_20261211_1551_g10.pkl`, 961748 Byte, sha256 `340e3e190c69ce3412b28f062c959df2b618d7fa100809933ab83267acf1e49d`
   - `selfplay_g3ref-s2-excursion_20261211_1551_g20.pkl`, 956199 Byte, sha256 `64e4a365b5831cb80563a86b500d14e00951d24620943d3b39a1c29d179ac841`
   - `selfplay_g3ref-s2-policy_20261211_1550_g10.pkl`, 1175934 Byte, sha256 `392952846816f48043f5cd71c7ef4b3f685fd185109e00e6c9f4471e3ec181a9`

## 4. Erzeugung

Je Klasse ein Lauf, nacheinander, ohne Pipe, mit Fortschritt (`self_play.py --recipe <g3-Rezept> --class <Klasse>`).
Klassen in dieser Reihenfolge: `s2-policy` (11.000 Partien, Seeds ab 20310000), `s2-dice` (2.000, ab 20313000),
`s2-excursion` (7.000, ab 20314000); Werte stehen im Rezept, nichts auf der Befehlszeile ueberschreiben. Abbruch: nur den Rest nachziehen,
`--games <Rest>` und `--seed <Basis + Zahl der fertigen Chunks>`.

## 5. Ruecktransport und Bericht

Hashliste auf dieser Maschine wie `docs/tessa_remote_generation.md` Abschnitt 2.3 (Muster auf die g3-Praefixe
angepasst); abgeholt und verglichen wird auf der Hauptmaschine. Bericht: je Klasse Dateien, Partien, Zuege,
Sekunden je Partie aus den Manifesten, Ergebnis der Pruefung aus Abschnitt 3, jede Abweichung. Nichts committen.
