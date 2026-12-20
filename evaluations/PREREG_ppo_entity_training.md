<!-- STATUS: UEBERHOLT | Frage: Schlaegt ein mit Tessa angelerntes und per PPO weitertrainiertes Entity-Netz OHNE Suche Tessa @400? | Beleg: Projekt am 2026-11-28 beendet (Nutzer), P3 nie bestanden: bester Stand K2 u3874 gegen Tessa 32:68 Partien, -7,8 Punkte je Partie (par.9.13); Tessa bleibt Champion (par.10). -->

# Vorregistrierung: PPO fuer die Entity-Linie, nach der ersten Generation

**Angelegt 2026-11-22, VOR jedem Bau und jeder Messung.** Nutzer 2026-11-22 auf die Frage, wie das
Entity-Netz trainiert wird: *"Training dann via ppo?"*, dann *"Mach ppo als eigenes prereg"* und
*"Ppo wird erst nach der ersten Generation relevant schaetz ich. Sprich mit Tessa anlernen und
dann mit ppo weiter"*.

## par.1 WARUM

**Leitidee der Linie (Nutzer 2026-11-22):** *"das war die gesamte idee hinter der neuen
architektur, suche raus, gpu lastig fahren, tiling im netz beruecksichtigen."* Daraus folgt fuer
die Bewertung: der Inferenzpreis unter tract ist kein Tor dieser Linie, und auch der Pruefstein
P3 misst das Netz OHNE Suche (par.5, umgestellt 2026-11-24).

Drei Befunde aus derselben Sitzung zeigen in diese Richtung (alle in den genannten Preregs, dort
mit n, Grundmenge und Einheit):

1. **Die Suche in einer einzelnen gezogenen Welt ist instabil.** Tessa mit 5.000 Sims waehlt bei
   anderem Seed in 25 % der Drafting-Zustaende einen anderen Zug
   (`PREREG_deep_search_disagreement_precheck.md` par.8). Eine Policy, die direkt aus der
   Beobachtung des Spielers entscheidet, braucht keine gezogene Welt.
2. **Das Tiling wird nie gelernt.** Tiling-Records tragen Policy-Gewicht 0, der Loeser
   entscheidet, Runde 1 nach reinen Punkten (`PREREG_entity_attention_architecture.md` par.5b).
   Die Tiling-Zuege stehen aber schon im Aktionsraum (IDs 274-327, 395-400, 1; ebenda). Eine
   stochastische Policy erkundet sie von selbst und lernt am Partieausgang, ob sich eine
   Investition in Runde 1-3 auszahlt.
3. **Die GPU ist ausserhalb des Trainings leer.** Die Suche fragt das Netz mit Batch 1-2; der Weg
   "dieselbe Suche, Netz auf der GPU" ist gemessen und geschlossen
   (`PREREG_gpu_inference_path.md`, Kopf). Ohne Suche braucht ein Zug genau einen Netzaufruf,
   und viele Partien lassen sich zu grossen Batches buendeln.

**Herleitung, nicht gemessen:** eine Partie ohne Suche kostet grob ein Vierhundertstel der
Netzaufrufe einer Partie mit 400 Sims. Damit wird ein Volumen von Millionen Partien denkbar.

**Gegenargumente, ausdruecklich:**

- Ein Ausgang fuer rund 200 Entscheidungen ist ein verrauschtes Signal; PPO braucht eine gute
  Value-Baseline. Das Uebergangsglueck ist dabei klein (`PREREG_luck_adjusted_value_targets.md`
  par.8), die Streuung kommt aus dem Spiel selbst.
- Self-Play mit PPO kann im Kreis laufen; es braucht einen Gegnerpool.
- Ein Netz ohne Suche wird Tessa mit 400 Sims anfangs kaum schlagen. Der Pruefstein ist trotzdem
  genau dieser Vergleich (par.5/par.6): die Linie soll Tessa ohne Suche abloesen. (Bis 2026-11-24
  stand hier "als Prior und Value IN der Suche"; das widersprach der Leitidee oben und ist
  umgestellt, siehe par.5.)
- Volumen ist seit v33 kein Hebel mehr (Memory "Corpus dose", hier nicht nachgelesen). Das galt
  fuer mehr Self-Play derselben Art; PPO aendert die Art des Signals, nicht nur die Menge.

## par.2 VORAUSSETZUNG: die erste Generation, mit Tessa angelernt

PPO startet NICHT aus Zufallsgewichten. Startpunkt ist das Entity-Netz der ersten Generation:
ueberwacht trainiert auf einem Korpus aus Tessas Welt, also Suchzielen (Policy) und
Partieausgaengen (Value). Zwei Quellen sind moeglich, Entscheid vor dem Bau:

- (a) das bestehende Fenster `data/window_v35_b09.txt` (1.600 Dateien, laut Kommentar Generator
  v34-b01 @400; Tessas eigenes Trainingsfenster, vollstaendig vorhanden,
  `PREREG_entity_attention_architecture.md` par.8 Frage 3);
- (b) ein frischer Korpus mit Tessa selbst als Erzeuger (Modell und Spec unveraendert).

Das ist Stufe 1 der Architektur-Prereg (dort von Grund auf, Architektur gegen Architektur). Fuer
PPO zaehlt der beste `fs_entity`-Stand daraus oder ein gezielt destilliertes Netz; das legt die
Architektur-Prereg fest, nicht diese.

**Technische Voraussetzung:** tract 0.23 in der Engine (`PREREG_entity_attention_architecture.md`
par.7b), sonst ist das Entity-Netz in der Suche zu teuer. Seit der Umstellung von P3 (par.5,
2026-11-24) laeuft das PPO-Netz in keiner Pruefung dieser Prereg mehr in der Suche; die
Voraussetzung betrifft nur noch Tessas Seite, die unveraendert bleibt.

### par.2a Erste Generation: so gebaut (2026-11-23, Nutzer-Freigabe "du kannst das training schon beginnen")

Quelle (a) UND (b): Fenster `data/window_entity_gen1.txt` = `window_v35_b09` (1.600 Dateien,
Generator v34-b01 @400) plus der Tessa-Korpus (400 Dateien `selfplay_v35-b16-policy-s400_*`,
4.000 Partien @400). Alle 2.000 Dateien sind Policy-Traeger
(`data/policy_carrier_manifest_entity_gen1.json` = Manifest `v35_b16` vereinigt mit den 400
Tessa-Dateien). Warmstart vom Stufe-2-Sieger `entity-s1-fs_entity-seed5_best`
(`PREREG_entity_attention_architecture.md` par.11); sonst Tessas Trainingsrezept (lr 5e-5,
cosine, 12 Epochen, nortv lambda 0,7, WDL, Brier-Auswahl, gleiche Env, gleicher Val-Pool
v34-b01). Rezept `models/entity_gen1_train.recipe.json`, Name `entity-g1`, Seed 1. Monolith
`data/.cache_9aefa77e09bb.h5` ueber den Trainingsanteil (1.850 Dateien, Val 150; Schluessel aus
`tools/window_train_split.py`, Methode an Stufe 1 gegengeprueft: dort reproduziert sie
`58500785fe54`). Kette `tools/chains/entity_gen1_train.ps1` (startet erst nach der
Diagnose-Arena, Blockbau ist CPU-Volllast).

Begruendung der Wahl (Vorschlag des Koordinators, vom Nutzer nicht einzeln entschieden): Warmstart
statt kalt, weil Stufe 2 genau diesen Stand als Basis bestaetigt hat; altes Fenster plus Tessa
statt Tessa allein, weil 400 Dateien allein fuer 12 Epochen klein sind (Ueberanpassung,
`[UNGEPRUEFT]`) und das Fenster dieselbe Welt ist (Tessa wurde darauf trainiert). Der Val-Pool
bleibt v34-b01, damit die Val-Zahlen mit Stufe 1 vergleichbar bleiben; die Val-Menge ist
trotzdem nicht identisch (150 statt 120 Dateien, anderer Split), der Vergleich ist darum nur
Richtung. Abnahme als PPO-Startnetz: Lernkurve und Val-Metriken im Manifest, danach Diagnose
gegen Tessa im Format von `PREREG_entity_attention_architecture.md` par.10 (Vorschlag, Nutzer-
Entscheid offen).

**Lauf (2026-11-23, Manifest `models/manifest_train_entity-g1_20261123_012142.json`):** 12
Epochen, 3.573.885 Zustaende, Wanduhr 3.844,9 s, 6 Threads, cuda. Policy-Val-Verlust 1,2646
(Ep. 1) / 1,2586 (Ep. 3, Minimum) / 1,2834 (Ep. 12); Value-Brier Val 0,1943 (Ep. 1, Minimum) /
0,2031 (Ep. 12); Trainings-Policy-Verlust faellt durchgehend 2,006 -> 1,700. Ueberlappung:
1.600 der 2.001 Fensterdateien standen schon im Stufe-1-Fenster `window_v35_b09` (dort 12
Epochen). Zwei Lesarten, noch nicht getrennt: (i) zu viele Epochen auf bekanntem Material,
(ii) Verschiebung zur Tessa-Verteilung, die auf dem v34-Val-Pool als Verschlechterung
erscheint. Trennung: gepaarte Partie ohne Suche, `_brierbest` gegen Epoche 12.

**Trennung gemessen (2026-11-23, `tools/ppo/nosearch_match.py`):** je 1.000 Paare (2.000 Partien,
Grundmenge Partien ohne Suche, argmax, Sitztausch je Seed, Seed 20265401, Blockgroesse 5, 200
Bloecke), Artefakte `evaluations/artifacts/nosearch_*.json`, je rund 54 s Wanduhr:

| A gegen B | Siege A | Block-z | Margin A (Block-SE) |
| --- | --- | --- | --- |
| `entity-g1_brierbest` gegen `entity-g1` (Ep. 12) | 891:1.109 | -4,88 | -2,67 (0,45) |
| `entity-g1_best` gegen `entity-g1` (Ep. 12) | 965:1.035 | -1,55 | -1,20 (0,46) |
| `entity-g1_brierbest` gegen `entity-s1-fs_entity-seed5_best` (Startnetz) | 946:1.054 | -2,49 | -0,90 (0,48) |

Lesart (i) ist damit fuer das Spiel OHNE Suche widerlegt: Epoche 12 spielt klar besser als der
Brier-Stand, und der Brier-Stand sogar schlechter als sein eigenes Startnetz. Der steigende
Val-Verlust auf dem v34-Pool zeigt hier keine schlechtere Policy an. Grenzen: ohne Suche spielt
nur der Policy-Kopf, ueber den Value-Kopf (Brier) sagt das nichts; Tiling ungelernt (Policy-
Gewicht 0) auf beiden Seiten; ein Seed. Folge: PPO-Startnetz ist `entity-g1` (Epoche 12), nicht
`_brierbest`; die Brier-Auswahl passt nicht zur suchfreien Linie.

### par.2b Fenster der Entity-Linie: Nutzer-Vorgabe (2026-11-23)

Nutzer: *"das window kommt mir sehr kompliziert vor. das werden wir fuer die entity deutlich
vereinfachen. ausfluege und weg c inkl. der temperatur find ich gut um etwas varianz
reinzubringen."*

- Das Fenster der Entity-Linie wird gegenueber der Tessa-Linie (Klassen, Gewichte,
  Traeger-Manifeste, `docs/window_generation.svg`) deutlich vereinfacht. Konkrete Bauform:
  offen, Vorschlag folgt vor der naechsten Erzeugung.
- Behalten werden als Varianzquellen: Ausfluege (`MOSAIC_EXCURSION_*`, `self_play.rs` ab
  4729), Weg C (`MOSAIC_DEVIATE_PROB`/`_CANDIDATES`, `self_play.rs` 4412-4487) und die
  Temperatur der Erzeugungs-Zugwahl. Welcher Temperatur-Knopf genau gemeint ist
  (Besuchs-Sampling bis `MOSAIC_TAU_ARGMAX_FROM_MOVE`, `EXCURSION_TAU_ARGMAX_FROM_MOVE` im
  Ausflug), ist `[NICHT GEKLAERT]`, beim Vorschlag mit dem Nutzer festzulegen.
- Bezug zu PPO: in den PPO-Stufen (par.5) sampelt die Policy selbst; diese Varianzquellen
  betreffen die ueberwachten Generationen und das Material, aus dem Startnetze lernen.

## par.3 BAUSTEINE (Bestand geprueft 2026-11-22, Bedarf als Plan)

**Vorhanden:**

- Aktionsraum mit 414 IDs inklusive Tiling (`engine/src/features.rs:2142-2174`).
- `PyGame` (`engine/src/py.rs`): eine Partie je Objekt, ein Python-Aufruf je Zug
  (`apply_stone`, `apply_tiling`, `apply_dome`, `ai_step_net_json` ...). Gebaut fuer GUI und
  Werkzeuge; fuer tausende parallele Partien zu langsam (Herleitung, nicht gemessen).
- Trainings-Pipeline fuer Policy, Value und Hilfskoepfe (`train.py`, `engine/py/corpus_dataset.py`).

**Zu bauen (P0):**

1. **Gebuendelte Umgebung in Rust:** N Partien in einem Objekt; `reset(seeds)`, `observe()`
   liefert Tokens, Flachvektor und Legalitaetsmaske je Partie als Arrays, `step(action_ids)`
   wendet je Partie eine Aktion an und liefert Belohnung und Ende. Alle Phasen laufen ueber
   Aktions-IDs, auch Tiling, Startplatzierung und Kuppelstapel. Die Beobachtung traegt nur, was
   der Spieler am Zug rechtmaessig weiss (CLAUDE.md "Symmetrische Defekte", Liste in
   `docs/architecture_reference.md`); jede Mischung verdeckter Bestaende wird dort eingetragen.
2. **PPO-Schleife in Python auf der GPU:** Rollouts ueber die gebuendelte Umgebung, Netzaufrufe
   gebuendelt auf der GPU (PyTorch, kein tract), GAE mit der Value-Baseline des Entity-Netzes,
   Clip-Ziel, Entropie-Term.
3. **KL-Anker zur ersten Generation:** ein KL-Term zur Policy des Startnetzes, damit PPO nicht
   in den ersten Updates zerfaellt, was es aus Tessas Welt gelernt hat. Gewicht abnehmend, Plan
   vor dem Lauf.
4. **Gegnerpool:** fruehere PPO-Staende plus das Startnetz; Tessa MIT Suche nur als fester
   Massstab in der Bewertung, nicht als Trainingsgegner (zu teuer je Zug).

## par.4 WAS GELERNT WERDEN SOLL, UND WAS NICHT

- **Drafting und Tiling** ueber die Policy, beide mit Policy-Gewicht > 0. Damit wird Seitenarm T
  (`PREREG_entity_attention_architecture.md` par.5b) ohne eigenen Erkundungsknopf beruehrt;
  ob PPO tatsaechlich Investitions-Tilings findet, misst par.5 P1 eigens.
- **Belohnung:** Sieg/Unentschieden/Niederlage am Partieende (WDL wie der Value-Kopf). Eine
  Margen-Belohnung nur als eigener Arm, nicht im Basislauf (Punkte waren als Leaf-Blend
  staerkeneutral, laut `engine/src/self_play.rs` Kommentar zu `tiling_punkte_weight`).
- **Nicht im Basislauf:** Suche waehrend des PPO-Trainings, neue Koepfe (Nutzer-Regel), Margen-
  oder Hilfsbelohnungen.

## par.5 STUFEN

- **P0 Bau und Durchsatz:** gebuendelte Umgebung, PPO-Schleife, KL-Anker. Abnahme: (a) dieselben
  Seeds und Aktionen ergeben in der gebuendelten Umgebung und in `PyGame` dieselben Zustaende
  (Paritaet Zug fuer Zug an 100 Partien); (b) Legalitaetsmaske gleich `valid_actions` der
  Engine; (c) Durchsatz in Partien je Stunde gemessen, ins Artefakt.
- **P1 Kurzer Lauf, Lernkurve:** PPO ab der ersten Generation, feste Zahl Partien (nach P0 aus dem
  Durchsatz festgelegt). Gemessen alle K Updates: Siegquote gegen das eingefrorene Startnetz
  (beide ohne Suche, gepaart, Blockgroesse 5), die sechs Standard-Kennzahlen, und eigens der
  Anteil der Tiling-Entscheide, bei denen PPO NICHT den Loeser-Zug waehlt, plus deren Punkte in
  Runde 4-5 gegen die Loeser-Partien.
  **Varianzquellen in P1 (Nutzer-Entscheid 2026-11-23, "passt, so machen wir das in P1"):**
  nur die in P0 gebauten: Sampling aus der Policy (`--temperature`, Default 1,0; KORRIGIERT
  2026-11-23: `ppo_train.py` rechnet Sampling, Update und KL-Anker mit DERSELBEN Temperatur,
  Zeilen 296/378/388, ein Wert unter 1 ist also konsistent und optimiert die geschaerfte
  Policy; Wert fuer P1 offen, Messung je Phase geplant), Entropie-Bonus
  (`--entropy-coef`), Gegnerpool, Spielzufall. Mitgeschrieben wird die Policy-Entropie je
  Update. Faellt sie zu frueh zusammen, ist der ERSTE Zusatz Start aus Korpus-Stellungen
  (Ausflug-Analogon, `seed_positions_path`; ab dort spielt nur die Policy, PPO-sauber); erst
  danach eine erzwungene Abweichung je Partie (Weg-C-Analogon), deren erzwungener Zug NICHT in
  den Policy-Gradienten geht. Beide Zusaetze sind nicht gebaut.
