<!-- STATUS: ENTSCHIEDEN | Frage: Welche Themen aus g2 werden in der dritten Generation (g3) der Entity-Linie aufgegriffen, und aus welchem Fenster wird g3 trainiert? | Beleg: Erzeuger g2-b87s1/s2, Fenster 52.000 voll gesucht (par.13), Vorab-Messungen vollstaendig (par.13.4); Ast par.15: g3-b11 schlaegt g3-b01 +2,14 (z 3,0), der Kopf-Ast kam in g4 (par.15.9); Champion g3-b18s2; g4-Vormerkungen par.14 stehen im g4-Plan; geschlossen 2026-12-20 (par.16). -->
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
| 2 | Tiling in Runde 5 mit echten Endblaettern (Stufe SR5, bisher Arm g2-b50) | `PREREG_entity_net_tiling.md` par.4i-c | gebaut; Schritt 1 gelaufen 2026-12-15 (+0,20 Punkte je Partie, an der Schwelle; par.4i-f), Arena offen | Arm der g3 (Kennung bei der g3-Planung vergeben); Bauform und Leseregel bleiben par.4i-c |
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

**AUFGEHOBEN fuer die Faktoren des Versuchsplans (Nutzer 2026-12-11: *"aufheben"*):** der Satz "jeder Ast bekommt
einen eigenen Arm" unten gilt nicht fuer die Faktoren von Plan T und Plan S (`PREREG_entity_g3_experiment_plan.md`
par.8 Nr. 1); dasselbe fuer den Ausschluss des faktoriellen Sweeps in par.5.

- **Ast W** (mehrere Welten nur bei knappen Zuegen; Entwurf und Messplan in `PREREG_entity_search_knobs.md`
  par.4b): damals ungemessen und ungebaut; **gemessen 2026-12-24, verliert, bleibt aus** (dort par.4b). Entwurf: Zusatzwelten nur fuer die zwei Finalisten, Mittel der Q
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
  **GEAENDERT 2026-12-14 (Nutzer, `PREREG_entity_net_tiling.md` par.4i-f):** S4 setzt direkt auf S0 auf, S1-S3 sind
  keine Voraussetzung mehr (S3 zurueckgestellt); SR5 ist vor S4 eingetaktet.
  **Dazu Stufe ST (Nutzer 2026-12-07):** die Drafting-Suche laeuft an der Tiling-Grenze ins eigene Tiling weiter,
  nach S3 und vor S4, gekoppelt an Ast U; registriert in `PREREG_entity_net_tiling.md` par.4i-d, nicht gebaut.
  **ZUSCHNITT 2026-12-10 (Nutzer: *"so machen wir das"*; `PREREG_entity_net_tiling.md` par.4i-e):** in g2 laufen
  noch das Einspielen des Baus und g2-b16 (S1); Lauf von S2, Bau und Lauf von S3, S4, SR5 und ST liegen in g3.
  Der Satz oben "S2 und S3 laufen noch in g2 als Arme g2-b23 und g2-b24" ist damit ueberholt. Folge (Herleitung,
  nicht eigens bestaetigt): die g3-Erzeugung spielt noch ohne S4.
  **NACHTRAG 2026-12-11:** g2-b16 (S1) ist offline abgenommen und in t19 schwaecher als S0 (-0,98, z -2,28); die
  Kettenregel ist gefallen (Nutzer), S2 wird in g3 direkt gegen S0 gemessen (`PREREG_entity_net_tiling.md`
  par.4i-e); SR5 wird als gefuehrte Suche gebaut (par.4i-c).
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
- **Nach den Fit-Partien BEIBEHALTEN (Nutzer 2026-12-11: *"beibehalten."*):** Zwei-Pass-Faktoren, in R2 bis R5 nahe 1;
  Zahlen und Folge fuer Plan S in `PREREG_entity_g3_experiment_plan.md` par.8 (Nr. 7) und par.9. Die gestauchten Erzeuger heissen
  g2-b90s1 / g2-b90s2 (ebd. par.8 Nr. 3).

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
  - Beruehrt den Versuchsplan par.12 (dort NICHT geaendert, Entscheid Nutzer): der Vortest V0 (`PREREG_entity_g3_experiment_plan.md` par.4) prueft,
    ob saubere Partien im Fenster den Versatz abtragen; nach par.8.2 der Kalibrierungs-Prereg haengt der Versatz
    aber am zweiten Pass und nicht am Rauschen. Faktor B von Plan S (`PREREG_entity_g3_experiment_plan.md` par.5, Versatz je Runde, nicht gebaut)
    haette mit Einpass einen gebauten Ersatz.
    ERLEDIGT 2026-12-10 (Nutzer: *"Ja, umbauen"*): V0 zurueckgezogen, Einpass ist Faktor B von Plan S und laeuft
    dort auf g2-b87 vor der Erzeugung (`PREREG_entity_g3_experiment_plan.md` par.4, `PREREG_entity_g3_experiment_plan.md` par.5); dieser Arm geht darin auf. Das Nachmessen auf dem
    g3-Netz bleibt als Wert-Lesepunkt von Plan T (`PREREG_entity_g3_experiment_plan.md` par.6).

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

**ERGEBNIS der zwei Nachrechnungen (2026-12-10, Nutzer: *"Ja, rechnen"*; ohne neue Netzauswertung).** Werkzeug
`tools/probes/lambda_sweep_recalc.py`, Artefakt `evaluations/artifacts/lambda_sweep_recalc.json`; Quelle die
Val-Artefakte der Auswahlregel (`arena_epoch_<arm>sN_val_eval.json`) und `lambda_sweep_g2-b25sN_epochs_val_eval.json`.
Grundmenge Tessa-Val-Satz, 150 Dateien, Zeilen mit bekanntem Ausgang je Runde (R3 rund 65.800, R5 rund 48.800 je
Checkpoint); Einheit Brier gegen den reinen Ausgang; Paarung je Datei, 1.000 Datei-Bootstraps, 95 Prozent.

- **Nr. 5 "Beimischung noetig" an Epoche 1: BELEGT.** g2-b27 (lambda 1,0) minus g2-b25 (0,3), beide Epoche 1: R3
  +0,0024 [+0,0013; +0,0035] / +0,0017 [+0,0006; +0,0027] (Seed 1 / 2), R4 +0,0007 / +0,0009 (Intervalle mit 0),
  R5 -0,0006 / +0,0001 (mit 0). Der reine Ausgang ist in R3 in beiden Seeds signifikant schlechter; das Urteil aus
  `PREREG_entity_g2_lambda_sweep.md` par.3 haelt auch am gleichen Epochenstand. Die Groesse liegt unter der
  Arena-Schwelle von rund 0,006 (`PREREG_entity_value_metric_validation.md` par.8.4).
- **Nr. 2 "lambda je Runde": nach der Leseregel GESTUETZT, in 12 von 64 Zellen** (4 lambda mal 8 Epochen mal R1
  bzw. R2; Zelle gestuetzt = DiD-Intervall ohne 0 in beiden Seeds, gleiches Vorzeichen, D(R5) nicht signifikant
  schlechter). Das Muster ist einheitlich gerichtet: mehr Ausgang (lambda 0,5 / 0,7 / 1,0) schadet in R2 (und
  schwaecher in R1) MEHR als in R5, weniger Ausgang (0,15) hilft in R2 mehr als in R5; das Vorzeichen des DiD in R2
  ist bei 0,5 / 0,7 / 1,0 an allen 8 Epochen in beiden Seeds positiv und waechst mit lambda und Epoche (lambda 1,0
  Epoche 8: +0,025 / +0,027), bei 0,15 ab Epoche 3 in beiden Seeds negativ. Lesart (HERLEITUNG): die fruehen
  Runden wollen weniger Ausgang im Ziel als R5, also ein kleineres lambda frueh. Vorbehalte: 64 Vergleiche ohne
  Korrektur (das einheitliche Vorzeichen traegt mehr als jede Einzelzelle); die Effekte nahe der empfohlenen
  Epoche 2 liegen bei 0,001 bis 0,003 Brier, unter der Arena-Schwelle; offline, keine Arena.
- **Wiedervorlage (Nutzer 2026-12-10, auf den Vorschlag des Koordinators):** "lambda je Runde" ist Kandidat fuer den
  Versuchsplan von g4 (kleineres lambda in R1 und R2 als in R5; Profil vor dem Lauf festzulegen). Kein Faktor in g3
  (Plan T voll, `PREREG_entity_g3_experiment_plan.md` par.3).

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
  g2-b28sN, nicht die Seeds untereinander. Plan S laeuft auf genau diesen zwei Netzen (`PREREG_entity_g3_experiment_plan.md` par.5), Stauchung und
  Fit-Partien liegen dann je Erzeuger vor. Seed 3 erzeugt nicht. Folgen, vor der Erzeugung festzulegen:
  (a) zwei eingefrorene Identitaeten mit je eigener Stauchung und eigener Kennung (par.9); (b) das Fenster
  bekommt je Erzeuger eine Klasse, und das kleine Fenster (26.000) und der Val-Split sind je zur Haelfte
  besetzt; (c) von welchem Stand die g3-Trainings warm starten, ist offen (VORSCHLAG: Trainings-Seed 1 von
  g2-b87s1, Seed 2 von g2-b87s2). NEU fuer die Linie: das g2-Fenster hatte EINEN Erzeuger der eigenen Linie
  (g1-b58, `PREREG_entity_g2_window.md` par.4; in `data/` am 2026-12-10 gezaehlt: 800 Dateien
  `selfplay_g1-b58-policy`, 1.204 `selfplay_g1-b58-value`); ob die Erzeugungskette zwei Netze ohne Umbau
  bedient, ist UNGEPRUEFT. Arena von g2-b87 gegen `tessa_live` und der Fortschritts-Lauf gegen g1-b58: GESPIELT
  2026-12-11 (`PREREG_entity_g2_window.md` par.9 ERGEBNIS (c); Tessa-Zahlen unten bei par.13).

### F: Nicht hierher verschoben (im g2-Fenster als entschieden oder ausgelagert markiert, 2026-12-08)

- g2-Fenster par.3 (Wuerfel-Klasse), par.4 (DAgger-Korpus; Lesart (1) bis (3) des Koordinators), par.5 (Punkt d):
  entschieden bzw. umgesetzt, Fundstellen je Vermerk dort.
- Rezeptfrage Traeger-Maske: fuer g3 ENTSCHIEDEN, keine Maske (Nutzer 2026-12-10, par.13.2 unten; umgesetzt in
  `models/entity_g3_train.recipe.json`). Der Vorbehalt in par.4 oben und in
  `PREREG_entity_g2_carrier_mask_arena.md` par.4 betraf g2 (Nachtrag dort im Schluss, 2026-12-17).
