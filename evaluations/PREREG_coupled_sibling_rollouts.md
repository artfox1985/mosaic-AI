<!-- STATUS: OFFEN | Frage: Liefern gekoppelte Geschwister-Rollouts (Top-3 der Policy, je Zweig dieselbe ausgewuerfelte Welt) ein trennscharfes Signal, das das suchfreie Netz als Lehrer und als Kritiker-Ziel staerker macht als reines PPO? | Beleg: R0 bestanden (Klon-Einstieg `BatchEnv.clone_into`, drei Tests und Anker-Drift gruen, par.8.1); naechste Stufe R1 Sonde an u3349, Leseregeln par.5. -->
# Prereg: Gekoppelte Geschwister-Rollouts als Lehrer und Kritiker-Ziel

Angelegt 2026-11-26, VOR Bau und Lauf.

## par.0 Nutzer-Vorgaben

- 2026-11-26, auf die Frage, wie der Kritiker lernt, aehnlich gute Kandidaten zu ordnen: "leg
  dafuer eine prereg an. die suche koennen wir bei bedarf dann noch immer dran haengen"
- Aus `PREREG_disagreement_search_teacher.md` par.0 weiter gueltig: Fokus dort, wo Lehrer und
  Netz auseinanderliegen, gebuendelt ueber viele Partien auf der GPU; einfach, ohne Tessa-Knoepfe;
  das Netz spielt weiter OHNE Suche.

## par.1 Frage

Der Margin-Kritiker ordnet Folgestellungen nicht: die Wertkopf-Probe (Top-3, Wahl nach Kritiker)
verliert an u3349 -19,3 Punkte (`PREREG_disagreement_search_teacher.md` par.8.3), an u3389 nach 40
Updates mit Ausfluegen -16,4 (`PREREG_critic_excursions.md` par.8.1). Vermutung `[HERGELEITET]`:
sein Ziel ist je Stellung EIN Return aus EINER Partie; dessen Streuung ist gross gegen die
Unterschiede zwischen den besten Zuegen einer Stellung, und die Reihenfolge von Geschwistern
lernt er nie direkt.

Gekoppelte Geschwister-Rollouts messen diese Unterschiede direkt: an einer Stellung wird jeder der
Top-3-Zuege der Policy in K ausgewuerfelten Welten zu Ende gespielt, und zwar alle drei Zweige
einer Welt mit DERSELBEN Auswuerfelung des Verdeckten und demselben Zufallsstrom. Der Zufall faellt
im Vergleich der Geschwister weitgehend heraus. Daraus zwei Verwendungen: (a) als Lehrer: wo der
Rollout-Sieger nicht der Zug der Policy ist, lernt die Policy zu ihm hin; (b) als Kritiker-Ziel:
die Geschwister-Returns als zusaetzliche Wertziele, wahlweise mit einem Paar-Verlust auf ihre
Reihenfolge (ein Verlust, kein neuer Kopf).

## par.2 Gepruefte Fakten (2026-11-26)

- `GameSlot::fork_with_rng` (`engine/src/batch_env.rs:1096-1100`) kopiert eine Partie mit frisch
  gesetztem Partie-RNG. `successors` (`batch_env.rs`, ab 1159) wuerfelt davor das fuer den
  Ziehenden Verdeckte aus (`net_mcts::determinize_hidden_information_for`) und forkt jeden
  Kandidaten von DIESER Basis mit demselben Seed: die Kopplung ueber eine gemeinsame Welt ist dort
  also schon die Bauform, nur fuer EINEN Zug Tiefe.
- Python kann keine Partie klonen: unter den Python-Methoden der BatchEnv gibt es keinen
  Klon-Einstieg (`fork` bei Zeile 2662 ist ein Test-Helfer). R0 baut ihn.
- Die Partie selbst laeuft auf der GPU-Buendelung wie PPO (`ppo_train.py`, 512 Partien je Update,
  43,2 s je Update gemessen, `docs/measured_runtimes.md`).
- Die Mischstelle ist keine neue: sie benutzt dieselbe Auswuerfelung wie `successors`. Ob der
  Eintrag in `docs/architecture_reference.md` ("Wo der Code Information ABSICHTLICH vernichtet")
  einen Zusatz braucht, wird beim Bau von R0 geprueft und dort vermerkt (Regel in `CLAUDE.md`).

## par.3 Stufen

### R0: Klon-Einstieg (Bau)

