<!-- STATUS: ENTSCHIEDEN | Frage: Hat das Netz vor dem Training von g2-b01 einen Defekt in Eingaengen, Zielen oder Kodierer, und ueberschaetzt g2-b01 die eigene Lage in Runde 5 bei vielen offenen Plattenkriterien weniger als der Erzeuger? | Beleg: kein Defekt, kein Korrektur-Umbau vor g2-b01 noetig (par.5c); Abnahme-Regel Zelle R5 x Ego 10+ in beiden Seeds verbessert (par.9a). -->
# Netz-Audit vor g2-b01 und Abnahme-Regel Zelle R5 x Ego 10+

Ausgelagert am 2026-12-04 aus `PREREG_entity_g2_window.md` par.5c und par.9 (Abnahme-Regel Zelle R5 x Ego 10+) (Nutzer: *"die stammdatei ist viel zu gross"*); der Text ist woertlich verschoben, angepasst sind nur
Ueberschriften und Querverweise. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen
`PREREG_entity_search_generations.md`; Verweise auf Absaetze, die im Fenster geblieben sind, lauten "g2-Fenster
par.X" (`PREREG_entity_g2_window.md`). Die Absatznummern sind die des Fensters, damit bestehende Verweise gueltig bleiben. Die Abnahme-Regel stand in par.9 und heisst hier par.9a.

## par.5c Netz-Audit vor dem Training von g2-b01 (gelaufen 2026-12-03, Nutzer: *"Erst Audit"*)

Pruefkanaele 1-4 der Stammdatei (`PREREG_entity_search_generations.md` Abschnitt "Pruefkanaele", Fahrplan Nr. 9),
VOR dem Start von g2-b01. Pruefung 5 (Wirkungs-Inventur) gehoert zum ersten Checkpoint nach einem Korrektur-Umbau und
entfaellt hier. **Verdikt: kein Defekt in Eingaengen, Zielen oder Kodierer; kein Korrektur-Umbau vor g2-b01 noetig.**
Zwei Restbefunde des Wertkopfs (Punkt 2) sind Kalibrierung, keine Bauform-Fehler.

1. **Eingangs-Inventur** auf dem Trainings-Monolithen von g2-b01 (`.cache_d8f5cca700e7.h5`; Stichprobe 200.000 von
   4.916.099 Zustaenden, Seed 0; Einheit Rohwert nach Normierung; Artefakt `input_range_survey_g2_b01_train.json`,
   40,3 s). Bild wie auf dem g1-Cache (Stammdatei, ERGEBNIS (1)): Punktestaende 0 bis 0,86/0,92 mit p99 0,52/0,54,
   Buchung genau [-0,12; 0] (Std 0,024, 52 bzw. 54 % ungleich 0), Ebenen-Kanaele 77/78 unnormiert (0-6, Std 1,19;
   0-3, Std 0,65). Flags: 420 binaer, 22 konstant (g1: 23), 32 klein (ueberwiegend duenn besetzt, nicht klein
   skaliert), keine Spalte gross. Nichts Neues gegenueber dem bekannten Skalen-Befund (Buchung `/12`, Kanaele 77/78);
   der Umbau bleibt der Arm g2-b13.
