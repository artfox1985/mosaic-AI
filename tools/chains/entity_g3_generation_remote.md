# Arbeitsanweisung: Erzeugung g3 auf der zweiten Maschine (ENTWURF, NICHT AUSFUEHREN)

Entwurf des Koordinators vom 2026-12-11 (Nutzer: *"du kannst auch bereits beginnen den arbeitsauftrag fuer die
zweitmaschine zu schreiben"*). **Nicht ausfuehren, bevor der Nutzer ihn freigibt und alle Stellen "OFFEN" gefuellt
sind.** Quelle ist `evaluations/PREREG_entity_g3_window.md` par.13 (Fenster) und par.13.4 (Vorbedingungen); bei
Widerspruch gilt die Prereg.

Regeln wie in den frueheren Anweisungen: die Freigabe der Hauptmaschine wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Klon; `player_profiles.json` nie anfassen; kein Commit; waehrend der Erzeugung keine andere Last.
Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung:
anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Das g3-Fenster besteht aus 52.000 Partien mit voller Suche und Policy-Ziel (par.13.2, Aufteilung vom 2026-12-10):
g2-b87 40.000 (s1 / s2 je zur Haelfte; Wuerfel 4.000, normal 8.000, Ausflug 14.000, Weg C 14.000), g1-b58 8.000,
Tessa 4.000. Erzeuger sind `g2-b87s1` und `g2-b87s2`, jeder mit eigener Stauchung (Specs `models/g2-b90s1.spec.json`
/ `models/g2-b90s2.spec.json`).

- **Anteil dieser Maschine: OFFEN** (par.13.3 Nr. 3). Vorschlag des Koordinators: die Haelfte von `g2-b87s2`
  (20.000 Partien), die Hauptmaschine die von `g2-b87s1`; g1-b58 und Tessa nach Laufzeit.
- **Kosten: OFFEN.** Gemessen auf der Hauptmaschine (Smoke, je 100 Partien, 10 Threads): Erzeugungsform mit
  Einpass 5,95 s je Partie, mit zwei Paessen 11,99 s. Ob die Einpass-Ersparnis mit Sims aufgefuellt wird (`main`
  1.138 statt 565, dann rund so teuer wie zwei Paesse), entscheidet die Sims-Messung; auf dieser Maschine haengt
  es zudem an deren Kernen.

## 2. Vorbedingungen

1. **Git-Stand: OFFEN.** Der Klon braucht mindestens den Merge `e1008d37` (`NUM_ACTIONS` 451) und den Commit, der
   das g3-Erzeugungsrezept und diese Anweisung enthaelt (gibt es noch nicht). Vorspulen nur gezielt per
   `git merge --ff-only <commit>` aus der Freigabe der Hauptmaschine; vorher `git status --short` lesen. Bricht das
   Vorspulen an lokal geaenderten oder ungetrackten Dateien ab: nichts zuruecksetzen, nichts stashen, anhalten,
   melden (die Liste der lokalen Aenderungen drueben ist hier nicht bekannt).
2. **Wheel: OFFEN.** Das Wheel drueben (Stand laut letzter Meldung `f93cfbe4`) traegt weder `NUM_ACTIONS` 451 noch
   die Record-Felder `deviation`, `excursion_branch`, `excursion_branch_site`, `game_seed`, `search_seed`
   (`PREREG_entity_g3_window.md` par.13.1, Pflicht-Felder). Ob drueben neu gebaut oder das Wheel der Hauptmaschine
   per Pruefsumme uebernommen wird, ist Nutzer-Entscheid (Wheel-Tausch nur nach Absprache, danach Anker-Invarianz).
3. **Dateien aus der Freigabe kopieren (nicht im Repo), mit Pruefsumme: OFFEN.** Erzeuger-Export mit Such-Momenten
   (`alphazero_g2-b87s2_..._moments.onnx`, par.13.4 "Export mit Such-Momenten"; noch nicht exportiert), Referenz-
   Probedatei der Hauptmaschine fuer Abschnitt 3. Groessen und sha256 werden hier eingetragen, sobald es die Dateien
   gibt.
4. Es darf noch nichts mit dem Dateipraefix der g3-Klassen unter `data/` liegen (Namen: OFFEN, par.13.3 Nr. 4).
   Liegt etwas: nicht ueberschreiben, melden.
5. In der Shell duerfen keine `MOSAIC_*`-Variablen gesetzt sein (`Get-ChildItem Env:MOSAIC_*`); die Umgebung kommt
   aus dem Rezept.
6. Eigene Inferenz: beim Start muss `[entity_infer] nativer Pfad aktiv` erscheinen; fehlt die Zeile, melden, bevor
   die Erzeugung startet.

## 3. Reproduktions- und Feldpruefung VOR der Erzeugung

Wie `docs/tessa_remote_generation.md` Abschnitt 2.2: ein Probe-Chunk mit denselben Seeds wie die Referenz der
Hauptmaschine, dann `tools/probes/generator_repro_probe.py` gegen die Referenzdatei. GRUEN = identisch (ausgenommen
`game_id`, `state.log`, `state.dome_pool_view`). Zusaetzlich am Probe-Chunk ZAEHLEN, dass jedes Pflicht-Feld aus
par.13.1 in jedem Record steht, und die Sekunden je Partie aus dem Manifest ablesen. Befehle: OFFEN (Rezept,
Klasse, Seed der Referenz).

## 4. Erzeugung

Je Klasse ein Lauf, nacheinander, ohne Pipe, mit Fortschritt (`self_play.py --recipe <g3-Rezept> --class <Klasse>`).
Klassen, Seed-Bereiche und Partienzahlen: OFFEN (par.13.3 Nr. 3 und Nr. 4). Abbruch: nur den Rest nachziehen,
`--games <Rest>` und `--seed <Basis + Zahl der fertigen Chunks>`.

## 5. Ruecktransport und Bericht

Hashliste auf dieser Maschine wie `docs/tessa_remote_generation.md` Abschnitt 2.3 (Muster auf die g3-Praefixe
angepasst); abgeholt und verglichen wird auf der Hauptmaschine. Bericht: je Klasse Dateien, Partien, Zuege,
Sekunden je Partie aus den Manifesten, Ergebnis der Pruefung aus Abschnitt 3, jede Abweichung. Nichts committen.
