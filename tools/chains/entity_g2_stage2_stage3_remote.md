# Arbeitsauftrag zweite Maschine: Stufe 2 (g2-b82 / g2-b83), Stufe 3 (g2-b84 / g2-b85), Arenen t15 / t16

Auftrag der Hauptsitzung vom 2026-12-08 (Nutzer: *"mach stufe 2 und g2-b07 bereit fuer die zweitmaschine"*, zu Stufe 3
und den Arenen: *"bereite das auch gleich vor in der anweisung. dann hat die zweitmaschine in der nacht genug zu
tun"*). Registriert in `evaluations/PREREG_entity_brier_minimum_teacher.md` (par.3 Stufen und Entscheidungsmetrik,
par.6 Standwahl Stufe 1, par.8 Verlust ueber die ganze Lehrer-Verteilung, par.9 Stand und Festlegungen fuer diese
Verlagerung). Laeuft NACH der Arena t17 (`tools/chains/entity_g2_b87_arena_remote.md`). Danach folgt
`tools/chains/entity_g2_b07_remote.md`.

**Reihenfolge (Nutzer 2026-12-08: *"stufe 2/3 und b07 laeuft schon in der kette. danach kommt b87s3"*):** diese
Anweisung, dann `tools/chains/entity_g2_b07_remote.md`, danach `tools/chains/entity_g2_b87_seed3_remote.md`. Ein
frueherer Vermerk "angehalten" an dieser Stelle war eine Fehllesung des Koordinators und ist zurueckgenommen.

**Diese Anweisung aus der Freigabe der Hauptmaschine lesen** (`\\HAUPTMASCHINE\mosaic-AI`, echter Name beim Nutzer).
Die Freigabe wird NUR gelesen; gerechnet und geschrieben wird ausschliesslich im lokalen Klon. Kein Commit, kein
Push, kein Bau am Wheel. `player_profiles.json` nie anfassen. Bei jedem Abbruch: Meldung woertlich festhalten, nicht
reparieren, anhalten.

## 1. Worum es geht

Eine KETTE, kein einzelner Versuch: Stufe 1 (g2-b81, fertig, Stand am Brier-Minimum) -> Stufe 2 (die Policy lernt
bis Epoche 8 weiter, der Wert-Hauptkopf lernt gegen den Lehrer = den Stand der Stufe 1; g2-b82 mit mu 0,0, g2-b83
mit mu 0,5) -> Stufe 3 (Rundenbloecke wie bei g2-b28 darauf: g2-b84 auf g2-b82, g2-b85 auf g2-b83) -> Arenen t15
(g2-b84) und t16 (g2-b85) gegen g2-b28sN. Gelesen wird das Ergebnis der ganzen Kette in der Arena.

Gewaehlte Staende der Stufe 1 (stehen fest, nicht neu waehlen): Seed 1 `g2-b81s1_p_ep2` (K = 2, Stufe 2 mit
6 Epochen), Seed 2 `g2-b81s2_p_ep3` (K = 3, Stufe 2 mit 5 Epochen).

Seed 1 laeuft hier VOLLSTAENDIG neu, auch g2-b82s1_p: auf der Hauptmaschine liegt davon ein abgebrochener Lauf
(4 von 6 Epochen), der dort nicht fortgesetzt werden kann. Seine Dateien werden NICHT geholt; die Staende, die hier
entstehen, sind die gueltigen.

## 2. Vorbedingungen

- **Git-Stand: der Klon muss Commit `01c7e0b5` enthalten** (dort kamen `--margin-form-teacher-scope full` in
  `train.py` und `engine/py/margin_dist.py` und die Kette `tools/chains/entity_g2_b82_b83_stage2.ps1`). Erst NACH
  t17 samt K8a anheben (die laufen noch auf `0946d3cb` bis hoechstens `128f8a61`). So wie beim letzten Mal:
  `git fetch` aus der Freigabe der Hauptmaschine (nur lesen), dann gezielt vorspulen, kein
  `git pull`:

  ```
  git merge --ff-only 01c7e0b5
  ```

  Scheitert der Fast-Forward: nichts zuruecksetzen, nichts stashen, melden. Danach pruefen, muss `0` drucken:

  ```
  git merge-base --is-ancestor 01c7e0b5 HEAD; $LASTEXITCODE
  ```

  Druckt es etwas anderes: nicht starten, melden.
