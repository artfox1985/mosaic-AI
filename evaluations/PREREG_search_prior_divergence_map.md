<!-- STATUS: UEBERHOLT | Frage: Wo im Spiel liegen Suchziel und Netz-Prior auseinander, wie viel dieser Diskrepanz treffen Weg-C-Stellen und Ausflug-Abzweigungen gegen eine Zufallsziehung, und wie viel Spielraum bleibt damit fuer K7 (Weg C nach Diskrepanz) und fuer adaptive Sims? | Beleg: Ohne den Lauf geschlossen (Nutzer 2026-12-28, par.8). Gemessen nur Nr. 3: 25,9 % [25,1; 26,7] von 10.882 Weg-C-Stellen (policy) haben genau eine Alternative (par.7b). Nr. 1 und 4 sind Voraussetzung in PREREG_adaptive_sims.md. -->
<!-- OFFEN: keine -->
# Kartierung: Diskrepanz Suchziel gegen Netz-Prior, und was Weg C, Ausflug und adaptive Sims davon treffen

## par.1 Auftrag und Bezug

Nutzer 2026-12-22 (ueber die Koordinator-Sitzung): *"das ganze weg c und ausflugsthema ist noch nicht sauber
kartiert bzw. mit messungen gestuetzt"*; adaptive Sims *"schlagen in dieselbe Kerbe"*. Frage dahinter: macht Weg C
Sinn, und laesst er sich optimieren. Ort: eigene Prereg (Nutzer 2026-12-22, "Eigene Prereg").

Diese Prereg ist die gemeinsame Kartierung fuer drei Linien; jede verweist hierher:
- `PREREG_entity_deviation_excursion_benefit.md`: Weg C und Ausflug, K4/K7 in par.7, Optimieren (F3) in par.10.5.
- `PREREG_targeted_branching.md`: Ausflug zweigt nach KL ab; im g4-Rezept aktiv (`excursion_kl_weight` 1 in den
  Ausflug-Klassen, `models/entity_g4_generation.recipe.json` Klasse `s1-excursion`, gelesen).
- `PREREG_adaptive_sims.md`: mehr Sims, wo Suche und Netz auseinanderliegen; nicht gebaut.

**Was sie NICHT ist:** kein Nutzennachweis. Die Kartierung sagt, wo Diskrepanz liegt und was die heutigen Mechanismen
davon treffen. Ob Training auf diesen Stellen die Spielstaerke hebt, beantwortet nur der Trainings-Kontrast
(`PREREG_entity_deviation_excursion_benefit.md` par.10.6). Die Kartierung kann dort einen Umbau begruenden oder
ersparen, nicht ersetzen.

## par.2 Ausgangslage (geprueft im Code 2026-12-22, Fundstellen je Punkt)

- **Weg C waehlt seine Stelle blind.** `deviation_site` (`engine/src/self_play/deviate.rs:216-230`) zieht aus dem
  Partie-Seed allein, ohne Netz und Zustand: Runde nach `DEVIATE_ROUND_MASS` [0,448 0,280 0,189 0,083 0]
  (`deviate.rs:118`), dann den 1-basierten Index in der Runde geometrisch mit `DEVIATE_DECAY` (`deviate.rs:135`,
  182-187). Der Index zaehlt Drafting-Entscheide beider Spieler ohne Eroeffnungsplatzierung (`deviate.rs:193-198`).
  Beide Tabellen sind Aktionszahl-Masse aus 501.914 Entscheiden des Korpus `v23-b01-policy` (`deviate.rs:98-108`).
  Die Stelle folgt also der Zahl legaler Zuege, nicht der Diskrepanz.
