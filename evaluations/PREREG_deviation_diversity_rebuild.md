<!-- STATUS: ENTSCHIEDEN | Frage: Wie wird Weg C umgebaut, damit an Zweierwahlen kein erzwungener Abweichzug mehr entsteht (Neuziehen der Stelle), und nimmt der Umbau die Bauform ab? | Beleg: gebaut (`MOSAIC_DEVIATE_MIN_LEGAL`, Commit `3657117a`), Bauform abgenommen (par.9); gegen den alten Weg C kein Unterschied, +0,45 Punkte je Partie, z +0,62 (par.11). Nutzer 2026-12-26: Weg C bleibt in g5, mit Knopf 3 (par.12). -->
<!-- OFFEN: keine -->
# Weg C umbauen: Neuziehen an Zweierwahlen (Prior-Ziehung gestrichen 2026-12-24)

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

**KORREKTUR 2026-12-24 (gemessen, par.8):** die folgende Herleitung ist falsch. "Bester von 6" zieht die Kandidaten
gleichverteilt ueber die legalen Zuege (`deviate.rs:241-256`, ohne Prior) und filtert nur auf den besten Folgewert
UNTER ihnen; der gespielte Zug ist deshalb selten (Median -log p 3,53 nats, 42 % unter 1 % Prior), die Prior-Ziehung
mit KataGo-Temperatur dagegen gewoehnlich (1,64 nats, gewoehnlicher als der Suchzug mit 1,87). Knopf 2 ist
gestrichen.

**Folgerung fuer den Vielfalt-Arm (HERLEITUNG, ueberholt, siehe Korrektur):** K-a filtert auf den Zug, den das Netz am besten findet, also auf
eine Stellung, die das Netz kennt. Fuer "Stellungen, die das Netz nicht erreicht" passt die Zugwahl von K-b:
Ziehen aus der Policy mit Temperatur, ein Anteil gleichverteilt. Die Stelle bleibt K-a-artig (eine Abweichung je
Partie, Partie laeuft zu Ende), weil das Ziel der ganze fremde Rest der Partie ist und nicht ein einzelnes
Policy-Ziel.

## par.3 Bauform

Ein Knopf, Default aus (Bestand bitgleich), nur fuer die Quelle Weg C; der Ausflug bleibt unberuehrt. Knopf 2 ist
am 2026-12-24 gestrichen (par.8) und steht hier nur noch als Bauvorschlag, der nicht gebaut wird.

**Knopf 1, Neuziehen: `MOSAIC_DEVIATE_MIN_LEGAL`** (ganzzahlig, Default 0 = aus, Rezeptwert 3).
- Eine Weg-C-Stelle braucht `pool_len + 1 >= MIN_LEGAL` Optionen einschliesslich Suchzug (`pool_len` wie
  `game_loop.rs:430`, also mit Wuerfel-Zusammenfassung).
- Sonst keine Abweichung dort; neuer Index in derselben Runde = aktueller Index + Y, Y geometrisch auf {1, 2, ...}
  mit `DEVIATE_DECAY[Runde]`. Das ist wegen der Gedaechtnislosigkeit genau die Bestandsziehung, bedingt auf "groesser
  als der verworfene Index" (HERLEITUNG). Wiederholt bis zu einer Stelle mit genug Auswahl oder bis zum Rundenende;
  dann keine Abweichung in dieser Partie.
- Eigener Strom `derive_search_seed(game_seed ^ DEVIATE_REDRAW_DISTINGUISHER, k)`, k = Nummer des Neuziehens. Folge:
  jede Partie, deren erste Stelle genug Auswahl hat, ist mit Knopf 1 allein bitgleich zum Bestand.