- **Wheel NICHT neu bauen.** Es bleibt auf Engine-Commit `f93cfbe`, fuer den Gleichheitspruefung und Anker-Drift
  gelten. UNGEPRUEFT ist, ob Training, A1 und Paritaet des neuen Git-Stands mit diesem Wheel laufen (auf der
  Hauptmaschine per grep geprueft: `train.py` und `engine/py` bekommen zwischen `f93cfbe4` und `01c7e0b5` keine neue
  Import-Zeile und keinen neuen Engine-Aufruf; `tools/paired_gating.py`, `export_onnx.py` und
  `tools/probes/entity_native_margin_parity.py` sind zwischen `128f8a61` und `01c7e0b5` unveraendert,
  `tools/probes/round_block_probe.py` ist erweitert). Scheitert ein Schritt an einer fehlenden Engine-Funktion: nicht
  neu bauen, melden.
- **Lokale Aenderungen im Klon bleiben stehen** (an der Freigabe der zweiten Maschine gelesen, 2026-12-08):
  `evaluations/arena_trends.csv`, `models/entity_g2_generation.recipe.json` und `tools/checkpoint_val_eval.py`
  sind dort uncommittet geaendert. Keine der drei Dateien wird zwischen `0946d3cb` und `01c7e0b5` angefasst, der
  Wechsel des Git-Stands laeuft also ohne Konflikt; nichts davon zuruecksetzen. Die Aenderung an
  `checkpoint_val_eval.py` (Seitenmischung der Margin-Kreuzentropie, Stand 2026-12-05) aendert den Brier je Runde
  nicht: der Bezug g2-b25s1_p_ep2 kam drueben (g2-b45-Lauf, mit der Aenderung) und auf der Hauptmaschine (ohne sie)
  auf denselben Brier R3-R5 (0,1607633, Abweichung unter 1e-8). Die Lehrer-Kontrolle in Abschnitt 5 Regel 1 bleibt
  die Pruefung dafuer.
- Nach dem Wechsel des Git-Stands EINMAL, vor allem anderen (kurz, kein Messlauf):

  ```
  python -X utf8 -m unittest discover -s tools/tests -p "test_towers_value_arms.py" -q
  python -X utf8 -m unittest discover -s tools/tests -p "test_train_manifest_flags.py" -q
  ```

  Nicht gruen: nicht starten, melden.
- Keine andere Rechenlast waehrend der Arenen. Training und Arena nicht gleichzeitig.

## 3. Dateien aus der Freigabe holen

Gleicher relativer Pfad, nur lesen, danach `Get-FileHash` (SHA256) gegen die Quelle; liegt eine Zieldatei lokal
schon, NICHT ueberschreiben, sondern melden.

| Datei | Zweck |
| --- | --- |
| `models/alphazero_g2-b81s1_p_ep2.pth` | Start und Lehrer Stufe 2, Seed 1 |
| `models/alphazero_g2-b81s2_p_ep3.pth` | Start und Lehrer Stufe 2, Seed 2 |
| `tools/chains/entity_g2_stage3_a1.ps1` | Kette Stufe 3 (in keinem Commit bis `01c7e0b5`) |
| `evaluations/artifacts/b31_vs_b25_tessa_val_eval.json` | Referenz-Artefakt, das `entity_g2_stage1_pick.py` verlangt |
| `data/.cache_eb9c542319c1.h5` | Val-Cache des Tessa-Val-Satzes fuer `checkpoint_val_eval.py` (liegt laut Freigabe am 2026-12-08 schon lokal; nur holen, wenn er fehlt) |