- **Ersatzaktion:** der Suchzug ist ausgeschlossen, aus dem Rest zieht Weg C bis zu 6 Kandidaten zufaellig und
  spielt den besten nach einer Netzbewertung (`deviate_candidates` Default 6, `deviate.rs:81-89`;
  `deviation_candidates_from(pool, want.max(2), ...)`, `deviate.rs:322`; Aufruf `game_loop.rs:398-440`). Die
  Logzeile meldet `legal=actions.len()` und `candidates=want.max(2).min(pool_len)` (`game_loop.rs:467-478`).
  `legal=2 candidates=1` heisst: genau eine Alternative, die "Wahl" ist erzwungen.
- **Ausflug:** Abzweigstelle per Reservoir mit Gewicht Rundenprofil x KL(Suchziel || Prior) an der Wurzel, wenn
  `excursion_kl_weight` 1 (`docs/knobs.md` Eintrag `MOSAIC_EXCURSION_KL_WEIGHT`, `PREREG_targeted_branching.md`
  par.7). Dort ist registriert: der KL-Abzweig greift (par.7c), der Kopf lernt an den Stellen nicht zuordenbar mehr
  (par.7d, Verdikt in Zeile 1 der Datei, gelesen).
- **Record-Felder** (`game_loop.rs:687-771`, `:1101-1120`, gelesen): `policy` (Suchziel aus completed Q),
  `valid_actions`, `root_q`, `root_win_p`, `root_child_q`, `player`, `game_id`, `game_seed`; auf JEDEM Record einer
  Partie mit Abweichung `deviation` = {source, move, round, index, player, rel} (`excursion.rs:219-233`, rel 0 = die
  Stelle); `excursion_branch_site` am Abzweig-Record der Hauptpartie; `excursion_branch` auf den Records des
  Ausflugs (`excursion.rs:237-244`). **Kein Prior im Record.** KL und "Suchzug ist nicht Favorit" brauchen darum
  Netz-Inferenz; die Anteile in par.3 Nr. 3 nicht.
- **Werkzeug im Baum:**
  - `tools/probes/net_search_divergence.py` (Vorstufe par.6b von `PREREG_entity_search_generations.md`): rechnet
    je Entscheid KL(Suchziel || Prior) nach Aktions-ID mit Glaettung (`kl_search_prior`, Zeile 189), den
    Prior-Favoriten (`argmax_set`, 199), Knotenart (130); aggregiert je Klasse, Runde und Knotenart mit
    Datei-Bootstrap. Index in der Runde, Zahl legaler Zuege und Abweich-/Abzweigstelle fehlen in der Gruppierung.
  - `tools/probes/deviation_novelty.py` (Diag-1): Gruppen `wegc_*` und `exc_*` nach Abstand zur Stelle
    (`assign_groups`, Zeile 86), Zuordnung Record zu Cache-Zeile ueber `checkpoint_val_eval.file_row_ranges`.
  - `tools/probes/targeted_branching_pretest.py` ist geloescht (Commit `d55382ee`); seine KL-Definition lebt in
    der Engine und in `net_search_divergence.py` weiter. Verweise darauf stehen noch in `docs/knobs.md` und
    `engine/src/knob_registry.rs` (nicht Teil dieses Auftrags).
- **Verwandte Befunde, hier NICHT gelesen:** `evaluations/artifacts/g3_sims_divergence_N_vs_2N.json` (Suche bei N
  gegen 2N Sims) und `evaluations/artifacts/g4_sims_preview_divergence.json`. Beide sind fuer par.6 Nr. 3 (adaptive
  Sims) vor dem Lauf zu lesen.

## par.3 Messgroessen

