<!-- STATUS: ENTSCHIEDEN | Frage: Gibt dem Champion-Netz (g3-b18s2, Flach-Breite 920) die Sicht auf die offene erste Stufe an den Zwischenknoten und auf die gezogenen Platten nach dem Aufhoeren eine messbare Staerke? | Beleg: Blindheit an Rotation und Rueckgabe GEMESSEN (par.6a: Prior bitgleich, 488/488, 215/215, 264/264 Paare); nach dem Aufhoeren nicht blind, aber nur ueber die Stapel-Maske (par.7c: Suchwahl wechselt in 31,8 % von 978 Paaren, Seed-Rauschen 4,5 %). Block `pending_stage` ist fester Eingang aller g4-Netze (Korrektheits-Entscheid, par.7a), Breite loeserfrei 1127 (par.7d); g4-b01 ist damit trainiert (par.11). Staerke des Blocks fuer sich BEWUSST ungemessen. -->
<!-- OFFEN: keine -->
# PREREG: Sichtluecken des Entity-Eingangs gegen den Spieler am Tisch (`entity_input_sight_gaps`)

## par.1 Auftrag

Nutzer 2026-12-20: Review, ob Mensch (Server-Spiel) und Netz dieselbe Sicht haben, mit dem Handbuch
(`docs/engine_manual.md`) als Massstab; danach: *"mach eine prereg fuer die befunde aus punkt 1"*, gemeint ist die
Richtung "das Netz hat weniger, als es rechtmaessig haben duerfte". Nutzer zur Gegenrichtung: ein Rechner merkt sich
alles und darf alles verwenden; Posten, die nur die GUI nicht zeigt, sind kein Befund.

## par.2 Befunde (Review 2026-12-20, drei Lese-Agenten, tragende Stellen vom Koordinator nachgeprueft)

Referenz: das Champion-Netz `g3-b18s2_leafeu` liest 2 Tensoren: Planes 79 x 36 und Flach 920 (888 Basis, 30
Chip-Gedaechtnis, 2 offene Rundenabrechnung; `models/alphazero_g3-b18s2_leafeu.onnx.ref.txt`, `config.py:60-94`).
Nicht im Eingang: E4 (`supply_demand`), `pending_stage`, `chip_stage`, Reihen-Info, Tuerme. Ein g3-b18-Trainings-
Manifest fehlt im Baum; die Breite stuetzt sich auf das ONNX und das Schwester-Manifest g3-b16s2 (ungeprueft, ob b18
dieselbe Umgebung trug).

| Nr. | Luecke | Beleg | Regelstelle |
| --- | --- | --- | --- |
| N.1 | `pending_dome_choice`, `pending_moon_order`, `pending_return_order` sind kein Eingabeblock: an Rotation, Rueckgabe-Kopf, Mondreihenfolge und Wahl nach dem Aufhoeren fehlt die schwebende erste Stufe; bei der Mondreihenfolge liegen die Reststeine "in der Hand" (`moves.rs:117-148`), das Netz sieht eine Fabrik mit verschwundenen Steinen | 0 Treffer in `features.rs` (grep, Koordinator); `pending_stage.rs:5-17`; `docs/architecture_reference.md` "Offene Sichtluecke" (F3) | der Spieler kennt seine eigene Wahl |
| N.2 | Vorderseiten der eigenen gezogenen Platten nach dem Aufhoeren: der 920er Eingang traegt nur Typzaehler (gezogen, davon Wild, davon Spezial, `features.rs` ab :529) und indirekt die Maske; die Wahlaktionen laufen ueber `pending_index` | Agent-Befund, Zaehler gelesen; Block-Inhalt ab Index 516 in `pending_stage.rs` | `engine_manual.md:96-100` |
| N.3 | `tiled_max_row` unter Formel 1 (Champion hat kein `feature_formula`-Metadatum): ausserhalb des Tilings steht der Wert der Vorrunde statt -1 | `features.rs:475-477, 562-564` (Agent) | `engine_manual.md:142-145` |
| P.13 | Blockstruktur des Stapels: Tiefe nur des ersten eigenen Blocks, keine Blockliste fester Laenge, Verschachtelung eigen/fremd fehlt | Agent, `features.rs` Abschnitt 15/16/18 | Gedaechtnis des Ruecklegers |

Nicht aufgenommen: P.4 (Log, Nutzer-Entscheid 2026-09-05), Rechenvorspruenge (Solver, `col_f_max`, Chip-Gedaechtnis,
Beutel/Turm je Farbe: Nutzer 2026-12-20, ein Rechner darf alles verwenden). Der Turm liegt laut Nutzerregel nicht offen,
ist aber mitzaehlbar; das Netz bekommt ihn exakt (`PREREG_stack_top_feature.md:405-410`).

Gegenrichtung (Mensch sieht mehr als am Tisch): im Server behoben, siehe par.8.

## par.3 Was es schon gibt

(Stand VOR dem Umbau par.7c: dieser Abschnitt beschreibt den 902er-Block, wie er aus der PPO-Linie vorlag.)

Der Block `pending_stage` (Flach 902 Werte, `pending_stage.rs`) macht die erste Stufe sichtbar: Flags fuer die fuenf
Stufen, gewaehlte Platte mit Farbmuster, Rueckgabe-Kopf, Stapelwahl nach dem Aufhoeren, bekannte gezogene Platten
(Indizes 516-879), Chip-Einzelwahl (880-901). Er haengt an, wenn das MODELL die Breite verlangt: Basis + Block = 1790,
mit Chip-Gedaechtnis und Rundenabrechnung 1822 (Breiten 920/968/1822/1870, `chip_memory.rs:62`, vom Koordinator gelesen). Records tragen `pending_stage` laut
`PREREG_entity_search_generations.md` par.10.23 seit der g2-Erzeugung (fuer die g3-Korpora ungeprueft). Die Verdeckung
vor dem Aufhoeren (K2/K3) gilt unveraendert; der Block liest nur bekannte Platten (`known_drawn_mask`).

