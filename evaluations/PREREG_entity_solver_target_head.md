<!-- STATUS: ENTSCHIEDEN | Frage: Lernt das Netz ohne Loeser-Eingaben (S4) die Loeser-Bewertung ueber einen Hilfskopf im Training und holt damit den Einbruch von g3-b14 (Margin -6,65) auf? | Beleg: NEIN, auch mit doppeltem Signal. Rumpfstand Epoche 2 (par.10.3) und Epoche 4 (g3-b29, par.11.2: gegen g3-b14 gepoolt -0,06, SE 0,75, z -0,08) nicht getragen; die Information wird im Spiel nicht genutzt, der Kopf ist als Hebel erledigt. Gast-Knoepfe zurueckgebaut (par.10.4, par.11.2). -->
<!-- OFFEN: Nutzer-Freigabe zum Loeschen der Ketten tools/chains/entity_g3_b29.ps1 und entity_g3_b29_arena.ps1 (Rueckbau-Rest, par.11.2) -->


# PREREG: Loeser-Bewertung als Lernziel (Hilfskopf) fuer das Netz ohne Loeser-Eingaben

Gehoert zu `PREREG_entity_net_tiling.md` par.4i-f (S4: Netz ohne die 92 Loeser-Werte im Eingang).

## par.0 Herkunft

Nutzer 2026-12-15 (an die g3-Sitzung, von dort uebergeben): *"kannst du die bewertung nicht als eigenes record feld
mitnehmen und dennoch mit löser erzeugen? weil eigentlich soll das netz vom löser lernen"*, dann *"wenn er trägt und
hilft können wir durchaus einen kopf dafür bauen"*. Damit ist die Regel "keine neuen Koepfe" (Nutzer 2026-09-14) fuer
diesen Fall gelockert, unter der Bedingung, dass der Kopf in der Arena traegt. Auftrag zur Prereg: Nutzer 2026-12-15
(*"schreib die Prereg für den Löser-Kopf"*).

## par.1 Frage in Klartext, und warum es dafuer einen Kopf braucht

Heute (g3-b01) SIEHT das Netz die Loeser-Bewertung: 92 Zahlen im Eingang, je Spieler die vom Loeser erwarteten
Rundenpunkte (`estimated_score`, 2 Werte) und die Vorschau, welche Felder der Loeser in dieser Runde belegen wuerde
(Tiling-Projektion, 90 Werte). S4 nimmt diese 92 Zahlen aus dem Eingang. g3-b14 ist dieses Netz, und es verliert gegen
g3-b01 gepoolt 6,65 Punkte je Partie (z -9,4; `PREREG_entity_net_tiling.md` par.4i-f, "BEFUND g3-b14").

"Vom Loeser lernen" heisst hier: das Netz soll im Training diese Zahlen selbst VORHERSAGEN, ohne sie im Spiel gezeigt
zu bekommen. Eine Vorhersage braucht einen Ausgang, an dem der Fehler gemessen und zurueckgegeben wird; dieser Ausgang
ist der Kopf, eine kleine Ausgabeschicht auf dem gemeinsamen Rumpf. Der Kopf selbst wird im Spiel NICHT gebraucht: sein
Nutzen ist, dass der Rumpf lernt, die Information zu bilden, die vorher von aussen kam. Der Export laesst ihn weg.

Die Alternative OHNE Kopf ist, die 92 Werte im Eingang zu lassen (also g3-b01, kein S4). Ein eigenes Record-Feld ist
nicht noetig: die Werte entstehen beim Merkmalsbau aus dem Spielzustand (`engine/src/features.rs:1491` fuer
`estimated_score`, `features.rs:685-686` fuer die Projektion) und lassen sich fuer jedes vorhandene Record nachrechnen
(Herleitung aus dem Code: der Bestands-Encoder ohne `MOSAIC_NO_SOLVER_INPUTS` erzeugt genau diese Werte; der Bau
prueft es an einer Stichprobe).

## par.2 Was dazu bekannt ist

- Die Loeser-Werte sind teuer: 96 Prozent der Zeit des Merkmalsbaus (n 1.038 Zustaende, 158 gegen 5,7 Mikrosekunden je
  Zustand; `docs/measured_runtimes.md`, S4-Kostenmessung). Anteil an der Partiezeit NICHT gemessen.
- Vorbild fuer einen Kopf nur im Training: `opp_points_head` im Arm g2-b39, Export ohne ihn
  (`engine/py/entity_towers_net.py:12-15`). Ob er getragen hat, ist hier NICHT nachgelesen.
