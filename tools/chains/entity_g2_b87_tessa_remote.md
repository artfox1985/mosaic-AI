# Arbeitsauftrag zweite Maschine: g2-b87 gegen Tessa und gegen g1-b58

Auftrag der Hauptsitzung vom 2026-12-10 (Nutzer: *"wir werden g2-b87 gegen tessa auf der zweitmaschine messen
lassen"*). Anlass: `tools/chains/entity_gap_report_g2.md` Abschnitt 1 und 7. g2-b28 liegt gegen `tessa_live` bei
+2,69 Punkten je Partie (z 3,81, 80 Bloecke), g2-b87 liegt +1,62 ueber g2-b28 (z 3,34, 120 Bloecke), ist aber nie
gegen Tessa gelaufen. Reine Messung wie `tools/chains/entity_g2_b28_tessa_report.md`; fuer diesen Vergleich ist
keine Prereg-Leseregel registriert, die Fortschrittsmarke und die Regeln "eingeholt" / "geschlagen" stehen in
`evaluations/PREREG_entity_search_generations.md` par.7.

**Diese Anweisung aus der Freigabe der Hauptmaschine lesen**, nicht aus dem lokalen Klon. Die Freigabe wird NUR
gelesen; gerechnet und geschrieben wird ausschliesslich im lokalen Klon. Kein Commit, kein Push, kein Bau, kein
Training.

## 1. Vorbedingungen

- **Git-Stand und Wheel NICHT aendern.** Es gilt der Stand, mit dem die Arena g2-b28 gegen Tessa am 2026-12-10
  lief (dieselben Werkzeuge, dasselbe Wheel). Ist seitdem etwas vorgespult oder neu gebaut worden: nicht starten,
  melden.
- Lokal muessen liegen (alle seit t17 / t18 bzw. der Arena g2-b28 gegen Tessa vorhanden; nur pruefen, nichts
  holen, nichts ueberschreiben), je Seed N = 1, 2:
  `models/alphazero_g2-b87sN_leafeu.onnx`, `models/g2-b87sN.spec.json`,
  `evaluations/artifacts/entity_native_margin_parity_g2-b87sN.json` (`bestanden` true), dazu
  `models/alphazero_v35-b16_brierbest.onnx` und `models/v35-b16_brierbest.spec.json`.
- `models/g2-b87sN.spec.json` muss bytegleich zu `models/g2-b28sN.spec.json` sein (`Get-FileHash`, SHA256); auf der
  Hauptmaschine fuer Seed 1 und 2 geprueft (gleich).
- Keine andere Rechenlast waehrend der Arena.

## 2. Arena

Seite A = g2-b87sN, Seite B = `tessa_live`, wie bei g2-b28: 400 Sims je Seite, c_puct 1,5, Blockgroesse 5, 200
Paare fester Laenge (SPRT nur mitgeschrieben), native Entity-Inferenz, 14 Threads. Arena-Seeds 20268713 (Seed 1),
20268723 (Seed 2); ein dritter Seed hiesse 20268733. Auf der Hauptmaschine in `tools/`, `docs/`, `evaluations/*.md` und den
Artefaktnamen als frei geprueft, lokal vor dem Start noch einmal greppen.

**Die Befehlszeile der Arena g2-b28 gegen Tessa ist die Vorlage.** Weicht sie in einem Schalter von der unten
ab (zum Beispiel `--board-calls`), gilt die von damals; die Abweichung im Bericht nennen. Je Seed nacheinander, im
Terminal-Tab, ohne Pipe und ohne Umleitung (hier fuer Seed 1; fuer Seed 2 nur `s1` -> `s2` und den
Arena-Seed tauschen):

```
$env:MOSAIC_ENTITY_NATIVE = "1"
python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_g2-b87s1_leafeu.onnx --model-b models/alphazero_v35-b16_brierbest.onnx --name-a g2-b87s1 --name-b tessa_live --spec-a models/g2-b87s1.spec.json --spec-b models/v35-b16_brierbest.spec.json --max-pairs 200 --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed 20268713 --threads 14 --board-calls sequential --log-games --no-promote-winner --out evaluations/artifacts/paired_g2-b87s1_vs_tessa_live_s20268713_fixed200.json
python -X utf8 tools/probes/arena_round_breakdown.py evaluations/artifacts/paired_g2-b87s1_vs_tessa_live_s20268713_fixed200.json --out evaluations/artifacts/arena_rounds_tessa_g2-b87s1_s20268713_fixed200.json
python -X utf8 -u tools/probes/arena_column_probe.py --artifact evaluations/artifacts/paired_g2-b87s1_vs_tessa_live_s20268713_fixed200.json --out evaluations/artifacts/arena_columns_tessa_g2-b87s1_s20268713_fixed200.json
python -X utf8 -u tools/plate_points_from_arena.py evaluations/artifacts/paired_g2-b87s1_vs_tessa_live_s20268713_fixed200.json --block 5 --out evaluations/artifacts/plate_points_tessa_g2-b87s1_s20268713_fixed200.json
```

Geprueft am 2026-12-10 (Verbindungssitzung): die Arena g2-b28 gegen Tessa lief mit `sequential`, ihr Artefakt traegt
kein Feld `laufzeit.board_calls` (das Feld steht nur bei `parallel`, `tools/paired_gating.py` Modul-Docstring); die
Zeile oben entspricht ihr also. `paired_gating.py`, die drei Auswertungswerkzeuge und
`entity_g2_progress_arena.ps1` sind zwischen dem Klon-Stand `be26f1cb` und der Hauptmaschine unveraendert. Auf
dieser Maschine lagen alle Dateien aus Abschnitt 1 vor, beide Specs bytegleich zu g2-b28sN; es fehlte nur
`models/alphazero_g1-b58_leafeu.onnx.ref.txt` (fuer 2b holen, siehe dort; die Kette selbst prueft sie nicht).

Liegt ein Artefakt schon: nicht ueberschreiben, melden. Bricht ein Lauf ab: Meldung woertlich festhalten, nicht
improvisieren; ein Zwischenstand `.partial.json` darf mit `--resume` fortgesetzt werden. Erwartete Dauer nach der
Arena g2-b28 gegen Tessa: rund 3.200 s je Seed (8,0 s je Partie).

**Nur Seed 1 und 2** (Nutzer 2026-12-10: *"2 seeds, dritter nur wenn es nicht klar ist"*). Ob es klar ist,
entscheidet die Hauptsitzung nach dem Bericht; einen dritten Seed (g2-b87s3, Arena-Seed 20268733) NUR auf neue
Anweisung fahren.

## 2b. Fortschritts-Lauf g2-b87 gegen den Erzeuger g1-b58 (ergaenzt 2026-12-10, Nutzer: *"g2-b87 spielt gegen tessa und g1-b58"*)

NACH den Tessa-Arenen, nichts daneben. Registrierte Bauform: `evaluations/PREREG_entity_g2_window.md` par.9
("Fortschritt": 200 Paare fester Laenge je Seed, Referenz g1-b58 auf Seite A, Kandidat auf Seite B, jede Seite mit
ihrer Spec, @400, Blockgroesse 5, Arena-Seed 20263101, nativ, 14 Threads, `sequential`). So ist g2-b28 gegen g1-b58
gelaufen (gepoolt +4,33 Punkte je Partie, KI +3,20 bis +5,46, 80 Bloecke); derselbe Arena-Seed ist Absicht. Die
Kette nimmt nur Seed 1 und 2 an, Seed 3 laeuft hier nicht.

- Lokal muessen liegen: `tools/chains/entity_g2_progress_arena.ps1` (auf der Hauptmaschine zuletzt geaendert in `738acf6b`;
  fehlt sie lokal: NICHT vorspulen, melden), `models/alphazero_g1-b58_leafeu.onnx` mit `.ref.txt` und
  `models/g1-b58.spec.json`. Die g1-b58-Dateien, falls sie lokal fehlen, aus der Freigabe holen (gleicher
  relativer Pfad, nur lesen, `Get-FileHash` SHA256 gegen die Quelle, nichts ueberschreiben).
- Lauf, im Terminal-Tab, ohne Pipe und ohne Umleitung:

```
& .\tools\chains\entity_g2_progress_arena.ps1 -Candidates g2-b87s1,g2-b87s2
```

- Artefakte: `evaluations/artifacts/progress_g1-b58_vs_g2-b87sN_s20263101_fixed200.json` und
  `progress_g2-b87sN_{rounds,columns,plate_points}.json`. Erwartete Dauer: nicht gemessen fuer diese Paarung auf
  dieser Maschine (Einzelnetz gegen Einzelnetz nativ zuletzt 5,7 bis 8,0 s je Partie).
- Leseregel (steht fest, nicht hier entscheiden): gepoolte Margin Kandidat minus g1-b58 auf Blockebene ueber beide
  Seeds; Fortschritt, wenn die untere Grenze des 95-%-KI ueber 0 liegt.
- Im Bericht (Abschnitt 3) als eigener Teil: je Seed und gepoolt Siege, Margin, SE, z, KI 95 %; Netto je Runde;
  die sechs Standard-Kennzahlen; Laufzeit. Zum Abholen zusaetzlich alle Dateien mit `progress_` und `g2-b87`.

## 3. Bericht

In eine NEUE Datei `tools/chains/entity_g2_b87_tessa_report.md`, Aufbau wie
`tools/chains/entity_g2_b28_tessa_report.md`:

- Spec-Vergleich je Seed (gleich ja / nein), tatsaechlich gefahrene Befehlszeile.
- Je Seed und gepoolt, auf Blockebene (40 Bloecke je Seed): Siege, Margin g2-b87 minus Tessa in Punkten je
  Partie, SE, z, KI 95 %; **zusaetzlich der Block-z der Siegquote** (je Block Siege von g2-b87 durch 10 minus 0,5;
  Mittel durch Standardfehler). Den verlangt die Regel "geschlagen", und er fehlte im Bericht zu g2-b28 (dort
  nachgerechnet: 1,93 / 3,02 / gepoolt 3,25).
- Netto je Runde R1 bis R5 und Endwertung, Vorzeichen g2-b87 minus Tessa (das Runden-Werkzeug druckt B minus A,
  also umdrehen und das dazuschreiben).
- Die sechs Standard-Kennzahlen je Seite: Reihenfuellung und volle Reihen, lange Reihen begonnen / vollendet,
  volle Spalten / max. Hoehe / >= 4 / >= 3, Strafleiste gesamt, eigene Punkte, Margin; Plattenpunkte je Kriterium
  gepaart mit KI.
- Laufzeit je Seed aus dem `laufzeit`-Block (Wanduhr, CPU, Threads, s je Partie), Nebenlast ja / nein (unter
  Nebenlast als GEBREMST markieren).

Nichts entscheiden und nichts in `tools/elo_tracker.py` eintragen. Zum Abholen liegen danach unter
`evaluations/artifacts/` alle Dateien mit `g2-b87s` und `tessa` im Namen sowie der Bericht.

Danach STOPP. Kein weiterer Lauf ohne neue Anweisung der Hauptsitzung.
