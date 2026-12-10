# Auftragskette zweite Maschine: Rundenkopf-Derivate am gemeinsamen Netz (g2-b72 bis g2-b74), Arenen t9 bis t11

Auftrag der Hauptsitzung vom 2026-12-08 (Nutzer: alle Tuerme-Aeste zurueckgestellt, die Derivate der Rundenbloecke
laufen am gemeinsamen Netz weiter; *"gib mir dann auch gleich eine auftragskette fuer die zweitmaschine"*).
Registriert in `evaluations/PREREG_entity_round_result_heads.md` par.10. Die Anweisung
`tools/chains/entity_g2_b71_remote.md` (g2-b45 nach A1, Arena t8) ist ZURUECKGEZOGEN und wird nicht ausgefuehrt.

Jeder Arm ist das gemeinsame Netz g2-b25sN Epoche 2 mit nachtrainierten Rundenbloecken, wie g2-b28sN, nur mit
einem anderen Ziel fuer die Bloecke. Gegner jeder Arena ist g2-b28sN. Kein Rumpf-Training, kein Commit, kein Push.

**Stand 2026-12-08 abends: diese Anweisung ist ABGESCHLOSSEN.** Teil 1 (t9 bis t11) und Teil 2 (t12, t13) sind
gelaufen und berichtet; g2-b77 / t14 ist vom Nutzer geschlossen (7.4). Naechster Auftrag:
`tools/chains/entity_g2_b87_arena_remote.md` (Arena t17).

