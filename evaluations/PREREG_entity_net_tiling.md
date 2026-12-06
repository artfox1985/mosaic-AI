<!-- STATUS: OFFEN | Frage: Kann das Netz das Tiling uebernehmen (Abschlusswahl, Steine, Chips) statt des Loesers? | Beleg: S0 (Abschluss per Netzwert, Runde 1-4) neutral im Ausgang, 204:196, Margin +0,94 bei Block-SE 0,87, verschiebt Chips nach Runde 5; Standard der Linie (par.4i, par.10.21). S0 nicht in GUI und Referee verdrahtet, im Self-Play ungeprueft; S1-S4 nicht gebaut; Runde 5 als eigene Stufe SR5 registriert (Aufzaehlung mit echtem Endstand, par.4i-c), am 2026-12-06 nach g3 verschoben; S1-S3 als Kette g2-b16/b23/b24 auf der zweiten Maschine, Abnahmen registriert (Stammdatei par.9b, par.4i-a). -->
# Entity-Linie: Netz-Tiling (Ast N, Stufen S0-S4)

## par.0 Herkunft und Zaehlweise

Ausgelagert am 2026-12-01 aus `PREREG_entity_search_generations.md` (Stammdatei der
Entity-Linie), Text unveraendert verschoben. **Die Absatznummern sind die der Stammdatei
und linienweit eindeutig**: ein `par.X`, das hier nicht steht, steht in der Stammdatei oder
in einer Schwester-Prereg; der Wegweiser ist Stammdatei par.4a. Verweise im Baum auf
`PREREG_entity_search_generations.md par.X` loesen ueber diesen Wegweiser auf.
Messkonvention ("SPRT wie Tor 1"): Stammdatei par.7a.

**Durchsicht 2026-12-01 (Stammdatei par.9b; V2 ENTSCHIEDEN 2026-12-01: Fruehstopp bleibt, Nichtunterlegenheits-Fragen laufen gespiegelt, Stammdatei par.7a):** S0 hatte als
Zweck "Spielraum und Tauglichkeit zeigen" und keine vorab registrierte Uebernahmeregel (V2);
vor dem ersten Self-Play mit der Linien-Spec sind die zwei offenen Punkte aus par.10.21 zu
klaeren (S0 in `py.rs`/Referee, S0 im Self-Play; Stammdatei par.9c).

## par.4i Ast N: Netz-Tiling (registriert 2026-12-01, Entwurf; Nutzer: S0 zuerst)

Nutzer 2026-12-01: Tiling ueber das Netz statt ueber den Loeser, mit Minisuche statt reiner
Selbstnachahmung; Bonuschips sind die eigentliche Entscheidung (mehrstufig, Chips bleiben ueber
Runden, `docs/engine_manual.md` "Spending Bonuschips"). Kartierung (Agent, nur gelesen; die drei
tragenden Punkte vom Koordinator nachgeprueft):
- Der Loeser maximiert nur die Rundenpunkte (`tiling_solver.rs` um 47-94) und nimmt in
  `best_first_step_inner` einen Schritt nur bei strikt hoeherem Wert, Start `End` mit -inf
  (`tiling_solver.rs:873-899`): ein Chip-Schritt, der in der Runde mindestens gleich viel bringt,
  gewinnt gegen das Aufhoeren; der Wert gesparter Chips fuer spaetere Runden kommt nicht vor.
- Tiling-Records tragen heute kein Policy-Ziel: `pol_w = 1` nur fuer Drafting und gesuchte
  Startsetzung (`engine/py/corpus_dataset.py:1916-1920`); die Tiling-ID kennt `space_index` nicht
  (`features.rs` um 2214, Agentenbefund).
- Der Loeser steckt auch im Netzeingang (`features.rs:1407` `solve_round_final_score` fuer
  `estimated_score`, dazu die Tiling-Projektion); Netz-Tiling spart den Loeser-Kostenanteil deshalb
  nur zum kleinen Teil (Herleitung des Agenten aus par.10.12/10.13, ungeprueft).