- Gradientenfluss im Turm-Netz (`entity_towers_net.py:22-24`): `points` und Policy schreiben in die geteilte Basis,
  der Wert-Turm liest die Basis abgekoppelt (`base.detach()`). Ein Loeser-Kopf an der Basis formt also, was der
  Wert-Turm liest, ohne dass der Wert-Verlust selbst die Basis bewegt.
- Frueherer Versuch, Wissen per Lernziel ins Netz zu bringen: Destillation Block H, Platten unbewegt (Gedaechtnis,
  NICHT nachgelesen; `PREREG_corpus_distillation.md` pruefen, bevor die Auswertung sich darauf beruft).

## par.3 Bauform (Entwurf; Bau erst auf Nutzer-Wort)

- **Kopf:** eine Ausgabeschicht an der geteilten Basis (gleiche Stelle wie `points_head`), 92 Ausgaenge in der
  Reihenfolge der entfernten Eingangswerte. Nur im Training; Export und Engine unveraendert, damit kein Wheel-Neubau
  und keine Anker-Pruefung.
- **Ziel:** die 92 Werte des Bestands-Encoders fuer denselben Zustand, im Cache-Bau neben dem S4-Vektor erzeugt.
  Skalierung wie im Eingang (`estimated_score` / 100).
- **Verlust:** quadratischer Fehler, Projektion und `estimated_score` als zwei Gruppen. Gewicht NICHT von Hand: erst
  Unsicherheits-Gewichtung (Kendall), dann Gradientennormen pruefen (Projekt-Regel "Keine ungemessenen Handwerte").
