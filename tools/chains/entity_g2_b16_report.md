# g2-b16 (Netz-Tiling S1), Bericht der zweiten Maschine

Auftrag: `tools/chains/entity_g2_b16_remote.md` (SHA256 `b9a80ab9...f56`), ausgefuehrt 2026-12-11 02:19-04:20.
Kein Verdikt (Auftrag Abschnitt 5); die Zahlen unten sind aus den Artefakten und Logs dieser Maschine abgelesen.

## 1. Git-Stand und Wheel

- Vorher `be26f1c`. Fetch aus der Freigabe (`main`, `net-tiling-g2`), danach `e7cf9949` und `68a7bac3` lokal;
  `68a7bac3` ist Vorfahr von `e7cf9949` (`git merge-base --is-ancestor`, Exit 0).
- Hash-Abgleich gegen das lokal geholte `e7cf9949` (`git hash-object` gegen `git rev-parse e7cf9949:<pfad>`): alle
  11 Dateien GLEICH (`round_block_probe.py` `7a5da4ef775b`; die zehn aus 2.2c wie vorab gemeldet).
- 2.2a: Kopie `evaluations/arena_trends.zweitmaschine_vor_b16.csv`, SHA256 beider Dateien `7E24B24F...B596DA` gleich,
  dann `git checkout -- evaluations/arena_trends.csv`. 2.2b: `git checkout -- tools/probes/round_block_probe.py`.
  2.2c: die zehn Dateien entfernt.
- `git checkout --detach e7cf9949` -> `e7cf994`, keine weiteren Blocker. Lokal mitgefuehrte Aenderungen (nicht von
  diesem Auftrag): `CLAUDE.md`, `models/entity_g2_generation.recipe.json`, `tools/checkpoint_val_eval.py`.
- Nachher `git checkout --detach 68a7bac3` -> `68a7bac`, `config.py:85` `NUM_ACTIONS = 415`. Lokal geaendert danach:
  die drei Dateien oben plus `evaluations/arena_trends.csv` (t19-Zeilen). Die Kopie aus 2.2a bleibt liegen.
- Wheel nicht neu gebaut: installiert `mosaic_rust` 1.1.0, `.pyd` vom 2026-12-08 09:15, SHA256 `75B7B2E1BAFD1275...`.
  Dass es Commit `f93cfbe4` ist, steht im Auftrag; im Modul selbst ist kein Commit ablesbar (ungeprueft).
- Vorbedingungen 2.4-2.6 erfuellt: alle Dateien da, 2560 Fensterdateien relativ zu `data/`, 0 fehlend; nichts mit
  `g2-b16`, kein `towers_a1_t19_*`; keine `MOSAIC_*`-Variable.

## 2. g2-b16 je Seed

Grundmenge der Treffer: Platzierungsschritte im Hold-out mit mindestens zwei legalen Zellen (`decided_rows`), n 9.513
aus 1.169 Partie-Bloecken; Einheit Anteil, bei dem argmax ueber die legalen Zell-IDs gleich der S0-Zelle ist; SE
Cluster ueber Partien. Hold-out 256 von 2560 Dateien, `holdout_seed` 20261210, bei beiden Seeds dieselbe Ziehung.

| | Seed 1 | Seed 2 |
|---|---|---|
| Monolith | `data/.cache_169b040d08e4.h5`, neu gebaut | derselbe, wiedergefunden (`built` false) |
| Fenster-Schluessel | `169b040d08e4` (ungleich 415er) | `169b040d08e4` |
| Cache-Bau | 2560 Bloecke neu, 667,8 s gesamt (davon Zusammenfuegen 459,4 s); `train_cache.seconds` 1128,5 | 0 |
| Zeilen Monolith / Zell-Zeilen | 4.916.099 / 280.597 (0 Feld-Abweichungen) | gleich |
| Zell-Zeilen Training / Hold-out | 252.158 / 28.439 | 252.158 / 28.439 |
| Ep. 1 Treffer, Verlust Hold-out | 0,8160 +-0,0044, 0,1462 | 0,8189 +-0,0042, 0,1441 |
| Ep. 2 Treffer, Verlust Hold-out | 0,8173 +-0,0041, 0,1450 | 0,8178 +-0,0041, 0,1431 |
| gewaehlt | Epoche 2 | Epoche 1 |
| R1 / R2 / R3 / R4 (gewaehlt) | 0,642 / 0,753 / 0,833 / 0,879 | 0,640 / 0,759 / 0,836 / 0,876 |
| n je Runde | 447 / 2.669 / 3.146 / 3.251 | gleich |
| Zufallsboden R1 / gesamt | 0,493 / 0,467 | gleich |
| `freeze_check` | ok, 82/82, Modell im Lauf unveraendert | ok, 82/82 |
| `round_blocks_loaded` | true | true |
| Paritaet | BESTANDEN, policy max 2,67e-05, value 2,03e-06 | BESTANDEN, policy max 2,67e-05 |
| `laufzeit` Training | wanduhr 1179,2 s, cpu 143,5 s, 16 Threads | wanduhr 47,8 s, cpu 141,2 s |
| Kette gesamt | 1217,4 s | 80,6 s |

