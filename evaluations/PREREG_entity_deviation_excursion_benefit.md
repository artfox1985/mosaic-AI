<!-- STATUS: OFFEN | Frage: Was bringt Weg C (ein Abweichzug je Partie) dem Policy- und dem Wertkopf der Entity-Linie, was bringt der Ausflug (Weg B) dem Wertkopf, und was muesste an Weg C anders sein, damit er der Policy nachweisbar nuetzt? | Beleg: Nutzen nirgends gemessen; gemessen nur die Nebenwirkung im Sockel: abweichende Seite -3,84 Punkte je Partie [-5,27; -2,32], n 774 (par.3). Vergleichsklassen ohne Weg C entschieden, 2 x 2.000 Partien (par.4); Fenstervergleiche g2-b02 bis g2-b05 nach g3 verschoben, Nutzer 2026-12-11 (par.8). Record-Felder der Abweichstelle (K3) und des Ausflugs gebaut 2026-12-10 (par.9). -->
<!-- OFFEN: Fenstervergleiche g2-b02 bis g2-b05 nach g3 verschoben (par.8) -->
# Weg C und Ausflug: nachweisbarer Nutzen fuer Policy- und Wertkopf

## par.1 Auftrag

Nutzer 2026-12-02/03, in dieser Reihenfolge:
- *"kannst du abschaetzen ob value-deviate und value-excursion gemessen nuetzlich sind fuer unseren value head des
  entity netzes. dafuer wurden sie mal erstellt. wenn nicht koennen wir sie auch weglassen."*
- *"macht weg c als klasse fuer die policy ueberhaupt sinn?"*, gemeint ist der SOCKEL, nicht der Schwarm.
- *"ich hab nicht entschieden, es war eine frage. ich wuerd den nutzen auch gerne irgendwo gemessen sehen"*
- *"ziel waere wenn weg c oder eine abweichung von der normalen policy sockel gefahren wird, auch nachweisbar einen
  nutzen bringt. nur weil es fancy ist brauchen wir es nicht einbauen"*
- *"splitte die weg c und excursion frage evtl. in eine eigene prereg ... dort ist dann die frage: was bringt weg c
  fuer policy und value head. was bring excursion fuer value head. was muesst an weg c geaendert werden dass er fuer
  die policy was bringt"*

Drei Fragen:
- **F1:** Was bringt Weg C im Sockel dem Policy- und dem Wertkopf?
- **F2:** Was bringt der Ausflug (Klasse value-excursion) dem Wertkopf? Mitgefuehrt: dieselbe Frage fuer
  value-deviate (Weg C im Schwarm).
- **F3:** Was muesste an Weg C geaendert werden, damit er der Policy etwas bringt?

Massstab (Nutzer): eine Abweichung vom normalen Spiel bleibt nur, wenn ihr Nutzen nachgewiesen ist. Bis dahin ist
nichts entschieden; die laufende g2-Erzeugung faehrt den Bestand (Weg C in jeder Sockel-Partie, beide
Schwarm-Klassen).

Herkunft: bis 2026-12-03 stand der Stoff in `PREREG_entity_g2_window.md` par.8 Nr. 6; dort bleibt ein Zeiger. Seit
2026-12-08 sind die Zeilen g2-b02 bis g2-b05 der Armtabelle dort (par.5b) nur noch eine Kurzzeile mit Verweis hierher.
Wortlaut der vier Zeilen vor der Kuerzung (unveraendert uebernommen):

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| g2-b02 | Sockel des Erzeugers ohne Weg C (`policy-nodev`, `policy-dice-v2-r1-nodev`) | bringt Weg C im Sockel etwas (Policy, Wert, Arena)? | 4.000 Partien ohne Weg C | Weg-C-Prereg par.5 |
| g2-b03 | `value-plain` an Stelle von value-excursion | bringt der Ausflug dem Wertkopf etwas? | Klasse `value-plain` (Arbeitsname; 4.000 Partien auf der zweiten Maschine eingetaktet, Nutzer 2026-12-03) | Weg-C-Prereg par.6 |
| g2-b04 | `value-plain` an Stelle von value-deviate | bringt Weg C im Schwarm dem Wertkopf etwas? | wie g2-b03 | Weg-C-Prereg par.6 |
| g2-b05 | Wertziele vor der Abweichstelle maskiert | faellt die gemessene Verschiebung (-3,84 Punkte) ins Gewicht? | Abweichstelle je Partie (Zaehlregel offen) | Weg-C-Prereg par.7 K2 |