- Regelfrage geklaert (Nutzer 2026-12-01: Pflicht geht vor): die Engine erzwingt "passende obere
  Reihe zuerst" bereits auf allen Pfaden: `validate_tiling_action` (`round_end.rs:178-196`), vom
  Zugerzeuger `generate_tiling_actions` je Aktion aufgerufen (`round_end.rs:707`) und im Spielzug
  (`game.rs:1455`). Der Agentenbefund "Engine erlaubt Sperren durch Vorziehen" ist damit WIDERLEGT.

**Stufen (je fuer sich gemessen):**
- **S0 (zuerst, ohne neue IDs):** Spec-Knopf je Seite fuer Runde 1-4: Wahl des Tiling-Abschlusses
  per Netzwert ueber ALLE Abschluesse, einschliesslich "Aufhoeren mit uebrigen Chips" (neue Funktion
  neben `collect_tilings`, Bestand unveraendert, Anker hv1 unberuehrt). Arena g1 mit S0 gegen g1
  @400, gepaart, Blockgroesse 5, SPRT; Kennzahlen: die sechs, Tiling-Punkte je Runde, Chips
  eingesetzt/gehalten. Zweck: Spielraum und Tauglichkeit des Wertkopfs zeigen, bevor der Aktionsraum
  waechst.
- **S1:** Netz legt Steine, 36 Zell-IDs (6x6, passend zu den 36 Zell-Token des Entity-Netzes),
  Imitation des Loesers, Warmstart g1; Abnahme offline (Treffer gegen den Loeser) und Arena
  (Nichtunterlegenheit ueber die Margin).
- **S2:** Minisuche (Gumbel ueber alle Kinder, Arme 8/16/32 Sims), Policy-Ziel completed-Q.
- **S3:** Chips zerlegt nach dem Muster K2: Reihe (395-400), Chip-Arten (15 IDs nach Farbsignatur),
  Abschluss (1 ID), Aufhoeren auch bei offener Chip-Option; Eingangsblock fuer die offene Stufe und
  den Restvorrat an Chips (heute nicht im Eingang).
- **Zuordnung in g2 (Nutzer 2026-12-03):** S1 = Arm g2-b16, S2 = g2-b23, S3 = g2-b24, als Kette (jede Stufe gegen
  die vorige); Ziel: Netz-Tiling in g3 komplett (`PREREG_entity_g3_window.md` par.3, Fenster `PREREG_entity_g2_window.md` par.5b).
- **S4:** Self-Play-Generation mit Netz-Tiling in den Records. Dabei fallen die beiden Loeser-Eingaben weg (`estimated_score`, `features.rs:1407`, und die Tiling-Projektion, 90 Werte, `features.rs:600-632`): sobald das Netz legt, zeigen sie, was der LOESER tun wuerde, nicht das eigene Tiling (Nutzer 2026-12-01: *"ja. brauchen wir dann ja nicht mehr. wird dann nur noch im gui spiel verwendet"*). Neue Eingabebreite, Eingabeschicht startet frisch; Arena mit gegen ohne. Der Loeser bleibt fuer die Anzeige in der GUI (und fuer den Anker hv1).
Runde 5: es gibt KEINEN exakten Loeser (Nutzer 2026-12-01, Korrektur; Drafting in Runde 5 sucht das Netz, Spec `r5_net_solver` 0). Das Tiling in Runde 5 waehlt heute `best_first_step_round5` (`tiling_solver.rs` um 1131-1142): aus den nach RUNDENpunkten vorsortierten Top-K-Abschluessen (`MAX_TILING_LEAVES`) den mit hoechster Summe aus Rundenpunkten und Endwertung, unter Knotenbudget; das ist abgeschnitten, nicht exakt. Weil die Partie nach dem Tiling in Runde 5 endet, sind die Blaetter dort terminal: eine Minisuche kann jeden Abschluss mit der echten Endmargin bewerten, ohne Wertkopf. Runde 5 gehoert damit in Ast N (eigene Stufe, Blattwert = echte Margin).
Aktionsraum am Ende rund 415 -> 467, damit alle Caches neu (NUM_ACTIONS im Cache-Schluessel). Ein
groesseres Netz ist laut Herleitung nicht erkennbar noetig; Pruefung erst bei Unteranpassung in S1.

