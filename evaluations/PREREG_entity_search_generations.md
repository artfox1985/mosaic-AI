<!-- STATUS: OFFEN | Frage: Wie viele Generationen braucht das Entity-Netz unter der Gumbel-Suche @400, um Tessa @400 einzuholen, nachdem die bekannten Sicht- und Perspektivfehler und das blinde Ziehen korrigiert sind? | Beleg: g1 gegen die ehrliche Live-Tessa 9:31, Margin -11,7 (par.10.9). Afterburner traegt nicht, 123:127 (par.10.17); Sims je Runde 50/150/700/700 -3 Punkte (par.10.18); AIVAT spart nichts (par.10.19); Sims je Knotenart neutral, 114:116 (par.10.20). lambda je Runde: frueh Ausgang (E) im Brier R3-R4 besser, Arena offen (par.4e). Naechst: Netz-Tiling S0 (par.4i). -->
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

## par.4b Ast W: mehrere Welten nur bei knappen Zuegen

Nutzer 2026-11-30: *"nimm das mal mit als eignen arm/ast"*. Eigener Ast, unabhaengig von K6.

**Idee:** die Suche bleibt bei einer Welt (`NUM_DETERMINIZATIONS = 1`), ausser die Wurzel ist
knapp. Dann wird dieselbe Entscheidung ueber k weitere, unabhaengig ausgewuerfelte Welten
(`build_determinized_forest`, vorhanden, `net_mcts.rs` um `:2750`) gesucht und die Wurzelwerte
gemittelt. Begruendung: die Einzelwelt-Suche ist ueber Welten instabil
(`PREREG_deep_search_disagreement_precheck.md`, dort @5000 gemessen); Mitteln senkt genau diese
Streuung, kostet aber nur dort, wo die Wahl kippen kann. Die fruehere Messung "k > 1 schlechter"
(`:2700ff.`) teilte das GLEICHE Sims-Budget auf alle Zuege auf; hier geht Zusatzbudget gezielt
an knappe Zuege.

**Offen im Bau (vor dem Lauf hier festlegen):** Knappheitsmass (Vorschlag: Abstand der beiden
besten Wurzelkinder in completed-Q oder in der Gumbel-Bewertung), Schwelle, k, Sims je
Zusatzwelt, Aggregation (Mittel der completed-Q je Kind).

**Messung** (Nutzer 2026-11-30: *"das machen wir mit dem entity netz"*): erst nach Stufe 1, mit
dem neuen Entity-Netz g1 unter der Gumbel-Suche gegen dasselbe mit Ast W, @400, gepaart, Blockgroesse 5,
2 Seeds, SPRT wie Tor 1. Zwei Arme: (W1) Zusatzbudget obendrauf, (W2) gleiches mittleres Budget
je Partie (Basis bekommt entsprechend mehr Sims). Berichtet werden zusaetzlich: Anteil knapper
Zuege (n, Grundmenge Drafting-Entscheide, Einheit Anteil), Wanduhr je Partie, die sechs
Standard-Kennzahlen. Traegt W2, geht Ast W in die Erzeugung der Generationen; traegt nur W1, ist
es eine Kostenfrage (Nutzer-Entscheid).

## par.4c Ast S: gesaettigte Punkte-Utility in der Suche

Nutzer 2026-11-30: *"ja, nimm ast s als eigenen arm auf. sprich die suche spielt auf sieg und der
rumpf weiss wie punkte und gegnerpunkte gemacht werden"*. Grundsatz damit: der Blattwert der Suche
bleibt der Siegwert (WDL); Punkte und Gegnerpunkte sind Hilfsziele des Rumpfs (Koepfe points,
opp_points, par.6). Ast S prueft, ob eine Punkte-Utility als Spec-Knopf dort hilft, wo der Siegwert
flach wird (P(Sieg) nahe 0 oder 1).

**Vorgeschichte (alte Netze, alle ohne Gewinn gegen den Champion):** lineare Mischung w
(`PREREG_aggression_remapping.md`: alle Arme H0); gesaettigte, re-zentrierte Score-Utility c = 0,2
(`PREREG_saturating_score_utility.md` par.15-17: Margin +2 bis +5, aber weniger volle Spalten und
gegen den damaligen Champion 77:83 statt 88:72); Margin als Wertziel (`PREREG_v35_window.md` par.14,
b04: kein Hebel ueber b02, schlechtester Brier). PPO-Gegenbefund: die Margin-Belohnung trug dort
(`PREREG_disagreement_search_teacher.md`, Stufe M), aber ohne Suche, wo die Belohnung das einzige
Signal ist.

**Form (ENTSCHIEDEN 2026-12-01, par.4j):** u(x) = 1/(1+exp(-0,25 x_eff)) - 0,5 auf die effektive
Margin (Gleichstand ueber den Startspielerstein), k = 0,25 gemessen an 740 Arena-Partien (MLE
0,245) und gestuetzt durch 48 menschliche Partien; ersetzt fuer Ast S die Form `atan((x - x0)/b)`.
Bau: die heutige Utility (`apply_score_utility`, `net_mcts.rs:3902-3931`) um diese Form erweitern,
Bestand bitgleich. Die heutige Mischung ist ADDITIV mit Abschneiden (`v + u`, danach
`clamp(0, 1)`, Zaehler `SCORE_UTILITY_UNIT_CLAMPED`); Nutzer 2026-12-01: *"kann dann aber ueber 1
kommen"*. Neue Form deshalb als KONVEXE Mischung V = (1 - c) * P(Sieg) + c * (0,5 + u(x_eff)) mit c
in [0, 1]: bleibt ohne Abschneiden in [0, 1], erhaelt die Reihenfolge nahe 0 und 1, c = 0 ist der
Bestand.

**Messung:** nach Stufe 1, g1 unter der Gumbel-Suche @400 gegen g1 mit
`MOSAIC_SCORE_UTILITY_C` > 0 (Wert und Skala `MOSAIC_SCORE_UTILITY_B` vor dem Lauf hier festlegen,
Ausgangspunkt c = 0,2 aus der Vorgeschichte), gepaart, Blockgroesse 5, 2 Seeds, SPRT wie Tor 1.
Kein Neutraining. Entscheidungsmetrik: gepoolter Block-z der Siegquote; dazu die sechs
Standard-Kennzahlen (Spaltenauslastung besonders, weil dort die Vorgeschichte verlor). Regel: nur
ein Siegquoten-Gewinn (Block-z >= +1,96) uebernimmt den Knopf; mehr Margin allein nicht.

## par.4d Ast R: Sims je Runde (registriert 2026-12-01, VOR Bau und Lauf)

