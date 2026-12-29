# Arbeiten auf einer weiteren Maschine

Projektdokument: wie Laeufe (Erzeugung, Sonden) auf einer zweiten Maschine gefahren werden. Die Abschnitte 0 und 0a
gelten fuer jeden Remote-Auftrag; die konkreten Arbeitsanweisungen liegen als `tools/chains/*_remote.md` und verweisen
hierher. Teil 1 und Teil 2 sind die ersten beiden Auftraege (g2-Fenster, Stand 2026-12-02) und bleiben als
ausgearbeitetes Muster stehen (Datei hiess bis 2026-12-21 `docs/tessa_remote_generation.md`).

## 0. Verbindung

Zwei Wege, je nachdem, ob die weitere Maschine im selben Netz haengt. Die Anweisungen in `tools/chains/*_remote.md`
schreiben die Befehle fuer Weg A (Freigabe, `robocopy \\HAUPTMASCHINE\...`); bei Weg B tritt die Cloud-Ablage an
die Stelle der Freigabe, die Hashpruefungen bleiben gleich.

### Weg B: ohne gemeinsames Netz (GitHub plus Cloud-Ablage, seit 2026-12-21)

- **Code** kommt ueber GitHub: die weitere Maschine spult auf den Commit vor, den die Hauptmaschine nennt
  (`git merge --ff-only <commit>`). Dafuer muss die Hauptmaschine pushen, und gepusht wird nur auf ausdrueckliche
  Anweisung des Nutzers; der Push laeuft durch den pre-push-Hook, also nicht neben einem exklusiven Lauf.
- **Alles, was nicht im Repo liegt** (Wheel, Netze, Referenz-Chunks), legt die Hauptmaschine in eine Cloud-Ablage;
  die weitere Maschine holt es von dort. **Zurueck** kommen erzeugte Partien, Manifeste und Artefakte auf demselben
  Weg.
- **Jede Uebergabe mit Hashliste**, in beide Richtungen: die Absenderseite schreibt sha256 je Datei in eine
  CSV (Muster `Get-FileHash ... | Export-Csv`, Teil 1 Abschnitt 4), die Empfaengerseite vergleicht nach dem Kopieren,
  und erst eine leere Abweichungsliste gibt die Dateien frei. Fuer Wheel und Netze stehen die Soll-Hashes zusaetzlich
  in der jeweiligen Anweisung.
- **Gerechnet wird nie im Ordner der Cloud-Ablage**, nur im lokalen Klon (Teilsynchronisation, "nur online"-Dateien);
  vor dem Lauf in den Klon kopieren.
- Pfad und Anbieter der Ablage sind maschinenabhaengig und stehen nicht im Repo (Abschnitt "Oeffentliches Repo" in
  `CLAUDE.md`); die Anweisungen schreiben `<CLOUD>` als Platzhalter.

### Weg A: im Heimnetz (ohne GitHub, ohne SSH)

Stand 2026-12-03. Beide Maschinen geben je einen Ordner im privaten Heimnetz frei, beide **nur zum Lesen** und
nur fuer den eigenen Benutzer (nicht "Jeder": im Projektordner liegt `git-crypt-key`):

| Freigabe | auf | Inhalt | wer liest |
| --- | --- | --- | --- |
| `\\HAUPTMASCHINE\mosaic-AI` | Hauptmaschine | Projektordner | zweite Maschine: diese Anleitung, Repo (Klon), Netze, Referenzdateien |
| `\\ZWEITMASCHINE\mosaic-AI` | zweite Maschine | lokaler Klon (gelesen wird nur `data/`) | Hauptmaschine: erzeugte Partien und Manifeste |

`HAUPTMASCHINE` und `ZWEITMASCHINE` sind Platzhalter fuer die Rechnernamen (`hostname`). Voraussetzung auf beiden:
Netzwerkprofil "Privat", Netzwerkerkennung und Datei-/Druckerfreigabe an (Erweiterte Freigabeeinstellungen).

Regeln dazu:
- **Gerechnet wird NIE aus der Freigabe**, nur im lokalen Klon (`C:\mosaic-AI` o.ae.). Ueber die Freigabe wird
  gelesen und kopiert, sonst nichts.
- Nur-Lesen ist Absicht: laufende Laeufe der Hauptmaschine lesen ihre Dateilisten in `data/` neu ein; die zweite
  Maschine darf dort nichts ablegen koennen.
- UNGEPRUEFT: der Projektordner liegt unter OneDrive; Dateien im Zustand "nur online" lassen sich ueber die
  Freigabe evtl. nicht lesen. Dann auf der Hauptmaschine "Immer auf diesem Geraet behalten" fuer `models/` setzen.
- Eine Claude-Sitzung auf der zweiten Maschine braucht `\\HAUPTMASCHINE\mosaic-AI` als zusaetzliches Verzeichnis,
  sonst darf sie dort nicht lesen.