**S0 ENTSCHIEDEN (Nutzer 2026-12-01: *"ja, S0 wird Standard der Linie"*, nach par.10.21: 204:196, Margin +0,94, Block-SE 0,87; spart Chips in R2-R4 und holt in R5 +1,96 Tiling-Punkte):** die Netz-Wahl des Tiling-Abschlusses in Runde 1-4 ist Standard der Entity-Linie; Linien-Spec ab jetzt `models/entity_line_tiling_s0.spec.json` (R2-Sims plus `tiling_value_select` 1). Damit entfallen fuer die Linie in Runde 1-4 die Tiling-Zweige Spaltenbau/Vorzug, Plattengewicht, Huelle im Tiling und der alte Netz-Stichentscheid. Nicht verdrahtet sind S0 in `py.rs` (GUI) und im Referee (Agentenbefund). Runde 5 bleibt beim Bestand; die Chips, die S0 spart, setzt dort der Bestand ein.

## par.4i-b Bauplan S1 (g2-b16) (Entwurf 2026-12-03, Nutzer: *"Ja, S1 planen"*; nichts gebaut)

**Kartierung** (Agent, nur gelesen; die tragenden Stellen vom Koordinator nachgelesen, markiert mit "geprueft"):
- Die heutige Tiling-ID `274 + pattern_row*9 + slot_row*3 + slot_col` (`features.rs:2226`) kennt `space_index` nicht.
  Der Validator erzwingt `slot_row = pattern_row/2` und `space_index` aus zwei Werten (`round_end.rs:164-176`, geprueft):
  von den 54 IDs kommen nur 18 vor, die beiden Spaces einer Platte fallen auf dieselbe ID. Die Zielzelle ist
  `row6 = slot_row*2 + space_index/2`, `col6 = slot_col*2 + space_index%2` (`round_end.rs:402-403`, geprueft); die
  36 Zellen bilden die legalen Platzierungen eindeutig ab.
- Tiling-Records tragen Ziel und Maske schon (`policy[0].action` mit `space_index`, `valid_actions`), aber
  `pol_w = 0` ausser im Drafting und bei gesuchter Startsetzung (`corpus_dataset.py:2029-2033`, geprueft).
- Policy-Kopf des Entity-Netzes ist linear ueber NUM_ACTIONS (`neural_net.py:1861-1868`, geprueft); der Warmstart fuellt
  neue Ausgangszeilen mit Nullen auf (`train.py:2229-2245`, geprueft). Praezedenz fuer das Wachsen: 406 -> 414 -> 415
  mit Tor `EXTENDED_NODES_MIN_POLICY_WIDTH` (`net_mcts.rs:76`, Agentenbefund).
- Tiling-Entscheid: `self_play.rs` um 3066-3082 waehlt S0 oder den Loeser (geprueft), Arena-Pfad ohne Record um
  7689-7713 (Agentenbefund). Legale Platzierungen je Schritt hoechstens 6 (eine Musterreihe x 3 Slots x 2 Spaces,
  Herleitung aus `generate_tiling_actions`, nicht gemessen).

**Entwurf (Vorschlaege des Koordinators, vor dem Bau zu bestaetigen):**
1. **Aktionsraum:** 36 Zell-IDs ANGEHAENGT, `415 + row6*6 + col6`, NUM_ACTIONS 415 -> 451. Die alten IDs 274-327 bleiben
   unveraendert (Masken alter Korpora); kein Umwidmen, weil die Cache-Schluessel nur NUM_ACTIONS tragen, nicht die
   Kodierung. Die Chip-IDs kommen mit S3 (eigenes Anhaengen), nicht vorab reserviert.
2. **Was S1 entscheidet:** nur WELCHE Zelle. Ob platziert, Chips gesetzt oder beendet wird, entscheidet weiter S0 (Runde
   1-4) bzw. der Bestand (Runde 5). Damit ist die Treffer-Metrik eindeutig (nur Schritte, an denen S0 platziert) und die
   Zuordnung sauber; Chips und Aufhoeren sind S3.
3. **Lernziel:** Tiling-Records mit `tiling_choice.chooser == "s0"` und Platzierungsschritt bekommen `pol_w = 1`
   (One-hot auf die Zell-ID, Maske = legale Zell-IDs); Loeser-Records (Runde 5) und Chip-/Endschritte `pol_w = 0`.
   Hinter einem env-gekoppelten Knopf, der in BEIDE Cache-Schluessel geht (Monolith und Val-Cache). Die g2-Records reichen,
   keine neue Erzeugung.
