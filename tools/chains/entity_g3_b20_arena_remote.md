# Arbeitsanweisung: Arena g3-b20 gegen g3-b18 auf der zweiten Maschine

**Gestartet wird erst, wenn der Nutzer den Auftrag freigibt.** Quelle ist `evaluations/PREREG_entity_net_tiling.md`
par.4i-h-3 (g3-b20 trainiert, Offline-Abstand zu g3-b16) und par.4i-h-4 (DAgger-Schueler spielt S0 und ST). Kette:
`tools/chains/entity_g3_b20_arena.ps1` (Kopfkommentar nennt Zweck, Leseregel und die Tags). Verbindung und Regeln wie in
`docs/tessa_remote_generation.md` Abschnitt 0 und `tools/chains/entity_g3_plan_t_arena_remote.md`: die Freigabe der
HAUPTMASCHINE wird NUR gelesen, gerechnet und geschrieben wird im lokalen Arbeitsordner der ZWEITMASCHINE;
`player_profiles.json` nie anfassen; kein Commit; kein `git pull` (die zweite Maschine hat nur Netzzugriff auf den Ordner der
HAUPTMASCHINE). Alle Laeufe im Terminal-Tab, ohne Pipe, ohne Umleitung, mit Waechter. Bei jedem Abbruch und jeder Abweichung:
anhalten, nichts reparieren, Log melden.

## 1. Worum es geht

Zwei Seeds, je zwei Arme, je 200 Paare fester Laenge @400 (400 Partien), Block 5, nativ, zwei Paesse roh. Seite A =
`g3-b18sN`, Seite B = `g3-b20sN`, Seed gegen Seed. Arm S0: beide Seiten S0 aus der Spec (reine Eingabefrage: was kosten
die fehlenden 92 Loeser-Eingaenge bei gleichem Tiling). Arm ST: Seite B zusaetzlich mit `tiling_leaf_enumeration` 1.

| Lauf | Befehl | Tag | Arena-Seed | Status-Datei |
| --- | --- | --- | --- | --- |
| S0 Seed 1 | `-Seed 1` | t89 | 20261431 | `logs/g3_b20_arena_s1.status` |
| S0 Seed 2 | `-Seed 2` | t90 | 20261432 | `logs/g3_b20_arena_s2.status` |
| ST Seed 1 | `-Seed 1 -ST` | t91 | 20261433 | `logs/g3_b20st_arena_s1.status` |
| ST Seed 2 | `-Seed 2 -ST` | t92 | 20261434 | `logs/g3_b20st_arena_s2.status` |

**Beide Arme, S0 zuerst** (Nutzer 2026-12-16: *"beide arme, S0 zuerst"*): Reihenfolge wie in der Tabelle.

Danach laeuft auf dieser Maschine auch DAgger-Runde 1 (Nutzer 2026-12-16, par.4i-h-4); dafuer kommt eine eigene Anweisung,
Start erst auf eigenes Nutzer-Wort.

## 2. Vorbedingungen

1. **Stand der HAUPTMASCHINE holen** (kein `git pull`), wie in `entity_g3_plan_t_arena_remote.md`: im Klon
   `git status --short` lesen und mit dem Ergebnis melden, dann den Commit, der diese Anweisung enthaelt (Hash nennt der
   Nutzer), aus der Freigabe holen und NUR vorspulen: `git merge --ff-only <commit>`. Danach pruefen:

   ```
   git merge-base --is-ancestor b50f9661 HEAD; $LASTEXITCODE
   Test-Path tools/chains/entity_g3_b20_arena.ps1
   ```

   Gefordert: `0` (Commit `b50f9661`, Engine mit D3 und ohne S0-Notnagel, ist enthalten) und `True`. Sonst anhalten
   und melden.
2. **Wheel neu bauen und installieren** (Builds nie in eine Pipe), aus `engine/`:

   ```
   python -m maturin build --release
   pip install --force-reinstall --no-deps <das erzeugte Wheel aus engine/target/wheels/>
   ```