**Knopf 2, Zugwahl (GESTRICHEN 2026-12-24, nicht gebaut): `MOSAIC_DEVIATE_PICK`** (`best` = Default und Bestand, `prior_temp` = neu).
- `prior_temp`: an der Stelle EIN Vorwaertspass fuer den Prior p ueber die legalen Aktionen (bzw. die
  zusammengefasste Wuerfel-Liste, Prior der Plattenkante als Summe ihrer Aktionen). Der Suchzug wird entfernt, p
  auf den Rest renormiert. Temperatur T gezogen: 1 mit 70 %, 2 mit 25 %, unendlich (gleichverteilt) mit 5 %
  (Werte von K-b uebernommen, NICHT bei uns gemessen). Gespielt wird ein Zug proportional zu p^(1/T).
- Zufall aus dem bestehenden Strom der Zugwahl (`DEVIATE_SEED_DISTINGUISHER`, Zaehler `move_number`,
  `game_loop.rs:401-405`).
- Keine Netzbewertung der Folgezustaende mehr (spart die 6 Bewertungen, kostet einen Vorwaertspass).

**Record:** `deviation` (`source`, `move`, `round`, `index`, `player`, `rel`; `excursion.rs:219-233`, auf jedem
Record, `game_loop.rs:1103-1104`) bekommt bei aktivem Knopf 1 `redraws` (Zahl der Neuziehungen). Bei Default fehlt das Feld, Record byte-gleich
(die Felder `pick_temp` und `pick_prior` fuer Knopf 2 entfallen mit ihm). UNGEPRUEFT: ob ein Python-Leser
an unbekannten Schluesseln in `deviation` scheitert (`tools/tests/test_g2_record_fields_tolerated.py`).

**Bewusst NICHT:** mehrere Abweichungen je Partie; eine K-b-artige Seitensuche (das deckt der Ausflug ab); eine
andere Rundenmasse.

## par.4 Bau (Regeln aus CLAUDE.md)

- Logik in `engine/src/self_play/deviate.rs`: reine Funktion `redraw_index` (isoliert testbar); in `game_loop.rs` nur die Aufrufe an der Einsatzstelle (Abschnitt
  "Ausfuehrungsdateien wachsen nicht mit jedem Arm").
- Tests: (a) `redraw_index` deterministisch, immer groesser; (b) Default: keine Zusatz-Zufallszahl,
  Partie bitgleich; (c) Knopf 1 allein an einer Stelle mit genug Auswahl: bitgleich; (d) Knopf 1 an einer
  Zweierwahl: keine Abweichung dort; (e) Wuerfel-Knoten: zusammengefasste Liste; (f) Ausflug unberuehrt (Knopf wirkt
  nur fuer die Quelle Weg C).
- Registry-Eintraege in `engine/src/knob_registry.rs` und `docs/knobs.md`.
- Nach dem Wheel-Bau Anker-Invarianz (`/mosaic-anchor-invariance`), erwartet GRUEN, weil der Anker kein Weg C spielt
  (HERLEITUNG); `cargo test --release --no-run` vor dem Push.

## par.5 Abnahme (vor jeder Aufnahme in ein Rezept)

Eigener Chunk: 200 Partien Klasse policy mit dem Erzeuger der naechsten Generation, gleiche Seeds, zwei Laeufe:
B = Bestand, N = Knopf 1 (Schwelle 3); der Lauf V entfaellt mit Knopf 2. Form der Partien wie die Klasse `compare-s1-policy` in
`models/entity_g4_compare_generation.recipe.json` (g3-b31s1, S ohne ST, Seeds ab 20400000), einziger Unterschied
`MOSAIC_DEVIATE_MIN_LEGAL` 3 (Entscheid zur Neuerzeugung, `PREREG_entity_g4_experiment_plan.md` par.12e). Damit ist
B zugleich ein Ausschnitt von `data/compare_g4_nost` und Nr. 2 dagegen pruefbar. Grundmenge der Chunk, Einheit Partien bzw.
Weg-C-Stellen.

**Bauform-Pruefungen:**
1. In N keine Stelle mit `pool_len + 1 < 3` (`tools/probes/wegc_forced_site_count.py`; an Wuerfel-Knoten gegen
   `pool_len` aus der `[deviate]`-Zeile, weil `valid_actions` dort unzusammengefasst ist).