Vormessung: der Netz-Prior der Rotation war bei suchfreier Linie ueber alle ersten Stufen BITGLEICH
(`evaluations/artifacts/hidden_stage_probe_20261123.json`, `pending_stage.rs:12-17`). Das sagt, dass der Prior die
Stufe nicht kennt; es sagt nichts ueber den Wert dieser Kenntnis unter Suche.

## par.4 Arme

- **A1 (Hauptarm):** Eingang um `pending_stage` erweitern (Flach 1822). Deckt N.1 und N.2 ab.
- **A2 (zurueckgestellt):** Blockliste fester Laenge (P.13), additiv, eigene Breite. War an "A1 traegt" gebunden; da A1 ohne Kontrast kommt (par.7a), gibt es dieses Signal nicht. Nicht bauen ohne neuen Entscheid.
- **A3 (Design-Kodierung): GESTRICHEN (Nutzer 2026-12-20, nach dem Nachlesen; vorher am selben Tag "kommt mit g4").**
  Abschnitt 18 kodiert die vier geordneten eigenen Designs als `tile_id / 17`; Design 0 und "Position fehlt" sind
  beide 0,0, was der Nachbar-Abschnitt 15 aufloest (Typwert 0 genau dann, wenn die Position fehlt,
  `features.rs` `ORDERED_DESIGN_NORM`). Das ist Kodierungsguete, keine Sichtluecke. Grund der Streichung
  (`PREREG_dome_return_order.md`, 2D-Linie v28 bis v30, fuer die Entity-Linie ungemessen): die Werte kamen "ohne
  Erwartung eines Arena-Effekts" (par.12.5 dort); das A/B zur Rueckgabe-Reihenfolge ergab 74:76 in beiden Seeds,
  p = 1,0 (par.9 dort); Obergrenze der ganzen Entscheidung rund 0,005 Siegwahrscheinlichkeit je Partie (0,26
  Abweichungen je Partie mal Median-Spannweite 0,0188, par.12.5 dort, Herleitung). Eine kategoriale Form kostete 76
  bis 116 Eingangswerte. Die alte Form bleibt. Nicht gefunden (gesucht in `PREREG_dome_return_order.md` und
  `PREREG_v30_window.md`): ein Beleg, dass die vier Werte je genutzt werden; belegt sind nur Spaltennormen ungleich 0.
- **N.3 ist kein Arm:** g4 laeuft mit Formel 2 (`PREREG_entity_g4_experiment_plan.md` Nr. 10, Nutzer 2026-12-20), die
  die Rauschspur ausserhalb des Tilings beseitigt (`features.rs:562-564`). Zu pruefen im g4-Manifest: Metadatum
  `feature_formula` 2 gesetzt.

## par.5 Hypothesen (Herleitung, NICHT gemessen)

H1: an den Zwischenknoten (Spec `node_kind_net_sims`: `rotation` 64, `moon_order` 96, `stack_sub` 200,
`models/g3-b18s2.spec.json:23-29`) liefert die Suche aus dem Netz einen Prior, der von der gewaehlten ersten Stufe
unabhaengig ist; die Suche gleicht das mit Simulationen aus, A1 spart diese oder macht sie genauer. H2: der Nutzen ist
klein, weil die Zwischenknoten wenige Entscheidungen je Partie stellen. Beides ist offen; die Sonde (par.6) entscheidet,
ob sich ein Training ueberhaupt lohnt.

## par.6 Sonde vor dem Training (kein Training, nur Lesen und Rechnen)

1. Anteil der Zwischenknoten an den Entscheidungen: n, Grundmenge und Einheit werden im Ergebnis genannt (Vorschlag:
   Records eines g3-Self-Play-Fensters, Einheit Entscheid je Knotenart; Gegenprobe gegen den Verbraucher: der Knopf
   `node_kind_net_sims` zaehlt Knoten, nicht Records).
2. Erweiterung von `tools/probes/hidden_stage_probe.py` auf `moon_order`, Rueckgabe-Kopf und Stapelwahl nach dem
   Aufhoeren: ist der Prior bitgleich ueber verschiedene erste Stufen, und wie weit weicht ein Lehrer (mehr Sims) davon
   ab? Ausgabe als Abweichung in nats je Knotenart.
3. Rueckfrage gegen die Regel "Infrastruktur bewerten" (`CLAUDE.md` Teil 4): Nutznießer ist der Arm A1; ohne gemessene
   Abweichung in 2. wird A1 nicht gebaut.

### par.6a ERGEBNIS der Sonde (2026-12-20)

Sonde `tools/probes/intermediate_node_sight_probe.py` (von einem Agenten gebaut, Methode der Tessa-Sonde vom
2026-11-23 aus git `44a2ac7d`), Artefakt `evaluations/artifacts/intermediate_node_sight_probe_20261220.json`; die
Zahlen unten hat der Koordinator am Artefakt nachgelesen. Modell `alphazero_g3-b18s2_leafeu.onnx`, Spec
`g3-b18s2.spec.json`. Laufzeit 875 s Wanduhr, GEBREMST (Nebenlast), keine Planungsgroesse.

**Korpus (Einschraenkung):** `selfplay_g3-b20s{1,2}-dagger-r1b_*`, 200 Dateien, 2.000 Partien, 409.438 Records, davon
312.736 Drafting-Records. Das sind DAgger-Partien (Schueler g3-b20, Policy-Ziel vom Lehrer g3-b18s1 bei 400 Sims),
kein reines Self-Play des Champions; ein solches Fenster fand der Agent nicht. Gegenprobe der Anteile auf jeder 11.
Datei von `selfplay_g2-b90s1-policy_*` (207.345 Records): aehnlich (Rotation Auslage 7,01 %, Mond 14,32 %).

