<!-- STATUS: OFFEN | Frage: Macht PPO ein mit Tessa angelerntes Entity-Netz staerker, ohne Suche und als Prior/Value in der Suche, und lernt es dabei das Tiling, das heute nie gelernt wird? | Beleg: OFFEN; nichts gebaut, nichts gemessen. Setzt die erste Generation der Entity-Linie voraus (PREREG_entity_attention_architecture.md Stufe 1); Stufen P0-P3 par.5, Leseregeln par.6. -->

# Vorregistrierung: PPO fuer die Entity-Linie, nach der ersten Generation

**Angelegt 2026-11-22, VOR jedem Bau und jeder Messung.** Nutzer 2026-11-22 auf die Frage, wie das
Entity-Netz trainiert wird: *"Training dann via ppo?"*, dann *"Mach ppo als eigenes prereg"* und
*"Ppo wird erst nach der ersten Generation relevant schaetz ich. Sprich mit Tessa anlernen und
dann mit ppo weiter"*.

## par.1 WARUM

**Leitidee der Linie (Nutzer 2026-11-22):** *"das war die gesamte idee hinter der neuen
architektur, suche raus, gpu lastig fahren, tiling im netz beruecksichtigen."* Daraus folgt fuer
die Bewertung: der Inferenzpreis unter tract ist kein Tor dieser Linie, nur eine Kostenzahl fuer
P3 (par.5).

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
- Ein Netz ohne Suche wird Tessa mit 400 Sims anfangs kaum schlagen. Der eigentliche Pruefstein
  ist, ob das PPO-Netz als Prior und Value IN der Suche besser ist (par.6).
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
par.7b), sonst ist das Entity-Netz in der Suche zu teuer.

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
- **P2 Langer Lauf:** nur wenn P1 eine steigende Kurve zeigt.
- **P3 In der Suche:** das PPO-Netz als Prior und Value in MCTS @400 gegen Tessa @400, gepaart,
  Blockgroesse 5, mit Tessas Spec auf beiden Seiten, soweit die Knoepfe fuer das neue Netz
  gelten.
- **P3 Wanduhr (uebernommen 2026-11-22 aus `PREREG_entity_attention_architecture.md` par.6.3):**
  nur hier laeuft das Netz wieder in der CPU-Suche, nur hier zaehlt der tract-Preis je Aufruf
  (gemessen dort par.7c: 1,76-fach gegen `fs_2d` bei Batch 1 unter tract 0.23, 4,6-fach unter
  0.21). Zu P3 gehoert darum eine zweite Arena bei gleicher Wanduhr je Zug (PPO-Netz mit
  entsprechend weniger Sims); die Sims-Umrechnung wird aus der dann gemessenen Latenz VOR der
  Arena festgeschrieben. Eine Kostenschwelle vorab gibt es nicht; die tract-Version wird vor P3
  entschieden.

## par.6 LESEREGELN (vor jeder Messung festgelegt)

- **P1 STOP**, wenn die Siegquote gegen das Startnetz nach dem festgelegten Budget auf
  Block-Ebene nicht signifikant ueber 50 % liegt (Block-z < 1,96). Dann lernt PPO in dieser Form
  nichts ueber das Startnetz hinaus.
- **P1 Tiling-Befund**, unabhaengig vom Stopp: weicht PPO im Tiling vom Loeser ab und holen diese
  Partien in Runde 4-5 mehr Punkte (95-%-Intervall ueber Partien ueber 0), ist das ein Befund fuer
  Seitenarm T, auch wenn die Siegquote flach bleibt.
- **P3 GO** fuer die Entity-PPO-Linie als Nachfolger: Block-z >= 1,96 gegen Tessa @400. Flach oder
  schlechter: die PPO-Linie liefert keinen besseren Prior; Nutzer-Entscheid ueber das Weitere.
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

## par.9 ERGEBNIS

(noch keins)
