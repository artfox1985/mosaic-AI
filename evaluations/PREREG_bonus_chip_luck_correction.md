<!-- STATUS: OFFEN | Frage: Laesst sich das Raten beim Aufdecken eines Bonusplaettchens herausrechnen, ohne die Suche auf viele Ausgaenge zu verteilen? | Beleg: gebaut und getestet als abschaltbare Option (par.2, par.3), noch keine Arena. Das Netz versteht Wahrscheinlichkeiten statt einer Farbe ohne Training (par.5b). Uebernommen wird sie, wenn die Arena keinen Rueckschritt zeigt; ein Gewinn ist keine Bedingung (par.1, par.4). -->
<!-- OFFEN: Kosten je Zug (par.3); Arena t194/t195 gegen Rueckschritt (par.4); Suche mit Wahrscheinlichkeiten statt geratener Farbe bauen (par.5b, Nutzer-Entscheid offen) -->

# Vorregistrierung: Glueckskorrektur beim Aufdecken eines Bonusplaettchens

**Angelegt 2026-12-30.** Nutzer: *"Vielleicht ist der zufallsknoten ein Overkill für den bonuschip. Gibt es auch eine einfachere Variante mit zb Wahrscheinlichkeiten"*; Bauauftrag *"Ja mach das"*.

## par.1 Massstab

Nutzer 2026-12-30: *"Es muss nicht unbedingt besser spielen. Aber es ist zumindest ehrlicher"*. Der Wert eines aufdeckenden Zugs soll nicht davon abhaengen, welches Plaettchen die Suche geraten hat. Die Arena schuetzt nur
vor einem Rueckschritt.

**Lage davor:** 20 Plaettchen, je Runde 4 auf die Fabriken; zu Beginn der Runden 1 bis 5 sind also 20, 16, 12, 8 und 4 unbekannt (`dome.rs::build_bonus_chip_pool`, `state.rs`). Das Netz sieht die Zahl der verdeckten je Art
(`chip_memory.rs`). Die Suche raet an der Wurzel eine Verteilung und plant damit. Der Zufallsknoten (`PREREG_bonus_chip_chance_node.md`) behebt das vollstaendig, legt aber je Farbsatz einen eigenen Teilbaum an und verlor
in der Arena klar (dort par.4d); ob die geringere Tiefe der Grund ist, ist offen.

## par.2 Bauform

`engine/src/net_mcts/chip_luck.rs`, Spec-Feld je Seite `chip_luck_correction` (0 oder 1, fehlt = aus), ohne Env-Knopf. Nicht zusammen mit `chip_chance` oder `implicit_minimax_alpha` ungleich 0.

- Es bleibt bei einem Teilbaum mit dem geratenen Plaettchen. Wird ein aufdeckender Zug angelegt, bewertet das Netz einmal auch alle anderen moeglichen Farbsaetze (hoechstens 9 weitere, in einem Stapel).
- **Korrektur = nach Haeufigkeit gewichteter Durchschnitt minus Wert des geratenen Plaettchens.** Sie geht bei jedem Durchgang ab diesem Zug nach oben in den Wert ein, auch in P(Sieg).
- Mehrere Plaettchen auf einmal: je Fabrik einzeln, die uebrigen bleiben geraten. Jede Einzelkorrektur ist ueber die Verteilungen gemittelt 0.
- Ist nur noch ein Farbsatz moeglich, entfaellt sie. Wird der Knoten bei Teilbaum-Wiederverwendung zur Wurzel, wird sie wieder herausgenommen: dann liegt das Plaettchen wirklich offen.

**Grenzen:** (1) Die Folgezuege werden mit dem geratenen Plaettchen geplant; korrigiert wird die Bewertung, nicht der Plan. (2) Die Korrektur stammt aus der ersten Netzbewertung und waechst nicht mit der Suche mit.
(3) Korrigierte Werte koennen knapp ausserhalb von 0 bis 1 liegen, sie werden nicht gekappt, denn das wuerde den Durchschnitt verschieben. (4) Die Margin-Momente der Wurzel (Record-Felder `root_margin_mean`,
`root_margin_sq_mean`) bleiben unkorrigiert; vor einem Einsatz im Self-Play ist das zu klaeren.

## par.3 Pruefungen vor der Arena