4. **Spielen:** Spec-Feld je Seite `tiling_policy` (0/1, fehlt = Bestand, bitgleich); wirkt nur bei Netzen mit
   Policy-Breite >= 451 (neues Tor nach dem Muster `net_supports_extended_action_nodes`). Wahl per argmax der Logits ueber
   den legalen Zell-IDs, ohne Suche; Runde 1-4, beide Pfade (mit und ohne Record). Record: `tiling_choice.chooser = "s1"`
   (das Feld ist aus dem Paritaets-Hash genommen).
5. **Nicht in S1:** GUI (`py.rs`) und Referee (kennen schon S0 nicht), Zell-Token-Kopf (linearer Kopf reicht fuer 36
   Zeilen; ein Token-Kopf waere neue Architektur mit ONNX- und Rust-Leser-Aenderung).
6. **Nebenarbeit:** `export_onnx.py` liest die Policy-Breite aus dem Checkpoint statt aus `config.NUM_ACTIONS` (sonst sind
   415er-Checkpoints nach dem Umstieg nicht mehr exportierbar); Python-Spiegel von `action_to_id` (`neural_net.py` um
   1014-1089) und Spiegeltest; Vertrags-Fixture `feature_contract_v1.txt` und die festen 415-Asserts (`game.rs:1905`,
   `stack_stop_tests.rs:544`, `features.rs:3318`) nachziehen.

**Arbeitspakete:**
- P1 Rust (nur schreiben, solange hier gemessen wird): Zell-IDs, Tor, Spec-Feld, Tiling-Zweig beider Pfade, Tests
  (Zell-ID-Bijektion, argmax nur ueber legale Zellen, ohne Feld bitgleich).
- P2 Python: NUM_ACTIONS, Spiegel, `pol_w`-Knopf mit Cache-Schluessel, Export-Breite, Tests.
- P3 Bauen und Pruefen (nur ohne Messlauf; gemeinsam mit g2-b13 und g2-b14, Paket `PREREG_entity_g2_window.md` nach par.5b): Lib-Suite, `cargo test --release --no-run`, Paritaets-Fixture ohne
  Neuerzeugung, Anker-Invarianz (`/mosaic-anchor-invariance`), Wheel; das Wheel geht auf die zweite Maschine.
- P4 zweite Maschine: Cache mit Tiling-Zielen, Training g2-b16 (Warmstart vom g2-Netz, 2 Seeds, A1 als Standardschritt),
  Abnahmen nach Stammdatei par.9b (offline Treffer gegen S0 auf dem Val-Satz, gespiegelte Arena g2-Netz+S0 gegen
  g2-Netz+S1).

## par.4i-a Abnahmeregeln S2 (g2-b23) und S3 (g2-b24) (registriert 2026-12-03, VOR Bau und Lauf)

Nutzer 2026-12-03: *"trag die abnahmeregeln fuer b23 und b24 ein. s1 bis s3 kann dann auf der zweitmaschine seperat
laufen"*. Die Regeln fuer S1 (g2-b16) stehen in der Stammdatei par.9b ("R3 fuer S1 GEAENDERT") und gelten unveraendert.
S1 bis S3 laufen als eigener Strang auf der zweiten Maschine; die Exklusivitaetsregeln gelten dort je Maschine.

**Gemeinsam fuer beide Arme:**
- Kette: jede Stufe wird gegen die VORIGE gemessen (S2 gegen S1, S3 gegen S2), gleiches g2-Netz, gleiche Linien-Spec bis
  auf den Tiling-Teil. Startet eine Stufe, ohne dass die vorige bestanden hat, ist das ein Regelbruch.
- Arena nach Messkonvention par.7a GESPIEGELT: Referenz (vorige Stufe) Seite A, Kandidat Seite B, 400 Sims, Blockgroesse 5,
  SPRT p0 0,50 gegen p1 0,65, Deckel 200 Paare je Seed, 2 Seeds (Nutzer 2026-12-03 *"Ueberall 2 Seeds"*), `--log-games`.
- **Bestanden = "nicht deutlich schlechter"** wie S1 und Ast M: kein Seed auf H1, gepoolter Block-z > -1,96 und das
  Margin-KI nicht ganz unter -3 Punkten je Partie. Ein Seed auf H1 oder z <= -1,96: nicht bestanden, Nutzer-Entscheid.
