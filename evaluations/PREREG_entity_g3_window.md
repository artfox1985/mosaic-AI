<!-- STATUS: OFFEN | Frage: Welche Themen aus g2 werden in der dritten Generation (g3) der Entity-Linie aufgegriffen, und aus welchem Fenster wird g3 trainiert? | Beleg: Sammelstelle, Fenster noch nicht entworfen; verschobene Themen par.2; Aeste W, N (Netz-Tiling komplett), U (par.3) und Versatz-Korrektur (par.10); g3-b01 26.000 / g3-b02 52.000 Partien, eine Klasse (par.4); Pflichten vor der Erzeugung par.6, par.7; Eingangsskalierung Standard (par.8); eigene Stauchung des Erzeugers (par.9); aus g2 noch offen: g2-b07 (laeuft noch in g2, fuer die zweite Maschine vorbereitet), lambda-Nachrechnungen, Wert-Kurve, Schwarm-Pruefung, Erzeugerwahl (par.11). -->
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
  (`PREREG_entity_g2_window.md` par.5b, "ERGEBNIS Paket"; seit 2026-12-08 `PREREG_entity_g2_input_package.md` par.2). Die Uebernahme ist eine Hygiene-Entscheidung, kein
  gemessener Gewinn.
- **Warmstart:** von einem unskalierten Stand (g2-b28) erlaubt und in g2-b13 schon so gelaufen (`train.py:1757-1776`).
  Ein skalierter Stand laedt nicht mehr in ein unskaliertes Netz; die Umstellung ist damit eine Einbahnstrasse fuer
  alle Staende, die von einem g3-Netz erben.
- **Vor dem ersten g3-Training zu pruefen:** ob das Tuerme-Netz das Flag durchreicht (ungeprueft), und dass Rezepte
  und Ketten das Flag FEST tragen (kein Parameter-Default), damit kein Arm versehentlich unskaliert laeuft.
- **Dazu vorgemerkt:** g2-b14 (Chip-Gedaechtnis) wird in g3 als eigener Ast wiederholt, weil die Frage auf Daten
  eines Erzeugers ohne Chip-Block nicht beantwortbar ist (`PREREG_entity_g2_window.md` par.5b, "ERGEBNIS Paket"; seit 2026-12-08 `PREREG_entity_g2_input_package.md` par.2).

## par.9 Der Erzeuger von g3 spielt mit angepasster Stauchung (Nutzer 2026-12-08)

Nutzer 2026-12-08: *"die angepasste stauchung werden wir also machen fuer den erzeuger von g3 (welcher ast auch
immer das sein wird)"*.

- **Entscheid:** welcher g2-Stand auch immer Erzeuger von g3 wird, er bekommt vor der Erzeugung eine eigene
  Stauchung der Blattwerte je Runde (Spec-Feld `leaf_value_round_scale`), gefittet auf SEINEN Daten. Die Faktoren
  eines anderen Netzes werden nicht uebernommen.
- **Fit-Basis und Werkzeug:** nach `PREREG_entity_value_metric_validation.md` par.7f (dort am 2026-12-08 noch
  offen: eigene Partien allein oder mit Suchblaettern). Werkzeuge laut Kalibrierungs-Sitzung:
  `tools/checkpoint_val_eval.py --dump-predictions` plus `tools/probes/leaf_value_round_scale_fit.py` (eigene
  Partien), `tools/probes/leaf_sample_scale_fit.py` (Suchblaetter); vom Koordinator nicht nachgelesen.
- **Im selben Zug mitgelesen:** aus dem Dump der eigenen Partien je Runde n, Brier, Brier der konstanten Prognose
  und der erklaerte Anteil (Definition wie `PREREG_entity_brier_minimum_teacher.md` par.4, "STANDWAHL ERSETZT").
- **Folge fuer die Spec:** die gestauchte Spec ist Teil der Identitaet des Erzeugers (eigene Kennung, nicht die des
  ungestauchten Stands); Einfrieren und Anker-Pruefung wie bei jedem Erzeuger. Ob die Stauchung auch in der
  Promotions-Arena des Stands gilt, ist NICHT entschieden.

