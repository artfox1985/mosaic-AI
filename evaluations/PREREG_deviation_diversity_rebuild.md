<!-- STATUS: OFFEN | Frage: Wie wird Weg C zum Vielfalt-Arm umgebaut (Neuziehen an Zweierwahlen, Abweichzug aus dem Prior mit KataGo-Temperatur statt Bestwert), und erzeugt der Umbau messbar fremdere Stellungen? | Beleg: vorregistriert 2026-12-22, umgestellt 2026-12-23 (Nutzer "Ja, Prereg so umstellen"), nichts gebaut; Bauform par.3, Abnahme par.5, Leseregel par.6. -->
<!-- OFFEN: Restentscheide aus par.7 (wartet auf Nutzer); Knoepfe bauen samt Tests und Registry-Eintrag (par.3, par.4); Abnahme am eigenen Chunk (par.5); Anker-Invarianz nach dem Wheel-Bau (par.4); Aufnahme ins Rezept nur, wenn Weg C den Kontrast besteht (par.6) -->
# Weg C als Vielfalt-Arm: Neuziehen an Zweierwahlen und Abweichzug aus dem Prior

## par.1 Auftrag und Bezug

Nutzer 2026-12-22: *"umgebauter weg c für vielfalt"*, zu den Zweierwahlen *"wenn sie sich doch stellt, neu ziehen"*
(Rollenverteilung: `PREREG_entity_deviation_excursion_benefit.md` par.10.7). Der Ausflug bleibt der Arm fuer die
Diskrepanz von Suche und Prior; Weg C soll Stellungen erzeugen, die das Netz im eigenen Spiel nicht erreicht, und
darf dafuer Punkte kosten.

Nutzer 2026-12-23 zur Frage, ob die Stellen- und Zugwahl fachlich so sinnvoll sind: KataGo nachlesen, dann *"Ja,
Prereg so umstellen"*, also: eigene Zugwahl fuer Weg C und ein Vielfaltsmass in der Abnahme (par.2b, par.3).

Ob die heutige Vielfalt ueberhaupt zu wenig ist, misst vorab `PREREG_foreign_position_baseline.md` (Basislinie
auf g3-b31, 2026-12-23). Ergebnis 2026-12-24 (dort par.7): kein Problem gezeigt, P-Stufen klar und F2/F3 unter einem
Generationsschritt, F1 knapp unentschieden; der Umbau bekommt daraus keinen Vorrang. Diese Prereg regelt NUR Bauform und Abnahme. Ob Weg C nuetzt, entscheiden der Trainings-Kontrast
(`PREREG_entity_deviation_excursion_benefit.md` par.10.6) und die Robustheits-Messung (dort par.10.8).

## par.2 Ausgangslage (geprueft im Code 2026-12-22/23)

- **Stelle:** `deviation_site` (`engine/src/self_play/deviate.rs:216-230`) zieht vor der Partie aus dem Seed die
  Runde (`DEVIATE_ROUND_MASS`, `:118`, Rundenprofil mal gemessene Aktionszahl) und den 1-basierten Index in der
  Runde geometrisch (`DEVIATE_DECAY`, `:135`). Getroffen wird `(Runde, round_move_index)` (`game_loop.rs:392`).
- **Zugwahl:** `deviation_best_action` (`deviate.rs:297-341`) schliesst den Suchzug aus, zieht bis zu 6 Kandidaten
  gleichverteilt und spielt den mit der BESTEN Netzbewertung des Folgezustands. Am Wuerfel-Knoten waehlt sie aus
  der zusammengefassten Liste (`game_loop.rs:416-429`); die Zahl der Alternativen ist `pool_len`
  (`game_loop.rs:430-431`). Dieselbe Funktion nutzt der Ausflug (`game_loop.rs:386-391`).
- **Der Prior liegt an der Stelle nicht vor:** `DraftingDecision` traegt Zug, Suchziel, Wurzelwerte und Kind-Q
  (`drafting_agents.rs:6-31`), aber nicht den Netz-Prior. Ein Abweichzug aus dem Prior braucht einen
  Vorwaertspass an der Stelle (par.4).
- **Befund Zweierwahlen:** 25,9 % [25,1; 26,7] der 10.882 Weg-C-Stellen (policy) und 25,0 % [23,0; 26,9] der 1.975
  (dice) haben genau eine Alternative; 85,6 % davon (policy) sind die Mondwahl
  (`PREREG_search_prior_divergence_map.md` par.7b, g4-Korpus Seed 1).