Regeln wie in `tools/chains/entity_g2_b65_remote.md` (Kopf): die Freigabe der Hauptmaschine
(`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim Nutzer) wird NUR gelesen; gerechnet und geschrieben wird
ausschliesslich im lokalen Klon. Bricht ein Schritt ab: Meldung lesen, nicht improvisieren, melden.

## 1. Vorbedingungen

- Git-Stand der Hauptmaschine ueber das Netzwerk ziehen; gebraucht wird der Commit, der
  `tools/chains/entity_g2_single_net_block_arm.ps1` bringt. Engine-Quellen nur ueber git.
- **Wheel NICHT neu bauen.** Diese Kette braucht keinen neuen Engine-Stand; das Wheel bleibt auf dem Stand der
  Arenen t6 / t7 (Engine-Commit `b7189a85`), damit die Gleichheitspruefung der Arena
  (`arena_load_bytecheck_second_machine.json`, GLEICH) weiter gilt. Ist das Wheel inzwischen doch neu gebaut:
  Gleichheitspruefung aus `entity_g2_b65_remote.md` Abschnitt 6 wiederholen (neuer Ausgabename), bei VERSCHIEDEN
  keine Arena.
- Der Git-Stand bringt geaenderte Python-Werkzeuge mit (`tools/probes/round_block_probe.py`,
  `engine/py/margin_form_teacher.py`, Commit `f93cfbe4`). Sie laufen ohne Wheel-Neubau.
- GPU frei fuer A1, keine andere Rechenlast waehrend A1 und Arena.

## 2. Dateien

Die Kette meldet `fehlt: <Pfad>`, wenn etwas nicht lokal liegt; dann aus der Freigabe holen (gleicher relativer
Pfad) und melden, was es war. Gebraucht werden je Seed N:

| Datei | Zweck |
| --- | --- |
| `models/alphazero_g2-b25sN_p_ep2.pth` | Basis von A1 (dieselbe wie bei g2-b28sN) |
| `models/alphazero_g2-b28sN.pth` | Lehrer fuer g2-b73 / g2-b74 |
| `models/alphazero_g2-b28sN_leafeu.onnx`, `models/g2-b28sN.spec.json`, `evaluations/artifacts/entity_native_margin_parity_g2-b28sN.json` | Gegner der Arena |
| `data/.cache_fc527bedb0b2.h5` | Val-Cache von A1 |
| `data/window_entity_g2_train.txt`, `data/window_entity_g1_k12_val.txt`, `models/entity_g2_b25.recipe.json` | Listen und Rezept |

## 3. Reihenfolge

Ein Arm nach dem anderen, je Arm erst beide Seeds bauen, dann beide Arenen. Reihenfolge: g2-b72, g2-b73, g2-b74.
Lehrer und mu von g2-b73 / g2-b74 sind vom Nutzer bestaetigt (2026-12-08: Lehrer g2-b28sN, mu 0,5 und 0,8);
alle drei Arme duerfen ohne Rueckfrage nacheinander laufen.

## 4. Bau je Arm (A1, Export, Paritaet, Spec)

Im Terminal-Tab, ohne Pipe, ohne Umleitung. Vorher jeweils mit `-DryRun`.

```
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b72s1 -Seed 1 -Arm soft
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b72s2 -Seed 2 -Arm soft
```

```
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b73s1 -Seed 1 -Arm teacher -Mu 0.5
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b73s2 -Seed 2 -Arm teacher -Mu 0.5
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b74s1 -Seed 1 -Arm teacher -Mu 0.8
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b74s2 -Seed 2 -Arm teacher -Mu 0.8
```

Pruefpunkte, je Arm an Seed 1 VOR Seed 2:

- Die Kette endet mit `<Version> fertig`; davor steht in der Paritaet `bestanden`. Besteht sie nicht: keine Arena,
  melden.
- `evaluations/artifacts/round_block_posttrain_<Version>.json` gegen das von g2-b28sN halten: `checkpoint`,
  `train_manifest`, `epochs` (4), `val_cache` muessen gleich sein; verschieden sein duerfen nur die Felder des
  Derivats (`block_target`, Breiten bzw. Lehrer, mu, Ausgang) und die Ergebnisse. Jede andere Abweichung: melden.
- **UNGEPRUEFT auf der Hauptmaschine:** ein echter Lauf mit Lehrer-Ziel (g2-b73 / g2-b74) ist noch nie gelaufen,
  nur die Tests. Erwartet: das Werkzeug baut einmal eine Lehrer-Tabelle (`.teacher_form_<hash>.pt`) und meldet den
  Lehrer-Ausgang `round_blocks`. Bricht es ab oder meldet es den Ausgang `main`: nicht reparieren, melden.
- `models/<Version>.spec.json` ist bytegleich zu `models/g2-b28sN.spec.json` (`Get-FileHash`).

## 5. Arenen t9 bis t11

Je Seed nacheinander, im Terminal-Tab, ohne Pipe; nichts daneben. Kandidat ist Seite B (Margin B minus A).
Vorher jeweils mit `-DryRun`; die Kette muss fuer BEIDE Seiten melden "ist ein gemeinsames Netz". Vorgaben der
Kette nicht aendern (200 Paare, @400, Blockgroesse 5, nativ, 14 Threads, `sequential`).

```
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t9 -A g2-b28s1 -B g2-b72s1 -Seed 1
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t9 -A g2-b28s2 -B g2-b72s2 -Seed 2
python -X utf8 tools/probes/towers_arena_block_summary.py t9 g2-b72
```

g2-b73 mit `-Tag t10`, g2-b74 mit `-Tag t11`, sonst gleich. Die Artefakte heissen weiter `towers_a1_<Tag>_...`;
das ist nur der Name der Kette.

## 6. Bericht an die Hauptsitzung (nach jedem Arm, nicht erst am Ende)

- Bau: Zeilen `fruehstopp_je_block` bzw. `best_epoch_per_block` R1 bis R4, Paritaet bestanden ja / nein, die
  Pruefpunkte aus Abschnitt 4 mit ja / nein, Laufzeit.
- Arena: Ausgabe von `towers_arena_block_summary.py` (gepoolte Margin, z, je Runde), Punkte je Seite, Laufzeit je
  Seed und Nebenlast.
- Ergebnis-Dateien bleiben lokal liegen; geholt werden `models/alphazero_g2-b7[2-4]s*`,
  `models/g2-b7[2-4]s*.spec.json` und unter `evaluations/artifacts/` alles mit `g2-b72`, `g2-b73`, `g2-b74`,
  `towers_a1_t9_`, `towers_a1_t10_`, `towers_a1_t11_`.

## 7. Teil 2: parametrischer Kopf je Block (g2-b75 bis g2-b77), Arenen t12 bis t14

Nachtrag vom 2026-12-08. Der Umbau von Export und Paritaet fuer das gemeinsame Netz ist gebaut und auf der
Hauptmaschine an g2-b75s1 abgenommen: A1 lief durch, der Export meldet
`metadata_props mosaic.round_block_param=logistic geschrieben`, die native Paritaet meldet in der Zeile "nativer
Pfad aktiv" `rundenbloecke=true bloecke=logistic` und endet mit `Paritaet BESTANDEN` (n = 600 Zustaende, groesste
Abweichung 3,1e-05 in den Policy-Logits). Teil 2 laeuft NACH Teil 1; Regeln, Dateien und Pruefpunkte wie in den
Abschnitten 1 bis 6, mit den Abweichungen hier.

### 7.0 Ablauf fuer die zweite Maschine, Schritt fuer Schritt

Dieser Abschnitt ist selbsttragend: alles, was fuer Teil 2 gebraucht wird, steht hier. Stand der Angaben:
2026-12-08 nachmittags, auf der Hauptmaschine und an der Freigabe der zweiten Maschine geprueft.

**Diese Anweisung aus der Freigabe der Hauptmaschine lesen**, nicht aus dem lokalen Klon: der Commit `0946d3cb`
(Schritt 2) enthaelt eine AELTERE Fassung dieser Datei ohne Abschnitt 7.0. Die lokale Kopie nach dem Ziehen also
nicht als Anweisung benutzen; im Zweifel diese Datei aus der Freigabe in den Klon kopieren.

1. **Teil 1 zuerst abschliessen.** g2-b74 (Bau beider Seeds) und Arena t11 (beide Seeds, danach
   `python -X utf8 tools/probes/towers_arena_block_summary.py t11 g2-b74`) muessen fertig sein, der Abschnitt
   "g2-b74" in `tools/chains/entity_g2_block_arms_report.md` geschrieben. Erst dann weiter.
2. **Git-Stand ziehen, Ziel `0946d3cb` bis hoechstens `128f8a61`.** Der Klon steht vorher auf `2abffc2`; dort
   fehlen der Umbau von `export_onnx.py` und `tools/probes/entity_native_margin_parity.py`, ohne den der Export
   eines parametrischen Standes beim Laden abbricht. Ein Stand NACH `128f8a61` ist fuer Teil 2 NICHT freigegeben:
   der naechste Commit der Hauptmaschine aendert `tools/probes/round_block_probe.py` und `tools/round_block_forms.py`,
   und ob g2-b75 / g2-b76 damit bitgleich gebaut werden, ist nicht geprueft. Am einfachsten gezielt auf `0946d3cb`
   vorspulen. Pruefen, beide Zeilen muessen `0` drucken:

   ```
   git merge-base --is-ancestor 0946d3cb HEAD; $LASTEXITCODE
   git merge-base --is-ancestor HEAD 128f8a61; $LASTEXITCODE
   ```

   Steht der Klon schon auf einem Stand neuer als `128f8a61` (zweite Zeile druckt `1`): nicht starten, melden. Innerhalb des Bereichs ist auch `128f8a61` in
   Ordnung: er bringt zwar einen Engine-Commit (`54e668fc`, Blatt-Stichprobe), aber Schritt 3 baut nicht neu, und
   A1, Export, Paritaet und Arena benutzen die dort geaenderten Python-Dateien (`train.py`, `self_play.py`) nicht.
3. **Wheel NICHT neu bauen**, auch wenn `git log -1 -- engine/src` danach einen neueren Engine-Commit zeigt. Das
   installierte Wheel steht auf Engine-Commit `f93cfbe` (gebaut fuer g2-b71). Fuer genau dieses Wheel gilt die
   Gleichheitspruefung `evaluations/artifacts/arena_load_bytecheck_second_machine_f93cfbe4.json` (GLEICH) und die
   Anker-Drift `anchor_drift_second_machine_f93cfbe4.json` (GRUEN); t9 und t10 liefen damit. `f93cfbe` enthaelt
   `b7189a85`, seit dem die native Inferenz die parametrischen Bloecke kennt (Herleitung aus der git-Historie);
   zwischen `f93cfbe4` und `0946d3cb` liegt kein Engine-Commit. Ist das Wheel doch neu gebaut worden:
   Gleichheitspruefung wiederholen (neuer Ausgabename), bei VERSCHIEDEN keine Arena.
4. **Fuenf Dateien von g2-b75s1 aus der Freigabe der Hauptmaschine holen** (gleicher relativer Pfad, nur lesen,
   danach `Get-FileHash` gegen die Quelle). g2-b75s1 wird NICHT noch einmal gebaut.

   | Datei | Zweck |
   | --- | --- |
   | `models/alphazero_g2-b75s1.pth` | Stand Seed 1 |
   | `models/alphazero_g2-b75s1_leafeu.onnx` | Seite B der Arena t12, Seed 1 |
   | `models/alphazero_g2-b75s1_leafeu.onnx.ref.txt` | gehoert zum ONNX |
   | `evaluations/artifacts/round_block_posttrain_g2-b75s1.json` | A1-Beleg |
   | `evaluations/artifacts/entity_native_margin_parity_g2-b75s1.json` | Paritaets-Beleg |

   `models/g2-b75s1.spec.json` kommt ueber git (Schritt 2). Die Specs von g2-b75s2 und g2-b76sN legt die Kette
   selbst als Kopie von `models/g2-b28sN.spec.json` an. Alles andere (Basis g2-b25sN, Gegner g2-b28sN, Listen,
   Val-Cache) liegt seit Teil 1 lokal.
5. **Bau** nach 7.2: g2-b75s2, dann g2-b76s1, dann g2-b76s2; je Stand erst mit `-DryRun`. Pruefpunkte aus
   Abschnitt 4 und 7.2.
6. **Arenen** nach 7.3: t12 (g2-b75, Seed 1 und 2), danach t13 (g2-b76, Seed 1 und 2), je mit
   `towers_arena_block_summary.py` am Ende.
7. **Bericht** nach jedem Arm in `tools/chains/entity_g2_block_arms_report.md` anhaengen (Abschnitt 6, dazu die
   Pruefpunkte aus 7.2 mit ja / nein). Den Bericht nicht umschreiben, nur ergaenzen.
8. **Danach STOPP.** g2-b77 / t14 (7.4) ist GESCHLOSSEN (Nutzer 2026-12-08), nicht starten. Die
   Ergebnis-Dateien bleiben lokal liegen (Liste 7.5). Weiter geht es mit `tools/chains/entity_g2_b87_arena_remote.md`
   (Arena t17).

Bricht ein Schritt ab: Meldung lesen, nicht improvisieren, im Bericht festhalten und anhalten.

### 7.1 Vorbedingungen

- Git-Stand der Hauptmaschine ueber das Netzwerk ziehen; gebraucht wird ein Stand von `0946d3cb` bis hoechstens `128f8a61` (7.0 Schritt 2). Er
  bringt den Umbau in `export_onnx.py` und `tools/probes/entity_native_margin_parity.py`. Ohne ihn bricht der
  Export eines parametrischen Standes beim Laden ab.
- **Wheel NICHT neu bauen** (7.0 Schritt 3). Meldet die Paritaet nicht `bloecke=logistic` bzw.
  `bloecke=logistic2`: keine Arena, melden.
- **g2-b75s1 NICHT noch einmal bauen**, der Stand liegt fertig auf der Hauptmaschine; die fuenf Dateien stehen in
  7.0 Schritt 4. Dessen A1-Laufzeit (3.292 s) ist GEBREMST (ein Self-Play und spaeter ein Build liefen daneben)
  und keine Planungsgroesse.

### 7.2 Bau

```
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b75s2 -Seed 2 -Arm logistic
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b76s1 -Seed 1 -Arm logistic2
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b76s2 -Seed 2 -Arm logistic2
```

Pruefpunkte wie in Abschnitt 4, dazu je Stand: der Export meldet die Kennung des Arms (`logistic` bzw.
`logistic2`), die Paritaet dieselbe in `bloecke=...`. **UNGEPRUEFT:** ein Lauf mit `logistic2` am gemeinsamen Netz
ist noch nie gelaufen (nur der Test). Bricht er ab: nicht reparieren, melden.

### 7.3 Arenen t12 und t13

Wie Abschnitt 5: g2-b75 mit `-Tag t12`, g2-b76 mit `-Tag t13`, je Seed gegen g2-b28sN, danach
`towers_arena_block_summary.py t12 g2-b75` bzw. `t13 g2-b76`. Bericht nach jedem Arm wie in Abschnitt 6.

### 7.4 g2-b77 (weiches Ziel plus parametrischer Kopf), Arena t14: GESCHLOSSEN

**Vom Nutzer am 2026-12-08 ohne Lauf geschlossen (nach den Berichten zu t12 und t13). NICHT starten.** Eingetragen in
`evaluations/PREREG_entity_round_result_heads.md` par.10. Der Text darunter ist nur noch die urspruengliche Bedingung.

Urspruenglich: nur wenn g2-b72 (t9) ODER g2-b75 (t12) gegen g2-b28 nicht verliert (gepoolte Margin nicht unter null mit z <= -2).
Ob die Bedingung gilt, entscheidet die Hauptsitzung nach den Berichten; ohne ihre Freigabe NICHT starten. Dann:

```
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b77s1 -Seed 1 -Arm soft_logistic
& .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b77s2 -Seed 2 -Arm soft_logistic
```

Arena mit `-Tag t14`, sonst gleich.

### 7.5 Geholt werden danach

`models/alphazero_g2-b7[5-7]s*`, `models/g2-b7[5-7]s*.spec.json` und unter `evaluations/artifacts/` alles mit
`g2-b75`, `g2-b76`, `g2-b77`, `towers_a1_t12_`, `towers_a1_t13_`, `towers_a1_t14_`.
