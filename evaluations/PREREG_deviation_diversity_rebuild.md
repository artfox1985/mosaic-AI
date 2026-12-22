<!-- STATUS: OFFEN | Frage: Wie wird Weg C zum Vielfalt-Arm umgebaut, so dass keine Abweichung mehr auf eine Zweierwahl faellt, ohne dass sich sonst an der Erzeugung etwas aendert? | Beleg: vorregistriert 2026-12-22, nichts gebaut; Anlass rund 25 % Zweierwahlen unter 10.882 Weg-C-Stellen (PREREG_search_prior_divergence_map.md par.7b); Bauform par.3, Abnahme par.5, Leseregel par.6. -->
<!-- OFFEN: Bauform-Entscheide aus par.7 (wartet auf Nutzer); Knopf bauen samt Tests und Registry-Eintrag (par.3, par.4); Abnahme am eigenen Chunk (par.5); Anker-Invarianz nach dem Wheel-Bau (par.4); Aufnahme ins g5-Rezept nur, wenn Weg C den Kontrast besteht (par.2) -->
# Weg C als Vielfalt-Arm: Umbau mit Neuziehen an Zweierwahlen

## par.1 Auftrag und Bezug

Nutzer 2026-12-22: *"umgebauter weg c für vielfalt"*, und zur Frage der Zweierwahlen *"wenn sie sich doch stellt, neu
ziehen"* (Wortlaut und Rollenverteilung: `PREREG_entity_deviation_excursion_benefit.md` par.10.7). Der Ausflug bleibt
der Arm fuer die Diskrepanz von Suche und Prior; Weg C soll Stellungen erzeugen, die das Netz im eigenen Spiel nicht
sieht, und darf dafuer Punkte kosten.

Diese Prereg regelt NUR die Bauform und ihre Abnahme. Ob Weg C ueberhaupt nuetzt, entscheiden der Trainings-Kontrast
(`PREREG_entity_deviation_excursion_benefit.md` par.10.6) und die Robustheits-Messung (dort par.10.8).

## par.2 Ausgangslage (geprueft im Code 2026-12-22)

- **Stelle:** `deviation_site` (`engine/src/self_play/deviate.rs:216-230`) zieht vor der Partie aus dem Seed die
  Runde (`DEVIATE_ROUND_MASS`, `:118`) und den 1-basierten Index in der Runde geometrisch (`DEVIATE_DECAY`, `:135`).
  Die Spielschleife weicht ab, wenn `(Runde, round_move_index)` getroffen ist (`game_loop.rs:392`).
- **Zugwahl:** `deviation_best_action` (`deviate.rs:297-341`) schliesst den Suchzug aus, zieht bis zu
  `deviate_candidates()` = 6 Kandidaten gleichverteilt und spielt den mit der besten Netzbewertung des
  Folgezustands. Am Wuerfel-Knoten waehlt sie aus der zusammengefassten Liste (`game_loop.rs:416-429`). Die Zahl der
  Alternativen ist `pool_len` (`game_loop.rs:430-431`).
- **Dieselbe Zugwahl nutzt der Ausflug** (`game_loop.rs:386-391`, Kommentar `deviate.rs:352-357`). Ein Umbau der
  Zugwahl wuerde den Diskrepanz-Arm mit veraendern; deshalb bleibt sie hier unberuehrt (par.3).
- **Befund, der den Umbau ausloest:** 25,9 % [25,1; 26,7] der 10.882 Weg-C-Stellen der Klasse policy und 25,0 %
  [23,0; 26,9] der 1.975 der Klasse dice haben genau eine Alternative; 85,6 % davon (policy) sind die Mondwahl
  `choose_moon_top`, 12,5 % die Zweierwahl Aufhoeren/Weiterziehen am Kuppelstapel
  (`PREREG_search_prior_divergence_map.md` par.7b, Vollzaehlung g4-Korpus Seed 1). Dort laeuft die Kandidatenwahl
  leer; die Abweichung ist die Gegenwahl einer Zweierentscheidung.
- **Kosten heute:** 40 % der Abweichungen treffen unbesuchte Zuege (-4,10 Punkte), besuchte kosten -1,98
  (`PREREG_entity_deviation_excursion_benefit.md` par.10.4b, Diag-2).

## par.3 Bauform

