# Tessa-Erzeugung fuer das g2-Fenster auf einer zweiten Maschine

Stand 2026-12-02. Quelle der Entscheide: `evaluations/PREREG_entity_g2_window.md` par.4 (Mengen) und
par.4b (Sims-Vorstufe, Ergebnis @400). Rezept: `models/entity_g2_tessa.recipe.json`.

**Auftrag:** zwei Klassen mit Tessa als Erzeuger, je 4.000 Partien, nur Wertziele:

| Klasse | Version (Dateipraefix) | Seeds | Partien |
| --- | --- | --- | --- |
| `value-deviate-s400` | `selfplay_v35-b16-value-deviate-s400_*` | 20268500-20268899 | 4.000 (400 Dateien) |
| `value-excursion-s400` | `selfplay_v35-b16-value-excursion-s400_*` | 20269000-20269399 | 4.000 Hauptpartien (400 Dateien) |

Kosten auf der Hauptmaschine (gemessen, Vorstufe @400, 10 Threads): 4,89 s je Partie, also rund 5,4 h je
Klasse (HERLEITUNG). Auf der zweiten Maschine haengt es an deren Kernen.

## 1. Einrichten

1. Flacher Klon (Hauptmaschine muss vorher gepusht haben):

   ```
   git clone --depth 1 <URL des Repos, wie `git remote -v` auf der Hauptmaschine>
   ```

   Die Datei `player_profiles.json` ist git-crypt-verschluesselt; ohne Schluessel steht dort Chiffretext.
   Fuer die Erzeugung egal, die Datei dort NIE bearbeiten oder committen.
2. Von der Hauptmaschine von Hand kopieren (nicht im Repo):
   - `models/alphazero_v35-b16_brierbest.onnx` (11.521.684 Byte, sha256
     `68f2e058511c7ffd75806bd2fa646f87c4d43699e3372378dcb569fa39e2b018`),
   - Referenz fuer die Reproduktionspruefung: `data/probe_tessa_sims/selfplay_v35-b16-simsprobe-s100_20261202_1054_g10.pkl`
     (erste Datei = Chunk 0 der Vorstufe @100) nach `reference/` im Klon.
3. Python 3.14 (Hauptmaschine: 3.14.5) mit `numpy`, `h5py`, `onnx`, `onnxruntime`, `maturin`
   (Hauptmaschine: numpy 2.4.6, h5py 3.16.0, onnx 1.22.0, onnxruntime 1.27.0, maturin 1.14.1; torch wird fuer
   die Erzeugung nicht gebraucht, nur fuer Training und Auswertung).
4. Rust (Hauptmaschine: rustc 1.96.0) und das Engine-Wheel bauen und installieren, aus `engine/`:

   ```
   python -m maturin build --release
   ```

   danach das erzeugte Wheel aus `engine/target/wheels/` mit `pip install --force-reinstall` installieren.
   Builds nie in eine Pipe (CLAUDE.md, "Lange Laeufe NIE in eine Pipe").

## 2. Reproduktionspruefung VOR der Erzeugung

Spielt die zweite Maschine Zug fuer Zug wie die Hauptmaschine? Zehn Partien der Vorstufe @100 neu erzeugen
(Chunk 0 hat den Basis-Seed 20268100) und Record fuer Record vergleichen:

```
$env:MOSAIC_DATA_DIR = "data/repro_check"
python -X utf8 -u self_play.py --recipe models/entity_g2_tessa.recipe.json --class sims-probe-s100 --games 10
Remove-Item Env:MOSAIC_DATA_DIR
python -X utf8 -u tools/probes/generator_repro_probe.py --referenz reference/selfplay_v35-b16-simsprobe-s100_20261202_1054_g10.pkl --neu <die neue Datei in data/repro_check> --out evaluations/artifacts/tessa_remote_repro.json
```

GRUEN = identisch (ausgenommen `game_id`, traegt einen Zeitstempel). ROT = NICHT erzeugen, Befund an die
Hauptmaschine melden (Abweichung nach Schritt und Feld steht im Artefakt). Moegliche Ursachen: anderes Wheel,
andere onnxruntime-Version, andere Thread-Zahl.

## 3. Erzeugung

Je Klasse ein Lauf, nacheinander, OHNE Pipe und OHNE Umleitung, mit sichtbarem Fortschritt:

```
python -X utf8 -u self_play.py --recipe models/entity_g2_tessa.recipe.json --class value-deviate-s400
python -X utf8 -u self_play.py --recipe models/entity_g2_tessa.recipe.json --class value-excursion-s400
```

- Die Ausgabe landet in `data/` als `selfplay_<version>_<zeit>_g<n>.pkl` plus ein Lauf-Manifest
  `data/manifest_<version>_*.json` (mit Laufzeit).
- Der Rezept-Waechter muss beim Start gruen melden; sonst Abbruch und Meldung.
- Bricht ein Lauf ab: nur den fehlenden Rest nachziehen, mit `--games <Rest>` und `--seed <Basis + Zahl der
  fertigen Chunks>` (Chunk-Seed = Basis + Chunk-Index, 10 Partien je Chunk). Nie einen Lauf mit demselben
  Seed doppelt erzeugen.
- Waehrend der Erzeugung keine andere Rechenlast auf der Maschine (CLAUDE.md, "Messungen laufen EXKLUSIV").

## 4. Abschluss und Ruecktransport