Grundmenge je Groesse: Drafting-Entscheide der Hauptpartien mit echter Suche (`root_q` vorhanden) und mehr als
einer legalen Aktions-ID, ohne Eroeffnungsplatzierung (Filter `state.phase == "drafting"` ohne `start_by_search`
wie `tools/probes/deviate_side_margin_probe.py` `site_matches`; Zaehlung wie `deviate.rs:193-198`). Records eines
Ausflugs (`excursion_branch`) zaehlen nicht dazu: ihr Index in der Runde ist der des Ausflugs, nicht der der
Hauptpartie; die Sonde zaehlt sie nur. Runde 5 wird
mitgezaehlt, aber getrennt berichtet (dort rechnet der Loeser, Weg-C-Masse 0). Einheit je Entscheid. Gruppiert je
Klasse (Spec verschieden: `s1-excursion` spielt Einpass, `s1-policy` nicht, Rezept gelesen), je Runde, je Index in
der Runde (1-5, 6-10, 11-20, ueber 20) und je Zahl legaler Aktions-IDs (2, 3-5, 6-10, 11-20, ueber 20).

1. **Diskrepanz-Landkarte.**
   - KL(Suchziel || Prior) in nats: Mittel, P50/P90/P99 je Zelle.
   - Anteil "Suchzug ist nicht Favorit des Netzes": argmax(Suchziel) gegen argmax(Prior), wie
     `net_search_divergence.py` Groesse (b); Gleichstaende ueber `argmax_set`.
   - **Konzentration:** Anteil der gesamten KL-Masse in den oberen 10 % und 20 % der Entscheide (je Klasse und
     gesamt), dazu Gini der KL.
2. **Was die Mechanismen davon treffen.** Kennzahl ist der **Anreicherungsfaktor** A = mittlere KL an den Stellen /
   mittlere KL der Bezugsmenge, je Klasse.
   - Weg-C-Stellen: Records mit `deviation.source` = `wegc` und `rel` = 0 (Klassen `policy` und `dice`).
   - Ausflug-Abzweigungen: Records mit `excursion_branch_site` (Hauptpartien der Klasse `excursion`).
   - **Bezugsmengen (Zufallsbasis), zwei Fassungen:** (a) gleichverteilt ueber alle Entscheide der Grundmenge
     derselben Klasse; (b) die Weg-C-Ziehung selbst, d.h. gewichtet mit `DEVIATE_ROUND_MASS` und `DEVIATE_DECAY`
     auf denselben Entscheiden (zeigt, ob die Stelle mehr trifft, als ihre Ziehung verspricht).
   - **Obergrenze ohne Umbau des Mechanismus (HERLEITUNG aus der Verteilung, kein Lauf):** eine Ziehung
     proportional zur KL haette A_kl = E[KL^2] / E[KL]^2; eine Ziehung aus den oberen 10 % A_top10 = mittlere KL der
     oberen 10 % / E[KL]. Beides rechnet die Sonde aus derselben Grundmenge.
   - Daneben fuer die Weg-C-Stellen derselbe Anteil "Suchzug ist nicht Favorit" wie in Nr. 1 (K7 kann nur dort
     den Prior-Favoriten spielen, wo dieser nicht der Suchzug ist).
3. **Erzwungene Abweichungen.** Anteil der Weg-C-Stellen mit genau einer Alternative, aus den Records: an `rel` 0
   die Zahl der Eintraege in `valid_actions` (dieselbe Zaehlung wie `legal=actions.len()` der Logzeile) gleich 2.
   Dazu die Verteilung der Kandidatenzahl `min(6, legal-1)`: 1, 2-5, 6. Einschraenkung: in der Klasse `dice` waehlt
   die Abweichung an Wuerfel-Knoten aus der zusammengefassten Liste (`game_loop.rs:416-429`); dort zaehlt die Sonde
   ueber die Logzeile, falls gesichert, sonst wird die Klasse in Nr. 3 getrennt und als Naeherung markiert.
   Gegenprobe, falls `[deviate]`-Zeilen gesichert sind: Abgleich Record gegen Logzeile je `game_seed`.
4. **Vorhersagbarkeit vor der Suche (fuer adaptive Sims).** Wie gut sagen Merkmale, die VOR der Suche vorliegen,
   die oberen 10 % der KL voraus: Zahl legaler IDs, Runde, Index, Entropie und Maximum des Priors. Kennzahl: AUC je
   Merkmal und fuer eine logistische Regression aus allen (Datei-getrennte Kreuzvalidierung, 5 Faltungen).