**Ein Knopf, eine Regel: Neuziehen der Stelle, wenn sie zu wenig Auswahl hat.**

- Knopf `MOSAIC_DEVIATE_MIN_LEGAL` (ganzzahlig, Default 0 = aus, Wert im Rezept 3). Bedeutung: eine Weg-C-Stelle
  braucht mindestens so viele Optionen einschliesslich des Suchzugs, also `pool_len + 1 >= MIN_LEGAL`.
  Gezaehlt wird `pool_len` aus `game_loop.rs:430`, damit die Wuerfel-Zusammenfassung gleich behandelt wird wie in
  der Zugwahl.
- **Neuziehen:** ist an der getroffenen Stelle `pool_len + 1 < MIN_LEGAL`, wird dort NICHT abgewichen; der neue
  Index in derselben Runde ist `aktueller Index + Y` mit `Y` geometrisch auf {1, 2, ...} mit derselben Rate
  `DEVIATE_DECAY[Runde]`. Wegen der Gedaechtnislosigkeit der geometrischen Verteilung ist das genau die Ziehung des
  Bestands, bedingt auf "Index groesser als der verworfene" (HERLEITUNG). Es wird wiederholt, bis eine Stelle
  genug Auswahl hat oder die Runde endet; endet sie, weicht die Partie nicht ab (wie heute bei einem Index hinter dem
  Rundenende).
- **Zufallsstrom:** eigener Strom aus dem Seed, `derive_search_seed(game_seed ^ DEVIATE_REDRAW_DISTINGUISHER, k)`
  mit dem Zaehler `k` = Nummer des Neuziehens (1, 2, ...). Partie-RNG, Suchstrom und der Strom der Zugwahl
  (`DEVIATE_SEED_DISTINGUISHER`, Zaehler `move_number`) bleiben unberuehrt. Folge: in jeder Partie, deren erste
  Stelle genug Auswahl hat, ist die Partie mit Knopf 3 bitgleich zur Partie mit Knopf 0 (Abnahme par.5 Nr. 2).
- **Unveraendert:** Rundenmasse und Zerfall, die Zugwahl (`deviation_best_action`, 6 Kandidaten, Suchzug
  ausgeschlossen), der Ausflug, die Record-Felder. Das Record-Feld `deviation` (`source`, `move`, `round`,
  `index`, `player`, `rel`; `engine/src/self_play/excursion.rs:219-233`, auf jedem Record der Partie,
  `game_loop.rs:1103-1104`) traegt die TATSAECHLICHE Stelle; neu ist `deviation.redraws` (Zahl der Neuziehungen, fehlt bei 0, Record sonst
  byte-gleich). UNGEPRUEFT: ob ein Python-Leser an einem unbekannten Schluessel in `deviation` scheitert
  (`tools/tests/test_g2_record_fields_tolerated.py` pruefen).

**Bewusst NICHT in dieser Bauform** (je eigener Faktor, wenn ueberhaupt):
- eine andere Zugwahl fuer mehr Vielfalt (z.B. reiner Zufall statt Bestbewertung, oder eine Kostenkappe gegen
  unbesuchte Zuege). Sie wuerde den Ausflug mit aendern oder eine zweite Zugwahl brauchen.
- mehrere Abweichungen je Partie.

## par.4 Bau (Regeln aus CLAUDE.md)

- Logik in `engine/src/self_play/deviate.rs` (eigene reine Funktion `redraw_index`, isoliert testbar); in
  `game_loop.rs` nur der Aufruf an der Einsatzstelle (Abschnitt "Ausfuehrungsdateien wachsen nicht mit jedem Arm").
- Tests: (a) `redraw_index` ist deterministisch je Seed und Zaehler und liefert immer einen groesseren Index;
  (b) Knopf 0: keine Zusatz-Zufallszahl, Partie bitgleich zum Bestand; (c) Knopf 3 an einer Stelle mit genug Auswahl:
  Partie bitgleich zu Knopf 0; (d) Knopf 3 an einer Zweierwahl: keine Abweichung dort, Stelle spaeter in derselben
  Runde oder keine; (e) Wuerfel-Knoten: gezaehlt wird die zusammengefasste Liste.