- **Code-Ort:** eigenes Modul `engine/py/solver_target_head.py` mit `solver_target_head_config_error`; `train.py` und
  `engine/py/corpus_dataset.py` bekommen nur Option, Vorab-Pruefung und je einen Aufruf (CLAUDE.md "Ausfuehrungsdateien
  wachsen nicht mit jedem Arm").
- **Default aus heisst bitgleich:** SHA-256 der Gewichte nach einer Epoche mit festem Seed, ohne Knopf vorher/nachher.
- **Bauaufgaben vor dem Training (nicht geprueft):** (1) welche Netzklasse g3-b14 nutzt (Turm-Netz oder gemeinsames
  Netz) und wo dort die Basis endet; (2) Wertebereich der 90 Projektionswerte (Anteile oder 0/1), daraus die
  Verlustform der Gruppe; (3) Cache: Platzbedarf von 92 Zusatzwerten je Zustand; (4) Stichprobe: Ziel gleich den
  Eingangswerten von g3-b01 fuer dieselben Zustaende.

## par.4 Arm und Kennungen

- **g3-b19sN, N = 1, 2** (vor dem Schreiben gegreppt, frei). Rezept, Warmstart, Korpus, Epochen und Seeds wie g3-b14sN
  (`models/manifest_train_g3-b14s1_p_20261214_234135.json`, Rezept `models/entity_g3_train.recipe.json`); einziger
  Unterschied ist der Kopf. Folgeschritte der b14-Kette (A1-Rundenbloecke, Paritaet) wie dort.

- **Umbenannt 2026-12-15 von g3-b15 auf g3-b19:** g3-b15 ist auf dem Zweig `engine-g3-branches` fuer W0 aus Ast W vergeben
  (`PREREG_entity_search_knobs.md` dort, Nutzer-Entscheid 2026-12-14); der Grep vor dem Bau lief nur gegen `main`.
  g3-b19 ist gegen alle lokalen Zweige gegreppt und frei. Kette, Rezeptklasse, Arena-Kette und Status heissen
  seitdem b19; Tags und Arena-Seeds unveraendert.

## par.5 Abnahme (festgelegt VOR dem Lauf)

- **Offline, nur Diagnose:** Vorhersageguete des Kopfs auf dem Val-Satz (R2 von `estimated_score`, Fehler der
  Projektion). Entscheidet nichts.
- **Arena 1, traegt der Kopf?** g3-b19sN (B) gegen g3-b14sN (A), Seed gegen Seed, gleiche Spec beider Seiten wie die
  b14-Arena (p2, ohne ST), damit der Einbruch -6,65 die Bezugsgroesse bleibt. Blockgroesse 5, 40 Bloecke je Seed,
  gepoolt 80. **Traegt:** gepoolte Margin B-A positiv mit z >= 2. Sonst NICHT getragen.
- **Arena 2, nur wenn Arena 1 traegt: wie viel vom Einbruch holt er auf?** g3-b19sN gegen g3-b01sN, gleiche Form.
  Bericht: Margin und Anteil an -6,65; kein eigenes Tor, Folge entscheidet der Nutzer.
- Pflichtberichte: die sechs Standard-Kennzahlen, Arena je Runde, Tiling-Punkte und Chips je Runde.
- Tags und Arena-Seeds beim Bau vergeben (vorher greppen).

## par.6 Rueckbau

Traegt der Kopf nicht: Knopf, Modul, Tests und Cache-Erweiterung werden im selben Zug entfernt, oder mit Begruendung
als "bleibt" hier eingetragen.

## par.7 Bau und Laufregistrierung (2026-12-15, Nutzer: *"als bau den kopf und registrier den lauf"*)

Nutzer dazu: *"der löser ist eigentlich nur eine krücke ohne weitsicht. eine krücke damit das netz lernen kann wie es
funktioniert. und der löser kostet laufzeit."* Gebaut von einem Subagenten, vom Koordinator nachgeprueft wie unten markiert.

**Bauaufgaben par.3, erledigt:**
1. Netzklasse: g3 nutzt das gemeinsame `MosaicEntityNet` (kein `towers` im Rezept; Agentenbefund). Der Kopf liest die
   Ausgabe von `model.fusion`, wo auch `points_head` ansetzt; er haengt als Forward-Hook am Modell und liegt NICHT im
   `state_dict` (Linear 512-64, ReLU, Linear 64-92; 38.814 Parameter samt 2 Kendall-s; Agentenbefund).
2. Wertebereich: die 90 Projektionswerte sind nur 0 oder 1 (Koordinator, n 200 Zufallszeilen aus
   `data/.cache_g3_26k_chip0.h5`; Agent n 3.000, Anteil der Einsen 5,4 Prozent). Darum BCE fuer diese Gruppe, MSE fuer
   die 2 `estimated_score`-Werte (Bereich -0,12 bis 0,40, Agent).
3. Cache: entfaellt. Der Rumpf trainiert auf dem Cache von g3-b01 (890 Werte, 4.815.865 Zeilen); `cut_batch` schneidet
   im Batch die Spalten `neural_net.SOLVER_INPUT_INDICES` als Ziel heraus, das Netz sieht 798. Cache-Schluessel
   unveraendert.
4. Stichprobe: nach dem Schnitt sind die Zeilen gleich denen des b14-Caches `data/.cache_g3_26k_chip0_nosolver.h5`
   (Koordinator: 200 Zufallszeilen, 0 abweichend; Agent: 3.000 Zufallszeilen plus erste und letzte 1.000, 0 abweichend,
   gleiche Zeilenzahl und Reihenfolge). Mit gleichem Seed sehen b19 und b14 also dieselben Batches (der Kopf wird in
   `fork_rng` angelegt, globaler Zufallsstrom unberuehrt; Test).

**Bauform:** Modul `engine/py/solver_target_head.py` (Knopf `MOSAIC_SOLVER_TARGET_HEAD`, Schnitt, Kopf, Verlust,
`solver_target_head_config_error`), `train.py` +22/-1 Zeilen (Aufrufe, Vorab-Pruefung), Rezeptklasse `b19` in
`models/entity_g3_train.recipe.json` (Cache von b01, env `MOSAIC_SOLVER_TARGET_HEAD` 1 und `MOSAIC_NO_SOLVER_WARMSTART`
slice). Kendall-Gewichtung aus `engine/py/loss_weighting.py`, je Gruppe ein s, Start s = 0. Gradientennormen Kopf gegen
Policy (an den Fusions-Features und an `flat_branch.0.weight`) alle 100 Batches, je Epoche eine Logzeile "Loeser-Kopf
Epoche N". Folgestufen (A1, Stufe 1, Stufe 2, Export, Paritaet) laufen wie bei b14 mit `MOSAIC_NO_SOLVER_INPUTS` 1 auf dem
798er-Checkpoint; dafuer neue Option `--train-cache-file` in `tools/probes/round_block_probe.py` (nur erlaubt mit
`MOSAIC_SOLVER_TARGET_HEAD` 1 im Manifest und `MOSAIC_NO_SOLVER_INPUTS` 1 in der Shell) und Parameter `-TrainCache` in
`tools/chains/g3_block_stages.ps1` (ohne ihn unveraendert).

**Pruefungen:**
- Tests: `tools/tests/test_solver_target_head.py` 16 Tests, mit `test_train_recipe` 38 Tests OK (Koordinator,
  `python -X utf8 -m unittest`); `test_round_block_probe` 25 OK (Koordinator).
- Default aus bitgleich: Mini-Training (9 Dateien, 1 Epoche, Seed 7, 63 Batches), SHA-256 ueber alle 66 Tensoren vor und
  nach dem Umbau gleich (`4f1c0965...`; Agentenbefund, nicht wiederholt).
- Mini-Training mit Knopf (Agent): Trainings-BCE 0,632 auf 0,492, MSE 0,0232 auf 0,0099 in 2 Epochen zu 63 Batches.
  Gradientennorm Kopf zu Policy an den Fusions-Features 0,285 und 0,084 (je eine Messung, Smoke).
- Folgestufen am Mini-Checkpoint (Agent): A1, Stufe 1, Stufe 2, Export (`flat_input` 798) Exit 0, Paritaet BESTANDEN
  (Value 2,0e-06, Policy 3,1e-05). `-DryRun` der Kette Seed 1 ohne Warnung ausser "GPU belegt" (Koordinator).
- **Risiko, vor dem Lauf bekannt:** die Kendall-s lernen mit der Rezept-Lernrate 5e-05; im Mini-Lauf blieben sie nahe 1
  (1,006/0,997 nach 126 Schritten). Ob sie im echten Lauf (4 Epochen) wandern, ist offen; bleiben sie bei 1, war das
  Gewicht faktisch 1,0. Das wird beim Auswerten aus dem Log berichtet, nicht vorher von Hand geaendert.
- **Erste Pruefung im echten Lauf:** findet A1 den Val-Cache (`data/.cache_d56363ad2478.h5` liegt fuer die b14-Umgebung;
  dass b19 denselben Schluessel ergibt, ist Herleitung des Agenten).
- Die Kopfgewichte werden nicht gespeichert; die Vorhersageguete (Val-R2, Val-BCE je Epoche) steht nur im Trainingslog.

**Lauf (registriert, Start durch den Koordinator):**
- Training: `pwsh -NoProfile -File tools/chains/entity_g3_b19.ps1 -Seed <N>`, N = 1, 2 (GPU; Rumpf wie b14 4 Epochen,
  Rumpfstand Epoche 2, dann Folgestufen). Status `logs/g3_b19_s<N>.status`.
- Arena 1: `pwsh -NoProfile -File tools/chains/entity_g3_b19_arena.ps1 -Seed <N> -Ref b14`, Tags/Seeds t83/20261405 (s1),
  t84/20261406 (s2), vor dem Bau gegreppt, frei. Status `logs/g3_b19_vs_b14_arena_s<N>.status`.
- Arena 2 (nur wenn Arena 1 traegt): `-Ref b01`, t85/20261407 (s1), t86/20261408 (s2).
- Abnahmeregeln par.5 unveraendert.

## par.10 Ergebnis

### par.10.1 Trainingsbefund des Kopfs (2026-12-15, kein Verdikt)

Quelle: Zeilen "Loeser-Kopf Epoche N" der Terminal-Ausgabe, von der g3-Sitzung nach `logs/g3_b19_solver_head_epochs.txt`
gezogen (Datei nicht im Repo). Gradientennormen: 189 Stichproben je Epoche (alle 100 Batches); Val: 197.992 Zeilen des
Val-Satzes. Weiterverwendet wird der Rumpfstand der EPOCHE 2 (wie bei b14), deshalb steht Epoche 2 vorn.

| Seed | Epoche | Kendall-Gewicht Schaetzwert / Projektion | Kopf zu Policy, Gradientennorm an Fusion / `flat_branch.0` | Val-R2 Schaetzwert | Val-BCE Projektion (konstant 0,206) |
| --- | --- | --- | --- | --- | --- |
| s1 | 2 | 6,46 / 4,12 | 0,115 / 0,098 | 0,736 | 0,120 |
| s1 | 4 | 34,58 / 4,98 | 0,216 / 0,190 | 0,795 | 0,100 |

s2 liegt in Gewichten und Trainingsverlusten auf drei Stellen gleich (Epoche 2: 6,46 / 4,09; Epoche 4: 34,58 / 4,95);
Gradientennormen und Val-Werte von s2 sind hier nicht abgeschrieben.

- Die Kendall-Gewichte WANDERN (Risiko aus par.7 nicht eingetreten): beide steigen, das Gewicht der Schaetzwerte
  stetig (Faktor rund 2,4 je Epoche), weil sein MSE sehr klein ist (0,0014 in Epoche 2).
- Trotzdem ist das Signal des Kopfs am Rumpf klein: rund ein Zehntel der Policy-Gradientennorm im weiterverwendeten
  Stand (Epoche 2), ein Fuenftel in Epoche 4.
- Der Kopf lernt die Loeser-Werte gut, aber nicht vollstaendig: R2 0,74 fuer die erwarteten Rundenpunkte, BCE der
  Feldvorschau 0,120 gegen 0,206 fuer die konstante Basisrate (5,3 Prozent Einsen).
- Lesart (Herleitung, nicht geprueft): traegt die Arena nicht, sind zwei Erklaerungen offen, ein zu schwaches Signal
  (Gradient ein Zehntel) oder eine Information, die das Netz trotz guter Vorhersage im Spiel nicht nutzt. Ein spaeterer
  Rumpfstand (Epoche 4) wuerde das trennen helfen.


(leer)

### par.10.2 Arena 1, Seed 1 (t83) und Abbruch von Seed 2 (2026-12-15)

**Seed 1 (t83, g3-b19s1 gegen g3-b14s1, 200 Paare = 400 Partien, Block 5, Arena-Seed 20261405):** Margin B minus A
(B = g3-b19s1) **-0,12 Punkte je Partie, SE 0,95, z -0,1** (40 Bloecke, aus `per_pair_scores` nachgerechnet), Siege
B:A 186:214. Artefakt `g3_b19_vs_b14_t83_p2_g3-b19s1_vs_g3-b14s1_s20261405_fixed200.json` plus Runden, Spalten,
Plattenpunkte, Chips.
- Runden (B minus A je Brett): Saldo R1 -0,73 (z -5,6), R2 +0,11, R3 +1,01 (z +2,1), R4 +0,35, R5 -0,73 (z -1,4),
  gesamt +0,01. Auffaellig ist eine VERSCHIEBUNG, kein Gewinn: b19 nimmt in R1 mehr Strafe (+0,67, z +6,1) und in R3
  weniger (-0,88, z -3,6); Tiling-Punkte ueber alle Runden -1,02 (z -1,3).
- Sechs Kennzahlen (je Partie, A minus B): eigene Punkte +0,12, Platten +0,17, Strafleiste (Boden) +0,28, Tiling-
  Platzierung +1,02, Spezial-Bonus -0,29; volle Spalten B 0,955 gegen A 0,938. Kein Posten mit klarem Abstand.
- **Seed 2 (t84) abgebrochen** bei Block 20 von 40 (Nutzer: *"ich brauch die maschine"*, uebermittelt von der
  g3-Sitzung); kein Artefakt, Status `logs/g3_b19_vs_b14_arena_s2.status` ABGEBROCHEN. Laut Log stand es 99:101 Siege
  (nicht nachgerechnet). Neustart nur auf Nutzer-Wort; die Kette bricht nicht ab, weil kein Artefakt liegt.
- Kein Verdikt: par.5 verlangt die gepoolten 80 Bloecke. Seed 1 allein spricht gegen einen Effekt in der Groesse des
  Einbruchs (-6,65): dessen Zehntel laege schon unter einem SE.

### par.10.3 VERDIKT: nicht getragen (2026-12-15, Nutzer: *"Ja, registrieren"*)

Abweichung von par.5, vom Nutzer entschieden: Seed 2 (t84) wird nicht zu Ende gespielt, das Verdikt steht auf 60 statt
80 Bloecken. Begruendung (Nutzer: *"hätte meiner meinung nach nur sinn gehabt wenn es einen positiven effekt gezeigt"*):
- Seed 1 (t83, 40 Bloecke): -0,12 Punkte je Partie, SE 0,95 (par.10.2).
- Seed 2 (t84), aus dem Zwischenstand `g3_b19_vs_b14_t84_p2_g3-b19s2_vs_g3-b14s2_s20261406_fixed200.json.partial.json`
  nachgerechnet (Rolle `NetzB` = g3-b19s2 laut `config.name_b`; Einheit Punkte je Partie, Mittel der beiden Partien
  eines Paars, Block 5 Paare): 20 Bloecke = 100 Paare, **-0,34, SE 1,14, z -0,3**. Siege g3-b19 nach eigener Zaehlung
  103, laut Zwischenstand 101 (Abweichung nicht geklaert, die Margin haengt nicht daran).
- Rechnung zur Aussichtslosigkeit (Herleitung): "traegt" verlangt gepoolt z >= 2; bei einem gepoolten SE von rund 0,7
  waeren das rund +1,4 Punkte je Partie ueber 80 Bloecke. Bisher stehen 40 x (-0,12) + 20 x (-0,34) = -11,6 Block-Punkte;
  die restlichen 20 Bloecke muessten im Mittel rund +6 Punkte je Partie bringen, fast den ganzen Einbruch.

**Folgen:**
- Arena 2 (gegen g3-b01, t85/t86) entfaellt nach par.5. Die Tags t85/t86 und die Arena-Seeds 20261407/08 bleiben
  ungenutzt.
- Der Zwischenstand von t84 bleibt liegen; ein `--resume` waere moeglich (`tools/paired_gating.py`), die Kette
  `tools/chains/entity_g3_b19_arena.ps1` reicht es aber nicht durch.
- Lesart (Herleitung, nicht geprueft): der Kopf lernt die Loeser-Werte gut (par.10.1), sein Signal am Rumpf ist im
  weiterverwendeten Stand nur ein Zehntel der Policy. Ob ein staerkeres Signal (Rumpfstand Epoche 4) etwas aendert, ist
  NICHT gemessen und ohne Nutzer-Wort nicht vorgesehen.
- Rueckbau (CLAUDE.md "Ausfuehrungsdateien wachsen nicht mit jedem Arm"): offen, Nutzer-Entscheid zwischen Rueckbau
  und "bleibt" (Zeile 2).

### par.10.4 Rueckbau (2026-12-15, Nutzer: *"Ja, zurückbauen"*)

Entfernt: `engine/py/solver_target_head.py`, `tools/tests/test_solver_target_head.py`, die Ketten
`tools/chains/entity_g3_b19.ps1` und `entity_g3_b19_arena.ps1`; zurueckgesetzt auf den Stand vor dem Bau (Commit
`5039785a^`): `train.py`, Rezeptklasse `b19` in `models/entity_g3_train.recipe.json`, Option `--train-cache-file` in
`tools/probes/round_block_probe.py`, Parameter `-TrainCache` in `tools/chains/g3_block_stages.ps1`. Diese vier Dateien
sind danach inhaltsgleich zu `5039785a^` (`git diff` leer), damit gilt "Default aus bitgleich" ohne neue Messung.
`test_train_recipe`, `test_round_block_probe`, `test_no_solver_inputs`: 63 Tests OK. Der Bau ist in der Historie
(`5039785a`, `7ae5b946`, `f6f1295e`) wiederherstellbar. Modelle, Manifeste und Arena-Artefakte von g3-b19 und der
t84-Zwischenstand bleiben liegen (Loeschen nur auf eigenes Wort).

## par.11 Folgearm: Rumpfstand Epoche 4 (staerkeres Signal), registriert VOR dem Lauf

**Herkunft:** Nutzer 2026-12-17 (Netz-Tiling-Sitzung): *"ja, epoche 4 mitmessen. dann haben wir denk ich eine
umfassende messreihe"*. Teil der Hebel-Reihe in `PREREG_entity_net_tiling.md` par.4i-h-5 ("Die drei Hebel schon in
g3", Hebel 3). Die Lesart in par.10.3 liess zwei Erklaerungen offen: zu schwaches Signal am Rumpf (Kopf-Gradient ein
Zehntel der Policy in Epoche 2) oder Information, die das Netz trotz guter Vorhersage im Spiel nicht nutzt. Epoche 4
traegt das doppelte Signal (ein Fuenftel, par.10.1) und trennt die beiden.

