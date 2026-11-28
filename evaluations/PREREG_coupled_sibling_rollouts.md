<!-- STATUS: ENTSCHIEDEN | Frage: Liefern gekoppelte Geschwister-Rollouts (Top-3 der Policy, je Zweig dieselbe ausgewuerfelte Welt) ein trennscharfes Signal, das das suchfreie Netz als Lehrer und als Kritiker-Ziel staerker macht als reines PPO? | Beleg: Signal wirkt, lohnt aber nicht: gegen K1 (gleiche Updates) +1,53 Punkte (SE 0,46), gegen K2 (gleiche Wanduhr) -0,86 (SE 0,52), Faktor 2,66 Zeit; kein Uebernehmen, reines PPO bleibt (par.8.5). -->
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

### par.8.2 R1: Bau der Sonde und Startbedingungen (2026-11-27, VOR dem Lauf)

- **Engine-Zusatz:** `BatchEnv.step_subset(indices, ids)` und `observe_subset(indices)`
  (`engine/src/batch_env.rs`): nur die genannten Partien ziehen bzw. beobachten. Ohne sie muesste
  jede geparkte Stellung in jedem Schritt eine legale ID bekommen (`step` lehnt -1 fuer laufende
  Partien ab). Wheel neu gebaut, Anker-Drift erneut GRUEN, 1.763 Schritte
  (`evaluations/artifacts/anchor_v2_drift_live_wheel_20261127b.json`).
- **Sonde:** `tools/probes/sibling_rollout_probe.py`. Selbstspiel u3349 gegen sich, argmax, beide
  Sitze; jeder Entscheid in Drafting oder Tiling mit mindestens 3 legalen IDs wird mit
  Wahrscheinlichkeit 0,05 gemerkt (Klon in einen Park-Slot). Entscheide ohne Klon (Stapelzug,
  Chip-Stufe) zaehlen als ausgeschlossen und werden berichtet. Je Charge 40 Stellungen, 64
  Selbstspiel-Partien parallel. Welt-Seeds ueber blake2b aus (Seed, Stellung, Welt); die
  Wahrheitsprobe nutzt eigene Welt-Indizes, also frische Welten. Margin aus `BatchEnv.scores`
  (geklemmter Endstand, wie die Arena). Kritiker-Wert wie die Wertkopf-Probe.
- **Abweichungsregel im Code:** Rollout-Sieger = hoechstes Mittel ueber K; Gleichstand mit dem
  Policy-Zug zaehlt als keine Abweichung.
- **Kopplungsgewinn** = Mittel der Var(Geschwister-Differenz) ungekoppelt / gekoppelt, ungekoppelt
  per Paarung von Welt k mit Welt k+1 des anderen Zweigs (unabhaengige Welten, keine
  Zusatz-Rollouts).
- **Pruefung der Kopplung** (Handprobe, scratchpad): zwei Klone, gleiche Welt, gleicher Zug ergeben
  denselben Endstand (6 und 6 Punkte), andere Welten 17 und 32.
- **Rauchtest** (40 Stellungen, Seed 20266399, nur Funktionspruefung, beschreibend): 65 s,
  Kopplungsgewinn 1,10, Abweichung 0,675, Wahrheitsprobe +1,3 (SE 1,8, n 27), Kritiker-tau 0,13.
  Der schwache Kopplungsgewinn ist kein Code-Fehler (Handprobe oben); die Partien laufen nach
  verschiedenen ersten Zuegen offenbar auseinander. Bewertet wird erst der volle Lauf.
- **Voller Lauf:** N = 2.000, K = 8, K' = 8, Top-3, Seed 20266301 (vorher gegrept, unbenutzt),
  Artefakt `evaluations/artifacts/sibling_rollouts/r1_u3349.json`. Hergeleitet aus dem Rauchtest
  rund 55-60 min. Leseregeln unveraendert par.5.

### par.8.3 R1: Tor bestanden, die Rollout-Sieger sind echt besser (2026-11-27)

Artefakt `evaluations/artifacts/sibling_rollouts/r1_u3349.json`. Laufzeit: Wanduhr 2.050,1 s, CPU
13.276,8 s, threads 0, 66.112 Rollouts (48.000 Sonde plus 18.112 Wahrheitsprobe), 0,031 s je Rollout,
1,03 s je Stellung. 0 abgeschnittene Rollouts.

**Grundmenge:** N = 2.000 Stellungen (1.850 Drafting, 150 Tiling) aus 46.311 Lern-Entscheiden mit
>= 3 legalen IDs im Selbstspiel u3349 (320 Partien); 234 gezogene ohne Klon (Stapelzug,
Chip-Stufe), 53 bei vollem Park verworfen. Einheit Endstand-Margin in Punkten aus Sicht des
Ziehenden; argmax beider Seiten in den Rollouts.