- **Kosten heute:** besuchte Abweichzuege -1,98 [-2,33; -1,61] Punkte (n 13.172), unbesuchte -4,10 [-4,55; -3,66]
  (n 8.604) (`PREREG_entity_deviation_excursion_benefit.md` par.10.4b, Diag-2).

## par.2b Was KataGo macht (am Paper nachgelesen 2026-12-23)

Quelle: Wu 2019, arXiv:1902.10565v5, Anhang D "Game Randomization and Termination", PDF-Text selbst gelesen
(Wortlaut auch in `PREREG_start_position_seeding.md` par.9c, damals ar5iv). KataGo hat ZWEI Abzweigungen, mit
verschiedenem Zweck:

| | Haeufigkeit | Stelle | Abweichzug | danach | Zweck laut Paper |
| --- | --- | --- | --- | --- | --- |
| K-a | 5 % der Partien | nach r Zuegen, r exponentiell mit Mittel 0,025 b^2 (19x19: rund 9) | 3 bis 10 Zuege gleichverteilt, je eine Netzbewertung, der beste | Partie laeuft normal zu Ende | "highly unusual openings" |
| K-b | 2,5 % der Stellungen | jede Stellung unabhaengig | aus der Netz-Policy, Temperatur 1 (70 %), 2 (25 %), unendlich (5 %) | volle Suche fuer EIN Policy-Ziel, ein Viertel rekursiv einen Zug weiter | Antworten auf Zuege, "a full search might not play" |

Dazu: die ersten r Zuege jeder Partie proportional zur rohen Policy (r exponentiell, Mittel 0,04 b^2), danach
Temperatur 0,8 abklingend auf 0,2. Das Paper selbst schaetzt den Effekt all dieser Zufallsquellen auf
Lerneffizienz und Spielstaerke als "very likely" begrenzt; sie dienten vor allem der Erfahrung mit ungewoehnlichen
Bedingungen (Anhang D, Schlussabsatz). Das ist genau der Zweck, den der Nutzer fuer Weg C nennt.

**Zuordnung:** unser Weg C ist K-a (par.9c der Seeding-Prereg), mit zwei Unterschieden: die Stelle liegt bei uns
ueber Runde 1 bis 4 verteilt statt nur im Partieanfang, und gewaehlt wird aus 6 statt 3 bis 10 Kandidaten.
Der Bestwert-Filter stammt aus K-a; die Begruendung bei uns war, den "offensichtlich schlechten Zug" zu vermeiden,
der die Spalte zerstoert (`PREREG_start_position_seeding.md` par.9c, Punkt 3 und Empfehlung). Die Aussage vom
2026-12-22 im Chat, der Filter stamme aus dem Wunsch, Weg C "billig" zu halten, war ungenau.
**AlphaZero:** nicht nachgelesen; keine Aussage.

**Folgerung fuer den Vielfalt-Arm (HERLEITUNG):** K-a filtert auf den Zug, den das Netz am besten findet, also auf
eine Stellung, die das Netz kennt. Fuer "Stellungen, die das Netz nicht erreicht" passt die Zugwahl von K-b:
Ziehen aus der Policy mit Temperatur, ein Anteil gleichverteilt. Die Stelle bleibt K-a-artig (eine Abweichung je
Partie, Partie laeuft zu Ende), weil das Ziel der ganze fremde Rest der Partie ist und nicht ein einzelnes
Policy-Ziel.

## par.3 Bauform

Zwei Knoepfe, beide Default aus (Bestand bitgleich), nur fuer die Quelle Weg C; der Ausflug bleibt unberuehrt.

**Knopf 1, Neuziehen: `MOSAIC_DEVIATE_MIN_LEGAL`** (ganzzahlig, Default 0 = aus, Rezeptwert 3).
- Eine Weg-C-Stelle braucht `pool_len + 1 >= MIN_LEGAL` Optionen einschliesslich Suchzug (`pool_len` wie
  `game_loop.rs:430`, also mit Wuerfel-Zusammenfassung).
- Sonst keine Abweichung dort; neuer Index in derselben Runde = aktueller Index + Y, Y geometrisch auf {1, 2, ...}
  mit `DEVIATE_DECAY[Runde]`. Das ist wegen der Gedaechtnislosigkeit genau die Bestandsziehung, bedingt auf "groesser
  als der verworfene Index" (HERLEITUNG). Wiederholt bis zu einer Stelle mit genug Auswahl oder bis zum Rundenende;
  dann keine Abweichung in dieser Partie.
