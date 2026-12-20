# Arbeitsanweisung: Diag-2 (Abweichkosten von Weg C) auf der zweiten Maschine

Vom Koordinator am 2026-12-20 geschrieben (Nutzer: *"können wir das auch auf der zweitmaschine fahren?"*).
**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist
`evaluations/PREREG_entity_deviation_excursion_benefit.md` par.10.4 (Diag-2) und par.10.4a (Vorab-Pruefung, Bau,
Aufruf); bei Widerspruch gilt die Prereg. Ablauf der Verbindung: `docs/tessa_remote_generation.md` Abschnitt 0.

## 1. Worum es geht

Eine reine Lese-Sonde ueber den Weg-C-Teil des g3-Korpus: `tools/probes/deviation_cost_distribution.py` liest die
Records der Klasse `policy` beider Erzeuger (g2-b90s1 und g2-b90s2), sucht je Partie die Abweichstelle (Feld
`deviation`, `rel` 0) und schreibt die Verteilung der Abweichkosten und die Margin-Wiederholung von par.3 in ein
JSON-Artefakt. Kein Wheel, keine Engine, keine GPU, kein Training, keine `MOSAIC_*`-Variablen; gebraucht werden nur
Python mit numpy und die Dateien aus Abschnitt 2.

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung und die Sonde enthaelt (Hash nennt der Nutzer). Vorspulen nur
   gezielt per `git merge --ff-only <commit>` aus der Freigabe der Hauptmaschine; vorher `git status --short` lesen.
   Bricht das Vorspulen an lokal geaenderten oder ungetrackten Dateien ab: nichts zuruecksetzen, nichts stashen,
   anhalten, melden. Laeuft drueben gerade ein Lauf, der seine Dateien neu liest: erst nach dessen Ende vorspulen.
2. **Korpus unter `data/`, Soll je Erzeuger (gezaehlt auf der Hauptmaschine 2026-12-20):**
   - `selfplay_g2-b90s1-policy_*.pkl`: 1.100 Dateien, zusammen 1.339.868.264 Byte. Liegt nur auf der
     Hauptmaschine; aus der Freigabe holen:
     `robocopy \\HAUPTMASCHINE\mosaic-AI\data data "selfplay_g2-b90s1-policy_*.pkl" /Z`
   - `selfplay_g2-b90s2-policy_*.pkl`: 1.100 Dateien, zusammen 1.329.085.369 Byte. Diese Klasse hat die zweite
     Maschine selbst erzeugt (`tools/chains/entity_g3_generation_remote.md` Abschnitt 4); liegt sie noch dort, nur
     zaehlen. Fehlt sie oder weicht die Summe ab: wie s1 aus der Freigabe holen.
   - Pruefung je Muster: `Get-ChildItem data -Filter <Muster> | Measure-Object Length -Sum` (Count und Sum).
     Weicht eine Zahl ab: anhalten, melden. Keine anderen Dateien dieser Muster unter `data/` (sonst liest die
     Sonde sie mit).
3. Unter `evaluations/artifacts/` darf noch kein `g3_deviation_cost_distribution.json` liegen; liegt eins: nicht
   ueberschreiben, melden.
4. Keine andere Last auf der Maschine waehrend des Laufs. Die Zahlen der Sonde haengen nicht an der Last (sie liest
   nur), die Laufzeit im Artefakt aber schon; laeuft trotzdem etwas daneben, in `--side-load` eintragen.

## 3. Lauf

Aus dem Repo-Wurzelverzeichnis, ohne Pipe und ohne Umleitung (die Sonde druckt alle 50 Dateien eine
Fortschrittszeile):

```
python -X utf8 -u tools/probes/deviation_cost_distribution.py --corpus "s1=data/selfplay_g2-b90s1-policy_*.pkl" --corpus "s2=data/selfplay_g2-b90s2-policy_*.pkl" --workers 8 --out evaluations/artifacts/g3_deviation_cost_distribution.json
```

`--workers 8` ist gesetzt, nicht gemessen; die Hauptmaschine hat im Probelauf mit 2 Prozessen 0,047 s je Partie
gebraucht (20 Dateien, gebremst, par.10.4a). Die Sonde schreibt Wanduhr, CPU-Zeit und Prozesszahl selbst ins
Artefakt.

Erwartet in der Startzeile: `Dateien 2200 {'s1': 1100, 's2': 1100}, Prozesse 8`. Am Ende druckt die Sonde
`counts`; Soll `games_seen` 22.000 (1.100 Dateien zu je 10 Partien je Erzeuger). Weicht das ab oder ist
`site_ok` deutlich kleiner als `games_seen`: nicht wiederholen, melden.

## 4. Ruecktransport und Bericht

Die Hauptmaschine holt das Artefakt selbst aus der Freigabe (Schreibzugriff von dort gibt es nicht):

```
robocopy \\ZWEITMASCHINE\mosaic-AI\evaluations\artifacts evaluations\artifacts g3_deviation_cost_distribution.json /Z
```

Bericht: Startzeile, Wanduhr, die gedruckten `counts`, jede Abweichung aus Abschnitt 2 oder 3. Nichts committen;
das Ergebnis registriert der Koordinator auf der Hauptmaschine (par.10.4a, Kopf, Zeile 2, Index).
