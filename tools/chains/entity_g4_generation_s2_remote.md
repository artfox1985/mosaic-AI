# Arbeitsanweisung: g4-Erzeugung Seed 2 auf der zweiten Maschine

Vom Koordinator am 2026-12-21 geschrieben (Nutzer: *"schreib mir die anweisung für die erzeugung auf der
zweitmaschine"*). **Gestartet wird erst, wenn der Nutzer die g4-Erzeugung freigibt** (Stand 2026-12-21: "noch
nicht"). Quelle ist `evaluations/PREREG_entity_g4_experiment_plan.md` par.11d (Fenster, Rezept, Pflichtpruefungen);
bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md` Abschnitt 0 (Platzhalter
HAUPTMASCHINE / ZWEITMASCHINE).

## 1. Worum es geht

Die zweite Maschine erzeugt den Erzeuger-Seed 2 (g3-b31s2) der g4-Erzeugung, 20.000 Partien in drei Klassen
nacheinander, ueber dieselbe Kette wie die Hauptmaschine:

| Klasse (Rezept) | Version (Dateiname) | Partien | Basis-Seed | Chunk |
| --- | --- | --- | --- | --- |
| `s2-policy` | `g3-b31s2-policy` | 11.000 | 20410000 | 50 |
| `s2-dice` | `g3-b31s2-dice-v2-r1` | 2.000 | 20413000 | 50 |
| `s2-excursion` | `g3-b31s2-excursion` | 7.000 (Trajektorien) | 20414000 | 40 |

Seed 1 laeuft auf der Hauptmaschine (`-Seed 1`). Die Werte oben stehen in `models/entity_g4_generation.recipe.json`;
die Kette liest sie von dort, nichts davon wird von Hand gesetzt.

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung enthaelt (Hash nennt der Nutzer), aus der Freigabe der
   Hauptmaschine vorspulen: `git merge --ff-only <commit>`; vorher `git status --short` lesen. Bricht das Vorspulen an
   lokal geaenderten oder ungetrackten Dateien ab: nichts zuruecksetzen, nichts stashen, anhalten, melden.
2. **Wheel: dieselbe Datei wie auf der Hauptmaschine** (Stand `c8dbbd97`, D3-Rueckbau; Kontrakt-Hash
   a1741081e1b02a96). Nicht selbst bauen, sondern kopieren und installieren; so ist der Bitgleich-Vergleich in
   Abschnitt 3 eine Aussage ueber die Maschine, nicht ueber einen zweiten Bau:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\engine\target\wheels wheel_g4 mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl /Z
   Get-FileHash wheel_g4\mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   python -m pip install --force-reinstall --no-deps wheel_g4\mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   ```

   Soll: 9.452.945 Byte, sha256 `9c13463e35a52b60e68dee9f5936434df1932580b41c0da449cd080aac18d8c0`. Das Wheel ist fuer
   Python 3.14 (cp314) gebaut; laeuft dort eine andere Python-Version: anhalten, melden.
3. **Netze und Referenz-Chunks** (nicht im Repo), im Klon:

   ```
   robocopy \\HAUPTMASCHINE\mosaic-AI\models models alphazero_g3-b31s1_moments_leafeu.onnx alphazero_g3-b31s2_moments_leafeu.onnx /Z
   robocopy \\HAUPTMASCHINE\mosaic-AI\data\probe_g4_chunk data\probe_g4_chunk /Z
   robocopy \\HAUPTMASCHINE\mosaic-AI\data\probe_g4_chunk_onepass data\probe_g4_chunk_onepass /Z
   Get-FileHash models\alphazero_g3-b31s*_moments_leafeu.onnx
   ```

   Soll je Netz 9.643.274 Byte; sha256 s1 `8a26f44feb34d00a980b4b5987a1880f0609564c7b7fa580552e46f72ece477e`,
   s2 `3a2d1cfe520302ff09ef6a250b0f0ec54653baf4390f061e0e7029f7e403984a`. Referenzordner: `data\probe_g4_chunk` 19
   Dateien (18.097.924 Byte), `data\probe_g4_chunk_onepass` 11 Dateien (9.654.973 Byte). Das s1-Netz und die
   Referenzen braucht nur Abschnitt 3.
4. **Leer muessen sein:** `data\probe_g4_bitcheck` (sonst bricht die Vergleichskette ab) und jede Datei
   `data\selfplay_g3-b31s2-*.pkl` (sonst bricht die Erzeugungskette ab; liegen welche: fortsetzen statt neu starten,
   Abschnitt 4).
5. **Keine `MOSAIC_*`-Variablen in der Shell, keine andere Last.** Mindestens 100 GB frei auf dem Laufwerk des Klons
   (prueft die Kette).

## 3. Bitgleich-Vergleich VOR der Erzeugung (Pflicht)

Der native Entity-Pfad (`MOSAIC_ENTITY_NATIVE` 1, steht im Rezept) ist auf dem neuen Wheel noch nicht gegen die
Probe-Chunks verglichen (par.11d Nr. 9). Der Vergleich hier deckt Wheel und Maschine auf einmal ab; er spielt die
Probe-Klassen von Seed 1 mit denselben Seeds nach und vergleicht Record fuer Record:

```
pwsh -NoProfile -File tools/chains/entity_g4_wheel_bitcheck.ps1 -Threads <n>
```

`<n>` ist die Thread-Zahl, mit der diese Maschine in Abschnitt 4 erzeugen soll (Abschnitt 4, "Maschine auslasten";
weggelassen = Rezeptwert 10). Ohne Pipe, ohne Umleitung. Auf der Hauptmaschine dauerte er rund 15 min (2026-12-20, 50 Policy-Partien plus 100
Ausflug-Trajektorien). Beim Start muss die Zeile `[entity_infer] nativer Pfad aktiv: ...` erscheinen; fehlt sie
(CPU ohne AVX2, tract statt nativ): anhalten, melden.

Lesen: `evaluations\artifacts\g4_wheel_bitcheck_policy.json` und `..._excursion.json`, Feld `gleich`.
- **Beide `gleich: true`: GRUEN**, weiter mit Abschnitt 4.
- **ROT** (auch nur eines): nicht erzeugen. Die zwei Artefakte und die Statuszeile
  `logs\g4_wheel_bitcheck.status` an die Hauptmaschine melden. Meldet der Ausflug UNGLEICH nur, weil Trajektorien
  fehlen (`records_a` gegen `records_b`), ist das kein Befund ueber die Zuege: dann vergleicht die Hauptmaschine je
  Trajektorie (Muster par.11d Nr. 9). ROT heisst sonst: Wheel oder Maschine weicht ab; welches, klaert die
  Hauptmaschine mit demselben Vergleich bei sich.

## 4. Erzeugung

Im Terminal (nicht als Hintergrundaufgabe einer Claude-Sitzung; die Erzeugung dauert Tage), aus dem Projektordner:

```
pwsh -NoProfile -File tools/chains/entity_g4_generation.ps1 -Seed 2 -Threads <n> -Chunk <c> -DryRun
pwsh -NoProfile -File tools/chains/entity_g4_generation.ps1 -Seed 2 -Threads <n> -Chunk <c>
```

**Maschine auslasten** (Nutzer 2026-12-21: *"wir waren hier zu fixiert auf die architektur der erstmaschine"*):
Rezeptwerte 10 Threads und Chunk 50 (Ausflug 40) sind auf die Hauptmaschine zugeschnitten. Der Koordinator dieser
Maschine setzt `-Threads` und `-Chunk` so, dass ihre Kerne so gut wie moeglich ausgelastet sind (Kerne und Speicher
lesen, nach dem ersten Chunk die Auslastung pruefen, bei Bedarf zwischen zwei Klassen nachstellen); weggelassen =
Rezeptwert. Chunk ein Vielfaches von 10; die Thread-Zahl muss die sein, mit der der Vergleich in Abschnitt 3 GRUEN
war. Was die Werte bewirken (Seeds, Fortsetzen, Not-Deckel): `docs/additional_machine.md` Abschnitt 0a. Beide
Werte gehoeren in den Bericht.

Der Trockenlauf muss ohne `WARNUNG` durchgehen. Stand der Kette: `logs\g4_generation_s2.status` (`laeuft <Klasse>
seit`, `fertig`, `FEHLER`). Laufzeit je Klasse steht im Lauf-Manifest `data\manifest_<version>_*.json`, Feld
`laufzeit`. Auf der Hauptmaschine kostete eine Policy-Partie 8,3 s (Probe-Chunk, 10 Threads); auf der zweiten
Maschine haengt die Dauer an deren Kernen, eine Gesamtdauer steht hier deshalb nicht.

**Nach dem ersten Chunk jeder Klasse** (Pflichtpruefung (a), par.11d Nr. 9): das Manifest an die Hauptmaschine
melden oder dort ablegen lassen; die Hauptmaschine vergleicht `cli_args`, `mosaic_env`, `spec_file` und Kontrakt-Hash
gegen das Rezept.

**Abbruch:** nicht neu starten. Nur den Rest der abgebrochenen Klasse nachziehen, mit
`pwsh -NoProfile -File tools/chains/entity_g4_generation.ps1 -Seed 2 -ResumeClass <policy|dice|excursion> -ResumeGames <Rest> -ResumeSeed <Basis-Seed + Zahl der fertigen Chunks> -Threads <n> -Chunk <c>`
(die Kette faehrt danach die restlichen Klassen normal). Zahl der fertigen Chunks = fertige Dateien geteilt durch
Dateien je Chunk, gezaehlt in der Chunk-Groesse, mit der die abgebrochene Klasse lief (`per_file` 10; Rezept: 5 bzw.
4 Dateien je Chunk). Im Zweifel: anhalten, melden.

**Fertig** ist die Kette, wenn die Statusdatei `fertig` traegt. Erwartet sind dann 1.100 + 200 + 700 Dateien
(`selfplay_g3-b31s2-policy_*`, `-dice-v2-r1_*`, `-excursion_*`). Weicht eine Zahl ab: melden. Steht im Log eine Zeile
"nur x/y Partien komplett": melden (Tor 0, ROT).

## 5. Ruecktransport und Bericht

Auf der zweiten Maschine die Hashliste schreiben:

```
Get-FileHash data\selfplay_g3-b31s2-*.pkl | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv data\hashes_g4_s2.csv -NoTypeInformation
```

Die Hauptmaschine holt selbst ab (Schreibzugriff von dort gibt es nicht) und vergleicht:

```
robocopy \\ZWEITMASCHINE\mosaic-AI\data data "selfplay_g3-b31s2-*.pkl" "manifest_g3-b31s2-*.json" hashes_g4_s2.csv /Z
Import-Csv data\hashes_g4_s2.csv | Where-Object { (Get-FileHash (Join-Path data $_.Name)).Hash -ne $_.Hash }
```

Die zweite Zeile muss leer bleiben. Bericht: Startzeile des Bitgleich-Vergleichs und seine zwei `gleich`-Felder, die
`laufzeit`-Bloecke der drei Manifeste, Dateizahlen je Klasse, jede Abweichung aus den Abschnitten 2 bis 4. Nichts
committen, nichts pushen, `player_profiles.json` nicht anfassen. Registriert wird auf der Hauptmaschine.

## 6. Danach: Thread-Skalierung (`PREREG_entity_generation_cost.md` par.15, Nutzer 2026-12-23: *"Ja, beides wie vorgeschlagen"*)

Erst wenn Abschnitt 5 abgeholt ist (die Hauptmaschine meldet es). Frage: warum nutzt der Worker mit `--threads 16` im Mittel
nur 7,9 von 16 Kernen? Dieselbe Kette wie auf der Hauptmaschine, mit den Armen 1, 8 und 16.

1. Git-Stand wie Abschnitt 2 Nr. 1 auf den Commit vorspulen, der diesen Abschnitt enthaelt. Wheel und Netze bleiben.
2. Keine `MOSAIC_*`-Variablen, keine andere Last. Aus dem Klon:

   ```
   pwsh -NoProfile -File tools/chains/selfplay_thread_scaling.ps1 -ThreadArms 1,8,16
   ```

   Je Arm 20 Partien, Netz g3-b31s1, Spec `models/g3-b31s1_st.spec.json`, Seed 20269500. Dauer auf der Hauptmaschine
   (Planungsgroesse, dort gemessen): Arm 1 663 s, Arm 10 115 s; drueben haengt sie an den Kernen. Statusdatei
   `logs/selfplay_thread_scaling.status`.
3. **Ergebnis:** `evaluations/artifacts/selfplay_cost_profile_thread_scaling_t{1,8,16}.json` und
   `evaluations/artifacts/selfplay_thread_scaling_counters.txt`. Die Namen kollidieren mit den Artefakten der Hauptmaschine;
   die Hauptmaschine holt sie deshalb in einen eigenen Ordner ab:

   ```
   robocopy \\ZWEITMASCHINE\mosaic-AI\evaluations\artifacts evaluations\artifacts\second_machine_thread_scaling selfplay_cost_profile_thread_scaling_t*.json selfplay_thread_scaling_counters.txt /Z
   ```

   Bericht dazu: Prozessor, Kernzahl (P- und E-Kerne), Energieprofil, Netzbetrieb oder Akku.

## 7. Danach: Vergleichskorpus ohne ST (`PREREG_entity_generation_cost.md` par.14)

Nutzer 2026-12-23: S behalten, nur ST weglassen. Erst nach Abschnitt 6. Frage: braucht die Erzeugung ST, wenn man fuer
dieselbe Rechenzeit mehr Partien ohne ST bekommt?

1. **Git-Stand** wie Abschnitt 2 Nr. 1 auf den Commit, der diesen Abschnitt enthaelt. Wheel und Netz (g3-b31s1) bleiben
   unveraendert; `models/g3-b31s1_s.spec.json` kommt mit dem Commit.
2. **Vorbedingungen** wie Abschnitt 2 Nr. 5: keine `MOSAIC_*`-Variablen, keine andere Last, mindestens 100 GB frei.
3. **Start**, erst trocken, dann echt, mit der Threadzahl der Seed-2-Erzeugung (16):

   ```
   pwsh -NoProfile -File tools/chains/entity_g4_compare_generation.ps1 -Threads 16 -DryRun
   pwsh -NoProfile -File tools/chains/entity_g4_compare_generation.ps1 -Threads 16
   ```

   Drei Klassen nacheinander, Erzeuger g3-b31s1, Ausgabe `data/compare_g4_nost`, Status `logs/g4_compare_generation.status`:

   | Klasse | Einheiten | Basis-Seed | Chunk |
   | --- | --- | --- | --- |
   | `compare-s1-policy` | 14.400 Partien | 20400000 | 50 |
   | `compare-s1-dice` | 3.450 Partien | 20403000 | 50 |
   | `compare-s1-excursion` | 11.300 Verlaeufe | 20404000 | 40 |

   Dauer: auf der Hauptmaschine waeren es rund 32 h bei 10 Threads (HERLEITUNG aus je einem Probe-Chunk); drueben nicht
   gemessen. Zeigt Abschnitt 6, dass 8 Threads gleich schnell sind wie 16, trotzdem 16 lassen, damit die Zahlen zu Seed 2
   passen.
4. **Abbruch:** NICHT neu starten, sondern fortsetzen. `-ResumeSeed` ist Basis-Seed plus Zahl der fertigen Chunks,
   `-ResumeGames` der Rest der Klasse:

   ```
   pwsh -NoProfile -File tools/chains/entity_g4_compare_generation.ps1 -Threads 16 -ResumeClass policy -ResumeGames <Rest> -ResumeSeed <Basis plus fertige Chunks>
   ```

   Gekappte Chunks und nachgespielte Partien wie bei Seed 2 behandeln und zaehlen.
5. **Hashliste und Bericht:**

   ```
   Get-FileHash data\compare_g4_nost\selfplay_*.pkl | Select-Object Hash, @{n="Name";e={Split-Path $_.Path -Leaf}} | Export-Csv data\compare_g4_nost\hashes_compare_g4.csv -NoTypeInformation
   ```

   Bericht nach `data\compare_g4_nost\report_compare_g4.md`: Dateizahl je Klasse (Soll 1.440 / 345 / 1.130), die
   `laufzeit`-Bloecke der Manifeste, gekappte Chunks, nachgespielte Partien, jede Abweichung. Der Bericht wird als LETZTES
   geschrieben; er ist fuer die Hauptmaschine das Zeichen zum Abholen. Nichts committen, nichts pushen.