2. **Residuen-Report** des Erzeugers g1-b58 (Pruefhaelfte des Tessa-Val-Satzes, n 151.358 Zustaende aus 75 Dateien,
   Einheit u bzw. Wahrscheinlichkeit, Datei-Bootstrap 1.000; Artefakt `value_residual_report_g1-b58.json`, 79 s).
   Gesamt ohne Bias: err_u +0,0009 [-0,0011; +0,0029], err_p -0,0000 [-0,0024; +0,0023]. Auffaellig nach der Regel
   (KI ganz auf einer Seite, n >= 500), bei rund 30 Randgruppen je Fehlergroesse: **Runde 5** err_u +0,0132
   [+0,0104; +0,0158], err_p +0,0139 [+0,0108; +0,0171] (n 24.440; der Wertkopf ueberschaetzt die eigene Lage in der
   letzten Runde, robust); Gegner mit 3 Strafsteinen err_u +0,037 [+0,011; +0,063] (n 3.366, KI breit); Runden 1-4
   und "Startspielerstein an der Fabrik" mit Betraegen unter 0,006. **Offene Plattenkriterien** (nachgetragen 2026-12-03,
   Nutzer: unscharf statt Abstand zu einem Hoechstwert, die Raster-Maxima des Werkzeugs sind verworfen): Zahl der
   begonnenen, nicht abgeschlossenen Einheiten der drei aktiven Platten (Reihe/Spalte/Diagonale 1-5 von 6,
   Wildfelder teilweise, Rand 1-19 von 20, Eckplatte 1-3 von 4, leeres Spezialfeld, Reihe mit 1-4 Farben und nicht
   voll; `value_residual_report.py` `open_units`), Gruppen 0 bis 10 (10 = 10 und mehr), Ego und Gegner, Lauf auf der
   CPU (100 s; alle anderen Gruppen zahlengleich zum GPU-Lauf). Kein Verlauf ueber die Gruppen, die Mittel springen im
   Vorzeichen; auffaellig sind 7 von 44 Tests (zufaellig erwartet rund 2). Das einzige gerichtete Muster ist
   gespiegelt: **10 und mehr offene Einheiten beim Ego** err_u +0,015 [+0,005; +0,026], err_p +0,018 (n 27.270),
   **beim Gegner** err_u -0,015 [-0,025; -0,004], err_p -0,017 (n 27.766). Lesart (HERLEITUNG, ungeprueft): das Netz
   rechnet offenes Plattenpotenzial hoeher an, als es sich bis zum Ende einloest; vermutlich mit Runde 5 verflochten.
   **Kreuztabelle Runde x offene Einheiten** (Nutzer 2026-12-03: *"mach die kreuztabelle"*; Schalter
   `--cross-round-open`, Artefakt `value_residual_report_g1-b58_cross.json`, CPU 99 s; 246 Tests mit n >= 500, rund
   12 zufaellig auffaellig erwartet): die beiden gespiegelten Randbefunde sind KEIN gemeinsamer Mechanismus.
   (a) Ego 10 und mehr offen ist ein Runde-5-Effekt: R5/10+ err_u +0,027 (n rund 10.000, auffaellig), in R3 +0,011
   und R4 +0,006 nicht auffaellig; die uebrigen R5-Zellen liegen zwischen -0,011 und +0,009. Damit traegt diese eine
   Zelle (rund 40 % der R5-Zustaende) fast den ganzen R5-Befund (gewichtet rund +0,011 von +0,013): **der Wertkopf
   ueberschaetzt die eigene Lage in Runde 5, wenn noch viele Plattenkriterien offen sind**, also offenes Potenzial,
   das sich in der letzten Runde nicht mehr einloest. (b) Gegner 10 und mehr offen ist ein Mittelspiel-Effekt: R3/10+
   -0,038 und R4/10+ -0,017 (beide auffaellig), R5/10+ -0,001. Die restlichen auffaelligen Zellen sind klein besetzt
   (500 bis 1.500 Zustaende) und ohne Verlauf, im Rahmen der Mehrfachtests. Folge fuer die Abnahme von g2-b01 (statt
   nur U-Brier R5): die Zelle R5 x Ego 10+ gegen g1-b58 (Regel registriert 2026-12-03, par.9a). Lesart
   (HERLEITUNG): der R5-Befund ist eine Kalibrierfrage des Wertkopfs, Kandidat fuer die Abnahme von g2-b01 (U-Brier R5
   gegen g1-b58).