Alle Kennzahlen mit Datei-Bootstrap-CI (wie `net_search_divergence.py` `bootstrap_mean`, 1.000 Ziehungen, fester
Seed), n je Zelle im Artefakt.

## par.4 Datenbasis und Lauf

- **Partien:** g4-Korpus Seed 1 (`data/selfplay_g3-b31s1-*`), keine neuen Partien. Klassen `s1-policy` (11.000
  Partien, alle mit Weg C, `deviate_prob` 1,0), `s1-dice` (2.000, Weg C) und `s1-excursion` (7.000, Ausflug mit
  KL-Abzweig, Hauptpartien ohne Weg C), Rezept gelesen. Stand 2026-12-22: 764 Dateien der Klasse policy liegen vor,
  dice und excursion noch keine (`ls data`, gezaehlt). Darum laeuft die Sonde erst nach der Erzeugung.
- **Stichprobe:** je Klasse 200 Dateien, gezogen mit festem Seed aus der Dateiliste der Klasse. Umfang ist eine
  Setzung des Koordinators; die Sonde schreibt n je Zelle, und wer eine Zelle mit n unter 200 Entscheiden liest,
  liest sie als nicht aufgeloest.
- **Prior:** das Erzeuger-Netz g3-b31s1 (`models/alphazero_g3-b31s1.pth`), rohe Logits ueber die legalen IDs wie
  in `net_search_divergence.py` (`prior_from_logits`). Vor dem Lauf zu pruefen: dass diese `.pth` die Gewichte des
  Erzeuger-Exports `models/alphazero_g3-b31s1_moments_leafeu.onnx` traegt (`.ref.txt`). Bekannter
  Definitionsabstand: die Engine liest den Prior an der determinisierten Wurzel in f32
  (`PREREG_targeted_branching.md` par.7, Praezisierung der Abnahme); die Sonde rechnet auf dem gespeicherten Zustand.
- **Cache:** die Sonde nutzt den Trainings-Cache der g4-Linie, sobald er gebaut ist (`logs/g4_cache_watch.status`
  wartet, gelesen 2026-12-22); ein eigener Cache-Bau nur auf Nutzer-Freigabe.
- **Last:** Netz-Inferenz auf CPU oder GPU. Laeuft NICHT neben der g4-Erzeugung (Nebenlast-Regel fuer Self-Play,
  CLAUDE.md "Messungen laufen EXKLUSIV"). Start auf Nutzer-Freigabe, ohne Pipe, mit Fortschrittszaehler,
  `laufzeit`-Block im Artefakt (`/mosaic-measurement-run`).
- **Artefakt:** `evaluations/artifacts/g4_search_prior_divergence_map_s1.json`.

## par.5 Bau

Eine neue Sonde `tools/probes/search_prior_divergence_map.py`, die aus `net_search_divergence.py` die
Rechenbausteine importiert (`compute_decision`, `kl_search_prior`, `argmax_set`, `bootstrap_mean`) und aus
`deviation_novelty.py` den Datenweg (Record zu Cache-Zeile, Rundenabgleich je Datei). Neu sind nur Gruppierung
(par.3), Anreicherung samt Bezugsmengen, Konzentration und die Vorhersage. Abnahme vor dem Lauf: an einem Probe-Chunk
(`data/probe_g4_chunk`) muss die Sonde fuer die Klasse policy in den Runden 2-4 dieselbe Zahl Entscheide und
dieselbe mittlere KL liefern wie `net_search_divergence.py` auf denselben Dateien (dort zaehlen auch
Startsetzungen mit Suche mit, die nur in Runde 1 liegen; darum Runde 1 nicht). Test in `tools/tests/` an
Handbeispielen.