**Teil A, Haeufigkeit** (Einheit Records, Grundmenge 312.736 Drafting-Records):

| Knotenart | Records | je Partie | Anteil | traegt `pending_stage` |
| --- | --- | --- | --- | --- |
| Rotation aus der Auslage | 22.952 | 11,48 | 7,34 % | alle |
| Rotation Stapelplatte | 9.048 | 4,52 | 2,89 % | alle |
| Mondreihenfolge | 44.646 | 22,32 | 14,28 % | alle |
| Rueckgabe-Kopf | 2.462 | 1,23 | 0,79 % | alle |
| Stapel-Slot (Wahl nach dem Aufhoeren) | 9.048 | 4,52 | 2,89 % | keiner |

Zusammen rund 28 % der Drafting-Records. Abgleich mit dem Verbraucher: `node_kind_net_sims` budgetiert Knoten der
Suche, gezaehlt sind Records (ein Record je gespieltem Entscheid); das passt fuer "wie oft steht der Spieler an so
einem Knoten", nicht fuer die Zahl der Knoten im Baum.

**Teil C, Blindheit direkt** (je Art 100 Records, je Record die tatsaechliche erste Stufe plus Alternativen mit
gleicher legaler Menge; Suche mit der Champion-Spec, Sims je Knotenart 64/96/200):

| Knotenart | Prior ueber erste Stufen bitgleich (Paare) | Suchwahl wechselt ueber die ersten Stufen | Wechsel bei Seed-Wiederholung |
| --- | --- | --- | --- |
| Rotation aus der Auslage | 488 von 488 | 96 % | 1 % |
| Rotation Stapelplatte | 215 von 215 | 15 % | 5 % |
| Rueckgabe-Kopf | 264 von 264 | 56 % | 4 % |

Der Netz-Prior des Champions ist an allen drei Knotenarten von der ersten Stufe unabhaengig (max. Abweichung 0,0),
waehrend die richtige zweite Stufe von ihr abhaengt. Damit ist N.1 fuer den Champion GEMESSEN, nicht nur gelesen.
Mondreihenfolge: in Teil C nicht pruefbar (keine zwei Alternativen mit gleicher legaler Menge), Stapel-Slot ebenso
(keine einzeln umschreibbare schwebende Wahl); N.2 ist damit von dieser Sonde NICHT gemessen.

**Teil B** (Prior gegen Suchziel, je Art n = 2.000): Top-1-Uebereinstimmung Rotation Auslage 0,429, Rotation Stapel
0,398 (bei 4 Optionen), Mond 0,627/0,663, Rueckgabe-Kopf 0,686, Stapel-Slot 0,584; Steinzuege als Massstab 0,458 bei
weit mehr Optionen. KL in nats steht im Artefakt, ist wegen der verschiedenen Optionszahlen nicht quer vergleichbar.

**Was die Sonde NICHT zeigt:** den Staerke-Verlust im Spiel. Der Champion spielt diese Knoten mit Suche, und nach der
Rotation liegt die Platte auf dem Brett, der Blattwert sieht sie also. Der im Artefakt stehende q-Verlust (Prior-Argmax
gegen Suchwahl, Mittel 0,026 / 0,036 / 0,004) ist der Verlust eines Spielers OHNE Suche an diesen Knoten, also eine
obere Schranke, kein Mass fuer den Champion. Was A1 unter Suche bringt (gesparte Sims oder bessere Wahl), entscheidet
erst der Kontrast par.7. Ungeprueft: Legalitaet der Alternativen am Rueckgabe-Kopf (0 Suchfehler belegt sie nicht),
279 nicht baubare Records bei der Stapel-Rotation, Verteilung der Stichprobe ueber Runden, keine Konfidenzintervalle.

**Lesart nach par.6 Nr. 3:** die Abweichung ist gemessen, die Bedingung fuer den Bau von A1 ist erfuellt; die Aufnahme
in g4 bleibt Nutzer-Entscheid.

## par.7 Kontrast (nur nach der Sonde und Nutzer-Entscheid)

Gepaart gegen den Champion-Rumpf, gleiches Fenster, Seeds nach Versuchsplan (ein Lauf = eine Zelle mit 2 Seeds),
Arena mit Blockgroesse 5, Auswertung auf Block-Ebene, Standard-Kennzahlen des Messberichts. Aufnahme in g4 nur nach
der Regel von `PREREG_entity_g4_experiment_plan.md` par.9 Nr. 2; Schwelle und Fenster werden VOR dem Start hier
eingetragen (nicht hier neu gesetzt). "Default aus heisst bitgleich": ohne den neuen Eingang bleibt das Training
unveraendert (Gewichte-Hash nach einer Epoche mit festem Seed, vorher/nachher).

### par.7a ENTSCHEID: A1 kommt in g4 (Nutzer 2026-12-20: *"ja, nimm den zwischenstufen-block in g4 auf"*)

Arm A1 (Eingangsblock `pending_stage`, Flach-Breite 1822) ist fuer g4 aufgenommen; gegengezogen in
`PREREG_entity_g4_experiment_plan.md` par.7 Nr. 12. Gebaut am selben Tag (par.7b). Bau-Umfang nach Lage im Baum VOR dem Bau:

- **Engine:** der Block und seine Erkennung an der Breite sind da (`pending_stage::flat_blocks`); der Suchpfad
  liest die Stufe aus dem Zustand (`features.rs:2296-2298`, `EnvStage::from_state`). Ob das fuer alle Knotenarten
  der Suche gilt, ist am Lauf zu pruefen (Paritaetstest Direktpfad gegen Record-Pfad).
