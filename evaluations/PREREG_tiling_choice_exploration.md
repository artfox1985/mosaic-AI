<!-- STATUS: ENTSCHIEDEN | Frage: Unterschaetzt der Wertkopf in Runde 1 bis 4 Tiling-Abschluesse, die er nicht waehlt, sodass Streuung beim Legen in der g5-Erzeugung lohnt (F4)? | Beleg: WIDERLEGT (par.8): D = -0,010, CI -0,031 bis +0,012 (n 2.500 Stellungen, Netz g4-b01); auch der fast gleiche Zweitbeste kostet 0,99 Punkte. Keine Streuung beim Legen in g5. -->
<!-- OFFEN: keine -->

# Tiling-Wahl: sind die nicht gewaehlten Abschluesse besser, als das Netz glaubt?

## par.1 Anlass

Frage F4 aus `PREREG_entity_net_tiling.md` (par.4i-h-8, Stand par.4i-h-14): die Wahl des Abschlusses (S0) ist ein Argmax ohne
Zufallsquelle. Ein Abschluss, den der Wertkopf unterschaetzt, wird an dieser Stellung nie gespielt und sein Wert nie am Ausgang
korrigiert. Runde 5 ist gemessen (`PREREG_entity_g4_experiment_plan.md` par.7 Nr. 9), dort waehlt aber der Loeser. Runde 1 bis 4
stand auf Wiedervorlage. Nutzer 2026-12-23: *"Ja, F4 vorregistrieren und bauen"*. Verbraucher: das Erzeugungsrezept g5.

## par.2 Was gemessen wird

An einer Stellung, in der ein Spieler mit dem Legen beginnt, werden mehrere Abschluesse von Hand gelegt und die Partie danach vom
Netz auf beiden Seiten zu Ende gespielt. Der Partieausgang sagt, was der Abschluss wirklich wert war.

- **Grundmenge:** Tiling-Beginne der Runden 1 bis 4 (erster Tiling-Record je Partie, Spieler und Runde) aus den Policy-Dateien von
  `data/window_entity_g4_val.txt` (57 Dateien, beide Erzeuger-Seeds; g4-b01 hat sie nicht im Training gesehen). Die Stellungen
  stammen vom Erzeuger g3-b31, nicht von g4-b01. Stellungen mit gerissener Aufzaehlung (`cap_hit`, `budget_exhausted`)
  werden gezaehlt und ausgeschlossen. **Einheit:** Stellung.
- **Netz A (waehlt und spielt):** g4-b01s1 mit seiner Spec. **Netz B (liest nur):** g4-b01s2.
- **Abschluesse je Stellung**, nach der Siegwahrscheinlichkeit von Netz A (Form wie S0):
  - **F**, der Favorit.
  - **T**, der zweitbeste, wenn sein Abstand unter 0,02 liegt ("fast gleich").
  - **R**, einer gleichverteilt gezogen aus allen mit Abstand 0,02 bis 0,15. Schlechtere wuerde auch eine Streuung im Self-Play
    kaum spielen.
- **Fortsetzungen:** je Stellung K Seeds (par.6). Je Seed werden Beutel, Chip-Vorrat und der unbekannte Teil des Kuppelstapels VOR der
  Verzweigung neu gemischt (`PyGame.resample_hidden`); alle Abschluesse einer Stellung sehen dieselbe Mischung (gepaart).
- **Ausgang:** Sieg 1 / Gleichstand 0,5 / Niederlage 0 des legenden Spielers, dazu die Margin nach der Endwertung.

## par.3 Warum das zweite Netz

Der Favorit ist das Maximum ueber viele verrauschte Werte, also im Mittel ueberschaetzt, auch ohne jeden Fehler der Art F4. Wuerde
der erwartete Abstand am waehlenden Netz A abgelesen, spraenge diese Auswahl als Scheinbefund heraus. Netz B hat nicht gewaehlt; das
eigene Rauschen von A steckt nicht in seinem Abstand. Was beide Seeds GEMEINSAM falsch sehen, bleibt sichtbar, und genau das meint
F4: beide haben dieselben Abschluesse nie am Ausgang gelernt. Grenze: Rauschen, das beide aus denselben Trainingsdaten teilen, ist
davon nicht getrennt.