- Pflichtberichte zusaetzlich zu den sechs Standard-Kennzahlen: Tiling-Punkte je Runde (Einheit Punkte je Partie,
  gepaart, Block-SE), Chips eingesetzt und in der Hand beim eigenen `EndTiling` je Runde und am Spielende (Werkzeug
  `tools/probes/tiling_s0_from_arena.py`, ggf. erweitert), Anteil der Tiling-Schritte mit anderem Schritt als die
  Referenz, Wanduhr je Partie (`laufzeit`-Block).
- Runde 5 bleibt in beiden Armen beim Bestand (`best_first_step_round5`, par.4i); Netz-Tiling in R5 ist eine eigene
  Stufe und nicht Teil von b23/b24.

**g2-b23 (S2, Minisuche, Policy-Ziel completed-Q):**
1. Vorab, ohne Training: Sims-Stufe der Minisuche aus den Armen 8/16/32 (par.4i) per Arena der Suchstufen auf dem
   S1-Netz waehlen, kleinste Stufe, die gegen 32 nicht deutlich schlechter ist (gleiche Regel wie oben). Die gewaehlte
   Stufe traegt Training und Abnahme.
2. Offline auf dem zurueckgehaltenen Val-Satz (wie S1): Wert-Brier je Runde gegen S1 mit Datei-Bootstrap, keine Runde
   signifikant schlechter (Regel wie Wertziel par.10.36); berichtet, nicht entscheidend: Kreuzentropie der Tiling-Policy
   gegen das completed-Q-Ziel.
3. Arena wie oben, S2 gegen S1.

**g2-b24 (S3, Chips zerlegt, neuer Eingangsblock):**
1. Offline auf dem Val-Satz: Treffer des Chip-Entscheids (Reihe, Chip-Art, Aufhoeren) gegen das Ziel des Trainings,
   getrennt nach Runde (Einheit Anteil der Chip-Entscheide); Wert-Brier je Runde gegen S2, keine Runde signifikant
   schlechter. Weil Eingang und Aktionsraum wachsen, startet die Eingangsschicht fuer den neuen Block frisch; der Brier
   wird erst nach dem vollen Training verglichen.
2. Arena wie oben, S3 gegen S2. Zusaetzliche Pflichtgroessen: Chips am Spielende ungenutzt (Einheit Chips je Partie),
   Chip-Komplettierungen je Runde.
3. Besteht S3, ist das Netz-Tiling fuer Runde 1-4 vollstaendig (Steine, Abschluss, Chips); S4 (Self-Play mit
   Netz-Tiling, Loeser-Eingaben fallen weg) ist dann der g3-Schritt (`PREREG_entity_g3_window.md` par.3).

## par.4i-c Stufe SR5: Tiling in Runde 5 mit echten Endblaettern (g2-b50) (registriert 2026-12-05, VOR Bau und Lauf)

**VERSCHOBEN NACH g3 (Nutzer 2026-12-06: *"Schieb g2-50 nach g3"*):** in g2 weder Bau noch Lauf; Wiederaufnahme
`PREREG_entity_g3_window.md` par.2 Nr. 2, dort mit neuer g3-Kennung. Der Text unten gilt als Bauform weiter.

Nutzer 2026-12-05, auf den Hinweis, dass Runde 5 in par.4i nur als Absicht steht und in der Zaehlung S1 bis S4
des g3-Ziels fehlt: *"Ja, registrieren."* Die Stufe heisst SR5 (nicht S5: das Kuerzel ist in `docs/` anders belegt).

- **Frage:** waehlt eine Aufzaehlung ALLER Abschluesse des eigenen Tilings in Runde 5, bewertet am echten Endstand,
  besser als der Bestand, der nur die nach Rundenpunkten vorsortierten Top-400 ansieht?
