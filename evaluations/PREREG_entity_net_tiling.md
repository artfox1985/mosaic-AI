<!-- STATUS: ENTSCHIEDEN | Frage: Kann das Netz das Tiling uebernehmen (Abschlusswahl, Steine, Chips) statt des Loesers? | Beleg: S0 (Netzwert waehlt unter allen Abschluessen) ist Standard (par.10.21). S4 ohne Loeser-Eingaben bricht in g3 ein: g3-b14 -6,65, mit ST -6,19 (par.4i-f). DAgger: g3-b20 gegen Lehrer g3-b18 S0 -7,74 (par.4i-h-3), Runde 1 und volles Fenster (3f) negativ (par.4i-h-4); D3-Modul -8,44, Luecke nicht in der R1-R4-Wahl; Vorschau mit Reihen-Info auf den Token lernbar: 92,5 % exakt, R2 0,979 (Schritt A, Nutzer-Entscheid, par.4i-h-8); Hebel H1/H2/H3 tragen nicht (par.4i-h-5). Reihen-Info auf den Token (g3-b30, ohne Loeser-Eingaben) TRAEGT: gepaart +9,97 gegen g3-b20 (z 10,5), gegen g3-b18 +4,74 (z 7,4), 80 Bloecke (par.4i-h-8); gegen die eingefrorene Tessa v35-b16 +15,94 / +16,85 je Seed (z 12,0 / 16,4, par.4i-h-11). Arm S am g3-b30 traegt: +5,66 je Partie (z 8,9, par.4i-h-12); Formel 2 kein Nachweis (par.4i-h-13). -->
<!-- OFFEN: keine -->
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
- ~~Kette: jede Stufe wird gegen die VORIGE gemessen (S2 gegen S1, S3 gegen S2), gleiches g2-Netz, gleiche Linien-Spec bis
  auf den Tiling-Teil. Startet eine Stufe, ohne dass die vorige bestanden hat, ist das ein Regelbruch.~~
  **KETTENREGEL GEFALLEN (Nutzer 2026-12-11: *"ja, kettenregel faellt, registrieren"*; Begruendung par.4i-e,
  "ERGEBNIS t19").** S1 wird nur offline abgenommen; S2 wird direkt gegen S0 gemessen (Referenz = dasselbe Netz mit
  S0, Seite A). Gegen welche Referenz S3 gemessen wird, ist NICHT entschieden (Nutzer-Entscheid vor dem Lauf von
  S3). Regel "nicht deutlich schlechter" und Pflichtberichte unveraendert.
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
- **NACHTRAG 2026-12-11 (Nutzer im Chat der zweiten Maschine, `tools/chains/entity_g2_b16_report.md` Abschnitt 8
  Nr. 2-5; registriert auf *"ja, kettenregel faellt, registrieren"*):**
  - **SR5 ist nicht exakt.** Nutzer: *"nur ist es nicht exakt. weil du hast noch bonuschips und dann gehen die die
    schritte aus"*. Exakt ist der Wert eines fertigen Abschlusses (Runde 5 endet die Partie), die WAHL nur, solange
    weder `budget_exhausted` (20.000 Schritte) noch `cap_hit` (512 Abschluesse) greift; mit Bonuschips kann beides
    reissen. Haeufigkeit nicht gemessen. Die Frage oben ("ALLER Abschluesse") ist entsprechend zu lesen.
  - **Schwerpunkt neu.** Nutzer: *"ich wuerde mich in sr5 mehr darauf fokussieren"*: SR5 wird als GEFUEHRTE Suche
    ueber das Tiling der Runde 5 gebaut (Netz-Prior ueber Zellen und, ab S3, Chips; Blattwert = echter Endstand, kein
    Wertkopf). Die blinde Aufzaehlung bleibt als Vergleichsarm. Voraussetzung fuer die Chip-Fuehrung ist S3.
  - **Schritt 1 erweitert:** zusaetzlich der Anteil der Runde-5-Entscheide mit gerissenem Budget und, in diesen
    Faellen, der Endstand-Abstand zwischen gefundener Wahl und einer Wahl mit grossem Budget (Grundmenge eigene
    Tiling-Entscheide in Runde 5, Einheit Punkte Endstand).
  - **Annahme oben BESTAETIGT** (Nutzer: *"das ist korrekt. das tiling ist unabhaengig vom gegner"*): der eigene
    Endstand genuegt als Blattwert.
  - **Tiebreak** (Nutzer: *"tiebreak geht ueber den startspielerstein"*; laut Bericht geprueft an
    `docs/engine_manual.md` Zeile 228-230 und `engine/src/game.rs:744-750`, vom Koordinator nicht nachgelesen): der
    Stein ist beim Tiling der Runde 5 vergeben, der hoechste eigene Endstand maximiert Margin und Siegchance
    zugleich; keine Sonderbehandlung im Blattwert.

## par.4i-d Stufe ST: Drafting-Suche laeuft ins eigene Tiling weiter (registriert 2026-12-07, VOR Bau und Lauf; fuer g3)

Nutzer-Thema vom 2026-12-07 (zuerst notiert in `tools/chains/entity_g2_package_report.md` Abschnitt 7), Zuschnitt
abgestimmt und freigegeben am selben Tag (Nutzer: *"ja kannst registrieren"*). Kuerzel ST: am 2026-12-07 in den
`PREREG_entity*.md` frei (Grep).

- **Frage:** spielt die Linie besser, wenn die Drafting-Suche an der Tiling-Grenze der laufenden Runde nicht endet,
  sondern das EIGENE Tiling im Baum weiterlegt?
- **Stand (geprueft 2026-12-07):** jeder Knoten ausserhalb des Draftings ist heute Blatt
  (`engine/src/net_mcts.rs:4840`, `terminal = state.phase != Phase::Drafting`) und bekommt einen Netzwert auf dem
  Zustand VOR dem Tiling; kein Stein wird im Baum gelegt (`docs/architecture_reference.md`, Leitsatz Drafting und
  Tiling). Das Tiling erreicht die Suche nur ueber die Loeser-Eingaben des Netzes, und genau die fallen mit S4 weg
  (par.4i).
- **Regelgrundlage (`docs/engine_manual.md`, "Phase 2: Tiling"):** Reihen strikt von oben nach unten, Pflicht geht
  vor, Chips freiwillig, jeder Spieler legt auf dem eigenen Brett. Ein Zufallselement nennt das Handbuch in dieser
  Phase nicht. Beim Bau am Code gegenzupruefen: dass das eigene Tiling das des Gegners nicht beeinflusst (so
  begruendet fuer S0, `self_play.rs` Doc-Kommentar von `value_select_win_prob`).
- **Bauform:** Spec-Knopf je Seite, Default aus, ohne Feld bitgleich (Bestand und Anker unberuehrt). Ist er an, ist
  ein Drafting-Knoten an der Tiling-Grenze nicht terminal: die Sim legt das eigene Tiling mit den Netz-Priors ueber
  die Tiling-Zuege weiter (Zell-IDs aus S1, Chip-, Abschluss- und Aufhoer-IDs aus S3). Blatt ist der Zustand nach
  dem eigenen Abschluss, dort EIN Netzwert. Das Tiling des Gegners wird nicht aufgefaechert; es zaehlt nur ueber
  dessen Wert.
- **Reihenfolge: nach S3, vor S4** (Kette S1, S2, S3, ST, S4). S1 waehlt nur die Zelle (par.4i-b Nr. 2); Chips und
  Aufhoeren entscheidet bis S3 die S0-Aufzaehlung (Budget bis 20.000 Schritte je Entscheid, par.4i-c). Dass sie je
  Sim zu teuer ist, ist HERLEITUNG, nicht gemessen. Erst mit S3 bildet der Baum das ganze Tiling ab, und erst dann
  stimmen Vorhersage und gespieltes Tiling auch bei den Chips ueberein.
- **Kopplung an Tree Reuse (Ast U, `PREREG_entity_g3_window.md` par.3):** die Minisuche S2 uebernimmt beim echten
  Tiling-Beginn den Teilbaum aus dem Drafting als Startstand. ST wird mit und ohne Uebernahme gemessen.
- **Schritte:**
  1. **Kostentor, ohne Arena:** Anteil der Sims, die die Tiling-Grenze erreichen (Grundmenge: Sims der
     Drafting-Suchen in Runde 1-4, je Runde), zusaetzliche Netzauswertungen je Suche, Wanduhr je Partie gegen den
     Bestand. Keine vorab gesetzte Kostenschwelle (es gibt keine Messung dafuer); der Nutzer entscheidet nach dem
     Bericht, ob die Arena laeuft.
  2. **Arena** nur nach Schritt 1: gepaart auf dem S3-Netz und derselben Linien-Spec bis auf den Knopf, Bestand
     Seite A, ST Seite B, 400 Sims, Blockgroesse 5, 2 Seeds, feste 200 Paare je Seed, `--log-games`. Uebernommen
     wird ST nach der Regel "nicht deutlich schlechter" (par.4i-a). Pflichtberichte wie par.4i-a plus die sechs
     Standard-Kennzahlen.
- **Nach dem Bau:** Anker-Invarianz (`/mosaic-anchor-invariance`); `docs/architecture_reference.md` nachziehen
  (Leitsatz "kein Stein wird im Baum gelegt").
- **Abgrenzung:** nicht Variante B (`PREREG_round_transition_search_sampling.md` par.17.9, negativ). Variante B
  loeste an jedem pseudo-terminalen Blatt das Tiling beider Seiten einmal (dort Zeile 644); ST sucht nur das
  eigene Tiling mit dem Netz.
- **Kennung:** Arm der g3, vergeben bei der g3-Planung (wie SR5).

## par.4i-e Bau und Lauf von S1 bis S4 (Nutzer 2026-12-07)

Nutzer 2026-12-07: *"parallel würd ich auch s2 s3 und s4 von einem subagenten bauen lassen. b23 und b24 wäre der
plan das wir auf die zweitmaschine schieben"*.

- **Stand S1 (geprueft 2026-12-07):** Rust-Teil gebaut (Commit `049e44dc`: Zell-IDs 415-450, Tor bei Policy-Breite
  451 `net_mcts.rs:114-125`, Spec-Feld `tiling_policy`, Zellwahl `self_play.rs:3069`). Der Python-Teil (P2 aus
  par.4i-b) steht nicht im Baum: `config.py:85` traegt `NUM_ACTIONS = 415`, und kein `pol_w`-Knopf fuer
  Tiling-Zeilen ist in den `*.py` zu finden (Grep nach `tiling_pol`, 2026-12-07). Keine Spec in `models/` setzt
  `tiling_policy`; ein Training g2-b16 liegt hier nicht. Stand der zweiten Maschine: ungeprueft.
- **Warmstart g2-b16: g2-b28** (Nutzer 2026-12-07: *"nimm g2-b28"*). Die Registrierung nannte bisher nur "das
  g2-Netz" (par.4i-b P4, Stammdatei par.9b). Vorbehalt: g2-b28 ist ohne Traeger-Maske trainiert, der
  Masken-Entscheid ist zurueckgestellt (`PREREG_entity_g2_carrier_mask_arena.md`); S1 erbt das. **UEBERHOLT
  2026-12-10**, siehe "Training g2-b16 NEU" unten (Basis g2-b87, Arena auf demselben Netz).
  **GEAENDERT 2026-12-10 (Nutzer: *"starte von b87"*): Warmstart g2-b16 ist g2-b87**, nicht mehr g2-b28. Anlass:
  g2-b87 traegt gegen g2-b28 ueber drei Seeds (+1,62 Punkte je Partie, z 3,34, 120 Bloecke) und ist nach der
  Nutzer-Regel die neue Form der Rundenbloecke (`PREREG_entity_round_result_heads.md` par.12). Folgerung des
  Koordinators, nicht eigens entschieden: die Abnahme-Arena waere damit g2-b87 mit S0 (Seite A) gegen g2-b16 mit
  S1 (Seite B), je Seed auf dem gleichnamigen Stand. OFFEN vor dem Lauf: (1) g2-b87sN ist g2-b25sN Epoche 2 plus
  nachtrainierte Bloecke mit Lehrer g2-b28sN; wie die Bloecke von g2-b16 nach dem Training des Rumpfs neu gesetzt
  werden (P4 nennt "A1 als Standardschritt", die Form von g2-b87 braucht zwei Stufen und einen Lehrer), ist nicht
  festgelegt. **ENTSCHIEDEN 2026-12-10 (Nutzer: *"dann bleibt b28 der lehrer"*): die Bloecke von g2-b16 werden in
  der Form von g2-b87 gesetzt (Zielquelle `d`, zwei Stufen), Lehrer bleibt g2-b28sN.** UNGEPRUEFT: ob die Kette
  `tools/chains/entity_g2_b87.ps1` einen Rumpf mit Policy-Breite 451 und einen Lehrer mit Breite 415 zusammen
  annimmt (der Lehrer liefert nur Wert-Ausgaenge; nicht nachgelesen); (2) der Vorbehalt zur Traeger-Maske gilt fuer g2-b87 wie fuer g2-b28 (gleicher Rumpf); (3) nichts
  davon ist gebaut oder gelaufen, der Python-Teil liegt weiter in `parked/net-tiling`.
- **Baustart S2 (Nutzer 2026-12-07: *"starte den bau von s2 über den koordinator"*):** der Koordinator stoesst den
  Bau von S2 an (Subagent); S3 und S4 folgen im selben Strang.
- **S2 und P2 GEBAUT, in Worktrees, nicht zusammengefuehrt (2026-12-07, Subagenten; Berichte, vom Koordinator nur
  Umfang und Basisstand nachgesehen):** S2 in `.claude/worktrees/agent-acbfba07d86f7efe3` (6 Dateien, neues Modul
  `engine/src/tiling_search.rs`, Spec-Feld `tiling_search_sims`, 0 oder fehlend = Bestand; 9 neue Tests gruen, volle
  Suite 999 gruen und 1 lastabhaengig rot). P2 von S1 in `.claude/worktrees/agent-a0d9a1a784ab7325d` (16 Dateien,
  `NUM_ACTIONS` 451, Knopf `MOSAIC_TILING_CELL_POLICY` in beiden Cache-Schluesseln, Export-Breite aus dem Checkpoint;
  18 neue Tests gruen). Beide zweigen von Commit `ab70189c` ab, `main` ist 52 Commits weiter
  (`git rev-list --count ab70189c..main`); gegen den heutigen Stand ist keiner der Bauten getestet. NICHT geprueft:
  S2 eingeschaltet in einer ganzen Partie (es gibt kein Netz mit 451 Ausgaengen), Laufzeit je Tiling-Schritt, Wheel,
  Anker; bei P2 das Laden des echten g2-b28-Stands und ein Trainingsstart.
- **Entwurf S2 ENTSCHIEDEN (Nutzer 2026-12-07 auf die drei vorgelegten Punkte: *"ja mach das so"*):** (1) Tiefe: die
  Minisuche laeuft durch die eigenen Folgeplatzierungen, bis keine Platzierung mehr offen ist; Chips und `EndTiling`
  sind nicht im Baum (S3), das Blatt ist der Netzwert davor. (2) Breite: alle legalen Zellen, kein Vorab-Schnitt auf
  die besten Kinder. (3) Vorrang: ist S2 aktiv, wird `tiling_policy` (S1) nicht gelesen; liefert die Suche nichts,
  spielt S0 bzw. der Bestand, nicht S1. Vom Subagenten gewaehlt und nicht eigens vorgelegt: Blattwert (v+1)/2 wie
  S0 ohne Kalibrierung, finale Zugwahl deterministisch auch im Self-Play, eigener Zufallsstrom je Tiling-Schritt,
  gespielte Zelle als erster Eintrag in `policy`.
- **Zusammenfuehren (Nutzer 2026-12-07 zum Vorschlag, beide Bauten per Subagent auf den heutigen Stand von `main` zu
  heben und dort zu testen: *"ja mach das so"*):** laeuft als Subagent in einem frischen Worktree. Offen bleibt danach
  die Konfliktrunde mit dem nicht eingecheckten Bau der Kalibrierungs-Arena in `net_mcts.rs`.
- **ZUSAMMENGEFUEHRT auf den Stand von `main` (2026-12-08, Subagent; Bericht, vom Koordinator nicht nachgeprueft):**
  Worktree `.claude/worktrees/agent-a90956a82d6850859`, Basis `7f0497bc`, Baum des Index `9cc6530f` (25 Dateien,
  +1706/-62), nur gestaged. Rust: `cargo test --release --no-run` gruen, Lib-Suite 1010 gruen, 0 rot. Python: 1091
  Tests, 4 Fehler, davon 3 wegen im Worktree fehlender Dateien (Artefakte, ein Modell) und 1 behoben (feste
  Toleranz eines Gradienten-Tests, die bei Breite 451 am Rundungsrauschen scheiterte); die volle Python-Suite lief
  danach nicht noch einmal. Dazu gebaut: S2-Records (`chooser "s2"`) bekommen unter `MOSAIC_TILING_CELL_POLICY`
  `pol_w` 1 und werden als volle Verteilung ueber die legalen Zell-IDs gelesen (`tiling_cell_policy_distribution`);
  der Knopf steht in `knob_registry.rs` und `docs/knobs.md`. Cache-Marker bleibt `tilingcellpolicy_v1`, weil er in
  keinem Stand von `main` vorkommt. NICHT geprueft: S2 eingeschaltet in einer ganzen Partie, Wheel,
  Paritaets-Fixture, Anker.
- **ENTSCHIEDEN (Nutzer 2026-12-08: *"schaerfung so lassen. bau bleibt vorerst im worktree"*):** (1) das S2-Ziel wird
  wie jedes andere Policy-Ziel des Datensatzbaus mit `POLICY_TARGET_SHARPEN_EXPONENT` (2,0) geschaerft, keine
  Sonderregel; UEBERHOLT 2026-12-30: die Schaerfung ist fuer alle Policy-Ziele ausgebaut, `PREREG_net_search_design_review.md` par.2 Nr. 3. (2) Der zusammengefuehrte Bau wird vorerst NICHT in den Hauptarbeitsbaum gespielt: der Umstieg auf
  `NUM_ACTIONS` 451 macht alle vorhandenen Monolithen und Datei-Bloecke unbrauchbar, und in g2 stehen noch
  Trainings auf dem 415er-Stand an. Wiedervorlage: Einspielen, sobald der Nutzer es freigibt; davor die
  Konfliktrunde mit dem Bau der Kalibrierungs-Arena in `net_mcts.rs` (sechs benannte Stellen plus eine Zeile im
  Beispielprogramm).
- **Fundstelle des Baus seit 2026-12-08:** die oben genannten Worktrees sind geloescht; der Code liegt in den
  Zweigen `parked/net-tiling` (`1bd0620c`, S2 plus P2 zusammengefuehrt, 25 Dateien, Basis `7f0497bc`),
  `parked/net-tiling-engine-part` (`da5947de`) und `parked/net-tiling-python-part` (`d0215f66`). Zweige und Hashes
  geprueft (`git branch --list "parked/*"`), Inhalt nicht nachgelesen. Weiterarbeit nur in einem neuen Worktree aus
  `parked/net-tiling`, nach Abgleich mit `main`.
- **ZUSCHNITT g2 / g3 (Nutzer 2026-12-10 auf den Vorschlag des Koordinators: *"so machen wir das"*):** in g2
  laufen noch das Einspielen des Zweigs `parked/net-tiling` (S1-Python-Teil und S2-Bau, Policy-Breite 451) und
  g2-b16 (S1: Training, Offline-Treffer, Abnahme-Arena). Alles Weitere wandert nach g3: Lauf und Abnahme von S2
  (g2-b23), Bau, Lauf und Abnahme von S3 (g2-b24), S4, SR5, ST; die Kennungen g2-b23 / g2-b24 bleiben vergeben,
  die Arme bekommen bei der g3-Planung g3-Kennungen. Damit ist die Freigabe zum Einspielen erteilt (Wiedervorlage
  oben, "sobald der Nutzer es freigibt"). FOLGE (Herleitung des Koordinators, vom Nutzer nicht eigens bestaetigt):
  die g3-ERZEUGUNG kann nicht mit S4 spielen, weil S3 und S4 erst in g3 gebaut und abgenommen werden; das Ziel
  "Netz-Tiling in g3 komplett" (`PREREG_entity_g3_window.md` par.3) heisst dann gebaut und abgenommen in g3,
  Self-Play mit Netz-Tiling fruehestens in der g4-Erzeugung. **BESTAETIGT (Nutzer 2026-12-10: *"korrekt"*).**
- **Training g2-b16 (Nutzer 2026-12-10 zum Vorschlag des Koordinators: *"passt so"*):** 2 Epochen ab dem Rumpf von
  g2-b87 (g2-b25sN Epoche 2), verglichener Stand je Seed die Epoche mit dem kleinsten Wert-Brier des eigenen
  Val-Splits (Regel wie bei g2-b25 / g2-b28); danach Bloecke in der Form von g2-b87 mit Lehrer g2-b28sN. Lauf auf
  der zweiten Maschine (Nutzer 2026-12-10: *"das tiling lassen wir auch auf der zweitmaschine spielen"*); Wheel dort
  bleibt `f93cfbe4`, es traegt den S1-Rust-Teil (`049e44dc` ist Vorfahr, geprueft). Bau und Auftrag uebernimmt eine
  eigene Sitzung (Nutzer 2026-12-10). Ausgangsstand fuer sie: Worktree `.claude/worktrees/net-tiling-g2`, Zweig
  `net-tiling-g2` = `parked/net-tiling` mit eingemischtem `main` (Basis `68a7bac3`), einziger Konflikt
  `docs/knobs.md` durch Neuerzeugen mit `tools/generate_knob_docs.py` geloest (173 Knoepfe), 25 Dateien gegen
  `main`. NICHT gelaufen: Rust- und Python-Suite auf diesem Stand. Offen fuer den Bau: Rezept, Cache mit
  `MOSAIC_TILING_CELL_POLICY`, Blockkette fuer g2-b16 (`tools/chains/entity_g2_b87.ps1` ist auf g2-b25 und den
  415er-Cache `fc527bedb0b2` verdrahtet), Offline-Treffer gegen S0, ob das Python dieses Zweigs mit dem Wheel
  `f93cfbe4` zusammenlaeuft (ungeprueft), ob die Blockkette Rumpf-Breite 451 mit Lehrer-Breite 415 annimmt.
- **Training g2-b16 NEU (Nutzer 2026-12-10, ersetzt den Absatz davor und den Warmstart g2-b28):** Anlass: die
  Stammdatei verlangt die Arena "g2-Netz mit S0 gegen g2-Netz mit S1" auf DEMSELBEN Netz (par.9b R3, Zeile
  1005-1006); der fruehere Eintrag "g2-b28 mit S0 gegen g2-b16 mit S1" haette zwei Epochen Rumpftraining und die
  Tiling-Wahl zugleich gemessen. Nutzer: *"ja selbes netz ist gut, aber kannst nicht b87 als referenz nehmen"*;
  g2-b87 selbst hat nur 415 Policy-Ausgaenge, das Tor laesst S1 dort nicht zu (`net_mcts.rs:119-126`). Daher:
  - **g2-b16sN = g2-b87sN, auf Breite 451 aufgefuellt, nur die 36 Zellzeilen (Policy-IDs 415-450, Gewicht und
    Bias) lernen**; Rumpf, Wertkopf, Rundenbloecke und Policy-Zeilen 0-414 sind eingefroren. Ziel:
    `MOSAIC_TILING_CELL_POLICY` 1 (S0-Platzierungsschritte der g2-Records, par.4i-b Nr. 3). Keine Blockkette.
  - **Folge (HERLEITUNG, vor der Arena gemessen):** g2-b16 mit S0 spielt Zug fuer Zug wie g2-b87 mit S0, weil S0
    nur den Wert liest und die Zell-IDs im Drafting nie legal sind. Damit ist die Arena faktisch g2-b87 mit S0
    (Seite A) gegen g2-b87 plus Zellzeilen mit S1 (Seite B). **Pflicht vor der Arena:** g2-b87 gegen g2-b16, beide
    mit S0, gleiche Seeds, Zug fuer Zug; nicht gleich = etwas ist nicht eingefroren, keine Arena, melden.
  - **Epochen:** 2; gewaehlt wird je Seed die Epoche mit dem hoechsten Offline-Treffer gegen S0 auf dem Val-Split
    (der Wert-Brier bewegt sich nicht). Vorschlag des Koordinators, vom Nutzer mit dem Auftrag angenommen.
  - **Abnahme unveraendert** (Stammdatei par.9b R3): (1) Offline-Treffer gegen S0, berichtet je Runde 1-4,
    Grundmenge S0-Platzierungsschritte des Val-Splits, Einheit Anteil der Schritte; (2) gespiegelte Arena wie oben,
    400 Sims, Blockgroesse 5, 2 Seeds, SPRT p0 0,50 gegen p1 0,65, Deckel 200 Paare je Seed, `--log-games`,
    "nicht deutlich schlechter"; Pflichtberichte wie par.4i-a plus die sechs Kennzahlen.
  - **Lauf** auf der zweiten Maschine (dort liegen die g2-b87-Staende).
  - **Gebaut 2026-12-10** auf Zweig `net-tiling-g2` (Commit `e7cf9949`, enthaelt main bis `68a7bac3`): Werkzeug
    `tools/probes/tiling_cell_rows_train.py` (Zellzeilen-Training, Offline-Treffer, Epochenwahl, Einfrier-Pruefung,
    Bau des Monolithen mit Knopf ueber `tools/build_cache_incremental.py`), Kette `tools/chains/entity_g2_b16.ps1`,
    `[tiling_s1]`-Zaehler in `tools/probes/tiling_s0_from_arena.py`. Val-Menge des Offline-Treffers: 10 Prozent
    der Dateien der Trainingsliste als Hold-out (feste Ziehung), weil die g1-Val-Records vermutlich kein
    `tiling_choice` tragen (das Feld entstand vor der g2-Erzeugung, `PREREG_entity_g2_window.md:382`; an den Daten
    UNGEPRUEFT); Rumpf und versteckte Policy-Schicht haben diese Dateien gesehen, die Zellzeilen nicht. Lernrate
    der Zellzeilen 1e-3, Annahme, nicht gemessen. Pruefung: 26 Einheitentests gruen; Rust-Lib-Suite 1022 gruen,
    `--no-run` gruen; Python-Suite 1142 Tests, 3 rot nur wegen im Worktree fehlender Artefakte. NICHT gelaufen:
    Werkzeug auf echten Daten, Cache-Bau, Export und native Paritaet mit Breite 451. Gleichheits-Pruefung vor der
    Arena ueber `tools/probes/value_tower_move_divergence.py` (b87 gegen b16, beide mit der b87-Spec, erwartet 0
    verschiedene Zuege). Abnahme-Arena **t19** (je Seed 1 und 2, Kette `entity_g2_towers_a1_arena.ps1`, 200 Paare
    fester Laenge). Auftrag: `tools/chains/entity_g2_b16_remote.md`.
- **ERGEBNIS t19 (2026-12-11; gelaufen auf der zweiten Maschine, Bericht `tools/chains/entity_g2_b16_report.md`;
  Arena-Zahlen vom Koordinator an den Artefakten `evaluations/artifacts/towers_a1_t19_s{1,2}_*fixed200.json`
  nachgerechnet): S1 SPIELT SCHWAECHER ALS S0, wie erwartet.** Seite A g2-b87sN mit S0, Seite B g2-b16sN mit S1, je
  Seed 200 Paare = 40 Bloecke a 5 Paare, Einheit Punkte Margin B minus A je Partie: Seed 1 -1,31 (SE 0,53, z -2,46),
  Seed 2 -0,65 (SE 0,68, z -0,96), gepoolt 80 Bloecke **-0,98 (SE 0,43, z -2,28), KI [-1,83; -0,14]**. SPRT Seed 1
  auf H1 (LLR +3,36 bei Grenzen +-2,94, Block 28), Seed 2 +0,38 (Bericht, nicht nachgerechnet). Nach der damaligen
  Regel (Stammdatei par.9b R3) waeren zwei von drei Bedingungen verletzt. Mit Seed-Anteil tau^2 0,34
  (`PREREG_arena_seed_variance.md`) z -1,65; Seed 1 auf H1 bliebe.
  - **Wo:** Verlust in beiden Seeds in Runde 2-4, also dort, wo S1 waehlt (R4 -0,67 / -0,73, z -1,93 / -1,94);
    R1 und R5 null. Strafleiste je Brett A / B 8,22 / 8,79 und 9,00 / 9,25; Spalten gleich; kein Plattenkriterium
    gepaart signifikant. S1 waehlt eine andere Zelle als S0 in 337 von 5.219 bzw. 339 von 5.170 gezaehlten
    Tiling-Schritten (Bericht Abschnitt 4).
  - **Offline-Abnahme S1: bestanden.** Treffer gegen S0 0,817 / 0,819 (Hold-out, n 9.513 Platzierungsschritte mit
    mindestens zwei legalen Zellen, Zufallsboden 0,467), je Runde R1-R4 0,64 / 0,75 / 0,83 / 0,88; Einfrier-Pruefung
    82/82; Paritaet bestanden; Gleichheit mit g2-b87 unter S0 0 von 500 Zuegen je Seed (Bericht Abschnitt 2, 3).
  - **Lesung (Nutzer 2026-12-11, im Chat der zweiten Maschine, Bericht Abschnitt 8 Nr. 1):** *"warum sollte s1 nicht
    deutlich schlechter sein wenn es ein reiner nachahmer ist. das haben wir beim hauptspiel schon gesehen dass ein
    netz ohne suche einfach nur schwach ist."* S1 ahmt S0 ohne Vorausschau nach; jede Abweichung waehlt eine Zelle,
    die S0 schlechter bewertet hat. Die Arena bestaetigt die Erwartung, sie ist keine Abnahme einer Spielstufe.
  - **ENTSCHEID (Nutzer 2026-12-11: *"ja, kettenregel faellt, registrieren"*):** S1 ist offline abgenommen und dient
    nur als Geruest (Zellzeilen, Prior fuer S2); als Spieler wird es nicht uebernommen. Die Kettenregel aus
    par.4i-a faellt: S2 wird direkt gegen S0 gemessen. Die Stammdatei-Regel "Besteht S1 nicht, bleibt es beim alten
    R3 (S1 mit g3)" ist damit gegenstandslos.
  - **S2 bleibt in g3 (Nutzer 2026-12-11: *"Nein, S2 in g3"*,** auf die Frage, ob S2 nach dem Wegfall der
    Kettenregel noch in g2 laeuft). Der Zuschnitt g2 / g3 oben gilt unveraendert.
  - **EINGESPIELT 2026-12-11:** Zweig `net-tiling-g2` nach `main` zusammengefuehrt (Merge `e1008d37`, ohne
    Konflikt; Rust-Suite 1.024 gruen, Python-Suite 1.168 gruen, 2 uebersprungen; `docs/knobs.md` aktuell, 173
    Knoepfe). Voraussetzung "in g2 kein Training auf 415 mehr" geprueft (g2-b62 ueberholt, uebrige Arme
    zurueckgestellt, `PREREG_entity_round_result_heads.md` par.3). Warmstart eines 415er-Checkpoints: `train.py`
    verbreitert `policy_head.2` beim Laden auf 451 (`widen_policy_head_rows`), g2-b87 traegt genau diese Schicht
    (geprueft am Checkpoint); ein echter Trainingsstart war das nicht. Kein neues Wheel gebaut.
  - **S2 Schritt 1 GEBAUT (2026-12-13, VOR dem Lauf; Nutzer: Arbeit fuer die zweite Maschine).** Sims-Stufe der
    Minisuche nach par.4i-a (g2-b23 Nr. 1). Kennungen g2-b101sN (8 Sims), g2-b102sN (16), g2-b103sN (32), N = 1, 2;
    Specs = `g2-b16sN.spec.json` plus `tiling_search_sims` (einziges abweichendes Feld). Gespiegelt nach Stammdatei
    par.7a: Seite A = g2-b103sN (32, Referenz), Seite B = 8 bzw. 16, beide auf `alphazero_g2-b16sN_leafeu.onnx`;
    400 Sims, c_puct 1,5, Block 5, SPRT p0 0,5 gegen p1 0,65, Deckel 200 Paare, `--log-games`. Tags und Seeds: t70
    (8 gegen 32, s1, 20261361), t71 (8 gegen 32, s2, 20261362), t72 (16 gegen 32, s1, 20261361), t73 (16 gegen 32,
    s2, 20261362). Regel unveraendert (par.4i-a). Kette `tools/chains/entity_g3_s2_sims_stage.ps1`, Anweisung
    `tools/chains/entity_g3_s2_sims_stage_remote.md`. Smoke (3 Paare g2-b101s1 gegen g2-b103s1): 6 von 6 Partien
    mit `[tiling_s2]`-Zeile, Minisuche aktiv (Vorwaertspaesse ab Runde 2, Zellwechsel kommen vor); 17,0 s je Partie
    gegen 17,4 s ohne S2 (je n = 6 Partien, 14 Threads, exklusiv; Smoke, keine Planungsgroesse). Voraussetzung:
    Wheel ab `e1008d37`; das Wheel der Hauptmaschine (2026-12-10) kannte das Feld nicht und ist am 2026-12-13 neu
    gebaut, Anker-Drift danach GRUEN (1.763 Schritte, `anchor_v2_drift_live_wheel_20261213.json`).
    `tools/probes/tiling_s0_from_arena.py` liest die `[tiling_s2]`-Zeile nicht; die S2-Zaehler sind bei der
    Auswertung aus dem Log zu ziehen.
  - **ERGEBNIS Sims-Stufe t70-t73 (ausgewertet 2026-12-13): gewaehlt wird 8 Sims.** Regel par.4i-a (kleinste Stufe,
    die gegen 32 "nicht deutlich schlechter" ist). Grundmenge je Tag 200 Paare = 400 Partien, 40 Bloecke zu 5 Paaren;
    Einheit Margin der kleinen Stufe minus 32 in Punkten je Partie, nachgerechnet aus `per_pair_scores`. Alle vier
    SPRT `UNDECIDED_CAP_REACHED`, LLR -1,28 / -0,40 / -0,92 / -0,11 (Grenzen +-2,94), also kein Seed auf H1.
    - 8 gegen 32: t70 +0,30 (SE 0,33), t71 +0,21 (SE 0,42); gepoolt 80 Bloecke +0,26, SE 0,26, z +0,98,
      KI [-0,26; +0,77]. Bestanden.
    - 16 gegen 32: t72 +0,15 (SE 0,30), t73 -0,03 (SE 0,30); gepoolt +0,06, SE 0,21, z +0,28, KI [-0,35; +0,47].
    - Pflichtberichte (je Seite, 400 Bretter): Punkte 59,0-59,8 in allen Armen, Strafleiste 8,7-9,0, volle Spalten
      0,94-1,03, Tiling-Punkte je Partie 61,88-62,10, Chips eingesetzt 7,9-8,1; Unterschiede zwischen den Seiten
      jeweils unter 0,3 Punkten. Wanduhr 5,6-9,8 s je Partie (14 Threads, zweite Maschine).
    - S2-Zaehler aus den `[tiling_s2]`-Zeilen (400 von 400 Partien je Tag; Grundmenge S2-Entscheide Runde 1-4 der
      Seite, rund 5.200 je Seite und Tag): andere Zelle als S0 bei 3,8 / 3,4 Prozent (8 Sims), 3,4 / 2,9 Prozent
      (16) und 2,8-3,2 Prozent (32); Netz-Vorwaertspaesse je Entscheid 1,8-2,0 (8 und 16) gegen 2,1 (32).
      BEFUND: die Minisuche schoepft ihr Budget nicht aus, die Stufen unterscheiden sich in der Rechenarbeit kaum.
      Ursache (Code gelesen 2026-12-13, kein Fehler): `run_tiling_search` (`engine/src/tiling_search.rs:244-329`)
      zaehlt nur NEU angelegte Knoten als Vorwaertspass; ein Besuch eines vorhandenen Blatts ohne weitere Platzierung
      kostet nichts (`simulate`, Zeile 200-235). Bei genau einer legalen Zelle gibt es keinen Pass (Zeile 257), und
      solche Schritte zaehlen als Entscheid mit. Der Baum enthaelt nur die eigenen Platzierungen dieser Tiling-Phase
      (Kandidaten je Reihe aus `round_end::generate_tiling_actions`, Zeile 680 ff.); Chip- und Endschritte gehoeren
      nicht dazu, sie entscheidet weiter S0 (S3 ist die Chip-Stufe). HERLEITUNG, nicht gemessen: mit der Quote aus
      dem g2-b16-Hold-out (0,33 der Platzierungsschritte haben mindestens zwei Zellen, Bericht g2-b16 Abschnitt 4.2)
      sind es rund 6 Paesse je echter Wahl bei 8 Sims und 6,4 bei 32: der Baum ist nach rund 6 Knoten erschoepft,
      mehr Sims besuchen nur dieselben Blaetter erneut. Damit ist die Wahl der Stufe fuer S2 fast folgenlos.
    - t73: die Nebenauswertungen (rounds/columns/plate_points/tiling) entstanden auf der zweiten Maschine nach einem
      lokalen Fix in `tools/probes/arena_round_breakdown.py:222` (Druck von `z`, wenn er fehlt), der im Hauptbaum
      nicht steht. Das Verdikt oben stuetzt sich nur auf das Arena-Artefakt.
    - Folge (par.4i-f): S2 auf g3-b13 laeuft mit `tiling_search_sims` 8.
- **Bau parallel:** S2, S3 und S4 werden parallel zum S1-Test von einem Subagenten gebaut. Die Kettenregel aus
  par.4i-a gilt fuer LAUF und Abnahme (jede Stufe gegen die bestandene vorige), nicht fuer den Bau.
- **Lauf:** g2-b23 (S2) und g2-b24 (S3) laufen auf der zweiten Maschine (bestaetigt par.4i-a).
- **Offen, vor dem Baustart zu klaeren (Koordinator):** `engine/src/net_mcts.rs` traegt am 2026-12-07 einen fremden,
  nicht eingecheckten Bau; S2 beruehrt dieselbe Datei. Und `NUM_ACTIONS` bzw. die Eingabebreite (S4) duerfen in
  einem Arbeitsbaum nicht wechseln, solange dort eine Trainingskette laeuft (laufende Trainings importieren
  `config.py` frisch, `PREREG_entity_g2_window.md` Zeile 669-671).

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
mit `End` als erstem Schritt in der Konstruktion von `greedy_chip_alloc_tradeoff_and_distinct_allocations`,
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

## par.4i-f S1 und S2 auf einem g3-Netz: g3-b13 (registriert 2026-12-13, VOR Bau und Lauf)

Nutzer 2026-12-13, auf die Frage, warum S2 auf g2-b16 laeuft: *"ich dachte das soll mit dem g3 netz laufen?"*, dann
*"ja aufsetzen, sim stufe übernehmen wir dann von g2"*. Hintergrund: S2 braucht eine trainierte Zell-Policy (Ausgaenge
415-450); die g3-Netze aus Plan T haben keine (Spec ohne `tiling_policy`, Manifest ohne Tiling-Argumente; die
Zellzeilen stammen aus der Verbreiterung beim Warmstart). "S2 in g3" (Nutzer 2026-12-11) war bisher als Zeitraum
gelesen worden; ab hier laufen S2 und die Folgestufen auf einem g3-Netz.

- **Kennung g3-b13sN (N = 1, 2):** Tiling-Schritt wie g2-b16 (par.4i-b ff., Bericht
  `tools/chains/entity_g2_b16_report.md`), aber Warmstart von **g3-b01sN** (E7 von `PREREG_entity_g3_experiment_plan.md`
  par.10.7: Basis der Such-Aeste) und Tiling-Ziele aus dem g3-Korpus (Teilmenge 26.000, falls die Records die noetigen
  Felder tragen; der Bau prueft und belegt das, sonst Halt und Nutzer-Frage). Epochen, Blockform, Lehrer und
  Auswahlregel wie bei g2-b16, sinngemaess auf g3 uebertragen; Abweichungen nennt der Bau vor dem Lauf.
- **Abnahme S1 offline** wie g2-b16: Treffer gegen S0 auf dem Hold-out (Bezug g2-b16: 0,817 / 0,819), Einfrier-Pruefung,
  Paritaet, Gleichheit mit g3-b01 unter S0.
- **S2 auf g3-b13:** die Sims-Stufe der Minisuche wird NICHT neu gemessen, sondern aus dem g2-Lauf uebernommen (t70-t73,
  par.4i-e; kleinste bestehende Stufe). Danach S2 gegen S0 nach par.4i-a auf g3-b13sN, Kennungen und Tags beim Bau.
- **Lauf** (Cache-Bau, Training, Arenen) nur auf Wort des Nutzers; die Hauptmaschine ist vorerst anderweitig belegt.
- **ENTSCHIEDEN 2026-12-13 (Nutzer, Auswahl auf Rueckfrage):** Hold-out = 10 Prozent der Trainingsdateien wie bei
  g2-b16 (Default der Kette, vergleichbar mit 0,817 / 0,819), nicht der g3-Val-Satz. Ort = zweite Maschine, NACH der
  Sims-Stufe t70-t73 und den Pass-Armen t50-t55 (g3 par.12b): Training beider Seeds und die Gleichheits-Pruefung
  g3-b01 gegen g3-b13 unter S0 (exklusiv, `tools/probes/value_tower_move_divergence.py`). Start erst auf Wort des
  Nutzers; der Auftrag fuer die zweite Maschine wird dann geschrieben.
- **S3 VORGEZOGEN (Nutzer 2026-12-13: *"dann s3 vorziehen"*, Anlass: die S2-Minisuche aendert nur rund 3 Prozent der
  Zellen, ihr Baum enthaelt keine Chips, par.4i-e "ERGEBNIS Sims-Stufe"). Entschieden auf Rueckfrage:**
  - **Referenz S3 = S0 auf demselben Netz** (Seite A), damit ist die offene Frage aus par.4i-a beantwortet; Regel
    "nicht deutlich schlechter" und Pflichtberichte par.4i-a (Chips am Spielende ungenutzt, Chip-Komplettierungen je
    Runde) unveraendert. Die Offline-Abnahme par.4i-a Nr. 1 vergleicht den Wert-Brier entsprechend gegen das
    Ausgangsnetz statt gegen S2.
  - **S2 gegen S0 auf g3-b13 ZURUECKGESTELLT**; die Sims-Stufe 8 bleibt registriert.
  - **Basisnetz g3-b13sN** (g3-b01 plus Zellzeilen); S3 setzt Chip-, Abschluss- und Aufhoer-IDs und den Eingangsblock
    fuer offene Stufe und Chip-Vorrat obendrauf (Entwurf par.4i, S3). Lehrziel: die S0-Schritte der Records;
    Chip-Schritte tragen `tiling_choice.chips` mit `kind` (`engine/src/self_play.rs:3398-3420`). Ob Aufhoeren bei
    offener Chip-Option als eigener Schritt im Record steht, ist NICHT geprueft (vor dem Bau klaeren).
  - S3 ist NICHT gebaut; Kennung beim Bau vergeben (vorher greppen).
- **S4 DIREKT AUF S0, SR5 EINGETAKTET (Nutzer 2026-12-14: *"ja, s4 direkt auf s0 registrieren. dann kannst sr5
  ebenfalls gleich eintakten"*).** Anlass (Code gelesen 2026-12-13/14): S0 zaehlt in Runde 1-4 jeden Abschluss der
  eigenen Tiling-Phase einschliesslich aller Chip-Zuteilungen und des Aufhoerens auf und waehlt per Netzwert
  (`resolve_tiling_step_value_select`, `engine/src/self_play.rs:2943-2970`; `chip_allocations` in
  `tiling_solver.rs:165`); in t70 riss das Schrittbudget nie, der Deckel 512 in 24 bzw. 25 von rund 7.500 Entscheiden
  je Seite. Die g3-Spec traegt `tiling_value_select` 1 (`models/g3-b01s1.spec.json`), die Records tragen die Netz-Wahl
  als `tiling_choice.chooser` "s0". Ein nachahmendes S1/S3 kann S0 im Spiel hoechstens erreichen (t19).
  - **S1, S2, S3 sind KEINE Voraussetzung von S4 mehr.** S3 wird nicht gebaut, solange nichts anderes beschlossen
    ist; die Entscheide "S3 vorgezogen" oben sind damit gegenstandslos. g3-b13 und die Sims-Stufe bleiben
    registriert, laufen aber nur auf eigenes Wort.
  - **S4 = Self-Play-Generation mit S0 im Tiling (Runde 1-4) und SR5 in Runde 5, OHNE die Loeser-Eingaben.** Zu
    entfernen: `estimated_score` im Spielerblock (`engine/src/features.rs:1407`, aus `solve_round_final_score`) und
    die Tiling-Projektion, 90 Werte (`features.rs:613-632`, aus `project_max_tiling`); beide liest das Entity-Netz
    ueber `flat_branch` (`engine/py/entity_towers_net.py:343`). Neue Eingangsvariante, Eingangsschicht des flachen
    Zweigs startet frisch, Training, Arena mit gegen ohne (Regel "nicht deutlich schlechter", par.4i-a), dann die
    Generation. ERSTE BAUAUFGABE (nicht geprueft): alle weiteren Eingaben und Spielpfad-Stellen finden, die aus dem
    Loeser stammen; geprueft sind nur die zwei genannten. Kennungen beim Bau.
  - **SR5 jetzt eingetaktet, vor S4:** Schritt 1 (offline, par.4i-c mit Erweiterung 2026-12-11) und die Bauform mit
    Spec-Knopf, Blattwert echter Endstand. Die Chip-Fuehrung der GEFUEHRTEN Suche setzte S3 voraus; ohne S3 fuehrt sie
    ueber die Aufzaehlung (alle Chip-Zuteilungen gleichrangig). Ob eine Fuehrung ueberhaupt noetig ist, entscheidet
    Schritt 1 ueber den Anteil gerissener Budgets. Kennung g2-b50 aus par.4i-c gilt fuer den Arm auf g2; fuer einen
    g3-Arm beim Bau eine g3-Kennung.
  - **BAUPLAN (Nutzer 2026-12-14: *"Ja, planen"*, *"Ja, umziehen"*), zwei Auftraege NACHEINANDER, weil beide
    `engine/src/self_play.rs` beruehren:**
    1. **SR5 Bau und Schritt-1-Sonde** (Zweig `sr5-round5-enumeration`): die Abschluss-Aufzaehlung
       (`CompletionEnumeration`, `enumerate_tiling_completions`, `select_completion_by_value`,
       `tiling_solver.rs:1187-1290`) zieht in ein eigenes Modul `engine/src/tiling_enumeration.rs`, Verhalten
       unveraendert (sie ist Regelmechanik ueber `round_end.rs`, kein Loeser). Dazu der Spec-Knopf je Seite fuer
       Runde 5, Default aus: Wahl des Abschlusses mit dem hoechsten eigenen Endstand, Zaehler fuer
       `budget_exhausted` / `cap_hit` und Abweichung vom Bestand. Sonde fuer Schritt 1 (par.4i-c mit Erweiterung
       2026-12-11) auf den Runde-5-Tiling-Records des g3-Korpus statt der Arena-Logs von g2-b41: dort steht je
       Entscheid der Zustand, und der Bestand (`best_first_step_round5`) hat gewaehlt. Anker-Pruefung nach dem
       Wheel-Neubau; das Wheel wird erst installiert, wenn keine Arena der Hauptmaschine mehr laeuft.
    2. **S4-Eingangsvariante** (danach): Inventur aller Eingaben und Spielpfad-Stellen aus dem Loeser, Kostenmessung
       (Anteil der Loeser-Aufrufe an der Zeit je Partie), Eingangsvariante ohne die Loeser-Werte mit Cache-Marker in
       beiden Cache-Schluesseln, Abschaltbarkeit der Bestand-Mitrechnung in S0 (`self_play.rs:2960`, dient nur dem
       Zaehler `deviates`).
  - **NETZ-TILING IST GESETZT (Nutzer 2026-12-14: *"das netz-tiling kommt so oder so. es liegt an dir das beste
    rauszuholen"*).** Folge: die Arenen von S4, SR5 und ST sind kein Go/No-go-Tor mehr, sondern waehlen zwischen
    Bauformen; die Regel "nicht deutlich schlechter" bleibt als Mass. Was dabei auf dem Spiel steht (geprueft
    2026-12-14): die Tiling-Projektion, die S4 entfernt, ist Variante C aus `PREREG_round_transition_search_sampling.md`
    und hat damals getragen (Block-z +2,40, par.18.12, seit v30 im Rezept); die Tiling-Aufloesung im Suchblatt
    (Variante B, par.17.9) war ohne Effekt (z -1,13, wirkte nur an 1,64 Prozent der Blaetter). Zusaetzlich traegt die
    g3-Spec den Huellen-Such-Term K3-P (`envelope_search_c` 1,0, `envelope_projection_mode` 1, `envelope_hull_form`
    2, `models/g3-b01s1.spec.json`), ob er aus dem Loeser rechnet, klaert die Inventur.
    **Arme der S4-Messung (Plan des Koordinators, gemessen wird gegen den Bestand mit Loeser-Eingaben, gleiches
    Ausgangsnetz, Training wie die Variante):** (1) ohne Loeser-Eingaben; (2) ohne Loeser-Eingaben plus ST mit
    S0-Blatt (an der Tiling-Grenze alle eigenen Abschluesse aufzaehlen, Blatt = bester Netzwert; kein S1/S3 noetig);
    (3) Projektion aus der VOLLEN Aufzaehlung statt aus dem abgeschnittenen Loeser (gleiche Information wie C, ohne
    Loeser-Code), falls die Kostenmessung sie zulaesst. Gewaehlt wird der staerkste Arm; Bau und Kennungen nach den
    Berichten der beiden laufenden Bau-Auftraege.
    **GEAENDERT 2026-12-14 (Nutzer: *"dann muss das netz es mit der suche lernen. wir wollen ja bereits in den fruehen
    runden die chips sinnvoll nutzen. das tiling an sich gibt nicht so viel moeglichkeiten her beim legen der
    fliesen"*):** Arm (3) entfaellt (er gaebe die Loeser-Sicht nur in neuem Code zurueck). Hauptarm ist (2): die
    Suche sieht das eigene Tiling ueber die S0-Aufzaehlung, die alle Chip-Zuteilungen und das Aufhoeren enthaelt, und
    das Netz lernt es aus den so gespielten Partien. Schwerpunkt der Auswertung: Chip-Nutzung in Runde 1-4
    (Chips genommen im Drafting, eingesetzt je Runde, am Rundenende gehalten, am Spielende ungenutzt, Chip-
    Komplettierungen je Runde), neben den sechs Standard-Kennzahlen. Arm (1) bleibt als Referenz fuer den Verlust.
  - **SR5 GEBAUT 2026-12-14** (Zweig `sr5-round5-enumeration`, nach main gemischt als `9ffcebe5`): Aufzaehlung in
    `engine/src/tiling_enumeration.rs` (Verhalten unveraendert, die alten S0-Tests gruen); Spec-Feld
    `round5_tiling_enumeration` (0/1, Default 0 = `best_first_step_round5`, je Seite, kein Env-Knopf), bei 1 waehlt
    Runde 5 unter allen Abschluessen den hoechsten eigenen Endstand (Gleichstand: erster gefundener; der Bestand nimmt
    den letzten); Arena-Logzeile `[tiling_r5]`, Record `tiling_choice.chooser` "sr5" mit Zaehlern; Python-Einstieg
    `round5_enumeration_compare_from_json`; Sonde `tools/probes/round5_enumeration_probe.py` fuer Schritt 1 auf den
    Runde-5-Tiling-Records (`state.phase` "tiling", `state.round` 5; in einer g3-Datei 116 von 2.050 Records). Wirkt
    nur in der vereinheitlichten Spielschleife (Arena, Self-Play), nicht in der GUI. Pruefung laut Bau-Agent:
    `cargo test --release --lib` 1.039 gruen, 1 rot (`role_swap_gives_the_same_game`, schlug auch auf dem Stand vor
    dem Bau unter Last an, Ursache offen), Python-Tests gruen; vom Koordinator nachgeprueft: Commits, Umzug, Modul-
    Inhalt, keine Ueberschneidung mit main. NICHT gelaufen: Wheel-Installation, Anker-Pruefung, echte Sonde.
    - **Nachtrag 2026-12-14 abends:** Wheel aus `e71b0f49` gebaut und installiert; Anker `hv4_anchor` danach in beiden
      Modi GRUEN (Drift und Konservierung, je 1.763 Schritte;
      `evaluations/artifacts/anchor_v2_drift_live_wheel_20261214.json`, `anchor_v2_conservation_20261214.json`).
    - **SCHRITT-1-SONDE ABGEBROCHEN 2026-12-14 22:35** (Nutzer-Entscheid *"brich sie jetzt ab"*, Maschine frei machen):
      gestartet 21:57 auf `data/window_entity_g3_26k_train.txt` (2.500 Dateien), ein Thread, neben b14-Training und
      einer 14-Thread-Arena. Abgebrochen nach Datei 722 von 2.500 (80.470 Runde-5-Tiling-Entscheide gesammelt). Die
      Sonde schreibt erst am Ende, es gibt KEIN Teilergebnis und kein Artefakt; sie hat kein Resume und laeuft spaeter
      neu von vorn. Schritt 1 bleibt offen.
    - **SCHRITT 1 GELAUFEN 2026-12-15** (Neustart auf Nutzer-Freigabe *"Ja, beide fortsetzen"*, von vorn, ein Thread,
      neben g3-b14s1 und dem Seed-Duell; Artefakt `evaluations/artifacts/round5_enumeration_probe_g3_26k_20261215.json`,
      Laufzeit 6.147 s Wanduhr, GEBREMST markiert). Grundmenge: Runde-5-Tiling-Records aus
      `data/window_entity_g3_26k_train.txt`, 2.500 Dateien, 25.000 Partien, 276.441 Entscheide (Tiling-Schritte).
      - **Gewinn je Partie 0,200 Punkte Endstand** (n 25.000 Partien, SD 1,29, also SE rund 0,008 (Herleitung
        SD/Wurzel n); Summe der Beginn-Gewinne beider Bretter). Das liegt AUF der Schwelle 0,2: die Regel "kleiner als
        0,2" greift nicht (0,20008), der Nullbefund ist formal NICHT eingetreten, das 95-%-Band (rund 0,184 bis 0,216,
        Herleitung) umschliesst die Schwelle aber. Die Aufzaehlung ist nicht billiger als der Bestand (Wanduhr je
        Entscheid 2,3 gegen 2,0 ms, gebremst; Schritte im Mittel 181 gegen 125).
      - Je Brett beim Tiling-Beginn +0,100 Punkte (n 49.998, SD 0,92); je Entscheid +0,045 (n 226.441 mit
        Bestandswahl; 18,1 % der Entscheide haben keine Bestandswahl). Andere Wahl als der Bestand in 15,4 % der
        Entscheide, beim Tiling-Beginn in 2,6 %. **Nie schlechter:** Anteil mit negativem Gewinn 0,0 (n 276.441).
      - **Budget (Erweiterung 2026-12-11):** vollstaendig aufgezaehlt 98,45 %; gerissen 1,55 % (fast nur der Deckel
        von 512 Abschluessen, das Schrittbudget 0,0014 %). In diesen 4.279 Entscheiden waehlt das zehnfache Budget im
        Mittel 0,76 Punkte besser als der Standard-Deckel (12,7 % mit Abstand) und 1,89 Punkte besser als der Bestand.
      - **Folge nach der Regel:** Schritt 2 (gepaarte Arena Bestand gegen SR5, 2 Seeds x 200 Paare) ist zulaessig, aber
        nicht gestartet; Start nur auf Nutzer-Wort. Ob der Grenzbefund sie lohnt oder ob ein hoeherer Abschluss-Deckel
        vorher in die Spec soll, ist Nutzer-Entscheid.
  - **S4-EINGANG GEBAUT 2026-12-14** (Zweig `s4-no-solver-inputs`, nach main gemischt als `390c0040`). Inventur
    `docs/solver_inputs_inventory.md`: es fallen 92 Werte weg, `estimated_score` je Spieler (flache Indizes 89 und
    141) und die Tiling-Projektion (794-883); Planes, Chip-Gedaechtnis und Buchung rufen den Loeser nicht. Die Huelle
    K3-P rechnet NICHT aus dem Loeser (`envelope.rs` ohne Bezug auf `tiling_solver`, laut Inventur), bleibt also.
    Knopf `MOSAIC_NO_SOLVER_INPUTS` 1 nur im Python-Encoder; die Engine erkennt die Variante an der Flach-Breite des
    Modells (`features::solver_free_legacy_width`), Alt-Netze bitgleich. Cache-Marker `nosolverinputs_v1` in Block-
    und Fenster-Schluessel. Warmstart `MOSAIC_NO_SOLVER_WARMSTART`: `fresh` (Default, `flat_branch.0` frisch) oder
    `slice` (die 92 Spalten fallen weg, der Rest der Eingangsschicht bleibt). **ENTSCHEIDUNG des Koordinators (Nutzer
    2026-12-14: "es liegt an dir"): S4-Arme starten mit `slice`**, weil `fresh` auch die Gewichte der 796 bleibenden
    flachen Eingaben (Punktestand, Strafleiste, Vorrat) wegwirft; "Eingangsschicht startet frisch" war nur wegen der
    Breite registriert. Pruefung laut Bau-Agent: Rust 1.035 gruen, Python 17 neue Tests gruen; vom Koordinator
    nachgeprueft: Commits, Dateiliste, kein Konflikt mit main, `config.py` ohne Knopf unveraendert. Korrektur zum
    Bauplan: die Bestand-Mitrechnung in S0 (`self_play.rs` um 2958) ist auch der Rueckfall bei leerer Aufzaehlung,
    nicht nur Zaehler. NICHT gelaufen: Kostenwerkzeug `engine/examples/solver_input_cost_probe.rs`, Training, Export
    eines Netzes der neuen Breite.
  - **S4-EINGANG IN g3 VERIFIZIEREN, registriert 2026-12-14 VOR Bau und Lauf** (Nutzer in der g3-Sitzung auf die Frage,
    ob S4 schon in g3 pruefbar ist: *"Ja mach das"*). Zweck: ein Einbruch durch den Wegfall der 92 Loeser-Werte soll
    noch in g3 sichtbar werden, nicht erst nach der g4-Erzeugung. Was das NICHT misst: die Wirkung eines Korpus, der
    ohne Loeser erzeugt wurde (das g3-Fenster stammt aus einer Suche mit Loeser-Eingaben); das bleibt der g4-Erzeugung.
    - **Kennung g3-b14sN (N = 1, 2)**, vorher gegreppt (frei; g3-b12 ist in der g3-Plan-Prereg benutzt, g3-b13 hier).
    - **Training:** wie der Bezug g3-b01sN (Rezeptklasse b01: Fenster 26.000, 4 Epochen, g3-Val-Satz, Bloecke der
      Zielquelle `d`), einziger Unterschied `MOSAIC_NO_SOLVER_INPUTS` 1 mit Warmstart `slice` (Entscheid
      oben). **KORRIGIERT 2026-12-14 vor dem Bau:** Warmstart-Quelle ist g2-b87sN, dieselbe wie bei g3-b01sN (Manifest
      von g3-b01s1: `load` g2-b87s1, `epochs` 4, von der g3-Sitzung nachgeprueft), NICHT g3-b01sN; ein Start auf
      g3-b01sN gaebe b14 vier Epochen mehr als dem Bezug, und der Eingang waere nicht mehr der einzige Unterschied. Eigener Cache (Marker `nosolverinputs_v1` in Block- und Fenster-Schluessel). Paritaet nativ wie je
      Plan-T-Zelle; die native Breiten-Erkennung (`features::solver_free_legacy_width`) wird dabei zum ersten Mal an
      einem trainierten Netz geprueft.
    - **Arena:** g3-b14sN (Seite B) gegen g3-b01sN (Seite A), Aufbau wie `tools/chains/entity_g3_b11_arena.ps1`
      (zwei Paesse, beide roh, S0-Tiling, 200 Paare je Seed @400, Block 5, nativ, sechs Kennzahlen plus
      Chip-Nutzung Runde 1-4), gepoolt 80 Bloecke. Mass "nicht deutlich schlechter" (par.4i-a): kein Einbruch bei
      z > -2; bei z <= -2 Befund an den Nutzer. Kennzahlen vor allem Tiling-Punkte und Strafleiste (dort wirkte die
      Projektion, Variante C).
    - **Reihenfolge:** Bau und Pruefung (Rezept, Kette, Smoke) jetzt; Cache-Bau, Training und Arena nur auf Wort des
      Nutzers. Die Arena kommt VOR den S4-Armen mit ST, damit der Effekt des Eingangs allein getrennt vom Effekt der
      Suche steht.
    - **GEBAUT 2026-12-14 (nichts gelaufen ausser DryRun):** Rezeptklasse `b14` in
      `models/entity_g3_train.recipe.json` (b01 plus Klassen-env `MOSAIC_NO_SOLVER_INPUTS` 1,
      `MOSAIC_NO_SOLVER_WARMSTART` slice, Cache `data/.cache_g3_26k_chip0_nosolver.h5`); Kette
      `tools/chains/entity_g3_b14.ps1 -Seed N` (Cache, Rumpf mit `--load g2-b87sN`, dann die Stufen aus
      `g3_block_stages.ps1`: A1, Stufe 1/2, Export leaf eu, native Paritaet; Status `logs/g3_b14_s<N>.status`);
      Arena `tools/chains/entity_g3_b14_arena.ps1 -Seed N`, Tags t74 (Seed 1, Arena-Seed 20261393) und t75
      (Seed 2, 20261394), danach Runden, Spalten, Plattenpunkte und Chip-Nutzung
      (`tools/probes/chip_usage_from_arena.py`, liest `Bonusplaettchen ... genommen` und die Zeile `[tiling_s0]`;
      Bilanzpruefung gehalten = Vorrunde + genommen - eingesetzt, auf dem g3-b11-Artefakt t58 0 von 800 Brettern
      verletzt, laut Bau-Agent). Die Paritaetssonde `tools/probes/entity_native_margin_parity.py` haette an der
      Breite 798 abgebrochen; `widen_features` baut jetzt fuer Netze ohne Loeser-Werte zuerst die Bestandsbreite
      und streicht dann die 92 Stellen (`neural_net.drop_solver_values`). Nachgeprueft an 24 Zustaenden aus
      `selfplay_g2-b90s1-policy_*`: max_abs 0,0 gegen den Python-Encoder mit `MOSAIC_NO_SOLVER_INPUTS` 1 und
      `MOSAIC_MARGIN_NOW_BOOKED` 1. Die Sonde reicht die Merkmale fertig an `entity_native_eval_json`; die native
      Breiten-Erkennung im Merkmalsbau (`features.rs`) prueft sie damit NICHT, das zeigt erst die Arena.
    - **Zwei Korrekturen am 2026-12-15 waehrend des Laufs** (beide ohne Engine-Aenderung, ohne Wheel-Neubau):
      `76f22123` (A1-Sonde `flat_columns`: Buchungsspalten und Gegnerindex an der Modellbreite, sonst 0,127 Abweichung
      in A1) und `a85abe92` (Paritaetssonde fuellt S4-Zeilen auf die Engine-Zeilenlaenge 3732 auf); dazu die
      Wiedereinstiege `-ResumeAfterBody` und `-ResumeAtParity` der Kette, ohne Loeschen.
    - **BEFUND 2026-12-15: EINBRUCH (z <= -2), Befund an den Nutzer.** Arena t74/t75 (g3-b14sN Seite B gegen g3-b01sN
      Seite A, zwei Paesse roh, S0-Tiling, ST aus auf beiden Seiten (Specs bis auf den Namen gleich, nachgeprueft),
      200 Paare je Seed @400, Block 5). Gepaarte Margin B minus A in Punkten je Partie, vom Koordinator aus
      `per_pair_scores` nachgerechnet: Seed 1 **-6,27** (40 Bloecke, SE 0,94, z -6,7, Siege B:A 135:265), Seed 2
      **-7,03** (SE 1,07, z -6,6, 133:267); gepoolt 80 Bloecke **-6,65, SE 0,71, z -9,4**. Artefakte
      `evaluations/artifacts/g3_b14_t74_*`, `g3_b14_t75_*`; Laufzeit 2.885 bzw. 2.876 s Wanduhr, 14 Threads, nicht
      gebremst.
      - **Je Runde** (`*_rounds.json`, gepaart je Brett und Runde, 400 Bretter je Seite, 40 Bloecke; Seed 1 / Seed 2):
        Netto R2 -1,66 / -1,90, R3 -2,09 / -2,47, R4 -1,73 / -1,64 (alle z <= -3,1); R1 +0,15 / -0,46; R5 +0,44 /
        +1,46. Tiling-Punkte gesamt -2,95 / -3,54 (fast ganz R2-R4), Strafpunkte gesamt +1,98 / +1,15 (R2-R4), und
        das bei MEHR gelegten Steinen (+0,43 / +0,31 je Brett, vor allem R4/R5).
      - **Lesart (Herleitung der g3-Sitzung, nicht geprueft):** ohne die Loeser-Eingaben platziert das Netz in R2-R4
        schlechter, solange keine Tiling-Suche (ST) die Wahl traegt; in dieser Arena ist ST aus. Was der Befund NICHT
        sagt: wie S4 MIT ST abschneidet (Hauptarm (2) und (2S) sind ungemessen) und wie ein Korpus ohne Loeser wirkt.
      - **Folge fuer g4: kein Verdikt hier**, Nutzer-Entscheid (Nutzer-Satz par.4i-f: "das netz-tiling kommt so oder
        so").
  - **HAUPTARM (2) ALS ARENA, registriert 2026-12-15 VOR dem Lauf** (Nutzer auf den Vorschlag der g3-Sitzung:
    *"arm 2 in der arena ist gut"*; zur Feinfrage, ob die Bezugsseite ST bekommt: *"ja mach das so"* = Bezug OHNE ST).
    Seite B `g3-b14sN` (S4) mit ST (`tiling_leaf_enumeration` 1), Seite A `g3-b01sN` unveraendert (Loeser-Eingaben,
    ST aus), sonst Aufbau wie die b14-Arena (zwei Paesse roh, S0, 200 Paare @400, Block 5, nativ). Kein neues Training.
    Kette `tools/chains/entity_g3_b14_arena.ps1 -ST`, Tags/Arena-Seeds t76/20261395 (s1), t77/20261396 (s2), Status
    `logs/g3_b14st_arena_s<N>.status`. Gemessen wird damit das Paket S4+ST gegen die heutige Linie, NICHT der Effekt
    von ST allein (dafuer waere eine Arena `g3-b01` mit ST gegen `g3-b01` noetig, nicht beauftragt). Mass wie bei der
    b14-Arena: Margin gepaart, gepoolt 80 Bloecke, sechs Kennzahlen plus Chip-Nutzung Runde 1-4, dazu die
    `[tiling_st]`-Zaehler. Lesart vorab: Abstand zu b14 ohne ST (-6,65) zeigt, wie viel ST vom Einbruch ausgleicht;
    bei z > -2 gegen b01 bleibt S4 mit ST im g4-Paket, sonst folgen Arm (2S) und die Korpus-Frage (Nutzer-Wort).
  - **ERGEBNIS HAUPTARM (2), t76/t77 (2026-12-15): EINBRUCH, z <= -2, damit nach der Lesart oben Arm (2S) und die
    Korpus-Frage auf Nutzer-Wort.** Grundmenge je Seed 200 Paare = 400 Partien, Block 5 Paare, Einheit Punkte je Partie
    B minus A (B = g3-b14sN mit ST, A = g3-b01sN ohne ST), aus `per_pair_scores` nachgerechnet:
    - Seed 1: -5,65 (SE 1,17, z -4,8), Siege B:A 151:249. Seed 2: -6,74 (SE 0,94, z -7,1), 143:257.
      **Gepoolt 80 Bloecke: -6,19, SE 0,75, z -8,3.**
    - Gegen b14 OHNE ST (t74/t75, gepoolt -6,65, SE 0,71): ST gleicht **+0,46** aus (ungepaart, SE 1,03; andere
      Arena-Seeds), also nicht vom Rauschen zu trennen.
    - Runden (B minus A je Brett, gepoolt; in Klammern ohne ST): Saldo R1 +0,03 (-0,16), R2 -1,29 (-1,78), R3 -2,10
      (-2,28), R4 -1,68 (-1,68), R5 -0,21 (+0,95). Der Verlust sitzt wie ohne ST in R2-R4: Tiling-Punkte R2-R4 -0,75/-1,10/
      -1,00, Strafe R2/R3 +0,66/+0,77, Strafleisten-Steine R2/R3 +0,51/+0,55. ST hilft in R2 etwas, R5 kippt von +0,95 auf
      -0,21 (Tiling-Punkte R5 -0,63 statt +0,03).
    - Sechs Kennzahlen (gepoolt, je Partie): eigene Punkte B 58,17 gegen A 64,36 (A minus B 6,19); Platten A minus B
      +0,95 (SE 0,28; ohne ST +1,70), davon je Partie mit aktivem Kriterium B minus A: Spezialfelder -2,16, Vertikale
      Reihen -1,60, Eckplatten -0,40, Diagonale +0,65, Mehrfarbige Felder +0,36, Rest unter 0,2; Strafleiste (Boden)
      B 9,61 gegen A 8,40 Strafpunkte; volle Spalten B 0,89 gegen A 1,10 (ohne ST 0,86/1,09); vollgemachte
      Musterreihen R1 +0,32 (z +10,4) und R5 +0,18, sonst ohne Unterschied.
    - Chips (B minus A): eingesetzt gesamt -0,24 (t -1,9) und -0,08 (t -0,6), ungenutzt am Ende entsprechend +0,24/+0,08
      je Brett; kein klares Signal.
    - `[tiling_st]`-Zaehler (Seite B, `tools/probes/tiling_st_cost_from_arena.py`, Artefakte `g3_b14st_t7{6,7}_st_counters.json`):
      Ankunft 14,7/15,3 % der Sims, 147/177 Abschluesse je Suche, andere Wahl als S0 an 8,4/8,1 % der Grenzknoten,
      Rueckfaelle wegen Budget 1.302/2.164 (fast nur R4).
    - **Laufzeit, Widerspruch zum Kostentor:** Arena-Wanduhr 5.361/4.979 s (13,4/12,4 s je Partie, 14 Threads) gegen
      2.885/2.876 s ohne ST (t74/t75), Faktor rund 1,8 statt 1,06 aus dem Kostentor. Die Zaehler weisen allein der
      Aufzaehlung und Abschluss-Bewertung 5,7/6,5 s je Partie zu. Nebenlast war NICHT ausgeschlossen (die g3-Sitzung
      trainierte auf der GPU, PID 42476); die Zahl ist GEBREMST und keine Planungsgroesse. Herleitung, nicht geprueft: das
      Kostentor mit 20 Partien auf 14 Threads unterschaetzt, und hier gibt es mehr Abschluesse je Suche (147-177 gegen 106).
    - Folge: der Einbruch bleibt auch mit ST. Als weiterer Weg ist der Loeser-Ziel-Kopf g3-b19
      (`PREREG_entity_solver_target_head.md`) gebaut und eingetaktet; ueber Arm (2S) und die Korpus-Frage entscheidet der
      Nutzer.
  - **KOSTENTORE GELAUFEN 2026-12-15, exklusiv** (Maschine von der g3-Sitzung freigegeben; kein Wheel-Tausch noetig,
    `engine/` seit `e71b0f49` unveraendert, Anker dort GRUEN). Kein Staerke-Urteil.
    - **ST-Kostentor** (`tools/chains/entity_st_cost_gate.ps1`, neu `-Variant`): Netz `g3-b14s1` (S4, leaf eu), Spec
      der b14-Arena (zwei Paesse roh, S0), 10 Paare = 20 Partien je Lauf, Arena-Seed 20261401, 14 Threads, @400.
      Einheit Wanduhr je Partie (beide Seiten zusammen, nur Seite B mit ST).
      - **Ohne S:** Bestand 7,58 s, ST 8,05 s je Partie, Faktor **1,06** (+0,47 s). Ankunft an der Tiling-Grenze 14,2 %
        der Sims (n 480.018 Sims in 1.224 Suchen, R1-R4 je 11-17 %), 5.591 Grenzknoten, 106 Abschluesse je Suche,
        kein Rueckfall; ST waehlt an 8,0 % der Grenzknoten anders als S0. Artefakte `st_cost_gate_s1{,_base,_st,_counters}.json`.
      - **Mit S** (`two_pass_symmetric` 1 auf beiden Seiten, Spec `g3_b14_specs/p2s_g3-b14s1.spec.json`): Bestand
        6,77 s, ST 9,82 s je Partie, Faktor **1,45** (+3,05 s). Ankunft 15,3 %, 6.989 Grenzknoten, 257 Abschluesse je
        Suche, 51 Rueckfaelle wegen Budget (R3/R4), andere Wahl als S0 an 26,6 % der Grenzknoten. Artefakte
        `st_cost_gate_s1_s{,_base,_st,_counters}.json`.
      - Lesart (Herleitung, nicht geprueft): S laesst mehr Abschluesse je Grenzknoten bewerten, daher die Mehrkosten;
        n 20 Partien je Lauf, ein Seed, die Faktoren sind Planungsgroessen, keine Schaetzung mit Fehlerband.
    - **S4-Kostenmessung** (`engine/examples/solver_input_cost_probe.rs`, `--games 20 --stride 3 --seed 1`, ein
      Thread, Loeser-Zwischenspeicher an; Artefakt `solver_input_cost.json`): n 1.038 Zustaende, Merkmalsbau mit
      Loeser-Werten 158 us, ohne 5,7 us je Zustand, **Loeser-Anteil am Merkmalsbau 96 %** (Drafting 96 %, Tiling 98 %;
      R3-Tiling 671 gegen 8,9 us). Das ist NICHT der Anteil an der Partiezeit; der folgt erst mit dem
      Merkmalsbau-Anteil aus dem Self-Play-Kostenprofil (`profiling.rs`, FeatureBuild), nicht gemessen.
  - **ST GEBAUT 2026-12-14** (Zweig `st-tiling-leaf`, nach main gemischt als `af36a968`). Spec-Feld
    `tiling_leaf_enumeration` (0/1, Default 0, je Seite). Bei 1 bekommt ein Grenzknoten der Drafting-Suche (terminal,
    Phase Tiling, Runde 1-4; Blatt-Entscheid heute in `make_node_at`, net_mcts.rs, nicht mehr Zeile 4840) das
    Maximum der Blattbewertung ueber alle Abschluesse des eigenen Tilings (`enumerate_tiling_completions`, inkl.
    Chip-Zuteilungen und Aufhoeren), Endzustaende im Batch (`eval_batch_ex`, Bloecke zu 128). Runde 5 bleibt Bestand
    (dort waehlt SR5). Rueckfall auf den Bestandswert bei leerer Aufzaehlung, gerissenem Budget/Deckel oder
    Netzfehler, gezaehlt. Arena-Logzeile `[tiling_st]`, Kostentor-Kette `tools/chains/entity_st_cost_gate.ps1`.
    **ENTSCHIEDEN vom Koordinator** (Nutzer 2026-12-14: "es liegt an dir"): (a) Besitzer des aufgezaehlten Tilings
    ist der Wurzelspieler, unabhaengig davon, wer am Grenzknoten am Zug ist (die Bretter sind getrennt,
    `execute_full_tiling` aendert nur das eigene); (b) jeder Abschluss laeuft durch dieselbe Blattkette wie jedes
    andere Blatt, nicht durch den Rohwert von S0, damit im Baum keine zwei Skalen mischen; der Zaehler
    `argmax_differs` zeigt, wie oft das die Wahl gegenueber S0 aendert; (c) Rueckfall statt "Maximum ueber die
    gefundenen" bei Budgetbruch, Haeufigkeit zeigt das Kostentor. Pruefung laut Bau-Agent: 6 neue Rust-Tests gruen,
    Lib 1.045 gruen, 1 rot (bekannter Flake `role_swap_gives_the_same_game`, einzeln gruen); vom Koordinator
    nachgeprueft: Commits, Feld im Code, kein Konflikt mit main. NICHT gelaufen: Wheel, Anker-Pruefung,
    Kostentor.
  - **ARM S UNTER ST, registriert 2026-12-14 VOR Bau und Lauf** (Nutzer in der g3-Sitzung: *"ja, beides"*, ueber
    diese Sitzung eingetragen). Herkunft: `PREREG_entity_g3_experiment_plan.md` par.12b, Arm S (Spec-Feld
    `two_pass_symmetric` 1, beide Paesse nullsummen-konsistent gemittelt) schlug Z (zwei Paesse, Bestand) mit
    +5,33 Punkten je Partie (z 9,4, laut Kopf jener Prereg), rund 60 Prozent davon Tiling-Punkte, gemessen mit
    Loeser-Eingaben und S0-Tiling. **Geprueft 2026-12-14, dass S unter ST mitwirkt:** ST bewertet jeden Abschluss
    ueber `node_from_net_outputs` mit einer Kopie der Suchkonfiguration (`leaf_cfg`, net_mcts.rs:4833), der Gegner-
    Pass laeuft, wenn der Knoten ihn braucht (`need_other_pass` aus `single_pass_at`, net_mcts.rs:5418 und 7543;
    Batch net_mcts.rs:4859-4884), und die Mittelung von S sitzt in genau diesem Pfad (net_mcts.rs:5676). Die
    S0-Wahl selbst (`value_select_win_prob`, Rohwert, ein Pass) liest S NICHT; S2 ebenso nicht (laut Modulkopf
    `tiling_search.rs`, S2 ist zurueckgestellt). **Arm (2S):** wie Hauptarm (2), dasselbe Netz, Spec zusaetzlich
    `two_pass_symmetric` 1; gemessen als gepaarte Arena (2S) gegen (2), ohne eigenes Training. Erst wenn (2S)
    gewinnt, wird ueber ein Training mit S im Self-Play entschieden (Nutzer-Wort). Mass wie bei den S4-Armen:
    Punkte je Partie gepaart, Chip-Nutzung Runde 1-4, sechs Kennzahlen; Kosten: das ST-Kostentor laeuft zusaetzlich
    einmal mit S-Spec (beide Seiten mit zwei Paessen, daher ungefaehr gleiche Netzlast erwartet, Annahme). Grenzen:
    `two_pass_symmetric` 1 verlangt `single_pass_other_val` 0 und verbietet `round_transition_leaf` 1 (net_mcts.rs:2435,
    2749). Ob der Vorsprung unter ST groesser oder kleiner ausfaellt als +5,33, ist offen: ein Teil des Tiling-
    Vorsprungs von S kam aus der Drafting-Suche, die ST jetzt um die Aufzaehlung erweitert.
- **LOESER ALS LERNZIEL (Nutzer 2026-12-15):** statt der 92 Loeser-Werte im Eingang lernt ein Hilfskopf sie im Training
  vorherzusagen (Arm g3-b19, eigene Prereg `PREREG_entity_solver_target_head.md`, gebaut und als Lauf registriert, Arena
  gegen g3-b14 und g3-b01). Nutzer: *"der löser ist eigentlich nur eine krücke ohne weitsicht ... und der löser kostet
  laufzeit"*.
- **Zwei Kandidaten der g3-Sitzung fuer den Tiling-Wert (2026-12-15):** (1) S0-Wert als `root_q` ins Tiling-Record:
  vom Nutzer VERWORFEN (*"Kandidat 1 lassen wir weg"*, auch nicht als Feld ohne Training; Einwand der Tiling-Sitzung:
  das Maximum ueber bis zu 512 verrauschte Netzwerte liegt systematisch zu hoch, als 70-%-Ziel lernt das Netz seine
  Ueberschaetzungen, Herleitung). (2) Rundenmarge als Beimischung ins Ziel der Rundenbloecke R1-R4: offen, Entscheid
  nach der Arena g3-b19 gegen g3-b14 (`PREREG_entity_solver_target_head.md` par.10.2; Seed 1 ohne Effekt, Seed 2 offen).
- **g3-b19 TRAEGT NICHT (2026-12-15, `PREREG_entity_solver_target_head.md` par.10.3):** der Loeser-Kopf holt gegen
  g3-b14 nichts (Seed 1 -0,12, Seed 2 nach 20 Bloecken -0,34), auf Nutzer-Entscheid wegen Aussichtslosigkeit beendet.
  Nach der Empfehlung der g3-Sitzung ist Kandidat 2 damit zweitrangig; Entscheid beim Nutzer.
- **KORREKTUR Kandidat 2 (2026-12-15, Hinweis der g3-Sitzung, vom Koordinator nachgelesen):** die Rundenbloecke der
  g3-Linie lernen das Rundenergebnis BEREITS. Alle g3-Ketten bauen sie in Blockform d (`tools/chains/g3_block_stages.ps1`
  Zeilen 5-6: Stufe 1 `round_margin`, Stufe 2 `round_dist_convolved`, mu 0); Stufe 1 hat als Ziel die Rest-Margin der
  RUNDE, Stufe 2 die Faltung aus Rundenverteilung und Verteilung ab der Folgerunde (`tools/probes/round_block_probe.py`
  Docstring 163-182). Kandidat 2 ist damit im Kern gebaut und laeuft in jedem g3-Netz mit, auch in g3-b14 und g3-b19;
  er ist als offener Punkt gestrichen. Offen waere hoechstens eine andere Gewichtung (mehr Rundenanteil in fruehen
  Runden), ein eigener, kleinerer Kandidat, der nicht registriert ist.

## par.4i-g Krueckenabbau ab g4: Selbstverbesserungs-Schleife statt Loeser-Eingaben (registriert 2026-12-16, VOR Bau und Lauf)

**Nutzer 2026-12-16:** auf den Vorschlag, die Loeser-Eingaben erst in einer spaeteren Generation abzubauen: *"das ist
mir zu spät. seit g1 erzählst du mir es kommt in der nächsten generation"*; zum Zweck: *"der löser kostet laufzeit und
war eigentlich nur eine krücke damit das netz selbst lernen kann wie das tiling funktioniert"*; Auftrag: *"überleg dir
einen mechanismus wie das netz (zb mithilfe einer kleinen suche) garantiert lernt besser zu werden. beim drafting haben
wir ja auch den mechanismus dass es via suche und netz besser wird"*; Ort: diese Prereg, keine eigene.

**Entscheid:** ab g4 laeuft die Linie OHNE die 92 Loeser-Eingaben (S4-Eingang, `neural_net.SOLVER_INPUT_INDICES`). Der
Einbruch von g3-b14 (-6,65, par.4i-f) ist der Preis des Abbaus, kein Tor: er wird je Generation als Fortschrittsmarke
gemessen, nicht als Abnahmebedingung.

**Mechanismus (dieselbe Schleife wie im Drafting):** Suche verbessert den Zug relativ zu den Netzwerten, das Netz lernt
aus den Partien dieser Suche, die naechste Suche startet von besseren Werten.
1. **Tiling-Entscheid = Suche:** S0, die vollstaendige Aufzaehlung der eigenen Abschluesse mit Wahl nach Netzwert
   (par.10.21), ist bereits Standard der Linie im Self-Play (`PREREG_entity_g3_window.md` Zeile 57). Sie ist die
   "kleine Suche" des Tilings; die Minisuche S2 waere eine Teilmenge davon (Baum nach rund 6 Knoten erschoepft,
   par.4i-e) und wird dafuer nicht gebraucht.
2. **Drafting sieht das eigene Tiling: ST im Self-Play.** Erreicht die Drafting-Suche das Rundenende, bewertet sie das
   Blatt als Maximum ueber die eigenen Abschluesse (par.4i-d). Damit tragen die Drafting-Ziele (completed-Q, Wurzelwert)
   die Vorschau auf das EIGENE Tiling, die bisher die Loeser-Eingaben als Vorschau auf das Tiling des Loesers lieferten.
   Spec-Feld `tiling_leaf_enumeration` 1 in der Erzeuger-Spec; der Kontext wird im Gumbel-Baumbau gesetzt
   (`engine/src/net_mcts.rs` `with_tiling_leaf_context`, Aufruf in `build_gumbel_tree_inner_for_body`, Zeile 8288),
   also ohne Bau. NICHT geprueft: ST in einer ganzen Self-Play-Partie (Smoke vor der Erzeugung).
3. **Anker gegen Selbstbetrug:** Wertkopf und Rundenbloecke (Blockform d: Rest-Margin der Runde, gefaltet mit dem Rest
   der Partie) lernen weiter aus den ECHTEN Ausgaengen dieser Partien. Kein Loeser, kein Hilfskopf (g3-b19 negativ).

**Was "garantiert" heisst:** die Gumbel-Suche verbessert die Wahl relativ zu den Netzwerten (Verbesserungseigenschaft
von Gumbel mit sequential halving); dass die Werte stimmen, sichert nur das Lernen aus echten Ausgaengen. Das ist
dieselbe Garantie wie im Drafting, nicht mehr.

**Korrektur einer Chat-Aussage vom selben Tag:** ein eigenes Policy-Ziel fuer Tiling-Schritte (completed-Q aus S0) ist
fuer die Schleife NICHT noetig. Den Tiling-Entscheid trifft die Aufzaehlung mit dem Wertkopf, nicht die Policy; die
Schleife laeuft ueber den Wertkopf. Ein Tiling-Policy-Ziel braeuchte nur ein Tiling OHNE Aufzaehlung (S1), das
zurueckgestellt ist.

**Ablauf (jeder Lauf nur auf Nutzer-Wort, eingetaktet von der g3-Sitzung):**
1. **g4-Erzeuger ohne Loeser-Eingaben trainieren:** der Erzeuger nach der g4-Plan-Prereg (Paket g3-b06: Fenster
   52.000, Chip-Gedaechtnis; dazu der Kopf-Ast wie g3-b18, dort par.9a-3), aber mit `MOSAIC_NO_SOLVER_INPUTS` 1 von
   Anfang an (kein Warmstart-Schnitt), zwei Seeds. Kennung beim Bau, vorher ueber alle Zweige greppen.
2. **Arena gegen Tessa** (Bauform der g3-Aeste, 200 Paare je Seed, Block 5, gepoolt 80 Bloecke, Spec mit S0 und ST).
   Sicherung, kein Rezept-Tor: der Erzeuger soll nicht schwaecher sein als der amtierende Champion (Margin > 0). Der
   Abstand zu g3-b06 wird als Befund mitgemessen (`PREREG_entity_g4_experiment_plan.md` par.9a-1: g3-b06 gegen Tessa
   +11,83).
3. **g4-Erzeugung mit diesem Netz:** S0 und ST in der Erzeuger-Spec, ohne Loeser-Eingaben; der S-Split nach par.4c der
   g4-Plan-Prereg bleibt.
4. **g4-Netze ohne Loeser-Eingaben trainiert.** Fortschrittsmarke je Generation: Margin gegen ein gleich trainiertes
   Netz MIT Loeser-Eingaben (Verfahren wie g3-b14 gegen g3-b01); wird die Luecke kleiner, laeuft die Schleife.

**Offen, nicht gemessen:** Kosten von ST im Self-Play (in der Arena rund Faktor 1,8 je Partie, GEBREMST,
`docs/measured_runtimes.md`; dagegen entfaellt der Loeser-Merkmalsbau); wie schnell die Luecke je Generation schrumpft.

### par.4i-g-1 Bau und Smoke (2026-12-16, Nutzer: *"ja, prüf das und bau es"*, *"ja mach das"*)

**Regelbedingung fuer SR5 ohne Arena, geprueft in `docs/engine_manual.md`:** Abschnitt 2 (Kuppel und Strafleiste je
Spielerbrett; Kuppelplatten werden im Drafting genommen), Abschnitt 4 "Phase 2: Tiling" und "Round-End Settlement"
(Wertung, Strafleiste und Startspielerstein je Spieler; die Untergrenze 0 gilt je Spielerstand), Abschnitt 5
(Spezialfliesen-Vorrat kann nie leerlaufen), Abschnitt 6 (Wertungsplatten je eigenem Brett, keine Mehrheits- oder
Wettlauf-Wertung; Gleichstand entscheidet der Startspielerstein aus dem Drafting). Der eigene Abschluss in Runde 5
beeinflusst den Gegner also nicht, der Offline-Endstand ist der echte Endstand. HAELT.

**Bau (`engine/src/self_play.rs`):**
- **SR5 adaptiv:** `enumerate_round5_adaptive` zaehlt erst mit dem Grundbudget (20.000 Knoten, 512 Abschluesse); nur
  wenn eine Marke reisst, neu mit dem 10-fachen Budget, hoechstens zwei Stufen (Notdeckel 100-fach, ein Zaehler,
  keine Wanduhr). Zaehler `sr5_escalations` im Record, `[tiling_r5]` um `esc,esc_sum` erweitert. Hinter dem
  bestehenden Spec-Feld `round5_tiling_enumeration`; Runde 5 bleibt in der Linie beim Bestand (Nutzer 2026-12-16:
  *"runde 5 ist mir egal"*), die Arena von SR5 entfaellt.
- **S0 ohne mitrechnenden Loeser im Self-Play:** der Self-Play-Record schreibt die Abweichung vom Loeser nicht, darum
  ruft `resolve_tiling_step_value_select` den Loeser dort nur noch im Rueckfall (leere Menge). Die Wahl ist dieselbe
  (der Loeser ist rein lesend, entscheidet nur im Rueckfall); die Arena zaehlt die Abweichung weiter. Kein Knopf.
- Tests: `cargo test --release --lib -- sr5 value_select s0 tiling_r5` 11 OK (drei neue fuer das adaptive Budget).
  Wheel neu gebaut; Anker-Drift `hv4_anchor` GRUEN (`evaluations/artifacts/anchor_drift_sr5_adaptive_20261216.json`).
  NICHT gemessen: wie viel Wanduhr der weggefallene Loeser-Aufruf in S0 spart.

**ST-Smoke im Self-Play** (`models/entity_g4_st_smoke.recipe.json`; Netz g3-b14s1 ohne Loeser-Eingaben, S0,
Erzeugungsform wie g3; Arme ohne/mit `tiling_leaf_enumeration`, gleiche Seeds 20297000 ff., je 20 Partien,
10 Threads, exklusiv): **ST laeuft im Self-Play.** Beide Arme 20 von 20 Partien, kein Fehler. Die Partien sind Record
fuer Record gleich bis zu einem Drafting-Zug kurz vor dem ersten Rundenende (Record 18 bis 26 je Partie, Grundmenge
20 Partien) und danach verschieden: ST greift dort, wo die Suche das Rundenende erreicht. **Wanduhr 2,46 s je Partie
ohne, 3,73 s mit ST, Faktor 1,52** (`docs/measured_runtimes.md`). Zaehler `[tiling_st]` schreibt der Self-Play-Pfad
nicht; Ankunftsquote im Self-Play nicht erhoben.

**Vorschlag g3-Arm der Schleife (Nutzer 2026-12-16: *"warum kannst das nicht schon in g3 mit einem arm testen"*),
noch NICHT registriert als Lauf:** Self-Play mit g3-b14 plus S0 und ST, Nachtraining von g3-b14 auf einem Fenster mit
diesen Partien, Arena gegen g3-b14 und g3-b01. Frage: wird der Abstand zum Netz mit Loeser-Eingaben (-6,65) kleiner?
Partienzahl, Kennungen und Abnahme beim Registrieren; Kosten je Partie aus dem Smoke (3,73 s bei 10 Threads).

## par.4i-h Das Netz lernt von der Kruecke: Lehrer mit, Schueler ohne Loeser-Eingaben (registriert 2026-12-16, VOR Bau und Lauf)

**Nutzer 2026-12-16:** auf "das Self-Play laesst sich nicht ersetzen": *"das ist nicht logisch. das netz soll von der
krücke lernen um es zu ersetzen"*; dann *"ja nimm es auf. und dann ein nachtraining des schülers mit dem lehrer
(dagger?)"*. Dazu der Messweg ohne Arena (Nutzer: *"du kannst erm vorhandene spiele zeigen wo das ergebnis bekannt ist
und schaust wie dort getilt wurde"*).

**Rollen:** Lehrer = g3-b01 (MIT Loeser-Eingaben, Spec mit S0). Schueler = dasselbe Netz OHNE Loeser-Eingaben
(Ausgangspunkt g3-b14, S4-Eingang, `MOSAIC_NO_SOLVER_INPUTS` 1). Der Lehrer rechnet mit der Kruecke, der Schueler soll
dasselbe ohne sie treffen.

**Abgrenzung (Herleitung aus vorhandenen Befunden):**
- g3-b19 (Loeser-Ziel-Kopf, negativ) lernte die rohen 92 Loeser-Werte, also die EINGABE der Kruecke. Hier lernt der
  Schueler, was der Lehrer DARAUS macht: Zugverteilung und Bewertung.
- Die Policy-Ziele des g3-Fensters stammen bereits aus einer Suche MIT Kruecke (Erzeuger g2-b90); g3-b14 hat sie
  gelernt und verliert trotzdem -6,65. Eine reine Policy-Destillation auf denselben Stellungen ist darum weitgehend
  schon gelaufen. Neu sind (a) Lehrer-Bewertungen statt Partieausgaengen als Wertziel und (b) Stellungen, die der
  SCHUELER selbst erreicht (DAgger).

**Stufen:**
- **D1 Destillation auf vorhandenen Stellungen:** der Lehrer bewertet die Stellungen des g3-Fensters neu (Policy und
  Wert bzw. Suchwert), der Schueler wird darauf nachtrainiert. Werkzeug: vor dem Bau zu klaeren, ob eine vorhandene
  Neubewertung (Lehrerstufe der Rundenbloecke, `self_play.py --label-model`) Policy UND Wert auf einem ganzen Fenster
  liefert; sonst eigener Baustein (CLAUDE.md "Ausfuehrungsdateien wachsen nicht mit jedem Arm").
- **D2 DAgger (Nachtraining mit dem Lehrer):** der Schueler spielt Self-Play (S0, ST nach par.4i-g), der Lehrer sucht an
  jeder Drafting-Entscheidung zusaetzlich auf dem exakten Partiezustand. Vorhanden: `self_play.py --label-model`,
  `--label-spec`, `--label-sims` (Hilfetext `self_play.py:817-831`, `PREREG_entity_search_generations.md` par.6): der
  Record traegt Lehrer-Policy, `root_q` und `root_child_q`, Wertziele und Tiling bleiben die der Schueler-Partie.
  Schueler wird auf Fenster plus DAgger-Partien nachtrainiert. Offen, nicht geprueft: ob die Engine fuer den Lehrer die
  Loeser-Eingaben rechnet, waehrend der Schueler sie nicht hat (Merkmale je Netz nach Flach-Breite); ob die vorhandene
  lambda-Mischung des Wertziels mit `root_q` (`engine/py/corpus_build.py:158`) den Lehrer-Suchwert aus DAgger-Records
  liest; ob das Tiling der Schueler-Partie (S0 mit Schueler-Wertkopf) einen Lehrer-Bezug braucht.

**Messung (ohne Arena bis zum Schluss):**
1. **Sonde `tools/probes/tiling_choice_compare.py` (im Bau, 2026-12-16):** auf Stellungen vorhandener Partien mit
   bekanntem Ausgang (g3-Validierungsfenster, Tiling-Beginn Runde 1-4) waehlen zwei Netze per S0 ihren Abschluss;
   berichtet wird, wie oft und worin sie sich UNTERSCHEIDEN (andere Reihen, andere Zellen, Chips, Tiling-Punkte),
   deskriptiv dazu die Endmargin nach Gleich/Ungleich. Bezug heute: g3-b01 gegen g3-b14. Nach D1/D2: Lehrer gegen
   Schueler; legt der Schueler wieder wie der Lehrer, wirkt das Lernen.
2. **Vorschau-Kalibrierung:** Rundenbloecke sagen das Rundenergebnis auf festen Stellungen voraus
   (`tools/probes/round_block_probe.py`), Schueler gegen Lehrer.
3. **Arena** erst fuer den Kandidaten, der den g4-Erzeuger stellen soll.

**Volumen, Kennungen, Abnahmeschwellen:** beim Registrieren des Laufs, nach dem ersten Sondenbefund. Lauf nur auf
Nutzer-Wort, eingetaktet von der g3-Sitzung.

### par.4i-h-1 Erster Sondenbefund: das Tiling unterscheidet sich kaum, der Verlust liegt im Drafting (2026-12-16)

`tools/probes/tiling_choice_compare.py` (Bau Commit `effe59cd`), Grundmenge: Tiling-Beginn je (Partie, Brett, Runde)
der Runden 1-4 aus `data/window_entity_g3_val.txt`, n 2.000 Stellungen (R1 430, R2 502, R3 530, R4 538), Abschluss
per S0 je Netz; Artefakte `evaluations/artifacts/tiling_choice_compare_g3-b01s1_vs_g3-b14s1.json` und
`..._g3-b01s1_vs_g3-b01s2.json`; Wanduhr 127 s je Lauf, 0,063 s je Stellung.

| Anteil gleicher Abschluss (Einheit Anteil der Stellungen) | gesamt | R1 | R2 | R3 | R4 |
| --- | --- | --- | --- | --- | --- |
| g3-b01s1 gegen g3-b01s2 (Gegenprobe: beide MIT Loeser, nur Seed verschieden) | 0,765 | 0,972 | 0,717 | 0,655 | 0,753 |
| g3-b01s1 gegen g3-b14s1 (mit gegen ohne Loeser-Eingaben) | 0,720 | 0,967 | 0,677 | 0,636 | 0,645 |

- Ohne Loeser-Eingaben tilt das Netz nur wenig anders, als ein zweiter Seed MIT Loeser es schon tut: gesamt 4,5
  Prozentpunkte weniger Uebereinstimmung, in R4 10,8.
- Im Mittel gleich: Tiling-Punkte je Abschluss 9,76 (mit) gegen 9,74 (ohne), eingesetzte Chips 1,08 gegen 1,04,
  getilte Reihen 3,21 gegen 3,19 (je n 2.000). Bei ungleichem Abschluss (n 560) Punktdifferenz ohne minus mit -0,06;
  worin: andere Reihen 49 %, gleiche Reihen andere Zellen 31 %, nur Chips 2 %.
- **Lesart (Herleitung):** der Einbruch von g3-b14 (-6,65) entsteht NICHT bei der Tiling-Wahl an gegebener Stellung,
  sondern im Drafting davor (Arena: Verlust R2-R4 bei Tiling-Punkten und Strafleiste, par.4i-f). Hebel ist das
  Ziehen ohne Vorschau; D2 (DAgger) beschriftet genau die Drafting-Entscheidungen. Erfolgsmass fuer D2 ist darum
  vor allem die Zuguebereinstimmung Schueler gegen Lehrer im Drafting; die Tiling-Sonde bleibt Kontrolle.

### par.4i-h-2 DAgger-Smoke: Lehrer mit, Schueler ohne Loeser-Eingaben laeuft (2026-12-16)

Klasse `dagger` in `models/entity_g4_st_smoke.recipe.json`: Schueler g3-b14s1 (S0 plus ST), Lehrer g3-b01s1 @400 mit
Spec g3-b01s1, 4 Partien, Seeds 20297500 ff., 10 Threads. **Laeuft ohne Fehler** mit zwei Eingangsbreiten (Lehrer mit,
Schueler ohne Loeser-Eingaben). Records (Grundmenge 801 Records der 4 Partien): 613 mit `label_source` "teacher"
(Drafting), 188 "student" (Tiling und Uebriges); Lehrer-`root_q` in 560 der 613. Wanduhr 62,9 s, 15,71 s je Partie;
KEINE Planungsgroesse: 4 Partien auf 10 Threads lasten die Maschine nicht aus. Nicht geprueft: ob der Lehrer im
Merkmalsbau tatsaechlich die Loeser-Eingaben bekommt (indirekt: ein Breitenfehler waere ein Ladefehler); warum 53
Lehrer-Records ohne `root_q` sind.

### par.4i-h-3 DAgger-Kosten und Lehrer-Entscheid (2026-12-16)

**Kosten gemessen** (Klasse `dagger-cost` in `models/entity_g4_st_smoke.recipe.json`; Schueler g3-b14s1 mit S0 plus
ST, Lehrer g3-b01s1 @400; 40 Partien, Seeds 20297600 ff., 10 Threads, exklusiv): 477,4 s, **11,94 s je Partie**
(Grundmenge 40 Partien, Einheit Wanduhr je Partie bei 10 Threads). Gegen den Schueler allein mit ST (3,73 s, par.4i-g-1)
Faktor 3,2. HERLEITUNG: 2.000 Partien rund 6,6 h, 5.000 rund 16,6 h.

**Lehrer und Schueler (Nutzer 2026-12-16: *"lehrer wird sein g3-b18. schüler dann ähnliche spec wie b18 aber halt
ohne löser"*; *"ja, bau die kette für g3-b20"*):** Lehrer = **g3-b18** (Kopf-Ast auf 52.000 mit Chip-Gedaechtnis,
`PREREG_entity_g4_experiment_plan.md` par.9a-3). Schueler = **g3-b20sN** (N = 1, 2; Kennung ueber alle Zweige gegrept,
frei): wie g3-b18 (Rumpf wie g3-b16, Rundenbloecke `d` auf demselben Stand), einziger Unterschied ohne Loeser-Eingaben
(`MOSAIC_NO_SOLVER_INPUTS` 1, Warmstart `slice`, eigener Cache). Kosten-Bezug: Rumpf g3-b16s1 7.507 s Training plus
697 s Datenaufbau (Manifest `models/manifest_train_g3-b16s1_p_20261215_094313.json`). Die Kosten oben sind mit b01/b14
als Platzhaltern gemessen; gleiche Bauform, die b18-Spec ist darauf NICHT geprueft.

**Training g3-b20 (2026-12-16, Nutzer-Wort ueber die g3-Sitzung: *"ja, g3-b20 auch starten"*):** Kette
`tools/chains/entity_g3_b20.ps1`, beide Seeds fertig, 18.342 s Wanduhr (Seed 1 11.083 s, Seed 2 7.259 s), GEBREMST
(Arena g3-b23 gegen g3-b18 auf der CPU daneben; `g3_b20_chain_laufzeit.json`). Epochenwahl beide Seeds Epoche 4.
Native Paritaet bestanden (max. Abweichung 6,1e-5 bzw. 6,9e-5, Toleranz 1e-3, Eingang 828). Offline gegen g3-b16
(gleiches Rezept MIT Loeser-Eingaben, `val_pool` und `val_frac` laut Manifest gleich), Epoche 4, Grundmenge
Val-Split, Einheit Verlust je Zeile:

| Seed | Policy-Val b20 / b16 | Value-Brier b20 / b16 |
| --- | --- | --- |
| 1 | 1,2346 / 1,2136 (+0,021) | 0,1864 / 0,1781 (+0,0083) |
| 2 | 1,2333 / 1,2121 (+0,021) | 0,1862 / 0,1779 (+0,0083) |

Ohne die 92 Werte verliert das Netz offline auf beiden Seeds gleich, vor allem im Wert. Ob das in der Arena traegt,
misst erst der Vergleich g3-b20 gegen g3-b18 (par.4i-h-4 Punkt 1). Modelle: `alphazero_g3-b20sN_leafeu.onnx`,
Spec `g3-b20sN.spec.json` (Kopie von g3-b18sN).

**Arena g3-b20 gegen g3-b18 (Nutzer 2026-12-16: *"beide arme, S0 zuerst"*):** auf der ZWEITMASCHINE, Kette
`tools/chains/entity_g3_b20_arena.ps1`, Anweisung `tools/chains/entity_g3_b20_arena_remote.md`; 200 Paare @400 je Seed,
zwei Paesse roh, Block 5. Arm S0 (beide Seiten S0, t89/t90) misst die Eingabefrage bei gleichem Tiling, Arm ST (Seite
B zusaetzlich ST, t91/t92) den Schueler in der Form der Linie. Leseregel: gepoolt 80 Bloecke, B minus A, |z| >= 2.

**BEFUND 2026-12-16: g3-b20 verliert in beiden Armen deutlich (z <= -2).** Gelaufen auf der ZWEITMASCHINE, Artefakte
vom Koordinator geholt (SHA-256 der vier fixed200-JSON gleich dem Original), `evaluations/artifacts/g3_b20_t89_*`,
`g3_b20_t90_*`, `g3_b20st_t91_*`, `g3_b20st_t92_*`, Specs `g3_b20_specs/`, `g3_b20st_specs/`. Nachgeprueft in dieser
Sitzung: A ist ueberall g3-b18sN, B g3-b20sN, 400 Sims je Seite, 16 Threads; `tiling_leaf_enumeration` 1 nur in den
B-Specs von t91/t92, sonst alle Specs mit `tiling_value_select` 1 und `single_pass_other_val` 0. Grundmenge 200 Paare
(400 Partien) je Lauf, Einheit Punkte je Partie, B minus A, Bloecke zu 5 Paaren; aus `per_pair_scores` nachgerechnet,
gleich der Meldung des Koordinators:

| Lauf | Arm, Seed | Siege A:B | Marge | SE | z | s je Partie | Wanduhr |
| --- | --- | --- | --- | --- | --- | --- | --- |
| t89 | S0, s1 | 287:113 | -9,32 | 0,91 | -10,2 | 5,50 | 2.199 s |
| t90 | S0, s2 | 261:139 | -6,15 | 0,94 | -6,5 | 5,49 | 2.196 s |
| t91 | ST, s1 | 256:144 | -5,55 | 1,13 | -4,9 | 6,53 | 2.614 s |
| t92 | ST, s2 | 248:152 | -4,90 | 0,94 | -5,2 | 6,45 | 2.580 s |

**Gepoolt 80 Bloecke: S0 -7,74 (SE 0,68, z -11,4); ST -5,23 (SE 0,73, z -7,2).** ST gleicht gegenueber S0 rund
+2,5 aus (ungepaart, verschiedene Partien; SE rund 1,0, Herleitung). Nebenlast auf der ZWEITMASCHINE waehrend der
Laeufe: nicht vermerkt, nicht geprueft.

Sechs Kennzahlen (Werkzeuge `arena_round_breakdown.py`, `plate_points_from_arena.py`, Spalten-Sonde, Chip-Zerlegung;
Grundmenge je Lauf 400 Bretter je Seite, Einheit je Brett bzw. je Partie; Werte B minus A, Spanne ueber die 4 Laeufe):

- **Reihen, Spalten:** praktisch gleich. Volle Spalten B 1,03-1,08 gegen A 1,05-1,13; Spalten >= 4 und >= 3 im
  Rauschen; Zeilenfuellung 18,4-18,7 gegen 18,2-18,5; lange Reihen vollendet 3,05-3,11 gegen 2,97-3,07.
- **Strafleiste:** B traegt mehr. Rundenstrafe inkl. Startspielerstein je Brett +2,77 bis +2,95 (z 4,6 bis 10,2), in
  BEIDEN Armen gleich; Schwerpunkt R1 (+0,45 bis +1,15, z 4,6 bis 12,0) und R3 (+0,77 bis +1,21).
- **Plattenpunkte:** B -0,4 bis -2,0 je Partie; groesster Posten Kriterium Spezialfelder (B -0,7 bis -2,6).
- **Tiling-Punkte je Brett:** S0 -4,97 und -3,41; ST -2,00 und -2,35. Gelegte Steine gleich (-0,06 bis +0,42),
  Chip-Komplettierungen gleich (B 2,52-2,61 gegen A 2,56-2,70).
- **Eigene Punkte:** B 58,6-61,6 gegen A 64,7-68,0. **Margin:** wie Tabelle.

**Lesart (Herleitung, nicht gemessen):** der Verlust hat zwei Teile. (1) Tiling-Punkte: ST holt davon rund die
Haelfte zurueck; ohne Loeser-Eingaben schaetzt der Wert die eigene Tiling-Folge schlechter, und die Vorschau ueber
die eigenen Abschluesse ersetzt das teilweise. (2) Strafe, Startspielerstein, Spezialfelder: rund -3 je Partie, von
ST unberuehrt, also aus dem Drafting. Das passt zu par.4i-h-1 (Verlust im Drafting) und zum Ziel von DAgger (Lehrer
beschriftet die Drafting-Entscheidungen). Vergleich mit g3-b14 (-6,65 gegen g3-b01, par.4i-f) nur grob: anderer Gegner,
andere Basis. Laufzeit: ST-Aufschlag Faktor 1,18 je Partie (6,49 gegen 5,49 s, Mittel je Arm).

### par.4i-h-4 DAgger in Runden, Messung je Runde, PPO als Folgekandidat (2026-12-16)

Nutzer 2026-12-16: *"vielleicht braucht es eh mehr als ein nachtraining"*, dann zu PPO: *"ja, trag das in par.4i-h ein
und lass überprüfen ob es mit der Suche zusammenpasst"*. Plan, nichts davon gebaut oder gelaufen:

1. **Runden statt Block.** Je Runde spielt der aktuelle Schueler (S0 plus ST) rund 2.000 Partien, der Lehrer g3-b18
   sucht an jeder Drafting-Entscheidung mit (`self_play.py --label-model/--label-spec/--label-sims`). Danach wird der
   Schueler von seinen Gewichten aus nachtrainiert (Fenster plus DAgger-Partien, DAgger-Anteil hoeher gewichtet; ob
   nur die vorderen Schichten frei bleiben, wird beim Registrieren der Runde 1 entschieden, `train.py` darauf noch
   nicht geprueft). Aendert sich der Rumpf, laufen die Rundenbloecke neu. Kosten Runde: HERLEITUNG rund 6,6 h CPU
   (11,94 s je Partie, par.4i-h-3) plus Nachtraining. Ort: ZWEITMASCHINE (Nutzer 2026-12-16: *"dagger wird dann auch auf der
   zweitmaschine laufen"*); die Kostenzahl stammt von der HAUPTMASCHINE.
2. **Messung nach jeder Runde, ohne Arena:** Drafting-Zuguebereinstimmung Schueler gegen Lehrer an denselben
   Stellungen des Val-Fensters, Massstab Seed-Kontrolle g3-b18s1 gegen g3-b18s2; daneben `tiling_choice_compare.py`
   Schueler gegen Lehrer; Wert- und Policy-Verlust auf dem Val-Satz duerfen nicht schlechter werden. Ausgangswert ist
   g3-b20 ohne DAgger gegen g3-b18 (die 72,0 % aus par.4i-h-1 sind das Paar b01/b14, nicht dieses). Werkzeug fuer die
   Drafting-Uebereinstimmung: vorhandenes suchen (Kandidat `tools/probes/value_tower_move_divergence.py`, ungeprueft).
3. **Stoppregel:** weiter, solange die Luecke zur Seed-Kontrolle merklich schrumpft; Stopp, wenn sie zwei Runden lang
   nicht schrumpft. Steigt die Uebereinstimmung nach Runde 1 nicht messbar: keine Runde 2, keine Arena, DAgger hier
   negativ registriert. Schwellen werden beim Registrieren der Runde 1 als Zahlen festgelegt. Arena erst am Ende:
   gepaart g3-b20 mit DAgger gegen ohne, dann gegen g3-b18.
3a. **Runde 1 vergleicht zwei Nachtrainings auf DENSELBEN DAgger-Partien** (Nutzer 2026-12-16: *"ja"* auf die
   Frage, ob Runde 1 die Varianten A und B auf denselben Partien vergleicht): **A** nur die vorderen Schichten
   (Eingang und Fusion) trainieren, der Rest eingefroren; **B** volles Nachtraining. Die Partien entstehen einmal, je
   Variante kommt nur das Nachtraining dazu. Gemessen wie Punkt 2 (Luecke zum Lehrer, Val-Verluste); die bessere
   Variante traegt Runde 2. Bau offen: `train.py` hat keinen allgemeinen Knopf "nur vordere Schichten", Einfrieren gibt
   es nur in den Turm-Varianten von g2 (`--towers-freeze-value-tower`, `train.py:324`; Phase-2-Einfrieren
   `train.py:2285`); ob sich das auf die Bauform von g3-b20 uebertragen laesst, ist ungeprueft.
3c. **Erzeugung Runde 1 vorbereitet (2026-12-16, Nutzer: *"dagger runde 1 kommt auf die zweitmaschine"*):** Rezept
   `models/entity_g3_dagger_r1.recipe.json` (Klassen `smoke` 40, `s1` und `s2` je 1.000 Partien; Schueler g3-b20sN mit
   S0 plus ST ueber `g3-b20sN-st.spec.json`, Lehrer g3-b18sN @400; Seeds 20297800 ff., 20298000 ff., 20299000 ff.,
   gegrept frei), Anweisung `tools/chains/entity_g3_dagger_r1_remote.md`; auf der ZWEITMASCHINE nach den vier
   Arena-Laeufen, Smoke zuerst als Kostenmessung. Gestartet: noch nicht.
3d. **Nachtraining Runde 1, registriert VOR dem Lauf (2026-12-17; Nutzer: *"es ist das go ahead das thema für die
   nächsten 8h selbstständig voranzutreiben"*; Kette vom Koordinator geprueft und freigegeben):** Kette
   `tools/chains/entity_g3_dagger_r1_train.ps1`, Rezept `models/entity_g3_dagger_r1_train.recipe.json`. Je Seed
   Trainingsliste = 100 DAgger-Dateien des Seeds plus 400 zufaellige Dateien aus `window_entity_g3_52k_train.txt`
   (`tools/build_dagger_r1_lists.py`, Seed 20261217+N), Val-Satz gleich g3-b20. **DAgger-Anteil 20 Prozent der
   Trainingsdateien (natuerlich rund 2 Prozent): Annahme, nicht gemessen**; Grund: der g1-Afterburner mit reinem
   DAgger-Korpus lernte die Partieausgaenge auswendig (PREREG_entity_search_generations.md par.10.17), der
   Fensteranteil soll den Wertkopf halten. Warm aus g3-b20sN, 2 Epochen, lr 5e-5 cosine. **A = g3-b25sN**
   (`--trainable-groups flat_branch,fusion`), **B = g3-b26sN** (voll). Rumpf-Epoche nach kleinster
   `policy_val_loss` (wie g3-b20), danach Rundenbloecke, Export leafeu, native Paritaet, K8a gegen g3-b18sN mit den
   Argumenten der Ausgangsmessung. Vorab: Label-Pruefung (`tools/probes/dagger_label_check.py`), Abbruch, wenn weniger
   als 50 Prozent der Drafting-Policy-Records teacher sind oder teacher-Zeilen ohne Policy-Gewicht. **Stoerquelle:**
   die Rundenbloecke lernen auf der 500er-Liste statt auf 5.100 Dateien wie bei g3-b20; ein Teil einer K8a-Aenderung
   kann daher von den Bloecken kommen. Lesart wie Punkt 3b: Fortschritt, wenn die Luecke zur Seed-Kontrolle
   (35,0 Prozent) gegenueber 52,2/50,6 Prozent um mindestens 4 Prozentpunkte kleiner wird; dazu Val-Policy und
   Val-Wert beider Epochen gegen g3-b20sN (duerfen nicht schlechter werden).
3b. **Bau Variante A und K8a-Ausgangswert (2026-12-16, Nutzer: *"ja, bau variante A und mach die K8a-Ausgangsmessung"*).**
   - Variante A: `train.py --trainable-groups flat_branch,fusion` (`engine/py/dagger_freeze.py`, Commit `651df4f9`);
     trainierbar 1.836.544 von 2.386.307 Parametern (77 %), eingefroren nur Plane-Rumpf `conv` (43.584) und alle Koepfe
     (506.179). A unterscheidet sich von B also nur um Rumpf und Koepfe; die engere Lesart `flat_branch` (425.472)
     geht mit demselben Knopf. Eingefrorene BatchNorm haelt ihre Statistik (Vorwaerts-Haken), AdamW laesst Parameter
     ohne Gradient unberuehrt (Tests `tools/tests/test_dagger_freeze.py`, 10 gruen). NICHT belegt: Bitgleichheit "Knopf
     aus" per Gewichts-SHA (nur indirekt: Aufruf hinter `is not None`, Test), kein echter `train.py`-Lauf mit Knopf.
   - K8a-Ausgangswert (`tools/probes/value_tower_move_divergence.py`, Fenster `window_entity_g3_val.txt`, Spec
     g3-b18s1, 400 Sims, 6 Prozesse, je Paar 500 Drafting-Stellungen aus 407 Partien, 100 je Runde; Grundmenge
     Stellungen, Einheit Anteil mit anderem Zug; Startplatzierungen ausgeschlossen). Rauschboden = gleiches Netz,
     anderer Such-Seed:

     | Paar | Zug verschieden | Rauschboden | R1 / R3 / R5 |
     | --- | --- | --- | --- |
     | g3-b20s1 gegen g3-b18s1 | **52,2 %** (SE 2,2) | 14,2 % | 47 / 60 / 51 % |
     | g3-b20s2 gegen g3-b18s2 | **50,6 %** (SE 2,2) | 13,8 % | 38 / 53 / 58 % |
     | Seed-Kontrolle g3-b18s2 gegen g3-b18s1 | **35,0 %** (SE 2,1) | 14,2 % | 35 / 44 / 30 % |

     Luecke Schueler-Lehrer zur Seed-Kontrolle: rund 16-17 Prozentpunkte, groesser in Runde 3-5 als in Runde 1-2.
     Artefakte `k8a_dagger_baseline_*.json`, Wanduhr 426-447 s je Paar (Hauptmaschine, keine Nebenlast).
     **Stoppregel festgelegt** (Nutzer 2026-12-16: *"ja, 4 Prozentpunkte als Stoppregel"*): eine Runde gilt als
     Fortschritt, wenn sie die K8a-Luecke Schueler-Lehrer zur Seed-Kontrolle um mindestens 4 Prozentpunkte verkleinert
     (rund ein Viertel der Ausgangsluecke, etwa zwei Standardfehler der Differenz). Punkt 3 liest sich damit: Stopp,
     wenn zwei Runden nacheinander weniger als 4 Prozentpunkte bringen; nach Runde 1 ohne 4 Prozentpunkte keine Runde 2.
3e. **Ergebnis Runde 1 (2026-12-17, HAUPTMASCHINE): keine Variante erreicht 4 Prozentpunkte. Nach Punkt 3/3b: keine
     Runde 2, keine Arena, DAgger in dieser Form NEGATIV.** Zusaetzlich zu A und B lief **Variante P = g3-b27sN** (wie A,
     aber nur Policy-Verlust: `value_weight`, `points_weight`, `opp_points_weight` 0; Rezeptklassen p1/p2), weil A und B
     den Wert-Brier verschlechterten. K8a gegen g3-b18sN, dieselben 500 Stellungen wie die Ausgangsmessung (R1-R5 je
     100), gepaart je Stellung (Schluessel Datei/Index) gegen den Ausgang g3-b20sN; Grundmenge Stellungen, Einheit
     Prozentpunkte abweichender Zuege. Ausgang s1 261/500 = 52,2 %, s2 253/500 = 50,6 %; Rauschboden (Netz gegen sich
     selbst) 71/500 = 14,2 % und 69/500; Seed-Kontrolle 35,0 %. Artefakte `k8a_dagger_r1_g3-b2XsN.json`,
     `g3_dagger_r1_g3-b2XsN_epoch_choice.json`:

     | Variante | s1 | s2 | beide Seeds (n 500 Stellungen) |
     | --- | --- | --- | --- |
     | A g3-b25 (flat_branch, fusion) | 249/500, -2,40 pp (SE 2,21) | 238/500, -3,00 pp (SE 2,16) | -2,70 pp, SE 1,49, z -1,81 |
     | B g3-b26 (voll) | 247/500, -2,80 pp (SE 2,23) | 239/500, -2,80 pp (SE 2,24) | -2,80 pp, SE 1,58, z -1,77 |
     | P g3-b27 (wie A, nur Policy) | 272/500, +2,20 pp (SE 2,38) | 249/500, -0,80 pp (SE 2,56) | +0,70 pp, SE 1,89, z +0,37 |

     Val gegen g3-b20sN ep4 (s1 1,2346 / Brier 0,1864, s2 1,2333 / 0,1862), gewaehlte Epoche: A 1,2331/0,1914 und
     1,2349/0,1897; B 1,2397/0,1921 und 1,2402/0,1930 (s2 ep2); P 1,2333/0,1887 und 1,2350/0,1892. Der Brier ist in allen
     sechs Netzen schlechter (+0,0023 bis +0,0068), die Auflage "nicht schlechter als g3-b20sN" also verletzt; bei P
     etwa halb so stark wie bei A. **Poolen:** s1 und s2 benutzen DIESELBEN 500 Stellungen; je Stellung wird das Mittel
     der beiden Seed-Differenzen genommen, n 500 (geclustert nach 407 Partien: SE 1,52 / 1,58 / 1,92, z -1,78 / -1,78 /
     +0,36; Nachrechnung Koordinator).
     Lesart (HERLEITUNG): A und B zeigen in beiden Seeds dieselbe Richtung (rund -2,7 pp), aber unter der Stoppschwelle
     und nicht signifikant; P zeigt keine Richtung. Ein Erklaerungskandidat fuer den Wertverlust ist der 20-Prozent-
     Anteil an Schuelerpartien mit eigenen Ausgaengen (Richtung wie der g1-Afterburner, kleiner), fuer P (ebenfalls HERLEITUNG), dass
     der K8a-Zug in der Suche stark am Wert haengt (par.4i-h-1); beides ungeprueft. Laufzeit je Seed und Variante: Training
     2 Epochen rund 3 min, Kette samt Rundenbloecken, Export, Paritaet und K8a 16-17 min (`g3_dagger_r1_train_laufzeit_*.json`).
     **Rueckbau (Regel "Ausfuehrungsdateien wachsen nicht mit jedem Arm"): `--trainable-groups` (`engine/py/dagger_freeze.py`)
     und die `--label-*`-Optionen von `self_play.py` BLEIBEN bis zum Nutzer-Entscheid**: die Lehrer-Relabel-Partien sind
     auch Datenquelle der Folgefragen (PPO Punkt 4, D3 mit Lehrer-Policy); der Entscheid faellt nicht nachts.
     **ZURUECKGEBAUT 2026-12-19** (Nutzer: *"mach das"*, auf die Empfehlung, alle drei Knoepfe samt Tests
     zurueckzubauen; D3 ist negativ entschieden): `--trainable-groups` (`dagger_freeze.py`), `--file-weight-share`
     (`file_row_weight.py`, `.filerows.json`-Beilage in `build_cache_incremental.py`) und der Lehrer-Modus
     `--label-model/-spec/-sims` samt Rust-Unterbau (`self_play/teacher.rs`, `dagger_teacher_tests.rs`, vier
     `MOSAIC_LABEL_*`-Eintraege im Knopf-Register); `--label-rng-split` bleibt (anderer Knopf). Leser alter Korpora mit
     `label_source`/Lehrer-Feldern bleiben tolerant. Default-Pfad unveraendert: Netz-Paritaets-Fixture ohne Neuerzeugung
     gruen. Geloescht 2026-12-20 (Nutzer: *"Ja, löschen"*): `models/entity_g3_dagger_r1_train.recipe.json`,
     `tools/chains/entity_g3_dagger_r1_train.ps1`, `entity_g3_dagger_r1_remote.md`, `entity_g3_dagger_r1b_gen.ps1`,
     `tools/build_dagger_r1_lists.py` samt Test, `tools/probes/dagger_label_check.py`, dazu (Nutzer: *"Ja, auch
     löschen"*) das Erzeugungsrezept `models/entity_g3_dagger_r1.recipe.json` (Git-Historie).
3f. **Folgevariante "volles Fenster", registriert 2026-12-17 (Nutzer: *"naja 2000 spiele bei einem korpus von 56000 ist
     schon wenig ... da verlierst halt vielfalt"*, dann *"registrier das"*):** Runde 1 hat das Fenster fuer den 20-Prozent-
     Anteil auf 400 von 5.100 Dateien gekuerzt (`data/window_entity_g3_52k_train.txt` 5.100 Dateien, 10 Partien je
     Datei nach Suffix `_g10`; der Schueler sah also rund 4.000 von rund 51.000 Fensterpartien, 2 Epochen). Die
     Brier-Verschlechterung in allen sechs Netzen passt zu Vielfaltsverlust (HERLEITUNG, ungeprueft). Variante:
     **volles Fenster plus die 100 DAgger-Dateien des Seeds, DAgger-Partien per Gewicht statt per gekuerzter Liste
     hochgesetzt**, Kosten etwa wie ein volles Training (g3-b20). Offen beim Bau, vor dem Lauf festzulegen: (1) der
     Mechanismus, denn `train.py` kennt kein Gewicht je Datei (gegreppt: nur Verlustgewichte); Kandidaten sind
     Wiederholung der DAgger-Dateien in der Liste (ob Cache-Bau und Loader Wiederholungen zulassen: ungeprueft) oder
     ein Gewicht je Datei als eigener Baustein; (2) die Hoehe des Gewichts (Setzung; Runde 1 hatte rund das Zehnfache
     des natuerlichen Anteils von 2 Prozent); (3) Start warm aus g3-b20sN oder neu, und die Epochenzahl. Kennung beim
     Bau greppen. Messung und Leseregel wie Runde 1 (K8a gegen g3-b18sN, dieselben 500 Stellungen, gepaart gegen
     g3-b20sN, Fortschritt bei mindestens 4 Prozentpunkten), dazu Wert-Brier nicht schlechter als g3-b20sN.
     Start nur nach Wort des Koordinators zur Maschinenzeit.
     **Festgelegt vor dem Lauf (2026-12-17; Nutzer-Wort ueber den Koordinator: *"DAgger volles Fenster"*; Bau Commit
     `d03e4b5f`):** Kennung **g3-b28sN**, Kette `tools/chains/entity_g3_dagger_r1_train.ps1 -Variant f`, Rezeptklassen
     `f1`/`f2`. (1) Mechanismus: Baustein `engine/py/file_row_weight.py`, Option `--file-weight-share REGEX=ANTEIL`
     (15 Zeilen in `train.py`); Wiederholung in der Liste geht nicht (`tools/build_cache_incremental.py:224-226` bricht
     bei Duplikaten ab). Der Cache traegt keine Datei je Zeile; der Merge schreibt dafuer die Beilage
     `<cache>.filerows.json` (Zeilen je Datei in sortierter Merge-Reihenfolge), der Baustein prueft Namen und
     Zeilensumme gegen den Trainings-Split und multipliziert den Faktor k auf `policy_weights` UND `value_weights`
     (`rw` allein wirkt nicht auf die Policy: `engine/py/train_losses.py:342-347`, `fold_value_weight` danach). Default
     aus bitgleich: Probelauf eine Epoche, gleicher Seed, SHA-256 der Tensoren vor/nach `7194b02c...` gleich (selbst
     nachgerechnet). (2) **Anteil 0,2 (SETZUNG, Bezug Runde 1)** heisst: die DAgger-Zeilen tragen im TRAININGS-Split
     rechnerisch 20 Prozent der Gewichtssumme im Policy-Verlust und in den wertartigen Verlusten (Margin-Wert,
     Rundenbloecke im Rumpftraining, Punkte, Gegnerpunkte; je gewichtetes Mittel mit Gewichtssumme als Nenner); k aus
     den Zeilenzahlen, der reale Policy-Anteil weicht wegen Zeilen mit `pol_w` 0 leicht ab (Probelauf 0,2024) und steht
     im Manifest (`file_weight_share_report`). Validierung ungewichtet (eigener Datensatz, bekommt die Option nicht).
     Das Nachtraining der Rundenbloecke (`round_block_probe`) liest die Option nicht und sieht den natuerlichen Anteil
     (rund 2 Prozent); bewusst so belassen, gemessen wird K8a am Hauptkopf. (3) Warm aus g3-b20sN, volles
     Nachtraining (wie B), 2 Epochen, lr 5e-5 cosine, `lr_t_max` 2, Epochenwahl kleinste `policy_val_loss`. (4) Liste
     je Seed `data/window_dagger_r1f_sN.txt` = 5.200 Fensterdateien plus 100 DAgger-Dateien; `val_frac` 0,0189 ergibt
     bei 5.300 Dateien 100 Val-Dateien, `MOSAIC_VAL_POOL` trifft genau die 100 Val-Dateien des Fensters (Schnittmenge
     selbst gezaehlt: 100), kein DAgger-Name in Val. Cache nur Zusammenfuegen vorhandener Bloecke. Kosten (HERLEITUNG
     aus g3-b20: 6.839,7 s fuer 4 Epochen): rund 3.400 s Training je Seed plus Nachlauf, beide Seeds 2-2,5 h GPU,
     neben CPU-Laeufen GEBREMST.
     **ERGEBNIS 3f (2026-12-17): NICHT GETRAGEN.** K8a gegen g3-b18sN auf denselben 500 Stellungen (100 je Runde,
     Einheit abweichende Zuege): s1 g3-b28 261/500 (52,2 Prozent) gegen g3-b20 261/500; s2 266/500 (53,2 Prozent) gegen
     253/500 (je Runde 47/49/63/54/53 gegen 38/47/53/57/58). Gepoolt je Stellung als Mittel der Seed-Differenzen,
     Cluster-SE ueber 407 Partien: **+1,3 pp MEHR Abweichung (SE 1,53, z +0,85)**; verlangt waren -4 pp.
     Rauschboden (Seed-Kontrolle) 71/500 bzw. 69/500. Wert-Brier ep2 schlechter in beiden Seeds: s1 0,1887 gegen 0,1864,
     s2 0,1876 gegen 0,1862; Policy-Val s2 1,2353 gegen 1,2333. Gewertet ep2 (Epochenwahl kleinste `policy_val_loss`;
     ep1 ebenfalls schlechter, Koordinator geprueft). Kettenlauf 15.653 s, GEBREMST. Herkunft geprueft: K8a lud
     `alphazero_g3-b28s1_leafeu.onnx` aus den Rundenbloecken auf `_p_ep2.pth`; die s1b-Partien und das A1-Nachtraining
     von s1 sind nachgerechnet und gleich (Byte-Vergleich in 3g; A1 auf HEAD neu, alle 84 Tensoren bitgleich,
     `g3-b28s1_a1recheck`, also auch auf der GPU reproduzierbar). Folgerung: mehr Fenster-Vielfalt beim DAgger-Anteil
     0,2 bringt den Schueler NICHT naeher an den Lehrer; damit ist keine DAgger-Variante (Runde 1, B-E, 3f) bei
     4 pp angekommen. Was s2 fuer 4 pp braeuchte (rund 8 pp gegen den eigenen Stand): HERLEITUNG, nicht gemessen.
     **Rueckbau (CLAUDE.md "Ausfuehrungsdateien wachsen nicht mit jedem Arm"):** der Knopf `--file-weight-share`
     (`engine/py/file_row_weight.py`, Einsatz in `train.py`) gehoert in denselben Nutzer-Entscheid wie `--trainable-groups`
     und `--label-*` (Punkt 3e): zurueckbauen oder als "bleibt" begruenden (Kandidat fuer einen PPO- oder
     Suchschleifen-Korpus mit Zusatzanteil). Bis dahin Default aus, bitgleich belegt (oben).
3g. **Mehr DAgger-Partien, registriert 2026-12-17 (Nutzer: *"und denkst 2000 partien sind ausreichend? ... alternativ
     können wir auch mehr partien einplanen wenn die erfolgsschancen dadurch steigen"*):** je Seed 1.000 weitere
     Partien in der Erzeugungsform von Runde 1 (Schueler g3-b20sN mit S0 plus ST, Lehrer-Relabel g3-b18sN @400),
     Rezeptklassen `s1b`/`s2b` in `models/entity_g3_dagger_r1.recipe.json` (Versionen `g3-b20sN-dagger-r1b`, Seeds
     20291000-20291999 und 20292000-20292999, gegreppt frei), Kette `tools/chains/entity_g3_dagger_r1b_gen.ps1`, CPU der
     HAUPTMASCHINE, 14 Threads, erst nach dem Ende der Arena t94. Grund (HERLEITUNG, ungeprueft): bei Anteil 0,2 traegt
     jede der 1.000 DAgger-Partien rund das Zwoelffache einer Fensterpartie; das Risiko, Ausgaenge weniger Partien
     auswendig zu lernen (g1-Afterburner, `PREREG_entity_search_generations.md` par.10.17), sinkt mit doppelter
     Partienzahl bei gleichem Anteil auf die Haelfte des Gewichts je Partie. Kosten (HERLEITUNG aus par.4i-h-3: 11,94 s
     je Partie bei 10 Threads, exklusiv gemessen): 2.000 Partien rund 6,6 h, mit 14 Threads ungemessen. Verwendung:
     3f laeuft zuerst mit den 1.000 Partien je Seed; danach dasselbe Training mit 2.000 Partien je Seed (Runde 1 plus
     r1b), gleicher Anteil 0,2, Kennung beim Bau greppen, Leseregel wie 3f. Ob mehr Partien die Erfolgsaussicht heben,
     ist nicht gemessen; der Vergleich 3f gegen 3g bei sonst gleichem Rezept misst genau das.
     **Leseregel "mehr Partien helfen" (vor dem Lauf, Bedingung des Koordinators):** K8a gegen g3-b18sN auf denselben
     500 Stellungen, gepaart je Stellung 3g (2.000 Partien) gegen 3f (1.000 Partien) je Seed, gepoolt als Mittel der
     beiden Seed-Differenzen je Stellung, n 500, Einheit Prozentpunkte abweichender Zuege. "Mehr Partien helfen" heisst:
     3g zieht mindestens 3 Prozentpunkte seltener anders als 3f (SETZUNG: rund 2 SE der gepoolten Paar-Differenzen aus
     Runde 1, SE 1,49-1,89, par.4i-h-4 Punkt 3e) UND der Wert-Brier von 3g ist nicht schlechter als der von 3f. Davon
     getrennt gilt fuer 3g selbst die Fortschrittsregel von 3f (mindestens 4 Prozentpunkte gegen g3-b20sN).
     Kosten: die Kette schreibt die Wanduhr der Erzeugung in die Lauf-Manifeste (`laufzeit`, 14 Threads); Laufzeiten
     ab dem Start von 3f auf der GPU gelten als GEBREMST. Es laeuft nur EIN CPU-Lauf: dauert die Arena t94 laenger,
     wartet die Kette.
     **Nebenlast-Vorfall 2026-12-17:** der Commit `16f874c7` (pre-commit-Hook) lief um ca. 12:07, kurz nach dem Start von
     s1b (12:06:16); Self-Play ist unter Nebenlast nicht gemessen. Auflage des Koordinators: nach r1b die Chunks von s1b,
     die zwischen 12:06:16 und ca. 12:09 liefen, mit demselben Chunk-Seed neu erzeugen und die Records byte-gleich
     vergleichen. Gleich = erster Beleg, dass Self-Play unter kurzer Nebenlast deterministisch bleibt (nach
     `docs/measured_runtimes.md` bzw. hier eintragen); ungleich = sofort melden, vorher nichts trainieren.
     **Erweitert um den S3-Code (Koordinator 2026-12-17, siehe par.4i-h-7 "GEPARKT"):** nach r1b je ein s1b-Chunk aus
     drei Zeitfenstern (12:06-12:09; um 12:34 vom Spawn-Worker; Ende s1b) per Chunk-Seed auf HEAD neu erzeugen und
     byte-gleich vergleichen (der Hauptprozess haelt S3-Teil 1 bis zum Ende von s1b im Speicher, ein spaeterer Chunk
     ist darum keine Kontrolle); s2b startet einen neuen Hauptprozess auf HEAD und gilt als sauber, sofern seit 12:35
     nichts mehr an den Python-Dateien geaendert wurde. Dazu `round_block_probe` von g3-b28s1 auf HEAD neu rechnen,
     SHA der Gewichte vergleichen. Alle gleich = s1b und 3f s1 freigegeben; einer ungleich = kein Training, kein
     Eintrag, sofort melden. Ein CPU-Lauf zur Zeit. Vierter Chunk (Koordinator 2026-12-17): ein s1b-Chunk aus dem
     Fenster ab 13:00 bis Ende der kurzen python-Aufrufe der Netz-Tiling-Sitzung (Textersetzungen, Index-Generator;
     gemeldet), gleich behandelt.
     **Ausfuehrung (2026-12-17, ab ca. 21:20, Koordinator freigegeben):** Chunks 0 (12:06-12:10), 10, 11, 12 (Worker-
     Starts 12:30:12 / 12:32:23 / 12:34:29, S3-Teil-2-Dateien 12:30:15-12:31:52), 25 (13:00-13:02) und 99 (Ende s1b),
     Seed 20291000 + i (chunk = per_file = 10, Chunk i = Datei i), Version `g3-b20s1-dagger-r1b-bytecheck-c<i>` (passt auf
     kein Listenmuster), Vergleich `tools/probes/generator_repro_probe.py` Record gegen Record, Artefakte
     `evaluations/artifacts/r1b_bytecheck_s1b_c<i>.json`; auf dem INSTALLIERTEN Wheel, mit dem r1b lief (der
     HEAD-Umbau `7e2c1ed0` waere sonst eine zweite Ursache). Dazu A1 von g3-b28s1 neu auf der GPU (Ausgabe
     `g3-b28s1_a1recheck`, Tensorvergleich, nicht Datei-SHA, weil `--save-version` im Checkpoint steht; ob A1 auf der
     GPU bitgenau reproduziert, ist ungeprueft). **Leseregel (Koordinator):** das A1-Training zieht auch CPU, die
     Chunk-Vergleiche laufen also selbst unter Nebenlast (erlaubt: GPU plus ein CPU-Auftrag). Gleich = sauber, mit
     staerkerem Beleg; ungleich = mehrdeutig, dann den betroffenen Chunk OHNE GPU-Last wiederholen, bevor
     "kontaminiert" geschrieben wird. Weicht A1 ab: zweiter HEAD-Lauf als Determinismus-Kontrolle.
     **ERGEBNIS Chunks (2026-12-17, 21:08-21:28): alle sechs REPRODUZIERT, Feld fuer Feld gleich** (`generator_repro_probe`,
     `game_id` ausgenommen): c0 2.038, c10 2.050, c11 2.049, c12 2.027, c25 2.026, c99 2.048 Schritte, je 10 Partien
     (Artefakte `r1b_bytecheck_s1b_c<i>.json`). Gleiches Wheel belegt (`.pyd` mtime 2026-12-16 08:32, vor r1b;
     `engine_config` im r1b- und im Bytecheck-Manifest als Dict gleich, contract_hash `38924f14344daf15`). Die
     Vergleichslaeufe liefen neben dem A1-Recheck auf der GPU (Nebenlast). Folgerung: s1b ist sauber; weder der Commit um
     12:07, noch der S3-Code zwischen 12:30 und 12:35, noch die kurzen python-Aufrufe ab 13:00 haben die Erzeugung
     veraendert. Zugleich erster Beleg, dass Self-Play dieser Bauform unter kurzer Nebenlast deterministisch bleibt
     (n 6 Chunks, 60 Partien, 12.238 Schritte). A1-Recheck: alle 84 Tensoren bitgleich (21:53).
     **3g GESTRICHEN (Nutzer 2026-12-17: *"Nein, 3g streichen"*),** nach 3f (gepoolt +1,3 pp MEHR Abweichung, SE 1,53;
     Brier in beiden Seeds schlechter; Eintrag des 3f-Verdikts folgt nach dem Byte-Vergleich). Die r1b-Partien bleiben
     liegen (Loeschen nur auf eigenes Wort); der Byte-Vergleich bleibt trotzdem noetig, weil er 3f s1 betrifft.
4. **PPO als Folgekandidat**, falls die Kurve flach wird, waehrend der Lehrer noch klar besser zieht. Grund: DAgger
   bringt den Schueler hoechstens auf Lehrerniveau, der Lehrer ist die kurzsichtige Kruecke. Beleg, dass ein
   Ergebnis-Lernsignal ueber den Loeser hinausgeht: die PPO-Linie lernte das Tiling ohne Tiling-Ziel und schlug den
   Loeser ab u549, u949 +2,90 Punkte je Partie in Runde 4-5, gegen Tessa Tiling Runde 2-5 von rund -8,7 auf +1,2
   (`docs/ppo_entity_key_findings.md` 2.4). Vorbehalte dort: Tiling ueber die Policy (in dieser Linie war S1 schwaecher
   als S0), Kritiker ordnet Folgestellungen nicht (2.6), WDL-Kopf ohne Verlust im PPO-Modus (3.1), Code mit der
   PPO-Linie entfernt (Commit `d55382ee`). Ob PPO mit S0/ST und der Gumbel-Suche zusammenpasst, prueft ein Lese-Auftrag;
   Befund folgt hier.

**Befund der Pruefung (Lese-Auftrag 2026-12-16, tragende Stellen selbst nachgelesen): PPO passt in der alten Form NICHT
zur Suche dieser Linie.** S0 und ST lesen nur den Wertkopf, nie eine Tiling-Policy: S0 nimmt `value[0]` je Abschluss
(`engine/src/self_play.rs` `value_select_win_prob`, Zeilen 2897-2906), ST das Maximum ueber alle Abschluesse durch die
Blattkette `node_from_net_outputs` (`engine/src/net_mcts.rs` Kommentar 4536-4562). PPO trainierte aber Policy und einen
Punkte-Kritiker, der Wertkopf bekam keinen Verlust (`docs/ppo_entity_key_findings.md` 3.1). Ein PPO-geschaerftes
Tiling erreicht S0 und ST also nicht; es waere ein eigener Tiling-Spieler (S1 mit RL), der als Nachahmung -0,98 gegen
S0 verlor, dazu brauchte er IDs fuer Chips und Aufhoeren (S3, ungebaut) und die mit Commit `d55382ee` entfernte
Rollout-Umgebung (`batch_env.rs` 4.028 Zeilen, `tools/ppo/*`), angepasst an heutige Eingaben. Agent-Angaben, nicht
selbst geprueft: Zeilenzahlen, S1 -0,98 (SE 0,43, t19).

**Was vom PPO-Gedanken uebrig bleibt:** das Lernsignal aus dem ERGEBNIS, das ueber den Lehrer hinausgeht. Das traegt in
dieser Linie schon der Wertkopf (Rundenbloecke Form d, lambda-Mischung mit `root_q` in `corpus_build.py`), und genau
den liest S0. Folgekandidat statt PPO, falls DAgger abflacht: ein ergebnisnaeheres Wertziel fuer `value[0]` im
bestehenden Training (A1 aus `PREREG_entity_search_hybrid.md` par.4, GAE-Ziel als Zusatzverlust), keine neue
Umgebung. HERLEITUNG, nicht gemessen. Ausserdem nach par.4i-h-1: der Verlust ohne Loeser-Eingaben sitzt im Drafting,
nicht im Tiling.

**Widerspruch im Dokument:** par.4i-d beschreibt ST mit Netz-Priors ueber die Tiling-Zuege; gebaut ist das Maximum
ueber alle Abschluesse ohne Tiling-Policy (Kommentar oben). Massgeblich ist der Code.

**Notnagel in S0 gezaehlt (2026-12-16, Nutzer: *"zähl wie oft der notnagel in s0 einspringt"*):** der Loeser spielt in
S0 nur bei leerer Abschlussmenge (`engine/src/self_play.rs` `resolve_tiling_step_value_select`, `let Some(..) else`).
Im Record steht dann `tiling_choice.chooser` = "solver" statt "s0" (`tiling_choice_field`). Gezaehlt in Runde 1-4 auf
Seiten, die in derselben Partie S0 benutzen: **0 von 46.258 S0-Schritten** (Stichprobe 150 von 5.101 Dateien des
Fensters `data/window_entity_g3_52k_train.txt`, Seed 20261216, Erzeuger g1-b58 und g2-b90s1/s2) und **0 von 1.462**
(DAgger-Kostenlauf, 40 Partien). Die 6.401 Loeser-Schritte der Stichprobe stammen alle von v35-b16-Partien ohne S0.
Folge: der Rueckfall ist in der Praxis tot; ihn zu streichen aendert in dieser Stichprobe keine Wahl.
**Notnagel gestrichen (Nutzer 2026-12-16: *"dann streich den notnagel gleich raus"*):** bei leerer Menge zaehlt S0
jetzt mit dem erhoehten Budget der SR5-Stufen neu auf und waehlt per Wert; bleibt auch das leer, spielt es den ersten
regelgerechten Schritt (`chooser` "s0_first_legal", kein S0-Lehrmaterial). Der Loeser entscheidet in S0 nie mehr; mit
`compare_stock` (Arena) laeuft er nur noch zum Zaehlen der Abweichung. Ausserhalb der leeren Menge aendert sich keine
Wahl. Tests `s0_first_legal_step_without_solver`, `s0_empty_set_escalates_and_picks_by_value` (16 Tests des Filters
gruen). Wheel-Neubau und Anker-Drift erst nach Ende der g3-b21-Kette, die das installierte Wheel laedt.

### par.4i-h-5 Arm D3: Tiling-Modul vor dem unveraenderten Drafting-Netz, ueber den Wertkopf verbunden (2026-12-16)

Nutzer 2026-12-16: *"für mich ist immer noch nicht klar warum ich ein netz nicht aufs tiling sauber trainieren kann.
dann bleiben die 92 löser eingänge ja mehr oder weniger ident und werden vom tiling netz gefüttert und es ändert sich
nichts am drafting"*, dann *"naja du musst die zwei eigentlich nur über den value head verbinden"*, dann *"ja,
registrier D3 und gib den Bau an einen Subagenten"*.

**Aufbau:** EIN Netz = Tiling-Modul plus g3-b18. Eingang sind die Merkmale ohne Loeser-Werte (828 mit
Chip-Gedaechtnis); das Tiling-Modul sagt die 92 Werte voraus (`estimated_score` je Spieler, Tiling-Projektion), sie
werden an ihren Positionen (`neural_net.SOLVER_INPUT_INDICES`) in den Eingang von g3-b18 eingesetzt. Fuer die Engine ist
das ein Netz der loeserfreien Breite (HERLEITUNG, beim Bau zu pruefen: kein zweites Netz, kein Umbau im Merkmalsbau).

**Unterschied zu g3-b14 und g3-b19:** g3-b14 schnitt die 92 Eingaenge ab (Einbruch -6,65), g3-b19 lernte sie nur als
Hilfsziel ohne Rueckweg in den Eingang (par.10 der eigenen Prereg, nicht getragen). D3 startet funktionsgleich zum
Lehrer: ist das Anlernen genau, spielt das Gesamtnetz am Start wie g3-b18 (HERLEITUNG), danach verbessert das
Ergebnis-Signal das Modul.

**Stufen:**
1. **Anlernen:** nur das Tiling-Modul trainiert, g3-b18 eingefroren; Ziel sind die 92 Loeser-Spalten des vorhandenen
   Caches (`data/.cache_g3_52k_chip1.h5`, MSE in der Eingangsskala).
2. **Verbinden:** gemeinsames Weitertrainieren mit den Verlusten der Linie (Wert am Partieausgang, Rundenbloecke wie
   g3-b18, Policy), kleine Lernrate, Loeser-MSE als Anker mit abklingendem Gewicht. Das Wertsignal fliesst durch g3-b18
   ins Modul; die 92 Werte duerfen sich vom Loeser loesen.

**Kennungen** (gegrept ueber alle Zweige und `models/`, frei; g3-b22 ist vergeben): **g3-b24sN** (N = 1, 2) auf
g3-b18sN, Stufe 1 als `g3-b24sN_t1`, Stufe 2 als `g3-b24sN`.

**Messung, ohne Arena zuerst:**
- Nach Stufe 1: Fehler je Wert (MSE, Korrelation) auf dem Val-Satz; Zuguebereinstimmung und Wert-Abstand Gesamtnetz
  gegen g3-b18 mit echten Werten, an denselben Val-Stellungen. Massstab Seed-Kontrolle g3-b18s1 gegen g3-b18s2.
  Erfolg: Abweichung deutlich unter der Seed-Kontrolle (Zahl beim Registrieren des Laufs).
- Nach Stufe 2: Wert- und Policy-Verlust auf dem Val-Satz gegen g3-b18; Tiling-Punkte je Runde.
- Dann gepaarte Arena gegen das eingefrorene g3-b18 (Seiten, Seeds und Partienzahl beim Registrieren des Laufs).
- Ueber die Generationen: jede Generation gegen den FESTEN Gegner g3-b18 und Tessa, nicht nur gegen den Vorgaenger
  (Lehre `docs/ppo_entity_key_findings.md` 2.9).

**Reichen 92 Werte? (Nutzer 2026-12-16: *"wie lässt sich messen ob 92 werte ausreichen?"*, dann *"ja, trag das ein"*)**
Die Schnittstelle wird mit optionalen Zusatzkanaelen gebaut (`extra_channels` k, Standard 0; ihre Gewichte im Basisnetz
starten auf null, das Gesamtnetz bleibt am Start funktionsgleich). Messung in drei Stufen:
1. Nach Stufe 2, fast kostenlos: Hauptkomponenten der 92 Ausgaben ueber die Val-Stellungen, Zahl der Richtungen fuer
   90/95/99 Prozent der Varianz. Wenige Richtungen: Platz frei. Alle 92 ausgeschoepft: Hinweis, kein Beweis.
2. Nach Stufe 2, Minuten: Information hinter dem Engpass. Zwei lineare Sonden (Ridge) sagen den Rest Wertziel minus
   Wertvorhersage des Gesamtnetzes voraus, eine aus der letzten verborgenen Schicht des Moduls, eine aus den 92 Ausgaben;
   R2 auf einer zurueckgehaltenen Haelfte. Ist die breite Schicht klar besser, bleibt Information am Engpass haengen.
3. Nur wenn 1 oder 2 auf einen Engpass zeigen: Stufe 2 mit 92 gegen 92 plus k (etwa 32) Kanaele, gleiche Seeds und
   Daten, Wert- und Policy-Verlust auf dem Val-Satz; bei Gewinn entscheidet die gepaarte Arena.
Schwellen fuer "klar besser" und "messbarer Gewinn" werden beim Registrieren des Laufs als Zahlen festgelegt.

**Fachliche Nachschaerfung (Nutzer 2026-12-16: *"ja, trag die punkte ein und gib sie dem subagenten"*):**
1. **Stufe 1 lernt die WIRKUNG, nicht nur die Werte:** Hauptverlust ist der Ausgabeabstand Gesamtnetz gegen g3-b18 mit
   echten Werten (Policy-KL ueber legale Aktionen plus Wertabstand); MSE auf die 92 Werte nur als Beigabe (vorlaeufige
   Gewichte 1 und 0,1, nicht gemessen). Grund: manche der 92 Werte sind dem Netz fast egal, bei anderen kippt ein
   kleiner Fehler den Zug.
2. **Genauigkeit auch auf Suchblaettern:** die Sonde misst ausser auf Val-Stellungen auch auf Blattzustaenden einer
   Suche; dort liegen Stellungen, die in Partien nie vorkommen.
3. **Zuordnungstest in Stufe 2:** Variante mit eingefrorenem g3-b18, nur das Modul lernt ueber den Wertkopf. Ein Gewinn
   dort gehoert dem Tiling; das beantwortet "wird das Modul besser als der Lehrer" ohne Vermischung mit dem Rumpf.
4. **Laufzeit vorher messen:** Anteil von Merkmalsbau und Loeseraufruf an einer ganzen Self-Play-Partie mit g3-b18 ueber
   das Self-Play-Profil (`engine/src/profiling.rs`). Die 96 Prozent aus einer frueheren Sitzung galten nur fuer den
   Merkmalsbau und sind hier nicht nachgeprueft.
Offen ohne Bau: wann der Loeser ganz entfaellt (solange der Anker in Stufe 2 die Loeser-Werte als Ziel braucht, rechnet
der Cache-Bau ihn offline weiter) und die Trennung der Ziele Laufzeit gegen Spielstaerke im Erfolgskriterium (beim
Registrieren des Laufs).

**Risiken:** Abdriften der 92 Werte, bevor g3-b18 sich anpasst (Gegenmittel Anker und kleine Lernrate); Engpass 92 Werte;
verrauschtes Ergebnis-Signal (2.6 dort). Beleg, dass ein Ergebnis-Signal den Loeser im Tiling schlagen kann: PPO-Linie
u949 +2,90 Punkte in Runde 4-5 (2.4 dort), andere Bauform.

**Verhaeltnis zu DAgger (D2):** D3 startet funktionsgleich zum Lehrer und braucht dafuer kein DAgger (HERLEITUNG). D2
bleibt registriert; welcher Arm zuerst laeuft, entscheidet der Nutzer nach dem Bau.

**Bau D3 (2026-12-16, Subagent; tragende Stellen selbst nachgeprueft):** `engine/py/tiling_module.py`
(`TilingModule`, `CombinedTilingNet`, Stufenverluste, Wirkungsverlust, Zusatzkanaele als Null-Init-Haken auf
`flat_branch[0]`), Anbindung `train.py` +14 Zeilen (`--tiling-module-stage`, `--tiling-module-spec`), `export_onnx.py`
+15 Zeilen (Gesamtnetz mit Eingang 828), Sonde `tools/probes/tiling_module_fidelity.py` (nicht gelaufen), Tests
`tools/tests/test_tiling_module.py` 25 gruen (selbst gefahren, 4,5 s). Basisnetz g3-b18 ist `MosaicEntityNet`; nur der
Flachvektor wird gebaut, die Planes gehen durch. Stufe 1 laeuft auf dem vorhandenen 920er-Cache (die 92 Spalten dienen
als Orakel), kein neuer Cache.
Offen:
- **Nativer Pfad:** `engine/src/entity_infer.rs` bricht beim Laden ab, wenn `flat_branch.0` breiter ist als der Eingang
  (Zeile 1641-1642, selbst gelesen); Modul-MLP und Zusatzkanal sind dort nicht abgebildet. Ohne Engine-Aenderung laeuft
  das Gesamtnetz nur auf dem tract-Pfad. Nutzer-Entscheid vor dem ersten Arena-Plan.
- **S0-Endzustaende:** kein Binding liefert die Endzustaende der Aufzaehlung; ohne es misst die Sonde die Genauigkeit
  nicht auf den Stellungen, die S0 bewertet. Suchblaetter gehen ueber `self_play.py --leaf-sample-k` (Form ungeprueft).
- **Bitgleichheit "Default aus"** und ein Lauf mit echtem Modell, Cache, Resume und Rundenbloecken (Stufe 2 braucht
  vermutlich `--margin-round-blocks leaf` wie die g3-b18-Kette) stehen aus.
- Ungeklaert: das aus dem Checkpoint gebaute Basisnetz weicht um rund 1e-8 vom Original ab (Test mit atol 1e-6).

**Bau D3, Engine-Seite (2026-12-16, Nutzer-Wort "Ja, bauen"; Subagent, selbst kompiliert und getestet):**
- **Nativer Pfad:** `EntityNet::onnx_is_tiling_module` erkennt das Gesamtnetz an den Initialisierern `base.conv.pos`
  und `tiling_module.out.weight`, `EntityNet::load_tiling_module` rechnet das Modul, setzt die 92 Werte an die
  Loeser-Stellen und laeuft dann im Bestandspfad weiter; die Zusatzkanaele werden mit der eingefalteten BN-Skalierung
  addiert. Bestehende Netze erreichen den Zweig nicht (Erkennung nach Akteur/Kritiker und Zwei-Tuerme, `net.rs`
  `build_entity_native`). Der Lader ueberspringt INT32/INT64-Initialisierer.
- **Eine Indexliste:** `features::SOLVER_INPUT_INDICES` (89, 141, 794-883); der Bestandstest prueft sie gegen die
  Rechnung aus den Abschnittsgrenzen.
- **S0-Endzustaende:** Binding `tiling_completion_states_json(state_json, pi, max_items)` (`tiling_enumeration.rs`
  `completion_states_json`), Records in Korpusform; Sonde Abschnitt E nutzt es.
- **Tests:** `cargo test --release --lib -- tiling completion_states` 114 gruen, 0 rot, 1 ignoriert (Bau 92 s, Tests
  23 s, neben g3-b21-Training: GEBREMST); darunter "Modul liefert die echten Loeser-Werte -> Gesamtnetz gleich
  Basisnetz" und "Zusatzkanaele = Bias-Verschiebung der Flachschicht".
- **Wheel mit D3 und gestrichenem S0-Notnagel (2026-12-16, nach g3-b21):** volle `cargo test --release` 1.039 gruen,
  0 rot, 31 ignoriert (vorher 1.029); Anker-Drift `hv4_anchor` GRUEN, 1.763 Schritte Feld fuer Feld gleich
  (`anchor_v2_drift_live_wheel_20261216.json`); native Paritaet g3-b18s1 mit denselben Argumenten wie in der Kette
  (600 Zustaende des Korpus `selfplay_g2-b90s1-dice-v2-r1_*`) gibt alle neun `max_abs`-Werte BITGLEICH zum
  Kettenlauf (`entity_native_margin_parity_g3-b18s1.json`): bestehende Netze rechnen unveraendert.
- **Offen:** echter Export nach Stufe 1 mit nativem Laden (erst dann sind die angenommenen Initialisierer-Namen
  belegt).


**Lauf Stufe 1, registriert VOR dem Lauf (2026-12-16, Nutzer: *"Ja, D3 Stufe 1 starten"*):**
- **Ort und Form:** HAUPTMASCHINE, GPU; Rezept `models/entity_g3_d3.recipe.json` (common/env und Klassenfelder wie
  b16 aus `entity_g3_train.recipe.json`, ohne `epoch_snapshots`), `--load g3-b18sN`, Spec-Standards (hidden 512,
  layers 3, extra 0, w_effect 1, w_mse 0,1). Namen `g3-b24sN_t1`.
- **Lernrate:** das Modul startet kalt, die Linien-Lernrate 5e-5 gilt fuer warm gestartete Netze. Ein Smoke
  (Klasse `t1smoke`, Seed 1) vergleicht 3e-4, 1e-3 und 3e-3 auf je 5 Prozent einer Epoche; genommen wird die mit dem
  kleinsten Stufenverlust am Ende des Teilstuecks (Gleichstand: die kleinere). Epochenzahl wird nach dem Smoke
  festgelegt und hier nachgetragen.
  **Aenderung nach dem ersten Smoke-Lauf (2026-12-16, vor den beiden anderen):** `train.py` schreibt den
  Stufenverlust nicht ins Manifest (`epoch_history` traegt nur die Linien-Verluste). Gewaehlt wird darum mit der
  Treue-Sonde Teil A (5.000 Val-Zeilen, Seed 20261216): kleinster RMS des Wertabstands, bei Gleichstand (Abstand
  unter 0,005) der kleinere Anteil abweichender Top-1-Zuege. Das sind die Groessen des Erfolgskriteriums.
- **Erfolgskriterium (Treue-Sonde `tools/probes/tiling_module_fidelity.py`, Teil A und B, 20.000 Val-Zeilen, Seed
  20261216):** Gesamtnetz g3-b24sN_t1 gegen g3-b18sN mit echten Werten, Massstab Seed-Kontrolle g3-b18s1 gegen
  g3-b18s2 auf denselben Zeilen. "Deutlich unter der Seed-Kontrolle" heisst hier: Anteil abweichender Top-1-Zuege
  (Drafting-Zeilen mit `pol_w` > 0) UND RMS des Wertabstands je hoechstens ein Viertel des Werts der Seed-Kontrolle.
  Das Viertel ist eine Setzung (keine Messung), festgelegt vor dem Lauf. Verfehlt: Stufe 2 startet nicht, Befund an
  den Nutzer.
- **Danach** (nur bei Erfolg): Export `export_onnx.py` und natives Laden (belegt die Initialisierer-Namen), Sonde Teil
  E auf S0-Endzustaenden als Zusatzbefund ohne Schwelle.

**Smoke Stufe 1 (2026-12-16, HAUPTMASCHINE, GPU, ohne Nebenlast auf der GPU):** je Lernrate 5 Prozent einer Epoche
(1.919 von 38.362 Batches zu 256 Zeilen), Seed 1, 244 s Wanduhr je Lauf (davon 158 s Datenaufbau). Treue-Sonde Teil A,
Grundmenge 5.000 Val-Zeilen (3.784 mit Policy), Einheit Zeile; Artefakte `tiling_module_fidelity_g3-b24s1_t1smoke_*.json`:

| Lernrate | abweichende Top-1-Zuege | Wert-RMS | Korrelation Projektion | estimated_score |
| --- | --- | --- | --- | --- |
| 3e-4 | 9,4 % | 0,213 | 0,28 | 0,71 |
| 1e-3 | 9,1 % | 0,215 | 0,29 | 0,71 |
| 3e-3 | 9,8 % | 0,221 | 0,26 | 0,61 |
| Seed-Kontrolle g3-b18s1/s2 | 17,3 % | 0,108 | | |

Gewaehlt nach der Regel: 1e-3 (RMS gleichauf unter 0,005, weniger abweichende Zuege). Stufe 1 mit 3 Epochen, cosine
`lr_t_max` 3 (Klasse `t1`). Schwelle damit: abweichende Zuege hoechstens 4,3 %, Wert-RMS hoechstens 0,027.

Drei Funde im Smoke, alle behoben ohne Engine-Aenderung:
1. **Rundenbloecke fehlen im Gesamt-Checkpoint.** Stufe 1 baut die Basis mit `--margin-round-blocks none`, die 17
   Schluessel `margin_round_heads.*`/`margin_round_mode` von g3-b18sN fallen beim Laden weg (alle uebrigen
   Basisgewichte bitgleich, nachgeprueft). Bei eingefrorener Basis exakt zurueckzusetzen:
   `tools/d3_graft_round_blocks.py` (`tiling_module.graft_frozen_base_keys`, bricht bei veraenderter Basis ab), Name
   `g3-b24sN_t1rb`. Der Wirkungsverlust der Stufe 1 vergleicht dabei den HAUPTwert, nicht die Rundenbloecke (die lesen
   dieselben Rumpfmerkmale); gemessen wird mit Rundenbloecken: Smoke 1e-3 nach dem Einsetzen RMS 0,195 statt 0,215,
   Zuege unveraendert 9,1 %.
2. **Exportnamen:** `torch.onnx` benennt nach `model.state_dict()`, und `CombinedTilingNet.state_dict` gibt die
   Basis ohne Praefix zurueck; die Engine erkennt das Gesamtnetz aber an `base.conv.pos`. `export_onnx.py` exportiert
   jetzt mit der Modul-Fassung (Test `GraftAndExportNames`). Der automatische Export am Ende von `train.py` bleibt
   ohne Praefix und ist fuer das Spiel nicht zu nehmen (die Engine bricht dort laut ab, Breite 920 gegen 828).
3. **Treue-Sonde:** Val-Cache-Schluessel braucht `MOSAIC_CACHE_MARGIN_DIST` 1 und `MOSAIC_MOON_TARGET_SOURCE` label
   (wie `round_block_probe`), und `outcome` kam als [B, 1] (Broadcast-Fehler); beides korrigiert.

**Natives Laden belegt (Smoke-Netz):** `export_onnx.py --margin-leaf-mode eu`, Engine meldet `Tiling[...]
modul=828->920 schichten=3`, Lade-Selbstpruefung 3,05e-5; 200 Zustaende (153 Drafting, 47 Tiling) aus
`selfplay_g2-b90s1-dice-v2-r1_*`, PyTorch gegen nativ hoechstens 8,4e-5 (value 2,3e-6, policy 8,4e-5), Toleranz 1e-3.
Das Smoke-Netz trug dabei noch keine Rundenbloecke (Engine: `rundenbloecke=false`); mit Rundenbloecken nachpruefen.

**Ergebnis Stufe 1 (2026-12-17, HAUPTMASCHINE, GPU): Schwelle in beiden Seeds klar VERFEHLT, Stufe 2 startet nicht.**
Klasse `t1` (3 Epochen, lr 1e-3, cosine `lr_t_max` 3), Rundenbloecke danach eingesetzt (`g3-b24sN_t1rb`). Treue-Sonde
Teil A, Grundmenge 20.000 Val-Zeilen (Seed 20261216), Einheit Zeile; Zuege auf den Zeilen mit `pol_w` > 0. Die
Seed-Kontrolle ist in beiden Artefakten DASSELBE Paar (g3-b18s1 gegen g3-b18s2): 17,45 % / RMS 0,110. Artefakte
`evaluations/artifacts/tiling_module_fidelity_g3-b24sN_t1_ep{1,2,3}rb.json` und `..._g3-b24sN_t1rb.json` (= ep3):

| Netz | Ep. 1 | Ep. 2 | Ep. 3 (Endstand) | Schwelle |
| --- | --- | --- | --- | --- |
| g3-b24s1_t1rb, abweichende Zuege | 7,62 % | 7,17 % | 7,07 % | hoechstens 4,3 % |
| g3-b24s1_t1rb, Wert-RMS | 0,168 | 0,163 | 0,160 | hoechstens 0,027 |
| g3-b24s2_t1rb, abweichende Zuege | 7,71 % | 7,34 % | 6,89 % | hoechstens 4,3 % |
| g3-b24s2_t1rb, Wert-RMS | 0,174 | 0,164 | 0,157 | hoechstens 0,027 |

Die Kurve flacht ab; drei weitere Epochen derselben Bauform holen die Luecke (Faktor 1,6 bei den Zuegen, 6 beim
Wert) nach dieser Kurve nicht auf (HERLEITUNG). Laufzeit: Training s1 3.637 s (GEBREMST, fremde maturin/cargo-Last ab
23:49), s2 2.928 s (davon 159 s Datenaufbau); Kette fuer s2 samt Sonden und Export 6.012 s
(`d3_stage1_chain_laufzeit.json`).

**Natives Laden mit Rundenbloecken bestanden** (`tools/probes/tiling_module_native_check.py`, Artefakte
`tiling_module_native_check_g3-b24sN_t1rb.json`): Export `--margin-leaf-mode eu`, Engine meldet `modul=828->920` und
`rundenbloecke=true`; 200 Zustaende, PyTorch gegen nativ s1 value 2,44e-6 / policy 6,87e-5, s2 1,79e-6 / 5,72e-5,
Toleranz 1e-3. Der Weg in die Suche steht also; was fehlt, ist die Treue des Moduls.

**Welche Werte den Abstand tragen** (`tools/probes/tiling_module_value_ablation.py`, g3-b24s1_t1rb, 5.000 Zeilen,
davon 3.784 mit Policy, Artefakt `tiling_module_value_ablation_g3-b24s1_t1rb.json`): im Gesamtnetz werden Teile der
92 Modulwerte durch die echten Loeserwerte ersetzt.

| eingesetzt | abweichende Zuege | Wert-RMS |
| --- | --- | --- |
| alle 92 vom Modul | 6,42 % | 0,160 |
| estimated_score echt (2), Projektion vom Modul | 6,08 % | 0,101 |
| Projektion echt (90), estimated_score vom Modul | 1,53 % | 0,115 |
| Projektion = Spaltenmittel, estimated_score echt | 12,79 % | 0,165 |

Lesart: die Zugabweichung haengt fast ganz an den 90 Projektionswerten; den Wertabstand tragen beide Gruppen. Das
Modul ist klar besser als ein konstantes Mittel, aber weit vom Loeser (Projektions-Korrelation 0,45, Ausgaben in 16-19
PCA-Richtungen gegen 69 beim Loeser).

**Abhilfe-Smoke "Rumpf-Eingang" ohne Vorteil** (Kette `tools/chains/entity_d3_trunk_smoke.ps1`, Spec `trunk=1`:
das Modul liest zusaetzlich die Rumpfausgabe des eingefrorenen g3-b18s1, Eingang 828 + 1.728 = 2.556; nur Python,
Export gesperrt). Gleiche Bauform wie der lr-Smoke 1e-3 (5 Prozent einer Epoche, 222 s), Sonde auf 5.000 Zeilen:
10,81 % / RMS 0,227 gegen flach 9,09 % / 0,195, PCA-99-%-Richtungen 6 gegen 12 (Artefakte
`tiling_module_fidelity_g3-b24s1_t1smoke_trunkrb.json`, `tiling_module_value_ablation_g3-b24s1_t1smoke_trunkrb.json`).
Bei gleichem Budget also schlechter. Lesart (HERLEITUNG): widerlegt ist die Ursache "sieht die Planes nicht" damit
NICHT (der breitere Eingang kann langsamer anlaufen), belegt ist nur: kein Vorteil im Smoke. Die Variante bleibt als Knopf in
`tiling_module.py` (Default aus, bitgleich zum Bestand).

**Drei weitere Abhilfe-Smokes ohne Vorteil (2026-12-17)** (Kette `tools/chains/entity_d3_remedy_smokes.ps1`, je 5
Prozent einer Epoche, lr 1e-3, Sonde auf 5.000 Zeilen, Vergleich flacher Smoke 9,09 % / RMS 0,195; vorab gesetzte
Schwelle fuer einen vollen Lauf: mindestens 1,5 Prozentpunkte weniger abweichende Zuege, Setzung). Artefakte
`tiling_module_fidelity_g3-b24s1_t1smoke_<v>rb.json` und `tiling_module_value_ablation_..._<v>rb.json`:

| Variante (Spec) | abweichende Zuege | Wert-RMS | Korrelation Projektion | PCA 99 % |
| --- | --- | --- | --- | --- |
| msenorm (`mse_norm=1`: MSE je Spalte durch Batch-Streuung, Untergrenze 0,05) | 9,30 % | 0,202 | 0,38 | 12 |
| wmse1 (`w_mse=1`) | 9,25 % | 0,200 | 0,37 | 15 |
| big (`hidden=1024,layers=4`) | 9,09 % | 0,198 | 0,28 | 7 |

Keine erreicht die Schwelle; ein voller Lauf folgt nicht. Die normierten Varianten treffen die Werte besser, die Zuege
nicht. Lesart (HERLEITUNG): mehr Kapazitaet und andere Gewichtung des Anker-MSE heben die Treue nicht, die Grenze
liegt eher in dem, was aus dem loeserfreien Eingang ueberhaupt ablesbar ist (der Rumpf-Smoke spricht nicht dagegen,
widerlegt es aber auch nicht). Der Knopf `mse_norm` bleibt in `tiling_module.py` (Default aus).

**Modul je Feld, Smoke registriert VOR dem Lauf (2026-12-17, Nutzer: *"bau das modul"*; Bau Commit `f24daa41`).**
Der Loeser antwortet je Feld (36 Zellen "neu gefuellt") und je Kuppelplatte (9 Slots "vollendet"), das flache MLP
muss jede Position einzeln lernen. Spec `cells=1`: je Brettposition ein Token aus den Planes (beide Spielerbretter),
ein globales Token aus den 828 Merkmalen, 2 Attention-Schichten (d 64, 4 Koepfe; Annahmen), Koepfe mit geteilten
Gewichten, Slot = Mittel seiner vier Feld-Token, BCE auf die 90 Projektionswerte plus MSE auf estimated_score.
Zuordnung Zelle -> Planes-Position nachgeprueft: Zelle `slot*4+si` (`engine/src/tiling_solver.rs:689-693`), Position
`r = sr*2 + si//2`, `c = sc*2 + si%2` (`engine/py/neural_net.py:917-918`). Nur Python, Export gesperrt. Lauf wie die
drei Abhilfe-Smokes (Kette `entity_d3_remedy_smokes.ps1 -Only cells`, 5 Prozent einer Epoche, lr 1e-3, Seed 1).
Leseregel: Treue-Sonde auf 5.000 Val-Zeilen gegen den flachen Smoke 9,09 % / RMS 0,195 (gleicher Vergleich wie die
drei Abhilfe-Smokes); voller Lauf nur bei mindestens 1,5 Prozentpunkten weniger abweichenden Zuegen (SETZUNG, keine
Messung).
**Ergebnis (2026-12-17, HAUPTMASCHINE, GPU, neben der CPU-Arena t93): Schwelle verfehlt, die Zellform ist im Smoke
SCHLECHTER als das flache MLP; kein voller Lauf.** Artefakte `tiling_module_fidelity_g3-b24s1_t1smoke_cellsrb.json`,
`tiling_module_value_ablation_g3-b24s1_t1smoke_cellsrb.json`; Grundmenge 5.000 Val-Zeilen (3.784 mit `pol_w` > 0),
Einheit Zeile: abweichende Zuege 10,54 % (flach 9,09 %), Wert-RMS 0,200 (flach 0,195); Korrelation Projektion ueber
alle Elemente 0,46 (flach 0,29; Spaltenmittel 0,32 gegen 0,15), estimated_score 0,73 (flach 0,71); Hauptkomponenten
fuer 99 % der Varianz 44 (flach 12). Ablation: echter estimated_score RMS 0,137, echte Projektion 0,164 bei 2,2 %
Zuegen. Lesart (HERLEITUNG): die Zellform trifft die Projektion deutlich besser, die Zuege und den Wert des Gesamtnetzes
aber nicht; bessere Werte im Mittel uebersetzen sich nicht in Zuege (dieselbe Entkopplung wie bei msenorm). Ein Smoke
ueber 5 Prozent einer Epoche sagt nichts ueber die Endtreue einer langsamer anlaufenden Bauform. Kette 704 s inkl.
Warten. Der Knopf `cells` bleibt in `tiling_module.py` (Baustein, Default aus).

**Arena Gesamtnetz gegen Loeser, registriert VOR dem Lauf (2026-12-17, Nutzer: *"Ja, messen"*).** Die Schwelle der
Stufe 1 fragt nach Fast-Gleichheit mit dem Loeser; offen ist, ob die Abweichung in der Suche Staerke kostet (im Spiel
6,9-7,1 % abweichende Zuege gegen 17,45 % der Seed-Kontrolle, aber Wert-RMS 0,16 gegen 0,110). Kette
`tools/chains/entity_d3_arena.ps1`: g3-b24sN_t1rb (Seite B, Engine-Eingang 828, kein Loeseraufruf im Merkmalsbau)
gegen g3-b18sN (Seite A, echte Loeser-Werte), beide S0 mit der Spec von g3-b18sN, Aufbau wie die g3-b20-Arena Arm S0
(200 Paare @400 je Seed, zwei Paesse roh, Block 5, nativ). Tags/Arena-Seeds t93/20261435 (s1), t94/20261436 (s2).
Leseregel: gepoolt 80 Bloecke, B minus A (Margin je Partie); z <= -2 = das Modul kostet Staerke, |z| < 2 = kein
Nachweis eines Verlusts (Groesse mit SE), z >= 2 = staerker. Bezug: g3-b20 ohne Loeser-Werte S0 -7,74 (par.4i-h-3).
Folge: kein Nachweis eines Verlusts oder ein Verlust deutlich unter -7,74 spricht fuer Stufe 2 trotz verfehlter
Schwelle (Nutzer-Entscheid); ein Verlust in der Groessenordnung von g3-b20 heisst, das Modul ersetzt den Loeser nicht.

**Diagnose neben der Arena: Abstand von g3-b20 zu g3-b18 mit denselben Kennzahlen (2026-12-17, Nutzer: *"Ja,
messen"*; Anlass: Zwischenstand t93 nach 50 Paaren 72:28 Siege fuer g3-b18s1, so viel wie g3-b20).** Sonde
`tools/probes/solver_free_value_gap.py` (Commit `121f3a40`), dieselbe Stichprobe wie die Treue-Sonde Teil A
(`data/window_entity_g3_val.txt`, Seed 20261216, 20.000 Zeilen, davon 15.167 mit `pol_w` > 0), Einheit Zeile,
Artefakte `solver_free_value_gap_g3-b20sN.json` und `tiling_module_fidelity_g3-b24sN_t1rb.json`:

| Paar | abweichende Zuege | Policy-KL | Wert-RMS |
| --- | --- | --- | --- |
| Modul g3-b24sN_t1rb gegen g3-b18sN (s1 / s2) | 7,07 / 6,89 % | 0,012 / 0,012 | 0,160 / 0,157 |
| Seed-Kontrolle g3-b18s1 gegen g3-b18s2 | 17,45 % | 0,043 | 0,110 |
| g3-b20sN gegen g3-b18sN (s1 / s2) | 23,44 / 22,73 % | 0,075 / 0,074 | 0,220 / 0,221 |

Vorbehalt (Koordinator): g3-b20 ist ein ANDERES Training; sein Abstand enthaelt Seed- und Trainingsrauschen und ist
neben der Seed-Kontrolle zu lesen, erst der Teil darueber gehoert den fehlenden Werten. Das Modul sitzt auf DEMSELBEN
Rumpf wie g3-b18; die Zeilen sind nicht 1:1 vergleichbar. Lesart (HERLEITUNG): offline liegt das Modul in allen drei
Kennzahlen deutlich naeher an g3-b18 als g3-b20, beim Wert zwischen Seed-Kontrolle und g3-b20. Spielt es in der Arena
trotzdem so schwach wie g3-b20, sagt der Abstand auf Val-Zeilen die Staerke nicht voraus; Kandidaten (ungeprueft):
eine gerichtete Verzerrung des Werts (die Seed-Kontrolle streut, das Modul koennte systematisch daneben liegen) und
groessere Fehler auf den Stellungen, die die Suche bewertet (Blaetter, S0-Abschluesse; Teile D/E der Treue-Sonde).

**Diagnose Verzerrung und S0-Endstaende, Leseregel VOR dem Lauf (2026-12-17, Nutzer: *"ja, mach die diagnosen"*).**
Treue-Sonde mit signiertem Wertabstand (Referenz g3-b18sN minus Vergleichsnetz; positiv = Vergleichsnetz bewertet
niedriger), Abstand je Runde und Seed-Kontrolle auch in Teil E (Commits `b6bcca0a` und Folgecommit). Je Seed:
`--combined g3-b24sN_t1rb --base g3-b18sN --base2 g3-b18s(3-N) --n 20000 --s0-states 1000` plus S0-Wahl ueber die ONNX
(Modulnetz gegen g3-b18sN, Seed-Kontrolle g3-b18s(3-N) gegen g3-b18sN). Grundmengen: Teil A 20.000 Val-Zeilen (Einheit
Zeile); Teil E Abschluss-Endzustaende aus hoechstens 1.000 Tiling-Beginnen Runde 1-4, je Beginn hoechstens 16
(Einheit Abschluss-Endzustand); S0-Wahl je Tiling-Beginn (Einheit Stellung).
1. **Gerichtete Verzerrung** gilt als gefunden, wenn der mittlere signierte Abstand des Moduls (gesamt oder in einer
   Runde) betragsmaessig ueber 2 naiven SE liegt UND um mehr als 2 naive SE ueber dem Betrag der Seed-Kontrolle. Die
   naiven SE behandeln Zeilen als unabhaengig, sind also eher zu klein; ein Fund ist darum nur ein Kandidat.
2. **Groessere Fehler auf S0-Endstaenden** gelten als gefunden, wenn das Verhaeltnis Wert-RMS Modul / Wert-RMS
   Seed-Kontrolle auf den Endstaenden mindestens 1,5-mal so gross ist wie auf den Val-Zeilen (dort 0,160 / 0,110 =
   1,45 in s1) (SETZUNG), oder wenn das Modul in der S0-Wahl seltener mit g3-b18sN uebereinstimmt als die
   Seed-Kontrolle.
Beides ist Diagnose, kein Verdikt ueber D3.

**Ergebnis der Diagnose (2026-12-17; Artefakte `tiling_module_fidelity_g3-b24sN_t1rb_diag.json` und `..._diag_rounds.json`,
Laufzeit Teil E rund 650 s je Seed auf 6 Threads, GEBREMST neben t93 und 3f).** Vorzeichen: g3-b18sN minus Vergleichsnetz.
- **Punkt 2 nicht erfuellt, das Modul ist auf den S0-Endstaenden sogar naeher an g3-b18sN als die Seed-Kontrolle.**
  Grundmenge 8.422 Abschluss-Endzustaende aus 1.000 Tiling-Beginnen (Einheit Abschluss): Wert-RMS Modul 0,121 / 0,119
  (s1/s2), Seed-Kontrolle 0,107; Verhaeltnis 1,13 / 1,11 gegen 1,45 / 1,43 auf den Val-Zeilen. S0-Wahl (Einheit
  Tiling-Beginn, n 1.000): gleicher Abschluss wie g3-b18sN 84,6 % / 83,3 %, Seed-Kontrolle 72,3 %.
  Teil E deckt nur Tiling-Beginne in R1-R4 ab: die R1-R4-Abschlusswahl ist NICHT die Ursache der Arena-Luecke (in den
  ersten Schritten waehlt das Modul naeher an g3-b18sN als die Seed-Kontrolle); ueber R5 sagt Teil E nichts.
- **Punkt 1 nur auf den Endstaenden, schwach:** Modul -0,032 / -0,016, Seed-Kontrolle +0,012 / -0,012. Die
  Seed-Kontrolle hat selbst rund 10 naive SE (0,0013) Abstand, der naive SE traegt hier keine Aussage; relativ zur
  Seed-Kontrolle gelesen ist s1 ein schwacher Kandidat (Modul bewertet die Abschluesse hoeher), s2 kaum einer. Auf den Val-Zeilen keine Verzerrung (gesamt -0,0035 / +0,0003 gegen Seed-Kontrolle +-0,0082; je Runde
  wechseln die Vorzeichen zwischen den Seeds).
- **Nebenbefund, nicht vorregistriert: der Wertfehler des Moduls sitzt in Runde 5.** Val-Zeilen je Runde (n 3.511 /
  4.421 / 4.379 / 4.186 / 3.503 fuer R1-R5, Einheit Zeile), Wert-RMS Modul geteilt durch Wert-RMS Seed-Kontrolle:
  R1 0,65 / 0,68, R2 1,11 / 1,08, R3 1,22 / 1,14, R4 1,35 / 1,28, **R5 1,84 / 1,86** (Modul 0,281 / 0,284, Seed-Kontrolle
  0,153). R5 traegt mehr als die Haelfte des quadrierten Fehlers des Moduls. Lesart (HERLEITUNG): in Runde 5 entscheidet
  die Endwertung, und g3-b18 liest sie fast direkt aus den Loeser-Werten; das Modul trifft sie dort am schlechtesten.
  Ob die Arena-Luecke in R5 liegt, zeigt die Rundenzerlegung von t93/t94 (`_rounds`-Artefakt).

**VERDIKT Arena D3-Gesamtnetz gegen Loeser (2026-12-17): das Modul ersetzt den Loeser nicht.** Gepoolt 80 Bloecke
(t93 und t94, je 200 Paare = 400 Partien, Einheit Punkte je Partie, B minus A, aus `per_pair_scores`, Bloecke zu 5
Paaren): **-8,44 (SE 0,58, z -14,7)**; je Seed -8,55 (SE 0,90) und -8,32 (SE 0,73). Siege t94 275 : 125 fuer g3-b18s2,
Punkte 66,44 gegen 58,12, Wanduhr 5.621,3 s bei 14 Threads (GEBREMST). Nach der Leseregel ein Verlust in der
Groessenordnung von g3-b20 (S0 -7,74, SE 0,68): Stufe 2 aus dieser Arena heraus nicht begruendet.

**Arena t93 (Seed 1) und Rundenzerlegung (2026-12-17; t94 in der zweiten Tabelle).** Artefakte
`evaluations/artifacts/d3_t93_p2_g3-b24s1_t1rb_*`; vom Koordinator nachgerechnet. g3-b18s1 (A, mit Loeser-Eingaben) gegen
g3-b24s1_t1rb (B, D3-Gesamtnetz), 200 Paare @400, Blockgroesse 5, 14 Threads, Wanduhr 5.717,7 s (GEBREMST: Diagnose-Sonde,
3f-Training und cargo-Builds daneben). Siege 292 : 108 (n 400 Partien), Punkte 65,71 gegen 57,16 je Partie.
Rundenzerlegung (`arena_round_breakdown.py`, Einheit Punkte je Brett und Runde, B minus A, 40 Bloecke; zum Vergleich
g3-b20s1 gegen g3-b18s1 in t89):

| Groesse | R1 | R2 | R3 | R4 | R5 | gesamt |
| --- | --- | --- | --- | --- | --- | --- |
| Rundensaldo D3 (t93) | -0,61 | -2,20 | -2,58 | -1,72 | -0,67 (z -1,3) | -7,78 (z -10,4) |
| Rundensaldo g3-b20 (t89) | -0,61 | -1,40 | -2,56 | -1,85 | -0,94 | -7,37 |
| Tiling-Punkte D3 | -0,32 | -1,12 | -1,80 | -1,32 | -1,35 (z -3,4) | -5,90 (z -10,5) |
| Strafe D3 (positiv gezaehlt) | +0,32 | +0,84 | +0,26 | +0,36 | -0,17 | +1,61 |

t94 (Seed 2), dieselben Einheiten: Rundensaldo -0,35 / -1,77 / -2,43 / -2,51 / -0,52 (z -1,1) / gesamt -7,58 (z -11,8);
Tiling-Punkte -0,35 / -1,52 / -1,95 / -2,35 / -1,84 (z -4,5) / -8,00 (z -12,9); Strafe -0,04 / -0,28 / +0,32 / +0,04 /
-0,57 / -0,53 (z -1,1); Spezialpunkte R5 +0,75 (z +3,7); vollendete Reihen gesamt +0,46 (z +4,0). In t94 traegt die
Strafe den Verlust NICHT (gesamt -0,53, z -1,1); der Verlust ist dort fast ganz Tiling-Punkte, auch in R5 (-1,84). Die
Strafe-Lesart aus t93 haelt also ueber die Seeds nicht; was in beiden Seeds bleibt: weniger Tiling-Punkte in jeder Runde
bei mehr vollendeten Reihen.

Dazu D3: vollendete Reihen +0,57 (z +5,5), Spezialpunkte R5 +0,51. Lesart: (a) D3 verliert fast genau wie g3-b20, beide
Wege ohne Loeser verlieren an derselben Stelle. (b) Der Saldo-Verlust liegt in R2-R4; in R5 fehlen trotzdem Tiling-Punkte
(-1,35), der R5-Saldo bleibt nur durch weniger Strafe und mehr Spezialpunkte klein (Koordinator). Die Vermutung "der
R5-Wertfehler erklaert die Arena" stimmt also fuer den Saldo nicht, fuer die R5-Tiling-Punkte womoeglich. (c) HERLEITUNG,
nicht gemessen: mehr volle Reihen bei weniger Tiling-Punkten und mehr Strafe spricht fuer schlechteres Drafting ohne
Loeser-Vorschau; ebenso moeglich ist eine schlechtere Abschlusswahl auf Stellungen, die nur das Modul erzeugt (die 84 %
Uebereinstimmung der Diagnose stammen von b18-Stellungen). Trennbar per Abschlusswahl-Sonde auf den Tiling-Beginnen der
t93-Partien (ob die Arena-Logs als Eingabe taugen, ungeprueft).

**Ketten-Pruefung: waehlt das Modul auf SEINEN Stellungen wie der Lehrer? (Nutzer 2026-12-17: *"plan das ein"*.)**
- These (HERLEITUNG): die Einzelwahl stimmt auf Lehrer-Stellungen (Teil E: 84,6 / 83,3 % gleiche Wahl gegen
  Seed-Kontrolle 72,3 %), die Luecke entsteht, weil das Modul im Drafting andere Stellungen erzeugt, auf denen es
  schlechter waehlt. Die Gegenthese: die Wahl bleibt auch dort gut, die Punkte fehlen im Drafting oder in Runde 5.
- Eingabe: die Arena-Logs taugen NICHT (geprueft 2026-12-17, `d3_t93_p2_..._fixed200.json`: `games[].log` sind
  Textzeilen, kein Zustand). Darum eigene Erzeugung: `self_play.py` mit dem D3-Gesamtnetz `g3-b24sN_t1rb` als
  Spieler, Spec und Suche wie die D3-Arena (@400, ohne SR5), keine Root-Noise; 130 Partien je Seed, das ergibt
  rund 1.000 Tiling-Beginne R1-R4 wie in Teil E (8 je Partie, HERLEITUNG). Ob `self_play.py` das Gesamtnetz ueber
  die Spec laedt, ist UNGEPRUEFT: erst Trockenlauf mit 2 Partien. Stellungen sind dabei auf BEIDEN Seiten vom Modul
  erzeugt (Arena: nur eine Seite), die Probe ist also eher schaerfer.
- Messung: `tools/probes/tiling_module_fidelity.py` Teil E plus Wahl (`--s0-onnx-combined`, `--s0-onnx-base` g3-b18sN,
  `--s0-onnx-base2` Seed-Kontrolle). Noetiger Umbau: Option fuer die Dateiliste der Tiling-Beginne (heute fest
  `tiling_choice_compare.DEFAULT_LIST`), Default bitgleich.
- Kennzahl, vorher festgelegt: Vorsprung V = (gleiche Wahl Modul gegen b18) minus (gleiche Wahl b18sN gegen
  Seed-Kontrolle), gemessen auf denselben Beginnen. Auf Lehrer-Stellungen ist V = +12,3 (s1) bzw. +11,0 pp (s2).
  Grundmenge: Tiling-Beginne R1-R4 der Modul-Partien, Einheit Beginn, n je Seed angeben.
- Leseregel: V <= 0 auf Modul-Stellungen in beiden Seeds = Ketten-These BESTAETIGT (DAgger und Suchschleife zielen
  richtig). V >= +6 pp in beiden Seeds = VERWORFEN fuer die R1-R4-Wahl; die Luecke liegt dann im Drafting (Loeser-
  Vorschau fehlt) oder in Runde 5. Dazwischen oder Seeds uneins = unentschieden, kein Rezept-Argument. Dazu
  das RMS-Verhaeltnis Modul/Seed auf den Endzustaenden gegen die 1,13 / 1,11 der Lehrer-Stellungen (nur Diagnose).
- Einplanung: nach r1b, nach den Byte-Vergleichen, ein CPU-Lauf zur Zeit, vom Koordinator freigegeben; GPU-Lauf
  daneben erlaubt. Laufzeit ungemessen (HERLEITUNG aus t93: 5.717,7 s fuer 400 Partien bei 14 Threads, also grob
  30 min Erzeugung je Seed plus einige Minuten Sonde). Laufzeit ins Artefakt.
- Freigabe Koordinator 2026-12-17, nachgerechnet: V +12,3 / +11,0 pp; 130 x 2 x 4 ~ 1.040 Beginne; SE der Differenz
  grob 2 pp (HERLEITUNG), Schwellen 0 und +6 liegen rund 3 SE auseinander. Auflagen: (a) Self-Play-Ausgabe unter
  eigener Version nach dem Generator (`g3-b24sN_t1rb-chaincheck`), in keinem Fenster und keiner Liste; (b) Trockenlauf
  (2 Partien) ins Artefakt mit Beleg, dass das Gesamtnetz geladen wurde (Engine-Eingang 828, kein Loeseraufruf);
  (c) Startlisten-Option mit Bitgleich-Beleg beim Default. Reihenfolge auf der CPU nach r1b, je ein Lauf:
  1. Byte-Vergleiche (vier Chunk-Fenster) plus `round_block_probe` auf HEAD (GPU); 2. diese Pruefung (Trockenlauf,
  s1, s2, Sonde); 3. S3-Abschluss (par.4i-h-7). 3f s2 laeuft unabhaengig auf der GPU.
- **Bau und Ort (2026-12-17, Koordinator: Erzeugung exklusiv auf der Zweitmaschine, nach H1):** Kette
  `tools/chains/entity_d3_chaincheck.ps1` (nur Erzeugung; `-Smoke` = 2 Partien als Trockenlauf, Auflage (b) wird dort aus
  dem Log belegt: `flach=828`), Anleitung `tools/chains/entity_d3_chaincheck_remote.md`; Suche wie t93/t94 (Spec-Kopie von
  g3-b18sN mit `single_pass_other_val` 0, darin `r5_net_solver` 0 und `tiling_value_select` 1), ohne Root-Noise, Basis-
  Seeds 20261741/42. Startlisten-Option (Auflage c): `tiling_module_fidelity.py --s0-file-list`, Default
  `tiling_choice_compare.DEFAULT_LIST` wie bisher (derselbe Ausdruck, Artefakt ohne Option unveraendert: das Feld
  `s0_dateiliste` steht nur mit Option darin). Die Sonde laeuft danach auf der Hauptmaschine.
- **ERGEBNIS 2026-12-18: Ketten-These VERWORFEN fuer die R1-R4-Wahl (V >= +6 pp in beiden Seeds, knapp).** Erzeugung
  auf der ZWEITMASCHINE (Kette `entity_d3_chaincheck.ps1`, Stand `6df2384a`, Spec `evaluations/artifacts/d3_chaincheck_specs/`
  mit `r5_net_solver` 0, `tiling_value_select` 1, `single_pass_other_val` 0, ohne Root-Noise laut Manifest
  `add_root_noise` false); Trockenlauf vom Koordinator geprueft (Gesamtnetz geladen, Modul 828 -> 920). Je Seed 130
  Partien, 13 Dateien, ueber die Freigabe kopiert, SHA-256 aller 26 Dateien gleich der Quelle; Listen
  `data/d3_chaincheck_s{1,2}_files.txt`. Laufzeit Erzeugung (Manifest, 14 Threads): 1.135,9 / 1.151,8 s, 8,74 / 8,86 s
  je Partie. Sonde wie bei den Lehrer-Stellungen (`--n 20000 --s0-states 1000`, ONNX Modul gegen g3-b18sN, Seed-Kontrolle
  g3-b18s(3-N) gegen g3-b18sN) plus `--s0-file-list`, 12 Threads, Hauptmaschine ohne Nebenlast: 216,5 / 239,1 s.
  Artefakte `evaluations/artifacts/tiling_module_fidelity_g3-b24sN_t1rb_chaincheck.json`. Grundmenge Tiling-Beginne R1-R4
  der Modul-Partien, n 1.000 je Seed (250 je Runde), Einheit Beginn; gleiche Wahl in Prozent:

  | Seed | Stellungen | Modul gegen b18 | b18 gegen Seed-Kontrolle | V Modul-Stellungen | V Lehrer-Stellungen |
  | --- | --- | --- | --- | --- | --- |
  | 1 | 1.000 | 81,3 | 73,7 | **+7,6** | +12,3 |
  | 2 | 1.000 | 79,7 | 72,8 | **+6,9** | +11,0 |

  Je Runde (Seed 1 / Seed 2): R1 +6,4 / +1,6, R2 +9,6 / +9,2, R3 +8,0 / +6,0, R4 +6,4 / +10,8; in keiner Runde und
  keinem Seed faellt V unter 0. Nach der Leseregel ist das "verworfen": das Modul waehlt auch auf seinen eigenen Stellungen
  naeher am Lehrer als die Seed-Kontrolle; die Luecke von -8,44 entsteht nicht in der R1-R4-Abschlusswahl. Einschraenkung:
  beide Werte liegen nur 0,9 bzw. 1,6 pp ueber der Schwelle +6, also innerhalb rund 1 SE (SE grob 2 pp, HERLEITUNG aus der
  Freigabe); gegenueber den Lehrer-Stellungen schrumpft V um 4-5 pp, ein Teil der Ketten-Wirkung ist also da, aber nicht
  die Hauptsache. Diagnose (kein Verdikt): RMS-Verhaeltnis Modul/Seed-Kontrolle auf den Endzustaenden 1,37 / 1,37 gegen
  1,13 / 1,11 auf Lehrer-Stellungen (n 8.029 / 8.472 Endzustaende); der mittlere signierte Wertabstand kippt von
  -0,032 / -0,016 auf +0,024 / +0,028 (naive SE 0,0016 / 0,0017). Die Wertschaetzung wird auf eigenen Stellungen also
  deutlich ungenauer, die Wahl aber kaum. Aufzaehlung gerissen 2,2 / 2,8 % gegen 0,5 %, Abschluesse je Beginn 42,5 / 50,1
  gegen 33,0 (Modul-Stellungen haben mehr Abschluesse).

**Wo das Problem sitzt: Drafting ohne Loeser, nicht das Tiling selbst (Nutzer 2026-12-17: *"unser problem ist ja nicht
das tiling an sich sondern das drafting ohne loeser"*).**
- Dafuer spricht (gemessen): die R1-R4-Wahl stimmt auf Lehrer-Stellungen (Teil E 84,6 / 83,3 % gegen Seed-Kontrolle
  72,3 %); in Runde 5 entscheidet in der Arena auf beiden Seiten der Loeser, die Saldo-Verluste liegen trotzdem in R2-R4;
  D3 vollendet mehr Reihen (+0,57) bei weniger Tiling-Punkten, Muster schlecht tilbarer Auslagen.
- ERLEDIGT 2026-12-18 (Ketten-Pruefung oben: V +7,6 / +6,9 pp, knapp ueber +6): die Aussage gilt auch auf Modul-Stellungen.
  Vorheriger Wortlaut: die 84 % stammen von Lehrer-Stellungen. Belegt ist die Aussage erst, wenn die Ketten-Pruefung oben auf
  Modul-Stellungen V >= +6 pp zeigt (dann liegt die Luecke ausserhalb der R1-R4-Wahl).
- Folgerung (HERLEITUNG): (a) ein Loeser-Lernziel-Kopf (Zusatzkopf sagt die 92 Loeser-Werte voraus, Loeser rechnet die
  Ziele nachtraeglich auf gespeicherten Stellungen, beim Spielen ungelesen, Gewicht ueber die Generationen gegen 0,
  gemessen statt gesetzt) zielt auf das DRAFTING: er soll die Vorschau ersetzen, die heute der Loeser als Eingang
  liefert. Nur als Arm mit Arena-Pruefung (Ausnahme von "keine neuen Koepfe" vom 2026-12-15). KORREKTUR: genau
  dieser Kopf ist in g3 schon gemessen und nicht getragen (`PREREG_entity_solver_target_head.md` par.10.3), siehe
  "Die drei Hebel schon in g3" unten. (b) D3 bleibt Warnung
  auch fuer das Drafting: geschaetzte 92 Werte als Eingang verloren wie ohne Loeser. (c) Der Weg mit Beleg im Drafting
  ist die Suche: ST (Tiling-Aufzaehlung an den Blaettern der Drafting-Suche) verkleinerte die Luecke von -6,65 auf
  -6,19 (g3-b14, par.4i-f), bei g3-b20 von -7,74 auf -5,23 (rund +2,5, ungepaart, par.4i-h-3). Im g4-Kreislauf lernt das Drafting aus Suchen, die das Tiling
  durchrechnen. (d) In Runde 5 fehlt diese Suche: Vorschlag ST in R5 mit echtem Endstand (Kostenmessung zuerst), S3
  als Baustein fuer die Chips (par.4i-h-7).
- Reihenfolge: bestaetigt die Ketten-Pruefung die Aussage, rueckt die Suche im Drafting nach vorn (ST, zuerst
  R5-Kostenmessung); weitere Arbeit am Tiling-Modul tritt zurueck.
- Bezug fuer g4 (Nutzer 2026-12-17: *"wir werden b18 als champion einsetzen. das ist dann unsere zukuenftige
  referenz. wer der erzeuger fuer g4 wird muessen wir noch schauen"*): Fortschrittsmarke je g4-Generation ist der
  Abstand ohne Loeser gegen g3-b18 mit Loeser (heute -7,74 g3-b20, -8,44 D3); er muss je Generation schrumpfen.
  Erzeuger fuer g4 offen. KEIN Abbruch: ein zuerst vorgeschlagener Abbruch nach zwei Generationen ist
  ZURUECKGENOMMEN (Nutzer 2026-12-17: *"was willst anhalten? das netz tiling? nur koennen wir dann nicht einfach
  zurueck, weil das netz sich schon an die neuen eingaben gewoehnt hat"*; dazu Nutzer 2026-12-14: *"das netz-tiling
  kommt so oder so"*). Der Weg ohne Loeser ist gesetzt, ein Zurueck kostete die Generationen seit dem Abzweig. Der
  Abstand ist darum keine Stoppregel, sondern ein HEBEL-Melder: schrumpft er zwei Generationen lang nicht, wird der
  Hebel gewechselt (mehr bzw. andere Suche im Drafting, ST in R5, Loeser-Lernziel-Kopf als Arm), nicht der Weg.

**Die drei Hebel schon in g3 (Nutzer 2026-12-17: *"das schauen wir uns in dieser generation bereits an. nicht erst
spaeter"*).** Bezug fuer alle: g3-b20sN gegen g3-b18sN, 400 Sims je Seite, gepoolt 80 Bloecke (par.4i-h-3, t89-t92):
S0 -7,74 (SE 0,68), mit ST -5,23 (SE 0,73). Grundmenge Partien, Einheit Punkte je Partie, B minus A, Block 5 Paare.
- **Hebel 1, mehr Suche im Drafting (Arm H1):** g3-b20sN mit ST bei doppeltem Budget gegen g3-b18sN bei 400, sonst Form
  t91/t92, GLEICHE Arena-Seeds (20261433/34), Tags t95/t96 (gegreppt frei). Bauform: die Spec setzt die Drafting-Sims R1-R4
  absolut je Knotenart (`node_kind_net_sims` hat Vorrang vor `--sims`, `engine/src/net_mcts/sim_budget.rs`
  `round_adjusted_base_sims`, gelesen 2026-12-17); ein blosses `--sims-b 800` aenderte im Drafting nichts. Darum
  verdoppelt `tools/chains/entity_g3_b20_arena.ps1 -ST -DoubleSims` in der B-Spec-Kopie `node_kind_net_sims` und
  `r5_net_sims` und setzt `--sims-a 400 --sims-b 800`. Frage: schrumpft die Luecke mit dem Suchbudget?
  **Leseregel (Koordinator 2026-12-17): gepaart je Block gegen t91/t92**, je Block Margin(H1) minus Margin(ST@400), Mittel
  und SE ueber 80 Bloecke; mindestens +2,0 Punkte je Partie und z >= 2 = Suchbudget ist ein Hebel (Dosis-Befund,
  Folgefrage Kosten); darunter traegt Budget allein nicht, "andere Suche" (Form) bleibt offen. -5,23 nur als Bezug,
  nicht als ungepaarter Gegenwert. Lauf auf der Zweitmaschine, Start durch den Nutzer nach
  `tools/chains/entity_g3_h1_arena_remote.md`. Kosten (HERLEITUNG aus t91/t92: 2.614 / 2.580 s je Seed, 16 Threads; nur
  Seite B sucht doppelt): rund das 1,5-fache, rund 4.000 s je Seed. Trockenlauf der geaenderten Kette steht aus (nicht
  neben der DAgger-Erzeugung).
  **ERGEBNIS 2026-12-18: doppeltes Suchbudget traegt NICHT (Nullbefund).** Gelaufen auf der ZWEITMASCHINE (t95 fertig
  2026-12-17 22:54, t96 2026-12-18 00:11), Artefakte ueber die Freigabe gelesen (Nutzer 2026-12-18: *"Du liest die
  Freigabe"*), SHA-256 aller Dateien gleich der Quelle, `evaluations/artifacts/g3_b20st2x_t95_*`, `g3_b20st2x_t96_*`,
  Specs `g3_b20st2x_specs/`. Nachgeprueft: Seite A g3-b18sN mit 565/64/96/200/400 und `r5_net_sims` 400, Seite B
  g3-b20sN mit 1130/128/192/400/800, `r5_net_sims` 800, `tiling_leaf_enumeration` 1; Arena-Seeds 20261433/34 wie
  t91/t92. Auswertung `tools/probes/paired_reference_arena_summary.py`, Ergebnis
  `evaluations/artifacts/g3_h1_paired_vs_t91_t92.json`. Grundmenge 200 Paare (400 Partien) je Seed, Einheit Punkte je
  Partie, B minus A, Block 5 Paare, gepaart nach Blockposition (Block-Seeds und Seite A in beiden Arenen gleich, vom
  Skript geprueft):

  | Seed | Margin H1 (t95/t96) | Margin ST@400 (t91/t92) | gepaart je Block | SE | z | Bloecke |
  | --- | --- | --- | --- | --- | --- | --- |
  | 1 | -6,19 | -5,56 | -0,63 | 1,33 | -0,47 | 40 |
  | 2 | -4,39 | -4,90 | +0,51 | 1,44 | +0,35 | 40 |
  | gepoolt | -5,29 | -5,23 | **-0,06** | 0,98 | -0,06 | 80 |

  Nach der Leseregel (mindestens +2,0 und z >= 2) traegt das Suchbudget allein nicht; das 95-%-Intervall
  (-2,0; +1,9, HERLEITUNG aus Mittel +-1,96 SE) schliesst einen Gewinn von +2,0 knapp aus. Die Seeds sind uneins im
  Vorzeichen, beide innerhalb 1 SE. Folge: "andere Suche" (Form) bleibt offen; H2 (ST in Runde 5) ist der naechste
  Hebel dieser Reihe. Sechs Kennzahlen, Seite B, H1 minus ST@400 (Seed 1 / Seed 2): volle Spalten +0,02 / -0,03,
  Spalten >= 4 -0,05 / +0,02; volle Reihen -0,03 / 0,00, Reihenfuellung -0,17 / +0,09; Strafleiste +0,44 / +0,71
  (beide Seeds mehr Strafe); eigene Punkte -1,55 / -0,09; Margin -0,63 / +0,51. Plattenpunkte A minus B gesamt
  0,96 gegen 1,44 (s1) und 0,28 gegen 0,40 (s2); je Kriterium kein gleichgerichtetes Muster ueber beide Seeds
  ausser "Mehrfarbige Felder" (s1 -0,67 gegen +0,42, s2 -0,51 gegen +0,06, also B dort besser; n 78 / 80 Paare mit
  aktivem Kriterium, ungetestet). Netto je Runde H1 minus ST@400: s1 R4 -1,35, s2 R4 +0,68 und R5 -0,68, Rest
  unter 0,5. Laufzeit (aus dem Artefakt, 16 Threads, ZWEITMASCHINE, keine Nebenlast gemeldet): 4.111,7 s / 4.373,0 s,
  10,28 / 10,93 s je Partie gegen 6,53 / 6,45 bei t91/t92, also das 1,6- bis 1,7-fache.
- **Hebel 2, ST in Runde 5 (Arm H2):** Bau: ST-Blatt in R5 mit echtem Endstand ueber `enumerate_round5_adaptive`
  (heute ST nur R1-R4, `engine/src/net_mcts/tiling_leaf.rs:216-217`), Spec-Knopf, Default aus bitgleich. Dann
  Kostenmessung (Form par.4i-f, 20 Partien je Arm gepaart, s je Partie ohne/mit) und Arena g3-b20sN mit ST R1-R5
  gegen g3-b18sN @400, gleiche Seeds wie t91/t92. Leseregel: gepoolt gegen ST@400 mindestens +2,0 besser = traegt.
  **Blattwert entschieden (Nutzer 2026-12-18: *"Netzwert, Wahl nach Endstand"*), VOR dem Bau:** am Runde-5-Blatt die
  eigenen Abschluesse ueber `enumerate_round5_adaptive` aufzaehlen, den mit dem hoechsten eigenen Endstand waehlen
  (`select_completion_by_final_score`, wie SR5), Blattwert = Netzwert auf dessen Endzustand ueber dieselbe Blattkette wie
  R1-R4. Grund: der Gegner bleibt am Blatt ungelegt, ein exakter Margin-Endstand existiert dort nicht; exakt ist nur die
  eigene Wahl. Spec-Feld `tiling_leaf_round5` (0/1, nur mit `tiling_leaf_enumeration` 1), Default aus bitgleich.
  Ein Rust-Bau, also erst nach r1b und ausserhalb von Messungen mit Wanduhr; Anker-Invarianz vor Wheel-Einbau.
  **H2 GEBAUT (2026-12-18):** `tiling_leaf_round5` in `SearchConfig` (Spec-Feld, abgewiesen ohne ST),
  `apply_tiling_leaf_round5` in `engine/src/net_mcts/tiling_leaf.rs`; die Abschluss-Bewertung von R1-R4 ist dafuer in
  `eval_states_as_leaves` ausgelagert (beide Wege teilen sie). Unvollstaendige Aufzaehlung nach der Eskalation: die
  gefundene Menge gilt (gezaehlt als `truncated`, wie SR5); leer oder Netzfehler: Bestandswert (gezaehlt). Logzeile
  `[tiling_st]` ohne Knopf unveraendert, mit Knopf angehaengt `r5:` mit 13 Zahlen (die elf bisherigen plus
  `truncated`, Eskalationsstufen; "Abschluesse" zaehlt dort die bewerteten Zeilen, eine je Grenzknoten);
  `tools/probes/tiling_st_cost_from_arena.py` liest sie, Runde 5 getrennt von der R1-R4-Summe. Pruefungen:
  `cargo test --release --lib` 1.058 bestanden, 0 rot (drei neue Tests: Spec-Feld, Knopf aus laesst R5 unberuehrt,
  Knopf an = direkte Bewertung des Abschlusses mit bestem Endstand); `--no-run` gruen. **ST ohne R5-Knopf auf dem
  neuen Wheel: g3-b20s1 mit der t91-Spec, 6 Partien, Seed 20261861, alt (S3-Wheel) gegen neu REPRODUZIERT, 1.205
  Schritte Feld fuer Feld gleich** (`evaluations/artifacts/h2_wheel_compare_st_g3-b20s1.json`). Anker hv4: Drift und
  Konservierung GRUEN, je 1.763 Schritte (`anchor_drift_h2_wheel_20261218.json`,
  `anchor_conservation_h2_wheel_20261218.json`). Kostenmessung: `tools/chains/entity_st_cost_gate.ps1 -Field
  tiling_leaf_round5` (Basis = ST-Spec, Arm = ST plus R5; 10 Paare = 20 Partien je Arm, exklusiv).
  **H2-KOSTEN GEMESSEN (2026-12-18, Hauptmaschine, exklusiv, Staffelstab mit dem Koordinator):** g3-b20s1 gegen
  sich selbst, Arena-Seed 20261401, 20 Partien je Arm, 400 Sims, 14 Threads. Wanduhr je Partie (beide Seiten
  zusammen, nur Seite B mit R5): Basis 9,08 s, Arm 9,04 s, Faktor 1,00 (`evaluations/artifacts/st_cost_gate_s1_h2.json`);
  die Mehrkosten liegen unter der Laufzu-Lauf-Streuung. Zaehler Runde 5 der Seite B (Grundmenge 196 Drafting-Suchen
  in Runde 5, 20 Partien): 78.400 Sims, Ankunftsquote 28,5 %, 1.438 Grenzknoten = 1.438 bewertete Netz-Zeilen,
  0 Rueckfaelle, 0 unvollstaendige Aufzaehlungen, 12 Eskalationsstufen; Aufzaehlung 0,18 s und Bewertung 0,05 s je
  Partie (`st_cost_gate_s1_h2_counters.json`). Zaehler R1-R4 in beiden Laeufen gleich (4.983 Grenzknoten),
  die Partien weichen also erst in Runde 5 ab. Folge: keine Kostenfrage, die Arena entscheidet (Tags t102/t103,
  `tools/chains/entity_g3_b20_arena.ps1 -ST -R5`).
  **H2-ERGEBNIS (2026-12-18): traegt NICHT als Hebel, ist aber ein echter kleiner Gewinn ohne Kosten.** t102 (Seed 1,
  HAUPTMASCHINE, 14 Threads) und t103 (Seed 2, ZWEITMASCHINE, 16 Threads; 7 Dateien ueber die Freigabe kopiert,
  SHA-256 gleich der Liste `g3_b20str5_t103.sha256`, Spec-Kopien byte-gleich mit den hier erzeugten), je 200 Paare,
  gepaart je Block gegen t91/t92 (`tools/probes/paired_reference_arena_summary.py`,
  `evaluations/artifacts/g3_h2_paired_vs_t91_t92.json`). Einheit Punkte Margin je Partie, B minus A:

  | Seed | H2 | ST@400 | gepaart | SE | z |
  | --- | --- | --- | --- | --- | --- |
  | 1 (t102 gegen t91) | -5,17 | -5,55 | +0,39 | 0,26 | 1,52 |
  | 2 (t103 gegen t92) | -4,24 | -4,90 | +0,66 | 0,25 | 2,63 |
  | gepoolt, 80 Bloecke | | | **+0,52** | **0,18** | **2,93** |

  Nach der Leseregel (mindestens +2,0 UND z >= 2) traegt H2 nicht; der Effekt ist aber klar von null verschieden und in
  beiden Seeds gleichgerichtet. Er sitzt ganz in Runde 5: Netto je Runde Kandidat minus Bezug R1-R4 jeweils +0,00, R5
  +0,32 / +0,31 (die Partien sind bis Runde 4 Zug fuer Zug gleich, daher die kleine SE). Sechs Kennzahlen, Seite B, H2
  minus ST@400 (Seed 1 / Seed 2): volle Spalten +0,028 / +0,025, Spalten >= 4 -0,012 / +0,010; volle Reihen +0,010 /
  -0,003, Reihenfuellung -0,003 / +0,003; Strafleiste -0,06 / -0,07 (weniger Strafe); eigene Punkte +0,49 / +0,85;
  Margin +0,39 / +0,66. Plattenpunkte A minus B gesamt 1,36 gegen 1,44 (s1), 0,06 gegen 0,40 (s2); je Kriterium kein
  gleichgerichtetes Muster ueber beide Seeds (n 61-87 Paare je Kriterium). Laufzeit (aus den Artefakten): t102 3.868,1 s,
  9,67 s je Partie, GEBREMST (daneben liefen die Sonden-Smokes von Schritt A, GPU und 6 CPU-Threads); t103 4.992,0 s,
  12,48 s je Partie, GEBREMST (Nutzer 2026-12-18: *"ja war gebremst"*, Nebenlast auf der Zweitmaschine); gegen 6,45 bei
  t92 taugt die Zahl nicht als Kostenangabe. Kosten gelten aus der exklusiven Messung (Faktor 1,00, Hauptmaschine).
  **Rueckbau-Entscheid (CLAUDE.md "Ausfuehrungsdateien wachsen nicht mit jedem Arm"):** das Spec-Feld
  `tiling_leaf_round5` BLEIBT. Grund: +0,52 bei z 2,9 ohne messbare Kosten; es ist der Kandidat fuer die Erzeuger-Spec
  der g4-Schleife (par.4i-g, ST plus H2). Es liegt in `SearchConfig`/`tiling_leaf.rs`, nicht als Zweig einer
  Ausfuehrungsdatei; die Arena-Kette behaelt `-R5` als Beleg der Bauform.
  **STANDARD seit 2026-12-20** (Nutzer: *"st in runde 5 kannst nun standardmäßig übernehmen"*): ST-Specs der Linie
  tragen `tiling_leaf_round5` 1 (par.4i-h-12). Engine-Default bleibt aus (Altspecs behalten ihre Bedeutung).
- **Hebel 3, Loeser-Lernziel-Kopf: in g3 SCHON GEMESSEN, nicht getragen** (`PREREG_entity_solver_target_head.md`
  par.10.3: g3-b19 gegen g3-b14 -0,12 (SE 0,95) und -0,34 (SE 1,14), Knopf zurueckgebaut). Offen ist dort nur eine
  Variante mit staerkerem Signal am Rumpf (Rumpfstand Epoche 4). **Nutzer 2026-12-17: *"ja, epoche 4 mitmessen"*;
  registriert als Folgearm in `PREREG_entity_solver_target_head.md` par.11** (Arena gegen g3-b14sN wie dort par.5,
  dazu gegen g3-b18sN gepaart je Block gegen t91/t92 wie H1/H2). Die erneute
  Nennung oben (Folgerung a) war ohne Blick in diese Prereg geschrieben; neu ist nur die Epoche-4-Variante (g3-b29sN),
  kein neuer Kopf.
  **ERGEBNIS 2026-12-18: auch Epoche 4 traegt NICHT** (`PREREG_entity_solver_target_head.md` par.11.2). Tor gegen
  g3-b14sN gepoolt -0,06 (SE 0,75, z -0,08, 80 Bloecke). Einordnung gepaart gegen t91/t92 (Grundmenge 200 Paare je
  Seed, Punkte je Partie, B minus A gegen g3-b18sN @400, Block 5): g3-b29 mit ST -9,74 gegen g3-b20 mit ST -5,23,
  gepaart **-4,51** (SE 0,97, z -4,67); der Kopf-Weg liegt damit unter dem DAgger-Schueler. Gast-Knoepfe zurueckgebaut.

**Stand der Hebel-Reihe (2026-12-18):** H1 (doppeltes Budget) -0,06 (SE 0,98) gegen ST@400, kein Hebel; H3
(Loeser-Lernziel-Kopf, Epoche 4) -4,51 (SE 0,97) gegen ST@400, kein Hebel; H2 (ST in Runde 5) +0,52 (SE 0,18, z 2,9),
echt aber klein, kein Hebel, Spec-Feld bleibt (siehe H2-ERGEBNIS). Die Hebel-Reihe ist damit durch; offen bleiben die
andere Suchform (V, V-jetzt) und die Darstellungs-Frage (par.4i-h-8, Schritt A).

**Arm V, Vorschau-Blatt: andere Suchform im Drafting (VORREGISTRIERT 2026-12-18, VOR Bau und Lauf; Nutzer: *"h2 ist
zwar erst früh da, aber schaut derzeit nicht berauschend aus. sprich du kannst dir die andere suchform schon
überlegen"*, dann *"V vorregistrieren"*).**
- Befund, auf dem V steht (gemessen, H2-Kostenmessung oben, g3-b20s1 mit ST, Arena-Seed 20261401, 20 Partien, Grundmenge
  Sims der Drafting-Suchen der ST-Seite, Einheit Sim): nur 14,7 / 11,8 / 14,1 / 22,5 % der Sims erreichen in R1 / R2 /
  R3 / R4 die Tiling-Grenze (n 117.865 / 119.718 / 122.919 / 117.381 Sims). Mehr als drei Viertel der Blaetter bekommen
  also nur den Netzwert ohne Tiling-Vorschau; die 92 Loeser-Eingaben lieferten diese Vorschau an JEDEM Knoten. ST
  wirkt nur am Rundenende, H1 aendert den Anteil nicht (HERLEITUNG: doppelte Sims vertiefen den Baum kaum), H2 betrifft
  nur Runde 5. Das erklaert die drei Nullbefunde, belegt es aber nicht.
- Frage: Holt eine Vorschau auf das eigene Tiling an Blaettern MITTEN in der Runde den Rueckstand des Netzes ohne
  Loeser-Eingaben auf?
- Form V-Wurzel (zuerst): fuer jeden Wurzelkandidaten der Gumbel-Suche (Zahl m aus der Spec, beim Bau nachlesen) EIN
  Ausspielen: von der Stellung nach dem Kandidaten wird der Rest des Draftings der Runde gespielt, beide Seiten mit dem
  Argmax der Netz-Policy ohne Suche, bis zur Tiling-Grenze; dort ST wie in R1-R4 (alle eigenen Abschluesse, Netzwert
  ueber dieselbe Blattkette, Maximum); in Runde 5 wie H2. Der Vorschauwert geht als EIN zusaetzlicher Besuch in den
  Q-Mittelwert des Kandidaten ein (kein Mischgewicht, also kein ungemessener Handwert). Spec-Feld je Seite, ohne Env-Knopf,
  Default aus bitgleich (Beleg wie bei H2: Partien vor/nach dem Wheel, Feld fuer Feld gleich; Anker hv4).
- Form V-Blatt (nur wenn V-Wurzel traegt): dasselbe Ausspielen an jedem Blatt innerhalb der Runde; Kosten vorher messen.
- Vor dem Bau zu klaeren (Code lesen, nicht ableiten): (a) wie das Ausspielen Zufall und Verdecktes behandelt (blindes
  Ziehen, `stack_chance`; Bestand der Suche ohne `stack_chance` nachlesen) und mit wessen Informationsmenge gezogen wird;
  jede neue Ziehung ist eine Mischstelle und wird in `docs/architecture_reference.md`, Abschnitt "Wo der Code Information
  ABSICHTLICH vernichtet", eingetragen (CLAUDE.md "Symmetrische Defekte sieht keine Arena"); (b) ob das Ausspielen den
  RNG der Suche verbraucht (Default aus darf keinen Zug ziehen).
- Bekanntes Risiko, gemessen in einer anderen Linie: `PREREG_play_time_rollouts.md` (Rollouts mit dem eigenen Netz als
  Gegnermodell) +41 gegen das eigene Netz, gegen Tessa kein Gewinn (-8,2 gegen -7,8); der Gewinn war Ausnutzung des
  eigenen Gegnermodells. Gegenmittel hier: Ausspielen nur bis zum Rundenende, nicht bis zum Partieende, und die Arena
  laeuft gegen ein ANDERES Netz (g3-b18sN). Eine Zahl gegen das eigene Netz ist kein Beleg.
- Ablauf: Bau (Agent), Pruefungen wie H2, Kostenmessung exklusiv (Form par.4i-f, `entity_st_cost_gate.ps1` mit neuem
  `-Field`, 20 Partien je Arm), dann Arena g3-b20sN mit ST plus V gegen g3-b18sN @400 auf den Seeds von t91/t92,
  Kennungen beim Start greppen. Leseregel wie H1/H2: gepaart je Block gegen t91/t92, gepoolt 80 Bloecke, mindestens
  +2,0 und z >= 2 = traegt. Kosten sind kein Tor, werden aber berichtet (s je Partie, Netz-Zeilen je Suche).
- Nutzer-Vorschlag 2026-12-18 (*"einen geschätzten punktewert ausrechnen lässt wenn in diesem moment/aktion getilt
  werden würde"*), geprueft am Code: dieser Wert ist `estimated_score` = `solve_round_final_score(state, pi)` minus
  Punktestand (`engine/src/features.rs:1515`, `tiling_solver.rs:619-621`; mitten im Drafting das Tiling der bis dahin
  VOLLEN Musterreihen), also einer der 92 Loeser-Eingaben. Als additiver Blatt-Term ist er gemessen und SCHADET
  (`PREREG_round_estimate_leaf_term.md` par.7c/7d, K4: -14,3 / -8,3 Punkte, rund -0,9 volle Spalten, Suche wird
  rundenscore-gierig; ruht seit par.7e). Damals trug das Netz die Loeser-Eingaben schon; ob der Schaden ohne sie
  umschlaegt, ist ungemessen. Darum kein Arm aus Loeser-Punkten; der Gedanke geht als Arm V-jetzt (unten) mit dem
  NETZWERT statt der Loeser-Punkte in die Registrierung.

**Arm V-jetzt, gedachtes Rundenende am Blatt (VORREGISTRIERT 2026-12-18, VOR Bau und Lauf; Nutzer: *"registrier mal
beide wege"*).**
- Frage: wie V, aber ohne Ausspielen. Reicht eine Vorschau auf das Tiling des HEUTIGEN Standes (was waere, wenn die Runde
  an diesem Blatt endete), um den Rueckstand ohne Loeser-Eingaben aufzuholen?
- Form: an jedem Drafting-Blatt INNERHALB der Runde (nicht an der Tiling-Grenze, dort gilt ST) wird aus dem Blattzustand
  ein gedachtes Rundenende gebaut: das Drafting gilt als beendet, die eigenen Musterreihen bleiben wie sie sind. Darauf
  ST wie in R1-R4 (alle eigenen Abschluesse, Netzwert ueber dieselbe Blattkette, Maximum); in Runde 5 Wahl nach eigenem
  Endstand wie H2. Der Vorschauwert geht als EIN zusaetzlicher Besuch in den Q-Mittelwert des Blattes ein (kein
  Mischgewicht). Spec-Feld je Seite, ohne Env-Knopf, Default aus bitgleich (Beleg wie H2).
- Vor dem Bau zu klaeren (Code lesen): (a) ob sich ein gedachtes Rundenende ohne Regelverletzung bauen laesst
  (`enumerate_tiling_completions` setzt heute Phase Tiling voraus, `tiling_leaf.rs`; Phasenwechsel, Restbestand der
  Auslage, Strafleiste fuer Nichtgenommenes, Startspieler-Marker) und ob dieser Zustand im Netz-Eingang plausibel ist
  (das Netz hat ihn im Training nie gesehen: Verteilungsfremdheit, Risiko fuer den Wert); (b) Kosten: eine Aufzaehlung
  plus Abschluss-Bewertung an JEDEM Blatt statt an 12-23 % (HERLEITUNG aus der Ankunftsquote oben: rund 4- bis 8-mal so
  viele Aufzaehlungen wie ST; Review par.4i-h-9 Punkt 4b: falscher Zaehler, je angelegtem Blatt sind es rund 81-mal so
  viele); (c) RNG-Verbrauch bei Default aus.
- Unterschied zu V: V sieht, was im Rest der Runde noch dazukommt (Ausspielen mit der Policy, Risiko Gegnermodell);
  V-jetzt sieht es nicht, unterschaetzt also halb gefuellte Reihen (HERLEITUNG) und teilt damit die Neigung von K4 zur
  Rundenpunkt-Gier; anders als K4 bewertet aber das Netz (Spalten, Platten) und nicht der Loeser.
- Ablauf und Leseregel wie V: Bau, Pruefungen wie H2, Kostenmessung exklusiv (20 Partien je Arm), Arena g3-b20sN mit ST
  plus V-jetzt gegen g3-b18sN @400 auf den Seeds von t91/t92, Kennungen beim Start greppen; gepaart je Block gegen
  t91/t92, gepoolt 80 Bloecke, mindestens +2,0 und z >= 2 = traegt.

**Reihenfolge V gegen V-jetzt (Vorschlag, Nutzer entscheidet nach dem Review):** beide Arme sind unabhaengig und
werden je fuer sich gegen t91/t92 gelesen, also auch parallel auf beiden Maschinen moeglich. Gebaut wird zuerst, was
nach der Code-Pruefung (a) ohne Regelumbau geht. Traegt einer, ersetzt er ST nicht, sondern ergaenzt es; traegt keiner,
bleibt fuer g4 ST (plus H2, falls neutral).
- Bezug g4 (HERLEITUNG): traegt V, gehoert es in die Erzeuger-Spec der Schleife par.4i-g (Drafting-Ziele mit Vorschau);
  traegt es nicht, bleibt fuer g4 ST (plus H2, falls neutral) und der Generationen-Weg.
- Reihenfolge (Vorschlag, Maschinenzeit beim Koordinator): H2-Bau kann nach r1b beginnen (Agent, Rust, kein
  Messlauf daneben mit Wanduhr); H1 ist ohne Bau startklar und laeuft auf der Zweitmaschine oder nach der
  Ketten-Pruefung; H2-Arena nach Bau und Anker-Pruefung. Kennungen beim Start greppen.

**Wer entscheidet in Runde 5? (Code gelesen 2026-12-17.)**
- Tiling-Wahl: S0 nur Runde 1-4 (`engine/src/self_play.rs:3548`, `(1..=4).contains(&round_number)`, gleich im Arena-Pfad
  um 8094). In Runde 5 waehlt SR5 nur mit Spec-Feld `round5_tiling_enumeration` 1; ohne Feld aus
  (`engine/src/net_mcts/tests.rs:1973`), die D3-Arena-Specs tragen es nicht. Runde 5 spielt damit auf BEIDEN Seiten den
  Loeser-Pfad (`resolve_tiling_step_with_variant`): das Modul entscheidet das R5-Tiling gar nicht selbst.
- Suchblaetter im Drafting: ST nur Runde 1-4 (`engine/src/net_mcts/tiling_leaf.rs:216-217`); in Runde 5 bekommt das
  Blatt, an dem das Drafting endet, EINEN Netzwert auf dem Stand vor dem Tiling. Der R5-Loeser fuer das Drafting ist aus
  (`r5_net_solver` 0 in beiden Specs).
- Folge (HERLEITUNG): der R5-Wertfehler des Moduls wirkt in der R5-Drafting-Suche. g3-b18 liest dort die Loeser-Werte im
  Eingang, das Modul schaetzt sie. Die -1,35 R5-Tiling-Punkte kaemen dann aus dem Drafting (falsche Steine gesammelt),
  denn gelegt wird auf beiden Seiten vom Loeser.

**Warum das Modul gerade Runde 5 schlecht trifft (HERLEITUNG, Antwort auf Nutzer 2026-12-17: *"runde 5 ist die runde
die am nähesten an der endmargin liegt und alles ist mehr oder weniger bekannt und kann fast exakt gelöst werden. und das
bekommt das modul nicht hin?"*):** "fast exakt loesbar" heisst loesbar durch Aufzaehlen, nicht in einem Vorwaertspass; in
Runde 5 ist die Margin fast nur noch die Summe der 92 Werte, ein Feldfehler schlaegt fast 1:1 auf den Wert durch; der
Ankerverlust gewichtet Runde 5 nicht besonders (17,5 % der Val-Zeilen).

**Folgerung: Suche statt besseres Modul in Runde 5 (Nutzer 2026-12-17: *"jetzt schließt sich vielleicht auch für dich
der kreis warum ich im netz tiling auch eine suche haben wollte"*).** Wo gerechnet werden kann, rechnet die Suche; das
Netz schaetzt nur den Rest. Vorschlag nach t94: **ST in Runde 5** (das Drafting-Blatt zaehlt die eigenen Abschluesse auf,
Blattwert = echter Endstand, weil Runde 5 die Partie beendet; der Gegner bleibt am Blatt ungelegt, exakt ist nur der
eigene Endstand) mit der adaptiven Aufzaehlung `enumerate_round5_adaptive`; zuerst Kostenmessung (ST in R1-4 hob die
Wanduhr je Partie von 3,49 auf 4,87 s, par.4i-h-6), dann Arena fuer D3 und DAgger. Groesse der R5-Aufzaehlung
(par.4i-c Schritt 1, n 276.441 R5-Tiling-Schritte): 98,45 % vollstaendig, 1,55 % gerissen (fast nur der Deckel von 512
Abschluessen), dort waehlt zehnfaches Budget im Mittel 0,76 Punkte besser. Dass die Chips die Ausreisser verursachen,
sagt der Nutzer (*"er kann nur wegen den chips groß werden. da sollte das netz schon eine gute richtung geben können für
die suche"*); gemessen ist es nicht. Daraus S3 (par.4i-h-7).

**DAgger oder Modul, was ist sauberer? (Nutzer 2026-12-17, Antwort im Chat, HERLEITUNG.)** DAgger: ein Netz ohne
Loeser-Eingaenge und ohne Loeser-Schnittstelle, gewoehnliches Netz der Linie. Modul: bildet die 92 Loeser-Werte nach und
haengt an einem eingefrorenen g3-b18, das ihnen blind vertraut. Beide Wege haben dieselbe Luecke (t93 wie t89) und
werden in g4 zum selben (Absatz unten); offen bleibt, welcher Start staerker ist.

**D3 und DAgger als Startpunkte fuer g4 (Nutzer 2026-12-17: *"also über die g4 schleife könnte es ebenfalls besser
werden"*, dann *"trag das so in die prereg ein"*).** Die Grenze "das Modul wird hoechstens so gut wie der Loeser" gilt
nur, solange es ueber den Anker an die Loeser-Werte gebunden ist (Stufe 1). In einer g4-Schleife wird das Gesamtnetz frei
auf Suchpolicy und Partieausgang mittrainiert, der Anker klingt ab; die 92 Ausgaben sind dann gelernte Merkmale, nicht
mehr die Loeser-Werte, und das Modul kann ueber den Loeser hinaus (HERLEITUNG). In g4 laufen damit beide Wege auf
dasselbe hinaus: ein Netz ohne Loeser-Eingaenge, das ueber Suche und Ergebnis lernt. Der Unterschied ist der
Startpunkt: das Modul startet funktional nah am Lehrer (offline 7 % abweichende Zuege), traegt aber einen Engpass von
92 Werten in Loeser-Form; der DAgger-Schueler ist ein gewoehnliches Netz, offline weiter weg (23 %), ohne
Sonderstruktur. Welcher Start besser ist, entscheiden die laufenden Messungen: spielt das Modul in t93/t94 so schwach
wie g3-b20, hat es fuer g4 keinen Vorsprung (ERGEBNIS 2026-12-17: ja, -8,44 gegen -7,74, Verdikt oben); erklaert die Diagnose die Luecke und laesst sie sich schliessen (etwa
Training auf S0-Endstaenden), waere es ein besserer g4-Start; fuer DAgger zeigen 3f/3g, wie nah der Schueler an den
Lehrer kommt. Beide Wege bleiben bis zu diesen Ergebnissen im Rennen.

### par.4i-h-6 Loeser-Anteil je Partie und Chip-Zerlegung (2026-12-16)

**Loeser-Anteil (Nutzer: *"miss den anteil des lösers an einer partie"*).** `tools/probes/selfplay_cost_profile.py`,
Netz `alphazero_g3-b18s1_leafeu.onnx`, Spec `g3-b18s1` (S0 an), nativ, 400 Sims, 50 Partien je Lauf, 10 Threads,
Sonden-Rezept (`RECIPE_ENV`, Klasse policy-s400), GEBREMST (g3-b21-Training auf der GPU daneben). Grundmenge:
Thread-Zeit aller Partien (Summe der Partiedauern ueber die Threads); Einheit: s je Partie bzw. Anteil daran.
Gezaehlt wird die Profil-Kategorie `TilingSolver` (`solve_round_final_score`, `project_max_tiling`,
`solve_round_final_score_endaware`; `tiling_solver.rs:625/793/857`), also die LOESER-EINGAENGE des Netzes; die
Aufzaehlung von S0/ST ist darin NICHT enthalten.

| Lauf | Wanduhr je Partie | Thread-Zeit je Partie | Loeser | Netz-Inferenz | Artefakt |
| --- | --- | --- | --- | --- | --- |
| ohne ST | 3,49 s | 25,98 s | **6,33 s = 24,4 %** (11,15 Mio. Aufrufe) | 14,52 s = 55,9 % | `selfplay_cost_profile_g3_b18s1_solver_share.json` |
| mit ST | 4,87 s | 34,24 s | **6,77 s = 19,8 %** (14,93 Mio. Aufrufe) | 19,80 s = 57,8 % | `selfplay_cost_profile_g3_b18s1_solver_share_st.json` |

84 % der Loeser-Zeit liegen innerhalb der Suche (266,8 von 316,5 s, ohne ST): der Loeser laeuft im Merkmalsbau
jeder Netzauswertung, nicht nur am Rundenende. Je Netzaufruf: Merkmalsbau samt Loeser 131 us (329,9 s auf 2,513 Mio.
Aufrufe), Inferenz 289 us; Projektions-Cache trifft 5,52 von 6,13 Mio. Anfragen (90 %). Vorlaeufer mit g2-b87 lagen
bei 14,1-22,7 %. HERLEITUNG, nicht gemessen: faellt die Kategorie weg und ersetzt das Tiling-Modul sie durch eine
kleine MLP im selben Netzaufruf, sinkt die Thread-Zeit um bis zu rund ein Viertel (ohne ST), abzueglich der
Modulkosten; gemessen wird das erst mit dem Gesamtnetz nach Stufe 1.

**Chip-Zerlegung (Nutzer: *"ja, mach die chip-zerlegung nach dem cache"*).** `tools/probes/chip_round_points.py` auf
den `[tiling_s0]`-Zeilen der Arenen t78/t79 (g3-b06 gegen Tessa) und t81/t82 (g3-b18 gegen g3-b06). Grundmenge:
Brett-Runden je Modell (400 Bretter je g3-Seed, 800 Tessa); Einheit: Tiling-Punkte der Runde bzw. Chip-Komplettierungen
je Brett. BESCHREIBEND, nicht kausal.
- g3-Netze halten Chips bis Runde 5 (Kompl. je Brett R1-4 1,55-1,63, R5 0,94-1,05; Tessa 2,00 / 0,59), die Summe
  ist gleich (2,55-2,65 gegen 2,59). Trotzdem holen sie MEHR Tiling-Punkte, und zwar in beiden Abschnitten: R1-4
  42,1-44,0 gegen 39,9, R5 22,7-24,0 gegen 18,7, gesamt 65,2-67,9 gegen 58,7 je Brett.
- Eine Chip-Komplettierung geht je Runde mit rund 3-5 Punkten mehr einher (k=1 gegen k=0, R3-R5, alle Modelle), in
  R1 kaum (n 5-30). Der Wert je Komplettierung ist bei g3 und Tessa aehnlich; der Vorsprung der g3-Netze kommt auch
  in Brett-Runden OHNE Chip (R4 k=0: 15,5-17,0 gegen 14,1), also nicht aus den Chips allein.
- g3-b18 und g3-b06 unterscheiden sich nicht (R1-5 65,2-66,3 gegen 65,3-66,1).
- Folgerung fuer D3 (Herleitung): das Horten ist kein Punkteverlust gegen Tessa; ein Deckel durch die Chips ist aus
  diesen Zahlen nicht abzulesen. Ein kausaler Wert je Chip braucht gepaarte Stellungen (gleiche Stellung, Chip
  eingesetzt gegen gehalten), z.B. ueber die S0-Endzustaende des Bindings `tiling_completion_states_json`.

### par.4i-h-7 S3 wird gebaut, als Vorrat fuer die gefuehrte Suche (registriert 2026-12-17, VOR dem Bau)

**Anlass:** die D3-Diagnose (par.4i-h-5) legt den groessten Wertfehler des Moduls in Runde 5; S0 und ST greifen dort
nicht (`engine/src/self_play.rs:3548`, `engine/src/net_mcts/tiling_leaf.rs:216-217`, selbst gelesen), die Arena-Specs
haben kein `round5_tiling_enumeration`, also spielt Runde 5 den Loeser-Pfad. Vorschlag danach: ST in Runde 5 mit
echtem Endstand im Blatt. Die Aufzaehlung reisst in Runde 5 in 1,55 % der Entscheide (par.4i-c Schritt 1), laut Nutzer
wegen der Chips; dort soll das Netz die Suche fuehren. Nutzer 2026-12-17: *"er kann nur wegen den chips groß werden.
da sollte das netz schon eine gute richtung geben können für die suche"*, dann *"dann bau es, damit wir es bei bedarf
verwenden können"*.

**Entscheid:** S3 (Chips zerlegt als Aktionen, Entwurf par.4i Abschnitt S3 und par.4i-a g2-b24) wird GEBAUT, aber
nicht gelaufen: kein Training, keine Arena, kein Wheel-Einbau ohne eigenes Wort. Der Beschluss "S3 wird nicht gebaut"
vom 2026-12-14 (par.4i, Abschnitt "S4 DIREKT AUF S0") ist damit fuer den Bau aufgehoben. Zweck: Prior der gefuehrten
Suche ueber Chips und Aufhoeren (SR5 gefuehrt, par.4i-c Nachtrag 2026-12-11; ST in Runde 5), bei Bedarf.

**Bauumfang (Auftrag an einen Subagenten, Ergebnis wird hier nachgetragen):**
1. Bestandsaufnahme vor dem Bau: wie stehen Chip-Schritte und Aufhoeren im Record (`tiling_choice.chips`, `kind`;
   ob Aufhoeren bei offener Chip-Option ein eigener Schritt ist), welche Chip-Information der Eingang heute traegt
   (Chips in der Hand, offene Stufe), Regeln der Chips aus `docs/engine_manual.md`.
2. Aktions-IDs fuer Chip-Entscheid und Aufhoeren ANGEHAENGT hinter 451 (Muster S1: alte IDs unveraendert, neues Tor
   nach dem Muster `net_supports_tiling_policy`), Lernziel aus den S0-Schritten der Records hinter einem env-gekoppelten
   Knopf in beiden Cache-Schluesseln, Spec-Feld je Seite fuer den Prior in der Suche; Default aus bitgleich.
3. Fehlt Chip-Information im Eingang, wird der Eingangsblock nur ENTWORFEN (additiv, eigene Eingangsvariante), nicht
   gebaut; Entscheid danach.
Kennung beim ersten Training vergeben (vorher greppen).

**BAU-STAND S3 (2026-12-17, Subagent; Code im Arbeitsbaum, Pruefung unvollstaendig):**
- **Phase A (Agentenbefund, Stichproben selbst gelesen):** Tiling-Schritte `TilingStep::{Place, Chips{row,chips}, End}`
  (`engine/src/tiling_solver.rs`); legale Chip-Mengen aus `chip_allocations` (`engine/src/round_end.rs`, nach
  Farbsignatur dedupliziert; Regel `docs/engine_manual.md` 165-179). Jeder S0-Schritt ist ein eigener Record; Aufhoeren
  bei offener Chip-Option ist ein eigener End-Record (ID 1). Der Eingang traegt Chip-Farbzaehler und
  Chip-Abschliessbarkeit je Reihe, aber NICHT die offene Stufe (gewaehlte Reihe, bisher genommene Chips) und nicht die
  Chip-ARTEN der Hand.
- **Kodierung:** bestehend `395+row` (Reihe waehlen), `1` (Aufhoeren); NEU angehaengt `451..465` = 15 Chip-Arten,
  `466` = Abschluss der Auswahl (noetig, weil gueltige Mengen Praefix groesserer gueltiger sein koennen). Rust
  `NUM_ACTIONS` 451 -> 467 (Vertragshash `38924f14344daf15` -> `a1741081e1b02a96`; der Frozen-Referee-Handshake gegen
  aeltere Artefakte wird nach einem Wheel-Einbau rot wie schon bei S1). Python: 467 nur mit Knopf
  `MOSAIC_CHIP_POLICY=1`, sonst 451; der Knopf geht in beide Cache-Schluessel (`|chippolicy_v1`, `+chippolicy_v1`),
  ohne Knopf unveraendert (Diff selbst gelesen).
- **Tor und Prior:** `CHIP_POLICY_MIN_POLICY_WIDTH = 467`, `net_supports_chip_policy`; reine Funktion
  `chip_policy::chip_prior` (Softmax ueber die legalen IDs der Stufe, None bei schmaleren Netzen). Spec-Feld
  `chip_policy_prior` geparst, aber NICHT verdrahtet (kein Spielpfad liest es); die gefuehrte Suche ist nicht gebaut.
- **Lernziel:** `engine/py/chip_policy_target.py`, nur chooser "s0", Chips-Record halb Reihen-ID, halb Chip-Arten plus
  Abschluss; End-Record One-hot auf 1. Grenze (HERLEITUNG): ohne Eingangsblock fuer die offene Stufe lernt das Netz
  eine Randverteilung, keine je Teilschritt bedingte.
- **Pruefung:** Rust `cargo test --release --lib chip_policy` 8 gruen; Python 82 Tests gruen (Agent); Default aus
  bitgleich (train.py, Mini-Netz, CPU, Tensor-SHA-256 vorher/nachher `77821cc6...` gleich; Agent). AUSSTEHEND, weil ab
  12:06 die r1b-Erzeugung laeuft (keine Builds neben Self-Play): volle `cargo test --release --lib` (Vertragshash,
  ID-Bereiche, Asserts auf 467) und `cargo test --release --no-run` (examples/benches). Kein Wheel-Einbau; davor die
  Anker-Invarianz Zug fuer Zug. Probedateien `models/*probe-s3-new*` liegen untracked.
- **Auflage des Koordinators (vor Commit und Wheel-Einbau): alte Netze laden und spielen unveraendert.** Belegt ist
  bisher nur das Tor: Test `chip_policy::tests::narrow_net_does_not_pass_chip_gate` laedt das Champion-Netz
  (`models/champion.txt`) und prueft, dass es das Chip-Tor nie passiert und die Vorgaenger-Tore 414/451 stehen bleiben.
  NICHT belegt ist "spielt unveraendert". Nach r1b, vor dem Commit: (1) volle `cargo test --release --lib` (darin die
  Paritaets- und Champion-Tests); (2) Zug-fuer-Zug-Vergleich eines 451er-Netzes (g3-b18s1, wenige Arena-Partien,
  gleiche Seeds) auf Wheel vorher gegen Wheel nachher, Record fuer Record; (3) Anker-Invarianz `hv4_anchor` (Drift und
  Konservierung). Bedingungen (Koordinator): (b) laeuft auf dem ALTEN Wheel VOR dem Einbau, mit g3-b18s1 UND einer
  Tessa-Seite (der Tor-Test laedt Tessa, Spielen ist nicht belegt), nie parallel zur Chunk-Nachpruefung aus 3g (ein
  CPU-Lauf zur Zeit); kippt die Golden-Probe oder ist der Anker ROT, ist das Nutzer-Entscheid, keine Reparatur. Kein
  eigener Nutzer-Entscheid fuer den Vertragshash (ein neuer ID-Bereich aendert keine Spielregel). Der
  Vertragshash-Wechsel betrifft nur den Handshake des Frozen-Referees; laut Aera-Regel (Nutzer
  2026-08-29, `tools/anchor_arena.py:125-140`) ist Cross-Aera der Normalfall, wie schon beim S1-Wechsel 415 -> 451.
- **Eingangsblock wird mitgebaut (Nutzer 2026-12-17: *"Ja, mitbauen"*):** additiv hinter einem Knopf, eigene
  Eingangsvariante, Bestand ohne Knopf bitgleich; die Chips-Records werden fuer das Lernziel in Teilschritte zerlegt
  (je Teilschritt Eingang mit offener Stufe, Ziel = naechste ID). Kein Lauf, kein Wheel-Einbau; Builds und Tests erst
  nach r1b. Ergebnis wird hier nachgetragen.
- **EINGANGSBLOCK GESCHRIEBEN, NICHT GEBAUT UND NICHT GETESTET (2026-12-17, Subagent; r1b lief die ganze Zeit).**
  Knopf `MOSAIC_CHIP_STAGE_FEATURES` (nur "1"): 36 Werte ganz hinten (0-5 gewaehlte Reihe, 6-20 genommene Chip-Arten,
  21-35 Chip-Arten der Hand, Zaehler durch 2), neue Breiten 924/972/954/1002 (Basis 888/936/918/966 plus 36) und die
  S4-Varianten plus 36; nicht kombinierbar mit `MOSAIC_MARGIN_NOW_BOOKED` (Vorab-Pruefung bricht ab). Die offene Stufe
  steht nicht im GameState (der Chips-Schritt ist dort EINE Aktion); darum reine Funktion
  `features_for_layout_with_chip_stage(layout, state, Option<ChipStageView>)` in `engine/src/features.rs`, ohne Stufe
  kodiert der Block nur die Hand. Lernziel mit BEIDEN Knoepfen (`engine/py/chip_stage_target.py`): Chips-Record wird
  zerlegt in Wurzelzeile (Reihe) und je Teilschritt eine Zeile (Eingang mit Stufe, Ziel naechste ID, Maske
  Folge-Menge). Neue Dateien `engine/src/chip_stage.rs`, `engine/py/chip_stage_features.py`,
  `engine/py/chip_stage_target.py`, `tools/tests/test_chip_stage_features.py`; `corpus_build.py` rund +20 Zeilen
  (ueber dem Richtwert, eine Zeile je paralleler Liste). Selbst geprueft: Syntax aller geaenderten Python-Dateien;
  `neural_net.py` baut die Blockgrenzen beim Import fuer 924/972/954/1002 aus vorhandenen Schluesseln (888, 936, 918,
  966), ohne Knopf bleibt `width_without_chip_stage(w) == w` (gelesen, nicht ausgefuehrt).
  **Ausstehend nach r1b:** volle `cargo test --release --lib` (erste Kompilierung der neuen Rust-Teile),
  `cargo test --release --no-run`, die Python-Tests, Bitgleich-SHA ohne Knopf (Soll `77821cc6...`), Ende-zu-Ende mit
  beiden Knoepfen, Paritaet Python gegen Rust fuer den Block, dazu (a)-(c) oben. **Gewichtung entschieden (Nutzer
  2026-12-17: *"Ja, zusammen eins"*):** Wurzel und Teilschritte teilen sich das Policy-Gewicht der Wurzel (je
  pol_w/(n+1)), im Wertweg traegt nur die Wurzel, Teilzeilen `value_weights` 0; ohne `value_weights`
  (`MOSAIC_MASK_DICE_PHASE_VALUE`) bricht der Cache-Bau ab. Gebaut in `engine/py/chip_stage_target.py` plus Tests
  (ungetestet, r1b lief; die Kopie im Notizordner ist der Stand davor, massgeblich ist der Baum). Ungeprueft bleibt, ob
  die kopierten Bootstrap-Ziele der Teilzeilen stimmen.
- **PYTHON-TEIL VON S3 GEPARKT (2026-12-17 12:35, Auflage des Koordinators: laufende Laeufe lesen ihre Dateien neu):**
  der Python-Diff (10 Dateien: config.py, train.py, spec_env.py, engine/py/{chip_memory_features, corpus_build,
  corpus_dataset, file_cache_key, neural_net}.py, zwei Tests) liegt als Patch im Notizordner der Sitzungsgruppe
  (`s3_chip_python_20261217_1235.patch`, `git apply --cached --check` gegen HEAD sauber), Kopien der neuen Module
  daneben; die Dateien stehen wieder auf HEAD. Die neuen Module (`chip_policy_target.py`, `chip_stage_features.py`,
  `chip_stage_target.py`, zwei Tests) bleiben untracked im Baum, kein HEAD-Code importiert sie (gegrept). Die
  Rust-Aenderungen bleiben (Ketten laufen auf dem installierten Wheel). Wiedereinspielen und Testen nach r1b und 3f.
  Vorher geladen (Prozessliste und Dateizeiten): der r1b-Hauptprozess (Start 12:06:16) mit S3-Teil 1 in config.py und
  ein r1b-Spawn-Worker (Start 12:34:29, nach den Aenderungen von 12:30:15) mit Teil 2; ebenso `round_block_probe` von
  3f s1 (Start 12:06:15) mit Teil 1. Ohne Knopf sollte sich nichts aendern; belegt wird es per Byte-Vergleich wie bei
  der Chunk-Nachpruefung (3g).
- **RUST-TEIL VON S3 EBENFALLS GEPARKT (2026-12-17 21:04; `engine/` gehoert bis zum Ende ihres Baus der
  Champion-Sitzung):** Diff der 10 Rust-Dateien als `s3_chip_rust_20261217_2104.patch`, Dateiliste
  `s3_rust_files_20261217_2104.txt`, Kopien der neuen Module `chip_policy.rs`, `chip_stage.rs`; die Dateien stehen
  wieder auf HEAD, die beiden neuen `.rs` liegen untracked in `engine/src/` (nicht in `lib.rs` eingehaengt). **Ort
  beider Patches seit der Uebergabe 2026-12-18:** `logs/parked_s3/` im Projektordner (gitignored, Kopie aus dem
  Notizordner). Einspielen erst nach dem Bau der Champion-Sitzung und der Promotion: `git apply --check` gegen den
  dann aktuellen HEAD, danach die Pruefungen der Liste "Ausstehend" oben.
- **(Entwurf, beauftragt und geschrieben, siehe oben)** Eingangsblock "offene Chip-Stufe" (Entwurf: 6 Werte gewaehlte Reihe, 15 Zaehler
  genommene Chip-Arten, 15 Zaehler Chip-Arten der Hand; additiv, eigene Eingangsvariante), damit jeder Teilschritt ein
  bedingtes Ziel bekommt. Ohne ihn bleibt der Prior eine Randverteilung.
- **S3 EINGESPIELT UND GEPRUEFT (2026-12-18, nach Promotion g3-b18s2; Koordinator: "von meiner Seite blockiert nichts
  dein S3").** Beide Patches aus `logs/parked_s3/` gegen HEAD `682bf83b` eingespielt (Python mit `git apply -C2`, ein
  Kontext-Hunk in `test_action_id_mirror.py` hatte sich verschoben; Rust sauber); neue Module aus dem Parkplatz, dabei
  `chip_stage_target.py` und `test_chip_stage_features.py` in der Fassung "zusammen eins"
  (`s3_chip_python_tree_20261217_1333`). Zwei Nachbesserungen: der Rust-Test
  `tiling_cell_action_id_is_bijective_on_rule_conform_placements` setzte das Raumende auf 451 (jetzt: Zell-IDs enden an
  der ersten Chip-ID, Raum endet mit der Abschluss-ID); `chip_policy_prior` als Seiten-Feld in
  `champion_gui_spec.py` (SIDE_FIELDS und GUI_UNWIRED), weil der Waechtertest der Champion-Sitzung es verlangt.
  Pruefungen der Liste "Ausstehend", alle selbst gelaufen auf der HAUPTMASCHINE:
  - `cargo test --release --lib`: 1.055 bestanden, 0 rot, 31 ignoriert (darin `net_parity_hash_matches_champion_fixture`
    gegen die neue Fixture des Champions g3-b18s2 gruen); `cargo test --release --no-run` (examples/benches) gruen, ohne
    Warnung.
  - Python: `unittest discover tools/tests` 1.395 Tests, nach der Nachbesserung alle gruen (5 uebersprungen).
  - Default aus bitgleich: ein `_train_one_epoch`-Durchgang (Mini-Netz aus `test_margin_dist_head`, CPU, 3 Batches,
    fester Seed) auf HEAD-Code (Kopie per `git archive`) und auf dem S3-Baum, SHA-256 der Gewichte beide `ee81dfe3...`
    (NUM_ACTIONS 451, INPUT_SIZE 888); der Agentenwert `77821cc6...` stammt aus einer anderen, nicht ueberlieferten
    Bauform und ist nicht vergleichbar.
  - Ende-zu-Ende mit `MOSAIC_CHIP_POLICY` 1, `MOSAIC_CHIP_STAGE_FEATURES` 1 und `MOSAIC_MASK_DICE_PHASE_VALUE` 1 auf einer
    Ketten-Pruefungsdatei (10 Partien, Cache im Scratch): Breiten 924/467, 2.158 Zeilen = 2.048 ohne Knopf plus 110
    Teilschritt-Zeilen, alle 110 mit Chip-Ziel und Wertgewicht 0, Block "offene Stufe" in 1.770 Zeilen belegt. Ohne
    Knopf auf derselben Datei 888/451, 2.048 Zeilen, kein Chip-Ziel. Paritaet Python gegen Rust fuer den Block: gleiches
    festgenageltes Beispiel auf beiden Seiten (`pinned_vector_for_python_mirror`, `test_pinned_vector_matches_rust_test`, jetzt Fall von `test_mirrors_match_rust`),
    beide gruen.
  - Vergleich (b) "alte Netze spielen unveraendert": statt auf der ZWEITMASCHINE (Entwurf
    `entity_s3_wheel_compare_remote.md`) auf der HAUPTMASCHINE, A und B auf derselben Maschine wie gefordert. Teil A auf
    dem installierten Wheel vom 2026-12-18 00:05 (nach der letzten `engine/src`-Aenderung `c860eb2c`; seit dem D3-Stand
    `6df2384a` aendert sich in `engine/` nur die Paritaets-Fixture), Teil B auf dem S3-Wheel (11:34). Je 10 Partien
    g3-b18s1 (Seed 20261851, nativ) und Tessa v35-b16 (Seed 20261852), 400 Sims, 12 Threads, Root-Noise an. Vorher
    Selbstprobe A gegen A (zweiter Lauf auf dem alten Wheel): REPRODUZIERT. Dann A gegen B mit
    `generator_repro_probe.py`: **REPRODUZIERT, 2.017 bzw. 2.038 Schritte Feld fuer Feld gleich**
    (`evaluations/artifacts/s3_wheel_compare_{g3-b18s1,v35-b16}.json`, Selbstprobe `..._selfcheck_*.json`). Wanduhr je
    Lauf 49-52 s (g3-b18s1) bzw. 91-93 s (Tessa), Manifeste `data/manifest_s3cmp-*`.
  - Anker-Invarianz auf dem S3-Wheel: Drift GRUEN und Konservierung GRUEN, je 1.763 Schritte Feld fuer Feld gleich
    (`evaluations/artifacts/anchor_drift_s3_wheel_20261218.json`, `anchor_conservation_s3_wheel_20261218.json`); die
    Drift meldet nur additive Felder (ignoriert, nicht ROT).
  Damit ist S3 im Hauptpfad: Wheel MIT S3 installiert, alle Knoepfe aus, alte Netze und der Anker spielen
  unveraendert. Vertragshash `a1741081e1b02a96` (NUM_ACTIONS 467; Test
  `contract_hash_matches_pinned_literal`, `engine/src/lib.rs:3691`, in der Suite gruen). Weiter gilt: kein Training, keine
  Arena, `chip_policy_prior` von keinem Spielpfad gelesen; die gefuehrte Suche ist nicht gebaut.

### par.4i-h-8 Durchsicht von aussen: Entscheid und Vorschau trennen, acht ungestellte Fragen (eingetragen 2026-12-18; nichts gebaut, nichts gelaufen)

**Nutzer 2026-12-18** (an eine eigene Sitzung, die diese Prereg ganz gelesen hat, Stand `860ffd8f`): *"gib deine
einschätzung ab wie wir das netz tiling sauber hinbekommen. wie würde ein fachmann die thematik angehen und welche fragen
haben wir bis dato nicht gestellt"*, dann *"schreib deine punkte in die prereg. die andere sitzung kümmert sich dann um
die umsetzung"*. Dieser Abschnitt ist Einschaetzung und Fragenliste, KEIN Ergebnis und kein Verdikt. Bauform, Kennungen,
Schwellen und Reihenfolge legt die Netz-Tiling-Sitzung fest; jeder Lauf nur auf Nutzer-Wort.

**Grenzen der Durchsicht.** Gelesen: diese Prereg ganz; in `PREREG_entity_solver_target_head.md` der Kopf und die
Tabelle par.10 (Zeilen 150-170); in `PREREG_entity_g4_experiment_plan.md` nur Zeile 49 (T6). NICHT gelesen:
`PREREG_round_estimate_leaf_term.md`, `PREREG_play_time_rollouts.md`, `PREREG_entity_attention_architecture.md`,
`PREREG_round_transition_search_sampling.md`. "Nicht gestellt" heisst unten: in den gelesenen Stellen nicht gefunden
(Stichwortsuche in dieser Datei nach Exploration, Temperatur, epsilon, overfit, ueberanpass: leer); die Umsetzung
prueft zuerst, ob eine der Fragen anderswo schon beantwortet ist.

**1. Zwei Probleme unter einem Namen.**
- **Tiling-ENTSCHEID** (wer legt Steine, Chips, Abschluss): traegt S0 seit 2026-12-01, und der Spielraum dort ist klein.
  S0 gegen Loeser +0,94 Punkte Margin je Partie (Block-SE 0,87; 200 Paare, par.10.21). Volle Aufzaehlung in Runde 5
  gegen den Bestand +0,200 Punkte Endstand je Partie (n 25.000 Partien, par.4i-f Schritt 1). Gleicher Abschluss mit
  gegen ohne Loeser-Eingaben 0,720 gegen 0,765 bei zwei Seeds mit Loeser (n 2.000 Tiling-Beginne R1-R4, Einheit Anteil
  der Stellungen, par.4i-h-1); Ketten-Pruefung V +7,6 / +6,9 pp auf Modul-Stellungen (n 1.000 je Seed, par.4i-h-5).
  Eine Tiling-Policy als SPIELER (S1, S2, S3) braucht dieser Teil nicht.
- **Tiling-VORSCHAU im Drafting-Wert:** das ist die offene Luecke. Ohne die 92 Werte -6,65 (g3-b14 gegen g3-b01),
  -7,74 mit S0 und -5,23 mit ST (g3-b20 gegen g3-b18), -8,44 (D3-Modul gegen g3-b18); je 80 Bloecke zu 5 Paaren, Einheit
  Punkte Margin je Partie (par.4i-f, par.4i-h-3, par.4i-h-5). Alle gemessenen und registrierten Arme setzen am AUSGANG
  des Netzes oder an der Suche an (gemessen: Destillation, DAgger, Loeser-Kopf, D3-Modul, Budget H1, ST; registriert: H2,
  V, V-jetzt), keiner an der Frage, ob das Netz die Vorschau aus seinem Eingang ueberhaupt bilden kann.

**2. These (HERLEITUNG, nicht gemessen): ein Darstellungsproblem, kein Lern- und kein Budgetproblem.** Die Projektion
verknuepft Musterreihen mit Brettzellen, und dafuer hat das Netz keinen Ort:
- Die Zell-Token sehen keine Musterreihen. `state_to_planes_direct` (`engine/src/features.rs:2001-2083`, gelesen
  2026-12-18) schreibt je Brett 16 Kanaele aus dem `DomeGrid` (das nur `dome_slots` traegt, `engine/src/board.rs:83-86`),
  dazu Geometrie-Masken (Kanaele 32-75), Erreichbarkeit (76) und Spezialfeld (77/78). Die Musterreihen stehen nur im
  Flachvektor (`features.rs:1359`, `1520`).
- Der Token-Rumpf ist klein: lineare Einbettung je Zelle, Positions-Einbettung, `entity_layers` Bloecke
  (`engine/py/neural_net.py:2558-2588`, Standard d_model 48, 2 Schichten, 4 Koepfe, Zeile 2601); 43.584 Parameter
  (par.4i-h-4 Punkt 3b, nicht selbst gezaehlt). Token-Ausgang und Flach-Zweig treffen sich erst in der Fusion
  (`engine/py/entity_towers_net.py:227-243`, `base_width = 36 * d_model + hidden_size`, danach Linear, BN, ReLU, Linear).
  Reihe mal Zelle kann also erst in einer MLP nach dem Rumpf entstehen.
- Dazu passt, dass die Vorschau trotz exakter Labels nie sauber gelernt wurde: Loeser-Kopf Val-BCE der Feldvorschau
  0,120 (Epoche 2) und 0,100 (Epoche 4) gegen 0,206 konstant, Val-R2 der Rundenpunkte 0,736 und 0,795 (Seed 1,
  n 197.992 Val-Zeilen, `PREREG_entity_solver_target_head.md` par.10); D3-Modul Projektions-Korrelation 0,45 nach drei
  Epochen; die Zellform des Moduls 0,46 schon nach 5 Prozent einer Epoche gegen 0,29 flach (n 5.000 Val-Zeilen,
  par.4i-h-5). Die Zellform ist die einzige Bauform mit Token, und sie lief nie laenger als den Smoke.
- Gegenlesarten, nicht ausgeschlossen: zu wenig Training fuer diese Teilrechnung (F1), Warmstart-Erbe (F7).
- Warnung aus D3, die fuer jede Abhilfe gilt: 7 Prozent abweichende Zuege reichten fuer -8,44; "besser getroffen" hat
  sich nie in Zuege uebersetzt (msenorm, cells; par.4i-h-5). Eine Vorschau hilft erst, wenn sie fast exakt ist.

**3. Vorgehen (Vorschlag zur Reihenfolge).**
- **Schritt A, Obergrenze der Lernbarkeit, rein ueberwacht, ohne Arena, nur GPU (F1).** Der Loeser liefert unbegrenzt
  exakte Labels, die 92 Spalten liegen im Cache (`data/.cache_g3_52k_chip1.h5`, par.4i-h-5). Frage: trifft IRGENDEIN Netz
  die 92 Werte aus dem loeserfreien Eingang fast exakt? Stufen: (a) Ueberanpassung auf rund 1.000 Zeilen als
  Funktionsprobe (geht der Trainingsverlust nicht gegen null, fehlt Information im Eingang oder es liegt ein Fehler vor);
  (b) Zellform (`cells=1` in `engine/py/tiling_module.py`) ueber volle Epochen statt 5 Prozent, als Lernkurve je Epoche;
  (c) Zellform mit Reihen-Information auf den Token (F2). Bausteine vorhanden: `tiling_module.py` (Gewichte `w_effect`,
  `w_mse` in `SPEC_DEFAULTS`, Zeile 98; ob Stufe 1 mit `w_effect` 0 und ohne Basisnetz laeuft, ist UNGEPRUEFT),
  Treue-Sonde `tools/probes/tiling_module_fidelity.py`. Kennzahlen: Anteil exakt getroffener Projektionen je Brett
  (alle 45 Werte der eigenen Seite richtig, Grundmenge Val-Zeilen), BCE gegen die Bezuege 0,206 / 0,100, R2 der
  Rundenpunkte gegen 0,795; getrennt nach Runde und nach Zahl der vollen Musterreihen. Schwellen fuer "fast exakt" vor
  dem Lauf als Zahlen.
- **Schritt A: Schwellen und Bauform, festgelegt VOR dem Lauf (Netz-Tiling-Sitzung 2026-12-18, Nutzer: *"ja, schritt a
  starten"*).** Eigene Sonde `tools/probes/solver_value_learnability.py` (rein ueberwacht, kein Basisnetz, kein
  Wirkungsverlust, keine Arena; liest den 920er-Cache, Eingang die 828 loeserfreien Spalten plus Planes, Ziel die 92
  Loeser-Spalten; Val-Teilung wie `train.py` auf diesem Cache). Kennzahlen auf Val-Zeilen, Einheit Zeile: (1) Anteil
  Zeilen mit EXAKT getroffener eigener Projektion (alle 45 Werte der Seite am Zug richtig nach Schwelle 0,5), (2) BCE
  der 90 Projektionswerte, (3) R2 von `estimated_score` je Spieler; je Runde aufgeschluesselt, soweit die Runde aus dem
  Eingang lesbar ist. Schwellen fuer "fast exakt" (HERLEITUNG aus D3: 7 % abweichende Zuege reichten fuer -8,44,
  par.4i-h-5; darum muss die Vorschau deutlich genauer sein als jede bisherige): exakte eigene Projektion >= 90 % der
  Val-Zeilen UND BCE <= 0,02 (Bezug bisher bestes 0,100) UND R2 `estimated_score` >= 0,98 (Bezug 0,795). Alle drei
  erreicht = lernbar; exakte Projektion unter 50 % nach dem Ende der Lernkurve = in dieser Bauform nicht lernbar;
  dazwischen = unentschieden, Stufe (c) entscheidet. Stufe (a) Funktionsprobe: auf 1.000 Trainingszeilen muss die
  exakte Projektion auf DENSELBEN Zeilen >= 99 % erreichen, sonst fehlt Information im Eingang oder es liegt ein
  Fehler vor (dann anhalten, nicht weiter zu (b)). Stufe (b): MLP (Bauform D3 Stufe 1) und Zellform (`cells=1`) je
  bis die Val-Kennzahl (1) zwei Epochen nicht mehr steigt, hoechstens 10 Epochen. Stufe (c) braucht einen Bau
  (F2) und kommt erst nach (b).
- **Schritt A ERGEBNIS (2026-12-18): UNENTSCHIEDEN nach der Regel, aber die Darstellungs-These traegt: die ZELLFORM
  lernt die Projektion fast exakt, das flache MLP nicht.** Sonde `tools/probes/solver_value_learnability.py` (Commit
  `bb2b238a`), Train 9.820.780 Zeilen aus `data/.cache_g3_52k_chip1.h5`, Val 197.992 Zeilen (`data/.cache_e2ee562e0f4b.h5`,
  dateiweise Teilung wie `train.py`, 100 Val-Dateien; dass es genau die 100 Dateien des Val-Pools sind, ist aus den
  Dateizahlen erschlossen, nicht dateiweise geprueft), Adam 1e-3, Batch 1.024, BCE auf die 90 Projektionswerte plus
  `w_mse` 1,0 mal MSE auf `estimated_score` (Setzung), GPU. Einheit Val-Zeile, Kennzahl (1) exakt getroffene eigene
  Projektion (45 Werte), Null-Basis 21,5 %:

  | Bauform | Parameter | Epochen (beste) | exakt eigene | BCE 90 | R2 `estimated_score` eigen | Wanduhr |
  | --- | --- | --- | --- | --- | --- | --- |
  | Zellform `cells=1` | 127.814 | 10 (8, Geduld) | **90,6 %** | **0,0090** | 0,910 | 2.446,8 s |
  | MLP (D3 Stufe 1) | 734.300 | 10 (10, Deckel) | 75,4 % | 0,0254 | 0,581 (schwankt 0,53-0,82) | 429,2 s |

  Je Runde (Zellform, beste Epoche): R1 99,2 % / R2 88,2 % / R3 88,7 % / R4 89,5 % / R5 88,5 % (n 35.564 / 42.845 / 43.747
  / 42.413 / 33.423); MLP R1 97,8 % fallend auf R5 62,6 %. Schwellen: Zellform erfuellt exakt >= 90 % und BCE <= 0,02,
  verfehlt R2 >= 0,98; also "unentschieden". Das MLP stieg beim Deckel noch (Epoche 9 -> 10 +1,0 pp), sein Ende ist nicht
  erreicht. Bezug: bisher bestes BCE 0,100 (Loeser-Kopf), die Zellform liegt eine Groessenordnung darunter, mit einem
  Sechstel der Parameter des MLP. Laufzeiten GEBREMST nicht gemeldet (CPU frei bis auf Lesen; GPU allein).
  **Regelbruch offengelegt:** Funktionsprobe (a) auf 1.000 Zeilen, 500 Epochen: MLP 98,9 %, Zellform 78,7 %, beide unter
  der registrierten 99-%-Marke; registriert war "anhalten, nicht weiter zu (b)". Die Kette pruefte das Ergebnis nicht,
  (b) lief trotzdem. Lesart (HERLEITUNG): die Probe war zu kurz (500 Epochen zu 1 Batch-Zehntel = rund 5.000 Schritte
  gegen rund 96.000 je 10 Epochen der Lernkurve), denn die Zellform trifft auf UNGESEHENEN Val-Zeilen mehr (90,6 %) als
  auf ihren 1.000 Trainingszeilen; fehlende Information im Eingang ist damit nicht die Erklaerung. Die Probe zaehlt
  darum nicht als bestanden, sondern als falsch bemessen.
  Folgerung (HERLEITUNG): die Vorschau ist aus dem loeserfreien Eingang lernbar, WENN das Netz Zell-Token mit allen
  Planes-Kanaelen sieht; das flache MLP kommt nicht hin. Offen fuer das Verdikt: (i) R2 von `estimated_score` (0,91):
  das Gewicht `w_mse` ist eine Setzung auf der Skala Punkte/100 (MSE rund 0,0016), der Engpass kann am Gewicht liegen,
  nicht an der Darstellung; Wiederholung der Zellform mit standardisiertem Ziel (Division durch die Standardabweichung
  der Train-Zeilen, kein Handwert) als Folgelauf; (ii) Stufe (c) (Reihen-Information auf den Token, F2) wie registriert.
  Rueckwirkung auf Schritt B: die Linie braucht KEINE Suche fuer die Vorschau, wenn eine Zellform-Vorschau im Netz
  sitzt; ob 90 % exakt in Zuege uebersetzen, ist die offene D3-Warnung (7 % abweichende Zuege, -8,44).
- **Schritt A, Folgelauf (i) ERGEBNIS (2026-12-18, Nutzer: *"Ja, wiederholen"*): weiter UNENTSCHIEDEN; das Gewicht
  verschiebt nur den Tausch zwischen Projektion und Punkteziel, beide Kurven steigen am Deckel noch.** Zellform wie oben,
  aber `--w-mse-from-var` (Commit `4596550b`): w_mse = 1 / Varianz von `estimated_score` ueber alle 9.820.780
  Train-Zeilen (Varianz 0,00449 / 0,00503, Mittel) = 209,97 statt der Setzung 1,0; Artefakt
  `evaluations/artifacts/solver_value_learnability_curve_cells_wvar.json`, Wanduhr 2.440,9 s, GPU. Val 197.992 Zeilen:

  | Lauf | beste Epoche | exakt eigene | BCE 90 | R2 eigen / Gegner |
  | --- | --- | --- | --- | --- |
  | w_mse 1,0 (oben) | 8 von 10 (Geduld) | 90,6 % | 0,0090 | 0,910 / 0,911 |
  | w_mse aus Varianz | 10 von 10 (Deckel) | 83,4 % | 0,0138 | 0,955 / 0,966 |

  Epoche 9 -> 10: exakt +3,0 pp, R2 +0,006 / +0,002, beide noch steigend. Je Runde (Epoche 10): R1 96,3 %, R2-R5 79,6-81,7 %;
  R2 eigen 0,916-0,950. Lesart (HERLEITUNG): die Zellform mit 127.814 Parametern teilt ihre Kapazitaet zwischen den
  beiden Zielen; keiner der zwei Laeufe ist am Ende seiner Lernkurve fuer BEIDE Kennzahlen. Ob beide Schwellen zugleich
  erreichbar sind, entscheidet ein laengerer Lauf (Deckel hoeher) oder eine groessere Zellform; Stufe (c) bleibt
  registriert. Kein Verdikt "nicht lernbar": die 50-%-Grenze liegt weit unter beiden Laeufen.
  **Folgelauf (ii), registriert VOR dem Lauf (Nutzer 2026-12-18: *"Länger trainieren"*):** Zellform wie (i) mit
  `--w-mse-from-var`, Deckel 20 statt 10 Epochen, Geduld 2 wie registriert, sonst gleich; Schwellen unveraendert.
  Erreicht die beste Epoche alle drei Schwellen = lernbar; sonst gilt das Ende der Lernkurve (Geduld oder Deckel).
  Artefakt `solver_value_learnability_curve_cells_wvar20.json`.
  **ERGEBNIS (ii) (2026-12-18): UNENTSCHIEDEN am Ende der Lernkurve; die Kurve flacht ab, beide Schwellen zugleich
  erreicht die Zellform in dieser Groesse nicht.** Wanduhr 4.941,3 s, GPU; Epochen 1-10 zahlengleich mit Lauf (i) (gleicher
  Seed, Beleg der Reproduzierbarkeit). Val 197.992 Zeilen, beste Epoche 20 (Deckel): exakt eigene 86,6 %, BCE 0,0114,
  R2 eigen / Gegner 0,968 / 0,972. Zuwachs Epoche 13 -> 20: exakt +1,2 pp, R2 +0,005 (Epoche 10 -> 13: +1,9 pp / +0,008).
  Je Runde (Epoche 20): R1 98,4 %, R2-R5 83,2-84,4 %; R2 eigen 0,943-0,970.
  **Verdikt Schritt A:** nicht "fast exakt" (kein Lauf erfuellt exakt >= 90 % UND R2 >= 0,98 zugleich), nicht "nicht
  lernbar" (alle weit ueber 50 %). Nach der Regel entscheidet Stufe (c) (Reihen-Information auf den Token, braucht F2
  und Nutzer-Wort). Lesart (HERLEITUNG): die Information ist im Eingang (90,6 % in (b), 86,6 % / R2 0,97 hier, alles
  auf ungesehenen Zeilen); die Zellform mit 127.814 Parametern tauscht zwischen den beiden Zielen; offen ist, ob die
  Grenze an der fehlenden Reihen-Information (Stufe c) oder an der Groesse liegt.
- **Stufe (c), registriert VOR dem Lauf (2026-12-18; Nutzer zu F2: *"Ja, Stufe (c) bauen"*, Reihen-Info auf den Token
  ist damit KEINE Kruecke).** Bau in der Sonde (`--row-info`, Funktion `row_info_planes`), kein Engine-Eingang, kein
  Cache-Schluessel: 16 zusaetzliche Kanaele je Zelle, je Spieler 8: Fuellstand der speisenden Musterreihe, "voll",
  Farbe 5-fach, "Farbe passt auf offenes Feld" (`dome.rs::accepts`: Slot da, nicht gefuellt, nicht gesperrt, WILD
  oder NORMAL mit geforderter Farbe = Reihenfarbe; Vollstaendigkeit und Reihenfolge-Sperre NICHT eingerechnet).
  Zuordnung Musterreihe r -> Brettzeile r (`round_end.rs:689-691`, `validate_tiling_action` Zeilen 164-165). Alle
  Quellen sind loeserfreie Eingaben (Flachspalten der Musterreihen, Planes-Kanaele 0-31), die Stufe fuegt also keine
  Information hinzu, sie legt sie auf die Token. Geprueft auf 4.000 Cache-Zeilen: Fuellstand mal (r+1) ganzzahlig in
  allen 6 Reihen beider Spieler (Kapazitaet r+1, Spalten richtig), Farbe genau dann gesetzt, wenn gefuellt; Tests
  `RowInfoTests`. Parameter 128.838 (+1.024). Lauf: wie Folgelauf (ii) (Zellform, `--w-mse-from-var`, Deckel 20,
  Geduld 2, Seed 1), einziger Unterschied `--row-info`; Artefakt `solver_value_learnability_curve_cells_rowinfo.json`.
  Lesung: Schwellen wie oben (lernbar / unentschieden / nicht lernbar); dazu der Unterschied zu (ii) je Epoche. Hebt
  (c) die beste Epoche auf exakt >= 90 % UND R2 >= 0,98, ist die Vorschau lernbar, und F2 ist der Ort; bleibt (c) bei
  (ii), liegt die Grenze nicht an der Reihen-Information. Vorbehalt: die Labels tragen den Fehler aus par.4i-h-10
  (veraltete Reihen-Sperre, 11,3 % der Drafting-Zustaende mit falscher eigener Projektion); der Sperrstand liegt im
  loeserfreien Eingang (Flachspalten 791-792, P.14), der Fehler ist also eine lernbare Regel, kein unsichtbares
  Rauschen. Er bleibt in (ii) und (c) gleich und kuerzt sich im Vergleich weg.
  **ERGEBNIS Stufe (c) (2026-12-18): die Reihen-Information traegt, F2 ist der Ort; die Schwellen sind bis auf R2 der
  Gegnerseite erreicht (0,9789 gegen 0,98), formal also UNENTSCHIEDEN.** Artefakt
  `solver_value_learnability_curve_cells_rowinfo.json`, Wanduhr 2.691,6 s, GPU; Abbruch durch Geduld nach 10 Epochen.
  Val 197.992 Zeilen, beste Epoche 8: exakt eigene **92,5 %**, BCE **0,0070**, R2 eigen / Gegner **0,9801 / 0,9789**.
  Gegen (ii) je Epoche, gleicher Seed: exakt +44,8 pp (Epoche 1) bis +8,5 pp (Epoche 10), in Epoche 8 +12,9 pp; R2 eigen
  +0,025 bis +0,098. (c) erreicht nach 4 Epochen (90,4 %), was (ii) in 20 nicht erreichte (86,6 %). Je Runde (Epoche
  8): R1 99,6 %, R2 91,6 %, R3 91,4 %, R4 90,6 %, R5 90,1 % (n wie oben); R2 eigen 0,967-0,985. Epoche 10: R2 0,9797 /
  0,9826, exakt 92,0 %.
  **Verdikt:** nach der Regel (alle drei Schwellen in derselben besten Epoche) unentschieden, Abstand 0,0011 in R2 der
  Gegnerseite; exakt und BCE klar erfuellt. Stufe (c) war die letzte registrierte Stufe; ob der Abstand als "lernbar"
  gilt, entscheidet der Nutzer (keine nachtraegliche Schwellenaenderung). Lesart (HERLEITUNG): die Vorschau ist aus dem
  loeserfreien Eingang in einem Vorwaertspass fast exakt lernbar, wenn die Musterreihen auf den Zell-Token liegen;
  ohne diese Verknuepfung bleibt die Zellform bei 87 %. Folge fuer Schritt B: der lernbare Zweig (Eingang bzw. Bauform
  des Linien-Netzes aendern, F2) ist der naechste Kandidat; ob 92,5 % exakt in Zuege uebersetzen, ist offen
  (D3-Warnung: 7 % abweichende Zuege kosteten -8,44).
  **Nutzer-Entscheid 2026-12-18:** *"Ja, als lernbar werten"*. Schritt A ist damit ENTSCHIEDEN: lernbar (92,5 % exakt,
  BCE 0,0070, R2 0,980 / 0,979; der Abstand 0,0011 in R2 der Gegnerseite ist vom Nutzer als erfuellt gewertet, die
  registrierte Schwelle selbst bleibt 0,98). Schritt B folgt dem Zweig "lernbar": Eingang bzw. Bauform des
  Linien-Netzes aendern (F2: Musterreihen auf den Zell-Token), als Kaltstart-Ast; Bau und Laeufe auf Nutzer-Wort.
- **Schritt B, Plan (registriert 2026-12-18 VOR Bau und Lauf; Nutzer: *"Ja, Schritt B planen"*; gebaut ist nichts).**
  Frage: holt ein Netz OHNE Loeser-Eingaben, dessen Zell-Token die Musterreihen tragen, den Rueckstand gegen das Netz
  MIT Loeser-Eingaben auf? Bezug ist g3-b20 (Rezeptklasse b20: wie g3-b18, einziger Unterschied ohne Loeser-Eingaben,
  `tools/chains/entity_g3_b20.ps1` Zeilen 4-13), dessen Arenen gegen g3-b18 unter ST@400 vorliegen: t91 -5,55, t92
  -4,90 Punkte Margin je Partie (Tabelle bei H2 oben).
  (1) **Bauform, im Netz statt im Merkmalsbau.** `MosaicEntityNet` bekommt eine feste Schicht ohne Parameter vor dem
  Zell-Trunk: sie rechnet aus `x_flat` und `x_planes` die 16 Kanaele von `row_info_planes` (Sonde
  `tools/probes/solver_value_learnability.py`, Stufe (c)) und haengt sie an die Planes; `conv.embed` hat dann C+16
  Eingaenge. Geprueft am Code: die Zell-Token entstehen allein aus den Planes (`EntityCellTrunk`, `neural_net.py`
  Zeilen 2558-2591), der Netz-Eingang bleibt also `PlanesPlusFlat`; Merkmalsbau, Cache, Cache-Schluessel,
  `INPUT_SIZE`, `NUM_PLANES_CHANNELS`, `NUM_ACTIONS` und Vertragshash bleiben unveraendert (HERLEITUNG aus dem Bau
  im Netz, beim Bau zu belegen). Spaltenlage der Musterreihen je Breite: voller Vektor ab 91 / 143, loeserfreier
  Vektor ab 90 / 141 (Loeser-Spalten 89 und 141 fallen davor weg; beim Bau gegen `free_indices` pruefen). Ein
  Marker-Puffer im state_dict macht den Checkpoint selbstbeschreibend (Muster `TOWERS_MARKER_KEY`); Knopf
  `--entity-row-info` in train.py, Logik in einem eigenen Baustein `engine/py/entity_row_info.py` (CLAUDE.md
  "Ausfuehrungsdateien wachsen nicht mit jedem Arm").
  (2) **Pfade.** ONNX: die Schicht exportiert als Gather/Mul/Summe; Paritaet Torch gegen ONNX auf 1.000 Cache-Zeilen.
  Nativ: die Arenen laufen mit `MOSAIC_ENTITY_NATIVE` 1 (`tools/chains/entity_g3_b20_arena.ps1` Zeile 84), also
  Nachbau in `engine/src/entity_infer.rs` (Einbettung liest die Kanalzahl aus `conv.embed`, Zeile 1860), erkannt am
  Marker; Paritaet nativ gegen Torch auf denselben Zeilen (Toleranz wie die bestehende Paritaets-Fixture). Ohne
  Marker laeuft jeder Pfad bitgleich wie heute (Bestandsnetze: Wheel-Vergleich g3-b20s1 ST, gleiche Seeds, Zug fuer
  Zug; Anker-Invarianz nach Wheel-Bau).
  (3) **Warmstart.** Wie b20 aus g2-b87sN mit `slice`; die 16 neuen Spalten von `conv.embed.weight` starten mit 0, das
  Netz ist beim Laden funktionsgleich zum Warmstart ohne Knopf (Test: gleiche Ausgaben auf 100 Zeilen). Default aus =
  bitgleich: SHA-256 der Gewichte nach einer Epoche mit festem Seed, ohne Knopf vorher/nachher.
  (4) **Arm g3-b30sN** (N = 1, 2; Kennung ueber den Baum gegrept, frei): Klasse b20 plus `--entity-row-info`, sonst
  identisch (Fenster, Cache, Epochen, Epochenwahl). Kosten: wie g3-b20, 7.259 s und 11.083 s je Seed (GEBREMST,
  `g3_b20_chain_laufzeit.json`), GPU.
  (5) **Arena.** Je Seed g3-b30sN mit ST gegen g3-b18sN, 200 Paare, Seeds 20261433 / 20261434, sonst wie t91/t92
  (`entity_g3_b20_arena.ps1 -ST`, neuer Praefix), Tags t104 / t105 (frei, gegrept); gepaart je Block gegen t91 / t92
  (`tools/probes/paired_reference_arena_summary.py`), dazu die sechs Kennzahlen und Netto je Runde. Vorher ein
  Kostentor wie bei H2 (`entity_st_cost_gate.ps1`, 20 Partien je Arm, exklusiv).
  (6) **Lesung.** Gewinn = gepaart gepoolt (80 Bloecke) mindestens +2,0 UND z >= 2: die Reihen-Info traegt im Spiel.
  Schliesst g3-b30 zusaetzlich den Rueckstand (Margin gegen g3-b18 gepoolt nicht unter -1,0, Schwelle Setzung, vor
  dem Lauf festgelegt), ist der Weg zur Linie ohne Loeser offen: Nutzer-Entscheid ueber den g4-Erzeuger (par.4i-g)
  mit Reihen-Info. Kein Gewinn: die Lernbarkeit aus Schritt A uebersetzt sich nicht in Zuege (D3-Warnung), dann
  bleibt die Suchform (V, par.4i-h-9).
  (7) **Vorbehalt Labels.** Die Korpora tragen den Loeser-Fehler aus par.4i-h-10 in den Loeser-EINGABEN; g3-b30 und
  g3-b20 sehen diese nicht, g3-b18 schon (auf seine Art beide Seiten gleich). Die Policy- und Wertziele sind davon
  nur ueber das Spiel des Erzeugers beruehrt. Kein Grund zu warten (HERLEITUNG).
  Reihenfolge, je auf Nutzer-Wort: Bau (1)-(3) mit Paritaeten, Wheel-Bau und Anker; Training (4); Kostentor; Arena (5).
  **BAU (2026-12-18, Nutzer: *"Ja, bauen"*): Punkte (1)-(3) GEBAUT UND GEPRUEFT.** Baustein `engine/py/entity_row_info.py`
  (Spaltenlage aus `SOLVER_INPUT_INDICES` abgeleitet, voll 91/143, loeserfrei 90/141; `RowInfoLayer`, Warmstart,
  Vorab-Pruefung), `EntityCellTrunk(row_info_width)` und `MosaicEntityNet(entity_row_info)` mit Marker-Puffer, Knopf
  `--entity-row-info` in `train.py` (+20/-3 Zeilen, ueber dem Richtwert 15; die Logik liegt im Baustein), Tuerme lehnen
  ab, Rezeptklasse b30 (gegen b20 einziger Unterschied `entity_row_info` true, per Skript verglichen), ONNX-Kennung
  `mosaic.entity_row_info`=v1, nativer Spiegel `engine/src/entity_row_info.rs` und Erkennung in `entity_infer.rs` ueber
  die Kennung (unbekannter Wert, Tuerme, Tiling-Modul = Ladefehler; ohne Kennung unveraendert). Reskalierung: Flach-
  spalten der Musterreihen und Brettkanaele 0-31 werden nicht reskaliert (nur Planes 77/78 und Buchungsspalten), die
  Rechnung liest roh und skaliert gleich (Agenten-Befund mit Fundstellen, am Diff nachvollzogen). Belege, selbst
  nachgerechnet: Paritaet auf 1.000 Zeilen aus `data/.cache_g3_52k_chip1_nosolver.h5`, Zufallsnetz in b30-Bauform
  (16 Reihen-Spalten ungleich 0), groesste Abweichung Torch gegen ONNX Runtime policy 1,6e-7, value 2,4e-7,
  margin_logits 1,0e-4; Torch gegen nativ policy 2,8e-7, value 6,0e-7, points 1,7e-7 (`tools/probes/
  entity_row_info_parity.py`). Bestand: Wheel-Vergleich g3-b20s1 mit ST, Seed 20261861, nativer Pfad, gegen den
  Referenzlauf vor dem Bau REPRODUZIERT (1.205 Schritte, 6 Partien, `ri_wheel_compare_st_g3-b20s1.json`; ein erster
  Vergleich ohne `MOSAIC_ENTITY_NATIVE` wich ab, weil die Referenz nativ lief, einziger Manifest-Unterschied);
  Anker-Drift und -Konservierung GRUEN (`anchor_drift_ri_wheel_20261218.json`, `anchor_conservation_ri_wheel_20261218
  .json`). Tests: cargo --lib 1.063 bestanden, 0 rot, 32 ignoriert, `--no-run` gruen; Python 1.428, 0 rot, 5
  uebersprungen. Warmstart-Gleichheit und Default-aus nur als Tests auf Mini-Netzen belegt (Schwelle 1e-5; SHA-256
  nach einem Trainingsdurchgang auf 2 Batches HEAD gegen Arbeitsbaum gleich); ein Epochenlauf auf echtem Cache fehlt
  (UNGEPRUEFT), der Warmstart aus g2-b87 zeigt sich beim Trainingsstart (Meldung der Spaltenerweiterung).
  **TRAINING g3-b30 gestartet (2026-12-18 20:36, Nutzer: *"Ja, g3-b30 trainieren"*):** `tools/chains/entity_g3_b20.ps1
  -Cell b30` (Kette um den Parameter erweitert, Commit `4aa41726`), Status `logs/g3_b30.status`. Warmstart-Meldung
  gelesen: `conv.embed.weight` 79 -> 95, 16 Spalten mit 0. **Befund am Rande:** `flat_branch.0.weight` startet FRISCH
  ("Shape-Mismatch"): g2-b87s1 hat Flachbreite 890, das loeserfreie Netz 828; der `slice`-Zweig in `train.py` (Zeilen
  2227-2229) greift nur bei Differenz genau 92 (890 - 92 = 798). Derselbe Pfad gilt fuer g3-b20 (gleicher Checkpoint,
  gleiche Breiten, Code dort nicht geaendert; HERLEITUNG, b20-Log nicht erhalten). Die Beschreibung "Warmstart slice"
  in der Kette und oben trifft also fuer die Flach-Eingangsschicht nicht zu; der Vergleich b30 gegen b20 bleibt gleich
  gebaut.
  **Kostentor und Arena, festgelegt VOR dem Lauf (Nutzer 2026-12-18: *"fahre selbststaendig fort"*):** Kostentor =
  `entity_st_cost_gate.ps1 -Seed 1 -Pairs 10` zweimal, `-Model` g3-b20s1 (`-Variant b20`) und g3-b30s1 (`-Variant b30`),
  jeweils mit der ST-Spec von t91 (`evaluations/artifacts/g3_b20st_specs/p2_g3-b20s1.spec.json` bzw. der b30-Kopie),
  exklusiv nach dem Training; Kennzahl Wanduhr je Partie des st-Laufs b30 gegen b20 (Mehrkosten der Reihen-Info, keine
  Schwelle, nur berichtet). Arena: `entity_g3_b20_arena.ps1 -Seed N -ST -RowInfo` (Kette erweitert), Tags t104/t105,
  Arena-Seeds 20261433/34, danach `paired_reference_arena_summary.py` gegen t91/t92 mit der Leseregel aus (6).
  **Halt und Fortsetzung (2026-12-18 22:53):** die Kette hielt bei g3-b30s1 im Schritt Paritaet. Grund war die
  Sonde, nicht das Netz: `tools/probes/entity_native_margin_parity.py` exportiert selbst und schrieb die Kennung
  `mosaic.entity_row_info` nicht mit, Rust lud darum 79 statt 95 Eingangskanaele (Bau-Luecke aus Schritt B, behoben).
  Wiederholt: BESTANDEN, 600 Zustaende, max. Abweichung 8,0e-5 (Policy-Logit), Toleranz 1e-3
  (`entity_native_margin_parity_g3-b30s1.json`). Spec s1 von Hand kopiert, Seed 2 ueber `-Seed 2` neu gestartet; die
  Epochenwahl von s1 liegt in `g3_b30_epoch_choice_seed1.json` (die Kette ueberschreibt nichts).
  **Training fertig (2026-12-19 01:10):** beide Seeds, Paritaet s2 BESTANDEN (max. Abweichung 6,9e-5), Kette Seed 2
  8.052 s Wanduhr (`g3_b30_chain_laufzeit.json`; Seed 1 ohne Kettenartefakt, Schritte in den Manifesten).
  **KOSTENTOR (exklusiv, 2026-12-19 01:12-01:24, keine Nebenlast):** je Lauf 10 Paare = 20 Partien, 400 Sims, 14
  Threads, Seed 1, Einheit Wanduhr je Partie beider Seiten zusammen. Kennzahl (vor dem Lauf festgelegt) st-Lauf b30
  gegen b20: 9,567 gegen 9,408 s, also +1,7 % (`st_cost_gate_s1_b30.json`, `st_cost_gate_s1_b20.json`). Zum Vergleich
  die Basis-Laeufe ohne ST: 8,757 gegen 7,636 s (+14,7 %); die beiden Paare streuen also weiter auseinander als die
  Kennzahl, bei n 20 ist die Mehrkosten-Aussage nur "kein grosser Aufschlag" (keine Schwelle, nur berichtet). Die
  Tabelle `docs/measured_runtimes.md` bekommt die Zahl erst mit der Arena-Wanduhr. Nachtrag zur Festlegung oben: die
  ST-Spec von t91 ist nicht als Datei uebergeben worden, `entity_st_cost_gate.ps1` baut die ST-Variante selbst aus der
  Basis-Spec (gleiche Wirkung, Wortlaut "mit der ST-Spec von t91" ungenau).
  **ARENA t104/t105 (2026-12-19), Leseregel (6): DIE REIHEN-INFO TRAEGT, UND g3-b30 SCHLIESST DEN RUECKSTAND.**
  Grundmenge je Seed 200 Paare = 400 Partien, 40 Bloecke a 5 Paare, 400 Sims beide Seiten, ST, nativer Pfad
  (`MOSAIC_ENTITY_NATIVE` 1), Einheit Margin B minus A in Punkten je Partie, gepaart je Block gegen t91/t92
  (`tools/probes/paired_reference_arena_summary.py`, Ergebnis `g3_b30_vs_b20_paired_t104_t105.json`).
  | Seed | b30 gegen b18 | b20 gegen b18 (t91/t92) | gepaart b30 minus b20 |
  | --- | --- | --- | --- |
  | 1 (t104) | +5,96 (SE 0,76, z 7,8; Siege 251 / 400) | -5,55 | +11,52 (SE 1,31, z 8,8) |
  | 2 (t105) | +3,52 (SE 1,01, z 3,5; Siege 237 / 400) | -4,90 | +8,42 (SE 1,35, z 6,3) |
  | gepoolt, 80 Bloecke | +4,74 (SE 0,64, z 7,4) | | **+9,97 (SE 0,95, z 10,5)** |
  Lesung (6), Teil 1: +9,97 >= +2,0 und z >= 2, die Reihen-Info traegt im Spiel. Teil 2: g3-b30 gegen g3-b18 gepoolt
  +4,74, also nicht unter -1,0, sondern klar UEBER dem Lehrer mit Loeser-Eingaben: der Weg zur Linie ohne Loeser ist
  offen (Nutzer-Entscheid g4-Erzeuger, par.4i-g; die Wahl "g3-b30, wenn es so bleibt" in
  `PREREG_entity_g4_experiment_plan.md` par.11d ist damit erfuellt). b30-b18 selbst nachgerechnet aus
  `per_pair_scores` der beiden `..._fixed200.json` (Blockmittel = Summe B minus A ueber 5 Paare / 10 Partien).
  Netto je Runde, b30 minus b20 (B minus A, Punkte je Partie), Seed 1 / Seed 2: R1 +0,07 / +0,12, R2 +1,26 / +1,36,
  R3 +3,34 / +2,04, R4 +2,16 / +1,76, R5 +1,49 / +1,63. Der Gewinn liegt in R2-R5, R1 traegt nichts (passt dazu, dass
  die Reihen-Info die Projektion der Musterreihen ersetzt, die erst ab gefuellten Reihen zaehlt; HERLEITUNG).
  Sechs Kennzahlen, Seite B, b30 | b20 je Seed 1 / Seed 2 (Mittel je Partie): volle Spalten 1,370 | 1,032 /
  1,240 | 1,052; maximale Spaltenhoehe 5,88 | 5,71 / 5,79 | 5,71; Spalten >= 4 und >= 3 gleich (Differenz unter
  0,04); Reihen: volle Zeilen 0,217 | 0,212 / 0,180 | 0,182, Fuellsumme 18,77 | 18,69 / 18,57 | 18,69, lange Reihen
  vollendet 3,10 | 3,05 / 3,03 | 3,06 (unveraendert); Strafleiste 9,01 | 9,77 / 8,71 | 9,12 (weniger); eigene Punkte
  68,96 | 61,60 / 65,60 | 59,81; Margin +5,97 | -5,56 / +3,52 | -4,90. Plattenpunkte A minus B (b18 minus b30 bzw.
  b20): groesste Verschiebung "Vertikale Reihen" -4,16 gegen +0,89 (Seed 1) und -3,50 gegen +0,05 (Seed 2), dazu
  Spezialfelder +1,89 gegen +2,56 / +0,02 gegen +1,25; die uebrigen Kriterien unter 1,1 Punkte (n 61-87 Partien je
  Kriterium, Kriterium aktiv). Der Gewinn kommt also vor allem ueber Spalten (volle Spalten +0,34 / +0,19, Platte
  "Vertikale Reihen") und weniger Strafleiste, nicht ueber Reihenvollendung.
  Laufzeit: t104 4.593,6 s Wanduhr, 11,48 s je Partie, 14 Threads, GEBREMST (waehrend des Laufs Commits und ein
  Replay-Abgleich von t91 Block 1); t105 3.589,8 s, 8,97 s je Partie, 14 Threads, keine bekannte Nebenlast.
  Naechster Schritt (par.4i-h-10 Punkt 7): Wheel mit Weg A bauen, Anker-Invarianz, Abnahme-Sonde.
- **Schritt B, Verzweigung.** Lernbar: Eingang bzw. Bauform des Linien-Netzes aendern (F2), als Kaltstart-Ast (passt
  zu T6 im g4-Plan, `PREREG_entity_g4_experiment_plan.md` Zeile 49). Nicht lernbar in einem Vorwaertspass dieser
  Groesse: dann bleibt es Rechnen, also Suche (V, V-jetzt) oder eine berechnete Eingabe; die g4-Schleife (par.4i-g)
  schliesst die Luecke dann nicht von selbst (HERLEITUNG).
- **Schritt C, Laufzeit und Prinzip getrennt begruenden (F6).**

**4. Die acht Fragen.**
- **F1 Lernbarkeit.** Ist die Vorschau aus dem loeserfreien Eingang in einem Vorwaertspass lernbar? Stand: D3 Stufe 1
  kam dem am naechsten (flaches MLP, 3 Epochen; alle Varianten nur als 5-Prozent-Smokes; kein Ueberanpassungstest).
  Messung und Folge: Schritt A.
- **F2 Ort der Verknuepfung.** Wo soll Reihe mal Zelle entstehen? T6 (4 statt 2 Schichten) gibt Tiefe, aber die Reihen
  liegen weiter nicht auf den Token (HERLEITUNG: Tiefe allein hilft dann wenig). Kandidat: je Zelle zusaetzliche
  Ebenen "speisende Musterreihe: Fuellstand, Farbe, voll" und "Platzierung jetzt regelgerecht" (Zuordnung Reihe zu Zelle
  nach `round_end.rs`, par.4i-b; beim Bau am Code nachlesen), additiv, eigene Eingangsvariante, Marker in beiden
  Cache-Schluesseln. Abgrenzung zu Arm (3) vom 2026-12-14 (vom Nutzer verworfen): keine Aufzaehlung, keine Auswahl unter
  Platzierungen, keine Chips; es ist Regelmechanik von der Art der Erreichbarkeits-Ebene (Kanal 76). Der Fuellstand
  zeigt anders als die Loeser-Projektion auch halb gefuellte Reihen. Ob das als Kruecke zaehlt, ist Nutzer-Entscheid.
  Alternative: Reihen als eigene Token im Rumpf (neue Bauform, nativer Pfad und ONNX betroffen).
- **F3 Welcher Teil der 92 Werte traegt die Luecke?** Die D3-Ablation (par.4i-h-5) ersetzt Werte in einem Netz, das mit
  allen 92 trainiert wurde; eine TRAININGS-Ablation fehlt (nur `estimated_score`; nur Projektion; nur eigene Seite;
  nur "Reihe wird gelegt" je Reihe). Billiger Vorschritt ohne Training: auf den Val-Zeilen von
  `tools/probes/solver_free_value_gap.py` den Wertabstand g3-b18 minus g3-b20 gegen die 92 Werte regredieren (welche
  erklaeren den Fehler, je Runde). Tragen wenige Regel-Bits fast alles, ist die Abhilfe eine Regel-Eingabe.
- **F4 Exploration im Tiling.** `select_completion_by_value` ist ein reines Argmax ohne Zufallsquelle
  (`engine/src/tiling_enumeration.rs:214-226`; `resolve_tiling_step_value_select` nimmt keinen RNG,
  `engine/src/self_play/tiling_resolve.rs:482-490`). par.4i-g nennt die Schleife "dieselbe wie im Drafting"; dort gibt
  es Root-Noise (`add_root_noise`, par.4i-h-5), hier nicht. Ein Abschluss, den der Wertkopf unterschaetzt (etwa Chips
  halten), wird an dieser Stellung nie gespielt und sein Wert nie am Ausgang korrigiert; die Korrektur kommt nur ueber
  Verallgemeinerung von anderen Stellungen (HERLEITUNG). Messbar ohne Arena: in Runde 5 ist der echte Endstand jedes
  Abschlusses bekannt (`completion_final_score`), also Rangfolge des Wertkopfs gegen die wahre Rangfolge ueber ALLE
  Abschluesse einer Stellung (Binding `tiling_completion_states_json`); fuer R1-R4 gepaarte Fortsetzungen (gleiche
  Stellung, zwei Abschluesse, Rest der Partie mit gleichen Seeds; par.4i-h-6 nennt dieselbe Form fuer den Chip-Wert).
  Ob und wie im Self-Play ueber Abschluesse gestreut wird, ist danach ein eigener Arm (kein ungemessener Handwert).
- **F5 Maximum-Verzerrung an Vorschau-Blaettern.** Ein ST-Blatt ist das Maximum ueber 106 bis 177 Abschluesse
  (par.4i-f, Kostentor und t76/t77) verrauschter Netzwerte, jedes andere Blatt ein einzelner Wert. Der Einwand steht
  fuer Kandidat 1 schon hier (par.4i-f, "Zwei Kandidaten"), fuer ST selbst ist er nie gemessen. Messbar offline: an
  Tiling-Beginnen mit bekanntem Ausgang (a) Netzwert vor dem Tiling, (b) Maximum ueber die Abschluesse, (c) Wert des
  gespielten Abschlusses, jeweils gegen den Partieausgang, je Runde und je Zahl der Abschluesse. Waechst (b) minus
  Ausgang mit der Zahl der Abschluesse, bevorzugt die Suche Stellungen mit vielen Abschluessen (viele volle Reihen,
  viele Chips), also dieselbe Richtung wie die Rundenpunkt-Gier von K4 (HERLEITUNG).
- **F6 Haelt das Laufzeit-Argument?** Loeser 6,33 von 25,98 s Thread-Zeit je Partie = 24,4 Prozent (g3-b18s1,
  50 Partien, 10 Threads, GEBREMST, par.4i-h-6). ST kostet Faktor 1,18 (Arena, par.4i-h-3), 1,40 (Profil, 3,49 auf
  4,87 s, par.4i-h-6) bis 1,52 (Self-Play-Smoke, 2,46 auf 3,73 s, 20 Partien, par.4i-g-1); V und V-jetzt kaemen dazu.
  "Mit Loeser ohne ST" gegen "ohne Loeser mit ST (plus V)" ist nie in EINER Messung gegenuebergestellt (die Zahlen
  oben stammen von verschiedenen Netzen und Lastbedingungen und sind nicht vergleichbar). Eine exklusive Messung in
  Self-Play-Form, s je Partie, gleiche Seeds, entscheidet, ob Laufzeit noch ein Grund ist oder nur das Prinzip.
  **Verweis (2026-12-21):** die Messung in Erzeugungsform (vier Arme E, ST, S, ST+S, s je Partie und Thread-s) ist in
  `PREREG_entity_generation_cost.md` par.2 vorregistriert; sie beantwortet F6 teilweise (ST-Preis gegen S-Preis, ohne Loeser-Arm).
- **F7 Information oder Warmstart-Erbe?** g3-b14 und g3-b20 sind per `slice` aus Netzen entstanden, die mit den 92
  Werten gross wurden (par.4i-f, par.4i-h-3). Eine Lernkurve der Luecke ueber Trainingsmenge und Lernrate fehlt; der
  Lauf "von Anfang an" (par.4i-g Ablauf Nr. 1) ist registriert, nicht gelaufen. Billig: Offline-Abstand g3-b20 zu
  g3-b16 (Policy +0,021, Wert-Brier +0,0083, par.4i-h-3) je Epoche auftragen. Teurer: Kaltstart-Paar mit und ohne
  Loeser-Eingaben, falls T6 ohnehin kalt startet.
- **F8 Was heisst fertig?** Seit "kommt so oder so" (par.4i-f) ist der Abstand ein Hebel-Melder ohne Abnahmemarke
  (par.4i-h-5). Vorschlag: eine Liste "wo entscheidet oder rechnet der Loeser noch" als Abnahme (Runde 5 spielt in den
  Arena-Specs auf beiden Seiten den Loeser-Pfad, par.4i-h-5 "Wer entscheidet in Runde 5"; GUI und Referee: Stand vom
  2026-12-01 "nicht verdrahtet", heute UNGEPRUEFT) und eine Zahl fuer die Luecke, ab der die Linie als loeserfrei gilt.
  Dazu fehlt ein absolutes Guetemass des Tilings (Orakel-Metriken par.12, nicht gebaut): alles ist relativ gemessen.

**5. Bezug zu V und V-jetzt (kein Ersatz fuer deren Review; die Code-Fragen (a) bis (c) dort sind hier nicht
geprueft).** V ist plausibel, weil nur 12-22 Prozent der Sims die Tiling-Grenze erreichen (par.4i-h-5), aber es baut
mit Suchzeit nach, was die Eingabe an jedem Knoten lieferte. F5 trifft V-jetzt staerker als ST: dort wird JEDES Blatt
innerhalb der Runde um ein Maximum ergaenzt, auf einem Zustand, den das Netz im Training nie gesehen hat; die
F5-Messung gehoert darum vor die Arena von V-jetzt. Schritt A braucht nur die GPU und kann neben Bau und Arenen von H2,
V und V-jetzt laufen.

### par.4i-h-9 Review der Arme V und V-jetzt (2026-12-18; Code und Preregs gelesen, nichts gebaut, nichts gelaufen)

**Auftrag (Nutzer 2026-12-18, an die Sitzung von par.4i-h-8):** *"mach noch das review von V und V-jetzt"*. Gegenstand
sind die beiden Vorregistrierungen in par.4i-h-5 samt ihren Code-Fragen (a) bis (c). Dieser Abschnitt ist ein Review,
KEIN Ergebnis; ob und in welcher Form gebaut wird, entscheidet der Nutzer.

**Gelesen.** Code: `engine/src/net_mcts.rs` 330-523 und 640-1003, `net_mcts/tiling_leaf.rs` 190-450,
`net_mcts/gumbel.rs` 84-134, 285-500 und 578-659, `net_mcts/chance.rs` 1-215 und 246-297, `net_mcts/determinize.rs`
56-157, `game.rs` 631-663 und 1397-1440, `tiling_enumeration.rs` 1-60 und 128-212, `tiling_solver.rs` 115-140,
`serialize.rs` 1345-1357; Spec `models/g3-b20s1-st.spec.json`; Zaehler
`evaluations/artifacts/st_cost_gate_s1_h2_counters.json`. Preregs: `PREREG_play_time_rollouts.md` und
`PREREG_round_estimate_leaf_term.md` ganz, `PREREG_round_transition_search_sampling.md` in Teilen (per Agent; die unten
zitierten Stellen selbst nachgelesen). NICHT gelesen: `node_from_net_outputs` (die Blattkette), `sim_budget.rs`, und ob
Zustaende der Form "eigenes Tiling fertig, Gegner offen" im Trainingskorpus stehen.

**1. Der Befund unter beiden Armen stimmt, traegt aber zwei Grundmengen.**
- Nachgezaehlt (Seite mit ST, 20 Partien, R1-R4, Einheit Sim): Ankunft 14,7 / 11,8 / 14,1 / 22,5 % bei 117.865 /
  119.718 / 122.919 / 117.381 Sims; zusammen 75.332 Ankuenfte von 477.883 Sims = 15,8 %, 1.224 Suchen.
- Die Quote zaehlt SIMS, nicht Blaetter. Die 75.332 Ankuenfte treffen 4.983 Grenzknoten: ST rechnet einmal beim Anlegen
  des Knotens (`net_mcts/node.rs:593`), jeder weitere Besuch liest den Wert wieder. Jeder Sim endet an einem
  Terminalknoten oder legt genau einen Knoten an (`descend_and_backprop`, `net_mcts.rs:429-517`). Innerhalb der Runde
  werden also rund 402.551 Blaetter angelegt (477.883 minus 75.332; HERLEITUNG, fehlgeschlagene Expansionen nicht
  abgezogen); Grenzknoten sind rund 1,2 % aller angelegten Blaetter (4.983 von 407.534). Gleiche Groessenordnung wie
  Variante B: 19.132 von 1.165.982 Netz-Blaettern = 1,64 % (40 Partien, `PREREG_round_transition_search_sampling.md`
  Zeilen 1646-1648).
- Folge: fuer die Motivation von V ist das eher staerker als registriert. Fuer die Kosten von V-jetzt ist es der
  falsche Zaehler (Punkt 4b).

**2. Beide Arme: "ein zusaetzlicher Besuch" ist ein Mischgewicht, und als echter Besuch eine Falle.**
- Gewicht (HERLEITUNG aus der Halbierung, `net_mcts.rs:906-931`). Die Kandidatenzahl ist kein Spec-Feld, sondern
  `clamp(round(sims / 16), 4, 16)` (`gumbel.rs:128-134`); die Spec setzt die Sims je Knotenart (`main` 565, `rotation`
  64, `moon_order` 96, `stack_sub` 200, `slot_only` 400). Bei 565 Sims und 16 Kandidaten laufen vier Phasen mit 8 / 18
  / 36 / 74 Besuchen je Ueberlebendem. Ein Zusatzbesuch an der Wurzel wiegt bei der ersten Halbierung 1/9, dann 1/27
  und 1/63, bei den zwei Finalisten 1/137. V-Wurzel entscheidet also fast nur mit, WELCHE acht Kandidaten die erste
  Halbierung ueberleben. V-jetzt dagegen: ein frisch angelegtes Blatt traegt genau einen eigenen Wert, ein
  Zusatzbesuch daneben heisst 50:50 an JEDEM Blatt der Runde. "Kein Mischgewicht" stimmt formal; das Gewicht steckt in
  der Stelle, an der der Besuch gezaehlt wird, und die beiden Arme liegen in der Dosis mehr als eine Groessenordnung
  auseinander. V-jetzt ist damit naeher an K4 mit hoher Dosis, als die Registrierung es liest.
- Falle (am Code): `gumbel_final_root_action` waehlt nur unter Wurzelkindern mit `visits == max_n`
  (`gumbel.rs:646-650`), `best_root_child` ordnet zuerst nach Besuchen (`gumbel.rs:578-587`), `gumbel_sigma` skaliert
  mit `max_n` (`gumbel.rs:291-293`). Zaehlt V-jetzt die Vorschau als Besuch, bringt ein Sim mit Blatt in der Runde zwei
  Besuche, ein Sim an einem Grenzknoten einen. Der Finalist, dessen Sims oefter am Rundenende ankommen, hat dann
  weniger Besuche und faellt unabhaengig vom Wert aus der Schlusswahl. Bei V-Wurzel dasselbe, sobald das Ausspielen fuer
  einen Kandidaten ausfaellt. Vorschlag: die Vorschau nie in `visits` zaehlen. V-jetzt mischt sie in den Blattwert
  (`backprop_path` fuehrt `leaf_value`, `own_leaf_value`, `win_p_leaf` und `margin_leaf` mit, `gumbel.rs:440-456`),
  mit dem Gewicht als benanntem Spec-Wert und einem kleinen Dosis-Sweep statt der stillen 0,5; V-Wurzel siehe 3a.

**3. Arm V.**
- **(a) Zufall und Verdecktes: beantwortet.** Die Suche laeuft in EINER Welt, einmal je Suche aus Sicht des
  Wurzelspielers gezogen (`determinize_root_for`, `net_mcts.rs:662-664`; `DETERMINIZE_ROOT_HIDDEN_INFO` true,
  `determinize.rs:91`). Zufall im Baum gibt es nur an zwei Kantenarten: an der Wuerfel-Sammelkante (nur W-Partien,
  `chance.rs:25-27`) und am blinden Ziehen und Aufhoeren (`chance.rs:285-297`, nur mit `stack_chance`; die Bezugs-Spec
  traegt `stack_chance` 1). Ein Ausspielen AUSSERHALB des Baums braucht dort eigene Ziehungen, also eine neue
  Mischstelle mit Eintrag in `docs/architecture_reference.md` und eigenen RNG-Verbrauch. Ein Ausspielen IM Baum braucht
  beides nicht: ein erzwungener Abstieg je Wurzelkandidat, der an jedem Knoten die Aktion mit dem hoechsten Prior nimmt
  und sonst die Bausteine von `descend_and_backprop` benutzt, erbt die Welt, die Zufallsknoten (Sicht des Ziehenden,
  `chance.rs:246-273`) und ST am Grenzknoten (`node.rs:593`, in Runde 5 H2). Er zaehlt als genau ein gewoehnlicher Sim
  und umgeht damit auch die Falle aus Punkt 2. Empfehlung: diese Bauform. Beim Bau pruefen: dass `untried` nach Prior
  sortiert ist (hier nur der Kommentar `net_mcts.rs:717` gelesen) und dass der Abstieg ueber die Knotenarten mit
  Teilschritten laeuft.
- **(b) RNG.** Knopf aus: Tor vor jedem RNG-Zugriff, Muster ST (`tiling_leaf.rs:252-255`). Knopf an: der Abstieg zieht
  an den Stapel-Zufallsknoten, der RNG-Strom der Suche verschiebt sich, die Partien weichen ab dem ersten Zug von
  t91/t92 ab. Die gepaarte SE liegt dann bei rund 1,0 wie bei H1 (0,975, 80 Bloecke,
  `evaluations/artifacts/g3_h1_paired_vs_t91_t92.json`) und nicht bei 0,18 wie bei H2.
- **(c) Luecke der Registrierung: welche Suchen bekommen V?** Jede Knotenart hat ihre eigene Suche mit eigener
  Kandidatenzahl (4 bei `rotation`, 6 bei `moon_order`, 16 bei `main`; HERLEITUNG aus Formel und Spec). Die
  Registrierung sagt "jeder Wurzelkandidat der Gumbel-Suche". Vor dem Bau festlegen: nur `main` oder alle Arten.
  `PREREG_play_time_rollouts.md` par.3 schloss Stapelzug, Chip-Stufe und Startsetzung aus.
- **(d) Risiko Gegnermodell: der Uebertrag ist schwaecher, das Gegenmittel auch.** Dort entschied das Ausspielen
  allein: suchfreier Spieler, Top-3, 8 Welten, bis zum PARTIE-Ende, Wahl nach Margin; 540 von 1.596 Entscheiden wichen
  vom Argmax ab (33,8 %, Rauchlauf, 20 Partien), +41,05 gegen das eigene Netz, gegen Tessa @400 -8,21 (SE 3,34, 8
  Bloecke, 80 Partien) gegen -7,8 ohne Rollouts (dort Zeilen 122-170). In V ist es ein Besuch unter neun bis 137, und
  der Baum modelliert den Gegner schon heute mit dem eigenen Netz; V bringt kein neues Gegnermodell, nur ein
  ungeprueftes tieferes. Aber: g3-b20 ist der DAgger-SCHUELER von g3-b18 (par.4i-h-3). Das Gegnermodell im Ausspielen
  ist die Nachahmung genau des Arena-Gegners; "ein ANDERES Netz" schuetzt hier weniger als in der Registrierung
  angenommen (HERLEITUNG). Vorschlag: traegt V, folgt vor der Aufnahme in eine Erzeuger-Spec eine Gegenprobe gegen ein
  Netz ausserhalb der Lehrer-Schueler-Linie.
- **(e) Dosis vor der Arena pruefen.** Mit den Gewichten aus Punkt 2 ist offen, ob V-Wurzel ueberhaupt Zuege aendert.
  Billige Vorpruefung nach dem Bau: auf denselben Stellungen und Seeds die Suche mit und ohne V, gezaehlt wird der
  Anteil geaenderter Zuege je Knotenart und Runde (Form wie `argmax_differs` bei ST). Nutzniesser ist die V-Arena: bei
  einer Rate von wenigen Prozent kann sie +2,0 nicht zeigen, und zwei Arenen zu 200 Paaren entfallen. Bezug: beim
  D3-Modul standen 7 % abweichende Zuege neben -8,44 (par.4i-h-5).
- **(f) Kosten (HERLEITUNG, grob).** 1.224 Suchen je 20 Partien sind 15,3 Suchen je Runde und Seite; ein Abstieg von
  der Wurzel bis zur Grenze hat im Mittel rund 15 Netz-Aufrufe, wenn die Suchen gleichmaessig ueber die Runde liegen.
  Bis zu 16 Abstiege und 16 neue Grenzknoten zu 33,8 Abschluessen (R4: 92,4) geben rund 780 Netz-Zeilen je Suche
  zusaetzlich, gegen heute 390 Sims plus 138 Abschluesse. Groessenordnung Faktor 2 bis 2,5; die Kostenmessung
  entscheidet.
- **Urteil V:** baubar ohne Regelumbau und ohne neue Mischstelle, wenn es als Abstieg im Baum gebaut wird. Die
  Schwaeche ist die Dosis, nicht die Korrektheit. V-Blatt bleibt richtig hinter V-Wurzel eingeordnet.

**4. Arm V-jetzt.**
- **(a) Baubar, aber nicht ohne Setzungen.** Die Aufzaehlung selbst hat kein Phasen-Gatter: `enumerate_rec` liest
  `generate_tiling_actions` und `chippable_rows`, beide lesen nur das Spielerbrett (`tiling_enumeration.rs:172-190`,
  `tiling_solver.rs:120-131`; so auch `PREREG_round_transition_search_sampling.md` par.18.2). Der echte Phasenwechsel
  tut drei Dinge, die ein gedachtes Rundenende nachbilden muss (`game.rs:1417-1438`): `tiling_done` zuruecksetzen,
  `tiled_max_row` auf -1, unplatzierbare Reihen BEIDER Spieler auf die Strafleiste. `tiled_max_row` ist dabei eine
  echte Falle: der Wert wird nur an dieser Stelle zurueckgesetzt und steht mitten im Drafting noch auf dem Stand der
  Vorrunde (`serialize.rs:1345-1357`); ohne Ruecksetzen sperrt `chippable_rows` Reihen fuer Chips, die am echten
  Rundenende frei waeren.
- **Nicht nachbildbar** ist der Zustand selbst. Ein echtes Drafting-Ende verlangt leere Auslagen und verbrauchte
  Aktionsmarken oder Zugunfaehigkeit (`check_drafting_complete`, `game.rs:631-663`). Am Blatt mitten in der Runde
  liegen Steine aus, Marken sind offen, und an Blaettern in Teilschritten (etwa `pending_moon_order`, `game.rs:1414`)
  ist ein Rundenende gar nicht definiert. Es bleiben zwei Formen, beide verzerrt (HERLEITUNG): (i) Phase auf Tiling
  stellen: der Eingang zeigt die Phase (`features.rs:1407`) neben einer vollen Auslage, eine Kombination, die im Spiel
  nicht vorkommt; (ii) Phase Drafting lassen und nur das eigene Tiling anwenden: der Zustand sieht regulaer aus, aber
  das Netz liest die geleerten Reihen als in DIESER Runde neu fuellbar und bewertet den fruehen Abschluss doppelt.
  Form (ii) verstaerkt genau die Rundenpunkt-Gier, die die Registrierung als Risiko nennt.
- **(b) Kosten: die Herleitung "4- bis 8-mal so viele Aufzaehlungen wie ST" haelt nicht.** Sie teilt durch die
  Ankunftsquote der Sims; aufgezaehlt wird aber je angelegtem Blatt. Nach Punkt 1 sind das rund 402.551 Blaetter gegen
  4.983 Grenzknoten, also rund 81-mal so viele Aufzaehlungen (HERLEITUNG). Je Aufzaehlung sind es mitten in der Runde
  weniger Abschluesse als am Ende (ungemessen), mindestens aber eine Netz-Zeile je Blatt: mindestens +402.551 Zeilen auf
  heute 646.296 (Sims plus Abschluesse), also wenigstens +62 %, realistisch ein Mehrfaches. Vor dem Bau zaehlen:
  Abschluesse je Blatt nach Runde und Fuellstand, ohne Bewertung.
- **(c) RNG:** wie V (b); `eval_states_as_leaves` reicht den Such-RNG an den Knotenbau weiter (`tiling_leaf.rs:343-396`),
  ob er dort verbraucht wird, ist nicht gelesen.
- **(d) Vorbefunde.** K4 (additiver Loeser-Punkteterm am Blatt): -14,29 Punkte bei Dosis 1,0 (40 Paare) und -8,26 bei
  0,5 (65 Paare), volle Spalten -0,95 und -0,84, dasselbe Netz mit und ohne Term gegeneinander, das Netz TRUG die
  Loeser-Eingaben (`PREREG_round_estimate_leaf_term.md` Zeilen 317-328 und 392-403). Variante B (Tiling beider Seiten
  plus eine gezogene Neubefuellung am Grenzblatt): 169:191, Block-z -1,13, Punkte -1,33 (180 Paare,
  `PREREG_round_transition_search_sampling.md` Zeilen 1673-1680). Beides ist nicht V-jetzt (dort Loeser-Punkte bzw.
  nur die Grenze), aber beide Male hat ein Rundenend-Signal am Blatt nicht getragen, und V-jetzt setzt es mit Gewicht
  0,5 an jedes Blatt.
- **Einwand des Nutzers (2026-12-18) zu "nicht nachbildbar": *"das macht der löser aber auch so mit seinen 92
  ausgängen"*.** Fuer die KONSTRUKTION stimmt das, und der Einwand trifft die Formulierung oben: der Loeser rechnet
  mitten im Drafting genau dieses "Tiling jetzt" auf dem Zustand, wie er ist, und niemand nennt das regelwidrig. Der
  Unterschied liegt nicht im gedachten Tiling, sondern darin, WER das Ergebnis liest. Beim Loeser bleibt es
  Regelmechanik: 92 Zahlen, die als Eingabe NEBEN dem echten Zustand stehen; das Netz hat ueber Millionen Zeilen
  gelernt, was sie bedeuten, auch dass die Runde weitergeht. V-jetzt legt den gedachten Zustand dem WERTKOPF vor, als
  waere er echt, und der hat diese Zustandsart nie bewertet. Die Linie hat beide Seiten gemessen: als Eingabe traegt
  die Tiling-Vorschau (Variante C: 432:368 von 800 Partien, Block-z +2,40,
  `PREREG_round_transition_search_sampling.md` Kopf und Zeile 2402), als Zusatz am Blattwert zweimal nicht (K4 und
  Variante B, Punkt d). V-jetzt steht auf der Blattwert-Seite. Dass der Wertkopf den gedachten Zustand verzerrt liest,
  bleibt aber eine HERLEITUNG, und sie ist ohne Arena pruefbar: auf echten Stellungen mitten in der Runde mit bekanntem
  Partieausgang (a) den Netzwert des echten Zustands und (b) den Vorschauwert in Form (i) und (ii) gegen den Ausgang
  legen, je Runde und je Zahl voller Reihen (dieselbe Form wie F5, par.4i-h-8). Sagt (b) den Ausgang nicht schlechter
  vorher als (a) und waechst sein Fehler nicht mit der Zahl voller Reihen, faellt dieser Einwand.
- **Urteil V-jetzt:** zurueckstellen, bis die Messung aus dem Absatz darueber vorliegt. Drei Gruende, der erste nach
  dem Nutzer-Einwand als Messfrage statt als Behauptung: ob der Wertkopf den gedachten Zustand brauchbar bewertet;
  Dosis 0,5 ohne Messung; Kosten eine Groessenordnung ueber der Registrierung. Vor einer Arena ausserdem das Gewicht als
  Spec-Wert mit Sweep und eine Regel fuer Blaetter in Teilschritten.

**5. Leseregel und Vergleichsbasis.**
- Die Regel "+2,0 und z >= 2" bleibt richtig, weil sie schon fuer H1 und H2 galt. Ihre Trennschaerfe bei SE 0,975
  (HERLEITUNG, Normalnaeherung): ein wahrer Effekt von +2,0 besteht in 50 % der Faelle, +3,0 in 85 %, +4,0 in 98 %, +1,0
  in 15 %. Bei einer Luecke von -5,23 heisst das: verlaesslich erkannt wird nur ein Arm, der mehr als die halbe Luecke
  schliesst. Vorschlag: die Klasse "echt, aber klein" (z >= 2 unter +2,0), die H2 nachtraeglich bekam, fuer V vorab
  mitregistrieren, samt Folge (bleibt als Spec-Feld oder wird zurueckgebaut).
- V waere der fuenfte Arm gegen dieselben 80 Bezugsbloecke t91/t92. Die Blockpaarung nimmt die Auslosung heraus, nicht
  das Rauschen des Bezugslaufs; es steckt in allen fuenf Differenzen gleich (HERLEITUNG). Kein Einwand gegen die Form,
  aber ein Grund, einen knappen Befund nicht als unabhaengige Bestaetigung zu lesen.
- Mehrere Welten je Kandidat sind kein naheliegender Ausbau: das Mitteln ueber gezogene Welten ist geschlossen
  negativ (`PREREG_ismcts_determinizations.md`, Kopf; Koerper nicht gelesen).

**6. Empfehlung zur Reihenfolge.** (1) V-Wurzel als Abstieg im Baum, vorher festlegen: Knotenarten (3c) und ob der
Abstieg aus dem Sim-Budget kommt oder dazukommt. (2) Nach dem Bau die Zugwechselrate (3e) und die Kostenmessung; die
Arena nur, wenn Zuege in nennenswertem Anteil wechseln. (3) V-jetzt zurueckstellen, bis Schritt A und F5 entschieden
sind: lernt die Zellform die Vorschau (par.4i-h-8, bisher 90,6 % exakt), ist eine Vorschau im Netz der sauberere Weg
als ein gedachter Zustand an jedem Blatt. (4) Die HERLEITUNG "doppelte Sims vertiefen den Baum kaum" (par.4i-h-5) ist
aus den Logs von t95/t96 messbar, falls sie die Zeile `[tiling_st]` tragen (`tools/probes/tiling_st_cost_from_arena.py`;
ein Zaehler-Artefakt dazu liegt nicht in `evaluations/artifacts/`).

**7. Nebenbefund, ausserhalb des Auftrags.** `solve_round_final_score` laeuft fuer `estimated_score` mitten im
Drafting auf dem Zustand, wie er ist (`features.rs:1515`), und `chippable_rows` liest dort den `tiled_max_row` der
Vorrunde (`tiling_solver.rs:125-131`). Die Chip-Vorschau der Loeser-Eingaben sperrt damit in den Runden 2 bis 5
Reihen, die am echten Rundenende frei sind. **Geprueft am 2026-12-18, Ergebnis in par.4i-h-10:** es wird nirgends
abgefangen und greift in 20,7 % der Drafting-Zustaende.

**ENTSCHEID 2026-12-19: V und V-jetzt UEBERHOLT, nicht gebaut** (Nutzer: *"sind die überhaupt noch relevant?"*, auf die
Empfehlung hin *"durchführen"*). Beide Arme fragten, ob eine Tiling-Vorschau mitten in der Runde den RUECKSTAND des
Netzes ohne Loeser-Eingaben aufholt (par.4i-h-5). Dieser Rueckstand ist auf anderem Weg geschlossen: g3-b30 (ohne
Loeser-Eingaben, Reihen-Info auf den Token) liegt gepaart +4,74 vor g3-b18 mit Loeser-Eingaben (z 7,4, 80 Bloecke,
par.4i-h-8). Als allgemeiner Staerke-Hebel ohne diesen Befund sind sie nicht begruendet, und das Risiko aus
`PREREG_play_time_rollouts.md` (Gewinn durch Ausnutzen des eigenen Gegnermodells) bliebe. Kein Code, kein Rueckbau
noetig; das Review oben bleibt als Unterlage, falls eine Vorschau-Suche spaeter aus anderem Grund gebraucht wird.

### par.4i-h-10 Fehler: die Loeser-Vorschau rechnet im Drafting mit der Reihen-Sperre der Vorrunde (2026-12-18; Weg A gebaut und abgenommen 2026-12-19, Anker ROT: Nutzer-Entscheid)

**Nutzer-Entscheid 2026-12-18:** *"das ist ein fehler und gehört korrigiert."* Und zur Reichweite: *"estimated score
wird zwar hinfällig wenn net tiling life geht für das netz. aber für die server games bleibt es ja aktiv"*. Die
Korrektur ist damit beschlossen. **Weg: A, im Loeser** (Nutzer-Entscheid 2026-12-18, Punkt 5); gebaut ist nichts,
den Bau uebernimmt eine andere Sitzung.

**1. Regel und Code (gelesen).**

- Regel: Reihen werden von oben nach unten gelegt; nach einer tieferen Reihe sind die darueber "for the rest of the
  phase" gesperrt, auch fuer Chips (`docs/engine_manual.md` Zeilen 142-145 und 174). Die Sperre endet also mit der
  Tiling-Phase.
- `tiled_max_row` wird beim Legen hochgesetzt (`round_end.rs:248-249`) und an genau EINER Stelle zurueckgesetzt: beim
  Uebergang Drafting nach Tiling (`game.rs:1421`). `setup_new_round` (`state.rs:943-969`) fasst das Feld nicht an.
  Im ganzen Drafting der Runden 2 bis 5 steht darum der Wert des letzten Tilings im Zustand.
- `chippable_rows` (`tiling_solver.rs:120-131`) ueberspringt jede Reihe mit Index unter `tiled_max_row`, ohne auf die
  Phase zu sehen. Ueber `legal_steps` (`tiling_solver.rs:158-172`) geht das in `solve_round_final_score` und in die
  Tiling-Projektion (`features.rs:706-712`).
- Betroffen ist nur das Vervollstaendigen angefangener Reihen mit Chips, und nur bei einem Spieler, der Chips haelt
  (frueher Ruecksprung `tiling_solver.rs:122-124`). Das Legen voller Reihen liest das Feld nicht
  (`round_end.rs` `generate_tiling_actions`, `validate_tiling_action`).
- Bekannt war der MECHANISMUS, nicht der Fehler: `serialize.rs:1121-1133` und `1345-1357` beschreiben den
  stehengebliebenen Wert als Luecke zwischen Live- und JSON-Pfad; seit 2026-09-13 traegt der Record das Feld, damit
  beide Pfade dasselbe (falsche) Ergebnis liefern. `PREREG_round_transition_search_sampling.md` par.18.2 (Zeile 1818)
  nennt die Sperre im Drafting ausdruecklich als gewollt ("gelten wie im echten Tiling"); der Satz ist mit diesem
  Befund falsch. `PREREG_stack_top_feature.md` P.14 hat den Sperrstand als Netz-Eingabe aufgenommen (Punkt 5).

**2. Messung.** Sonde `tools/probes/stale_tiling_lock_in_solver_preview.py`, Artefakt
`evaluations/artifacts/stale_tiling_lock_in_solver_preview.json`. Grundmenge: alle Drafting-Records der 100
Val-Dateien aus `data/window_entity_g3_val.txt`; Einheit: Zustand (ein Record); n = 151.058. Je Zustand wird die
Vorschau ueber die Engine zweimal gerechnet (`state_json_to_exact_json`, `tiling_projection_values_from_json`): wie
aufgezeichnet, und mit `tiled_max_row` beider Spieler auf -1. "Eigene Projektion" sind die 45 Werte der Seite am Zug.

| Runde | Zustaende | Sperre steht (> -1) | Vorschau weicht ab | Anteil | eigene Projektion weicht ab |
| --- | --- | --- | --- | --- | --- |
| 1 | 30.462 | 0 | 0 | 0,0 % | 0 |
| 2 | 32.970 | 32.804 | 1.839 | 5,6 % | 878 (2,7 %) |
| 3 | 33.256 | 33.256 | 8.244 | 24,8 % | 4.119 (12,4 %) |
| 4 | 32.023 | 32.023 | 12.749 | 39,8 % | 7.219 (22,5 %) |
| 5 | 22.347 | 22.347 | 8.498 | 38,0 % | 4.828 (21,6 %) |
| gesamt | 151.058 | 120.430 | 31.330 | 20,7 % | 17.044 (11,3 %) |

- `estimated_score` weicht in 30.726 Zustaenden ab (20,3 %). Das sind 34.974 Spieler-Werte (Einheit: Spieler je
  Zustand), ALLE in dieselbe Richtung: die Vorschau ist zu niedrig, im Mittel um 4,78 Punkte, Median 4, Maximum 26;
  47,4 % der Abweichungen betragen 5 Punkte oder mehr.
- Projektion: je abweichendem Zustand 1 bis 11 der 90 Werte verschieden, in 17.248 der 31.330 Zustaende genau einer.
- Kontrolle: 1.558 Zustaende ohne Sperre oder ohne Chips, 0 Abweichungen. Das gespeicherte `estimated_score` der
  Records ist in allen 119.890 gerechneten Zustaenden gleich dem neu gerechneten: die Korpora tragen den Fehler.
- Laufzeit 570,8 s, 1 Thread, GEBREMST (ein GPU-Training lief daneben).
- Grenzen: nur Self-Play des Erzeugers dieses Fensters, keine Arena- und keine Serverpartien. Die Haeufigkeit haengt am
  Chip-Besitz (in den Runden 2 bis 5 halten in 119.890 von 120.596 Zustaenden Spieler mit Sperre auch Chips). Die
  Wirkung auf die Spielstaerke ist NICHT gemessen.

**3. Wer die falsche Zahl liest (Aufrufer gegrept, Stellen gelesen).**

- Netz-Eingang: `estimated_score` (`features.rs:1515` live, `features.rs:960` aus dem Record-Feld) und die
  Tiling-Projektion (`features.rs:706-712`, aus Records neu gerechnet ueber `features.rs:731-738`). Das sind die 92
  Loeser-Eingaben.
- Oberflaeche und Record: `serialize.rs:268`; die Seite zeigt den Wert neben dem Punktestand jedes Spielers
  (`static/js/app.js:1289-1299`, "Geschaetzte Punkte diese Runde").
- Heuristik-Suche: `player_total` (`mcts.rs:80-84`).
- Weitere Aufrufer von `solve_round_final_score` auf Drafting-Zustaenden, hier nicht einzeln auf Aktivitaet geprueft:
  `net_mcts/round_estimates.rs:92` (K4, Knopf aus), `shaping.rs:578`, `round5.rs:448`, `self_play/moon_order.rs:56`,
  `lib.rs:2440`.
- NICHT betroffen: ST, S0 und H2. Sie rechnen auf Zustaenden in Phase Tiling, also nach dem Ruecksetzen
  (`game.rs:1421`); dort gilt die Sperre zu Recht.

**4. Folgen.**

- Der Fehler liegt im geteilten Weltmodell: beide Seiten jeder Arena rechnen gleich falsch, keine Arena sieht ihn
  (CLAUDE.md "Symmetrische Defekte sieht keine Arena").
- Netze mit Loeser-Eingaben sind auf den zu niedrigen Werten trainiert (nach par.4i gehoert der amtierende Champion
  g3-b18s2 dazu; am Modell hier nicht neu geprueft). Nach der Korrektur sehen sie in rund einem Fuenftel der
  Drafting-Zustaende andere Eingaben als im Training; ob das ihre Spielstaerke bewegt, ist ungemessen.
- Schritt A lernt genau diese 92 Werte als Ziel (`tools/probes/solver_value_learnability.py` Zeilen 5 und 19-24). In
  11,3 % der Drafting-Zustaende ist die eigene Projektion des Labels falsch. Zum Vergleich: die Schwelle
  `exact_own_projection_min` liegt bei 0,90 (Zeile 71); ob Schritt A dieselbe Grundmenge hat (welche Phasen und
  Runden), ist UNGEPRUEFT. Der Fehler haengt an einer Vorrunden-Groesse, die nicht auf dem Brett liegt; ob das
  Schritt-A-Modell sie als Eingabe hat, ist ebenfalls UNGEPRUEFT. Folgelauf (ii) lernt die fehlerhaften Labels.
- Arm V-jetzt (par.4i-h-9 Punkt 4a) muesste die Sperre beim gedachten Rundenende ohnehin zuruecksetzen.
- Anker: das eingefrorene Artefakt `hv4_anchor` spielt mit seinem eigenen Wheel und bewegt sich nicht. Der lebende
  Heuristik-Pfad liest `player_total`; der Drift-Lauf wird nach der Korrektur voraussichtlich ROT (HERLEITUNG, nicht
  gelaufen). Rot ist nach CLAUDE.md "Anker-Invarianz" ein Nutzer-Entscheid. Elo-Kanten von Spielern mit
  Loeser-Vorschau vor und nach der Korrektur sind nicht mischbar (HERLEITUNG; Praezedenz R5-Fix-Grenze).

**5. Korrekturwege: Weg A ist gewaehlt (Nutzer-Entscheid 2026-12-18; nichts gebaut).** *"du brauchst nichts bauen.
schreib es in die prereg, eine andere sitzung kümmert sich um weg a"*. Weg B steht nur noch als verworfene
Alternative hier.

- **Weg A, im Loeser:** `chippable_rows` wendet die Sperre nur in Phase Tiling an. Eine Stelle. Zustand, Record-Feld
  und die P.14-Eingabe bleiben, wie sie sind. Korrigiert werden die Live-Vorschau und zugleich die aus Alt-Records NEU
  gerechnete Projektion. Das gespeicherte `estimated_score` der Alt-Records bleibt alt: Alt-Korpora waeren uneinheitlich
  (Projektion neu, `estimated_score` alt), bis sie neu gelabelt sind (`state_json_to_exact_json` rechnet den Wert neu).
- **Weg B, im Zustand:** `setup_new_round` setzt `tiled_max_row` auf -1. Das ist die Wurzel, verschiebt aber die
  P.14-Eingabe (`features.rs:402-404`) fuer jedes Netz, das den Sicht-Block liest, auch fuer die ohne
  Loeser-Eingaben: in den Runden 2 bis 5 steht sie heute in 120.430 von 120.596 Drafting-Zustaenden ueber -1, danach
  immer auf -1. Welche Modelle den Block lesen, ist hier nicht geprueft. Alt-Records blieben in sich stimmig, aber
  falsch; neue Records haetten eine andere P.14-Verteilung.
- **Grund fuer A:** er setzt dort an, wo die falsche Zahl entsteht, und laesst die Eingaben der Netze ohne
  Loeser-Eingaben unberuehrt.

**6. Auftrag Weg A (fuer die bauende Sitzung; Vorschlag zur Abnahme, nichts davon gelaufen).**

- **Bau:** in `chippable_rows` (`tiling_solver.rs:120-131`) gilt der Vergleich mit `tiled_max_row` nur, wenn
  `state.phase` Tiling ist. Sonst nichts: kein Eingriff in `setup_new_round`, in das Record-Feld oder in P.14. Die
  uebrigen Aufrufer von `chippable_rows` (`chip_policy.rs:133` und `141`, `tiling_enumeration.rs:186`) laufen auf
  Tiling-Zustaenden und sollen sich nicht aendern; das ist beim Bau zu pruefen, hier nur aus den Namen geschlossen.
- **Tests:** einer fuer Drafting (Sperre der Vorrunde, Chips, angefangene Reihe darueber: die Vorschau zaehlt die
  Reihe mit) und einer fuer Tiling (dieselbe Stellung in Phase Tiling: die Sperre gilt weiter). Bestehende Tests, die
  die Sperre an Zustaenden in Phase Drafting pruefen, nachziehen (Zahl ungeprueft). Roundtrip-Helfer
  `diff_allowing_known_gaps` (`serialize.rs:3290-3316`) und die Kommentare aus Punkt 1 anpassen. Welche
  Paritaets-Fixtures und Golden-Dateien brechen, ist UNGEPRUEFT.
- **Abnahme an echten Stellungen:** die Sonde aus Punkt 2 auf dem neuen Wheel noch einmal ueber dieselbe Liste. Sie
  vergleicht die Vorschau mit aufgezeichneter und mit zurueckgesetzter Sperre; nach Weg A muessen beide gleich sein,
  also 0 abweichende Zustaende in allen Runden (heute 31.330 von 151.058). Das Feld
  `stored_vs_recomputed_mismatch` wird dann NICHT mehr 0 sein, sondern zaehlt die Alt-Records mit altem
  `estimated_score`; erwartet sind rund 30.726 (HERLEITUNG aus Punkt 2).
- **Reihenfolge:** das Wheel nicht neben einem Lauf neu bauen, der es geladen hat; nach dem Neubau
  `/mosaic-anchor-invariance` (Erwartung und Nutzer-Entscheid bei Rot: Punkt 4).
- **Danach offen, nicht Teil des Baus:** Alt-Korpora neu labeln oder als Alt-Stand kennzeichnen
  (`estimated_score` alt, Projektion neu), bevor Schritt A oder ein Netz mit Loeser-Eingaben wieder darauf trainiert;
  den Satz in `PREREG_round_transition_search_sampling.md` par.18.2 (Zeile 1818) richtigstellen; die Fix-Grenze fuer
  Elo-Kanten registrieren (Punkt 4).

**7. WEG A GEBAUT (2026-12-18, Nutzer: *"kümmer dich um die implementierung weg a aus par.4i-h-10"*); Wheel seit
2026-12-19 installiert (Punkt 8).**

- **Bau, abweichend vom Auftrag in Punkt 6, mit Grund:** nicht in `chippable_rows`, sondern an den Einstiegen des
  Loesers. Grund: die Loeser-Rekursion spielt das Tiling auf KLONEN des Ausgangszustands durch; die tragen dessen Phase
  (Drafting), und `round_end.rs:248-249` setzt beim simulierten Legen `tiled_max_row` hoch. Eine Phasenpruefung in
  `chippable_rows` haette darum auch die IM simulierten Tiling entstandene Sperre ausgeschaltet (Regel: "for the rest
  of the phase"). Dazu kennt der Cache-Schluessel (`tiling_key`) keine Phase; ein Drafting-Zustand mit alter Sperre L
  und ein Tiling-Zustand mit echter Sperre L haetten denselben Schluessel bei verschiedenem Wert. Gebaut ist darum
  `with_tiling_start_locks` (`engine/src/tiling_solver.rs`): ausserhalb von Phase Tiling ein Klon mit `tiled_max_row`
  -1 fuer beide Spieler, wie beim echten Uebergang (`game.rs:1421`); in Phase Tiling unveraendert ohne Klon. Eingesetzt
  an `solve_max_tiling_points`, `solve_max_tiling_points_exact`, `solve_round_final_score`,
  `solve_round_final_score_endaware`, `project_max_tiling`, `top_k_tilings` (damit `round5_best_outcome`).
  `chippable_rows` selbst, und damit `chip_policy.rs` und `tiling_enumeration.rs`, ist unveraendert. Die
  `best_first_step*`-Einstiege (echter Tiling-Zug, Phase Tiling) sind nicht beruehrt. Zustand, Record-Feld und P.14
  bleiben, wie sie sind.
- **FEHLBEFUND (registriert 2026-12-19, Nutzer: *"Ja als fehlbefund eintragen"*; siehe Ende par.4i-h-11):** ~~NICHT korrigiert (gehoert nicht zu Weg A, Befund beim Bau):~~ das Flachmerkmal "Chip-Abschliessbarkeit pro
  Musterreihe" (`chippable_tiling_rows`, `serialize.rs`/`self_play.rs`, Filter `ri >= tiled_max_row`, Kommentar
  `round_end.rs:484`) liest die Sperre im Drafting ebenso veraltet. Es ist eine LOESERFREIE Netz-Eingabe; eine Korrektur
  verschiebt die Eingaben aller Netze. Nutzer-Entscheid offen.
- **Tests:** `tiling_lock_ignored_outside_tiling_and_applies_in_tiling` (Drafting, Sperre 4 der Vorrunde, angefangene
  Reihe 2 mit Chips: alle fuenf Einstiege gleich wie mit Sperre -1, der Zustand selbst bleibt 4; vor dem Bau schlug er
  fehl, weil Reihe 2 ueber der Sperre lag) und `tiling_lock_ignored_outside_tiling_and_applies_in_tiling` (dieselbe Stellung in Phase
  Tiling: 0 Punkte, `chippable_rows` leer). `cargo test --release --lib tiling_solver` 53 bestanden.
  Volle Suite `cargo test --release --lib`: 1.064 bestanden, 1 rot: `net_parity_hash_matches_champion_fixture`
  (g3-b18s2 spielt mit der korrigierten Vorschau andere Partien, Hash 5e142eae20f4d6dc -> 6a67b5400a19e6bd; vor Weg A
  war derselbe Test gruen). Erwartete Folge, Fixture neu erzeugt (`MOSAIC_UPDATE_NET_PARITY_FIXTURE` 1) und in frischem
  Prozess ohne Variable gruen.
- **Reihenfolge (Grund: Paarung der b30-Arena):** g3-b18 liest die Loeser-Eingaben und waere nach dem Fix ein
  anderer Spieler; t104/t105 werden je Block gegen t91/t92 gepaart, die VOR dem Fix liefen. Darum wird das Wheel mit
  Weg A erst NACH t104/t105 gebaut und installiert; danach Anker-Invarianz (Erwartung ROT, Punkt 4: Nutzer-Entscheid)
  und die Abnahme an echten Stellungen aus Punkt 6 (Sonde `stale_tiling_lock_in_solver_preview.py`, erwartet 0
  abweichende Zustaende). Ab dann gilt die Fix-Grenze: Kanten von Spielern mit Loeser-Eingaben davor und danach werden
  nicht gemischt.

**8. WHEEL UND ABNAHME (2026-12-19, nach t104/t105, Maschine frei, keine bekannte Nebenlast).**

- **Wheel:** `maturin build --release` aus `1321c799` (Weg A), 36,9 s, installiert.
- **Anker-Invarianz** (`/mosaic-anchor-invariance`, `hv4_anchor`, 10 Partien, 1.763 Schritte): Drift **ROT**, erste
  Abweichung Schritt 0, Feld `/scores[0]` (die Endstaende der Partien weichen ab; `/game_seed` additiv, nicht rot),
  21,8 s (`anchor_drift_wega_wheel_20261219.json`). Konservierung (`--venv`) **GRUEN**
  (`anchor_conservation_wega_20261219.json`). Einzige Engine-Aenderung seit dem gruenen Drift-Lauf auf dem
  Schritt-B-Wheel (`1e3a9030`, 2026-12-18) ist `1321c799`, also Weg A (`git log -- engine/src`). Wie in Punkt 4
  erwartet. **Nutzer-Entscheid:** Anker neu setzen (neues Leitersegment) oder Weg A zuruecknehmen; bis dahin keine
  Elo-Kante ueber die Fix-Grenze.
- **Abnahme an echten Stellungen** (`stale_tiling_lock_in_solver_preview.py`, dieselbe Grundmenge wie Punkt 2:
  `data/window_entity_g3_val.txt`, 100 Dateien, Kontrolle jeder 20., Einheit Drafting-Zustand): von 119.890
  exponierten Zustaenden weichen **0** ab (vorher 31.330, davon `estimated_score` 30.726); Kontrolle 1.558 Zustaende, 0
  Abweichung. Gegenprobe: der im Record GESPEICHERTE `estimated_score` (alter Motor) weicht jetzt in genau 30.726
  Zustaenden vom neu gerechneten ab, derselben Zahl wie die alte Fehlerzaehlung (`stale_tiling_lock_in_solver_preview
  _wega.json`; 412,8 s, 1 Thread).
- **Tests:** Python-Suite 1.428, 1 rot, 5 uebersprungen; rot war `test_every_corpus_io_importer_has_an_absolute_anchor`
  wegen der neuen Sonde `corpus_s0_chip_target_count.py` (relativer Pfad, kein Zusammenhang mit Weg A), behoben,
  Test gruen. Rust-Suite siehe Punkt 7.
- **Folge fuer die Korpora:** alle Records vor `1321c799` tragen in den Loeser-Eingaben die alten Werte; die
  g4-Erzeugung laeuft auf diesem Wheel (`PREREG_entity_g4_experiment_plan.md` par.11d).

### par.4i-h-11 Code-Audit nach Fehlertypen wie Weg A, Tessa-Bruecke ueber Weg A (2026-12-19)

**Auftrag (Nutzer 2026-12-19):** *"Fehlertypen wie a. Solche codestellen die von den regeln/Handbuch abweichen und
vielleicht auch durch Unwissenheit bzgl. Auswirkungen nicht sauber implementiert wurden"*. Acht lesende Sonnet-Agenten
ueber Setup, Drafting, Tiling, Strafleiste, Chips, Wertungsplatten, Spielende, Netz-Eingaben und Suche; Massstab
`docs/engine_manual.md` (das Regelheft-PDF konnte kein Agent rendern). Tragende Stellen vom Koordinator nachgelesen.

**Leiter (Nutzer 2026-12-19, ersetzt den Vorschlag "neues Segment"):** *"dein weg ist daten/wissensvernichtung. ich
wuerde gerne tessa mit einem wheel vor weg a gegen tessa nach weg a antreten lassen."* Register und `ANCHOR_NAME`
bleiben (Segment 2, `hv4_anchor`, hv1 bei 150 Sims = 1000). Bruecken-Artefakt
`models/frozen_champions/v35-b16_prewega`: Modell und Spec byte-gleich `v35-b16`, Wheel aus `ea9c7466` (letzter
Stand vor `1321c799`, Worktree-Build), eigenes venv. Die 10 Golden-Sonden des Oktober-Artefakts treffen darauf 10/10
(0 Abweichungen) und dienen als seine Golden-Probe. Kante: `frozen_referee_match`, Seite A = Tessa auf dem Weg-A-Wheel,
Seite B = Artefakt, 200 Seeds (20261901-20262100) je in beiden Sitzordnungen, 400 Sims beidseits, c_puct 1,5, 14
Prozesse. Gemessen wird nur die DRAFTING-Wirkung: Tiling und Startsetzung einer Netz-Artefakt-Seite loest der Referee mit
dem aktuellen Wheel auf, im Tiling selbst ist die Sperre korrekt. Ergebnis: siehe unten. `hv5_anchor` (eingefroren
2026-12-19, hv4-Rezept auf dem Weg-A-Wheel, Drift und Konservierung GRUEN) wird damit nicht gebraucht; Loeschen nur auf
Nutzer-Wort.

**Befunde:**

1. **Erreichbarkeit mit der falschen Vorratszaehlung (GEMESSEN, gross).** `cell_reachable_mask` und `col_f_max`
   (serialize.rs, Record-Feld) und ihre Rust-Neuberechnung (features.rs Flach-Merkmal und Ebenen-Kanal 76) rechnen mit
   `provocation::remaining_colors`, das Steine in Fabriken und Mondfeld als verbraucht zaehlt; fuer Vollendbarkeit nennt
   `provocation.rs` das selbst die falsche Zahl, Spaltenbauer und `plate_completability_json` nutzen
   `still_reachable_colors`. Sonde `tools/probes/reachability_count_gap.py` (A = Maske, B =
   `plate_completability_json`, dieselbe Zellfunktion; Grundmenge Drafting-Zustaende aus
   `data/window_entity_g3_val.txt`, 100 Dateien, beide Spieler; Einheit Spieler-Zustand bzw. Linie): von 302.116
   Spieler-Zustaenden weichen **183.052** ab; Spalten "vollendbar" A 1.219.316 gegen B 1.661.009; Richtung immer A
   unvollendbar / B vollendbar (Gegenrichtung 0). Je Runde Anteil abweichender Spieler-Zustaende: R1 0,005, R2 0,373,
   R3 0,785, R4 0,965, R5 0,989; Spalten A/B in R5 54.342 / 185.661. Artefakt
   `evaluations/artifacts/reachability_count_gap.json` (452,7 s, 1 Thread, GEBREMST: cargo-Build daneben). Das Netz sieht
   ab Runde 3 fast ueberall "unerreichbar", wo die Spalte noch vollendbar ist. Korrektur aendert die Eingabe JEDES Netzes
   (auch Tessa, Kanal 76): nur mit neuer Formel-Version (`FEATURE_FORMULA_VERSION`, beide Cache-Schluessel) und fuer neu
   trainierte Netze; der Python-Zwilling LIEST das Record-Feld (neural_net.py:993), darum muesste das Feld vor der
   g4-Erzeugung stehen oder neu gerechnet werden. **Nutzer-Entscheid.** Ob das Entity-Netz die Groesse nutzt: ungeprueft.
2. **P.14 Sichtmerkmal:** `tiled_max_row` geht in jeder Phase ans Netz, im Drafting mit dem Wert der Vorrunde
   (features.rs:402/551, neural_net.py:712); dieselbe Wurzel wie Weg A, als Eingabe aber nur Rauschen. Aenderung ist eine
   Netz-Eingabe: **Nutzer-Entscheid**.
3. **Loeser-Vorschau ohne Klemmung bei 0** (tiling_solver.rs:537-578): bewusst (Nutzer: das Netz soll die Strafpunkte
   sehen). Nur die GUI-Anzeige klemmt jetzt (`static/js/app.js`, Vorschau nie unter `-score`); im Browser nicht geprueft.
4. **ST-Blatt kopierte Ego-Felder aus falscher Perspektive** (`net_mcts/tiling_leaf.rs` `copy_leaf_values`):
   `points_forecast`/`opp_points_forecast` und `raw_value`/`other_raw_value` galten fuer den Eigner, am Grenzknoten zieht
   ggf. der Gegner. Behoben (Tausch, wenn die Zieher verschieden sind). Suchwert (`leaf_value`, je Spieler) unberuehrt;
   betroffen waren Denial-Tiebreak (aus) und Diagnose.
5. **`tiling_done` nicht serialisiert:** ein Tiling-Zustand mit fertigem Spieler kam als `[false, false]` zurueck;
   `round_transition::resolve_to_pre_chance` (round_transition.rs:161) liess den Fertigen dann erneut ziehen. Betroffen
   nur Werkzeug-Bindungen mit Tiling-Zustaenden (`advance_after_tiling_json`, `autoplay_to_round5`, Stage-0-Sonde u.a.),
   nicht der Spielpfad. Behoben: additiv geschrieben, wenn ein Eintrag wahr ist (sonst JSON byte-gleich), gelesen mit
   Default; Test `tiling_done_roundtrips_and_stays_absent_when_false` gruen.
6. **Kuppelplatten-Quelle:** `docs/dome_colors.csv` war eine Kopie der Bonuschip-Liste; vom Nutzer am 2026-12-19
   ersetzt. Abgleich gegen `dome.rs` `build_dome_tile_pool`: 18/18 Platten gleich in Reihenfolge und Feldposition
   (weiss = Spezial, bunt = Joker), 3 Bonuspunkte genau auf den Spezialplatten.

**Geprueft und regelkonform oder bewusst:** Setup, Drafting, Strafleiste, Chips, acht Wertungsplatten, Spielende;
Spezialfliese zaehlt nicht als Nachbar ihres Ausloesers (Nutzer 2026-09-14, round_end.rs:332); `current_is_first_next`
(serialize.rs:1660); Phantomsteine in `projected_unplaceable_penalty`; gierige Chipwahl; kein Doppelaufruf von
`apply_end_scoring`.

**Wheel (gebaut 2026-12-19 nach den Arenen):** `maturin build --release` aus `34c70176` (Befunde 4 und 5 aus
`9a35f035`), installiert. Anker-Invarianz, je 10 Partien des Artefakt-Rezepts, Einheit Record-Schritt:
- Drift gegen `hv1_anchor_seg2`: ROT, erste Abweichung Schritt 0, `/scores[0]` (1.763 Schritte), dasselbe Bild wie
  nach Weg A (par.4i-h-10); kein neuer Befund (`anchor_seg2_drift_findings45_20261219.json`).
- Drift gegen `hv1_wega` (hv1 auf dem Weg-A-Wheel): **GRUEN**, 1.756 Schritte Feld fuer Feld gleich; einziges neues Feld
  `/state/tiling_done` (additiv, Befund 5, nicht rot) (`hv1_wega_drift_findings45_20261219.json`). Die Befunde 4 und 5
  bewegen hv1 also nicht.
- Konservierung `hv1_anchor_seg2` (`--venv`): GRUEN, 1.763 Schritte (`anchor_seg2_conservation_findings45_20261219.json`).

Suite: `cargo test --release` 1.065 gruen, 1 rot, 32 ignoriert (Lib-Teil 144 s, gesamt 216 s). Rot war
`net_parity_hash_matches_champion_fixture` (Champion g3-b18s2_leafeu, 3 Partien, 8 Sims): Hash `bb0d904d3d10713e`
statt `6a67b5400a19e6bd`, reproduzierbar. Ursache per Gegenprobe eingegrenzt: Tausch aus Befund 4 herausgenommen ->
Hash unveraendert; `tiling_done` nicht gelesen -> unveraendert; `tiling_done` nicht GESCHRIEBEN -> alter Hash, Test
gruen. Der Champion spielt also Zug fuer Zug dieselben Partien; der Hash laeuft ueber die Record-JSONs, und die
Tiling-Records tragen das additive Feld. Fixture darum bewusst neu erzeugt (`erzeugt 2026-12-19`, Hash
`bb0d904d3d10713e`), im frischen Prozess gruen. Die Commit-Aussage von `9a35f035` "ohne Wirkung auf den Spielpfad"
bleibt damit richtig, fuer Record-Hashes gilt sie nicht. Python-Werkzeugtests (`unittest discover tools/tests`): 1.428
Tests, 1 rot, 5 uebersprungen, 157 s; rot war der Laufzeitblock der Sonde `reachability_count_gap.py` (ohne `s_je_*`),
ergaenzt um `s_je_datei`, Test gruen.

**Entscheid Befunde 1 und 2 (Nutzer 2026-12-19, *"ja, nach den arenen bauen und kontroll-training starten"*):** beide in
EINER neuen Formel-Version, nur fuer Netze mit eigener ONNX-Kennung (Bestandsnetze, Erzeuger g3-b30 und Anker bleiben
bitgleich), `FEATURE_FORMULA_VERSION` steigt. Befund 1: Erreichbarkeit mit `still_reachable_colors`; Befund 2:
`tiled_max_row` ausserhalb des Tilings als -1. Training (Manifest g3-b30s1: `MOSAIC_FEATURES_FROM_RUST=1`): die Planes
werden ueber `json_to_state` neu gerechnet (Kanal 76, `state_planes_from_json`), der Flach-Teil LIEST dagegen `col_f_max`
und `tiled_max_row` aus dem Record (features.rs:1167-1181, :469; Korrektur 2026-12-19, die erste Fassung dieses Absatzes
sagte "aus dem Zustand neu"). Bauplan deshalb: unter der neuen Formel rechnet auch der Flach-Teil ueber `json_to_state`
und den Direktpfad, dann muss das Record-Feld nicht vor der g4-Erzeugung korrigiert werden (Paritaetstest JSON gegen
direkt auf Zufallszustaenden Pflicht). Pruefung:
g3-b30-Rezept mit neuer Formel auf dem g3-Fenster, zwei Seeds, gepaart gegen g3-b30. Bau erst nach den Arenen
(Bruecke, t106, t107), damit alle Kanten auf demselben Wheel laufen.

**Bauplan Formel 2, Feinschnitt (2026-12-19, vor dem Bau; Code gelesen; ergaenzt die Kartierung "Bauplan" weiter unten,
deren Punkte gelten mit: `FEATURE_FORMULA_VERSION` bleibt, Golden-Hash `feature_contract_v1` und examples/benches
unveraendert, Exporter-Schreiber neben `write_input_rescale_metadata`, Wachter beim Warmstart von einem Altnetz):**
- Was sich aendert, und nur das: (B1) Flach-Abschnitt 11 (`achievable_column_fill`, 6 Werte) und Planes-Kanal 76
  (`cell_is_completable`) rechnen mit `provocation::still_reachable_colors(state, current_player)` statt
  `remaining_colors`; beide Zaehlungen lesen nur oeffentliche Felder (Strafleisten, gesetzte Kuppelzellen,
  Gegner-Musterreihen, Phantomzahl; `provocation.rs:594`, `:692`), der Umweg ueber `json_to_state` zieht also
  keine verdeckte Information in die Eingabe. (B2) Sichtwert P.14 (`tiled_max_row`, 2 Werte) ausserhalb von
  `Phase::Tiling` als -1 (Wert 0). Der Serialisierer (`col_f_max`, `cell_reachable_mask` im Record) bleibt Formel 1:
  Alt-Records und Python-Zwilling unberuehrt.
- Traeger: ONNX-`metadata_props` `mosaic.feature_formula` = `2`, nach dem Muster `input_rescale.rs`
  (`read_onnx_input_scaling`, Feld am `Net`, `net.rs:509`): fehlt der Eintrag, gilt Formel 1 (alle Bestandsnetze, auch
  g3-b30 und die Anker, bitgleich); unbekannter Wert oder doppelt = Ladefehler. `features_for_net` reicht die Formel
  des Netzes an den Direktpfad. Damit spielen in einer Arena ein Formel-1- und ein Formel-2-Netz nebeneinander je mit
  ihrer eigenen Eingabe.
- Training: Env-Knopf `MOSAIC_FEATURE_FORMULA` (Default 1, Wert 2), Baustein `engine/py/feature_formula.py` mit
  `feature_formula_config_error` (Formel 2 nur mit `MOSAIC_FEATURES_FROM_RUST=1`, der Python-Zwilling kennt sie
  nicht); die pyo3-Exporte `state_features_from_json`/`state_planes_from_json` bekommen ein optionales Argument
  `formula`, unter Formel 2 rechnet der JSON-Pfad die B1-Werte ueber `json_to_state`, B2 aus der Phase im JSON. Beide
  Cache-Schluessel (`file_cache_key.py`, `corpus_dataset.py::window_cache_key`) bekommen unter Formel 2 einen Zusatz,
  unter Formel 1 bleiben sie byte-gleich. Marker im state_dict (Muster `entity_row_info.py`), der Exporter schreibt
  daraus den ONNX-Eintrag.
- Pruefungen: Formel 1 bitgleich (Bestandstests, Netz-Paritaets-Fixture, Anker-Drift gegen `hv1_wega`); Formel 2:
  JSON-Pfad gegen Direktpfad auf Zufallszustaenden Wert fuer Wert gleich; Formel 2 gegen Formel 1 weicht NUR an den
  B1/B2-Stellen ab; Lade-Fehlerfaelle; Python-Seite: Schluessel unter Formel 1 unveraendert.

**Formel 2 gebaut (2026-12-20):** Module `engine/src/feature_formula.rs` (Leser `mosaic.feature_formula`, fehlt = Formel
1, unbekannt/doppelt = Ladefehler) und `engine/py/feature_formula.py` (Knopf `MOSAIC_FEATURE_FORMULA`, Cache-Zusatz
`+ff2` nur unter Formel 2, Marker, Warmstart-Waechter); `features_for_net` reicht die Formel des Netzes durch,
pyo3-Exporte mit `formula=1`, Exporter `write_feature_formula_metadata` in `export_onnx.py`, `train.py` 14 Zeilen.
Stellen am Wert belegt: B1 flach Index 708-713 (loeserfrei 706-711), B2 flach 791/792 (loeserfrei 789/790), Planes nur
Kanal 76. Scheitert unter Formel 2 `json_to_state`, ist das ein harter Fehler (kein Rueckfall auf `col_f_max`).
Pruefungen, Grundmenge Zustaende aus 14 Zufallspartien (2.216; 1.789 Drafting, 413 Tiling, 14 Ende; alle fuenf
Runden): Formel 2 JSON gegen direkt Wert fuer Wert gleich (flach loeserfrei und Planes auf allen 2.216, mit Loeser auf
jedem 9.); Formel 2 gegen 1 weicht nur an B1/B2 ab (Planes 1.503 von 2.216 Zustaenden, flach B1 167 / B2 132 von 247);
Formel 1 bit-identisch zu den Altfunktionen, `feature_contract_v1` und Netz-Paritaets-Fixture ohne Neuerzeugung gruen;
Cache-Schluessel unter Formel 1 byte-gleich. Suite: `cargo test --release` 1.063 gruen, Python 1.421 gruen (5
uebersprungen); Wheel neu, Anker-Drift gegen `hv1_wega` GRUEN (1.756 Schritte,
`hv1_wega_drift_formula2_20261220.json`).
Nachbesserung vor dem Kontroll-Training: `neural_net.build_model_from_checkpoint` lud mit `strict=False` und liess
den Marker still fallen; der Endstand nach den Rundenbloecken (`round_block_probe.py`) haette ohne Kennung
exportiert. Jetzt legt der Lader den Marker vor dem Laden an (Rundreise an g3-b30s1: ohne Marker Formel 1, mit
Marker Formel 2). Ende-zu-Ende-Beleg (Scratch-Export, `models/` unberuehrt): g3-b30s1 zweimal exportiert, einmal mit
Marker (ONNX traegt `mosaic.feature_formula=2`), einmal ohne. Grundmenge 30 Drafting-Zustaende aus Runde 3 und 4
(zwei g3-Val-Dateien), `net_drafting_policy_states_json_batch` mit 16 Sims und festen Seeds, Einheit Ausgabe je
Zustand: mit gegen ohne Kennung verschieden in 29 von 30; ohne Kennung gleich dem Bestands-ONNX in 30 von 30. Die
Engine liest die Kennung und rechnet fuer dieses Netz Formel 2. Die Kette `entity_g3_b20.ps1 -Cell b31` prueft nach
jedem Export die Kennung und bricht ohne sie ab (die Paritaets-Sonde fuettert beide Seiten mit denselben Merkmalen
und saehe das nicht; HERLEITUNG aus ihrem Aufruf, nicht nachgelesen).

**Bauplan (Kartierung 2026-12-19, Stellen vom Koordinator stichprobenartig nachgelesen):** Kennung je Netz nach dem
Vorbild `mosaic.input_rescale` (gelesen in `Net::build_from_layout`, net.rs:509, Accessor :429), nicht nach
`entity_row_info` (nur nativer Loader). Alle Inferenzpfade rufen `features::features_for_net` (features.rs:2127), dort
wird die Formel des Netzes durchgereicht; oeffentliche Namen bleiben als Wrapper mit Altformel (Golden-Hash
`feature_contract_v1`, examples/benches unveraendert). Training: env-gekoppelter Knopf, in BEIDE Cache-Schluessel nur
wenn gesetzt; `FEATURE_FORMULA_VERSION` bleibt (sie haengt unbedingt an und wuerde jeden Bestands-Cache entwerten).
Python-Zwilling: neue Formel nur mit `MOSAIC_FEATURES_FROM_RUST=1`, sonst Konfigurationsfehler. Export: Schreiber in
export_onnx.py neben `write_input_rescale_metadata`. Warmstart von einem Altnetz braucht einen Wachter.

**Bezugspunkt Tessa = eingefrorenes Artefakt (Nutzer 2026-12-19):** *"unsere ausgangsbasis ist der frozen champ v35-b16.
den muesstest eigentlich immer als referenz hernehmen. haben wir aber nicht gemacht, sondern wir haben live tessa
genommen. das faellt uns nun etwas auf den kopf."* Folgen: (1) `frozen_referee_match` laesst ein NETZ-Artefakt, dessen
Manifest das erweiterte Protokoll deklariert, auch Tiling und Startsetzung auf seinem eigenen Wheel entscheiden (bisher nur
Heuristik-Artefakte; ohne Deklaration war bei Netz-Artefakten nur das Drafting eingefroren). `models/frozen_champions/
v35-b16/manifest.json` traegt die Deklaration (das Oktober-Wheel hat `FrozenWorkerEngine.tiling/start_placement` seit
d880668f). Rauchprobe 2 Partien: "externe Platzierung/Startsetzung: AN", Golden 10/10. (2) t106/t107 laufen als
g3-b30sN gegen das eingefrorene v35-b16 (`tools/chains/g3_b30_frozen_tessa_arena.ps1`, Seeds 20264001-20264200 bzw.
20264201-20264400, je beide Sitzordnungen, 400 Sims, `--force-cross-era` wegen Vertrag 6ef829e5, Auswertung
`tools/probes/referee_arena_summary.py`); die tessa_live-Fassung ist verworfen (t107 auf der Zweitmaschine abgebrochen).
Rauchprobe g3-b30s1 im Referee: nativer Pfad mit Reihen-Info aktiv, S0 aus der Spec (`tiling_value_select` 1). Ob die
Runde-5-Platzierung der Seite A im Referee dieselbe ist wie in `paired_gating`: ungeprueft. (3) Die Bruecke prueft damit
nur noch die alte Naht der tessa_live-Kanten bis Weg A.

**Bruecke ausgewertet (2026-12-19):** v35-b16 auf dem Weg-A-Wheel (Seite A, in-process) gegen das Artefakt
`v35-b16_prewega` (Wheel ea9c7466, Handshake gruen, gleicher Vertrag a1741081). n = 200 Seeds je beide Sitzordnungen,
400 Partien, 400 Sims beidseits. Margin A minus B, Punkte je Partie, gepaart je Seed, 40 Bloecke zu 5 Seeds:
**+5,81 (SE 1,15, z 5,0)**; Siege A 244 von 400. 67 der 200 Seeds enden spiegelgleich. Kennzahlen je Partie (A / B):
Punkte 55,56 / 49,76; volle Spalten 1,11 / 0,79; max. Hoehe 5,72 / 5,50; Teilspalten >= 3 3,23 / 3,21, >= 4 2,38 / 2,23;
Strafpunkte -13,47 / -14,63; Spezial-Freischaltungen 1,72 / 1,14; Platzierungen 16,59 / 16,48. Plattenpunkte gesamt
8,30 / 6,51 (Vertikale Reihen 8,24 / 5,85, Eckplatten 9,57 / 7,70). Laufzeit 6.756 s, 6 Prozesse, 16,9 s je Partie,
GEBREMST (Rauchproben liefen daneben). Artefakte `evaluations/artifacts/bridge_tessa_wega_vs_prewega_s20261901.json`
und `..._summary.json`.
**Einschraenkung, aus dem Code des Laufstands:** die Bruecke lief vor der Referee-Erweiterung; fuer Netz-Artefakte
entschied der Referee Tiling und Startsetzung der Seite B noch selbst auf dem LIVE-Wheel. Gemessen ist damit
Drafting-Suche mit gegen ohne Weg A (Tiling beidseits auf dem Weg-A-Wheel), nicht Tessa-vor gegen Tessa-nach im Ganzen.
Herleitung, ungeprueft gegen das Register: 61 % Siege entsprechen grob +78 Elo. Ob und wie die Kante ins Register
geht (eigener Knoten `v35-b16_wega`), entscheidet der Nutzer.

**Fehlbefund Chip-Abschliessbarkeit (2026-12-19, Nutzer: *"Ja als fehlbefund eintragen"*):** der Befund aus
par.4i-h-10 Punkt 7 ("liest die Sperre im Drafting ebenso veraltet") ist falsch. Beide Wege des Merkmals liefern
ausserhalb der Tiling-Phase eine leere Liste (`chippable_pairs_direct` features.rs:1350, `serialize_chippable_tiling_rows`
serialize.rs:1034, je `if state.phase != Phase::Tiling`); in der Tiling-Phase ist die Sperre die der laufenden Phase
(Ruecksetzen game.rs:1421, Hochsetzen round_end.rs:248-249), der Filter `ri < tiled_max_row` ist dort die Regel. Der
Befund sah den Filter, nicht die Phasenpruefung davor. Kein Nutzer-Entscheid mehr offen. Im Drafting traegt das Merkmal
damit keine Information (immer leer): Bauentscheidung, kein Fehler. Der echte veraltete Lesepunkt bleibt Befund 2
(`tiled_max_row` als Sichtmerkmal, features.rs:402), beschlossen fuer die versionierte Formel. Ein zunaechst gemeldeter
Nebenfund zu hv3 ist ebenfalls falsch: die Sperre (`plate_builder_v3.rs:526`) steht in `chip_preference`, das nur ueber
`tiling_preference` aus `resolve_tiling_step_with_variant` erreicht wird, also nur im Tiling; das Drafting-Routing von
hv3 (`drafting_preference`) liest `tiled_max_row` nicht. Nichts zu korrigieren.

**Zwillingspruefung Oktober-Tessa gegen prewega-Tessa (2026-12-19, Nutzer: *"nicht gegen sondern ob sie gleich sind"*):**
VERSCHIEDEN. `tools/probes/frozen_twin_identity.py`, 24 volle Partien (Seeds 20264501-20264512, je beide Startspieler,
400 Sims), jede Entscheidung beider Sitze beiden Artefakt-Workern vorgelegt, gespielt die Oktober-Antwort. Abweichende
Antworten, Grundmenge Anfragen: Drafting 146 von 2.715 (5,4 %), Startsetzung 6 von 48 (nur Rotation, Schritt 1, in 6
Partien), Tiling 0 von 1.166. Jede der 24 Partien weicht ab, erstmals spaetestens bei Schritt 39; die Drafting-
Abweichungen liegen in den ersten drei Fuenfteln der Partie (39 / 65 / 42), keine danach. Die Golden-Probe (10 Drafting-
Zustaende, 10/10 gleich) war damit KEIN Beleg fuer Gleichheit, nur fuer Konservierung beider Artefakte. Folge fuer die
Bruecke: ihre Seite B (prewega) ist nicht die Oktober-Tessa; die Register-Zeile 2026-12-19 `v35-b16_wega` gegen
`v35-b16` bezieht sich auf das prewega-Wheel. Ursache (welche der Engine-Aenderungen zwischen Oktober-Wheel und
ea9c7466) ungeprueft. 2.607 s, 3 Prozesse, GEBREMST (t106 daneben). Artefakt
`evaluations/artifacts/frozen_twin_identity_v35-b16_vs_prewega.json`.

**t106 ausgewertet (2026-12-19):** g3-b30s1 (in-process, Weg-A-Wheel, S0, nativ) gegen das EINGEFRORENE v35-b16
(Oktober-Wheel, Worker entscheidet Drafting, Tiling, Start; Handshake Cross-Aera, Golden 10/10). n = 200 Seeds
(20264001-20264200) je beide Sitzordnungen, 400 Partien, 400 Sims. Margin A minus B, Punkte je Partie, gepaart je Seed,
40 Bloecke zu 5 Seeds: **+15,94 (SE 1,33, z 12,0)**; Siege A 325 von 400; 66 Seeds spiegelgleich. Kennzahlen je
Partie (A / B): Punkte 65,88 / 49,94; volle Spalten 1,34 / 0,87; max. Hoehe 5,84 / 5,62; Teilspalten >= 3 3,40 / 3,18,
>= 4 2,40 / 2,29; Strafpunkte -14,12 / -13,48; Spezial-Freischaltungen 1,60 / 1,39; Platzierungen 17,37 / 16,23.
Plattenpunkte gesamt 9,76 / 6,52 (Vertikale Reihen 9,84 / 5,58, Mehrfarbige Felder 3,66 / 2,33, Eckplatten 10,41 / 9,55).
Laufzeit 7.108 s, 6 Prozesse, GEBREMST (Zwillingspruefung und Rauchproben daneben). Artefakte
`evaluations/artifacts/g3_b30_frozen_tessa_t106_g3-b30s1_vs_v35-b16_frozen_s20264001.json` und `..._summary.json`.
Register-Eintrag offen bis t107 und Nutzer-Entscheid ueber den Knotennamen der eingefrorenen Oktober-Tessa (der Knoten
`v35-b16` traegt bisher tessa_live-Kanten verschiedener Wheels, par.4i-h-11 Zwillingspruefung).

**t107 ausgewertet (2026-12-19, Zweitmaschine):** g3-b30s2 gegen das EINGEFRORENE v35-b16, Aufbau wie t106, Seeds
20264201-20264400 je beide Sitzordnungen, 400 Partien, 400 Sims. Margin A minus B, Punkte je Partie, 40 Bloecke zu 5
Seeds: **+16,85 (SE 1,03, z 16,4)**; Siege A 329 von 400; 66 Seeds spiegelgleich. Kennzahlen je Partie (A / B): Punkte
66,13 / 49,28; volle Spalten 1,35 / 0,84; max. Hoehe 5,85 / 5,60; Teilspalten >= 3 3,31 / 3,14, >= 4 2,44 / 2,27;
Strafpunkte -14,47 / -13,50; Spezial-Freischaltungen 1,54 / 1,36; Platzierungen 17,35 / 16,10. Plattenpunkte gesamt
10,67 / 7,08 (Vertikale Reihen 10,68 / 5,56, Mehrfarbige Felder 3,82 / 2,38, Eckplatten 10,26 / 8,76). Laufzeit 4.790 s,
16 Threads, Nebenlast auf der Zweitmaschine nicht gemeldet (darum nicht als Planungsgroesse). Pruefsummen der von der
Freigabe geholten Artefakte gleich der `.sha256` der Zweitmaschine. Beide Seeds tragen gleich: g3-b30 schlaegt die
eingefrorene Oktober-Tessa um rund 16 Punkte je Partie.

**Register (Nutzer 2026-12-19):** die eingefrorene Oktober-Tessa ist der eigene Knoten `v35-b16_frozen`@400; t106 und t107
stehen als Kanten g3-b30s1 bzw. g3-b30s2 gegen `v35-b16_frozen` in `evaluations/elo_history.csv`. Der Knoten `v35-b16`
bleibt die lebende Tessa vor Weg A (tessa_live-Kanten, Bruecken-Seite B = prewega-Artefakt).

**Kante Oktober- gegen prewega-Tessa (2026-12-19):** beide Seiten Artefakte mit eigenem Wheel, beide entscheiden Drafting,
Tiling und Start selbst (`tools/chains/tessa_october_vs_prewega.ps1`); A = `v35-b16_prewega` (Wheel `ea9c7466`), B =
eingefrorenes `v35-b16` (Oktober-Wheel), `--force-cross-era`, Golden gruen. n = 200 Seeds (20264601-20264800) je beide
Sitzordnungen, 400 Partien, 400 Sims, c_puct 1,5. Margin A minus B, Punkte je Partie, 40 Bloecke zu 5 Seeds: **-0,65
(SE 1,16, z -0,56)**; Siege A 206 von 400; 88 Seeds spiegelgleich. Kennzahlen je Partie (A / B): Punkte 54,30 / 54,95;
volle Spalten 0,97 / 1,03; Strafpunkte -13,60 / -12,97; Spezial-Freischaltungen 1,47 / 1,37; Plattenpunkte gesamt 7,96
/ 8,07. Die beiden spielen verschieden (Zwillingspruefung, 5,4 % der Drafting-Entscheide), sind aber **gleich stark**.
Laufzeit 6.877 s, 6 Prozesse, GEBREMST (t106 und Auswertungen daneben). Register: Kante `v35-b16`@400 (= prewega-Artefakt,
wie Bruecken-Seite B) gegen `v35-b16_frozen`@400; sie verbindet t106/t107 mit der Leiter. Nebenbefund im Referee: der
Bericht schrieb fuer eine Artefakt-Seite A weder Verzeichnis noch Namen (`seite_a` leer, Name "ArtefaktA"); behoben, die
Seite heisst jetzt nach ihrem Verzeichnis. Artefakt `evaluations/artifacts/tessa_prewega_vs_october_s20264601.json`.

**Umbenennung der Heuristik-Artefakte (Nutzer 2026-12-19, "neue hv-Nummer nur fuer neues Rezept"):** `hv4_anchor` heisst
jetzt `hv1_anchor_seg2`, `hv5_anchor` heisst `hv1_wega`; beide sind das hv1-Rezept. Regel und Tabelle in
`docs/generation_naming.md`; Register-Knoten `Heuristik_hv1_anchor_seg2`, Alt-Name per `ANCHOR_ALIASES` gefaltet. Die
Nennungen oben bleiben im Wortlaut ihres Tages.

### par.4i-h-12 H2 als Standard; Arena S am g3-Netz eingetaktet (2026-12-20)

**H2 Standard** (Nutzer 2026-12-20: *"st in runde 5 kannst nun standardmäßig übernehmen"*). Grundlage: H2-ERGEBNIS in
par.4i-h-5 (+0,52 je Partie, z 2,93, 80 Bloecke, Kostenfaktor 1,00). Umgesetzt in den Specs, nicht als Engine-Default:
ein geaenderter Default verschoebe die Bedeutung aller Altspecs und Artefakte. `models/g3-b30s1_st.spec.json` traegt
jetzt `tiling_leaf_round5` 1 (sonst unveraendert, geprueft), `models/g3-b30s2_st.spec.json` ist neu (Basis-Spec plus
`tiling_leaf_enumeration` 1 und `tiling_leaf_round5` 1). Jede kuenftige Spec mit ST (Erzeuger-Spec g4 nach par.4i-g,
`PREREG_entity_g4_experiment_plan.md` par.11d) traegt H2 mit. Nicht angefasst: eingefrorene Champions
(`models/frozen_champions/*/spec.json`) und Artefakt-Specs gelaufener Arenen.

**Arena S am g3-Netz** (Meldung der Lagebericht-Sitzung g3 auf Nutzer-Wort 2026-12-20: *"melde es der netz-tiling
sitzung, sie soll es eintakten"*). Frage: traegt Arm S (`two_pass_symmetric` 1) am g3-b30 unter ST? S ist nur am g2-Netz
gemessen (`PREREG_entity_g3_experiment_plan.md` par.12b, +5,33 je Partie gegen zwei rohe Paesse); die g4-Erzeugung setzt
S fuer die Haelfte der Partien (`PREREG_entity_g4_experiment_plan.md` par.4c, par.11d). Die Arena laeuft darum VOR der
Erzeugung.
- Kette `tools/chains/entity_g3_b30_s_arena.ps1`: Seite A g3-b30sN mit der Spec von t104/t105 plus H2 (Kette prueft das),
  Seite B dieselbe Spec plus `two_pass_symmetric` 1; dasselbe Netz beidseitig; 200 Paare @400, Block 5, nativ,
  sequential, sechs Kennzahlen plus Runden und Chips. Tags t108 (Seed 1) / t109 (Seed 2), gegreppt frei; Arena-Seeds
  gleich t104/t105 (20261433/34). Spec B laedt in der Engine (Probe-Suche, 64 Sims, 2026-12-20).
- Leseregel: gepoolt 80 Bloecke, B minus A; z >= 2 S traegt, z <= -2 S schadet, sonst kein Nachweis. Kein Elo-Eintrag.
- Kosten: UNGEPRUEFT fuer g3-b30; Kostentor "S unter ST" an g3-b14 Faktor 1,45 (Angabe der Lagebericht-Sitzung aus
  `docs/measured_runtimes.md`, nicht nachgelesen).
- Start: nach dem Kontroll-Training g3-b31 (`-WaitFor logs/g3_b31.status`), auf der Hauptmaschine; ein Seed kann auf die
  Zweitmaschine.

**Zur Kenntnis aus derselben Meldung (kein Auftrag):** t104/t105 (g3-b30 gegen g3-b18) liefen vor Weg A; g3-b18 liest
die Loeser-Vorschau, g3-b30 nicht. Eine Arena g3-b18 auf dem Weg-A-Wheel gegen g3-b30 gibt es nicht; ob der Abstand
von +4,74 je Partie damit kleiner wird, ist offen (Nutzer-Wort).
ENTSCHIEDEN 2026-12-20 (Nutzer: *"nein ist nicht nötig. der champ wurde ohne weg a eingefroren. somit passt der stand
noch."*): keine solche Arena. Der Champion g3-b18s2 ist mit dem Wheel vor Weg A eingefroren; t104/t105 messen g3-b30
gegen g3-b18 in genau diesem Stand.

**ERGEBNIS (2026-12-20): S TRAEGT am g3-b30 unter ST und H2.** Einheit Punkte Margin je Partie, B minus A (mit S minus
ohne S, dasselbe Netz), Grundmenge je Seed 200 Paare = 400 Partien in 40 Bloecken zu 5 Paaren:

| Seed | Tag | Maschine | Margin | SE | z | Siege A : B | Wanduhr |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | t108 | Haupt | +5,50 | 0,82 | +6,7 | 140 : 260 | 4.502 s, 14 Threads |
| 2 | t109 | zweite | +5,81 | 0,97 | +6,0 | 153 : 247 | 7.379 s, 16 Threads |
| gepoolt, 80 Bloecke | | | **+5,66** | **0,63** | **+8,9** | 293 : 507 | |

Gepoolt als Mittel der Seeds (gleiches n), SE aus den Seed-SE. Waechter der Rundenauswertung je Seed 400 von 400.
Specs geprueft: Seite A von t109 = t105-Spec plus `tiling_leaf_round5` 1, Seite B weicht nur in `two_pass_symmetric` 1
ab (Pruefsummen der zurueckgemeldeten Artefakte gegen `g3_b30s_t109.sha256` gleich). t109 lief auf dem Wheel der
zweiten Maschine (pyd a9b3f361..., Quellstand 5d03944b); die Engine-Commits bis HEAD aendern fuer g3-b30 (Formel 1,
Spec ohne DAgger-Knoepfe) das Spiel nicht (HERLEITUNG aus der Commit-Liste, nicht gemessen; beide Seeds gleichgerichtet).
- Je Runde (gepoolt, Netto B minus A): R1 +0,13, R2 +0,08, R3 +0,59, R4 +1,50 (z 4,0), R5 +1,76 (z 4,4). Rundenstrafe:
  R3 +0,43 (z 2,8), R5 -0,65 (z -3,4), ueber die Partie -0,09. Der Gewinn sitzt in R4/R5.
- Sechs Kennzahlen (s1 / s2, ohne S gegen mit S): volle Spalten 1,26 / 1,22 gegen 1,42 / 1,34; Spalten >= 4 2,34 / 2,31
  gegen 2,43 / 2,43; volle Reihen 0,21 / 0,21 gegen 0,22 / 0,23; Strafleiste gesamt 8,44 / 8,79 gegen 8,38 / 8,32;
  Plattenpunkte 12,06 / 10,19 gegen 13,87 / 11,59; eigene Punkte 67,49 / 65,51 gegen 72,99 / 71,32. Je Kriterium
  gleichgerichtet: Vertikale Reihen +1,15 / +1,44, Spezialfelder +1,45 / +0,77, Eckplatten +0,49 / +0,84.
- Kosten: NICHT sauber gemessen. t108 11,26 s je Partie (4.502 s, 400 Partien, 14 Threads, S auf EINER Seite); der
  saubere Vergleichslauf ohne S ist t105 mit 8,97 s je Partie (t104 war GEBREMST, `docs/measured_runtimes.md`), also
  rund Faktor 1,26 je Partie, aber mit anderen Paarungen (t105 g3-b30 gegen g3-b18) und ohne H2; ob t108 Nebenlast
  hatte (Wheel-Bauten der Test-Review-Sitzung am 2026-12-20 vormittags), ist nicht geklaert. Kostentor g3-b14
  (exklusiv): Faktor 1,45. t109 lief auf anderer Hardware und ist nicht vergleichbar.
  NACHGEMESSEN 2026-12-20 (Nutzer: *"ja, kostentor danach laufen lassen"*), Kostentor exklusiv
  (`entity_st_cost_gate.ps1 -Field two_pass_symmetric -Variant b30s`, Netz g3-b30s1, Basis = Seite A von t108, Arena-Seed
  20261401, 10 Paare = 20 Partien je Lauf, @400, 14 Threads, Wheel c0a888fe der Test-Review-Sitzung, keine Nebenlast
  laut Prozessliste): ohne S 10,61 s, S auf EINER Seite 10,80 s je Partie, **Faktor 1,02** (+0,19 s je Partie;
  `st_cost_gate_s1_b30s.json`). Am g3-b30 kostet S also praktisch nichts; der Faktor 1,45 am g3-b14 gilt hier nicht
  (n 20 Partien je Lauf, die Partien beider Laeufe sind verschieden, die Differenz liegt im Bereich der Partielaenge).
Folge: die g4-Erzeugung mit S fuer die Haelfte der Partien (`PREREG_entity_g4_experiment_plan.md` par.4c, par.11d) hat
ihre g3-Messung; ob S fuer ALLE Partien oder fuer die Arena-Specs gilt, ist Nutzer-Entscheid.
**ENTSCHEID (Nutzer 2026-12-20): "S ueberall".** S (`two_pass_symmetric` 1) gilt fuer ALLE g4-Partien (nicht nur die
Haelfte wie bisher in `PREREG_entity_g4_experiment_plan.md` par.4c/par.11d) und fuer die Arena-Specs. Umgesetzt wie H2 in
den Specs, nicht als Engine-Default: `models/g3-b30s1_st.spec.json` und `g3-b30s2_st.spec.json` tragen jetzt
`two_pass_symmetric` 1 (inhaltsgleich mit Seite B von t108/t109 bis auf das explizite `single_pass_other_val` 0, das
dem Default entspricht, `knobs.rs:656`). Jede kuenftige Spec mit ST traegt S mit. Den g4-Plan zieht die
Lagebericht-Sitzung nach.

**ENTSCHEID (Nutzer 2026-12-20): g4-Erzeuger ist g3-b31** (*"ja, g3-b31 als erzeuger."*), statt g3-b30. Grundlage: gleich
stark wie g3-b30 (t110/t111 -0,44 je Partie, z -0,86, par.4i-h-13) und mit Formel 2 dieselbe Merkmalsrechnung wie das
g4-Training. Spec: `models/g3-b31s1_st.spec.json` / `g3-b31s2_st.spec.json` = Netz-Spec plus ST, H2 und S, inhaltsgleich
mit den g3-b30-ST-Specs. UNGEMESSEN: S/H2-Gewinn und Tessa-Kante am g3-b31 (Uebertragung von g3-b30 angenommen); an der
Leiter haengt g3-b31 ueber t110/t111.

### par.4i-h-13 Arena des Kontroll-Trainings g3-b31 (Formel 2): registriert VOR dem Lauf (2026-12-20)

Frage: spielt g3-b31 (Rezept g3-b30, Merkmalsformel 2 nach par.4i-h-11) staerker als g3-b30 (Formel 1)? Freigabe:
Nutzer 2026-12-19 *"ja, nach den arenen bauen und kontroll-training starten"*; Maschine fuer die Nacht freigegeben
(Nutzer 2026-12-20: *"die maschine gehört dir für die nächsten 8h"*).
- Kette `tools/chains/entity_g3_b31_arena.ps1`: Seite A g3-b30sN, Seite B g3-b31sN, Seed gegen Seed; beide Specs =
  eigene Netz-Spec plus `single_pass_other_val` 0, `tiling_leaf_enumeration` 1, `tiling_leaf_round5` 1 (H2-Standard,
  par.4i-h-12), die Kette verlangt beide Specs gleich. Vorab-Pruefung: ONNX von g3-b31sN traegt
  `mosaic.feature_formula`=2, das von g3-b30sN keinen Eintrag. 200 Paare @400, Block 5, nativ, sequential, sechs
  Kennzahlen plus Runden und Chips. Tags t110 (Seed 1) / t111 (Seed 2), gegreppt frei; Arena-Seeds 20261433/34.
- Leseregel: gepoolt 80 Bloecke, B minus A, Margin je Partie; z >= 2 Formel 2 traegt, z <= -2 schadet, sonst kein
  Nachweis. Offline daneben (keine Entscheidungsgroesse): Val-Verluste je Kopf aus den Manifesten gegen g3-b30.
- Reihenfolge der Nacht: g3-b31-Training, dann t110, t111, danach die S-Arena t108, t109 (par.4i-h-12); jede Kette
  wartet auf das Ende-Signal der vorigen.

**ERGEBNIS (2026-12-20): kein Nachweis, Formel 2 spielt gleich stark wie Formel 1.** Einheit Punkte Margin je Partie,
B minus A (g3-b31 minus g3-b30), Grundmenge je Seed 200 Paare = 400 Partien in 40 Bloecken zu 5 Paaren:

| Seed | Tag | Margin | SE | z | Siege A : B | Wanduhr |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | t110 | -0,51 | 0,75 | -0,67 | 201 : 199 | 4.251 s, 14 Threads |
| 2 | t111 | -0,37 | 0,69 | -0,54 | 198 : 202 | 4.349 s, 14 Threads |
| gepoolt, 80 Bloecke | | **-0,44** | **0,51** | **-0,86** | 399 : 401 | |

Gepoolt als Mittel der beiden Seeds (gleiches n), SE aus den Seed-SE kombiniert. Waechter der Rundenauswertung: 400 von
400 Partien je Seed gehen auf. Nach der Leseregel kein Nachweis in beide Richtungen.
- Je Runde (gepoolt, Netto B minus A): R1 -0,04, R2 -0,14, R3 -0,31, R4 -0,22, R5 +0,58 (SE 0,10 bis 0,41, kein |z| >= 2).
  Einzige Auffaelligkeit: Rundenstrafe R3 +0,48 (SE 0,13, z 3,7) fuer g3-b31, in R4/R5 je -0,15/-0,29; ueber die Partie
  -0,05 (z -0,13). Bei 5 Runden mal mehreren Posten ist ein einzelnes z 3,7 als Mehrfachtest zu lesen.
- Sechs Kennzahlen je Seite (s1 / s2, g3-b30 gegen g3-b31): volle Spalten 1,32 / 1,29 gegen 1,21 / 1,30; Spalten >= 4
  2,44 / 2,41 gegen 2,36 / 2,42; volle Reihen 0,22 / 0,23 gegen 0,21 / 0,20; Strafleiste gesamt 8,31 / 8,54 gegen
  8,40 / 8,21; Plattenpunkte 12,91 / 11,10 gegen 12,79 / 10,61; eigene Punkte 69,92 / 68,89 gegen 69,42 / 68,53.
  Je Kriterium keine gleichgerichtete Verschiebung ueber beide Seeds ausser Eckplatten (-0,18 / -0,17).
- Offline (Seed 1, Epoche 4, dieselben 100 Val-Dateien): value_val_brier 0,1730 gegen 0,1729, val_combined 1,2777
  gegen 1,2778, unter der Aufloesungsgrenze.
- Kosten: Kette g3-b31 26.213 s Wanduhr fuer beide Seeds samt Formel-2-Cache (Cache-Bau 00:18 bis 03:13, davon rund
  10 min GEBREMST durch eine Sonde der Lagebericht-Sitzung, 6 Threads).
Lesart (HERLEITUNG): die korrigierten Merkmale (Erreichbarkeit mit dem noch erreichbaren Vorrat, Reihen-Sperre nur im
Tiling) sind ein Korrektheits-Fix ohne messbaren Spielgewinn auf diesem Fenster. Ob g4 mit Formel 2 trainiert, ist
Nutzer-Entscheid (Formel 2 kostet einen eigenen Cache, Formel 1 bleibt fuer alle Altnetze gueltig).
**ENTSCHEID (Nutzer 2026-12-20): "Ja, Formel 2".** g4 trainiert mit `MOSAIC_FEATURE_FORMULA` 2 (Korrektheit vor
gemessenem Nutzen); der Formel-2-Cache dc2ce9873539 deckt das g3-Fenster, das g4-Fenster braucht einen eigenen.

### par.4i-h-14 Stand der Fragen F2 bis F8 (2026-12-23, Durchsicht auf Nutzer-Frage *"wollen wir die fragen nicht beantworten?"*)

| Frage (par.4i-h-8) | Stand | Beleg |
| --- | --- | --- |
| F2 Ort der Verknuepfung | beantwortet: Reihen-Info auf den Token traegt | par.4i-h-8, g3-b30 |
| F3 welche der 92 Loeser-Werte tragen die Luecke | entfaellt: die Luecke ist zu, g3-b30 schlaegt ohne Loeser-Eingaben g3-b18 (+4,74, z 7,4) | par.4i-h-8 |
| F4 Streuung im Tiling | Runde 5 gemessen: die Wahl per Wertkopf verloere 1,65 / 1,81 Punkte je Stellung, die Bestandswahl 0,05 (n 1.929 Stellungen). Runde 1 bis 4: WIDERLEGT 2026-12-24, das Netz unterschaetzt die nicht gewaehlten Abschluesse nicht (D -0,010, CI bis +0,012, n 2.500 Stellungen); keine Streuung beim Legen | `PREREG_entity_g4_experiment_plan.md` par.7 Nr. 9, `PREREG_tiling_choice_exploration.md` |
| F5 Maximum-Verzerrung an ST-Blaettern | ENTFAELLT 2026-12-25, nicht gemessen: die Erzeugung laeuft ab g5 ohne ST (Nutzer 2026-12-25: *"st verwenden wir nicht mehr in der erzeugung"*) | `PREREG_entity_generation_cost.md` par.14 |
| F6 Laufzeit-Argument | ST- und S-Preis gemessen; der Arm mit Loeser-Eingaben fehlt und aendert nichts mehr, die Linie nutzt sie nicht | ebd. par.2b |
| F7 Information oder Warmstart-Erbe | die Luecke ist zu; ob das Netz ohne das Erbe auskommt, zeigt nebenbei der geplante Kaltstart g4-b04 (Eingang ohne Loeser-Werte) | `PREREG_entity_g4_experiment_plan.md` par.12 |
| F8 was heisst fertig | beim LEGEN entscheidet der Loeser noch in Runde 5 (`tiling_step.rs`, S0 nur Runde 1 bis 4). Vorschlag des Koordinators: dort lassen, siehe F4 | gelesen 2026-12-23; Suche, GUI und Referee NICHT geprueft |

### SR5 in der Champion-Spec eingeschaltet (2026-12-28)

**In der GUI-Spec seit 2026-12-30 wieder aus**, damit sie der gemessenen Form gleicht (`PREREG_difficulty_levels.md` par.29); kommt in die geplante siebte Stufe.

Nutzer 2026-12-28: *"das wurde ja schon getestet. nur nie eingeschalten."* `models/g4-b20s2_leafeu.spec.json`
traegt `round5_tiling_enumeration` 1. Grundlage: Offline-Messung par.4i-c (nie schlechter) und die Regelbedingung
fuer SR5 ohne Arena (par.4i-g-1). Kuenftige Linien-Specs uebernehmen das Feld; eingefrorene Champions und
Artefakt-Specs gelaufener Arenen bleiben unveraendert.

**Oberflaeche und Schiedsrichter (Nutzer 2026-12-28: *"Ja, nachruesten"*):** `py.rs::ai_tiling_step` und beide
Tiling-Stellen in `referee.rs` lesen das Feld ueber `round5_enumeration_applies` (`tiling_config_step.rs`).
Bau: Commit `d9e80110`. Wirkung erst mit einem Wheel, das den Stand enthaelt: die Netz-Stufen der Oberflaeche
spielen laut `models/play_engines.json` mit dem eingefrorenen Wheel ihres Netzes (Sumsi: 2.0.0).
`champion_gui_spec.GUI_UNWIRED` fuehrt das Feld deshalb weiter.

**Funktionspruefung (2026-12-28, privates Wheel aus `d9e80110`, Erweiterung SHA-256 `7a0dbf31812248cc...`):** 42
Rundenend-Stellungen aus 39 Partien der Arena t164, Champion-Spec mit und ohne das Feld. Die Endmarge nach dem
Ausspielen ist mit Feld in 42 von 42 gleich dem Blattwert des Runde-5-Loesers (Rundenpunkte plus Wertungsplatten),
ohne Feld in 40 von 42; in den 2 abweichenden Stellungen ist der eigene Endstand mit Feld hoeher, nie niedriger.
`PyGame` (`ai_step_net_json`) und `FrozenWorkerEngine.tiling` enden in allen 42 mit und ohne Feld auf denselben
Endstaenden. **Nicht geprueft:** der Zweig in `referee.rs::advance_to_decision` (von Python aus nicht an einer
vorgegebenen Stellung aufrufbar).

**Laut der Sitzung, die den Stand gebaut hat (nicht selbst nachgefahren):** 598 Rust-Tests gruen, Champion alt
gegen neu ohne das Feld 20 Partien gleich, Anker-Konservierung gruen; Drift gegen `hv1_wega` rot (1 von 10
Partien ab Runde 5), Gegenprobe mit altem `round5.rs` gruen, also aus der Loeser-Korrektur Review Nr. 4, nicht aus
diesem Feld.

**Luecke in der Wahlgroesse (2026-12-28, Code gelesen; Haeufigkeit im Absatz darunter):** `completion_final_score`
(`tiling_enumeration.rs`) ist Rundenpunkte plus Endwertung, ohne Strafleiste. Nach dem Tiling schiebt
`execute_end_tiling` (`game.rs`) aber nicht mehr platzierbare Musterreihen auf die Strafleiste
(`round_end.rs::process_unplaceable_rows`), und welche Reihen das trifft, kann vom gewaehlten Abschluss abhaengen
(zwei Musterreihen teilen sich eine Kuppelreihe). Zwei Abschluesse mit gleicher Wahlgroesse koennen dann
verschiedene Endstaende haben. Der Bestand (`round5_best_outcome`) rechnet laut Doc-Kommentar dieselbe Groesse.
"Nie schlechter" aus Schritt 1 (2026-12-15) ist in dieser Groesse gemessen, nicht im Endstand nach Strafen.

**Gezaehlt (2026-12-28):** n 830 Bretter (415 Stellungen am Beginn des Runde-5-Tilings aus den Partien der Arena t164,
je beide Spieler; die Stellungen entstehen durch jeden legalen letzten Drafting-Zug), Einheit Punkte Endstand nach
`EndTiling` und Endwertung. Drei Wahlen, Schritt fuer Schritt ausgespielt:

| Wahl | Endstand Mittel | ms je Entscheid | ms je Brett | laengster Entscheid |
|---|---|---|---|---|
| Bestand (`best_first_step_exact`) | 68,230 | 7,1 | 42 | 0,07 s |
| Durchzaehlen (SR5, adaptiv) | 68,424 | 24,4 | 144 | 8,2 s |
| Durchzaehlen mit Strafleiste | 68,424 | 26,7 | 157 | 8,6 s |

Durchzaehlen mit Strafleiste gegen ohne: 0 von 830 Brettern verschieden (Luecke hier nie wirksam; nach der
Dreierregel hoechstens rund 0,4 % der Bretter). Durchzaehlen gegen Bestand: 21 Bretter besser (Summe 161 Punkte,
Maximum 20), keines schlechter; unvollstaendige Aufzaehlungen 0. Lauf: voruebergehender Probe-Test in einer privaten
Kopie von `d9e80110` (nicht im Repo), ein Thread, 286 s; daneben lief nur der GUI-Server, die Zeiten gelten als
Vergleich der Spalten. Die uebrigen Standard-Kennzahlen sind nicht erhoben: verglichen wird nur das letzte Tiling
eines Bretts.

**Strafleiste aufnehmen (Nutzer 2026-12-28: *"ja, nimm die Strafleiste mit auf"*):** `completion_final_score` zaehlt
die Strafe der Reihen ohne Platz mit (`unplaceable_row_penalty` ueber `process_unplaceable_rows`); der Bestand-Loeser
bleibt unveraendert. Bau: Commit `60c8c718` (auf dem Stand nach dem Rueckbau der Huelle), mit einem neuen Test und
CHANGELOG-Zeile; kein Versionsbump (2.0.0 deckt es ab). Die Funktion waehlt auch den bewerteten
Abschluss im Runde-5-Blatt der Suche (`tiling_leaf_round5`); dort ist die Haeufigkeit nicht gezaehlt.
Anker-Pruefung mit dem naechsten Wheel-Bau.