## par.2 Ausgangslage (gelesen 2026-12-02)

**Was heute laeuft:**
- Sockel: Klassen `policy` und `policy-dice-v2-r1` mit `deviate_prob` 1,0, je 2.000 Partien
  (`models/entity_g2_generation.recipe.json`); uebernommen aus dem DAgger-Rezept (`PREREG_entity_g2_window.md`
  par.3), schon der v35-Sockel `policy-s400` lief so (`PREREG_v35_window.md` par.18). KataGo weicht in 5 % der
  Partien ab (`PREREG_start_position_seeding.md` par.9c, dort am Paper nachgelesen), wir in 100 %.
- Schwarm: `value-deviate` (value_only, Weg C) und `value-excursion` (value_only, Ausflug Weg B mit KL-Abzweig), je
  4.000 Partien je Quelle.
- Mechanik Weg C: die Abweichstelle wird aus dem Partie-Seed gezogen (`deviation_site`,
  `engine/src/self_play.rs:5320`); dort werden Kandidaten gezogen, jeder Folgezustand einmal vom Netz bewertet, der
  beste gespielt, der Suchzug ist ausgeschlossen (Doc-Kommentar zu `deviation_best_action`, ab Zeile 5345). Das
  Policy-Ziel bleibt an jeder Stelle die Suche, nicht der gespielte Zug (`PREREG_v35_window.md` par.18).
- Mit `tau_argmax_from_move` 1 spielt der Sockel ab dem ersten Halbzug argmax; Streuung kommt sonst nur aus
  Startfeld (0,15), Spiegelung, Rueckgabe-Reihenfolge und dem Nachziehen.

**Was gemessen ist (alles 2D-Linie, nichts Entity):**
- (a) Fenster ohne die Ausflug-Klasse, Arena gegen den Arm mit Klasse: Seed 1 77:83, Seed 2 26:44 (McNemar p
  0,035), Verdikt dort "die Ausflug-Klasse traegt" (`PREREG_v28_window.md` par.10, Arme v28-b03/b04).
- (b) Mehr frischer Schwarm: 411:389 gepoolt ueber 2 Seeds, "kein Hebel" (`PREREG_v33_window.md` par.6d).
- (c) Lernzuwachs des Wertkopfs je Klasse: keine Klasse mit CI ueber 0, Punktschaetzer excursion +0,0012, deviate
  +0,0008 (`PREREG_v35_window.md` par.11, Leseregel M2b).
- (d) Schwarm als Policy-Traeger: v35-b10 420:270 = 60,9 %, v35-b16 289:161 = 64,2 % gegen v34-b01
  (`PREREG_v35_window.md` par.18b, par.20b). Beide Arme aendern die TRAEGERMENGE (1.200 bzw. 1.600 statt 400), nicht
  Weg C; sie zeigen, dass Weg-C-Partien als Policy-Traeger nicht schaden, nicht, dass die Abweichung nuetzt.
- Nicht gefunden: ein Arm Sockel mit gegen ohne Weg C; eine eigene Ablation fuer value-deviate; irgendeine dieser
  Messungen fuer die Entity-Linie (Suche ueber die Fenster-Preregs v25-v35 und die Entity-Preregs; eine leere Suche
  ist kein Abwesenheitsbeleg).

**Was sich seit der Entstehung der Klassen geaendert hat:** der Schwarm bleibt bei @400, weil @100 deutlich
schwaecher spielt (`PREREG_entity_g2_generation_sims.md` par.4c: 37 von 50 fuer @400, SPRT-Ende nach 25 Paaren). Eine
Schwarm-Partie kostet damit so viel wie eine normale. Die Frage ist "abweichen oder normal spielen", nicht mehr
"Schwarm oder nichts".