**Gebaut 2026-12-22, abgenommen 2026-12-22** (par.5a): `tools/probes/search_prior_divergence_map.py`, Test
`tools/tests/test_search_prior_divergence_map.py` (11 Tests gruen). Eingebaute Abnahmen: Zeilenzuordnung Record zu
Cache (root_q, Runde) wie `net_search_divergence.py`; an jeder Weg-C-Stelle rekonstruierter (Runde, Index, Zug)
gegen das Record-Feld `deviation`, jede Abweichung ist in JEDER Klasse ein Abbruch (die erste Fassung pruefte
`cls == "policy"` und griff bei Klassennamen wie `g3-b31s1-policy-probe` nicht, par.5a). Die Kandidatenzahl in par.3 Nr. 3 ist `min(6, legal - 1)` aus `valid_actions`, ohne die
Wuerfel-Zusammenfassung. Stichprobe: `--sample-per-class` Dateien je Klasse, fester Seed. Die Vorhersage (par.3
Nr. 4) faltet nach Datei-Nummer mod 5; ihre CI erfasst die Auswertungs-, nicht die Fit-Streuung.

### par.5a Abnahme am Probe-Chunk (2026-12-22)

Daten: `data/probe_g4_chunk`, 16 Dateien (policy 5, dice 5, Ausflug 6), Netz `models/alphazero_g3-b31s1.pth`,
Manifest `models/manifest_train_g3-b31s1_p_20261220_031329.json`, Cache `.cache_b431f78adf18.h5` (30.503 Zeilen,
dabei neu gebaut von `net_search_divergence.py --allow-build`, 103 s). Artefakte:
`evaluations/artifacts/divergence_map_acceptance_nsd_probe_chunk.json` (Referenz) und
`evaluations/artifacts/divergence_map_acceptance_probe_chunk.json` (Sonde; Laufzeit 30,3 s Wanduhr, 51,7 s CPU,
6 Threads, cuda, neben einem Python-Prozess Tor 0 der Koordinator-Sitzung).

Zwei Fehler der ersten Fassung, beide durch die Index-Abnahme gefunden und behoben:
1. **Startsetzung der Handregel-Seite** traegt Phase "drafting" und kein `start_by_search`; der Filter zaehlte sie als
   Entscheid (policy: 13 von 49 Weg-C-Stellen um 1-2 verschoben). Jetzt erkannt wie `engine/py/corpus_build.py:626`
   (`is_start` an einer Policy-Aktion).
2. **Platzwahl der gewuerfelten Platte** (`dice_place`) liegt innerhalb des Schleifenschritts des Ausloesers
   (`engine/src/self_play/dome_dice.rs:610-616`, beruehrt `move_number` nicht), ist also kein eigener Index und
   keine moegliche Weg-C-Stelle (dice: 36 von 50 Stellen verschoben). Sie faellt jetzt aus Index und Grundmenge und
   wird als `dice_place_records` gezaehlt.

Ergebnis nach den Korrekturen (Einheit Drafting-Entscheide mit Suche der Hauptpartien, Grundmenge Probe-Chunk):
- Index-Abnahme: policy 49 von 49, dice 50 von 50 Weg-C-Stellen treffen (Runde, Index, Zug) genau.
- Gegen `net_search_divergence.py`: policy in ALLEN Runden 1-5 gleiches n (1.537/1.600/1.612/1.394/995) und gleiche
  mittlere KL (Differenz 0 bis zur 5. Stelle), ebenso der Anteil "nicht Favorit". Die Annahme oben, die Referenz
  zaehle in Runde 1 Startsetzungen mit, trifft fuer diese Dateien nicht zu. dice: Runden 2-5 gleich; Runde 1 hat
  genau 100 Entscheide weniger (1.338 gegen 1.438), das sind die 100 `dice_place`-Records. Ausflug: weniger n, weil
  die Sonde die Ausflug-Records herausnimmt (par.3, Grundmenge Hauptpartien).
