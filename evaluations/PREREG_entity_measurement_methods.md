<!-- STATUS: ENTSCHIEDEN | Frage: Welche Offline-Metriken und Varianzreduktionen machen Such- und Wertknopf-Entscheide der Entity-Linie billiger als die Arena allein? | Beleg: Glueckskorrektur nach dem AIVAT-Muster spart keine Partien, Varianzverhaeltnis 1,01 und 1,18 (par.10.19). Orakel-Metriken nicht gebaut, als Wiedervorlage in PREREG_entity_net_tiling.md verschoben (par.11, Abschluss 2026-12-02). -->
# Entity-Linie: Messverfahren (Offline-Metriken, Varianzreduktion)

## par.0 Herkunft und Zaehlweise

Ausgelagert am 2026-12-01 aus `PREREG_entity_search_generations.md` (Stammdatei der
Entity-Linie), Text unveraendert verschoben. **Die Absatznummern sind die der Stammdatei
und linienweit eindeutig**: ein `par.X`, das hier nicht steht, steht in der Stammdatei oder
in einer Schwester-Prereg; der Wegweiser ist Stammdatei par.4a. Verweise im Baum auf
`PREREG_entity_search_generations.md par.X` loesen ueber diesen Wegweiser auf.
Messkonvention ("SPRT wie Tor 1"): Stammdatei par.7a.

## par.4h Verlaessliche Offline-Metriken fuer Such- und Wertknoepfe (registriert 2026-12-01, nicht gebaut)

Zweck: Ast T und jede Wert-Aenderung brauchen eine billige Vorauswahl, weil die Arena bei n = 400
um 5,75 Prozentpunkte streut (CLAUDE.md). Stand laut Projektgedaechtnis (2026-07-28, Netze
v14-v18, 2D-Aera, NICHT in dieser Sitzung geprueft): Policy-Metriken gegen ein Orakel aus tiefer
Suche (`prior_mass_on_oracle_top3`, `kendall_tau_policy_vs_oracle_q`) sagten die Arena 7 von 7
voraus, Wertmetriken nur 4-5 von 7, `value_r2` erst ab einer Luecke von rund 0,015. Die Werkzeuge
(`tools/oracle_metrics.py`, `tools/offline_vs_arena.py`, `tools/build_frozen_oracle_labels.py`)
liegen seit dem Destillat nicht mehr im Baum, nur in der Git-Historie.