- Weg C und Ausflug, Arme g2-b02 bis g2-b05: NACH g3 VERSCHOBEN (Nutzer 2026-12-11), gefuehrt in
  `PREREG_entity_deviation_excursion_benefit.md` par.8; in den Versuchsplan g3 noch nicht aufgenommen.
- Armtabelle g2-Fenster par.5b, Zeile g2-b28: ENTSCHIEDEN (`PREREG_entity_g2_carrier_mask_arena.md` par.4 "ERGEBNIS").

## par.12 Versuchsplan g3: ausgelagert

Seit 2026-12-11 in `PREREG_entity_g3_experiment_plan.md` (Plan T, Plan S, Leseregeln, Kosten, offene Entscheide, Reihenfolge, Ergebnis der Fit-Partien); dort heisst par.12.N par.N. Verweise "par.12.N" in diesem Dokument meinen die Abschnitte dort.

## par.13 Fensterentwurf g3 (ENTWURF 2026-12-10, nichts erzeugt)

Nutzer 2026-12-10: *"dann lass uns mal das fenster für g3 überlegen"*, auf den Entwurf des Koordinators: *"Ja,
eintragen"*. Eingetragen ist der Entwurf; die Punkte in par.13.3 sind Nutzer-Entscheide vor der Erzeugung.

### par.13.1 Was feststeht (aus frueheren Absaetzen, hier nur zusammengezogen)

| Punkt | Stand | Fundstelle |
| --- | --- | --- |
| Menge | 52.000 Partien; das Fenster zu 26.000 ist eine verschachtelte Teilmenge | par.4, `PREREG_entity_g3_experiment_plan.md` par.3 |
| Klassen | EINE Klasse, jede Partie traegt Policy- und Wertziel, keine Trennung Sockel / Schwarm | par.4 |
| Erzeuger | g2-b87s1 und g2-b87s2 je 26.000 Partien, jeder mit eigener Stauchung; die Teilmenge zu 26.000 ist ebenfalls je zur Haelfte besetzt | par.11 E, par.9 |
| Einpass in der Erzeugung | wie im g2-Erzeugungsrezept (`env` `MOSAIC_SINGLE_PASS_OTHER_VAL` 1, `models/entity_g2_generation.recipe.json`, gelesen 2026-12-10) | `PREREG_entity_g3_experiment_plan.md` par.5 |
| Pflicht-Felder | `state_exact_fields`, `game_seed`, `search_seed` (par.7); `deviation`, `excursion_branch`, `excursion_branch_site` (par.2 Nr. 5); `root_margin_mean`, `root_margin_sq_mean` (par.6); `hidden_bonus_chip_kinds`, `spent_bonus_chips` (`PREREG_entity_g3_experiment_plan.md` par.3 Faktor D); alle an einem Probe-Chunk ZAEHLEN, bevor die Erzeugung laeuft | par.6, par.7, par.2 |
| Altbestand | als Messfrage geschlossen; nur die Zusammensetzung ist festzulegen | par.11 A |

### par.13.2 Vorschlag des Koordinators

1. **UEBERHOLT 2026-12-10 durch die Aufteilung des Nutzers unten (Altchampions neu erzeugt, kein Bestand ausser
   g1-b58 voll gesucht).** Urspruenglicher Vorschlag: **Kein Altbestand: das Fenster besteht nur aus Partien von g2-b87s1 und g2-b87s2.** Gruende: (a) BERICHTIGT 2026-12-10: nicht "Tessa-Partien" allgemein, sondern
   der vorhandene Tessa-SOCKEL traegt die Chip-Felder nicht (`selfplay_v35-b16-policy-s400` und `-k12`, je erste
   und letzte Datei: 0 von rund 2.000 Records mit Feld), ebenso der v34-Schwarm und der Tessa-Val-Satz
   (`PREREG_entity_g2_input_package.md` par.2). Der Tessa-SCHWARM (`v35-b16-value-excursion-s400`,
   `-value-deviate-s400`) und alle g1-b58-Klassen tragen sie befuellt (je eine Datei aus der Mitte: alle Records
   mit Feld, rund 93 Prozent nicht leer). Neu erzeugte Partien tragen sie mit jedem Erzeuger. Das Argument gilt
   damit nur fuer den Tessa-Sockel, nicht fuer Altbestand allgemein; (b) Altbestand wuerde den Vergleich 26.000 gegen 52.000 (Faktor A) verwaessern,
   weil sein Anteil sich zwischen den Stufen aendert oder fest beigegeben werden muesste; (c) der Tausch von
   4.000 Altpartien hat in g2 offline weniger als 0,001 Brier bewegt (g2-b07, par.11 A).
2. **Val-Satz aus den eigenen Partien,** je Erzeuger gleich viele Dateien, aus der Teilmenge zu 26.000 gezogen,
   damit beide Fensterstufen denselben Val-Satz haben (Anteil VORSCHLAG rund 2 Prozent der 26.000, also rund 50
   Dateien je Erzeuger; g2 nutzte 40 Erzeuger-Dateien, `PREREG_entity_g2_window.md` par.5). Der Tessa-Val-Satz
   (`data/window_entity_g1_k12_val.txt`) traegt die Chip-Felder nicht und taugt fuer die Zellen mit Faktor D
   nicht; er bleibt als externer Vergleich fuer Netze ohne Chip-Eingang. Beruehrt `PREREG_entity_g3_experiment_plan.md` par.8 Nr. 5 (Val-Satz fuer
   den Fruehstopp der Rundenbloecke).
3. **Suchform der Klasse:** volle Suche @400 mit Abweichung (Weg C, `deviate_prob` 1,0) wie die g2-Klasse `policy`
   (`models/entity_g2_generation.recipe.json`), plus die gemeinsamen Erzeugungs-Knoepfe dieses Rezepts
   (Rueckgabe-Streuung 0,81, Startslot 0,15, Spiegel 0,5, `tau_argmax_from_move` 1, `tau_tiebreak_q` 2,
   `label_rng_split`, `excursion_reshuffle`). In g2 waren 16.000 der 26.000 Partien Sparsuche (`value_only`,
   Klassen value-deviate und value-excursion, ebd.); Sparsuche liefert keine Policy-Ziele und entfaellt mit "eine
   Klasse". Ausfluege und Wuerfel: nach der Aufteilung unten.
4. **Sims 400:** wie die g2-Klassen; Tessa @100 verlor gepaart -11,96 Punkte je Partie
   (`PREREG_entity_g2_generation_sims.md`, laut Kopf des g2-Fensters par.4b-4d).

**ENTSCHIEDEN 2026-12-10 (Nutzer): alle 52.000 Partien mit voller Suche und Policy-Ziel, keine Sparsuche, keine
Maske** (*"ich hätte 52000 voll mit policy gemacht und nichts davon sparsuche oder policy maskiert"*; vorher auf die
Frage nach dem Schwarm: *"Nein, alle mit voller Suche"*). Folge: der vorhandene Schwarm-Bestand von g1-b58 und Tessa
(`value_only`, rund 70 Prozent der Records mit `policy_target_valid` false, je eine Datei gezaehlt 2026-12-10) kommt
nicht ins Fenster; voll gesucht im Bestand sind nur g1-b58 `policy` und `policy-dice-v2-r1` (je 200 Dateien).

**Aufteilung nach Erzeugern, Vorschlag des Nutzers (2026-12-10), Zuordnung der Champions vom Koordinator nach dem
Muster von g2 gelesen und vom Nutzer bestaetigt** (*"ja wäre so"*): neu = g2-b87, alt = g1-b58, alt-alt = Tessa.

| Erzeuger | Wuerfel | normal (Weg C) | Ausflug | Weg C | Summe |
| --- | --- | --- | --- | --- | --- |
| g2-b87 (s1 / s2 je Haelfte) | 4.000 | 4.000 | 8.000 | 8.000 | 24.000 |
| g1-b58 | - | 4.000 | 8.000 | 8.000 | 20.000 |
| Tessa | - | - | 8.000 | - | 8.000 |

Offen dazu (par.13.3 Nr. 5 und 6): ob die Altchampion-Anteile so bleiben oder kleiner werden (Einwand des
Koordinators: Policy-Ziele schwaecherer Spieler; Ausnahme Tessa, falls sie staerker spielt als g2-b87, was die
fehlende Arena gegen `tessa_live` zeigt), und ob ein Teil als g1-b58 GEGEN den Erzeuger gespielt wird (Nutzer:
*"ich würd ja im self play einen teil g1-b58 gegen den erzeuger spielen lassen"*; Vorlaeufer
`PREREG_asymmetric_selfplay.md` par.7b1: G gegen v32-b01 ohne neue Stellungen fuer die Policy, Wertziele der
G-Seite um -0,10 verzerrt; Schalter `--opponent-model` schliesst Wuerfel und Ausflug aus und gibt dem Gegner kein
eigenes Spec, `engine/src/self_play.rs:10479`).