`BatchEnv.clone_into(src, dst, world_seed)`: Partie `src` wird in Slot `dst` kopiert, das fuer den
Ziehenden Verdeckte mit `world_seed` ausgewuerfelt, der Partie-RNG mit `world_seed` gesetzt (wie
`successors`). Gleicher `world_seed` = gleiche Welt. Tests: (1) zwei Klone mit gleichem Seed und
gleichen Zuegen ergeben dieselbe Partie; (2) ein Klon aendert das Original nicht; (3) die Sicht
des Ziehenden auf den Klon ist gleich der auf das Original (die Auswuerfelung aendert nur, was er
nicht sieht), Muster `successors_match_real_step_on_visible_information`. Danach Wheel, Anker-Drift.

### R1: Sonde, kein Training

- **Stellungen:** N = 2.000 Lern-Entscheide aus Partien u3349 (Selbstspiel, argmax), gleichmaessig
  ueber die Partie gezogen, nur Entscheide mit mindestens drei legalen Zuegen, ohne Startsetzung.
  Grundmenge Entscheide, Drafting und Tiling getrennt berichtet.
- **Rollouts:** je Stellung die Top-3 der Policy, je Kandidat K = 8 Welten, beide Seiten spielt
  die Policy argmax bis zum Partieende. Argmax, weil die gemessene Spielweise argmax ist und die
  Policy-Stichprobe die Kopplung zerstoeren wuerde. Wert eines Zweigs = Endstand-Margin aus Sicht
  des Ziehenden (Einheit Punkte).
- **Gemessen:**
  1. Kopplungsgewinn: Var(Differenz zweier Geschwister) gekoppelt gegen ungekoppelt (andere Welt
     je Zweig), je Stellung gemittelt.
  2. Trennschaerfe: Anteil der Stellungen, in denen der beste Zweig vor dem zweiten um mehr als
     2 SE (ueber die K Welten) liegt.
  3. Abweichung: Anteil der Stellungen, in denen der Rollout-Sieger nicht der Policy-argmax ist.
  4. Wahrheitsprobe: in den Abweichungs-Stellungen mit K' = 8 FRISCHEN Welten neu gespielt: ist
     der Rollout-Sieger dort weiter vor dem Policy-Zug? Mittel der Differenz mit SE ueber die
     Stellungen.
  5. Kritiker: Kendall-tau und Top-1-Treffer der Kritiker-Ordnung (Margin-Wert der Folgestellung,
     wie die Wertkopf-Probe) gegen die Rollout-Ordnung.
  6. Kosten: Wanduhr je Stellung.

### R2: A/B im Training

- **Start:** Endstand des Ausflugs-Laufs (`PREREG_critic_excursions.md`), wenn dessen
  Staerke-Regel nicht "kostet Staerke" ergibt; sonst u3349. Beide Arme ab demselben Stand,
  gleiches Rezept, gleiche Updates (200), gleiche Seeds.
