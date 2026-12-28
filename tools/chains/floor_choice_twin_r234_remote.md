# Arbeitsanweisung: Zwillings-Sonde der Strafzuege, Runde 2 bis 4 (zweite Maschine)

Quelle: `evaluations/PREREG_floor_choice_twin_probe.md` par.8; bei Widerspruch gilt die Prereg. Verbindung: `docs/additional_machine.md`
Abschnitt 0, Weg A (Platzhalter HAUPTMASCHINE). Kein Commit, kein Push, `player_profiles.json` nicht anfassen. Bei jeder Abweichung:
anhalten, nichts reparieren, melden. Das Ergebnis wird dort NICHT gedeutet und nicht registriert; das Urteil nach par.8c faellt auf der
Hauptmaschine.

## 1. Umfang

Ein CPU-Lauf, keine Grafikkarte, kein Training, kein Wheel-Bau. Die Sonde spielt die 800 Partien der Arenen t164 und t168 nach, findet die
2.043 Stellungen aus Runde 2 bis 4, in denen der Champion einen Strafzug gewaehlt hat, und spielt jede zweimal bis zum Partieende aus
(gespielter Zug gegen billigste Alternative, dieselbe verdeckte Welt): 4.086 Ausspielungen.

Aufwand: rund 52 CPU-Stunden (HERLEITUNG: 914 CPU-Sekunden fuer 10 Stellungen im Probelauf auf der Hauptmaschine, 6 Prozesse; unter
starker Nebenlast brauchten dieselben 10 Stellungen 1.758 CPU-Sekunden). Mit 10 Prozessen waeren das grob 5 bis 6 Stunden, wenn die Kerne
gleich schnell sind (nicht gemessen). Davor laeuft das Nachspielen, auf der Hauptmaschine 420 s mit 6 Prozessen.

Der Lauf ist unterbrechbar: jede fertige Stellung steht sofort im Zeilenprotokoll, derselbe Befehl mit `--resume` setzt fort.

**Neben anderen Laeufen:** ein Training auf der Grafikkarte daneben ist erlaubt. Laeuft eine Arena oder eine Erzeugung, erst danach starten.
Die Zuege der Sonde haengen nicht an der Wanduhr (Suche nach Sims, Runde-5-Loeser aus); Nebenlast kostet nur Laufzeit und gehoert in den
Bericht.

## 2. Vorbereitung

1. **Git-Stand:** `git status --short` lesen; `evaluations/arena_trends.csv` darf lokal geaendert sein und bleibt so. Dann

   ```
   git fetch \\HAUPTMASCHINE\mosaic-AI main
   git merge --ff-only FETCH_HEAD
   ```

   Soll danach: `python -X utf8 tools/probes/floor_choice_twin_probe.py --help` nennt die Option `--check-against`.