**AUFTEILUNG GEAENDERT 2026-12-10 (Nutzer, auf den Einwand zu den Altchampion-Anteilen: *"dann erhöhe den anteil
des erzeugers"*); Zahlen vom Koordinator gesetzt, ersetzt die Tabelle oben:**

| Erzeuger | Wuerfel | normal (Weg C) | Ausflug | Weg C | Summe | Anteil |
| --- | --- | --- | --- | --- | --- | --- |
| g2-b87 (s1 / s2 je Haelfte) | 4.000 | 8.000 | 14.000 | 14.000 | 40.000 | 77 % |
| g1-b58 | - | - | 4.000 | 4.000 | 8.000 | 15 % |
| Tessa | - | - | 4.000 | - | 4.000 | 8 % |

- Die Teilmenge zu 26.000 (Faktor A) halbiert jede Zelle der Tabelle.
- Die Such-Momente fuer Faktor C tragen nur die g2-b87-Partien (par.13.1); ihr Anteil steigt damit von 46 auf
  77 Prozent.
- Ein Anteil g1-b58 gegen den Erzeuger (Nr. 6) wuerde aus den 8.000 von g1-b58 genommen, nicht zusaetzlich.
- Tessa bleibt klein, bis die Arena gegen `tessa_live` zeigt, ob sie staerker spielt als g2-b87; dann waere ihr
  Anteil neu zu entscheiden (Nr. 5). Vorwissen: g2-b28 schlaegt `tessa_live` gepoolt +2,69 Punkte je Partie (z 3,81, 80
  Bloecke; Lagebericht g2, in STATUS nachgerechnet), g2-b87 schlaegt g2-b28 um +1,62; dass Tessa staerker spielt
  als g2-b87, ist damit unwahrscheinlich (HERLEITUNG, Ketten von Margins addieren sich nicht zwingend). GEMESSEN
  2026-12-11 (zweite Maschine, nachgerechnet): g2-b87 gegen `tessa_live` gepoolt +2,31 [+1,00; +3,61] Punkte je Partie
  (z 3,46, 80 Bloecke; s1 +3,76, s2 +0,84), Siegquote 0,547 [0,514; 0,581] (s1 0,580, s2 0,515). Tessa spielt nicht staerker als g2-b87; der Anteil bleibt Nutzer-Entscheid.
- Kosten (HERLEITUNG, Planungsgroesse 3,31 s je Partie, fuer g2-b87 ungemessen): 40.000 Partien rund 37 Stunden
  auf einer Maschine, auf zwei Maschinen je Seed rund 18 Stunden; dazu g1-b58 und Tessa (Tessa rund 4,3 bis 5,5 s
  je Partie, `docs/measured_runtimes.md:95` und die DAgger-Zeile).

### par.13.3 Offene Nutzer-Entscheide zum Fenster

1. (entschieden: Wuerfel, normal, Ausflug, Weg C nach der Aufteilung oben, alle mit voller Suche.)
2. Val-Anteil (Vorschlag rund 50 Dateien je Erzeuger) und ob der Tessa-Val-Satz als externer Vergleich
   mitgefuehrt wird.
3. Verteilung auf die Maschinen (VORSCHLAG: s1 hier, s2 auf der zweiten Maschine, je 26.000 Partien).
4. Versions- und Dateinamen der Klassen (Dateien heissen nach dem Erzeuger, Kennung der gestauchten Identitaet
   aus `PREREG_entity_g3_experiment_plan.md` par.8 Nr. 3) und Seed-Bereiche (vor der Vergabe greppen).
5. Tessa-Anteil nach der Arena gegen `tessa_live` (gesetzt 4.000, Aufteilung oben).
   **ENTSCHIEDEN 2026-12-11 (Nutzer): bleibt** (*"er ist klein und darf bleiben"*), 4.000 Partien.
6. g1-b58 gegen den Erzeuger als Anteil (aus den 8.000 von g1-b58), mit Sonde vorher. **2026-12-11 (Nutzer): "sonde zuerst"**;
   der Anteil wird erst nach der Sonde entschieden, die Erzeugung der uebrigen Klassen wartet nicht darauf. Offen ist nur noch, ob der
   Anteil kommt; die LESEREGEL DER SONDE ist ENTSCHIEDEN (Nutzer 2026-12-10: *"Ja, so lesen"*):
   - Sonde: rund 200 Partien g2-b87 gegen g1-b58 mit `--record-sides primary`, daneben dieselbe Zahl g2-b87 gegen
     sich selbst in derselben Spielform (Weg C), gleiche Seeds.
   - Messgroesse: Verschiebung des TATSAECHLICHEN Wertziels der g2-b87-Records, also des gemischten Seiten-Ziels
     (0,3 Partie-Ende plus 0,7 Suchwert, `PREREG_entity_brier_minimum_teacher.md` par.1), Mittel der Partien
     gegen g1-b58 minus Mittel der Partien gegen sich selbst, je Runde und gepoolt; Einheit Wahrscheinlichkeit,
     Grundmenge Drafting-Records der g2-b87-Seite, Intervall 95 Prozent per Block-Bootstrap ueber Dateien. Nicht
     die rohe Siegrate (Vorlaeufer `PREREG_asymmetric_selfplay.md` par.7b1): der Suchwert ist schon "gegen sich
     selbst" gerechnet, verschoben ist nur der Anteil vom Partie-Ende (HERLEITUNG, Begruendung im Gespraech
     2026-12-10). Der Form-Teil (vom echten Ende) wird mitberichtet.
   - Grenze wie `PREREG_asymmetric_selfplay.md` par.5 (S3, Regel b): verzerrt, wenn das Intervall die 0
     ausschliesst UND der Betrag ueber 0,03 liegt; dann kommt der Anteil nicht ins Fenster.
   - Zweite Bedingung wie par.7b: KL(Ziel || Prior) der g2-b87-Seite gegen g2-b87 gegen sich selbst, CI ganz ueber
     0, sonst bringt der Gegner keine neuen Stellungen und der Anteil entfaellt.
   - Vorher am Code pruefen: die Gegner-Seite spielt ohne die Stauchung von g2-b87 (der Schalter gibt dem Gegner
     kein eigenes Spec, `engine/src/self_play.rs:10479`), und zwei Entity-Netze verschiedener Bauform laufen in
     einer nativen Partie.
   - **CODE-PRUEFUNG 2026-12-11 (Fahrplan Phase 0): erste Vorbedingung NICHT ERFUELLT, Anteil ENTFAELLT.** Das
     Gegner-Netz bekommt nur Netz, Seite, Seitenfilter und Sims (`OpponentConfig`, `engine/src/self_play.rs:5043-5049`,
     gebaut in `:10668-10674`), keine eigene `SearchConfig`; die Partie laeuft mit der `search_config` des Laufs
     (`:10690-10692`). g1-b58 spielte damit mit der Spec von g2-b90sN, also mit der Stauchung von g2-b87, entgegen
     par.9 ("Faktoren eines anderen Netzes werden nicht uebernommen"). Ohne Engine-Bau (Wheel bis zum Ende der
     Erzeugung eingefroren, Fahrplan par.10.1 Nr. 2) nicht behebbar. Nach E6 (`PREREG_entity_g3_experiment_plan.md`
     par.10.2, Rueckfall) bleiben alle 4.000 Weg-C-Partien von g1-b58 Selbstspiel; die Sonde wird nicht gespielt.
     Ein eigenes Gegner-Spec waere Engine-Code fuer g4 (Nutzer-Entscheid).

### par.13.4 Vor dem Start zu klaeren (Vorbedingungen, kein Entscheid)

- **Export mit Such-Momenten:** von g2-b87 liegen nur `models/alphazero_g2-b87sN_leafeu.onnx` vor (ls 2026-12-10).
  Faktor C braucht den Export mit `--margin-moments` (Dateiname mit `_moments`, par.6 Pflicht 2), sonst fehlen
  `root_margin_mean` / `root_margin_sq_mean` in allen g3-Records. UNGEPRUEFT: ob der Export mit Rundenbloecken
  und Momenten zusammen geht; native Paritaet danach wie bei jedem Export.
- **Kosten:** die Planungsgroesse 3,31 s je Partie ist volle Suche (Klasse policy-s400, Entity g1k nativ, 10
  Threads, `docs/measured_runtimes.md:95`), also dieselbe Suchform wie hier. Fuer g2-b87 (mit Rundenbloecken,
  Einpass, Stauchung) ist sie NICHT gemessen; die laufenden Fit-Partien (`PREREG_entity_g3_experiment_plan.md` par.9 Schritt 1, Arena-Form, 10
  Threads) liefern eine erste Zahl fuer dieses Netz, der Probe-Chunk die Zahl der Erzeugungs-Einstellung. Bei
  3,31 s: 52.000 Partien rund 48 Stunden auf einer Maschine (HERLEITUNG). Nachtrag 2026-12-11: g2-b87 mit Einpass in Arena-Form
  (meiste Besuche, ohne Wurzelrauschen) gemessen 2,90 / 3,14 s je Partie (`PREREG_entity_g3_experiment_plan.md` par.9); die Erzeugungsform
  (Gumbel-Auswahl, Ausflug, Wuerfel) ist damit NICHT gemessen, die Groessenordnung der Planungsgroesse passt.
- **Speicher:** 52.000 Partien zu rund 195 Zustaenden sind rund 10 Mio. Zustaende, doppelt so viel wie g2
  (HERLEITUNG aus `PREREG_entity_g2_window.md` par.4). Spitzenbedarf von `train.py` und Groesse des Monolithen
  sind nicht gemessen; ein Cache-Bau ueber das volle Fenster vor dem ersten Training zeigt es.