- Eigener Strom `derive_search_seed(game_seed ^ DEVIATE_REDRAW_DISTINGUISHER, k)`, k = Nummer des Neuziehens. Folge:
  jede Partie, deren erste Stelle genug Auswahl hat, ist mit Knopf 1 allein bitgleich zum Bestand.

**Knopf 2, Zugwahl: `MOSAIC_DEVIATE_PICK`** (`best` = Default und Bestand, `prior_temp` = neu).
- `prior_temp`: an der Stelle EIN Vorwaertspass fuer den Prior p ueber die legalen Aktionen (bzw. die
  zusammengefasste Wuerfel-Liste, Prior der Plattenkante als Summe ihrer Aktionen). Der Suchzug wird entfernt, p
  auf den Rest renormiert. Temperatur T gezogen: 1 mit 70 %, 2 mit 25 %, unendlich (gleichverteilt) mit 5 %
  (Werte von K-b uebernommen, NICHT bei uns gemessen). Gespielt wird ein Zug proportional zu p^(1/T).
- Zufall aus dem bestehenden Strom der Zugwahl (`DEVIATE_SEED_DISTINGUISHER`, Zaehler `move_number`,
  `game_loop.rs:401-405`).
- Keine Netzbewertung der Folgezustaende mehr (spart die 6 Bewertungen, kostet einen Vorwaertspass).

**Record:** `deviation` (`source`, `move`, `round`, `index`, `player`, `rel`; `excursion.rs:219-233`, auf jedem
Record, `game_loop.rs:1103-1104`) bekommt bei aktiven Knoepfen `redraws` (Zahl der Neuziehungen) sowie bei
`prior_temp` `pick_temp` (gezogene Temperatur, `inf` als Zeichenkette) und `pick_prior` (Prior des gespielten Zugs
vor dem Entfernen des Suchzugs). Bei Default fehlen alle drei, Record byte-gleich. UNGEPRUEFT: ob ein Python-Leser
an unbekannten Schluesseln in `deviation` scheitert (`tools/tests/test_g2_record_fields_tolerated.py`).

**Bewusst NICHT:** mehrere Abweichungen je Partie; eine K-b-artige Seitensuche (das deckt der Ausflug ab); eine
andere Rundenmasse.

## par.4 Bau (Regeln aus CLAUDE.md)

- Logik in `engine/src/self_play/deviate.rs`: reine Funktionen `redraw_index` und `prior_temp_pick` (isoliert
  testbar, Prior als Eingabe); in `game_loop.rs` nur die Aufrufe an der Einsatzstelle (Abschnitt
  "Ausfuehrungsdateien wachsen nicht mit jedem Arm").
- Prior an der Stelle: Einstieg fuer einen einzelnen Vorwaertspass mit Prior im Rust-Pfad suchen, bevor einer gebaut
  wird; UNGEPRUEFT, welcher es ist.
- Tests: (a) `redraw_index` deterministisch, immer groesser; (b) Default beider Knoepfe: keine Zusatz-Zufallszahl,
  Partie bitgleich; (c) Knopf 1 allein an einer Stelle mit genug Auswahl: bitgleich; (d) Knopf 1 an einer
  Zweierwahl: keine Abweichung dort; (e) Wuerfel-Knoten: zusammengefasste Liste; (f) `prior_temp_pick` mit festem
  Prior und Seed: Suchzug nie gewaehlt, Haeufigkeiten bei T = 1 proportional zu p (Chi-Quadrat auf 10.000
  Ziehungen), bei T = unendlich gleichverteilt.
- Registry-Eintraege in `engine/src/knob_registry.rs` und `docs/knobs.md`.
- Nach dem Wheel-Bau Anker-Invarianz (`/mosaic-anchor-invariance`), erwartet GRUEN, weil der Anker kein Weg C spielt
  (HERLEITUNG); `cargo test --release --no-run` vor dem Push.

## par.5 Abnahme (vor jeder Aufnahme in ein Rezept)

Eigener Chunk: 200 Partien Klasse policy mit dem Erzeuger der naechsten Generation, gleiche Seeds, drei Laeufe:
B = Bestand, N = nur Knopf 1, V = Knopf 1 und Knopf 2 (`prior_temp`). Grundmenge der Chunk, Einheit Partien bzw.
Weg-C-Stellen.

**Bauform-Pruefungen:**
1. In N und V keine Stelle mit `pool_len + 1 < 3` (`tools/probes/wegc_forced_site_count.py`; an Wuerfel-Knoten gegen
   `pool_len` aus der `[deviate]`-Zeile, weil `valid_actions` dort unzusammengefasst ist).
