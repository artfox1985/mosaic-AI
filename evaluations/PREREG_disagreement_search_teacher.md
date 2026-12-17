<!-- STATUS: ENTSCHIEDEN | Frage: Macht eine kleine, auf der GPU gebuendelte Suche als LEHRER im Training (nur an Stellen, wo Suche und Netz auseinanderliegen) das suchfreie Entity-Netz staerker als reines PPO, bei vertretbarer Mehrzeit? | Beleg: Stufe M TRAEGT (u3349 gegen u2549 +4,16 Punkte, 8 SE; par.8.3) (das Rezept `ppo_entity.recipe.json` ist mit der PPO-Linie am 2026-11-30 entfernt). S1 faellt aus: Wertkopf-Probe auch nach den Ausfluegen -16,9 (par.8.5); weiter in PREREG_coupled_sibling_rollouts.md. -->

# Vorregistrierung: Suche als Lehrer an den Abweichungsstellen, Margin-Kritiker

**Angelegt 2026-11-25, VOR jedem Bau und jeder Messung.** Die Verlaengerung P5b
(`PREREG_ppo_entity_training.md` par.5) laeuft beim Anlegen; nichts aus dieser Datei startet vor
ihrem Ende (Messungen exklusiv, ein Build ist Nebenlast).

## par.0 Anlass und Nutzer-Vorgaben

Auf die Frage, wie eine Suche das Entity-Netz besser machen koennte, Nutzer 2026-11-25:

- *"vielleicht lässt sich ppo und suche ja in serie schalten in einer generation. sprich mit ppo
  starten und dann feintuning mit der suche"*
- *"ich würd hauptsächlich dort den fokus reinstecken wo suche und netz auseinanderliegen. das
  dann gebündelt über viele partien auf der gpu."*
- *"die differenz zum gegner wollten wir sowieso mit rein nehmen."*
- Auf die Frage nach der Reihenfolge: *"Ja, M als Nächstes"*.
- *"und ich würd eine wirklich einfach suche verwenden ohne die ganzen anpassungen/krücken und
  knöpfe die wir bei tessa implementiert haben"* (bindend fuer B1, par.3 S1).

**Abgrenzung:** das fertige Netz spielt weiter OHNE Suche. Die Suche ist nur Lehrer im Training.
Die Entscheidung vom 2026-11-24, die Entity-Linie nicht als "Netz in der Suche" zu planen, bleibt
unberuehrt; diese Prereg plant keine Suche zur Spielzeit. Tessa (Modell, Spec, Tiling-Pfad) bleibt
unveraendert.

## par.1 Frage

Lernt das Entity-Netz mehr, wenn PPO an den Stellungen, an denen eine kleine Suche einen anderen
Zug waehlt als das Netz, zusaetzlich die Zugverteilung der Suche nachlernt (Destillation), als mit
PPO allein, bei gleicher Updatezahl und einer Mehrzeit, die der Nutzer fuer tragbar haelt?

## par.2 Was vorher feststeht (in dieser Sitzung geprueft)

- **Kosten einer Generation der Tessa-Kette** (`docs/measured_runtimes.md`, Abschnitt "Generation
  v30"): Erzeugung mit Suche 49.911,7 s = 13,86 h fuer 12.000 Partien @100 (3,7-4,7 s je
  Partie, CPU, threads 11); Training 12 Epochen 1,0-1,6 h auf der GPU. Teuer war die Erzeugung
  mit Suche, nicht das Training.
- **PPO-Rollouts** (dieselbe Datei, Zeile P5-Langlauf): 409.600 Partien in 31.624 s, also 0,077
  s je Partie. Eine Partie mit Suche @100 kostet damit rund das 50- bis 60-Fache `[HERGELEITET]`
  aus den beiden Werten je Partie.