- **Python/Training:** der Python-Encoder baut den Block NICHT (`engine/py/chip_memory_features.py:17-18`,
  `margin_booked_features.py:43` fuehrt 1790/1838/1820/1868 als reine Engine-Breiten). Fuer g4 braucht es den Bau
  ueber den Rust-Encoder (`MOSAIC_FEATURES_FROM_RUST` 1) samt Knopf, `config.INPUT_SIZE`, BEIDEN Cache-Schluesseln
  (Monolith und Val-Cache) und dem Nachweis "Default aus heisst bitgleich".
- **Records:** das Feld `pending_stage` tragen alle Rotations-, Mond- und Rueckgabe-Records der Stichprobe (par.6a);
  Stapel-Slot-Records tragen es nicht, dort kommt die Sicht aus `pending_stack_draw` und `stack_draw_stopped`. Ob
  ALLE Fensterbestandteile von g4 (auch der Altbestand g2-b90, g1-b58) das Feld tragen, ist vor dem Cache-Bau zu
  zaehlen.

**FORM ENTSCHIEDEN (Nutzer 2026-12-20: *"Fester Eingang"*):** der Block ist fester Eingang ALLER g4-Netze, ein
Korrektheits-Entscheid wie Formel 2, kein Faktor im Trainingsplan. Der Kontrast par.7 entfaellt damit fuer g4; die
Staerke-Frage dieser Prereg bleibt BEWUSST ungemessen. Einschaetzung des Koordinators (Herleitung, nicht gemessen):
Effekt unter Suche vermutlich unter der Arena-Aufloesung; Gruende dafuer (Suche gleicht den Prior aus, Blattwert sieht
die gelegte Platte) und dagegen (Sims an den Zwischenknoten, unlernbares Policy-Ziel auf rund 28 % der
Drafting-Records, Blattwert AM Zwischenknoten ungeprueft). Risiko ohne Kontrast: der Flach-Eingang waechst von 920 auf
1822 Werte; eine Verschiebung des Trainings dadurch waere in g4 nicht von anderen Aenderungen zu trennen.

### par.7b BAU von A1 (2026-12-20)

Gebaut und geprueft; trainiert ist damit noch kein Netz, und kein Cache ist gebaut. Breiten und Indizes in diesem
Abschnitt sind die des 902er-Blocks (Eingang 1822); seit par.7c ist der Block 299 Werte breit (Eingang 1219), die
Bauform sonst unveraendert.

- **Knopf:** `MOSAIC_PENDING_STAGE_FEATURES` 1 (Register `engine/src/knob_registry.rs`, `docs/knobs.md`). Mit den
  g4-Knoepfen (`MOSAIC_CHIP_MEMORY_FEATURES` 1, `MOSAIC_MARGIN_NOW_BOOKED` 1) ist `config.INPUT_SIZE` 1822, ohne den
  Knopf unveraendert (888 bzw. 920). Mit `MOSAIC_NO_SOLVER_INPUTS` kombinierbar seit 2026-12-22 (par.7d); nicht
  kombinierbar mit `MOSAIC_CHIP_STAGE_FEATURES` (der Python-Encoder baut diese Paarung nicht), das bricht mit Meldung
  ab (`pending_stage_features.pending_stage_config_error`).
- **Python:** Baustein `engine/py/pending_stage_features.py`; die Regel bleibt in Rust, der Block kommt aus dem
  Wheel-Export `pending_stage_values_from_json`. Reihenfolge wie die Engine: Basis, (E4), Block, Chip-Gedaechtnis,
  Rundenabrechnung. Marker in BEIDEN Cache-Schluesseln (`|pendingstage_v1`, `+pendingstage_v1`), nur gesetzt, wenn
  der Knopf an ist.
- **Record-Pfad gleich Suchpfad:** der Export baut den Zustand aus dem Record, zieht die schwebenden Wahlen aus dem
  Feld `pending_stage` nach und leitet das Stapel-Tor aus `stack_draw_stopped` / `stack_faces_hidden` ab. Test
  `pending_stage::tests::json_path_matches_search_path`: 12 Zufallspartien (8 mit Zusatzknoten und Stapel-Tor, 4
  ohne), jeder Zustand Wert fuer Wert gleich; jede der fuenf Stufen und die bekannten gezogenen Platten kommen vor.
- **Gegner-Pass der Suche:** die Suche dreht fuer den zweiten Netzaufruf `current_player` auf einer Kopie. Der Block
  gehoert dem Entscheider (eigene Rueckgabe-Reihenfolge, eigene bekannte gezogene Platten) und stuende sonst im
  Vektor des Gegners. Der Gegner-Pass baut seine Merkmale darum ueber `features::features_for_net_other_view`, das
  den Block nullt (fuenf Aufrufstellen in `net_mcts.rs`, `net_mcts/node.rs`, `leaf_eval.rs`, `tiling_leaf.rs`). Fuer
  jede Breite ohne Block Wert fuer Wert der Bestand (Test im selben Testfall, 12 Breiten). Eingetragen in
  `docs/architecture_reference.md`, Abschnitt "Wo der Code Information ABSICHTLICH vernichtet".
- **Warmstart 920 -> 1822:** `train.py` `widen_flat_input_weight` fuegt die 902 Nullspalten an der Stelle des Blocks
  ein (Index 888, mit E4 936); Chip-Gedaechtnis und Rundenabrechnung behalten ihre Gewichte
  (`tools/tests/test_pending_stage_features.py`). Nicht gebaut: E4 oder Rundenabrechnung im selben Schritt neu
  (bricht ab).
- **Encoder am Stueck:** `neural_net.state_to_tensor` bei Breite 1822 mit Formel 2 und `MOSAIC_FEATURES_FROM_RUST` 1
  gegen die drei Einzel-Exporte, n = 6.002 Records (Grundmenge: je die erste Datei der drei Klassen des
  g4-Probe-Chunks, Einheit Records): 0 Abweichungen, 1.317 Records mit Block ungleich 0.
