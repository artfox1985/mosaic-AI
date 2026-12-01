<!-- STATUS: OFFEN | Frage: Wie viele Generationen braucht das Entity-Netz unter der Gumbel-Suche @400, um Tessa @400 einzuholen, nachdem die bekannten Sicht- und Perspektivfehler und das blinde Ziehen korrigiert sind? | Beleg: g1 = Epoche 1, gegen die ehrliche Live-Tessa 9:31, Margin -11,7 je Partie (par.10.9). DAgger gebaut; mit nachgelagerten Lehrer-Labels 7,62 statt 14,65 s je Partie, Records bytegleich (par.10.15). Naechst: DAgger-Korpus, Vorstufe Sims (par.6b). lambda je Runde: frueh Ausgang (E) im Brier R3-R4 besser, Arena offen (par.4e). -->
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

**Messung:** nach Stufe 1, g1 unter der Gumbel-Suche @400 gegen g1 mit
`MOSAIC_SCORE_UTILITY_C` > 0 (Wert und Skala `MOSAIC_SCORE_UTILITY_B` vor dem Lauf hier festlegen,
Ausgangspunkt c = 0,2 aus der Vorgeschichte), gepaart, Blockgroesse 5, 2 Seeds, SPRT wie Tor 1.
Kein Neutraining. Entscheidungsmetrik: gepoolter Block-z der Siegquote; dazu die sechs
Standard-Kennzahlen (Spaltenauslastung besonders, weil dort die Vorgeschichte verlor). Regel: nur
ein Siegquoten-Gewinn (Block-z >= +1,96) uebernimmt den Knopf; mehr Margin allein nicht.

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