- **Entity-Netz in der bestehenden CPU-Suche:** kalt trainiert 22:58 gegen Tessa @400
  (`PREREG_entity_attention_architecture.md` par.12); u00949 als Prior/Value @400 gegen Tessa
  6:14 (Probe mit 10 Paaren, keine Messung, `PREREG_ppo_entity_training.md` par.5 P3). In dieser
  Suche tiled jede Seite mit Loeser plus Value-Stichentscheid, und Stapelplatten-Priors kommen aus
  IDs, die PPO nie trainiert hat. Die bestehende Suche ist darum NICHT der Lehrer dieser Prereg.
- **1-Ply-Vorausschau mit dem Wertkopf schadet** (`PREREG_ppo_entity_training.md` par.9.7):
  u00949 mit Top-3-Vorausschau gegen sich ohne, 1.000 Paare, -10,54 Punkte Margin (Block-SE
  0,57). Damals lief PPO mit Sieg-Belohnung; Einordnung dort: der Wertkopf ordnet Folgestellungen
  schlechter als die Policy die Zuege. Jede Suche haengt am Wertkopf; diese Lehre ist die erste
  Huerde (par.3, Stufe M und S1).
- **Kritiker heute:** im Punkte-Modus liest `tools/ppo/ppo_train.py:252-254` Ausgabe 3
  (Punkte-Kopf, eigener Endstand) als Wert. Der Checkpoint `ppo_p5/ppo_u01749.pth` traegt einen
  `opp_points_head` (am Zustandsdict nachgesehen), den PPO NICHT trainiert; ob er nach 1.749
  Updates auf dem geteilten Rumpf noch etwas taugt, ist `[NICHT GEMESSEN]`.
- **Bausteine in der Engine:** `GameSlot::fork_with_rng` und `GameSlot::successors`
  (`engine/src/batch_env.rs:1091`, `:1136`) liefern Folgestellungen auf sichtbarer Information mit
  frischem Zufallsstrom (Test `successors_match_real_step_on_visible_information`). Eine
  mehrstufige Suche ueber die Batch-Umgebung gibt es NICHT; sie braucht einen Rust-Bau.

## par.3 Stufen

Jede Stufe hat eine Leseregel (par.5); faellt eine Stufe durch, entscheidet der Nutzer, ob die
naechste ueberhaupt laeuft.

### M: Margin-Kritiker (Voraussetzung, und vom Nutzer ohnehin gewollt)

- **Belohnung:** r = Delta(eigene Punkte + Phi_eigen) - beta * Delta(Gegnerpunkte + Phi_gegner),
  Phi wie P5 (Platten, faellige Strafe), beim Gegner OHNE Huellenterm (der Huellenterm ist eine
  Lenkung des Lernenden, keine Bewertung des Gegners). Am Partieende Phi = 0, die Summe ist exakt
  die Endstands-Differenz mal beta.
- **beta:** 1,0 (Nullsumme) fuer Rauchtest und Langlauf; Nutzer gab "M als Naechstes" auf den
  Vorschlag 1,0 frei, eine andere Zahl hat er nicht genannt.
- **Kritiker, gebaut 2026-11-25 (Bauform (a)):** Punkte-Kopf und `opp_points_head` werden
  getrennt trainiert, jeder auf seinen Endstand * 0,01 (TD(lambda)-Ziel wie in P5). Weil GAE linear
  in Belohnung und Wert ist, gilt Vorteil(Margin) = Vorteil(eigen) - beta * Vorteil(Gegner); so
  rechnet `ppo_train.py --reward margin --margin-beta` (zwei GAE-Laeufe je Partie und Sitz, die
  Policy lernt auf der Differenz). Beide Koepfe haben einen tanh-Ausgang (`neural_net.py`), gleiche
  Skala. Die Suche sieht dadurch beide Groessen getrennt.
- **Gegner-Potential ohne Huelle ohne Rust-Bau:** ein zweiter Aufruf `potentials(..., hull_w=0)`
  je Schritt, gelesen am Sitz des Gegners. Kosten je Update `[NICHT GEMESSEN]`, kommen aus dem
  Rauchtest-Manifest.
