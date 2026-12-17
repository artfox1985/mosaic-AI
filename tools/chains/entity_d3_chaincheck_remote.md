# Arbeitsanweisung: Ketten-Pruefung D3 (Erzeugung) auf der zweiten Maschine

**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt, und erst NACH H1 (t95/t96).** Quelle:
`evaluations/PREREG_entity_net_tiling.md` par.4i-h-5, Abschnitt "Ketten-Pruefung" (Nutzer 2026-12-17: *"plan das ein"*).
Kette: `tools/chains/entity_d3_chaincheck.ps1`. Verbindung und Regeln wie in `tools/chains/entity_g3_b20_arena_remote.md`:
die Freigabe der HAUPTMASCHINE wird NUR gelesen, gerechnet und geschrieben wird im lokalen Arbeitsordner der
ZWEITMASCHINE; `player_profiles.json` nie anfassen; kein Commit; kein `git pull`. Alle Laeufe im Terminal-Tab, ohne
Pipe, ohne Umleitung, mit Waechter auf die Status-Datei. **Self-Play laeuft EXKLUSIV:** daneben keine Arena, kein Build,
keine Sonde. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Das D3-Gesamtnetz `g3-b24sN_t1rb` (Netz mit Tiling-Modul) spielt Self-Play gegen sich selbst, Suche wie in der D3-Arena
t93/t94 (@400, Wahl des Tiling-Abschlusses ueber den Netzwert S0, Spec-Kopie von g3-b18sN mit `single_pass_other_val` 0,
darin `r5_net_solver` 0), ohne Root-Noise. Aus den Partien misst die HAUPTMASCHINE danach, ob das Modul auf SEINEN eigenen
Stellungen denselben Abschluss waehlt wie der Lehrer g3-b18sN (Sonde `tools/probes/tiling_module_fidelity.py`, Option
`--s0-file-list`). Hier laeuft nur die Erzeugung.

| Lauf | Befehl | Partien | Basis-Seed | Version (Dateinamen) | Status-Datei |
| --- | --- | --- | --- | --- | --- |
| Trockenlauf s1 | `-Seed 1 -Smoke` | 2 | 20261841 | `g3-b24s1_t1rb-chaincheck-smoke` | `logs/d3_chaincheck_s1.status` |
| Seed 1 | `-Seed 1` | 130 | 20261741 | `g3-b24s1_t1rb-chaincheck` | `logs/d3_chaincheck_s1.status` |
| Seed 2 | `-Seed 2` | 130 | 20261742 | `g3-b24s2_t1rb-chaincheck` | `logs/d3_chaincheck_s2.status` |

Die Versionen tauchen in keinem Fenster und keiner Liste auf (Muster der Fenster- und DAgger-Listen treffen sie nicht).

## 2. Vorbedingungen

1. **Stand holen** (kein `git pull`): `git status --short` lesen und melden, dann den Commit, der DIESE Anweisung enthaelt
   (Hash nennt der Nutzer), aus der Freigabe holen und nur vorspulen: `git merge --ff-only <commit>`. Danach:

   ```
   Test-Path tools/chains/entity_d3_chaincheck.ps1
   ```

   Gefordert: `True`. Verweigert `git merge --ff-only`: anhalten und melden; lokale Aenderungen NICHT verwerfen, nicht
   stashen, nicht zuruecksetzen.
2. **Wheel:** `git diff --stat <Stand vor dem Vorspulen> HEAD -- engine` lesen und als Pruefzeile in den Bericht. Ist die
   Ausgabe NICHT leer (ERWARTETER Fall: seit `d6fc7544` ist `engine/` geaendert, unter anderem der Champion-Bau
   `12d0859d`), Wheel aus dem vorgespulten Stand neu bauen und die Anker-Drift pruefen, genau wie in
   `entity_g3_b20_arena_remote.md` Abschnitt 2, Schritte 2 und 3; ROT = anhalten und melden. Ein Wheel mit dem S3-Umbau
   kann dabei nicht entstehen (S3 ist nicht committet). Den vorgespulten Commit-Hash melden: dieses Wheel ist zugleich
   die Basis fuer Teil A des S3-Vergleichs (`entity_s3_wheel_compare_remote.md`). Ist die Ausgabe leer, bleibt das Wheel
   der H1-Laeufe.
3. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1 selbst).

## 3. Dateien aus der Freigabe holen, Pruefsummen vergleichen

Aus `\\HAUPTMASCHINE\mosaic-AI\models` nach `models\` im Arbeitsordner (`robocopy <Quelle> models <Dateiname>`). Die
Specs von g3-b18sN liegen seit H1 schon dort. SHA-256, auf der HAUPTMASCHINE am 2026-12-17 berechnet:

| Datei (unter `models/`) | SHA-256 |
| --- | --- |
| `alphazero_g3-b24s1_t1rb_leafeu.onnx` | `69675eada58b7f18c4544b82a2293686f949909d2aac9c1593ef654195e136e8` |
| `alphazero_g3-b24s2_t1rb_leafeu.onnx` | `02db793ec58983f59cd01b5d9cff2f929e3cb2aba1c9fb19d0b4c0356ef2000d` |
| `g3-b18s1.spec.json` | `9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1` |
| `g3-b18s2.spec.json` | `9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1` |

```
Get-FileHash models\alphazero_g3-b24s1_t1rb_leafeu.onnx, models\alphazero_g3-b24s2_t1rb_leafeu.onnx, models\g3-b18s1.spec.json, models\g3-b18s2.spec.json | Format-Table Hash, Path
```

Abweichung: anhalten.

## 4. Laeufe

1. **Trockenlauf** (Befehl lesen, schreibt nichts):

   ```
   pwsh -NoProfile -File tools/chains/entity_d3_chaincheck.ps1 -Seed 1 -Smoke -DryRun
   ```

2. **Probe mit 2 Partien**, im Terminal-Tab:

   ```
   pwsh -NoProfile -File tools/chains/entity_d3_chaincheck.ps1 -Seed 1 -Smoke
   ```

   Danach aus dem Log melden (wortwoertlich kopieren): die Startzeile `Starte Netz-Self-Play` und JEDE Zeile
   `[entity_infer] nativer Pfad aktiv: ...`. Gefordert: `flach=828` (Netz ohne Loeser-Eingaben). Dazu die erzeugte
   Datei `data/selfplay_g3-b24s1_t1rb-chaincheck-smoke_*.pkl` (Name) und das Manifest `data/manifest_g3-b24s1_t1rb-chaincheck-smoke_*.json`.
   **Weiter erst nach Wort der Hauptmaschine** (dort wird geprueft, ob das Gesamtnetz geladen wurde und kein Loeser
   gerechnet hat).
3. **Seed 1 und Seed 2**, NACHEINANDER, je im Terminal-Tab:

   ```
   pwsh -NoProfile -File tools/chains/entity_d3_chaincheck.ps1 -Seed 1
   ```

   ```
   pwsh -NoProfile -File tools/chains/entity_d3_chaincheck.ps1 -Seed 2
   ```

Die Kette bricht mit Code 2 ab, wenn Dateien derselben Version schon liegen oder ein anderer Lauf aktiv ist; dann nichts
loeschen, melden.

## 5. Rueckweg

Die Partien bleiben auf der ZWEITMASCHINE; die HAUPTMASCHINE kopiert sie ueber die Freigabe `\\ZWEITMASCHINE\mosaic-AI`.
Zurueckzumelden: je Seed die Liste der Dateien mit SHA-256 (im Arbeitsordner):

```
Get-ChildItem data -Filter "selfplay_g3-b24s*_t1rb-chaincheck_*.pkl" | Get-FileHash | Format-Table Hash, Path
```

dazu die Manifeste `data/manifest_g3-b24sN_t1rb-chaincheck_*.json` (enthalten `laufzeit`), die Status-Dateien und das
Verzeichnis `evaluations/artifacts/d3_chaincheck_specs/`. Laufzeit als GEBREMST melden, falls doch etwas daneben lief.

## 6. Laufzeit (HERLEITUNG, keine Messung)

Aus t93: 5.717,7 s fuer 400 Partien bei 14 Threads auf der HAUPTMASCHINE, also grob 30 min je Seed fuer 130 Partien;
die ZWEITMASCHINE hat die staerkere CPU, ungemessen.