Lokal muessen schon liegen (von g2-b25 und den Block-Armen; fehlt etwas, melden statt neu bauen):
`models/entity_g2_b25.recipe.json`, `data/window_entity_g2.txt`, `data/window_entity_g2_train.txt`,
`data/window_entity_g1_k12_val.txt`, der Trainings-Monolith `data/.cache_ff513b06368d.h5`, der Val-Cache
`data/.cache_caf6bcd32630.h5`, der A1-Val-Cache `data/.cache_fc527bedb0b2.h5`,
`data/policy_carrier_manifest_entity_g2_pdose2000.json`, `tools/chains/entity_g2_tessa_val_eval_env.json`,
`models/g2-b28sN.spec.json` samt ONNX und Paritaets-Beleg von g2-b28sN (Gegner der Arenen). Alle diese Dateien lagen
am 2026-12-08 laut Freigabe der zweiten Maschine lokal vor.

## 4. Stufe 2: Training

Je Seed eine Kette; sie faehrt erst g2-b82sN_p (mu 0,0), dann g2-b83sN_p (mu 0,5). Im Terminal-Tab, ohne Pipe und
ohne Umleitung. Vorher jeweils mit `-DryRun` die Befehle ansehen.

```
& .\tools\chains\entity_g2_b82_b83_stage2.ps1 -Seed 1 -StartEpoch 2 -DryRun
& .\tools\chains\entity_g2_b82_b83_stage2.ps1 -Seed 1 -StartEpoch 2
& .\tools\chains\entity_g2_b82_b83_stage2.ps1 -Seed 2 -StartEpoch 3 -DryRun
& .\tools\chains\entity_g2_b82_b83_stage2.ps1 -Seed 2 -StartEpoch 3
```

Pruefungen gleich nach dem Start JEDES der vier Laeufe (sonst abbrechen und melden):

1. Log `Namenspfad: '.cache_ff513b06368d.h5' -- Schluessel ff513b06368d bestaetigt.` Ein anderer Schluessel: NICHT
   neu mergen, melden.
2. Log-Zeile `Cosine-Versatz: Plan ab Epoche 3 von T_max=12` (Seed 1) bzw. `ab Epoche 4` (Seed 2). Start-LR Seed 1:
   4,665e-05 (nachgerechnet: 5e-05 mal (1 + cos(pi mal 2 / 12)) / 2); Seed 2: 4,268e-05 (5e-05 mal
   (1 + cos(pi mal 3 / 12)) / 2).
3. Manifest `models/manifest_train_<Name>_*.json`, Block `cli_args`: `load` und `margin_form_teacher` = der Stand
   aus Abschnitt 1, `margin_form_teacher_mu` 0.0 (g2-b82) bzw. 0.5 (g2-b83), `margin_form_teacher_scope` full,
   `margin_form_teacher_source` same, `margin_form_teacher_output` main, `lr_schedule_start_epoch` 2 bzw. 3,
   `epochs` 6 bzw. 5, `lr_t_max` 12, `lr` 5e-05.

Die Lehrer-Tabelle (`data/.teacher_form_*.pt`) wird beim ersten Lauf je Lehrer neu gerechnet; das ist erwartet.

**Abbruch eines Laufs:** NICHT mit `--resume` fortsetzen (`train.py` lehnt `--resume` zusammen mit
`--lr-schedule-start-epoch` ab, der Umbau steht aus) und nichts loeschen. Anhalten und melden; die uebrigen Laeufe
duerfen von Hand mit dem Befehl aus `-DryRun` weiterlaufen, wenn die Ursache nicht am Code liegt (zum Beispiel
Maschine abgestellt).

Epochennamen: `<Name>_epE` zaehlt die Epochen DIESES Laufs. Seed 1: `_ep1` bis `_ep6` sind die Plan-Epochen 3 bis 8;
Seed 2: `_ep1` bis `_ep5` sind die Plan-Epochen 4 bis 8.

## 5. Standwahl fuer Stufe 3 (Regel steht fest, hier nur anwenden)

Je Lauf der Stufe 2 (vier Laeufe) zuerst alle Epochenstaende zusammen mit dem Lehrer auf dem Tessa-Val-Satz
auswerten. Beispiel g2-b82s1_p (Lehrer `g2-b81s1_p_ep2`, sechs Staende; bei Seed 2 der Lehrer `g2-b81s2_p_ep3` und
fuenf Staende):