- **Stand (geprueft 2026-12-05):** Bestand ist `best_first_step_round5` (`engine/src/tiling_solver.rs:1317`) ueber
  `MAX_TILING_LEAVES` = 400 (`tiling_solver.rs:920`), abgeschnitten, nicht exakt. Fuer S0 gibt es bereits eine
  Aufzaehlung aller Abschluesse einschliesslich "aufhoeren mit uebrigen Chips" (`CompletionEnumeration`,
  `tiling_solver.rs:1187-1195`), mit Budget (`VALUE_SELECT_NODE_BUDGET` 20.000 Schritte,
  `VALUE_SELECT_MAX_COMPLETIONS` 512 Abschluesse) und zwei Marken, die sagen, ob die Menge vollstaendig ist
  (`budget_exhausted`, `cap_hit`).
- **Bauform:** Spec-Knopf je Seite, Default aus (Bestand und Anker unberuehrt). In Runde 5 zaehlt die Stufe die
  Abschluesse mit der S0-Aufzaehlung auf und waehlt den mit dem hoechsten eigenen ENDSTAND (Rundenpunkte plus
  Endwertung, dieselbe Rechnung wie das Spielende). Kein Netz, kein Wertkopf. Die Wahl ist genau dann exakt, wenn
  keine der zwei Marken gesetzt ist; sonst ist sie die beste unter den gefundenen, und der Fall wird gezaehlt. Ob
  die Deckel fuer Runde 5 angehoben werden, entscheidet Schritt 1.
- **Annahme, beim Bau am Regelwerk zu pruefen (`docs/engine_manual.md`, nicht ableiten):** der eigene Endstand
  genuegt als Blattwert fuer die Margin, weil das Tiling des Gegners vom eigenen Abschluss nicht abhaengt (getrennte
  Bretter; so begruendet fuer S0 in `engine/src/self_play.rs`, Doc-Kommentar von `value_select_win_prob`, Zeile 2871). Gibt es in der
  Endwertung eine Groesse, die beide Spieler koppelt, muss das Blatt die Margin selbst rechnen.
- **Schritte:**
  1. **Offline, ohne Arena:** auf den Tiling-Stellungen der Runde 5 aus vorhandenen Arena-Logs (z.B. die 800
     Partien der Arena g2-b41) je Stellung Bestand gegen Aufzaehlung. Berichtet: Anteil der Stellungen mit
     vollstaendiger Aufzaehlung, Anteil mit anderer Wahl als der Bestand, mittlerer Endstand-Gewinn in Punkten je
     Stellung und je Partie, Kosten (Schritte, Wanduhr je Stellung). Grundmenge: eigene Tiling-Entscheide in Runde
     5; Einheit Punkte Endstand. Ist der Gewinn je Partie kleiner als 0,2 Punkte und die Aufzaehlung nicht billiger
     als der Bestand, endet die Stufe hier als Nullbefund (Schwelle = rund ein Viertel des Block-SE der S0-Arena,
     0,87 Punkte, par.10.21).
  2. **Arena** nur nach Schritt 1: gepaart auf demselben Netz und derselben Linien-Spec bis auf den Knopf, Bestand
     Seite A, SR5 Seite B, 400 Sims, Blockgroesse 5, 2 Seeds, feste 200 Paare je Seed, `--log-games`.
     **Uebernommen wird SR5**, wenn es nach der Regel aus par.4i-a "nicht deutlich schlechter" ist (kein Seed auf
     H1 der Gegenrichtung, gepoolter Block-z > -1,96, Margin-KI nicht ganz unter -3 Punkten): eine exakte Wahl
     ersetzt eine abgeschnittene auch ohne messbaren Vorteil, solange sie nichts kostet. Pflichtberichte wie
     par.4i-a (Tiling-Punkte je Runde, Chips eingesetzt und am Ende ungenutzt, Wanduhr je Partie) plus die sechs
     Standard-Kennzahlen.
- **Verhaeltnis zu S1 bis S4:** SR5 braucht kein Training und haengt nicht an der Kette; es kann vor S1 gemessen
  werden. In S4 (Self-Play mit Netz-Tiling) spielt Runde 5 mit SR5, wenn es uebernommen ist. Ob Tiling-Zeilen der
  Runde 5 dann ein Policy-Ziel bekommen (One-hot auf die exakte Wahl), ist NICHT Teil dieser Stufe.
- **Kennung:** g2-b50 (Arena-Arm ohne Training; am 2026-12-05 frei, `git grep` ueber `evaluations/`, `docs/`,
  `models/`, `tools/`).

## par.10 Ergebnis