3. **Zielpruefungen Z1-Z3** auf 200 Partien des g2-Fensters (38.566 Records; Artefakt
   `target_audit_window_entity_g2.json`, 195 s). Z1 (M*, `wdl_outcome`, Gleichstand) und Z2 (`m_now` mit und ohne
   Buchung, Abrechnung gegen die Engine): **0 Abweichungen**. Z3: `policy_target_valid` ueberall wie im Rezept; alle
   20.795 gelisteten Abweichungen sind `Z3.pol_w_value_only` (Policy-Gewicht des Laders auf Mehrfach-Zuegen der
   Value-only-Klassen). Das ist die bekannte Wirkung von `MOSAIC_IGNORE_POLICY_TARGET_VALID=1` (Rezept) und im
   Monolithen neutralisiert, weil alle Value-only-Klassen Nicht-Traeger sind (Traeger-Maske, 2.000 von 2.560
   Bloecken). Werkzeug-Korrektur dazu: `target_audit.py` uebernimmt `MOSAIC_CARRIER_MANIFEST` nicht mehr aus dem
   Trainingsrezept (keine Zieldefinition), statt abzubrechen.
4. **Perspektiv-Test des Kodierers** (`engine/src/perspective_invariance.rs`, Rust-Test, gruen): 200 Stellungen aus
   20 Zufallspartien; nach Tausch der Spielerbretter und aller am Spielerindex haengenden Felder (Liste im Modulkopf)
   sind Flachvektor (888), Ebenen und Buchungswerte BITGLEICH. Gegenprobe (nur Bretter getauscht, `current_player`
   stehen gelassen): mindestens 190 von 200 Vektoren aendern sich, der Test besteht also nicht trivial.

## par.9a Abnahme-Regel Zelle R5 x Ego 10+ (aus g2-Fenster par.9)