**Arm:** Rumpf `models/alphazero_g3-b19sN_p_ep4.pth` (beide Seeds vorhanden, gelistet 2026-12-17), sonst Folgestufen
(A1-Rundenbloecke, Stufe 1/2, Export, Paritaet) genau wie bei g3-b19, mit `MOSAIC_NO_SOLVER_INPUTS` 1 auf dem 798er-Cache
`data/.cache_g3_26k_chip0_nosolver.h5` (Cache von g3-b14). Kennung: **g3-b29sN** (gegrept frei 2026-12-17: keine Datei unter `models/`, `evaluations/artifacts/`, `data/`, kein
Verweis unter `evaluations/` und `tools/`, keine Fundstelle in der Git-Historie). In den Abnahmen unten steht "neues
bXX" fuer g3-b29sN.

**Bau-Fragen, aus dem Code beantwortet (2026-12-17, nichts ausprobiert):**
1. *Laedt der ep4-Checkpoint ohne Kopfmodul?* Ja: der Kopf lag NICHT im `state_dict` des Modells
   (`5039785a:engine/py/solver_target_head.py` Zeile 8 "nicht exportiert", Zeile 36 `CTX_ATTR`, "KEIN Modul: nicht im
   state_dict"); der Lader nimmt ohnehin `strict=False` (`engine/py/neural_net.py:2794-2807`). Ueberzaehlige
   Kopf-Schluessel gibt es also nicht.
2. *Reicht der b14-Cache fuer die Blockstufen ohne Wiederherstellung?* Der Cache ja (b19 lief genau so:
   `124d80ef^:tools/chains/entity_g3_b19.ps1` Zeile 79, `$s4Cache` = 798er-Cache von g3-b14), der Code nein:
   `round_block_probe.py` liest den Cache aus der Rezeptklasse und gleicht Rezept gegen Trainings-Manifest ab
   (`recipe_settings`, `tools/probes/round_block_probe.py:769 ff.`); das Manifest von g3-b19 nennt den 890er-Cache. Darum
   kommen als GAST zurueck: Option `--train-cache-file` (`round_block_probe.py`, aus `5039785a`), Parameter `-TrainCache`
   (`tools/chains/g3_block_stages.ps1`), Rezeptklasse `b19` (`models/entity_g3_train.recipe.json`). Ungeprueft: ob
   `resolve_env_and_recipe` am Manifest-Eintrag `MOSAIC_SOLVER_TARGET_HEAD` 1 scheitert, seit der Knopf aus dem Code
   ist (beim Bau lesen, nicht ausprobieren).

**Abnahme (festgelegt vor dem Lauf):**
- **Arena 1, wie par.5:** neues bXX (B) gegen g3-b14sN (A), Spec p2 ohne ST, 40 Bloecke je Seed, gepoolt 80, Block 5.
  Traegt: gepoolte Margin B-A positiv mit z >= 2. Sonst NICHT getragen; dann gilt fuer den Kopf die zweite Erklaerung
  (Information wird nicht genutzt), und der Kopf ist als Hebel erledigt.
- **Arena 2, Einordnung in die Hebel-Reihe (Bericht, kein eigenes Tor):** neues bXX mit ST gegen g3-b18sN @400 in der
  Form von t91/t92 und mit DEREN Arena-Seeds (20261433/34), gepaart je Block gegen t91/t92 (g3-b20sN mit ST); Differenz
  mit SE ueber 80 Bloecke, wie H1 und H2 in `PREREG_entity_net_tiling.md` par.4i-h-5.
- Pflichtberichte wie par.5. Tags und Arena-Seeds beim Bau greppen.

**Ablauf:** Blockstufen auf der GPU der HAUPTMASCHINE nach 3f s2 und dem `round_block_probe`-Vergleich (Koordinator
2026-12-17); die vier Arenen auf der ZWEITMASCHINE ueber eine eigene Anweisungsdatei, Start durch den Nutzer, Netze per
Pruefsummenliste.

**Rueckbau gehoert zum Verdikt** (CLAUDE.md "Ausfuehrungsdateien wachsen nicht mit jedem Arm"): die drei Gast-Stellen
gehen mit dem Verdikt wieder raus oder werden mit Begruendung als "bleibt" eingetragen. Default aus bitgleich: ohne
`--train-cache-file` bzw. `-TrainCache` aendert sich nichts (Beleg beim Bau: bestehende Tests plus ein Lauf der
Blockstufe ohne Option, SHA der Gewichte gegen einen Lauf auf HEAD).

### par.11.1 Bau und Blockstufen (2026-12-17)

- Blockstufen beider Seeds auf der HAUPTMASCHINE fertig (`tools/chains/entity_g3_b29.ps1`): Wanduhr s1 3.442 s, s2
  3.102 s, GEBREMST (neben der Arena t97); Artefakt `evaluations/artifacts/g3_b29_runtime_s<N>.json`.
- Paritaet `evaluations/artifacts/entity_native_margin_parity_g3-b29s<N>.json`: `bestanden` true in beiden Seeds.
- ONNX SHA-256: s1 `596bdd1d...`, s2 `01f3d8da...` (voll in der Anweisung); Specs byte-gleich zu g3-b19sN.
- Arenen: Kette `tools/chains/entity_g3_b29_arena.ps1` (`-Ref b14`: t98/t99, Arena-Seeds 20261438/39, ohne ST;
  `-Ref b18`: t100/t101, Arena-Seeds 20261433/34 wie t91/t92, Seite B mit ST), Trockenlauf aller vier Befehle gruen.
  Anweisung fuer die ZWEITMASCHINE: `tools/chains/entity_g3_h3_arena_remote.md`. Die Kette ist Teil des Rueckbaus.

### par.11.2 ERGEBNIS: Epoche 4 traegt NICHT (2026-12-18)

**Verdikt nach der Leseregel par.11: NICHT getragen.** Gepoolte Margin B-A in Arena 1 -0,06 (SE 0,75, z -0,08), weit
von z >= 2. Damit gilt die zweite Erklaerung aus par.10.3: die Loeser-Information wird im Spiel nicht genutzt, auch
mit doppeltem Signal am Rumpf. Der Loeser-Lernziel-Kopf ist als Hebel erledigt.

Herkunft: vier Arenen auf der ZWEITMASCHINE (Kette `tools/chains/entity_g3_b29_arena.ps1`, Status fertig t98
2026-12-18 00:50, t99 01:26, t100 02:12, t101 02:57), ueber die Freigabe gelesen (Nutzer 2026-12-18: *"Du liest die
Freigabe"*); alle 28 Dateien gegen `evaluations/artifacts/g3_b29_arenas.sha256` gleich. Nachgeprueft in den
Spec-Kopien: alle Seiten `tiling_value_select` 1, `single_pass_other_val` 0, main 565; `tiling_leaf_enumeration` 1 nur
bei g3-b29sN in Arena 2. Grundmenge 200 Paare (400 Partien) je Lauf, Einheit Punkte je Partie, B minus A, Block 5
Paare, @400 auf beiden Seiten, 16 Threads, Nebenlast nicht gemeldet.

**Arena 1 (Tor): g3-b29sN ohne ST (B) gegen g3-b14sN (A).** Aus `per_pair_scores` nachgerechnet, gleich
`avg_score_b - avg_score_a`:

| Seed | Tag | Margin B-A | SE | z | Bloecke | Wanduhr s | s je Partie |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | t98 | -0,15 | 0,97 | -0,16 | 40 | 2.075,9 | 5,19 |
| 2 | t99 | +0,03 | 1,16 | +0,02 | 40 | 2.013,7 | 5,03 |
| gepoolt | | **-0,06** | 0,75 | -0,08 | 80 | | |

Pflichtberichte (par.5), Seite B minus Seite A, Seed 1 / Seed 2:
- Arena je Runde (Netto): R1 -0,66 / +0,74, R2 +0,67 / +0,73, R3 +2,84 / +1,90, R4 -0,25 / +0,66, **R5 -2,40 / -2,86**.
  g3-b29 gewinnt R3 in beiden Seeds und gibt es in Runde 5 wieder ab (Beschreibung, nicht getestet).
- Spalten: volle Spalten +0,05 / -0,03, Spalten >= 4 -0,04 / -0,14. Reihen: volle Reihen -0,05 / +0,01,
  Reihenfuellung -0,33 / -0,56. Strafleiste -0,16 / -1,79 (g3-b29 weniger Strafe). Eigene Punkte -0,15 / +0,02.
  Margin -0,15 / +0,03.
- Plattenpunkte A minus B gesamt 0,35 / 1,15 (g3-b14 etwas mehr); je Kriterium groesste Posten Diagonale Reihen
  +0,37 / +0,62 (in beiden Seeds gleichgerichtet), Mehrfarbige Felder +0,04 / +1,35, Vertikale Reihen -0,10 / +0,83.
- Chips (gepaart B-A, Block-t): Komplettierungen gesamt -0,14 / -0,14 (t -2,4 / -2,3), in R5 -0,08 / -0,23; ausgegeben
  -0,13 / -0,03, unbenutzt am Ende +0,13 / +0,03. g3-b29 komplettiert in beiden Seeds weniger.

**Arena 2 (Bericht, Einordnung in die Hebel-Reihe): g3-b29sN mit ST gegen g3-b18sN @400, gepaart je Block gegen
t91/t92 (g3-b20sN mit ST, gleiche Seite A, gleiche Arena-Seeds 20261433/34).** Auswertung
`tools/probes/paired_reference_arena_summary.py`, Ergebnis `evaluations/artifacts/g3_h3_arena2_paired_vs_t91_t92.json`:

| Seed | Margin g3-b29 (t100/t101) | Margin g3-b20 (t91/t92) | gepaart je Block | SE | z |
| --- | --- | --- | --- | --- | --- |
| 1 | -7,81 | -5,56 | -2,25 | 1,42 | -1,59 |
| 2 | -11,66 | -4,90 | -6,77 | 1,23 | -5,52 |
| gepoolt (80 Bloecke) | -9,74 | -5,23 | **-4,51** | 0,97 | -4,67 |

g3-b29 liegt gegen den Champion g3-b18 deutlich unter dem DAgger-Schueler g3-b20, vor allem ueber R4 (Netto
-3,66 / -3,29 gegen t91/t92). Eigene Punkte -1,79 / -4,23 unter g3-b20, volle Spalten -0,06 / -0,23. Wanduhr 2.709,7 /
2.651,3 s (6,77 / 6,63 s je Partie).

**Rueckbau (CLAUDE.md "Ausfuehrungsdateien wachsen nicht mit jedem Arm").** Entfernt im selben Zug (Umkehr von
`8de2a483` und des Rezept-/Stufen-Teils von `62341ed8`): Option `--train-cache-file` und `apply_train_cache_file` in
`tools/probes/round_block_probe.py` samt Test, Parameter `-TrainCache` in `tools/chains/g3_block_stages.ps1`,
Rezeptklasse `b19` in `models/entity_g3_train.recipe.json`. Tests `test_round_block_probe`, `test_recipe_config`,
`test_train_recipe` gruen (118, 1 uebersprungen). Die beiden Ketten `tools/chains/entity_g3_b29.ps1` und
`entity_g3_b29_arena.ps1` sind ohne diese Stellen nicht mehr lauffaehig; ihr Loeschen wartet auf die pfadgenaue
Freigabe des Nutzers. Die Anweisung `tools/chains/entity_g3_h3_arena_remote.md` bleibt als Beleg der Laeufe.
