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