3. **Anker-Drift als Vorbedingung** (CLAUDE.md, "Nach jeder Engine-Aenderung: Anker-Invarianz pruefen"), im Arbeitsordner:

   ```
   python -X utf8 -u tools/verify_frozen_heuristic.py --artifact-dir models/frozen_heuristics/hv4_anchor
   ```

   Muss **GRUEN** ausgeben. Sonst: NICHT messen, anhalten und melden.

   Das Anker-Artefakt steht NICHT im Git (`/models/*` ist ignoriert). Fehlt es im Arbeitsordner, vorher aus
   `\\HAUPTMASCHINE\mosaic-AI\models\frozen_heuristics\hv4_anchor` holen, nur diese vier Dateien (Wheel und `venv`
   braucht der Drift-Modus nicht):

   | Datei (unter `models/frozen_heuristics/hv4_anchor/`) | SHA-256 |
   | --- | --- |
   | `manifest.json` | `010927bd2e2b4a6707abda9e6c2b0d8e99e0c718774d7c2d5a604614ec26a874` |
   | `spec.json` | `742d70f7201a77ad8307befa3ef677de00641030bebe11db8d5362cec1845d2c` |
   | `golden_probe/manifest_probe_20260912_012915.json` | `6f61736dc93c503f970fba3569dc92e60403d2c277654f9629684dc7e6c999d2` |
   | `golden_probe/selfplay_probe_20260912_0129_g10.pkl` | `11e2a26b059c4bf7c590b270b302557a6eef65bf6627657b46269f4d0629d043` |

   Liegt es schon dort: dieselben Pruefsummen vergleichen. Ob die Drift-Pruefung auf dieser CPU je gelaufen ist, ist
   nicht belegt; ROT kann hier also auch eine Maschinenfrage sein. In beiden Faellen gilt: anhalten und melden, nicht
   deuten.
4. **Umgebung:** keine `MOSAIC_*`-Variable in der Shell (die Kette prueft das und setzt `MOSAIC_ENTITY_NATIVE` 1 selbst).
5. **Ein CPU-Auftrag zur Zeit:** die Kette bricht ab, wenn eine andere Arena laeuft. Nebenlast (Builds, GPU-Training) macht die
   Laufzeit zu GEBREMST und wird so gemeldet.

## 3. Dateien aus der Freigabe holen, Pruefsummen vergleichen