**Reihenfolge (Nutzer 2026-12-01: *"davor bauen wir aber bitte das tiling netz. evtl. bekommen wir
dann auch mehr aktionen oder ein groesseres netz"*):** die Orakel-Metriken (1)-(4) kommen NACH dem
Netz-Tiling, weil Aktionsraum und Netzgroesse sich dabei aendern koennen; die Glueckskorrektur
(Absatz unten) ist davon unabhaengig und laeuft vorher (Nutzer: *"ja mach das"*).

Plan: (1) Werkzeuge aus der Historie zurueckholen und auf 415 Aktionen und das Entity-Netz
heben; (2) neues Orakel auf korrigierten Stellungen (K1-K8), Quelle nicht unter den Bewerteten;
exakte Loeser gibt es nicht (auch nicht in Runde 5, Nutzer 2026-12-01); Orakel ist ueberall tiefe Suche, im Tiling von Runde 5 mit terminalen Blaettern (echte Endmargin); (3) fuer
SUCHknoepfe die Metrik auf der Suche statt auf dem rohen Netz rechnen (Zug der Suche mit Knopf X
gegen Orakelzug), damit Ast T sie nutzen kann; (4) Validierung gegen die vorhandenen
Entity-Arenen (par.10.9, par.10.17, Ast R, Ast H) und die historischen Paare; erst danach als
Vorauswahl verwenden. Ersetzt die Arena nicht.

**Varianzreduktion der Arena selbst (Nutzer 2026-12-01: *"wir kennen ja die varianz/zufall je
spiel, das koennen wir statistisch sicher sauber beruecksichtigen"*):** schon im Bestand sind
gepaarte Seeds (gemeinsame Zufallszahlen), Block-Bootstrap und SPRT. Zusaetzlich zu pruefen: (a)
Margin als Zielgroesse neben Sieg/Niederlage (mehr Information je Partie; NICHT die eigenen Punkte,
Nutzer 2026-12-01: *"punkte heisst nicht sieg. margin schon"* -- hohe eigene Punkte koennen mit
einer Niederlage einhergehen, die Margin hat dasselbe Vorzeichen wie der Sieg); (b)
Glueckskorrektur nach dem AIVAT-Muster (Poker): an jedem Zufallsereignis (Beutel-Auffuellen,
Stapelzug, Chip-Aufdecken) den Wertsprung "nach dem Ereignis minus Erwartung ueber alle
Ausgaenge" mit einem festen Wertnetz schaetzen und vom Ergebnis abziehen; erwartungstreu, solange
die Erwartung ueber die Ausgaenge richtig gebildet wird (Aufzaehlen oder Stichprobe), wirksam in dem
Mass, in dem das Wertnetz den Zufall erklaert; (c) Kontrollvariablen (Startspieler, Plattenzug).
Gewinn je Verfahren wird an vorhandenen gepaarten Arenen gemessen (Varianz der Blockmittel mit und
ohne Korrektur), bevor es eine Entscheidung traegt.

## par.10 Ergebnis

### par.10.19 Glueckskorrektur (AIVAT) (2026-12-01, Agent)

Auftrag par.4h Punkt (b), Nutzer 2026-12-01; Zielgroesse Margin (eigene minus Gegnerpunkte),
daneben Sieg. Werkzeug `tools/arena_luck_correction.py`, Bindungen `py.rs`
`PyGame.from_state_json_exact` / `PyGame.resample_hidden` und `lib.rs`
`net_heads_states_json_batch` (rein additiv; `cargo test --release` 915 gruen, Fixture
`net_parity_hash_matches_champion_fixture` gruen ohne Neuerzeugung, Anker `hv4_anchor` Drift und
Konservierung GRUEN; Eintrag in `docs/architecture_reference.md`, Informationsvernichtung).

**Zufallsereignisse (Code):** Spielaufbau `state.rs` setup_new_game (:823-857, Beutel, Chips,
Auslage, Stapel; Wertungsplatten `py.rs` PyGame::new :166); Rundenuebergang `game.rs` next_round
(:1561-1565 Auslage vom Stapel auffuellen) und `state.rs` setup_new_round/fill_factories
(:900-917, :751-818; Turm-Nachfuellung draw_with_refill :639-651; Chips aus dem Pool :806-808);
Startkuppel mit Nachlegen `game.rs` :717-722; Stapelzug `game.rs` execute_draw_stack_peek :243.
Eine Auslagenkuppel im Drafting legt NICHT nach (`game.rs` :110), das Nachlegen faellt in den
Rundenuebergang. Der Partie-RNG ist vom Such-RNG getrennt; eine Arena-Partie laesst sich mit
`game_seed` und den Log-Zuegen nachspielen (`tools/analyze_game_log.py`; K2-Zeilen "hoert auf zu
ziehen" werden fuer den Replay entfernt, Tor aus; Rueckleg-Reihenfolge: der Knoten waehlt nur die
erste Platte, `game.rs` ChooseDrawStackSlot, also r Kandidaten, gesucht bei Abweichung).

**Methode:** je Ereignis c = M(nach) - mean_k M(Ausgang k), K = 16, Seeds aus `game_seed`,
Ereignisindex, k (Basis 20261219). Ausgaenge: frische Partie gleichen Startspielers (Aufbau);
Beutel, Chip-Pool und unbekanntes Stapel-Praefix neu gemischt (Rundenuebergang); Praefix neu
gemischt, bedingt auf den Typ der obersten Platte (Startkuppel, Stapelzug). M = 50 * (atanh(points)
- atanh(opp_points)) des festen Netzes g1 `alphazero_entity-g1k_brierbest.onnx` (Ziel
tanh(Punkte/50), `engine/py/corpus_dataset.py`), Sieg ueber (value+1)/2. Erwartungstreue: je
Ereignis E[c | alles ausser den verdeckten Reihenfolgen] = 0, wenn die Ausgaenge aus der wahren
bedingten Verteilung kommen und kein Zug von der verdeckten Reihenfolge abhing (die Suchen mischen
Stapel und Chips neu, `net_mcts.rs` determinize_hidden_information; den Beutel zieht innerhalb einer
Runde niemand); das gilt fuer jedes feste M, auch ein nicht spielendes. Falle beim Bau:
`tiling_done` wird nicht serialisiert (`serialize.rs` :1030), die Stichprobe beendet das Tiling
des Gegners deshalb noch einmal; vorher waren die Rundenterme verzerrt (Rauchprobe, verworfen).

**Ergebnis** (n = 250 bzw. 290 Partien, Grundmenge Partien der Arena, Einheit Punkte Margin je
Partie aus Sicht A bzw. Siegquote; Block-SE ueber 25 bzw. 29 Bloecke a 5 Paare):

| Arena | roh Margin (Block-SE) | korrigiert (Block-SE) | Varianzverh. | Sieg roh / korr. (SE) | Varianzverh. Sieg |
| --- | --- | --- | --- | --- | --- |
| g1+AB gegen g1, `luck_correction_paired_g1k_ab_vs_g1k_s20261711.json` | +0,82 (1,11) | +0,32 (1,12) | 1,011 | 0,492 / 0,492 (0,023 / 0,024) | 1,063 |
| g1_best gegen g1, `luck_correction_paired_g1k_best_vs_brierbest_s20261701.json` | +1,50 (1,23) | +1,14 (1,33) | 1,179 | 0,507 / 0,505 (0,028 / 0,029) | 1,059 |

**Verdikt: die Glueckskorrektur mit g1 als M spart keine Partien** (Varianzverhaeltnis 1,01 und
1,18; gesparte Partien 0). Die Gluecksumme je Partie streut mit SD 10,2 bzw. 10,1 Punkten, ist aber
mit der Margin unkorreliert (Partie-Ebene r = -0,02 bzw. -0,05; je Ereignisart Aufbau, Startkuppel,
Stapelzug, Rundenuebergang alle |r| < 0,09). Plausibilitaet erfuellt: Gluecksumme fuer A im
Blockmittel +0,50 (SE 0,59) bzw. +0,36 (SE 0,49); Brett 0 je Partie -0,02 (SE 0,65) bzw. +0,56
(SE 0,59); roh reproduziert par.10.17 (+0,82, Block-SE 1,11). Replay voll 247/250 bzw. 289/290 (Rest:
Chip-Vollendung nicht nachspielbar, Terme bis zum Abbruch gezaehlt), Endstaende 0 Abweichungen.
Diagnose (Nebenbefund, nicht vorregistriert): lineare Rueckskalierung 50*(points-opp) 0,976 /
1,163; kreuzangepasster Koeffizient beta statt 1 (je Block aus den uebrigen Bloecken) 0,967 / 1,019;
Tessa (`alphazero_v35-b16_brierbest.onnx`) als M 1,182 / 1,245, Sieg 0,894 / 1,024 (Artefakte
`*_m_tessa.json`). Kein Verfahren erreicht eine nennenswerte Ersparnis.

Deutung (HERLEITUNG, ungeprueft): die Netze unterscheiden die Ausgaenge eines Zufallsereignisses,
aber diese Unterschiede sagen den Partieausgang nicht voraus; die Margin-Streuung kommt in diesen
Arenen aus dem Spielverlauf, nicht aus den einzelnen Ziehungen (die gepaarten Seeds nehmen den
gemeinsamen Teil ohnehin heraus). Deckt sich mit `PREREG_luck_adjusted_value_targets.md` par.6/par.8: dort erklaerte das vom Netz gesehene Glueck an den Rundenuebergaengen R2_z = -0,017 der Ergebnisvarianz (OLS-beta 0,17); hier liegt der kreuzangepasste Koeffizient bei 0,14. Laufzeit gemessen, neben GPU-Training einer anderen Sitzung:
37,0 s / 39,8 s Wanduhr, 10 Prozesse, 0,15 / 0,14 s je Partie (Tessa-Diagnose 36,5 s / 42,7 s).


## par.11 Abschluss (2026-12-02, Nutzer: *"1 und 2 schliessen"*)

AIVAT ist gemessen und spart nichts (par.10.19). Die Orakel-Metriken (par.4h, Punkte (1)-(4)) sind nicht gebaut und
standen ausdruecklich NACH dem Netz-Tiling; sie gehen als Wiedervorlage nach `PREREG_entity_net_tiling.md` (par.12).