- Pruefzaehler: `root_q_mask_mismatch` 0, `round_mismatch` 0, `root_q_value_max_abs` 3e-8.

**Pilotzahlen, KEINE Messung** (n = 49/50/30 Stellen, je Klasse 5-6 Dateien; gelesen wird erst der Lauf aus par.4):
A der Weg-C-Stellen gegen gleichverteilt 1,12 [0,93; 1,35] (policy) und 1,10 [0,87; 1,38] (dice); A der
Ausflug-Abzweigungen 1,80 [1,23; 2,46], die Gegenprobe aus par.6 Nr. 2 greift also schon hier; A_kl / A_wegc 1,86
[1,57; 2,23] (policy). Weg-C-Stellen mit genau einer Alternative: 31 % [19; 40] (policy, n = 49), 30 % [14; 46]
(dice, n = 50), beide ueber der 20-%-Schwelle aus par.6 Nr. 3.

## par.6 Leseregel (Vorschlag des Koordinators 2026-12-22, vom Nutzer bestaetigt 2026-12-22: "Leseregel bestätigen")

Die Schwellen sind Setzungen, keine gemessenen Werte; bestaetigt in dieser Fassung vor dem Lauf. Gelesen wird die CI, nicht die
Punktschaetzung.

1. **Trifft Weg C heute Diskrepanz?** A der Weg-C-Stellen gegen Bezugsmenge (a):
   - CI schliesst 1 ein: Weg C trifft Diskrepanz nur zufaellig, wie seine Ziehung erwarten laesst.
   - CI ganz unter 1: Weg C meidet Diskrepanz (zu erwarten, falls Runde 1 und fruehe Indizes wenig KL tragen).
   - CI ganz ueber 1: Weg C trifft schon heute ueberdurchschnittlich; der Spielraum fuer K7 sinkt entsprechend.
2. **Spielraum fuer K7 (Stelle nach Diskrepanz).** Massstab ist A_kl aus par.3 Nr. 2 gegen das gemessene A der
   Weg-C-Stellen:
   - A_kl / A_wegc ab 2 und Anteil "nicht Favorit" in mindestens 90 % der Partien an mindestens einem Entscheid der
     Runden 1-4: K7 hat Spielraum; Vorschlag an `PREREG_entity_deviation_excursion_benefit.md` F3, als Faktor im
     dortigen Kontrast (par.10.6), nicht als Bestand.
   - A_kl / A_wegc unter 1,3: die Diskrepanz liegt zu gleichmaessig, eine Stellenwahl nach KL bringt wenig; K7
     ruht, bis der Kontrast etwas anderes zeigt.
   - dazwischen: berichtet, kein Vorschlag.
   - Gegenprobe Ausflug: A der Ausflug-Abzweigungen muss deutlich ueber 1 liegen (der KL-Abzweig greift laut
     `PREREG_targeted_branching.md` par.7c). Liegt seine CI bei 1, ist die Kartierung oder der Knopf falsch, und
     nichts aus Nr. 2 wird gelesen, bevor das geklaert ist.
3. **Erzwungene Abweichungen.** Ab 20 % der Weg-C-Stellen mit genau einer Alternative ist das ein Bauform-Befund
   (die Auswahl unter Kandidaten laeuft dort leer); Vorschlag an F3: Stellen mit weniger als 3 legalen Aktionen
   ueberspringen oder neu ziehen. Darunter: berichtet.
4. **Spielraum fuer adaptive Sims.** Tragen die oberen 20 % der Entscheide mindestens 50 % der KL-Masse
   (Konzentration) UND erreicht die Vorhersage aus par.3 Nr. 4 eine AUC ab 0,70: Bauform C (Topf je Partie) aus
   `PREREG_adaptive_sims.md` par.3 hat einen Ansatzpunkt vor der Suche. Konzentration ohne Vorhersagbarkeit: nur
   die Bauformen A/B (Entscheid nach einem Grundbudget) kommen in Frage; dafuer ist die N-gegen-2N-Messung
   (par.2) die Quelle, nicht diese Kartierung. Keine Konzentration: adaptive Sims haben ueber diese Groesse keinen
   Hebel.