2. N gegen B: jede Partie, deren erste Stelle in B genug Auswahl hatte, Record fuer Record gleich (erwartet rund
   74 %, HERLEITUNG aus 25,9 %).
3. N: in keiner Partie ist der Abweichzug der Suchzug.
4. Kartierungssonde (`search_prior_divergence_map.annotate_games`) liest N fehlerfrei.

**Vielfaltsmass (Nutzer 2026-12-23), seit 2026-12-24 beschreibend:** N gegen B, gepaart nach Seed, nur an den
Partien, deren Stelle in B eine Zweierwahl war (dort unterscheiden sich die Laeufe):
5. **Seltenheit des Abweichzugs:** `-log p` des gespielten Zugs unter dem Prior des abweichenden Netzes (mit einem
   Vorwaertspass nachgerechnet, `net_glance_states_json_batch`).
6. **Fremdheit danach:** Netzfehler auf den Stellungen der folgenden Halbzuege bis Rundenende gegen den der
   gleichen Indizes ohne Abweichung, gemessen wie Diag-1 (`tools/probes/deviation_novelty.py`, Brier des Werts gegen
   den Ausgang, Kreuzentropie Prior gegen Suchziel). Ein hoeherer Fehler heisst: das Netz kennt diese Stellungen
   schlechter.

**Beschreibend ausserdem:** Partien ohne Abweichung je Lauf, Lage der Stellen nach Runde und Index, Kosten je Partie
(Margin der abweichenden Seite, Diag-2-Bauform) und die sechs Standard-Kennzahlen je Lauf.

## par.6 Leseregel der Abnahme

Die Schwellen sind Setzungen; gelesen wird die CI (Datei-Bootstrap, Datei der Herkunft).
- Nr. 1 bis 4 ohne Ausnahme: Bauform abgenommen. Sonst Baufehler, zurueck an den Bau, kein Rezept.
- Nr. 1 bis 4 bestanden: N geht als umgebauter Weg C in die Neuerzeugung. Nr. 5 und 6 entscheiden nichts mehr
  (die Wahl zwischen N und V entfaellt), sie werden berichtet.
- Kosten entscheiden nichts (Nutzer: Vielfalt darf kosten). Ausnahme: Partien ohne Abweichung ueber 10 % in N oder V
  geht als Befund an den Nutzer (Rundenmasse faktisch verschoben).
- Aufnahme ins Rezept einer Generation nur, wenn Weg C den Trainings-Kontrast besteht (`PREREG_entity_deviation_excursion_benefit.md`
  par.10.6); faellt Weg C, wird der Knopf nach "Rueckbau gehoert zum Verdikt" entfernt.

## par.7 Restentscheide (alle entschieden 2026-12-24, par.8)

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

**2026-12-24, zuerst zurueckgestellt** (Nutzer: *"ja, so zurückstellen"*), mit diesen Gruenden:
- Die Basislinie (`PREREG_foreign_position_baseline.md` par.7) zeigt keinen Vielfalt-Mangel: fremde Stellungen und
  Stellungen nach groben Fehlern kosten g3-b31 ueberall weniger Wertfehler als ein Generationsschritt (F1 knapp
  unentschieden).
- Die Ausflug-Messung (`PREREG_excursion_move_choice.md` par.7) fand an Diskrepanz-Stellen fuer den Bestwert-Zug mehr
  lernbaren Fehler als fuer die Prior-Ziehung mit KataGo-Temperatur. Andere Stellen und ein anderes Mass als die
  Vielfalt hier, also ein Hinweis gegen `prior_temp`, kein Beleg.
- Damit faellt der Grund aus par.7 Nr. 3 weg, vor dem Kontrast zu bauen: der Kontrast g4-b06/b07 prueft Weg C in
  der HEUTIGEN Bauform.

