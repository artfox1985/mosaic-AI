<!-- STATUS: ENTSCHIEDEN | Frage: Wie viele Generationen braucht das Entity-Netz unter der Gumbel-Suche @400, um Tessa @400 einzuholen, nachdem die bekannten Sicht- und Perspektivfehler und das blinde Ziehen korrigiert sind? | Beleg: ZWEI Generationen: g2 schlaegt die Live-Tessa nach par.7 (g2-b28 +2,69 je Partie, z 3,81, 800 Partien), g3 baut aus (g3-b06 +11,83, z 20,0); Promotion und Restpunkte in PREREG_entity_g4_experiment_plan.md (par.11). -->
# Entity-Netz unter der Gumbel-Suche: Generationen bis Tessa

## par.1 Auftrag

Nutzer 2026-11-30, nach der Frage, wie Tessa zu korrigieren oder weiter zu optimieren sei:
*"wenn wir sowieso ein neues netz machen muessen, dann nehmen wir das entity netz und werfen
unsere suche darueber. [...] mal schauen wieviel generationen wir brauchen damit wir tessa das
wasser reichen"*. Dazu: *"erste generation aus dem korrigiertem tessa korpus"*, mosaic-rAI ist
archiviert, die Arbeit laeuft in diesem Repo. Zum blinden Ziehen vom Stapel (Push-your-luck) als
Zufallsknoten: *"ist das beruecksichtigt"* (Antwort par.2.4: nein, es wird K6).

Damit ist das Projektende vom 2026-11-28 fuer diese Linie aufgehoben (Nutzer-Entscheid). Tessa
= v35-b16 bleibt Champion, bis ein Kandidat sie nach `docs/promotion_checklist.md` absetzt.

## par.2 Ausgangslage (geprueft 2026-11-30)

### par.2.1 Suche und Netz

- Tessas Suche ist Gumbel-AlphaZero: `USE_GUMBEL_SEARCH = true` (`engine/src/net_mcts.rs:5064`;
  der Doc-Kommentar darueber sagt noch "Standardmaessig AUS", das ist veraltet). Wurzel
  Gumbel-Top-m plus Sequential Halving, in der Tiefe deterministische Auswahlregel, Policy-Ziel
  completed-Q.
- Je Zugsuche EINE determinisierte Welt: `DETERMINIZE_ROOT_HIDDEN_INFO = true` (`:2584`),
  `NUM_DETERMINIZATIONS = 1` (Getter `num_determinizations`, `MOSAIC_NUM_DETERMINIZATIONS`).
- Das Entity-Netz (`MosaicEntityNet`) laedt in die Suche ohne Engine-Aenderung und schlug
  ueberwacht trainiert @400 das 2D-Netz auf denselben Daten, 474:326 Partien, Block-z +6,05,
  +5,96 Punkte je Partie (`PREREG_entity_attention_architecture.md` par.11); kalt gegen Tessa
  22:58 (par.12, Diagnose, kein Tor).
- Inferenzkosten des trainierten Entity-Netzes bei Batch 1: 1,76-fach `fs_2d` unter tract 0.23,
  4,6-fach unter 0.21 (`PREREG_entity_attention_architecture.md` par.7c). main steht auf
  `tract-onnx = "0.21"` (`engine/Cargo.toml:18`), der Wechsel liegt auf Branch `tract-0.23`
  (vorhanden, `git branch --list`); dort ist Tessas Paritaets-Fixture rot.

### par.2.2 Bekannte Fehler im geteilten Weltmodell (symmetrisch, darum fuer die Arena unsichtbar)

1. **Startsetzung aus der falschen Sicht.** `start_placement_priors` (`net_mcts.rs:9471`) ruft
   `features_for_net(net, state)` ohne Sichtwechsel (`:9481`); der Nicht-Startspieler setzt aber
   zuerst. Der Record schreibt `player` = `recorded_player` = `current_player` = Startspieler
   (`self_play.rs:2117`, `:2275`). Folge (HERLEITUNG, ungemessen): das Netz lernt die Startwahl
   des Nicht-Startspielers aus der Sicht des Gegners. Erstbefund `PREREG_ppo_entity_training.md`
   par.8a; Nutzer-Entscheid damals "nicht fixen", ueberholt durch par.1.
2. **Vorderseiten-Leck im Stapelzug.** "Aufhoeren" und "Waehlen" sind in der Engine EIN Zug
   (`generate_draw_stack_moves`, `game.rs:463-497`); die Vorderseiten sind laut Regel erst nach
   dem Aufhoeren bekannt (`docs/engine_manual.md:84-87`). Erstbefund
   `PREREG_stack_top_feature.md` par.16. **Berichtigt 2026-11-30 (Kartierung K2-K4):** der
   Rotationsfilter selbst leckt NICHT, Rotation 0 ist immer legal (`dome.rs:178-180`), die
   Liste (Platte, Slot) haengt also nicht an der Vorderseite. Die Lecks sind: (a) `chosen_id`
   im Zug, mit dem Suche, Heuristik und Aufloeser die Vorderseiten auswerten; (b)
   `determinize_dome_pool` laesst `pending_stack_draw` unberuehrt (in `state.rs` nur Feld und
   Initialisierung, `:94`, `:580`), eine Wurzel mitten im Zug sieht die echten Vorderseiten;
   (c) die Kuppelstapel-Maske im Netzeingang verraet per Differenz die gezogenen Designs
   (`features.rs` um `:1283-1290`, Agenten-Befund, Vorbild `batch_env.rs::hide_drawn_plate_identities`);
   (d) UI-JSON (Punkt 4).
3. **Bekannte Stapelplatten fehlen im Suchpfad.** Die Herkunft gezogener Platten aus dem eigenen
   Rueckgabeblock (`top_of_pool_returner`) gibt es nur in `batch_env.rs` (3 Treffer, sonst
   keiner in `engine/src`). Suche und Netzeingang des Suchpfads kennen sie nicht.
4. **Anzeige-Leck.** `serialize.rs:420-423` serialisiert `pending_stack_draw` mit voller
   Vorderseite, sobald eine Platte gezogen ist; die Anzeige zeigt sie dem menschlichen Spieler
   vor dem Aufhoeren (eingetreten in Partie g07).

### par.2.3 Tessa-Korpus

`data/selfplay_v35-b16-policy-s400_*`: 400 Dateien (gezaehlt 2026-11-30), laut STATUS Abschnitt
4 zusammen 4.000 Partien @400, Rezept `models/entity_gen1_tessa.recipe.json`. Er traegt Fehler 1
(Start-Records) und, wo gezogen wurde, die Aktions-IDs vor K2.

### par.2.4 Blindes Ziehen (Push-your-luck)

Regel (`docs/engine_manual.md:83-91`): jeder Zug vom Stapel kostet 1 Punkt (nicht unter 0), die
Rueckseite zeigt nur den Typ (Wild oder Spezial), nach dem Aufhoeren werden die Vorderseiten
aufgedeckt, eine Platte wird gesetzt, der Rest geht in frei gewaehlter Reihenfolge unter den Stapel.

Wie die Suche das heute modelliert (geprueft): **gar nicht als Zufallsknoten.** In der einen
Wurzelwelt (par.2.1) deckt `DrawStackPeek` im Baum die Platten DIESER Welt auf; die Suche "weiss"
also in jedem Ast, was als naechstes kommt, und bewertet Weiterziehen gegen eine einzige
Stichprobe. Das ist der klassische Determinisierungsfehler (Strategie-Fusion, Ueberschaetzung des
Ziehens in guenstigen Welten). Die Alternative, je Peek neu zu mischen
(`SHUFFLE_STACK_PEEK_IN_SEARCH`, `:2512`), ist abgeschaltet: 2026-07-20 gemessen schlechter, 17 %
auf 9 % Siege, n = 100, 150 Sims, Netz `v9b_domeonly`. Das war ein Neumischen im geschlossenen Baum
(die Kinder eines Knotens setzen eine feste Platte voraus), KEIN Zufallsknoten mit Kindern je
Ausgang; der Befund sagt ueber K6 nichts.

Wie oft Tessa vom Stapel zieht: NICHT gemessen (Zufallspartien: 1.506 Ziehungen in der Stichprobe
von `PREREG_ppo_entity_training.md` Abschnitt 1e, andere Grundmenge). Wird in K6a gezaehlt.

## par.3 Stufe 0: Korrekturen (ein Engine-Zug, vor jeder Erzeugung)

| Nr. | Korrektur | Beruehrt |
| --- | --- | --- |
| K1 | Startsetzung: Priors aus Sicht des Setzenden; Record `player` = Setzender | `net_mcts.rs` (`start_placement_priors`), `self_play.rs` (Start-Record) |
| K2 | Eigener Zug "Aufhoeren"; danach Vorderseiten offen, erst dann Wahl (Platte, Slot, Rotation). Kein Rotationsfilter vor dem Aufhoeren | `game.rs`, Aktionsraum, `NUM_ACTIONS` 414 -> 415 (HERLEITUNG: eine neue ID), Encoder, Policy-Kopf |
| K3 | Bekannte Stapelplatten (Herkunft aus eigenem Block) im Suchpfad und im Netzeingang, wie in `batch_env.rs` | `state.rs`/`game.rs` (Herkunft merken), `features.rs`, Entity-Eingang |
| K4 | Anzeige: vor dem Aufhoeren nur Rueckseiten (Typ) | `serialize.rs:420-423`, `static/js` |
| K5 | Sichtpruefung des Entity-Eingangs im SUCHPFAD (bisher nur BatchEnv), Eintraege in `docs/architecture_reference.md` | Audit, kein Bau |
| K6 | Blindes Ziehen als Zufallsknoten (par.4) | `net_mcts.rs` |

**K2-Bauvorgaben aus der Kartierung (2026-11-30):** neuer Zug `StopDrawStack`; vor dem
Aufhoeren nur Peek und Stop, danach die bisherigen Wahlzuege. Das Tor der Zusatzknoten haengt an
`policy_width >= NUM_ACTIONS` (`net_mcts.rs:77-79`, geprueft) und wird auf eine eigene Konstante
414 eingefroren, sonst verloeren 414er-Netze still Mond- und Rueckgabeknoten. 414er-Netze
bekommen fuer Stop ein virtuelles Logit (logsumexp der Wahl-IDs). Die BatchEnv-Maske bleibt bei
414. **Anker: Variante A** (Nutzer 2026-11-30): Tor je Spieler; Heuristik-Sitze und Sitze mit
eingefrorenen Workern spielen den alten zusammengelegten Wahlzug, bei Tor aus ist der Pfad
unveraendert; erwartet Anker-Drift GRUEN (HERLEITUNG, Pruefung pflicht). Stop-ID 414 (nicht
die BatchEnv-172); Netzeingang vor Stop korrekt verdeckt. Korpus: ein Stapelzug-Record zerfaellt in "vor Stop" (Policy-Gewicht 0, das Ziel stammt
aus einer Suche, die die Vorderseiten kannte) und "nach Stop" (behalten).

**Reihenfolge:** K1-K5 sind Korrektheit (CLAUDE.md, "Symmetrische Defekte sieht keine Arena")
und gehen ohne Arena-Nachweis ein. K6 aendert die Suche messbar und bekommt ein eigenes A/B
(par.4), bevor es in die Erzeugung geht.

**Abnahmen Stufe 0:**

- `cargo test --release` gruen, inklusive `engine/examples` und `engine/benches` (pre-push-Hook).
- Zwillingstest K2/K3: zwei Zustaende, die sich nur in verdeckten Vorderseiten unterscheiden,
  liefern vor dem Aufhoeren dieselbe Aktionsliste und dieselbe Netzeingabe; bekannte Platten
  (K3) liefern verschiedene.
- K1: Test, dass die Startsetzungs-Priors aus Sicht des Setzenden gerechnet und so
  aufgezeichnet werden.
- **Anker-Invarianz** (`/mosaic-anchor-invariance`). Die urspruengliche Erwartung ROT (K2
  aendert die Aktionsliste auch fuer die Heuristik) ist mit Variante A (Tor je Spieler, Heuristik
  aus) ueberholt: gemessen GRUEN in beiden Modi (par.10.1 fuer K1, par.10.3 fuer K2-K4).

**Nachtrag Regel-Abgleich 2026-12-01 (Agent, Regelbuch `docs/DE_AzulDuel_Rulebook_compressed2.pdf` gegen
Handbuch, Engine, Netz und Suche; die zwei Engine-Befunde vom Koordinator am Code geprueft):**

| Nr. | Korrektur | Beruehrt |
| --- | --- | --- |
| K9 | `restore_top_plate_type` (`state.rs:615-635`) stellt den Typ der obersten Stapelplatte her, indem es mit der ERSTEN typgleichen Platte des Segments tauscht und danach nicht neu mischt; die vorher oberste Platte (Gegentyp) landet dadurch zu oft auf Platz 2 (HERLEITUNG Agent: n = 10, 5 Spezial, P(Platz 2 Gegentyp) 0,78 statt 0,56). Derselbe Fehler ist bei K2/K8 schon mit einem zweiten Mischen behoben. Fix: oberste Platte gleichverteilt unter dem bekannten Typ ziehen, Rest neu mischen. Symmetrisch, fuer die Arena unsichtbar; nur Suche (Anker determinisiert nicht) | `state.rs`, betrifft Suche, Self-Play, Ausfluege |
| K10 | Einfarbige grosse Manufaktur: die Engine gibt nach 20 Fehlversuchen auf und setzt den Einfarben-Rueckfall (`state.rs:713-733`, `MAX_REDRAW_ATTEMPTS`); Regel (Regelbuch S.3/S.10, Nutzer 2026-12-01 zu Q7: *"denk nicht dass es unmoeglich ist"*): Rueckfall nur, wenn Beutel UND Turm zusammen keine zwei Farben liefern koennen. Selten (HERLEITUNG: rund 2,6 Prozent je Fuellung bei 29 Rot und 1 Blau). Spielaufbau, also auch Anker-Partien: Anker-Invarianz pflicht | `state.rs` Fabrik-Fuellung |
| K11 | `tools/claude_play.py` (Befehl `gm`, um Z. 1055) schickt Mondzuege aus EINER Manufaktur; Regel: Aktion C nimmt die obersten Fliesen der Farbe aus allen Manufakturen (Regelbuch S.5). Die API (`validation.rs:66-113`, ueber `py.rs`) nimmt solche Teilzuege noch an. Nur claude_play/API, nicht Arena oder Self-Play | `tools/claude_play.py`, ggf. API-Pruefung |

Nutzer-Antworten zu den Regelfragen des Abgleichs (2026-12-01), im Handbuch eingetragen: Chips nur
zum Vervollstaendigen, nicht teilweise (Q1, Engine richtig); ein Zug wird nicht auf Reihe und
freiwillige Strafleiste aufgeteilt (Q2, Engine richtig); Aeussere Felder 20-Zellen-Rand, Eckplatten
oben 3 / unten 8, Strafleiste Feld 4 = -4, Spezialfliese = Reihennummer (Q3-Q6, Engine richtig);
grosse Manufaktur wird zuerst befuellt (Q8); Reihenfolge der Mondstapel oeffentlich (Q9). Offene
Doku-Punkte des Abgleichs (veralteter Kommentar `serialize.rs:435-438`, `architecture_reference.md`
zur Mondstapel-Sicht, `PREREG_chance_nodes.md` "keine private Information") werden mit den Fixes
nachgezogen. Sicht-Luecke Restvorrat Bonuschips: Record-Felder vor g2 (`PREREG_entity_g2_window.md`
par.7), Netzeingang spaeter mit F3.
**Reihenfolge:** K9 vor K6b (K6 baut auf derselben Determinisierung auf), K10 und K11 mit, alle vor
der g2-Erzeugung; K9-K11 sind Korrektheit und gehen ohne Arena-Nachweis ein (Anker-Invarianz pflicht).

## par.4 K6: Zufallsknoten fuer das blinde Ziehen

**Bau (Entwurf):** im Suchbaum wird `DrawStackPeek` zu einem Zufallsknoten. Ausgang ist der
TYP der naechsten Platte (Wild oder Spezial, zwei Kinder), gewichtet mit den Anteilen im fuer den
Suchenden unbekannten Teil des Stapels (`determinize_dome_pool`-Sicht, eigener Block bekannt).
Das Aufhoeren (K2) ist ein zweiter Zufallsknoten ueber die Vorderseiten der gezogenen Platten,
pro Besuch aus derselben Informationsmenge gezogen (Stichproben-Kinder, Zahl begrenzt; Grenze im
Bau festlegen und hier nachtragen). Ausserhalb des Stapelzugs bleibt die eine Wurzelwelt.

**K6a (vor dem A/B, billig):** im Tessa-Korpus zaehlen, wie oft gezogen wird (Ziehungen je
Partie, Zuege je Stapelzug, Grundmenge Drafting-Entscheide der Runden 1-4). Ist es selten, kann
K6 in der Wirkung nicht messbar sein; dann entscheidet der Nutzer, ob es als Korrektheit trotzdem
eingeht.

