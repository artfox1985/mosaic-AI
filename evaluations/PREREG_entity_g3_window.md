<!-- STATUS: OFFEN | Frage: Welche Themen aus g2 werden in der dritten Generation (g3) der Entity-Linie aufgegriffen, und aus welchem Fenster wird g3 trainiert? | Beleg: Sammelstelle angelegt 2026-12-03, Fenster noch nicht entworfen; verschoben: R3-Versatz des g2-Netzes ueber sein Ziel (par.2 Nr. 1), Tiling Runde 5 SR5 (bisher g2-b50, Nr. 2), Record-Felder exakter Zustand fuer K8 (Nr. 3, par.7), Arena-Parallelitaet (Nr. 4); Aeste vorgeschlagen: Ast W und Netz-Tiling komplett (S1-S4), je als eigener Arm (par.3); Ast U Tree Reuse als Suchknopf (par.3); Fenster g3-b01 26.000 Partien, g3-b02 52.000, eine Klasse ohne Sockel/Schwarm (par.4); Pflicht-Lesepunkt Paket gegen Summe der Einzeleffekte in Margin (par.5); Form-Ziel des Wertkopfs aus der Suche vorgemerkt, Record-Felder VOR der Erzeugung Pflicht (par.6); Eingangsskalierung aus g2-b13 Standard der g3-Netze, g2-b14 als eigener Ast wiederholt (par.8) -->
# Dritte Generation (g3) der Entity-Linie: verschobene Themen und Fenster

## par.1 Auftrag

Nutzer 2026-12-03: *"notiere es in einer g3 prereg. vermutlich finden wir in dieser generation noch ein paar
andere themen die wir weiter schieben in g3"*. Haupt-Prereg der Linie: `PREREG_entity_search_generations.md`;
Vorgaenger-Fenster: `PREREG_entity_g2_window.md`.

Diese Datei ist zuerst eine **Sammelstelle**: Themen, die in g2 auffallen, aber bewusst nicht in g2 bearbeitet
werden, kommen hierher (par.2), jeweils mit Herkunft, Stand und dem Schritt, mit dem sie wieder aufgenommen
werden. Der Fensterentwurf fuer g3 (Erzeuger, Klassen, Mengen, Validierung) folgt in eigenen Absaetzen, sobald
die Erzeugerwahl am Ende von g2 feststeht (Ablauf `/mosaic-generation-turnover`).

## par.2 Aus g2 verschobene Themen

| Nr. | Thema | Herkunft | Stand bei Verschiebung | Wiederaufnahme |
|---|---|---|---|---|
| 1 | Warum liegt das g2-Netz in Runde 3 ueber seinem eigenen Trainingsziel? | Haupt-Prereg, Pruefkanal (6), ERGEBNIS 2026-12-03 | gemessen, Ursache ungeprueft | erst Nachsehen an den Dosis-Armen, dann Ursachensuche |
| 2 | Tiling in Runde 5 mit echten Endblaettern (Stufe SR5, bisher Arm g2-b50) | `PREREG_entity_net_tiling.md` par.4i-c | registriert, nicht gebaut, nicht gelaufen | Arm der g3 (Kennung bei der g3-Planung vergeben); Bauform und Leseregel bleiben par.4i-c |
| 3 | Exakter Zustand und Zug-Seed je Record (fuer die Wert-Kennzahl K8 auf echten Partie-Stellungen) | `PREREG_entity_value_metric_validation.md` par.6 | Auftrag 2026-12-06, Bau siehe par.7 | Pflichtfeld VOR der g3-Erzeugung |
| 4 | Warum stoeren sich zwei gleichzeitige Brett-Aufrufe der Arena mit nativer Inferenz? | `PREREG_arena_concurrent_board_calls.md` | Befund gemessen 2026-12-06, Ursache ungeprueft | eigene Prereg, fruehestens g3 (Nutzer 2026-12-06) |

### Nr. 1: R3-Versatz des g2-Netzes ueber sein Ziel

Nutzer 2026-12-03: *"schauen wir mal wie es ist nach dem dosisupdate. wir haben bereits genug offene baustellen.
da koennen wir uns noch etwas fuer g3 und spaeter aufheben"*.