Spec `models/g2-b16sN.spec.json` = b87-Spec plus `"tiling_policy": 1` (gelesen). Auffaelligkeit nur im Log von Seed 1:
die Zeile `--cache-file ... bestaetigt (2560 Dateien, 49116099 Zustaende)` nennt 49.116.099; geladen und im Artefakt
(`rows_sum` = `rows_monolith`) sind es 4.916.099. Vermutlich ein Druckfehler, ungeprueft.

## 3. Gleichheits-Pruefung (b87 gegen b16, beide mit b87-Spec, also S0)

Grundmenge: Drafting-Stellungen mit mehr als einer legalen Aktion, ohne Rotationsstufe, aus
`data/window_entity_g1_k12_val.txt`, `sample_seed` 20261206; n 500 (100 je Runde R1-R5) aus 438 Partien. Einheit
Anteil verschiedener Zuege.

| | Seed 1 | Seed 2 |
|---|---|---|
| A gegen B, verschiedene Zuege | 0 von 500 (jede Runde 0) | 0 von 500 (jede Runde 0) |
| A gegen B, Wurzelwert-Differenz | 0,0 | 0,0 |
| A gegen B, Stapelweg-Zug | 0 von 500 | 0 von 500 |
| Kontrollarm A gegen A2 | 96 von 500 (0,192) | 76 von 500 (0,152) |
| Wanduhr | 566,6 s, nicht gebremst | 570,9 s, nicht gebremst |

## 4. Arena t19 (A g2-b87sN mit S0, B g2-b16sN mit S1)

Bauform: 200 Paare fester Laenge @400, Blockgroesse 5, `--h1 0.65`, Seed 20263101, nativ, 14 Threads; DryRun zeigte
je Seed "Specs ... VERSCHIEDEN".

| | Seed 1 | Seed 2 |
|---|---|---|
| Siege A / B (Partien) | 220 / 180 | 209 / 191 |
| Paare A fegt / B fegt / geteilt | 40 / 20 / 140 | 30 / 21 / 149 |
| LLR (Grenzen +-2,94) | +3,36; erstmals ueberschritten Block 28 (140 Paare) fuer g2-b87s1 | +0,38 |
| McNemar p | 0,0135 | 0,262 |
| gepaarte Paar-Diff., KI95 | 0,20 [0,050; 0,350] | 0,09 [-0,050; 0,230] |
| Punkte A / B | 59,82 / 58,51 | 57,12 / 56,47 |
| Margin je Partie B-A, Block-SE, z | -1,31, 0,53, -2,46 | -0,65, 0,68, -0,96 |
| Wanduhr, s je Partie | 2245,9 s, 5,61 | 2286,5 s, 5,72 |

Gepoolt (`towers_arena_block_summary.py t19 g2-b16 --base g2-b87`): 80 Bloecke, Margin je Partie B-A -0,98, SE 0,43,
z -2,28; das Werkzeug druckt "VERLIERT". Die Entscheidung nach par.9b R3 liegt beim Koordinator.

Gepaart A minus B, 95-%-KI ueber 200 Paare (`plate_points_from_arena.py`):

| Groesse | Seed 1 | Seed 2 |
|---|---|---|
| sieg | +0,100 [+0,025; +0,175] | +0,045 [-0,025; +0,115] |
| punkte | +1,31 [+0,06; +2,56] | +0,65 [-0,65; +1,96] |
| marge | +2,63 [+0,13; +5,12] | +1,31 [-1,31; +3,92] |
| platten | +0,11 [-0,40; +0,62] | -0,35 [-0,95; +0,25] |
| boden | -0,56 [-1,16; +0,04] | -0,25 [-0,89; +0,39] |
| plazierung | +0,42 [-0,47; +1,31] | +0,37 [-0,52; +1,26] |
| spezial_bonus | +0,27 [+0,01; +0,54] | -0,02 [-0,27; +0,24] |
| penalty_log | +0,67 [+0,00; +1,34] | +0,49 [-0,24; +1,22] |

