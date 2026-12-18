# Arbeitsanweisung (NICHT STARTEN, ERLEDIGT): S3-Vergleichspartien (b) vor und nach dem S3-Wheel

**Erledigt 2026-12-18 auf der HAUPTMASCHINE** (A und B auf derselben Maschine): REPRODUZIERT fuer g3-b18s1 und Tessa,
Befund in `evaluations/PREREG_entity_net_tiling.md` par.4i-h-7. Diese Anweisung bleibt nur als Beleg der Bauform. Status: `logs/s3_wheel_compare.status`.

**Nicht starten.** Vorbereitet auf Wunsch des Nutzers (2026-12-17, ueber den Koordinator: *"ja, lass die anleitungen
vorbereiten"*); freigegeben wird erst, wenn der Commit feststeht, auf dem S3 aufsetzt (siehe Abschnitt 2). Quelle:
`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7, Auflage des Koordinators (2): *Zug-fuer-Zug-Vergleich eines
451er-Netzes (g3-b18s1, wenige Partien, gleiche Seeds) auf Wheel vorher gegen Wheel nachher, Record fuer Record*, mit
g3-b18s1 UND einer Tessa-Seite. Regeln wie in `tools/chains/entity_g3_b20_arena_remote.md` (Freigabe nur lesen, kein
Commit, kein `git pull`, `player_profiles.json` nie anfassen, Terminal-Tab ohne Pipe und Umleitung, exklusiv).

## 1. Worum es geht

S3 (Chip-Politik, neuer ID-Bereich, Eingangsblock hinter Knopf) darf alte Netze nicht veraendert spielen lassen. Belegt
ist bisher nur, dass das Champion-Netz das neue Chip-Tor nie passiert (Rust-Test). Dieser Auftrag belegt das Spielen:
dieselben Partien mit denselben Seeds auf dem Wheel VOR S3 (Teil A) und auf dem Wheel MIT S3 (Teil B), Vergleich
Record fuer Record mit `tools/probes/generator_repro_probe.py` (`game_id` ausgenommen). Gleich = S3 laesst g3-b18s1 und
Tessa unveraendert spielen. Ungleich = anhalten, Nutzer-Entscheid (keine Reparatur).

## 2. Offene Punkte vor der Freigabe (Koordinator)

1. **Bezugs-Commit:** Teil A laeuft auf dem Wheel des Stands, auf den S3 direkt aufsetzt (Koordinator 2026-12-17). Bleibt
   `engine/` bis zum S3-Commit unveraendert, ist das das Wheel, das die Zweitmaschine im Schritt 2 der Ketten-Pruefung
   (`entity_d3_chaincheck_remote.md`) gebaut hat (`<D3-Stand>` = der dort gemeldete vorgespulte Commit). Pruefzeile vor
   Teil A, Ausgabe muss LEER sein, sonst anhalten und melden:

   ```
   git diff --stat <D3-Stand> <S3-Basis> -- engine
   ```

   (`<S3-Basis>` = Elterncommit des S3-Commits, nennt der Koordinator.) Freigabe erst, wenn S3 auf der Hauptmaschine
   eingespielt und die Testsuite gruen ist.
2. **Dieselbe Maschine fuer A und B:** beide Teile laufen auf der ZWEITMASCHINE (andere CPU, andere Gleitkomma-Reihenfolge
   waere sonst eine dritte Ursache; UNGEPRUEFT, ob das hier ueberhaupt etwas aendert, darum ausgeschlossen statt geprueft).
3. **Tessa ueber `self_play.py`: UNGEPRUEFT.** Tessa (v35-b16) ist ein 2D-Netz der Alt-Linie; ob `self_play.py --mode
   network` es mit der Spec des Artefakts ohne weitere `MOSAIC_*`-Variablen laedt, ist nicht geprueft. Erst Probe mit
   2 Partien (Abschnitt 4, Schritt 1); scheitert sie, anhalten und melden (Alternative: Referee-Pfad, dann neue Anweisung).

## 3. Dateien

g3-b18s1 (`models/alphazero_g3-b18s1_leafeu.onnx`, `models/g3-b18s1.spec.json`) liegt seit H1 dort (SHA in
`entity_g3_b20_arena_remote.md` Abschnitt 3). Tessa aus dem eingefrorenen Artefakt `models/frozen_champions/v35-b16/`
(`model.onnx` SHA-256 `68f2e058511c7ffd75806bd2fa646f87c4d43699e3372378dcb569fa39e2b018`, `spec.json`
`721e08f0bdc61b7902f5e96b22889e837e51d7c6c7114c85732ddb86c212a8ab`, laut `manifest.json` des Artefakts); fehlt das
Verzeichnis, aus der Freigabe kopieren und die beiden SHA pruefen.

## 4. Laeufe (je Teil; `<T>` = `a` fuer vorher, `b` fuer nachher)

Umgebung: keine `MOSAIC_*`-Variable ausser `MOSAIC_ENTITY_NATIVE` 1 (nur fuer g3-b18s1).

1. Nur in Teil A, zuerst: Tessa-Probe mit 2 Partien (Version `s3cmp-probe-v35-b16`), Log melden.
2. g3-b18s1, 10 Partien:

   ```
   $env:MOSAIC_ENTITY_NATIVE = "1"; python -X utf8 -u self_play.py --mode network --model models/alphazero_g3-b18s1_leafeu.onnx --spec models/g3-b18s1.spec.json --games 10 --sims 400 --c-puct 1.5 --threads 14 --chunk 10 --per-file 10 --seed 20261851 --version s3cmp-<T>-g3-b18s1
   ```

3. Tessa, 10 Partien (neue Shell oder `Remove-Item Env:MOSAIC_ENTITY_NATIVE`):

   ```
   python -X utf8 -u self_play.py --mode network --model models/frozen_champions/v35-b16/model.onnx --spec models/frozen_champions/v35-b16/spec.json --games 10 --sims 400 --c-puct 1.5 --threads 14 --chunk 10 --per-file 10 --seed 20261852 --version s3cmp-<T>-v35-b16
   ```

4. Nach Teil B je Netz:

   ```
   python -X utf8 -u tools/probes/generator_repro_probe.py --referenz data/selfplay_s3cmp-a-g3-b18s1_<...>.pkl --neu data/selfplay_s3cmp-b-g3-b18s1_<...>.pkl --out evaluations/artifacts/s3_wheel_compare_g3-b18s1.json
   ```

   (ebenso fuer `v35-b16`). Gefordert: `REPRODUZIERT`.

Zwischen Teil A und B: Wheel mit S3 bauen und installieren, wie es der Koordinator dann vorgibt (nicht Teil dieser
Anweisung).

## 5. Rueckweg

Je Teil die `.pkl` mit SHA-256 (`Get-ChildItem data -Filter "selfplay_s3cmp-*" | Get-FileHash | Format-Table Hash, Path`),
die Manifeste `data/manifest_s3cmp-*` und nach Teil B die beiden `s3_wheel_compare_*.json`.

## 6. Laufzeit (HERLEITUNG)

Rund 20 s je g3-b18-Partie bei 14 Threads (s1b: 10 Partien in rund 2 min auf der HAUPTMASCHINE, mit DAgger-Lehrer,
also eher weniger); Tessa ungemessen. Je Teil unter 10 min erwartet.