Nutzer 2026-12-01, nach der Brier-Tabelle aus `PREREG_v35_window.md` par.11d (v34-b01, Val-Satz
v35, Verlust je Zustand; Netz besser als Raten R1 0,6 %, R2 4,6 %, R3 15,6 %, R4 27,3 %, R5 48,2 %;
Suche @400 erst ab R2 belegt vor dem Netz): *"vielleicht lassen wir die suche dann weg in runde 1
und 2 und nutzen die gewonnene zeit fuer eine tiefere suche in runde 3-4"*, dann *"dann mach die 50
sims in runde 1, 150 fuer runde 2 und fuer runde 3-4 haben wir dann jeweils 700 zur verfuegung"*.

**Bau:** Spec-Feld je Seite fuer die Sims der Netzsuche in Runde 1-4, Muster `r5_net_sims`
(`knob_registry.rs` Eintrag `MOSAIC_R5_NET_SOLVER`, `net_mcts.rs` `r5_adjusted_base_sims`):
OPTIONAL, fehlt es, gilt die Basis-Sims-Zahl bitgleich (Fixture ohne Neuerzeugung gruen, Anker
beide Modi gruen). Runde 5 bleibt wie in der Spec.

**Arm R1:** 50 / 150 / 700 / 700 (Runde 1 / 2 / 3 / 4), Runde 5 wie Spec. Die Summe 1.600 ist
4 x 400; gleiches GESAMTbudget je Partie gilt aber nur, wenn die Zahl der Suchentscheide je Runde
gleich ist. Vor dem Lauf wird deshalb aus vorhandenen @400-Partien gezaehlt: n Suchentscheide je
Runde (Grundmenge Drafting-Entscheide mit Suche, Einheit Entscheide je Partie und Seite) und
daraus Sims je Partie fuer Arm R1 gegen gleichmaessig @400; beides steht im Ergebnis. Weicht das
Budget um mehr als 10 % ab, wird das berichtet, nicht stillschweigend nachskaliert (der Arm ist der
Nutzer-Entscheid).

**Zaehlung (2026-12-01, Koordinator):** 20 Dateien des DAgger-Korpus (200 Partien g1 @400,
`data/selfplay_g1k-dagger-tessa400_*`), Grundmenge Drafting-Entscheide mit mehr als einer legalen
Option (Records mit `label_source` teacher), Einheit Entscheide je Partie und Seite: R1 16,09, R2
15,83, R3 15,65, R4 14,12 (R5 10,39). Sims je Partie und Seite in Runde 1-4: gleichmaessig @400
24.676, Arm R1 24.018, also **-2,7 Prozent**, innerhalb der 10-Prozent-Grenze; gefahren wird der
Arm wie vom Nutzer gesetzt.

**Arm R2 (Vorschlag 2026-12-01, nach dem R1-Verdikt par.10.18; Nutzer: *"wir sind mit der
unterschiedlichen sim anzahl je runde noch nicht fertig. vielleicht graetscht uns hier die
kuppelplattenauswahl hinein"*):** Sims nach KNOTENART statt nach Runde. Zaehlung wie oben (200
Partien, Drafting-Entscheide mit mehr als einer Option, Einheit je Partie und Seite), eingeteilt
nach der Menge der legalen Aktionsarten im Knoten:

| Knotenart | R1 | R2 | R3 | R4 | Summe R1-4 |
| --- | --- | --- | --- | --- | --- |
| Hauptentscheid (Steine, Platte nehmen/legen, Chips, Stapel-Blick; gemischt) | 9,63 | 9,76 | 9,73 | 9,68 | 38,80 |
| Rotation (`choose_dome_rotation`, 4 Optionen) | 2,00 | 2,00 | 2,00 | 2,00 | 8,00 |
| Mondreihenfolge (`choose_moon_top`) | 2,18 | 2,27 | 2,30 | 2,31 | 9,06 |
| Stapel-Teilknoten (Blick/Aufhoeren, Stapelslot, Rueckgabe zuerst) | 1,43 | 1,81 | 1,61 | 0,10 | 4,95 |
| nur Slotwahl | 0,84 | 0 | 0 | 0,02 | 0,86 |

Plattenentscheide als Lehrer-Top-Aktion (Slot, Rotation, Stapel): R1 6,6, R2 5,6, R3 5,4, R4 3,7 je
Partie und Seite, also vorne gebuendelt (R1 41 Prozent aller Entscheide), waehrend die Gesamtzahl in
R1-R4 fast gleich bleibt. Ast R hat diese Strukturentscheide in R1-R2 mit 50/150 Sims gesucht.

Profil R2 (gleiches Budget, Runde 1-4; Runde 5 unveraendert @400): Rotation 64 Sims (Gumbel-Breite
`clamp(round(sims/16), 4, 16)`, `net_mcts.rs:5044-5050`, also 4 = alle Rotationen), Mondreihenfolge 96
(Breite 6 = alle bis zu 6 Reihenfolgen), Stapel-Teilknoten 200, nur Slotwahl 400, Hauptentscheid
**565**. Budget: gleichmaessig 400 x 61,67 = 24.668 Sims je Partie und Seite in R1-4; R2 8 x 64 +
9,06 x 96 + 4,95 x 200 + 0,86 x 400 + 38,80 x 565 = 24.638, also -0,1 Prozent. Der Hauptentscheid
bekommt damit 41 Prozent mehr Sims in jeder Runde, nichts wird frueh gekuerzt. Bau: Spec-Feld je
Seite fuer Sims je Knotenart (Knotenart aus der offenen Teilstufe des Zustands), fehlt es, bitgleich.

**ENTSCHIEDEN nach par.10.20 (Nutzer 2026-12-01: *"simaufteilung aus r2 wird generell
uebernommen"*):** die Sims-Aufteilung von Arm R2 (`node_kind_net_sims` main 565, rotation 64,
moon_order 96, stack_sub 200, slot_only 400; Runde 5 400) ist ab jetzt Standard der Entity-Linie, fuer
die Entity-Seite in Arenen, Self-Play und DAgger. Spec der Linie:
`models/v35-b16_brierbest_node_sims_r2.spec.json`. Ausnahme: die ehrliche Live-Tessa als Gegner
behaelt ihre eigene Spec `models/v35-b16_brierbest.spec.json` (Fortschrittsmarke, par.7).

**Messung (Diagnose, Spieltzeit-Frage):** g1 mit Arm R1 gegen g1 @400 gleichmaessig, gepaart,
Blockgroesse 5, SPRT wie Tor 1, `--no-promote-winner`; dazu die sechs Standard-Kennzahlen und
Sekunden je Partie je Seite. Erst wenn das traegt: dieselbe Verteilung im Self-Play (dort nicht
null Sims in Runde 1-2, weil der Policy-Kopf laut `PREREG_v35_window.md` par.11b nur aus
@400-Zielen lernt; die Self-Play-Frage gehoert dann zu par.6b).

## par.4e Analyse lambda je Runde (registriert 2026-12-01, VOR den Laeufen)