Netto je Runde, B-A, Punkte je Partie (z): Seed 1 R1 +0,02 (1,27), R2 -0,12 (-1,08), R3 -0,48 (-1,78), R4 -0,67
(-1,93), R5 +0,05 (0,13); Seed 2 R1 +0,03 (1,76), R2 -0,25 (-2,05), R3 -0,04 (-0,16), R4 -0,73 (-1,94), R5 -0,01
(-0,02). Der Verlust sitzt in beiden Seeds in R2-R4, also in den Runden, in denen S1 waehlt.

### 4.1 Die sechs Standard-Kennzahlen (je Brett, Mittel ueber 400 Bretter je Seite)

| Kennzahl | Seed 1 A / B | Seed 2 A / B |
|---|---|---|
| 1 Reihen: volle Zeilen / Fuellungssumme | 0,15 / 0,15; 18,32 / 18,19 | 0,14 / 0,13; 18,14 / 18,16 |
| 2 Spalten: volle / max. Hoehe / >=4 / >=3 | 1,02 / 1,05; 5,68 / 5,72; 2,33 / 2,27; 3,40 / 3,35 | 0,96 / 1,03; 5,70 / 5,71; 2,33 / 2,30; 3,29 / 3,30 |
| 3 Strafleiste (Punkte je Brett) | 8,22 / 8,79 | 9,00 / 9,25 |
| 4 Plattenpunkte je Kriterium | kein Kriterium gepaart signifikant (Tabelle im Artefakt `_plate_points.json`) | dito; groesster Wert Vertikale Reihen -0,69 [-1,56; +0,19] |
| 5 Eigene Punkte | 59,82 / 58,51 | 57,12 / 56,47 |
| 6 Margin A-B | +1,31 | +0,65 |

Belegte Spezialfelder A / B: Seed 1 1,48 / 1,38, Seed 2 1,41 / 1,38.

### 4.2 Tiling (`towers_a1_t19_sN_tiling.json`)

Pruefung nach Abschnitt 5: `[tiling_s1]` in 400 von 400 Partien je Seed; Seite B `S1 True`, Seite A `S1 False`.

| | Seed 1 A / B | Seed 2 A / B |
|---|---|---|
| Tiling-Punkte je Partie gesamt | 62,83 / 62,14 | 61,10 / 60,74 |
| r1 / r2 / r3 / r4 / r5 | 2,44/2,46; 7,59/7,47; 13,29/12,88; 18,24/18,00; 21,27/21,33 | 2,29/2,32; 7,80/7,57; 12,35/12,44; 17,26/16,58; 21,39/21,84 |
| Chips eingesetzt je Partie | 7,99 / 7,88 | 7,87 / 7,98 |
| Chips gehalten r4 (je Partie) | 3,06 / 3,17 | 3,31 / 3,57 |
| S0 haelt nutzbare Chips (Anteil Entscheide) | 0,0903 / 0,0905 | 0,1242 / 0,1308 |
| B: andere Zelle als S0 | 337 / 5.219 (0,0646) | 339 / 5.170 (0,0656) |
| je Runde r1 / r2 / r3 / r4 | 47/806, 113/1463, 104/1496, 73/1454 | 34/778, 131/1480, 100/1506, 74/1406 |

Herleitung, nicht gemessen: `dec` zaehlt auch Schritte mit einer legalen Zelle (dort entfaellt der Forward-Pass,
`self_play.rs:3123`). Im Hold-out haben 9.513 von 28.439 Platzierungsschritten (0,33) mindestens zwei Zellen; unter
derselben Quote in der Arena entsprechen 337 Abweichungen rund 19 Prozent der echten Wahlen, passend zum
Offline-Treffer 0,82.

## 5. Abweichungen und Nebenlast

- Waehrend der Arena Seed 2 wurde die Sitzung neu aufgesetzt; der Hintergrund-Waechter ging verloren, die Arena lief
  unberuehrt weiter (Prozesse und `.partial.json` geprueft), der Waechter wurde neu gestartet. Kein Eingriff in den Lauf.