| Groesse | alle | Drafting | Tiling |
|---|---|---|---|
| Kopplungsgewinn (Var ungekoppelt / gekoppelt) | 1,19 | 1,18 | 1,47 |
| Trennschaerfe (Bester > Zweiter um 2 SE, K = 8) | 0,191 | 0,192 | 0,180 |
| Abweichung (Rollout-Sieger != Policy-argmax) | 0,566 | 0,576 | 0,447 |
| Abweichung UND trennscharf | 0,109 | 0,110 | 0,093 |
| Wahrheitsprobe alle Abweichungen (K' = 8 frisch) | **+4,31 (SE 0,32), n 1.132** | +4,49 (0,34), n 1.065 | +1,51 (0,88), n 67 |
| Wahrheitsprobe nur trennscharfe Abweichungen | **+8,66 (SE 0,68), n 218** | +9,01 (0,70), n 204 | +3,56 (2,25), n 14 |
| Kritiker Kendall-tau gegen Rollout-Ordnung | 0,065 (SE 0,015) | 0,052 (0,016) | 0,215 (0,060) |
| Kritiker Top-1-Treffer | 0,364 | 0,358 | 0,433 |
| Policy Top-1-Treffer | 0,434 | 0,424 | 0,553 |

**Leseregel par.5:** (i) Abweichung 56,6 % >= 2 %; (ii) Wahrheitsprobe +4,31 Punkte, 13 SE ueber
null. **R2 ist frei.** Kopplungsgewinn unter 1,5: die Kopplung ist schwach (berichtet, aendert die
Regel nicht); die Partien laufen nach verschiedenen ersten Zuegen auseinander.

**Einordnung `[HERGELEITET]`:** Die Policy laesst an ihren Top-3 im Mittel Punkte liegen, die ein
Rollout mit frischen Welten bestaetigt; an den trennscharfen Stellungen rund 8,7 Punkte je
Entscheid, gemessen in Partien, in denen beide Seiten die Policy spielen (kein Staerke-Mass
gegen andere Gegner). Der Kritiker ordnet die Top-3 kaum besser als Zufall (tau 0,065; Zufall 0,
Top-1-Zufall 1/3); das deckt sich mit der Wertkopf-Probe. Im Tiling ist er deutlich besser.

**Kosten fuer R2, gemessen statt hergeleitet:** 0,031 s je Rollout (ganze Restpartie, inklusive
Wahrheitsprobe-Anteil). Die vorregistrierte Fassung (p = 2 %, K = 4, rund 1.400 Stellungen je
Update) kostete rund 16.800 Rollouts, also rund 520 s gegen 42 s je PPO-Update: das 12- bis
13-fache. p und K werden nach par.7 vor dem Start von R2 hier neu festgelegt (Nutzer-Entscheid).

### par.8.4 R2: Dosis, Bau und Startbedingungen (2026-11-27, VOR dem Lauf)

- **Dosis (Nutzer 2026-11-27, "ja, starte R2 mit K 8 und p 0,25 %"):** p = 0,25 % der
  Lern-Entscheide in Drafting und Tiling mit >= 3 legalen IDs, K = 8, Top-3. Ersetzt p = 2 % /
  K = 4 aus par.3 (par.6/par.7: nach den gemessenen R1-Kosten neu festzulegen). K = 8, weil die
  Trennschaerfe in R1 bei K = 8 gemessen ist.
- **Bau:** `tools/ppo/rollout_teacher.py` (Auswahl, Welt-Seeds, Rollouts; Tests
  `tools/tests/test_rollout_teacher.py`, 5 von 5 gruen) und in `tools/ppo/ppo_train.py`
  `--rollout-teacher-prob/-k/-top-k/-weight/-park/-workers`, `--no-rollout-teacher-value`. Die
  Stellung wird VOR dem Zug in eine eigene Rollout-Umgebung geparkt (`BatchEnv.clone_from_env`,
  neu; Anker-Drift danach GRUEN, `anchor_v2_drift_live_wheel_20261127c.json`), die Rollouts laufen
  nach den Partien des Updates mit dem aktuellen Netz, argmax beider Seiten.
  - (a) Lehr-Zeilen: an Stellungen mit Abweichung UND Trennschaerfe (Regel wie R1) die
    Kreuzentropie zum Rollout-Sieger bei Phasen-Temperatur; im Minibatch zaehlt jede Lehr-Zeile
    wie ein PPO-Entscheid (Gewicht 1,0): Policy-Verlust = (Summe PPO-Terme + Summe CE) / (Zahl
    beider).
  - (b) Wert-Zeilen: je Kandidat die Folgestellung (`lookahead_observations`, Sicht des dort
    Ziehenden) mit dem Mittel der UNGEKLEMMTEN Endstaende ueber die K Welten als Ziel von
    Punkte- und Gegnerkopf (Sichten getauscht, wenn dort der Gegner zieht); Endstellungen
    entfallen. Eine Schein-ID in der Maske, damit Policy-Terme dieser Zeilen wirkungslos sind.
  - Bekannte Unschaerfe, hingenommen: die Rollouts spielen argmax, PPO sampelt mit Temperatur
    0,4; die Wertziele (b) gehoeren also zu einer etwas anderen Policy.
- **Rauchtest** (2 Updates, scratchpad, nur Funktion): 120 und 102 geparkte Stellungen, 74 und 62
  Abweichungen, 23 und 12 Lehr-Zeilen, 360 und 306 Wert-Zeilen, 0 abgeschnittene Rollouts;
  Rollout-Anteil 69,8 und 61,8 s, Update gesamt 116,7 und 104,7 s (PPO allein 42 s): rund das
  2,6-fache.
- **Arme:** alle ab `evaluations/artifacts/ppo_m/ppo_u03349.pth` (par.3 R2: Ausflugs-Lauf kostete
  Staerke), Rezept `models/ppo_entity.recipe.json`, Seed 1 (wie M). Rollout-Arm und K1 je 200
  Updates (u03350-u03549). **K2 = K1 fortgesetzt** ab dessen u03549 bis zur Updatezahl aus par.3
  (Wanduhr Arm / Wanduhr je K1-Update, abgerundet auf volle 25): die ersten 200 Updates eines
  getrennten K2 waeren dieselben wie K1. Abweichung: nach dem Fortsetzen ist der torch-Zufallsstrom
  neu gesetzt; K2 ist damit reines PPO ab demselben Stand, nur nicht bitgleich zu einem
  durchgehenden Lauf.
- **Messung:** Arm gegen K1 und Arm gegen K2 ohne Suche, je 1.000 Paare, Blockgroesse 5, Seed
  20266401 (vorher gegrept, unbenutzt), Logs, Standard-Kennzahlen; Wertkopf-Probe an allen drei
  Endstaenden. Kette `tools/chains/ppo_r2_rollouts.ps1`, Terminal-Tab. Hergeleitet rund 6 h Arm,
  2,3 h K1, rund 6 h K2, 0,8 h Messung. Leseregeln unveraendert par.5.

### par.8.5 R2-Ergebnis: das Signal wirkt, ist die Zeit aber nicht wert (2026-11-27)

Durchfuehrung wie par.8.4. K2 lief nach der Formel bis Update 3875 (Endstand u03874; 22.901,4 s
Wanduhr Arm / 43,09 s je K1-Update = 531, abgerundet 525 Updates ab u03350). K2 wurde bei
Checkpoint u03724 fuer einen Lauf des Nutzers angehalten und mit Optimizer-Zustand fortgesetzt
(`tools/chains/ppo_r2_resume_k2.ps1`); die Updatezahl stand vorher fest, die Wanduhr von K2 im
Artefakt ist daher keine Planungsgroesse. Messungen auf freier Maschine (Nutzer: "nichts laeuft
parallel").

Staerke ohne Suche, je 1.000 Paare = 2.000 Partien, 200 Bloecke zu 5 Paaren, Einheit Punkte je
Partie (eigene minus fremde Punkte), Block-SE; Seed 20266401:

| Paarung | Punkte-Differenz (SE) | z | Siege | Siegquote Block-z |
| --- | --- | --- | --- | --- |
| Rollout-Arm u03549 gegen K1 u03549 (gleiche Updates) | **+1,53 (0,46)** | **+3,31** | 1.053 : 947 | +2,60 |
| Rollout-Arm u03549 gegen K2 u03874 (gleiche Wanduhr) | **-0,86 (0,52)** | **-1,65** | 954 : 1.046 | -2,02 |

**Verdikt nach par.5:** gegen K1 ueber +2 SE, gegen K2 nicht = das Signal wirkt, aber dieselbe
Zeit in reinem PPO bringt mindestens gleich viel (in der Tendenz mehr). **Kein Uebernehmen**;
die Stufe traegt nicht. Die Mehrzeit: Arm 22.901,4 s gegen K1 8.617,5 s fuer dieselben 200
Updates, Faktor 2,66 (davon 14.003 s = 61 % in den Rollouts).

Lehrer-Statistik des Arms (n = 200 Updates, Summe): 22.603 geparkte Stellungen, davon 2.926 ohne
Klon (13 %); 542.472 Rollouts, 0 abgeschnitten; 12.542 Abweichungen unter 19.677 ausgespielten
Stellungen (64 %); 2.665 Lehr-Zeilen (13,5 %, rund 13 je Update); 67.734 Wert-Zeilen.

**Standard-Kennzahlen** (Grundmenge je 2.000 Partien, Einheit je Partie und Seite; Differenz
Arm minus Kontrollarm mit Block-SE; Gegenproben Spalten/Zeilen ohne Verstoss; Artefakte
`ppo_r2_rollout/measure_rollout_vs_{k1,k2}_metrics.json`):

| Kennzahl | Arm | K1 | Arm - K1 | K2 | Arm - K2 |
| --- | --- | --- | --- | --- | --- |
| eigene Punkte | 68,67 | 67,14 | +1,53 (0,46) | 68,88 | -0,86 (0,52) |
| Strafpunkte | 11,75 | 12,61 | -0,85 (0,20) | 12,40 | -0,68 (0,20) |
| Ueberlauf-Ereignisse | 4,79 | 4,96 | -0,17 (0,06) | 4,98 | -0,22 (0,06) |
| Nahmen direkt auf die Strafleiste | 1,27 | 1,48 | | 1,43 | |
| volle Spalten | 0,974 | 0,962 | +0,01 (0,03) | 1,014 | -0,08 (0,03) |
| Spalten >= 4 | 2,58 | 2,51 | +0,07 (0,02) | 2,55 | -0,02 (0,02) |
| volle Zeilen / Zeilen >= 4 | 0,075 / 2,75 | 0,031 / 2,67 | +0,04 / +0,09 | 0,053 / 2,72 | +0,01 / +0,02 |
| Wertungsplatten gesamt | 8,84 | 8,74 | +0,11 (0,18) | 8,97 | -0,36 (0,19) |
| Tiling-Punkte Runde 4+5 | 38,54 | 37,38 | | 38,45 | |

Je Kriterium (Arm / K1 / K2, Mittel ueber die Seiten mit aktivem Kriterium, n 692-794 Seiten):
Eckplatten 7,50 / 7,14 / 7,29 (gegen K2 Arm 6,97 im zweiten Match), Vertikale Reihen 8,24 / - /
8,15 im K2-Match, Aeussere Felder 9,78 / 9,62, Mehrfarbige Felder 6,09 / 5,99, Spezialfelder
-9,18 / -8,89; die vollen Werte stehen in den Artefakten. Reihenauslastung (Nahmen je
Musterreihe 1-6): Arm 4,7 / 5,9 / 7,0 / 4,8 / 5,4 / 3,4, K1 und K2 innerhalb von 0,3 je Reihe.

**Was der Lehrer tatsaechlich lehrt:** der klarste Unterschied ist die Strafleiste: gegen beide
Kontrollarme rund 0,7-0,85 Strafpunkte weniger (3,4-4,2 SE) und weniger Ueberlaeufe. Gegen K2
geht das mit weniger vollen Spalten (-0,08, 2,9 SE) und weniger Plattenpunkten einher; K2 holt
seine zusaetzlichen Updates offenbar ueber die Spalten. Beschreibend, keine Leseregel.

**Wertkopf-Probe** (Top-3, Wahl nach Kritiker, gegen dasselbe Netz ohne Vorausschau, je 1.000
Paare, Seed 20266401; Punkte-Differenz mit Block-SE): Arm -18,96 (0,54), K1 -18,36 (0,54), K2
-18,26 (0,59); Bezug u3349 -19,3 (SE 0,56, `PREREG_critic_excursions.md` par.1). Die Wert-Zeilen (rund 340 je
Update) haben den Kritiker nicht zu einer brauchbaren Ordnung der Folgestellungen gebracht; der
Arm liegt nicht besser als die Kontrollarme.

**Rueckwaerts-Pruefung:** `PREREG_critic_excursions.md` par.5 sieht vor, dass Ausfluege hier als
eigener Arm mit eigener Leseregel wieder getestet werden koennen, wenn der Kritiker in R2 schlecht
bleibt. Das ist eingetreten (Probe rund -18 bis -19); ob ein solcher Arm kommt, ist Nutzer-Entscheid
(dort par.8.2 offen: ist der bessere Kritiker den Staerkeverlust wert). Die Ordnungsfrage aus
`PREREG_disagreement_search_teacher.md` par.8.5 ist damit auch hier nicht geloest.

**Folge:** reines PPO bleibt die Linie; P3 gegen Tessa mit K2 u03874
(`PREREG_ppo_entity_training.md` par.9.12), danach Weitertraining ab u03874.