- **Diagnose im Manifest:** zusaetzlich `explained_variance_opp` je Update.
- **Ungeprueft beim Anlegen:** der Code lief noch nicht (Messfenster P5b, kein Testlauf neben dem
  Langlauf). Syntax geprueft (`py_compile`), Logik nur gelesen.
- **Rauchtest (vor dem Langlauf):** `tools/chains/ppo_m_smoke.ps1`, startet automatisch nach den
  P5b-Messpunkten: 40 Updates ab `ppo_p5b/ppo_u02549.pth` (u02550-u02589), Rezept wie P5b plus
  `--reward margin --margin-beta 1.0`, Kritiker-Aufwaermen 5 Updates (der Gegnerkopf ist seit u00949
  untrainiert, P5 kam mit 3 aus), Ordner `evaluations/artifacts/ppo_m_smoke`. Danach u02589 gegen
  u02549 ohne Suche und die Wertkopf-Probe am selben Stand, je 200 Paare, Blockgroesse 5, Seed
  20265801 (wie die P5-Rauchtests), Logs, Standard-Kennzahlen.
- **Langlauf:** Rezept des Rauchtests, 800 Updates ab u02549, Messpunkte alle 200 gegen u02549
  (1.000 Paare, Blockgroesse 5, Logs, Standard-Kennzahlen). Start erst nach Sichtung des Rauchtests
  (par.5), Seed fuer die Messpunkte vorher greppen.
- **Wertkopf-Probe (billig, Werkzeug vorhanden):** die Top-3-Vorausschau aus par.9.7 mit dem
  Margin-Kritiker wiederholen (`nosearch_match.py --lookahead-a --lookahead-top-k 3`). Am Code
  geprueft: bisher las `lookahead_choose` den Value-Kopf (Ausgabe 1, Sieg); neu `--lookahead-value
  margin` = Punkte-Kopf minus beta * `opp_points_head` aus Sicht des dort Ziehenden. Endstellungen
  liefert die Engine nur als +-1 (Sieg/Niederlage, `batch_env.rs` `lookahead_observations`); im
  Margin-Wert zaehlen sie damit wie +-100 Punkte. Betrifft nur den letzten Entscheid einer Partie,
  hingenommen. Rauchtest-Probe mit 200 Paaren ist Richtung, die Leseregel unten gilt am Langlauf mit
  1.000 Paaren. Sie zeigt, ob der Wertkopf
  inzwischen Folgestellungen ordnen kann; ohne das hat jede Suche nichts zu lehren.

### S1: Abweichungsmessung (Diagnose, kein Training)

- **Bau B1:** gebuendelte Suche ueber die Batch-Umgebung. Je Partie ein Baum, Blattbewertungen
  ALLER Partien in einem Netzaufruf auf der GPU. Wert an den Blaettern: Margin-Kritiker aus M; am
  Partieende die exakte Endstands-Differenz. Tiling mit der gelernten Policy, nicht mit dem Loeser.
  Zufallsknoten (Nachziehen, Kuppelstapel) mit frischem Zufallsstrom wie `fork_with_rng`; die Suche
  sieht nur, was der Spieler am Zug rechtmaessig weiss. **Jede neue Misch- oder Kuerzungsstelle
  wird in `docs/architecture_reference.md`, Abschnitt "Wo der Code Information ABSICHTLICH
  vernichtet", eingetragen** (CLAUDE.md, "Symmetrische Defekte sieht keine Arena").
  **Einfach, bindend (Nutzer 2026-11-25):** keine der Tessa-Anpassungen, Kruecken und Knoepfe, also
  kein Loeser-Tiling, kein Value-Stichentscheid, keine Wurzel-Margin- oder Score-Utility-Terme, kein
  Stoerer- oder Denial-Pfad, keine Runde-5-Sonderbehandlung, kein Root-Noise-Tuning. Nur
  Prior = Policy des Netzes, Wert = Margin-Kritiker, Endstellung = exakte Endstands-Differenz.
  Suchverfahren: Vorschlag Gumbel-Auswahl an der Wurzel mit sequentiellem Halbieren und PUCT darunter
  (das Standardverfahren fuer sehr wenige Simulationen, ohne Zusatzknoepfe); Entscheid beim Bau.
