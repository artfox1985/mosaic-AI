# Arbeitsanweisung: Diag-3 (Paar Hauptpartie und Ausflug) auf der zweiten Maschine

Vom Koordinator am 2026-12-20 geschrieben (Nutzer: *"Laptop-Anweisung"*). **Gestartet wird erst, wenn der Nutzer den
Auftrag freigibt; der Hauptlauf (Abschnitt 4) braucht eine eigene Freigabe** (Leseregel, siehe Abschnitt 1).
Quelle ist `evaluations/PREREG_entity_deviation_excursion_benefit.md` par.10.4 (Diag-3) und par.10.4c
(Vorab-Pruefung, Bau, Aufruf); bei Widerspruch gilt die Prereg. Ablauf der Verbindung:
`docs/tessa_remote_generation.md` Abschnitt 0. Form wie `tools/chains/entity_g3_diag2_remote.md`.

## 1. Worum es geht

Eine reine Lese-Sonde ueber die Klasse `excursion` des g3-Korpus: `tools/probes/excursion_pair_cost.py` paart
jeden Ausflug `<gid>_x1` mit seiner Hauptpartie `<gid>` und vergleicht den gemessenen Ausgang (Ausflug minus
Hauptpartie) mit dem Unterschied, den die Suche in der Abzweigstellung vorhergesagt hat. Kein Wheel, keine Engine,
keine GPU, kein Training, keine `MOSAIC_*`-Variablen; gebraucht werden Python mit numpy und die Dateien aus
Abschnitt 2.

Die Sonde ist gebaut, aber noch an keiner Datei gelaufen. Darum zuerst der Probelauf (Abschnitt 3), der die
Paarbildung prueft. Den Hauptlauf gibt der Nutzer frei, nachdem der Bericht des Probelaufs da ist und die
Leseregel von Diag-3 bestaetigt ist (Prereg par.10.5 "Weg zur Antwort" Nr. 5).

## 2. Vorbedingungen

1. **Git-Stand:** der Commit, der diese Anweisung und die Sonde enthaelt (Hash nennt der Nutzer). Vorspulen nur
   gezielt per `git merge --ff-only <commit>` aus der Freigabe der Hauptmaschine; vorher `git status --short` lesen.
   Bricht das Vorspulen an lokal geaenderten oder ungetrackten Dateien ab: nichts zuruecksetzen, nichts stashen,
   anhalten, melden. Laeuft drueben gerade ein Lauf, der seine Dateien neu liest: erst nach dessen Ende vorspulen.
2. **Korpus unter `data/`, Soll je Erzeuger (gezaehlt auf der Hauptmaschine 2026-12-20):**
   - `selfplay_g2-b90s1-excursion_*.pkl`: 701 Dateien, zusammen 679.355.490 Byte. Liegt nur auf der
     Hauptmaschine; aus der Freigabe holen:
     `robocopy \\HAUPTMASCHINE\mosaic-AI\data data "selfplay_g2-b90s1-excursion_*.pkl" /Z`
   - `selfplay_g2-b90s2-excursion_*.pkl`: 700 Dateien, zusammen 674.011.468 Byte. Diese Klasse hat die zweite
     Maschine selbst erzeugt (`tools/chains/entity_g3_generation_remote.md` Abschnitt 4); liegt sie noch dort, nur
     zaehlen. Fehlt sie oder weicht die Summe ab: wie s1 aus der Freigabe holen.
   - Pruefung je Muster: `Get-ChildItem data -Filter <Muster> | Measure-Object Length -Sum` (Count und Sum).
     Weicht eine Zahl ab: anhalten, melden. Keine anderen Dateien dieser Muster unter `data/`.
3. Die Specs `models/g2-b90s1.spec.json` und `models/g2-b90s2.spec.json` liegen im Repo (Rundenstauchung je
   Erzeuger); nichts zu kopieren.
4. Unter `evaluations/artifacts/` duerfen `g3_excursion_pair_cost_probe.json` und `g3_excursion_pair_cost.json`
   noch nicht liegen; liegt eins: nicht ueberschreiben, melden.
5. Keine andere Last auf der Maschine waehrend der Laeufe. Die Zahlen der Sonde haengen nicht an der Last, die
   Laufzeit im Artefakt aber schon; laeuft trotzdem etwas daneben, in `--side-load` eintragen.

## 3. Probelauf (jede 70. Datei, rund 20 Dateien)

Aus dem Repo-Wurzelverzeichnis, ohne Pipe und ohne Umleitung:

```
python -X utf8 -u tools/probes/excursion_pair_cost.py --corpus "s1=data/selfplay_g2-b90s1-excursion_*.pkl" --corpus "s2=data/selfplay_g2-b90s2-excursion_*.pkl" --spec "s1=models/g2-b90s1.spec.json" --spec "s2=models/g2-b90s2.spec.json" --every 70 --bootstrap 500 --workers 8 --out evaluations/artifacts/g3_excursion_pair_cost_probe.json
```

Erwartet in der Startzeile: `Dateien 21 {'s1': 11, 's2': 10}`, `k 0.25` und `ohne Spec []`. Die Sonde druckt am
Ende `counts` und `legal_equal_share`. Zu pruefen und zu melden (Sollwerte sind Erwartungen des Koordinators,
HERLEITUNG aus der Zaehlung in Prereg par.10.3, nicht gemessen):
- `pair_ok` deutlich ueber 0 (par.10.3: rund 5 Ausfluege je Datei);
- `excursion_without_main` 0 oder nahe 0 (eine Hauptpartie in einer Datei, die `--every` nicht gezogen hat,
  waere der einzige erwartete Grund);
- `pair_player_mismatch` 0, `legal_equal_share` 1,0 oder knapp darunter;
- `pair_deviation_equals_search`, `pair_no_main_q`, `main_site_without_excursion`: Zahl melden, ohne Soll.

Bricht die Sonde ab oder weicht ein Punkt ab: nicht reparieren, nicht wiederholen, mit der vollen Ausgabe melden.

## 4. Hauptlauf (erst nach Freigabe durch den Nutzer)

```
python -X utf8 -u tools/probes/excursion_pair_cost.py --corpus "s1=data/selfplay_g2-b90s1-excursion_*.pkl" --corpus "s2=data/selfplay_g2-b90s2-excursion_*.pkl" --spec "s1=models/g2-b90s1.spec.json" --spec "s2=models/g2-b90s2.spec.json" --workers 8 --out evaluations/artifacts/g3_excursion_pair_cost.json
```

Erwartet: `Dateien 1401 {'s1': 701, 's2': 700}`. Laufzeit ungemessen; Diag-2 hat auf dieser Maschine fuer 2.200
Dateien 260 s gebraucht (Prereg par.10.4b), diese Sonde liest 1.401 Dateien.

## 5. Ruecktransport und Bericht

Die Hauptmaschine holt die Artefakte selbst aus der Freigabe (Schreibzugriff von dort gibt es nicht):

```
robocopy \\ZWEITMASCHINE\mosaic-AI\evaluations\artifacts evaluations\artifacts g3_excursion_pair_cost_probe.json g3_excursion_pair_cost.json /Z
```

Bericht je Lauf: Startzeile, Wanduhr, die gedruckten `counts` und `legal_equal_share`, jede Abweichung aus
Abschnitt 2 bis 4. Nichts committen; das Ergebnis registriert der Koordinator auf der Hauptmaschine.
