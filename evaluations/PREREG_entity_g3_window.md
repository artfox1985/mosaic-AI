<!-- STATUS: OFFEN | Frage: Welche Themen aus g2 werden in der dritten Generation (g3) der Entity-Linie aufgegriffen, und aus welchem Fenster wird g3 trainiert? | Beleg: Erzeuger g2-b87s1 und s2 je zur Haelfte, mit eigener Stauchung (par.11 E, par.9); Versuchsplan par.12, nichts gelaufen: Plan T 2^(4-1) mal 2 Seeds (Fenster, Form-Ziel aus der Suche, Chip-Gedaechtnis, Weight Decay), Plan S 2^(4-1) auf g2-b87 vor der Erzeugung (Stauchung, Einpass, Tree Reuse, Huellenprofil); offene Entscheide par.12.8; V0 (g2-b88 / g2-b89) zurueckgezogen (par.12.4); Fenster noch nicht entworfen, Pflichten vor der Erzeugung par.6, par.7; aus g2 offen par.11. -->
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
| 3 | Exakter Zustand und Zug-Seed je Record (fuer die Wert-Kennzahl K8 auf echten Partie-Stellungen) | `PREREG_entity_value_metric_validation.md` par.6 | Auftrag 2026-12-06; gebaut 2026-12-06 (Zustand) und 2026-12-10 (Seeds), par.7 | Pflichtfeld VOR der g3-Erzeugung |
| 5 | Abweichstelle (Weg C, K3) und Abzweigstelle des Ausflugs im Record | `PREREG_entity_deviation_excursion_benefit.md` par.7/par.9 | GEBAUT 2026-12-10 (`deviation`, `excursion_branch`, `excursion_branch_site`) | Pflicht VOR der g3-Erzeugung, sofern g3 Weg C oder den Ausflug behaelt: am Probe-Chunk zaehlen wie par.6/par.7 |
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
  **ZUSCHNITT 2026-12-10 (Nutzer: *"so machen wir das"*; `PREREG_entity_net_tiling.md` par.4i-e):** in g2 laufen
  noch das Einspielen des Baus und g2-b16 (S1); Lauf von S2, Bau und Lauf von S3, S4, SR5 und ST liegen in g3.
  Der Satz oben "S2 und S3 laufen noch in g2 als Arme g2-b23 und g2-b24" ist damit ueberholt. Folge (Herleitung,
  nicht eigens bestaetigt): die g3-Erzeugung spielt noch ohne S4.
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
  Schwarm @400 mit `--value-only`; welche davon g3 traegt, ist nicht entschieden), Altbestand im Fenster (als MESSFRAGE geschlossen am 2026-12-10, par.11 A; festzulegen bleibt nur die Zusammensetzung), ob das 26.000er-Fenster eine Teilmenge des 52.000er ist (verschachtelt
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
  laeuft durch (2 Tests). Der Absatz "PLAN" oben ist damit ueberholt.
- **Seed-Felder GEBAUT 2026-12-10** (Nutzer: *"Ja, mit einbauen"*, auf den Hinweis, dass ein erst mit K8b gebautes
  Feld allen g3-Records fehlen wuerde): `game_seed` auf JEDEM Record (Partie-Seed des Schleifenaufrufs, im Ausflug
  dessen eigener abgeleiteter Seed) und `search_seed` an jedem Drafting-Record (der Seed des Such-RNG dieses
  Entscheids, `derive_search_seed(game_seed, move_number)`, `engine/src/self_play.rs` im Drafting-Zweig von
  `unified_game_loop`). Start- und Tiling-Records ziehen aus dem Partie-RNG; fuer sie gibt es keinen Einzel-Seed,
  nur `game_seed` fuer ein Nachspielen der ganzen Partie. Beide Felder stehen auf der Ausschlussliste der
  Netz-Paritaets-Fixture (reine Angabe). Belege: Rust-Lib-Suite 1.015 gruen, Anker-Drift GRUEN
  (`evaluations/artifacts/anchor_drift_live_wheel_20261210c_seed_fields.json`), Toleranz-Test des Korpus-Lesers mit
  beiden Feldern gruen; Probe `value-excursion` (2 Partien plus 2 Ausfluege, Seed 20279100): `game_seed` je Partie
  einheitlich und gleich dem Seed der Logzeile, `search_seed` auf allen Such-Records (152/114/151/136), je Partie
  paarweise verschieden. NICHT geprueft: dass ein Einzelentscheid mit `search_seed` und `state_exact_fields` den
  gespielten Zug reproduziert (das ist der Bau von K8b).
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
  - **NACHTRAG 2026-12-10, ersetzt die drei Punkte darueber:** die Ursache ist gemessen
    (`PREREG_entity_leaf_value_calibration.md` par.8.2, g2-b28s1, acht Klassen je 300 Partien). Der Versatz haengt
    NICHT am Rauschen, sondern am zweiten Vorwaertspass der Suche: mit Einpass-Blattwert
    (`MOSAIC_SINGLE_PASS_OTHER_VAL` 1, so laeuft die Erzeugung) faellt der Achsenabschnitt ueber alle Runden von
    -0,069 auf -0,018; Gumbel-Stichprobe, Auswahlregel, Rueckgabe-Streuung, Startslot, Spiegel und Sparsuche
    tragen einzeln nicht. Die Reihenfolge oben ist damit ueberholt: der erste Arm waere Einpass gegen zwei Paesse
    am selben Netz (nicht registriert); saubere Partien im Fenster sind kein Kandidat mehr, und die Seiten B / B'
    kaemen nur noch fuer den Rest von rund -0,02 in Frage.
- **ARM FUER g3 (Nutzer 2026-12-10, auf den Vorschlag, die Arena an g2-b28 zu fahren: *"kommt erst in g3. dort
  kannst es eintragen"*): Einpass gegen zwei Paesse am selben Netz. VORGEMERKT, nicht registriert, keine Kennung
  vergeben, nichts gebaut, nichts gelaufen.**
  - Frage: kostet der Versatz des zweiten Vorwaertspasses im Spiel Punkte?
  - Seite A: das g3-Netz mit seiner Spec wie gespielt (zwei Paesse). Seite B: dasselbe Netz, in der Spec nur
    `single_pass_other_val` 1. Das Feld ist je Seite gebaut (`engine/src/net_mcts.rs:1374-1377`, gelesen in
    `:2310`); es braucht keine Engine-Aenderung und keinen Anker-Lauf.
  - Arena und Leseregel wie oben in diesem Absatz (gleiches Netz, fest 200 Paare je Seed, Blockgroesse 5, zwei
    Seeds, gepoolt 80 Bloecke, Margin B minus A, entschieden ab |z| >= 2 gepoolt), dazu die sechs
    Standard-Kennzahlen und die Lesung je Runde.
  - Vorher auf dem g3-Netz nachmessen (300 Partien je Einstellung genuegen nach
    `PREREG_entity_leaf_value_calibration.md` par.8.2, Auswertung `tools/checkpoint_val_eval.py` plus
    `tools/probes/value_offset_game_bootstrap.py`): Achsenabschnitt mit zwei Paessen und mit Einpass. Liegt er mit
    zwei Paessen schon bei dem Rest von rund -0,02, entfaellt die Arena.
  - Nebenwirkung, die der Bericht nennen muss: Einpass halbiert die Vorwaertspaesse je Blatt. Bei gleichem
    Sim-Budget ist Seite B billiger; ob Seite B mit gleichem Zeit- statt Sim-Budget gefahren wird, ist bei der
    Registrierung festzulegen (Tessa-Linie: gleich stark, 39,4 % billiger, `PREREG_evaluator_pretests.md` par.8d,
    nur die Kopfzeile gelesen).
  - Beruehrt den Versuchsplan par.12 (dort NICHT geaendert, Entscheid Nutzer): der Vortest V0 (par.12.4) prueft,
    ob saubere Partien im Fenster den Versatz abtragen; nach par.8.2 der Kalibrierungs-Prereg haengt der Versatz
    aber am zweiten Pass und nicht am Rauschen. Faktor B von Plan S (par.12.5, Versatz je Runde, nicht gebaut)
    haette mit Einpass einen gebauten Ersatz.
    ERLEDIGT 2026-12-10 (Nutzer: *"Ja, umbauen"*): V0 zurueckgezogen, Einpass ist Faktor B von Plan S und laeuft
    dort auf g2-b87 vor der Erzeugung (par.12.4, par.12.5); dieser Arm geht darin auf. Das Nachmessen auf dem
    g3-Netz bleibt als Wert-Lesepunkt von Plan T (par.12.6).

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

- **ERGEBNIS 2026-12-10 (Lesung nach der Regel oben): bei diesem n NICHT AUFLOESBAR, kein Unterschied
  nachgewiesen.** Training auf der zweiten Maschine (`tools/chains/entity_g2_b07_report.md`), Lesung auf der
  Hauptmaschine. Verglichene Staende (kleinster `value_val_brier` der `epoch_history`, eigener Val-Split, aus den
  Manifesten gelesen): g2-b07s1 Epoche 2 (0,18208) gegen g2-b01s1 Epoche 2 (0,18325); g2-b07s2 Epoche 4 (0,18174)
  gegen g2-b01s2 Epoche 1 (0,18372). Artefakte `evaluations/artifacts/g2_b07_vs_b01_tessa_eval.json`
  (`tools/checkpoint_val_eval.py`, 4 Checkpoints, 150 Val-Dateien, 215,0 s Wanduhr, 6 Threads, cuda, GEBREMST:
  das Self-Play der Versatz-Ursache lief daneben) und `g2_b07_vs_b01_tessa_pairs.json`
  (`tools/probes/dose_curve_pairs.py`, 1.000 gepaarte Datei-Ziehungen; der Block `brier_R3_R5_pooled` ist
  nachgerechnet, weil das Paar-Werkzeug die Summe ueber R3 bis R5 nicht liefert).
  - **Messgroesse, Brier R3 bis R5 zeilengewichtet, n = 178.308 Zeilen, g2-b07 minus g2-b01 (negativ = g2-b07
    besser):** Seed 1 +0,00084 [-0,00032; +0,00199] (0,16246 gegen 0,16162); Seed 2 +0,00023 [-0,00129; +0,00179]
    (0,16261 gegen 0,16238). Beide Intervalle schliessen die Null ein; nach der Regel kein UNTERSCHIED, also kein
    A1 und keine Arena aus diesem Arm.
  - **Je Runde (Bericht ohne Verdikt, gleiche Vorzeichenrichtung):** Seed 1 R3 +0,0005, R4 +0,0017 [-0,0001;
    +0,0032], R5 +0,0002, alle mit Null im Intervall; Seed 2 R3 +0,0012, R4 +0,0019 (beide mit Null), R5 -0,0032
    [-0,0052; -0,0013], also in R5 besser. Kein einheitliches Bild ueber die Seeds.
  - **`policy_val_loss` (Kreuzentropie je Policy-Zeile, g2-b07 minus g2-b01):** Seed 1 +0,0015 [+0,0000; +0,0030];
    Seed 2 -0,0102 [-0,0121; -0,0080]. Der Wert von Seed 2 vergleicht Epoche 4 mit Epoche 1 und ist deshalb
    keine Aussage ueber die Aera (mehr Policy-Updates auf der Kandidaten-Seite).
  - **Lesart (HERLEITUNG):** der Tausch von 4.000 v34-Partien gegen Erzeuger-Partien bewegt den Brier um weniger
    als 0,001, unter der Schwelle von rund 0,006, ab der ein Brier-Unterschied in der Arena traegt
    (`PREREG_entity_value_metric_validation.md` par.8.4). Fuer die Fensterfrage von g3 (par.4, Altbestand) heisst
    das: der Altbestand schadet offline nicht nachweisbar und hilft nicht nachweisbar; mitzulesen bleibt, dass
    der Arm Aera UND Klassenart tauscht.
  - **ABGESCHLOSSEN (Nutzer 2026-12-10: *"b07 ist abgeschlossen"*).** Der Arm wird nicht weiterverfolgt.
  - **Altbestand-Frage ALLGEMEIN GESCHLOSSEN (Nutzer 2026-12-10: *"kannst die frage allgemein schließen"*).** Ob
    aelterer Bestand im Fenster traegt, wird nicht weiter gemessen: kein Arm, kein Faktor im Versuchsplan von g3.
    Nicht damit entschieden ist die ZUSAMMENSETZUNG des g3-Fensters selbst (welcher Bestand hineinkommt); sie
    wird beim Fensterentwurf festgelegt (par.4), ohne Messfrage dahinter.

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
- **ENTSCHIEDEN 2026-12-10: Erzeuger von g3 ist g2-b87.** Nutzer, im Gespraech ueber den Versuchsplan: *"dir ist
  bewusst der g2-b87 als erzeuger noch angepasste gestauchte werte fürs self play bekommt?"*, auf die Rueckfrage
  des Koordinators, ob die Wahl hier als entschieden eingetragen wird: *"Ja, eintragen"*. Grundlage: g2-b87 gegen
  g2-b28 gepoolt +1,62 Punkte je Partie (z 3,34, 120 Bloecke, drei Seeds;
  `PREREG_entity_round_result_heads.md` par.12). Er spielt in der Erzeugung mit eigener Stauchung (par.9).
  Mitzulesen, NICHT entschieden: (1) ein Fortschritts-Lauf fester Laenge von g2-b87 gegen g1-b58 ist nicht
  gespielt (gespielt nur fuer g2-b28 und g2-b41, Zusatz oben), ebenso keine Arena gegen `tessa_live`; (2) welcher
  der drei Seeds g2-b87s1 bis s3 erzeugt (je Seed gegen den eigenen g2-b28sN: +0,13 / +2,55 / +2,17); (3) die
  Kennung der gestauchten Identitaet (par.9: eigene Kennung, nicht die des ungestauchten Stands).
- **ENTSCHIEDEN 2026-12-10: es erzeugen g2-b87s1 UND g2-b87s2, je die Haelfte** (Nutzer auf den Vorschlag des
  Koordinators: *"Ja, beide Seeds"*). Grund: es wird nicht nach Staerke ausgewaehlt, weil der Unterschied der
  Seeds bei 400 Partien nicht aufloesbar ist (SE rund 0,9 Punkte gegen eine Seed-Streuung von rund 0,6,
  Planungsgroessen des Lageberichts); die Zahlen +0,13 / +2,55 / +2,17 vergleichen jeden Seed mit seinem eigenen
  g2-b28sN, nicht die Seeds untereinander. Plan S laeuft auf genau diesen zwei Netzen (par.12.5), Stauchung und
  Fit-Partien liegen dann je Erzeuger vor. Seed 3 erzeugt nicht. Folgen, vor der Erzeugung festzulegen:
  (a) zwei eingefrorene Identitaeten mit je eigener Stauchung und eigener Kennung (par.9); (b) das Fenster
  bekommt je Erzeuger eine Klasse, und das kleine Fenster (26.000) und der Val-Split sind je zur Haelfte
  besetzt; (c) von welchem Stand die g3-Trainings warm starten, ist offen (VORSCHLAG: Trainings-Seed 1 von
  g2-b87s1, Seed 2 von g2-b87s2). NEU fuer die Linie: das g2-Fenster hatte EINEN Erzeuger der eigenen Linie
  (g1-b58, `PREREG_entity_g2_window.md` par.4; in `data/` am 2026-12-10 gezaehlt: 800 Dateien
  `selfplay_g1-b58-policy`, 1.204 `selfplay_g1-b58-value`); ob die Erzeugungskette zwei Netze ohne Umbau
  bedient, ist UNGEPRUEFT. Weiter offen: Arena von g2-b87 gegen `tessa_live` und der Fortschritts-Lauf gegen
  g1-b58 (Punkt 1 oben), jetzt fuer beide Seeds.

### F: Nicht hierher verschoben (im g2-Fenster als entschieden oder ausgelagert markiert, 2026-12-08)

- g2-Fenster par.3 (Wuerfel-Klasse), par.4 (DAgger-Korpus; Lesart (1) bis (3) des Koordinators), par.5 (Punkt d):
  entschieden bzw. umgesetzt, Fundstellen je Vermerk dort.
- Rezeptfrage Traeger-Maske: offen, aber schon gefuehrt in par.4 oben (Vorbehalt) und in
  `PREREG_entity_g2_carrier_mask_arena.md` par.4; hier nicht doppelt.
- Armtabelle g2-Fenster par.5b, Zeile g2-b28: ENTSCHIEDEN (`PREREG_entity_g2_carrier_mask_arena.md` par.4 "ERGEBNIS").

## par.12 Versuchsplan g3: Plan T (8 Laeufe zu je 2 Seeds) und Plan S (7 gespielte Laeufe zu je 2 Seeds), Schwerpunkt Wert-Kopf (2026-12-10, nichts gebaut, nichts gelaufen)

Nutzer 2026-12-10: *"arbeite den versuchsplan für g3 aus. mir geht noch ein arm/fokus auf den value head ab."*
Grundlage ist der Vorschlag im Lagebericht `tools/chains/entity_gap_report_g2.md` Abschnitt 6; das Budget
(hoechstens 16 Laeufe, Mindestaufloesung IV, bis zu 8 Faktoren) steht in `CLAUDE.md`, Abschnitt
"Workflow-Praeferenzen". Dieser Absatz ist ein ENTWURF: verbindlich wird er erst mit den Nutzer-Entscheiden aus
par.12.8. Pruefstand: jede Zahl unten ist an der genannten Prereg-Stelle in dieser Sitzung GELESEN, nicht
nachgerechnet; was als HERLEITUNG markiert ist, ist keine Messung.

### par.12.1 Verhaeltnis zu par.3 und par.5

Fuer die Faktoren dieses Plans ersetzt der faktorielle Aufbau den Satz "jeder Ast bekommt einen eigenen Arm"
(par.3) und den Ausschluss eines faktoriellen Sweeps (par.5, erster Absatz). Der Paket-Arm aus par.5 Nr. 1 bis 3
ist in Plan T die Zelle mit allen drei Faktoren an (g3-b08) und braucht keinen eigenen Lauf. par.5 Nr. 4 (volles 2x2
fuer Ast W mal Ast U) bleibt gueltig und liegt ausserhalb dieses Plans. Das ist die Lesart des Koordinators aus
der Budget-Regel; die Aufhebung selbst ist Nutzer-Entscheid (par.12.8 Nr. 1).

### par.12.2 Wert-Kopf: wo er im Spiel sitzt und was schon gemessen ist

- **Wer spielt:** in den Runden 1 bis 4 ersetzt der Rundenblock den Hauptkopf, der Hauptkopf spielt nur Runde 5
  (`PREREG_entity_round_result_heads.md` par.1, dort mit `engine/src/entity_infer.rs:127` und `:1999-2002`).
  Die Bloecke werden auf eingefrorenem Rumpf nachtrainiert (ebd.).
- **Wo der Rueckstand liegt:** g2-b28 verliert gegen Tessa die Runden 2 bis 4 (-1,93 / -2,44 Punkte je Partie,
  Seed 1 / 2, n = 400 Partien je Seed) und gewinnt Runde 5 (+3,36 / +3,77); Lagebericht Abschnitt 2. Der
  Rueckstand liegt also dort, wo die Bloecke lesen, der Vorsprung dort, wo der Hauptkopf liest (HERLEITUNG aus
  den zwei Stellen, kein Beleg fuer eine Ursache).
- **Drei gemessene Maengel:** (1) Verfall ueber die Epochen: Brier-Minimum in Epoche 1 bis 2, Policy-Minimum in
  Epoche 7 (`PREREG_entity_brier_minimum_teacher.md` par.1); (2) zu scharfe Werte in R2 und R3: Steigung 0,74 bis
  0,84 und 0,88 bis 0,95 an g2-b28 (`PREREG_entity_leaf_value_calibration.md` par.6.6); (3) Versatz auf sauberem
  Spiel: Achsenabschnitt -0,063 / -0,096 / -0,084 in R2 bis R4 (Arena-Form, 1.500 Partien), mit der vollen
  Erzeugungs-Einstellung -0,021 / -0,030 / -0,014 (300 Partien; ebd. par.8.1, Zwischenstand ohne Verdikt).
- **Bilanz der Trainingshebel am gemeinsamen Netz (alle gelaufen, Fundstelle je Zeile):**

  | Hebel | Ergebnis | Fundstelle |
  | --- | --- | --- |
  | mehr Suchwert im Ziel (lambda) | geschlossen, keine Wiedervorlage | `PREREG_entity_shared_base_towers.md` par.8 |
  | jede Partie seltener zeigen (g2-b31) | keine Lesung erfuellt, keine Arena | `PREREG_entity_g2_lambda_sweep.md` par.7 |
  | neuer Wertkopf auf spaetem Rumpf (g2-b10, g2-b26) | kein Arena-Signal | `PREREG_entity_g2_value_head_retrain.md` Kopf |
  | Bloecke auf dem Rumpf der Epoche 7 (g2-b25) | -2,19 gegen g2-b01 (z -3,00) | `PREREG_entity_g2_carrier_mask_arena.md` Kopf |
  | kleine Lernrate bis zum Minimum (g2-b86) | nicht besser (Seed 1) | `PREREG_entity_brier_minimum_teacher.md` par.7 |
  | Lehrer-Ziel ab dem Brier-Minimum (t15, t16) | -0,10 / +0,08, kein Unterschied | ebd. par.11 |
  | Blockform weich, parametrisch, Lehrer der Folgerunde (t9 bis t13) | zwei verlieren, drei offen | `PREREG_entity_round_result_heads.md` par.10 |
  | zwei Tuerme | zurueckgestellt | `PREREG_entity_shared_base_towers.md` par.13 |
  | **Blockform g2-b87 (Zielquelle `d`)** | **+1,62 (z 3,34, 120 Bloecke)** | `PREREG_entity_round_result_heads.md` par.12 |
  | **spaete Policy auf fruehem Wert (g2-b30, zwei Netze)** | **+1,31 (z 2,25)** | `PREREG_entity_g2_actor_critic.md` par.1 |
  | **Stauchung beim Lesen (w7, w8; nur am Tuerme-Stand)** | **+3,42 / +2,43** | `PREREG_entity_value_metric_validation.md` par.8.6 |

- **Folge fuer g3 (HERLEITUNG des Koordinators):** fuer Rumpf und Kopfform gibt es am gemeinsamen Netz keinen
  ungemessenen Trainingshebel mehr, der einen Platz im Plan verdient. Offen und messbar sind drei Dinge: die
  MENGE, an der der Wert lernt (Faktor A von Plan T, mit eigenen Wert-Lesepunkten, par.12.6), das ZIEL des
  Hauptkopfs (Faktor C von Plan T) und wie die Suche den Wert LIEST (Plan S: Stauchung und Einpass, beide gebaut
  und vor der Erzeugung messbar). Der Schwerpunkt Wert-Kopf liegt damit in Plan S. (Fassung nach dem Umbau vom
  2026-12-10; der erste Entwurf fuehrte hier noch "saubere Partien" und "Versatz je Runde", par.12.4.)
- **Nicht aufgenommen, mit Grund:** g2-b09 (`root_win_p` statt `root_q`, `PREREG_entity_root_win_p_blend.md`)
  aendert den Seiten-Term des Bestandsverlusts. Die Stufe 2 von g2-b87 lernt ohne Seiten-Zerlegung gegen die
  gefaltete Verteilung (`PREREG_entity_round_result_heads.md` par.11, "KORREKTUR DES VERLUSTS"); der Arm wirkte
  im Spiel also nur ueber Runde 5, den Rumpf und den Lehrer (HERLEITUNG). Er bleibt in seiner Prereg, offline
  entscheidbar. Derselbe Vorbehalt gilt fuer Faktor C, der auf Nutzer-Auftrag im Plan steht (par.6).

### par.12.3 Plan T: Trainingshebel (2^(4-1), Generator E = ACD, 8 Laeufe zu je 2 Seeds = 16 Trainings)

**Zaehlung (Nutzer 2026-12-10: *"ich glaub wir müssen präzisieren mit 8 läufen mein ich eigentlich 8x jeweils 2
seeds."*):** ein Lauf ist eine ZELLE des Plans mit 2 Seeds (so jetzt in `CLAUDE.md` und im Skill). Verlauf des
Tages: der erste Entwurf fuehrte als dritten Faktor "saubere Partien" (gestrichen, par.12.4), die zweite Fassung
war ein 2^2 mit zwei Seeds (nach dieser Zaehlung nur vier Laeufe). Dritter Faktor ist jetzt das Chip-Gedaechtnis
(Nutzer 2026-12-10: *"das wäre der kandidat und soweit ich weiß liefert der erzeuger die daten"*), vierter
Faktor Weight Decay als Trainingsarm gegen den Verfall des Werts (Nutzer 2026-12-10: *"an sich kannst weight
decay als vierten faktor reinwerfen ja"*).

| Faktor | Stufe aus | Stufe an | Was vorher gebaut sein muss |
| --- | --- | --- | --- |
| A Fenstergroesse | 26.000 Partien | 52.000 Partien (26.000 ist Teilmenge) | doppelte Erzeugung (par.4) |
| C Form-Ziel des Hauptkopfs aus der Suche | Partie-Ende | Mischung mit der Glocke aus `root_margin_mean` / `root_margin_sq_mean` | Cache-Feld und Verlust (par.6); Mischgewicht vor dem Lauf |
| D Chip-Gedaechtnis im Netzeingang | Eingang 890 | Eingang 920 (30 Chip-Werte, Bauform g2-b14) | gebaut (`PREREG_entity_g2_input_package.md` par.2); eigener Cache |
| E Weight Decay im Rumpf-Training | 0 (Bestand: Adam ohne Weight Decay, `train.py:3269-3278`) | 1e-4, entkoppelt (AdamW), ganzes Netz, nur im Rumpf-Training (Rundenbloecke ohne) | NICHT gebaut: Rezept-Knopf in `train.py`; Stufe entschieden (par.12.8) |

| Lauf | A | C | D | E | Trainings |
| --- | --- | --- | --- | --- | --- |
| g3-b01 | 26.000 | aus | aus | aus | s1, s2 |
| g3-b02 | 52.000 | aus | aus | an | s1, s2 |
| g3-b03 | 26.000 | an | aus | an | s1, s2 |
| g3-b04 | 52.000 | an | aus | aus | s1, s2 |
| g3-b05 | 26.000 | aus | an | an | s1, s2 |
| g3-b06 | 52.000 | aus | an | aus | s1, s2 |
| g3-b07 | 26.000 | an | an | aus | s1, s2 |
| g3-b08 | 52.000 | an | an | an | s1, s2 |

- **Vermengung (Aufloesung IV):** Haupteffekte frei von Zweifach-Wechselwirkungen; AC mit DE, AD mit CE, AE mit
  CD. Die inhaltlich erwartete Wechselwirkung A mal E (wirkt Weight Decay bei doppeltem Fenster schwaecher?)
  liegt auf C mal D (Form-Ziel mal Chip-Gedaechtnis); dass diese klein ist, ist ANNAHME.
- **Abweichung von par.4:** g3-b02 ist dort der schlichte Arm mit 52.000 Partien; hier traegt er Weight Decay.
  Der reine Mengenvergleich ist der Haupteffekt A ueber alle acht Laeufe, nicht mehr g3-b02 gegen g3-b01.
- **Faktor E, Anlass (gelesen 2026-12-10):** der Verfall ist Auswendiglernen auf Partie-Ebene (Train-Brier
  faellt, Val-Brier steigt, 10 von 10 Laeufen; `PREREG_entity_g2_lambda_sweep.md` par.5). Nicht geholfen haben:
  jede Partie seltener zeigen (g2-b31, ebd. par.7) und das Lehrer-Ziel ab dem Brier-Minimum (g2-b84 / g2-b85
  gegen g2-b28 -0,10 und +0,08, `PREREG_entity_brier_minimum_teacher.md` par.11). Klassische Regularisierung ist
  in der Entity-Linie nie gemessen: Adam ohne Weight Decay, Dropout im Python-Code ausserhalb der Tests ohne
  Treffer (grep 2026-12-10). Gewichtsmittelung ist NICHT aufgenommen (v35-b08: gemittelter Stand schlechter als
  der Brier-beste, `PREREG_v35_window.md` par.16a). Erwartung begrenzt: am Hauptkopf hat bisher kein Eingriff in
  der Arena getragen (par.12.2).
- **Faktor E, Lesepunkte:** neben der Arena die Epoche des Brier-Minimums und die Luecke Val minus Train je
  Epoche (Verfahren des Train/Val-Brier-Tests); der Faktor wirkt auf den Verfall, wenn die Luecke kleiner
  bleibt, und im Spiel nur, wenn der Haupteffekt z >= 2 erreicht.

g3-b01 und g3-b02 sind die Arme aus par.4; g3-b03 bis g3-b08 am 2026-12-10 gegriffen (`evaluations/`, `docs/`,
`tools/`, `models/`), ohne Treffer.

- **Faktor D, Herkunft:** g2-b14 verlor gegen den Zwilling g2-b29 gepoolt -2,07 Punkte je Partie (z -2,63, 80
  Bloecke) und wird in g3 wiederholt (par.8; `PREREG_entity_g2_input_package.md` par.2).
- **Faktor D, Datenlage (geprueft 2026-12-10):** die Record-Felder `hidden_bonus_chip_kinds` und
  `spent_bonus_chips` stehen in aktuellen Self-Play-Dateien (je EINE Datei entpackt und nach den Feldnamen
  durchsucht: `selfplay_g2-b28s1-arenaform_20261208_1116_g10.pkl`,
  `selfplay_g2-b28s1-offsetcause-all_20261209_0746_g10.pkl`, `selfplay_g1-b58-value-plain_20261203_0436_g10.pkl`;
  Anwesenheit des Namens, keine Inhaltspruefung). Eine Erzeugung mit dem heutigen Wheel liefert sie also. In g2
  fehlten sie in den Tessa- und v34-Klassen, deshalb das Teilfenster (ebd.). Folge fuer das g3-Fenster: es darf
  nur Dateien mit den Feldern enthalten, der Record-Export bricht sonst ab (ebd., "g2-b14 auf dem Teilfenster").
- **Faktor D, Vorbehalt:** als Grund des Scheiterns in g2 ist dort notiert, die Frage
  sei "auf Daten des Erzeugers g1-b58 (Lehrer ohne Chip-Block)" nicht beantwortbar (ebd., laut Bericht der
  zweiten Maschine). Auch g2-b87 hat keinen Chip-Block (Eingang 890, HERLEITUNG aus der Bauform auf
  `g2-b25sN_p_ep2`); seine Partien tragen die Felder, sein Spiel nutzt das Gedaechtnis aber nicht. Ob das die
  Frage wieder unbeantwortbar macht, ist Nutzer-Entscheid vor dem Lauf (par.12.8 Nr. 7). Lesart des Koordinators
  (HERLEITUNG): der Wert-Kopf kann den Eingang auch aus diesen Partien nutzen (sein Ziel ist das echte Ende),
  die Policy-Ziele enthalten kein gedaechtnisgestuetztes Spiel; Erwartung in g3 neutral bis leicht positiv, der
  volle Test waere ein Erzeuger mit Chip-Eingang in g4. Der Vorbehalt erklaert nicht den VERLUST in g2 (gegen
  den Zwilling waere ein nutzloser Eingang neutral); dessen Grund ist offen.
- **Faktor D, BERICHTIGUNG der Lesart (Code gelesen 2026-12-10, Nutzer-Auftrag):** die Suche kennt die Multimenge
  der verdeckten Chips. `determinize_hidden_information_for_body` (`engine/src/net_mcts.rs:3099-3122`) nimmt die
  ECHTEN verdeckten Chips des Zustands (Vorrat plus nicht aufgedeckte Fabrik-Chips), mischt sie und verteilt sie
  neu; aufgedeckte bleiben stehen. Aktiv (`DETERMINIZE_ROOT_HIDDEN_INFO` true, `:3056`), eine Welt je Suche
  (`NUM_DETERMINIZATIONS` 1, `:3189`). Jeder Chip, den die Suche im Baum aufdeckt, stammt also aus dem wahren
  Restbestand; genau dieselbe Menge zaehlt der Eingangsblock (`serialize.rs:516-528`, `chip_memory.rs` Kopf: "Eine
  Determinisierung der Suche ... aendert die Multimenge nicht"). Folge: die Policy-Ziele JEDES Erzeugers enthalten
  bereits Spiel mit Chip-Wissen, soweit die Suche bis zu einer Aufdeckung reicht (eine gezogene Welt, also
  verrauscht); was fehlt, ist allein, dass das NETZ am Blatt und im Prior den Restbestand nicht sieht. Der
  Vorbehalt "Lehrer ohne Chip-Block" ist damit schwaecher als oben geschrieben: ein Erzeuger mit Chip-Eingang ist
  keine Voraussetzung. Zugleich begrenzt es den erwartbaren Gewinn (HERLEITUNG): der Eingang liefert dem Netz, was
  die Suche schon hat.
- **Faktor D, Einordnung des Nutzers (2026-12-10): *"naja, eigentlich gehört er hinein aus transparenz gründen.
  die sachen sind halt bekannt."*** Der Block zeigt nur, was ein Spieler mit Gedaechtnis rechtmaessig weiss
  (`chip_memory.rs` Kopf, Abschnitt "Sicht"); die Frage ist damit eine der Sicht, nicht nur der Staerke
  (`CLAUDE.md`, "Symmetrische Defekte sieht keine Arena"). LESEREGEL, ENTSCHIEDEN (Nutzer auf den Vorschlag des
  Koordinators: *"Ja, passt"*): Faktor D bleibt in g3 ein Faktor, weil die einzige Messung ein Verlust
  ist (-2,07, z -2,63); er wird aber mit umgekehrter Beweislast gelesen: der Chip-Eingang wird Standard ab g4,
  SOFERN sein Haupteffekt nicht verliert (z > -2); bei z <= -2 geht der Befund mit der Bauform an den Nutzer.
- **Nicht aufgenommen: Rumpfstand Epoche 2 gegen 4** (Vorschlag des Koordinators vom selben Tag, auf Nachfrage
  des Nutzers zurueckgezogen): der Faktor haette den Verfall des Werts vermessen, nicht behoben; im besten Fall
  die Groessenordnung von g2-b30 (+1,31 mit zwei Netzen). Der Rumpfstand bleibt eine Festlegung (par.12.8 Nr. 2).
- **Fest in allen acht Laeufen (kein Faktor):** Rundenbloecke in der Form g2-b87 (A1 als Lehrer, dann Stufe 1 und
  Stufe 2, b = 30, mu 0; `tools/chains/entity_g2_b87.ps1`), Eingangsskalierung (par.8), eine Klasse ohne Sockel
  und Schwarm (par.4), Record-Felder (par.6, par.7).
- **Rumpfstand (VORSCHLAG, par.12.8 Nr. 2):** Epoche 2, festgelegt ohne Blick auf die `epoch_history`, wie bei
  g2-b28 und g2-b87 (`PREREG_entity_round_result_heads.md` par.12, "Festgelegt bleibt Epoche 2"). Bei 52.000
  Partien heisst Epoche 2 die doppelte Zahl an Updates; das gehoert zur Definition von Faktor A.
- **Arena je Lauf:** Seite A = der Erzeuger g2-b87 (Trainings-Seed N gegen g2-b87sN, VORSCHLAG wie par.11 E), Seite B = Kandidat, 200 Paare fester
  Laenge @400 je Arena-Seed, zwei Arena-Seeds, Blockgroesse 5, nativ, 14 Threads; gepoolt 80 Bloecke, Margin B
  minus A. Beide Seiten mit derselben Spec OHNE `leaf_value_round_scale` und mit zwei Paessen (Bestand der
  Linie): die Faktoren des Erzeugers sind auf g2-b87 gefittet und duerfen nach par.9 nicht auf ein anderes Netz
  uebernommen werden. Die Referenz ist damit das Netz g2-b87, nicht die Identitaet des Erzeugers. Traegt in Plan
  S der Einpass, entscheidet der Nutzer vor dem ersten Lauf von Plan T, ob beide Seiten mit Einpass spielen.
- **Fallzahl (HERLEITUNG, Varianz je Training 0,41 + 0,36 wie par.12.7):** Haupteffekt aus 8 gegen 8 Trainings,
  SE 0,44, sichtbar ab rund 0,9 Punkten. Jede Zelle steht zweimal: die Seed-Streuung wird IM Plan geschaetzt
  (acht Freiheitsgrade) statt aus `PREREG_arena_seed_variance.md` uebernommen.

### par.12.4 Zurueckgezogen: Faktor D "saubere Partien" und Vortest V0 (g2-b88, g2-b89)

- **Verlauf am 2026-12-10:** der erste Entwurf fuehrte "saubere Partien im Fenster" als Wert-Kopf-Faktor D von
  Plan T, mit einem Vortest V0 (Block-Nachtraining wie g2-b28 auf `g2-b25sN_p_ep2`, g2-Fenster plus 375 bzw. 750
  Partien von g2-b28sN in Arena-Form, Lesung des Achsenabschnitts auf 750 zurueckgehaltenen Partien). V0 wurde
  registriert (Nutzer: *"v0 kannst registrieren"*) als g2-b88 (375) und g2-b89 (750), je Seeds 1 und 2.
- **ZURUECKGEZOGEN am selben Tag, vor Bau und Lauf (Nutzer: *"Ja, umbauen"*).** Grund: die Ursache des Versatzes
  ist gemessen und ist nicht das Rauschen (`PREREG_entity_leaf_value_calibration.md` par.8.2, g2-b28s1, acht
  Klassen je 300 Partien, Einheit Stellung; vom Koordinator dieses Absatzes an der Tabelle nachgelesen). Mit
  Einpass-Blattwert allein faellt der Achsenabschnitt in R2 bis R4 von -0,063 / -0,096 / -0,084 auf -0,018 /
  -0,021 / -0,022, jedes Intervall schliesst den Vergleichswert aus; Gumbel-Stichprobe, Auswahlregel,
  Rueckgabe-Streuung, Startslot, Spiegel und Sparsuche bleiben einzeln auf dem Arena-Form-Wert. Es bleibt ein
  Rest von rund -0,02 mit offener Herkunft.
- **Kennungen:** g2-b88 und g2-b89 bleiben vergeben und unbenutzt; naechste freie g2-b90, t19.
- **Wohin die Frage gewandert ist:** Faktor B von Plan S (par.12.5).

### par.12.5 Plan S: Lese- und Suchknoepfe auf dem Erzeuger g2-b87 (2^(4-1), Generator D = ABC)

| Faktor | Stufe aus | Stufe an | Stand des Baus |
| --- | --- | --- | --- |
| A Stauchung je Runde (Wert-Kopf) | keine | gefittet auf eigenen Partien (par.9) | Spec-Feld `leaf_value_round_scale` vorhanden; Fit-Basis entschieden (`PREREG_entity_leaf_value_calibration.md` par.6.6) |
| B Einpass (Wert-Kopf) | zwei Vorwaertspaesse je Blatt (Bestand aller Entity-Arenen) | `single_pass_other_val` 1 | gebaut, Spec-Feld je Seite (`engine/src/net_mcts.rs:1374-1377`, gelesen in `:2310`, am 2026-12-10 per grep bestaetigt); keine Engine-Aenderung |
| C Tree Reuse (Ast U) | aus | an | gebaut, Smoke auf dem heutigen Suchpfad offen (par.3) |
| D Huellenprofil | Profil v23 | je Traeger neu berechnet | Werkzeug ggf. nachzubauen (`tools/chains/entity_path_to_2000_report.md` Abschnitt 5a, nur dort gelesen) |

| Lauf | A Stauchung | B Einpass | C Reuse | D Profil |
| --- | --- | --- | --- | --- |
| S1 | aus | aus | aus | alt |
| S2 | an | aus | aus | neu |
| S3 | aus | an | aus | neu |
| S4 | an | an | aus | alt |
| S5 | aus | aus | an | neu |
| S6 | an | aus | an | alt |
| S7 | aus | an | an | alt |
| S8 | an | an | an | neu |

- **Faktor B ersetzt "Versatz je Runde"** aus dem ersten Entwurf (Spec-Feld nicht gebaut) und nimmt den in par.10
  vorgemerkten Arm "Einpass gegen zwei Paesse" auf, vorgezogen auf g2-b87. Die Korrekturen B / B' aus par.10
  kaemen nur noch fuer den Rest von rund -0,02 in Frage und stehen in keinem Plan.
- **Faktor B, Budget:** beide Seiten mit gleichem Sim-Budget (@400). Einpass halbiert die Vorwaertspaesse je
  Blatt; die Laufzeit je Partie wird je Lauf berichtet, ein Lauf mit gleichem Zeitbudget ist nicht geplant. Fuer
  das Entity-Netz gibt es bisher keine Arena dazu; die Tessa-Linie fand Einpass gleich stark und 39,4 Prozent
  billiger (`PREREG_evaluator_pretests.md` par.8d, ueber die Kalibrierungs-Prereg gelesen).
- **Faktor A haengt an Faktor B:** die Stauchung wird auf Partien gefittet, und die Steigung kann mit Einpass
  anders liegen. Die Zellen mit beiden Faktoren an (S4, S8) brauchen deshalb einen Fit auf Einpass-Partien, die
  Zellen S2 und S6 einen auf Zwei-Pass-Partien: zwei Fits je Seed (par.12.9 Schritt 1).
- **Vermengung:** AB mit CD, AC mit BD, AD mit BC. Die zwei erwarteten Wechselwirkungen haben je einen
  unplausiblen Partner: Stauchung mal Einpass (beide aendern denselben Blattwert) liegt auf Reuse mal Profil;
  Stauchung mal Huelle (das Huellen-Potential wird nach der Stauchung unskaliert addiert,
  `PREREG_entity_value_metric_validation.md` par.8.6, Vorbehalt a) liegt auf Einpass mal Reuse. Dass die Partner
  klein sind, ist ANNAHME.
- **Netz und Seiten:** g2-b87, Seeds 1 und 2; Seite A die Spec wie bisher gespielt (keine Stauchung, zwei
  Paesse, Reuse aus, Profil v23), Seite B die Spec des Laufs; 200 Paare je Seed, Blockgroesse 5, gepoolt 80
  Bloecke. S1 traegt auf beiden Seiten dieselbe Spec; sein Effekt ist per Aufbau 0 und wird nicht gespielt, Plan
  S kostet also sieben Arenen je Seed.
- **Laufnamen S1 bis S8** sind Platzhalter; Spec-Kennungen und Arena-Tags werden beim Bau vergeben und vorher
  gegriffen (naechste freie g2-b90, t19).
- **Wozu vor der Erzeugung:** die Stauchung des Erzeugers ist entschieden (par.9), am gemeinsamen Netz aber nie
  im Spiel gemessen (w7 / w8 liefen am Tuerme-Stand). Die Erzeugung laeuft mit Einpass
  (`PREREG_entity_leaf_value_calibration.md` par.8.2, "Einordnung": Erzeugungs-Rezept); die Zellen S4 und S8
  sind damit die Einstellung, in der der gestauchte Erzeuger tatsaechlich spielen wuerde. Verliert die
  Stauchung (Haupteffekt z <= -2), geht der Befund an den Nutzer, bevor die Erzeugung startet.

### par.12.6 Leseregeln (vor jedem Lauf)

- **Messgroesse je Lauf:** gepoolte Margin Seite B minus Seite A, Punkte je Partie, 80 Bloecke, Fehler auf
  Block-Ebene.
- **Haupteffekt:** Mittel der vier Laeufe mit Stufe "an" minus Mittel der vier mit "aus". TRAEGT bei z >= 2,
  VERLIERT bei z <= -2, sonst kein Effekt nachgewiesen (kein Gleichheitsbeleg). Ausnahme Faktor D von Plan T:
  umgekehrte Beweislast (par.12.3).
- **Fehler in Plan T:** SE aus den Block-SE der acht Arenen PLUS der Seed-Streuung zwischen den zwei Laeufen
  jeder Zelle (acht Freiheitsgrade); daneben berichtet mit tau^2 0,34 aus `PREREG_arena_seed_variance.md`. Zweifach-
  Wechselwirkungen nur in den vermengten Paaren (par.12.3).
- **Fehler in Plan S:** SE aus den Block-SE (selbes Netz je Seed); Wechselwirkungen nur in den vermengten Paaren
  (par.12.5).
- **Pflicht je Lauf:** Lesung je Runde und die sechs Standard-Kennzahlen je Seite; in Plan S dazu die Laufzeit
  je Partie und Seite.
- **Wert-Lesepunkte je Lauf von Plan T (Bericht ohne Verdikt):** Epoche des Brier-Minimums des Hauptkopfs und
  Abstand Train zu Val (Richtungsregel 3b aus `PREREG_entity_g2_dose_curve.md`: mit Faktor A muss das Minimum
  spaeter kommen, sonst fehlt nicht Menge); Steigung und Brier der Bloecke je Runde; Achsenabschnitt je Runde
  auf eigenen Partien mit zwei Paessen und mit Einpass; Margin der Runden 2 bis 4 gegen den Erzeuger.
- **Abschluss:** die beste Zelle von Plan T mit der besten Spec aus Plan S, Stauchung auf diesem Netz neu
  gefittet, gegen `tessa_live`, feste Laenge, 200 Paare je Seed (`PREREG_entity_search_generations.md` par.7).

### par.12.7 Fallzahl und Kosten (HERLEITUNG)

- **Fallzahl** (aus dem Lagebericht Abschnitt 6, dort hergeleitet; Block-SD 5,7, Seed-Anteil tau^2 0,36): Plan T
  mit 80 Bloecken je Lauf SE 0,62 je Haupteffekt, sichtbar ab rund 1,2 Punkten; Plan S (selbes Netz) SE 0,45,
  sichtbar ab rund 0,9 Punkten. Die belegten Hebel der Linie liegen bei 1,3 bis 1,6 Punkten.
- **Kosten je Lauf von Plan T, Fenster 26.000** (Summe gemessener Stuecke): Training 8 Epochen 2.608 bis 4.070 s;
  A1 rund 570 s; Stufe 1 der Blockform 2.683 s und Stufe 2 3.833 bis 3.905 s (GEBREMST, 6 Threads;
  `PREREG_entity_round_result_heads.md` par.11, "OFFLINE-ERGEBNIS"); zwei Arenen zu je 2.270 bis 2.330 s. Zusammen
  rund 4,0 bis 4,4 Stunden. Bei 52.000 Partien verdoppeln sich Training und Blockkette etwa (Annahme: linear in
  den Zeilen), rund 7 Stunden. Acht plus acht Trainings: rund 86 bis 96 Stunden, obere Schaetzung
  (das Doppelte der Fassung mit acht Trainings).
- **Plan S:** 14 Arenen zu 2.270 bis 2.330 s, rund 9 Stunden (Laeufe mit Einpass kuerzer, nicht gemessen); dazu
  die Fit-Partien: je Seed und Pass-Einstellung 300 Partien genuegen fuer den Achsenabschnitt (par.8.2 dort,
  4,1 bis 4,7 s je Partie mit zwei Paessen, 3,00 s mit Einpass GEBREMST, 10 Threads); ob 300 auch fuer die
  Steigung je Runde reichen, ist offen (der Fit an g2-b28 stand auf 1.500 Partien, par.6.6 dort).
- **Erzeugung:** 52.000 Partien rund 48 Stunden auf einer Maschine bei 3,31 s je Partie (Lagebericht, aus
  `docs/measured_runtimes.md:95`).
- **Caches:** vier (26.000 und 52.000, je mit und ohne Chip-Werte; der Knopf aendert die Eingangsbreite und
  gehoert in den Cache-Schluessel), je Neubau 7.061 s einkernig (`tools/chains/entity_g2_b07_report.md`, im
  Lagebericht gelesen); nur, wenn das Cache-Feld von Faktor C in jedem Cache steht, sonst acht.

### par.12.8 Offene Nutzer-Entscheide zu diesem Plan

1. Aufhebung von par.3 ("eigener Arm je Ast") und par.5 (Ausschluss des faktoriellen Sweeps) fuer die Faktoren
   dieses Plans (par.12.1).
2. Rumpfstand Epoche 2 ohne Blick fuer alle 16 Trainings von Plan T (par.12.3).
3. Kennungen der zwei gestauchten Erzeuger-Identitaeten (g2-b87s1, g2-b87s2) und der Warmstart der g3-Trainings
   (par.11 E).
4. (entschieden, siehe unten: Fit-Basis der Erzeuger-Stauchung.)
5. Val-Satz fuer den Fruehstopp der Bloecke in g3 (bisher die Pruefhaelfte des Tessa-Val-Satzes; mit g3 wandert
   Tessa aus dem Fenster, par.10).
6. Mischgewicht von Faktor C (par.6: "vor dem Lauf festgelegt").

ENTSCHIEDEN am 2026-12-10 (Nutzer: *"Ja, umbauen"*): V0 zurueckgezogen, Faktor D gestrichen, Einpass als Faktor
B von Plan S, Plan T zuerst als 2^2 mit zwei Trainings-Seeds, nach der Praezisierung des Budgets als 2^(4-1)
mit Chip-Gedaechtnis und Weight Decay (par.12.3). Stufe von Faktor E (Nutzer auf den Vorschlag des Koordinators:
*"1e-4 passt"*): 1e-4 entkoppelt (AdamW) auf dem ganzen Netz, nur im Rumpf-Training, ohne Vortest; der Wert ist
ueblich und hier NICHT gemessen. Faktor D (Chip-Gedaechtnis) mit umgekehrter Beweislast, Standard ab g4,
sofern der Haupteffekt nicht verliert (par.12.3).

**Fit-Basis der Erzeuger-Stauchung, REGEL (Nutzer 2026-12-10 auf den Vorschlag des Koordinators: *"Ja,
eintragen"*; festgelegt VOR den Fit-Partien):** je Erzeuger (g2-b87s1, g2-b87s2) werden beide Fits gerechnet, auf
Zwei-Pass-Partien (Arena-Form, par.9) und auf Einpass-Partien. Ueberlappen die Intervalle der Faktoren in jeder
Runde, gilt par.9 wie registriert (Zwei-Pass-Fit). Liegen sie in mindestens einer Runde getrennt, bekommt der
Erzeuger den Einpass-Fit, weil die Erzeugung mit Einpass spielt (`PREREG_entity_leaf_value_calibration.md`
par.8.2). Die Regel wird je Erzeuger angewendet; faellt sie fuer die zwei Seeds verschieden aus, geht das an den
Nutzer. Stand des Wissens beim Festlegen: gemessen ist nur, dass der ACHSENABSCHNITT mit Einpass anders liegt
(ebd.); ob die Steigung sich unterscheidet, ist ungemessen (vom Koordinator dort nicht gelesen). Intervall =
das Bootstrap-Intervall des Fit-Werkzeugs (95 Prozent, Partie als Block; welches Werkzeug das fuer die Steigung
liefert, ist vor dem Lauf zu pruefen). Ausgenommen bleibt die Gruppe der Verlustgewichte (`train.py:3273`, Bestand). Mitentschieden als Teil des Umbaus (im Vorschlag genannt):
Plan S laeuft auf g2-b87 vor der Erzeugung, die Arenen von Plan T laufen ungestaucht.

### par.12.9 Reihenfolge (PLAN)

1. Fit-Partien von g2-b87, Seeds 1 und 2, in Arena-Einstellung mit zwei Paessen und mit Einpass; daraus
   Stauchung je Runde fuer beide Einstellungen und der Achsenabschnitt je Runde (der Versatz ist an g2-b87 noch
   nicht gemessen). Danach die Fit-Regel aus par.12.8 anwenden.
2. Smoke fuer Tree Reuse, Huellenprofil je Traeger; dann Plan S.
3. Einstellung und Identitaet des Erzeugers einfrieren (par.9), Pflichten aus par.6 und par.7.
4. Erzeugung: 52.000 Partien, je zur Haelfte von g2-b87s1 und g2-b87s2; das kleine Fenster (26.000) ist eine
   Teilmenge mit derselben Haelftung.
5. Plan T: 16 Trainings, Blockkette, Arenen; Lesung nach par.12.6.
6. Abschluss-Arena gegen `tessa_live`.

**Mitzulesen bei allen Wert-Lesepunkten von g3:** traegt die Stauchung, stammen alle g3-Partien aus gestauchter
Suche. Suchwert im Ziel (`root_q`, lambda 0,3) und Policy-Ziel sind dann anders skaliert als in g2; ein Vergleich
der g3-Briers mit g2-Zahlen ist kein Vergleich gleicher Ziele (HERLEITUNG).