Nutzer 2026-12-01: *"lambda je Runde ... dann bau das als analyse ein"*. Frage: traegt ein
rundenabhaengiges Mischgewicht zwischen Partieausgang und Suchwert `root_q` im Wertziel einen
besseren Wertkopf als das feste lambda 0,7 des g1-Rezepts? Anlass ist die Brier-Tabelle je Runde
(par.10.16, `PREREG_v35_window.md` par.11d): der Suchwert ist in fruehen Runden kaum besser als
Raten, in spaeten deutlich.

**Bau (Python, keine Engine):** `train.py --value-target-lambda-by-round` (fuenf Werte R1..R5,
kommagetrennt, je in [0,1], Rezept-Schluessel `value_target_lambda_by_round`), ueberschreibt den
Skalar; je Zeile `lam = lams[rounds - 1]`, gemischt nur wo `root_q_mask` 1 ist
(`corpus_dataset.py` `apply_value_target_lambda_by_round`). Ohne Flag bitgleicher Bestand
(Unit-Test `tools/tests/test_value_target_lambda_by_round.py`: fuenfmal derselbe Wert ist
bitgleich zum Skalar-Zweig). Steht im Manifest (`cli_args`). Dazu `--save-epoch-models`
(`alphazero_<name>_ep<k>.pth` je Epoche), damit Epoche 1 auch dann auswertbar bleibt, wenn sie
weder `_best` noch `_brierbest` ist. lambda steht NICHT im Cache-Schluessel
(`window_cache_key`, corpus_dataset.py:441-443, Parameter nur Variante, Encoder,
conjunction_head, moon_target_source; gemischt wird erst nach dem Laden, train.py
`apply_value_target_lambda*`-Aufrufe): alle Arme lesen den g1-Monolithen
`data/.cache_12336db4c86e.h5`.

**Arme** (lambda je Runde R1 / R2 / R3 / R4 / R5; lambda = Gewicht des Partieausgangs):

| Arm | R1 | R2 | R3 | R4 | R5 | Lesart |
| --- | --- | --- | --- | --- | --- | --- |
| A | 0,7 | 0,7 | 0,7 | 0,7 | 0,7 | Basis = g1-Rezept (Skalar 0,7, kein Flag) |
| B | 1,0 | 1,0 | 1,0 | 1,0 | 1,0 | nur Ausgang |
| C | 0,0 | 0,0 | 0,0 | 0,0 | 0,0 | nur Suchwert, wo root_q da ist |
| D | 0,3 | 0,4 | 0,6 | 0,8 | 0,9 | frueh Suche |
| E | 0,9 | 0,8 | 0,6 | 0,4 | 0,3 | frueh Ausgang |

**Lauf:** je Arm Kaltstart nach `models/entity_g1_k12.recipe.json` (Daten, Cache, Val-Satz,
Netzform, lr 5e-5 cosine), aber `--epochs 2 --lr-t-max 12` (Lernratenverlauf der ersten zwei
Epochen gleich dem g1-Lauf; g1 hatte das Brier-Minimum in Epoche 1, par.10.9), Seeds 1 und 2,
`--save-epoch-models`, ohne Modell-Snapshot. Rezeptdatei `models/entity_lambda_by_round.recipe.json`,
Klassen A-E. Trainings nacheinander auf der GPU. Kontrolle: Arm A Seed 1 ist der Anfang des
g1-Laufs; sein Val-Brier nach Epoche 1 wird gegen das g1-Manifest (0,19779) gehalten
(gleich bis auf GPU-Nichtdeterminismus, sonst Befund vor der Auswertung).

**Entscheidungsmetrik:** Brier des Wertkopfs je Runde R1..R5 gegen den REINEN Partieausgang
`wdl_outcome` (0/1, nicht lambda-gemischt), Grundmenge alle Zeilen des Tessa-Val-Satzes
`data/window_entity_g1_k12_val.txt` (150 Dateien) mit `wdl_outcome >= 0` und `value_weights > 0`,
Einheit mittlerer quadratischer Fehler je Zustand; Werkzeug `tools/checkpoint_val_eval.py`
(Block `round_brier`), ausgewertet an den Checkpoints `_ep1` und `_ep2`. Gepaarte Differenz
Arm X minus Arm A je Runde und Epoche, Seeds gepoolt (Summe der Quadratfehler beider Seeds durch
Summe der Zeilen), Perzentil-Bootstrap mit der DATEI als Block (1.000 Ziehungen, dieselben
Ziehungen fuer alle Arme).

**Regel:** ein Profil gilt in einer Epoche als besser, wenn die 95-%-CI der Differenz in
mindestens zwei der Runden 2, 3, 4 ganz unter 0 liegt und in keiner Runde R1..R5 ganz ueber 0.
Verdikt je Arm: "besser", wenn die Regel in Epoche 1 oder Epoche 2 erfuellt ist und in der
anderen Epoche keine Runde signifikant schlechter ist; "schlechter", wenn in einer Epoche mindestens
zwei der Runden 2-4 signifikant schlechter sind; sonst "nicht unterscheidbar". Vier Arme mal zwei
Epochen sind acht Vergleiche ohne Mehrfachkorrektur: das ist eine VORAUSWAHL.

**Nicht Teil:** eine Wertaenderung wird erst durch Arena-Gating zum Rezept (Brier ist keine
Spielstaerke; `feedback_arena_when_resolution_too_low`). Ein "besser" hier heisst nur: dieses
Profil verdient eine Arena. Laufzeiten sind neben CPU-Last des Koordinators gemessen (Arenen,
Engine-Build) und dort so markiert.

**Ergebnis (2026-12-01, Agent).** Zehn Laeufe `entity-lam<A..E>-s<1|2>` (Manifeste
`models/manifest_train_entity-lam*`), alle auf dem Monolithen 12336db4c86e (Schluessel in jedem
Lauf bestaetigt). Kontrolle erfuellt: Arm A Seed 1 trifft den g1-Lauf BITGLEICH (Val-Brier
Epoche 1 0,19778790325297682, Epoche 2 0,1979120929968369, beide = g1-Manifest). Auswertung
`evaluations/artifacts/entity_lambda_by_round_eval.json` (20 Checkpoints `_ep1`/`_ep2`) und
`entity_lambda_by_round_analysis.json` (`tools/lambda_by_round_analysis.py`). Brier = mittlerer
quadratischer Fehler je Zustand gegen den reinen Ausgang; Grundmenge Tessa-Val-Satz, 150 Dateien,
n je Runde R1-R5 = 57.147 / 67.540 / 65.846 / 63.659 / 48.803 Zustaende je Seed (gepoolt mal 2);
Differenz Arm minus A, Seeds gepoolt, 95-%-CI Datei-Bootstrap (1.000 Ziehungen, Seed 20261201);
**fett** = CI ganz unter 0 (besser), *kursiv* = ganz ueber 0 (schlechter).