**Was keine Lesart traegt (HERLEITUNG).**
- KL(Suchziel || Prior) misst, wie weit die Suche das Netz verschiebt, nicht ob sie recht hat. Hohe KL kann auch
  Suchrauschen sein; ob sie Information ist, sagt die N-gegen-2N-Messung, nicht diese.
- Die Kartierung misst auf dem Erzeuger-Netz; ein Netz, das auf diesem Korpus trainiert ist, hat eine andere Karte.
- Ein grosser Spielraum fuer K7 ist kein Nutzen. K7 bleibt ein Faktor, der seinen Kontrast braucht.

## par.7b Erzwungene Weg-C-Stellen im ganzen g4-Korpus Seed 1 (2026-12-22, gemessen)

Auftrag: Nutzer 2026-12-22, "Erzwungene Weg-C-Stellen jetzt zählen.", vorgezogen aus dem Lauf in par.4, weil
par.3 Nr. 3 kein Netz und keinen Cache braucht. Werkzeug `tools/probes/wegc_forced_site_count.py` (Stellen und
Index-Abnahme aus `annotate_games`, jede Abweichung Abbruch). ALLE Dateien der beiden Weg-C-Klassen, keine
Stichprobe. Artefakte `evaluations/artifacts/g4_wegc_forced_sites_s1_policy.json` und `..._dice.json`; Laufzeit
1.150 s bzw. 134 s Wanduhr, je 1 Thread, die beiden Klassen parallel nebeneinander gelaufen.

GRUNDMENGE: Weg-C-Stellen (`deviation.source` wegc, `rel` 0) der Hauptpartien. EINHEIT: Anteil der Stellen, CI
Datei-Bootstrap (1.000 Ziehungen). "Genau eine Alternative" heisst `len(valid_actions) == 2` am Record der Stelle.

| Klasse | Dateien | Partien | Stellen | Index-Abnahme | genau eine Alternative | 2-5 Kandidaten | 6 Kandidaten |
| --- | --- | --- | --- | --- | --- | --- | --- |
| policy | 1.100 | 11.000 | 10.882 | 10.882 von 10.882 | 25,9 % [25,1; 26,7] | 11,9 % | 62,2 % |
| dice | 200 | 2.000 | 1.975 | 1.975 von 1.975 | 25,0 % [23,0; 26,9] | 11,2 % | 63,8 % |

Keine Stelle ohne Alternative (`no_alternative` 0 in beiden Klassen). Je Runde (policy, Anteil genau eine
Alternative): R1 24,9 % (n 4.841), R2 26,4 % (n 3.127), R3 28,1 % (n 2.027), R4 24,5 % (n 887). Von den 11.000
policy-Partien haben 118 keine Stelle; vermutlich lag der gezogene Index hinter dem Rundenende (UNGEPRUEFT).

**Welche Entscheide erzwungen sind** (gespielter Zug an den Stellen mit genau einer Alternative, policy, n 2.818):
`choose_moon_top` 2.411 (85,6 %), `dome_stack_stop` 203 und `dome_stack_peek` 150 (zusammen 12,5 %, die
Zweierwahl Aufhoeren oder Weiterziehen), `choose_return_first` 33, Rest 21. dice gleich gelagert: 441 von 493
(89,5 %) `choose_moon_top`. Umgekehrt gelesen: von allen policy-Stellen, die auf eine Mondwahl fallen (2.872),
sind 2.411 (83,9 %) Zweierwahlen.