## 0a. Threads und Chunk-Groesse passt der Koordinator der jeweiligen Maschine an

Nutzer 2026-12-21: *"wir waren hier zu fixiert auf die architektur der erstmaschine"*. Die Werte in den Rezepten
(meist 10 Threads, Chunk 50) sind auf die Hauptmaschine zugeschnitten. **Der Koordinator auf jeder Maschine kann und
soll Thread-Zahl und Chunk-Groesse so setzen, dass seine Maschine so gut wie moeglich ausgelastet ist**: Kerne und
Speicher der Maschine lesen, nach dem ersten Chunk die Auslastung ansehen und nachstellen. Gesetzt wird per
`--threads` / `--chunk` an `self_play.py` (die g4-Kette: `-Threads` / `-Chunk`); beides steht als Abweichung vom
Rezept im Lauf-Manifest und muss im Bericht an die Hauptmaschine genannt werden.

Was dabei zu beachten ist:

- **Chunk-Groesse bestimmt die Seeds, nicht die Thread-Zahl.** Chunk-Seed = Basis + Chunk-Index, Partie-Seed =
  Chunk-Seed + Partie-Index mal Konstante (`engine/src/self_play.rs:552`, gelesen 2026-12-21). Eine andere
  Chunk-Groesse ergibt also andere (gueltige, kollisionsfreie) Partien als die Hauptmaschine mit demselben Rezept;
  das ist fuer die Erzeugung unschaedlich, aber der Seed-Bereich der Klasse waechst: Basis + Zahl der Chunks muss
  unter der Basis der naechsten Klasse bleiben (im g4-Rezept bei jeder Chunk-Groesse ab 10 erfuellt, HERLEITUNG aus
  den Basis-Seeds und Partienzahlen in `models/entity_g4_generation.recipe.json`). Chunk ein Vielfaches von
  `per_file` (10).
- **Thread-Zahl:** der Partie-Seed enthaelt keinen Thread-Index (`self_play.rs:552`), die Partien sollten also nicht
  von ihr abhaengen. Das ist HERLEITUNG aus dem Code, nicht gemessen. Deshalb laeuft der Bitgleich-Vergleich VOR der
  Erzeugung mit der Thread-Zahl, mit der erzeugt werden soll (g4: `entity_g4_wheel_bitcheck.ps1 -Threads <n>`); seine
  Chunk-Groesse bleibt die der Referenz. GRUEN belegt dann Wheel, Maschine und Thread-Zahl zugleich.
- **Fortsetzen nach Abbruch:** den Seed nennt `python selfplay_seed_log.py <version> --data-dir <Ordner>` (`docs/generation_loop.md`,
  "Abgebrochenes Self-Play exakt fortsetzen"); nicht aus der Zahl der Dateien rechnen.
- **Not-Deckel je Chunk** skaliert mit (Chunk / Threads) Wellen (`_chunk_timeout_secs` in `selfplay_worker.py`); eine
  Maschine mit wenigen Kernen bekommt automatisch einen laengeren Deckel, Haenger meldet der Herzschlag.
- Laufzeiten aus einer anders eingestellten Maschine sind nicht mit denen der Hauptmaschine vergleichbar; im Bericht
  immer `threads` und `chunk` neben `wanduhr_s` nennen.

# Teil 1: Tessa-Erzeugung fuer das g2-Fenster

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

1. Klon direkt aus der Freigabe (statt GitHub; es kommt nur Committetes an):

   ```
   git clone \\HAUPTMASCHINE\mosaic-AI C:\mosaic-AI
   ```

   Spaeter genuegt `git pull` im Klon (Remote `origin` zeigt dann auf die Freigabe). UNGEPRUEFT mit dieser
   Freigabe: meldet git "dubious ownership", einmalig
   `git config --global --add safe.directory '%(prefix)///HAUPTMASCHINE/mosaic-AI'` setzen. Faellt die Freigabe
   aus, geht weiterhin der Klon von GitHub.

   Die Datei `player_profiles.json` ist git-crypt-verschluesselt; ohne Schluessel steht dort Chiffretext.
   Fuer die Erzeugung egal, die Datei dort NIE bearbeiten oder committen.