2. N gegen B: jede Partie, deren erste Stelle in B genug Auswahl hatte, Record fuer Record gleich (erwartet rund
   74 %, HERLEITUNG aus 25,9 %).
3. V: in keiner Partie ist der Abweichzug der Suchzug.
4. Kartierungssonde (`search_prior_divergence_map.annotate_games`) liest N und V fehlerfrei.

**Vielfaltsmass (neu, Nutzer 2026-12-23):** gefragt ist, ob V Stellungen erzeugt, die weiter vom eigenen Spiel
weg liegen als N. Zwei Groessen je Abweichung, V gegen N gepaart nach Seed:
5. **Seltenheit des Abweichzugs:** `-log p` des gespielten Zugs unter dem Prior des abweichenden Netzes (in V aus
   `pick_prior`, in N mit einem Vorwaertspass nachgerechnet).
6. **Fremdheit danach:** Netzfehler auf den Stellungen der folgenden Halbzuege bis Rundenende gegen den der
   gleichen Indizes ohne Abweichung, gemessen wie Diag-1 (`tools/probes/deviation_novelty.py`, Brier des Werts gegen
   den Ausgang, Kreuzentropie Prior gegen Suchziel). Ein hoeherer Fehler heisst: das Netz kennt diese Stellungen
   schlechter.

**Beschreibend:** Partien ohne Abweichung je Lauf, Lage der Stellen nach Runde und Index, Kosten je Partie
(Margin der abweichenden Seite, Diag-2-Bauform) und die sechs Standard-Kennzahlen je Lauf.

## par.6 Leseregel der Abnahme

Die Schwellen sind Setzungen; gelesen wird die CI (Datei-Bootstrap, Datei der Herkunft).
- Nr. 1 bis 4 ohne Ausnahme: Bauform abgenommen. Sonst Baufehler, zurueck an den Bau, kein Rezept.
- **Vielfalt gezeigt:** Nr. 5 in V hoeher als in N mit CI ganz ueber 0 UND Nr. 6 in V hoeher als in N mit CI ganz
  ueber 0 in mindestens einer der beiden Fehlergroessen. Dann geht V (beide Knoepfe) als Vielfalt-Arm in den
  Trainings-Kontrast.
- **Nur seltener, nicht fremder:** Nr. 5 hoeher, Nr. 6 schliesst 0 ein: Bericht an den Nutzer; Vorschlag dann N
  (nur Knopf 1), weil ein seltenerer Zug ohne fremdere Folgestellungen keinen Vielfaltsgewinn belegt.
- Kosten entscheiden nichts (Nutzer: Vielfalt darf kosten). Ausnahme: Partien ohne Abweichung ueber 10 % in N oder V
  geht als Befund an den Nutzer (Rundenmasse faktisch verschoben).
- Aufnahme ins Rezept einer Generation nur, wenn Weg C den Trainings-Kontrast besteht (`PREREG_entity_deviation_excursion_benefit.md`
  par.10.6); faellt Weg C, werden beide Knoepfe nach "Rueckbau gehoert zum Verdikt" entfernt.

## par.7 Offene Restentscheide (wartet auf Nutzer)

1. **Schwelle 3 (Vorschlag) oder hoeher?** 3 heisst mindestens zwei Alternativen. Mit `prior_temp` haengt die Wahl
   nicht mehr an 6 Kandidaten; eine hoehere Schwelle verschiebt nur mehr Stellen (11,9 % haben heute 2 bis 5
   Kandidaten, par.7b der Kartierung).
2. **Temperatur-Mischung von KataGo uebernehmen (Vorschlag) oder eigene?** Die Werte 70/25/5 sind nicht bei uns
   gemessen. Vorschlag: uebernehmen und in der Abnahme die Verteilung von Nr. 5 je Temperatur berichten.
3. **Bauzeitpunkt:** jetzt bauen und abnehmen (Knoepfe aus, Erzeugung bitgleich), oder erst nach dem
   Trainings-Kontrast. Vorschlag: vor dem Kontrast bauen und abnehmen, denn der Kontrast soll mit dem UMGEBAUTEN
   Weg C laufen (par.10.7 der Weg-C-Prereg), sonst prueft er den alten.

## par.8 Stand

2026-12-22: vorregistriert, nichts gebaut. 2026-12-23: Zugwahl auf `prior_temp` umgestellt, KataGo-Abgleich
(par.2b), Vielfaltsmass und Leseregel ergaenzt; nichts gebaut.
