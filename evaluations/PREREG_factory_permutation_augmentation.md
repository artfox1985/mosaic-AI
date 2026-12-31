<!-- STATUS: ENTSCHIEDEN | Frage: Spielt ein Netz besser, wenn im Training die vier kleinen Fabriken zufaellig vertauscht werden? | Beleg: nein, Margin -0,12 Punkte je Partie (z -0,2, 800 Partien ueber zwei Seeds, par.5c). Es bleibt beim Training ohne Vertauschen; der Ausbau des Knopfs steht in PREREG_shared_factory_weights.md. -->
<!-- OFFEN: keine -->

# Vorregistrierung: die vier kleinen Fabriken im Training vertauschen

## par.1 Anlass

Kleiner Punkt des Fachreviews (`PREREG_net_search_design_review.md`). Nutzer 2026-12-30: *"stimmt. macht keinen unterscheid ob eine steine konfiguration in fabrik 1 oder 3
liegen"*, danach *"ja bereite das vor"*.

Dieselbe Stellung laesst sich mit 4! = 24 Nummerierungen der Fabriken aufschreiben. Fuer das Spiel ist das dieselbe Stellung, fuer das Netz sind es 24 verschiedene Eingaben:
jede Fabrik hat feste Plaetze im Flachvektor und eigene Zugnummern (par.2). Dass die Antwort gleich sein muss, kann es nur aus Beispielen lernen.

**Vorgeschichte:** Das Vertauschen der FARBEN wurde geprueft und verworfen (`archive/history.md`, "Farb-Permutation als Daten-Augmentierung"): die Kuppelplatten haben feste Farbmuster,
es entstuenden Platten, die es nicht gibt. Fuer Fabriken gilt der Einwand nicht. Eine fruehere Messung zu Fabriken wurde bei der Suche nicht gefunden (kein Beleg, dass es keine gab).

## par.2 Was mitgetauscht werden muss (am Code gelesen 2026-12-30)

| Ort | Inhalt je Fabrik | Quelle |
| --- | --- | --- |
| Flachvektor, Abschnitt 3 (35-82) | 12 Werte: 5 Steinfarben, Chip da, Chip aufgedeckt, 5 Chipfarben | `features.rs`, "3. Kleine Manufakturen" |
| Flachvektor, Abschnitt 7 (616-675) | 15 Werte: Mondstapel, 3 Plaetze x 5 Farben | `features.rs`, "7. Mondseite kleine Fabriken" |
| Teilzug-Block | 1 Wert: Fabrik der offenen Mondreihenfolge (Werte 127-130) | `pending_stage.rs`, Modulkopf |
| Policy-Ziel, Steinzuege | Nummer 10 + 48 x Farbe + 6 x (Reihe + 1) + Fabrik, Fabrik 0-3 | `neural_net.py::action_to_id` |
| Policy-Ziel, Bonuschip | Nummer 401 + Fabrik | ebenda |

- **Bleibt stehen:** grosse Fabrik (Index 4) und Mondaktion (Index 5), alle Brett- und Wertziele, die Mondfarben-Zuege (Farbe statt Fabrik).
- **Belegt durch den Test (par.3 Nr. 1):** kein weiterer Eingang traegt die Nummer, auch die Brettkanaele nicht. Mitgetauscht wird ausserdem die Maske der erlaubten Zuege.

## par.3 Bau

Eigener Baustein `engine/py/factory_permutation.py`; `train.py` bekommt nur die Option, eine Vorab-Pruefung und einen Aufruf je Trainings-Batch. Je Zeile und Epoche eine zufaellige
Vertauschung aus einem eigenen Zufallsstrom. Cache und Val-Satz bleiben unveraendert. Die Inferenz und damit die Engine sind nicht betroffen.

Pflichttests:

1. Echte Stellung im JSON umnummerieren und neu kodieren ergibt denselben Vektor wie das Vertauschen im Batch, fuer alle 24 Vertauschungen und auch bei offener Mondreihenfolge.
2. Policy-Summe je Zeile bleibt gleich; Vertauschen und Zurueckvertauschen ergibt das Original.
3. Ohne die Option sind die Gewichte nach einer Epoche mit festem Seed bitgleich (SHA-256).

Alle drei gruen (2026-12-30): Nr. 1 und 2 in `tools/tests/test_factory_permutation.py`; Nr. 3 als Mini-Training (9 Dateien, eine Epoche, Seed 7, 69 Tensoren) auf dem Stand davor
(`0c873da7`) und danach (`917655e3`), beide `9c3e8723...`; mit Option `b378dcf2...`.

## par.4 Vorpruefung: reagiert das Netz heute auf die Nummer?

Werkzeug: `tools/probes/factory_permutation_probe.py`, Test `tools/tests/test_factory_permutation_probe.py`.

- **Grundmenge:** 500 Drafting-Entscheide (100 je Runde, je Runde hoechstens einer je Partie) des g4-Val-Fensters, in denen sich mindestens zwei kleine Fabriken SICHTBAR unterscheiden;
  sonst gibt es nichts zu vertauschen. Champion g4-b20s2. Einheit: eine Stellung. Keine Suche, nur das Netz.