## par.3 Messung 1: Nebenwirkung von Weg C im Sockel (ERLEDIGT 2026-12-02)

**Hypothese (HERLEITUNG):** der Ausgang jeder Weg-C-Partie gehoert zu einer Partie mit einem Nicht-Suchzug; die
Wertziele aller Stellungen VOR der Abweichstelle sind gegen die abweichende Seite verschoben.

**Datenweg:** die abweichende Seite steht in keinem Record, nur in der Log-Zeile `[deviate] ... seed=... player=...`
(`engine/src/self_play.rs`, eprintln im Abweich-Zweig). Die Zeilen der laufenden Sockel-Erzeugung werden seit
2026-12-02 23:39 aus dem Terminal-Tab gesichert: `logs/entity_g2_sockel_deviate_lines.txt` (Stichprobe, nicht
versioniert). Zuordnung zur Partie: Chunk-Seed = Klassen-Seed 20272000 + Chunk-Nummer, Partie-Seed = Chunk-Seed +
(g - 1) * 0x9E3779B97F4A7C15 modulo 2^64 (`engine/src/self_play.rs:8579`); Chunk und g stehen in der `game_id`
(`_c<chunk>_g<nr>`, g ab 1). Gegenprobe an Partie c0_g1 (Seed 20272000, Zeile `move=4 player=1 legal=93`): der
vierte Drafting-Record nach den zwei Startsetzungen hat Spieler 1 und 93 Aktionen.

**Fassung vor dem Lauf (2026-12-02, Lesart des Koordinators, vom Nutzer nicht eigens bestaetigt):** Sonde
`tools/probes/deviate_side_margin_probe.py`, Artefakt `evaluations/artifacts/g2_sockel_deviate_side_margin.json`.
Grundmenge: Partien der Klasse `policy` der laufenden g2-Erzeugung (`data/selfplay_g1-b58-policy_*.pkl`), die zum
Zeitpunkt des Laufs fertig sind UND eine gesicherte Zeile haben. Einheit Punkte je Partie, Endstand
`scores_unclamped`. Messgroesse D = Mittel von (Punkte der abweichenden Seite minus Punkte der anderen);
entscheidend die sitzbereinigte Fassung D_adj = (Mittel(m0 | Brett 0 weicht ab) minus Mittel(m0 | Brett 1 weicht
ab)) / 2 mit m0 = Punkte Brett 0 minus Brett 1. CI: Datei-Bootstrap (10 Partien je Datei). **Leseregel:** CI von
D_adj schliesst 0 ein = keine messbare Verschiebung bei diesem n; CI ganz unter 0 = Verschiebung vorhanden, ihre
Groesse sind die Kosten EINES Abweichzugs; CI ganz unter -3 Punkte (Schwelle wie `PREREG_entity_g2_window.md`
par.7d) = spricht fuer eine kleinere Weg-C-Rate im Sockel oder das Maskieren der Wertziele vor der Abweichstelle.

**Ergebnis (Artefakt wie oben, 12 s neben der laufenden Erzeugung):** n = 774 Partien (die ersten 800 fertigen der
Klasse `policy`, 26 ohne gesicherte Zeile), 80 Dateien. Abweichende Seite Brett 0 in 390, Brett 1 in 384 Partien.

| Groesse | Wert | 95-%-CI |
| --- | --- | --- |
| D_adj, Punkte je Partie | **-3,84** | [-5,27; -2,32] |
| D unbereinigt | -3,84 | [-5,27; -2,27] |
| Siegquote der abweichenden Seite | 43,5 % | [39,7; 47,4] |

Je Runde der Abweichung (ohne CI): R1 -2,88 (n 348), R2 -4,99 (n 222), R3 -3,84 (n 139), R4 -5,15 (n 65);
mittlerer Halbzug der Abweichung 36,9.

**Nach der Leseregel: Verschiebung vorhanden (CI ganz unter 0), die scharfe Schwelle -3 ist nicht erreicht (obere
Grenze -2,32).** Ein Abweichzug kostet die abweichende Seite rund 4 Punkte Endstand; die Wertziele aller Stellungen
davor tragen das. Gemessen ist eine NEBENWIRKUNG, kein Nutzen.