**Abnahme-Regel Zelle R5 x Ego 10+ (registriert 2026-12-03 VOR der Messung, Nutzer: *"registriere die zelle r5 x
ego10+ als regel"*; Herkunft par.5c Punkt 2, Kreuztabelle).**

- **Frage:** ueberschaetzt der Wertkopf von g2-b01 die eigene Lage in Runde 5 bei vielen offenen Plattenkriterien
  weniger als der Erzeuger? Referenz g1-b58 in dieser Zelle: err_u +0,0266 [+0,0195; +0,0342], err_p +0,0306
  [+0,0199; +0,0417], n 10.811 Zustaende (`value_residual_report_g1-b58_cross.json`, `result/round_x_open_ego/R5/10`).
- **Netze:** g2-b01s1 und g2-b01s2, je der Stand nach A1. Runde 5 liest den Hauptausgang, den A1 nicht veraendert
  (par.10.36 der Wertziel-Prereg), die Zelle ist fuer `_p` und den Stand nach A1 also dieselbe (HERLEITUNG; die
  Messung prueft es mit, indem sie fuer s1 beide Staende auswertet).
- **Grundmenge und Einheit:** Pruefhaelfte des Tessa-Val-Satzes (75 von 150 Dateien, `file_halves`, Seed 20261201),
  Zustaende der Runde 5 mit 10 und mehr offenen Einheiten beim Spieler am Zug (`open_units`, Definition par.5c
  Punkt 2), dieselben Zustaende fuer beide Netze (die Gruppierung haengt nur an den Merkmalen, nicht am Netz);
  Einheit u fuer err_u = E[u] minus u_real, Wahrscheinlichkeit fuer err_p.
- **Messgroesse:** gepaarte Differenz D = err_u(g2-b01sN) minus err_u(g1-b58) in der Zelle, Datei-Bootstrap 1.000
  Ziehungen, Seed 20261201, Block = Val-Datei. Werkzeug (gebaut 2026-12-03, vor der Messung):
  `python -X utf8 -u tools/probes/value_residual_report.py --net g2-b01sN --cross-round-open --paired-against g1-b58`;
  dieselben Bootstrap-Ziehungen fuer beide Netze, Abbruch, wenn die Zeilenzahl je Datei und Gruppe abweicht (dann
  waere es nicht gepaart). Artefakt `value_residual_report_g2-b01sN_vs_g1-b58_cross.json`, Feld `rule_cell`. Der
  Teil von g1-b58 wird wiederverwendet (`value_residual_report_parts/g1-b58_cross.json`).
- **Verdikt je Arm (beide Seeds):** *verbessert*, wenn in BEIDEN Seeds die 95-%-KI von D ganz unter 0 liegt UND
  err_u(g2-b01sN) nicht unter -0,0266 faellt (kein Ueberschiessen ueber 0 hinaus um mehr als den Referenzbetrag);
  *verschlechtert*, wenn in mindestens einem Seed die KI von D ganz ueber 0 liegt; sonst *unveraendert*.
- **Mitberichtet, nicht Teil des Verdikts:** D fuer err_p; err_u ueber ganz Runde 5; die Gegenzelle R5 x Gegner 10+;
  die Mittelspiel-Zellen R3/R4 x Gegner 10+ (par.5c (b)); n je Zelle.
- **Folge:** Teil der Abnahme, nicht des Tors; ueber die Uebernahme entscheidet das Tor. Bei *unveraendert* oder
  *verschlechtert* bleibt die R5-Kalibrierung ein offener Befund fuer den naechsten Korrektur-Umbau (EIN Umbau,
  skill `mosaic-generation-turnover` Schritt 8), keine Einzel-Reparatur.
- **ERGEBNIS (2026-12-03): *verbessert*.** Artefakte `value_residual_report_g2-b01s{1,2}_vs_g1-b58_cross.json`, Feld
  `rule_cell`; Zellen-n 10.811 Zustaende, Grundmenge Tessa-Val-Satz (150 Dateien, 151.358 Zeilen), Einheit err_u in
  U-Einheiten je Zustand; Paarungspruefung ohne Abbruch. D (g2 minus g1-b58): s1 -0,0113 [-0,0153; -0,0071],
  s2 -0,0254 [-0,0289; -0,0220], beide KI ganz unter 0; err_u(g2) s1 +0,0153, s2 +0,0012, also nicht unter
  -0,0266 (kein Ueberschiessen). err_p: s1 -0,0123 [-0,0171; -0,0076], s2 -0,0269 [-0,0311; -0,0230].
  Kontrolle der Herleitung oben: `g2-b01s1_p` (vor A1) liefert in der Zelle exakt dieselben Werte wie `g2-b01s1`,
  A1 beruehrt Runde 5 also nicht. Mitberichtet (err_u, D mit KI, g2 / g1-b58): ganz Runde 5 (n 24.440) s1 -0,0077
  [-0,0108; -0,0044] (0,0055 / 0,0131), s2 -0,0233 [-0,0258; -0,0211] (-0,0101 / 0,0131); Gegenzelle R5 x Gegner 10+
  (n 10.744) s1 -0,0022 [-0,0064; +0,0020], s2 -0,0197 [-0,0229; -0,0163] (-0,0207 / -0,0010, also in s2 vom
  Betrag her schlechter); R3 x Gegner 10+ (n 4.450) s1 +0,0195, s2 +0,0128, beide KI ueber 0 (-0,018 bzw. -0,025
  gegen -0,0375, vom Betrag her besser); R4 x Gegner 10+ (n 12.221) ohne Befund. **Nebenbefund, nicht Teil der
  Regel:** R3 x Ego 10+ (n 4.186) wird in beiden Seeds schlechter, D s1 +0,0174 [+0,0103; +0,0244], s2 +0,0135
  [+0,0077; +0,0195] (err_u g2 0,0286 / 0,0248 gegen 0,0112): die Ueberschaetzung bei vielen offenen eigenen
  Kriterien wandert aus Runde 5 teilweise nach Runde 3. Laufzeit je Netz 15-16 s fuer den Teil (CPU, neben dem
  GPU-Training der Dosispruefung, also GEBREMST), Aufruf 23-30 s.