1. `first_value_does_not_depend_on_the_guess`: der korrigierte erste Wert ist fuer jedes geratene Plaettchen derselbe, ohne Korrektur ist er es nachweislich nicht.
2. `tree_values_carry_the_correction_upwards`: Buchfuehrung im echten Baum. `becoming_the_root_removes_the_correction`, `conflicting_spec_fields_are_rejected`.
3. Feld aus heisst gleiche Partien: 10 Partien Zug fuer Zug wie vor dem Bau; Anker-Invarianz.
4. Kosten: dieselben 10 Partien mit und ohne Feld, exklusiv.

**Ergebnis (2026-12-30), Wheel SHA-256 `289da18657f51973`:** Nr. 1 bis 3 GRUEN. Rust-Tests 591 gruen, 6 ausgelassen; 10 Partien ohne das Feld Zug fuer Zug wie mit dem Wheel davor (Seed 20261525); Drift `hv1_engine2` GRUEN (1.755
Schritte, ohne das ausgebaute Feld `moon_order_target`), Konservierung `hv1_anchor_seg2` GRUEN (1.763 Schritte). Nr. 4 offen.

## par.4 Arena gegen Rueckschritt (vor dem Start festgelegt)

- **Aufbau:** wie beim Zufallsknoten (dort par.4b), damit beide Zahlen vergleichbar sind: Netz g4-b20s1 und g4-b20s2 je gegen sich selbst; Seite A `models/g4-b20_chipluck1.spec.json`, Seite B
  `models/g4-b20_r5exact0.spec.json`, einziger Unterschied `chip_luck_correction` 1. Je 200 Paare, feste Laenge, Block 5, Tags t194 / t195, Seeds 20261538 / 20261539, Zelle `chipluck` in
  `tools/chains/entity_g4_cell_arena.ps1`.
- **Groesse:** Margin je Partie, A minus B, gepoolt ueber 80 Bloecke. Dazu die sechs Standard-Kennzahlen je Seite.
- **Leseregel:** z <= -2 heisst Rueckschritt, das Feld bleibt aus. Sonst Uebernahme in die Suchform vorgeschlagen (par.1), zusammen mit den Kosten; ein Verlust unter rund 1,3 Punkten je Partie waere nicht zu sehen und wird
  mitberichtet. Den Einbau in die Champion-Form entscheidet der Nutzer.
- **Folge fuer den Zufallsknoten:** wird die Korrektur uebernommen, wird `chip_chance` samt `chip_chance_sims_factor` ausgebaut.

## par.5 Ausbaustufe: Folgezuege mit Wahrscheinlichkeiten planen (Idee, nichts gebaut, 2026-12-30)

Nutzer: *"Kannst das planen der folgezüge nicht auch mit einer Wahrscheinlichkeit abdecken? Bei den rundenblöcken haben wir etwas ähnliches gemacht durch nachtraining"*. Das behebt Grenze (1) aus par.2.

- **Eingang:** ein im Baum aufgedecktes Plaettchen steht nicht als geratene Farbe im Netz, sondern als Anteil je Farbe (heute 0 oder 1, dann etwa 0,4 Rot), auch in der Hand. Es zaehlt im Block der verdeckten Plaettchen
  weiter mit. Neue Eingaenge braucht es nicht.
- **Lernen ohne neue Partien:** bei einem Teil der vorhandenen Trainingszeilen wird die Farbe offener Plaettchen durch die Anteile ersetzt, Ziel bleibt der echte Ausgang. Ueber viele Partien lernt der Wert so den
  Durchschnitt, die Policy die Zuege, die im Schnitt passen.
- **Unterschied zu den Rundenbloecken:** dort blieb der Rumpf eingefroren, trainiert wurden nur zusaetzliche Wertkoepfe. Hier muss auch die Policy die Anteile verstehen, also gehoert es ins Training des ganzen Netzes.
- **Suche:** die Zuege im Drafting haengen nicht an der Farbe (`bonus_chip` zaehlt die Fabrik). Erst beim Legen zaehlt sie; am Ende des Draftings braucht das ST-Blatt also weiter eine geratene Farbe samt Korrektur (par.2).
- **Grenze:** im Spiel sieht der naechste Spieler die Farbe und reagiert darauf. Geratene Farbe heisst "zu frueh gewusst", Anteile heissen "nie gewusst". Der gelernte Wert enthaelt die Reaktion, weil die Partien sie enthalten,
  die Zugwahl im Baum nicht. Ganz genau ist nur der Zufallsknoten.