**Am selben Tag umentschieden** (Nutzer, zur Folge "der Kontrast prueft dann den alten Weg C": *"das bringt dann
wenig. wir wollten ja den umgebauten weg c überprüfen"*, dann fuer die eigene Neuerzeugung in g4: *"die nehmen wir,
weil dann haben wir mehr material für die dosistests"*). Grund der Umkehr: g4-b06/b07 erzeugen keine Partien, sie
maskieren Zeilen im fertigen g4-Korpus, und dessen Weg-C-Abweichungen stammen vom alten Weg C
(`PREREG_entity_g4_experiment_plan.md` par.12 Nr. 4, Zellentabelle). Den umgebauten Weg C prueft nur ein neu
erzeugter Korpus. Damit gilt:
- par.7 Nr. 3 entschieden: vor dem Kontrast bauen und abnehmen (par.4, par.5).
- Danach eine eigene Policy-Klasse mit dem in par.6 gewaehlten Arm (N oder V) neu erzeugen; die Basislinie und die
  Ausflug-Messung bleiben als Hinweis stehen, dass der Mangel klein ist und `prior_temp` an Diskrepanz-Stellen
  weniger lernbaren Fehler lieferte. (Die Wahl V oder N ist seit der Streichung von Knopf 2 hinfaellig, siehe unten.)
- Umfang, Seeds und Maschine der Neuerzeugung legt die g4-Planung fest; der zusaetzliche Korpus soll auch den
  Dosistests dienen (Nutzer). Planungsgroesse (HERLEITUNG aus dem Probe-Chunk, 8,3 s je Policy-Partie, 10 Threads,
  Hauptmaschine): 11.000 Partien je Seed rund 25 h.

**2026-12-24, Prior-Ziehung gestrichen** (Nutzer zur Temperatur-Mischung: *"das ist nur leicht anders als zum
prior"*, dann *"ja, Knopf 2 streichen und nur Neuziehen bauen"*). Beleg, ausgewertet aus den Zeilen von
`excursion_move_choice_remote.json` (`PREREG_excursion_move_choice.md` par.7): Grundmenge 1.000 Ausflug-
Abzweigstellen, Einheit -log p des gewaehlten Zugs unter dem Prior des Erzeugers (nats).

| Regel | n | Median | Mittel | Anteil p < 1 % |
| --- | --- | --- | --- | --- |
| Suchzug | 998 | 1,87 | 2,17 | 5 % |
| bester von 6 (heute, Weg C und Ausflug) | 966 | 3,53 | 5,55 | 42 % |
| Prior mit KataGo-Temperatur 70/25/5 | 998 | 1,64 | 2,23 | 8 % |
| zweitbester Suchzug | 998 | 1,89 | 2,16 | 7 % |
| gleichverteilt | 998 | 4,50 | 6,01 | 49 % |

Gemessen an Diskrepanz-Stellen, nicht an Weg-C-Stellen; die Kandidatenziehung ist an beiden dieselbe Funktion
(`deviation_best_action`, `game_loop.rs:430`). Folge: die heutige Zugwahl ist schon selten, nur an Zweierwahlen
erzwungen. Damit:
- par.7 Nr. 1: **Schwelle 3** (Vorschlag uebernommen mit dem Bau-Auftrag).
- par.7 Nr. 2: entfaellt mit Knopf 2.
- Eine noch seltenere Zugwahl gaebe es nur Richtung gleichverteilt (Zugverlust 0,050 gegen 0,018 Siegw.,
  `PREREG_excursion_move_choice.md` par.7); bleibt Idee, kein Knopf.

## par.9 Bau und Abnahme (2026-12-24)

**Bau.** Knopf `MOSAIC_DEVIATE_MIN_LEGAL` (Commit `3657117a`): `deviation_needs_redraw`, `redraw_index` und der Getter
in `engine/src/self_play/deviate.rs`, Aufruf an der Einsatzstelle in `game_loop.rs`, Record-Feld `deviation.redraws`
nur bei aktivem Knopf, aufgeloester Wert als `deviate_min_legal` in `engine_config_json` (damit ein Rezept an einem
Wheel ohne Knopf abbricht). Drei Rust-Tests (Schwelle, `redraw_index` deterministisch, waechst, geometrisch auf 20.000
Seeds; Record-Feld). `cargo test --release` 591 bestanden, 0 fehlgeschlagen. Wheel 2.0.0 (Commit `a7162f5a`),
sha256 `87eb0209...`, Vertragshash `a1741081e1b02a96` unveraendert; Anker-Drift gegen `hv1_wega` GRUEN, 1.756 Schritte
(`anchor_wega_drift_v2_0_0_20261224.json`).

**Abnahme** (Rezept `models/deviate_redraw_acceptance.recipe.json`, Auswertung
`tools/probes/deviate_redraw_acceptance.py`, Artefakt `evaluations/artifacts/deviate_redraw_acceptance.json`).
Grundmenge: je 200 Partien B (Knopf aus) und N (Knopf 3) in Form `compare-s1-policy`, Basis-Seed 20400000, gepaart
nach `game_seed`; Einheit Partien bzw. Weg-C-Stellen.
- **Nr. 0** (zusaetzlich, Wheel-Pruefung): alle 200 Partien von B Record fuer Record gleich den Partien derselben Seeds
  in `data/compare_g4_nost` (erzeugt mit dem alten Wheel auf der Zweitmaschine).
- **Nr. 1:** in N keine Weg-C-Stelle mit weniger als 3 Optionen (199 Stellen).
- **Nr. 2:** 142 von 142 Partien, deren Stelle in B genug Auswahl hatte, in N Record fuer Record gleich (Feld
  `redraws` additiv); jede der 58 Partien mit Zweierwahl in B hat in N neu gezogen oder keine Abweichung.
- **Nr. 3: aus den Records nicht pruefbar.** `policy` ist das Policy-Ziel, nicht der Suchzug; der Abgleich "gespielter
  Zug = eindeutiger argmax des Ziels" trifft in N 5-mal, im Bestand B 9-mal, misst also nicht, was er soll. Gesichert
  ist Nr. 3 durch den unveraenderten Ausschluss in `deviation_best_action` und dessen Test; das Neuziehen aendert
  nur die Stelle, nicht die Zugwahl. Abweichung von par.6 ("ohne Ausnahme") damit benannt.
- **Nr. 4:** `annotate_games` liest N fehlerfrei.
- **Verdikt: Bauform abgenommen.** N geht als umgebauter Weg C in die Neuerzeugung.

Beschreibend: Zweierwahlen in B 58 von 200 Stellen (29 %; im g4-Korpus 25,9 %, par.2). Neuziehungen in N: 0 bei 142,
1 bei 44, 2 bei 9, 3 bei 4 Partien; 1 Partie ohne Abweichung (0,5 %, Schwelle 10 % in par.6 weit unterschritten).
Stellen nach Runde 1/2/3/4: B 96/57/33/14, N 96/56/33/14. Punkte je Seite 62,9 (B) gegen 63,0 (N), Margin der
abweichenden Seite -1,78 gegen -1,82. Nr. 5 und 6 (Seltenheit, Fremdheit) nicht gerechnet: sie sollten V gegen N
entscheiden, V ist gestrichen. Laufzeit: B 1.292,7 s (6,46 s je Partie, 10 Threads; ab Minute 10 eine einkernige
Pruefung daneben, GEBREMST), N 1.286,0 s (6,43 s je Partie), Auswertung 543,5 s einkernig.

## par.10 Nachtrag 2026-12-25: Neuerzeugung und Kontraste

Quelle: `PREREG_entity_g4_experiment_plan.md` par.12e und par.12j, dort selbst gelesen.
- **Neuerzeugung abgenommen:** 1.440 Dateien, 14.400 Partien, Basis-Seed 20420000 statt 20400000 (Nutzer: *"Ja, neue Seeds"*;
  mit gleichen Seeds waeren rund 71 Prozent der Partien Kopien des Vergleichskorpus, nach der Quote aus par.9). Zaehlung dort:
  14.032 Weg-C-Stellen, keine mit weniger als 3 Optionen; 3.497 Partien (24,3 Prozent) mit neu gezogener Stelle.
- **g4-b06 gegen g4-b07 (mit gegen ohne umgebauten Weg C) GESTRICHEN**, nicht gefahren (Nutzer 2026-12-25: *"Nein,
  streichen"*). Ob Weg C ueberhaupt nuetzt, bleibt ungemessen.
- **Offen bleibt g4-b18 gegen g4-b08** (umgebaut gegen alt, Tags t136/t137). Grenze dort: der Unterschied traegt neben dem
  Umbau auch die Korpus-Ziehung (neue Seeds); "kein Unterschied" belegt nicht, dass der Umbau nichts taugt.
- Der Knopf bleibt im Code; ob er in ein Generationsrezept geht, entscheidet sich nach g4-b18 (Ergebnis par.11).

## par.11 Ergebnis g4-b18 gegen g4-b08 (2026-12-26)

Quelle: `PREREG_entity_g4_experiment_plan.md` par.12o, dort selbst gelesen. Gepaarte Arena, Form S ohne ST, @400, 2 x 200 Paare (800 Partien), Einheit Punkte je
Partie, b18 minus b08: t136 +0,37 (z +0,35), t137 +0,52 (z +0,53), **gepoolt +0,45, SE 0,72, z +0,62, Siege 397 : 403. Kein
Unterschied nachgewiesen**; erst ein Gewinn ab rund 1,4 Punkten waere aufgefallen. Keine Wertungsplatte traegt einen Unterschied.

Lesung: der umgebaute Weg C ist nicht nachweisbar besser als der alte, und nicht schlechter. Die Grenzen aus par.10 gelten: neu
erzeugt ist nur die Policy-Klasse von Erzeuger-Seed 1, mit anderen Partien, und der Umbau trifft rund 24 Prozent dieser Partien.

**Offener Nutzer-Entscheid:** geht `MOSAIC_DEVIATE_MIN_LEGAL` 3 ins g5-Erzeugungsrezept, oder wird der Knopf zurueckgebaut
(Regel "Rueckbau gehoert zum Verdikt", CLAUDE.md)? Fuer die Aufnahme spricht kein Messnutzen, sondern die Bauform: ohne Knopf ist
ein Viertel der Weg-C-Abweichungen an Zweierwahlen erzwungen und damit keine Wahl (par.2b). Gegen die Aufnahme spricht, dass der Nutzen
von Weg C selbst ungemessen ist (g4-b06/b07 gestrichen); faellt Weg C in g5 ganz, ist der Knopf ohne Verbraucher.

## par.12 Entscheid 2026-12-26: Knopf bleibt, Weg C in g5 mit `MOSAIC_DEVIATE_MIN_LEGAL` 3

Nutzer: *"Ja, mit Knopf behalten"*. Grund ist die Bauform, nicht ein Messnutzen (par.11): ohne Knopf ist rund ein Viertel der Abweichungen an
Zweierwahlen erzwungen. Damit gilt "bleibt" im Sinne der Rueckbau-Regel (CLAUDE.md), der Knopf wird nicht zurueckgebaut.

Folge fuer das g5-Erzeugungsrezept, das es noch nicht gibt (Suche in `models/` am 2026-12-26 ohne Treffer fuer `g5`): die Klasse
policy setzt `MOSAIC_DEVIATE_MIN_LEGAL` 3 und erwartet `deviate_min_legal` 3 in `expect_engine_config`, wie die Klasse N in
`models/deviate_redraw_acceptance.recipe.json`. Ob auch die Wuerfel-Klasse, die heute den alten Weg C behaelt, umgestellt wird,
legt das g5-Rezept fest.