## par.10 Ast: Versatz des Blattwerts fuer die Seite am Zug, Arena mit Korrektur (Nutzer 2026-12-08)

Nutzer 2026-12-08, auf den Satz der Kalibrierungs-Sitzung "Ob der Tempo-Fehler im Spiel etwas kostet, entscheidet
erst eine Arena mit Korrektur": *"schreib das in einen g3 ast"*. Eingetragen von der Kalibrierungs-Sitzung; Herkunft
und Zahlen in `PREREG_entity_leaf_value_calibration.md` par.6.2 / par.6.3.

- **Befund, auf dem der Ast steht (g2-b28s1, 400 eigene Partien in Arena-Form, Einheit Stellung):** der Rundenblock
  sagt im Mittel +0,04 / +0,08 / +0,10 / +0,09 Nutzen fuer die Seite am Zug (R1 bis R4), der mittlere Ausgang liegt
  bei 0. Auf Tessas Stellungen (Trainingsverteilung) fehlt der Versatz. Die Suche fuehrt je Blatt zwei getrennte
  Werte und verrechnet sie nicht (`engine/src/net_mcts.rs:4723`, `:5106-5107`).
- **Frage des Asts:** kostet dieser Versatz im Spiel Punkte, und hebt eine Korrektur ihn auf?
- **Vorbedingung (laeuft in g2, kein Teil des Asts):** die Messung des zweiten Passes mit Vorzeichen (Zusatzfeld im
  Blatt-Record, `PREREG_entity_leaf_value_calibration.md` par.6.3). Sie sagt, welcher Fall vorliegt: gleicher
  Aufschlag fuer beide Spieler (dann wirkt der Versatz nur ueber Vergleiche zwischen Runden) oder Tempo-Fehler
  (Blaetter mit eigenem Zugrecht zu hoch, mit gegnerischem zu niedrig).
- **Zuerst nachmessen, dann bauen:** dieselbe Auswertung (nur Vorwaertspaesse, Sonde
  `tools/probes/round_block_near_target_probe.py`) auf dem g3-Erzeuger und auf dem ersten g3-Netz. Mit g3 wandert
  Tessa aus dem Fenster (Nutzer 2026-12-08: *"mit g3 wandert tessa wieder mehr hinaus"*); kommt der Versatz vom
  Unterschied zwischen verrauschtem und sauberem Spiel (Vermutung, nicht belegt), schrumpft er an der Quelle. Ist
  er auf dem g3-Netz in jeder Runde innerhalb seines Intervalls bei 0, entfaellt die Arena und der Ast schliesst
  mit diesem Befund.
- **Arme, falls der Versatz bleibt (Kennungen bei der g3-Armtabelle, hier keine vergeben):**
  - Seite A: der Stand mit seiner Spec wie gespielt (mit der Stauchung aus par.9, falls sie gilt).
  - Seite B, Versatz je Runde: `v' = 0,5 + a_r + s_r * (v - 0,5)`, a_r aus demselben Fit wie s_r (Achsenabschnitt
    auf der Fit-Haelfte, geprueft auf der anderen), zweites Spec-Feld. NICHT GEBAUT.
  - Seite B', halbe Differenz der zwei Sichten statt gefitteter Zahl: nur, wenn die Messung des zweiten Passes
    zeigt, dass er brauchbar ist. NICHT GEBAUT.
- **Arena und Leseregel (wie w7 / w8, `PREREG_entity_value_metric_validation.md` par.7c):** gleiches Netz auf
  beiden Seiten, nur die Spec verschieden, fest 200 Paare je Seed, Blockgroesse 5, zwei Seeds, gepoolt 80 Bloecke,
  Margin B minus A; entschieden ab |z| >= 2 gepoolt (Regel von w7). Zusaetzlich hier, neu gegenueber w7: die
  Seeds muessen im Vorzeichen einig sein, sonst gilt das Ergebnis als offen. Dazu die sechs
  Standard-Kennzahlen und die Lesung je Runde.