### par.10.21 Netz-Tiling S0 (2026-12-01, Agent)

Bau: Commit `eedf4491`. Spec-Feld je Seite `tiling_value_select` (0/1, fehlt = Bestand), gelesen in
`net_mcts.rs` `SearchConfig::from_spec_file`, wirksam in der vereinheitlichten Spielschleife
(`self_play.rs` Tiling-Zweig, Arena und Self-Play-Records; NICHT `py.rs::ai_tiling_step`, NICHT
Referee). Runde 1-4, Netzseite: `tiling_solver.rs` `enumerate_tiling_completions` zaehlt alle
Abschluesse der Tiling-Phase auf (neben `collect_tilings`, Bestand unveraendert). Abschluss ist JEDER
Knoten ohne offene Platzierung (dort erlaubt die Engine `EndTiling`, `game.rs` `end_tiling`), also
auch "Chips behalten" und "keine Chips einsetzen"; Chip-Schritte ueber alle `chip_allocations`;
Zustands-Gedaechtnis (`CompletionKey`: Zellbelegung, Musterreihen, Chips nach Farbsignatur,
`tiled_max_row`, Punkte) gegen Reihenfolge-Dubletten. Budget 20.000 angewandte Schritte und 512
Abschluesse. Bewertung je Abschluss: P(Sieg) = (value + 1) / 2 aus Sicht des Spielers
(`self_play.rs` `value_select_win_prob`, Ausgang `value` ueber den K7-Namensleser, beim WDL-Kopf
2 x softmax[1] - 1), bewertet wird der Zustand NACH dem eigenen Abschluss, vor `EndTiling` und ggf.
vor dem Tiling des Gegners (derselbe Zustand wie im Bestands-Stichentscheid; fair, weil der
Gegner-Teil fuer alle Kandidaten gleich ist). Gespielt wird der erste Schritt des besten Abschlusses,
Neuplanung je Schritt. S0 ersetzt in Runde 1-4 alle Zweige von
`best_first_step_exact_or_valued_envelope` (Spaltenbau/Vorzug, Plattengewicht, Huelle,
Netz-Stichentscheid); Runde 5 bleibt Bestand. Tests: drei neue in `tiling_solver.rs` (Halte-Abschluss
mit `End` als erstem Schritt in der Konstruktion von `greedy_chip_alloc_tradeoff_in_contention`,
den der Bestand nicht kennt; Wahl "Chips halten" bei passender Bewertung; kein `End` bei offener
Platzierung), Spec-Leser-Test in `net_mcts.rs`. Ohne Feld bitgleich: Lib-Suite 924 Tests gruen,
`--no-run` gruen, Paritaets-Fixture gruen ohne Neuerzeugung, Anker `hv4_anchor` Drift und
Konservierung gruen. Zaehler je Partie: Logzeile `[tiling_s0]`, Auswertung
`tools/probes/tiling_s0_from_arena.py`.

**Arena g1 S0 gegen g1 Linie R2:** beide `alphazero_entity-g1k_brierbest.onnx`, B mit
`v35-b16_brierbest_node_sims_r2.spec.json`, A mit derselben Spec plus `tiling_value_select: 1`
(`models/entity_line_tiling_s0.spec.json`), eigene Inferenz, Blockgroesse 5, Seed 20261791 (der
vorgesehene 20261741 ist der Seed des Self-Play-Probelaufs `policy-tb2` in
`models/v35_probes2.recipe.json`, daher gewechselt),
`evaluations/artifacts/paired_g1k_tiling_s0_vs_line_s20261791.json`: **204:196** (200 Paare =
harter Deckel, SPRT ohne Entscheid, LLR -2,16), McNemar p = 0,72 (Sweeps 38:34, Splits 128). Punkte
48,23 gegen 47,29, **Margin +0,94 je Partie** (Block-SE 0,87, 40 Bloecke a 10 Partien, z rund +1,1).
Sechs Kennzahlen (`arena_columns_paired_g1k_tiling_s0_vs_line_s20261791.json`,
`plate_points_from_arena.py`): Reihen: lange Reihen 3,19 gegen 3,19 (Fuellstands-Verteilung je
Musterreihe nicht erhoben); Spalten: volle 0,81 gegen 0,73 (+- 0,07 je Seite), Spalten >= 4 2,24 gegen
2,25, Huelle H 0,537 gegen 0,538; Strafleiste 10,19 gegen 9,89 (gepaart +0,30 [-0,45; +1,05]);
Plattenpunkte gepaart +0,10 [-0,53; +0,73], kein Kriterium mit KI ohne 0 (Vertikale Reihen +0,63
[-0,20; +1,46], Mehrfarbige Felder -0,28, Eckplatten -0,23); Platzierungspunkte +0,89 [-0,12; +1,89].