- Registry-Eintrag in `engine/src/knob_registry.rs` und `docs/knobs.md`.
- Nach dem Wheel-Bau: Anker-Invarianz (`/mosaic-anchor-invariance`); erwartet GRUEN, weil der Anker kein Weg C
  spielt (HERLEITUNG). `cargo test --release --no-run` vor dem Push (Beispiele und Benches).

## par.5 Abnahme (vor jeder Aufnahme in ein Rezept)

Eigener kleiner Chunk: 200 Partien der Klasse policy mit dem Erzeuger der naechsten Generation, einmal Knopf 0 und
einmal Knopf 3, gleiche Seeds. Messgroessen (Einheit: Partien bzw. Weg-C-Stellen, Grundmenge der Chunk):
1. Anteil Stellen mit `pool_len + 1 < 3` bei Knopf 3: muss 0 sein (Zaehlung mit
   `tools/probes/wegc_forced_site_count.py`, Record-Laenge `valid_actions`; an Wuerfel-Knoten zusaetzlich gegen
   `pool_len` aus der `[deviate]`-Zeile pruefen, weil `valid_actions` dort die unzusammengefasste Liste ist).
2. Bitgleichheit: jede Partie, deren erste Stelle bei Knopf 0 genug Auswahl hatte, ist bei Knopf 3 Record fuer
   Record gleich. Erwartet rund 74 % der Partien (HERLEITUNG aus par.2); jede Abweichung ist ein Baufehler.
3. Partien ohne Abweichung: Anteil bei Knopf 3 gegen Knopf 0 (heute 118 von 11.000, par.7b der Kartierung).
   Beschreibend.
4. Verteilung der Stellen nach Runde und Index bei Knopf 3 gegen Knopf 0. Beschreibend.
5. Kosten je Partie (Margin der abweichenden Seite gegen den Bestand nach Diag-2-Bauform), beschreibend: der
   Nutzer laesst Kosten zu.
6. Index-Abnahme der Kartierungssonde (`search_prior_divergence_map.annotate_games`) bleibt fehlerfrei, das Feld
   `redraws` stoert keinen Leser.

## par.6 Leseregel der Abnahme

- Nr. 1 gleich 0 UND Nr. 2 ohne Ausnahme UND Nr. 6 fehlerfrei: Bauform abgenommen.
- Sonst: Baufehler, zurueck an den Bau; kein Rezept.
- Nr. 3 bis 5 werden berichtet und entscheiden nichts. Ausnahme: steigt der Anteil der Partien ohne Abweichung
  ueber 10 %, geht das als Befund an den Nutzer (die Rundenmasse waere dann faktisch verschoben).
- Aufnahme ins Rezept einer Generation (g5 oder spaeter) nur, wenn Weg C den Trainings-Kontrast besteht
  (`PREREG_entity_deviation_excursion_benefit.md` par.10.6, Ausgang "Weg C bleibt"); faellt Weg C, wird der Knopf
  nach der Regel "Rueckbau gehoert zum Verdikt" wieder entfernt.

## par.7 Offene Bauform-Entscheide (wartet auf Nutzer)

1. **Nur Neuziehen (Vorschlag), oder zusaetzlich eine andere Zugwahl fuer Weg C?** Vorschlag: nur Neuziehen. Die
   Zugwahl teilt Weg C mit dem Ausflug; eine eigene Zugwahl fuer Weg C waere ein zweiter Faktor, dessen Wirkung vom
   ersten nicht zu trennen ist.
2. **Schwelle 3 (Vorschlag) oder hoeher?** 3 heisst "mindestens zwei Alternativen". Bei 6 Kandidaten laege die
   Schwelle fuer eine volle Kandidatenwahl bei 7; das wuerde viel mehr Stellen verschieben (11,9 % der Stellen haben
   heute 2 bis 5 Kandidaten, par.7b der Kartierung).
3. **Bauzeitpunkt:** jetzt bauen und abnehmen (der Knopf ist aus, die Erzeugung bleibt bitgleich), oder erst nach dem
   Trainings-Kontrast. Vorschlag: nach dem Kontrast, weil der Knopf ohne Aufnahme ins Rezept keinen Nutzer hat
   (CLAUDE.md "Infrastruktur bewerten": benannter Nutzniesser).

## par.8 Stand

2026-12-22: vorregistriert, nichts gebaut.