2. **Dateien holen**, 4 Dateien, je per sha256 geprueft (Champion-Netz, die beiden Arena-Artefakte, die Vergleichsreferenz):

   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part fetch -FileTable data/floor_choice_twin_r234_remote_transfer.sha256 -Source \\HAUPTMASCHINE\mosaic-AI
   ```

   Soll: letzte Zeile `=== 4 Dateien, ... Abweichung 0`.
3. **Wheel**, nicht neu bauen:

   ```
   python -c "import json,mosaic_rust as m;print(m.version(), json.loads(m.engine_config_json())['contract_hash'])"
   ```

   Soll: `2.0.0 a1741081e1b02a96`. Ob dieses Wheel so sucht wie das der Hauptmaschine, entscheidet der Vergleichslauf in Abschnitt 3. Auf der
   Hauptmaschine lieferten zwei Wheels dieser Version dieselben Zeilen: der Bau vom 2026-12-28 und das eingefrorene Champion-Wheel
   (`models/frozen_champions/g4-b20s2/wheel.sha256`).

## 3. Vergleichslauf (Pflicht vor dem Start)

Zehn Stellungen aus t164, dieselben wie auf der Hauptmaschine, Zeile fuer Zeile verglichen (alles ausser den Zeitfeldern). `--workers` nach
`docs/additional_machine.md` Abschnitt 0a setzen: jeder Prozess rechnet mit einem Thread, Richtwert ist die Zahl der physischen Kerne.

```
python -X utf8 -u tools/probes/floor_choice_twin_probe.py --artifact evaluations/artifacts/g4_promotion_t164_p2_g4-b20s2-env00_vs_g3-b31s1_s20261510_fixed200.json --focus-side g4-b20s2-env00 --rounds 2,3,4 --rank visits --worlds 1 --workers 10 --limit-positions 10 --out evaluations/artifacts/floor_choice_twin_probe_r234_check.json --check-against evaluations/artifacts/floor_choice_twin_probe_r234_reference.json.rows.jsonl
```

Soll: letzte Zeile `Vergleich mit der Referenz: GRUEN, 10 Zeilen, 10 in der Referenz, 0 Abweichungen`, keine Zeile mit `FEHLER`.

**ROT oder FEHLER: nicht starten.** Die Ausgabe (welche Stellung, welche Felder) und die Wheel-Zeile aus Abschnitt 2 melden. Kein anderes
Wheel einspielen, nichts neu bauen.

Aus der Laufzeit dieses Laufs die Dauer des Hauptlaufs schaetzen (Sekunden je Ausspielung mal 4.086, geteilt durch die Prozesszahl) und
im Bericht nennen.

## 4. Start

Ein Terminal, aus dem Klon, ohne Pipe und ohne Umleitung; `--workers` wie im Vergleichslauf:

```
python -X utf8 -u tools/probes/floor_choice_twin_probe.py --artifact evaluations/artifacts/g4_promotion_t164_p2_g4-b20s2-env00_vs_g3-b31s1_s20261510_fixed200.json --artifact evaluations/artifacts/g4_s6_t168_p2_g4-b20s2-env00_vs_g4-b20s2-env05_s20261512_fixed200.json --focus-side g4-b20s2-env00 --rounds 2,3,4 --rank visits --worlds 1 --workers 10 --out evaluations/artifacts/floor_choice_twin_probe_g4_champion_r234.json
```

**In den ersten Zeilen pruefen**, je Arena nach dem Nachspielen:

- t164: `394 von 400 Partien vollstaendig`, Stellungen `floor` 621 und `start_stone` 399;
- t168 (kommt erst, wenn t164 ausgespielt ist): `396 von 400 Partien vollstaendig`, Stellungen `floor` 641 und `start_stone` 382.

Andere Zahlen: anhalten, melden.

Fortschritt: eine Zeile je 10 Stellungen (`.../1020 Stellungen ausgespielt` fuer t164, dann `.../1023` fuer t168); der Stand steht auch als
Zeilenzahl in `evaluations/artifacts/floor_choice_twin_probe_g4_champion_r234.json.rows.jsonl`. Das Artefakt selbst entsteht erst am Ende.

- **Abbruch oder Unterbrechung:** denselben Befehl mit `--resume` am Ende starten (ohne `--resume` wird das Zeilenprotokoll ueberschrieben).
  Die Zahl der Fortsetzungen gehoert in den Bericht; `laufzeit.wanduhr_s` im Artefakt zaehlt dann nur den letzten Abschnitt.
- **Zeilen `FEHLER Partie ... Zug ...`:** weiterlaufen lassen, im Bericht zaehlen und woertlich nennen.
- Laptop: am Netzteil, Standby und Ruhezustand aus.

## 5. Ruecktransport

Die Hauptmaschine holt selbst ab. Erst die Pruefsummen:

```
Get-FileHash evaluations\artifacts\floor_choice_twin_probe_g4_champion_r234.json*, evaluations\artifacts\floor_choice_twin_probe_r234_check.json* | Select-Object Hash, Path | Export-Csv evaluations\artifacts\hashes_floor_choice_twin_r234.csv -NoTypeInformation
```

Als LETZTES den Bericht `evaluations\artifacts\report_floor_choice_twin_r234.md` schreiben: Ergebnis des Vergleichslaufs, Wheel-Zeile,
Prozesszahl, Wanduhr je Abschnitt, Zahl der Fortsetzungen, Nebenlast oder Akkubetrieb, Zahl der `FEHLER`-Zeilen, jede Abweichung. Keine
Deutung der Zahlen.