- `tiling_s0_from_arena.py` und die Block-Zusammenfassung liefen erst nach dem Ende der jeweiligen Arena; keine
  Nebenlast waehrend Training, Gleichheits-Pruefung oder Arena. Alle Laufzeiten ungebremst.
- `towers_arena_block_summary.py` nimmt als Seite A per Default g2-b28; aufgerufen mit `--base g2-b87`.
- `git checkout --detach 68a7bac3` meldet, dass `e7cf994`, `16ff8de`, `1bd0620` an keinem lokalen Zweig haengen; sie
  liegen in der Freigabe auf `net-tiling-g2`. Kein lokaler Zweig angelegt.

## 6. Lokale Dateien dieses Auftrags

`data/.cache_169b040d08e4.h5` und 2560 Datei-Bloecke `data/.filecache_*.h5` mit Knopf; `models/alphazero_g2-b16s{1,2}.pth`,
`_leafeu.onnx` (+ `.ref.txt`), `models/g2-b16s{1,2}.spec.json`; in `evaluations/artifacts/`:
`tiling_cell_rows_g2-b16s{1,2}.json`, `entity_native_margin_parity_g2-b16s{1,2}.json`,
`value_move_divergence_b87_b16_s0_s{1,2}.json`, `cache_build_incremental.json`,
`towers_a1_t19_s{1,2}_*` (Arena, `_rounds`, `_columns`, `_plate_points`, `_tiling`);
`evaluations/arena_trends.zweitmaschine_vor_b16.csv`; t19-Zeilen in `evaluations/arena_trends.csv`.

## 7. Laufzeiten (Planungsgroesse)

Cache-Bau mit Knopf ueber 2560 Dateien 667,8 s (Bloecke rund 208 s, Zusammenfuegen 459,4 s); Training Zellzeilen mit
fertigem Monolithen rund 48 s; Gleichheits-Pruefung rund 570 s je Seed; Arena t19 2246-2287 s je Seed (5,6-5,7 s je
Partie). Gesamt 02:19 bis etwa 04:20.

## 8. Hinweise des Nutzers an den Koordinator (2026-12-11, im Chat der zweiten Maschine)

Kein Verdikt; die folgenden Punkte hat der Nutzer im Chat gesetzt oder bestaetigt, sie sind vom Koordinator in die
Preregs zu uebernehmen.

1. **Erwartung an S1 und Kettenregel (par.4i-a).** Nutzer: *"warum sollte s1 nicht deutlich schlechter sein wenn es
   ein reiner nachahmer ist. das haben wir beim hauptspiel schon gesehen dass ein netz ohne suche einfach nur schwach
   ist."* Folge (Herleitung, nicht entschieden): S1 ist ein Nachahmer von S0 ohne Vorausschau; jede Abweichung waehlt
   eine Zelle, die S0 schlechter bewertet hat. Die Kettenregel (jede Stufe gegen die vorige, S2 startet erst nach
   bestandenem S1) koppelt die Kette an ein Geruest, das als Spieler nicht gebraucht wird. Zu entscheiden: S1 nur
   offline abnehmen (Treffer gegen S0, Einfrier-Pruefung, Paritaet, Gleichheit mit S0) und S2 direkt gegen S0 messen.
2. **SR5 ist nicht exakt (par.4i-c).** Nutzer: *"nur ist es nicht exakt. weil du hast noch bonuschips und dann gehen
   die die schritte aus"*. Exakt ist nur der Wert eines fertigen Abschlusses (Runde 5 endet die Partie); die WAHL ist
   es nur, solange weder `budget_exhausted` (20.000 Schritte) noch `cap_hit` (512 Abschluesse) greift. Mit
   Bonuschips waechst die Zahl der Abschluesse so, dass die Deckel reissen koennen (Haeufigkeit nicht gemessen).
3. **SR5 neu ausrichten.** Nutzer: *"ich würde mich in sr5 mehr darauf fokussieren. halte das in deinem bericht so
   fest"*, bezogen auf par.4i (Zeile 56): eine Minisuche, die jeden Abschluss mit der echten Endmargin bewertet, ohne
   Wertkopf. Vermerk fuer SR5: Schwerpunkt ist eine GEFUEHRTE Suche ueber das Tiling der Runde 5 (Netz-Prior ueber
   Zellen und, ab S3, Chips; Blattwert = echter Endstand), nicht die blinde Aufzaehlung. Die Aufzaehlung bleibt als
   Vergleichsarm. Schritt 1 sollte zusaetzlich messen: Anteil der Runde-5-Entscheide mit gerissenem Budget und den
   Endstand-Abstand zwischen gefundener Wahl und einer Wahl mit grossem Budget in diesen Faellen (Grundmenge eigene
   Tiling-Entscheide in Runde 5, Einheit Punkte Endstand). Voraussetzung fuer die Chip-Fuehrung ist S3.