- **Zaehlung** (`tools/probes/pending_stage_window_count.py`, Einheit Records, Block je Record ueber den Export):

  | Korpus | Dateien | Records | Drafting | Feld `pending_stage` | Block ungleich 0 | Feld gegen Flag |
  | --- | --- | --- | --- | --- | --- | --- |
  | g4-Probe-Chunk (g3-b31s1, alle Dateien, `pending_stage_window_count_g4_probe_chunk.json`) | 16 | 30.503 | 23.014 | 5.749 | 6.667 | 0 Abweichungen |
  | Altbestand des g4-Fensters, STICHPROBE: je Klasse die ersten 2 Dateien, 8 Klassen aus g2-b90 und g1-b58 (`pending_stage_window_count_g4_old_stock_sample.json`) | 16 | 31.283 | 23.761 | 5.957 | 6.813 | 0 Abweichungen |

  Je Stufe im Probe-Chunk: Mondreihenfolge 3.328, Rotation Auslage 1.596, Stapelwahl nach Aufhoeren 691, Rotation
  Stapel 664, Rueckgabe-Kopf 161, bekannte gezogene Platten vor dem Aufhoeren 227. Der Block ist damit in 6.667 von
  23.014 Drafting-Records belegt (29,0 %). Der Altbestand ist NICHT ganz gezaehlt; die Stichprobe zeigt das Feld in
  allen acht Klassen.
- **Abnahme:** Rust-Suite 581 bestanden, 0 fehlgeschlagen, 9 ignoriert (samt Beispielen und Benches); Wheel neu
  gebaut; Anker-Drift gegen `hv1_wega` GRUEN und Konservierung `hv1_anchor_seg2` GRUEN, je 1.763 Schritte
  (`anchor_drift_hv1_wega_20261220_pending_stage.json`, `anchor_conservation_seg2_20261220_pending_stage.json`).
- **Nicht geprueft:** "Default aus heisst bitgleich" als SHA-256 der Gewichte nach einer Epoche (belegt ist nur:
  Breite, Cache-Schluessel und Warmstart sind ohne Knopf unveraendert); ein Training oder Cache-Bau bei 1822; native
  Inferenz (`MOSAIC_ENTITY_NATIVE` 1) bei 1822; die Wirkung des genullten Gegner-Passes auf die Spielstaerke.

### par.7c N.2 GEMESSEN und Block auf 299 Werte umgebaut (2026-12-20, Nutzer: *"miss das mal und dann bau um auf die 299"*)

**Messung N.2** (`tools/probes/stack_front_sight_probe.py`, Artefakt
`evaluations/artifacts/stack_front_sight_probe_20261220.json`; Champion g3-b18s2, Flach 920). Frage: sieht das Netz
am Knoten "Stapelwahl nach dem Aufhoeren", WELCHE Platten gezogen sind? Zwilling: eine gezogene Platte wird gegen eine
Platte gleicher Rueckseite getauscht, die noch im unbekannten Teil des Stapels liegt; Maske und Stapelreihenfolge
werden mitgezogen, sonst nichts. Korpus: `selfplay_g2-b90s{1,2}-policy`, jede 8. Datei (63 Dateien, 130.708 Records;
der Korpus der Sonde par.6a liegt nicht mehr im Baum). Einheit ueberall: Paar (ein Zwilling je Record).

| Teil | n | Ergebnis | Stelle im Artefakt |
| --- | --- | --- | --- |
| Eingang | 1.000 Paare | 0 blind; in 1.000 von 1.000 weichen genau 2 Flachwerte ab, beide in der Kuppelstapel-Maske (Index 8-25); Planes gleich | `part_a_input` |
| Prior je Aktions-ID | 1.000 Paare | groesste Abweichung im Median 0,0070; anderes Top-1 in 4,9 % | `part_b_prior.id_level` |
| Prior je Platte und Slot | 967 Paare mit gleicher Menge | anderes Top-1 in 21,7 % | `part_b_prior.plate_level` |
| Suchwahl je Platte und Slot | 978 Paare, 200 Sims | wechselt in 31,8 % (311); Kontrolle anderer Such-Seed 4,5 % (44) | `part_c_search` |

Lesart: der Champion ist an diesem Knoten NICHT blind. Er sieht die gezogene Menge aber nur indirekt, als Luecke in
der Stapel-Maske, nie die Vorderseiten selbst; Prior und Suche reagieren darauf klar ueber dem Seed-Rauschen. Nicht
gemessen: ob die geaenderte Wahl besser ist (kein q-Verlust ausgewertet); Records ohne Tauschpartner (1.281 von
3.062); Tausche mit anderer Rueckseite. Die Ruecklese-Kontrolle des unveraenderten Zustands ist in 366 von 1.000
Paaren nicht bitgleich zum Record (Flach-Indizes 89, 141, 744-754, 771-790, 884-887); Ursache nicht untersucht, die
Zwillinge sind darum aus dem Record-Zustand gebaut.

Zaehlung am selben Knoten (3.062 Records, Einheit Record, `part_z_counts`): mehr als 4 verschiedene gezogene Platten
in 159 Records (5,2 %). Dort faellt jede Platte ab der fuenften auf die Aktions-IDs der vierten
(`features.rs` `MAX_PENDING_STACK_TILES`).

**Umbau auf 299 Werte** (Layout im Modulkopf von `engine/src/pending_stage.rs`). Der 902er-Block trug je gezogener
Platte ein Farbmuster auf 13 Plaetzen, zweimal (728 Werte), dazu 23 Werte der entfernten PPO-Umgebung (Startsetzung,
Chip-Einzelwahl), die im Suchpfad immer 0 waren. Neu:

- Rotation, Rueckgabe-Kopf, Mondreihenfolge unveraendert (Indizes 1-150), Flag "nach dem Aufhoeren" auf Index 0.
- Gezogene Platten nach dem Aufhoeren: 4 Muster-Plaetze (so viele, wie die Aktions-IDs unterscheiden) plus Maske
  ueber die 18 Designs (Indizes 151-280).
