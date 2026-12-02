<!-- STATUS: OFFEN | Frage: Kann das Netz das Tiling uebernehmen (Abschlusswahl, Steine, Chips) statt des Loesers? | Beleg: S0 (Abschluss per Netzwert, Runde 1-4) neutral im Ausgang, 204:196, Margin +0,94 bei Block-SE 0,87, verschiebt Chips nach Runde 5; Standard der Linie (par.4i, par.10.21). S0 nicht in GUI und Referee verdrahtet, im Self-Play ungeprueft; S1-S4 nicht gebaut; S1 parallel zum g2-Training, begleitet das g2-Netz nach bestandenen Abnahmen (Stammdatei par.9b R3, 2026-12-02). -->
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
- **S4:** Self-Play-Generation mit Netz-Tiling in den Records. Dabei fallen die beiden Loeser-Eingaben weg (`estimated_score`, `features.rs:1407`, und die Tiling-Projektion, 90 Werte, `features.rs:600-632`): sobald das Netz legt, zeigen sie, was der LOESER tun wuerde, nicht das eigene Tiling (Nutzer 2026-12-01: *"ja. brauchen wir dann ja nicht mehr. wird dann nur noch im gui spiel verwendet"*). Neue Eingabebreite, Eingabeschicht startet frisch; Arena mit gegen ohne. Der Loeser bleibt fuer die Anzeige in der GUI (und fuer den Anker hv1).
Runde 5: es gibt KEINEN exakten Loeser (Nutzer 2026-12-01, Korrektur; Drafting in Runde 5 sucht das Netz, Spec `r5_net_solver` 0). Das Tiling in Runde 5 waehlt heute `best_first_step_round5` (`tiling_solver.rs` um 1131-1142): aus den nach RUNDENpunkten vorsortierten Top-K-Abschluessen (`MAX_TILING_LEAVES`) den mit hoechster Summe aus Rundenpunkten und Endwertung, unter Knotenbudget; das ist abgeschnitten, nicht exakt. Weil die Partie nach dem Tiling in Runde 5 endet, sind die Blaetter dort terminal: eine Minisuche kann jeden Abschluss mit der echten Endmargin bewerten, ohne Wertkopf. Runde 5 gehoert damit in Ast N (eigene Stufe, Blattwert = echte Margin).
Aktionsraum am Ende rund 415 -> 467, damit alle Caches neu (NUM_ACTIONS im Cache-Schluessel). Ein
groesseres Netz ist laut Herleitung nicht erkennbar noetig; Pruefung erst bei Unteranpassung in S1.

**S0 ENTSCHIEDEN (Nutzer 2026-12-01: *"ja, S0 wird Standard der Linie"*, nach par.10.21: 204:196, Margin +0,94, Block-SE 0,87; spart Chips in R2-R4 und holt in R5 +1,96 Tiling-Punkte):** die Netz-Wahl des Tiling-Abschlusses in Runde 1-4 ist Standard der Entity-Linie; Linien-Spec ab jetzt `models/entity_line_tiling_s0.spec.json` (R2-Sims plus `tiling_value_select` 1). Damit entfallen fuer die Linie in Runde 1-4 die Tiling-Zweige Spaltenbau/Vorzug, Plattengewicht, Huelle im Tiling und der alte Netz-Stichentscheid. Nicht verdrahtet sind S0 in `py.rs` (GUI) und im Referee (Agentenbefund). Runde 5 bleibt beim Bestand; die Chips, die S0 spart, setzt dort der Bestand ein.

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