4. **Regel bestaetigt (par.4i-c, Annahme Zeile 171-174).** Nutzer: *"das ist korrekt. das tiling ist unabhängig vom
   gegner"*. Der eigene Endstand genuegt als Blattwert fuer die Margin; die Annahme ist damit vom Nutzer bestaetigt.
5. **Tiebreak und Margin (geprueft 2026-12-11).** Nutzer: *"tiebreak geht über den startspielerstein"*. Regel
   `docs/engine_manual.md` Zeile 228-230 (Gleichstand gewinnt, wer den Stein in Runde 5 genommen hat); Code
   `engine/src/game.rs:744-750` (`first_player_next_round`), Test `game.rs:1962`. Im Margin-Ziel steckt der Tiebreak als
   +-1 nach `winner` (`engine/py/margin_dist.py:8-9`), nicht als die -2 des Steins (die stehen im Punktestand). Fuer SR5:
   der Stein wird im Drafting vergeben, beim Tiling der Runde 5 steht der Tiebreak also fest; der hoechste eigene
   Endstand maximiert Margin und Siegchance zugleich, ohne Sonderbehandlung im Blattwert.
6. **Bestand Runde-5-Tiling, Code gelesen 2026-12-11 (Stand `68a7bac`), auf Nachfrage des Nutzers.**
   `best_first_step_round5` (`engine/src/tiling_solver.rs:1317-1328`) maximiert `points + calculate_end_scoring(Brett
   nach dem Abschluss)`; die Wertungsplatten sind also drin (`scoring.rs:129-147`, alle aktiven `scoring_tile_ids`).
   Drei Befunde, die die Beschreibung in par.4i-c korrigieren bzw. ergaenzen:
   a. **Abrechnung nach `EndTiling`: nicht in der Wahl, aber fuer alle Kandidaten gleich (zuerst falsch als Luecke
      gemeldet, berichtigt nach Einwand des Nutzers).** `points` ist die Summe der Sofortpunkte der Platzierungen
      (`apply_step`, `tiling_solver.rs:177-193`); die Abrechnung (`game.rs:1521-1549`) steht in keinem Term. Sie
      ist im Tiling aber konstant: ob eine Reihe unplatzierbar ist, haengt nur an ihren eigenen Feldern
      (`round_end.rs:19-33`, `space_row = row_idx % 2`), im Tiling entstehen keine neuen Felder, die Nachbarreihe
      nimmt sie ihr nicht weg (`margin_booked.rs:54-61`, Test `booked_penalty_matches_settlement_over_random_games`).
      Strafleiste und Startspielerstein sind ebenfalls fuer alle Kandidaten gleich. Die Rangfolge aendert sich
      also nicht; Ausnahme nur bei greifender Untergrenze 0 (Herleitung, in Runde 5 praktisch bedeutungslos). Der
      Wertkopf bucht dieselbe Abrechnung sofort in `m_now` (`margin_booked.rs:1-18`, `159-168`).
   b. **Kandidatenmenge = die ERSTEN 400 Blaetter der Tiefensuche, nicht die besten 400.** `collect_tilings`
      (`tiling_solver.rs:981-1015`) bricht ab, sobald 400 Blaetter (`MAX_TILING_LEAVES`, Zeile 920) gefunden oder
      2.000 Knoten (`NODE_BUDGET`, Zeile 45) verbraucht sind; erst danach wird nach Punkten sortiert und dedupliziert
      (`top_k_tilings`, Zeile 1069-1089). Was ausserhalb liegt, haengt von der Aufzaehlungsreihenfolge ab, nicht von
      den Punkten.
   c. **Aufhoeren ist kein Kandidat.** Ein Blatt entsteht nur, wenn kein Schritt mehr moeglich ist (Zeile 995-1003);
      Chips werden also immer eingesetzt, wenn eine Reihe damit komplettierbar ist (`legal_steps`, Zeile 158-173).
   Fuer SR5 folgt: fuer die WAHL genuegen Platzierungspunkte plus Endwertung; soll der Blattwert als Margin
   ausgewiesen werden, kommt die (konstante) Abrechnung dazu.