- Bekannte gezogene Platten vor dem Aufhoeren: Maske ueber die 18 Designs (281-298).
- Breiten: 888 + 299 = 1187, mit E4 1235, mit Chip-Gedaechtnis 1217 / 1265, je mit Buchung + 2; g4 ist **1219**. Die
  902er-Breiten sind keine Block-Breiten mehr (Test `widths_and_layout`).

Geprueft: `cargo test --release` 581 bestanden, 0 fehlgeschlagen, 9 ignoriert (Paritaetstest prueft an der
Stapel-Stufe zusaetzlich Maske gleich gezogene Menge und 4 gesetzte Werte je belegtem Muster-Platz); Wheel neu, Drift
gegen `hv1_wega` und Konservierung `hv1_anchor_seg2` GRUEN (1.763 Schritte je Lauf,
`anchor_drift_hv1_wega_20261220_pending_stage_299.json`, `anchor_conservation_seg2_20261220_pending_stage_299.json`);
Python 75 Tests in 6 Modulen gruen; Encoder am Stueck bei 1219 (Formel 2, `MOSAIC_FEATURES_FROM_RUST` 1): 6.002
Records, 0 Abweichungen gegen den Einzel-Export, 1.317 mit Block ungleich 0; Zaehlungen neu gefahren, Zahlen wie in
par.7b (Probe-Chunk 30.503 Records, Block in 6.667 belegt; Altbestand-Stichprobe 31.283 / 6.813; je 0 Abweichungen
Feld gegen Flag).

**Benannte Grenze (Nutzer 2026-12-20: *"das kommt mir selbstlimitierend und handgemacht vor"*):** die 4 Muster-Plaetze
uebernehmen den Deckel des Aktionsraums (36 IDs = 4 Platten mal 9 Slots, adressiert ueber den Rang nach `tile_id`).
Ohne Deckel ginge es nur mit Adressierung ueber das Design (18 mal 9 = 162 IDs); das aendert `NUM_ACTIONS` und macht
alle Bestandsnetze unladbar. Nicht gebaut, Nutzer-Entscheid.

**UEBERHOLT 2026-12-30:** statt der zwei Schritte kommen mit g4-b26 13 gezogene Platten (`PREREG_shared_factory_weights.md` par.8a).

**WIEDERVORLAGE g5 (Nutzer 2026-12-20: *"Ja, eintragen"*): Stapelwahl in zwei Schritten.** Erst die Platte (18 IDs,
ueber das Design), dann der Slot (9 IDs): 27 statt 36 IDs, kein Deckel, kein Rang. Herleitung, nichts gebaut und
nichts gemessen. Passt zur Bauart (Rotation und Rueckgabe-Kopf sind schon eigene Schritte; der Block hat Plaetze fuer
gewaehlte Platte und Slot). 27 passt in den heutigen ID-Bereich 355-390, `NUM_ACTIONS` bliebe gleich; Bestandsnetze
muessten ueber ein Tor beim alten Schema bleiben (ob `extended_action_nodes` dafuer reicht: ungeprueft). Preis: ein
zusaetzlicher Zwischenknoten je Stapelzug, geaenderte Zugfolge im Self-Play (Records, Paritaets-Fixture,
Anker-Frage). Nutzen-Ueberschlag ueber ZWEI Korpora, darum nur Groessenordnung: Deckel greift in 5,2 % der
Stapelwahl-Knoten (159 von 3.062 Records, oben), der Knoten ist rund 3 % der Drafting-Records (691 von 23.014,
par.7b), zusammen grob 0,16 % der Drafting-Entscheidungen. Nicht fuer g4; mit einer Generation, die ohnehin neu
erzeugt.

### par.7d Loeserfreie Breite mit Block gebaut (2026-12-22)

Anlass: der Block war mit `MOSAIC_NO_SOLVER_INPUTS` 1 (loeserfrei, `PREREG_entity_g4_experiment_plan.md` par.7 Nr. 10)
nicht kombinierbar (Konflikt vom 2026-12-21, Nutzer-Entscheid "Engine-Fix nach Erzeugung"); die Erzeugung Seed 1 war
am 2026-12-22 fertig, danach gebaut.

- **Engine:** `features.rs` `SOLVER_FREE_BASE_WIDTHS` kennt jetzt auch 1187 und 1235 (`PENDING_STAGE_ONLY_INPUT_SIZE`,
  `PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE`). Die uebrigen Stellen (`chip_stage`, `entity_infer::margin_now_from_flat`,
  `entity_row_info`, `margin_booked`, `pending_stage::clear_block_for_other_view`) lesen `solver_free_legacy_width` und
  brauchten keine Aenderung (im Code gelesen, nicht je einzeln durchlaufen). Der Block steht im Puffer hinter allen 92
  gestrichenen Stellen (< 888), seine Lage verschiebt sich nur um 92.
- **Python:** `neural_net.is_solver_free_width` (Basen 888, 936, 1187, 1235), `_SOLVER_FREE_BLOCK_BOUNDARIES` ohne den
  Ausschluss der Block-Breiten, `margin_booked_features.MARGIN_BOOKED_WIDTHS_NO_SOLVER` aus allen acht Breiten,
  `pending_stage_config_error` sperrt nur noch `MOSAIC_CHIP_STAGE_FEATURES`.
- **Breiten (Herleitung: Bestandsbreite minus 92):** 1095, 1143, 1125, 1173, mit Buchung 1097, 1145, 1127, 1175.
  **g4-Eingang loeserfrei: 1127** (888 + 299 + 30 Chip-Gedaechtnis + 2 Buchung - 92); E4 ist in g4 aus.