**K6b A/B** (Nutzer 2026-11-30: *"ebenfalls auf entity umstellen"*): erst nach Stufe 1, das
neue Entity-Netz g1 unter der Gumbel-Suche gegen dasselbe mit K6, @400, gepaart, Blockgroesse 5,
2 Seeds, SPRT wie Tor 1. Beide Seiten auf dem Wheel NACH K1-K5. Reihenfolge damit: Stufe 1
(g1), dann K6b und Ast W (par.4b) mit g1, dann das erste Self-Play. Entscheidungsmetrik:
gepoolter Block-z der Siegquote; zusaetzlich die sechs Standard-Kennzahlen und Ziehungen je
Partie, Strafpunkte durch Ziehen. Regel: Block-z >= 0 und kein Einbruch in den Kennzahlen ->
K6 geht in die Erzeugung (Korrektheit hat Vorrang, CLAUDE.md "Correctness over measured
benefit"); Block-z <= -1,96 -> Nutzer-Entscheid.
**Ergaenzt (ENTSCHIEDEN, Nutzer 2026-12-01, par.9b V4 und V2 in der Fassung par.7a), VOR Bau und
Lauf:** der Fruehstopp bleibt. **2 Seeds, Deckel je 200 Paare** (Nutzer 2026-12-01 zuerst *"2x100 reichen
fuer eine erste einschaetzung"*, dann mit dem Fruehstopp: *"kannst auf standardmaessig 200 paare erhoehen"*; der Deckel von 200 Paaren je Lauf ist damit Standard der Linie, der Fruehstopp beendet frueher), gespiegelter
Test nach par.7a: Seite A ist die Referenz OHNE K6, je Seed endet der Lauf am SPRT-Entscheid oder am
Deckel. Regel: K6 geht in die Erzeugung, wenn kein Seed auf H1 endet (Referenz deutlich besser), also
bei H0 oder am Deckel; auch ein gepoolter Block-z zwischen -1,96 und 0 aendert daran nichts, der
Befund wird berichtet. Nutzer-Entscheid, wenn ein Seed auf H1 endet, der gepoolte Block-z <= -1,96
ist oder ein "Einbruch in den Kennzahlen" vorliegt; Einbruch heisst: 95-%-KI der gepaarten Margin
(Block-Ebene) ganz unter -3 Punkten je Partie.

**Bauentwurf K6b (2026-12-01, Agent nur gelesen; Koordinator-Pruefung: Rueckseite der obersten Stapelplatte
oeffentlich, `serialize.rs` um 428-434 `dome_stack_top_type`, Regel vom Nutzer 2026-11-30 bestaetigt):** (1) Der
TYP der gezogenen Platte ist beim Ziehen bekannt; der Zufallsknoten am Ziehen laeuft deshalb ueber den Typ der
NEUEN obersten Platte (Spezial/Wild/leer), Gewichte aus den Typzaehlungen des unbekannten Teils (Bauform wie
`round5.rs` `action_outcomes`), Auswahl deterministisch-proportional, Backup Summe p*Q. (2) Der Kern ist das
Aufhoeren (85,7 Prozent der Stapelzuege haben genau eine Ziehung, par.10.2): Zufallsknoten ueber die
Vorderseiten der verdeckten gezogenen Platten, je Besuch frische Stichprobe aus der Sicht des Ziehenden (eigene
Bloecke und K3-bekannte Platten fest), Grenze C = 8 Ausgaenge, ueber der Grenze neu ziehen bis zu einem
vorhandenen Ausgang (keine Polya-Wiederwahl nach Besuchen wie auf der Wuerfel-Seite). (3) Befund heute: nach
`DrawStackPeek` liegt die Vorderseite in der Einzelwelt fest, der Teilbaum unter dem Aufhoeren bewertet genau
diese Vorderseite und reicht sie per Backup nach oben (Vorschau-Orakel ueber den Backup, nicht ueber den
Netzeingang). VORHERSAGE vor dem Lauf (HERLEITUNG): mit K6 sinken die Ziehungen je Partie (heute E[max] statt
max E). Spec-Feld `stack_chance` 0/1, fehlt = bitgleich; Sims je Knotenart unveraendert; Wuerfel-Seite hat
Vorrang an derselben Kante. Risiko: flach gesuchte Aufhoer-Ausgaenge (rund 12 Besuche je Ausgang bei C = 8).
Reihenfolge: K6b vor Ast W (K6 ist Korrektheit und nimmt einen Teil der Streuung ueber Welten heraus).

## par.4a Wegweiser: ausgelagerte Aeste (2026-12-01)

Die Aeste stehen seit 2026-12-01 in eigenen Preregs, Text unveraendert verschoben, **Absatznummern
unveraendert**. Ein Verweis `PREREG_entity_search_generations.md par.X` irgendwo im Baum gilt weiter
und loest ueber diese Tabelle auf.

| Absatz | Inhalt | Datei |
| --- | --- | --- |
| par.4b | Ast W: mehrere Welten bei knappen Zuegen | `PREREG_entity_search_knobs.md` |
| par.4c | Ast S: gesaettigte Punkte-Utility | `PREREG_entity_search_knobs.md` |
| par.4d | Ast R: Sims je Runde, Arm R2 Sims je Knotenart | `PREREG_entity_search_knobs.md` |
| par.4e | Analyse lambda je Runde | `PREREG_entity_value_target.md` |
| par.4f | Ast H: Huelle und Strafleiste im Blattwert | `PREREG_entity_search_knobs.md` |
| par.4g | Ast T: Knoepfe automatisch (zurueckgestellt) | `PREREG_entity_search_knobs.md` |
| par.4h | Offline-Metriken, Varianzreduktion | `PREREG_entity_measurement_methods.md` |
| par.4i | Ast N: Netz-Tiling, S0-Entscheid | `PREREG_entity_net_tiling.md` |
| par.4j | Ast M: Margin-Verteilung, M1-Regel, Uebernahmeregel | `PREREG_entity_value_target.md` |
| par.10.18 | Ergebnis Ast R (50/150/700/700) | `PREREG_entity_search_knobs.md` |
| par.10.19 | Ergebnis Glueckskorrektur (AIVAT) | `PREREG_entity_measurement_methods.md` |
| par.10.20 | Ergebnis Arm R2 (Sims je Knotenart) | `PREREG_entity_search_knobs.md` |
| par.10.21 | Ergebnis Netz-Tiling S0 | `PREREG_entity_net_tiling.md` |

Schon vorher eigene Dateien: `PREREG_entity_g2_window.md`, `PREREG_adaptive_sims.md`. In der
Stammdatei bleiben Auftrag, Korrekturen K1-K8 (K6 par.4), Stufe 1 (g1, DAgger, Afterburner), die
Vorstufe par.6b, die Generationen-Regeln par.7 und die Ergebnisse par.10.1-10.17.

## par.4m Ast C: Chip-Gedaechtnis im Netzeingang (registriert 2026-12-01, VOR dem Bau)

Nutzer 2026-12-01: *"ist dem netz nun bekannt welche chips er bisher verbraucht hat und welche noch
verdeckt herumliegen?"*, *"Ja, registrier das. es kommt so oder so, aber sonst koennen wir die wirkung
nicht vernuenftig messen."*

**Ausgangslage (gelesen):** der Netzeingang kennt je Spieler die gehaltenen Chips (Zahl /10,
`features.rs:394`; Farben `features.rs:885-900`), je Fabrik einen Chip und seine Farben erst nach dem
Aufdecken (`features.rs:820-837`). Ausgegebene Chips verschwinden aus dem Zustand, der verdeckte Rest ist
fuer das Netz damit NICHT herleitbar. Zustand und Suche kennen ihn: `spent_bonus_chips` je Spieler
(`board.rs:251`, gefuellt `round_end.rs:667`), K12 nimmt sie aus dem ausgewuerfelten Vorrat (297e7003).
Die Records tragen seit 3d3e0fcf `spent_bonus_chips` und `hidden_bonus_chip_kinds` (15 Chip-Arten ohne
Reihenfolge und Fabrik-Zuordnung, `serialize.rs:504/516`); "Netzeingang unveraendert" (par.10.23).
**Sicht-Frage (CLAUDE.md, symmetrische Defekte):** die Menge ist oeffentlich, jeder Spieler mit
Gedaechtnis kennt sie (alle 20 minus Aufgedecktes, beide Haende, beide Ausgaben); der Eingang gibt dem
Netz nichts, was der Spieler nicht rechtmaessig hat, und nimmt ihm die bisherige Vergesslichkeit.

**Uebernahme steht fest (Nutzer: "es kommt so oder so"):** Korrektheitsfrage, kein Elo-Tor. Die Messung
dient dazu, die Wirkung sauber zu beziffern, nicht zu entscheiden. Einzige Ausnahme: ist der Arm mit C in
der gespiegelten Arena signifikant SCHLECHTER (SPRT-Ende auf der Gegenhypothese oder Margin-KI ganz unter
-3), geht das als Befund an den Nutzer, bevor C in die Linie kommt (vermutlich ein Baufehler).

**Form (praezisiert 2026-12-01, Nutzer: *"wichtig: die eigenen wie auch vom gegner ausgegebenen."*,
dann *"es geht weniger um die explizite zuweisung dass der gegner genau diesen chip verwendet hat als
darum das bekannt ist dass der chip prinzipiell bekannt und verbraucht ist"*):** 30 Werte in zwei Bloecken
zu je 15 Chip-Arten (`features::bonus_chip_kind_from_sig`): (1) `hidden_bonus_chip_kinds` (was noch kommen
kann), (2) ausgegebene Chips BEIDER Spieler zusammen (`spent_bonus_chips` beider Seiten summiert; was
bekannt verbraucht ist). Keine Zuordnung, wer welchen Chip ausgegeben hat. Block 2 ist aus Block 1, den
Haenden und dem Aufgedeckten herleitbar; er steht trotzdem explizit drin, damit das Netz die Differenz
nicht selbst rechnen muss. Normierung je Art auf die Zahl dieser Art im vollen Vorrat
(`dome::build_bonus_chip_pool`). ADDITIV am Ende des Flachvektors (Alt-ONNX bleiben spielbar, Muster
2D-Encoder). Ein Knopf, env-gekoppelt und in BEIDEN Cache-Schluesseln (Block und Fenster); INPUT_SIZE
waechst um 30, der native Inferenzpfad und die Paritaets-Fixture ziehen nach; Anker-Invarianz nach dem
Wheel-Bau.

**Henne-Ei-Pruefung:** C ist ein reiner Beobachtungs-Eingang auf Daten, die der g2-Korpus traegt; die
Ausgaenge (Ergebnis, Policy) haengen in jeder g2-Partie ohnehin von den wahren Chips ab. Ein Offline-A/B
auf dem g2-Fenster ist damit gueltig (anders als bei Knoepfen, deren AKTIONEN im Korpus fehlen). Was er
nicht zeigt: wie sich das Self-Play mit C veraendert; das zeigt erst g3.

**Zeitpunkt:** fruehestens mit dem g2-Training (die Felder liegen erst ab g2 in den Records). **Messung
(gepaart, eine Aenderung je Paar):** auf demselben g2-Fenster zwei Trainings mit identischem Rezept,
ohne und mit C, je 2 Seeds. (a) Offline auf dem festen Val-Satz: Brier und U-Brier je Runde,
Policy-Fehler je Runde, Schwerpunkt R4/R5, Datei-Bootstrap. (b) Gespiegelte Arena nach par.7a: Seite A
ohne C, Seite B mit C, gleiche Spec, 400 Sims, Deckel 200 Paare je Seed, SPRT mit Fruehstopp, 2 Seeds,
sechs Standard-Kennzahlen, dazu Chip-Komplettierungen je Partie und ungenutzte Chips am Ende.
**Abweichung von R3 (eine Ast-Aenderung je Generation):** g2 bekaeme damit zwei Aenderungen (Ast M oder
S1, dazu C). Vertretbar, weil jede ihr eigenes Paar auf identischem Korpus hat und C ohnehin kommt; der
g2-Kandidat traegt beide, die Zuordnung der Wirkung liefern die Paare.

**Bau Ast C, Rust-Teil (2026-12-02, Agent):** neues Modul `engine/src/chip_memory.rs`
(30 Werte: 0-14 noch verdeckt je Chip-Art aus `serialize::hidden_bonus_chip_kind_counts`, 15-29
ausgegeben beider Spieler summiert aus `spent_bonus_chips`; je Art durch die Zahl im vollen Vorrat,
`full_pool_kind_counts` aus `dome::build_bonus_chip_pool`: 10 Arten je 2, 5 Paar-Arten 0, dort Wert
immer 0). **Schaltung wie E4, nicht ueber den Knopf:** die Engine entscheidet an der Flach-Breite des
geladenen Modells (`chip_memory.rs:98` `chip_memory_wanted`, exakt 918 / 966 / 1820 / 1868 = 888 / 936
/ 1790 / 1838 + 30); `pending_stage.rs:332` `flat_blocks` zieht die 30 vorher ab (sonst hielte
`supply_demand_wanted` ">= 936" die Breite 1820 fuer E4), `features.rs:2075` haengt den Block GANZ
HINTEN an (hinter Basis, E4, Zwischenstufen-Block), Planes und Basisvertrag 888 unveraendert
(Vertragshash unberuehrt). Record-Pfad fuer Python: Export `chip_memory_values_from_json`
(`lib.rs:2285`, registriert `lib.rs:2889`), liest `hidden_bonus_chip_kinds` und je Spieler
`spent_bonus_chips`; fehlt `hidden_bonus_chip_kinds` (Record aelter als 3d3e0fcf), ValueError statt
Nullen. Knopf `MOSAIC_CHIP_MEMORY_FEATURES` in `knob_registry.rs:217` mit Status Geplant (Python-
Lesestelle fehlt noch), `docs/knobs.md` neu erzeugt. `serialize.rs:1262` `bonus_chip_from_json` nur
auf `pub(crate)` gehoben.
**Sicht (geprueft):** Chips liegen verdeckt auf den Fabriken und werden beim Leeren aufgedeckt
(`docs/engine_manual.md` Abschnitt 2), genommen werden nur aufgedeckte (Abschnitt 4, Aktion D), der
Basisvektor zeigt beide Haende (`features.rs:1404/1425`). Dass "verdeckt = voller Vorrat minus
Aufgedecktes auf Fabriken minus beide Haende minus beide Ausgaben" ohne weitere Senke gilt, prueft der
Test `chip_memory.rs:277` in jedem Zustand von 12 ganzen Zufallspartien (Heuristik-Tiling mit
Chip-Vollendungen, mindestens eine bis Runde 5). Dass Ausgaben am Tisch offen sind, sagt das Handbuch
NICHT ausdruecklich (nur der Kommentar `board.rs:244-251`); herleitbar ist die Summe trotzdem als
"Genommenes minus Hand". Rekonstruktion: `json_to_state` (`serialize.rs:1622-1656`) baut den Vorrat aus
allen nicht sichtbaren IDs, und weil das JSON auch unaufgedeckte Fabrik-Chips mit ID traegt
(`serialize.rs:247`), trifft der rekonstruierte Vorrat die wahre Multimenge (HERLEITUNG aus dem Code,
20 - 4r Kandidaten = Zielgroesse; ungetestet).
**Native Entity-Inferenz:** nimmt die Breite schon aus dem Netz (`net.rs:985` reicht `flat` des
ONNX-Eingangs, `entity_infer.rs:979` prueft gegen `flat_branch.0`); nur der Modulkopf sagte "888",
angepasst. Margin-Kopf liest m_now an festen Stellen 88/140 des Basisvektors, vom Anhang unberuehrt.
**Tests:** Knopf aus bitgleich `features.rs:3629` (Breiten 888/936/1790/1838 flach und 2D Wert fuer
Wert gegen die aus Einzelbloecken gebauten Bestandspuffer, Chip-Breite = Bestandspuffer + Block),
Record- gegen Direktpfad `chip_memory.rs:320`, Breitentabelle `pending_stage.rs` `widths_and_layout`.
Gesamtlauf `cargo test --release`: 946 gruen, 0 rot, 27 ignoriert (Exit 0, examples/benches mitkompiliert).
**Offen:** Python-Teil (config.py INPUT_SIZE, beide Cache-Schluessel, Encoder, Tests) nach der
laufenden Kette; Wheel-Bau, Anker-Invarianz, Paritaets-Fixture erst mit dem ersten 918er-Netz.

**Bau Ast C, Python-Teil (2026-12-02, Agent):** Knopf `MOSAIC_CHIP_MEMORY_FEATURES`
(exakt "1") hebt `config.INPUT_SIZE` um 30 (`config.py` `_CHIP_MEMORY_EXTRA`: 888 -> 918, mit E4
936 -> 966). Neues Modul `engine/py/chip_memory_features.py` (Muster `supply_demand_features.py`):
Wheel-Aufruf `chip_memory_values_from_json` mit hasattr-Pruefung, Schaltstelle `append_chip_memory`
(haengt nur bei 918/966 an und nur, wenn die Laenge davor genau 888 bzw. 936 ist), Gleichlauf-Pruefung
`chip_memory_key`. Die Breitenrechnung beider Knoepfe steht EINMAL in
`chip_memory_features.expected_input_size`; `supply_demand_features.supply_demand_key` nutzt sie jetzt
auch (vorher erwartete sie fest 888/936 und haette bei gesetztem Chip-Knopf abgebrochen). Beide
Python-Bauer in `neural_net.py` (`state_to_tensor_rust`, `state_to_tensor_python`) rufen
`append_chip_memory` direkt nach `append_supply_demand`, Reihenfolge wie die Engine. Den
Zwischenstufen-Block baut der Python-Encoder nicht, 1820/1868 entstehen in Python darum nie.
Cache-Schluessel: Block `|chipmemory_v1` (`file_cache_key.py` `_chip_memory_key`), Fenster
`+chipmemory_v1` (`corpus_dataset.window_cache_key`), beide nur bei gesetztem Knopf.
**Kuerzungs-Falle (Koordinator-Entscheid):** `neural_net.crop_features_to_model` prueft jetzt ueber
`_check_flat_crop_keeps_blocks`: erlaubt sind Modellbreite <= 888, gleich der gelieferten Breite oder
auf einer Blockgrenze der gelieferten Breite (936 aus 966); ein 918er-Netz aus 966 (bekaeme Basis +
30 E4-Werte) oder jeder Schnitt in einen Block ist ein harter Fehler. Registratur: Status Aktiv,
`docs/knobs.md` neu erzeugt; `cargo test --release knob` 28 gruen. Manifest: nichts zu bauen,
`tools/recipe_config.py` `mosaic_env_snapshot` schreibt alle `MOSAIC_*` mit.
**Tests:** neu `tools/tests/test_chip_memory_features.py` (Spiegel 30 gegen `chip_memory.rs`/
`features.rs`, Knopf, Schaltstelle, Kuerzungs-Ablehnung; eine Heuristik-Partie des installierten
Wheels, Seed 20261202, 168 Record-Zustaende, davon 104 mit ausgegebenen Chips: Chip-Block auf allen
168 gegen ein unabhaengiges Python-Orakel aus `hidden_bonus_chip_kinds` und `spent_bonus_chips`
gleich; auf jedem 7. Zustand (n = 24) liefern beide Python-Bauer bei 918 genau Basis + Chip-Block,
bei 966 Basis + E4 + Chip-Block) und `test_chip_memory_cache_keys.py`
(beide Schluessel bewegen sich nur mit dem Knopf, Stolperdraht `KEY_WITH_SWITCH_OFF` unveraendert,
Block-Material ohne Marker); Fall in `test_cache_key_knobs_are_env_coupled.py`, Eintraege in
`test_window_key_covers_data_knobs.py`. **Nicht geprueft:** ein Vergleich Python-Vektor gegen den
Engine-Vektor fuer ein 918er-NETZ; dafuer gibt es weder einen Python-Export des Layout-Pfads
(`features_for_layout`) noch ein 918er-ONNX. Die Rust-Seite bewacht Record- gegen Direktpfad
(`chip_memory.rs:320`), die Python-Seite die Zusammensetzung aus genau diesem Record-Export.

## par.5 Stufe 0b: tract 0.23 nach main

Branch `tract-0.23` nach main, damit die Erzeugung mit dem Entity-Netz bezahlbar ist (par.2.1).
Tessa spielt als eingefrorenes Artefakt `models/frozen_champions/v35-b16` mit eigenem Wheel und
ist davon unberuehrt; die Paritaets-Fixture `net_parity_champion.txt` wird auf dem neuen Wheel
neu gesetzt (Nutzer-Entscheid). Gemessen wird danach die Kostenzahl je Partie @400 fuer
Entity und `fs_2d`, ins Artefakt und nach `docs/measured_runtimes.md`.

## par.6 Stufe 1: erste Generation aus dem korrigierten Tessa-Korpus

- **Korrektur des Korpus:** Start-Records (Fehler 1) werden VERWORFEN, nicht umgelabelt: ihr
  Policy-Ziel stammt aus einer Suche mit falschen Priors (HERLEITUNG). Stapelzug-Records werden
  auf den K2-Aktionsraum abgebildet, wo das eindeutig geht (Wahlzug = Aufhoeren plus Wahl),
  sonst verworfen. Wie viele Records das sind, wird gezaehlt und hier nachgetragen (n, Grundmenge
  Entscheide, Einheit Records).
- **Netz:** `MosaicEntityNet`, ueberwacht auf dem korrigierten Korpus, alle Dateien
  Policy-Traeger (b16-Lehre, STATUS Abschnitt 3). Eingang nach K3, Aktionsraum nach K2.
  Auswahl am Val-Minimum (Brier), Rezeptdatei statt Flag-Liste.
- **Koepfe (Kartierung 2026-11-30, ENTSCHIEDEN: Nutzer "lass gegnerpunkte drinnen. der kostet
  nicht viel"; Kopf-Satz policy, value, points, opp_points):** die Engine liest
  policy, value, moon, points nach POSITION (`out[0..3]`, `engine/src/net.rs:488-491`, geprueft),
  ownership und opp_points per Erkennung (`detect_own_head`/`detect_opp_head`, `net.rs:383-385`). **Nutzer 2026-11-30 zu "moon mit Gewicht 0 mitschleppen":
*"das ist eine kruecke"*. Daher K7:** die Engine liest die Ausgaenge nach NAMEN statt nach
Position (`net.rs`, `net_ort.rs`, Kopfliste im Vertragshash `lib.rs`), `moon` wird optional
(fehlt er: kanonische Reihenfolge, wie ein Gleichverteilungs-Kopf). Das neue Netz hat keinen
Mondkopf mehr. Begruendung: bei aktiven Zusatzknoten (414er-Netze) entscheidet der Mondknoten
(IDs 406-410), der Kopf wird nur gelesen, wo `moon_order_node_applies` NICHT greift
(`net_mcts.rs:3430`, `game.rs:746-751`, geprueft); dass er dort nichts beitraegt, ist HERLEITUNG.
Abnahme K7: Tessa ueber die Paritaets-Fixture bitgleich. Bau nach K2-K4, zusammen mit dem
Loeschen des toten Python-Codes.
  Tessa: ownership_weight 0,0, moon_loss_weight 0,0, opp_points_head an, kein endgame
  (`models/manifest_train_v35-b16_20261009_041044.json`, geprueft); `entity-g1`: moon_loss_weight
  1,0 auf ein No-Op-Label (Manifest `entity-g1_20261123_012142`, geprueft; No-Op laut
  `train.py:626-633`, Agenten-Befund). Vorschlag: ohne ownership, endgame und (nach K7) moon;
  points und opp_points behalten (Hilfsziele, opp_points Grundlage
  spaeterer Stoer-Knoepfe). Die Rust-Tests, die vom Champion ownership/opp_points verlangen
  (`net_batcher.rs:486-490`, `net_mcts.rs` um 16670/16969/17303, Agenten-Befund), werden erst bei
  einer Promotion angepasst.
- **Fenster (Nutzer 2026-11-30: *"ich wuerd auf b09 fenster und am tessa korpus trainieren und
  dann vermutlich afterburner reinsetzen"*):** g1 auf `data/window_v35_b09.txt` (1.600 Dateien,
  v34-b01 @400, gezaehlt) plus Tessa-Korpus (400 Dateien), alle korrigiert (oben), alle
  Policy-Traeger; Val-Pool nur Tessa-Korpus, nach Partien getrennt. Danach **Afterburner** im
  Muster v22-b05 (`PREREG_heuristic_v2_long_rows.md` um Z.2111/2134; Kosten
  `docs/measured_runtimes.md` Z.52-53): Warmstart vom g1-Checkpoint, nur der Afterburner-Korpus,
  wenige Epochen, lr 5e-5 cosine. **ENTSCHIEDEN (Nutzer 2026-11-30: *"dann kaltstart mit
  DAgger"*):** g1 startet KALT (keine geerbten Gewichte); der Afterburner-Korpus ist DAgger wie
  v22-b05: Stellungen aus g1-Partien @400, von Tessa @400 neu gelabelt (Lehrer auf der
  Verteilung des Schuelers). Offen im Bau: Partienzahl (v22-b05: 600), welche Records gelabelt
  werden (Policy-Ziel von Tessa, Wertziel aus der g1-Partie oder von Tessa), Tessa ueber ihr
  eingefrorenes Artefakt (`models/frozen_champions/v35-b16`) oder den Live-Pfad; vor dem Lauf
  hier nachtragen.
  **Bauvorgabe DAgger (2026-11-30, Nutzer: "Dagger zuerst"):** neuer Self-Play-Modus mit Lehrer:
  der Schueler (g1, eigene Spec, @400) spielt jeden Zug; an jeder Drafting-Entscheidung sucht der
  Lehrer (ehrliche Live-Tessa `v35-b16_brierbest`, ihre Spec, @400) auf dem EXAKTEN Partiezustand
  (Sicht des Ziehenden, K2-Tor nach Lehrer-Netz, K8), und der Record traegt Lehrer-Policy und
  Lehrer-`root_q`; Wertziel bleibt der Partieausgang der Schueler-Partie. Eigener RNG-Strom fuer den
  Lehrer, damit der Zugverlauf gleich dem normalen Self-Play des Schuelers bleibt. Lauf: 2.000 Partien
  (Schueler @400 statt wenigen Sims, damit die Stellungen aus der Verteilung des eingesetzten Netzes
  stammen; Kosten HERLEITUNG rund 25 min). Afterburner: Warmstart von g1, nur der DAgger-Korpus, 6
  Epochen, lr 5e-5 cosine, Val-Split aus dem DAgger-Korpus (nur indikativ). Entscheidung per Arena:
  g1+AB gegen g1 und gegen die ehrliche Live-Tessa.
- **Diagnose (kein Tor):** g1 und g1 mit Afterburner @400 gegen Tessa @400, gepaart,
  Blockgroesse 5; dazu g1 gegen g1 mit Afterburner (traegt der Afterburner?).

## par.6b Vorstufe der Self-Plays mit g1: Sims-Zahl des Schwarms

Nutzer 2026-11-30: *"ja, nimm das als vorstufe auf. ist ein wichtiger punkt fuer die g1 self plays"*.

**Frage:** Bei welcher Sims-Zahl ist die Suche mit g1 dem rohen g1-Netz beim Wert voraus? Nur dort
traegt der Suchwert der Wurzel (30 % im Wertziel, lambda 0,7) und damit der Schwarm.

**Kriterium (wie `PREREG_v35_window.md` par.11d):** `tools/checkpoint_val_eval.py`, Block
`root_q_compare`: auf identischen Zustaenden Brier des rohen Netzes gegen Brier von
`(root_q + 1) / 2`, je Runde 1-5, diff = Netz minus root_q (positiv = Suche besser), CI
Block-Bootstrap ueber Dateien. Gewaehlt wird die KLEINSTE Sims-Zahl, bei der die Suche in allen
Runden 1-4 besser ist (CI ohne 0). Runde 5 wird berichtet, entscheidet nicht: dort sucht das Netz mit eigenem, festem R5-Budget
(v35: 400 R5-Sims unabhaengig von der Stufe, `PREREG_v35_window.md` par.6 Punkt 2), die Stufen
unterscheiden sich dort also nicht. "Runde 5 per Netz" heisst Netzsuche statt exaktem Loeser, nicht
rohes Netz.

**Lauf:** je Stufe 200 Partien mit dem gewaehlten g1-Stand unter der Tessa-Spec (K-Korrekturen
aktiv), Stufen @50, @100, @200, @400, gleiche Seeds je Stufe; Schwarm-Einstellungen (Abweichungen
Weg C, Ausfluege) wie die Schwarm-Klassen aus `models/v35_b02.recipe.json`. Vorher: g1-Stand gewaehlt
(par.10.9) und die Kosten je Partie aus der Inferenz-Messung bekannt; Laufzeiten ins Artefakt.

**Nachtrag 2026-12-01 (Linien-Spec R2, par.4d; Nutzer: *"das laesst sich ja messen"*):** die Stufen
laufen jetzt ueber den Hauptentscheid `node_kind_net_sims.main` in {100, 200, 400, 565}, die
Teilknoten fest nach R2 (Rotation 64, Mondreihenfolge 96, Stapel 200, nur Slot 400), Runde 5
400; Spec `models/v35-b16_brierbest_node_sims_r2.spec.json` statt der Tessa-Spec. Erzeugt wird mit
dem Netz, das die erste eigene Generation spielt: wird Ast M nach M3 uebernommen, laeuft die
Vorstufe mit dem Ast-M-Netz (bei V2 ist `root_q` keine Siegwahrscheinlichkeit, dann gegen den
zweiten Wurzelwert P(Sieg), par.4j). Gelesen wird zusaetzlich, wie weit die Suche je Runde vor dem
Netz liegt (Differenz in Brier-Einheiten), nicht nur ob.

**Berichtigung (Durchsicht 2026-12-01):** die Linien-Spec ist seit Netz-Tiling par.10.21
`models/entity_line_tiling_s0.spec.json` (R2-Sims plus `tiling_value_select` 1, Datei gelesen),
nicht mehr `models/v35-b16_brierbest_node_sims_r2.spec.json`. Ob die Vorstufe mit S0 laeuft,
haengt an par.9c Nr. 3.

**Haeufigkeit grosser Unterschiede (Nutzer 2026-12-01: *"ich haette mir gedacht es wird auch gemessen
wie oft 'grosse' unterschiede zwischen netz und suche vorkommen"*):** je Stufe, je Runde und je
Knotenart (Einteilung wie R2) zusaetzlich die Verteilung der Abweichung Suche gegen Netz am selben
Entscheid: (a) Wert: |P_Wurzel - P_Netz| in Siegwahrscheinlichkeit, Anteil > 0,05 / > 0,10 / > 0,20
und P50/P90/P99; (b) Zugwahl: Anteil der Entscheide, bei denen der Zug der Suche nicht der
Prior-Favorit ist; (c) Policy: KL(Suchpolicy || Prior), P50/P90/P99. Grundmenge Entscheide mit mehr
als einer Option, Einheit Entscheide je Partie und Seite bzw. Anteil. Lesart: wo grosse Unterschiede
haeufig sind, traegt die Suche Information, die das Netz nicht hat (dort lohnen Sims); wo sie selten
sind, kopiert die Suche das Netz. Nebenbei: Kandidat fuer eine spaetere adaptive Sims-Zuteilung
(mehr Sims, wenn die ersten Sims vom Netz abweichen), nicht Teil dieser Vorstufe; als eigene
Prereg `PREREG_adaptive_sims.md` registriert (Nutzer 2026-12-01, fuer spaetere Generationen).

**Vorstufe mit dem g2-Erzeuger, Fassung vor dem Lauf (registriert 2026-12-02; Nutzer: *"bereite die sims-vorstufe
mit lam03a1 schon vor"*, *"engine aendern. sonst haben wir keinen sauberen vergleich"*):** Erzeuger
`alphazero_entity-marginlam03a1-s2_leafeu.onnx` (Wertziel par.10.37). Rezept `models/entity_g2_sims_probe.recipe.json`,
Kette `tools/chains/entity_g2_sims_probe.ps1`, Ausgabe `data/probe_g2_sims/`. Teil A: Wert-Schwarm (value_only, Weg C)
je 200 Partien, gleiche Seeds 20268400, Stufen ueber den Hauptentscheid 100 / 200 / 400 / 565 mit dem neuen Spec-Feld
`pcr_cheap_node_kinds` 1 (Teilknoten nach R2, Runde 5 `r5_net_sims` 400; Spec
`models/entity_line_tiling_s0_k6_margin_cheapkinds.spec.json`; ohne das Feld suchte der Schwarm jeden Knoten mit
`--sims`, `self_play.rs:6355`). Teil B gepaart wie `PREREG_entity_g2_generation_sims.md` par.4d: Schueler main 100
(`..._margin_main100.spec.json`), Lehrer main 400 und main 800 auf denselben Stellungen, je 100 Partien, Seeds 20268450.
**Skala:** der Suchwert dieses Netzes ist 0,5 + E[u] (`root_q`); mit dem Rust-Bau vom 2026-12-02 traegt `root_win_p`
bei Netzen mit Ausgang `value_p` P(Sieg). Gemessen wird deshalb `root_q` gegen E[u] des Netzes mit dem U-Brier gegen
u_real (Wertziel par.4l), `root_win_p` gegen P(Sieg) des Netzes nur als Divergenz bzw. Brier gegen den Sieg (Laeufe
mit Endung `_eu` bzw. `_p`). **Regel (vor dem Lauf, wie Tessa par.4b):** gewaehlt wird die KLEINSTE Stufe, bei der der
U-Brier von `root_q` in R2, R3 und R4 signifikant besser ist als der des rohen Netzes und in R1 nicht signifikant
schlechter (Datei-Bootstrap); erfuellt keine Stufe die Regel: main 565 wie die Linien-Spec. Mitberichtet: Divergenz je
Stufe, @400 gegen @800 (Information oder Rauschen, Regel wie par.4d), Zugvergleich, Kosten je Partie. Die Wahl gilt
fuer den Schwarm; der Sockel spielt mit der Linien-Spec (main 565).

**Ergebnis Vorstufe mit dem g2-Erzeuger (2026-12-02, Koordinator):** Teil A je 200 Partien, Wanduhr 437 / 459 / 588 /
786 s, also 2,19 / 2,30 / 2,94 / 3,93 s je Partie (main 100 / 200 / 400 / 565, 10 Threads, Maschine sonst frei); Teil B
295 / 436 / 539 s (Schueler, Lehrer main 400, main 800). Suchform am Record geprueft (`search_sims`, je eine Datei @100
und @400): main = Stufe, rotation 64, moon_order 96, stack_sub 200, Runde 5 400; `root_win_p` weicht von `root_q` ab
(P(Sieg) gegen 0,5 + E[u], Rust-Bau vom selben Tag wirkt). Artefakte `evaluations/artifacts/g2_sims_probe_*.json`.

U-Brier von `root_q` gegen E[u] des rohen Netzes (`g2_sims_probe_divergence_eu.json`, 391 s), diff = Netz minus Suche,
positiv = Suche besser, Datei-Bootstrap ueber 20 Dateien je Stufe, Grundmenge die Such-Entscheide der Stufe (n rund
5.600-6.800 je Runde), Einheit U-Brier je Entscheid; * = CI ganz ueber 0:

| Stufe | R1 | R2 | R3 | R4 | R5 |
| --- | --- | --- | --- | --- | --- |
| main 100 | -0,0066 | +0,0016 | +0,0063 | +0,0122 * | +0,0117 * |
| main 200 | -0,0037 | +0,0040 | +0,0059 | +0,0120 * | +0,0131 * |
| main 400 | +0,0021 | **+0,0080 *** | **+0,0105 *** | **+0,0127 *** | +0,0117 * |
| main 565 | +0,0035 | +0,0032 | +0,0063 * | +0,0127 * | +0,0159 * |

- **Nach der Regel: main 400** (kleinste Stufe mit R2-R4 signifikant besser, R1 nicht signifikant schlechter). Der
  Schwarm des g2-Erzeugers spielt main 400, Teilknoten nach R2, Runde 5 400. Kosten 2,94 s je Partie gegen 3,93 bei 565.
- Die Stufen sind nicht gepaart (eigene Stellungen); 565 erfuellt R2 zufaellig nicht, das aendert die Regel nicht.
- **Befund am Rand:** in Runde 1 schlaegt das rohe Netz die Konstante kaum (U-Brier Netz 0,162-0,178 gegen
  Konstante 0,165-0,177); der Wertkopf traegt in R1 fast keine Information, die Suche dort auch nicht.
  Nutzer dazu (2026-12-02): *"runde 1 ist halt wirklich nicht relevant fuer sieg oder margin"*: R1 ist kein Hebel;
  die Schwaeche dort ist erwartet und kein Ziel eigener Arbeit.
- **@400 gegen @800 auf denselben Stellungen** (Teil B, n = 14.635): U-Brier von `root_q` mit 800 besser, gesamt
  +0,00019 [+0,00010; +0,00028], R4 +0,00063 [+0,00013; +0,00108], R1-R3 klein bzw. nicht signifikant; Kontrolle R5
  bitgleich; der Wert bewegt sich bei 0,2 % der Stellungen um mehr als 0,05, der Zug bei 13 %. Brier von `root_win_p`
  gegen den Sieg: gesamt +0,00013 [-0,00001; +0,00025], nicht signifikant. Lesart wie bei Tessa (`PREREG_entity_g2_generation_sims.md` par.4d):
  Information, klein.
- **Zugvergleich** (gespielter Zug des Schuelers main 100 gegen Lehrer, n = 14.575, Identitaet gruen auf 15.737 Zuegen):
  gleich wie main 400 in 76,1 % (R1 77,5 / R4 71,2 / R5 92,3 %), wie main 800 in 72,3 %; Top-3 88,0 bzw. 86,5 %;
  mittlerer Verlust 0,0050 bzw. 0,0065 (Suchwert-Skala). Das Entity-Netz aendert durch mehr Sims weniger Zuege als
  Tessa (Tessa @100 gegen @400: 67,8 %).
- Sechs Standard-Kennzahlen: entfallen (Sonde ueber Records, keine Arena; Staerke kommt aus der Arena der Erzeugung).

**Hintergrund 2D (nicht uebertragbar):** @100 war die Suche in Runde 1 schlechter als das Netz und
bis Runde 3 nicht besser, @400 ab Runde 2 klar voraus; daraufhin b02 komplett @400 (par.11d/12).

**Mit dazu (Fenster der zweiten Generation):** ob das Entity-Netz mehr Wertdaten braucht oder ob
der steigende Val-Brier von g1 eine Verteilungsverschiebung ist, trennt eine zusaetzliche Validierung
auf zurueckgehaltenen v34-b01-Dateien (`checkpoint_val_eval.py`); beide Val-Saetze schlechter =
Datenmangel (mehr Schwarm), nur der Tessa-Satz schlechter = Verschiebung (passender Lehrer, DAgger).

## par.6c Fahrplan bis zum ersten Self-Play (Nutzer 2026-12-02)

Nutzer 2026-12-02: *"ich wuerd es fuer die generation mit lambda 0.3 dann mal lassen und mich langsam ins
self play begeben"*, dann *"trag das als fahrplan bis zum self play ein"*. Dieser Absatz ist ein PLAN;
erledigt ist nur, was ausdruecklich so markiert ist. Er ersetzt die Zeile "Reihenfolge bis g2" in STATUS.

**Festgehalten fuer diese Generation (ENTSCHIEDEN):** das Wertziel des Erzeugers ist die Form lam03
(Margin-Kopf, Rest-Ziel, Beimischung lambda 0,3, Wert-Stichprobe q 1/4, Wertgewicht 0,2; Wertziel
par.10.34, par.10.35). Vor dem Self-Play laufen KEINE weiteren Offline-Arme zu Ast M. Begruendung
(HERLEITUNG aus Wertziel par.10.28-10.35): der gepoolte Brier ging von 0,19753 (rest) ueber 0,19654
(mixflat) und 0,19603 (mixsub4) auf 0,19559 (lam03), der letzte Schritt liegt in der Groesse der
Seed-Streuung je Runde (0,001 bis 0,0025, par.10.33); alles ist offline auf Tessa-Partien gemessen, keine
Partie ist bisher mit einem Margin-Kopf in der Suche gespielt; der Kopf sieht 18.500 Partien, dagegen
helfen eigene Partien.

| Nr. | Schritt | Fertig, wenn | Stand 2026-12-02 |
| --- | --- | --- | --- |
| 1 | A1 nachtrainiert auf lam03 ep2 (Wertziel par.10.36) | Regel par.10.36 ausgewertet. Besteht sie, ist der Kandidat `entity-marginlam03a1`, sonst lam03 ep2. Blockiert nichts: die Bloecke sitzen auf einem fertigen Checkpoint | ERLEDIGT 2026-12-02: Regel bestanden (R1 -0,00171 / -0,00378, keine Runde schlechter), Kandidat `entity-marginlam03a1` |
| 2 | M2: nativer Margin-Pfad fuer den Kandidaten | Paritaet nativ gegen PyTorch auf dem Kandidaten-Checkpoint bestanden, Rundenbloecke auch im Tiling (Pflichtpunkte Wertziel par.4j), Anker-Invarianz gruen | ERLEDIGT 2026-12-02: Paritaet auf `entity-marginlam03a1` s1/s2 bestanden (max. 2,1e-6, Block je Runde korrekt, Wertziel par.10.36); Anker gruen seit dem Wheel-Bau vom selben Tag |
| 3 | M3: EINE gespiegelte Arena Kandidat gegen g1 (par.7a; Uebernahmeregel Wertziel par.4j), mit genau dem Netz und der Spec, die erzeugen sollen; Strafleisten-Korrektur der Margin-Seite 0 | Regel ausgewertet, sechs Standard-Kennzahlen im Bericht. Start nur mit dem Nutzer | ERLEDIGT 2026-12-02: bestanden, lam03a1-s2/E[u] gegen g1 Margin +7,35 KI [+3,72; +10,98], Block-z +2,14 (Wertziel par.10.37); Erzeuger von g2 |
| 4 | Vorstufe Sims-Zahl des Schwarms (par.6b) mit dem Kandidaten, Vergleich gegen den zweiten Wurzelwert `root_win_p` | kleinste Stufe gewaehlt, bei der die Suche in R1-R4 vor dem Netz liegt | ERLEDIGT 2026-12-02: Schwarm main 400 (par.6b, Ergebnis) |
| 5 | Probe-Chunk des Self-Plays mit Linien-Spec und Kandidat | die g2-Record-Felder (par.10.23) stehen in den Records, `root_win_p` ist P(Sieg); geklaert, ob S0-Records policy-frei sind (par.9c Nr. 3); Kosten je Partie im Artefakt; Chunk-Groesse 10 gegen 50 gemessen (par.9c Nr. 12, 10 Threads fest) | ERLEDIGT 2026-12-02 (`g2_probe_chunk_check.json`, je Klasse 20 Partien, Erzeuger-Spec final): alle Such-Records
tragen `root_q`, `root_win_p`, `root_child_q`, `search_sims`, `played_action` (Wuerfel-Klasse ohne die Ausloeser-Records),
`root_win_p` weicht auf ALLEN Such-Records von `root_q` ab (P(Sieg) gegen E[u]); jeder Tiling-Record traegt `tiling_choice`
(S0 rund 77 %, Loeser rund 23 %, Loeser = Runde 5); `hidden_bonus_chip_kinds` auf allen Records, `pending_stage` und
`spent_bonus_chips` nur wo nicht leer (`serialize.rs:371`); Wuerfel-Seite auf allen Wuerfel-Records; Wert-Schwarm
`policy_target_valid` False auf den Billigzuegen; Budgets Sockel main 565, Schwarm main 400, Teilknoten nach R2. S0-Records:
Policy-Gewicht 0 im Cache (`corpus_dataset.py:2003-2007`), gewollt. Kosten je Partie (20 Partien, chunk 10): policy 3,78,
Wuerfel 3,15, value-deviate 2,93, value-excursion 2,22 s. Chunk 10 gegen 50 (policy, je 100 Partien): 3,235 gegen 2,957 s
je Partie (-8,6 %, ein Lauf je Stufe) -> **chunk 50** ins Rezept ||
| 6 | Offene Nutzer-Entscheide des Fensters (`PREREG_entity_g2_window.md` par.8) | entschieden und dort eingetragen | ERLEDIGT 2026-12-02: Mengen 26.000 Partien, RAM begrenzt nicht, DAgger-Korpus bleibt draussen |
| 6b | Buchung der offenen Rundenabrechnung (Ast M, Abschnitt unten) mit Abbau der Strafleisten-Kruecke | Arena und U-Brier nach der registrierten Regel | ERLEDIGT 2026-12-02: uebernommen, Strafleiste faellt, Erzeuger `g1-b58` mit `models/g1-b58.spec.json` (Ergebnis unten) |
| 7 | Generationswechsel nach `/mosaic-generation-turnover` | Maschine frei, Erzeuger eingefroren (Modell PLUS Spec), Snapshot belegt | offen; vorher Sitzungswechsel (Nutzer 2026-12-02). Mit g1-b58: neue Referenz-Probedatei und Teil 2 der Remote-Anleitung (Datei, sha256) |
| 7b | Tessa-Erzeugung: rund 7.500 neue Partien (2.000 Sockel abzueglich Bestand, 8.000 Schwarm), korrigierter Motor, Tessa-Spec (`PREREG_entity_g2_window.md` par.4) | Partien erzeugt, Fortschritt sichtbar, Kosten im Artefakt. Haengt nicht an M3, kann vor Nr. 3 laufen; Start nur mit dem Nutzer | Sims-Vorstufe: @400 (`PREREG_entity_g2_generation_sims.md` par.4b); Rezept fertig; laeuft seit 2026-12-02 auf einer zweiten Maschine nach `docs/additional_machine.md`; Reproduktionspruefung GRUEN (`tessa_remote_repro.json`: 10 Partien, 2.055 Records Feld fuer Feld gleich, ausgenommen `game_id`, `state.log`, `state.dome_pool_view` als Anzeigefelder, Werkzeug-Standard); value-deviate laut Nutzer noch rund 3 h |
| 8 | Start der Erzeugung mit Dosispruefung (`PREREG_entity_g2_dose_curve.md` par.7b) | Lauf gestartet, Fortschritt sichtbar | Rezept `models/entity_g2_generation.recipe.json` gebaut (2026-12-02), seit dem Buchungs-Ergebnis auf g1-b58 mit `models/g1-b58.spec.json`; Schwarm-Sims 400 (Vorstufe par.6b); chunk 50 (Probe-Chunk), Sockel-Aufteilung policy / Wuerfel 2.000 / 2.000 ENTSCHIEDEN |
| 9 | **Netz-Audit vor dem g2-Training** (Wiedervorlage "Pruefkanaele" unten; Nutzer 2026-12-02: *"so eintakten und notieren"*) | Artefakte liegen vor und sind im Fenster-Prereg ausgewertet: `input_range_survey_<cache>.json` (Eingangs-Inventur mit Konstanten-Abgleich), `value_residual_report_<netz>.json` (Residuen-Report), `target_audit_<cache>.json` (Zielpruefungen Z1-Z3), Ergebnis des Perspektiv-Tests (Rust-Test gruen); Befunde gehen in EINEN Skalen-/Korrektur-Umbau | ERLEDIGT 2026-12-03 vor g2-b01: Pruefungen 1-4 ohne Defekt, Restbefund R5-Kalibrierung des Wertkopfs (`PREREG_entity_g2_net_audit.md` par.5c) |

**Bewusst NICHT vor dem Self-Play:**
- Ein lambda unter 0,3. Die Reihe 0,7 / 0,5 / 0,3 ist monoton und am Rand offen, 0,3 bleibt VORLAEUFIG
  (Wertziel par.10.35). Im Self-Play kommt der Suchwert aus der eigenen Suche mit dem neuen Kopf statt
  aus Tessas Suche; das Optimum verschiebt sich ohnehin.
- M4 (Blattwert P(Sieg) gegen E[u] als Vergleichsarm, Wertziel par.4j). **ENTSCHIEDEN (Nutzer
  2026-12-02: *"M4 nach dem Start"*):** nach dem Start der Erzeugung; es ist dasselbe Netz mit anderem
  Blattwert, und `root_win_p` steht ohnehin in den Records. STATUS nannte bisher "M0-M4" vor g2.
- M6 (Abbau der Punkte-Koepfe), nach dem Start. **Befund dazu (Koordinator 2026-12-02, Nutzer: *"die frage ist nur wie
  robust es ist. nicht dass wir dann wieder 0:0 spiele haben"*):** ungeklemmte Punkte (`scores_unclamped`) gehen heute
  NUR noch ueber die Punkte-Koepfe ins Training ein (`corpus_dataset.py:1681`, `points_forecast` und Gegner-Punkteziel,
  Gewicht 0,5); der Margin-Kopf liest die geklemmten `scores` (`effective_margin_of_step`, `corpus_dataset.py:446`), und
  der Margin-Verlust liest weder `values` noch `values_wdl` (`train.py:1937-1940`, Aufruf `train.py:703-709` mit
  `margin_eff_final`). Wie oft die Klemmung greift (Stichprobe 60 Dateien des g1-Trainingsfensters, 600 Partien, Endstand):
  bei 2 von 1.200 Seiten liegt der ungeklemmte Endstand unter 0 (0,17 %, Werte -7 und -6), 0 Partien enden 0:0. Die
  0:0-Partien der Fruehzeit (Stufe 2, rund 7 %, `archive/history.md` "Ursachensuche: 0:0-Partien") waren ein Effekt
  der Klemmung bei schwachem Wertsignal. M3 hatte 0 % 0:0 (`zerozero_anteil` beider Seeds). **Pflicht fuer M6:**
  `zerozero_anteil` und der Anteil Seiten mit ungeklemmtem Endstand unter 0 in der M6-Arena als Waechter berichten;
  steigt einer davon deutlich, wird der Abbau nicht uebernommen. Nicht gemessen: wie oft der Stand WAEHREND der Partie
  bei 0 klemmt (die Records tragen den Endstand; der Zwischenstand steckt im Zustand und ist nicht ausgezaehlt).
  **M6 verschaerft (Nutzer 2026-12-02: *"M6 verschaerfen, eigene Punkte als Pflicht. weil wir muessen dann noch immer den
  point weight autotunen"*):** der Punkte-Kopf faellt nur, wenn Siegquote, Margin UND eigene Punkte (Standard-Kennzahl 5)
  nicht deutlich schlechter sind und die 0:0-Waechter ruhig bleiben. Begruendung des Nutzers: der Punkte-Kopf zieht das
  Netz bewusst Richtung mehr eigener Punkte (Leitstern "Sieg mit vielen Punkten"); der Margin-Kopf belohnt nur den
  Abstand. **Wiedervorlage dazu:** das Punktegewicht (heute `POINTS_WEIGHT` 0,5, von Hand) automatisch einstellen. Vorlage
  und Warnung: die selbstregelnden Gewichte (Unsicherheitsgewichtung) trugen beim Wertgewicht nicht
  (`PREREG_entity_value_target.md` par.10.32); die Form des Autotunes ist offen und vor dem Lauf zu registrieren.
- Ast W, Ast S, Ast H, Netz-Tiling S1 ff. (eine Generation mit sauberer Zuordnung, par.8, par.9b R3). S1 laeuft parallel zum g2-Training und darf das g2-Netz nach bestandenen Abnahmen begleiten (R3 fuer S1 geaendert 2026-12-02, par.9b).

**Bau vor dem g2-Training (nicht vor dem Self-Play; Nutzer 2026-12-02: *"das darf nicht unser bottleneck
sein wenn es dem value head hilft"*, Fenster `PREREG_entity_g2_window.md` par.8 Nr. 2):** Ladepfad, der ein
Fenster ueber den Arbeitsspeicher hinaus traegt. Der vorhandene Ausweg `MOSAIC_PLANES_LAZY=1` taugt dafuer
NICHT: Einzelzugriffe auf den lzf-komprimierten Cache sind laut Messung im Code rund 400.000-mal langsamer
als im RAM (`corpus_dataset.py:2307-2312`, 205 ms je Zustand). Kandidaten, billigste zuerst (HERLEITUNG,
nichts davon gebaut oder gemessen): (a) Policy-Ziele duenn statt dicht speichern (heute 415 x float16 je
Zeile, auch fuer maskierte Schwarm-Zeilen); (b) unkomprimierte Spalten als Speicherabbild (`np.memmap`) mit
Batch-Zugriff statt Einzelzugriff; (c) Block-Mischung: zusammenhaengende Bloecke lesen, in einem Puffer
mischen. Abnahme: Trainingsergebnis bitgleich bzw. innerhalb der Seed-Streuung gegen den RAM-Pfad auf einem
Fenster, das in beide passt, plus Durchsatz je Epoche im Artefakt. Zeitpunkt: muss erst stehen, wenn das
Fenster die Grenze tatsaechlich reisst; die Verdopplungsstufen der Dosispruefung (bis 4.000 neue Partien,
rund 0,75 Mio. Zustaende) passen nach der Messung oben voraussichtlich noch in den RAM (HERLEITUNG).
**(a) GEBAUT 2026-12-02 (Nutzer: *"bau die duennen policy-ziele gleich mit"*):** `engine/py/sparse_policies.py`
(CSR im RAM, Zugriff liefert die dichten Zeilen; Datei auf der Platte unveraendert, kein neuer Cache-Schluessel),
eingebaut in `corpus_dataset.MosaicDataset` (Laden aus HDF5 und nach dem Cache-Bau, `get_batch`), Notausgang
`MOSAIC_POLICIES_DENSE=1`. Abnahme auf dem g1-Fenster (`tools/probes/sparse_policies_check.py`, Artefakt
`sparse_policies_check.json`): alle 3.609.480 Zeilen bitgleich zur Datei, `get_batch` auf 50.000 Zufallszeilen
gleich; Speicher 2.995.868.400 -> 71.100.368 Byte (2,4 Prozent), im Mittel 2,92 Eintraege je Zeile; Laden
15,5 s statt 4,7 s fuer das Feld. Holen je Batch (256 Zeilen, 2.000 Batches, 6 Threads) 0,248 statt 0,042 ms,
bei 14.099 Batches je Epoche rund +3 s je Epoche (HERLEITUNG). (b) und (c) nicht gebaut.

**Bau vor dem g2-Training: offene Rundenabrechnung in den verbuchten Stand (registriert 2026-12-02, VOR Bau und
Lauf; Nutzer: *"andere ideen um das sichtbarer fuer den margin kopf zu machen?"*, dann *"mach weg 1"*):** Anlass:
H2 deutet an, dass der Rest-Kopf die offene Strafe nicht sauber einpreist (Suchknoepfe par.4f, Zwischenstand). Heute
ist verbucht nur der angezeigte Stand (`players[].score`); was die Rundenabrechnung schon sicher abzieht (belegte
Strafleiste -1 bis -4 je Platz, Startspielerstein -2, Fliesen aus sicher unplatzierbaren Reihen, Regel
`docs/engine_manual.md` "Round-End Settlement", Rechnung `round_end::projected_unplaceable_penalty`), steckt im
geschaetzten Rest. **Bau:** m_now = verbuchter Stand PLUS diese sicheren Abzuege je Spieler (Regelarithmetik, kein
Gewicht), in Cache-Feld `margin_now` (Knopf, eigener Cache-Schluessel) und in der Auslese des Netzes (Flachvektor
bekommt die offene Abrechnung je Spieler; neue Breite, Erkennung an der Breite wie Ast C); Zielgroesse M* unveraendert.
Untergrenze 0 (Bau, am Code gelesen): die Abrechnung zieht Strafleiste und Startspielerstein als EINE Summe ab und
klemmt einmal, NACH den Tiling-Punkten der Runde (`round_end.rs:447-458`, `board.rs:337-340`). **Gebucht wird OHNE
Klemmung** (Nutzer 2026-12-02: *"ja, stell auf ungeklemmt um"*): ob die Untergrenze greift, haengt an den noch
ausstehenden Tiling-Punkten und ist damit unsicher, gehoert also in den geschaetzten Rest. **Test (gepaart, Regel vor dem
Lauf):** Training mit gegen ohne Buchung, sonst gleiches Fenster und gleiche Seeds (2 Seeds), offline U-Brier je Runde
(Datei-Bootstrap) und gespiegelte Arena (Referenz = ohne Buchung, Seite A); uebernommen, wenn die Arena nicht deutlich
schlechter ist (Regel wie Ast M) UND der U-Brier in keiner Runde signifikant schlechter. Bei Uebernahme wird H2 mit dem
neuen Netz wiederholt (die Krucke sollte dann entbehrlich sein).
**Testfassung geaendert (registriert 2026-12-02, VOR dem Lauf; Nutzer: *"Aller voraussicht uebernehmen wir die margin
Korrektur sowieso. Die frage ist eigentlich nur mit oder ohne strafleisten shaping"*):** die getrennte Arena "mit gegen
ohne Buchung" entfaellt; Buchung und Krueckenabbau werden in EINER Arena geprueft. Seite A = heutiger g2-Erzeuger
(`alphazero_g1-b54_leafeu.onnx`, vorher `entity-marginlam03a1-s2`, Spec `models/entity_g2_generation.spec.json`, Strafleiste 0,3), Seite
B = gebuchtes Netz nach A1, `alphazero_g1-b57_leafeu.onnx` (Seed 1) bzw. `g1-b58` (Seed 2; Basis-Trainings g1-b55/b56) mit eigener Spec `models/g1-b57.spec.json` bzw. `g1-b58.spec.json`
(einzige Abweichung `floor_shaping_w` 0); je Netz ein Arena-Seed (b57: 20261883, b58: 20261884), @400,
`MOSAIC_ENTITY_NATIVE=1`, Blockgroesse 5, Deckel 200 Paare, SPRT p0 0,50 gegen p1 0,65, `--log-games`, Kette
`tools/chains/entity_margin_booked_arena.ps1`. **Regel (wie Suchknoepfe par.4f):** Erzeuger von g2 wird das gebuchte
Netz ohne Strafleiste, AUSSER ein Seed endet auf H1 (A deutlich besser), der gepoolte Block-z ist <= -1,96 oder die
gepaarte Margin-KI (Block-Ebene) liegt ganz unter -3. Zusaetzlich bleibt die Offline-Bedingung: U-Brier je Runde des
gebuchten Netzes in keiner Runde signifikant schlechter als lam03a1 (Datei-Bootstrap; Vergleichbarkeit des Val-Satzes
bei der Auswertung pruefen). **Rueckfall** (Regel verfehlt): `-Stage h2`, gebuchtes Netz mit 0,3 (A) gegen 0 (B), Seeds
20261885/86, gleiche Regel; faellt die Krucke dort nicht, wird der Erzeuger das gebuchte Netz MIT 0,3. Welches der
beiden gebuchten Netze Erzeuger wird, entscheidet die Margin B-A je Seed. Bericht: sechs Standard-Kennzahlen, besonders
Strafpunkte je Seite.
**ERGEBNIS (2026-12-02, Koordinator): Buchung uebernommen, Strafleisten-Korrektur FAELLT; Erzeuger von g2 wird
`g1-b58` mit `models/g1-b58.spec.json` (Strafleiste 0).** Namen nach `docs/generation_naming.md` (Basis g1-b55/b56,
A1 g1-b57/b58; Seite A g1-b54). Artefakte `paired_booked_main_s2026188{3,4}.json`, `arena_columns_booked_main_*`,
`plate_points_booked_main_*`; Wanduhr 1.016 / 778 s (10 Threads, Maschine sonst frei). Grundmenge Paare (Block = 5
Paare), Einheit Punkte je Partie, Margin B minus A auf Block-Ebene.

| Seed (B-Netz) | Paare | Partien A : B | SPRT | Punkte A / B | Strafpunkte A / B | volle Spalten A / B | Margin B-A [KI] |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 20261883 (g1-b57) | 60 | 53 : 67 | H0 | 55,9 / 55,5 | 8,5 / 10,5 | 0,83 / 0,92 | -0,37 [-4,43; +3,70] |
| 20261884 (g1-b58) | 45 | 38 : 52 | H0 | 55,0 / 57,1 | 8,4 / 8,6 | 0,74 / 0,91 | +2,18 [-1,60; +5,95] |

Gepoolt 91 : 119, Block-z aus Sicht von B +2,32 (21 Bloecke; `tools/gating_block_z.py` meldet aus Sicht von A -2,32),
Margin B-A +0,72 [-2,10; +3,54]; 0:0-Anteil 0. Regel: kein Seed auf H1 fuer A, Block-z nicht <= -1,96 gegen B (fuer B
signifikant positiv), Margin-KI nicht ganz unter -3 -> B wird uebernommen. **Offline-Bedingung erfuellt:** gepaarter
U-Brier gebucht minus ungebucht (g1-b57 gegen g1-b53, g1-b58 gegen g1-b54), Pruefhaelfte des Tessa-Val-Satzes (75
Dateien; R1 28.520, R2 33.715, R3 32.918, R4 31.765 Zustaende), Datei-Bootstrap 1.000 Ziehungen: in keiner Runde und
keinem Paar signifikant schlechter (gepoolt R1 +0,00016 [-0,00096; +0,00124], R2 -0,00010, R3 -0,00088, R4 -0,00160
[-0,00364; +0,00049]; Brier gegen P(Sieg) ebenso), Artefakt `booked_paired_ubrier.json`, Werkzeug
`tools/probes/booked_paired_ubrier.py`. Erzeuger nach "Margin B-A je Seed": g1-b58 (+2,18 gegen -0,37).
- Strafleiste: ohne Buchung nahm der Margin-Kopf ohne Kruecke 13,6 gegen 7,3 Strafpunkte (Suchknoepfe par.4f); mit
  Buchung +2,0 (Seed 1) bzw. +0,1 (Seed 2). B baut in beiden Seeds mehr volle Spalten.
- **Befund im A1-Werkzeug:** `round_block_probe.flat_columns()` speicherte nur Runde und Punktestaende; an der
  Buchungs-Breite 890 rechnete die Blockauswertung damit E[u] mit dem angezeigten statt dem gebuchten Stand
  (Selbstkontrolle `block_recompute_max_abs_dev_val` 0,157 bzw. 0,131, bei lam03 0,0, ohne Abbruch). Das Training der
  Bloecke war richtig (`ds.margin_now` = gebuchter Stand), aber die U-Brier-Zahlen von g1-b57/b58 in
  `round_block_posttrain_g1-b5{7,8}.json` sind zu schlecht (um 0,0004 bis 0,0046) und der Fruehstopp je Block hat auf
  dieser Groesse gewaehlt (Epochen R1 4, R2 2, R3 1, R4 1). Das benachteiligt die gebuchte Seite; das Ergebnis oben ist
  damit konservativ. Behoben 2026-12-02 (Spalten nach Breite, harter Abbruch bei Abweichung). **ENTSCHIEDEN (Nutzer
  2026-12-02: *"b58 bleibt so. gut genug als erzeuger für g2."*):** kein A1-Neulauf mit dem reparierten Werkzeug;
  g1-b58 bleibt Erzeuger. Begruendung: der gepaarte U-Brier mit richtigem Stand zeigt b58 nicht schlechter als b54
  (oben), und der Skalen-Umbau vor dem g2-Training bringt ohnehin ein neues Training mit A1 auf dem reparierten Werkzeug.
**GEBAUT (2026-12-02):** `engine/src/margin_booked.rs` (Abzug `pending_settlement_deduction`, Wheel-Exporte
`margin_booked_values_from_json`, `pending_settlement_deductions_from_json`), Knopf `MOSAIC_MARGIN_NOW_BOOKED`, Block
`[d_ego/100, d_opp/100]` ganz hinten im Flachvektor (Breiten 890/938/920/968, Engine mit Zwischenstufen-Block 1189/1237/1219/1267, bis 2026-12-20 1792/1840/1822/1870), Cache-Marker
`|marginbooked_v1`/`+marginbooked_v1`, Auslese im Graphen und nativ. Buchung OHNE Klemmung. Abnahme: Rust-Tests gruen
(u.a. Buchung = ungeklemmte Abrechnung ueber 20 Zufallspartien, Tiling-Abzug konstant bis zur Abrechnung), Python 99
Tests gruen, Anker Drift und Konservierung GRUEN (`anchor_*_20261202d.json`); Paritaet nativ gegen PyTorch auf einem
Netz der Breite 890 (lam03a1-s2 mit Nullspalten, 300 Korpus-Zustaende) BESTANDEN, max. 2,0e-6. Breite 920 (mit
Chip-Gedaechtnis) auf diesem Korpus nicht pruefbar (Zustaende vor den Record-Feldern `3d3e0fcf`), nachholen mit neuen
Records. **Haeufigkeit** (Stichprobe 30 Dateien des g1-Trainingsfensters, 115.658 Spieler-Zustaende in Drafting und
Tiling): offener Abzug bei 53 % (Median -2, Minimum -12); Stand plus Abzug unter 0 bei 3,4 %. Die ungeklemmte
Buchung betrifft also einen nennenswerten Teil; die Wahl gegen die geklemmte Naeherung war richtig.

**Wiedervorlagen fuer das g2-Training:**
- Skalierung der Netzeingaenge (Nutzer 2026-12-02: *"ja, zusammenlegen mit den Ergebnissen der Sonde. dann wird es
  relevant fuer g2 training"*): die Buchungs-Eingaenge liegen nach Regel fest in [-0,12; 0] (Abzug hoechstens -12:
  Strafleiste 4 Plaetze -1..-4 plus Startspielerstein -2, `margin_booked.rs:159-164`), die Punkte-Spalten auf `/100`
  seit dem ersten Commit ohne Herleitung (`dacf4b4e`, `agents/neural_net.py:53-54`). Die Sonde
  `tools/probes/input_range_survey.py` misst die Bereiche aller Eingaenge; schlecht skalierte Eingaenge (Buchung
  dann `/12`) werden in EINEM Umbau korrigiert (neuer Cache-Marker, Training, A1) und gegen den unveraenderten Stand
  gemessen (U-Brier je Runde, Arena), Regel vor dem Lauf.
- **Pruefkanaele fuer Eingaenge und Ziele des Netzes = Fahrplan Nr. 9 "Netz-Audit"** (Nutzer 2026-12-02: *"so
  eintakten und notieren"*, *"spaeter: Invarianz-Tests und Konstanten-Abgleich ist mir zu unpraezise"*; Anlass: die
  Buchungs-Skala wurde zufaellig gefunden, symmetrische Defekte sieht keine Arena). Alle Pruefungen laufen auf dem
  g1-Cache (gebucht, Breite 890) bzw. dem Erzeuger g1-b58, ausser (3) auf g2-Partien (unten), VOR dem g2-Training;
  jede schreibt ein Artefakt.
  (1) **Eingangs-Inventur mit Konstanten-Abgleich** (`tools/probes/input_range_survey.py`): je Flachspalte und
  Ebenen-Kanal min/max/Std/p1/p99/Anteil != 0, Flags konstant/klein/gross/binaer. Konstanten-Abgleich als Teil davon:
  je Normierungskonstante im Merkmalscode (`/100`, `/5`, `/10` ...) das Regelmaximum aus `docs/engine_manual.md` und
  der beobachtete Bereich nebeneinander; auffaellig, wenn das Regelmaximum geteilt durch die Konstante unter 0,5 oder
  ueber 2 liegt (Buchung heute: 12/100 = 0,12). Eichpunkt vor dem Lesen: Punktestaende (Index 88/140) etwa 0 bis 0,6,
  Buchung in [-0,12; 0].
  **ERGEBNIS (1) Eingangs-Inventur, 2026-12-02** (`input_range_survey_g1_booked_train.json`, Stichprobe 200.000 von
  3.609.480 Zustaenden des gebuchten g1-Trainings-Caches `.cache_1d981c2d2904.h5`, Seed 0; Gegenlauf auf dem Val-Cache
  `input_range_survey_g1_booked.json`; Einheit Rohwert des Netzeingangs nach Normierung). Eichpunkte stimmen (Runde
  1/6-5/6, Punktestaende 0-0,91 mit p99 0,52, Buchung genau [-0,12; 0]). Von 470 nicht-binaeren, nicht konstanten
  Flachspalten liegen NUR die zwei Buchungsspalten unter 0,25 im Betrag (Std 0,024); keine Spalte ist gross (Betrag
  > 3 oder Std > 1,5). Ebenen: alle Kanaele binaer ausser 77 `special_yield` (0-6, Std 1,17) und 78
  `special_unlock_distance` (0-3, Std 0,65), beide unnormiert. 23 Flachspalten sind im Korpus konstant 0 (12
  Belegungsfelder der Kuppel-Auslage, 7 Phantom-Anteile: alle des Gegners und Reihe 0 eigen, 4 Phasen-Flags
  Startaufstellung/Wertung/Ende/Final; Ursache vermutlich bauartbedingt, ungeprueft). Das Flag "klein" (p99-p1 < 0,1)
  trifft ueberwiegend DUENN besetzte Spalten (Anteil != 0 unter 1 %), nicht klein skalierte; fuer die Skalenfrage
  zaehlt der Betrag. Folge fuer den Korrektur-Umbau: Buchung `/12`; Kanaele 77/78 auf [0, 1] (`/6`, `/3`) als
  Kandidat, Wirkung offen; die konstanten Spalten sind tote Eingaenge ohne Schaden, kein Umbau noetig.
  (2) **Residuen-Report des Wertkopfs** (Werkzeug zu bauen): Fehler E[u] minus u(M*) und P(Sieg) minus Ausgang je Zustand
  auf der Pruefhaelfte des Tessa-Val-Satzes, gruppiert nach belegter Strafleiste (0-4), Startspielerstein, Runde,
  vollen Spalten (0-5), Anzahl offener Plattenkriterien, Phase. Auffaellig: Gruppe mit mindestens 500 Zustaenden, deren
  mittlerer Fehler per Datei-Bootstrap (1.000 Ziehungen) ganz auf einer Seite von 0 liegt.
  (3) **Zielpruefungen** (Werkzeug zu bauen, Artefakt `target_audit_<cache>.json`), Stichprobe 200 Partien aus dem
  Fenster, Ziele aus dem Spielverlauf neu gerechnet gegen den Cache: Z1 M* (`margin_eff_final`), `wdl_outcome` und die
  Gleichstandsregel gegen die Engine-Endwertung; Z2 `m_now` mit und ohne Buchung gegen die Engine
  (`pending_settlement_deductions_from_json`); Z3 Policy-Ziele: Summe 1 (Toleranz 1e-4), Masse auf illegalen Zuegen 0,
  Entropie je Knotenart und Runde, Anteil `policy_target_valid` False je Klasse gegen das Rezept. Jede Abweichung
  wird einzeln gelistet (Partie, Zug, Feld).
  **Grundmenge geaendert (Nutzer 2026-12-03: *"Ja, auf g2-Partien"*):** Z1-Z3 laufen NICHT auf dem g1-Cache, sondern
  auf 200 Partien aus `data/window_entity_g2.txt` (Fenster von g2-b01, `tools/build_window_entity_g2.py`), denn
  deren Records schreibt der neue Motor (Buchung, Tiling-Felder, Weg C), und auf ihnen trainiert g2-b01. Erst
  moeglich, wenn das Fenster vollstaendig gebaut ist.
  (4) **Perspektiv-Test des Kodierers** (Rust-Test, braucht einen Build ausserhalb einer Messung): fuer 200 Zufalls-
  Stellungen (Muster `random_full_game_states`, `margin_booked.rs:245`) liefert `state_to_features_direct` bitgleiche Flachvektoren und Ebenen, wenn die
  beiden Spielerbretter samt Punktestand und Startspielerstein getauscht und `current_player` umgedreht wird (der
  Kodierer ist ego-relativ, `features.rs` Abschnitt 5); dazu die Buchungswerte (Ego/Gegner) vertauscht. Prueft den
  Kodierer, nicht das Netz.
  (5) **Wirkungs-Inventur** (Spaltennorm der ersten Schicht mal Std des Eingangs; Block-Ablation: Abschnitt auf seinen
  Mittelwert, Aenderung von U-Brier und Policy-Verlust auf dem Val-Satz) mit dem ersten Checkpoint nach dem
  Korrektur-Umbau, als Vorher-Nachher gegen g1-b58.
  (6) **Ueberschaetzung bei vielen offenen eigenen Kriterien in Runde 3** (eingetragen 2026-12-03, Nutzer: *"ja trag
  es in die pruefkanaele ein"*; Befund aus `PREREG_entity_g2_net_audit.md` par.9a, Nebenbefund der Regel R5 x Ego 10+).
  Gemessen (`value_residual_report_<netz>_cross.json`, Tessa-Val-Satz 150 Dateien, err_u in U-Einheiten je Zustand,
  Gruppe `round_x_open_ego`): R3 x Ego 10+ (n 4.186) err_u g1-b58 0,0112, g2-b01s1 0,0286, g2-b01s2 0,0248, D gegen
  g1-b58 in beiden Seeds mit KI ganz ueber 0. Innerhalb von Runde 3 (n 32.918) ist der Fehler NICHT gleichmaessig:
  `g2-b01s1_p` (vor A1) R3 gesamt -0,0018, aber Ego 7/8 -0,0128 / -0,0123 (n 6.741 / 6.345) gegen Ego 9/10+
  +0,0277 / +0,0222 (n 4.200 / 4.186). A1 verschiebt Runde 3 als Ganzes um rund +0,009 (R3 gesamt nach A1 +0,0069)
  und jede Ego-Gruppe ungefaehr mit (Ego 7/8 -0,0042 / -0,0047, Ego 9/10+ +0,0364 / +0,0286): der Rundenblock
  korrigiert einen Mittelwert je Runde und kann eine Neigung INNERHALB der Runde nicht beheben; hier vergroessert er
  sie in den Gruppen, die schon ueber 0 lagen. Offene Fragen fuer den Korrektur-Umbau (alle HERLEITUNG, ungeprueft):
  (a) Wertziel: bei lambda 0,3 ist der Suchwert der Wurzel ein grosser Teil des Ziels; ist die Suche in R3 bei vielen
  offenen Kriterien zu optimistisch, lernt der Kopf das (pruefbar ueber `root_q` gegen Ausgang in derselben Zelle,
  und ueber den lambda-Sweep g2-b08/b17/b18); (b) A1: Rundenblock ohne Bezug zu den offenen Kriterien (pruefbar:
  Rest-Residuum je Ego-Gruppe vor gegen nach A1, wie oben, auf beiden Seeds; Bau einer kriterienbewussten
  Kalibrierung erst nach (a)); (c) Eingaenge der Kriterien schlecht skaliert (Arm g2-b13); (d) Stellvertreter-
  Effekt der Plattenkombination (Nutzer 2026-12-03: *"ja, ergaenz das als (d)"*): "offene Einheiten" zaehlt nur ueber
  die drei aktiven Wertungsplatten (`open_units`, `tools/probes/value_residual_report.py:215`), und die Plattenarten
  liefern sehr verschieden viele Einheiten (Reihe/Spalte bis 6, Diagonale bis 2, Rand und Wildfelder je hoechstens
  1). Ego 10+ in R3 ist damit zum Teil ein Merkmal der Kombination (z.B. Reihe plus Spalte aktiv), nicht der
  Spielweise. Pruefweg: die Zelle R3 x Ego 10+ (und zum Vergleich R3 x Ego 7-9) nach aktiver Plattenkombination
  aufteilen (Abschnitt 2 One-Hot, Indizes 27-34, im Werkzeug schon dekodiert), gepaart gegen g1-b58; traegt eine
  Kombination den Fehler, ist es eine Platten-, keine Mengenfrage. Groesse: ob 0,02 U-Einheiten in einem Teil von R3
  Partien kosten, ist offen.
  **ERGEBNIS (a) und uebrige Merkmale, 2026-12-03** (Nutzer: *"schau dir die anderen merkmale fuer r3 auch an"*,
  *"bau den zielvergleich ein und miss mit"*; Werkzeug erweitert um Runde x Strafleiste/volle Spalten/Startspieler/
  Phase und um das Trainingsziel der Seite t = 0,3 x Ausgang + 0,7 x p_root, ohne root_q t = Ausgang, wie
  `corpus_dataset.prepare_margin_side_mix`; Artefakte `value_residual_report_<netz>_cross.json` (Tessa-Val,
  Pruefhaelfte) und `..._cross_g2val.json` (Val-Split von g2-b01, 40 Erzeuger-Partien); Einheit Wahrscheinlichkeit
  je Zustand, KI Datei-Bootstrap; die Regelzelle R5/10 reproduziert sich bitgleich):
  - **(a) Das Trainingsziel ist NICHT die Quelle.** Ziel minus Ausgang in R3: Tessa-Val -0,0085 [-0,0099; -0,0069]
    (n 32.918), g2-Val -0,0037 [-0,0068; -0,0007] (n 17.609), also leicht PESSIMISTISCH (p_root allein -0,018 bzw.
    -0,007). In R3 x Ego 10+ nicht von 0 verschieden (Tessa +0,0089 [-0,013; +0,032], g2-Val -0,020 [-0,053;
    +0,013]). Das Netz liegt UEBER seinem Ziel: Netz minus Ziel in R3 g2-b01s1 +0,0159 [+0,0127; +0,0192] (Tessa),
    +0,0124 (g2-Val), s2 +0,0078 (g2-Val), dagegen g1-b58 +0,0028 [-0,0009; +0,0065] (Tessa). Gegenprobe ohne jedes
    root_q: Tiling-Zustaende in R3 (n 8.309, Ziel = Ausgang) g2-b01s1 +0,0169 [+0,0113; +0,0223], g1-b58 -0,0080.
    Die Ueberschaetzung entsteht also im Netz von g2, nicht in lambda oder root_q.
  - **Uebrige Merkmale (err_u, gepaart gegen g1-b58, beide Seeds):** g2 liegt in Runde 3 in fast JEDER Gruppe hoeher
    (D meist +0,006 bis +0,012): eine Verschiebung der ganzen Runde, keine Zelle. Verstaerkt: Phase Tiling (D s1
    +0,0235, s2 +0,0183, n 8.309), eigene Strafleiste 2 und 3 (D +0,020 bis +0,023, n 2.230 / 568), Gegner mit einer
    vollen Spalte (D +0,037 / +0,039, n 606). R3 x Ego 10+ (oben) ist damit ein Ausschnitt dieser Verschiebung.
  - Folge (HERLEITUNG): (b) A1 traegt rund +0,006 bis +0,009 bei, der Rest liegt schon im Stand vor A1; (d) wird
    damit weniger dringlich, weil die Verschiebung nicht an offenen Einheiten haengt. Offener Pruefweg: woher die
    Verschiebung des Netzes ueber das eigene Ziel in R3 kommt (Kandidaten: Wertstichprobe q 1/4 mit ungleicher
    Gewichtung der Runden, Schwarm-Anteil im g2-Fenster, Traeger-Maske), ungeprueft. **ZURUECKGESTELLT** (Nutzer
    2026-12-03: *"schauen wir mal wie es ist nach dem dosisupdate. wir haben bereits genug offene baustellen. da
    koennen wir uns noch etwas fuer g3 und spaeter aufheben"*): erst den R3-Versatz an den Dosis-Armen g2-b19..b22
    nachsehen (gleiches Werkzeug), die Ursachensuche fruehestens in g3. Gefuehrt in `PREREG_entity_g3_window.md`
    par.2 Nr. 1.
  **Farb-Invarianz ENTFAELLT vorerst:** ob eine Farbvertauschung eine Regelsymmetrie ist, ist ungeprueft (Wandmuster
  und Wertungsplatten koennen Farben unterscheiden); vor einem Bau erst in `docs/engine_manual.md` belegen.
- Wuerfel-Klasse: Effekt messen. AUSGELAGERT am 2026-12-08 (woertlich, samt Arm g2-b06) nach
  `PREREG_entity_dice_opening_class.md` par.2.
- lambda auf den g2-Daten nachpruefen, als Sweep 0,15 / 0,3 / 0,5 / 0,7 / 1,0, je 2 Seeds (Nutzer 2026-12-03, ersetzt
  das kleine Paar 0,3 gegen 0,5; Arme g2-b08, g2-b17, g2-b18, g2-b27, seit 2026-12-03 ohne Traeger-Maske gegen g2-b25,
  `PREREG_entity_g2_lambda_sweep.md` par.1 "Umstellung des Sweeps"). Grund (HERLEITUNG): ist
  lambda wie in Wertziel par.4e das Gewicht des Ausgangs, heisst 0,3 viel Gewicht auf dem Suchwert; auf
  dem Tessa-Korpus lehrte die Suche eines staerkeren Spielers, im Self-Play die eigene, und der Kopf kann
  sich damit selbst bestaetigen.
- A1-Bloecke auf dem g2-Checkpoint neu setzen (dieselbe nachtrainierte Form), unabhaengig davon, ob der
  Erzeuger sie trug.
- Wertkopf zu gross oder Rumpf der Engpass? (Nutzer 2026-12-02: *"die frage ist ob der wertkopf dann an sich von
  der architektur zu gross ist"*, dann *"trag beide tests als wiedervorlage fuers g2-training ein"*). Lage, gelesen:
  der Margin-Kopf hat 40.047 Parameter (512 -> 64 -> 111; A1-Sonde: vier Bloecke 160.188), der Rest des Netzes
  2.254.672; das Brier-Minimum liegt bei allen lambda-Armen in Epoche 2, der Policy-Fehler faellt bis Epoche 4 weiter
  (Wertziel par.10.35); der Sweep zeigt, dass der Wert den Rumpf braucht, zu viel Wertsignal aber die Policy kostet
  (par.10.34). Zwei Tests, je 2 Seeds, auf dem g2-Fenster, Messgroessen wie Wertziel par.10.33 (Brier und U-Brier
  je Runde, Steigung, Policy-Fehler, Datei-Bootstrap):
  (1) **Epochen entkoppeln:** Rumpf des Policy-besten Checkpoints (spaete Epoche) einfrieren und nur den Wertkopf
  samt A1-Bloecken neu trainieren, je Block eigenes Minimum (Bauform `tools/probes/round_block_probe.py`, um den
  Hauptkopf erweitert). Traegt es, gibt es Policy der spaeten Epoche mit dem Wert der fruehen.
  (2) **Kleinerer Kopf als Gegenprobe:** Hauptkopf und Bloecke 512 -> 32 -> 111 statt 64. Gleich gut = der Kopf war
  zu gross; schlechter = nicht. Regeln vor dem Lauf in `PREREG_entity_value_target.md` festlegen.
  (3) **Braucht jeder Block einen eigenen 111er-Ausgang?** (Nutzer 2026-12-03: *"die frage ist ob jeder kopf einen
  111er ausgang braucht. aber das koennen wir in der kopfgroessen prereg untersuchen"*). 111 = Margin-Bereiche
  k = -55..55 (Ladezeile des nativen Pfads, `margin(K=111 k=-55..55 ...)`). Von den 40.047 Parametern je Block
  entfallen nur 7.215 auf die Ausgangsschicht (64 x 111 + 111), 32.832 auf die erste Schicht (512 x 64 + 64);
  HERLEITUNG aus den Schichtgroessen, die Summe trifft die gelesene Zahl 40.047 genau. Der 111er-Ausgang ist also
  nicht der Parameter-Posten, sondern eine Frage der Freiheitsgrade: jeder Block kann eine ganz eigene Verteilung
  ueber 111 Bereiche ausgeben. Varianten zur Pruefung, Form offen:
  gemeinsame Ausgangsschicht fuer alle Bloecke mit rundeneigener Zwischenschicht, oder Bloecke, die nur eine
  Korrektur (Verschiebung/Streckung) der Hauptverteilung lernen. Gehoert in dieselbe Registrierung wie (2).
  **Gebrauchte Breite je Runde** (gemessen 2026-12-03, Tessa-Val-Cache `.cache_2867d7ca9ff7.h5`, Zustaende mit
  Ausgang und endlichem M*, Einheit Punkte, Rest = M* - m_now wie `margin_target: "rest"`, `train.py:706`):
  1./99. Perzentil des Rests R1 -50,5/+50 (n 57.147), R2 -51/+51 (n 67.540), R3 -49/+49 (n 65.846), R4 -45/+45
  (n 63.659), R5 -36/+36 (n 48.803); Anteil |Rest| > 55: 1,05 / 1,32 / 0,91 / 0,36 / 0,06 %. R1-R3 brauchen den
  Bereich +-55, erst ab R4 wird er schmaler; ein kleinerer Ausgang waere ein Thema der spaeten Bloecke.
  **Auffaelligkeit M* bei +-50, geprueft (Nutzer 2026-12-03: *"schreib das rein in die prereg"*):** die Perzentile
  1/99 von M* liegen in jeder Runde genau bei +-50, Verdacht war eine Kappung. Befund: KEINE Kappung. M* ist
  ganzzahlig, reicht von -70 bis +70, |M*| = 50 traegt nur 0,26 % der Zustaende, und am Rand liegen je Wert rund 200
  Zustaende (= einzelne Partien, z.B. |M*| = 70: 210), also keine Haeufung an einer Grenze. Die glatten +-50 sind ein
  Zufall ganzzahliger, symmetrischer Werte (jede Partie liefert Zustaende beider Seiten). Offen fuer die Kopfgroessen-
  Prereg: wie der Verlust Reste ausserhalb +-55 behandelt (Randbereich oder Ausschluss), im Code nicht nachgesehen.
- Tragen Weg C im Sockel, value-deviate und value-excursion in der Entity-Linie? (Nutzer 2026-12-02: *"trag es zur
  wiedervorlage in g2 ein. dort schauen wir es uns an"*). Eigene Prereg seit 2026-12-03:
  `PREREG_entity_deviation_excursion_benefit.md` (Nebenwirkung gemessen, Vergleichsklassen ohne Weg C entschieden,
  Fenstervergleiche g2-b02 bis g2-b05 geplant). Nichts davon ist fuer das Fenster entschieden; der Nutzer will den
  Nutzen gemessen sehen.
- Uebersicht aller geplanten Arme des g2-Trainings mit Nummern g2-b01 bis g2-b18: `PREREG_entity_g2_window.md`
  par.5b.
- Offline nicht sichtbar (Wertziel par.4l Grenze (c)): ein kalibrierter R1-Wert ist weniger extrem, die
  Geschwister liegen enger, die Suche folgt in Runde 1 staerker dem Prior. Im M3-Bericht deshalb die
  Kennzahlen der Runde 1 (Plattenwahl, Platzierungspunkte) eigens ausweisen, falls der Kandidat A1 traegt.

## par.7 Stufe 2: Generationen

Je Generation: Self-Play mit dem aktuellen Entity-Stand unter der Gumbel-Suche @400 und K6
(falls par.4 positiv), Training auf dem Fenster, dann:

"@400" heisst seit dem Entscheid in Suchknoepfe par.4d fuer die Entity-Seite: Linien-Spec
(Hauptentscheid 565 Sims, Teilknoten nach R2, Runde 5 400; seit Netz-Tiling par.10.21
`models/entity_line_tiling_s0.spec.json`); Tessa als Gegner behaelt ihre Spec mit 400
(Berichtigung Durchsicht 2026-12-01). Aenderungsvorschlag zu "eingeholt": par.9b V1.

- **Tor:** gepaart gegen die Vorgeneration @400 (wie Tor 1, par.7a).
- **Fortschrittsmarke:** gepaart gegen Tessa @400, Blockgroesse 5, Kennzahl Siegquote und
  Margin in Punkten je Partie.
  **Gegner (Nutzer 2026-11-30): die ehrliche Live-Tessa** = `v35-b16_brierbest` mit ihrer Spec auf
  dem aktuellen Wheel (K2-Tor an, K8), nicht das eingefrorene Artefakt; beide Seiten unter denselben
  Sichtregeln. Das Artefakt bleibt fuer die Promotions-Kanten.
- **Tessa eingeholt (ENTSCHIEDEN, Nutzer 2026-12-01, par.9b V1 in der Fassung vom selben Tag;
  ersetzt "Block-z gegen Tessa >= 0 bei mindestens 400 Partien"):** eingeholt, wenn bei 400 Partien
  (200 Paare) die untere Grenze der 95-%-KI der gepaarten Margin (Block-Ebene, Punkte je Partie)
  ueber -2 liegt UND der Block-z der Siegquote ueber -1,96. Die Fortschrittsmarke laeuft MIT
  Fruehstopp: endet sie vorher an der unteren SPRT-Schranke (wie g1 nach 20 Paaren, par.10.9), ist
  die Generation nicht eingeholt, und die Kennzahlen werden auf den gespielten Partien berichtet.
  Die vollen 400 Partien braucht nur die Aussage "eingeholt" selbst.
- **Tessa geschlagen:** Block-z >= +1,96 bei mindestens 400 Partien; dann Promotion nach
  `/mosaic-champion-promotion`.
- **Keine Abbruchregel** (Nutzer 2026-11-30: *"die abbruchregel lass mal aussen vor"*).

Generationszahl bis Tessa ist die gesuchte Groesse; keine Schaetzung hier.

In jedem Messbericht: die sechs Standard-Kennzahlen (CLAUDE.md), `laufzeit`-Block im Artefakt.

## par.7a Messkonvention der Linie (nachgetragen bei der Durchsicht 2026-12-01)

"SPRT wie Tor 1" steht in dieser und den Schwester-Preregs, ohne dass Tor 1 hier definiert war.
Herkunft: `PREREG_v35_window.md` par.6 (Zeile 210-217, gelesen 2026-12-01): `tools/paired_gating.py`,
zwei Seeds a 200 Paare, 400 Sims beide, Blockgroesse 5, Kriterium Block-z >= +1,96 oder gepoolt
>= 52,5 % ohne Gegenbefund. Tatsaechlich gefahren in den Entity-Arenen (Artefakt
`evaluations/artifacts/paired_g1k_tiling_s0_vs_line_s20261791.json`, Felder `sprt_*`, gelesen
2026-12-01): SPRT p0 0,50 gegen p1 0,65, alpha = beta = 0,05, Schranken +-2,944, harter Deckel 200
Paare (par.10.21). **Abweichung:** die Arenen par.10.9, par.10.17, par.10.18, par.10.20 und par.10.21
liefen je mit EINEM Seed; "2 Seeds" (par.4 K6b, par.4b, par.4c) ist bisher nicht gefahren. Ob die
uebrigen Artefakte dieselben `sprt_*`-Werte tragen, ist nicht nachgesehen (UNGEPRUEFT).

**Nichtunterlegenheits-Fragen (ENTSCHIEDEN, Nutzer 2026-12-01, par.9b V2; am selben Tag
umgeschrieben, Nutzer: *"fuer zwischenschritte haben wir ja den fruehstopp extra dafuer
implementiert"*, dann *"Ja, umschreiben"*):** der Fruehstopp bleibt fuer alle Zwischenschritte; die
zuerst eingetragene feste Paarzahl ohne H0-Stopp ist zurueckgenommen. Der Punkt ist die RICHTUNG des
Tests: der SPRT prueft "A ist besser" (p0 0,50 gegen p1), ein Stopp auf H0 sagt "A ist nicht deutlich
besser" und begrenzt nicht, wie viel schlechter A sein kann. Lautet die Regel "uebernehmen, wenn
nicht schlechter" (K6b par.4; Ast M Stufe M3, Wertziel par.4j; Abbau von Huelle und Strafleiste,
Suchknoepfe par.4f; jede kuenftige Standard-Frage der Linie), laeuft der Test deshalb GESPIEGELT: die
Referenz ist Seite A, der Kandidat Seite B. H0 ("Referenz nicht deutlich besser") heisst uebernehmen,
H1 heisst Referenz besser, also nicht uebernehmen bzw. Nutzer-Entscheid; am Deckel ohne Entscheid
gilt die Regel der jeweiligen Prereg. Ohne Umbau moeglich: `tools/paired_gating.py` haelt p0 fest bei
0,5 und laesst nur p1 ueber `--h1` zu (Zeilen 401-402, gelesen 2026-12-01); wie Splits in den LLR
eingehen, ist nur ausschnittweise gelesen (UNGEPRUEFT). Die Uebernahmeregel steht VOR dem Lauf in
der Prereg. Die schon entschiedenen Standards R2 (Suchknoepfe par.4d) und S0 (Netz-Tiling par.4i)
bleiben; bei Sweeps 30:31 (par.10.20) und 38:34 (par.10.21) waere der gespiegelte Test dort
vermutlich ebenfalls auf H0 gelaufen (HERLEITUNG, nicht nachgerechnet), die Kritik in par.9b V2 an
diesen beiden Uebernahmen war zu scharf.

## par.7b Ideen (Nutzer 2026-11-30, nicht vorregistriert)

*"Dann notiere als Ideen: Tiling mit Netz, Minimierung aktiver Knoepfe bzw manuell getweakter
Faktoren. Mit dem netz tiling sollten viele Kruecken die wir eingefuehrt haben wegfallen (value,
Huelle, usw.)"*

1. **Tiling mit dem Netz** statt mit dem Tiling-Loeser. Bezug: in der PPO-Linie schlug das gelernte
   Tiling ab u549 den Loeser in Runde 4-5 (u949 +2,90 Punkte, `PREREG_ppo_entity_training.md`
   par.9.5). Kosten heute: der Loeser ist 17 % der Self-Play-Zeit mit eigener Inferenz (par.10.12).
2. **Minimierung aktiver Knoepfe und handgesetzter Faktoren.** Tessas Spec traegt u.a. die
   Huellen-Knoepfe (`MOSAIC_ENVELOPE_*`), `MOSAIC_SPECIAL_ROW6_W`, `MOSAIC_START_BY_SEARCH`; dazu
   Wert-Krucken. Mit Tiling per Netz sollten viele davon wegfallen koennen (Nutzer-Erwartung,
   ungemessen). Vorgehen spaeter: je Knopf A/B "aus" gegen "an" mit dem jeweils aktuellen Netz,
   Knopf faellt, wenn "aus" nicht schlechter ist.

## par.8 Bewusst nicht Teil

Wertziel-Varianten, EMA, Tree Reuse (in v35 ohne Hebel, STATUS Abschnitt 3); neue Koepfe
(Regel "keine neuen Koepfe"); PPO-Bausteine (Margin-Belohnung, Potentiale), die es in der
Suchschleife nicht gibt; ISMCTS mit k > 1 auf allen Zuegen (gemessen schlechter bei niedrigen
Sims, `:2700ff.`; die Variante nur bei knappen Zuegen ist Ast W, par.4b); ein Aktions-Encoder, der legale Zuege ueber ihre
Entitaeten bewertet, waere ein neuer Policy-Kopf (Regel "keine neuen Koepfe"), der Aktionsraum ist
schon in Teilentscheide zerlegt (Mond-Reihenfolge, Rotation, Rueckgabe-Kopf; 414 IDs).
Ein Knopf ausserhalb dieser Prereg geht erst nach einer Generation mit sauberer Zuordnung.

**Stand 2026-12-01 (Durchsicht):** dieser Absatz ist vom 2026-11-30 und durch spaetere
Nutzer-Entscheide in drei Punkten ueberholt: Wertziel-Varianten laufen als Analyse lambda je Runde
(Wertziel par.4e) und als Ast M (par.4j); Ast M baut einen neuen Wertkopf (`--value-head margin`,
Ausgang `margin_logits`), also eine Ausnahme von "keine neuen Koepfe" per Nutzer-Entscheid
2026-12-01; die Punkte-Utility kommt als Ast S (Suchknoepfe par.4c). Unveraendert ausgeschlossen:
EMA, Tree Reuse, PPO-Bausteine, ISMCTS mit k > 1 auf allen Zuegen, Aktions-Encoder.
Nachtrag 2026-12-03: Tree Reuse ist fuer g3 als eigener Such-Ast vorgesehen (Ast U,
`PREREG_entity_g3_window.md` par.3), also nach einer Generation mit sauberer Zuordnung.

## par.9 Offene Nutzer-Entscheide

1. Anker bei ROT (par.3): **ERLEDIGT**, Variante A (Tor je Spieler, Heuristik aus), Anker GRUEN in
   beiden Modi (par.3, par.10.1, par.10.3).
2. Paritaets-Fixture nach tract 0.23 neu setzen (par.5): **ENTSCHIEDEN, ja** (Nutzer 2026-11-30); Beleg beim Merge, dass die Abweichung allein von tract kommt.
3. Fenster der ersten Generation und der Folgegenerationen: wird vor Stufe 1 im Detail
   angesehen (Nutzer 2026-11-30: *"das fenster muessen wir uns noch im detail ansehen"*).
   Optionen bisher: nur der korrigierte Tessa-Korpus, oder zusaetzlich das v35-b09-Fenster
   (wie `entity-g1`).
   **ENTSCHIEDEN fuer g1** (par.6: b09-Fenster plus Tessa-Korpus, korrigiert); Folgegenerationen:
   `PREREG_entity_g2_window.md`.

Weitere offene Punkte: par.9c; Aenderungsvorschlaege: par.9b.

## par.9b Durchsicht 2026-12-01: Aenderungsvorschlaege (V1, V2, V4 ENTSCHIEDEN; Rest Vorschlag)

**Nutzer 2026-12-01: *"Ja, uebernehmen"* zu V1, V2 und V4; am selben Tag V1 und V2 auf Einwand des
Nutzers umgeschrieben (Fruehstopp bleibt, gespiegelter Test statt fester Paarzahl).** Gueltig sind
die Fassungen an ihrer Stelle: V1 in par.7 (delta = 2 Punkte je Partie, der vorgeschlagene
Ausgangspunkt), V2 in par.7a, V4 in par.4. V3, E1, E2 und R1-R3 bleiben Hinweise bzw. Vorschlaege.
Der Text unten ist der URSPRUENGLICHE Wortlaut der Vorschlaege; wo er eine feste Paarzahl ohne
Fruehstopp verlangt, ist er ueberholt. Der Text unten ist der Wortlaut der
Vorschlaege.

Ergebnis einer Durchsicht der ganzen Prereg (Nutzer-Auftrag 2026-12-01). Jede Zeile ist ein
Vorschlag an den Nutzer; die registrierten Regeln gelten unveraendert, bis er entscheidet.

**Regeln**

- **V1, "Tessa eingeholt" (par.7).** Block-z >= 0 ist bei echtem Gleichstand in der Haelfte der
  Faelle erfuellt und wird je Generation neu geprueft; ueber mehrere Generationen faellt die Marke
  irgendwann von selbst. Vorschlag: Nichtunterlegenheit bei festem Umfang, 400 Partien ohne
  SPRT-Fruehstopp; eingeholt, wenn die untere Grenze der 95-%-KI der gepaarten Margin (Block-Ebene)
  ueber -delta liegt und der Block-z der Siegquote ueber -1,96; delta setzt der Nutzer (Ausgangspunkt
  2 Punkte je Partie). Der feste Umfang liefert zugleich die sechs Standard-Kennzahlen, die bei der
  ersten Marke nach 40 Partien fehlen (par.10.9).
- **V2, Verbesserungs-SPRT fuer Nichtunterlegenheits-Fragen.** Der SPRT (par.7a) stoppt auf H0,
  sobald "nicht besser um p1" feststeht; fuer "uebernehmen, wenn nicht schlechter" bricht er damit
  dort ab, wo die Unterseite noch offen ist. So Standard geworden: Arm R2 nach 115 Paaren, Margin
  +0,34 bei Block-SE 1,44 (Suchknoepfe par.10.20), und S0 am Deckel, +0,94 bei 0,87 (Netz-Tiling
  par.10.21); beide ohne vorab registrierte Uebernahmeregel (R "Diagnose", S0 "Spielraum zeigen").
  Vorschlag: bei solchen Fragen fester Umfang (Deckel 200 Paare, kein H0-Stopp) und die
  Uebernahmeregel VOR dem Lauf in der Prereg. Summe der beiden Kettenschritte R2 und S0 gegen
  gleichmaessig @400: +1,28 Punkte, SE rund 1,68 (HERLEITUNG, Wurzel aus 1,44^2 + 0,87^2; verschiedene
  Arenen, nicht direkt gemessen).
- **V3, Uebernahmeregel Ast M** (Wertziel par.4j): die Zahl zur Trennschaerfe steht dort in par.0.
  Kein Aenderungsvorschlag am Entscheid (Generationen-Wette des Nutzers), nur die Zahl dazu.
- **V4, K6b-Regel (par.4) hat eine Luecke.** Geregelt sind Block-z >= 0 (K6 geht ein) und <= -1,96
  (Nutzer-Entscheid); dazwischen nichts, und "kein Einbruch in den Kennzahlen" ist nicht definiert.
  Vorschlag: zwischen -1,96 und 0 geht K6 ein (Korrektheit hat laut Regel Vorrang), der Befund wird
  berichtet; Einbruch = gepaarte Margin-KI (Block-Ebene) ganz unter -3 Punkten je Partie, dann
  Nutzer-Entscheid.

**Einschraenkungen bestehender Verdikte**

- **E1, lambda je Runde und M1** (Wertziel par.4e, par.4j): KI ohne Trainings-Seed-Streuung, steht
  dort in par.0.
- **E2, "der Afterburner traegt nicht" (par.10.17)** gilt fuer `_brierbest` = Epoche 1 des
  Afterburners. Das Policy-Minimum lag in Epoche 4 (Policy-Val 1,358 gegen 1,374); dieser Stand war
  nie in der Arena. Bei g1 selbst ist der entsprechende Vergleich gelaufen (Epoche 7 gegen 1,
  147:143, par.10.9), beim Afterburner nicht.

**Reihenfolge und Zuschnitt**

- **R1, K6 vor weiteren Knopf-Messungen.** K6 ist der letzte bekannte Fehler im geteilten Weltmodell
  und nicht gebaut; das blinde Ziehen ist kein Randfall (8,63 Stapelzug-Episoden je Partie, par.10.2).
  R2 und S0 sind auf der Suche MIT diesem Fehler gemessen.
- **R2, Linien-Spec einfrieren, Generationen fahren.** Alle Knopf-Vergleiche bisher laufen auf g1 =
  Epoche 1 (par.10.9: "Policy kaum trainiert"). Was dort neutral ist, sagt wenig ueber spaetere
  Generationen. Vorschlag: Knoepfe alle paar Generationen nachmessen statt alle auf g1.
- **R3, Zuordnung der Leitfrage.** Die gesuchte Groesse ist die Generationenzahl (par.7). Wechseln
  Wertkopf (Ast M), Tiling (Ast N) und Blattwert (Ast S, H) zwischen den Generationen, ist ein
  Fortschritt keiner Ursache mehr zuzuordnen; par.8 verlangt fuer Knoepfe "eine Generation mit
  sauberer Zuordnung". Vorschlag: je Generation hoechstens EIN Ast-Wechsel, im Generationsbericht
  benannt.
  **R3 ENTSCHIEDEN (Nutzer 2026-12-01: *"passt so"*):** je Generation hoechstens ein Ast-Wechsel. g2
  bekommt Ast M (falls M3 nach der Uebernahmeregel besteht), sonst S1; das jeweils andere kommt mit g3.
  Korrekturen (K6, K9-K11, Record-Felder ohne Netzwirkung) zaehlen nicht als Ast-Wechsel.
  **R3 fuer S1 GEAENDERT (Nutzer 2026-12-02: *"Mittelweg fuer S1, so eintragen"*; Anlass: *"mir geht das netz
  tiling in g2 ab"*):** S1 (Netz legt die Steine, Netz-Tiling par.4i) wird PARALLEL zum g2-Training als eigener Strang
  trainiert, auf den g2-Records (Lehrer S0, Tiling-Felder par.10.23), Warmstart vom g2-Netz. Besteht S1 seine
  Abnahmen, darf es schon das g2-Netz begleiten, statt bis g3 zu warten; R3 ist fuer genau diesen Fall ausgesetzt.
  Abnahmen, vor dem Lauf in `PREREG_entity_net_tiling.md` zu registrieren: (1) offline Treffer gegen S0 auf einem
  zurueckgehaltenen Val-Satz; (2) gespiegelte Arena nach par.7a, Referenz = g2-Netz mit S0 (Seite A), Kandidat =
  g2-Netz mit S1 (Seite B), Regel "nicht deutlich schlechter" wie Ast M (kein Seed auf H1, gepoolter Block-z > -1,96,
  Margin-KI nicht ganz unter -3). Besteht S1 nicht, bleibt es beim alten R3 (S1 mit g3). Damit die Zuordnung erhalten
  bleibt, wird das g2-Netz zuerst MIT S0 gemessen (Ast M allein), S1 erst danach als eigener Schritt.
  **ERGEBNIS 2026-12-11:** S1 offline abgenommen, in der Arena t19 schwaecher als S0 (gepoolt -0,98 Punkte je
  Partie, z -2,28); S1 begleitet das g2-Netz nicht. Die Kettenregel ist gefallen (Nutzer 2026-12-11), S2 wird
  direkt gegen S0 gemessen (`PREREG_entity_net_tiling.md` par.4i-e, "ERGEBNIS t19").

## par.9c Offene Punkte (Sammelliste, Durchsicht 2026-12-01)

Aus dem Text dieser Prereg und der Schwester-Preregs gesammelt. Der Stand der einzelnen Punkte ist
NICHT am Code oder an den Artefakten nachgeprueft; jede Zeile nennt die Stelle, die sie offen nennt.

| Nr. | Offen | Stelle | Vor |
| --- | --- | --- | --- |
| 1 | ERLEDIGT 2026-12-01: K6 gebaut, K6b gemessen, geht in die Erzeugung | par.10.24, par.10.25 | erstem Self-Play |
| 2 | S0 nicht in `py.rs` (GUI) und Referee verdrahtet | Netz-Tiling par.4i, par.10.21 | Promotion, GUI-Spiel |
| 3 | ERLEDIGT 2026-12-02 (Probe-Chunk, `g2_probe_chunk_check.json`: je Klasse 715-750 von 941-968 Tiling-Records mit Waehler s0): S0 im Self-Play ungeprueft (Records waeren policy-frei) | Netz-Tiling par.10.21 | erstem Self-Play |
| 4 | ERLEDIGT 2026-12-02: Vorstufe mit dem g2-Erzeuger, Schwarm main 400 | par.6b | erstem Self-Play |
| 5 | Zweite Validierung auf v34-b01-Dateien (Datenmangel gegen Verschiebung): kein Ergebnis in par.10 | par.6b | g2-Fenster |
| 6 | ERLEDIGT 2026-12-02 (Probe-Chunk: `pending_stage` in 722-817 Records je Klasse): F3: Record-Felder der schwebenden Wahl | par.10.4, `PREREG_entity_g2_window.md` par.7 | g2-Erzeugung |
| 7 | Differenz 1.120 zwischen B- und Rotations-Records im b09-Teil ungeklaert; Traeger-Manifest | par.10.5 | naechstem Training auf dem Fenster |
| 8 | Ungeprueft: Replay neuer GUI-Logzeilen in `tools/analyze_game_log.py`; 414er-Checkpoint in 415er-Modell | par.10.3 | Warmstart von Altnetzen |
| 9 | Ungeprueft: ORT-CUDA-Pfad nach K7 | par.10.6 | GPU-Inferenz |
| 10 | Fortschrittsmarke g1: Reihen-, Spalten-, Plattenkennzahlen fehlen (n = 40) | par.10.9 | naechster Marke (V1) |
| 11 | Rust-Tests, die vom Champion ownership/opp_points verlangen | par.6 | Promotion |
| 12 | Beschleunigung: ENTSCHIEDEN 2026-12-02 (Nutzer: *"bleib bei den 10 threads. chunk groesse kannst anpassen"*): 10 Threads bleiben; Chunk-Groesse waehlt der Koordinator, Messung im Probe-Chunk (chunk 10 gegen 50, gleiche Klasse, s je Partie im Manifest), Wahl ins g2-Rezept; 2D-Inferenz Nutzer-Entscheid | par.10.13, par.10.15 | Erzeugung |
| 13 | Doc-Kommentar "Standardmaessig AUS" an `USE_GUMBEL_SEARCH` veraltet | par.2.1 | bei Gelegenheit |
| 14 | Arenen bisher mit einem Seed statt der registrierten zwei (K6b mit zwei Seeds gefahren, par.10.25) | par.7a | Ast W, Ast S |

## par.10 Ergebnis

par.10.18-10.21 stehen in den Schwester-Preregs (Wegweiser par.4a).

### par.10.1 K1 gebaut (2026-11-30)

- `net_mcts.rs`: `start_placement_priors` rechnet aus der Ego-Sicht des Setzenden
  (`start_placement_ego_state`, gleiche Bauform wie `batch_env.rs`); `self_play.rs`:
  Start-Record `player` = Setzender, Record-Zustand aus seiner Sicht, `valid_moves` aus dem
  echten Zustand (`start_record_state_json`). Warum auch der Zustand: das Training baut die
  Merkmale aus `state.current_player`, das Wertziel aus `player` (`engine/py/corpus_dataset.py`,
  Agenten-Befund); so gilt `player == state.current_player` fuer jeden Record-Typ, Python
  unveraendert. `tools/selfplay_diversity_report.py` liest den Startspieler aus dem ersten
  Nicht-Start-Record.
- Tests: `start_placement_priors_use_the_placing_players_view`,
  `start_records_belong_to_the_placing_player`; `cargo test --release` 897 gruen, 0 rot,
  23 ignoriert (Agenten-Lauf); examples/benches kompilieren.
- Paritaets-Fixture neu: `f9892cce9c5176f0` -> `3c55ee4cefc11492` (Nutzer: uebernehmen). Laut
  Gegenprobe des Agenten nur aus dem Format der Start-Records, die Zuege des Default-Pfads
  unveraendert.
- Anker `hv4_anchor`: Drift zuerst ROT an Schritt 0, Feld `/player` (10 erste Startsetzungen).
  Nutzer-Entscheid "Altformat umrechnen": `tools/verify_frozen_heuristic.py`
  (`upgrade_start_records_k1`, nur Drift-Modus) rechnet die Probe-Records um, Vergleich danach
  streng. Ergebnis (2026-11-30, selbst gefahren): Drift GRUEN, 1.763 von 1.763 Schritten, 10
  Records umgerechnet (`evaluations/artifacts/frozen_verify_hv4_anchor.json`); Konservierung
  `--venv` GRUEN (`frozen_verify_hv4_anchor_venv.json`). Die Leiter bleibt.
- Der Tessa-Korpus behaelt das Altformat; die Korrektur geschieht in Stufe 1 (par.6).

### par.10.2 K6a: Ziehhaeufigkeit im Tessa-Korpus (2026-11-30)

`tools/probes/stack_draw_frequency_probe.py`, Artefakt
`evaluations/artifacts/stack_draw_frequency_tessa.json`; 400 Dateien, 4.000 Partien, 796.993
Records, 159 s, ein Thread.

- **Stapelzug-Episoden: 34.507, also 8,63 je Partie (beide Seiten).** Je Partie setzt jede Seite in
  den Runden 1-4 je 2 Platten, zusammen 16 (`docs/engine_manual.md` Phase 1 A); HERLEITUNG: rund
  54 % aller Platten kommen vom Stapel.
- **Ziehungen je Episode:** Mittel 1,246; 29.582 von 34.507 Episoden (85,7 %) mit genau einer
  Ziehung, Ausreisser bis 13 (Verteilung im Artefakt).
- **Entscheide mitten im Stapelzug: 49.491** von 506.469 Drafting-Entscheiden der Runden 1-4
  (9,77 %; Einheit Records). Das sind die Records, die nach K2 zerfallen.
- **Start-Records: 8.000** (2 je Partie), die nach K1 verworfen werden.
- Lesart: das blinde Ziehen ist KEIN Randfall; K6 ist in der Wirkung messbar (Ausloeser par.4
  K6a erfuellt).

### par.10.3 K2-K4 gebaut (2026-11-30)

Bau durch einen Agenten, Bauvorgaben par.3; Bericht im Commit, Kern hier:

- Neuer Zug `StopDrawStack` (ID 414, `NUM_ACTIONS` 415, Vertragshash `b0a3c90f88afa9de`);
  Zustandsfelder `stack_draw_stopped`, `pending_stack_draw_known`, Tor je Spieler
  `stack_stop_node` (Variante A: an genau fuer Netze mit `extended_action_nodes`, Heuristik und
  406er-Netze aus; `referee.rs` setzt keines der beiden Tore). Schwelle der Zusatzknoten
  `EXTENDED_NODES_MIN_POLICY_WIDTH = 414`. Virtuelles Stop-Logit fuer 414er-Netze.
- Netzeingang verdeckt die Masken-Bits unbekannter gezogener Platten in allen drei Pfaden;
  `EnvStage` im Suchpfad aus dem Zustand; `INPUT_SIZE` bleibt 888. Determinisierung vor dem Stop
  mischt unbekannte gezogene Platten typtreu mit dem unbekannten Praefix. BatchEnv auf den
  Engine-Zug umgebaut (nach aussen weiter ID 172, Maske 414, Paritaet bytegleich). UI: Route
  `/api/move/dome_stack_stop`, Antworten in einer Sicht ohne Vorderseiten vor dem Stop.
- Tests (Agenten-Lauf): `cargo test --release` 909 gruen, 1 rot (Paritaets-Fixture, unten),
  23 ignoriert; neue Abnahmen in `engine/src/stack_stop_tests.rs` (Zwillinge ueber alle 8 Layouts,
  Bekannt-Zwilling, Determinisierung, Rueckfall-Logit, Tor aus) und je ein Test in `self_play`
  und `batch_env`; Python-Zwilling 60 + 60 Zustaende gleich.
- **Anker (selbst gefahren): Drift GRUEN und Konservierung GRUEN**, 1.763 Schritte
  (`frozen_verify_hv4_anchor_k2_drift.json`, `_k2_venv.json`).
- **Paritaets-Fixture ROT, und das ist beabsichtigt:** laut Gegenprobe des Agenten mit
  abgeschaltetem Tor exakt der alte Hash; die Abweichung kommt allein daher, dass Tessa auf dem
  Live-Wheel jetzt ehrlich aufhoert (3 Fixture-Partien, je 6-7 Stapelzuege). Neu gesetzt
  (Koordinator, Begruendung: beabsichtigte Verhaltensaenderung, Nutzer-Praezedenz K1).
- **Folge fuer Messungen:** "Tessa" auf dem Live-Wheel ist ab jetzt die ehrliche Tessa (sieht
  vor dem Stop keine Vorderseiten mehr). Die eingefrorene Tessa (`models/frozen_champions/v35-b16`)
  spielt den alten Stand. Welche der beiden der Gegner der Fortschrittsmarke par.7 ist, wird vor
  der ersten Messung hier festgelegt.
- UI im Browser GEPRUEFT (Koordinator, 2026-11-30): beim Ziehen nur Rueckseiten, nach
  "Aufhoeren & umdrehen" die Vorderseiten; keine Konsolen- oder Serverfehler. Ungeprueft:
  Replay neuer GUI-Logzeilen in `tools/analyze_game_log.py`; Laden eines 414er-Checkpoints in ein
  415er-Modell (`train.py`-Polsterung). Python-Tests im Hook: 661 gruen, nachdem drei
  Cache-Schluessel-Tests auf `NUM_ACTIONS` 415 nachgezogen wurden (Commit `0ae4e120`).

### par.10.4 K5: Sichtpruefung des Suchpfads (2026-11-30, Agent, nur gelesen)

Ohne Befund (Agenten-Pruefstellen): Beutel/Turm nur als Zaehler, verdeckte Bonuschips nur
aufgedeckt im Eingang, Typ der obersten Platte erhalten, gezogene Platten vor dem Stop verdeckt,
Startsetzung in Ego-Sicht, Entity-Tokens ohne eigenen Eingang. Funde:

- **F1 ENTSCHIEDEN (Nutzer 2026-11-30, nach Klaerung der Begriffe Vorderseite = Design, Rueckseite =
  Typ):** *"der gegner sieht die rueckseiten die ich gezogen hab und die vorderseite die ich am
  kuppelfeld platziert hab"*; die Reihenfolge der zurueckgelegten Platten sieht er auch nicht. Die
  Aussage vom 2026-09-13 (`PREREG_stack_top_feature.md` par.15 P.12) stimmte; das Handbuch
  (`docs/engine_manual.md:86-92`, Entscheid 2026-09-10) war falsch und ist berichtigt. Eine erste,
  wegen der vertauschten Begriffe falsche Eintragung am selben Tag (Commit 13e06bae, "Handbuch gilt",
  "K9") ist damit zurueckgenommen.
  Folgen: (1) **K8 ist eine Korrektheitskorrektur:** `determinize_dome_pool` laesst in einem FREMDEN
  Block die echte Design-Menge stehen (nur die Reihenfolge wird gemischt) - Orakel der Suche. Neu:
  Designs fremder Bloecke typtreu mit dem unbekannten Praefix (und den unbekannten gezogenen Platten)
  mischen; je fremdem Block bleiben Laenge und Typ-Menge, die Typ-Reihenfolge im Block wird gemischt
  (der Gegner kennt die Rueckgabe-Reihenfolge nicht). Betrifft Suche, Self-Play, DAgger und Tessa auf
  dem Live-Wheel (Paritaets-Fixture aendert sich), nicht die Heuristik (sie determinisiert nicht).
  Muss vor das erste Self-Play mit g1. (2) Der Netzeingang ist korrekt: fremde Bloecke nur mit Laenge
  und Typen (`serialize.rs:134-139`), kein K9. (3) Die benannten Grenzen der K2/K3-Zeilen (Platte
  aus fremdem Block bleibt verdeckt) sind die richtige Regel, nicht nur konservativ. (4) Offen zu
  pruefen: ob die Oberflaeche nach dem Aufhoeren der KI deren Vorderseiten dem Menschen zeigt.
- **F2 (vom Koordinator geprueft, an die Korpus-Korrektur weitergegeben):** `dome_pool_mask`
  wird nur bei gesetztem Tor verdeckt (`state.rs:250-256`), der JSON-Merkmalspfad liest die Maske
  woertlich (`features.rs:780-783`). Korrigierte "vor Stop"-Records muessen darum mit gesetztem
  Tor serialisiert werden, sonst geht Leck (c) in den Wertkopf.
- **F3 (offen, Nutzer-Entscheid):** der 888er-Eingang kennt die schwebende Wahl an den
  Zwischenknoten (Rotation, Rueckgabe, Mond) nicht; der 1790er-Block haette sie, Records tragen sie
  nicht. Tessa ist gleich blind. Fuer g1 aus Alt-Korpora nicht behebbar; fuer Self-Play-Generationen
  muesste ein Record-Feld VOR der Erzeugung kommen. ENTSCHIEDEN (Nutzer 2026-12-01: *"ja, F3 vor g2
  einbauen"*): Record-Felder vor der g2-Erzeugung (`PREREG_entity_g2_window.md` par.7), Eingabe spaeter.
- **F5:** Referee und eingefrorene Worker setzen kein K2-Tor; die eingefrorene Tessa spielt mit
  sichtbaren Vorderseiten. Die Bruecke `state_json_to_exact_json` laesst Vorderseiten und
  unaufgedeckte Chips echt. Folge: der DAgger-Lehrer laeuft ueber das Live-Wheel mit gesetztem Tor
  auf dem exakten Partiezustand, nicht ueber Records. Vorschlag Koordinator fuer die
  Fortschrittsmarke: die ehrliche Live-Tessa (beide Seiten unter denselben Sichtregeln), die
  eingefrorene nur fuer die Promotions-Kanten.
- F4, F6-F11: kleine Sichtluecken und fehlende oder veraltete Eintraege; in
  `docs/architecture_reference.md` nachgezogen (E1-E7, jede Zeilenangabe am Code geprueft).

### par.10.5 Korpus-Korrektur fuer g1 (2026-11-30)

`tools/correct_corpus_k1_k2.py` (Tests `tools/tests/test_correct_corpus_k1_k2.py`, 7 gruen),
Artefakt `evaluations/artifacts/correct_corpus_k1_k2.json`, Fensterliste
`data/window_entity_g1_k12.txt`; Kopien mit Suffix `-k12`, Originale unberuehrt.

- Regeln: Start-Records verworfen (K1). Wahlstufen-Records mitten im Stapelzug geteilt (K2): A
  "vor dem Aufhoeren" (Policy Peek/Stop, `policy_from_revealed_fronts: true` -> Policy-Gewicht 0,
  `root_q` entfernt, weil aus einer Suche mit bekannten Vorderseiten; Maske mit gesetztem Tor
  verdeckt) und B "nach dem Aufhoeren" (nur Wahlzuege, renormiert). B entfaellt, wo die Partie
  danach weitergezogen hat (kontrafaktisch: Wertziel gehoert zu einer anderen Fortsetzung).
  Rotations- und Rueckgabestufe unveraendert (die Merkmale lesen `stack_draw_stopped` nicht).
  Herkunft bekannter Platten (K3) aus dem Praefix exakt oder aus dem Vor-Record rekonstruiert.
  Konsistenz der A/B-Zustaende gegen die Engine selbst geprueft (gleiche Partie mit und ohne Tor,
  370 von 370 Stapelzuegen gleich).
- Zaehlungen (Einheit Records, Grundmenge alle Records der 2.000 Eingabedateien, 20.000
  Partien): ein 3.855.589, aus 3.912.475; Start verworfen 36.000; mitten im Stapelzug 228.903,
  davon Wahlstufe 130.284; A 130.284; B 92.886; B kontrafaktisch verworfen 37.398. Tessa-Korpus:
  ein 796.993, aus 808.709, Start 8.000, mitten im Stapelzug 49.491 (alle drei Eingangszahlen
  gleich par.10.2).
- Selbst nachgeprueft (Koordinator, 4 geschriebene -k12-Dateien, 2 Tessa, 2 Ausflug): 0
  Start-Records, 295 A und 189 B, 0 Verstoesse (A ohne `root_q`, Policy nur Peek/Stop, Maske der
  unbekannten gezogenen Platten 1, bekannte 0; B mit `stack_draw_stopped`, Maske der gezogenen 0,
  kein Peek).
- Laufzeit: 404 s Wanduhr, 3.327 s CPU, 10 Prozesse, 0,020 s je Partie.
- Offen: Traeger-Manifest (ohne `MOSAIC_CARRIER_MANIFEST` traegt jede Datei Policy, das ist
  die b16-Regel); Differenz von 1.120 zwischen B und Rotations-Records im b09-Teil ungeklaert.

### par.10.6 K7 und tote Koepfe (2026-11-30)

- Engine liest `policy`, `value`, `points` per Name (Pflicht), `moon` optional; Rueckfall auf
  Position nur fuer ONNX ganz ohne Namen (alle 21 ONNX unter `models/` tragen Namen, Agent).
  Ohne `moon` Gleichverteilung im Fan-out. Vertragshash `0977bda618894b9d` (Handshakes gegen
  aeltere Artefakte laufen damit Cross-Aera). Neuer Test laedt ein Netz ohne Mondkopf und sucht.
- Python: `Mosaic2DNet`/`MosaicEntityNet` ohne Mondkopf als Default (`--moon-head` fuer alte
  Bauform), Export nach `output_names()`; alte Checkpoints laden weiter (ownership-/endgame-
  Gewichte werden ignoriert). Entfernt: flache Klasse `MosaicNet`, Ownership- (auch 2D),
  Konjunktions- und Endgame-Kopf samt Verlusten, Cache-Feldern, Freeze-Modus und Werkzeugen
  (geloeschte Dateien per git wiederherstellbar). Cache-Schluessel unveraendert (Material
  unangetastet, Schluessel-Tests ohne Aenderung gruen).
- Abnahmen: `cargo test --release` 915 gruen (Agent); Python 673 gruen (Agent); Paritaets-Fixture
  ohne Neuerzeugung gruen (Datei unveraendert, selbst geprueft); Anker Drift und Konservierung
  GRUEN (selbst gefahren, `frozen_verify_hv4_anchor_k7_drift.json`, `_k7_venv.json`).
- Ungeprueft: Trainingslauf mit echten Daten (folgt mit g1), ORT-CUDA-Pfad.

### par.10.7 Oberflaeche und Partie-Log auf Informationslecks (2026-11-30, Koordinator)

Stand VOR par.10.10: der dritte Punkt (JSON an den Browser) ist dort behoben
(`state_to_view_json(.., viewer)`). Die Ueberschrift stand bis Commit bdadd7e5 in der Datei und
ging beim Umstellen verloren, der Text hing seitdem unter par.10.9 (Durchsicht 2026-12-01).

- **Partie-Log:** Ziehen schreibt nur den Typ (`game.rs` um :254), Aufhoeren nur die Anzahl
  (:1307), Zuruecklegen nur die Anzahl (:384), Legen die Vorderseite der gelegten Platte (oeffentlich).
  Kein Design einer zurueckgelegten Platte. Aeltere Logs in `static/log/` bis 2026-09-10 schrieben
  die zurueckgelegten Designs samt Reihenfolge (Format bis Commit 33eddd89); historische Dateien.
- **Oberflaeche:** `static/js/app.js` zeigt `pending_stack_draw` nur im Stapel-Dialog, der sich nur
  bei eigener Bedienung oeffnet; waehrend des KI-Zugs wird nichts davon dargestellt. Kein
  Anzeige-Leck (wie vom Nutzer erwartet).
- **Aber im JSON an den Browser:** `state_to_view_json` (`serialize.rs:477`) kennt keinen Betrachter.
  Nach dem Aufhoeren der Netz-KI (eigener Teilzug, `py.rs` `ai_drafting_net_step`) enthaelt die
  Antwort die Vorderseiten ALLER gezogenen Platten der KI, auch der spaeter zurueckgelegten
  (Engine-Probe, Tessa-Netz, 16 Sims, 3 Partien: 6 von 9 Zustaenden mitten im Stapelzug). Dazu steht
  `dome_pool_view` der KI (eigene Bloecke mit Designs) im JSON, solange sie am Zug ist. Sichtbar nur
  ueber Entwicklerwerkzeuge des Browsers. Vorschlag: Sicht je menschlichem Sitz (Betrachter-Parameter).

### par.10.8 K8 gebaut (2026-11-30, Agent; Wheel noch nicht installiert)

- `state.rs::determinize_dome_pool`: bei `viewer = Some(v)` und mindestens einem fremden Block
  verteilt `redistribute_unknown_designs` die unbekannte Menge (Praefix, fremde Bloecke, fuer v
  verdeckte gezogene Platten) typtreu neu; je fremdem Block bleiben Laenge und Typ-Multimenge,
  Designs und Typ-Reihenfolge werden neu gezogen; Rest-Praefix gemischt, oberster Typ
  wiederhergestellt. Ohne fremden Block und bei `viewer = None` bytegleich zum Bestand (Test mit
  nachgebautem Altpfad, 3 Faelle je 100 Seeds). Alle Such-Aufrufer erben die Regel (Wurzel,
  Startsetzung, Mond-Nachsuche, Peek-Stellen, Rundenuebergang Variante B).
- Tests: Zwillinge (fremdes Design gegen typgleiches im Praefix, Block rotiert) determinisieren
  gleich, Netzeingabe gleich; Laenge/Typ-Menge/Gesamt-Multimenge erhalten; K2+K8 zusammen.
  `cargo test --release` 891 gruen (Agent).
- Paritaets-Fixture `86faa1a6e9a838bd` -> `bd8213c3db553a3b`; Gegenprobe mit abgeschaltetem
  K8-Zweig ergab den alten Hash (Agent). Anker-Fixtures in `cargo test` gruen; die Anker-Pruefung
  mit `verify_frozen_heuristic.py` folgt nach der Wheel-Installation (Training haelt das Wheel).
- Offen: (a) derselbe Typfolge-Bias im Rest-Praefix steckt im K2-Zweig
  `redistribute_hidden_drawn_plates` (HERLEITUNG); (b) `viewer = None` (Label-Rollouts von
  `round_transition_deep`) laesst die echten Design-Mengen je Block stehen, unter der Regel ein mildes
  Orakel fuer beide Seiten in den Labels.

### par.10.9 g1 trainiert (2026-11-30)

`entity-g1k`, Rezept `models/entity_g1_k12.recipe.json`, Manifest
`models/manifest_train_entity-g1k_20261130_114324.json`; 12 Epochen, 3.796 s Wanduhr (davon 167 s
Datenaufbau), 3.609.480 Trainingszustaende, Val 150 Tessa-Dateien.

| Epoche | Policy-Val | Value-Brier (Val) |
| --- | --- | --- |
| 1 | 1,4525 | **0,1978** (Minimum) |
| 4 | 1,3301 | 0,1994 |
| 7 | **1,3103** (Minimum) | 0,2032 |
| 12 | 1,3111 | 0,2045 |

Der Wert-Fehler steigt ab Epoche 2, waehrend Policy bis Epoche 7 faellt (Grundmenge: Val-Satz nur
Tessa, Training zu 80 % v34-b01-Material; HERLEITUNG: Verteilungsverschiebung, nicht getrennt von
Ueberanpassung). Das Rezept waehlt nach Brier (`_brierbest` = Epoche 1, Policy kaum trainiert);
`_best` = Epoche 7. Welcher Stand g1 ist, entscheidet eine gepaarte Arena der beiden (Vorschlag).

**Arena Epoche 7 gegen Epoche 1 (2026-11-30):** @400, Tessa-Spec beidseits, eigene Inferenz an,
Blockgroesse 5, Seed 20261701, `evaluations/artifacts/paired_g1k_best_vs_brierbest_s20261701.json`:
147:143 Partien (145 Paare), SPRT H0 nach 145 Paaren, McNemar p = 0,91; Punkte je Partie +1,5 fuer
Epoche 7 (Block-SE 1,23, z = 1,22, 29 Bloecke), Strafpunkte 9,97 gegen 9,30. Nicht unterscheidbar.
Damit gilt die vorregistrierte Auswahlregel (Brier, par.6): **g1 = `entity-g1k_brierbest` (Epoche 1)**.
Laufzeit 2.440 s Wanduhr, 10 Threads, 8,4 s je Partie (beide Seiten suchen).

**Fortschrittsmarke 1: g1 gegen die ehrliche Live-Tessa (2026-11-30):** @400, Tessa-Spec beidseits,
Blockgroesse 5, Seed 20261702, `evaluations/artifacts/paired_g1k_vs_tessa_live_s20261702.json`:
**9:31 Partien** (20 Paare, SPRT-Fruehstopp an der unteren Schranke), Sieg-Block-z -2,91 (4 Bloecke);
Punkte 45,4 gegen 57,1, **Margin -11,7 je Partie** (Block-SE 3,1); Strafpunkte 8,53 gegen 7,53.
Einordnung: so weit unter Tessa wie die kalte Diagnose des alten Entity-Netzes (22:58, rund -12
Punkte, `PREREG_entity_attention_architecture.md` par.12). Reihen-, Spalten- und Plattenkennzahlen
fehlen bei n = 40 (SPRT-Fruehstopp, Diagnose ohne Tor); die Partie-Logs liegen im Artefakt.
Laufzeit 413 s Wanduhr, 10 Threads. (2026-11-30, Koordinator)

- **g1-Training gestartet** 2026-11-30 im Terminal (Rezept `models/entity_g1_k12.recipe.json`,
  Name `entity-g1k`, Seed 1): Cache-Schluessel 12336db4c86e bestaetigt, 3.609.480 Zustaende,
  Ladezeit 161 s.

### par.10.10 K2-Bias, Label-Sicht, Sicht je Sitz (2026-11-30)

- K2-Zweig: Rest-Praefix wird ein zweites Mal gemischt; Test mit n = 20.000 Seeds, Anteil Spezial an
  Praefix-Position 0: 0,5000 erwartet, gruen; ohne Korrektur 0,2662 (Herleitung 0,2667), der Bias war echt.
- `viewer = None` (Label-Rollouts, `round_transition_deep::simulate_one_round`): jeder Block gilt als
  fremd, Designs typtreu neu verteilt. Betrifft das Bootstrap-Label jeder Netz-Self-Play-Partie
  (Agenten-Befund `self_play.rs` um :6697), nicht Arena/Gating.
- Anzeige je Sitz: `state_to_view_json(.., viewer)`; Server-Betrachter im KI-Spiel der menschliche
  Sitz, Mensch gegen Mensch der Handelnde (bei der Startsetzung der Setzende: vom Koordinator
  nachgebessert, vorher leere Zugliste). KI-Antwort ohne Rueckgabe-Reihenfolge und ohne
  Kandidatenbaum (der Debugger behaelt ihn). Browser-Probe (Koordinator): Hot-Seat-Stapelzug wie
  zuvor; KI-Spiel mit Tessa-Netz, 10 KI-Schritte, keine sichtbaren KI-Vorderseiten, keine
  unaufgedeckten Chips, keine Zugliste fuer den Menschen waehrend des KI-Zugs, keine Fehler (in dieser
  Probe zog die KI nicht vom Stapel; der Fall ist durch Rust-Tests abgedeckt).
- Paritaets-Fixture `bd8213c3db553a3b` -> `8df57d8bb8d42c42` (Gegenprobe ohne (a)+(b): alter Hash).
  Wheel installiert; Anker Drift und Konservierung GRUEN (selbst gefahren,
  `frozen_verify_hv4_anchor_k8_drift.json`, `_k8_venv.json`), damit auch K8 gegen den Anker geprueft.
  `cargo test --release` 896 gruen (Agent).

### par.10.11 Stufe 0b: tract 0.23 gemergt (2026-11-30)

- Merge des Branches `tract-0.23` (ein Commit, eeb46fcc): tract-Version in `Cargo.toml`/`Cargo.lock`,
  umbenannte API (`to_plain_array_view`); Konflikt in `net.rs` zugunsten der K7-Fassung geloest.
  Keine Spiellogik geaendert, die Abweichung der Fixture kommt damit allein aus tract.
- `cargo test --release`: 895 gruen, 1 rot (Paritaets-Fixture), Anker-Fixtures gruen; Fixture
  `8df57d8bb8d42c42` -> `e9bf235d8537174d` neu gesetzt (Nutzer-Freigabe par.9) und gruen nachgeprueft.
- Wheel installiert; Anker Drift und Konservierung GRUEN (`frozen_verify_hv4_anchor_tract023_*.json`);
  g1 (`alphazero_entity-g1k_best.onnx`) laedt.
- Naechster Schritt (Nutzer 2026-11-30): eigene Inferenz fuer das Entity-Netz bauen und gegen tract
  0.23 und ONNX Runtime messen, danach allgemein das Self-Play auf Beschleunigung untersuchen.

### par.10.12 Eigene Entity-Inferenz und Self-Play-Kostenprofil (2026-11-30, Commit 08bddc76)

**Bau.** `engine/src/entity_infer.rs`, Schalter `MOSAIC_ENTITY_NATIVE=1` (Default AUS; `net.rs`
`entity_native_enabled`, Eintrag in `knob_registry.rs`). Gewichte aus derselben ONNX-Datei ueber den
Protobuf-Leser von tract-onnx (`Framework::proto_model_for_path`); die anonymen, transponierten
MatMul-Gewichte des Token-Trunks (`onnx::MatMul_357` usw.) werden ueber den Graphen ihrer Rolle
zugeordnet (MatMul -> Add mit benanntem Bias), von torch zusammengelegte Initializer ueber die
`Identity`-Aliase. BN in die Gemm-Gewichte eingefaltet. Lineare Schichten mit beim Laden gepackten
16er-Paneelen, AVX2/FMA zur Laufzeit erkannt (sonst skalar), Attention je Kopf mit eigener
exp-Naeherung. Haken in allen `Net::eval*` (ORT-CUDA behaelt Vorrang); beim Laden Selbstpruefung
gegen tract auf vier synthetischen Eingaben (Toleranz 1e-3), Fehler statt stillem Rueckfall.
Kein Gewichts-Export in `export_onnx.py`: eine zweite Datei je Modell koennte gegen das ONNX driften.

**Paritaet** (`evaluations/artifacts/entity_infer_parity_bench.json`): n = 1.200 Zustaende,
Grundmenge Records aus `selfplay_v35-b16-policy-s400_*` (hoechstens 12 je Datei, 939 Drafting, 261
Tiling), Einheit absolute Abweichung je Ausgabewert; Toleranz vorher 1e-3. Max. Abweichung
policy-Logits 4,58e-5 (498.000 Werte), value 7,6e-6, points 6,4e-6, opp_points 6,6e-6; Batch 32
gleich. BESTANDEN.

**Durchsatz einthreadig** (dasselbe Artefakt; Einheit Netz-Auswertungen je s, ein Thread):

| Batch | tract 0.23 | nativ | ORT 1.27 CPU (Python, 1 Thread) |
| --- | --- | --- | --- |
| 1 | 1.888 (530 us) | 4.658 (215 us) | 2.079 (481 us) |
| 8 | 3.043 | 7.540 | 4.579 |
| 32 | 3.224 | 7.371 | 5.176 |

**Self-Play @400** (`selfplay_cost_profile_{tessa2d_tract,entity_g1k_tract,entity_g1k_native}.json`,
`tools/probes/selfplay_cost_profile.py`): je 150 Partien, Grundmenge Klasse policy-s400 aus
`models/entity_gen1_tessa.recipe.json` mit Spec `v35-b16_brierbest.spec.json`, 10 Threads,
chunk 10, gleiche Seed-Basis 20269300; Einheit s Wanduhr je Partie.

| Netz / Pfad | s je Partie | Netz-Aufrufe je Partie | us je Aufruf unter Last |
| --- | --- | --- | --- |
| Tessa 2D, tract | 4,265 | 48.945 | 555 |
| Entity g1k, tract | 5,073 | 49.828 | 663 |
| Entity g1k, nativ | 3,314 | 49.834 | 323 |

Nativ gegen tract: Faktor 1,53 je Partie (-35 %), schneller als Tessa unter tract. Kostenposten
(exklusive Zeit, Anteil an der Summe der Partiedauern ueber alle Threads): Netz 76,0 / 80,2 /
64,4 %, Tiling-Loeser 10,7 / 9,3 / 17,1 %, Suche eigen 7,1 / 5,4 / 8,8 %, Merkmalsbau 2,5 / 2,2 /
3,4 %, Bootstrap ohne Netz 1,9 / 1,7 / 3,2 %, Rest 1,8 / 1,4 / 3,2 %, Determinisierung 0,0 %.
Punkte je Seite 45,29 (tract) gegen 45,35 (nativ), |Margin| 16,13 / 16,16 (keine Signifikanzaussage,
nur Plausibilitaet). Die Profilkategorien `FeatureBuild`, `Determinize`, `GumbelSearch` und die
exklusiven Zeiten (`exclusive_ns`) sind fuer diese Messung in `profiling.rs` ergaenzt (nur bei
`MOSAIC_PROFILE_SELFPLAY=1` aktiv).

### par.10.13 Vorschlaege zur Beschleunigung von Self-Play und Arena (2026-11-30)

Nutzer: *"notiere die vorschlaege fuer die beschleunigung. wird dann sehr relevant fuers self play.
je nachdem kannst auch jetzt schon einiges umsetzen um die arena spiele zu beschleunigen"*. Quelle:
Kostenprofil par.10.12 (Agent); alle Gewinne HERLEITUNG, ungemessen.

| Nr. | Vorschlag | Geschaetzter Gewinn | Verhalten | Gilt fuer | Stand |
| --- | --- | --- | --- | --- | --- |
| 1 | Groessere Chunks (`--chunk` 50-100): heute warten 10 Threads je Chunk auf die langsamste Partie, Auslastung rund 75 %, Netz wird je Chunk neu geladen | bis -20 % Wanduhr | unveraendert, Chunk-Seeds verschieben sich | Self-Play | offen |
| 2 | Bei eigener Inferenz die tract-Batch-Plaene nicht bauen (heute 128 Plaene je Laden) | Ladezeit je Chunk/Partieblock | unveraendert | Self-Play, Arena | offen |
| 3 | Tiling-Loeser: Cache-Schluessel ohne Speicherzuweisungen, groesserer oder LRU-Cache statt Komplett-Leerung bei 20.000 (17 % der Zeit, rund 220.000 Aufrufe je Partie) | -5 bis -8 % | unveraendert | beide | offen (vorher Trefferquote messen, `MOSAIC_TILING_CACHE_STATS`) |
| 4 | Netzauswertungen ueber Partien buendeln (`MOSAIC_INTERLEAVE_ENABLED`), eigene Inferenz bei Batch 8: 133 statt 215 µs je Auswertung | -15 bis -20 % | voraussichtlich unveraendert, Bitgleichheit Batch gegen Einzel pruefen | beide | offen |
| 5 | Eigene Inferenz auch fuer Tessas 2D-Netz (76 % Netzanteil, 555 µs je Aufruf unter Last) | aehnlicher Hebel | kleine numerische Abweichung, Fixture | Arena gegen Tessa | offen, Nutzer-Entscheid |
| 6 | 12 statt 10 Threads (SMT) | +5 bis +10 % Durchsatz | unveraendert laut `PREREG_search_rng_split.md` | beide | offen |
| 7 | Gewichte in f16/int8 | weniger Speicherstrom bei Batch 1 | aendert das Verhalten | beide | nur Vorschlag |
| 8 | Tiling mit dem Netz statt Loeser (par.7b) | entfaellt Posten 3 weitgehend | aendert das Spiel | beide | Idee |

### par.10.14 DAgger-Modus gebaut (2026-11-30, Agent)

- Knoepfe `MOSAIC_LABEL_MODEL`/`_SPEC`/`_SIMS`, `self_play.py --label-model/--label-spec/--label-sims`;
  der Lehrer sucht nach dem Schueler-Entscheid auf dem exakten, geklonten Zustand mit eigener Spec,
  eigenem RNG-Strom und der Sicht des Ziehenden (K2/K8); Records tragen Lehrer-Policy und -`root_q`,
  `label_source`. Startsetzung durch den Lehrer, wo der Schueler per Suche setzt.
- Abnahmen: Zugverlauf mit und ohne Lehrer bytegleich (Test, 2 Seeds; Smoke 20 von 20 Partien
  unter Produktionsbedingungen); Lehrer-Ziel vor dem Stop nur Peek/Stop; `cargo test --release` 908
  gruen, Fixture ohne Neuerzeugung gruen, Anker Drift und Konservierung GRUEN; Python 591 gruen.
- **Kosten weichen von der Herleitung ab:** 20,4 s je Partie (Smoke, 20 Partien, 10 Threads) statt
  rund 7 s; g1 allein 4,19 s, Tessa allein 7,24 s (gleiche Grundmenge). Netzaufrufe je Partie 94.155
  (verdoppelt, erwartet), aber 1.449 µs je Aufruf statt 323 (g1 nativ) bzw. 555 (Tessa tract) allein:
  jeder Aufruf wird rund 3-mal langsamer, wenn beide Netze im selben Prozess laufen (Ursache
  ungeprueft; geklaert in par.10.15: Mittel ueber beide Netze, Ursache Zwei-Gewichtssaetze-Konkurrenz). 2.000 Partien waeren rund 11 h (HERLEITUNG; nachgelagert rund 4,2 h, par.10.15). Rezept `models/entity_g1_dagger.recipe.json`
  (Seed-Basis 20267000), nicht gestartet.

### par.10.15 DAgger-Kosten: Ursache und Beschleunigung (2026-12-01, Agent)

**Messaufbau.** `tools/probes/selfplay_cost_profile.py` (im Prozess, Klasse policy-s400, Spec
v35-b16 beidseits, @400, Lehrer @400, chunk = Partien, Seed-Basis 20269300), neue Zaehler je
geladenem Netz (`profiling.rs` `NetCallStats`: Aufrufe, Zeilen, Zeit, Batch-Histogramm) und
Tiling-Cache-Treffer. Artefakte `evaluations/artifacts/dagger_cost_diagnosis/`. Einheit
"us je Aufruf" = Netzzeit je `Net::eval*`-Aufruf dieses Netzes, gemittelt ueber alle Aufrufe
aller Partien; "s je Partie" = Wanduhr / Partien.

**Messartefakt in par.10.14.** Die 1.449 us waren der GLOBALE Zaehler (`profiling.rs`
`NET_INFERENCE_NS`/`_CALLS`), also ein Mittel ueber Schueler- und Lehrer-Aufrufe, verglichen mit
Einzelwerten aus par.10.12 (anderer Tag, anderer Maschinenzustand). Dazu lief der erste Satz
dieser Messung (gleicher Code, gleiche Seeds) 2- bis 4,8-mal langsamer als derselbe Satz 20
Minuten spaeter (g1 allein 1.120 gegen 231 us, Tessa 1.115 gegen 552 us; Python-Prozess bei
rund 960 Prozent CPU, OneDrive 93 Prozent). Ursache dieses Zustands ungeklaert: ein Lauf direkt
nach einem Wheel-Bau mit OneDrive bei 121-141 Prozent reproduzierte ihn nicht (256 us, +10
Prozent). Folgerung: Kostenvergleiche nur innerhalb eines Satzes und mit Wiederholung.

**Ursache (sauberer Satz, je 10 Partien, 10 Faeden):**

| Lauf | s je Partie | us je Aufruf g1 | us je Aufruf Lehrer/Tessa |
| --- | --- | --- | --- |
| g1 allein | 2,58 | 231 | - |
| Tessa allein | 4,14 | - | 552 |
| DAgger g1 + Tessa | 12,70 | 581 | 1.370 |
| DAgger g1 + g1 (zweites Laden) | 8,03 | 502 | 516 |

Faeden-Reihe (us je Aufruf g1 / Tessa): 1 Faden allein 169 / 318, im DAgger 176 / 385;
5 Faeden allein 195 / 362, im DAgger 311 / 714; 10 Faeden siehe Tabelle. Jeder Aufruf wird im
DAgger rund 2,4-mal so teuer, wenn viele Faeden laufen, und zwar auch mit demselben Netz zweimal
geladen: kein Netz-, sondern ein Zwei-Gewichtssaetze-Befund. Ausgeschlossen: Thread-Ueberbelegung
durch Netz-Pools (die eigene Inferenz hat keinen Pool, Batch-Histogramm 100 Prozent Zeilen = 1,
also auch keine kleineren Lehrer-Batches), Neuladen je Aufruf (ein Laden je Chunk, `self_play.rs`
`run_net_self_play`), Locks (Prozess-CPU-Zeit / Summe der Partiedauern im DAgger 0,96-0,97, allein 0,98-1,01: die Faeden rechnen, statt zu warten).
HERLEITUNG, nicht gemessen: Cache-/Bandbreiten-Konkurrenz, weil jeder Partie-Faden zwischen
Schueler- und Lehrer-Suche wechselt und Batch 1 je Aufruf alle Gewichte liest (g1 rund 9 MB,
Tessa 11,5 MB f32) bei 16 MB L3 je CCX (Ryzen 5 3600X).

**Massnahmen** (Zugidentitaet je Massnahme Record fuer Record gegen den Lauf ohne sie, gleiche
Seeds, alle Felder ausser `game_id`-Praefix):

| Massnahme | Kosten vorher -> nachher | Zugidentitaet | Stand |
| --- | --- | --- | --- |
| Lehrer-Labels nachgelagert (`MOSAIC_LABEL_DEFERRED=1`, neu, Default aus): Lehrer-Suchen im Partie-Faden nur vorgemerkt, nach allen Partien des Aufrufs gesammelt im Pool ausgefuehrt | Sonde 10 Partien: 12,63 -> 5,58 s je Partie (-56 Prozent), g1 230 us, Tessa 535 us je Aufruf | 2.034 von 2.034 Records gleich (1.565 Lehrer-Ziele); Test `deferred_teacher_labels_equal_inline_labels` (2 Seeds) | gebaut, Rezept noch NICHT umgestellt |
| 2: tract-Batch-Plaene erst beim ersten Gebrauch (`net.rs` `BatchPlans`, OnceLock je N) | Laden Tessa 0,064 s, die frueheren 128 Plaene kosteten zusaetzlich 2,41 s je Laden (n = 1, ignorierter Test `batch_plan_build_cost`), also je Chunk und Netz | g1 2.034/2.034, DAgger 2.034/2.034 | gebaut, immer aktiv |
| 3: Tiling-Cache LRU/groesser, Schluessel ohne Zuweisung | Trefferquote g1 89,7 Prozent (1.235.416 Aufrufe, 10 Partien), 0 Leerungen; DAgger 88,8 Prozent, 0 Leerungen (nachgelagert) | - | NICHT gebaut: ohne Leerungen bringt ein groesserer Cache nichts (der Cache ist faden-lokal und jede Partie laeuft in einem frischen Faden); zuweisungsfreier Schluessel HERLEITUNG hoechstens rund 3 Prozent am DAgger (Tiling 12 Prozent der Fadenzeit) |
| 4: Buendelung ueber Partien (`MOSAIC_INTERLEAVE_ENABLED=1`) mit eigener Inferenz | g1 allein 2,75 -> 4,82 s je Partie (+75 Prozent), mittlerer Batch 1,03 | 2.034/2.034 (laeuft schon heute ueber `eval_batch_ex`, der native Pfad ist zeilenunabhaengig) | verworfen: ein Sammel-Faden je Netz serialisiert die Rechnung, Batches entstehen kaum |
| 5: eigene Inferenz fuer Tessas 2D-Netz | HERLEITUNG: Lehrer-Netzzeit 25,3 s Fadenzeit je Partie (nachgelagert), bei Faktor 2,0 (g1 nativ gegen tract unter Last, par.10.12: 323 gegen 663 us) rund -23 Prozent am DAgger, bei 2,65 (einthreadig) -28 Prozent | - | NICHT gebaut: erwarteter Gewinn im Mittel unter der vorgegebenen Schwelle von rund 25 Prozent; fuer Arenen gegen Tessa bleibt er ein Kandidat |

Tests: `cargo test --release` 910 gruen (2 neu), `--no-run` gruen, Paritaets-Fixture
`net_parity_hash_matches_champion_fixture` gruen ohne Neuerzeugung, Python 591 gruen (2
uebersprungen), Anker `hv4_anchor` Drift und Konservierung GRUEN.

**Smoke mit self_play.py** (20 Partien, 10 Faeden, chunk 10, Seed 20267900, Flags wie der Smoke
in par.10.14, Ausgabe `data/dagger_smoke_20261201/`): g1 allein 2,96 s je Partie, Tessa allein
5,48, DAgger im Partie-Faden 14,65, DAgger nachgelagert **7,62** (-48 Prozent). Records
nachgelagert gegen im Partie-Faden: 4.033 von 4.033 gleich, 3.085 Lehrer-Ziele, kein Platzhalter
uebrig; Manifest stempelt `label_deferred`. 2.000 Partien: rund 4,2 h (HERLEITUNG aus 7,62 s je
Partie) statt rund 8,1 h. **Empfehlung:** `MOSAIC_LABEL_DEFERRED=1` in den env-Block von
`models/entity_g1_dagger.recipe.json` aufnehmen (Nutzer-Entscheid). Nebenfolge: bei Absturz eines
Chunks enthaelt die Wiederaufnahme-Datei keine Partie dieses Chunks (sie wird erst nach dem
Einsetzen der Labels geschrieben); der Chunk wird dann ganz wiederholt.

### par.10.16 Brier je Runde: g1, g1+AB, Tessa (2026-12-01, Agent)

Werkzeug `tools/checkpoint_val_eval.py` (Commit f9eb7ac8: Entity ueber den 2D-Datenpfad wie
train.py:1166-1172, Tessa mit 414 Policy-Ausgaengen nur im Wert, neuer Block `round_brier`),
Umgebung und Rezept aus `models/manifest_train_entity-g1k_20261130_114324.json`, GPU.
Artefakte `evaluations/artifacts/entity_round_brier_tessaval.json` (265 s Wanduhr) und
`entity_round_brier_daggerval.json` (13 s), beide neben CPU-Last des Koordinators gemessen.
Checkpoints `entity-g1k_brierbest` (g1), `entity-g1k-ab_brierbest` (g1+AB),
`v35-b16_brierbest` (Tessa).

**Gegen welches Ziel (geprueft):** der Brier laeuft gegen `wdl_outcome`, den reinen Ausgang 0/1
(`corpus_dataset.py:1703`, Batch-Feld :2383); `apply_value_target_lambda` mischt nur
`values`/`values_wdl` (corpus_dataset.py:2302-2322). Das gilt auch fuer den Val-Brier von train.py
(train.py um 1000-1006, `v_wdl_outcome`): er ist ueber verschiedene lambda VERGLEICHBAR; nur der
Wert-VERLUST (`value_val_loss`) misst gegen das gemischte Ziel. Selbstpruefung g1 auf dem
Tessa-Val-Satz PASS (Gesamt-Brier 0,19779 = Manifest Epoche 1). Auf dem DAgger-Val-Satz meldet
sie FAIL per Konstruktion (das g1-Manifest gehoert zum Tessa-Val-Satz, Exit-Code 3).

**Tessa-Val-Satz** (`data/window_entity_g1_k12_val.txt`, 150 Dateien, 302.995 Zustaende; Brier =
mittlerer quadratischer Fehler je Zustand gegen den reinen Ausgang, Grundmenge alle Zeilen mit
`wdl_outcome >= 0` und `value_weights > 0`; Differenz = erstes minus zweites Netz, 95-%-CI
Datei-Bootstrap, 1.000 Ziehungen, gepaart):

| Runde | n | g1 | g1+AB | Tessa | Konstante | g1 - Tessa [CI] | g1+AB - g1 [CI] |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R1 | 57.147 | 0,2424 | 0,2425 | 0,2399 | 0,2500 | +0,0025 [+0,0012, +0,0040] | +0,0001 [-0,0016, +0,0017] |
| R2 | 67.540 | 0,2291 | 0,2293 | 0,2247 | 0,2500 | +0,0044 [+0,0023, +0,0069] | +0,0002 [-0,0020, +0,0023] |
| R3 | 65.846 | 0,2110 | 0,2141 | 0,2063 | 0,2500 | +0,0047 [+0,0022, +0,0072] | +0,0031 [+0,0002, +0,0060] |
| R4 | 63.659 | 0,1757 | 0,1812 | 0,1662 | 0,2500 | +0,0095 [+0,0061, +0,0129] | +0,0055 [+0,0016, +0,0092] |
| R5 | 48.803 | 0,1132 | 0,1215 | 0,0976 | 0,2500 | +0,0157 [+0,0124, +0,0193] | +0,0083 [+0,0040, +0,0128] |

Suchwert `root_q` (Tessa-Suche @400, die den Korpus erzeugt hat) gegen die Netze auf den Zeilen
MIT root_q (Teilmenge, n R1-R5 = 43.479 / 44.306 / 44.026 / 42.638 / 30.936): root_q
0,2387 / 0,2221 / 0,1994 / 0,1615 / 0,0954; g1 0,2435 / 0,2326 / 0,2150 / 0,1858 / 0,1275; Tessa
0,2410 / 0,2290 / 0,2113 / 0,1765 / 0,1169. Netz minus root_q fuer g1 in jeder Runde positiv, CI
ohne 0 (R1 +0,0048 [+0,0020, +0,0078] bis R5 +0,0321 [+0,0277, +0,0364]); fuer Tessa R1 +0,0023
[-0,0005, +0,0051], ab R2 positiv mit CI ohne 0.

**DAgger-Val-Satz** (`data/window_entity_g1_dagger_val.txt`, 15 Dateien, 30.558 Zustaende, n R1-R5
= 6.059 / 6.677 / 6.622 / 6.311 / 4.889): g1 0,2481 / 0,2264 / 0,2045 / 0,1604 / 0,1171; g1+AB
0,2464 / 0,2232 / 0,2006 / 0,1595 / 0,1099; Tessa 0,2468 / 0,2274 / 0,1965 / 0,1569 / 0,1012.
g1+AB - g1: alle CIs schliessen 0 ein (R5 -0,0072 [-0,0213, +0,0072]); g1 - Tessa: CI ohne 0 nur in
R3 (+0,0080 [+0,0000, +0,0160]) und R5 (+0,0159 [+0,0024, +0,0294]). EINSCHRAENKUNG: dieser
Val-Satz ist der Val-Split des Afterburners, `_brierbest` wurde AUF ihm gewaehlt (AB-Manifest
Epoche 1 = 0,19162 = hier Gesamt-Brier g1+AB); fuer g1+AB ist er nicht unabhaengig. root_q ist hier
der Wert der Lehrer-Suche (Tessa), die Ausgaenge stammen aus g1-Partien.

**Lesart:** Tessa ist auf ihrem eigenen Val-Satz in jeder Runde besser als g1, der Abstand waechst
mit der Runde (R1 +0,0025, R5 +0,0157). Der Afterburner macht den Wertkopf auf dem Tessa-Val-Satz
ab R3 SCHLECHTER (R5 +0,0083), passend zum Auswendiglernen in par.10.17. Die Suche @400 schlaegt das
rohe g1-Netz in jeder Runde, also auch R1, anders als bei v34-b01 in `PREREG_v35_window.md`
par.11d (HERLEITUNG: dort stammte die Suche nicht vom bewerteten Netz; hier ist root_q die Tessa-Suche
und g1 ein schwaecheres Netz).

### par.10.17 DAgger-Lauf, Afterburner und Arena gegen g1 (2026-12-01, Koordinator)

**DAgger-Lauf:** Rezept `models/entity_g1_dagger.recipe.json` mit `MOSAIC_LABEL_DEFERRED=1`
(`2d89cc55`; Records des Smokes nachgelagert gegen im Partie-Faden vom Koordinator nachgeprueft:
4.033 von 4.033 gleich ausser `game_id`). 2.000 Partien, 406.432 Zuege, 16.193,9 s, **8,10 s je
Partie** bei 10 Threads (Manifest `data/manifest_g1k-dagger-tessa400_20261201_032635.json`). Die
ersten Chunks lagen bei rund 105 s je 10 Partien; OneDrive belegte dabei rund 2,3 Kerne
(10-s-Stichprobe), Ursache des Abstands zum Smoke ungeprueft.

**Afterburner:** Rezept `models/entity_g1_afterburner.recipe.json` (Warmstart g1, nur DAgger-Korpus,
6 Epochen, lr 5e-5 cosine, Val 15 DAgger-Dateien), Manifest
`models/manifest_train_entity-g1k-ab_20261201_092651.json`, 201,8 s, 375.874 Trainingszustaende.
Val-Brier 0,1916 (E1, Minimum) / 0,1980 / 0,1989 / 0,1992 (E4); Policy-Val 1,374 / 1,367 / 1,365 /
1,358 (E4, Minimum); Wert- und Punkte-Verlust im Training fallen weiter (0,540 auf 0,480; 0,055 auf
0,029), auf Val steigen sie: der Wertkopf lernt 2.000 Partieausgaenge auswendig. `_brierbest` = E1.
Einordnung ueber alle 84 Trainings-Manifeste in `models/` (mindestens 2 Epochen): Kaltstarts haben
das Brier-Minimum 19 von 20 Mal in Epoche 1, Warmstarts meist in Epoche 2-7 (Tessa v35-b16: E3).

**Arena g1+AB gegen g1:** @400, Tessa-Spec beidseits, eigene Inferenz, Blockgroesse 5, Seed
20261711, `evaluations/artifacts/paired_g1k_ab_vs_g1k_s20261711.json`: **123:127** (125 Paare, SPRT
H0, LLR -3,17), McNemar p = 0,89; Punkte 49,75 gegen 48,93, **Margin +0,82 je Partie** (Block-SE
1,11, 25 Bloecke); Strafpunkte 9,41 gegen 10,14; volle Spalten 0,72 gegen 0,77, Spalten >= 4 2,22
gegen 2,28, lange Reihen 3,19 gegen 3,25 (`arena_columns_paired_g1k_ab_vs_g1k_s20261711.json`);
Plattenpunkte gepaart -0,66 [-1,73; +0,41], kein Kriterium mit KI ohne 0 (Mehrfarbige Felder -0,96
[-2,06; +0,14]). Laufzeit 2.112,8 s, 10 Threads, 8,45 s je Partie. **Verdikt: der Afterburner
traegt nicht** (kein Unterschied in Sieg und Punkten). Die Arena gegen die Live-Tessa entfaellt
damit als Fortschrittsmarke fuer g1+AB (sie wuerde g1 wiederholen). Deutung (Nutzer 2026-12-01,
HERLEITUNG): zu wenig Daten fuer den Wertkopf; der Policy-Gewinn (E4) wird von der Brier-Regel nicht
gewaehlt.

**Einschraenkung (Durchsicht 2026-12-01, par.9b E2):** gemessen ist `_brierbest` = Epoche 1 des
Afterburners; der Stand mit dem Policy-Minimum (Epoche 4) war nicht in der Arena.

### par.10.23 Strafleisten-Feld und g2-Record-Felder (2026-12-01, Agent; Koordinator: Commits und eine Stichprobe der Felder geprueft)

Bau: Commits `735639bd` (Strafleisten-Feld) und `3d3e0fcf` (Record-Felder).

**Strafleisten-Korrektur je Seite:** optionales Spec-Feld `floor_shaping_w` (Zahl >= 0); fehlt es, gilt
der Env-Wert `MOSAIC_FLOOR_SHAPING_W` ueber denselben OnceLock (bitgleich). Gelesen im Blattwert
(`net_mcts.rs` `node_from_net_outputs`) und in der Debug-Anzeige des Wurzelwerts.
`MOSAIC_FLOOR_SHAPING_OPP_BIAS` bleibt prozessweit. Die Huelle (`envelope_search_c`) war schon
Pflichtfeld je Seite. Damit ist Arm H2 (Suchknoepfe par.4f) baubar.

**Record-Felder vor g2** (`PREREG_entity_g2_window.md` par.7), alle additiv: `tiling_choice` (Waehler
s0/solver, S0-Zaehler, verbrauchte Chips mit Farbsignatur und Art; die volle Zielzelle mit `space_index`
stand schon in `policy[0].action`); `root_win_p` (Besuchsmittel der unkorrigierten Blatt-P(Sieg), eigener
Akkumulator im Baum; V2-Umstellpunkt ist `leaf_win_prob`); `search_sims` (Knotenart, Budget, gelaufene
Simulationen); `pending_stage` (F3, offene erste Stufe an Rotation, Rueckgabe und Mond; Rueckweg
`apply_record_pending_stage`); `spent_bonus_chips` je Spieler und `hidden_bonus_chip_kinds`. Netzeingang und
NUM_ACTIONS unveraendert.

**Ohne Felder bitgleich:** Lib-Suite 927 gruen, Paritaets-Fixture gruen ohne Neuerzeugung (neue Felder aus
dem Hash genommen), Anker `hv4_anchor` Drift und Konservierung gruen. Probelauf 20 Partien g1 mit
`entity_line_tiling_s0.spec.json`, Seed 20269120: Zugverlauf und alle Bestandsfelder bytegleich zum vorigen
Wheel. Fenster-Cache mit und ohne Felder bytegleich (Test, flat und 2d). Python-Suite 614 Tests OK.

**Belege** (Grundmenge 4.112 Records des Probelaufs, `data/g2_fields_probe_20261201/new/`): space_index 0-3
belegt; 112 Chip-Schritte, alle regelkonform und aus der Hand; `root_win_p` in allen 2.893 Records mit
`root_q`, |root_win_p - root_q| im Mittel 0,040, P90 0,087 (HERLEITUNG: Wirkung der Blattkorrekturen);
Sims gelaufen/Budget = 1,0000 je Runde und Knotenart; `pending_stage` in allen Zwischenknoten-Records
(Rotation 320, Mond 481, Rueckgabe 10); Chip-Bilanz 20 in jedem Record. S0 lief im Self-Play (Waehler s0 in
R1-R4: 112/210/206/198 Tiling-Schritte; par.9c Nr. 3 damit erledigt).

**Offen, als K12 behandelt:** `json_to_state` wuerfelt den Chip-Vorrat aus allen nicht sichtbaren Chips,
ausgegebene eingeschlossen; aus Records rekonstruierte Zustaende koennen so einen ausgegebenen Chip im Vorrat
haben. Korrektheitsfix mit `spent_bonus_chips`, mit K9-K11 gebaut.

Laufzeit Probelauf 77,6 s, 10 Threads, 3,88 s je Partie.

### par.10.24 K9-K12 gebaut, K6 gebaut (2026-12-01, Agent; Nutzer-Entscheid zur Fixture)

Commits `8f08374b` (K9), `13013813` (K10), `dfe62c11` (K11), `297e7003` (K12), `d7888ac2` (K6 samt Spec,
Auswertewerkzeug und Doku).

- **K9** `state.rs::condition_top_plate_type`: oberste Platte gleichverteilt unter den Platten des bekannten
  Typs im Segment, Rest des Segments neu gemischt; passt der Typ schon, unveraendert und ohne RNG. Dieselbe
  Regel in `self_play.rs::reshuffle_hidden_world_for_excursion` und `serialize.rs::json_to_state`, die den
  alten Tausch nachgebildet hatten. Tests: n = 20.000 Seeds, Grundmenge ein fester Startzustand ohne Bloecke,
  Einheit Anteil je Typ- und Design-Zelle an Platz 1 und 2, alle Zellen im Band von 5 Standardabweichungen um
  die bedingte Gleichverteilung; dazu der Typ im K8-Zweig (fremder Block), ebenfalls n = 20.000.
- **K10** `state.rs::fill_large_factory`: Rueckfall nur bei weniger als zwei Farben in Beutel UND Turm; ein
  einfarbiger Beutel mit mindestens 5 Fliesen mischt zuerst den Turm ein; Deckel 10.000 Versuche (HERLEITUNG
  im Kommentar: greift nie, solange zwei Farben erreichbar sind). Test 29 Rot + 1 Blau, n = 2.000 Seeds,
  0 Rueckfaelle. Handbuch-Vermerk auf erledigt.
- **K11** `validation.rs::partial_moon_take_error`: Mond-Teilzuege (Fabrik-Id oder `LargeFactoryMoon`) werden
  abgelehnt, sobald sie weniger nehmen als Aktion C; deckungsgleiche bleiben zulaessig, damit der Alt-Log
  `game_20260818_200516_seed585858` ueber `analyze_game_log.py` nachspielbar bleibt. `tools/claude_play.py`
  weist `gm` und `m1`-`m4` ab. GUI unveraendert (sendet laut Code nur die globale Form).
- **K12** `json_to_state` schliesst `spent_bonus_chips` aus dem ausgewuerfelten Chip-Vorrat aus (Test 300
  Seeds, kein Chip doppelt).
- **K6** (Bau nach dem Entwurf in par.4): Spec-Feld `stack_chance` (0/1, fehlt = aus, bitgleich). Ziehen:
  Zufallsknoten ueber den Typ der neuen obersten Platte (Spezial/Wild/leer), Gewichte aus den Typzaehlungen
  ihres Segments, deterministisch-proportional, Wert Summe p*Q. Aufhoeren: je Besuch frische Stichprobe aus
  der Sicht des Ziehenden, **Grenze C = 8**, darueber Gleichwahl unter den vorhandenen Ausgaengen (gleiche
  Verteilung wie Neuziehen bis zu einem vorhandenen Ausgang, HERLEITUNG im Code-Kommentar), Wert Summe p*Q mit
  gleichem p. Nur Gumbel-Pfad; Wuerfel-Seite hat Vorrang. Logzeile `[stack_chance]`. Tests
  (`net_mcts.rs::stack_chance_tests`): Wurzelbesuche == Sims, |n_t - p*N| <= 1 am Ziehen, Aufhoer-Designs nur
  aus der unbekannten Menge des Ziehenden, Zwillinge, Determinismus, Spec-Feld.

**Abnahmen:** Lib-Suite 938 gruen (`cargo test --release`, inkl. examples/benches). Die Netz-Paritaets-Fixture
aenderte sich allein durch K9 (gegengeprueft: mit altem Tausch gruen, alle anderen Aenderungen drin); auf
Nutzer-Entscheid neu gesetzt, Hash e9bf235d8537174d -> 4e79cd64bb914d90 (Kommentar in der Fixture). Wheel
gebaut und installiert. Anker `hv4_anchor` GRUEN in beiden Modi (Drift
`evaluations/artifacts/anchor_drift_k9_k6_20261201.json`, Konservierung
`evaluations/artifacts/anchor_conservation_k9_k6_20261201.json`, je 1 Datei, 1763 Schritte Feld fuer Feld).
Python-Suite 616 Tests OK, Konventions-Check gruen. Docs: `docs/architecture_reference.md` (K6 neu, K9, K12).

### par.10.25 K6b-Arena (2026-12-01, Agent)

Gespiegelt nach par.7a: Seite A = g1 mit `entity_line_tiling_s0.spec.json` (ohne K6), Seite B = g1 mit
`entity_line_tiling_s0_k6.spec.json` (`stack_chance: 1`), Modell `alphazero_entity-g1k_brierbest.onnx`
beidseits, @400, Blockgroesse 5, Deckel 200 Paare, SPRT p0 0,50 gegen p1 0,65 (alpha = beta = 0,05),
`MOSAIC_ENTITY_NATIVE=1`, `--log-games`. Artefakte `evaluations/artifacts/paired_g1k_line_vs_k6_s20261851.json`
und `..._s20261852.json`; Auswertung `evaluations/artifacts/stack_chance_k6b_20261851_52.json`
(`tools/probes/stack_chance_from_arena.py`), Spalten `arena_columns_paired_g1k_line_vs_k6_s2026185{1,2}.json`.

| | Seed 20261851 | Seed 20261852 | gepoolt |
| --- | --- | --- | --- |
| SPRT | Deckel, LLR -0,34 | **H0** nach 70 Paaren, LLR -3,29 | - |
| Siege A:B | 212:188 | 65:75 | 277:263 (B 0,487, Block-z -0,71) |
| Margin B-A je Partie (Block-Mittel +- SE) | -1,21 +- 1,01 (40 Bloecke) | +0,76 +- 1,00 (14) | -0,70 +- 0,80 (54), 95-%-KI [-2,26; +0,86] |
| Punkte A / B | 46,17 / 44,96 | 45,14 / 45,91 | |
| Strafleiste A / B | 10,50 / 10,89 | 10,94 / 10,44 | |
| Ziehungen je Partie A / B | 3,82 / 3,56 | 3,81 / 3,25 | 3,82 / 3,48 |
| volle Spalten je Brett A / B | 0,76 / 0,65 | 0,69 / 0,74 | |
| Spalten >= 4 A / B | 2,24 / 2,19 | 2,31 / 2,19 | |
| lange Reihen A / B | 3,23 / 3,13 | 3,14 / 3,22 | |
| s je Partie (10 Threads) | 11,12 (Wanduhr 4.447 s) | 8,12 (1.137 s) | |

Grundmengen: Siege, Punkte, Margin je Partie (400 bzw. 140 Partien), Block = paired_gating-Block zu 5 Paaren;
Ziehungen = Logzeilen "Kachel vom Stapel gezogen" je Partie und Seite. Plattenpunkte je Kriterium: kein
Kriterium mit 95-%-KI deutlich gegen B ausser Horizontale Reihen in Seed 1 (+0,24 Pkt fuer A, KI [+0,06;
+0,42], n = 74 Paare) und Platzierung in Seed 1 (+1,34 fuer A, KI [+0,13; +2,55], 200 Paare); in Seed 2
beide nicht (Ausgaben `tools/plate_points_from_arena.py`).

**Vorhersage (par.4): mit K6 weniger Ziehungen -- BESTAETIGT.** B minus A -0,34 Ziehungen je Partie,
Block-SE 0,15, z = -2,27 (54 Bloecke, beide Seeds). Strafpunkte durch Ziehen: jede Ziehung kostet 1 Punkt
ausser bei Stand 0; Obergrenze damit gleich der Ziehungszahl, Ziehungen auf Stand 0 gepoolt A 241, B 207.
`[stack_chance]` Seite B gepoolt: 543.146 Ziehen-Knoten, 3.609.709 Durchgaenge, 687.966 Ausgaenge;
164.956 Aufhoer-Knoten, 2.112.243 Durchgaenge, 438.941 Ausgaenge, 182.430 Durchgaenge mit voller Grenze
(8,6 %). **Messfehler im Zaehler:** auch Seite A traegt kleine Zaehler (Ziehen-Knoten 1.671, 0,3 % von B),
obwohl sie das Feld nicht setzt. HERLEITUNG, ungeprueft: der Zaehler ist thread-lokal, und rayon-Arbeitsklau
fuehrt Teile fremder Partien auf demselben Faden aus; die Zuordnung je Partie ist damit unscharf, die
Groessenordnung je Seite nicht. Die Entscheidung haengt nicht daran.

**Verdikt nach der K6b-Regel (par.4):** kein Seed endet auf H1 (Seed 1 Deckel, Seed 2 H0); gepoolter Block-z
-0,71 liegt zwischen -1,96 und 0 und aendert daran nichts; kein Einbruch (95-%-KI der Margin [-2,26; +0,86]
nicht ganz unter -3). **K6 geht in die Erzeugung** (`stack_chance: 1` in die Erzeugungs-Spec).

## par.11 VERDIKT (2026-12-15, Nutzer: "ja registrier das so")

**Antwort: zwei Generationen.** Kriterium par.7 "Tessa geschlagen": Block-z der gepaarten Margin >= +1,96 bei mindestens
400 Partien gegen die Live-Tessa (`v35-b16_brierbest` in ihrer Spec). Grundmenge je Zeile: Bloecke zu 5 Paaren, beide
Seeds gepoolt (80 Bloecke, 800 Partien); Einheit Punkte je Partie, Entity minus Tessa.

| Generation | Netz | Margin | SE | z | Quelle |
| --- | --- | --- | --- | --- | --- |
| g1 | g1-b58 (Fortschrittsmarke) | -11,7 | | | par.10.9 (9:31, SPRT-Stopp nach 40 Partien) |
| g2 | g2-b28 | +2,69 | 0,71 | 3,81 | `PREREG_entity_g3_window.md` Zeile ~700 (Vorwissen) |
| g2 | g2-b87 (Erzeuger g3) | +2,31 | 0,67 | 3,46 | `tools/chains/entity_g2_b87_tessa_report.md` |
| g3 | g3-b06 (g4-Paket ohne Kopf-Ast) | +11,83 | 0,59 | 20,0 | `PREREG_entity_g4_experiment_plan.md` par.9a-1 |

Werte aus den genannten Stellen uebernommen (2026-12-15 dort gelesen), hier nicht neu gerechnet. Die Frage dieser Prereg
ist damit beantwortet; die Linie laeuft in den Generations-Preregs weiter (g3: `PREREG_entity_g3_experiment_plan.md`,
`PREREG_entity_g3_window.md`; g4: `PREREG_entity_g4_experiment_plan.md`).

**Folge "Promotion" aus par.7 ist nicht vollzogen.** Der Champion-Entscheid (welches Netz in welcher Spec Tessa ablöst)
liegt beim Nutzer und ist in `PREREG_entity_g4_experiment_plan.md` par.11 als offener Punkt eingetragen, ebenso die
Promotions-Voraussetzungen aus par.9c.

**Verbleib der Sammelliste par.9c** (Stand nach ihrem Text, NICHT am Code nachgeprueft):

- Nr. 2 (S0 in `py.rs`/GUI und Referee) und Nr. 11 (Rust-Tests, die vom Champion ownership/opp_points verlangen):
  Promotions-Voraussetzungen, verschoben nach g4 par.11.
- Nr. 10 (Kennzahlen der g1-Marke) und Nr. 14 (Ein-Seed-Arenen): ueberholt; die Marken ab g2 laufen mit zwei Seeds und
  den sechs Kennzahlen.
- Nr. 5 (zweite Validierung auf v34-Dateien), Nr. 7 (Differenz 1.120 B- gegen Rotations-Records im b09-Teil),
  Nr. 8 (Replay neuer GUI-Logzeilen, 414er-Checkpoint), Nr. 9 (ORT-CUDA-Pfad nach K7), Nr. 13 (Doc-Kommentar
  `USE_GUMBEL_SEARCH`): bei Gelegenheit; keiner blockiert eine laufende Messung.
- Nr. 1, 3, 4, 6, 12: erledigt bzw. entschieden (siehe Tabelle).

**Nachtrag 2026-12-30:** die Strafleisten-Korrektur (`floor_shaping_w`) ist aus der lebenden Engine ausgebaut
(`PREREG_net_search_design_review.md` par.6); aeltere Wheels tragen sie weiter.