- **Je Stellung:** alle 24 Nummerierungen. Wert = Gewinnchance, mit der die Suche ein Blatt bewertet (0 bis 1). Abstand zweier Nummerierungen, gemittelt ueber alle Paare: Betrag beim Wert,
  halbe Summe der Betragsunterschiede bei der Policy. Gleich aussehende Fabriken gelten dabei als dieselbe. Nebenbei: Spannweite des Werts, Anteil der Stellungen mit wechselndem bestem Zug.
- **Vergleichsmass:** derselbe Abstand zwischen g4-b20s2 und g4-b20s1 bei gleicher Nummerierung, gemittelt ueber die 24.
- **Leseregel:** Verhaeltnis der Mittel (Nummerierung durch Seed), 95-%-Intervall ueber Partien. Liegt die obere Grenze beim Wert UND bei der Policy unter 0,1, hat das Netz die Gleichheit
  praktisch gelernt: kein Training, Prereg geschlossen. Sonst weiter zu par.5. Das Zehntel ist eine Setzung, kein Messwert.

### par.4a Ergebnis (2026-12-30)

Artefakt `evaluations/artifacts/factory_permutation_probe.json`, 500 Stellungen aus 120 Partien, 335 s mit 2 Threads, GEBREMST.

| Groesse | Nummerierung | anderer Seed | Verhaeltnis [95 %] |
| --- | --- | --- | --- |
| Wert, mittlerer Abstand (Siegchance 0 bis 1) | 0,0166 | 0,0506 | 0,33 [0,30; 0,36] |
| Policy, halbe Summe der Betragsunterschiede | 0,077 | 0,134 | 0,57 [0,53; 0,62] |

Spannweite des Werts ueber die 24 Nummerierungen im Mittel 5,2 Prozentpunkte; in 32 Prozent der Stellungen wechselt mindestens einmal der beste Zug. **Verdikt nach der Leseregel: nicht
gelernt, weiter zu par.5.** Das sagt noch nicht, dass Vertauschen im Training Spielstaerke bringt.

## par.5 Trainingsarm

Urspruenglich gegen g5-b01 geplant. Nutzer 2026-12-30: Training jetzt, auf dem vollen g4-Fenster. Es gilt par.5a.

### par.5a Arm g4-b24 (vor dem Start festgelegt, 2026-12-30)

- **Arm:** g4-b24s1 und s2, wie g4-b20 (Korpus ohne ST, Linien-Teile, warm von g3-b31sN, 4 Epochen), einziger Unterschied `permute_factories`. Rezept
  `models/entity_g4_train_late.recipe.json`, Klasse `b24`; Kette `tools/chains/entity_g4_train.ps1 -Cell b24`.
- **Derselbe Fenster-Cache wie g4-b20.** Er enthaelt das bis 2026-12-30 quadrierte Policy-Ziel. Ein Neubau haette das ungeschaerfte und damit einen ZWEITEN Unterschied gebracht, der
  eigene Vergleichstrainings verlangt. `MOSAIC_POLICY_TARGET_SQUARED` 1 erlaubt darum das Lesen genau dieses alten Caches; bauen laesst sich damit nichts. Fenster- und Val-Schluessel
  nachgerechnet: `30287723084f` (6.067 Dateien) und `f47932955aea` (100), beide gleich den vorhandenen Dateien.
- **Folge fuers Lesen:** das Ergebnis gilt fuer das quadrierte Ziel; dass es sich auf das ungeschaerfte uebertraegt, ist eine Annahme.
- **Abbruch und Wiederanlauf (2026-12-30, 05:27):** Seed 1 hielt nach dem fertigen Rumpf im Schritt A1. Ursache war die eigene Sperre: sie griff schon beim Ausrechnen des Namens eines
  Datei-Blocks, obwohl die Wertkopf-Stufe damit nur nachsieht, ob einer liegt. Die Sperre sitzt jetzt dort, wo gebaut oder gefuegt wird. Weiter mit `-SkipBody` ab dem vorhandenen Rumpf
  (Epoche 4); Daten, Ziele und Rumpf sind unveraendert.
- **Korpusdateien:** 3.827 der 6.167 Partiedateien aus dem Tagesstand `9a916abc` zurueckgeholt; Kette und Blockstufen verlangen sie, auch wenn der Cache liegt.
- **Vergleich:** Arena gegen g4-b20 je Seed (`tools/chains/entity_g4_cell_arena.ps1 -Cell b24`), 200 Paare je Seed, Block 5, feste Laenge, @400, Form des Champions, Tags t184 / t185,
  Seeds 20261528 / 20261529. Es entscheidet die Margin je Partie, gepoolt ueber 80 Bloecke.
- **Leseregel:** z >= 3 wird Grundform, 2 <= z < 3 knapp und Nutzer-Entscheid, z < 2 bleibt ohne Vertauschen und der Knopf wird samt `MOSAIC_POLICY_TARGET_SQUARED` ausgebaut
  (letzteres erst nach g4-b25, falls der Nutzer diesen Arm freigibt: `PREREG_shared_factory_weights.md` par.5).