- **Geprueft 2026-12-22:** `cargo test --release` 577 bestanden, 0 fehlgeschlagen, 9 ignoriert (175 s); dabei
  `solver_free_vector_is_legacy_minus_the_solver_values` jetzt auch an 1187/1235 (je +0/30/2/32, Suchpfad
  `features_for_layout`, flach und 2D: loeserfreier Puffer = Bestandspuffer minus 92 Werte) und
  `solver_free_widths_are_disjoint_from_legacy_widths` an allen vier Basen. Python: neuer Test
  `test_no_solver_inputs` (Encoder mit Block, 1187 -> 1095, Wert fuer Wert gleich dem Bestandsvektor ohne die 92
  Stellen), dazu 26 + 10 + 13 + 11 + 10 Tests der Nachbarmodule gruen. Anker nach Wheel-Neubau: Drift gegen `hv1_wega`
  GRUEN (1.756 Schritte, additiv `/state/tiling_done` ignoriert), Konservierung `hv1_anchor_seg2 --venv` GRUEN
  (1.763 Schritte).
- **Default aus heisst bitgleich (2026-12-22, gefahren):** ein `_train_one_epoch`-Durchgang (Mini-Netz aus
  `test_margin_dist_head`, CPU, 3 Batches, Seed 11, Adam lr 0,001), SHA-256 der Gewichte, je zweimal auf dem Stand
  VOR diesem Bau (`git archive a5215432`) und auf dem Baum danach, beide mit dem neuen Wheel. Ohne Knopf (INPUT_SIZE 888):
  alle vier Laeufe `841929e0...`. Mit den g4-Knoepfen ohne loeserfrei (INPUT_SIZE 1219): alle vier `0ba4aff5...`.
  Der neue Zweig (loeserfrei plus Block, INPUT_SIZE 1127) trainiert durch (`204261137c...`, kein Vergleichswert, der
  Zweig ist neu). Grenze: der Rust-Teil der Aenderung ist hier nicht gegen die alte Engine verglichen (das alte Wheel ist
  ersetzt); fuer ihn gilt der Rust-Test, dass jede Bestandsbreite `None` bleibt
  (`solver_free_widths_are_disjoint_from_legacy_widths`).
- **Native Inferenz bei 1127 (2026-12-22, gepruefte Messung):** Entity-Netz mit zufaelligen Gewichten (d_model 16, 1
  Block, Margin-Kopf, Reihen-Info `v1`), Eingang 1127, n = 200 Zustaende aus Records von
  `selfplay_g3-b31s1-excursion_20261222_1759_g70*.pkl` (8 Dateien, hoechstens 40 je Datei; Grundmenge Records, Einheit
  absolute Abweichung je Ausgabewert), Flachvektor aus dem Python-Encoder (loeserfrei, Block, Chip-Gedaechtnis,
  Buchung; 49 Zeilen mit Block ungleich 0, 152 mit Buchung ungleich 0). Nativ gegen PyTorch, Toleranz 1e-3 VOR der
  Messung: groesste Abweichung 2,8e-6 (policy), value 4,8e-7, value_p 2,4e-7, value_eu 1,8e-7, tract gegen PyTorch
  3,6e-7; BESTANDEN, dreimal wiederholt, gleiche Zahlen. Gleiches Skript bei 888, 1219, 796, 798 bestanden. Ohne
  Margin-Kopf und ohne Reihen-Info bei 1095 ebenfalls. Das Skript lag im Scratchpad, nicht im Repo. Unter Last einer
  anderen Sitzung gemessen (Wanduhr nicht erfasst).
  **Vorfall:** der erste Lauf bei 1127 riss die Selbstpruefung (Abweichung 2,0, auch bei 1095 ohne Reihen-Info und
  nur mit Margin-Kopf). Ursache nicht belegt, Herleitung: nach dem ersten Wheel-Tausch war noch der Stand ohne die neuen
  Breiten wirksam (die native Seite haette 1127 dann als Bestandsbreite gelesen, Gegner-Punktestand an 140 statt 139);
  nach dem zweiten Bau und Tausch verschwand der Fehler. Folge: die Anker-Pruefungen sind auf dem zweiten Wheel
  wiederholt, beide GRUEN (1.756 und 1.763 Schritte). Beigefuegt: `net.rs` meldet bei gerissener Selbstpruefung die
  erste abweichende Stelle (`first_diff_rows`), und der Test `margin_now_and_flat_readers_by_model_width` deckt die
  sechs Block-Breiten ab (`cargo test --release`: 577 bestanden, 0 fehlgeschlagen, 9 ignoriert).
- **Cache-Bau Seed 1 bei 1127 (2026-12-22, gefahren):** Kette `tools/chains/entity_g4_cache_watch.ps1`, 6 Worker.
  Der erste Lauf (Watch ueber alle `.pkl` in `data/`) baute 3.339 von 3.494 Dateien in 4.363 s und brach an einem
  Alt-Korpus ohne `hidden_bonus_chip_kinds` ab (`chip_memory_features.chip_memory_values`); dabei entstanden auch
  Bloecke fuer Alt-Korpora, die das g4-Fenster nicht braucht. Der zweite Lauf mit `-FileList
  data/window_entity_g4_seed1.txt` (alle 2.004 Dateien `selfplay_g3-b31s1-*`: 1.100 policy, 200 dice-v2-r1, 704
  Ausflug) baute die 5 fehlenden Bloecke in 15,8 s, danach liegen alle 2.004 Datei-Bloecke; Meldung "Features pro Zug:
  1127". Seed 2 (Zweitmaschine) fehlt noch.
