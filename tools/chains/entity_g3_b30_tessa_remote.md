# Arbeitsanweisung: g3-b30s2 gegen das EINGEFRORENE v35-b16 (t107) auf der zweiten Maschine

**Fassung 2 (2026-12-19), ersetzt Fassung 1** (t107 gegen `tessa_live` ueber `paired_gating`; dort gestartet und vom
Nutzer abgebrochen; Teilartefakte jener Fassung NICHT verwenden und NICHT zurueckmelden). Grund (Nutzer 2026-12-19):
*"unsere ausgangsbasis ist der frozen champ v35-b16. den muesstest eigentlich immer als referenz hernehmen"*.
**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle: `evaluations/PREREG_entity_net_tiling.md`
par.4i-h-11. Kette: `tools/chains/g3_b30_frozen_tessa_arena.ps1 -Seed 2`. Verbindung und Regeln wie in
`tools/chains/entity_g3_b20_arena_remote.md`: die Freigabe der HAUPTMASCHINE wird NUR gelesen, gerechnet und geschrieben
wird im lokalen Arbeitsordner der ZWEITMASCHINE; `player_profiles.json` nie anfassen; kein Commit; kein `git pull`. Alle
Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung: anhalten, nichts
reparieren, Log melden.

## 1. Worum es geht

Seite A = g3-b30s2 in-process auf dem installierten Wheel (nativ, S0-Tiling aus der Spec, Spec-Kopie mit
`single_pass_other_val` 0). Seite B = Artefakt `models/frozen_champions/v35-b16` mit EIGENEM Wheel (sha256 `cd8995bf...`)
und venv; sein Manifest deklariert seit 2026-12-19 das erweiterte Protokoll, der Worker entscheidet Drafting, Tiling und
Startsetzung selbst. 200 Seeds (20264201-20264400) je in beiden Sitzordnungen, 400 Sims beidseits, `frozen_referee_match`.
Seed 1 (t106) laeuft auf der HAUPTMASCHINE.

## 2. Vorbedingungen

1. **Stand holen** (kein `git pull`): `git status --short` lesen und melden, dann den Commit, der DIESE Fassung enthaelt
   (Hash nennt der Nutzer), aus der Freigabe holen und nur vorspulen: `git merge --ff-only <commit>`. Verweigert das:
   anhalten und melden; nichts verwerfen, nicht stashen, nicht zuruecksetzen.
2. **Wheel** wie in Fassung 1: neu bauen und installieren (`entity_g3_b20_arena_remote.md` Abschnitt 2, Schritt 2), dann
   `hv1_wega` (aus der Freigabe, ohne `venv/`) pruefen:

   ```
   python -X utf8 -u tools/verify_frozen_heuristic.py --artifact-dir models/frozen_heuristics/hv1_wega
   ```

   Gefordert GRUEN (1.756 Schritte). Ist das schon aus Fassung 1 geschehen und seitdem nichts an `engine/` geaendert
   (`git diff --stat <alter Stand> HEAD -- engine` leer), genuegt die Meldung des damaligen Ergebnisses.
3. **Tessa-Artefakt:** `models/frozen_champions/v35-b16/` muss lokal liegen mit `model.onnx`, `spec.json`,
   `golden_probe.json`, `manifest.json` (aus dem Commit, mit Feld `protokoll`) und dem Wheel
   `mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl`. Fehlen Modell oder Wheel: aus der Freigabe kopieren (NICHT `venv/`).
   Pruefsummen gegen `manifest.json` (`sha256`) und `wheel.sha256`. Fehlt `venv/`, anlegen:

   ```
   python -m venv models/frozen_champions/v35-b16/venv
   models/frozen_champions/v35-b16/venv/Scripts/python.exe -m pip install --no-deps models/frozen_champions/v35-b16/mosaic_rust-1.1.0-cp314-cp314-win_amd64.whl
   models/frozen_champions/v35-b16/venv/Scripts/python.exe -m pip install numpy
   ```

4. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette setzt `MOSAIC_ENTITY_NATIVE` 1 selbst).
5. **Ein CPU-Auftrag zur Zeit.**

## 3. Dateien, Pruefsummen (Seite A)

```
4f7a4449dea150f6e6baa5166110e10d7d95b2f2aed849a664e3fc8d6cb35324  models/alphazero_g3-b30s2_leafeu.onnx
9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1  models/g3-b30s2.spec.json
```

## 4. Lauf

Trockenlauf; in der Zeile muessen Tag t107, `--seeds 20264201..`, `--force-cross-era` und `g3_b30_frozen_tessa_specs`
stehen:

```
pwsh -NoProfile -File tools/chains/g3_b30_frozen_tessa_arena.ps1 -Seed 2 -DryRun
```

Dann im Terminal-Tab, mit Waechter auf `logs/g3_b30_frozen_tessa_s2.status`:

```
pwsh -NoProfile -File tools/chains/g3_b30_frozen_tessa_arena.ps1 -Seed 2 -Workers 8
```

Im Kopf der Ausgabe muessen stehen: `Golden-Selbsttest gruen: 10 Sonden, 0 Abweichungen` und `externe
Platzierung/Startsetzung: AN`. Steht dort `aus`, sofort anhalten und melden (dann fehlt das Feld `protokoll` im Manifest).

## 5. Rueckweg

Die Artefakte bleiben auf der ZWEITMASCHINE; die HAUPTMASCHINE liest sie ueber die Freigabe:
`evaluations/artifacts/g3_b30_frozen_tessa_t107_g3-b30s2_vs_v35-b16_frozen_s20264201.json` und `..._summary.json`, die
Spec-Kopie unter `evaluations/artifacts/g3_b30_frozen_tessa_specs/`, `logs/g3_b30_frozen_tessa_s2.status`. Vorher
Pruefsummenliste `evaluations/artifacts/g3_b30_frozen_tessa_t107.sha256` schreiben (Befehl wie
`entity_g3_h2_arena_remote.md` Abschnitt 5). Zurueckzumelden: hv1_wega-Drift, Ergebniszeile, `laufzeit`, GEBREMST ja/nein.

## 6. Laufzeit (HERLEITUNG, keine Messung)

Die Referee-Bauform ist langsamer als `paired_gating` (je Partie zwei Prozesse, serielles Protokoll). Auf der
HAUPTMASCHINE lief Tessa gegen Tessa mit 6 Prozessen rund 2,3 Partien je Minute (erste Minuten der Bruecke); fuer 400
Partien hier also grob 2-3 h.