**Einschraenkung:** die Zuordnungskontrolle "Spieler und Aktionszahl am `move`-ten Drafting-Record" trifft 557 von
774; in drei nachgesehenen Fehlfaellen steht der passende Record eine Position daneben. Die Zaehlregel der
Kontrolle ist ungenau, nicht die Seed-Zuordnung (die Seite kommt aus der Log-Zeile). Wer die Abweichstelle selbst
braucht (par.7 Kandidat K2), muss die Zaehlregel erst klaeren.

## par.4 Vergleichsklassen ohne Weg C (ENTSCHIEDEN, Nutzer 2026-12-02)

Nutzer: *"ok, also doch noch 4000 zusaetzlich, 2000 normale und 2000 wuerfel ohne weg c. gut gut. dann haben wir
wirklich genug puffer fuer die verdopplungsanalyse von policy und value head"*.

- Rezept `models/entity_g2_generation_no_deviate.recipe.json`, Klassen `policy-nodev` und
  `policy-dice-v2-r1-nodev`, je 2.000 Partien; alles wie die Sockel-Klassen des Ausgangsrezepts, einziger
  Unterschied `deviate_prob` 0,0.
- Eigene Seeds 20275000 und 20275500 (nicht die der Weg-C-Klassen): gleiche Seeds gaeben gleiche Partieanfaenge,
  und die Klassen sollen in den Verdopplungskurven (`PREREG_entity_g2_dose_curve.md` par.7b) auch GEMEINSAM mit dem
  Weg-C-Sockel im Fenster liegen koennen.
- Eigene Rezeptdatei, weil die Sockel-Kette das Ausgangsrezept je Klasse neu liest.
- Start: Kette `tools/chains/entity_g2_sockel_nodev_generation.ps1` wartet auf das Ende des Sockels (im Kopf der
  Kette: Start-Freigabe des Nutzers *"takte das ein"*; von einer anderen Sitzung angelegt, hier nur gelesen).
- Kosten (HOCHRECHNUNG aus den Dateinamen der Klasse `policy`: 800 Partien zwischen 23:03 und 23:40): rund
  anderthalb Stunden je 2.000 Partien fuer `policy-nodev`; fuer die Wuerfel-Klasse liegt noch keine Zahl vor.
- Das Rezept ist syntaktisch geprueft, nicht probegelaufen.

## par.5 F1: Fenstervergleich Sockel mit gegen ohne Weg C (GEPLANT, Regel VOR dem Training festzulegen)

Arme (Nummern aus `PREREG_entity_g2_window.md` par.5b): **g2-b01** = Fenster nach par.4 des Fensters (Sockel mit
Weg C); **g2-b02** = dasselbe Fenster, die 4.000 Sockel-Partien des Erzeugers ersetzt durch `policy-nodev` und
`policy-dice-v2-r1-nodev`. Gleiche Groesse, gleiches Rezept, je 2 Seeds.