- **Fenster-Cache Seed 1 (2026-12-23, zusammengefuegt):** `build_cache_incremental.py --file-list
  data/window_entity_g4_seed1.txt --merge-out data/.cache_window_entity_g4_seed1.h5`, Umgebung wie die Kette, 2 Worker,
  Exit 0. Ergebnis: 2.004 Dateien, 0 neu gebaut, 21 Felder je 3.881.215 Zeilen (Zeile = Trainingsstellung), Fenster-
  Schluessel `e53b97f79904`, Zusammenfuegen 806,9 s Wanduhr (Selbstangabe des Laufs; ob Nebenlast lief, nicht
  geprueft, die Zeit gilt nicht als exklusiv gemessen). Stichprobe am fertigen Cache (nur Formen und Attribute
  gelesen): `states` (3.881.215 x 1127, float16), `planes_packed` 419 Spalten, `policies` 451 Spalten, `margin_now`
  ein Wert je Zeile; Umgebungs-Fingerabdruck nennt NO_SOLVER_INPUTS, PENDING_STAGE_FEATURES, CHIP_MEMORY_FEATURES und
  MARGIN_NOW_BOOKED, `mosaic_files_n` 2.004. NICHT geprueft: Zeilenwerte (Block ungleich 0, keine NaN) und das Training.
- **Nicht geprueft:** Training bei 1127; ein Modell, das mit dieser Breite trainiert wurde (hier nur Zufallsgewichte).

## par.8 Server: Leckpfade in der Gegenrichtung (behoben, `server.py`)

Mensch sieht weniger Information, als er am Tisch haette, wenn der Server sie ausliefert. Behoben:

- `_rust_view_state` entfernt `pending_stage` aus der Anzeige-Sicht (traegt `return_order` und `rest_in_draw_order`
  eines mehrstufigen KI-Zugs; das Frontend liest das Feld nicht).
- `_redact_ai_action`: `ai_action` von `/api/ai/move` und `/api/ai/start_tile` ohne Rueckgabe-Reihenfolge (auch
  verschachtelt) und ohne Beschreibung "Rueckgabe: Ziehposition n zuerst".
- Route `/static/log/<name>`: das Log der LAUFENDEN Partie geht ohne die Rueckgabe-Reihenfolge in den `#a`-Zeilen
  hinaus; nach `# SPIELENDE` bleibt es vollstaendig. Geprueft mit einem Unit-Aufruf der Helfer und dem Flask-Testclient
  (kein Lauf mit echter KI-Partie).

**Bewusst NICHT geaendert:** der KI-Debugger (`/api/ai/debug*`, Schalter standardmaessig an) ist ein gewolltes Werkzeug
(`docs/architecture_reference.md`, Zeile `state_to_view_json`); der Inhalt seiner Analyse (determinisierte Zustaende?)
ist ungeprueft. Der Seed im Kopf der GUI ist ein Datenpfad, kein Befund. Der Lehrer-/Tipp-Modus rechnet auf dem wahren
Zustand, ist opt-in und markiert die Partie als ungewertet.

## par.9 Nicht geprueft

Python-Encoder und Paritaetstests (`direct_matches_json_path_*`), die Innenseite von `player_scoring_features` und
`tiling_solver`, ob jeder Netzaufruf im Live-Spiel auf einem determinisierten Zustand laeuft, die Wirkung von N.1 und
N.2 auf Elo, ob `/api/ai/move`-Zwischenstaende im Lauf wirklich `pending_stage` fuellten (nur Code-Pfad).

Stand ohne Auftrag (aus der OFFEN-Zeile hierher verschoben): der Altbestand des g4-Fensters ist nur als Stichprobe
gezaehlt (par.7b); die Mondreihenfolge hat die Sonde nicht gemessen (par.6a); P.13 (Blockliste) ist zurueckgestellt
(par.4).

## par.10 Chip-Zaehler aus dem Offenen (gebaut 2026-12-20)

Befund des Reviews: `serialize::hidden_bonus_chip_kind_counts` (Quelle von Block 1 des Chip-Gedaechtnisses und des
Record-Felds `hidden_bonus_chip_kinds`) zaehlte den WAHREN verdeckten Bestand (`bonus_chip_pool` plus unaufgedeckte
Fabrik-Chips). Das war nur richtig, solange die verdeckte Buchfuehrung keine weitere Senke hat.

Bau: die Funktion rechnet jetzt nur aus dem Offenen: voller Vorrat (`chip_memory::full_pool_kind_counts`) minus
aufgedeckte Fabrik-Chips, minus beide Haende, minus beide Ausgaben; sie liest keinen verdeckten Bestand mehr. Die
Zaehlung aus der Wahrheit steht nur noch als Test-Vergleichswert (`hidden_bonus_chip_kind_counts_from_truth`,
`#[cfg(test)]`). Wertgleich zum Bestand, solange der Test
`chip_memory::tests::hidden_counts_follow_from_public_information` gruen ist (ganze Zufallspartien, 12 Seeds, mehr als
1.000 Zustaende; dazu neu: Offenes uebersteigt nie den Vorrat, also keine Saettigung in echten Partien). Kein neuer
Eingang, keine Breite, kein Knopf; ein Wheel-Neubau steht aus.

## par.11 Verdikt (2026-12-23)

ENTSCHIEDEN. Die Blindheit ist gemessen (par.6a, par.7c), der Block ist auf Nutzer-Entscheid fester Eingang aller g4-Netze
(par.7a). Der letzte offene Punkt, ein Training bei Breite 1127, ist gelaufen: g4-b01s1 und g4-b01s2 sind trainiert
(Warmstart 828 auf 1127, 299 Nullspalten), das Fenster beider Seeds ist zusammengefuegt (9.880.549 Zeilen,
`data/.cache_g4_52k.h5`), die native Paritaet von g4-b01s1 bestanden
(`evaluations/artifacts/entity_native_margin_parity_g4-b01s1.json`). Die Frage nach der Staerke des Blocks beantwortet diese
Prereg NICHT: der Schritt g4-b01 gegen g3-b31 enthaelt Daten und Eingang zugleich
(`PREREG_entity_g4_experiment_plan.md` par.12). Die Wiedervorlage g5 "Stapelwahl in zwei Schritten" (par.7c) steht dort in der
OFFEN-Zeile.