- **Befund** (Zahlen und Herleitung in Haupt-Prereg Pruefkanal (6), Werkzeug `tools/probes/value_residual_report.py`,
  Artefakte `value_residual_report_<netz>_cross.json` und `..._cross_g2val.json`; Einheit Wahrscheinlichkeit je
  Zustand): Das Trainingsziel der Seite ist in R3 leicht pessimistisch (Ziel minus Ausgang Tessa-Val -0,0085,
  n 32.918), das Netz g2-b01s1 liegt darueber (Netz minus Ziel +0,0159 gegen g1-b58 +0,0028), auch in den
  Tiling-Zustaenden ohne root_q (n 8.309). Die Verschiebung betrifft fast alle Gruppen von R3, nicht eine Zelle.
- **Kandidaten fuer die Ursache** (Herleitung, ungeprueft): Wertstichprobe q 1/4 mit ungleicher Gewichtung der
  Runden, Schwarm-Anteil im g2-Fenster, Traeger-Maske.
- **Wiederaufnahme, Schritt 1 (noch in g2):** nach der Dosispruefung (`PREREG_entity_g2_dose_curve.md` par.7b) den
  R3-Versatz an den Armen g2-b19..b22 mit demselben Werkzeug nachsehen. Bewegt er sich mit der Policy- oder der
  Wert-Dosis, ist das ein Hinweis auf den Kandidaten.
- **Schritt 2 (fruehestens g3):** Ursachensuche, falls der Versatz bleibt; Messregel vor dem Lauf hier
  registrieren.

## par.3 Aeste fuer g3 (Vorschlag Nutzer 2026-12-03)

Nutzer: *"ich denk an g3 mit ast w und erweitertes netz tiling"*.

- **Ast W** (mehrere Welten nur bei knappen Zuegen; Entwurf und Messplan in `PREREG_entity_search_knobs.md`
  par.4b): ungemessen und ungebaut (Kopf dort). Entwurf: Zusatzwelten nur fuer die zwei Finalisten, Mittel der Q
  je Finalist, k = 2, Schwelle aus einem Schattenlauf; Arme W1 (Zusatzbudget) und W2 (gleiches mittleres Budget).
  Nach der Vormessung (`PREREG_ismcts_determinizations.md`, k = 4 signifikant schlechter) ist H0 oder ein Minus
  plausibel (so dort vermerkt).