Messgroessen (ENTWURF): (a) Policy-Fehler und Brier bzw. U-Brier je Runde auf dem festen Val-Satz, gepaart ueber
Dateien; (b) eine gespiegelte Arena g2-b02 gegen g2-b01 nach Stammdatei par.7a (Nutzer: *"was weg c wirklich in der
arena bringt"*), sechs Standard-Kennzahlen; (c) die Reaktion R1 und R2 aus par.7, PFLICHT (par.7 Ausrichtung).

Mitzulesen:
- Die 2.000 Tessa-Sockel-Partien sind in beiden Armen dieselben und mit Weg C gespielt; der Arm "ohne" ist nur zu
  zwei Dritteln ohne.
- Fuer den Wertkopf ist der Tausch duenn (4.000 von 26.000 Partien mit Wertziel). Der Arm beantwortet vor allem
  die Policy-Seite und ueber die Arena die Staerke.
- Der feste Val-Satz besteht aus Tessa-Partien (`PREREG_entity_g2_window.md` par.6); ob sie mit Weg C gespielt
  sind, ist fuer (a) zu pruefen, bevor die Regel steht (ein Val-Satz mit Weg C bevorzugt den Arm mit Weg C).

## par.6 F2: Ausflug und value-deviate im Schwarm (GEPLANT, Menge und Maschine offen)

Nutzer 2026-12-02: *"aehnliches auch fuer die excursion klasse des value heads"*.

VORSCHLAG des Koordinators, nicht bestaetigt: EINE Klasse `value-plain` (value_only, main 400, keine Abweichung,
kein Ausflug) mit 4.000 Partien des Erzeugers g1-b58 dient als Ersatz fuer beide Schwarm-Klassen. Arme: **g2-b03**
= Fenster von g2-b01 mit `value-plain` an Stelle von `g1-b58-value-excursion`; **g2-b04** = dasselbe an Stelle von
`g1-b58-value-deviate`. Je 2 Seeds. Messgroessen (ENTWURF): Brier und U-Brier je Runde auf dem festen Val-Satz,
Kalibrierungs-Steigung, bei Unterschied eine Arena.

**Stand 2026-12-03 (Nutzer: *"sie ist bereits auf der zweiten maschine eingetaktet"*):** die Vergleichsklasse
normaler Schwarm-Partien laeuft auf der zweiten Maschine. Von hier NICHT einsehbar und deshalb nachzutragen, sobald
die Partien da sind: Klassenname (`value-plain` ist nur der Arbeitsname dieser Prereg; im Baum der Hauptmaschine
steht am 2026-12-03 kein Rezept mit diesem Namen, Suche ueber `models/*.json`, `docs/*.md`, `tools/chains/`),
Seeds und Rezept. Menge und Erzeuger seit 2026-12-03 bekannt (Nutzer: *"auf der zweiten maschine laufen alle g1
schwarm partien + 4000 plain schwarm partien"*): 4.000 normale Schwarm-Partien des Erzeugers, neben dessen
Schwarm-Klassen value-deviate und value-excursion (je 4.000, `models/entity_g2_generation.recipe.json`).

Aufloesung (HERLEITUNG): Seed-Streuung des Brier je Runde 0,001 bis 0,0025 (`PREREG_entity_value_target.md`
par.10.33) gegen Klassen-Punktschaetzer um 0,001 in par.2 (c); 4.000 von 26.000 Partien sind ein kleiner Tausch.
Ein Nullbefund hiesse "bei diesem n nicht aufloesbar", nicht "traegt nicht". Ein Arm, der eine Klasse nur weglaesst,
misst Klasse und Menge zugleich und taugt nicht. Variante ohne Extra-Partien: Fenster ohne value-deviate gegen
Fenster ohne value-excursion (gleich gross); sie sagt nur, welche der beiden mehr traegt.

## par.7 F3: Was an Weg C anders sein muesste (HERLEITUNG, nichts gebaut)

**Was "Nutzen fuer die Policy" heisst, messbar:** auf dem normalen Val-Satz kann Weg C kaum etwas zeigen, denn dort
stehen Stellungen der Hauptlinie. Sein Zweck sind Stellungen NACH einem nicht besten Zug. Deshalb zwei eigene
Messgroessen: (R1) Policy-Fehler auf zurueckgehaltenen Stellungen nach einer Abweichung (Val-Teil der
Weg-C-Klassen, nur Records hinter der Abweichstelle) fuer die Netze g2-b01 und g2-b02; (R2) beide Netze gegen
DENSELBEN Gegner, der abweicht, Margin je Partie (selbe Bauform wie der Reaktionstest der Wuerfel-Klasse, Stammdatei
par.6c, seit 2026-12-08 `PREREG_entity_dice_opening_class.md` par.2; Arena mit abweichender Seite ist UNGEPRUEFT, heute nur im Self-Play verdrahtet).

**Kandidaten fuer eine Aenderung, nach Kosten geordnet:**

| Nr. | Aenderung | Was sie behebt | Kosten |
| --- | --- | --- | --- |
| K1 | Rate senken (KataGo 5 % statt 100 %) | die Verschiebung der Wertziele aus par.3 trifft nur noch einen Bruchteil der Partien | nur Rezept; mit den Klassen aus par.4 als Mischung nachstellbar, ohne neue Erzeugung |
| K2 | Wertziele vor der Abweichstelle maskieren (beide Seiten) | die Verschiebung faellt weg, die Stellungen nach der Abweichung und alle Policy-Ziele bleiben | Trainings-Maske; braucht die Abweichstelle je Partie (Log-Zeilen oder Seed-Formel, par.3), am BESTAND pruefbar. Arm **g2-b05** |
| K3 | Abweichstelle im Record vermerken | macht K2 und R1 ohne Log moeglich | Record-Feld, muss VOR der naechsten Erzeugung im Wheel sein (g3). **GEBAUT 2026-12-10**, par.9 |
| K4 | Stelle waehlen statt wuerfeln: dort abweichen, wo Suche und Prior auseinanderliegen | Abweichungen landen, wo die Policy noch etwas zu lernen hat | Motor; der KL-Abzweig des Ausflugs (`excursion_kl_weight`) ist das Vorbild |
| K5 | Anders abweichen: aus der Suchverteilung ziehen statt "bester von 6 Zufallskandidaten per Netzbewertung" | die Abweichung ist ein Zug, den die Suche selbst fuer moeglich haelt | Motor; entspricht Temperatur an EINER Stelle |
| K6 | Mehr als eine Abweichung je Partie (KataGo haengt bei einem Viertel eine weitere an) | mehr Stellungen abseits der Hauptlinie je Partie | Motor; vergroessert die Verschiebung aus par.3 |

Einordnung: K1 und K2 zielen auf den Schaden am Wertkopf, K4 bis K6 auf den Nutzen fuer die Policy. Erst wenn
g2-b02 gegen g2-b01 zeigt, ob Weg C in der heutigen Form ueberhaupt etwas bewegt, lohnt ein Motor-Umbau.

**Ausrichtung (Nutzer 2026-12-03: *"wir koennen die billigen fuer den wertkopf im sockel mitnehmen. ich wuerd mich
mit weg c aber mehr auf die policy fokussieren, da wir den schwarm mit dem ausflug priorisieren"*, auf die
Einschaetzung des Koordinators dann *"Ja, eintragen"*):** Weg C dient im Sockel der POLICY; die Abdeckung fuer den
Wertkopf uebernimmt der Schwarm mit dem Ausflug. Daraus folgt (Einschaetzung des Koordinators, HERLEITUNG, nichts
gemessen):
- **Von den billigen nur K2 (Maske), nicht K1 (Rate).** Eine kleinere Rate heisst weniger Stellungen abseits der
  Hauptlinie und widerspricht dem Policy-Zweck. Die Maske trennt beides: die Wertziele vor der Abweichstelle fallen
  weg, alle Policy-Ziele und alle Stellungen danach bleiben. K1 ist damit ZURUECKGESTELLT, nicht widerlegt.
- **K3 (Abweichstelle als Record-Feld) wird Pflicht vor der Erzeugung von g3**, damit K2 nicht an gesicherten
  Log-Zeilen haengt (Projektlehre: ein Feld, das erst nach dem Start ins Wheel kommt, fehlt der ganzen Generation).
- **Neuer Kandidat K7, aus K4 und K5 zusammengezogen:** dort abweichen, wo Suche und Prior auseinanderliegen, und
  den Favoriten des PRIORS spielen. Heute spielt Weg C den besten von sechs Zufallskandidaten nach einer
  Netzbewertung und fuehrt damit in Stellungen, die weder die Suche noch die Policy von sich aus ansteuert; mit K7
  lernt die Policy auf den Stellungen, in die sie selbst hineinlaufen wuerde, und bekommt dort das Suchziel.
  Warnung aus dem Bestand: der DAgger-Korpus, der derselben Idee folgt, war als alleiniger Afterburner-Korpus ohne
  Wirkung (`PREREG_entity_g2_window.md` par.2); andere Anordnung, aber Grund genug, K7 erst zu messen. Motor-Umbau,
  fruehestens fuer g3.
- **Die Reaktions-Messungen R1 und R2 sind PFLICHT fuer jeden Policy-Befund zu Weg C**, die Arena allein reicht
  nicht: im eigenen Spiel zieht das Netz immer den Suchzug, Stellungen nach einem Nicht-Suchzug entstehen dort nur
  beim Gegner und in den Nebenaesten des Suchbaums. Eine Arena g2-b02 gegen g2-b01 kann null zeigen, obwohl Weg C
  gegen andersartige Gegner hilft.
- **Reihenfolge:** erst g2-b02 und g2-b05 auf vorhandenen Daten (nichts am Motor), K7 erst danach.

## par.8 Reihenfolge und offene Punkte

**NACH g3 VERSCHOBEN (Nutzer 2026-12-11: *"Nach g3 schieben"*).** Die Arme g2-b02 bis g2-b05 (par.5 bis par.7) laufen
in g2 nicht mehr; keiner ist trainiert, keine Leseregel festgelegt. Vorhanden sind die Partien dafuer (in `data/`
gezaehlt 2026-12-11: 200 Dateien `selfplay_g1-b58-policy-nodev`, 400 Dateien `selfplay_g1-b58-value-plain`). In g3 werden
die Fragen neu zugeschnitten: Weg C und Ausflug laufen dort im Erzeuger g2-b87, die Record-Felder `deviation` und
`excursion_branch` (par.9) machen K2 ohne Log moeglich; ob die g1-b58-Partien als Vergleichsklasse noch taugen, ist
dabei zu entscheiden. Die Nummern g2-b02 bis g2-b05 bleiben vergeben und werden nicht wiederverwendet.

1. Erzeugung der Klassen ohne Weg C (par.4), nach dem Sockel.
2. Regeln fuer g2-b02 (par.5) festlegen, dabei den Val-Satz auf Weg C pruefen.
3. `value-plain` (par.6): 4.000 Partien auf der zweiten Maschine eingetaktet (Nutzer 2026-12-03); Klassenname, Seeds, Rezept nachtragen.
4. Zaehlregel der Abweichstelle klaeren (par.3 Einschraenkung), dann g2-b05 (K2) registrieren.
5. R1 und R2 bauen (par.7; Arena mit abweichender Seite ist ungeprueft), vor der Auswertung von g2-b02.
6. Auswertung im g2-Training; danach Nutzer-Entscheid je Klasse: bleibt, aendert sich, faellt weg.
7. Vor der Erzeugung von g3: K3 (Record-Feld der Abweichstelle) ins Wheel (GEBAUT 2026-12-10, par.9; offen nur die
   Zaehlung am Probe-Chunk der g3-Erzeugung); K7 nur, wenn g2-b02 dafuer spricht.

## par.9 Bau K3 plus Abzweigstelle des Ausflugs (Nutzer 2026-12-10: *"Jetzt bauen, mit Ausflug"*)

Bauform, VOR dem Bau eingetragen (Felder rein additiv; ohne Abweichung und ohne Ausflug keine neuen Felder, die
Records bleiben bytegleich; kein Knopf, kein RNG-Zug):

- **`deviation`** auf JEDEM Record einer Partie, in der eine Abweichung WIRKLICH gespielt wurde (Weg C in der
  Hauptpartie oder die erzwungene Abweichung am ersten Halbzug eines Ausflugs): `{"source": "wegc" | "excursion",
  "move", "round", "index", "player", "rel"}`. `move` = `move_number` der Schleife (1-basiert, zaehlt nur echte
  Drafting-Entscheide, BEIDE Spieler zusammen); `index` = Drafting-Entscheid innerhalb der Runde (1-basiert, beide
  Spieler, die Grundmenge von `DEVIATE_ROUND_MASS`). Im Ausflug zaehlen beide ab dem Ausflugs-Start neu (dort
  immer `move` 1, `index` 1); die Lage in der Hauptpartie traegt `excursion_branch`. `player` = abweichende
  Seite. `rel` je Record: -1 vor dem abweichenden Entscheid, 0 der Record DIESES Entscheids (Zustand vor dem
  abweichenden Zug, Policy-Ziel = Suche), +1 danach. Grundmenge von `rel`: alle Records der Partie in Reihenfolge
  der Erzeugung (Start-, Drafting-, Tiling-, Wuerfel-Records). Damit braucht K2 (Maske `rel` = -1) und R1
  (`rel` = +1) weder Log-Zeilen noch Record-Reihenfolge.
- **`excursion_branch`** auf jedem Record einer Ausflugspartie (`game_id` `<gid>_x1`): `{"main_game_id", "move",
  "round", "index"}` der Abzweigstelle in der HAUPTPARTIE (Einheiten wie oben, gezaehlt in der Hauptpartie).
- **`excursion_branch_site`** = true auf dem Record der Hauptpartie an der Abzweigstelle (Zustand "Stellung A").
  Gesetzt, sobald das Reservoir die Stelle gezogen hat; ob der Ausflug danach behalten oder verworfen wurde
  (Abweichung kam nicht zustande, Watchdog), zeigt nur das Vorhandensein von `<gid>_x1` im Korpus.
- Pruefung (geaendert gegen den Plan): statt eines Rust-Tests auf einer ganzen Partie (der Weg-C-Knopf ist ein
  prozessweit gecachter Umgebungswert, in der Testsuite nicht sauber setzbar) Unit-Tests der beiden reinen
  Funktionen plus Probepartien aus dem echten g2-Rezept; Anker-Drift; Toleranz-Test des Korpus-Lesers.

**GEBAUT 2026-12-10** (`engine/src/self_play.rs`: `DeviationSite`, `BranchSite`, `deviation_field`,
`stamp_excursion_branch`; Stempel in `unified_game_loop` und im Ausflugs-Abschluss von `run_net_self_play`).
Belege, alle auf dem Wheel nach dem Fix unten:
- Probepartien `models/entity_g2_generation.recipe.json`, Erzeuger g1-b58, je 2 Partien, Seed 20279100, Ausgabe nur
  in einen Scratch-Ordner (`MOSAIC_DATA_DIR`): `value-deviate` 2 von 2 Partien mit `deviation` auf allen Records
  (195 und 210 Records; je 2 Records `rel` -1, genau einer 0, Rest +1; Stelle Runde 1, Index 1, Zug 1, wie die
  `[deviate]`-Logzeile). `value-excursion`: beide Hauptpartien ohne `deviation`, je genau ein Record
  `excursion_branch_site`; beide Ausfluege (153 und 187 Records) mit `excursion_branch` und `deviation` (source
  excursion, `rel` 0 am ersten Record) auf jedem Record. Der markierte Hauptpartie-Record hat dieselben legalen
  Zuege wie der erste Ausflugs-Record; der Zustand unterscheidet sich nur in Beutelreihenfolge, Chip- und
  Kuppelvorrat und den Fabrik-Chips, also dem, was die Neumischung #14 (`excursion_reshuffle` im Rezept) mischt.
- **Fix waehrend der Probe:** im ersten Wheel trugen auch die `_x1`-Records ein `excursion_branch_site`, weil die
  Ausflugs-Schleife bei Knopf 1,0 selbst eine Reservoir-Stelle zieht, die nie ausgespielt wird. Seitdem nur in
  der Hauptpartie gesetzt; Wiederholung: `_x1`-Records 0, Hauptpartien je 1.
- Anker-Drift GRUEN auf beiden Wheels (1.763 Schritte Feld fuer Feld gleich;
  `evaluations/artifacts/anchor_drift_live_wheel_20261210_deviation_fields.json` und `..._20261210b_...json`).
  Rust-Lib-Suite 1.015 gruen (31 ignoriert), `cargo test --release --no-run` gruen,
  `tools/tests/test_g2_record_fields_tolerated.py` mit den drei neuen Feldern gruen (Cache bytegleich mit und ohne).
- Nicht gebaut: der Korpus-Leser wertet die Felder noch nicht aus (Maske K2, Auswahl R1); fuer den g2-Bestand
  bleibt K2 auf Log-Zeilen angewiesen.