Diese Dateien liegen nicht im Git (`models/*` ist ignoriert, die Specs von g3-b18 sind uncommittet) und werden aus
`\\HAUPTMASCHINE\mosaic-AI\models` nach `models\` im Arbeitsordner kopiert (`robocopy <Quelle> models <Dateiname>`).
SHA-256, auf der HAUPTMASCHINE am 2026-12-16 berechnet:

| Datei (unter `models/`) | SHA-256 |
| --- | --- |
| `alphazero_g3-b20s1_leafeu.onnx` | `31e74e84d30248bb82603ed7f264a928e867923d5f08f545540077de25ed0f65` |
| `alphazero_g3-b20s2_leafeu.onnx` | `f69a50e2410aafe2f0f6174a5049086ff172fe48fd613ab85dfe1b51cd400ddf` |
| `alphazero_g3-b18s1_leafeu.onnx` | `309b51e70b4d845c9e0ff2fe4cdc0129c7a439e48082d4025bfd9429e95d349d` |
| `alphazero_g3-b18s2_leafeu.onnx` | `7bed7c238a50b294a291dc90c40e44ca46f50db4728bc697f66d31075d466b71` |
| `g3-b20s1.spec.json` | `9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1` |
| `g3-b20s2.spec.json` | `9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1` |
| `g3-b18s1.spec.json` | `9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1` |
| `g3-b18s2.spec.json` | `9795128a7ec0c35f3f532590bc91774d05e7c76c6a119ce2daeed853cbbe27d1` |

Alle vier Specs sind byte-gleich (g3-b20sN ist eine Kopie von g3-b18sN). Pruefbefehl, im Arbeitsordner:

```
Get-FileHash models\alphazero_g3-b20s1_leafeu.onnx, models\alphazero_g3-b20s2_leafeu.onnx, models\alphazero_g3-b18s1_leafeu.onnx, models\alphazero_g3-b18s2_leafeu.onnx, models\g3-b20s1.spec.json, models\g3-b20s2.spec.json, models\g3-b18s1.spec.json, models\g3-b18s2.spec.json | Format-Table Hash, Path
```

(Dieser Aufruf ist kurz und laeuft nicht neben einer Messung; die Pipe-Regel gilt fuer lange Laeufe.) Abweichung: anhalten.
Weitere Eingaben liest die Kette laut Skript nicht: die `*.onnx.ref.txt` dienen nur der Paritaetspruefung des Exports (ungeprueft,
ob die Arena sie je liest; die Kette prueft nur ONNX und Spec auf Vorhandensein), `data/` wird nicht gelesen. Fehlt trotzdem
eine Datei, bricht die Kette mit Code 2 ab.

## 4. Laeufe

Je Lauf ein eigener Terminal-Tab, NACHEINANDER (nie zwei zugleich), ohne Pipe, ohne Umleitung, mit Waechter auf die
Status-Datei. Vorher je Lauf optional `-DryRun` (schreibt nichts). Befehle (`-Threads 16` ist der Standard):

```
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 1
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 2
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 1 -ST
pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 2 -ST
```

Die Kette bricht ab, wenn das Zielartefakt schon liegt (Code 2); dann nichts loeschen, melden.

## 5. Rueckweg

Die Artefakte bleiben auf der ZWEITMASCHINE im Arbeitsordner; die HAUPTMASCHINE liest sie ueber die Freigabe
`\\ZWEITMASCHINE\mosaic-AI` (nur Lesen). Je Lauf (`<p>` = `g3_b20` bei S0, `g3_b20st` bei ST; `<tag>`, `<seed>` aus der Tabelle in Abschnitt 1;
`<N>` = Trainings-Seed 1 bzw. 2):

- `evaluations/artifacts/<p>_<tag>_p2_g3-b20s<N>_vs_g3-b18s<N>_s<seed>_fixed200.json` (Arena, enthaelt `laufzeit`)
- `evaluations/artifacts/<p>_<tag>_p2_g3-b20s<N>_s<seed>_rounds.json`, `_columns.json`, `_plate_points.json`, `_chips.json`
- Status-Datei `logs/<p>_arena_s<N>.status` und das Spec-Verzeichnis `evaluations/artifacts/<p>_specs/` (Spec-Kopien als Beleg der Pass-/ST-Einstellung)

Ausgewertet wird auf der HAUPTMASCHINE (Leseregel im Kopf des Skripts): gepoolt 80 Bloecke, B minus A; z <= -2 = g3-b20
schwaecher, z >= 2 staerker, sonst kein Nachweis. Zurueckzumelden je Lauf: Ergebniszeile, `laufzeit`, GEBREMST ja/nein.

## 6. Laufzeit (HERLEITUNG, keine Messung)

- Grundlage: `docs/measured_runtimes.md`, Arenen t6/t7 auf der ZWEITMASCHINE: 7,94 bis 8,04 s je Partie (200 Paare @400, 14 Threads,
  aeltere Netze), also 400 Partien x rund 8 s = rund **3.200 s je S0-Lauf**.
- ST: Faktor rund 1,8 aus der Zeile "ST in der vollen Arena" (t76/t77 auf der HAUPTMASCHINE, 13,4 / 12,4 s gegen 7,2 s je Partie,
  gebremst), also rund **5.800 s je ST-Lauf**; der Eintrag dort nennt den Wert bis zur exklusiven Nachmessung als Planungswert.
- Alle vier Laeufe nacheinander: rund 2 x 3.200 + 2 x 5.800 s = rund 18.000 s (5 h); die beiden S0-Laeufe davon rund 1,8 h. Das sind Herleitungen:
  andere Netze, 16 statt 14 Threads, ST-Faktor von der anderen Maschine. Gemessen wird erst im Lauf (`laufzeit` im Artefakt).