2. Netz und Referenz aus der Freigabe kopieren (nicht im Repo), im Klon:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models models alphazero_v35-b16_brierbest.onnx
   robocopy \\HAUPTMASCHINE\mosaic-AI\data\probe_tessa_sims reference selfplay_v35-b16-simsprobe-s100_20261202_1054_g10.pkl
   Get-FileHash models\alphazero_v35-b16_brierbest.onnx
   ```

   - `models/alphazero_v35-b16_brierbest.onnx` (11.521.684 Byte, sha256
     `68f2e058511c7ffd75806bd2fa646f87c4d43699e3372378dcb569fa39e2b018`; der Hash muss passen),
   - Referenz fuer die Reproduktionspruefung: `selfplay_v35-b16-simsprobe-s100_20261202_1054_g10.pkl`
     (erste Datei = Chunk 0 der Vorstufe @100) in `reference/` im Klon.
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
- Bricht ein Lauf ab: nur den fehlenden Rest nachziehen, mit `--games <Rest>` und dem Seed aus
  `python selfplay_seed_log.py <version> --data-dir <Ordner>`. Nie einen Lauf mit demselben
  Seed doppelt erzeugen.
- Waehrend der Erzeugung keine andere Rechenlast auf der Maschine (CLAUDE.md, "Messungen laufen EXKLUSIV").

## 4. Abschluss und Ruecktransport

1. Vollstaendigkeit je Klasse: 400 Dateien, keine unvollstaendige Partie (Feld `completed`).
2. Auf der zweiten Maschine je Klasse eine Hashliste schreiben (im Klon):

   ```
   Get-FileHash data\selfplay_v35-b16-value-*-s400_*.pkl | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv data\hashes_tessa_s400.csv -NoTypeInformation
   ```

3. Die Hauptmaschine holt ab (Rechnername der zweiten Maschine einsetzen; `/Z` setzt abgebrochene Kopien fort) und
   vergleicht die Hashes:

   ```
   robocopy \\ZWEITMASCHINE\mosaic-AI\data data "selfplay_v35-b16-value-*-s400_*.pkl" "manifest_v35-b16-value-*-s400_*.json" hashes_tessa_s400.csv /Z
   Import-Csv data\hashes_tessa_s400.csv | Where-Object { (Get-FileHash (Join-Path data $_.Name)).Hash -ne $_.Hash }
   ```

   Die zweite Zeile muss LEER bleiben; jede ausgegebene Datei erneut abholen. Erst dann die Abnahmen. Abholen nur,
   wenn auf der Hauptmaschine kein Lauf ueber `data/` iteriert (laufende Laeufe lesen ihre Dateilisten neu ein).
4. Auf der Hauptmaschine dann: Abnahmen wie `PREREG_v35_window.md` par.8 (Manifest gegen Rezept,
   Waechter-Protokoll, `tie_mirrored`-Anteil, KL-Abnahme am Ausflug) und Eintrag in
   `PREREG_entity_g2_window.md`.
5. Auf der zweiten Maschine nichts committen oder pushen; der Stand fuer das Repo entsteht auf der
   Hauptmaschine.

## 5. Auftrag fuer eine Claude-Sitzung auf der zweiten Maschine

> Lies `\\HAUPTMASCHINE\mosaic-AI\docs\additional_machine.md` (Freigabe der Hauptmaschine, nur lesen) und
> fuehre die Abschnitte 1 bis 4 aus (Teil 2: 2.1 bis 2.3), gerechnet wird nur im lokalen Klon, nie in der
> Freigabe. Regeln aus `CLAUDE.md`
> gelten; insbesondere: lange Laeufe ohne Pipe und ohne Umleitung, jeder Lauf mit einem Waechter auf sein
> Ende, nichts committen, nichts pushen, `player_profiles.json` nicht anfassen. Halte nach Abschnitt 2 an
> und melde das Ergebnis der Reproduktionspruefung, bevor du die Erzeugung startest. Melde danach je Klasse
> Laufzeit, Dateizahl und unvollstaendige Partien.

---

# Teil 2: Partien des g2-Erzeugers auf der zweiten Maschine

Stand 2026-12-02. Erzeuger: `g1-b58` (A1-Nachtraining auf `g1-b56`, Buchung der offenen Rundenabrechnung, Blattwert
E[u]; Ergebnis der Buchungs-Arena und Entscheid in `PREREG_entity_search_generations.md` par.6c), Rezept
`models/entity_g2_generation.recipe.json`, Spec `models/g1-b58.spec.json` (Sims je Knotenart 565/64/96/200/400, R5 400,
S0, K6, Huelle 1,0, Strafleiste 0, Schwarm nach Knotenart mit main 400, chunk 50).
Aufteilung NACH KLASSEN, damit keine Seeds doppelt laufen (Nutzer 2026-12-02: *"wir machen die value self plays auf
der anderen maschine"*):

| Klasse | Maschine | Version (Dateipraefix) | Seeds (chunk 50) | Partien |
| --- | --- | --- | --- | --- |
| `value-deviate` | zweite | `selfplay_g1-b58-value-deviate_*` | 20273000-20273079 | 4.000 (400 Dateien) |
| `value-excursion` | zweite | `selfplay_g1-b58-value-excursion_*` | 20273500-20273579 | 4.000 Hauptpartien (400 Dateien) |
| `policy`, `policy-dice-v2-r1` | Hauptmaschine | `selfplay_g1-b58-policy*_*` | 20272000 ff., 20272500 ff. | je 2.000 |

Kosten auf der Hauptmaschine (Probe-Chunk, 20 Partien je Klasse, chunk 10, 10 Threads; Stammdatei par.6c Nr. 5):
value-deviate 2,93 s, value-excursion 2,22 s je Partie, also rund 3,3 h bzw. 2,5 h je Klasse (HERLEITUNG). Auf der
zweiten Maschine haengt es an deren Kernen.

## 2.1 Einrichten (zusaetzlich zu Teil 1)

1. Repo auf den aktuellen Stand bringen (`git pull` bzw. neuer Klon). Noetig sind u.a. die Buchung
   (`engine/src/margin_booked.rs`), Spec-Feld `pcr_cheap_node_kinds`, `root_win_p` aus `value_p`, Record-Felder
   `played_action`/`teacher_action` (Knopf `MOSAIC_RECORD_PLAYED_ACTION`) und `models/g1-b58.spec.json`.
2. Wheel NEU bauen und installieren (wie Teil 1, Schritt 4). Ein altes Wheel bricht am Rezept-Waechter ab
   (`record_played_action` fehlt), oder sucht im Schwarm falsch; ohne die Buchung fehlt der Netzeingang der Breite 890.
3. Aus der Freigabe kopieren (nicht im Repo), im Klon:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models models alphazero_g1-b58_leafeu.onnx
   robocopy \\HAUPTMASCHINE\mosaic-AI\data\probe_g2_ref reference selfplay_g1-b58-value-deviate_20261202_2210_g10.pkl
   Get-FileHash models\alphazero_g1-b58_leafeu.onnx
   ```

   Soll: `alphazero_g1-b58_leafeu.onnx` 9.721.415 Byte, sha256
   `04b3bd12775a6c54c356f84b332d404992af7d9a590ae7024426232d92183c57`; Referenz 1.083.690 Byte.