```
python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints models/alphazero_g2-b81s1_p_ep2.pth models/alphazero_g2-b82s1_p_ep1.pth models/alphazero_g2-b82s1_p_ep2.pth models/alphazero_g2-b82s1_p_ep3.pth models/alphazero_g2-b82s1_p_ep4.pth models/alphazero_g2-b82s1_p_ep5.pth models/alphazero_g2-b82s1_p_ep6.pth --val-list data/window_entity_g1_k12_val.txt --train-manifest tools/chains/entity_g2_tessa_val_eval_env.json --device cuda --out evaluations/artifacts/stage3_val_eval_g2-b82s1.json
python -X utf8 tools/chains/entity_g2_stage1_pick.py 1 --eval evaluations/artifacts/stage3_val_eval_g2-b82s1.json
```

Das zweite Werkzeug druckt je Stand eine Zeile; gebraucht wird die Spalte **R3-R5** (zeilengewichteter Brier ueber
Runde 3 bis 5, Grundmenge 178.308 Val-Zeilen des Tessa-Val-Satzes, Einheit Brier). Die Zeilen "gewaehlt nach ..."
und der HINWEIS zur Verlaengerung gelten fuer Stufe 1 und werden hier NICHT benutzt. **Achtung Namen:** das Werkzeug
kuerzt jeden Stand auf `epE`; der Lehrer erscheint deshalb als `ep2` (Seed 1) bzw. `ep3` (Seed 2) und steht direkt
VOR der gleichnamigen Zeile des Stufe-2-Laufs (zwei Zeilen mit demselben Namen; die erste ist der Lehrer, weil er
in `--checkpoints` zuerst steht). Zur Kontrolle: der Lehrer ist die Zeile, deren R3-R5-Wert den erwarteten
Lehrer-Wert aus der Regel unten trifft. Im Zweifel die Werte je Pfad direkt aus dem Artefakt lesen
(`checkpoints[i].path`, `round_brier.all`).

Dazu aus dem Trainings-Manifest des Laufs (`epoch_history`) je Epoche `policy_val_loss` (eigener Val-Split, 40
Dateien).