## par.4 Messgroessen

- **Fuehrend, D:** (Ausgang R minus Ausgang F) minus (Siegwahrscheinlichkeit R minus F laut Netz B). D > 0 heisst: der nicht
  gewaehlte Abschluss ist besser, als das Netz glaubt. Mittel ueber Stellungen, CI Datei-Bootstrap (1.000 Ziehungen).
- **T minus F:** Mittel von Ausgang und Margin mit CI. Um 0 heisst: Streuung unter fast gleichen Abschluessen kostet nichts.
- **Preis der Streuung:** mittlerer Verlust R minus F in Siegwahrscheinlichkeit und Punkten.
- Berichtet: D mit Netz A statt B (Groesse des Auswahl-Effekts), alles je Runde, Anteil der Stellungen mit T und mit R.

## par.5 Leseregel (Setzung des Koordinators VOR dem Lauf, Schwellen nicht gemessen)

- **F4 BELEGT:** D >= 0,02 mit CI ganz ueber 0, ODER Margin T minus F mit CI ganz ueber 0. Folge: ein Streuungs-Arm fuer das
  g5-Rezept wird entworfen und vorregistriert, nicht direkt eingeschaltet.
- **F4 WIDERLEGT** (nur wenn nicht belegt): obere CI-Grenze von D unter 0,03. Folge: keine Streuung beim Legen, F4 geschlossen.
- **Sonst unentschieden:** keine Streuung in g5, keine weitere Messung ohne Nutzer-Wort.

Was die Messung NICHT sagt: ob ein Netz, das mit gestreuten Abschluessen trainiert, staerker spielt.

## par.6 Umfang und Kosten (nach dem Rauchtest festgelegt, VOR dem Hauptlauf)

**Ziel 2.500 Stellungen mit R, K = 1 Fortsetzung je Abschluss, 100 Sims auf beiden Seiten, 10 Prozesse.** Zeitpunkt: nach der
Abnahme von g4-b01 (Arena Seed 2), nicht neben einer Laufzeit-Messung.

**Rauchtest 2026-12-23** (eigener Auswahl-Seed 777, 3 Dateien, Netz A g4-b01s1, Netz B ersatzweise g3-b31s2, K = 2, 100 Sims;
17 Stellungen gesehen, 13 gespielt, 70 Fortsetzungen; D nicht gelesen, die Stellungen zaehlen nicht zum Hauptlauf):
- Kosten 10,5 s je Fortsetzung und Prozess, GEBREMST (5 Prozesse neben Block-Training und Pruefskript). Einzeln gemessen an einer
  Stellung der Runde 3: 3,2 s bei 100 Sims, 9,7 s bei 400.
- Streuung der Differenz R minus F je Stellung bei K = 2: 0,50 Siege, 13,2 Punkte (n 12).
- 12 von 13 gespielten Stellungen haben ein R, 10 ein T.
- **Warum 100 Sims:** ein Drittel der Kosten; beide Zweige spielen gleich stark, verglichen wird die Differenz. Grenze: der Wert
  eines Abschlusses gilt damit fuer Partien mit 100 Sims, nicht fuer die Erzeugung mit 400.
- **Warum K = 1:** mehr Stellungen sagen je Rechenstunde mehr als mehr Fortsetzungen je Stellung.
- HERLEITUNG: bei K = 1 Streuung rund 0,6 (ANNAHME), SE von D rund 0,012. Ein D von 0,025 waere knapp sichtbar, kleinere nicht.
  Kosten rund 2.700 Stellungen mal 2,7 Fortsetzungen mal 3 bis 10,5 s, geteilt durch 10: 0,6 bis 2,1 h.