- **Nicht entschieden:** ob eine wirksame Korrektur auch fuer den Erzeuger gilt (dann eigene Identitaet wie in
  par.9) und in welcher Reihenfolge Versatz und Stauchung gefittet werden.

- **NACHTRAG 2026-12-08 (Kalibrierungs-Sitzung), ueberholt zwei Punkte oben:**
  - Die Vorbedingung ist am Zwischenstand gemessen (`PREREG_entity_leaf_value_calibration.md` par.6.4, 720
    Blaetter, ein Seed): BEIDE Sichten sind etwa gleich optimistisch, kein reiner Tempo-Fehler. Der Versatz wirkt
    damit ueber Unterschiede zwischen Runden und, in R4 / R5, zwischen den Seiten.
  - Der Versatz haengt am fehlenden Rauschen, nicht am Spieler (par.6.5 dort: g2-b28s1 auf verrauschtem Self-Play
    der eigenen Linie in R1 bis R4 ohne Versatz, auf sauberen eigenen Partien mit). Die Erwartung oben, er schrumpfe
    mit g3 an der Quelle, ist damit NICHT gestuetzt: g3 lernt an eigenen, aber verrauschten Partien. Das
    Nachmessen auf dem g3-Netz bleibt der erste Schritt, gemessen wird auf Partien in Arena-Form (Nutzer
    2026-12-08: *"also kalibrieren auf nicht verrauschtem spiel"*).
  - **Reihenfolge (Vorschlag der Sitzung, vom Nutzer am 2026-12-08 nachgefragt, wo sie steht):** (1) messen, ob
    der Versatz Punkte kostet: die Arena dieses Asts, Seite B gegen A; (2) wenn ja, bleibt Seite B die Korrektur
    (Versatz je Runde beim LESEN, Spec-Feld, kein Eingriff in Training und Rauschen); (3) nur wenn das nicht
    reicht, ein kleiner Anteil sauberer Partien ZUSAETZLICH im Fenster, nie statt der verrauschten (das Rauschen
    dient der Abdeckung). (3) ist nicht registriert und nicht gebaut und braeuchte einen eigenen Arm.
  - Seite B' (halbe Differenz) ist nach dem Zwischenstand der schwaechere Kandidat: sie setzt voraus, dass die
    Sichten sich widersprechen. Entscheid nach dem Endstand von Seed 2.

## par.11 Aus g2 noch offen (uebernommen 2026-12-08 aus `PREREG_entity_g2_window.md`)

Nutzer 2026-12-08, zur Liste dessen, was in `PREREG_entity_g2_window.md` noch offen gefuehrt wurde: *"schieb das in
das g3 window. dort sollte festgelegt werden was fuer g3 zu tun ist und was in g2 noch offen ist"*.

Die mit "Wortlaut" bezeichneten Bloecke sind woertlich aus dem g2-Fenster verschoben; dort steht je Stelle ein Zeiger
hierher. In diesen Bloecken meinen Absatzverweise ohne Dateinamen ("par.3", "par.4", "par.8 Nr. 2", "Lesart par.4",
"Absatz ... unten") das g2-Fenster `PREREG_entity_g2_window.md`, "Stammdatei" meint
`PREREG_entity_search_generations.md`. Alles ausserhalb der Wortlaut-Bloecke ist Zusatz vom 2026-12-08 und als
geprueft (mit Fundstelle) oder ungeprueft markiert. Was hier steht, ist noch offen; was in g2 entschieden ist, ist
im g2-Fenster an Ort und Stelle als entschieden markiert.

### A: Arm g2-b07, Austausch der aeltesten Aera (aus g2-Fenster par.5b)

Wortlaut der Tabellenzeile:

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| g2-b07 | die aelteste Aera (4.000 Schwarm-Partien von v34-b01, par.4) ERSETZT durch gleich viele Schwarm-Partien des Erzeugers | traegt der Altbestand noch, bei gleicher Menge? | Ersatzpartien des Erzeugers (siehe unten) | par.3, par.8 Nr. 2 |

