# Arbeitsanweisung: DAgger-Runde 1 auf der zweiten Maschine

**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle: `evaluations/PREREG_entity_net_tiling.md`
par.4i-h-4 (DAgger in Runden, Stoppregel 4 Prozentpunkte, Varianten A/B) und par.4i-h-3 (Lehrer g3-b18, Schueler
g3-b20). Nutzer 2026-12-16: *"dagger runde 1 kommt auf die zweitmaschine"*. Rezept: `models/entity_g3_dagger_r1.recipe.json`.
Verbindung und Regeln wie in `tools/chains/entity_g3_b20_arena_remote.md`: die Freigabe der HAUPTMASCHINE wird NUR
gelesen, gerechnet und geschrieben wird im lokalen Arbeitsordner der ZWEITMASCHINE; `player_profiles.json` nie anfassen;
kein Commit; kein `git pull`. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch
und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Der Schueler g3-b20sN (ohne die 92 Loeser-Eingaenge, S0 plus ST ueber `g3-b20sN-st.spec.json`) spielt Self-Play; der
Lehrer g3-b18sN (mit Loeser-Eingaengen, S0) sucht an jeder Drafting-Entscheidung mit 400 Sims mit und liefert dort das
Policy-Ziel (`label_source` "teacher"). Seed gegen Seed. Die Partien sind das Material fuer das Nachtraining A/B, das
danach auf der GPU der HAUPTMASCHINE laeuft (Start auf eigenes Nutzer-Wort, nicht Teil dieser Anweisung).

| Klasse | Partien | Seeds | Version (Dateinamen) |
| --- | --- | --- | --- |
| `smoke` | 40 | 20297800-20297839 | `g3-b20s1-dagger-r1-smoke` (Kostenmessung, kein Trainingsmaterial) |
| `s1` | 1.000 | 20298000-20298999 | `g3-b20s1-dagger-r1` |
| `s2` | 1.000 | 20299000-20299999 | `g3-b20s2-dagger-r1` |

Seeds am 2026-12-16 im Baum, in allen Zweigen und in `data/manifest_*` frei (gegrept). Threads 16 im Rezept.

## 2. Reihenfolge und Vorbedingungen

1. **Erst nach den vier Arena-Laeufen** aus `entity_g3_b20_arena_remote.md`, nie parallel dazu (beides CPU-Last).
2. **Stand, Wheel, Anker:** ist die Arena-Anweisung auf derselben Maschine vollstaendig abgearbeitet (Vorspulen,
   Wheel-Neubau, Anker-Drift GRUEN), reicht hier das Vorspulen auf den Commit, der DIESE Anweisung enthaelt (Hash nennt
   der Nutzer), per `git merge --ff-only <commit>` aus der Freigabe; vorher `git status --short` lesen und melden.
   Aendert der neue Stand etwas unter `engine/` (pruefen: `git diff --stat <alter Stand> HEAD -- engine`), dann Wheel neu
   bauen und Anker-Drift wiederholen wie dort (Abschnitt 2, Schritte 2 und 3). Danach pruefen:

   ```
   Test-Path models/entity_g3_dagger_r1.recipe.json, models/g3-b20s1-st.spec.json, models/g3-b20s2-st.spec.json
   ```

   Gefordert: dreimal `True`.
3. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (das Rezept setzt seine Umgebung selbst).

## 3. Dateien, Pruefsummen

Die Netze und die g3-b18-Specs liegen nach der Arena schon im Arbeitsordner (Pruefsummen dort, Abschnitt 3 der
Arena-Anweisung). Neu ueber Git kommen (SHA-256 auf der HAUPTMASCHINE am 2026-12-16 berechnet):

| Datei | SHA-256 |
| --- | --- |
| `models/entity_g3_dagger_r1.recipe.json` | `367b2398c78d045873f15d962d6d5b58a8b6cc14bc937f6e97bbefd908f889c8` |
| `models/g3-b20s1-st.spec.json` | `1429aae3e99b31b9e1979786d0006f5c98c2c16c71569e8294f12fc2b57b1cc5` |
| `models/g3-b20s2-st.spec.json` | `1429aae3e99b31b9e1979786d0006f5c98c2c16c71569e8294f12fc2b57b1cc5` |