| Epoche | Arm | R1 | R2 | R3 | R4 | R5 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | A (Brier) | 0,24200 | 0,22842 | 0,21125 | 0,17542 | 0,11251 |
| 1 | B - A | +0,0003 [-0,0003, +0,0009] | +0,0004 [-0,0003, +0,0010] | *+0,0008 [+0,0001, +0,0015]* | *+0,0010 [+0,0001, +0,0020]* | *+0,0012 [+0,0002, +0,0023]* |
| 1 | C - A | *+0,0015 [+0,0003, +0,0026]* | +0,0008 [-0,0004, +0,0021] | -0,0004 [-0,0014, +0,0006] | -0,0006 [-0,0019, +0,0008] | -0,0007 [-0,0020, +0,0007] |
| 1 | D - A | *+0,0007 [+0,0001, +0,0014]* | -0,0001 [-0,0006, +0,0005] | +0,0001 [-0,0005, +0,0007] | +0,0002 [-0,0004, +0,0010] | -0,0002 [-0,0011, +0,0009] |
| 1 | E - A | +0,0001 [-0,0004, +0,0005] | +0,0001 [-0,0003, +0,0006] | -0,0004 [-0,0010, +0,0002] | **-0,0013 [-0,0020, -0,0005]** | -0,0009 [-0,0017, +0,0000] |
| 2 | A (Brier) | 0,24035 | 0,22641 | 0,21103 | 0,17942 | 0,11407 |
| 2 | B - A | *+0,0009 [+0,0002, +0,0017]* | *+0,0013 [+0,0004, +0,0021]* | *+0,0038 [+0,0026, +0,0051]* | *+0,0087 [+0,0071, +0,0104]* | *+0,0095 [+0,0075, +0,0115]* |
| 2 | C - A | +0,0010 [-0,0003, +0,0023] | +0,0003 [-0,0011, +0,0018] | **-0,0022 [-0,0036, -0,0008]** | **-0,0053 [-0,0074, -0,0033]** | **-0,0044 [-0,0062, -0,0028]** |
| 2 | D - A | -0,0000 [-0,0007, +0,0007] | -0,0005 [-0,0012, +0,0002] | -0,0001 [-0,0009, +0,0008] | *+0,0025 [+0,0013, +0,0037]* | *+0,0046 [+0,0033, +0,0058]* |
| 2 | E - A | -0,0003 [-0,0007, +0,0001] | -0,0001 [-0,0007, +0,0005] | **-0,0009 [-0,0018, -0,0001]** | **-0,0036 [-0,0049, -0,0023]** | **-0,0031 [-0,0045, -0,0017]** |

**Verdikt nach der Regel:** **E (frueh Ausgang, 0,9/0,8/0,6/0,4/0,3) besser** (Epoche 2: R3 und R4
signifikant besser, keine Runde schlechter; Epoche 1 ohne schlechtere Runde). **B (nur Ausgang)
schlechter** (Epoche 2: R2-R4 signifikant schlechter). **C (nur Suchwert) nicht unterscheidbar**:
Epoche 2 erfuellt die Regel (R3-R5 besser), aber Epoche 1 hat R1 signifikant schlechter, das
schliesst "besser" nach der Regel aus. **D (frueh Suche) nicht unterscheidbar** (Epoche 1 R1, Epoche 2
R4/R5 schlechter, je nur eine der Runden 2-4).

Lesart (HERLEITUNG, nicht Teil der Regel): spaete Runden gewinnen durch MEHR Suchwert im Ziel
(B, D schlechter in R4/R5; C, E besser), fruehe Runden durch mehr Ausgang (C, D in R1 schlechter).
Der Gewinn zeigt sich vor allem in Epoche 2: Arm A wird von Epoche 1 nach 2 in R4/R5 schlechter
(0,1754 auf 0,1794, 0,1125 auf 0,1141), C und E nicht; der Suchwert daempft also offenbar die
Ueberanpassung des Wertkopfs in spaeten Runden. Der beste Einzelwert je Runde R3-R5 liegt bei C
Epoche 2 (0,2088 / 0,1741 / 0,1097). Naechster Schritt laut Regel: E (und als Grenzfall C) per
Arena gegen A; das ist NICHT gelaufen.

**Laufzeiten (neben CPU-Last des Koordinators, Engine-Build und Arenen; nicht als Planungsgroesse
verwenden):** je Lauf (2 Epochen, 3.609.480 Trainingszustaende, GPU, 6 Threads) 492-940 s Wanduhr,
Median 684 s (n = 10 Laeufe); Auswertung 20 Checkpoints 450 s (0,15 s je Val-Datei und
Checkpoint), Nachrechnung unter 1 s.

## par.4f Ast H: Huellen-Verschiebung im Blattwert fuer g1 (registriert 2026-12-01, VOR dem Lauf)

Nutzer 2026-12-01: *"plan die huellen-arena nach ast r ein. die huellenverschiebung dient
eigentlich schon zur kompensation des schwachen wdl kopfes in den ersten runden"*. Geprueft
(`net_mcts.rs` um 4702-4734, Spec `models/v35-b16_brierbest.spec.json`): der Blattwert der Suche ist
die WDL-Siegwahrscheinlichkeit plus Strafleisten-Korrektur (`MOSAIC_FLOOR_SHAPING_W` 0,3) plus
Huellen-Verschiebung `envelope_search_c` 1,0 mit Rundenprofil 1,0 / 0,92 / 0,67 / 0,33 / 0
(Huellenform 2, Projektion 1); Punkte-Koepfe gehen nicht ein (`score_utility_c` 0, Denial 0). Die
Verschiebung wurde fuer Tessas Wertkopf geeicht; ob sie dem Entity-Netz hilft, ist ungemessen. Das
Profil faellt mit der Runde, passend zur Begruendung (frueh schwacher Wertkopf, `PREREG_v35_window.md`
par.11d).

**Messung (nach Ast R, Diagnose):** g1 mit `envelope_search_c` 0 gegen g1 mit der Tessa-Spec (1,0),
sonst identische Spec, @400, gepaart, Blockgroesse 5, SPRT wie Tor 1, `--no-promote-winner`; die
sechs Standard-Kennzahlen, Spaltenauslastung besonders (g1 0,77 volle Spalten je Partie gegen g1+AB,
par.10.17), dazu das Huellenmass H. Lesart: verliert der Arm ohne Huelle, traegt die Krucke fuer g1
noch; ist er gleich oder besser, ist sie fuer das Entity-Netz entbehrlich (par.7b: aktive Knoepfe
minimieren). Faellt Ast R positiv aus, laeuft Ast H mit dem Ast-R-Profil auf beiden Seiten, weil
beide in Runde 1-2 wirken.