Wortlaut des Absatzes "Zu g2-b07" ("siehe unten" in der Zeile meint ihn):

**Zu g2-b07 (Nutzer 2026-12-03: *"koennen wir sauber kompensieren, mit zusaetzlichen schwarm partien aus der
erzeugung. die brauchen wir sowieso fuer die excursion frage"*):** der Arm laesst die v34-Partien nicht ersatzlos
weg, sondern tauscht sie gegen gleich viele Schwarm-Partien des Erzeugers; damit misst er die Aera und nicht die
Menge. Als Ersatz dienen die normalen Schwarm-Partien, die fuer g2-b03/b04 ohnehin erzeugt werden (Arbeitsname
`value-plain`, zweite Maschine). Weil jeder Arm ein eigenes Training ist, koennen dieselben Partien in g2-b03,
g2-b04 und g2-b07 jeweils einen anderen Block ersetzen; eigene Partien nur fuer g2-b07 braucht es nicht. Menge
(Nutzer 2026-12-03: *"auf der zweiten maschine laufen alle g1 schwarm partien + 4000 plain schwarm partien"*):
4.000, das reicht fuer jeden der drei Arme. Mitzulesen
(HERLEITUNG): die v34-Partien sind value-deviate und value-excursion, je 2.000 (Lesart par.4), der Ersatz ist
normales Spiel; g2-b07 aendert also Aera UND Klassenart. Trennen laesst sich das ueber g2-b03 und g2-b04: zeigen
beide, dass die Klassenart nichts ausmacht, ist g2-b07 ein reiner Aera-Test. Die strenge Fassung (Ersatz durch je
2.000 value-deviate und value-excursion des Erzeugers) wuerde 4.000 weitere Partien kosten und ist nicht geplant.

Zusatz 2026-12-08:
- Stand (geprueft per `ls`): kein Lauf; in `models/` und `evaluations/artifacts/` liegt keine Datei mit `g2-b07` im
  Namen. Die Ersatzpartien liegen: 400 Dateien `data/selfplay_g1-b58-value-plain*.pkl` (gezaehlt 2026-12-08; 4.000
  Partien bei 10 Partien je Datei, Dateigroesse je Datei ungeprueft). Die Lesart par.4 (2) ist in der Fensterliste
  umgesetzt (g2-Fenster par.4, Stand-Vermerk 2026-12-08).
- Anschluss an g3: der Altbestand im g3-Fenster ist offen (par.4 oben, "Offen, vor der g3-Erzeugung zu entscheiden");
  mit g3 wandert Tessa aus dem Fenster (Nutzerzitat in par.10). Ob g2-b07 noch in g2 laeuft oder als Aera-Frage des
  g3-Fensters neu gestellt wird, ist Nutzer-Entscheid.
- **ENTSCHIEDEN 2026-12-08 (Nutzer: *"mach stufe 2 und g2-b07 bereit fuer die zweitmaschine"*): g2-b07 laeuft noch
  in g2, auf der zweiten Maschine.** Vorbereitet, NICHTS gelaufen: Fensterwerkzeug
  `tools/build_window_entity_g2_b07.py` (ersetzt im g2-Fenster die 400 v34-Dateien durch die 400 Dateien
  `selfplay_g1-b58-value-plain`, rechnet den Val-Split gegen den von g2-b01 nach), Rezept
  `models/entity_g2_b07.recipe.json` (Kopie von `models/entity_g2_train.recipe.json`, geaendert nur `file_list`),
  Anweisung `tools/chains/entity_g2_b07_remote.md`. Geprueft am 2026-12-08: im g2-Fenster stehen 400 Zeilen
  `selfplay_v34-b01-` (grep ueber `data/window_entity_g2.txt`), in `data/` liegen 400 Dateien zum Muster der
  Ersatzklasse; das Traeger-Manifest `data/policy_carrier_manifest_entity_g2.json` fuehrt drei `carrier_prefixes`
  (Sockel-Klassen), `value-plain` ist nicht darunter, die Ersatzklasse traegt also wie die ersetzte nur Wertziele.
  UNGEPRUEFT: ein Lauf von Werkzeug und Rezept, Dauer des Cache-Neubaus auf der zweiten Maschine.
- **Umfang und Leseregel (Festlegung des Koordinators am 2026-12-08, VOR dem Lauf; Widerspruch des Nutzers
  moeglich):** je Seed ein Training `g2-b07sN_p`, 8 Epochen, Referenz `g2-b01sN_p` (gleiches Rezept, gleicher Seed,
  gleicher Val-Split). Kein A1 und keine Arena vorab (g2-Fenster par.5b: Arena fuer g2-b07 nur "bei einem
  Unterschied"). Verglichener Stand je Arm und Seed: die Epoche mit dem kleinsten `value_val_brier` der
  `epoch_history` (eigener Val-Split, dieselben 40 Dateien in beiden Armen). Messgroesse: Brier des Hauptkopfs auf
  dem Tessa-Val-Satz (`data/window_entity_g1_k12_val.txt`, 150 Dateien, 302.995 Wert-Zeilen), zeilengewichtet ueber
  R3 bis R5 (178.308 Zeilen), gepaart je Zustand g2-b07sN minus g2-b01sN, KI 95 Prozent aus 1.000 Datei-Ziehungen
  (`tools/checkpoint_val_eval.py`, `tools/probes/dose_curve_pairs.py`; ob das Paar-Werkzeug die Summe ueber R3 bis
  R5 direkt liefert, ist ungeprueft); dazu der Brier je Runde und
  `policy_val_loss` als Bericht ohne Verdikt. UNTERSCHIED = das Intervall schliesst in BEIDEN Seeds die Null aus,
  gleiche Richtung; dann entscheidet der Nutzer ueber A1 und Arena. Sonst lautet der Befund "bei diesem n nicht
  aufloesbar", nicht "traegt nicht" (Aufloesung wie `PREREG_entity_deviation_excursion_benefit.md` par.6:
  Seed-Streuung des Brier je Runde 0,001 bis 0,0025, getauscht werden 4.000 von 26.000 Partien). Mitzulesen wie im
  Wortlaut oben: der Arm aendert Aera UND Klassenart; g2-b03 / g2-b04, die das trennen wuerden, sind nicht gelaufen
  (ungeprueft, nur aus der Armtabelle des g2-Fensters gelesen).

### B: Offene Nachrechnungen zum lambda-Sweep (aus g2-Fenster par.8)

Wortlaut:

**Offene Nachrechnungen aus den Nutzer-Entscheiden 2026-12-04** (verblieben am 2026-12-08; die erledigten Punkte
samt Wortlaut des Nutzers stehen in `PREREG_entity_g2_lambda_sweep.md` par.6). Begruendung fuer den Verbleib hier: die
thematisch passende Prereg `PREREG_entity_g2_lambda_sweep.md` ist ENTSCHIEDEN und wird nicht wieder geoeffnet, und
keine OFFENE Prereg traegt lambda-Leseregel oder Beimischung; beide Punkte sind Nachrechnungen ohne neuen Lauf.
Wortlaut, Nummern der Vorlage des Koordinators:
2. **Leseregel "lambda je Runde" neu gefasst** (Wortlaut Koordinator, im Auftrag): ein rundenabhaengiges lambda ist
   nur gestuetzt, wenn sich die WIRKUNG zwischen den Runden unterscheidet, nicht schon, wenn sie in einer fruehen
   Runde signifikant ist. Gemessen wird die Differenz der Differenzen: (Brier lambda hoch minus Brier 0,3) in der
   fruehen Runde (R1 bzw. R2) minus dieselbe Differenz in R5, an derselben Epoche, gepaart mit Datei-Bootstrap ueber
   den Tessa-Val-Satz. Gestuetzt, wenn deren KI in beiden Seeds die Null ausschliesst UND die Differenz in R5 selbst
   nicht signifikant schlechter ist. Ist der Schaden in allen Runden gleich gerichtet und nur verschieden gross,
   gilt "nicht gestuetzt". Die Anwendung auf den Sweep steht aus (Nachrechnung ohne neuen Lauf, zusammen mit
   Punkt 5); bis dahin traegt der Sweep KEINE Aussage fuer einen Arm mit rundenabhaengigem lambda.
5. **"Beimischung noetig" wird an Epoche 1 statt 2 gegen g2-b25 nachgerechnet** (ohne neuen Lauf; steht aus).

Zusatz 2026-12-08:
- "Verbleib hier" im Wortlaut meinte das g2-Fenster; seit dem Nutzer-Auftrag oben stehen die zwei Punkte hier.
- Stand (geprueft per `ls`): alle neun Artefakte `evaluations/artifacts/lambda_sweep_readout*.json` tragen den
  Zeitstempel 2026-12-04 07:05, stammen also aus der Auswertung des Sweeps selbst; ein Artefakt einer der beiden
  Nachrechnungen wurde nicht gefunden (leere Suche, kein Abwesenheitsbeleg). Das registrierte "Beimischung noetig:
  BELEGT" (`PREREG_entity_g2_lambda_sweep.md` par.3) vergleicht lambda 1,0 an Epoche 1 mit 0,7 und 0,5 an Epoche 1;
  die Paare gegen 0,3 (g2-b25) vergleichen dort in drei von vier Faellen Epoche 2 gegen Epoche 1 und tragen das
  Urteil nicht; genau diese Luecke schliesst Nr. 5.

### C: Wert-Kurve der Dosispruefung (aus g2-Fenster par.7b)

Wortlaut (Teil des Verdikt-Satzes im g2-Fenster par.7b; der Rest des Satzes, Policy *nicht satt* und Leseregel
"Maske faellt" erfuellt, ist entschieden und steht dort): der Wert ist offen, die Stufe 4.000 ist nicht ausgeloest
(Nutzer-Entscheid bei Bedarf).

Zusatz 2026-12-08 (Kontext, gelesen in `PREREG_entity_g2_dose_curve.md` par.7b, nicht verschoben; die Dosis-Prereg ist
OFFEN und fuehrt den Punkt selbst): die letzte Verdopplung der Wert-Kurve verbessert in Seed 1 die Runden 3-5 mit KI
ohne 0, in Seed 2 keine (weder *satt* noch *nicht satt*); offen ist dort auch, welche Klasse die Stufe 4.000 fuellen
wuerde (neue Erzeugung, v34 oder `value-plain`). Anschluss an g3: g3-b02 (52.000 Partien gegen 26.000, par.4) prueft
die Verdopplung am vollen Fenster.

### D: Werden die Schwarm-Partien sinnvoll gespielt? (aus g2-Fenster par.7d)

Wortlaut (Ueberschrift im g2-Fenster: "par.7d Werden die Schwarm-Partien sinnvoll gespielt? (Nutzer 2026-12-01:
*"wie ueberpruefst ob die partien sinnvoll gespielt werden?"*)"; die Ueberschrift bleibt dort mit Zeiger):

Das Risiko ist nicht nur Rauschen: der Wertkopf lernt den erwarteten Ausgang UNTER DER POLITIK, die
die Partie zu Ende spielt. Spielt der Schwarm schwaecher als der Erzeuger, lernt der Kopf den Wert
einer Stellung fuer einen schwaecheren Spieler (verzerrtes Ziel). Pruefung je Kandidaten-Sims-Zahl
des Schwarms, vor der Massen-Erzeugung:
1. **Staerkeabstand:** kleine gepaarte Arena Schwarm-Einstellung gegen Erzeuger-Einstellung (gleiches
   Netz), z.B. 100 Partien, Margin je Partie auf Block-Ebene. Schwelle vor dem Lauf festlegen
   (Vorschlag: Margin-Abstand hoechstens rund 3 Punkte je Partie, Groessenordnung von Ast R).
2. **Zugqualitaet:** eine Stichprobe von rund 500 Schwarm-Entscheiden mit der Erzeuger-Suche neu
   suchen: Anteil der Schwarm-Zuege, die dort unter den Top-3 liegen, und Wertverlust (Q des
   gewaehlten Kinds minus Q des besten) in Siegwahrscheinlichkeit; je Runde und Knotenart.
3. **Stellungsverteilung:** die sechs Standard-Kennzahlen, Partielaenge, Haeufigkeit der Knotenarten
   je Runde des Schwarms gegen die Policy-Klasse; grosse Abweichungen heissen, der Schwarm erzeugt
   Stellungen, die der Erzeuger nie erreicht.
4. **Wirkung auf den Wert:** im Rahmen der Dosispruefung (`PREREG_entity_g2_dose_curve.md` par.7b) ein Training mit gegen ohne
   Schwarm, gemessen auf dem Val-Split der POLICY-Klasse und dem festen Tessa-Val-Satz: hilft der
   Schwarm dort nicht oder schadet, ist er zu schwach oder zu verschoben.
Gewaehlt wird die kleinste Schwarm-Sims-Zahl, die 1 und 2 besteht; 3 und 4 entscheiden, ob der
Schwarm ueberhaupt ins Fenster kommt.

**Abgrenzung zu Weg C und Ausfluegen:** beide verschieben die Stellungsverteilung ABSICHTLICH (ein
oder wenige Zuege abseits der eigenen Politik, danach spielt der Erzeuger-Einstellung weiter); das
ist gewollte Abdeckung, kein Fehler. Punkt 3 wird deshalb getrennt gelesen: (a) Stellungen VOR dem
Abzweig gegen die Policy-Klasse (muessen gleich verteilt sein), (b) Stellungen NACH dem Abzweig nur
als Bericht. Die Punkte 1 und 2 pruefen die Spielweise NACH dem Abzweig, denn deren Staerke bestimmt
das Wertziel. Laenge des Ausflugs und Abzweigpunkt wie in v35 (Weg B,
`PREREG_targeted_branching.md` par.7); ob die dortigen Einstellungen fuer das Entity-Netz passen, ist
ungeprueft.

Zusatz 2026-12-08, Befund der Suche (Absatz selbst und seine Verweise gelesen; grep nach "par.7d", "sinnvoll
gespielt", "Stellungsverteilung" ueber `evaluations/`, `docs/`, `tools/`; `ls` von `tools/probes/` und
`evaluations/artifacts/`):
- **Punkte 1 und 2, Tessa-Schwarm: GELAUFEN und registriert (geprueft).** Punkt 1 als Staerkearena Tessa @100 gegen
  @400 (`PREREG_entity_g2_generation_sims.md` par.4c, Artefakt `paired_tessa_s400_vs_s100_s20268200.json`: -11,96
  Punkte je Partie, 25 Paare, KI ganz unter -3, der Schwarm bleibt @400); Punkt 2 als Zugvergleich @100 gegen @400 und
  @800 (par.4d dort, `tools/probes/swarm_move_agreement.py`, Artefakte `tessa_move_agreement_s100_vs_s{400,800}.json`:
  gleicher Zug in 67,8 % bzw. 62,8 % von n = 14.265 Entscheiden). Weil keine kleinere Stufe gewaehlt wurde, spielt der
  Tessa-Schwarm mit `sims` 400 (`models/entity_g2_tessa.recipe.json`, Klassen des Tessa-Schwarms).
- **Schwarm des Erzeugers g1-b58: keine eigene Pruefung gefunden (ungeprueft, leere Suche).** Am Rezept geprueft:
  `models/entity_g2_generation.recipe.json` gibt den Schwarm-Klassen `sims` 400 im Billigzweig nach Knotenart (Zeile
  68, 72, 81, 85), dem Sockel den Hauptentscheid 565 ueber die Spec (Zeile 30). Ob dieser Unterschied die Spielstaerke
  des Schwarms gegen die Erzeuger-Einstellung senkt, ist nicht gemessen. Nebenbefund aus
  `PREREG_entity_g2_generation_sims.md` par.4c: der Wert-Schwarm sucht auch Runde 5 nur mit den Basis-Sims.
- **Punkt 3 (Stellungsverteilung): kein Lauf gefunden (ungeprueft, leere Suche).** "Stellungsverteilung" steht nur
  in der Definition oben und in `PREREG_entity_g2_generation_sims.md` par.4c als ausdruecklich NICHT gemessen.
- **Punkt 4 (Wirkung auf den Wert): nur teilweise.** Die Wert-Kurve der Dosispruefung (g2-b21, g2-b22 gegen g2-b01:
  Sockel plus 500 / 1.000 / 2.000 Schwarm-Dateien) misst auf dem Tessa-Val-Satz, hat aber keine Stufe OHNE Schwarm
  und keine Lesung auf dem Val-Split der Policy-Klasse (`PREREG_entity_g2_dose_curve.md` par.7b, Wert-Kurve und
  ERGEBNIS; geprueft).
- Folge (HERLEITUNG): fuer g2 ist die Pruefung durch die Erzeugung ueberholt (der Schwarm ist erzeugt und trainiert).
  Fuer g3 gibt es keine Trennung Sockel/Schwarm mehr (par.4); die Frage wandert damit zu "Sims und Suchform der
  einen Klasse" (par.4, offen vor der g3-Erzeugung): wird dort eine billigere Einstellung als die des Erzeugers
  erwogen, gelten die Punkte 1 bis 4 vor der Massen-Erzeugung.

### E: Erzeugerwahl fuer g3 und Nachholen von Fortschritts-Laeufen (aus g2-Fenster par.9)

Wortlaut (drei Stellen aus g2-Fenster par.9, in der Reihenfolge dort):

- **Erzeugerwahl fuer g3:** bestehen mehrere Arme das Tor, entscheidet der direkte Arm-Vergleich bei fester Laenge
  (wie g2-b25 und g2-b28 gegen g2-b01), nicht das Tor.

Ein Fortschritts-Lauf fester Laenge gegen g1-b58 war bis 2026-12-05 fuer keinen Arm gespielt (seit 2026-12-06: g2-b28, Absatz "ERGEBNIS (a)" unten); ob er
nachgeholt wird (fuer den Arm, der Erzeuger von g3 werden soll), ist Nutzer-Entscheid.

Eine Erzeugerwahl fuer g3 folgt aus den Laeufen nicht von selbst; sie bleibt Nutzer-Entscheid.

Zusatz 2026-12-08:
- Stand (geprueft, g2-Fenster par.9): Fortschritt fester Laenge gegen g1-b58 ist gespielt fuer g2-b28 (gepoolt
  +4,33, KI +3,20 bis +5,46, 80 Bloecke) und g2-b41 (+2,72, KI +1,55 bis +3,89, 80 Bloecke); g2-b30 gegen g1-b58
  braucht es laut Nutzer 2026-12-05 nicht (Zitat dort). Offen bleibt das Nachholen fuer jeden ANDEREN Arm, der
  Erzeuger von g3 werden soll.
- Anschluss im g3-Fenster (geprueft): par.1 stellt den Fensterentwurf hinter die Erzeugerwahl am Ende von g2, par.9
  regelt die eigene Stauchung des Erzeugers "welcher Ast auch immer das sein wird"; eine Regel fuer die Wahl selbst
  fuehrte das g3-Fenster bis hierher nicht. Sie steht damit nur hier.

### F: Nicht hierher verschoben (im g2-Fenster als entschieden oder ausgelagert markiert, 2026-12-08)

- g2-Fenster par.3 (Wuerfel-Klasse), par.4 (DAgger-Korpus; Lesart (1) bis (3) des Koordinators), par.5 (Punkt d):
  entschieden bzw. umgesetzt, Fundstellen je Vermerk dort.
- Rezeptfrage Traeger-Maske: offen, aber schon gefuehrt in par.4 oben (Vorbehalt) und in
  `PREREG_entity_g2_carrier_mask_arena.md` par.4; hier nicht doppelt.
- Armtabelle g2-Fenster par.5b, Zeile g2-b28: ENTSCHIEDEN (`PREREG_entity_g2_carrier_mask_arena.md` par.4 "ERGEBNIS").