4. Eigene Inferenz: der Erzeuger laeuft mit `MOSAIC_ENTITY_NATIVE=1` (steht im Rezept). Beim Start muss die Zeile
   `[entity_infer] nativer Pfad aktiv: ... blatt=Eu rundenbloecke=true` erscheinen. Fehlt sie (CPU ohne AVX2), laeuft
   tract, rund 1,5-mal langsamer; dann melden, bevor die Erzeugung startet.

## 2.2 Reproduktionspruefung VOR der Erzeugung

Die Referenzdatei ist Chunk 0 einer Probe mit Seed 20274000 und chunk 10 (Hauptmaschine, 10 Partien, 2.050 Zuege):

```
$env:MOSAIC_DATA_DIR = "data/repro_check_g2"
python -X utf8 -u self_play.py --recipe models/entity_g2_generation.recipe.json --class value-deviate --games 10 --seed 20274000 --chunk 10
Remove-Item Env:MOSAIC_DATA_DIR
python -X utf8 -u tools/probes/generator_repro_probe.py --referenz reference/selfplay_g1-b58-value-deviate_20261202_2210_g10.pkl --neu <die neue Datei in data/repro_check_g2> --out evaluations/artifacts/g2_remote_repro.json
```

GRUEN = identisch (ausgenommen `game_id`, `state.log`, `state.dome_pool_view`). ROT: nicht erzeugen, Artefakt an die
Hauptmaschine.

## 2.3 Erzeugung und Ruecktransport

Je Klasse ein Lauf, nacheinander, ohne Pipe, mit Fortschritt:

```
python -X utf8 -u self_play.py --recipe models/entity_g2_generation.recipe.json --class value-deviate
python -X utf8 -u self_play.py --recipe models/entity_g2_generation.recipe.json --class value-excursion
```

Abbruch: nur den Rest nachziehen, `--games <Rest>` und dem Seed aus
`python selfplay_seed_log.py <version> --data-dir <Ordner>`. Ruecktransport wie Teil 1, Abschnitt 4 (Hashliste auf der zweiten Maschine, Abholen und
Vergleich auf der Hauptmaschine), mit diesen Mustern:

```
Get-FileHash data\selfplay_g1-b58-value-*_*.pkl | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv data\hashes_g1-b58_value.csv -NoTypeInformation
```

```
robocopy \\ZWEITMASCHINE\mosaic-AI\data data "selfplay_g1-b58-value-*_*.pkl" "manifest_g1-b58-value-*.json" hashes_g1-b58_value.csv /Z
Import-Csv data\hashes_g1-b58_value.csv | Where-Object { (Get-FileHash (Join-Path data $_.Name)).Hash -ne $_.Hash }
```

Abnahmen dort. Nichts committen, nichts pushen, `player_profiles.json` nicht anfassen.