- **Probe-Chunk:** Pflicht-Felder zaehlen (par.13.1), Laufzeit je Partie, Stauchung im Lauf-Manifest sichtbar.
- **Einpass-Smoke und Auffuellen mit Sims (PLAN, registriert 2026-12-11 VOR dem Lauf; Nutzer: *"mach auch einen
  smoke test wieviel wanduhr wir durch den einpass gewinnen und dann fuellen wir die gewonnene zeit mit sims
  auf"*):** Die Erzeuger-Specs `models/g2-b90s{1,2}.spec.json` tragen kein `single_pass_other_val`; dann gilt
  die Umgebung `MOSAIC_SINGLE_PASS_OTHER_VAL` (`engine/src/net_mcts.rs:1374-1375`, `:1819`). KORRIGIERT
  2026-12-11: die erste Fassung schloss daraus "zwei Vorwaertspaesse", das war ungeprueft. Das g2-Erzeugungsrezept
  setzt die Umgebung auf 1 (`models/entity_g2_generation.recipe.json`), die g2-Erzeugung lief also mit Einpass; ein
  g3-Rezept gibt es noch nicht. Gemessen ist die Ersparnis nur in Arena-Form (37 Prozent,
  `PREREG_entity_g3_experiment_plan.md` par.9), nicht in der Erzeugungsform.
  - Arme auf g2-b90s1, Erzeugungsform, gleiche Seeds, 10 Threads, exklusiv: (A) zwei Paesse
    (`MOSAIC_SINGLE_PASS_OTHER_VAL` 0); (B) Einpass (1); (C) wie B, `main` in `node_kind_net_sims` so erhoeht, dass die Wanduhr je Partie
    der von A entspricht. Kennungen der Spec-Varianten vor der Vergabe greppen.
  - Messgroesse: Sekunden je Partie aus dem Lauf-Manifest (`laufzeit`), Grundmenge die Partien des Arms. Start
    von C: `main_C = 565 * t_A / t_B` (HERLEITUNG, `main` traegt rund 90 Prozent der Sims in R1-R4; die Schaetzung
    ueberschaetzt leicht), dann EIN Nachstellschritt, falls t_C ausserhalb +-5 Prozent von t_A liegt.
  - Nur Wanduhr, keine Staerke: ob Einpass und mehr `main` gleich oder staerker spielen, beantwortet der Schritt
    "lernt das Netz noch" (Skill-Schritt 1b, Sims-Messungen) und Plan S Faktor B, nicht dieser Smoke.
  - **ERGEBNIS A / B (2026-12-11):** je 100 Partien, Seeds 20295000, 10 Threads, Rezept
    `models/entity_g3_einpass_smoke.recipe.json`, Manifeste `data/manifest_g2-b90s1-smoke2pass_20261211_051920.json`
    und `..._smoke1pass_20261211_053925.json`. (A) zwei Paesse 1.199,1 s Wanduhr, 11,99 s je Partie (20.438 Zuege);
    (B) Einpass 595,4 s, 5,95 s je Partie (20.651 Zuege). Einpass spart in der Erzeugungsform 50 Prozent (Faktor
    2,01; in Arena-Form 37 Prozent). Nebenlast: neben A wenige Sekunden Skriptlast, neben B rund 2 Minuten ein
    Datei-Grep ueber den Baum; beide Zahlen gelten als moeglicherweise leicht GEBREMST. Arm C: `main_C` = 565 *
    11,991 / 5,954 = 1.138, Spec `models/g2-b91s1.spec.json` (g2-b90s1 mit `main` 1.138), Klasse
    `c-1pass-main1138`.
  - **ERGEBNIS C (2026-12-11):** 581,9 s, 5,82 s je Partie (20.630 Zuege, Manifest
    `data/manifest_g2-b91s1-smoke1pass_20261211_055042.json`); die Records tragen `main` 1.138 (`search_sims`, eine
    Datei: 782 von 2.107 Records). Doppelte `main`-Sims kosten damit fast keine Wanduhr; die Annahme hinter der
    Startformel (`main` traegt die Kosten) ist WIDERLEGT, die Einpass-Ersparnis sitzt ausserhalb der Drafting-Suche
    (wo, ist ungeprueft). t_C liegt weit ausserhalb +-5 Prozent von t_A; der eine Nachstellschritt der Regel ist
    `main` 2.344 (1.138 * 11,991 / 5,819). Kosten des Fensters mit Einpass (HERLEITUNG, je Partie gleich teuer
    angenommen): 52.000 Partien rund 85 Stunden Maschinenzeit; zwei Paesse sind nur die Bezugsgroesse, keine
    Erzeugungsoption.
- **Sims-Messung "lernt das Netz noch" (PLAN, registriert 2026-12-11 VOR dem Lauf; Nutzer: *"ja, so machen, arena
  erst wenn info"*, zur Aufnahme-Pruefung: *"dann mach das mal"*):** Vorbild `PREREG_entity_g2_generation_sims.md`
  par.4d. Drei Teile, nacheinander, exklusiv, nach dem Einpass-Smoke:
  - (a) **Information oder Rauschen (Vorschau).** Schueler wie Smoke-Arm B (g2-b87s1 mit Spec g2-b90s1,
    Erzeugungsform Klasse `policy`, Einpass, Seeds ab 20295000, 100 Partien); Lehrer dasselbe Netz ueber den
    DAgger-Pfad, einmal mit Spec g2-b90s1 (N), einmal mit einer Spec, die alle Werte in `node_kind_net_sims`
    verdoppelt und `r5_net_sims` 400 laesst (2N). Geprueft 2026-12-11: die Lehrer-Suche nimmt die Sims je
    Knotenart aus ihrer eigenen Spec (`engine/src/self_play.rs:5389` ueber `round_adjusted_base_sims`,
    `engine/src/net_mcts.rs:9054-9063`); Runde 5 ist damit die Kontrolle und muss bitgleich sein. Identitaet: die
    gespielten Zuege beider Lehrerlaeufe gleich denen von Smoke-Arm B. Auswertung
    `tools/probes/sims_information_check.py --target u`: je Runde Brier-Differenz N minus 2N, gepaart je Stellung,
    dazu der mittlere Fehler (Achsenabschnitt) je Stufe, weil der Einpass-Versatz ein systematischer Fehler ist
    und mehr Sims nur Rauschen senken. Lesart wie par.4d dort: Information, wenn eine der Runden 2-4 signifikant
    positiv ist und keine signifikant negativ. K8a dazu: Anteil Lehrerzug N ungleich 2N je Runde gegen einen
    Rauschboden aus Schuelerzug gegen Lehrerzug bei N an Records ohne Abweichung (gleiche Spec und Sims, nur anderer
    Such-Seed; HERLEITUNG, Vergleichbarkeit der beiden Zugdefinitionen vor der Auswertung am Code pruefen).
    Staerkearena N gegen 2N nur, wenn (a) Information zeigt.
  - (b) **Divergenz Netz gegen Suche** je Stufe aus denselben Records (`tools/probes/net_search_divergence.py`).
  - (c) **Rueckblick: hat das Training die Luecke aufgenommen?** Auf dem g2-Val-Satz (`data/window_entity_g2_val.txt`,
    40 Dateien `g1-b58-policy`, nicht trainiert) je Drafting-Record mit mehr als einer legalen Aktion:
    KL(Suchpolicy des Records || Prior) und Anteil "Suchzug ist nicht der Prior-Favorit", einmal mit dem Prior des
    Erzeugers g1-b58 (die Luecke, die g2 lernen sollte), einmal mit g2-b87s1 und g2-b87s2 (was nach dem Training
    bleibt); Aufnahme = 1 - KL(g2-b87) / KL(g1-b58), je Runde und gepoolt, CI Datei-Bootstrap. Grenze der Lesart
    (HERLEITUNG): die verbleibende KL enthaelt das Rauschen der Ziele selbst (Gumbel-Ziel bei endlichen Sims);
    ohne dessen Boden ist "Kapazitaet oder Datenmenge" nicht von "Zielrauschen" zu trennen. Kein Entscheid aus (c)
    allein.
  - Kosten: nicht gemessen. Ergebnisse hier, Kopf und Index im selben Zug.
  - **ERGEBNIS (a) 2026-12-11: KEINE Information bei 2N.** Artefakt `evaluations/artifacts/g3_sims_information_N_vs_2N.json`,
    je 100 Partien, n 14.506 Stellungen mit Lehrer-Label (alle Runden), Einheit U-Brier je Stellung. Differenz
    N minus 2N gepoolt +0,00010 [-0,00012; +0,00030]; R2 +0,00025, R3 -0,00043, R4 +0,00067 [-0,00005; +0,00128],
    keine Runde signifikant. Wert bewegt um mehr als 0,05: 0,4 Prozent der Stellungen. Kontrolle R5 bitgleich
    (Differenz 0, gleicher Lehrerzug 100 Prozent, n 2.047). Nach der Regel oben: keine Staerkearena N gegen 2N.
  - **ERGEBNIS (c) 2026-12-11: rund 9 Prozent der Luecke aufgenommen.** Artefakte
    `evaluations/artifacts/g3_absorption_{g1-b58,g2-b87s1,g2-b87s2}.json`, g2-Val-Satz, n 57.835 Drafting-Entscheide, Einheit
    nats je Entscheid. KL(Suche || Prior) gepoolt g1-b58 1,029, g2-b87s1 0,936, g2-b87s2 0,937; je Runde aufgenommen
    R1 15, R2 12, R3 8, R4 4, R5 6 Prozent. Zugabweichung vom Prior-Favoriten 0,540 gegen 0,529 / 0,531. CI der Quote
    offen.
  - **ERGEBNIS Rauschboden 2026-12-11.** Sonde `tools/probes/g3_target_noise_floor.py`, Artefakt
    `evaluations/artifacts/g3_target_noise_floor.json`. Grundmenge: Drafting-Records mit Lehrer-Label in N und 2N, mehr als
    eine legale Aktion, nicht die Weg-C-Abweichstelle; Zustand in Smoke-Arm B, Lehrer N und Lehrer 2N gleich (geprueft
    je Stellung); n 14.407. Vergleichbarkeit am Code geprueft: der Lehrer sucht mit Wurzelrauschen und deterministisch
    wie der Schueler (`engine/src/self_play.rs:5310-5321`, TeacherConfig), Einpass in beiden Manifesten; Schueler und
    Lehrer N unterscheiden sich nur im Such-Seed (`game_seed ^ TEACHER_SEED_DISTINGUISHER`, :5385-5386).
    | Runde | Zug Schueler != Lehrer N | Zug N != 2N | KL Schueler||N (nats) | KL N||2N (nats) |
    |---|---|---|---|---|
    | R1 | 0,242 | 0,179 | 0,293 | 0,389 |
    | R2 | 0,261 | 0,202 | 0,728 | 0,791 |
    | R3 | 0,283 | 0,224 | 0,964 | 1,085 |
    | R4 | 0,277 | 0,223 | 1,057 | 1,085 |
    | R5 | 0,260 | 0 | 0,790 | 0 |
    | alle | 0,265 | 0,177 | 0,760 | 0,715 |
    Lesart: zwei Suchen DESSELBEN Netzes mit gleichen Sims und nur anderem Seed liegen im Mittel 0,76 nats auseinander und
    waehlen in 26,5 Prozent der Stellungen verschiedene Zuege. Die Verdopplung der Sims bewegt Zug und Ziel weniger als ein
    neuer Seed (Zug 17,7 gegen 26,5 Prozent; N und 2N teilen allerdings den Seed, der Vergleich ist darum nicht sauber
    gepaart). Folge fuer (c) (HERLEITUNG): die Luecke KL(Suche || Prior) von g1-b58 (1,029 nats) besteht zu einem grossen
    Teil aus Zielrauschen; ein Netz, das den Erwartungswert der Suchpolicy traefe, laege immer noch etwa beim halben
    paarweisen Abstand (grob 0,38 nats, bei symmetrischem Rauschen) von einem einzelnen Ziel entfernt. Der lernbare Teil
    der Luecke ist damit eher 0,4-0,65 nats, nicht 1,03; die aufgenommenen 0,09 nats waeren 14-23 Prozent davon. Eine
    Schaetzung, kein gemessener Boden: die Halbierung ist ungeprueft.
    **NACHTRAG 2026-12-20: gemessen, die Schaetzung ist ueberholt.** Gegen den Prior gestellt nimmt das Mittel zweier
    Suchen 0,085 nats (9,0 Prozent) aus der Luecke, n 14.407; Zielrauschen danach rund 0,17 nats, lernbar rund 0,77
    (HERLEITUNG). Fundstelle `PREREG_entity_g4_experiment_plan.md` par.7 Nr. 8.
  - **ERGEBNIS Aufnahme je Policy-Epoche 2026-12-11 (Nutzer *"Ja, nachrechnen"*): spaete Epochen nehmen kaum mehr auf.**
    Kette `tools/chains/entity_g3_absorption_epochs.ps1`, Staende `g2-b25sN_p_ep2/7/8` aus restic 85c73559, Artefakte
    `evaluations/artifacts/g3_absorption_g2-b25s{1,2}_p_ep{2,7,8}.json`, gleiche Grundmenge wie (c), n 57.835. KL gepoolt
    s1 0,936 / 0,922 / 0,924, s2 0,937 / 0,923 / 0,924 (ep2 / ep7 / ep8); Aufnahme damit 9,0 Prozent bei ep2 und 10,4
    Prozent bei ep7. Je Runde ep7 gegen ep2 (s1): R1 0,690 gegen 0,742, R2 0,969 gegen 0,986, R3 0,990 gegen 1,006,
    dagegen R4 1,020 gegen 1,008 und R5 0,963 gegen 0,947 (schlechter). Die Zugabweichung faellt von 0,529 auf 0,517.
    Lesart: der fruehe Abbruch der Policy bei Epoche 2 kostet hoechstens rund 1,5 Prozentpunkte Aufnahme; der
    Engpass liegt nicht im Rezept, sondern ist mit dem Rauschboden oben vereinbar (HERLEITUNG). ep2 ist zugleich der
    Rumpf von g2-b87 (Zahlen gleich g2-b87sN, Kontrolle).
  - **ERGEBNIS Nachstellschritt C2 und Kostenprofil 2026-12-11 (exklusiv, vor einem Neustart der Maschine
    abgeschlossen).** C2 (Einpass, Spec `g2-b93s1` = g2-b90s1 mit main 2.344, 100 Partien, gleiche Seeds, 10 Threads):
    981,2 s, 9,81 s je Partie (Manifest `data/manifest_g2-b93s1-smoke1pass_20261211_063712.json`); main kostet ab
    dieser Hoehe also doch Zeit. Nach (a) bringen mehr Sims keine messbare Information; C2 ist damit kein Kandidat.
    Kostenprofil (`tools/probes/selfplay_cost_profile.py`, je 20 Partien, g2-b87s1 mit Spec g2-b90s1, nativ, im
    Prozess, Artefakte `evaluations/artifacts/selfplay_cost_profile_g3_profile_{1pass,2pass}.json`), Anteile an der
    Threadzeit (Grundmenge Summe der Partiedauern ueber alle Threads): Einpass Netz-Inferenz 57 Prozent, Tiling-Loeser
    23, Suche ohne Netz 9, Bootstrap-Wert gesamt 9 (davon ohne Netz 3), Merkmalsbau 4; zwei Paesse Netz 69, Tiling 15.
    Einpass halbiert die Netzzeit je Partie (11,8 gegen 23,3 s Threadzeit), die Aufrufzahl ist gleich (rund 51.000
    je Partie). OFFENER WIDERSPRUCH: das Profil laeuft mit 2,53 s je Partie Wanduhr (Einpass), Smoke-Arm B unter
    `self_play.py` mit 5,95 s, beide nativ und 10 Threads; die Ursache ist nicht geprueft.
  - **NACHTRAG 2026-12-11 nachmittags: alle Wanduhr-Zahlen der Smoke-Arme A, B, C und C2 von heute frueh sind GEBREMST.**
    Nach einem Neustart der Maschine laeuft derselbe Arm B (gleiche Klasse, Seeds, 100 Partien, 20.651 Zuege) mit
    313,3 s, 3,13 s je Partie statt 5,95 (Manifest `data/manifest_g2-b90s1-speedprobe-b100_*.json`); die Ursache der
    Bremse vorher ist nicht bekannt. Die In-Prozess-Profile (2,5 s) waren nicht betroffen; Chunk 10 gegen 50 macht
    keinen nennenswerten Unterschied (20 Partien: 3,10 gegen 2,67 s), `played_action` kostet nichts (2,62 gegen 2,53 s).
    Arm C wiederholt (Spec g2-b91s1, main 1.138, gleiche Seeds, 100 Partien, 20.630 Zuege): 527,8 s, **5,28 s je Partie,
    +69 Prozent gegen B**; die fruehere Lesart "Drafting-Sims fast kostenlos" ist damit ein Artefakt der Bremse und
    zurueckgenommen. Folge fuer die Spec: g2-b90s1 mit Einpass. Erzeugung 52.000 Partien bei 3,13 s rund 45 Stunden
    auf einer Maschine (HERLEITUNG, gemessen nur an g2-b87s1).
  - **ERLEDIGT 2026-12-11: Export mit Such-Momenten.** `export_onnx.py --version g2-b87sN --margin-leaf-mode eu
    --margin-moments` ergibt `models/alphazero_g2-b87s{1,2}_moments_leafeu.onnx` (je 9.721.806 Byte); Rundenbloecke
    und Momente gehen zusammen. Probe in der Erzeugungsform (Klasse b-1pass, 20 Partien, Seeds 20295000, Version
    g2-b90s1-momentsprobe) gegen denselben Lauf mit dem Bestandsexport (g2-b90s1-speedprobe-c50): Zugverlaeufe und
    `played_action` in allen 20 Partien gleich; 2.892 von 2.892 Records mit `root_win_p` tragen `root_margin_mean` /
    `root_margin_sq_mean`, Varianz nirgends negativ; `state_exact_fields`, `game_seed`, `deviation` und
    `state.hidden_bonus_chip_kinds` auf allen 4.125 Records, `search_seed` auf allen Records mit Suche.
    `spent_bonus_chips` steht je Spieler nur, wenn nicht leer (`engine/src/chip_memory.rs:67-69`), `excursion_branch*`
    nur in Ausflugspartien (die Klasse hat keine). 2,55 s je Partie.
  - **ERGEBNIS (b) 2026-12-11: doppelte Sims ruecken die Suche etwas weiter vom Prior ab.** Kette
    `tools/chains/entity_g3_divergence_sims.ps1`, Werkzeug `tools/probes/net_search_divergence.py` (Netz g2-b87s1, Blattwert
    eu), Artefakt `evaluations/artifacts/g3_sims_divergence_N_vs_2N.json`, 126 s (cuda). Grundmenge je Stufe: Records der
    Lehrerlaeufe aus (a) mit Suche und mehr als einer legalen Aktion, n 14.506; Einheit Anteil bzw. nats je Entscheid.
    N gegen 2N: |Wert Wurzel minus Netz| > 0,10 in 27,5 gegen 28,2 Prozent; Suchzug ungleich Prior-Favorit 51,1 gegen
    53,8 Prozent; KL(Suche || Prior) Median 0,646 gegen 0,787 nats. Lesart (HERLEITUNG): 2N bewegt Ziel und Zug messbar,
    aber ohne Gewinn an Information (a); zusammen mit dem Rauschboden (0,76 nats zwischen zwei Suchen gleicher Sims) ist
    die zusaetzliche Abweichung eher Streuung als Wissen. Vorbehalt: das rohe Netz ist der Hauptkopf; in R1 bis R4 sucht
    die Engine mit den Rundenbloecken, der Wert-Vergleich dort ist Hauptkopf gegen Blocksuche. Die Vorab-Messungen
    von Skill-Schritt 1b sind damit vollstaendig.

## par.14 Kandidaten fuer g4 (Sammelstelle, angelegt 2026-12-10)

Nur Zeiger und Vormerkungen, keine Registrierung: Kennung, Leseregel und Entscheidungsmetrik kommen erst mit dem
Versuchsplan von g4 (`/mosaic-generation-gap-report`).
Planung dazu (Entwurf, 2026-12-11): `PREREG_entity_g4_experiment_plan.md`.

- **Schon an g4 gebunden (Fundstellen):** Self-Play mit Netz-Tiling S4 (`PREREG_entity_net_tiling.md` par.4i-e,
  Nutzer 2026-12-10 *"korrekt"*); Chip-Gedaechtnis als Standard, sofern es in Plan T nicht verliert (`PREREG_entity_g3_experiment_plan.md` par.3,
  LESEREGEL ENTSCHIEDEN); lambda je Runde (par.11 B, Ergebnis der Nachrechnung 2026-12-10).
- **NEU: Traegt der Attention-Rumpf? (Nutzer 2026-12-10: *"mach das"*, auf den Vorschlag des Koordinators, als
  Kandidat fuer g4, nicht in g3.)**
  - **Anlass:** von 2.255.696 Parametern des g2-b25 sitzen 63 Prozent in der Fusion und 20 Prozent im Flach-Zweig,
    der Attention-Rumpf ueber die Entitaeten hat 43.584 (1,9 Prozent; d_model 48, 2 Bloecke)
    (`PREREG_entity_capacity_probe.md` par.1, gemessen am Checkpoint). Die Kapazitaetssonden zeigen, dass die Breite
    von Rumpf und Fusion genutzt wird und keine Rolle mit halber Breite auskommt (dort par.1 und par.2); wie viel der
    Rumpf GEGENUEBER dem Flach-Zweig zur Vorhersage beitraegt, hat keine Sonde gemessen. Frage eines Fachmanns:
    ist das ein Entity-Netz oder ein MLP auf flachen Merkmalen mit wenig Attention obendrauf?
  - **Bauform (Vorschlag, nicht registriert):** reine Ablation OHNE Training auf vorhandenen Checkpoints (etwa
    g2-b87s1/s2): Arm "Rumpf aus" (Rumpf-Ausgang durch seinen Mittelwert ueber den Val-Satz ersetzt) und Arm
    "Flach-Zweig aus" (ebenso), gegen das unveraenderte Netz; Brier je Runde und `policy_val_loss` auf dem
    Tessa-Val-Satz, gepaart per Datei-Bootstrap. Werkzeug-Grundlage vermutlich die Ablation aus
    `PREREG_entity_capacity_probe.md` par.2 (`entity_role_ablation_probe.json`), UNGEPRUEFT, ob sie ganze Zweige
    abschalten kann.
  - **Was daraus folgen koennte (HERLEITUNG):** traegt der Rumpf fast nichts, ist die Frage nach Tiefe oder Breite
    des Rumpfs (mehr Bloecke statt breitere Fusion) die naechste Bauform-Frage; traegt er viel, steht die Bauform.
    Keine Aussage ueber die Netzgroesse insgesamt (Nutzer-Entscheid 2026-12-09: Netzgroesse ist kein Hebel).
- **Bedingt: Brier-Minimum-Lehrer als Derivat (Nutzer 2026-12-10: *"wird vl. wieder als derivat aktiv wenn das
  mehr an trainingspartien nicht traegt. die idee dahinter gefaellt mir an sich."*).** Die Linie ist geschlossen
  (`PREREG_entity_brier_minimum_teacher.md`, t15 g2-b84 -0,10, t16 g2-b85 +0,08, je 80 Bloecke). Ausloeser fuer
  eine Wiederaufnahme: Faktor A von Plan T (Fenster 52.000 gegen 26.000) traegt den Wert nicht. Form des Derivats
  offen.
- **Bedingt: Rest-Versatz des Blattwerts (par.10, Seiten B / B').** Einpass gegen zwei Paesse ist Faktor B von
  Plan S und deckt den Hauptteil des Versatzes ab; die Stauchung (Faktor A) korrigiert nur die Steigung s_r, nicht
  den Achsenabschnitt a_r. Die Korrektur des Rests von rund -0,02 (Seite B, Spec-Feld nicht gebaut) steht in keinem
  Plan (`PREREG_entity_g3_experiment_plan.md` par.5). Ausloeser: der Achsenabschnitt mit Einpass liegt an g2-b87 nach den Fit-Partien (`PREREG_entity_g3_experiment_plan.md` par.9
  Schritt 1) in einer Runde ausserhalb seines Intervalls deutlich unter 0, und Plan S zeigt, dass Faktor B traegt.
- **KEIN Kandidat: "Epochen entkoppeln"** (Rumpf eingefroren, Wertkopf neu; Wiedervorlage aus
  `PREREG_entity_g2_dose_curve.md` par.1). Gelaufen als g2-b10 und g2-b26 (`PREREG_entity_g2_value_head_retrain.md`,
  kein Arena-Signal); verwandt sind g2-b30 (Policy und Wert aus zwei Netzen, +1,31 gegen g2-b28, z +2,25,
  `PREREG_entity_g2_actor_critic.md`) und g2-b84 / g2-b85 (Wert-Bremse ab dem Brier-Minimum). Der Hinweis des
  Koordinators vom 2026-12-10, das sei offen, war falsch (Nutzer: *"das haben wir ja als b30 gemacht bzw auch etwas
  aehnliches in b84 und b85"*).
- **Kandidat: Wertziele fuer die Kindstellungen der Wurzel (vorgemerkt 2026-12-11, Nutzer: *"mach das"* auf den
  Vorschlag des Koordinators; keine Kennung, keine Registrierung).** Die Suche bewertet an jeder Wurzel auch die
  Folgestellungen der besuchten Zuege (`root_child_q`); jede davon waere ein zusaetzliches Wertziel ohne neue Partie.
  Heute bekommt der Wertkopf ein Ziel je Stellung (Seiten-Ziel 0,3 Partie-Ende plus 0,7 Suchwert,
  `PREREG_entity_brier_minimum_teacher.md` par.1), und er lernt die Partien auswendig (`PREREG_entity_g2_lambda_sweep.md`
  par.5). Mehr und weniger korrelierte Ziele je Partie greifen genau dort an (HERLEITUNG, nicht gemessen).
  UNGEPRUEFT vor jeder Planung: ob die normalen Erzeugungs-Records `root_child_q` tragen oder nur die Lehrer-Records
  des DAgger-Pfads (Zaehlung an einer g2-Datei), ob die Kindzustaende aus dem Record rekonstruierbar sind (Zufall
  beim Ziehen der Kuppelplatten), und wie stark Kind-Ziele derselben Wurzel untereinander korrelieren (dann sind es
  weniger unabhaengige Ziele, als es scheint). Verwandt: Re-Analyse alter Stellungen mit dem neuen Netz (Wertziel aus
  einer frischen Suche ohne neue Partie), ebenfalls ungeplant.
- **TD-Bootstrap-Ast fuer den Formteil des Hauptkopfs (Nutzer 2026-12-11: *"notier den td bootstrap ast fuer g4 oder
  spaeter. vielleicht bringt uns der noch was"*).** Ziel = verbuchter Teil plus die Margin-Verteilung des Netzes oder eines
  Lehrers an einer spaeteren Stellung derselben Partie, nach dem Muster der Zielquelle `d` der Rundenbloecke (g2-b87).
  Herleitung, Belege und offene Punkte in par.15.5 Nr. 7. Kein g3-Arm; fruehestens g4.
- **Zielrauschen der Policy senken (Nutzer 2026-12-11: *"notier das dort"*).** Anlass par.13.4: zwei Suchen desselben
  Netzes mit gleichen Sims liegen 0,76 nats auseinander (n 14.407 Drafting-Stellungen), doppelte Sims bringen keine
  Information, ein spaeterer Policy-Stand nimmt nur rund 1,5 Prozentpunkte mehr der Luecke auf. Drei Hebel, alle
  HERLEITUNG, keiner gemessen; die g3-Erzeugung haengt nicht daran:
  1. Lernbaren Anteil messen: zwei Suchen derselben Stellung mitteln und den Prior gegen den Mittelwert stellen
     (ersetzt die ungepruefte Halbierungsannahme aus par.13.4).
  2. Ziele entrauschen: mehrere Suchen je Stellung mitteln (Re-Analyse, ggf. nur Runden 2-4, wo der Boden am hoechsten
     ist), oder das Suchziel weicher machen (Temperatur), damit ein einzelner Seed es weniger kippt.
  3. Verlust nach Zielsicherheit gewichten: Stellungen, an denen zwei Suchen sich widersprechen, zaehlen weniger.
  **FUER g4 GESCHLOSSEN 2026-12-20 (Nutzer):** Hebel 1 gemessen (Rauschen rund 18 Prozent der Luecke, HERLEITUNG aus
  9,0 Prozent bei zwei Suchen), Hebel 3 in der gebauten Form gestrichen, Hebel 2 nicht gebaut. Fundstelle
  `PREREG_entity_g4_experiment_plan.md` par.7 Nr. 7 und 8.
- **Bedingt: kuerzerer Generationstakt (Nutzer 2026-12-11: *"den takt koennen wir verringern wenn mal das netz
  stabil ist in der schleife"*).** Kleinere Generationen, oefter ein neuer Erzeuger, statt 52.000 Partien je
  Generation (Erzeugung rund 85 Stunden Maschinenzeit, par.13.4). Ausloeser: das Netz ist in der Schleife stabil;
  woran "stabil" gemessen wird, ist noch nicht festgelegt.

## par.15 Ast: parametrischer Hauptkopf, Lehrerstufe bedingt, Bloecke der Zielquelle `d` (registriert 2026-12-11, VOR Bau und Lauf)

Nutzer 2026-12-11: *"wir trainieren ein netz mit einem parametrischen value head bis zum brier minimum mit
zwischenstufen bei den epochen -> A. dann trainieren wir B mit A als lehrer für den value head tiefer hinunter für
die policy. anschließend kommen die parametrischen rundenköpfe auf B drauf und wir bekommen netz C. als sanity
check machen wir noch die stauchung."*; korrigiert: *"mein fehler. c sollte eigentlich vierte Zielquelle d sein"*;
zu den Seeds: *"zwei seeds, bei bedarf dann ein dritter"*; dann *"ja, registriere den ast in der g3 prereg. arena
gegner müssen wir erst sehen, weil sonst vergleichst unterschiedliche generationen miteinander"*.

Nichts gebaut, nichts gelaufen. Der Ast liegt AUSSERHALB von Plan T und Plan S (par.12): Plan T ist mit 8 Zellen
zu je 2 Seeds belegt.

### par.15.1 Frage und was schon gemessen ist

- **Frage:** haelt ein parametrischer Wert-Hauptkopf am GEMEINSAMEN Netz seinen Stand, waehrend die Policy bis zu
  ihrem Minimum weiterlernt, und traegt ein solcher Rumpf mit Bloecken der Zielquelle `d` im Spiel?
- **Gemessen, Lehrerstufe mit freiem Kopf:** g2-b81 bis g2-b85 haben denselben Aufbau ohne die parametrische
  Kopfform. Arenen gegen g2-b28, je 80 Bloecke ueber 2 Seeds, Einheit Punkte Margin je Partie: t15 -0,10 (z -0,16),
  t16 +0,08 (z 0,10); Linie geschlossen (`PREREG_entity_brier_minimum_teacher.md` par.11). Offline lag mu 0,0 in
  beiden Seeds ab der ersten Epoche ueber der Schranke (ebd. par.10). Die Lehrerstufe allein ist damit ohne Gewinn
  und ohne Kosten gemessen.
- **Gemessen, parametrischer Hauptkopf:** nur an den Tuermen auf der Grundform 128 kalt. Offline g2-b51a Epoche 3
  zeilengewichteter Brier R3 bis R5 0,1647 / 0,1645 gegen den Bezug g2-b38 0,1666 / 0,1665, das gemeinsame Netz
  g2-b25 Epoche 2 liegt bei 0,1608 / 0,1618 (Tessa-Val-Satz, n = 178.308 Zeilen, Seed 1 / 2;
  `PREREG_entity_shared_base_towers.md` par.10, "STAND g2-b52"). Arena: g2-b55 (parametrischer Kopf UND
  parametrische Bloecke) -3,31 gegen g2-b28 (z -4,71, 80 Bloecke), +3,64 ueber dem Bezug g2-b54 (z +3,6,
  ungepaart; ebd. "ERGEBNIS g2-b55", "FUER g3 VORGEMERKT"). Kopf und Bloecke sind dort nicht getrennt. NICHT
  gelesen: ob g2-b51a ueber die Epochen weniger verfaellt als der freie Kopf.
- **Gemessen, Bloecke:** Zielquelle `d` (g2-b87) traegt gegen g2-b28 mit +1,62 (z 3,34, 120 Bloecke ueber 3 Seeds;
  Seeds +0,13 / +2,55 / +2,17; `PREREG_entity_round_result_heads.md` par.12). Parametrische Bloecke am gemeinsamen
  Netz tragen nicht (g2-b75 -1,05, z -1,79; g2-b76 -1,13, z -2,11; ebd. par.10) und sind NICHT Teil dieses Asts.
- **Hypothese (HERLEITUNG des Koordinators, nicht gemessen):** der Verfall des Werts ist Auswendiglernen auf
  Partie-Ebene (`PREREG_entity_g3_experiment_plan.md` par.3, Faktor E, Anlass); ein Kopf mit zwei oder drei Ausgaengen kann die Form einer Partie
  schlechter auswendig lernen als einer mit 111 Bereichen.
- **Begrenzung (HERLEITUNG aus `PREREG_entity_g3_experiment_plan.md` par.2):** der Hauptkopf spielt nur Runde 5; in R1 bis R4 lesen die Bloecke. Der
  Ast wirkt im Spiel ueber Runde 5, den Rumpf (Policy) und den Hauptkopf als Lehrer der R4-Bloecke.
- **Verhaeltnis zu `PREREG_entity_g3_experiment_plan.md` par.2 und par.14:** der Satz in `PREREG_entity_g3_experiment_plan.md` par.2, am gemeinsamen Netz gebe es keinen ungemessenen
  Trainingshebel fuer Rumpf und Kopfform mehr, gilt fuer die parametrische Form des HAUPTKOPFS nicht (dort nie
  gebaut). Die in par.14 vorgemerkte Wiederaufnahme des Brier-Minimum-Lehrers "als Derivat" ist Stufe 2 dieses
  Asts; ihr Ausloeser dort (Faktor A traegt den Wert nicht) wird hier durch die Regel in par.15.3 ersetzt.

### par.15.2 Stufen und Kennungen (je 2 Seeds)

| Kennung | Stufe | Was |
| --- | --- | --- |
| g3-b09 | 1 | gemeinsames Netz mit parametrischem Wert-Hauptkopf, Rezept sonst wie der Bezug (par.15.5), volle Epochenzahl des Bezugs, Zwischenstaende je Viertel-Epoche (`--epoch-snapshots 0.25,0.5,0.75`) und alle Epochenstaende |
| g3-b10 | 2, BEDINGT | vom Brier-besten Stand von g3-b09 weiter bis zur vollen Epochenzahl im selben Lernraten-Plan (`--lr-schedule-start-epoch`), Policy normal, Wert-Hauptkopf gegen diesen Stand als Lehrer (`--margin-form-teacher`, `--margin-form-teacher-scope full`) |
| g3-b11 | 3 | Bloecke der Zielquelle `d` in der Bauform von g2-b87 (zwei Stufen, mu 0,0; `PREREG_entity_round_result_heads.md` par.11) auf dem nach par.15.3 gewaehlten Stand |

- **Seeds:** 2 je Kennung; ein dritter nur bei Bedarf und dann VOR seinem Lauf eigens registriert (Praezedenz
  g2-b87, `PREREG_entity_round_result_heads.md` par.12).
- **Kennungen:** g3-b09 bis g3-b11 am 2026-12-11 gegriffen (`git grep` ueber `evaluations/`, `docs/`, `tools/`,
  `models/`, `.claude/`, `train.py`, dazu die drei ungetrackten Dateien des Arbeitsbaums), ohne Treffer. Ein
  Arena-Tag wird erst mit dem Gegner vergeben.

### par.15.3 Regel fuer Stufe 2 (Vorschlag des Koordinators, vor dem Lauf; Widerspruch des Nutzers moeglich)

Je Seed aus g3-b09: K = Stand mit dem kleinsten zeilengewichteten Wert-Brier R3 bis R5, P = Epoche mit der
kleinsten `policy_val_loss`. Gepaart wird der Brier je Zustand von Stand P gegen Stand K, KI 95 Prozent aus 1.000
Datei-Ziehungen (Verfahren wie `PREREG_entity_brier_minimum_teacher.md` par.7).

- **Kein Verfall nachgewiesen** (Intervall enthaelt 0, in beiden Seeds): Stufe 2 entfaellt, g3-b10 wird nicht
  trainiert, g3-b11 sitzt auf Stand P von g3-b09.
- **Verfall** (Intervall ohne 0 zulasten von P, in beiden Seeds): g3-b10 laeuft ab K; g3-b11 sitzt auf der Epoche
  von g3-b10 mit der kleinsten `policy_val_loss`, OHNE Brier-Schranke (Nutzer 2026-12-09: *"offline ist es nichts
  wert. insbesondere wenn die policy steigt"*, `PREREG_entity_brier_minimum_teacher.md` par.10).
- **Seeds uneinig:** Nutzer-Entscheid.

Die Regel waehlt nur den WEG; sie ist kein Tor vor der Arena. Mitgelesen ohne Verdikt: Luecke Val minus Train des
Wert-Briers je Epoche und die Epoche des Brier-Minimums, gegen den Bezug mit freiem Kopf. Der Val-Satz ist der
des Bezugs (par.15.5).

### par.15.4 Entscheidungsmetrik und Stauchung

- **Metrik:** gepaarte Arena in der Bauform der Tags t9 ff. (200 Paare je Seed, @400, Blockgroesse 5, nativ;
  Kandidat Seite B, Margin B minus A), gepoolt 80 Bloecke ueber beide Seeds, GEWINN bei z >= 2, VERLUST bei
  z <= -2, sonst kein Unterschied nachgewiesen. Dazu die sechs Standard-Kennzahlen und die Lesung je Runde.
- **Arena-Gegner: OFFEN (Nutzer 2026-12-11).** g2-b87 scheidet als Gegner aus, sobald der Ast auf dem g3-Fenster
  trainiert: der Vergleich mischte dann zwei Generationen. Der Gegner wird festgelegt, wenn der g3-Bezug feststeht
  (gleiches Fenster, freier Hauptkopf, Bloecke der Zielquelle `d`), VOR der ersten Arena dieses Asts.
- **Groessenordnung (gelesen, nicht fuer diesen Ast gemessen):** spaete Policy auf fruehem Wert aus ZWEI Netzen,
  g2-b30 gegen g2-b28, +1,31 (z 2,25; `PREREG_entity_g3_experiment_plan.md` par.2). Bei einem SE von 0,58 bis 0,77 je 80 Bloecke (t12, t15, t16)
  laege ein Effekt dieser Groesse nahe an der Schwelle; das ist der Fall fuer den dritten Seed.
- **Stauchung:** der Kandidat bekommt seinen eigenen Fit (Verfahren par.9, Fit-Basis `PREREG_entity_g3_experiment_plan.md` par.8); in der Arena
  spielen BEIDE Seiten in derselben Stauchungs-Einstellung, jede mit ihren eigenen Faktoren. Eine Arena
  gestaucht gegen roh misst die Stauchung, nicht den Ast.

### par.15.5 Vor dem Bau festzulegen (OFFEN)

**ENTSCHIEDEN 2026-12-13 (Nutzer auf die sechs Vorschlaege des Koordinators: *"ja, alle sechs so uebernehmen"*).**
Die Nummern 1 bis 6 unten bleiben als Fragestellung stehen; gueltig ist diese Liste:

1. **Gegner und Bezug: g3-b01sN, Seed gegen Seed** (wie Fahrplan E7, `PREREG_entity_g3_experiment_plan.md`
   par.10.7). Damit fest: Fenster 26.000, Rezeptklasse b01, 4 Epochen, g3-Val-Satz, Bloecke der Zielquelle `d`.
   Beide Arena-Seiten in derselben Stauchungs-Einstellung (par.15.4).
2. **Kopfform `logistic`** (einzige gemessene Form: g2-b51a; der `logistic2`-Lauf g2-b51b brach ab und wurde nie
   ausgewertet, `archive/history.md`, Abschnitt "Ungeprueft / liegen geblieben"). **Neu zu bauen** am GEMEINSAMEN
   Netz: Rumpf warm ab g2-b87sN wie g3-b01, nur der Hauptkopf startet kalt. Heute gibt es den Kopf nur an den
   Tuermen und nur kalt (`train.py:667-673`); der Tuerme-Warmstart im Zweig `parked/param-head-warmstart`
   (`d4658091`, ungeprueft, nicht in `main`) ist nur Vorlage.
3. **Export und native Inferenz: keine Engine-Aenderung erwartet** (`engine/src/entity_infer.rs:88-91` erkennt den
   parametrischen Hauptausgang ueber `value_head.2` bzw. die Metadaten `mosaic.value_head_param`; am gemeinsamen
   Netz UNGEPRUEFT). Pruefung ueber die Paritaets-Fixture wie je Plan-T-Zelle; rot -> Fix in den einen Wheel-Bau.
4. **Lehrer der `d`-Bloecke: wie Plan T**, eigene A1-Bloecke auf dem eigenen Rumpf, dann Stufe 1 und Stufe 2
   (`tools/chains/entity_g3_plan_t.ps1:9-11`). Der Ast unterscheidet sich vom Bezug damit nur im Hauptkopf.
5. **mu der Lehrerstufe g3-b10: ein Arm, mu 0,0.** In g2 waren beide Arme gegen g2-b28 null (t15 mu 0,0 -0,10,
   z -0,16; t16 mu 0,5 +0,08, z 0,10; `PREREG_entity_brier_minimum_teacher.md` par.11). Wahl von 0,0 ist
   HERLEITUNG (voller Lehrer = Zweck der Stufe).
6. **Regel par.15.3 bestaetigt**, praezisiert: "volle Epochenzahl des Bezugs" = 4 Epochen (E1), Zwischenstaende je
   Viertel-Epoche; g3-b10 startet am Brier-besten Stand K, nicht am Endstand. Falls K mitten in einer Epoche liegt,
   muss `--lr-schedule-start-epoch` den Bruchteil tragen. GEBAUT 2026-12-13 (Commit `b75a10f7`): Rest-Epoche mit der
   Lernrate der laufenden Plan-Epoche, danach ganze Epochen; Lernrate je Schritt gleich dem durchgehenden Lauf
   (`tools/tests/test_lr_start_fraction.py`). Mit Bruchteil sind `--epoch-snapshots` gesperrt.
   Bau des Kopfs: Commit `38e2a037`; Smoke mit A1, Stufe 1/2, Export und nativer Paritaet gruen.

Maschine: beide Seeds auf der zweiten Maschine (E8). Kosten (HERLEITUNG aus g3-b03 drueben, Kette 3.258 / 3.021 s je
Seed): g3-b09 plus g3-b11 rund 2 Stunden fuer beide Seeds, ohne Stufe 2.

1. **Arena-Gegner und Bezug** (par.15.4), damit auch Fenster, Rezept, Epochenzahl und Val-Satz von g3-b09.
2. **Bau des parametrischen Hauptkopfs am gemeinsamen Netz.** Vorhanden ist nur der Tuerme-Schalter
   `--towers-value-head-param` (`logistic` / `logistic2`), nur mit kaltem Start (`train.py:668`, `:5312-5314`).
   Offen: welche der zwei Formen; wie der Kopf auf einem warm gestarteten Rumpf beginnt (der Warmstart-Bau fuer
   den parametrischen Wertkopf vom 2026-12-07 ist in STATUS als "IM BAU" vermerkt, sein Stand ist hier NICHT
   nachgelesen).
3. **Export und native Inferenz** des parametrischen Hauptkopfs am gemeinsamen Netz: UNGEPRUEFT. An den Tuermen
   wird die Kopfform nativ erkannt (`PREREG_entity_shared_base_towers.md` par.10, "ERGEBNIS g2-b55"); nach einem
   Engine-Bau Anker-Invarianz (`/mosaic-anchor-invariance`).
4. **Lehrer der `d`-Bloecke.** Bei g2-b87 ist es g2-b28sN mit seinen Bloecken, fuer R4 der Hauptkopf in R5
   (`PREREG_entity_round_result_heads.md` par.11, Stufe 2). Der Rumpf dieses Asts hat keine Bloecke: entweder
   bekommt er vorher eigene A1-Bloecke (eine Stufe und eine Kennung mehr), oder der Lehrer ist der Bezug auf
   fremdem Rumpf.
5. **mu der Lehrerstufe** (g2: 0,0 und 0,5 als zwei Arme; hier ein Wert oder beide).
6. **Regel par.15.3** bestaetigen oder ersetzen.
7. **VORGEMERKT 2026-12-11 (Nutzer: *"ja vormerken"*; spaeter am selben Tag als Ast fuer g4 oder spaeter in par.14
   eingeordnet, kein g3-Arm), Variante der Zielquelle: TD-Bootstrap fuer den
   Formteil des Hauptkopfs.** Heute lernt der Hauptkopf die Form der Margin-Verteilung nur vom echten Partie-Ende;
   nur der Seiten-Term mischt den Suchwert der Wurzel (0,3 Ausgang plus 0,7 Suchwert, `train.py:2826-2836`). Das
   TD-Feld `bootstrap_value` (WDL-Zeit, Horizont 2, `TD_LAMBDA` 0,5, `engine/py/corpus_dataset.py:1900-1910`)
   erreicht den Margin-Kopf nicht; eine Messung "Margin-Kopf mit gegen ohne Bootstrap" ist in
   `PREREG_entity_value_target.md` nicht gefunden (leere Suche, kein Abwesenheitsbeleg). Variante: Ziel = verbuchter
   Teil plus die Verteilung des Netzes (oder eines Lehrers) an einer spaeteren Stellung derselben Partie, wie
   Zielquelle `d` der Rundenbloecke (g2-b87, eine Runde Horizont, gepoolt +1,62 gegen g2-b28,
   `PREREG_entity_round_result_heads.md` par.11 / par.12). Erwartung (HERLEITUNG): weniger Rauschen aus dem
   Partie-Ende, dafuer Verzerrung durch Netzfehler (Praezedenz: Horizont 3 schlechter als 2,
   `PREREG_bootstrap_horizon.md` par.9f). Offen: Horizont, Lehrer, ob als Arm neben g3-b09 oder als dessen Ziel.

### par.15.6 ERGEBNIS Stufe-2-Regel an g3-b09 (2026-12-14): VERFALL in beiden Seeds, g3-b10 laeuft ab K

Regel par.15.3, ausgewertet mit `tools/checkpoint_val_eval.py` (Datei-Bootstrap 1.000 Ziehungen, Seed 20261004, Block =
Datei) plus Auswertung R3-R5 je Stand (`tools/probes/g3_b09_stage2_rule.py`); Artefakt
`evaluations/artifacts/g3_b09_stage2_rule.json`. Val-Satz `data/window_entity_g3_val.txt` (100 Dateien, = Bezug g3-b01,
par.15.5 Nr. 1). Grundmenge: Zeilen R3-R5 mit `wdl_outcome` >= 0 und `value_weights` > 0, n = 119.583 (gleich fuer alle
16 Staende); Einheit Brier je Zustand, P(Sieg) gegen reinen Ausgang. Selbstpruefung: Brier und `policy_val_loss` gleich
`epoch_history` auf 1e-8 (geprueft am Artefakt). Laufzeit GEBREMST (Plan-T-Arena daneben).

| Seed | K (kleinster Brier R3-R5, 16 Staende) | Brier K | P (kleinste `policy_val_loss`) | Brier P | P minus K | KI 95 % |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | e2p50 | 0,14843 | ep4 (1,23906) | 0,15089 | +0,00246 | [+0,00054; +0,00443] |
| 2 | ep1 | 0,14876 | ep4 (1,24334) | 0,15183 | +0,00307 | [+0,00087; +0,00529] |

**Verdikt nach par.15.3: Verfall in beiden Seeds.** g3-b10 laeuft ab K (s1 ab e2p50, mitten in Epoche 2; s2 ab ep1);
g3-b11 sitzt auf der Epoche von g3-b10 mit der kleinsten `policy_val_loss`, ohne Brier-Schranke. Lauf nur auf Wort des
Nutzers.

Mitgelesen ohne Verdikt (Brier alle Runden, Val n 193.396, Train n 190.042 aus 100 festen Trainingsdateien,
`evaluations/artifacts/g3_b09_train_files_100.txt`): Luecke Val minus Train waechst monoton, bei g3-b09 in allen acht
Zellen kleiner als beim Bezug g3-b01 (Epoche 4: 0,0175 gegen 0,0205 / 0,0213). Epoche des Brier-Minimums (alle Runden)
Epoche 1 in allen vier Laeufen. Grenzen: das KI gilt fuer P gegen K, nicht fuer die Auswahl von K (Abstand zum
Zweitbesten s1 0,00023, s2 0,00002); die Selbstpruefung des Werkzeugs meldet FAIL nur fuer `value_val_loss` (Verlust des
parametrischen Kopfs, 0,169 gegen 4,151 im Manifest), Ursache nicht untersucht, fuer die Regel ohne Belang. Vor dem Start
von g3-b10 s1 zu pruefen: Start mitten in Epoche 2 ueber `--lr-schedule-start-epoch 1.5` (Bruchteil, Commit `b75a10f7`).

### par.15.7 Stand g3-b10 / g3-b11 (2026-12-14): gebaut, Arena offen

- **g3-b10** (Lehrerstufe mu 0,0 ab K, 3 Epochen): Wahl nach par.15.3 = kleinste `policy_val_loss`, in beiden Seeds
  Epoche 3 (s1 1,2529 / 1,2449 / 1,2403; s2 1,2518 / 1,2463 / 1,2360; Einheit Val-Verlust je Zustand, g3-Val-Satz).
  Brier blieb flach (0,180-0,181). Wanduhr 5.052 s beide Seeds, GEBREMST (Plan-T-Arena daneben).
- **g3-b11** (Bloecke `d`, zwei Stufen, mu 0,0, auf g3-b10 ep3): fertig 2026-12-14 11:07, Wanduhr 5.700 s beide
  Seeds, GEBREMST. Native Paritaet bestanden in beiden Seeds (`entity_native_margin_parity_g3-b11s{1,2}.json`,
  Toleranz 0,001). Specs `models/g3-b11sN.spec.json` gleich `models/g3-b01s1.spec.json` (diff leer), ohne
  `leaf_value_round_scale`.
- **Arena gegen g3-b01sN (par.15.4) VORBEREITET.** Nutzer 2026-12-14: *"zwei paesse, beide roh, arena vorbereiten. die
  stauchung bringt hier nicht mehr viel"*. Kette `tools/chains/entity_g3_b11_arena.ps1 -Seed N` (Seite A g3-b01sN,
  Seite B g3-b11sN, `single_pass_other_val` 0 auf beiden Seiten, keine `leaf_value_round_scale`), Aufbau wie die
  Plan-T-Arenen (200 Paare fest @400, c_puct 1,5, Block 5, nativ, sequential, sechs Kennzahlen). Tags / Arena-Seeds:
  t58 / 20261391 (Seed 1), t59 / 20261392 (Seed 2), vorher gegreppt. Probelauf (`-DryRun`) beider Seeds sauber; Spec-
  Kopien beider Seiten gleich und gleich der Plan-T-Kopie von g3-b01s1. Lesung: gepoolt 80 Bloecke, Schwelle |z| >= 2.
  Start nur auf Wort des Nutzers, nach der Plan-T-Kette (CPU exklusiv fuer Arenen; Kette prueft das).

### par.15.8 ERGEBNIS Arena g3-b11 gegen g3-b01 (2026-12-14): GEWINN +2,14 (z 3,0)

Kette `tools/chains/entity_g3_b11_arena.ps1` (par.15.7), zwei Paesse, beide roh, exklusiv auf der CPU (GPU frei).
Grundmenge je Seed 200 Paare fester Laenge @400, Bloecke zu 5; Einheit Punkte je Partie, B (g3-b11) minus A (g3-b01).
Vom Koordinator aus `per_pair_scores` nachgerechnet. Wanduhr t58 3.127 s, t59 3.482 s.

| Seed | Tag | Margin | SE | z | Punkte A / B | Siege B |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | t58 | +2,17 | 0,92 | 2,37 | 61,1 / 63,3 | 214 / 400 |
| 2 | t59 | +2,10 | 1,10 | 1,92 | 60,5 / 62,6 | 210 / 400 |
| gepoolt | | **+2,14** | 0,71 | **3,01** | | 80 Bloecke |

**Verdikt nach par.15.4: GEWINN** (z >= 2). Der Ast (parametrischer Hauptkopf, Lehrerstufe ab K, Bloecke `d`) schlaegt
den Bezug in beiden Seeds gleichgerichtet. Seed-Streuung mit zwei Seeds nicht schaetzbar (gleiche Grenze wie Plan T).

Kennzahlen (B minus A, s1 / s2): eigene Punkte +2,17 / +2,10; volle Spalten +0,08 / -0,04; Spalten >= 4 +0,03 / +0,09;
volle Zeilen -0,03 / -0,03, Zeilenfuellung +0,18 / +0,29; Strafleiste +0,02 / -0,15 Steine; Plattenpunkte +0,80 / +0,68,
Platzierung (Tiling) +0,83 / +1,75. Netto je Runde: Gewinn in R2-R4 (s1 R3 +0,65, R4 +0,77; s2 R2 +1,10, R3 +0,61),
Verlust in R5 (-0,71 / -0,55, je |z| < 1,5). Lesung: der Vorsprung kommt aus dem Mittelspiel und dem Tiling, nicht
aus Spalten oder Strafleiste; R5 kippt leicht zurueck (beschreibend, kein Verdikt).

Offen: was der Gewinn fuer g4 bedeutet (Kopf als Standard? Kombination mit Fenster 52k aus Plan T, das hier nicht
mitlief: g3-b11 sitzt auf dem 26k-Bezug). Nutzer-Entscheid.

### par.15.9 Folge fuer g4 (2026-12-15)

Die Folge der Arena g3-b11 gegen g3-b01 fuer g4 hat der Nutzer am 2026-12-15 entschieden: der Kopf-Ast wird auf dem
g4-Paket (52.000, Chip-Gedaechtnis) wiederholt und gegen dasselbe Paket ohne Kopf-Ast gemessen
(`PREREG_entity_g4_experiment_plan.md` par.9a). Ergebnis dort par.9a-2 (Regel par.15.3: kein Verfall, Stufe 2 entfaellt)
und par.9a-3 (g3-b18 gegen g3-b06 +1,40 je Partie, z 2,27): der Kopf-Ast kommt in g4.


**Nachtrag 2026-12-18:** Promotion g3-b18s2 vollzogen (`PREREG_entity_g4_experiment_plan.md` par.11c); der OFFEN-Punkt
dieser Datei ist damit erledigt.

## par.16 Verdikt und Abschluss (2026-12-20, Generationswechsel g3 -> g4)

**ENTSCHIEDEN** (Nutzer 2026-12-20: *"Ja, beide schließen"*). g3 ist aus dem Fenster par.13 trainiert (Erzeuger
g2-b87s1 und s2, 52.000 voll gesuchte Partien), der Ast par.15 ist ausgewertet (par.15.8, Folge fuer g4 par.15.9),
und g3-b18s2 ist Champion (`PREREG_entity_g4_experiment_plan.md` par.11c). Die Vormerkungen fuer g4 (par.14) sind im
g4-Plan aufgenommen (dort Tabellen par.2 und par.3 mit Verweis hierher; Attention-Rumpf dort als Ablation gelaufen,
Rumpftiefe T6); par.14 bleibt als Quelle der Vormerkungen lesbar. Die Abschnittsueberschrift "par.15.5 Vor dem Bau
festzulegen (OFFEN)" ist historisch, der Abschnitt ist seit 2026-12-13 entschieden. Rohdateien des g3-Fensters ausser
dem g4-Altbestand und dem g3-Val-Satz sind lokal geloescht und liegen im restic-Snapshot `02bffcc0`
(`archive/history.md`, Kapitel "Generationswechsel g3 -> g4").
