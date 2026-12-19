# Arbeitsanweisung: g3-b30s2 gegen Tessa auf dem Weg-A-Wheel (t107) auf der zweiten Maschine

**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle: `evaluations/PREREG_entity_net_tiling.md`
par.4i-h-11 (Bruecke ueber Weg A; Nutzer 2026-12-19: *"danach brauchen wir also noch tessa mit weg-a gegen g3-b30"*,
*"beide seeds. ist ja eine kante"*). Kette: `tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b30 -Seed 2`.
Verbindung und Regeln wie in `tools/chains/entity_g3_b20_arena_remote.md`: die Freigabe der HAUPTMASCHINE wird NUR
gelesen, gerechnet und geschrieben wird im lokalen Arbeitsordner der ZWEITMASCHINE; `player_profiles.json` nie anfassen;
kein Commit; kein `git pull`. Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch
und jeder Abweichung: anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Seite A = g3-b30s2 (ohne Loeser-Eingaben, Reihen-Info; Spec-Kopie mit `single_pass_other_val` 0), Seite B = Tessa
(`alphazero_v35-b16_brierbest.onnx`, eigene Spec), 200 Paare fester Laenge @400, c_puct 1,5, Block 5, nativ, Aufbau wie
t97. Seed 1 (t106) laeuft auf der HAUPTMASCHINE nach der Bruecken-Kante; hier NUR Seed 2.

| Lauf | Befehl | Tag | Arena-Seed | Status-Datei |
| --- | --- | --- | --- | --- |
| g3-b30s2 gegen Tessa | `-Candidate b30 -Seed 2` | t107 | 20261462 | `logs/g3_b30_tessa_arena_s2.status` |

## 2. Vorbedingungen

1. **Stand holen** (kein `git pull`): `git status --short` lesen und melden, dann den Commit, der DIESE Anweisung
   enthaelt (Hash nennt der Nutzer), aus der Freigabe holen und nur vorspulen: `git merge --ff-only <commit>`.
   Verweigert das: anhalten und melden; lokale Aenderungen NICHT verwerfen, nicht stashen, nicht zuruecksetzen.
2. **Wheel neu bauen (ERWARTET):** seit t103 sind Weg A (`1321c799`) und die Audit-Korrekturen (`9a35f035`, ohne
   Wirkung auf den Spielpfad) in `engine/` dazugekommen. Wheel bauen und installieren wie in
   `entity_g3_b20_arena_remote.md` Abschnitt 2, Schritt 2.
3. **Gleichheit mit dem Wheel der HAUPTMASCHINE pruefen, statt hv4:** hv4 ist ueber Weg A ROT (vorgesehen). Pruefpunkt
   ist das Artefakt `hv5_anchor` (hv4-Rezept, am 2026-12-19 auf dem Weg-A-Wheel der HAUPTMASCHINE eingefroren, dort Drift
   und Konservierung GRUEN). Aus der Freigabe in den lokalen Arbeitsordner kopieren: `models/frozen_heuristics/hv5_anchor/`
   OHNE `venv/` (also `manifest.json`, `spec.json`, `golden_probe/`, das Wheel). Dann:

   ```
   python -X utf8 -u tools/verify_frozen_heuristic.py --artifact-dir models/frozen_heuristics/hv5_anchor
   ```

   Gefordert GRUEN (1.756 Schritte ohne Abweichung). ROT = anhalten und melden.
4. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1).
5. **Ein CPU-Auftrag zur Zeit.**

## 3. Dateien, Pruefsummen

Aus der Freigabe holen, falls nicht vorhanden, und vergleichen (Abweichung = anhalten):

```
4f7a4449dea150f6e6baa5166110e10d7d95b2f2aed849a664e3fc8d6cb35324  models/alphazero_g3-b30s2_leafeu.onnx
9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1  models/g3-b30s2.spec.json
68f2e058511c7ffd75806bd2fa646f87c4d43699e3372378dcb569fa39e2b018  models/alphazero_v35-b16_brierbest.onnx
721e08f0bdc61b7902f5e96b22889e837e51d7c6c7114c85732ddb86c212a8ab  models/v35-b16_brierbest.spec.json
```

## 4. Lauf

Trockenlauf; in der Befehlszeile muessen Tag t107, `--seed 20261462`, `--sims 400` und `g3_b30_tessa_specs` stehen:

```
pwsh -NoProfile -File tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b30 -Seed 2 -DryRun
```

Dann im Terminal-Tab, mit Waechter auf die Status-Datei (`-Threads 16` auf dieser Maschine):

```
pwsh -NoProfile -File tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b30 -Seed 2 -Threads 16
```

## 5. Rueckweg

Die Artefakte bleiben auf der ZWEITMASCHINE; die HAUPTMASCHINE liest sie ueber die Freigabe:
`evaluations/artifacts/g3_b30_tessa_t107_g3-b30s2_vs_tessa_live_s20261462_fixed200.json` samt `_rounds`, `_columns`,
`_plate_points`, `_chips`, die Spec-Kopien `evaluations/artifacts/g3_b30_tessa_specs/` und
`logs/g3_b30_tessa_arena_s2.status`. Vorher eine Pruefsummenliste
`evaluations/artifacts/g3_b30_tessa_t107.sha256` schreiben (Befehl wie in `entity_g3_h2_arena_remote.md` Abschnitt 5).
Zurueckzumelden: hv5-Drift-Ergebnis, Ergebniszeile, `laufzeit`, GEBREMST ja/nein.

## 6. Laufzeit (HERLEITUNG, keine Messung)

t97 (g3-b18s2 gegen Tessa) brauchte auf der HAUPTMASCHINE 6.417 s GEBREMST; Entity-Arenen liefen auf dieser Maschine bisher
schneller (t92: 6,45 s je Partie). Erwartet rund eine Stunde plus Build.