- **Nebenbei berichtet, ohne Entscheidungsgewicht:** Val-Verluste gegen g4-b20 (gleicher Val-Cache, direkt vergleichbar), par.4 am neuen Netz, die sechs Standard-Kennzahlen.
- **Kosten:** g4-b20 brauchte 14.857 / 13.203 s je Seed (GEBREMST), dazu zwei Arenen zu rund 1 bis 1,2 h.
- **Erwartung (Annahme):** kleiner Gewinn, weil das Fenster gross ist und viele Nummerierungen ohnehin vorkommen. Ein Verlust waere moeglich, wenn 4 Epochen fuer die zusaetzliche Vielfalt
  nicht reichen.

### par.5b Erste Haelfte: Arena t184, Seed 1 (2026-12-30), noch kein Verdikt

g4-b24s1 gegen g4-b20s1, 200 Paare, 400 Partien, 40 Bloecke, @400. Artefakte `evaluations/artifacts/g4_b24_t184_p2_*`. Die Leseregel greift erst mit t185.

| Groesse, je Seite und Partie | mit Vertauschen | ohne | Unterschied (Block-z) |
| --- | --- | --- | --- |
| Siege | 200 | 200 | 0 |
| Margin, Punkte | +0,56 | -0,56 | +0,56 je Partie (0,7) |
| Eigene Punkte | 71,50 | 70,94 | +0,56 (0,7) |
| Volle Spalten | 1,363 | 1,338 | +0,025 |
| Spalten mit mindestens 4 | 2,34 | 2,41 | -0,07 |
| Lange Reihen | 3,06 | 3,06 | 0 |
| Strafleiste, Punkte | 8,07 | 8,15 | -0,08 (-0,2) |
| Endwertung (Platten), Punkte | 11,07 | 11,28 | -0,21 (-0,7) |

Je Wertungsplatte kein Unterschied ueber |z| 1,5 (groesster: Eckplatten -0,30, z -1,5).

### par.5c Verdikt ueber beide Seeds (2026-12-30): kein Gewinn, das Vertauschen wird nicht uebernommen

g4-b24s1/s2 gegen g4-b20s1/s2 (t184, t185), 400 Paare, 800 Partien, 80 Bloecke, @400. Artefakte `evaluations/artifacts/g4_b24_t184_p2_*` und `g4_b24_t185_p2_*`, gepoolt mit `tools/pool_arena_cells.py`.

| Groesse, je Seite und Partie | mit Vertauschen | ohne | Unterschied (Block-z) |
| --- | --- | --- | --- |
| Siege | 389 | 411 | -22 (t184 200:200, t185 189:211) |
| Margin, Punkte | -0,12 | +0,12 | -0,12 je Partie (-0,2; t184 +0,56, t185 -0,81) |
| Eigene Punkte | 71,30 | 71,42 | -0,12 (-0,2) |
| Volle Spalten | 1,333 | 1,330 | 0 |
| Spalten mit mindestens 4 | 2,34 | 2,39 | -0,06 |
| Lange Reihen | 3,04 | 3,03 | +0,01 |
| Strafleiste, Punkte | 8,04 | 7,98 | +0,06 (0,2) |
| Endwertung (Platten), Punkte | | | -0,11 (-0,5) |

- Je Wertungsplatte kein Unterschied ueber |z| 1,1 (groesster: Mehrfarbige Felder -0,38).
- **Nach der Leseregel (z unter 2) bleibt es beim Training ohne Vertauschen.** Standardfehler 0,58: ein Unterschied unter rund 1,2 Punkten je Partie waere nicht sichtbar.
- **Val-Verluste, Epoche 4, gleicher Val-Cache:** Policy 1,0877 / 1,0863 gegen 1,0840 / 1,0826 ohne Vertauschen, also minimal schlechter; Wert 4,1209 / 4,1187 gegen 4,1230 / 4,1222, minimal besser.
- **Was das nicht sagt:** das Netz bevorzugt weiter Fabriknummern (par.4a). Ob die Gleichheit fest im Netz Ordnung ohne Rueckschritt bringt, beantwortet `PREREG_shared_factory_weights.md` par.6b (g4-b25): kein Rueckschritt nachgewiesen, Fabriknummer nachweislich egal.
- **Nicht nachgemessen:** par.4 am neuen Netz; es war ohne Entscheidungsgewicht angekuendigt und aendert das Verdikt nicht.
- **Ausbau:** `permute_factories` wird entfernt, sobald die Trainings von g4-b25 und g4-b26 durch sind (sie lesen dasselbe Rezept), zusammen mit `MOSAIC_POLICY_TARGET_SQUARED`.

## par.6 Verworfene Wege

- **Gleichheit fest ins Netz bauen** (gemeinsame Gewichte je Fabrik): hier nicht verfolgt, seit 2026-12-30 eigene Prereg
  `PREREG_shared_factory_weights.md` (Grund: Ordnung im Aufbau, unabhaengig vom Ausgang von par.5; teilweiser Warmstart moeglich).
- **Beim Spielen ueber Nummerierungen mitteln:** vervielfacht die Netzkosten je Stellung.