**Tiling-Punkte je Runde** (Score-Zuwachs aus Platzierungen inkl. Spezialfeld-Bonus, Grundmenge 400
Partien je Seite, Einheit Punkte je Partie; Differenz A - B gepaart, Block-SE ueber 40 Bloecke):
R1 1,97 / 2,06 (-0,09, SE 0,02), R2 6,99 / 7,56 (-0,57, SE 0,10), R3 11,60 / 11,97 (-0,37, SE 0,23),
R4 14,88 / 14,81 (+0,07, SE 0,42), R5 19,05 / 17,09 (**+1,96, SE 0,35**); gesamt 54,49 / 53,49
(+1,00, SE 0,52). **Chips:** eingesetzt je Partie A 7,48, B 7,84; in der Hand beim eigenen
`EndTiling` (Einheit Chips je Partie) R1 1,96 / 1,92, R2 2,81 / 2,20, R3 3,33 / 2,11, R4 3,58 / 2,15
(+1,43, SE 0,13), am Spielende 2,52 / 2,16 (+0,36, SE 0,12). S0 spart in R2-R4 Chips (R2-R4 je
0,2-0,6 Chips weniger eingesetzt) und setzt sie in R5 ein (3,06 gegen 2,00).

**S0-Zaehler** (Grundmenge 7.274 Tiling-Schritte der S0-Seite in R1-4, 18,2 je Partie): Abschluesse
je Entscheid 18,2 im Mittel (R1 1,2, R2 6,4, R3 20,0, R4 37,3), Maximum 512; Schrittbudget nie
gerissen, Obergrenze 512 in 42 Entscheiden (0,58 Prozent). Erster Schritt anders als der Bestand
in 688 Entscheiden (**9,5 Prozent**; R1 6,2, R2 8,9, R3 11,0, R4 10,2), in allen 688 auch im
Ergebnis (gewaehlter Abschluss vom Bestandsschritt aus nicht mehr erreichbar). Gewaehlter Abschluss
haelt nutzbare Chips (noch eine Reihe per Chips komplettier- und platzierbar) in 832 Entscheiden
(11,4 Prozent). Laufzeit 4.398,6 s, 10 Threads, **11,00 s je Partie** (R2 gegen gleichmaessig
par.10.20: 10,42; GPU durch Fremdtraining belegt, CPU exklusiv).

**Verdikt: S0 ist neutral im Ausgang, mit sichtbarer Verhaltensaenderung.** 204:196, Margin +0,94
+- 0,87, kein Befund. Der Wertkopf waehlt in rund jedem zehnten Tiling-Schritt anders als der
Loeser und verschiebt Chips von R2-R4 nach R5: Tiling-Punkte R2-R3 rund -0,9 je Partie, R5 +1,96
(z rund 5,5), netto +1,00 (z rund 1,9). HERLEITUNG: der Wertkopf erkennt den Wert gesparter Chips,
bezahlt ihn aber mit fruehen Punkten, und netto bleibt am Ausgang nichts Messbares. Nicht geprueft:
S0 im Self-Play (Records waeren policy-frei), S0 in `py.rs`, ein Bewertungsmix aus Wertkopf und
Rundenpunkten.


## par.12 Wiedervorlage: Orakel-Metriken (uebernommen 2026-12-02 aus `PREREG_entity_measurement_methods.md` par.4h)

Die Orakel-Metriken (Policy-Metriken gegen ein Orakel aus tiefer Suche auf korrigierten Stellungen, im Tiling von
Runde 5 mit terminalen Blaettern) sind nicht gebaut. Sie waren fuer die Zeit NACH dem Netz-Tiling vorgesehen; Wortlaut
und Bauform stehen in `PREREG_entity_measurement_methods.md` par.4h. Wiedervorlage, sobald S1 steht.