Pruefbefehl (kurz, nicht neben einer Messung):

```
Get-FileHash models\entity_g3_dagger_r1.recipe.json, models\g3-b20s1-st.spec.json, models\g3-b20s2-st.spec.json | Format-Table Hash, Path
```

Liefert Git dort CRLF statt LF, weichen die Pruefsummen ab, ohne dass sich der Inhalt unterscheidet; dann den Inhalt
vergleichen (`git diff --quiet <commit> -- <datei>`) und melden, nicht deuten.

## 4. Laeufe

Je Lauf ein eigener Terminal-Tab, NACHEINANDER, ohne Pipe, ohne Umleitung, mit Waechter auf den Fortschritt im Tab:

```
python -X utf8 -u self_play.py --recipe models/entity_g3_dagger_r1.recipe.json --class smoke
python -X utf8 -u self_play.py --recipe models/entity_g3_dagger_r1.recipe.json --class s1
python -X utf8 -u self_play.py --recipe models/entity_g3_dagger_r1.recipe.json --class s2
```

Nach dem Smoke anhalten und melden: Wanduhr und s je Partie aus `data/manifest_g3-b20s1-dagger-r1-smoke_*.json`
(`laufzeit`), Anteil Records mit `label_source` "teacher". Die Laeufe `s1` und `s2` starten erst nach Rueckmeldung.

## 5. Rueckweg

Die Partien bleiben auf der ZWEITMASCHINE; die HAUPTMASCHINE holt sie ueber die Freigabe (nur Lesen dort). Vorher
schreibt die ZWEITMASCHINE je Version eine Pruefsummenliste in den Arbeitsordner:

```
Get-FileHash data\selfplay_g3-b20s1-dagger-r1_*.pkl | ForEach-Object { "$($_.Hash)  $(Split-Path $_.Path -Leaf)" } | Set-Content data\dagger_r1_s1.sha256
Get-FileHash data\selfplay_g3-b20s2-dagger-r1_*.pkl | ForEach-Object { "$($_.Hash)  $(Split-Path $_.Path -Leaf)" } | Set-Content data\dagger_r1_s2.sha256
```

Auf der HAUPTMASCHINE (aus dem Projektordner):

```
robocopy \\ZWEITMASCHINE\mosaic-AI\data data selfplay_g3-b20s1-dagger-r1_*.pkl selfplay_g3-b20s2-dagger-r1_*.pkl manifest_g3-b20s?-dagger-r1_*.json dagger_r1_s?.sha256 /XC /XN /XO
```

`/XC /XN /XO`: nichts Vorhandenes ueberschreiben. Danach die Pruefsummen neu rechnen und gegen `dagger_r1_sN.sha256`
vergleichen, Dateizahl je Version gleich 100 (1.000 Partien, `per_file` 10). Abweichung: nichts loeschen, melden.
Die Smoke-Dateien werden nicht geholt (Kostenmessung, kein Trainingsmaterial); ihr Manifest reicht als Beleg.

## 6. Laufzeit (HERLEITUNG, keine Messung)

- Gemessen auf der HAUPTMASCHINE (par.4i-h-3): 11,94 s je Partie bei 10 Threads, exklusiv, mit den Netzen g3-b14s1
  (Schueler) und g3-b01s1 (Lehrer); das sind andere Netze, dieselbe Bauform. Daraus fuer 2.000 Partien rund 6,6 h.
- Die ZWEITMASCHINE ist fuer diese Form NICHT gemessen. Arenen liefen dort schneller als auf der HAUPTMASCHINE
  (`docs/measured_runtimes.md`, t6/t7: 7,94-8,04 s je Partie), ein Faktor fuer Self-Play mit Lehrer laesst sich daraus
  nicht ableiten (andere Last: zwei Netze je Drafting-Zug, 16 statt 10 Threads). Deshalb der Smoke: 40 Partien x
  rund 12 s = rund 8 min (Herleitung); seine s je Partie mal 2.000 ist die Planungsgroesse fuer `s1` plus `s2`.