- **Kontrollarm K1 (gleiche Updates):** reines PPO (Rezept des Startstands), 200 Updates.
- **Kontrollarm K2 (gleiche Wanduhr, Nutzer 2026-11-26 "ja, nimm den zweiten kontrollarm mit
  rein"):** reines PPO ab demselben Stand, so viele Updates, wie in die gemessene Wanduhr des
  Rollout-Arms passen (Wanduhr des Rollout-Arms / gemessene Wanduhr je K1-Update, abgerundet auf
  volle 25). Laeuft NACH dem Rollout-Arm, damit dessen Wanduhr feststeht.
- **Rollout-Arm:** zusaetzlich je Update an p = 2 % der Lern-Entscheide gekoppelte
  Geschwister-Rollouts wie R1 (Top-3, K = 4). (a) Policy: Kreuzentropie zum Rollout-Sieger an
  Abweichungs-Stellungen mit Trennschaerfe (> 2 SE), Gewicht 1,0 je Stellung. (b) Kritiker: die
  Geschwister-Returns (Mittel ueber K) als Wertziele der Folgestellungen. Kein Paar-Verlust in der
  ersten Fassung (einfach zuerst); er wird nur nachgezogen, wenn R1 Punkt 5 schlecht bleibt und
  (b) allein ihn nicht hebt.
- **Messung:** Endstand Rollout-Arm gegen die Endstaende von K1 und K2 ohne Suche, je 1.000 Paare,
  Blockgroesse 5, Logs, Standard-Kennzahlen; dazu die Wertkopf-Probe an beiden Endstaenden.

## par.4 Was NICHT Teil dieser Prereg ist

- Jede Suche (S1-S3 bleiben in `PREREG_disagreement_search_teacher.md`; nach dem Nutzer kann die
  Suche spaeter angehaengt werden, etwa als Lehrer an denselben Abweichungs-Stellungen).
- Tessa-Partien.
- Tuning von p, K, Top-k. Die Werte sind gesetzt.

## par.5 Leseregeln (vor den Ergebnissen festgelegt)

- **R0:** alle drei Tests gruen und Anker-Drift gruen, sonst kein R1.
- **R1 nach R2:** R2 nur, wenn (i) die Abweichung (Punkt 3) mindestens 2 % der Stellungen betrifft
  UND (ii) die Wahrheitsprobe (Punkt 4) den Rollout-Sieger mit frischen Welten um mehr als 2 SE
  vor dem Policy-Zug sieht. Sonst ist das Signal Rauschen oder zu selten, und die Stufe endet
  dort; Befund an den Nutzer.
- **R1 beschreibend:** Kopplungsgewinn, Trennschaerfe und Kritiker-tau. Liegt der Kopplungsgewinn
  unter 1,5, ist die Kopplung schwach; das wird berichtet, aendert aber die R2-Regel nicht.
- **R2:** Rollout-Arm gegen K1 in Punkten ueber +2 SE = das Signal wirkt; gegen K2 ueber +2 SE =
  es ist die Zeit wert. Nur wenn BEIDES gilt, traegt die Stufe. Gegen K1 ueber +2 SE, gegen K2
  nicht = das Signal wirkt, aber dieselbe Zeit in PPO bringt gleich viel; dann kein Uebernehmen.
  Unter -2 SE gegen K1 = sie schaden. Die Mehrzeit wird gemessen und berichtet.

## par.6 Kosten (`[HERGELEITET]`, nicht gemessen)

- R1: 2.000 Stellungen x 3 Kandidaten x 8 Welten = 48.000 Rollouts; im Mittel die halbe Partie
  (rund 35 eigene plus fremde Entscheide). Bei rund 0,084 s je volle Partie im PPO-Takt grob
  48.000 x 0,042 s, also rund 35 min, plus 16.000 Rollouts fuer die Wahrheitsprobe, wenn rund ein
  Drittel abweicht.
- R2: 2 % von rund 70.000 trainierten Lern-Entscheiden je Update (`trained_decisions`,
  Fortschrittszeile `ppo_train.py:720`) = rund 1.400 Stellungen x 3 x 4 = 16.800 halbe
  Partien, also rund 8.400 Partie-Aequivalente gegen 512 Partien je Update: grob das 16-fache.
  Das ist zu teuer; vor R2 wird p oder K nach den R1-Kosten neu festgelegt und HIER vorregistriert,
  bevor R2 startet.

## par.7 Offene Nutzer-Entscheide

- Mehrzeit in R2: ENTSCHIEDEN 2026-11-26. Nutzer: "wenn es etwas bringt bin ich offen fuer eine
  mehrzeit"; "bringt" wird ueber den zweiten Kontrollarm K2 mit gleicher Wanduhr gemessen (par.3
  R2, par.5), vom Nutzer bestaetigt.
- p und K fuer R2 nach den gemessenen R1-Kosten (par.6).

## par.8 Ergebnisse

### par.8.1 R0: Klon-Einstieg gebaut, Tor bestanden (2026-11-27)

- **Bau:** `GameSlot::clone_world(world_seed)` und `BatchEnv.clone_into(src, dst, world_seed)`
  (`engine/src/batch_env.rs`). `clone_world` ist die bisherige Basis von `successors`
  (Determinisierung aus Sicht des Ziehenden mit `world_seed`, Partie-RNG `world_seed ^
  0x1A7E5700D1CE`); `successors` ruft sie jetzt auf, Verhalten unveraendert. `clone_into` gibt
  `False` zurueck, wenn `src` keinen Klon zulaesst (Partieende, Startsetzung, Stapelzug,
  Chip-Stufe; `dst` bleibt dann unveraendert), und lehnt `src == dst` ab.
- **Tests (par.5 R0), alle gruen:** `clone_world_same_seed_same_game` (Seeds 0-7, jeder 9.
  Entscheid; zwei Klone, gleiche Zuege, gleicher Endstand und gleiches Log; anderer Seed ergibt
  mindestens in einem Viertel der Stellungen eine andere Welt), `clone_world_leaves_original_untouched`,
  `clone_world_keeps_actor_view` (Flachvektor, Planes und legale Entscheidungen des Ziehenden
  gleich). Alle 27 `batch_env`-Tests gruen, darunter `successors_match_real_step_on_visible_information`.
- **Wheel** neu gebaut und installiert; aus Python geprueft: `clone_into` vorhanden, `False` in
  der Startsetzung, Fehler bei `src == dst` und bei Index ausserhalb.
- **Anker-Drift** gegen `hv4_anchor`: GRUEN, 1.763 Schritte Feld fuer Feld gleich
  (`evaluations/artifacts/anchor_v2_drift_live_wheel_20261127.json`).
- **Mischstelle** in `docs/architecture_reference.md` eingetragen (Zeile nach `successors`), mit der
  benannten Grenze, dass im Rollout beide Seiten auf der ausgewuerfelten Welt spielen.

**R0 bestanden; R1 (Sonde) ist frei.**