1. Vollstaendigkeit je Klasse: 400 Dateien, keine unvollstaendige Partie (Feld `completed`).
2. Alle `selfplay_v35-b16-value-*-s400_*.pkl` und die zwei Lauf-Manifeste in das `data/` der Hauptmaschine
   kopieren. Auf der Hauptmaschine dann: Abnahmen wie `PREREG_v35_window.md` par.8 (Manifest gegen Rezept,
   Waechter-Protokoll, `tie_mirrored`-Anteil, KL-Abnahme am Ausflug) und Eintrag in
   `PREREG_entity_g2_window.md`.
3. Auf der zweiten Maschine nichts committen oder pushen; der Stand fuer das Repo entsteht auf der
   Hauptmaschine.

## 5. Auftrag fuer eine Claude-Sitzung auf der zweiten Maschine

> Lies `docs/tessa_remote_generation.md` und fuehre die Abschnitte 1 bis 4 aus. Regeln aus `CLAUDE.md`
> gelten; insbesondere: lange Laeufe ohne Pipe und ohne Umleitung, jeder Lauf mit einem Waechter auf sein
> Ende, nichts committen, nichts pushen, `player_profiles.json` nicht anfassen. Halte nach Abschnitt 2 an
> und melde das Ergebnis der Reproduktionspruefung, bevor du die Erzeugung startest. Melde danach je Klasse
> Laufzeit, Dateizahl und unvollstaendige Partien.

---

# Teil 2: Partien des g2-Erzeugers auf der zweiten Maschine

**Achtung: Erzeuger wechselt auf `g1-b58` (Stammdatei par.6c Ergebnis, Strafleiste 0). Datei, sha256 und Referenz-Probedatei unten werden im Generationswechsel nachgezogen; bis dahin gilt dieser Teil nicht.**

Stand 2026-12-02. Erzeuger: Ast-M-Netz `g1-b54` (vorher `entity-marginlam03a1-s2`) mit Blattwert E[u] (`PREREG_entity_value_target.md` par.10.37),
Rezept `models/entity_g2_generation.recipe.json`, Spec `models/entity_g2_generation.spec.json` (Sims je Knotenart
565/64/96/200/400, R5 400, S0, K6, Huelle 1,0, Strafleiste 0,3, Schwarm nach Knotenart mit main 400, chunk 50).
Aufteilung NACH KLASSEN, damit keine Seeds doppelt laufen; welche Klassen hier und welche dort laufen, legt der
Nutzer fest (Vorschlag: Schwarm `value-deviate` und `value-excursion` dort, Sockel `policy` und `policy-dice-v2-r1`
hier).

## 2.1 Einrichten (zusaetzlich zu Teil 1)

1. Repo auf den Stand mit den Engine-Bauten vom 2026-12-02 bringen (Pull bzw. neuer Klon; vorher muss die
   Hauptmaschine gepusht haben). Noetig sind: Spec-Feld `pcr_cheap_node_kinds`, `root_win_p` aus `value_p`,
   Record-Felder `played_action`/`teacher_action` (Knopf `MOSAIC_RECORD_PLAYED_ACTION`).
2. Wheel NEU bauen und installieren (wie Teil 1, Schritt 4). Ein altes Wheel bricht am Rezept-Waechter ab
   (`record_played_action` fehlt) oder sucht im Schwarm falsch.
3. Von Hand kopieren: `models/alphazero_g1-b54_leafeu.onnx` (9.715.881 Byte, sha256
   `9a626df422edbf6eb520a19a3aed2179426737bdf4690aaed0eb55802023b922`) und als Referenz
   `data/probe_g2_chunk/selfplay_lam03a1s2-value-deviate_20261202_1649_g10.pkl` nach `reference/`.
4. Eigene Inferenz: der Erzeuger laeuft mit `MOSAIC_ENTITY_NATIVE=1` (steht im Rezept). Beim Start muss die Zeile
   `[entity_infer] nativer Pfad aktiv: ... blatt=Eu rundenbloecke=true` erscheinen. Fehlt sie (CPU ohne AVX2), laeuft
   tract, rund 1,5-mal langsamer; dann melden, bevor die Erzeugung startet.

## 2.2 Reproduktionspruefung VOR der Erzeugung

Die Referenzdatei ist Chunk 0 einer Probe mit Seed 20274000 und chunk 10:

```
$env:MOSAIC_DATA_DIR = "data/repro_check_g2"
python -X utf8 -u self_play.py --recipe models/entity_g2_generation.recipe.json --class value-deviate --games 10 --seed 20274000 --chunk 10
Remove-Item Env:MOSAIC_DATA_DIR
python -X utf8 -u tools/probes/generator_repro_probe.py --referenz reference/selfplay_lam03a1s2-value-deviate_20261202_1649_g10.pkl --neu <die neue Datei in data/repro_check_g2> --out evaluations/artifacts/g2_remote_repro.json
```

GRUEN = identisch (ausgenommen `game_id`, `state.log`, `state.dome_pool_view`). ROT: nicht erzeugen, Artefakt an die
Hauptmaschine.

## 2.3 Erzeugung und Ruecktransport

Je zugeteilter Klasse ein Lauf, ohne Pipe, mit Fortschritt:

```
python -X utf8 -u self_play.py --recipe models/entity_g2_generation.recipe.json --class value-deviate
python -X utf8 -u self_play.py --recipe models/entity_g2_generation.recipe.json --class value-excursion
```

Abbruch: nur den Rest nachziehen, `--games <Rest>` und `--seed <Basis + Zahl der fertigen Chunks>` (chunk 50, also je
Chunk 50 Partien). Danach alle `selfplay_g1-b54-<klasse>_*.pkl` und die Lauf-Manifeste ins `data/` der
Hauptmaschine; Abnahmen dort. Nichts committen, nichts pushen, `player_profiles.json` nicht anfassen.