- **Vorpruefung (billig, ohne Training):** an Stellungen mit frisch aufgedecktem Plaettchen das heutige Netz mit Anteilen fragen und mit dem gewichteten Durchschnitt ueber alle Farben vergleichen, Wert und Policy. Stimmt
  beides schon nahe ueberein, reicht der Eingang ohne Training; sonst zeigt der Abstand, wie viel zu lernen ist.

### par.5a Vorpruefung (vor dem Start festgelegt, 2026-12-30; Nutzer: *"Ja mach das"*)

- **Sonde:** `tools/probes/chip_probability_input_probe.py`. Grundmenge: Drafting-Entscheide des g4-Val-Fensters mit mindestens einem offenen Plaettchen, hoechstens 100 je Runde und eine je Partie und Runde; Netze g4-b20s1 und
  g4-b20s2, ohne Suche. Zwei Arme: das Plaettchen liegt offen (`open`), der Ziehende hat es eben genommen (`hand`).
- **Groesse:** Abstand der Antwort auf den Eingang mit Wahrscheinlichkeiten vom gewichteten Durchschnitt der Einzelantworten, geteilt durch den mittleren Abstand einer geratenen Farbe von demselben Durchschnitt. Wert
  (`value_eu`) und Policy (Gesamtvariation ueber die gueltigen Zuege), 95-%-Bootstrap ueber Partien.
- **Leseregel:** liegt die obere Grenze in beiden Armen fuer Wert und Policy unter einem Drittel, reicht der Eingang ohne Training. Sonst kommt er in ein Training nach g4-b25. Die Schwelle ist gesetzt, nicht gemessen; die
  Verhaeltnisse werden mitberichtet.
- **Gegenprobe:** der Netzwert der unveraenderten Stellung gleicht dem Einzelblick der Engine (Abweichung unter 0,001), sonst zaehlt der Lauf nicht.

### par.5b Ergebnis: der Eingang reicht ohne Training (2026-12-30)

`evaluations/artifacts/chip_probability_input_probe.json`, 487 Stellungen aus 263 Partien, je mit beiden Netzen (n = Stellung mal Netz). 94 s mit 4 Threads, GEBREMST (Training und Rust-Bau daneben). Gegenprobe GRUEN,
groesste Abweichung 0,000002.

| Arm | n | Wert: Abstand mit Wahrscheinlichkeiten / geratene Farbe | Verhaeltnis (95 %) | Zugwahl: ebenso | Verhaeltnis (95 %) |
| --- | --- | --- | --- | --- | --- |
| Plaettchen liegt offen | 974 | 0,0014 / 0,0062 | 0,22 (0,20 bis 0,23) | 0,009 / 0,039 | 0,24 (0,22 bis 0,25) |
| eben genommen | 724 | 0,0002 / 0,0028 | 0,08 (0,07 bis 0,08) | 0,0004 / 0,0050 | 0,09 (0,08 bis 0,09) |

- **Nach der Leseregel (unter einem Drittel) reicht der Eingang ohne Training.** Je Runde liegt nur die Zugwahl in Runde 1 bei offenem Plaettchen knapp an der Schwelle (0,30, Intervall 0,26 bis 0,34); alle anderen Runden darunter.
- **Groessenordnung:** eine geratene Farbe verschiebt den Wert im Mittel um 0,006 und die Zugwahl um 4 Prozent der Wahrscheinlichkeit. Der Fehler ist also schon heute klein.
- **Grenzen:** Massstab ist der Durchschnitt der Netzantworten, nicht das wahre Spiel. Geprueft wurde EIN unbekanntes Plaettchen; im Baum koennen es mehrere sein.
- **Folge fuer den Bau (HERLEITUNG):** nach dem Aufdecken bekommt jeder Knoten darunter den gewichteten Eingang. Das kostet keinen zusaetzlichen Netzaufruf, nur Eingangsrechnung; Plan UND Wert sind dann bereinigt. Die
  Glueckskorrektur bliebe nur fuer das Draftingende noetig, wo die Farbe beim Legen zaehlt.