- **Stichprobe:** Stellungen aus Rollouts des Netzes aus M (oder P5b, falls M nicht laeuft), alle
  Phasen, je Stellung Netz-argmax und Such-argmax bei 16, 32 und 128 Simulationen.
- **Gemeldet:** Abweichungsquote (Grundmenge Entscheide mit mehr als einer legalen Aktion, Einheit
  Anteil) je Runde, Drafting/Tiling, Entscheidungsart; dazu, wie gut die billigen Vorfilter die
  Abweichung vorhersagen: Abstand Top-1/Top-2 der Policy, Entropie, Betrag des PPO-Vorteils. Mass:
  Anteil der Abweichungen, die der Filter bei 10 / 20 / 40 Prozent Suchbudget findet.

### S2: Wahrheitsprobe (hat die Suche dort recht?)

- Auf einer Stichprobe von Abweichungsstellen beide Kandidaten (Netz-Zug, Such-Zug) mit
  gekoppelten Fortsetzungen bis Spielende spielen: je Kandidat dieselben M Zufallsstroeme, beide
  Seiten das Netz ohne Suche. Muster wie die "Wahrheitsquelle" in
  `PREREG_entity_attention_architecture.md` (Seitenarm T).
- Gemeldet: mittlerer Margin-Vorteil des Such-Zugs mit SE ueber Stellungen, getrennt nach Phase.

### S3: A/B im Training

- Zwei Arme ab demselben Startpunkt (Endstand M), gleiche Updatezahl, gleiche Seeds:
  **A** PPO plus Destillationsverlust (KL zur Suchverteilung) auf den vom Filter gewaehlten
  Stellungen, **B** PPO allein.
- Gewicht der Destillation, Filterbudget und Simulationszahl aus S1/S2 festgelegt, VOR dem Lauf
  hier nachgetragen.
- Messpunkt: A gegen B ohne Suche, 1.000 Paare, Blockgroesse 5, Logs, Standard-Kennzahlen, dazu
  Wanduhr je Update beider Arme.

## par.4 Was NICHT Teil dieser Prereg ist

- Suche zur Spielzeit, Messungen "Netz in der Suche" gegen Tessa.
- Neue Koepfe ausser der Nutzung des vorhandenen `opp_points_head`.
- Messungen gegen Tessa, solange die Kennzahlen nicht aehnlich sind (Nutzer 2026-11-24).

## par.5 Leseregeln (vor den Ergebnissen festgelegt)

- **M-Rauchtest (Tor zum Langlauf):** Lauf ohne Abbruch; `explained_variance_opp` im letzten
  Update >= 0,8 (P5-Rauchtests: eigener Kopf 0,90-0,92 nach 40 Updates); u02589 gegen u02549
  Margin nicht unter -2 Block-SE. Alle drei erfuellt: Langlauf. Sonst Nutzer-Entscheid.