**Lesart nach par.6 Nr. 3:** beide Klassen liegen mit der ganzen CI ueber 20 %. Das ist ein Bauform-Befund: an
rund einem Viertel der Weg-C-Stellen laeuft die Auswahl unter Kandidaten leer, die Abweichung ist dort die
Gegenwahl einer Zweierentscheidung, fast immer der Mondwahl. Vorschlag an
`PREREG_entity_deviation_excursion_benefit.md` F3 (dort par.10.7): Stellen mit weniger als 3 legalen Aktionen
ueberspringen oder neu ziehen. HERLEITUNG, nicht gemessen: ob die erzwungene Gegenwahl schadet oder nuetzt, sagt
dieser Befund nicht (Kosten je Stelle stehen in Diag-2 der Weg-C-Prereg, nicht nach Aktionsart getrennt); ein Umbau
ist ein Eingriff in `deviate.rs` und damit ein eigener Faktor, kein Bestand. Der Lauf aus par.4 zaehlt Nr. 3 auf
seiner Stichprobe noch einmal mit; massgeblich ist diese Vollzaehlung.

**Nutzer-Entscheid 2026-12-22:** kein eigener Umbau "ueberspringen" am heutigen Weg C. F3 geht in Richtung K7
(Stelle nach Diskrepanz); stellt sich die Frage dort noch, wird an Stellen unter 3 legalen Aktionen neu gezogen.
Wortlaut und Folgen in `PREREG_entity_deviation_excursion_benefit.md` par.10.7. Nachtrag desselben Tages: die
Richtung (Diskrepanz oder Vielfalt) legt erst der Trainings-Kontrast der Weg-C-Prereg (par.10.6) fest; diese
Kartierung liefert dafuer die Lage der Diskrepanz, nicht die Entscheidung. Rollen-Entscheid danach (Nutzer
2026-12-22, Wortlaut Weg-C-Prereg par.10.7): Ausflug = Diskrepanz-Arm, Weg C = umgebauter Vielfalt-Arm. Fuer diese
Kartierung heisst das: die tragende Frage ist par.6 Nr. 2 in ihrer Gegenprobe (trifft der Ausflug Diskrepanz?), K7
fuer Weg C ist entfallen; die Vollzaehlung par.7b bleibt Vorgabe fuer den Umbau.

## par.7 Stand

2026-12-22: vorregistriert, Leseregel par.6 bestaetigt. Sonde und Test geschrieben, am Probe-Chunk abgenommen
nach zwei Korrekturen am Index (par.5a). Nr. 3 (erzwungene Stellen) als Vollzaehlung gemessen: rund 25 % der
Weg-C-Stellen haben genau eine Alternative, fast immer die Mondwahl (par.7b). Der Lauf auf dem g4-Korpus Seed 1
fuer Nr. 1, 2 und 4 (par.4) wartet auf den g4-Cache und auf die Freigabe des Nutzers.

## par.8 Schluss ohne den Lauf (Nutzer 2026-12-28)

Zum Vorschlag, die Kartierung als ueberholt zu schliessen: *"Ja, schliessen"*. Der Lauf aus par.4 wird nicht gefahren.

- **Nr. 2** hat keinen Abnehmer mehr: K7 fuer Weg C ist entfallen (par.7b, letzter Absatz), der Ausflug ist aus der
  Erzeugung zurueckgebaut (Commit `2141e054`).
- **Nr. 1 und 4** nuetzen nur den adaptiven Sims (nicht gebaut, nicht in g5). Sie stehen dort als Voraussetzung
  (`PREREG_adaptive_sims.md` par.5) und werden mit dem dann aktuellen Netz gemessen; das Netz aus par.4 ist das alte
  Erzeuger-Netz g3-b31s1.
- **Nr. 3** bleibt als Messung stehen (par.7b).
- **Sonde und Test bleiben** als Messwerkzeug; `wegc_forced_site_count.py` und `deviation_dose_count.py` importieren sie.