- **Erweitertes Netz-Tiling** (Ast N, Stufen S1-S4, `PREREG_entity_net_tiling.md` par.4i): S0 ist Standard der
  Linie; S1 (Netz legt die Steine) ist als Parallelstrang zum g2-Training vorgesehen (Stammdatei par.9b, R3 fuer
  S1 geaendert 2026-12-02), S2 (Minisuche), S3 (Chips) und S4 (Self-Play mit Netz-Tiling, Loeser-Eingaben fallen
  weg, neue Eingabebreite) sind nicht gebaut. **Ziel fuer g3: Netz-Tiling KOMPLETT** (Nutzer 2026-12-03: *"in g3 will ich es eigentlich schon komplett
  implementiert haben"*), also S1 bis S4 gebaut, S4 heisst: die g3-Erzeugung spielt mit Netz-Tiling, die Records
  tragen es, die Loeser-Eingaben fallen weg. Folge: S2 und S3 laufen noch in g2 als Arme g2-b23 und
  g2-b24 (Nutzer 2026-12-03, `PREREG_entity_g2_window.md` par.5b), damit der g3-Erzeuger sie tragen kann.
  **Dazu Runde 5 (Nutzer 2026-12-05):** das Tiling in Runde 5 ist als eigene Stufe SR5 registriert (Aufzaehlung
  aller Abschluesse mit echtem Endstand, bisher Arm g2-b50, am 2026-12-06 nach g3 verschoben, par.2 Nr. 2; `PREREG_entity_net_tiling.md` par.4i-c) und gehoert zum Ziel
  "Netz-Tiling komplett": S1 bis S4 UND SR5.
  **Dazu Stufe ST (Nutzer 2026-12-07):** die Drafting-Suche laeuft an der Tiling-Grenze ins eigene Tiling weiter,
  nach S3 und vor S4, gekoppelt an Ast U; registriert in `PREREG_entity_net_tiling.md` par.4i-d, nicht gebaut.
- **Zuordnung wie in g2:** jeder Ast bekommt einen eigenen Arm mit eigenem Paar gegen den Basisarm (g2 fuehrt
  rund 20 Arme, g2-b02 bis g2-b22, `PREREG_entity_g2_window.md` par.5b, darunter S1 als g2-b16 und Chip-Gedaechtnis
  C als g2-b14). Die Wirkung ordnen die Paare zu; Ast W braucht dafuer kein Training (Suchknopf, gepaarte Arena auf
  demselben Netz).

- **Tree Reuse (Ast U, Nutzer 2026-12-03: *"nimm es so in die g3 prereg auf"*):** Teilbaum unter dem gespielten
  Zug uebernehmen, Gumbel-Wurzel frisch (`PREREG_tree_reuse.md`). Gebaut (Spec-Felder `tree_reuse`,
  `tree_reuse_round5`, `net_mcts.rs:1536/1548`; Env-Default aus, `knob_registry.rs:139`), in keiner Spec der
  Entity-Linie gesetzt. In v35 gemessen: auf v34-b01 53,1 % (n = 1.200 Partien, Block-z +2,22, Punkte +1,1 bis
  +2,1 je Seed; par.3c), auf dem staerksten Netz b16 51,0 % (n = 200, Block-z +0,29, "nicht spannend"; par.3e).
  In der Haupt-Prereg par.8 bis g2 bewusst ausgeschlossen ("erst nach einer Generation mit sauberer Zuordnung").
  Warum g3: kein Training noetig, gepaarte Arena auf demselben Netz wie bei Ast W, Zuordnung sauber. NICHT als
  Begruendung taugt "das Entity-Netz ist schwaecher als Tessa" (Nutzer 2026-12-03: *"das enity netz allein ist
  nicht schwaecher als das tessa netz"*): die Fortschrittsmarke `PREREG_entity_g2_window.md` par.9 vergleicht
  Spieler (Netz plus Spec gegen `tessa_live` mit Tessas Spec), nicht die Netze. Nach der v35-Lesart (auf dem
  staerksten Netz b16 "nicht spannend") ist darum eher eine kleine Kante oder keine zu erwarten (HERLEITUNG).
  Vorgehen in drei Schritten:
  1. **Smoke auf dem heutigen Suchpfad** (ungeprueft, ob der Knopf mit nativer Entity-Inferenz, Wuerfelknoten, S1
     und S2 vertraeglich ist; gebaut 2026-10-08 auf Wheel `cd8995bf`): Logzeile `[tree_reuse]`, dazu die zwei
     Fehltreffer-Zaehler aus `PREREG_tree_reuse.md` par.5.6 ("kein passender Knoten" gegen "sichtbar passend,
     Welt falsch"), falls noch nicht gebaut.
  2. **Arena auf dem g3-Basisnetz**, Knopf an gegen aus, gleiche Spec sonst; Lesart wie `PREREG_tree_reuse.md`
     par.3 (vor dem Lauf hier festschreiben).
  3. **Reuse in der Erzeugung** (`PREREG_tree_reuse.md` par.5.1, Leseregel Durchlaufzeit, Diversitaet,
     Zielqualitaet) nur, wenn die Arena traegt.
  Zusammenspiel mit Ast W: beide beruehren die geratene Welt (W rechnet Zusatzwelten bei knappen Zuegen, Reuse
  uebernimmt Baeume aus einer geratenen Welt); getrennte Arme, Kombination erst danach.

## par.4 Fenstergroesse: g3-b01 und g3-b02 (Nutzer 2026-12-03)

Nutzer: *"notiere fuer g3-b01 das "normale" fenster von 26k spielen und fuer b02 52k spiele."*

| Arm | Fenster | Bezug |
|---|---|---|
| g3-b01 | "normales" Fenster: 26.000 Partien, Gesamtgroesse wie g2 (dort noch 6.000 Sockel plus 20.000 Schwarm, `PREREG_entity_g2_window.md` par.4) | Basisarm |
| g3-b02 | 52.000 Partien, doppelte Menge | Paar gegen g3-b01: Wirkung der Verdopplung |

- Anlass (Lesart, nicht Teil des Nutzerzitats): die g2-Dosispruefung (`PREREG_entity_g2_dose_curve.md` par.7b ERGEBNIS)
  fand die Policy *nicht satt* und datenhungrig, den Wert *offen*. Die Verdopplung prueft das am vollen Fenster
  statt an Teilmengen.
- **Keine Unterscheidung mehr zwischen Sockel und Schwarm** (Nutzer 2026-12-03: *"es wird keine unterscheidung
  zwischen sockel und schwarm mehr geben."*): g3 erzeugt EINE Klasse, alle Partien tragen Policy- und Wertziel.
  Passt zu "Maske faellt" (g2 par.7b ERGEBNIS: die Schwarm-Policy schadete nicht).
  NACHTRAG 2026-12-04: das war der Offline-Befund. In der Arena verliert g2-b25 (ohne Maske, Policy-Epoche 7) gegen
  g2-b01, gepoolt Margin -2,19 (z -3,00; g2 par.5b). Ob der Wegfall der Maske allein schadet oder die Epochenwahl,
  trennt g2-b28; bis dahin steht dieser Punkt unter Vorbehalt (Wiedervorlage beim Nutzer, kein Entscheid geaendert).
  NACHTRAG 2 2026-12-04: g2-b28 (ohne Maske, Epoche 2) gegen g2-b01 gepoolt Margin +1,02, SE 0,60 (80 Bloecke),
  z +1,70: kein Arena-Unterschied nachgewiesen (g2 par.5b). Die Maske allein schadet nicht nachweisbar, der Verlust
  von g2-b25 haengt an der Epochenwahl. Der Vorbehalt bleibt (Nutzer 2026-12-04: *"ich kann derzeit noch nicht entscheiden ob die maske
  faellt. die datenlage ist nicht signifikant."*).
- **Offen, vor der g3-Erzeugung zu entscheiden:** Sims und Suchform der einen Klasse (g2: Sockel mit Policy-Suche,
  Schwarm @400 mit `--value-only`; welche davon g3 traegt, ist nicht entschieden), Altbestand im Fenster, ob das 26.000er-Fenster eine Teilmenge des 52.000er ist (verschachtelt
  wie die Dosis-Stufen, `tools/build_dose_curve_g2.py`)
  und Speicherbedarf des Monolithen (g2: `.cache_ff513b06368d.h5` 840 MB fuer 2.560 Trainingsdateien, bei 52.000
  Partien rund das Doppelte; HERLEITUNG, nicht gemessen). Erzeugungskosten: die doppelte Partienzahl muss in die
  Kostenplanung der g3-Erzeugung (`docs/measured_runtimes.md`).

## par.5 Additivitaet: Paket gegen die Summe der Einzeleffekte (Pflicht-Lesepunkt, Nutzer 2026-12-03)

Nutzer: *"wir machen zwar schoen einfaktorielle tests. aber ob sich dann interaktionen ergeben wissen wir eigentlich
nicht"*, dann *"ja, trag beides ein"*. Jeder Arm wird einfaktoriell gegen den Basisarm gemessen (par.3, Zuordnung
wie in g2); das Rezept der naechsten Generation buendelt aber die angenommenen Knoepfe, und ob sie zusammen addieren,
sagt kein Einzelpaar. Ein faktorieller Sweep bleibt ausgeschlossen (Begruendung `PREREG_minimal_strength_core.md`
A.3: mehr Wechselwirkungen als Antworten bei gleicher Rechenzeit). Stattdessen ein fester Lesepunkt je Generation:

1. **Paket-Arm:** sobald zwei oder mehr g3-Arme angenommen sind, ein Arm mit allen angenommenen Knoepfen zusammen,
   gepaart gegen denselben Basisarm wie die Einzelarme (gleiche Bauform, gleicher Arena-Seed wie die Einzelpaare).
   Eigene g3-bXX-Nummer, vor dem Lauf vergeben.
2. **Groesse:** Abweichung D = M(Paket) - Summe M(Einzelarm), M = mittlere Margin von B minus A je Paar (Punkte je
   Partie). Margin, nicht Siegquote (die Siegquote ist gestaucht und erzeugt Scheininteraktionen; HERLEITUNG).
   Fehler auf Block-Ebene (Blockgroesse 5), SE(D) aus den Block-SEs aller beteiligten Arenen (Wurzel der
   Quadratsumme), oder je gemeinsamem Block, wenn die Startbedingungen je Paarnummer nachweislich gleich sind.
   Einzeleffekte nur aus demselben Trainings-Seed wie das Paket.
3. **Lesart (Diagnose, kein Tor):** |z(D)| < 2: keine Abweichung von der Summe nachgewiesen (KEIN
   Additivitaetsbeleg); z(D) <= -2: das Paket saettigt oder Knoepfe heben sich teilweise auf, dann die Paare
   der Knoepfe zu zweit nachmessen, bevor das Rezept festgeschrieben wird; z(D) >= 2: ueberadditiv. Das Tor des
   Pakets selbst bleibt die Entscheidungsmetrik der Generation.
4. **Paare, die einander beruehren**, bekommen die volle 2x2-Form wie g2 (Maske x Wertkopf-Nachtraining,
   `PREREG_entity_g2_value_head_retrain.md` par.3, Absatz 2x2-Diagnose): in g3 vorgemerkt Ast W x Ast U (beide beruehren die
   geratene Welt, par.3 "Kombination erst danach"); die Kombination ist dann die vierte Zelle, gelesen nach Nr. 3.

## par.6 Form-Ziel des Wertkopfs aus der Suche (Nutzer 2026-12-05, vorgemerkt)

Nutzer 2026-12-05: *"Ja bau es und notier den arm fuer g3."* Herkunft und Bauform:
`PREREG_entity_shared_base_towers.md` par.5d, Arm g2-b49 Stufe `c`.

- **Arm (Kennung bei der g3-Planung vergeben):** das Form-Ziel des Margin-Kopfs (Hoehe der Margin innerhalb der
  Seite) kommt nicht mehr allein vom Partie-Ende, sondern als Mischung mit einer Glocke, deren Mittel und Streuung
  die Suche des Erzeugers an der Wurzel hinterlaesst (Record-Felder `root_margin_mean`, `root_margin_sq_mean`).
  Mischgewicht und Vergleichsarm werden vor dem Lauf festgelegt, nach dem Ergebnis von g2-b47 und g2-b49 `a` / `b`.
- **PFLICHT VOR DER g3-ERZEUGUNG:** (1) das Wheel der Erzeugung traegt die Felder; (2) das Erzeuger-Netz ist mit
  den Ausgaengen `value_m1` und `value_m2` exportiert; (3) ein Probe-Chunk wird geoeffnet und die zwei Felder
  werden im Record GEZAEHLT, bevor die Erzeugung laeuft. Ohne (2) schreibt die Suche die Felder nicht, und der Arm
  faellt eine Generation zurueck.
- **Stand des Baus (2026-12-05):** Suche, Records und Export sind gebaut und an einer Probe gezaehlt (par.5d dort).
  Der Erzeuger wird mit `--margin-moments` exportiert (Dateiname traegt `_moments`). Offen fuer den Arm selbst: das
  Cache-Feld im Korpus-Leser und der Verlust gegen die Glocke aus der Suche.

### Nr. 2: Tiling in Runde 5 (SR5), verschoben am 2026-12-06

Nutzer 2026-12-06: *"Schieb g2-50 nach g3"*. Die Stufe SR5 (`PREREG_entity_net_tiling.md` par.4i-c) wird in g2 nicht
mehr gebaut und nicht gespielt; g2 konzentriert sich auf Wert-Kopf und Tuerme. Die Kennung g2-b50 bleibt vergeben
und wird nicht neu belegt; der Arm bekommt bei der g3-Planung eine g3-Kennung. Bauform, Abnahme und Leseregel aus
par.4i-c gelten unveraendert weiter.

## par.7 Record-Felder fuer K8: exakter Zustand und Zug-Seed (Nutzer 2026-12-06)

Nutzer 2026-12-06, auf den Befund, dass die Val-Records nur den einfachen Zustand tragen
(`PREREG_entity_value_metric_validation.md` par.6, Voraussetzung 2): *"Mach die record Felder fuer k8. Brauchen wir
sowieso."*

- **Zweck:** die Wert-Kennzahl K8 (Suche mit Wert-Turm A gegen B auf gespeicherten Stellungen) soll auf der Stellung
  der Partie rechnen, nicht auf einer Rekonstruktion mit neu gemischten verdeckten Bestaenden; dazu muss der
  arena-gleiche Einzelentscheid `net_arena_choice_state_json` (engine/src/lib.rs:1643) auf Records laufen koennen.
  Er verlangt die `*_exact`-Felder von `serialize::state_to_json_exact` (engine/src/serialize.rs:1808).
- **PLAN (nicht gebaut):** die Self-Play-Records wuerden additiv den exakten Zustand und den Seed der Suche des Zugs
  tragen. Bauform, Feldnamen, Groesse je Record und die Pruefung "Bestandsfelder bytegleich" werden vor dem Bau hier
  eingetragen.
- **GEBAUT 2026-12-06 (Commit `9a42ac89`), Wheel neu gebaut am selben Tag:** das Feld heisst `state_exact_fields`
  (`engine/src/self_play.rs`, `STATE_EXACT_FIELDS_KEY`), steht neben `state` an Start-, Tiling-, Wuerfelplatz-
  und Drafting-Records und traegt den exakten Zustand ohne das Log. Die Anker-Pruefung auf dem neuen Wheel ist
  GRUEN (1.763 Schritte Feld fuer Feld gleich, das Feld als additiv gemeldet;
  `evaluations/artifacts/anchor_drift_live_wheel_20261206.json`), `tools/tests/test_g2_record_fields_tolerated.py`
  laeuft durch (2 Tests). Der Absatz "PLAN" oben ist damit ueberholt. NICHT gebaut ist der Seed der Suche des
  Zugs als eigenes Feld; ob K8 ihn braucht, wird mit K8b entschieden.
- **PFLICHT VOR DER g3-ERZEUGUNG** (wie par.6): das Wheel der Erzeugung traegt die Felder, und an einem Probe-Chunk
  werden sie im Record GEZAEHLT, bevor die Erzeugung laeuft.

## par.8 Eingangsskalierung ist Standard der g3-Netze (Nutzer 2026-12-07)

Nutzer 2026-12-07: *"ich wuerd es auch gleich in g3 prereg PREREG_entity_g3_window uebernehmen"*.

- **Was:** die Skalierung im Netz-Graphen aus g2-b13 (Buchung x 100/12, Kanal 77 /6, Kanal 78 /3; Flag
  `--input-rescale-v1`, ONNX-Kennung `mosaic.input_rescale`; Bauform `PREREG_entity_g2_window.md` par.5b). Jedes
  g3-Training wuerde mit dem Flag laufen; Merkmalsbau und Caches bleiben unveraendert.
- **Grundlage:** g2-b13 gegen g2-b01 offline neutral (Seed 1 null, Seed 2 besser mit Epochen-Vorbehalt), keine Arena
  (`PREREG_entity_g2_window.md` par.5b, "ERGEBNIS Paket"). Die Uebernahme ist eine Hygiene-Entscheidung, kein
  gemessener Gewinn.
- **Warmstart:** von einem unskalierten Stand (g2-b28) erlaubt und in g2-b13 schon so gelaufen (`train.py:1757-1776`).
  Ein skalierter Stand laedt nicht mehr in ein unskaliertes Netz; die Umstellung ist damit eine Einbahnstrasse fuer
  alle Staende, die von einem g3-Netz erben.
- **Vor dem ersten g3-Training zu pruefen:** ob das Tuerme-Netz das Flag durchreicht (ungeprueft), und dass Rezepte
  und Ketten das Flag FEST tragen (kein Parameter-Default), damit kein Arm versehentlich unskaliert laeuft.
- **Dazu vorgemerkt:** g2-b14 (Chip-Gedaechtnis) wird in g3 als eigener Ast wiederholt, weil die Frage auf Daten
  eines Erzeugers ohne Chip-Block nicht beantwortbar ist (`PREREG_entity_g2_window.md` par.5b, "ERGEBNIS Paket").