- **M:** Margin-Arm gegen P5b-Endstand: Margin-Differenz > +2 Block-SE heisst, die Margin-
  Belohnung traegt. Innerhalb +-2 SE: neutral, M bleibt als Voraussetzung fuer S1 trotzdem
  zulaessig (der Kritiker ist das Ziel, nicht die Staerke). < -2 SE: Nutzer-Entscheid.
  Wertkopf-Probe: Vorausschau gegen ohne nicht mehr signifikant schlechter (Margin-Differenz >
  -2 SE) ist die Bedingung fuer B1. Bleibt sie deutlich negativ, faellt S1 bis auf Weiteres aus.
  **Praezisiert 2026-11-26, VOR dem Ergebnis des M-Langlaufs (Nutzer: "wir haben nach M sowieso noch
  die ausfluege geplant. das sollte dem kritiker helfen"):** auf M folgt in jedem Fall ein Lauf mit
  Ausfluegen (`--excursion-prob`, `PREREG_ppo_entity_training.md` par.5 P4, ohne Tessa-Partien),
  eigene Vorregistrierung vor dem Start. Die Probe am M-Langlauf ist damit eine Zwischenmessung;
  ueber B1 entscheidet die Wiederholung der Probe nach dem Ausflugs-Lauf (gleiche Leseregel). Die
  Probe bleibt der strengste Fall: sie waehlt allein nach dem Kritiker, eine Suche verrechnet
  Policy und Wert.
- **S1:** Abweichungsquote unter 2 Prozent bei 32 Simulationen: zu wenig Lehrstoff, S3 entfaellt.
  Ueber 30 Prozent: das Verfahren ist kein Vorfilter mehr, sondern Self-Play mit Suche, Kosten neu
  bewerten. Dazwischen: weiter zu S2.
- **S2:** Such-Zug besser mit > 2 SE (gepoolt): weiter zu S3. Sonst lernt das Netz Fehler der
  Suche; S3 entfaellt.
- **S3:** A gegen B Margin > +2 Block-SE UND Mehrzeit je Update innerhalb dessen, was der Nutzer
  vor dem Lauf als tragbar festlegt: die Suche als Lehrer kommt ins Rezept. Sonst nicht.

## par.6 Kosten (`[HERGELEITET]`, nicht gemessen)

- M: wie ein PPO-Lauf, rund 39-40 s je Update (P5-Langlauf), plus Rauchtest.
- B1: Rust-Bau mit Wheel, nur ohne laufende Messung; danach Anker-Invarianz
  (`/mosaic-anchor-invariance`), weil die Engine geaendert wird.
- S1: die Suche kostet je Stellung grob Simulationen mal einen gebuendelten Netzaufruf; wie gut
  die Buendelung auf der GPU skaliert, misst erst B1.
- S3: Mehrzeit je Update etwa (Filterbudget mal Simulationen mal Kosten je Aufruf); konkrete Zahl
  erst aus S1.

## par.7 Offene Nutzer-Entscheide

- (erledigt 2026-11-25: beta 1,0; M startet direkt nach den P5b-Messpunkten, Nutzer "Ja, M als
  Naechstes".)
- Tragbare Mehrzeit je Update fuer S3.

## par.8 Ergebnisse

### par.8.1 M-Rauchtest: Tor bestanden, Wertkopf-Probe stark negativ (2026-11-26)

Durchfuehrung wie in par.3 M registriert (`tools/chains/ppo_m_smoke.ps1`, Start 2026-11-25 23:26):
40 Updates ab `ppo_p5b/ppo_u02549.pth` (u02550-u02589, 20.480 Partien), Artefakte
`evaluations/artifacts/ppo_m_smoke/`. Danach je 200 Paare = 400 Partien, Blockgroesse 5, 40 Bloecke,
Seed 20265801, argmax, Logs; Differenz A - B mit Block-SE, Grundmenge Partien je Seite.

- **Kritiker:** `explained_variance_opp` (Gegnerkopf gegen die Gegner-Returns, Grundmenge
  Lern-Entscheide des Updates) -0,25 im ersten Update, 0,41 / 0,59 / 0,73 / 0,82 in den Updates
  2-5, 0,915 im letzten. Der eigene Kopf blieb bei 0,95-0,96. approx_kl 0,044 im ersten Update
  (Aufwaermen, nur Wertverlust; der geteilte Rumpf bewegt die Policy mit, wie in P5), danach um 0,01.
- **Laufzeit:** 1.958,6 s fuer 40 Updates = 49 s je Update, 0,096 s je Partie, threads 0, cuda.
  Gegen P5b (44,8 s) rund +9 %; der Anteil des zweiten `potentials`-Aufrufs ist nicht getrennt
  gemessen.
- **u02589 gegen u02549 ohne Suche:** Punkte 79,36 gegen 79,06, Differenz +0,30 (Block-SE 1,18),
  Siege 0,518 (Block-z +0,65). Strafpunkte 9,59 gegen 8,85 (+0,75; 0,40), volle Spalten 1,43
  gegen 1,53 (-0,11; 0,05), Plattenpunkte 11,45 gegen 11,11 (+0,34; 0,43), Tiling R4+5 +0,20
  (0,61), Huellenmass H 0,78 gegen 0,79 (-0,019; 0,008).
- **Tor par.5 (M-Rauchtest): bestanden.** Lauf ohne Abbruch; `explained_variance_opp` 0,915 >= 0,8;
  Margin +0,30, also nicht unter -2 SE. Der Langlauf ist damit nach der Regel gedeckt und wurde am
  2026-11-26 um 00:03 gestartet (`tools/chains/ppo_m_long.ps1`, Messpunkt-Seed 20265901,
  vorher gegrept).
- **Wertkopf-Probe (Richtung, 200 Paare):** u02589 mit Top-3-Vorausschau und Margin-Wert gegen
  u02589 ohne: Siege 0,098 (Block-z -24,8), Punkte 48,59 gegen 78,11 (-29,5; 1,18). Volle Spalten
  0,51 gegen 1,39, Plattenpunkte 5,02 gegen 11,65, Tiling R4+5 31,1 gegen 40,3, Strafpunkte 13,3
  gegen 10,9. Entscheide mit Vorausschau 31.646, ohne 5.666. Das ist dreimal schlechter als die
  Probe mit dem Sieg-Kopf an u00949 (par.9.7 der PPO-Prereg: -10,5 Punkte, 1.000 Paare).
- **Einordnung `[HERGELEITET]`, nicht gemessen:** der Kritiker kennt nur Stellungen, die die eigene
  Policy erzeugt (PPO-Rollouts, keine Ausfluege). Unter den Top-3 sind Zuege, die die Policy selten
  waehlt; ihre Folgestellungen liegen abseits seiner Trainingsverteilung, und die Unterschiede
  zwischen den Kandidaten (wenige Punkte) liegen unter seinem Fehler (Wertverlust 0,0085 je Kopf,
  also rund 9 Punkte RMS je Kopf bei Skala 0,01). Ein Code-Fehler in der neuen Margin-Lesung ist
  NICHT ausgeschlossen: gelesen wurden Vorzeichen (`sign` aus `lookahead_observations`) und
  Kopfindizes, eine Gegenprobe mit bekanntem Ergebnis fehlt. Nachgelesen 2026-11-26
  (`batch_env.rs`, `lookahead_observations`): die Beobachtung schreibt die Engine aus Sicht des in
  der Folgestellung Ziehenden, `sign` ist -1, wenn das nicht mehr der Handelnde ist. Bei beta = 1
  ist die Margin antisymmetrisch (Sicht des Gegners = minus eigene Sicht), das Umdrehen per `sign`
  ist also richtig. Endstellungen kommen als `final_rewards[actor]` (+-1).
- **Folge fuer die Stufen:** nach der Leseregel par.5 entscheidet die Probe erst am Langlauf (1.000
  Paare). Bleibt sie dort deutlich negativ, faellt S1 aus; die Ausfluege aus P4
  (`PREREG_ppo_entity_training.md` par.5, gebaut, Wertverlust auch auf Zuegen abseits der Policy)
  waeren dann die Voraussetzung vor jeder Suche.

### par.8.2 M-Langlauf: Training fertig, Messpunkte vertagt (2026-11-26)

- **Lauf:** `tools/chains/ppo_m_long.ps1`, 800 Updates u02550-u03349 ab `ppo_p5b/ppo_u02549.pth`,
  Rezept des Rauchtests; Artefakte `evaluations/artifacts/ppo_m/`. Laufzeit (Manifest): Wanduhr
  34.530,6 s, CPU 180.692,6 s, threads 0, 0,0843 s je Partie (1.715.200 Partien, also 43,2 s je
  Update).
- **Messpunkte und Wertkopf-Probe NICHT gelaufen:** auf Nutzerwunsch (Maschine gebraucht) wurde die
  Kette beim Start des ersten Messpunkts (u02749, 09:38:43) beendet. Die vier Messpunkte gegen
  u02549 und die Probe am Endstand (je 1.000 Paare, Seed 20265901, wie in der Kette) stehen aus;
  ohne sie gibt es kein Verdikt nach par.5. Nachholen: die Schleife und die Probe aus der Kette
  ohne den Trainingsaufruf.
- **Trainingsverlauf (Manifest, Mittel je 100 Updates, Grundmenge Lern-Partien gegen den Pool aus
  eigenen juengeren Staenden, Einheit Punkte je Partie):** eigene Punkte 72,2 (u2550-2649) auf 66,7
  (u3250-3313), Margin gegen den Pool 1,8 auf 2,4; EV eigener Kopf 0,95 auf 0,94, EV Gegnerkopf
  0,89 auf 0,93; Entropie 0,44 auf 0,37. **Einordnung `[HERGELEITET]`:** der Pool spielt dieselbe
  Policy, beide Seiten punkten tiefer; das spricht fuer mehr Stoeren als Bauen. Ob das gegen einen
  festen Gegner staerker ist, sagt erst der Messpunkt (Massstab nach Nutzer 2026-11-26: Staerke,
  nicht das Punkteniveau).

### par.8.3 M-Langlauf: Messpunkte, Stufe M traegt (2026-11-26)

Nachgeholt mit `tools/chains/ppo_m_long.ps1 -SkipTraining` (21:01-21:18, Maschine exklusiv). Je
Messpunkt 1.000 Paare gegen `ppo_p5b/ppo_u02549.pth`, also 2.000 Partien je Seite, Blockgroesse 5,
Seed 20265901, argmax, ohne Suche. Differenz A - B in Punkten je Partie, Block-SE; keine Partie
abgeschnitten.

| Messpunkt | Punkte A / B | Differenz (SE) | Siege A | Strafpunkte A / B | volle Spalten A / B | Platten A / B | H A / B |
| --- | --- | --- | --- | --- | --- | --- | --- |
| u2749 | 76,71 / 76,40 | +0,32 (0,55) | 0,513 | 9,49 / 11,13 | 1,38 / 1,45 | 10,84 / 11,21 | 0,769 / 0,777 |
| u2949 | 76,18 / 74,20 | +1,97 (0,48) | 0,531 | 9,39 / 11,26 | 1,25 / 1,43 | 10,37 / 10,80 | 0,750 / 0,772 |
| u3149 | 75,61 / 72,92 | +2,69 (0,47) | 0,549 | 9,73 / 11,75 | 1,16 / 1,42 | 10,46 / 10,52 | 0,729 / 0,771 |
| u3349 | 76,06 / 71,89 | **+4,16 (0,51)** | **0,582** | 9,64 / 12,01 | 1,24 / 1,32 | 10,78 / 10,17 | 0,743 / 0,758 |

- **Verdikt nach par.5 (M):** Margin-Differenz u3349 gegen u2549 +4,16 Punkte, 8,1 SE ueber null
  (Schwelle +2 SE). **Stufe M traegt.** Die Reihe steigt monoton und ist am Ende nicht flach
  (+1,47 Punkte von u3149 auf u3349).
- **Weg zum Vorsprung:** das eigene Niveau bleibt bei rund 76 Punkten; der Gegner u2549 faellt von
  76,4 auf 71,9. Seine Strafpunkte steigen von 11,1 auf 12,0; die eigenen liegen an jedem Messpunkt
  um 1,6 bis 2,4 Punkte darunter (Ueberlaeufe -0,49 bis -0,55 je Partie). Seine Spezialfelder fallen
  von -8,44 auf -9,46. **Einordnung `[HERGELEITET]`:** M gewinnt ueber den Gegner (Stoeren,
  Strafleiste), nicht ueber eigenen Bau; volle Spalten -0,08 bis -0,26, H etwas tiefer. Massstab nach
  Nutzer 2026-11-26 ist die Staerke, nicht das Punkteniveau. Offen bleibt die Gegner-Spezifitaet:
  u2549 ist der eigene Vorgaenger; ob der Vorsprung gegen andere Gegner haelt, ist NICHT gemessen.
- **Plattenpunkte je Kriterium u3349 / u2549:** Ecken 8,04 / 8,40, Mehrfarbig 6,16 / 6,21, Vertikal
  10,15 / 10,17, Aussen 9,99 / 10,17, Spezial -7,16 / -9,46, Farbenreich 0,53 / 0,38, Horizontal
  0,15 / 0,21, Diagonal 0,01 / 0,07. Reihen >= 4: 2,67 / 2,67, volle Reihen 0,04 / 0,06.
- **Wertkopf-Probe u3349** (Top-3-Vorausschau mit Margin-Wert gegen ohne, 1.000 Paare, sonst wie
  oben): Siege 0,223 (Block-z -29,6), Punkte 52,69 gegen 72,04 (**-19,3**; SE 0,56). Volle Spalten
  0,55 gegen 1,22, Platten 5,67 gegen 10,11, Strafpunkte 14,35 gegen 10,77. Weniger schlecht als im
  Rauchtest (-29,5 bei 200 Paaren an u2589), aber klar unter der Bedingung fuer B1 (> -2 SE). Nach
  der Aenderung der Leseregel (par.5, 2026-11-26) entscheidet die Probe NACH dem Ausflugs-Lauf.
- **Laufzeit:** Messpunkte 148-159 s je 1.000 Paare, Probe 356 s.
- **Folge:** Startstand fuer den Ausflugs-Lauf ist u03349 mit Margin-Belohnung.

### par.8.4 Nachtrag: Geschwister-Rollouts als eigene Prereg (2026-11-26)

Auf die Frage, wie der Kritiker lernt, aehnlich gute Kandidaten zu ordnen, ist
`PREREG_coupled_sibling_rollouts.md` angelegt: gekoppelte Rollouts der Top-3 als Lehrer an den
Abweichungs-Stellungen und als Kritiker-Ziel, OHNE Suche. Nutzer: "die suche koennen wir bei
bedarf dann noch immer dran haengen". S1-S3 bleiben hier unveraendert vorregistriert; ob S1
startet, entscheidet weiter die Wertkopf-Probe nach dem Ausflugs-Lauf (par.5).


### par.8.5 Abschluss: S1 faellt nach der Probe am Ausflugs-Lauf aus (2026-11-27)

Die Wiederholung der Wertkopf-Probe nach dem Ausflugs-Lauf (`PREREG_critic_excursions.md` par.8.2)
ergibt an u4149 -16,94 Punkte (SE 0,51, 1.000 Paare): besser als an u3349 (-19,3; 3,1 SE), aber
weit unter -2 SE. Nach par.5 faellt S1 damit bis auf Weiteres aus; S2/S3 haengen an S1 und
entfallen mit. Stufe M bleibt der tragende Befund dieser Prereg (par.8.3) und steht im Rezept
(`models/ppo_entity.recipe.json`). Die Ordnungsfrage des Kritikers geht an
`PREREG_coupled_sibling_rollouts.md`; eine Suche kann dort nach dem Nutzer spaeter angehaengt
werden, dann mit eigener Leseregel.

## Nachtrag 2026-12-17 (Audit Prereg gegen Code)

Das Rezept `models/ppo_entity.recipe.json` (Stufe M) existiert nicht mehr: die PPO-Linie wurde mit Commit `d55382ee` (2026-11-30), die Rezepte ohne Rolle mit `af367a0d` entfernt. Die Aussage "steht im Rezept" gilt nur noch als Protokoll. S1 wurde nie gebaut (Grep auf `lookahead-value`, `clone_world`, `rollout_teacher`: keine Treffer).