- **P1 erster Lauf, vorregistriert 2026-11-24 VOR dem Start** (Nutzer: "passt, P1 heute nacht
  starten"):
  - Startnetz `models/alphazero_entity-g1-pv.pth` (= `entity-g1` Epoche 12 mit
    null-initialisiertem pending-stage-Block, par.8a 1c/1d; Flachbreite 1790), Umgebung BatchEnv mit allen Fixes
    aus par.8a (Tiling-/Stapel-IDs, Stufe "stop", Masken-Fix, bekannte Platten, Chip-Wahl).
  - `ppo_train.py`: `--n-envs 256` Partien je Update, `--temperature-other 0.4
    --temperature-tiling 1.0`, sonst Defaults (lr 2e-5, 4 PPO-Epochen, Minibatch 2048, Clip 0,2,
    gamma 1,0, gae_lambda 0,95, Entropie 0,01, KL-Anker linear 0,1 -> 0 ueber 50 Updates,
    Selbstspiel-Anteil 0,5, Pool 8 + Startnetz, Schnappschuss alle 10 Updates). Runde 5 spielt
    die Policy (keine Suche, Leitidee). Updates: so viele, wie in rund 1,5 h Wanduhr passen.
    **Nachtrag VOR dem Lauf (2026-11-24):** Zeit-Probelauf 3 Updates zu 256 Partien: 19,2 / 16,7 /
    18,2 s je Update (`evaluations/artifacts/ppo_p1_timeprobe`, Breite 1790) -> `--updates 300`
    (rund 77.000 Partien). Der Probelauf zeigte ausserdem: Pool-Gegner spielen mit
    `--opponent-temperature` Default 1,0, die lernende Seite mit 0,4 im Drafting; die Startnetz-
    Partien gingen schon in Update 0 89:40 fuer die lernende Seite aus (Gegner durch Wuerfeln mit
    T 1 geschwaecht, par.8a Punkt 3). Darum `--opponent-temperature 0.4`. Die Messung
    (`nosearch_match`, argmax) ist davon unabhaengig.
  - **Messung:** nach dem Lauf jeder 50. Schnappschuss gegen das Startnetz mit
    `tools/ppo/nosearch_match.py`, argmax, 1.000 Paare (2.000 Partien), Blockgroesse 5, Seed
    20265401. Mitgeschrieben je Update (Manifest): Entropie, KL zum Anker, Punkte/Margin der
    lernenden Seite, Tiling-Entscheide, Histogramm gezogener Platten.
  - **Leseregel:** die Kurve STEIGT, wenn zwei aufeinanderfolgende gemessene Schnappschuesse
    gegen das Startnetz einen Block-z > +2,0 haben (gepoolt ueber 200 Bloecke). FLACH, wenn kein
    Schnappschuss ueber +2,0 liegt. FAELLT, wenn der letzte unter -2,0 liegt. P2 nur bei STEIGT.
  - **Standard-Kennzahlen:** Punkte und Margin aus `nosearch_match`; Reihen-, Spalten-,
    Strafleisten- und Plattenpunkte liefert BatchEnv heute nicht (keine Partie-Logs) -- Fehlen
    hier begruendet, Ergaenzung ist ein Baupunkt vor P2. Ebenso die Tiling-Abweichung vom Loeser
    (braucht ein Vergleichswerkzeug).
- **P1 zweiter Lauf, vorregistriert 2026-11-24 VOR dem Start** (Nachtplan, vom Nutzer am
  2026-11-24 abgesegnet: "falls Zeit, zweiter P1-Lauf mit anderer Partienzahl je Update"; Reihe
  "Partien je Update", par.8a Punkt 7):
  - Alles wie Lauf 1, ausser: `--n-envs 512 --updates 150` (gleiche Gesamtzahl 76.800 Partien),
    und jede in Updates gezaehlte Frist halbiert, damit sie in PARTIEN gleich bleibt:
    `--kl-decay-updates 25 --pool-snapshot-every 5 --checkpoint-every 5`. Gleich bleiben lr,
    Minibatch 2048 und 4 PPO-Epochen; damit geht jede Entscheidung in beiden Laeufen gleich oft
    in den Gradienten, verschieden ist nur, wie viele Partien eine Policy-Iteration sieht und wie
    viele Iterationen es gibt (300 gegen 150). Skript `tools/chains/ppo_p1_run2.ps1`.
  - **Messung:** jeder 25. Schnappschuss (u00024 ... u00149, also nach denselben Partienzahlen
    wie Lauf 1 u00049 ... u00299) gegen das Startnetz, sonst wie Lauf 1 (argmax, 1.000 Paare,
    Blockgroesse 5, Seed 20265401). Dazu der Endstand beider Laeufe direkt gegeneinander
    (`ppo_p1_run2/ppo_u00149` gegen `ppo_p1_run1/ppo_u00299`, gleiche Einstellungen).
  - **Leseregel:** Lauf 2 ist BESSER bzw. SCHLECHTER als Lauf 1, wenn der direkte Vergleich der
    Endstaende |Block-z| > 2,0 hat; sonst GLEICH, und Lauf 1 (256) bleibt das Rezept, weil es
    bei gleicher Partienzahl doppelt so viele Schnappschuesse fuer den Pool liefert. Die Kurven
    gegen das Startnetz sind Beschreibung, kein Tor (Lauf 1 liegt dort bei z > +30).
- **P2 Langer Lauf:** nur wenn P1 eine steigende Kurve zeigt.
  **Rezept-Entscheid (Nutzer 2026-11-24, "512, schneller"):** P2 laeuft mit 512 Partien je Update
  und den in Partien gleich gehaltenen Fristen von Lauf 2 (`--kl-decay-updates 25
  --pool-snapshot-every 5 --checkpoint-every 5`), weil Lauf 2 bei gleicher Staerke (par.9.3) 22 %
  weniger Wanduhr brauchte. Vor dem Start offen: Laenge, Messpunkte und die Baupunkte aus P1
  (Partie-Logs fuer die Standard-Kennzahlen, Tiling-Abweichung vom Loeser).
  **Baupunkte gebaut (2026-11-24, Nutzer "Ja, bauen"):** `BatchEnv.game_log`, `floor_penalties`,
  `solver_tiling_ids` (netzloser Loeser wie die Heuristik-Pfade); `nosearch_match.py --log-games
  --tiling-a/--tiling-b solver` mit Zaehlung der Loeser-Uebereinstimmung je Runde;
  `tools/ppo/nosearch_standard_metrics.py` (sechs Kennzahlen je Modell, Gegenprobe Spalten/Zeilen
  gegen die Endwertung). **Abnahme, festgelegt VOR dem Lauf:** am Endstand von Lauf 1
  (`ppo_u00299`), je 1.000 Paare, argmax, Blockgroesse 5, Seed 20265401: (i) gegen das Startnetz
  mit Logs (Kennzahlen, Uebereinstimmung); (ii) dasselbe Netz mit eigenem Tiling gegen sich selbst
  mit Loeser-Tiling (`--tiling-b solver`), Drafting beidseitig gleich. Leseregel fuer (ii) nach
  par.6 (Tiling-Befund): eigene Tiling-Punkte Runde 4-5 minus Loeser-Seite, 95-%-Intervall auf
  Block-Ebene ueber 0 = Befund fuer das gelernte Tiling; unter 0 = der Loeser tiled besser.
- **P2 vorregistriert 2026-11-24 VOR dem Start** (Nutzer: "passt. dann leg jetzt los"):
  - Fortsetzung von P1 Lauf 2 ab `ppo_p1_run2/ppo_u00149.pth` (Gewichte, Optimizer, Pool;
    `ppo_train.py --resume`), Ordner `evaluations/artifacts/ppo_p2`, Rezept wie Lauf 2 (512 Partien
    je Update, `--kl-decay-updates 25 --pool-snapshot-every 5`, Ankergewicht dort schon 0), bis
    Update 949 = 800 weitere Updates, 409.600 Partien (insgesamt 486.400). Checkpoints alle 25
    Updates. Wanduhr hochgerechnet aus Lauf 2 (32,4 s je Update) rund 7,2 h, nicht gemessen.
    Skript `tools/chains/ppo_p2.ps1`.
  - **Messpunkte:** u00249, u00349, ..., u00949 (alle 100 Updates = 51.200 Partien, 8 Staende).
    Je Stand drei Matches mit `nosearch_match.py`, argmax, 1.000 Paare, Blockgroesse 5, Seed
    20265401: (1) gegen den P1-Endstand `ppo_p1_run1/ppo_u00299` (Hauptmassstab), (2) gegen den
    vorigen Messpunkt (u00249 gegen `ppo_p1_run2/ppo_u00149`), (3) gegen das Startnetz. An u00549
    und u00949 zusaetzlich mit `--log-games` die sechs Standard-Kennzahlen
    (`nosearch_standard_metrics.py`) und der Loeser-Vergleich (eigenes Tiling gegen
    `--tiling-b solver`, wie par.9.4 (ii)).
  - **Leseregel:** STEIGT, wenn zwei aufeinanderfolgende Staende gegen den P1-Endstand Block-z >
    +2,0 haben. PLATEAU, wenn zwei aufeinanderfolgende Vergleiche "gegen den vorigen Stand" |z|
    < 2,0 haben (dann bringt laengeres Training in dieser Form nichts). FAELLT, wenn der letzte Stand
    gegen den P1-Endstand unter -2,0 liegt. Entropie-Waechter: faellt die Entropie je Update unter
    0,30, ist der erste Zusatz aus par.5 (Start aus Korpus-Stellungen) faellig. Danach P3 mit dem
    staerksten Stand.
- **P3 Ohne Suche gegen Tessa (umgestellt 2026-11-24, Nutzer: "Schreib es entsprechend um"):**
  der staerkste PPO-Stand (nach par.9.5 `ppo_p2/ppo_u00949.pth`) spielt OHNE Suche, argmax, ein
  Netzaufruf je Entscheidung, Drafting UND Tiling aus der Policy, gegen Tessa
  (`models/alphazero_v35-b16_brierbest.onnx`, Spec `models/v35-b16_brierbest.spec.json`) mit 400
  Sims, unveraendert wie im Champion-Betrieb. Gepaart mit Seitentausch, Blockgroesse 5.
  - Zuerst die Diagnose im Format von `PREREG_entity_attention_architecture.md` par.10: SPRT p0 0,5
    / p1 0,65, alpha = beta = 0,05, Deckel 200 Paare je Seed, zwei frische Arena-Seeds (vor dem Lauf
    gegrept), dazu die sechs Standard-Kennzahlen. Stoppt sie an der oberen Schranke oder bleibt sie
    offen, folgt die volle Arena (1.000 Paare) fuer das GO nach par.6.
  - **Baupunkt vor P3:** eine Arena, die eine netzgefuehrte Seite ohne Suche gegen eine
    MCTS-Seite mit Tessas Spec spielen laesst. Ob es dafuer im Baum schon einen Pfad gibt, ist
    `[UNGEPRUEFT]` (2026-11-24 nur ein kurzer Grep ohne Fund); vor dem Bau gezielt suchen. Abnahme:
    die netzgefuehrte Seite waehlt Zug fuer Zug dasselbe wie `nosearch_match.py` auf denselben
    Zustaenden (argmax-Paritaet), Tessas Seite bleibt byte-gleich zu ihrem Arena-Pfad.
  - **Gebaut 2026-11-24** (Suche zuerst: kein Pfad im Baum; `unified_game_loop` kennt nur
    Drafting-Agenten, Tiling, Startsetzung und Stapelzug loest er fuer jede Seite selbst,
    self_play.rs:5268-5276/6205-6213/6573-6599/6776-6815). Bauform: Tessas Seite IN BatchEnv
    (`TessaSide`, `GameSlot::tessa_decide`, `BatchEnv.load_tessa`/`tessa_step`,
    `reset_games(tessa_seats=..)`), jede Entscheidung ueber dieselben Funktionen wie der
    Arena-Zweig und direkt angewandt (keine Uebersetzung in Umgebungs-IDs, Tessas Stapelzug
    bleibt ein Stueck). Die PPO-Seite laeuft unveraendert ueber `nosearch_match.py` (dieselbe
    `choose`-Funktion, argmax-Paritaet damit per Konstruktion). Neu dort `--b-tessa`, `--b-spec`,
    `--b-sims`, `--b-c-puct` und `--sprt` (Schranken und LLR aus `tools/paired_gating.py`, je
    Block in Seed-Reihenfolge).
  - **Abnahme:** Rust-Test `tessa_on_both_seats_reproduces_net_vs_net_arena`: Tessa auf BEIDEN
    Sitzen ueber `tessa_decide` gegen `run_net_vs_net_arena` mit demselben Netz, 4 Partien (2 mit
    Env-Defaults, 2 mit der Champion-Spec, Startsuche an), 8 Sims: Endstand, Sieger und das
    ganze Partie-Log Zeile fuer Zeile gleich. In der gemischten Partie zaehlt Tessas Suchstrom
    nur ihre eigenen Entscheidungen (die Schleife zaehlt alle Halbzuege beider Seiten): anderer
    Zufallsstrom, derselbe Code-Weg. Rust-Suite 888 gruen, Anker-Drift gegen `hv4_anchor` GRUEN
    (1.763 Schritte, `anchor_v2_drift_live_wheel_20261124_tessaside.json`).
  - **Zwei Proben, KEINE Messungen** (je 10 Paare, Nutzer: "nur damit wir wissen wo wir uns
    bewegen"; Artefakte nur im Scratchpad): (a) u00949 OHNE Suche gegen Tessa @400 ueber das neue
    Werkzeug: 3:17, Punkte 52,2 gegen 72,8 (Strafpunkte 13,7 gegen 6,2), 156 s fuer 20 Partien
    bei 20 Umgebungen. (b) u00949 als Prior/Value in MCTS @400 (`paired_gating.py`, beide Seiten
    Tessas Spec, ONNX-Export `models/alphazero_ppo-p2-u949.onnx`) gegen Tessa @400: 6:14, Punkte
    54,2 gegen 60,2, 26,0 s je Partie bei 10 Threads. Zu (b): dort tiled jede Seite mit Loeser
    plus Value-Stichentscheid, das gelernte Tiling wirkt also nicht, und die Stapelplatten-Priors
    liest die Suche an IDs, die PPO nie trainiert hat (`[HERGELEITET]` aus dem Code, nicht
    gemessen). Vergleichspunkt: kaltes Entity-Netz in der Suche 22:58, rund -12 Punkte
    (`PREREG_entity_attention_architecture.md` par.12).
  - **Entfallen** mit der Umstellung: das Netz als Prior/Value in MCTS und die zweite Arena bei
    gleicher Wanduhr je Zug (tract-Umrechnung, uebernommen 2026-11-22 aus
    `PREREG_entity_attention_architecture.md` par.6.3). Ohne Suche kostet ein Zug einen
    Netzaufruf; die Wanduhr wird im Artefakt berichtet, ist aber kein Tor.

- **P3b 1-Ply-Vorausschau (vorregistriert 2026-11-24 VOR Bau und Messung; Nutzer: "fang mit
  1-ply-vorausschau an. das sollte nicht soviel an mehrzeit bedeuten. dann tessa in den pool."):**
  Anlass par.9.6: ohne Suche fehlen gegen Tessa rund 20 Punkte, ein Viertel davon Strafleiste
  aus Ueberlaeufen, dazu Wertungsplatten und volle Spalten. Die Suche auf die GPU zu bringen ist
  geschlossen (`PREREG_gpu_inference_path.md`); die Vorausschau braucht keine Suche.
  - **Spieler:** je Entscheidung wird jeder legale Zug (je verschiedener ID) auf einer Kopie der
    Partie angewandt, erzwungene Folgeentscheidungen wie in der Umgebung mit; die Folgestellung
    bewertet der Value-Kopf DESSELBEN Netzes (`out[1]`, Ego-Sicht des Spielers am Zug, -1..1) in
    einem GPU-Batch ueber alle Partien. Q = Wert, wenn der Ziehende wieder am Zug ist, sonst der
    negierte Wert; endet die Partie, das echte Ergebnis (+1/-1). Gewaehlt wird argmax Q,
    Gleichstand ueber den Policy-Logit. Keine Mischung mit dem Policy-Prior (ein Knopf weniger;
    ob eine Mischung hilft, ist eine spaetere Frage).
  - **Verdeckte Information:** vor dem Anwenden wird EINE Kopie je Entscheidung aus Sicht des
    Ziehenden determinisiert, mit derselben Funktion wie Tessas Suchwurzel
    (`net_mcts::determinize_hidden_information_for`: unbekannter Kuppelstapel, fremde
    Rueckgabebloecke in sich, verdeckte Chips), und der Partie-RNG der Kopie neu gesetzt (Seed aus
    Partie-Seed und Entscheidungszaehler). Alle Kandidaten einer Entscheidung sehen dieselbe
    gezogene Welt (gemeinsame Zufallszahlen). Eintrag in `docs/architecture_reference.md`
    (Liste "Wo der Code Information ABSICHTLICH vernichtet") gehoert zum Bau.
  - **Ohne Vorausschau (Policy-argmax wie bisher):** Startsetzung (beide Stufen), Zustaende im
    laufenden Stapelzug (Ziehen, "stop", Plattenwahl) und die Chip-Einzelwahlen. Grund: im
    Stapelzug mischt `determinize_dome_pool` die gezogenen Platten nicht (par.8a Punkt 1f), die
    Folgestellung nach "stop" zeigte ihre Vorderseiten -- ein Leck. Startsetzung und Chip-Stufe
    haben Zwischenzustaende ohne eigenen Netz-Sinn.
  - **Abnahme vor der Messung:** Rust-Test: (a) je Kandidat ist die Folgestellung gleich der, die
    `step` mit derselben ID auf einer gleich determinisierten Kopie erzeugt; (b) die
    Original-Partie bleibt unveraendert (Zustand und RNG); (c) in den ausgeschlossenen Zustaenden
    kommt keine Folgestellung zurueck. Rust-Suite, Anker-Drift, Wheel.
  - **Messung 1 (Wert der Vorausschau):** u949 mit Vorausschau gegen u949 ohne, beide ohne Suche,
    `nosearch_match.py`, 1.000 Paare, Blockgroesse 5, Seed 20265401, mit `--log-games`,
    Standard-Kennzahlen, Wanduhr je Partie gegen den Lauf ohne Vorausschau.
  - **Messung 2 (gegen Tessa):** u949 mit Vorausschau gegen Tessa @400 im Diagnoseformat von P3
    (SPRT, Deckel 200 Paare, zwei frische Seeds, vor dem Lauf gegrept), Standard-Kennzahlen.
  - Danach, je nach Ausgang, der zweite Nutzer-Auftrag: Tessa als fester Pool-Gegner (eigene
    Vorregistrierung).
  - **Gebaut und abgenommen 2026-11-24:** `GameSlot::successors`, `BatchEnv.lookahead_observations`,
    `nosearch_match.py --lookahead-a`; Rust-Test `successors_match_real_step_on_visible_information`
    (12 Partien, ueber 500 Entscheidungen mit Vorausschau, ueber 5.000 verglichene Kandidaten): die
    Sicht des ZIEHENDEN auf die Folgestellung ist fuer Zuege ohne Zufallsmoment gleich der nach dem
    echten Zug. Zufallsmomente erkennt der Test ohne Aufzaehlung (derselbe Zug mit anderem RNG,
    dazu verdeckte Manufaktur-Chips, die aufgedeckt oder eingesammelt werden). Rust-Suite 889 gruen,
    Anker-Drift GRUEN (`anchor_v2_drift_live_wheel_20261124_lookahead.json`), Eintrag in
    `docs/architecture_reference.md`.
  - **Rauchtest (Diagnose, keine Messung; Artefakte nur im Scratchpad), 20 Paare u949 mit gegen
    ohne Vorausschau:** 5:35, Punkte 23,8 gegen 62,9, 0,44 s je Partie (gegen 0,05 s ohne), 2.860
    Entscheidungen mit und 657 ohne Vorausschau. Eingegrenzt: nur Drafting 2:38 (22,4 gegen 65,9),
    nur Tiling 19:21 (-2,5 Punkte). Ursache im Drafting: direkte Nahmen auf die Strafleiste 3,5 gegen
    0,8 je Partie, Strafpunkte 22,8 gegen 9,7 (10 Paare mit Logs). Kein Vorzeichenfehler
    (Korrelation Policy-Logit gegen Q +0,34; argmax Q waehlt seltener Zuege, nach denen der Ziehende
    wieder am Zug ist, als die Policy). Deutung `[HERGELEITET]`: der Value-Kopf kennt nur Stellungen
    seiner eigenen Policy; argmax ueber alle Kandidaten findet seine Fehler ausserhalb davon.
    Diagnose-Knopf dafuer: `--lookahead-phases`.
  - **Messung 1 entfaellt** (Nutzer 2026-11-24: "Ueberspring die Messung und mach gleich top k").
    Messung 2 in der Form oben ebenfalls; beide gehen auf P3b-k ueber.
- **P3b-k Vorausschau unter den Top-k der Policy (vorregistriert 2026-11-24 VOR der Messung):**
  wie P3b, aber gewaehlt wird argmax Q nur unter den k = 3 legalen Zuegen mit den hoechsten
  Policy-Logits (weniger Kandidaten: alle; Gleichstand weiter ueber den Logit). k = 3 ist gesetzt,
  nicht getunt, und wird in dieser Prereg nicht nachgestellt. Begruendung: die Policy schliesst die
  Zuege aus, deren Folgestellungen der Value-Kopf nicht kennt; dieselbe Rollenteilung wie die
  Priors in Tessas Suche. `nosearch_match.py --lookahead-a --lookahead-top-k 3` (beide Phasen).
  Die Umgebung baut weiter alle Folgestellungen, bewertet werden nur die k.
  - **Messung 1-k:** u949 mit Top-3-Vorausschau gegen u949 ohne, 1.000 Paare, Blockgroesse 5, Seed
    20265401, `--log-games`, Standard-Kennzahlen, Wanduhr je Partie mit und ohne.
  - **Messung 2-k:** nur wenn Messung 1-k Block-z > +2,0 hat: u949 mit Top-3-Vorausschau gegen
    Tessa @400 im Diagnoseformat von P3 (SPRT, Deckel 200 Paare, zwei frische Seeds, gegrept).

- **P4 Tessa im Pool, Ausfluege und Value-Diagnose (vorregistriert 2026-11-24 VOR Bau und Lauf;
  Nutzer: "400 Sims und Ausfluege selber lauf"):** Anlass: P2 flacht ab (par.9.5), ohne Suche fehlen
  gegen Tessa rund 20 Punkte (par.9.6), und die Vorausschau scheitert am Value-Kopf (par.9.7; Nutzer:
  "Value head war bis dato immer eine schwachstelle").
  - **Tessa als fester Gegner:** 10 % der Partien je Update (51 von 512) spielt der Lerner gegen
    Tessa (`alphazero_v35-b16_brierbest.onnx`, Spec `v35-b16_brierbest.spec.json`, 400 Sims, c_puct
    1,5) ueber `BatchEnv.tessa_step` (par.5 P3, Gleichheitstest mit der Arena). Die Tessa-Partien
    laufen in einer EIGENEN BatchEnv; ihre Suche laeuft in einem Hintergrund-Thread, waehrend die
    uebrigen 461 Partien weiterziehen (die Umgebung gibt waehrend `tessa_step` die GIL frei). Aus
    den Tessa-Partien lernt nur der Lernsitz, wie bei den Pool-Gegnern. Die uebrigen Partien wie
    P2 (Selbstspiel-Anteil 0,5, Pool aus 8 Staenden plus Startnetz).
  - **Ausfluege:** in jeder Lern-Entscheidung (nicht erzwungen) mit Wahrscheinlichkeit 0,05 ein
    gleichverteilt zufaelliger legaler Zug statt der Policy-Stichprobe. Diese Entscheide gehen NICHT
    in den Policy-Verlust (sie stammen nicht aus der Policy), wohl aber in den Value-Verlust; so
    sieht der Value-Kopf auch Stellungen abseits der eigenen Policy. Bekannte Verzerrung: GAE der
    Entscheide VOR einem Ausflug enthaelt dessen Folgen (ein Zug je 20 im Mittel); hingenommen.
    0,05 ist gesetzt, nicht getunt.
  - **Value-Diagnose je Update (ins Manifest):** erklaerte Varianz 1 - Var(Return - V)/Var(Return)
    der Value-Vorhersage aus dem Rollout (vor dem Update) gegen die GAE-Returns, gesamt, nur
    Tessa-Partien, nur Entscheide direkt nach einem Ausflug. Dazu Siege und Punkte gegen Tessa je
    Update.
  - **Lauf:** Fortsetzung von `ppo_p2/ppo_u00949.pth` (Gewichte, Optimizer, Pool), Ordner
    `evaluations/artifacts/ppo_p4`, Rezept sonst wie P2 (512 Partien je Update, KL-Anker 0, Pool-
    Schnappschuss alle 5 Updates), bis Update 1149 = 200 Updates, 102.400 Partien, davon 10.200
    gegen Tessa. Checkpoints alle 25 Updates. Wanduhr `[HERGELEITET]` aus der Probe (1,7 s je
    `tessa_step`, rund 90 Tessa-Entscheide je Partie): 150-190 s je Update, rund 9-11 h. GEMESSEN im
    Rauchlauf (2 Updates, echte Konfiguration, ab u00949): 241,3 s und 315,3 s je Update, also rund
    15-17 h fuer 200 Updates. Engpass ist der CPU-Durchsatz von Tessas Suche (51 Partien zu je rund
    95 Suchen je Update), nicht das Warten im Gleichschritt.
  - **Abnahme vor dem Lauf:** Rauchlauf (2 Updates, kleine Umgebung): Tessa-Partien enden
    ohne Abbruch, Ausflugsanteil im Manifest nahe 0,05, Policy-Verlust nur ueber Nicht-Ausfluege.
    Erfuellt 2026-11-24 (2 Updates mit 512 Partien statt kleiner Umgebung): 0 abgeschnitten,
    Ausflugsanteil 0,0497 / 0,0499, erklaerte Varianz 0,68 / 0,72 (Tessa-Partien 0,69 / 0,69, nach
    Ausfluegen 0,69 / 0,70); gegen Tessa 1 von 51 je Update (Lernpunkte 37,8 / 43,5 gegen 66,1 / 69,6;
    der Lerner spielt hier mit Sampling-Temperatur).
  - **NICHT GESTARTET** (2026-11-24): der Rauchlauf zeigte 241-315 s je Update, gegen Tessa gewinnt
    der Lerner 1 von 51 (mit Sieg/Niederlage als Belohnung fast kein Signal). Nutzer-Entscheid danach:
    erst eine gemessene Diagnose, dann neue Belohnung (P5), keine Tessa-Partien, bis die Kennwerte
    aehnlich sind. Bau (Tessa-Umgebung, Ausfluege, Value-Diagnose) bleibt in `ppo_train.py`.
  - **Messpunkte:** u01049 und u01149, je (1) gegen u00949 ohne Suche (`nosearch_match.py`,
    1.000 Paare, Blockgroesse 5, Seed 20265401, mit Logs, Standard-Kennzahlen) und (2) am Ende
    zusaetzlich die P3-Diagnose gegen Tessa @400 (SPRT, zwei frische Seeds).

- **P3c Phasentausch-Diagnose (vorregistriert 2026-11-24 VOR dem Lauf; Nutzer: "starte eine
  tiefergehende Diagnose warum wir Tessa so hinterherhinken ... Momentan stehen mir zuviel
  Vermutungen im Raum ohne echte gemessene Zahlen"):** Wo liegen die rund 20 Punkte aus par.9.6,
  gemessen statt vermutet? Seite A spielt gegen die volle Tessa @400 (Seite B, alle Phasen) und
  uebergibt einzelne Phasen an Tessa (`nosearch_match.py --b-tessa --a-tessa-phases`, BatchEnv-
  Phasenmaske je Tessa-Sitz; Rust-Test `tessa_phase_mask_limits_tessa_to_masked_phases`):
  - A0: u00949 in allen Phasen (Grundlinie; die P3-Diagnose hatte nur 25 Paare).
  - A1: u00949 in Startsetzung und Drafting, Tessa im Tiling (`--a-tessa-phases tiling`).
  - A2: Tessa in Startsetzung und Drafting, u00949 im Tiling (`--a-tessa-phases start,drafting`).
  Je Arm 100 Paare, Blockgroesse 5, DERSELBE Seed 20265701 (vorher gegrept, unbenutzt), damit die
  Arme Partie fuer Partie gepaart sind; argmax fuer u00949; mit Logs und Standard-Kennzahlen.
  Tessas Suche plant in A1/A2 die eigene Fortsetzung mit ihrer eigenen Spielweise; das ist Teil
  der Diagnose (ein Mischspieler), keine Abweichung.
  - **Lesart (beschreibend, kein Tor):** Beitrag des Tilings = Margin(A1) - Margin(A0), Beitrag des
    Draftings samt Startsetzung = Margin(A2) - Margin(A0), je mit gepaarter Block-SE ueber die
    gemeinsamen Seeds. Additivitaet: Margin(A0) + beide Beitraege gegen 0 (Tessa gegen Tessa); die
    Abweichung davon ist die Wechselwirkung der Phasen. Dazu je Arm die Standard-Kennzahlen, vor
    allem Strafleiste, volle Spalten und Wertungsplatten je Kriterium, damit sichtbar wird, WELCHE
    Kennzahl mit welcher Phase wandert.
  - **ABGEBROCHEN 2026-11-24 waehrend Arm A0, ohne Ergebnis** (Nutzer: "Die ganzen Tessa tests
    kannst noch weglassen. Gegen Tessa brauchen wir erst spielen wenn die Kennwerte ähnlich sind";
    "Bricht sie ab."). Werkzeug (Phasenmaske) bleibt gebaut und getestet.

- **P5 Belohnung: eigene Punkte mit exakten Zwischenbelohnungen und Plattenpotential
  (vorregistriert 2026-11-24 VOR Bau und Lauf).** Nutzer: "Vielleicht sind die rewards im ppo falsch
  gewaehlt. Ich wuerd hier auf punktemaximierung gehen und strafleiste mit Minuspunkten ohne cap bei
  0 Punkten. Der reine Sieg/Niederlage reward kommt mir schwach vor"; "exakte zwischenbelohnungen
  sind gut und koennen mit Potential aus den wertungsplatten erweitert werden"; "auch schon belohnen
  wenn sie teilweise erfuellt bzw. Angefangen wurden (zb vertikal reihen)"; "Eigene Punkte. Macht
  einen Unterschied ob ich 15:10 gewinne oder 75:70". Literatur dazu (Recherche 2026-11-24,
  Subagenten): KataGo-Ablation ohne Score-/Ownership-Ziele 1,65-mal langsamer; DouZero Standard
  mittlere Punktdifferenz; beide Berichte setzen das Punkte-Signal auf Platz 1.
  - **Potential je Sitz:** P(s) = eigene Punkte UNGEKLEMMT (`PlayerBoard::score_unclamped`,
    board.rs:239, Strafleiste ohne Kappung bei 0) + Plattenpotential Phi(s). Phi = Summe ueber die
    drei aktiven Wertungsplatten: fuer die Alles-oder-nichts-Kriterien der Fuellgrad mit Exponent 1
    (`scoring::scoring_progress_alpha(player, ids, 1.0)`, scoring.rs:271: angefangene Reihen,
    Spalten, Diagonalen, Ecken, Farben zaehlen anteilig, volle exakt mit ihrem echten Wert), fuer die
    additiven Kriterien (Aeussere Felder, Spezialfelder) ihr echter aktueller Endwertungsbeitrag
    (Spezialfelder fehlen in `scoring_progress_alpha`). `scoring_progress` (Elo-Anker) bleibt
    unberuehrt; gelesen wird nur.
  - **Belohnung je Lern-Entscheid:** r_t = P(nach dem eigenen naechsten Entscheid) - P(jetzt), also
    die Aenderung seit dem letzten eigenen Entscheid (Tiling-Platzierungen wirken sofort, Ueberlaeufe
    beim Rundenende, Plattenfortschritt anteilig). Letzter Entscheid: r = Endstand ungeklemmt inkl.
    Endwertung - P(jetzt); das Potential faellt am Ende weg. Summe ueber die Partie = eigener
    Endstand ungeklemmt minus Anfangspotential, also exakt die eigene Punktzahl (potentialbasiertes
    Shaping, Ng et al. 1999: optimale Policy unveraendert). Skalierung 1/100. Kein Sieg-Term, keine
    Gegnerpunkte (Nutzer-Entscheid "Eigene Punkte").
  - **Kritiker:** der Punkte-Kopf des Netzes (Ausgabe 3, `pts_out`) sagt den eigenen Endstand voraus;
    V(t) = Vorhersage - P(t)/100 ist der Restertrag. Ziel: Endstand/100. Skala und Normierung des
    Kopfs werden beim Bau am Code geprueft und hier nachgetragen. GAE gamma 1, lambda 0,95 wie P2.
  - **Kritiker, am Code geprueft:** `ppo_train.py` liest im Punkte-Modus Ausgabe 3 als Wert; Ziel
    des Kopfs ist Restertrag plus P(t)/100. Aufwaermphase `--critic-warmup-updates 3` (nur der
    Wertverlust). Beobachtet: auch im Aufwaermen bewegt sich die Policy (approx_kl 0,076 im ersten
    Update), weil Rumpf und Koepfe geteilt sind; lange Aufwaermphasen sind deshalb kein freies Mittel.
  - **Nachtrag 2026-11-25 nach den Rauchtests (par.9.8), VOR dem Langlauf: zwei Potentialteile.**
    (a) Die am Rundenende sicher faellige Strafe (`broken_penalty()` plus -2 fuer den gehaltenen
    Startspielerstein, wie `round_end::score_penalty`) steht sofort im Potential, statt im Median 6
    eigene Entscheide spaeter anzukommen (`--potential-round penalty`). (b) Huellenterm
    `hull_w * 62 * H(brett)` mit dem Huellenmass der Einhuellenden in der Form `Row6Pair`
    (`envelope::envelope_score_in`, `PREREG_geometric_envelope.md` par.8.1/8.15: bestpassendes
    Dreieck links ab Spalte 1 oder rechts ab Spalte 6 plus die zweite Zelle der Rasterzeile 6, Steine
    innen minus Steine aussen mit Zellenkosten r + 1), `hull_w` = 0,25 Punkte je Stein
    (`--potential-hull-w`, ungemessene Wahl). Nutzer 2026-11-25: "optimum waere wenn immer alle
    steine in diesem dreieck gelegt wird, aber wird nicht immer moeglich sein und manchmal macht es
    sinn von dem schema auszubrechen um noch wertungsplatten abzugreifen"; "nimm die zweite spalte
    mit hinzu". Beide Teile sind Potential: am Partieende faellt alles ausser dem Endstand weg (Rust-
    Test `pending_penalty_matches_round_end_floor_penalty`, Telesumme auf Zufallspartien geprueft).
    Verworfen nach Rauchtest: die Rundenprojektion der Engine (`--potential-round estimate`).
  - **Lauf (ersetzt die fruehere 200-Update-Planung):** Arm "Strafe sofort + Huelle 0,25",
    Fortsetzung von u00949, Rezept sonst wie P2 (cli_args gegen P2 gedifft: nur die P5-Knoepfe,
    Checkpoints alle 25), keine Tessa, keine Ausfluege. 800 Updates (u00950-u01749), 409.600
    Partien; Wanduhr gemessen im Rauchtest 39 s je Update, also rund 8,7 h. Nutzer 2026-11-24:
    "müssen wir ja ausnutzen können dass wir recht flott 400k spiele zusammen bekommen".
  - **Messpunkte:** u01149, u01349, u01549, u01749 gegen u00949 ohne Suche (`nosearch_match.py`,
    1.000 Paare, Blockgroesse 5, Seed 20265401, Logs, Standard-Kennzahlen), nach dem Lauf (nicht
    daneben). Keine Messung gegen Tessa (Nutzer 2026-11-24: "Gegen Tessa brauchen wir erst spielen
    wenn die Kennwerte ähnlich sind"; Massstab fuer "aehnlich" sind die Standard-Kennzahlen aus
    par.9.6).
  - **Verlaengerung P5b (2026-11-25, nach par.9.9, VOR dem Start):** Nutzer: "Solange die
    punktekurve nicht flach wird nehmen wir die Updates gerne mit". Fortsetzung von u01749
    (Gewichte, Optimierer, Pool aus dem Checkpoint), Rezept unveraendert bis auf
    `--critic-warmup-updates 0` (der Kritiker ist eingelernt), Ausgabe
    `evaluations/artifacts/ppo_p5b`. 800 Updates (u01750-u02549), 409.600 Partien, Wanduhr
    gemessen in P5 39,5 s je Update, also rund 8,8 h. Messpunkte u01949, u02149, u02349, u02549
    gegen u01749 (dem P5-Endstand) ohne Suche, sonst wie oben (1.000 Paare, Blockgroesse 5, Seed
    20265401, Logs, Standard-Kennzahlen), nach dem Lauf; Kette `tools/chains/ppo_p5b_measure.ps1`.

## par.6 LESEREGELN (vor jeder Messung festgelegt)

- **P1 STOP**, wenn die Siegquote gegen das Startnetz nach dem festgelegten Budget auf
  Block-Ebene nicht signifikant ueber 50 % liegt (Block-z < 1,96). Dann lernt PPO in dieser Form
  nichts ueber das Startnetz hinaus.
- **P1 Tiling-Befund**, unabhaengig vom Stopp: weicht PPO im Tiling vom Loeser ab und holen diese
  Partien in Runde 4-5 mehr Punkte (95-%-Intervall ueber Partien ueber 0), ist das ein Befund fuer
  Seitenarm T, auch wenn die Siegquote flach bleibt.
- **P3 GO** fuer die Entity-PPO-Linie als Nachfolger: das PPO-Netz OHNE Suche erreicht gegen
  Tessa @400 Block-z >= 1,96 (volle Arena, par.5). Flach oder schlechter: das Netz ersetzt Tessa
  noch nicht; Nutzer-Entscheid ueber das Weitere (z.B. P2 verlaengern, Zusaetze aus par.5,
  Tessa als fester Pool-Gegner). Umgestellt 2026-11-24 von "Netz als Prior in der Suche"; die
  Schwelle ist unveraendert.
- **P5:** Hauptgroesse eigene Punkte je Partie gegen u00949 (gepaarte Differenz, Block-SE):
  > +2 SE = mehr Punkte; Siegquote (Block-z) daneben berichtet, weil das Ziel nicht mehr der Sieg
  ist. Die Kennzahlen werden gegen Tessas Werte aus par.9.6 gestellt (eigene Punkte 72,8,
  Strafpunkte 6,7, volle Spalten 1,46, Wertungsplatten 14,0), ohne Match gegen Tessa.
- **P5b (Verlaengerung):** eigene Punkte gegen u01749, gepaarte Differenz mit Block-SE. u02549
  > +2 SE = die Kurve steigt noch, eine weitere Verlaengerung ist gedeckt; sonst gilt sie als flach
  und die Verlaengerung endet. Die Strafleiste wird mitgefuehrt, ist aber kein Abbruchgrund,
  solange die Punkte steigen (Nutzer 2026-11-25: "Ich seh es derzeit nicht so kritisch solange
  die gesamtpunkte steigen").
- **P4:** gegen u00949: Block-z > +2,0 an einem Messpunkt = staerker als der P2-Endstand; zwei
  Punkte mit |z| < 2,0 = kein Gewinn durch Tessa und Ausfluege. P3-Diagnose am Ende wie par.5 P3.
  Value-Diagnose beschreibend: steigt die erklaerte Varianz ueber die 200 Updates, und liegt sie nach
  Ausfluegen unter der gesamten (Kopf kennt die Stellungen schlechter)?
- **P3b-k:** Leseregeln wie P3b Messung 1 und 2 (unten), angewandt auf Messung 1-k und 2-k.
- **P3b Messung 1:** Block-z > +2,0 = die Vorausschau macht das Netz staerker; < -2,0 = sie
  schadet; dazwischen kein Befund. Zusaetzlich berichtet: Ueberlauf-Ereignisse, Strafpunkte,
  volle Spalten und Wertungsplatten je Seite; Wanduhr je Partie mit und ohne Vorausschau.
- **P3b Messung 2:** Lesart wie die P3-Diagnose (par.5): untere Schranke = noch nicht auf dem
  Niveau p1 gegen Tessa; obere Schranke oder Deckel = volle Arena (1.000 Paare) mit GO-Schwelle
  Block-z >= 1,96 wie P3. Der Abstand in Punkten gegen par.9.6 (-20,3) wird beschreibend berichtet.
- Die Schwellen sind gesetzt, nicht hergeleitet; Blockgroesse 5 in jeder Arena (CLAUDE.md und
  Memory).

## par.7 KOSTEN

Ungemessen. P0 ist ein groesserer Bau (Rust-Umgebung, Python-Schleife). P1/P2 laufen auf der GPU
fuer die Netzaufrufe und auf der CPU fuer die Umgebung; beides zugleich ist nach
`docs/working_rules.md` erlaubt, solange daneben kein zweiter CPU-Auftrag laeuft. Jeder Lauf
schreibt seinen `laufzeit`-Block.

## par.8 OFFENE FRAGEN

1. Quelle der ersten Generation (par.2 (a) oder (b)).
2. Gewicht und Abbau des KL-Ankers.
3. Wie viele Partien macht die gebuendelte Umgebung je Stunde, und wo liegt der Engpass
   (Umgebung auf der CPU oder Netz auf der GPU)?
4. Runde 5: heute spielt sie das Netz mit Suche (Memory "Runde 5 spielt das Netz"); ohne Suche
   waere sie reine Policy. Ob Runde 5 im PPO-Basislauf mit der Policy gespielt wird oder mit
   einer Suche, ist vor P1 festzulegen.

Stand 2026-11-23: Frage 1 beantwortet (par.2a: (a) und (b) zusammen), Frage 3 beantwortet
(par.9.1: 143.628 Partien/h mit Netz, Umgebung 18 s gegen Netz 7 s je 1.024 Partien).

### par.8a Arbeitsliste vor P1 (2026-11-23, Reihenfolge = Plan)

1. **Tiling-IDs ohne Kollision: ERLEDIGT 2026-11-23.** `features::tiling_cell_action_id` =
   10 + Musterreihe*36 + Zielzelle (216 IDs im Stein-ID-Bereich, phasenueberladen), nur BatchEnv,
   `action_to_id` und Tessa unberuehrt. Abnahme: Rust-Test 1.617 Platzierungen ohne Kollision
   (alte Formel dort 100), `cargo test --release` 871 gruen, Paritaet GRUEN (14.600 Zustaende,
   14.500 Masken, 0 Abweichungen, `batch_env_parity_tilingfix.json`), Anker GRUEN
   (`anchor_v2_drift_live_wheel_20261123_tilingfix.json`), PPO-Probelauf Tiling-Kollisionen 0/0
   (vorher 81 gesamt). Rest: 39/25 Kollisionen im Drafting bei `choose_draw_stack_slot`
   (`pending_index` auf `MAX_PENDING_STACK_TILES - 1` = 3 gedeckelt, features.rs:2030; ab 5
   gezogenen Stapelplatten fallen Positionen zusammen), siehe 1b.
1b. **Stapel-Slot-IDs: ERLEDIGT 2026-11-23** (Nutzer: "Stapel-Slot fixen").
   `features::draw_stack_slot_action_id` = 10 + pending_index*9 + Slot (IDs 10-171, bis 18
   Platten; im Spiel hoechstens 13 gezogen, game.rs:212, state.rs:566, game.rs:2973), nur
   BatchEnv; im Stapelwahl-Zustand ist kein Stein-Zug legal (game.rs:961-972, 1101-1107).
   Abnahme: Rust-Test 45.157 Stapelwahlen ohne Kollision (alte Formel 21.600), `cargo test`
   877 gruen, Paritaet GRUEN (`batch_env_parity_stackslot.json`, deckt nur bis 3 gezogene
   Platten ab), Anker GRUEN, PPO-Probelauf alle Kollisionszaehler 0/0 (2 x 32 Partien).
   Nebenwirkung: die Stapelwahl ueberwacht trainierter Netze ist in BatchEnv ungelernt.
1d. **Stapelwahl ohne Sicht auf die gezogenen Platten: GEBAUT 2026-11-23** (Nutzer: "Ja,
   sichtbar machen"). Regel (engine_manual.md:84-90): beim Ziehen nur Rueckseiten, Vorderseiten
   erst beim Aufhoeren. Die Engine legt Aufhoeren und Waehlen in EINE Aktion; BatchEnv hat dafuer
   eine eigene Stufe "stop" (ID 172, `features::DRAW_STACK_STOP_ACTION_ID`), danach nur
   Stapel-Slot-IDs. Der pending-stage-Block (jetzt 516 Werte, Breiten 1404 = Basis + Block und
   1452 = + E4; 1039/1087 entfallen) zeigt nach "stop" die Vorderseiten von bis zu 13 gezogenen
   Platten in `pending_index`-Reihenfolge. `entity-g1-pv` aus `entity-g1` neu verbreitert (888 ->
   1404, Logits/Values identisch an 512 Zustaenden). Abnahme: `cargo test --release` 878 gruen,
   Paritaet GRUEN (421 "stop", 15.220 Zustaende, 0 Abweichungen,
   `batch_env_parity_stackstop.json`), Anker GRUEN, PPO-Probelauf alle Kollisionszaehler 0.
1e. **Leck im Basisvektor (Agent-Befund, Codestelle geprueft):** die Kuppelstapel-Maske
   (`features.rs:1306-1316`, ein Bit je Design in `dome_tile_pool`) verliert die gezogenen Platten,
   sobald sie gezogen sind; vor "stop" verraet die Maske damit per Differenz, WELCHE Designs
   verdeckt gezogen wurden. Betrifft BatchEnv vor "stop" (alle Breiten) und die Suche/Tessa an
   jeder Wurzel mit laufendem Stapelzug. Optionen: (i) nur BatchEnv: vor "stop" die Bits der
   gezogenen Platten auf 1 lassen (dann ist der BatchEnv-Eingang dort nicht mehr bytegleich zum
   Engine-Eingang); (ii) alle Pfade (Netzeingang Tessa, Anker-Kontext). Nutzer-Entscheid
   2026-11-23: (i), "nur BatchEnv". GEBAUT: `batch_env.rs::hide_drawn_plate_identities` setzt vor
   "stop" die Masken-Bits der gezogenen Platten auf 1 (Offset `features::DOME_POOL_MASK_OFFSET`
   = 8, mit Test gegen `dome_tile_pool`). Andere Basis-Werte geprueft: nur Typen (oeffentlich)
   oder eigene Bloecke. Zwillingstest: 0 Abweichungen vor "stop" in allen vier Breiten (160
   Paare); Bytegleichheit ausserhalb, im Ziehzustand genau die erwartete Abweichung (1.339
   Proben, 299 im Ziehzustand). `cargo test --release` 879 gruen, Paritaet GRUEN
   (`batch_env_parity_stackmask.json`), Anker GRUEN, PPO-Probelauf Kollisionen 0. Grenze
   (konservativ, ungetestet): eine gezogene Platte aus dem EIGENEN bekannten Rueckgabeblock wird
   ebenfalls verdeckt. Tessa und Suche unveraendert, Leck dort besteht (1f).
1f. **Lecks im Suchpfad (Tessa, Agent-Befund, nur berichtet; Nutzer 2026-11-24: kein Fix, siehe Verdachtsfaelle):** `determinize_dome_pool`
   (state.rs:275-315) mischt `pending_stack_draw` nicht; mit erweiterten Knoten zaehlt
   `generate_draw_stack_moves` (game.rs:463-497) die echten Platten als Kinder auf, ihre
   Bewertungen fliessen in den Vergleich "weiterziehen gegen waehlen"; der Aufloeser ohne
   erweiterte Knoten liest die Vorderseiten fuer seine Stopp-Regel (self_play.rs:1329-1336).
   Nicht in `docs/architecture_reference.md` eingetragen. Tessa bleibt unberuehrt;
   Nutzer-Entscheid, ob eingetragen/untersucht wird.
2. **Chip-Wahl im Tiling:** BatchEnv laesst die Policy nur die REIHE waehlen (ID 395 + Reihe),
   welche Chips verbraucht werden, waehlt die Engine gierig (`game.rs:1388-1404`,
   `round_end::greedy_chip_alloc`); der Loeser waehlt exakt (`chip_allocations`,
   tiling_solver.rs:165); Gegenfall im Test `greedy_chip_alloc_tradeoff_and_distinct_allocations` (1 statt 3
   Punkte). Nutzer-Entscheid 2026-11-23: *"das sollte nicht gierig gewaehlt werden."* Umsetzung
   nur in BatchEnv (Tessa unberuehrt), Bauform nach der laufenden Haeufigkeitsmessung
   (`tools/probes/chip_allocation_probe.py`).
   **Messung 2026-11-24** (Artefakt `evaluations/artifacts/chip_allocation_probe_20261123.json`,
   587 s Wanduhr; Grundmenge Tiling-Zustaende mit legaler Chip-Entscheidung; Wertmass
   Loeser-Punkte der laufenden Runde, `tiling_candidates_json`, Knotenbudget 2000): echte Wahl
   zwischen Allokationen in 76,6 % der Reihen (BatchEnv argmax, 5.811 Reihen, 800 Partien;
   Tessa-Korpus 75,9 %, 23.054 Reihen). Gierig lokal schlechter in 1,41 % der Reihen (im Mittel
   5,1 Punkte, wenn schlechter). Bei optimaler REIHENWAHL (heutiger BatchEnv-Aktionsraum) Verlust
   in 2/4.180 Zustaenden (je 3 Punkte), 0/4.140 bei Drafting-T 0,4, 0/16.265 im Tessa-Korpus. Von
   der Policy gewaehlte Reihen mit Verlust: 32/3.899, Summe 165 Punkte auf 800 Partien (rund 0,1
   je Partie und Seite, Herleitung); in 30 der 32 Faelle haette eine andere, gierig komplettierte
   Reihe das Optimum erreicht. Vorbehalt: in 23-30 Zustaenden je Quelle liegt der exakte Wert
   unter dem gierigen (Budget-Abbruch), echte Verluste dort nicht ausgeschlossen.
   Lesart-Grenze (Nutzer 2026-11-24): *"tessa ist hier evtl. nicht der richtige
   ansprechpartner. von einem modell das die chipwahl nicht beherrscht wirst keine vernuenftigen
   zahlen bekommen."* Der Vergleich gierig/exakt je Zustand ist modellunabhaengig (Loeser), die
   ZUSTANDSVERTEILUNG nicht: keine der Quellen spielt Chips gezielt. Die Zahlen sind damit eine
   Untergrenze fuer heutiges Spiel, keine Aussage ueber einen chipkundigen Spieler. Folge: Bau wie
   entschieden (Reihe, dann Chips einzeln, Zielreihe und gewaehlte Chips im Eingang), nach dem
   laufenden Bau "bekannte Platten", vor P1.
   **GEBAUT 2026-11-24:** Reihe (395 + Reihe) oeffnet eine Zwischenstufe, dann Chips einzeln je
   Chip-Art (IDs 226-240, 15 Farbsignaturen, gleiche Chips teilen eine ID), Abschluss 241, solange
   die Auswahl gueltig und noch erweiterbar ist; Anwenden ueber `apply_bonus_chips_with`. Block um
   Flag, Zielreihe und gewaehlte Chips je Art auf 902 Werte, Breiten 1790/1838; `entity-g1-pv` neu
   (888 -> 1790, Logits/Values identisch an 512 Zustaenden; 1768er Netz als
   `models/alphazero_entity-g1-pv_w1768.pth` umbenannt, am 2026-11-24 mit Nutzer-Freigabe geloescht). Befunde: die
   gierige Regel findet GENAU DANN eine Allokation, wenn es eine gibt (20.000 Zufallszustaende, 0
   Abweichungen), die Legalitaet der Reihe bleibt also richtig; ueber Einzelschritte erreichbar sind
   genau `chip_allocations` (5.000/5.000 Zustaende). Abnahme: `cargo test --release` 886 gruen,
   Paritaet GRUEN (252 nicht-gierige Allokationen an PyGame `apply_tiling_chips_with` gegeben,
   `batch_env_parity_chips.json`), Anker GRUEN, PPO-Probelauf Kollisionen 0, Chip-Einzelentscheide
   der lernenden Seite 327/4.786 und 288/4.308 je Update (32 Partien).
   **Abgleich mit menschlichen Logs (Nutzer 2026-11-24: "kannst ja abgleichen mit den
   menschlichen logs"), eingetaktet NACH beiden Bauauftraegen und VOR P1:** `static/log/game_*.log`
   (49 Logs, 48 mit Chip-Vollendungen; 125 menschliche Vollendungen, 137 Zeilen mit
   Chip-Angabe, Menschen und KI zusammen; Zaehlung per grep auf "mit Bonus-Chips"). Je menschlicher
   Vollendung mit Chip-Angabe ueber `tools/analyze_game_log.py` (rekonstruiert die Chip-Wahl aus
   dem Log): (1) echte Wahl vorhanden? (2) Mensch anders als gierig? (3) Loeser-Punkte beider
   Allokationen in der laufenden Runde.
   **Ergebnis 2026-11-24** (`tools/probes/human_chip_choice_probe.py`, Artefakt
   `evaluations/artifacts/human_chip_choice_probe_20261124.json`, 46 von 48 Logs sauber
   nachgespielt; Einheit Vollendungen, Wertmass Loeser-Punkte der laufenden Tiling-Phase):
   Menschen 61 rekonstruierte Vollendungen mit Chip-Angabe, echte Wahl in 54, Abweichung von
   gierig in 15, Punktedifferenz in allen 15 Faellen 0, keine spaetere Vollendung dadurch. KI
   (Tessa/Netz, Loeser exakt) 65 Vollendungen, Abweichung in 29, Gewinn in 3 (+14, +1, +14), jedes
   Mal durch eine zweite Chip-Vollendung in derselben Phase. Grenzen: kleine Stichprobe; die
   gierige Wahl haengt von der Hand-Reihenfolge ab, die im Nachspiel nicht der Originalpartie
   entspricht (keine der 15 menschlichen Abweichungen weicht von JEDER Reihenfolge ab); Endwertung
   und Restwert der Chips nicht im Wertmass. Lesart: eine gezielte Wahl kann sich lohnen (KI-Faelle),
   in den menschlichen Logs ist das nicht zu sehen.
3. **Wo kostet Sampling die Punkte? GEMESSEN 2026-11-23** (`nosearch_match.py`, `entity-g1`
   Ep. 12 gegen sich selbst, Gegenseite argmax, je 1.000 Paare = 2.000 Partien, 200 Bloecke,
   Seed 20265401; Margin der wuerfelnden Seite in Punkten je Partie, Block-SE;
   Artefakte `evaluations/artifacts/nosearch_g1_temp_*.json`):

   | wuerfelt | Siege | Margin |
   | --- | --- | --- |
   | nur Tiling, T 1,0 | 46,5 % | -1,58 (0,39) |
   | nur Drafting, T 0,3 | 45,2 % | -2,36 (0,49) |
   | nur Drafting, T 0,5 | 39,4 % | -5,31 (0,51) |
   | nur Drafting, T 0,7 | 31,7 % | -10,05 (0,49) |
   | nur Drafting, T 1,0 | 19,9 % | -16,83 (0,45) |
   | ueberall, T 1,0 | 19,2 % | -17,34 (0,45) |

   Die Herleitung "der Verlust kommt aus dem Tiling" ist WIDERLEGT: das Drafting traegt ihn, mit
   einem langen Schwanz schlechter Zuege in der Policy; das Tiling kostet beim Wuerfeln wenig.
4. **Startpunkt fuers Tiling:** nach 3 nachrangig; (a) Vortraining auf Loeser-Zuege oder (b)
   KL-Anker zum Loeser nur bei Bedarf.
5. **Temperatur fuer P1:** je Phase. Vorschlag: Drafting 0,3-0,5, Tiling 1,0. GEBAUT
   2026-11-23: `ppo_train.py --temperature-tiling/--temperature-other`, Sampling, Update und
   KL-Anker nehmen je Entscheid dieselbe Phasen-Temperatur (`ppo_math.masked_log_probs` mit
   Tensor je Zeile, Test `test_temperature_per_row`). Probelauf `-pv`, Drafting 0,4, Tiling
   1,0, 2 Updates zu 16 Partien: lernende Seite 42,1 Punkte je Partie (vorher bei T 1 rund 18),
   Tiling-Kollisionen 0, Gesamt-Kollisionen 36 (Stapel-Slot, 1b); Laufzeit gebremst (GPU
   parallel vom Nutzer belegt, Netzanteil 30,1 s gegen 4,2 s frueher).
6. **Runde 5** (Frage 4 oben).
7. **P1 festschreiben** (Nutzer 2026-11-24: *"passt, P1 heute nacht starten"*; Vorregistrierung VOR dem Start in par.5/par.9): Startnetz `entity-g1` Epoche 12 (par.2a), Partien je Update als Reihe,
   Messung alle K Updates mit `nosearch_match` gegen das Startnetz plus Standard-Kennzahlen plus
   Tiling-Abweichung vom Loeser.

Wiedervorlagen (Nutzer 2026-11-23: "dann notier das fuer spaeter"):
- **Tiefe des eigenen Rueckgabeblocks im Eingang:** Abschnitte 15 und 18 von `features.rs`
  kodieren Typ und Design nur fuer die obersten 4 Positionen (`DOME_POOL_TOP_TYPES`,
  features.rs:103-107; Begruendung dort: Kuppelplatte hat vier Felder, Ziehung in dieser
  Groessenordnung; Designwahl, nicht gemessen; uebernommen in `PREREG_dome_return_order.md`
  Zeile 717). Mehr als 4 Positionen braucht es erst ab 6 gezogenen Platten; PPO-Probelauf
  2 x 32 Partien: 2/248 und 1/245 Stapelwahl-Zustaende (Histogramm
  `env_stack_slot_states_by_drawn` im PPO-Manifest). AUSLOESER: steigt die Zahl gezogener
  Platten in P1 merklich ueber 5, die Tiefe im optionalen Block der Entity-Linie erweitern.
- **Zusammensetzung des unbekannten Stapelrests:** ein zaehlender Spieler kennt sie (18
  Designs minus Auslage, Bretter, bekannte Bloecke); ob das Netz ein eigenes Merkmal dafuer hat,
  ist ungeprueft. AUSLOESER: in P1 zieht PPO bei aktivem Spezialfeld-Kriterium nicht anders
  als ohne.
- **Verdeckt gezogene Platte aus dem EIGENEN bekannten Block:** der eigene Rueckgabeblock liegt
  unten im Stapel, der unbekannte Teil oben (`state.rs:75-80`, `dome_pool_known_blocks` = Suffix
  des Pools); man zieht ihn also erst, wenn das unbekannte Praefix aufgebraucht ist. Dann kennt der
  Spieler die gezogene Platte genau, das Netz in BatchEnv aber nicht: die Maske verdeckt sie
  (1e), Abschnitt 18 zeigt nur den Rest des Blocks, der Block zeigt Vorderseiten erst nach
  "stop". Haeufigkeit ungemessen (Herleitung: selten, spaet in der Partie). AUSLOESER: in P1
  zaehlen, wie oft aus einem eigenen bekannten Block gezogen wird; bei Bedarf in BatchEnv beim
  Ziehen merken, welche Platten bekannt waren, und deren Vorderseiten schon vor "stop" zeigen.
  Nutzer 2026-11-23: *"implementiere gleich die saubere loesung"*. GEBAUT 2026-11-24: BatchEnv
  merkt beim Ziehen die Herkunft der obersten Platte (`top_of_pool_returner`); Platten aus dem
  eigenen Block stehen vor "stop" in eigenen Plaetzen des Blocks (516-879, nach tile_id, damit kein
  Rang ueber unbekannte Platten leckt) und behalten ihr Masken-Bit. Block jetzt 880 Werte, Breiten
  1768/1816; `entity-g1-pv` neu (888 -> 1768, Logits/Values identisch an 512 Zustaenden; altes
  1404er Netz als `models/alphazero_entity-g1-pv_w1404.pth` umbenannt, Loeschen nur mit
  Freigabe). Haeufigkeit NICHT selten (Einheit Ziehungen): Zufallspartien 145/1.506 aus eigenem
  Block (148 aus fremdem), PPO-Probelauf 141/639 und 168/611. Abnahme: Zwillinge (60 hergestellte
  Zustaende) unbekannt gleich, bekannt verschieden in allen vier Breiten; `cargo test --release`
  881 gruen; Paritaet GRUEN (`batch_env_parity_knownplates.json`); Anker GRUEN; PPO-Probelauf
  Kollisionen 0. Eintrag in `docs/architecture_reference.md` (Informationsvernichtung).

Verdachtsfaelle, gemeldet, nicht bearbeitet:

**Nutzer-Entscheid 2026-11-24 zu den Tessa-Befunden** (Startplatzierungs-Priors aus Gegnersicht,
unten; Lecks im Suchpfad bei Stapelziehungen, 1f): *"an dem brauchst nix fixen. ziel wird es sein
tessa abzusetzen mit dem entity netz und ppo"*. Beide bleiben dokumentiert und werden NICHT
behoben; Tessa bleibt unveraendert.

- **Startsetzung, Rotation blind?** In BatchEnv ist die Startsetzung zweistufig (Slot, dann
  Rotation, `pending_start`); `write_observation` scheint die gewaehlte Platte/den Slot nicht zu
  kodieren (`batch_env.rs:507-541`, Pruefung durch Agent laeuft).
- **Startplatzierungs-Priors aus Gegnersicht (Suchpfad, Tessa):** `start_placement_priors`
  bewertet auf `root_state` mit `current_player` = Startspieler (`net_mcts.rs:9588, 9628`), die
  Planes lesen `current_player` (`features.rs:1871`), der Nicht-Startspieler setzt aber zuerst
  (`self_play.rs:2119-2121`). Regel vom Nutzer bestaetigt (2026-11-23: "die erste
  kuppelplatte setzt der andere spieler"). Nachgelesen: `start_placement_priors` ruft
  `features_for_net(net, root_state)` ohne Sichtwechsel (`net_mcts.rs:9481`); der Record der
  Startsetzung schreibt `player` = `current_player` = Startspieler, auch wenn der
  Nicht-Startspieler setzt (`self_play.rs:2117`, `2275`). Folge (Herleitung): bei
  `start_by_search` (Tessa-Spec 1) lernt das Netz die Startwahl des Nicht-Startspielers aus
  der Sicht des Gegners, und die Suche nutzt diese Priors wieder. Symmetrischer Defekt,
  NICHT gemessen. BatchEnv ist nicht betroffen (`write_observation` nimmt die Sicht des
  Setzenden, Test `start_observation_uses_actor_perspective`). Fuer weitere ueberwachte
  Generationen der Entity-Linie muesste der Record VOR der Erzeugung korrigiert werden.
  Tessa bleibt unberuehrt; Nutzer-Entscheid.
- **pre-commit-Hook:** Kommentar verspricht unter 3 s, gemessen 17-56 s fuer 651 Tests; ein
  Commit ist damit echte Nebenlast neben Messungen.

## par.9 ERGEBNIS

### par.9.1 P0 abgenommen (2026-11-23)

Bau: `engine/src/batch_env.rs` (`#[pyclass] BatchEnv`, alle Phasen ueber Aktions-IDs),
`tools/ppo/` (`batch_env_api.py`, `ppo_math.py`, `ppo_train.py`), Tests
`tools/tests/test_ppo_math.py` und 5 Rust-Tests in `batch_env.rs`. Die Beobachtung ist der
Netzeingang der Engine (`state_to_planes_direct`/`state_to_features_direct`); BatchEnv baut
KEINE neue Mischstelle (grep `shuffle` in `batch_env.rs`: leer), kein Eintrag in
`docs/architecture_reference.md` noetig.

- **(a) Paritaet** (`tools/probes/batch_env_parity.py --games 100`, Artefakt
  `evaluations/artifacts/batch_env_parity.json`): 100 Partien, 14.598 Zustandsvergleiche, 0
  Abweichungen; 0 abgeschnitten, 157,5 Entscheide je Partie. GRUEN.
- **(b) Legalitaetsmaske** (derselbe Lauf): 14.498 Masken gegen `valid_actions`, 0 Abweichungen.
  GRUEN.
- **(c) Durchsatz** (`tools/probes/batch_env_throughput.py`, 256 Umgebungen, alle Kerne, Artefakt
  `evaluations/artifacts/batch_env_throughput.json`): Zufallszuege 269.541 Partien/h (1.024
  Partien, 14 s); Netz `entity-g1_brierbest` auf cuda ohne Suche 143.628 Partien/h (1.024
  Partien, 26 s, davon Umgebung 18 s, Netz 7 s). Zum Vergleich volle Partien mit Suche @400, 10
  Threads: rund 24,6 s je Partie in der Diagnose-Arena Entity gegen Tessa
  (`PREREG_entity_attention_architecture.md` par.12), also rund 146 Partien/h; Faktor rund
  1.000 (Herleitung aus zwei verschiedenen Laeufen, nicht gepaart gemessen).
- **Anker-Invarianz** nach dem Wheel-Bau: Drift gegen `hv4_anchor` GRUEN, 1.763 Schritte
  (`evaluations/artifacts/anchor_v2_drift_live_wheel_20261123_batchenv.json`).
- **Probelauf** `ppo_train.py --n-envs 16 --updates 2` ab `entity-g1_brierbest`: laeuft durch,
  je Update 3,3 s, Entropie 1,230/1,231, approx_kl 0,0077/0,0045 (Grundmenge je Update 16
  Partien, 1.946 bzw. 1.773 Entscheide der lernenden Seite). Nur Mechanik, keine Aussage.

Folge: P1 kann gebaut werden; offen vor P1 sind die Partienzahl (aus dem Durchsatz), das
Startnetz (gemessen: Epoche 12, par.2a) und die Chip-Wahl im Tiling (in BatchEnv
gierig, im Loeser exakt; Aktions-ID verliert `space_index`).

### par.9.2 P1 Lauf 1: die Kurve STEIGT (2026-11-24)

Lauf `tools/chains/ppo_p1_run1.ps1` wie in par.5 vorregistriert (Startnetz
`models/alphazero_entity-g1-pv.pth`, 256 Partien je Update, 300 Updates = 76.800 Partien,
Drafting-Temperatur 0,4, Tiling 1,0, Pool-Gegner 0,4). Artefakte
`evaluations/artifacts/ppo_p1_run1/` (Manifest `ppo_manifest.json`, Messungen
`match_uXXXXX_vs_start.json`). 0 abgeschnittene Partien, 0 ID-Kollisionen in allen 300 Updates,
kein Fruehstopp.

**Messung** (`nosearch_match.py`, beide Seiten argmax ohne Suche, je 1.000 Paare = 2.000 Partien
mit Sitztausch, 200 Bloecke zu 5 Paaren, Seed 20265401; Grundmenge Partien, Einheit Anteil
gewonnener Partien bzw. Punkte je Partie und Seite):

| Schnappschuss | Partien PPO:Start | Anteil | Block-z | Punkte PPO | Punkte Start | Margin (Block-SE) |
| --- | --- | --- | --- | --- | --- | --- |
| u00049 | 1591:409 | 0,7955 | +30,62 | 47,47 | 30,83 | +16,64 (0,49) |
| u00099 | 1649:351 | 0,8245 | +36,71 | 49,43 | 29,97 | +19,45 (0,53) |
| u00149 | 1663:337 | 0,8315 | +41,73 | 50,26 | 30,01 | +20,25 (0,47) |
| u00199 | 1698:302 | 0,8490 | +42,22 | 51,06 | 29,33 | +21,73 (0,47) |
| u00249 | 1704:296 | 0,8520 | +40,96 | 52,18 | 29,71 | +22,46 (0,47) |
| u00299 | 1711:289 | 0,8555 | +45,09 | 52,46 | 29,57 | +22,89 (0,47) |

**Verdikt nach Leseregel par.5: STEIGT** (alle sechs Schnappschuesse ueber +2,0). Die P1-STOP-Regel
par.6 greift nicht. Der Zuwachs flacht ab: von u00049 nach u00149 +3,6 Prozentpunkte, von u00149
nach u00299 +2,4.

**Was das NICHT belegt:**
- Gegner war nur das Startnetz, und das sass waehrend des ganzen Laufs im Pool (par.5). Ein Teil
  des Vorsprungs kann gezielte Ausnutzung genau dieses Gegners sein. Hinweis darauf (Herleitung,
  nicht gepaart gemessen): das Startnetz holt hier rund 30 Punkte je Partie; gegen gewuerfelte
  Kopien seiner selbst (Temperaturmessung par.8a Punkt 3, `evaluations/artifacts/nosearch_g1_temp_*.json`,
  Seite B argmax) holte es 41,5-43,7, die Kopie mit Tiling-Temperatur 1 als staerkste davon 39,9.
  Der Vorsprung kommt also nicht nur aus eigenen Mehrpunkten, sondern zu einem grossen Teil aus
  Punkten, die dem Startnetz fehlen.
- Ohne Suche gegen ohne Suche. Ob das Netz als Prior/Value in MCTS gegen Tessa traegt, beantwortet
  erst P3.
- Tiling-Abweichung vom Loeser und die Punkte daraus (par.5/par.6 Tiling-Befund): nicht gemessen,
  das Vergleichswerkzeug fehlt (par.5, Baupunkt vor P2).

**Manifest, Mittel je 25 Updates** (Grundmenge je Update 256 Partien, Einheit je Update; Entropie
und KL je Entscheidung der lernenden Seite unter der Spieltemperatur):

| Updates | Entropie | KL zum Anker | Punkte Lerner | Margin Lerner | Stapelziehungen | davon eigener Block | fremder Block | Sieganteil gegen Start im Training |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0-24 | 0,575 | 0,112 | 33,83 | +0,65 | 4.664 | 1.157 | 756 | 1.234/2.127 |
| 100-124 | 0,497 | 1,356 | 44,55 | +3,02 | 2.057 | 304 | 144 | 276/339 |
| 200-224 | 0,447 | 1,977 | 48,03 | +1,81 | 1.513 | 150 | 65 | 282/329 |
| 275-299 | 0,449 | 2,145 | 48,77 | +1,99 | 1.460 | 139 | 48 | 316/354 |

- Entropie faellt von 0,575 auf 0,45 und bleibt ab Update 200 stehen; kein Zusammenbruch, der
  Zusatz "Start aus Korpus-Stellungen" (par.5) ist damit nicht ausgeloest.
- KL zum Anker steigt auf rund 2,1 nats je Entscheidung, nachdem das Ankergewicht ab Update 50 null
  ist: das Netz entfernt sich weit vom Tessa-Prior.
- Stapelziehungen je Update fallen auf rund ein Drittel; Histogramm der gezogenen Platten in
  Stapelwahl-Zustaenden Update 0 gegen 299: 763 gegen 1.051 Zustaende mit 1 gezogener Platte, 191
  gegen 12 mit 13. Das Netz zieht seltener und kuerzer. Ob das richtig ist oder eine Luecke des
  Startnetzes ausnutzt, ist offen.
- Tiling-Entscheide (rund 5.800 bis 6.300 je Update) und Chip-Stufen-Entscheide (rund 2.600 bis
  2.700) bleiben in derselben Groessenordnung; nicht gierige Chip-Aufteilungen rund 750 von 1.200
  je Update, ohne Trend.
- Der Sieganteil gegen das Startnetz im Training (Lerner sampelt, Startnetz sampelt mit 0,4)
  steigt von 58 % auf rund 89 %; die Messung argmax gegen argmax liegt darunter (85,6 %).

**Standard-Kennzahlen (CLAUDE.md):** eigene Punkte und Margin stehen oben. Reihen-, Spalten- und
Strafleistenauslastung sowie Punkte je Wertungsplatte liefert BatchEnv nicht, weil es keine
Partie-Logs schreibt (par.5); das bleibt Baupunkt vor P2.

**Laufzeit:** Training 6.256,7 s Wanduhr (cpu 24.502 s, alle Kerne, 20,9 s je Update, 0,0815 s je
Partie; Umgebung 1.646 s, Netz 2.714 s, Update 1.860 s). Jede Messung 65-70 s fuer 2.000 Partien
(0,033 s je Partie). Mit 512 Partien je Rollout in der Messung gegen 256 im Training ist die
Messung je Partie schneller (nur Vorwaertsrechnung, kein Update).

### par.9.3 P1 Lauf 2: 512 Partien je Update, GLEICH (2026-11-24)

Lauf `tools/chains/ppo_p1_run2.ps1` wie in par.5 vorregistriert (512 Partien je Update, 150
Updates = 76.800 Partien, Fristen in Partien gleich Lauf 1). Artefakte
`evaluations/artifacts/ppo_p1_run2/`. 0 abgeschnitten, 0 ID-Kollisionen, kein Fruehstopp.

**Messung** (wie par.9.2: argmax ohne Suche, je 1.000 Paare = 2.000 Partien, 200 Bloecke zu 5
Paaren, Seed 20265401; Spalte "Partien" = gespielte Trainingspartien bis zum Schnappschuss):

| Schnappschuss | Partien | PPO:Start | Anteil | Block-z | Punkte PPO | Punkte Start | Margin (Block-SE) | Lauf 1 bei gleicher Partienzahl |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| u00024 | 12.800 | 1565:435 | 0,7825 | +29,50 | 47,83 | 31,76 | +16,07 (0,48) | 0,7955 |
| u00049 | 25.600 | 1613:387 | 0,8065 | +31,20 | 49,43 | 31,82 | +17,61 (0,51) | 0,8245 |
| u00074 | 38.400 | 1667:333 | 0,8335 | +40,15 | 50,23 | 30,94 | +19,30 (0,46) | 0,8315 |
| u00099 | 51.200 | 1655:345 | 0,8275 | +35,54 | 51,92 | 30,80 | +21,12 (0,52) | 0,8490 |
| u00124 | 64.000 | 1705:295 | 0,8525 | +43,62 | 52,75 | 30,59 | +22,16 (0,46) | 0,8520 |
| u00149 | 76.800 | 1713:287 | 0,8565 | +44,52 | 52,99 | 30,43 | +22,56 (0,48) | 0,8555 |

**Direkter Vergleich der Endstaende** (`match_run2_u00149_vs_run1_u00299.json`): Lauf 2 gegen
Lauf 1 1030:970 Partien (0,5150), Block-z +1,34, Punkte 51,24 gegen 50,30, Margin +0,94 (Block-SE
0,52).

**Verdikt nach Leseregel par.5: GLEICH** (|z| < 2,0). Nach der Regel bleibt Lauf 1 (256 je Update)
das Rezept. Nebenbefund, kein Teil der Leseregel: Lauf 2 brauchte fuer dieselben 76.800 Partien
4.852,5 s Wanduhr gegen 6.256,7 s (-22 %; Umgebung 1.426 gegen 1.646 s, Netz 1.597 gegen 2.714 s,
Update 1.801 gegen 1.860 s). Der Gewinn sitzt im Netzaufruf (groessere Stapel auf der GPU). Nutzer-
Entscheid 2026-11-24 ("512, schneller"): P2 laeuft mit 512 je Update (par.5).

**Manifest** (Grundmenge je Fenster 12 Updates = 6.144 Partien; Stapelziehungen auf 256 Partien
umgerechnet, damit mit par.9.2 vergleichbar): Entropie 0,575 (Updates 0-11) -> 0,472 (137-149);
KL zum Anker 0,089 -> 1,770; Punkte Lerner 33,9 -> 49,1; Stapelziehungen je 256 Partien 4.862 ->
1.376, davon eigener Block 1.265 -> 114, fremder 814 -> 30. Gleiches Bild wie Lauf 1.

**Nebenbefund zur Ausnutzungsfrage aus par.9.2:** im direkten Vergleich holen beide PPO-Netze rund
50-51 Punkte je Partie, das Startnetz gegen sie rund 30. Zwei PPO-Staende halten sich gegenseitig
also nicht so niedrig wie das Startnetz; das ist mit "das Startnetz ist schwaecher" ebenso
vereinbar wie mit "das Startnetz wird gezielt ausgenutzt" und entscheidet die Frage nicht.

**Standard-Kennzahlen:** wie par.9.2 (nur Punkte und Margin; BatchEnv schreibt keine Partie-Logs).

**Laufzeit:** Training 4.852,5 s (cpu 22.948 s, alle Kerne, 32,4 s je Update, 0,0632 s je Partie).
Messungen je 2.000 Partien wie par.9.2.

### par.9.4 Werkzeug-Abnahme am Endstand von Lauf 1: Standard-Kennzahlen und Tiling gegen den Loeser (2026-11-24)

Bau und Abnahme-Plan: par.5 (P2, "Baupunkte gebaut"). Geprueft vor der Messung: Rust-Suite 887
Tests gruen (darin `solver_tiling_ids_reproduce_direct_solver_tiling`: 24 Partien, 120
Tiling-Phasen, 187 Chip-Stufen-Entscheide, Brett nach jeder Phase gleich der direkten Anwendung
der Loeser-Schritte), Paritaet GRUEN (100 Partien), Anker-Drift GRUEN
(`anchor_v2_drift_live_wheel_20261124_solverarm.json`). Artefakte unter
`evaluations/artifacts/ppo_p1_run1/accept_u00299_*`.

**(i) `ppo_u00299` gegen das Startnetz mit Logs** (1.000 Paare, argmax, Seed 20265401): 1711:289,
Block-z +45,09, Punkte 52,46 gegen 29,57 -- Partie fuer Partie dasselbe Ergebnis wie die Messung
ohne Logs in par.9.2. Das Mitschreiben aendert also kein Spiel.

Standard-Kennzahlen (`nosearch_standard_metrics.py`; Grundmenge 2.000 Partien, Einheit je Partie
und Seite, Differenz je Paar gemittelt, SE ueber 200 Bloecke zu 5 Paaren; Gegenprobe Spalten und
Zeilen gegen die Endwertung ohne Verstoss):

| Kennzahl | PPO u00299 | Startnetz | Differenz (Block-SE) |
| --- | --- | --- | --- |
| 1 Reihen: volle Brettzeilen / Zeilen >= 4 | 0,034 / 1,97 | 0,116 / 1,69 | -0,08 (0,01) / +0,28 (0,02) |
| 1 Reihen: Steinnahmen auf Musterreihe 1 / 5 / Strafleiste | 4,55 / 6,31 / 0,69 | 4,07 / 7,03 / 0,94 | +0,48 / -0,73 / -0,25 |
| 2 Spalten: volle / max. Hoehe / >= 4 | 0,861 / 5,57 / 2,17 | 0,424 / 5,10 / 2,04 | +0,44 (0,02) / +0,47 (0,02) / +0,13 (0,02) |
| 3 Strafleiste: Strafpunkte / Ueberlauf-Ereignisse | 11,01 / 4,24 | 14,58 / 4,36 | -3,57 (0,24) / -0,12 (0,06) |
| 4 Wertungsplatten gesamt | 6,59 | 3,94 | +2,65 (0,20) |
| 5 eigene Punkte | 52,46 | 29,57 | +22,89 (0,47) |
| 6 Margin | +22,89 | -22,89 | |

Je Kriterium (Mittel ueber die Seiten, in denen es aktiv war, n 712-784): Vertikale Reihen 6,54
gegen 3,18; Eckplatten 8,08 gegen 6,67; Spezialfelder -8,85 gegen -11,99; Aeussere Felder 9,82
gegen 9,50; Mehrfarbige Felder 1,48 gegen 2,20; Horizontale Reihen 0,11 gegen 0,43; Diagonale und
Farbenreiche Reihen beide nahe 0. Tiling-Punkte je Runde: PPO in allen fuenf Runden vorn, Runde
4-5 zusammen 30,01 gegen 23,98 (+6,03, Block-SE 0,23).

Loeser-Uebereinstimmung (Haupt-Tiling-Entscheide ohne Chip-Einzelwahlen, Gleichstaende als
Abweichung gezaehlt): PPO 13.291 von 19.649 = 67,6 % (Runde 1-5: 50,0 / 64,3 / 68,3 / 75,8 /
65,7 %), Startnetz 6.877 von 16.063 = 42,8 %. Das Startnetz hatte fuer Tiling-IDs nie ein
Policy-Ziel (Kopf von `nosearch_match.py`); PPO hat das Tiling also deutlich in Richtung Loeser
gelernt, ohne ihn je als Ziel zu sehen.

**(ii) dasselbe Netz, eigenes Tiling gegen Loeser-Tiling** (Drafting beidseitig `ppo_u00299`,
1.000 Paare): 978:1022 fuer das eigene Tiling (0,4890), Block-z -1,18; Punkte 49,67 gegen 50,91,
Differenz -1,24 (Block-SE 0,40). Tiling-Punkte Runde 4-5: 29,438 gegen 29,445, Differenz -0,007
(Block-SE 0,201, 95-%-Intervall rund -0,40 bis +0,39).

**Verdikt nach Leseregel par.6/par.5 (ii): kein Befund fuer das gelernte Tiling** (Intervall
schliesst 0 ein). Das gelernte Tiling holt in Runde 4-5 so viele Punkte wie der Loeser. Insgesamt
liegt es knapp darunter: -1,24 Punkte je Partie, auf Block-Ebene rund 3 SE, die Siegquote ist
nicht signifikant verschieden. Der Rueckstand sitzt in Runde 1 (Tiling-Punkte -0,25, Block-SE
0,01) und in den Wertungsplatten (-0,71, Block-SE 0,16; Mehrfarbige Felder 2,15 gegen 3,40,
Vertikale Reihen 6,19 gegen 6,79). Uebereinstimmung des eigenen Tilings mit dem Loeser in diesem
Lauf 66,6 %.

**Einordnung:** der Loeser ist netzlos (Heuristik-Pfad), nicht Tessas Tiling mit Netz-
Stichentscheid. Seitenarm T (Tiling ueber das Netz statt den Loeser) hat damit seinen ersten
Messpunkt: nach 76.800 PPO-Partien gleichauf in Runde 4-5, knapp darunter gesamt.

**Laufzeit:** je Match 101-104 s fuer 2.000 Partien (0,050-0,052 s je Partie, alle Kerne,
Netz cuda), gegen 65-70 s ohne Logs und Loeser-Abfragen (par.9.2). Auswertung
`nosearch_standard_metrics.py` einkernig, Laufzeit im Bericht-JSON.

### par.9.5 P2 langer Lauf: STEIGT bis u949, zuletzt flach; gelerntes Tiling schlaegt den Loeser (2026-11-24)

Durchfuehrung wie in par.5 (P2) vorregistriert. Training `tools/chains/ppo_p2.ps1`, Updates
150-949 (800 Updates, 409.600 Partien, insgesamt 486.400), Manifest
`evaluations/artifacts/ppo_p2/ppo_manifest.json`: Wanduhr 28.208 s (35,3 s je Update, 0,069 s je
neuer Partie; Umgebung 8.896 s, Netz 9.478 s, Update 9.665 s). Kein abgeschnittenes Spiel.
Entropie je Update von 0,465 (Update 150) auf 0,406 (Update 949), Minimum 0,398: der Waechter
(0,30) hat nicht angeschlagen. Messkette `tools/chains/ppo_p2_measure.ps1`, 17:07-17:57 (50 min,
26 Matches plus 4 Auswertungen), exklusiv nach dem Trainingsende.

Grundmenge je Match 2.000 Partien (1.000 Paare, argmax, Seed 20265401), Einheit Partie bzw.
Punkte je Partie; Block-z und Block-SE ueber 200 Bloecke zu 5 Paaren. Artefakte
`evaluations/artifacts/ppo_p2/match_uXXXXX_vs_{p1end,prev,start}.json`.

| Stand | gegen P1-Endstand u00299 | gegen vorigen Messpunkt | gegen Startnetz |
| --- | --- | --- | --- |
| u00249 | 0,5685 (z +6,34; +4,71 Pkt) | 0,5525 (z +4,31; +2,71) gegen run2/u00149 | 0,8570 (z +44,95; +22,50) |
| u00349 | 0,5980 (+8,81; +5,25) | 0,5590 (+5,51; +3,02) | 0,8630 (+47,08; +24,35) |
| u00449 | 0,6320 (+10,96; +7,55) | 0,5670 (+6,55; +3,72) | 0,8925 (+48,95; +26,53) |
| u00549 | 0,6475 (+13,35; +8,77) | 0,5265 (+2,58; +2,02) | 0,8900 (+57,67; +26,21) |
| u00649 | 0,6690 (+15,95; +10,05) | 0,5305 (+3,04; +1,57) | 0,8975 (+55,40; +27,21) |
| u00749 | 0,6950 (+16,78; +11,44) | 0,5375 (+3,13; +2,01) | 0,9095 (+61,03; +27,48) |
| u00849 | 0,7065 (+23,54; +12,19) | 0,5245 (+2,16; +0,99) | 0,9060 (+61,53; +28,72) |
| u00949 | 0,7105 (+20,62; +12,59) | 0,5065 (+0,56; +0,01) | 0,9115 (+66,08; +29,37) |

**Verdikt nach Leseregel par.5 (P2): STEIGT.** Alle acht Staende liegen gegen den P1-Endstand
ueber Block-z +2,0, monoton steigend. PLATEAU ist formal NICHT erreicht (verlangt zwei
aufeinanderfolgende Vergleiche "gegen den vorigen" mit |z| < 2,0; u00849 +2,16, u00949 +0,56),
der Zuwachs je 51.200 Partien faellt aber von rund +3 Punkten (bis u00449) auf rund +1 und
zuletzt 0. Staerkster Stand: u00949 (gegen den P1-Endstand knapp vor u00849, direkt gegen
u00849 nicht unterscheidbar). Eigene Punkte in den Partien gegen den Vorstand: 54,2 (u00249) auf
58,0 (u00949).

**Standard-Kennzahlen gegen das Startnetz** (`accept_u00{549,949}_vs_start_{logs,metrics}.json`;
Grundmenge 2.000 Partien, Einheit je Partie und Seite; Differenz Block-SE; Gegenproben Spalten und
Zeilen ohne Verstoss). Zum Vergleich P1-Endstand u00299 aus par.9.4:

| Kennzahl | u00299 | u00549 | u00949 | Startnetz (u00949-Match) |
| --- | --- | --- | --- | --- |
| eigene Punkte / Margin | 52,46 / +22,89 | 55,82 / +26,21 | 58,61 / +29,37 (SE 0,45) | 29,24 |
| volle Spalten / max. Hoehe | 0,861 / 5,57 | 0,740 / 5,46 | 0,799 / 5,51 | 0,431 / 5,08 |
| Zeilen >= 4 / volle Zeilen | 1,97 / 0,034 | 2,14 / 0,037 | 2,26 / 0,068 | 1,67 / 0,104 |
| Strafpunkte / Ueberlauf-Ereignisse | 11,01 / 4,24 | 11,58 / 4,41 | 11,45 / 4,35 | 15,25 / 4,58 |
| Wertungsplatten gesamt | 6,59 | 6,38 | 6,99 | 3,95 |
| Tiling-Punkte Runde 4-5 | 30,01 | 31,98 | 33,41 | 23,71 |

Je Kriterium u00949 gegen Startnetz (n 712-784 Seiten): Vertikale Reihen 6,67 gegen 2,87,
Mehrfarbige Felder 3,62 gegen 1,96, Spezialfelder -8,92 gegen -11,69, Eckplatten 6,83 gegen 6,66,
Aeussere Felder 9,75 gegen 9,71, Horizontale Reihen 0,16 gegen 0,39. Steinnahmen: weg von den
Musterreihen 5 und 6 (-1,41 / -1,47 gegen das Startnetz), hin zu 2 und 3 (+1,13 / +1,23). Die
vollen Spalten liegen in P2 UNTER dem P1-Endstand (0,80 gegen 0,86, verschiedene Grundmengen,
jeweils gegen das Startnetz); der Punktezuwachs kommt aus dem Tiling und den Mehrfarbigen Feldern.

**Eigenes Tiling gegen Loeser-Tiling** (Drafting beidseitig derselbe Stand, wie par.9.4 (ii);
`accept_u00{549,949}_own_vs_solver_{tiling,metrics}.json`):

| Stand | Siegquote eigenes Tiling | Punkte-Differenz (Block-SE) | Tiling R4-5 (Block-SE) | Wertungsplatten | R1 Tiling | Uebereinstimmung mit Loeser |
| --- | --- | --- | --- | --- | --- | --- |
| u00299 (par.9.4) | 0,4890 (z -1,18) | -1,24 (0,40) | -0,007 (0,201) | -0,71 | -0,25 | 66,6 % |
| u00549 | 0,5225 (z +2,32) | +0,81 (0,39) | +1,54 (0,22) | -0,71 (0,15) | -0,35 | 63,9 % |
| u00949 | 0,5200 (z +2,03) | +1,42 (0,43) | +2,90 (0,21) | -0,74 (0,16) | -0,44 | 61,4 % |

**Verdikt Tiling-Befund (Leseregel par.6, "P1 Tiling-Befund"): POSITIV fuer Seitenarm T.** Ab
u00549 weicht das gelernte Tiling haeufiger vom netzlosen Loeser ab (Uebereinstimmung 66,6 ->
61,4 %) und holt dabei in Runde 4-5 mehr Punkte, an u00949 +2,90 je Partie (95-%-Intervall rund
+2,5 bis +3,3, Block-Ebene); die Siegquote liegt knapp signifikant darueber. Es verschenkt dafuer
weiter Wertungsplatten (Mehrfarbige Felder 3,93 gegen 5,76) und Runde-1-Punkte. Einordnung wie
par.9.4: der Loeser ist der netzlose Heuristik-Pfad, nicht Tessas Tiling.

**Einordnung zu P3:** par.1/par.5 sahen P3 bis hierher als Netz IN der Suche gegen Tessa @400
vor. Das widersprach der Leitidee der Entity-Linie (Nutzer 2026-11-22: *"suche raus, gpu lastig
fahren, tiling im netz beruecksichtigen"*); P3 ist am selben Tag auf "PPO-Netz ohne Suche gegen
Tessa @400" umgestellt (par.5, par.6), VOR jeder P3-Partie.

**Laufzeit:** Matches ohne Logs 89-114 s je 2.000 Partien (0,045-0,057 s je Partie, alle Kerne,
Netz cuda), mit Logs plus Loeser 98-111 s; Kennzahlen-Auswertung 6,2-6,5 s einkernig.

### par.9.6 P3-Diagnose: u949 ohne Suche gegen Tessa @400, untere Schranke (2026-11-24)

Durchfuehrung wie in par.5 (P3, Diagnose) vorregistriert: `tools/ppo/nosearch_match.py --b-tessa
--sprt`, A = `ppo_p2/ppo_u00949.pth` ohne Suche (argmax), B = Tessa
(`alphazero_v35-b16_brierbest.onnx`, Spec `v35-b16_brierbest.spec.json`, 400 Sims, c_puct 1,5),
gepaart mit Seitentausch, Blockgroesse 5, SPRT p0 0,5 / p1 0,65, alpha = beta = 0,05, Deckel 200
Paare, Arena-Seeds 20265601 und 20265602 (vorher gegrept, unbenutzt), 40 Umgebungen. Artefakte
`evaluations/artifacts/ppo_p2/p3_diag_u00949_vs_tessa_seed{20265601,20265602}{,_metrics}.json`.

| Seed | Paare | A : B | A fegt / B fegt / geteilt | LLR | Punkte A / B | Margin (Block-SE) |
| --- | --- | --- | --- | --- | --- | --- |
| 20265601 | 10 | 0 : 20 | 0 / 10 / 0 | -3,57 | 52,70 / 76,75 | -24,05 (0,05) |
| 20265602 | 15 | 5 : 25 | 0 / 10 / 5 | -3,57 | 52,37 / 70,23 | -17,87 (4,53) |
| gepoolt | 25 | 5 : 45 | 0 / 20 / 5 | | 52,50 / 72,84 | -20,3 (beschreibend) |

**Verdikt: untere Schranke in beiden Seeds** (nach 2 bzw. 3 Bloecken). Das PPO-Netz ohne Suche
spielt nicht auf dem Niveau p1 gegen Tessa; die volle Arena entfaellt (par.5), kein GO nach par.6.
Laut par.6: das Netz ersetzt Tessa noch nicht, Weiteres Nutzer-Entscheid. Block-z ist bei Seed
20265601 nicht definiert (alle Bloecke 0 %, Streuung 0), bei Seed 20265602 -10,0 (3 Bloecke).

**Werkzeugfehler, behoben vor der Auswertung:** `--sprt` verwarf die Paare hinter dem Stopp-Block
bei Siegquote und Punkten, liess aber ihre Partie-Logs im Artefakt; die Standard-Kennzahlen lasen
damit 40 statt 20 bzw. 30 Partien. Behoben in `nosearch_match.py` (Logs werden mitgekuerzt), die
beiden Artefakte nachtraeglich auf `pair_index < pairs` gefiltert (Feld `games_filter_note`), die
Kennzahlen danach neu gerechnet. Die Zahlen hier sind die gefilterten.

**Standard-Kennzahlen** (gepoolt ueber beide Seeds, Grundmenge 50 Partien = 25 Paare, Einheit je
Partie und Seite, Gewichte 20/30 Partien; Gegenproben Spalten und Zeilen ohne Verstoss; je Seed mit
Block-SE in den Bericht-JSONs):

| Kennzahl | u949 ohne Suche | Tessa @400 | Differenz |
| --- | --- | --- | --- |
| eigene Punkte / Margin | 52,5 / -20,3 | 72,8 / +20,3 | -20,3 |
| Wertungsplatten gesamt | 7,4 | 14,0 | -6,6 |
| Tiling-Punkte Runde 2-5 | | | rund -8,7 (Seed 1 -9,6, Seed 2 -8,2) |
| Strafpunkte / Ueberlauf-Ereignisse | 12,2 / 4,9 | 6,7 / 2,5 | +5,5 / +2,4 |
| volle Spalten / Spalten >= 4 | 0,58 / 2,02 | 1,46 / 2,80 | -0,88 / -0,78 |
| volle Zeilen / Zeilen >= 4 | 0,00 / 1,96 | 0,20 / 2,76 | -0,20 / -0,80 |

Je Kriterium (Mittel ueber die Seiten, in denen es aktiv war, n 10-28 Seiten): Eckplatten 5,9
gegen 11,3, Vertikale Reihen 5,7 gegen 10,2, Mehrfarbige Felder 2,4 gegen 5,4, Aeussere Felder
9,8 gegen 11,3, Spezialfelder -9,2 gegen -9,4. Der Rueckstand liegt damit in drei Posten von
aehnlicher Groesse: Wertungsplatten (vor allem Eckplatten, Vertikale Reihen und die vollen
Spalten dahinter), Tiling-Punkte in den Runden 2-5 und die Strafleiste. Direkt auf die
Strafleiste nimmt u949 nicht oefter als Tessa; die Strafpunkte kommen aus Ueberlaeufen (zu viele
Steine fuer die bediente Musterreihe). Die Stichprobe ist klein (25 Paare); die Kennzahlen sind
Richtung, keine Schaetzung mit enger Unsicherheit.

**Laufzeit:** je Seed rund 265-269 s fuer den ersten Stapel (40 Partien parallel, davon 20 bzw. 30
gewertet), also rund 6,7 s Wanduhr je Partie bei 40 Umgebungen; `laufzeit` im Artefakt.

### par.9.7 P3b-k: Top-3-Vorausschau schadet (2026-11-24)

Durchfuehrung wie in par.5 (P3b-k) vorregistriert: `nosearch_match.py --lookahead-a
--lookahead-top-k 3`, A = u00949 mit Vorausschau (beide Phasen), B = u00949 ohne, 1.000 Paare,
Blockgroesse 5, Seed 20265401, mit Logs. Artefakte
`evaluations/artifacts/ppo_p2/p3bk_u00949_top3_vs_plain{,_metrics}.json`. Entscheidungen mit
Vorausschau 153.062, ohne 26.890 (Startsetzung, Stapelzug, Chip-Stufe, erzwungene ausgenommen).

**Ergebnis:** 681:1319 fuer die Vorausschau (0,3405), Block-z -14,37 ueber 200 Bloecke; Punkte
49,84 gegen 60,38, Margin -10,54 (Block-SE 0,57). **Verdikt nach Leseregel par.6 (P3b-k): die
Vorausschau schadet.** Messung 2-k (gegen Tessa) entfaellt, wie vorregistriert (nur bei Block-z
> +2,0).

Standard-Kennzahlen (Grundmenge 2.000 Partien, je Partie und Seite, Differenz A - B mit Block-SE):

| Kennzahl | mit Top-3-Vorausschau | ohne | Differenz (Block-SE) |
| --- | --- | --- | --- |
| eigene Punkte / Margin | 49,84 / -10,54 | 60,38 / +10,54 | -10,54 (0,57) |
| Strafpunkte / direkt auf die Strafleiste | 13,90 / 1,66 | 12,42 / 1,10 | +1,48 (0,24) / +0,56 (0,04) |
| Ueberlauf-Ereignisse | 4,25 | 4,78 | -0,53 (0,07) |
| volle Spalten / Spalten >= 4 | 0,690 / 2,24 | 0,939 / 2,31 | -0,25 (0,03) / -0,06 (0,02) |
| volle Zeilen / Zeilen >= 4 | 0,089 / 2,23 | 0,054 / 2,37 | +0,04 (0,01) / -0,14 (0,02) |
| Wertungsplatten gesamt | 6,38 | 7,68 | -1,31 (0,21) |
| Tiling-Punkte Runde 2 / 3 / 4 / 5 | 8,6 / 11,7 / 14,5 / 17,3 | 10,2 / 13,5 / 16,1 / 17,9 | -1,6 / -1,8 / -1,6 / -0,7 |

Je Kriterium: Vertikale Reihen 5,71 gegen 7,87, Spezialfelder -10,47 gegen -9,12, die uebrigen
Kriterien innerhalb von 0,3 Punkten. Die Vorausschau tauscht also Ueberlaeufe (-0,53 Ereignisse)
gegen mehr bewusste Strafleisten-Nahmen und weniger volle Spalten; unter dem Strich verliert sie
in jeder Runde ab Runde 2 Tiling-Punkte.

**Einordnung `[HERGELEITET]`:** dasselbe Muster wie im Rauchtest ueber alle Zuege (par.5), nur
schwaecher: der Value-Kopf bewertet Folgestellungen schlechter, als die Policy die Zuege ordnet.
Er ist auf den Stellungen trainiert, die die eigene Policy erzeugt (PPO-Rollouts), und die
Unterschiede zwischen den Top-3-Zuegen liegen offenbar unter seiner Aufloesung oder in genau den
Stellungen, die er selten sieht. Ein Value-Kopf, der auch abweichende Zuege kennt (Ausfluege in
den Rollouts), waere die Voraussetzung, bevor eine Vorausschau wieder geprueft wird.

**Laufzeit:** 317,7 s fuer 2.000 Partien = 0,159 s je Partie (alle Kerne, Netz cuda), gegen
0,045-0,057 s ohne Vorausschau (par.9.5): Faktor rund 3 mit Top-3 (die Umgebung baut weiter alle
Folgestellungen), rund 9 im Rauchtest ueber alle Zuege.

### par.9.8 P5-Rauchtests: Belohnung eigene Punkte, vier Potential-Arme (2026-11-24/25)

Je Arm 40 Updates ab u00949 (u00950-u00989, 20.480 Partien), Rezept wie P2 plus `--reward points
--critic-warmup-updates 3`; danach u00989 gegen u00949 ohne Suche, 200 Paare, Blockgroesse 5, Seed
20265801 (fuer alle Arme gleich), argmax, Logs. Differenz A - B mit Block-SE ueber 40 Bloecke.
Artefakte `evaluations/artifacts/ppo_p5_smoke{,_penalty,_estimate,_hull}/`.

| Arm (Potential zusaetzlich zu Punkten + Platten) | Punkte | Strafpunkte | volle Spalten | Plattenpunkte | Siege |
| --- | --- | --- | --- | --- | --- |
| nichts | -0,55 (1,22) | +1,27 (0,42) | +0,10 (0,07) | +0,75 (0,49) | 0,448 |
| Strafe sofort | -0,65 (1,15) | +0,99 (0,56) | +0,18 (0,05) | +0,93 (0,44) | 0,463 |
| Rundenprojektion der Engine | **-4,46 (1,01)** | **+3,18 (0,48)** | -0,01 (0,06) | -0,01 (0,47) | 0,410 |
| Strafe sofort + Huelle 0,25 | **+1,48 (1,11)** | +1,57 (0,58) | **+0,25 (0,05)** | **+1,47 (0,37)** | 0,518 |

- **Kritiker lernt in allen Armen:** erklaerte Varianz gegen die Punkte-Returns von 0,16 (Update 1)
  auf 0,90-0,92 nach 40 Updates; unter der Sieg-Belohnung war der Wertkopf die Schwachstelle
  (par.9.6: u00949-Punktekopf in Runde 5 Korrelation 0,59). approx_kl stabil um 0,013.
- **Strafleiste:** steigt in jedem Arm gegen u00949. Die Verzoegerung der Strafe bis zum Rundenende
  (gemessen: im Median 6 eigene Logzeilen zwischen Strafleisten-Zug und Rundenende; lambda^k
  rund 0,73) erklaert davon hoechstens einen Teil: sofort verbucht sinkt der Anstieg nur von +1,27
  auf +0,99, innerhalb der SE. Offen, ob es ein Tausch gegen Plattenpunkte ist (dafuer spricht,
  dass Platten und Spalten in denselben Armen steigen) oder eine Schwaeche, die erst laengeres
  Training behebt.
- **Rundenprojektion verworfen:** 4,4 SE weniger Punkte und die hoechste Strafleiste; Ursache nicht
  untersucht `[UNGEPRUEFT]`. Kosten: 60 us je Partie und Aufruf, Rauchtest 2.130 s gegen 1.559 s
  (+37 %, nicht die vorher hergeleiteten +10 %).
- **Auswahl (Regel vor den Ergebnissen festgelegt, Chat 2026-11-25):** Hauptgroesse eigene Punkte;
  bei weniger als 1 SE Abstand entscheidet die niedrigere Strafleiste; kein Arm mehr als 2 SE unter
  u00949. Basis fuer den Huellen-Arm war danach "Strafe sofort" (gleiche Punkte wie "nichts",
  niedrigere Strafleiste); fuer den Langlauf gewinnt "Strafe sofort + Huelle 0,25" mit den hoechsten
  Punkten. Bei 200 Paaren ist keiner der Punkte-Unterschiede gegen u00949 signifikant; der Rauchtest
  belegt Funktion und Richtung, nicht Staerke.
- **Nicht gemessen:** das Huellenmass H am Partieende je Seite (fehlt in
  `nosearch_standard_metrics.py`); nachzuholen an den Langlauf-Messpunkten.
- **Pannen:** der Schaetzungs-Arm brach im ersten Kettenlauf beim Start ab, weil `ppo_train.py`
  waehrend der laufenden Kette um den Huellenparameter erweitert wurde und das alte Wheel ihn nicht
  kannte; Neustart nach dem Wheel-Bau, gleiches Rezept.

### par.9.9 P5-Langlauf: MEHR PUNKTE, Kurve steigt noch (2026-11-25)

Lauf wie par.5 P5 (Arm "Strafe sofort + Huelle 0,25", u00950-u01749, 409.600 Partien), Wanduhr
31.624 s = 8,8 h, rund 40 s je Update (Manifest `evaluations/artifacts/ppo_p5/ppo_manifest.json`;
je Partie dieses Laufs 0,077 s; der Manifest-Wert teilte bis 2026-11-25 durch die kumulierte Partienzahl der
Kette, in `ppo_train.py` behoben und in den Manifesten von P2 und P5 nachgerechnet). Messpunkte gegen u00949 ohne Suche, argmax, je 1.000 Paare = 2.000
Partien, Blockgroesse 5 (200 Bloecke), Seed 20265401, Logs; Differenz A - B je Partie und Seite, SE
ueber Bloecke (`measure_u*_vs_u949{,_metrics}.json`).

| Messpunkt | eigene Punkte A (Diff, SE) | Siege A | Strafpunkte (Diff, SE) | volle Spalten (Diff, SE) | Plattenpunkte (Diff, SE) | Tiling R4+5 (Diff, SE) |
| --- | --- | --- | --- | --- | --- | --- |
| u01149 | 63,57 (+1,12; 0,51) | 0,517 | 12,97 (+0,76; 0,23) | 1,31 (+0,40; 0,03) | 8,88 (+1,22; 0,19) | 36,11 (+0,99; 0,24) |
| u01349 | 65,90 (+2,32; 0,53) | 0,534 | 12,64 (+0,90; 0,21) | 1,37 (+0,46; 0,03) | 9,01 (+1,17; 0,20) | 37,10 (+2,02; 0,28) |
| u01549 | 67,21 (+2,76; 0,51) | 0,561 | 12,69 (+1,60; 0,22) | 1,38 (+0,41; 0,03) | 9,38 (+1,24; 0,19) | 37,23 (+2,31; 0,27) |
| u01749 | 69,70 (+6,25; 0,48) | 0,611 | 12,13 (+0,56; 0,21) | 1,44 (+0,50; 0,02) | 9,79 (+1,77; 0,18) | 38,22 (+3,26; 0,23) |

- **Leseregel par.6 P5:** alle vier Messpunkte > +2 SE, also MEHR PUNKTE; u01749 +6,25 Punkte
  (13 SE), Siegquote 0,611 (Block-z +10,4). Die Margin zum Gegner ist die Punktedifferenz (+6,25).
- **Kurve steigt noch:** auch die Trainingspunkte (Mittel der Lernseite, Temperatur 0,4) steigen
  bis zuletzt: 65,5 (u01149), 69,6, 70,5, 73,3 (u01749). Der Kritiker erklaert 0,94-0,96 der
  Varianz der Returns.
- **Strafleiste:** in allen Messpunkten hoeher als u00949 (+0,56 bis +1,60), ohne Trend; Ueberlauf-
  steine u01749 5,82 gegen 5,60. Das Huellenmass schuetzt also nicht vor der Strafleiste.
- **Platten je Kriterium (u01749 gegen u00949, Mittel ueber Seiten mit aktivem Kriterium):** Ecken
  9,10 gegen 7,28, vertikale Reihen 10,38 gegen 7,98, mehrfarbige Felder 5,41 gegen 4,05, aeussere
  Felder 10,36 gegen 9,77, Spezialfelder -9,80 gegen -8,31 (schlechter), diagonale, horizontale und
  farbenreiche Reihen fast null auf beiden Seiten.
- **Reihen und Spalten:** maximale Spaltenhoehe 5,77 gegen 5,55, Spalten >= 4 2,48 gegen 2,30;
  Zugziele verschieben sich von Reihe 2-4 zu Reihe 5-6 (+0,45 / +0,20 Zuege je Partie).
- **Gegen Tessas Werte aus par.9.6** (kein Match, nur Kennzahlen; andere Gegner, also nur grob
  vergleichbar): eigene Punkte 69,7 gegen 72,8, volle Spalten 1,44 gegen 1,46 (erreicht),
  Plattenpunkte 9,8 gegen 14,0, Strafpunkte 12,1 gegen 6,7. Die Strafleiste und die Platten sind
  die beiden Abstaende, die noch nicht "aehnlich" sind.
- **Nicht gemessen:** das Huellenmass H am Partieende. Die Partie-Logs nennen Platzierungen nur als
  Kuppel-Slot und Feld (`Slot (r,c) Space k`), nicht als Brettzelle; H braucht eine Sonde, die die
  Partien nachspielt und `envelope_score_in` auf dem Endbrett liest. Offen.
- **Stand der uebrigen Stufen (aus dem Statuskopf hierher verschoben):** P4 nicht gestartet, P3c
  abgebrochen.

### par.9.10 P5b-Verlaengerung: formal steigend, zweite Haelfte flach (2026-11-25)

Durchfuehrung wie in par.5 (P5b) vorregistriert: 800 Updates ab u01749 (u01750-u02549, 409.600
Partien), Rezept wie P5. Messpunkte u01949, u02149, u02349, u02549 gegen u01749 ohne Suche
(`nosearch_match.py`, je 1.000 Paare = 2.000 Partien, Blockgroesse 5, 200 Bloecke, Seed 20265401,
argmax, Logs), Standard-Kennzahlen mit `nosearch_standard_metrics.py`. Artefakte
`evaluations/artifacts/ppo_p5b/measure_u*_vs_u1749{,_metrics}.json`. Keine Partie abgeschnitten.
Grundmenge der Kennzahlen: Partien, je Partie und Seite; Differenz A - B mit Block-SE.

| A gegen u01749 | Punkte A (Diff; SE) | Siege A | Strafpunkte (Diff; SE) | volle Spalten (Diff; SE) | Plattenpunkte (Diff; SE) | Tiling R4+5 (Diff; SE) | H Row6Pair (Diff; SE) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| u01949 | 76,41 (+0,59; 0,48) | 0,512 | 10,34 (+0,64; 0,18) | 1,46 (-0,00; 0,03) | 10,62 (+0,23; 0,16) | 39,57 (+0,24; 0,25) | 0,779 (-0,006; 0,004) |
| u02149 | 77,58 (+1,95; 0,47) | 0,537 | 10,10 (+0,46; 0,18) | 1,55 (+0,12; 0,03) | 11,12 (+0,81; 0,18) | 40,27 (+1,27; 0,27) | 0,791 (+0,011; 0,004) |
| u02349 | 78,05 (+1,76; 0,48) | 0,538 | 10,23 (+0,78; 0,19) | 1,48 (+0,06; 0,03) | 11,08 (+0,92; 0,17) | 40,33 (+0,76; 0,24) | 0,781 (-0,003; 0,004) |
| u02549 | 78,72 (+2,01; 0,52) | 0,537 | 10,07 (+0,59; 0,18) | 1,52 (+0,07; 0,03) | 11,19 (+0,75; 0,18) | 41,00 (+1,49; 0,26) | 0,792 (+0,010; 0,004) |

- **Leseregel par.6 P5b:** u02549 +2,01 Punkte, 3,9 SE ueber u01749, also formal "die Kurve steigt
  noch". Siegquote 0,537 (Block-z +2,97).
- **Form der Kurve:** der Zuwachs liegt in der ersten Haelfte (u01949 +0,59, u02149 +1,95); danach
  +1,76 und +2,01, beide innerhalb einer SE von u02149. Gegen P5 (+6,25 in 800 Updates gegen
  u00949) bringt die Verlaengerung rund ein Drittel. Die Messpunkte sind je gegen u01749 gepaart,
  nicht untereinander; "flach" ist hier beschreibend, kein Test.
- **Folge:** keine weitere reine Verlaengerung. Weiter trainiert wird ab u02549 mit der Margin-
  Belohnung (`PREREG_disagreement_search_teacher.md` par.3 M, Nutzer 2026-11-25 "Ja, M als
  Naechstes"); die Leseregel deckte eine Verlaengerung, verlangte sie aber nicht.
- **Trainingsseite:** Punkte der Lernseite (Temperatur 0,4) im Mittel der ersten 20 Updates 72,5,
  der letzten 20 Updates 75,8; Kritiker erklaerte Varianz 0,96 im letzten Update.
- **Strafleiste:** in allen vier Messpunkten hoeher als u01749 (+0,46 bis +0,78, je 2,5-4 SE),
  Ueberlauf-Ereignisse +0,09 bis +0,28 je Partie. Wie in P5: mehr Punkte trotz mehr Strafe.
- **Platten je Kriterium (u02549 gegen u01749, Mittel ueber Seiten mit aktivem Kriterium):**
  mehrfarbige Felder 6,46 gegen 5,29, vertikale Reihen 11,37 gegen 10,73, Ecken 9,14 gegen 8,92,
  aeussere Felder 10,58 gegen 10,33, Spezialfelder -8,47 gegen -8,14 (schlechter); diagonale,
  horizontale und farbenreiche Reihen unter 0,5 auf beiden Seiten.
- **Huellenmass H (erstmals gemessen):** 0,78-0,79 auf beiden Seiten, Differenzen hoechstens 0,011
  (rund 2,5 SE). Berechnet aus den Partie-Logs (`hull_h_row6pair`, `nosearch_standard_metrics.py`,
  seit 2026-11-25): die Logs nennen Kuppel-Slot und Feld, die Umrechnung auf die Brettzelle ist fest
  (`build_grid`, `PlayerBoard::cell_to_dome_space`), eine Nachspiel-Sonde ist dafuer nicht noetig.
  Die Aussage in par.9.9 ("H braucht eine Sonde") ist damit ueberholt. Die Python-Fassung ist an drei
  synthetischen Brettern geprueft (leer 0, volle Huelle 1, ein Stein in Zelle (5,5) 6/62), nicht
  gegen die Rust-Funktion.
- **Gegen Tessas Werte aus par.9.6** (kein Match, andere Gegner, nur grob): volle Spalten 1,52
  gegen 1,46, Plattenpunkte 11,2 gegen 14,0, Strafpunkte 10,1 gegen 6,7. Die eigenen Punkte (78,7)
  sind gegen einen anderen Gegner gemessen als Tessas 72,8 und darum nicht vergleichbar.
- **Laufzeit:** 35.803 s Wanduhr (9,9 h), 44,8 s je Update, 0,087 s je Partie, threads 0 (alle
  Kerne), Netz cuda; langsamer als P5 (39,5 s je Update), Ursache nicht untersucht. Messpunkte je
  150-156 s fuer 2.000 Partien.

### par.9.11 Drei Nebenpunkte abgelegt (2026-11-26)

Nutzer 2026-11-26: "ja, leg die drei punkte ab und loesch das skript". Damit traegt diese Prereg
nur noch P3, die Schlussmessung ohne Suche gegen Tessa @400; sie folgt erst, wenn die Kennwerte
aehnlich sind (Nutzer, par.9.9).

- **P3c Phasentausch-Diagnose (par.5):** abgelegt, nie zu Ende gelaufen (par.9.9: abgebrochen).
  Ihre Frage, wo die rund 20 Punkte gegen Tessa liegen, beantworten inzwischen die
  Standard-Kennzahlen je Messpunkt (Platten, Strafleiste, Spalten), und der Gegenstand (u949) ist
  ueberholt. Das Ketten-Skript `tools/chains/ppo_p3c_phase_swap.ps1` war nie committet und ist
  geloescht; der Bau (`--a-tessa-phases`, Phasenmaske, Rust-Test
  `tessa_phase_mask_limits_tessa_to_masked_phases`) bleibt im Code.
- **P4 Tessa im Pool (par.5):** abgelegt, nie gestartet (Rauchlauf 241-315 s je Update, 1 Sieg von
  51 gegen Tessa). Ersetzt durch den Nutzer-Entscheid "keine Tessa-Partien, bis die Kennwerte
  aehnlich sind". Die Ausfluege aus P4 laufen getrennt weiter in `PREREG_critic_excursions.md`;
  der Bau (Tessa-Umgebung, Value-Diagnose) bleibt in `ppo_train.py`.
- **Kontrollarm Sieg-Belohnung ab u949:** abgelegt. Er war nur im Chat angeboten (2026-11-25, ob
  die Punkte-Belohnung selbst traegt), nie vorregistriert und nie entschieden. Die Frage ist durch
  den Verlauf beantwortet genug fuer die Linie: P5 schlug den P2-Endstand um +6,25 Punkte (par.9.9),
  und die Linie laeuft seither auf Punkte- und Margin-Belohnung.

### par.9.12 Tessa-Referenz der Kennwerte und Zeitpunkt von P3 (2026-11-26)

- **Referenz berichtigt:** die bisher als "Tessa" gefuehrten Kennwerte (Platten 14,0,
  Strafpunkte 6,7, volle Spalten 1,46; par.9.9/9.10) stammen aus Tessa @400 gegen u949 (par.9.6,
  50 Partien), also gegen einen schwachen Gegner. Plattenpunkte haengen stark am Gegner. Tessa
  gegen v34 (Gating 2026-10-09, `gating_v35-b16_vs_v34-b01_s2026160{0,1}.json`, 450 Partien je
  Seite, aus den Partie-Logs): Plattenpunkte Mittel 9,1, SD 10,1, P10/P25/P50/P75/P90 =
  -5/2/10/17/22; Strafpunkte 8,08 und 7,48 je Seed (`plate_points_v35-b16_vs_v34-b01_*.json`).
  u3349 ohne Suche gegen u2549 (2.000 Partien je Seite): 10,8, SD 10,1, -4/5/11/19/24; Strafpunkte
  9,6. Die Verteilungen haben dieselbe Form, u3349 liegt 1-3 Punkte hoeher; bei anderem Gegner
  ist das nur "nicht schlechter", nicht "besser". Volle Spalten von Tessa gegen v34 sind hier
  NICHT nachgesehen.
- **Zeitpunkt von P3 (Nutzer 2026-11-26):** "nach den rollouts koennen wir gegen tessa mit
  fruehstopp spielen lassen. ich denk das koennt ein spannendes setup sein". P3 folgt also nach
  `PREREG_coupled_sibling_rollouts.md` (R2 oder dem Abbruch dort), mit Fruehstopp ueber SPRT
  (`nosearch_match.py --sprt`, Grenzen aus `tools/paired_gating.py`). Die Leseregel fuer P3 in
  par.6 gilt unveraendert; die Fruehstopp-Grenzen werden vor dem Start hier eingetragen.
- **P3-Lauf nach R2, eingetragen 2026-11-27 VOR dem Start** (Nutzer: "bin gespannt wie wir
  mittlerweile gegen tessa abschneiden"; die Kennwert-Bedingung sieht der Nutzer als erfuellt):
  - Kandidat: der Rollout-Arm `ppo_r2_rollout/ppo_u03549.pth`, wenn R2 nach
    `PREREG_coupled_sibling_rollouts.md` par.5 traegt (gegen K1 UND K2 ueber +2 SE), sonst der
    Endstand von K2 `ppo_r2_k2/ppo_u03874.pth` (beste reine PPO-Linie, gleiche Wanduhr).
  - Format wie par.5 P3 und par.9.6: `nosearch_match.py --b-tessa`, Tessa
    `alphazero_v35-b16_brierbest.onnx` mit Spec `v35-b16_brierbest.spec.json`, 400 Sims, c_puct 1,5;
    Kandidat argmax ohne Suche; gepaart mit Seitentausch, Blockgroesse 5, 40 Umgebungen, Logs.
  - Fruehstopp: SPRT p0 0,5 / p1 0,65, alpha = beta = 0,05 (Wald-Schranken +-2,944), Deckel 200
    Paare je Seed; Arena-Seeds 20266501 und 20266502 (2026-11-27 gegrept, unbenutzt).
  - Leseregel unveraendert par.5/par.6: obere Schranke oder offen in einem Seed = die volle Arena
    (1.000 Paare) ist faellig, Start nur nach Nutzer-Entscheid; untere Schranke in beiden Seeds =
    noch nicht auf p1. Beschreibend: Punkte und Margin gegen par.9.6 (-20,3), sechs
    Standard-Kennzahlen.


### par.9.13 P3-Diagnose 2: K2 u03874 ohne Suche gegen Tessa @400, untere Schranke (2026-11-27)

Durchfuehrung wie in par.9.12 eingetragen (Kandidat K2, weil R2 nach
`PREREG_coupled_sibling_rollouts.md` par.8.5 nicht traegt): `nosearch_match.py --b-tessa --sprt`,
A = `ppo_r2_k2/ppo_u03874.pth` argmax ohne Suche, B = Tessa (`alphazero_v35-b16_brierbest.onnx`,
Spec `v35-b16_brierbest.spec.json`, 400 Sims, c_puct 1,5), gepaart mit Seitentausch,
Blockgroesse 5, 40 Umgebungen, Logs. Kette `tools/chains/ppo_night_p3_continue.ps1`. Artefakte
`evaluations/artifacts/ppo_p3_k2/p3_k2_u03874_vs_tessa_seed{20266501,20266502}{,_metrics}.json`.

| Seed | Paare | A : B (Partien) | LLR | Punkte A / B | Punkte-Differenz (Block-SE) |
| --- | --- | --- | --- | --- | --- |
| 20266501 | 35 | 28 : 42 | -3,06 | 60,26 / 65,24 | -4,99 (2,81) |
| 20266502 | 15 | 4 : 26 | -3,92 | 56,57 / 71,07 | -14,50 (0,98) |
| gepoolt | 50 | 32 : 68 | | 59,15 / 66,99 | -7,84 (beschreibend, Gewichte 35/15) |

**Verdikt nach par.5: untere Schranke in beiden Seeds** (nach 7 bzw. 3 Bloecken); das Netz ohne
Suche spielt noch nicht auf p1 gegen Tessa, die volle Arena entfaellt, kein GO nach par.6.
**Beschreibend gegen par.9.6** (u949, 25 Paare): Rueckstand von -20,3 auf -7,8 Punkte je Partie,
Partien 5:45 auf 32:68. Beide Stichproben sind klein und frueh gestoppt (SPRT-Stopp verzerrt die
Siegquote, vgl. `PREREG_code_cleanup_closeout.md`); die Groessenordnung des Fortschritts ist
belastbar, die Zahl nicht.

**Standard-Kennzahlen** (Grundmenge 70 und 30 Partien je Seed, Einheit je Partie und Seite;
Differenz A - B mit Block-SE; gepoolt gewichtet 35/15; Gegenproben ohne Verstoss):

| Kennzahl | Seed 1 A / B | Seed 2 A / B | gepoolt A - B |
| --- | --- | --- | --- |
| Strafpunkte | 13,67 / 5,64 | 13,77 / 6,53 | **+7,79** |
| Ueberlauf-Ereignisse | 5,89 / 2,39 | 5,00 / 2,53 | +3,19 |
| Nahmen direkt auf die Strafleiste | 1,67 / 0,66 | 1,43 / 0,77 | +0,91 |
| Wertungsplatten gesamt | 5,89 / 9,97 | 7,67 / 14,70 | **-4,97** |
| volle Spalten | 0,63 / 1,31 | 0,53 / 1,43 | -0,75 |
| Spalten >= 4 | 2,41 / 2,61 | 2,20 / 2,43 | -0,21 |
| volle Zeilen / Zeilen >= 4 | 0,01 / 0,20; 2,61 / 2,34 | 0,00 / 0,33; 2,40 / 2,60 | -0,23 / +0,13 |
| Tiling-Punkte Runde 2-5 | 60,8 / 57,6 | 56,6 / 60,0 | +1,2 |
| Nahmen je Musterreihe 1-6 | 4,8 6,0 6,6 4,5 4,9 3,2 / 4,3 4,9 5,2 5,4 7,0 5,0 | 4,7 6,0 6,2 4,7 4,7 3,1 / 4,3 4,9 5,7 5,4 7,0 4,9 | |

Je Kriterium (Seed 2, n 6-18 Seiten; Seed 1 im Artefakt): Eckplatten 4,9 gegen 9,8, Vertikale
Reihen 6,3 gegen 11,2, Aeussere Felder 8,8 gegen 11,7, Mehrfarbige Felder 3,3 gegen 6,3.

**Wo der Rest liegt:** das Tiling ist eingeholt (Runde 2-5 gepoolt +1,2; in par.9.6 noch rund
-8,7). Der Rueckstand sitzt jetzt in zwei Posten: die **Strafleiste** (rund +7,8 Strafpunkte, aus
Ueberlaeufen und direkten Nahmen; in par.9.6 +5,5) und die **Wertungsplatten** (rund -5, mit
weniger vollen Spalten). Die Reihenauslastung zeigt das Muster dahinter: Tessa nimmt deutlich
mehr in die langen Reihen 5 und 6 (7,0 und 5,0 gegen 4,8 und 3,2), das Netz mehr in die kurzen
Reihen 2 und 3. Beschreibend, keine Leseregel.

**Laufzeit:** 617,6 s (Seed 1, 80 Partien gespielt, 70 gewertet) und 276,2 s (Seed 2, 40 gespielt,
30 gewertet), rund 8,8-9,2 s Wanduhr je gewertete Partie bei 40 Umgebungen; `laufzeit` im Artefakt.

### par.9.14 Weitertraining K2 u3874 -> u4374: kein Nachweis, Zuwachs flacht ab (2026-11-28)

**Lauf:** `ppo_train.py --recipe models/ppo_entity.recipe.json --resume ppo_r2_k2/ppo_u03874.pth`,
500 Updates (u3875-u4374) zu 512 Partien, Rezept unveraendert (Margin-Belohnung, lr 2e-5 konstant),
Ausgabe `evaluations/artifacts/ppo_k2_cont/`. Kette `tools/chains/ppo_night_p3_continue.ps1`.

**Fortschrittsmatch** u4374 gegen u3874, beide argmax ohne Suche, 1.000 Paare = 2.000 Partien,
Seed 20266503, Blockgroesse 5 (200 Bloecke), Artefakt `measure_u04374_vs_u03874.json` plus
`_metrics.json`. Einheit: eigene minus fremde Punkte je Partie, Block-SE.

| Groesse | A - B | Block-SE |
| --- | --- | --- |
| **Punkte-Differenz je Partie** | **+0,98** | 0,52 (z 1,86) |
| Siegquote A | 52,15 % (1.043:957) | Block-z 1,97 |
| Strafpunkte | -0,50 | 0,23 |
| Tiling-Punkte Runde 4+5 | +1,58 | 0,26 |
| Wertungsplatten gesamt | +0,11 | 0,22 |
| volle Spalten | -0,09 | 0,03 |
| Spalten >= 4 | +0,06 | 0,02 |
| volle Zeilen / Zeilen >= 4 | -0,015 / +0,07 | 0,008 / 0,02 |
| Ueberlauf-Ereignisse | -0,06 | 0,07 |
| Nahmen Reihe 4 / 5 / 6 | +0,27 / -0,31 / -0,24 | 0,05 / 0,05 / 0,04 |

Absolut (je Partie und Seite): u4374 68,14 Punkte, u3874 67,16. Loeser-Uebereinstimmung im
Tiling: u4374 71,1 % (17.581 von 24.712 Entscheiden), u3874 67,9 % (15.170 von 22.357).

**Lesart:** unter +2 SE, also kein Nachweis einer Verbesserung, aber auch nicht unter -2 SE; nach
`PREREG_play_time_rollouts.md` par.4 ist u4374 damit der Kandidat fuer M1. Der Zuwachs flacht ab:
P5b brachte +2,01 Punkte je 800 Updates (par.9.10), hier +0,98 je 500, und der Gewinn kommt aus
dem Tiling (Runde 4+5 +1,6), waehrend volle Spalten leicht sinken. Die Reihenwahl entfernt sich
weiter von Tessas Muster (Tessa nimmt MEHR in die Reihen 5 und 6, par.9.13; u4374 nimmt weniger
als u3874). Beschreibend, keine Leseregel. Naechster reiner PPO-Hebel bei flacher Kurve: Abklingen
der Lernrate (heute konstant 2e-5, `ppo_train.py:67`), nicht vorregistriert.

**Laufzeit:** Training 27.759,2 s Wanduhr fuer 500 Updates (55,5 s je Update), NICHT exklusiv:
von 04:07 bis gegen 06:00 lief ein Spiel auf derselben GPU, Updates dort 60-420 s; davor und danach
43-50 s je Update (Log in der Kette). Match 159,6 s (0,080 s je Partie), Spiel zu der Zeit beendet
(GPU-Last 0 % um 07:38, Zeitpunkt des Endes nicht gemessen).

## par.10 Projektende (2026-11-28)

Nutzer 2026-11-28: *"Wir beenden das projekt nun."* Die Linie wird nicht weiter verfolgt; die Datei bleibt als Protokoll liegen. Endstand: P3 nie bestanden. Bestes gemessenes Netz gegen Tessa @400 ohne Suche ist K2 u3874 (par.9.13: 32:68 Partien, -7,8 Punkte je Partie); u4374 legte gegen u3874 +0,98 Punkte zu (par.9.14, kein Nachweis). Tessa bleibt Champion.

## Nachtrag 2026-12-17 (Audit Prereg gegen Code)

Die Aussagen "bleibt im Code" / "bleibt in `ppo_train.py`" (par.9.11, Z.428, 454, 1285, 1289) sind ueberholt: die PPO-Linie samt `tools/ppo`, `engine/src/batch_env.rs`, `--a-tessa-phases` und dem Rust-Test `tessa_phase_mask_limits_tessa_to_masked_phases` wurde mit Commit `d55382ee` (2026-11-30) entfernt; Grep ueber `*.py`, `*.rs`, `*.ps1`, `*.json` im Baum ergibt keine Treffer. Die Datei bleibt als Protokoll.