**Arm H2 Strafleisten-Korrektur (Nutzer 2026-12-01: *"selbes thema mit der strafleiste. ich will da
keinen handgecrafteten wert drinnen stehen haben. das soll das netz selber checken"*):** g1 mit
Strafleisten-Korrektur 0 gegen 0,3, sonst wie oben. Bau-Voraussetzung: `MOSAIC_FLOOR_SHAPING_W` ist
heute ein reiner Env-Knopf mit OnceLock (`net_mcts.rs` `floor_shaping_weight`, Default 0,3 laut
`knob_registry.rs`), wirkt also prozessweit auf BEIDE Arena-Seiten; fuer das A/B braucht er ein
optionales Spec-Feld je Seite (fehlt es, gilt der Env-Wert, bitgleich).

## par.4g Ast T: Knoepfe automatisch je Netz und Sims-Zahl (registriert 2026-12-01, nicht gebaut; ZURUECKGESTELLT)

**Zurueckgestellt (Nutzer 2026-12-01: *"lass ast t mal. der braucht ja dann ewig mit dem
feintunen. bringt evtl. erst was nach ein paar generationen"*):** kein Bau, bis einige Generationen
gelaufen sind; Wiedervorlage, wenn ein Knopf nach Ast H noch traegt und von Hand nicht mehr
sinnvoll zu setzen ist.

Nutzer 2026-12-01: *"ich haette gern so etwas wie einen autotune je netz und sim anzahl ... zum
schluss zaehlt der sieg (idealerweise mit vielen punkten und/oder hoher margin), die dreiecksform
sollte sich eigentlich von selbst daraus ergeben"*, dann *"ja mach mal weiter. dann brauchen wir
verlaessliche offline metriken"*.

Richtung: handgesetzte Zusatzterme im Blattwert (Huelle, Strafleiste) sind Ersatz fuer einen
schwachen fruehen Wertkopf; Endzustand ist Knopf 0, weil der Wertkopf die Form selbst lernt (lambda
je Runde par.4e, Generationen). Bis dahin stellt ein Black-Box-Verfahren (SPSA bzw. CLOP,
`RESEARCH_heuristic_methodology_external_2026-08-25.md`) wenige Zahlen je (Netz, Sims) direkt auf
Siege ein, Margin als Stichentscheid. Kandidaten: `envelope_search_c`, eine Staerke fuer Runde 1-2,
Strafleisten-Gewicht. Kosten (HERLEITUNG): bei rund 8,5 s je Partie und 10 Threads rund 420 Partien
je Stunde; Black-Box-Verfahren brauchen bei engen Gegnern Partien bis in die Zehntausende, also
Tage fuer 3-5 Zahlen. Deshalb vorher par.4h. Reihenfolge: nach Ast H (zeigt erst, ob die Knoepfe
fuer g1 etwas bewegen). Wird ein Knopf Generation fuer Generation gegen 0 getrieben, ist das
zugleich der Beleg fuer den Endzustand.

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

## par.4j Ast M: Wertkopf als Margin-Verteilung, P(Sieg) daraus als Suchwert (registriert 2026-12-01, nicht gebaut)

Nutzer 2026-12-01: *"margin ist wie sieg nur mit mehr daten"*, dann *"ja, trag ast m ein. dann haben
wir das beste aus beiden welten"*. Idee: das Vorzeichen der Margin ist der Sieg, ihre Hoehe ist
zusaetzliche Information je Partie; genau daran fehlt es dem Wertkopf (par.10.16, par.10.17).

**Vorgeschichte (gelesen 2026-12-01):** Margin als alleiniges Wertziel (tanh-Aera bis 2026-08)
ueberkonfident, Platt B 1,93, Arena zielinvariant; v35-b04 (`PREREG_v35_window.md` par.14) weiche
Margin `sigmoid(Margin/20)` ins Ziel gemischt: Tor gegen v34-b01 bestanden, aber kein Hebel ueber
b02 und schlechtester Val-Brier der Reihe; E2 (`PREREG_v34_window.md` par.10b) Margen-Schwellen nur
als ZUSATZausgaenge, Suche las weiter den alten Kopf: 395:405. HERLEITUNG zum Scheitern: in
Regressionsform ist der Mittelwert der Margin nicht P(Sieg), grosse Siege dominieren den Fehler.

**Neu an Ast M:** der Wertkopf sagt die VERTEILUNG der Endmargin ueber Bereiche voraus
(Kreuzentropie), die Suche liest als Blattwert P(Margin > 0) aus dieser Verteilung (Gleichstand nach
der Regel des Spiels zuordnen, vorher im Handbuch pruefen). Jede Partie lehrt die ganze Verteilung,
der Suchwert bleibt eine kalibrierte Siegwahrscheinlichkeit. Vorhanden: `train.py
--margin-thresholds` (E2-Bauform; pruefen, ob sie als Verteilung taugt oder ein Kopf mit Bereichen
neu noetig ist), fehlend: der Weg von diesem Ausgang zum Blattwert der Suche (K7-Namensleser in
`net.rs`).

**Margin-Utility und Gleichstand (Nutzer 2026-12-01):** *"1/(1+EXP(-0.5*x))-0,5 schaut recht
vernuenftig aus. positiv wenn du gewinnst, negativ wenn du verlierst. und gibt noch einen
merkbaren gradienten mit margin > 5 und < 10. beruecksichtigen musst ein moegliches tie in den
punkten. dann gewinnt der mit dem startspielerstein."* Gleichstand-Regel geprueft:
`docs/engine_manual.md:217-219`, `game.rs:736-753` (`determine_winner`: bei Punktgleichheit
`first_player_next_round`, weil `holds_first_player_marker` bei jeder Rundenwertung geloescht wird).
Werte u(x) = 1/(1+exp(-0,5 x)) - 0,5 (Steigung relativ zu x = 0): x = 1: 0,12 (94 %); 3: 0,32 (60 %);
5: 0,42 (28 %); 7: 0,47 (11 %); 10: 0,49 (2,6 %); 15: 0,50 (0,2 %). Gleichstand eingebaut ueber die
EFFEKTIVE Margin x_eff = Margin + 0,5 * t mit t = +1, wenn der Spieler einen Gleichstand gewinnen
wuerde (haelt den Startspielerstein nach Runde 5), sonst -1; weil die Punkte ganzzahlig sind, hat
x_eff immer das Vorzeichen des Siegs, ein Gleichstand ergibt u = +-0,06. Verwendung: (a) als
Zielgroesse von Ast M (die Verteilung wird ueber x_eff gelernt, dann ist P(Sieg) = P(x_eff > 0) ohne
Sonderfall, obwohl der Stein erst in Runde 5 vergeben wird); (b) als Form der Margin-Utility in Ast
S (par.4c) statt `atan((x - x0)/b)` mit b = 20 (deutlich steiler: u ist bei 10 Punkten praktisch
gesaettigt); (c) als Margin-Zielgroesse der Arena-Auswertung neben dem Sieg.
Klarstellung (Nutzer 2026-12-01: *"der sieg ist auch schon ab +1 punkt sicher. der faktor der zum
schluss nochmal das spiel drehen kann sind die wertungsplatten"*): fuer die ENDmargin zaehlt nur das
Vorzeichen; die Steigung von u ueber +1 hinaus ist ein Puffer fuer eine Margin VOR der Endwertung,
die die Wertungsplatten noch drehen koennen. In Ast M steckt dieser Puffer in der gelernten
Verteilung der Endmargin selbst (P(Sieg) = P(x_eff > 0)); u ist dort nur die Form, mit der ein
Margin-Anteil in der Suche (Ast S) eine noch offene Stellung bewertet.

**Nachmessung an den Spieler-Logs (2026-12-01, Koordinator; Nutzer: *"ob er genau richtig ist kannst
einfach ueber die spieler logs ansehen"*):** 740 Partien aus den vier Entity-Arenen mit Logs
(par.10.9 beide, par.10.17, par.10.18), Margin VOR der Endwertung = Endmargin (`scores_unclamped`)
minus Differenz der Endwertung (`plate_points_from_arena.evaluate`, Feld `platten`), Einheit Punkte
je Partie aus Sicht von Brett 0. Betrag der Endwertungs-Differenz: Median 6, P75 9, P90 14, P95 16,
Maximum 25. Die Endwertung dreht 83 von 740 Partien (11,2 Prozent). P(Fuehrender gewinnt) je
Vorsprung vor der Endwertung (Bins zu 3 Punkten, n): 0-2: 0,57 (72); 3-5: 0,76 (92); 6-8: 0,80
(90); 9-11: 0,91 (88); 12-14: 0,96 (73); 15-17: 0,985 (67); ab 18: 1,00 (241). Logistische
Anpassung P = 1/(1+exp(-k m)) per Maximum-Likelihood: **k = 0,245** (logL -202,8 gegen -250,7 bei
k = 0,5). Die vorgeschlagene Steigung 0,5 ist damit rund doppelt so steil wie gemessen: sie haelt
+5 fuer zu 92 Prozent sicher, gemessen sind es rund 76 Prozent. Einschraenkungen: gemessen am
spaetesten Punkt (nach dem Tiling in Runde 5); frueher im Spiel ist die Unsicherheit groesser, die
passende Steigung also noch flacher und rundenabhaengig. Die Kurve haengt an den Spielern (fast nur
g1-Paarungen, 40 Partien gegen Tessa). Gerade deshalb ist die gelernte Verteilung (Ast M) der
sauberere Weg; fuer eine feste Form in Ast S waere k um 0,25 (spaet) der gemessene Ausgangspunkt.

**Menschliche Partien (Nutzer: *"du sollst dir die menschlichen spieler logs ansehen"*):**
`static/log/game_*.log` und `static/log/elo/*.log`, Partien mit zwei Endwertungs-Zeilen
(`analyze_game_log.PATTERNS["FINAL_SCORE"]`), nach Dateiname entdoppelt: 48 Partien (38 gegen die
fruehere KI bis 2026-09-20, 10 gegen Tessa), Mensch auf Brett 0. Endwertungs-Differenz Mensch minus
KI: gegen die fruehere KI im Mittel +12,4, Betrag Median 14, P90 28, Maximum 31, gedreht 12 von 38;
gegen Tessa im Mittel +0,9, Betrag Median 7, P90 14, Maximum 14, gedreht 1 von 10. Vorsprung vor der
Endwertung haelt (alle 48): 1-5 Punkte 4 von 12, 6-10 8 von 12, 11-15 4 von 7, 16-20 3 von 3, ab 21
11 von 11. Lesart: wie weit die Wertungsplatten drehen, haengt am Gegner; ein plattenbewusster
Mensch holte gegen die fruehere KI im Mittel 12 Punkte in der Endwertung, und erst ab rund 16-20
Punkten Vorsprung war die Partie sicher. Die Steigung 0,5 (sicher ab rund 10) ist damit auch
gegenueber den menschlichen Partien zu steil; n ist klein (48).

**ENTSCHIEDEN (Nutzer 2026-12-01: *"gut, dann lernt das ast m. dann setz k auf die 0,25"*):** feste
Form u(x) = 1/(1+exp(-0,25 x_eff)) - 0,5 mit x_eff wie oben (Gleichstand ueber den
Startspielerstein, +-0,5). Gilt fuer die feste Margin-Utility (Ast S, par.4c) und die Margin-Groesse
der Arena-Auswertung. Ast M lernt die Unsicherheit durch die Wertungsplatten selbst (Verteilung der
Endmargin) und braucht k nicht.

**Option E[u] in Ast M (Nutzer 2026-12-01: *"nimm die E[u]-variante als option in ast m auf"*):**
statt P(x_eff > 0) liest die Suche als Blattwert den Erwartungswert E[u(x_eff)] = Summe ueber die
Bereiche b von p_b * u(x_b) aus der gelernten Verteilung (u die feste Form oben, x_b die Mitte des
Bereichs, Rueckskalierung auf [0,1] fuer die Suche: 0,5 + E[u]). Vereint Sieg (Vorzeichen) und
Puffer (Hoehe) in EINEM Wert, ohne Mischgewicht c und ohne die getrennten Punkte-Koepfe; fuer
k gegen unendlich wird daraus wieder P(Sieg). Messung erst, wenn Ast M mit P(x_eff > 0) steht:
dasselbe Netz, Blattwert E[u] gegen P(Sieg), gepaarte Arena.

**Uebernahmeregel Ast M (ENTSCHIEDEN, Nutzer 2026-12-01: *"wuerd ich generell gerne implementieren
solang es nicht deutlich schlechter spielt. wird ja besser ueber die generationen"*):** Ast M
(Margin-Verteilung, Blattwert E[u] bzw. P(x_eff > 0)) wird zum Standard der Linie, wenn die Arena
gegen das gleich trainierte WDL-Netz NICHT deutlich schlechter ist: uebernommen, ausser der gepoolte
Block-z der Siegquote ist <= -1,96 ODER die gepaarte Margin-KI (Block-Ebene) liegt ganz unter -3
Punkten je Partie. Bewusste Abweichung von der sonstigen Regel "nur ein Gewinn uebernimmt" (vgl.
par.4c): Begruendung des Nutzers ist die Generationen-Wette (mehr Information je Partie zahlt sich
ueber die Generationen aus), nicht ein Gewinn in Generation 1. Zwischen P(x_eff > 0) und E[u]
entscheidet dieselbe Arena-Paarung nach derselben Regel; bei Gleichstand E[u].

**Messung:** (1) offline auf dem g1-Fenster, Kaltstart nach g1-Rezept: Brier je Runde von P(Sieg)
aus der Verteilung gegen g1 (`checkpoint_val_eval.py`, Block `round_brier`, gegen den reinen
Ausgang, Tessa-Val-Satz), besonders R4-R5, wo g1 am weitesten hinter Tessa liegt; (2) Arena
Ast-M-Netz gegen g1 @400, gepaart, Blockgroesse 5, SPRT, sechs Kennzahlen. Wechselwirkung mit Ast S
(Margin-Anteil im Blatt) und mit der Glueckskorrektur (Margin-Schaetzung) benennen; Reihenfolge nach
Netz-Tiling S0 und nach dem Ergebnis von lambda je Runde (par.4e), weil beide dasselbe Wertziel
betreffen.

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

**Hintergrund 2D (nicht uebertragbar):** @100 war die Suche in Runde 1 schlechter als das Netz und
bis Runde 3 nicht besser, @400 ab Runde 2 klar voraus; daraufhin b02 komplett @400 (par.11d/12).

**Mit dazu (Fenster der zweiten Generation):** ob das Entity-Netz mehr Wertdaten braucht oder ob
der steigende Val-Brier von g1 eine Verteilungsverschiebung ist, trennt eine zusaetzliche Validierung
auf zurueckgehaltenen v34-b01-Dateien (`checkpoint_val_eval.py`); beide Val-Saetze schlechter =
Datenmangel (mehr Schwarm), nur der Tessa-Satz schlechter = Verschiebung (passender Lehrer, DAgger).

## par.7 Stufe 2: Generationen

Je Generation: Self-Play mit dem aktuellen Entity-Stand unter der Gumbel-Suche @400 und K6
(falls par.4 positiv), Training auf dem Fenster, dann:

- **Tor:** gepaart gegen die Vorgeneration @400 (wie Tor 1).
- **Fortschrittsmarke:** gepaart gegen Tessa @400, Blockgroesse 5, Kennzahl Siegquote und
  Margin in Punkten je Partie.
  **Gegner (Nutzer 2026-11-30): die ehrliche Live-Tessa** = `v35-b16_brierbest` mit ihrer Spec auf
  dem aktuellen Wheel (K2-Tor an, K8), nicht das eingefrorene Artefakt; beide Seiten unter denselben
  Sichtregeln. Das Artefakt bleibt fuer die Promotions-Kanten.
- **Tessa eingeholt:** Block-z gegen Tessa >= 0 bei mindestens 400 Partien.
- **Tessa geschlagen:** Block-z >= +1,96 bei mindestens 400 Partien; dann Promotion nach
  `/mosaic-champion-promotion`.
- **Keine Abbruchregel** (Nutzer 2026-11-30: *"die abbruchregel lass mal aussen vor"*).

Generationszahl bis Tessa ist die gesuchte Groesse; keine Schaetzung hier.

In jedem Messbericht: die sechs Standard-Kennzahlen (CLAUDE.md), `laufzeit`-Block im Artefakt.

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

## par.9 Offene Nutzer-Entscheide

1. Anker bei ROT (par.3): neues Leitersegment oder K2 fuer die Heuristik abschalten.
2. Paritaets-Fixture nach tract 0.23 neu setzen (par.5): **ENTSCHIEDEN, ja** (Nutzer 2026-11-30); Beleg beim Merge, dass die Abweichung allein von tract kommt.
3. Fenster der ersten Generation und der Folgegenerationen: wird vor Stufe 1 im Detail
   angesehen (Nutzer 2026-11-30: *"das fenster muessen wir uns noch im detail ansehen"*).
   Optionen bisher: nur der korrigierte Tessa-Korpus, oder zusaetzlich das v35-b09-Fenster
   (wie `entity-g1`).

## par.10 Ergebnis

### par.10.1 K1 gebaut (2026-11-30, nicht committet)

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
  muesste ein Record-Feld VOR der Erzeugung kommen.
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

### par.10.18 Ast R: Sims je Runde 50/150/700/700 (2026-12-01, Koordinator)

Bau: Commit `6bfe3d3c` (Spec-Feld `round_net_sims`, laut Commit ohne Feld bitgleich, Fixture und
Anker beide Modi gruen; Agentenangabe, der Agent brach danach am Nutzungslimit ab, die Auswertung
unten ist vom Koordinator). Spec `models/v35-b16_brierbest_round_sims_r1.spec.json`. Ein direkter
Beleg, dass Seite A je Runde die gesetzten Sims sucht, fehlt; indirekt: die Arena kostete 10,77 s
je Partie gegen 8,45 s bei g1+AB gegen g1 (par.10.17), die Spec wirkt also.

**Arena g1 R1-Profil gegen g1 gleichmaessig @400:** Tessa-Spec sonst beidseits, eigene Inferenz,
Blockgroesse 5, Seed 20261721, `evaluations/artifacts/paired_g1k_round_sims_r1_vs_uniform_s20261721.json`:
**76:84** (80 Paare, SPRT H0, LLR -3,22), McNemar p = 0,64; Punkte 44,01 gegen 46,99, **Margin
-2,98 je Partie** (Block-SE 1,46, 16 Bloecke, z rund -2,0); Strafpunkte 9,07 gegen 9,74; volle
Spalten 0,69 gegen 0,86, Spalten >= 4 2,15 gegen 2,33, lange Reihen 3,21 gegen 3,34, Huelle H 0,505
gegen 0,531 (`arena_columns_paired_g1k_round_sims_r1_vs_uniform_s20261721.json`, Spezialfelder mit
der korrigierten Sonde). Gepaart je Partie (`plate_points_from_arena.py`, KI ueber Paare):
Platzierungspunkte -2,83 [-4,93; -0,73], Spezialbonus -0,91 [-1,64; -0,18], Plattenpunkte -0,58
[-1,77; +0,60], darunter Eckplatten -2,28 [-3,73; -0,82] und Aeussere Felder -0,58 [-1,12; -0,05].
Laufzeit 1.723,6 s, 10 Threads.

**Verdikt: Arm R1 verliert.** Kein Siegunterschied nachweisbar, aber rund 3 Punkte je Partie
weniger, vor allem bei den Platzierungspunkten und der Struktur (Ecken, Spalten). HERLEITUNG: die
flache Suche in Runde 1-2 kostet die fruehe Brettstruktur (Plattenwahl, Platzierung), die spaeter
nicht mehr aufzuholen ist; die Tiefe in Runde 3-4 gleicht das nicht aus. Damit entfaellt die
Koppelung in par.4f (Ast H laeuft mit gleichmaessig @400). Ein mittleres Profil wurde nicht gemessen.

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
- **g1-Training gestartet** 2026-11-30 im Terminal (Rezept `models/entity_g1_k12.recipe.json`,
  Name `entity-g1k`, Seed 1): Cache-Schluessel 12336db4c86e bestaetigt, 3.609.480 Zustaende,
  Ladezeit 161 s.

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

### par.10.20 Arm R2: Sims je Knotenart (2026-12-01, Agent)

Bau: Commit `4bcb8e4a`. Spec-Feld je Seite `node_kind_net_sims` (Schluessel `main`, `rotation`,
`moon_order`, `stack_sub`, `slot_only`), wirksam im Drafting der Runden 1-4 ueber
`net_mcts.rs` `round_adjusted_base_sims` (also an denselben Einstiegen wie `round_net_sims`: Arena
und Referee, Self-Play, DAgger-Lehrer, Hybrid-Diagnose); Startsetzung = `main`, Runde 5 unveraendert.
Eine Spec mit `node_kind_net_sims` UND `round_net_sims` wird abgelehnt. Zuordnung in EINER Funktion
`net_mcts.rs` `node_kind_of` (Test je Knotenart; gemischte Listen wie {Stapel-Blick, Stapelslot}
bei Tor aus sind Hauptentscheid). Ohne Feld bitgleich: Lib-Suite 920 Tests gruen, Paritaets-Fixture
gruen ohne Neuerzeugung, Anker `hv4_anchor` Drift und Konservierung gruen.

**Abgleich der Zuordnung mit der Zaehlung in par.4d** (dieselben Regeln in Python auf
`valid_actions`; 20 Dateien `data/selfplay_g1k-dagger-tessa400_*` in sortierter Reihenfolge, 200
Partien; Grundmenge Records mit `label_source` teacher und mehr als einer legalen Aktion; Einheit
Entscheide je Partie und Seite): Hauptentscheid 9,63 / 9,75 / 9,73 / 9,69 (Tabelle 9,63 / 9,76 /
9,73 / 9,68), Rotation 2,00 je Runde (gleich), Mondreihenfolge 2,18 / 2,27 / 2,30 / 2,31 (gleich),
Stapel-Teilknoten 1,44 / 1,81 / 1,62 / 0,10 (Tabelle 1,43 / 1,81 / 1,61 / 0,10), nur Slotwahl 0 / 0 /
0 / 0,02. Abweichungen hoechstens 0,01, Rundung. **Befund dazu:** die 0,84 "nur Slotwahl" in R1
der Tabelle sind ausschliesslich Startsetzungs-Records (`is_start`); in der Engine laeuft die
Startsetzung ueber `search_start_placement` und bekommt `main` (565), nicht `slot_only` (400). Das
Budget der Vorhersage verschiebt sich dadurch um 0,84 x 165 = +139 Sims je Partie und Seite.

**Beleg, dass die Suche je Knotenart die gesetzten Sims faehrt:** thread-lokaler Zaehler der
Wurzel-Simulationen (`visit_candidate!` im Gumbel-Rumpf) und je Partie eine Logzeile `[node_sims]`
(Suchen, Budget, gelaufene Simulationen je Seite, Runde und Knotenart; nur, wenn eine Seite das Feld
setzt), Auswertung `tools/probes/node_sims_from_arena.py`, Artefakt
`evaluations/artifacts/node_sims_paired_g1k_node_sims_r2_vs_uniform_s20261731.json`. Grundmenge:
Arena-Suchen mit mehr als einer legalen Aktion (ohne Startsetzung), n = 230 Partien je Seite.
Gelaufene Simulationen / Budget = 1,0000 in JEDER Zelle beider Seiten; Seite A sucht Hauptentscheide
mit 565, Rotation 64, Mondreihenfolge 96, Stapel-Teilknoten 200, nur Slotwahl 400 (0,01 Suchen je
Partie), Runde 5 mit 400.

**Tatsaechliches Budget** (gelaufene Wurzel-Simulationen je Partie und Seite, Runde 1-4, ohne
Startsetzung): A 24.436, B 25.139, also **-2,8 Prozent** statt der vorhergesagten -0,1. Grund: die
Suchen-Zahl je Seite ist spielabhaengig; A trifft weniger Teilentscheide (Stapel-Teilknoten R1-4
5,22 gegen 6,28, Mondreihenfolge 8,91 gegen 9,48 je Partie), B rechnet jeden davon mit 400. Runde 5:
4.174 gegen 4.155. Mit der Startsetzung (+165 fuer A, sofern beide Seiten per Suche setzen) liegt A
bei rund -2,1 Prozent (HERLEITUNG). Innerhalb der 10-Prozent-Grenze aus par.4d.

**Arena g1 R2-Profil gegen g1 gleichmaessig @400:** beide `alphazero_entity-g1k_brierbest.onnx`,
Tessa-Spec sonst beidseits, eigene Inferenz, Blockgroesse 5, Seed 20261731,
`evaluations/artifacts/paired_g1k_node_sims_r2_vs_uniform_s20261731.json`: **114:116** (115 Paare,
SPRT H0, LLR -3,19), McNemar p = 1,00 (Sweeps 30:31, Splits 54). Punkte 44,73 gegen 44,39,
**Margin +0,34 je Partie** (Block-SE 1,44, 23 Bloecke a 10 Partien, z rund +0,2). Sechs Kennzahlen
(`arena_columns_paired_g1k_node_sims_r2_vs_uniform_s20261731.json`, `plate_points_from_arena.py`):
Reihen: lange Reihen 3,15 gegen 3,13; Spalten: volle 0,66 gegen 0,70, Spalten >= 4 2,23 gegen 2,22,
Huelle H 0,522 gegen 0,536; Strafleiste 10,33 gegen 10,56; Plattenpunkte gepaart +0,22 [-0,81;
+1,25], kein Kriterium mit KI ohne 0 (Eckplatten -0,43 [-1,48; +0,62], Vertikale Reihen -0,90
[-2,23; +0,44], Mehrfarbige Felder +1,24 [-0,28; +2,75], Spezialfelder +0,55 [-0,50; +1,61]);
Platzierungspunkte -0,70 [-2,28; +0,87]. Die Reihen-Zielverteilung (Fuellstaende je Musterreihe) ist
nicht erhoben, nur die langen Reihen. Laufzeit 2.396,4 s, 10 Threads, 10,42 s je Partie (R1: 10,77).

**Gegenueberstellung zu R1 (par.10.18):** R1 verlor rund 3 Punkte je Partie (Margin -2,98, Block-SE
1,46; Eckplatten -2,28, Platzierung -2,83), R2 verliert nichts (Margin +0,34, Block-SE 1,44; Ecken
und Platzierung ohne Befund). Die Umverteilung von den Teilknoten auf den Hauptentscheid (+41
Prozent Sims dort) bringt aber auch keinen messbaren Gewinn.

**Verdikt: Arm R2 ist neutral.** Kein Sieg- und kein Punkteunterschied nachweisbar (114:116, Margin
+0,34 +- 1,44); die Suche faehrt nachweislich die gesetzten Sims je Knotenart. HERLEITUNG: der
Schaden von R1 kam aus der flachen Suche der Hauptentscheide in R1-R2, nicht aus den Teilknoten;
Rotation mit 64 und Mondreihenfolge mit 96 Sims kosten nichts, mehr Tiefe am Hauptentscheid traegt
bei g1 aber nicht. Ein billigeres Profil (Teilknoten kuerzen, Hauptentscheid bei 400) waere damit
eine Kostenfrage, keine Staerkefrage; nicht gemessen.
