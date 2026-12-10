---
name: mosaic-generation-gap-report
description: Lagebericht je Generation auf dem Weg zum Ziel Elo 2000 (feste Marke, Leitersegment 2). Nutze das einmal je Generation, nachdem ihre Abnahme-Arenen ausgewertet sind und BEVOR die Aeste der naechsten Generation festgelegt werden, oder wenn der Nutzer fragt "wie kommen wir auf 2000", "wo stehen wir gegen Tessa", "was ist der naechste Hebel". Deckt ab - Abstand zu Tessa und zu 2000, Zerlegung des Rueckstands nach Runde und den sechs Kennzahlen, Hebel nach Beleg sortiert, Skalierungsprognose als Herleitung, teilfaktorieller Versuchsplan mit hoechstens 16 Laeufen und Mindestaufloesung IV, Pruefung nur ueber die gepaarte Arena.
---

# Lagebericht je Generation: Abstand zu 2000 und naechster Hebel

Wortlaut der Regeln: `CLAUDE.md` (Regel 0, Zusatz 2 zu n/Grundmenge/Einheit, Standard-Kennzahlen,
Rueckwaerts-Pruefung, Gedankenstrich-Regel, kein Push-/Commit-Stand in Dokumenten). Diese Datei ist der Ablauf.
Herkunft: Bestandsaufnahme vom 2026-12-09, `tools/chains/entity_path_to_2000_report.md`.

## Wann

- Einmal je Generation, nach den Abnahme-Arenen, VOR dem Festlegen der Aeste der naechsten Generation
  (vor `/mosaic-generation-turnover`, damit der Versuchsplan in die neue Generations-Prereg wandert).
- Auf Nachfrage des Nutzers zum Stand gegen Tessa oder 2000.
- Reine Lese- und Auswertearbeit. Keine Messung starten; fehlt eine Messung, wird sie BENANNT, nicht gefahren.

## Vorher zusammentragen (fehlt eines, im Bericht sagen, nicht schaetzen)

1. **Tessa-Marke des besten Stands** der Generation: gepaarte Arena gegen `tessa_live`, Margin-KI auf
   Blockebene, Block-z, n Partien (`evaluations/artifacts/paired_*_vs_tessa_live_*.json`). Fehlt sie: das ist
   Befund Nr. 1, mit der Kette, die sie erzeugt.
2. **Laufzeiten** der Generation aus den `laufzeit`-Bloecken bzw. `docs/measured_runtimes.md` (Self-Play,
   Training je Epoche, Arena je Arm).
3. **Offene Nutzer-Entscheide** aus `evaluations/STATUS.md` Abschnitt 0 und den Koepfen der Generations-Preregs.

## Ablauf

1. **Abstand.** Elo des Champions (`evaluations/STATUS.md` Abschnitt 2) und Abstand zu 2000 in Leiter-Elo. Margin
   des besten Entity-Stands gegen Tessa mit n, Grundmenge, Einheit. Elo oberhalb von ~1700 kommt aus der Kette
   der Promotions-Kanten (Anker-Kante gesaettigt); KI nennen.
2. **Zerlegung.** Rueckstand bzw. Vorsprung gegen Tessa nach Runde (R1-R5) und nach den sechs Standard-Kennzahlen
   (Reihen, Spalten, Strafleiste, Punkte je Wertungsplatte, eigene Punkte, Margin). Die drei groessten Posten mit
   Zahl und Fundstelle. Werkzeuge: `tools/analyze_game_log.py`, `tools/plate_points_from_arena.py`,
   `tools/probes/towers_arena_block_summary.py`.
3. **Hebel.** Offene Hebel aus den Entity-Preregs den Posten zuordnen, getrennt in drei Klassen:
   "im Spiel belegt" (Arena, Zahl), "nur offline" (Brier um 0,001 ist arena-blind, erst ab rund 0,006 tragfaehig,
   `PREREG_entity_value_metric_validation.md` par.8.4), "ungemessen". Nicht vorschlagen: Netzgroesse (Nutzer
   2026-12-09, `PREREG_entity_capacity_probe.md`).
4. **Prognose (HERLEITUNG).** Kurve Staerke gegen Datenmenge aus der Dosiskurve (`PREREG_entity_g2_dose_curve.md`
   bzw. Nachfolger) und den Generationsschritten (Margin gegen den Vorgaenger). Aussage: reicht die Schleife in
   Richtung 2000, und in wie vielen Generationen, mit Spannweite. Immer als Herleitung markiert.
5. **Versuchsplan der naechsten Generation.** Budget hoechstens 16 Laeufe, Mindestaufloesung IV, bis zu 8
   Faktoren (Nutzer 2026-12-10). Vorher nur die HOECHSTZAHL der Faktoren festlegen; sie bestimmt die Laufzahl:
   - 1 bis 3 Faktoren: vollstaendig, 2 / 4 / 8 Laeufe; 4 Faktoren: 8 Laeufe, Aufloesung IV; 5 Faktoren: 16
     Laeufe, Aufloesung V; 6 bis 8 Faktoren: 16 Laeufe, Aufloesung IV. Aufloesung III ist ausgeschlossen.
   - **Ein Lauf ist eine Zelle des Plans mit 2 Seeds** (Nutzer 2026-12-10), nicht ein einzelnes Training: ein
     Plan mit 8 Laeufen hat 8 Zellen und 16 Trainings bzw. 16 Arenen-Paare.
   - Genauigkeit eines Haupteffekts: halbe gegen halbe Laufzahl (8 gegen 8 bei 16 Laeufen).
   - Mehr als 8 Faktoren: auswaehlen, der Rest geht in die naechste Generation.
   - Fallzahl: welcher Effekt bei welchem n sichtbar ist. Planungsgroessen: Block-SD rund 5,7 Punkte je Partie
     (Block = 5 Paare), Seed-Streuung tau rund 0,6 (k = 10, nicht signifikant; neu messen mit
     `tools/probes/arena_seed_variance.py`).
   - Trainingshebel vor der Erzeugung festlegen; Suchknoepfe (W, U, Huelle, Stauchung) als eigener Plan auf
     einem fertigen Netz.
   - Ueberzaehlige Kandidaten gehen in die naechste Generation, nicht als Zusatzarm.
6. **Rueckblick.** Was aus dem letzten Bericht widerlegt oder bestaetigt wurde (Prognose gegen Ergebnis).

## Ausgabe

- Bericht unter `tools/chains/entity_gap_report_<generation>.md`, KEINE Prereg. Der Versuchsplan wird erst durch
  `/mosaic-prereg` in der Generations-Prereg verbindlich.
- Jede Aussage geprueft (Fundstelle `datei:zeile` oder par.) oder als ungeprueft / Herleitung markiert. Agenten-
  Befunde sind Behauptungen: tragende Zahlen selbst nachlesen.
- Veraltete Stellen, die beim Lesen auffallen, als Liste am Ende (nachziehen nach der STATUS-Pflegeregel).
- Fuer die Durchsicht vieler Preregs: Subagenten je Themenblock (Opus, Aufwand mittel), nur lesend.

## Pruefung

Ob ein Bericht trug, entscheidet nur die naechste gepaarte Arena gegen Tessa (Regel "eingeholt",
`PREREG_entity_search_generations.md` par.7), nicht die Plausibilitaet des Berichts.