**Pruefungen am Bau** (62 Stellungen mit mindestens zwei Abschluessen, 3 Dateien): der Favorit der Sonde ist in 62 von 62 der
S0-Abschluss der Engine (`tiling_s0_compare_batch_json`); 175 von 175 gezogenen Abschluessen liessen sich Schritt fuer Schritt
legen und beenden. In 52 von 62 sind Beutel, Auslage, Chip-Vorrat und Kuppelstapel danach in allen Zweigen gleich; in 10
unterscheiden sich Beutel und Auslage. Deutung (HERLEITUNG, nicht im Code nachgelesen): dort beginnt nach dem Legen sofort die neue
Runde, und die abgelegten Steine aendern den Nachschub. Das ist eine Folge des Abschlusses und schwaecht nur die Paarung.

## par.7 Stand

2026-12-23: vorregistriert, Sonde `tools/probes/tiling_choice_exploration.py` samt Test gebaut, Rauchtest gelaufen. Kein
Engine-Umbau, kein neues Wheel.

2026-12-24: Hauptlauf fertig, Verdikt par.8.

## par.8 Ergebnis (2026-12-24): F4 WIDERLEGT

Artefakt `evaluations/artifacts/tiling_choice_exploration_g4-b01.json`, Rohzeilen daneben (`.rows.jsonl`). 3.414 Stellungen gesehen,
2.738 gespielt (605 mit nur einem Abschluss, 40 mit gerissener Aufzaehlung, 31 ohne passende Alternative), 6.971 Fortsetzungen,
57 Dateien. Einheit: Stellung; CI Datei-Bootstrap 95 %.

| Groesse | n | Mittel | CI |
| --- | --- | --- | --- |
| **D** (R minus F, Ausgang gegen Erwartung von Netz B) | 2.500 | **-0,0098** | -0,0315 bis +0,0124 |
| D mit Netz A statt B | 2.500 | -0,0014 | -0,0234 bis +0,0212 |
| Ausgang R minus F, Sieganteil | 2.500 | -0,0730 | -0,0952 bis -0,0505 |
| Margin R minus F, Punkte | 2.500 | -4,08 | -4,76 bis -3,33 |
| Ausgang T minus F, Sieganteil | 1.733 | -0,0211 | -0,0458 bis +0,0027 |
| **Margin T minus F**, Punkte | 1.733 | **-0,99** | -1,67 bis -0,26 |

**Regel par.5:** nicht belegt (D unter 0,02, Margin T minus F nicht ueber 0); obere CI-Grenze von D 0,0124 unter 0,03, also
WIDERLEGT. Folge wie registriert: **keine Streuung beim Legen, F4 geschlossen.** D und Margin T minus F aus den Rohzeilen mit
eigenem Skript und Cluster-SE statt Bootstrap nachgerechnet: -0,0098 (SE 0,0109) und -0,99 (SE 0,37).

- **Preis einer Streuung:** 4,08 Punkte und 7,3 Prozentpunkte Siegchance je gestreuter Entscheidung (R); selbst unter fast gleichen
  Abschluessen (T) 0,99 Punkte.
- **Je Runde** (D, Runde 1 / 2 / 3 / 4; n 248 / 738 / 768 / 746): -0,028 / -0,019 / -0,006 / +0,001. Jedes CI schliesst 0 ein; in
  Runde 1 reicht es von -0,114 bis +0,054, dort allein waere nichts entschieden.
- **Haeufigkeit:** 2.500 von 2.738 gespielten Stellungen haben ein R, 1.733 ein T.
- **Grenzen:** 100 Sims, ein Netz (g4-b01s1), Stellungen des Erzeugers g3-b31. Abschluesse mit mehr als 0,15 Abstand sind nicht
  geprueft. Was beide Seeds gemeinsam falsch sehen UND was der Ausgang bei 100 Sims nicht zeigt, bleibt unsichtbar.
- **Laufzeit:** 38,1 Prozess-Stunden (Summe der Stellungszeiten), GEBREMST (Training daneben). Der Lauf war unterbrochen: erst 10,
  dann 4 Prozesse. `laufzeit.wanduhr_s` im Artefakt (6.068 s) und `s_je_partie` umfassen nur den zweiten Abschnitt und taugen nicht
  als Planungsgroesse.