**ABGELOEST am 2026-12-09 (Nutzer: *"offline ist es nichts wert. insbesondere wenn die policy steigt. t15 und
t16 laufen"*; Prereg par.10):** die folgende Regel samt Fall 5 gilt NICHT mehr. Die Staende fuer Stufe 3 stehen fest
in Abschnitt 6a; dort nachsehen, nicht nach dieser Regel waehlen und nicht nach Fall 5 abbrechen. Die Regel bleibt
stehen, weil der Bericht die Wahl danach dokumentiert.

**Regel (Prereg par.3, Stufe 3), abgeloest:**

1. Schwelle S = Brier R3-R5 des Lehrers plus 0,0005. Erwartete Lehrer-Werte (auf der Hauptmaschine gemessen): Seed 1
   0,16087, Seed 2 0,16141. Weicht der hier gemessene Lehrer-Wert um mehr als 0,00002 ab: anhalten, melden.
2. Zulaessig ist jede Epoche des Laufs mit Brier R3-R5 <= S.
3. Ist die Epoche mit der kleinsten `policy_val_loss` zulaessig, wird sie genommen.
4. Sonst die SPAETESTE zulaessige Epoche.
5. Ist keine Epoche zulaessig, ist das der Befund: dieser Arm bekommt in diesem Seed kein A1 und keine Arena.
   Melden, mit dem naechsten Lauf weitermachen.

Die Tabelle (Brier R3-R5 und `policy_val_loss` je Epoche, S, gewaehlte Epoche, welcher Fall der Regel) geht woertlich
in den Bericht. Im Zweifel, welcher Fall gilt: nicht waehlen, melden.

## 6. Stufe 3: A1, Export, Paritaet

Je gewaehltem Stand, nacheinander, im Terminal-Tab, ohne Pipe. `<E>` ist die gewaehlte Epoche aus Abschnitt 5.
Seit 2026-12-09 ABGELOEST: Staende und Befehle stehen fest in Abschnitt 6a, Punkt 3.

```
& .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b84s1 -Seed 1 -Base g2-b82s1_p_ep<E> -DryRun
& .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b84s1 -Seed 1 -Base g2-b82s1_p_ep<E>
& .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b85s1 -Seed 1 -Base g2-b83s1_p_ep<E>
& .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b84s2 -Seed 2 -Base g2-b82s2_p_ep<E>
& .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b85s2 -Seed 2 -Base g2-b83s2_p_ep<E>
```

Die Kette ist NEU und auf der Hauptmaschine nicht gelaufen (dort ist die Maschine belegt); der erste `-DryRun` ist
ihre Abnahme. Sie haelt an, wenn die Paritaet nicht besteht. Die Spec `models/g2-b84sN.spec.json` bzw.
`g2-b85sN.spec.json` legt sie als Kopie von `models/g2-b28sN.spec.json` an; KEINE `.sources.json` anlegen.

### 6a. Korrektur 2026-12-09: A1 auf Stufe-2-Staenden (Abbruch "epochs: Rezept 8, Manifest 6")

Der erste A1 (g2-b85s1 auf `g2-b83s1_p_ep5`) brach ab, weil `tools/probes/round_block_probe.py` die Epochenzahl im
Trainings-Manifest der Basis gegen das Rezept (8) prueft, Stufe 2 aber absichtlich 6 (Seed 1) bzw. 5 (Seed 2)
Epochen trug. Behoben auf der Hauptmaschine, im Arbeitsbaum, noch in keinem Commit:

- `round_block_probe.py`: neuer Schalter `--base-epochs N`; `epochs` wird dann gegen N statt gegen das Rezept
  geprueft, alle anderen Schluessel unveraendert. Die Sonde liest die Epochenzahl der Basis sonst nirgends.
  Gegengeprueft an den Manifesten von g2-b82s1_p, g2-b83s1_p (mit 6 OK, mit 5 Abbruch) und g2-b83s2_p (mit 5 OK);
  `tools/tests/test_round_block_probe.py` 23 Tests OK.
- `entity_g2_stage3_a1.ps1`: gibt `--base-epochs` fest mit, Seed 1 = 6, Seed 2 = 5.

Ablauf, sobald g2-b07 fertig ist (nicht daneben):

1. Die beiden Dateien aus der Freigabe der Hauptmaschine in den lokalen Klon kopieren (gleiche relative Pfade,
   die lokalen Fassungen werden ersetzt) und per SHA256 gegen die Quelle pruefen:
   `tools/probes/round_block_probe.py`, `tools/chains/entity_g2_stage3_a1.ps1`.
2. Kein `git`-Schritt; der Git-Stand bleibt `01c7e0b5`.
3. Stufe 3 mit ALLEN VIER Staenden (Nutzer 2026-12-09, Prereg par.10: die Brier-Schranke aus Abschnitt 5 ist
   abgeloest; Basis je Lauf = Epoche mit der kleinsten `policy_val_loss`, Werte aus Abschnitt 3 des Berichts):

   | Version | Basis | policy_val_loss | `--base-epochs` (setzt die Kette) |
   | --- | --- | --- | --- |
   | g2-b84s1 | `g2-b82s1_p_ep6` | 1,27341 | 6 |
   | g2-b85s1 | `g2-b83s1_p_ep5` | 1,27415 | 6 |
   | g2-b84s2 | `g2-b82s2_p_ep4` | 1,27213 | 5 |
   | g2-b85s2 | `g2-b83s2_p_ep4` | 1,27279 | 5 |

   ```
   & .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b84s1 -Seed 1 -Base g2-b82s1_p_ep6 -DryRun
   & .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b84s1 -Seed 1 -Base g2-b82s1_p_ep6
   & .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b85s1 -Seed 1 -Base g2-b83s1_p_ep5
   & .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b84s2 -Seed 2 -Base g2-b82s2_p_ep4
   & .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b85s2 -Seed 2 -Base g2-b83s2_p_ep4
   ```

   Der erste `-DryRun` muss im A1-Befehl `--base-epochs 6` zeigen. Danach die Arenen t15 und t16 mit BEIDEN Seeds
   genau wie in Abschnitt 7 (vier Laeufe, je vorher `-DryRun`, dann die zwei Auswertungen, gepoolt ueber 80 Bloecke).
   Abschnitt 7, letzter Absatz ("Fehlt einem Arm ein Seed"), greift nicht mehr. Kein Verdikt hier.
4. Den bestehenden Bericht `tools/chains/entity_g2_stage2_stage3_report.md` um die vier A1 (Abschnitt 8) und t15 /
   t16 ergaenzen; die Standwahl-Tabelle nach der alten Regel bleibt darin stehen.
5. Danach weiter mit `tools/chains/entity_g2_b87_seed3_remote.md`.

## 7. Arenen t15 und t16

Wie t9 bis t13 und t17: Seite A = g2-b28sN, Seite B = Kandidat, 200 Paare fester Laenge @400, Blockgroesse 5, nativ,
14 Threads, `sequential`; nichts daneben. Vorgaben der Kette nicht aendern. Vorher jeweils `-DryRun`; die Kette muss
fuer BEIDE Seiten melden "ist ein gemeinsames Netz" und "Specs: ... (gleich)".

```
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t15 -A g2-b28s1 -B g2-b84s1 -Seed 1
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t15 -A g2-b28s2 -B g2-b84s2 -Seed 2
python -X utf8 tools/probes/towers_arena_block_summary.py t15 g2-b84
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t16 -A g2-b28s1 -B g2-b85s1 -Seed 1
& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t16 -A g2-b28s2 -B g2-b85s2 -Seed 2
python -X utf8 tools/probes/towers_arena_block_summary.py t16 g2-b85
```

(Seit 2026-12-09 gegenstandslos, siehe 6a.) Fehlt einem Arm ein Seed (Abschnitt 5, Fall 5): die Arena des anderen Seeds trotzdem fahren und das Fehlen im
Bericht nennen; die gepoolte Lesung entfaellt dann fuer diesen Tag.

Empfohlene Reihenfolge fuer die Nacht: Abschnitt 4 ganz (vier Trainings), dann 5 und 6 je Lauf, dann 7. Eine
Arena darf NICHT neben einem Training laufen.

## 8. Bericht

In eine NEUE Datei `tools/chains/entity_g2_stage2_stage3_report.md`:

- Git-Stand (`git rev-parse HEAD`), Ergebnis der Pruefung aus Abschnitt 2, Hash-Pruefung aus Abschnitt 3;
- je Trainingslauf: die drei Pruefungen aus Abschnitt 4, `epoch_history` je Epoche (`policy_val_loss`,
  `value_val_brier`, `value_val_loss`, Train-Verluste), `laufzeit` mit GPU-Name, Nebenlast ja / nein;
- je Lauf die Tabelle und die Wahl aus Abschnitt 5;
- je A1: beste Epoche je Block und Laufzeit aus `round_block_posttrain_<Version>.json`, Paritaet (`bestanden`,
  groesste Abweichung);
- je Tag die Ausgabe von `towers_arena_block_summary.py` woertlich (gepoolte Margin, SE, z, je Seed, je Runde),
  Siege und Punkte je Seite und Seed, Strafleiste, Spalten und Plattenpunkte aus den `columns`- und
  `plate_points`-Artefakten, Laufzeit je Seed mit Threads und Sekunden je Partie (unter Nebenlast als GEBREMST
  markieren).

Lesung (steht fest, nicht hier entscheiden): je Tag gepoolt ueber beide Seeds, 80 Bloecke; z >= 2 GEWINN, z <= -2
VERLUST, dazwischen kein Unterschied nachgewiesen. Obermarke zum Einordnen: g2-b30 gegen g2-b28 mit z +2,25.

## 9. Danach

Alles bleibt lokal liegen; geholt werden die Staende `models/alphazero_g2-b8[2-5]s*`, die Manifeste
`models/manifest_train_g2-b8[23]s*`, die Specs, unter `evaluations/artifacts/` alles mit `stage3_val_eval_`,
`round_block_posttrain_g2-b8[45]`, `entity_native_margin_parity_g2-b8[45]`, `towers_a1_t15_`, `towers_a1_t16_` und
der Bericht. Weiter mit `tools/chains/entity_g2_b07_remote.md`. Die Stauchung ist ein eigener, spaeterer Schritt der
Hauptsitzung und gehoert nicht zu diesem Auftrag.
