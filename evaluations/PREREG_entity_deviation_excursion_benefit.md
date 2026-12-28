<!-- STATUS: OFFEN | Frage: Bringen Weg C (ein Abweichzug je Partie) und der Ausflug (Weg B) dem Policy- und dem Wertkopf der Entity-Linie einen nachweisbaren Nutzen, und was muesste an Weg C anders sein, damit er der Policy nuetzt? | Beleg: Ausflug: Nutzen in keiner der drei Groessen nachgewiesen, die Klasse entfaellt ab g5 (PREREG_entity_g4_experiment_plan.md par.12i). Weg C: Kontrast g4-b06/b07 gestrichen (par.12j dort), Nutzen ungemessen; Weg C umgebaut (Neuziehen an Zweierwahlen, PREREG_deviation_diversity_rebuild.md par.9), Neuerzeugung abgenommen; umgebaut gegen alt kein Unterschied, z +0,62 (par.12o dort). Weg C bleibt in g5 mit Knopf (Nutzer 2026-12-26, par.12). -->
<!-- OFFEN: Optimieren (F3) ohne Nutzenbeleg fuer Weg C, Nutzer-Entscheid offen (par.11); Wuerfel-Klasse als dritte Vielfalt-Klasse, zurueckgestellt (par.10.9) -->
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

**ZUSCHNITT UEBERHOLT 2026-12-19:** nicht gelaufen; die Vergleichsklasse liegt inzwischen im g3-Korpus, der
Val-Satz ist ein anderer (par.10.1). Neue Fassung der Frage: par.10.5 F1.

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

**ZUSCHNITT UEBERHOLT 2026-12-19:** nicht gelaufen; die `value_only`-Klassen, die hier getauscht wuerden, gibt
es seit g3 nicht mehr (par.10.1). Neue Fassung der Frage: par.10.5 F2. Der Absatz zur Aufloesung gilt weiter.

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

**NACHTRAG 2026-12-19:** K1 und K2 zielen auf eine Verschiebung der Wertziele, die nach par.10.2 vor der
Abweichstelle Rauschen ist (Einschaetzung; seit 2026-12-20 gestrichen, par.10.5 "Weg zur Antwort" Nr. 2); die "Reihenfolge" am Ende dieses
Absatzes ist durch par.10.4 ersetzt. R1 lebt als Diag-1 weiter, R2 bleibt ungebaut.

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

**UEBERHOLT 2026-12-19 durch par.10:** die Liste unten ist der Stand vom 2026-12-11; gueltig sind die Schritte
in par.10.4 und die Entscheide in par.10.5.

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

## par.10 Neuzuschnitt auf den g3-Stand (2026-12-19)

Anlass (Nutzer 2026-12-19): *"schau dir die prereg entity_deviation_excursion_benefit an und gib die einschaetzung
ab wie hilfreich es ist. welche fragen sind nicht gestellt und was wuerde sich ein fachmann noch ansehen"*; auf den
Vorschlag, die Prereg auf den g3-Stand neu zuzuschneiden und drei trainingsfreie Diagnosen als erste Schritte
einzutragen: *"ja mach das"*. Dieser Absatz ist der Zuschnitt, den `PREREG_entity_g3_experiment_plan.md` E9 fuer
Phase 1 vorsah. Entschieden ist damit nichts ausser der Reihenfolge "erst die Diagnosen"; die Leseregeln in par.10.4
sind Fassungen des Koordinators und vom Nutzer nicht eigens bestaetigt.

### par.10.1 Was am Zuschnitt von par.5 bis par.8 nicht mehr gilt (geprueft 2026-12-19)

| Annahme im Bestand | Stand heute | Pruefstelle |
| --- | --- | --- |
| Die Schwarm-Klassen sind `value_only`; der Ausflug dient nur dem Wertkopf (par.2, par.6, F2) | Seit 2026-12-10 laufen alle Partien mit voller Suche und Policy-Ziel; value-deviate und Sockel-Weg-C sind dieselbe Klasse `policy` | `PREREG_entity_g3_window.md` par.13.2 (Entscheid "alle 52.000 Partien mit voller Suche und Policy-Ziel") |
| Weg C steht nur im Sockel (2 x 2.000 Partien, par.2) | Im g3-Rezept tragen `policy` (je Seed 11.000 Partien) und `dice` (je Seed 2.000) `deviate_prob` 1,0, dazu `excursion` je Seed 7.000; der g4-Vorschlag uebernimmt die Arten "aus g3, kein eigener g4-Beleg" | `models/entity_g3_generation.recipe.json`; `PREREG_entity_g4_experiment_plan.md` par.11d |
| Eine Vergleichsklasse ohne Weg C muss eigens erzeugt werden (par.4) | Die Hauptpartien der Klasse `excursion` sind Partien desselben Erzeugers OHNE Abweichung; die Klasse besteht je zur Haelfte aus Hauptpartien und Ausfluegen | Zaehlung par.10.3 |
| Die Abweichstelle steht nur in Log-Zeilen (par.3, par.7 K2) | Das Feld `deviation` traegt Seite, Stelle und `rel` auf jedem Record | par.9; Zaehlung par.10.3 |
| Die Wuerfel-Klasse ist eine eigene Frage (par.7 R2) | Sie weicht ebenfalls ab (`deviate_prob` 1,0) und ist mit Weg C vermengt | `models/entity_g3_generation.recipe.json`, Klassen `s1-dice`, `s2-dice` |
| Fester Val-Satz aus Tessa-Partien (par.5) | g3-Val-Satz: 100 Dateien, davon 58 `policy` (Weg C), 30 `excursion`, 12 `dice-v2-r1`; ein Val-Teil ohne Abweichung sind nur die Hauptpartien der 30 `excursion`-Dateien | `data/window_entity_g3_val.txt`, gezaehlt nach Praefix |
| Die Arme g2-b02 bis g2-b05 werden in g3 neu geschnitten und laufen in Spur G (par.8) | Weder Zuschnitt noch Lauf gefunden: Suche nach "Spur G", "E9" und "nodev" im g3- und im g4-Plan, `data/` ohne `selfplay_g2-b90*-nodev` (eine leere Suche ist kein Abwesenheitsbeleg) | Suche 2026-12-19 |
| K2 (Maske), R1, R2 folgen (par.7, par.8) | Nichts gebaut: `engine/py/` ohne Treffer fuer `deviation`; `train.py` trifft das Wort nur in `check_engine_config`; die Arena setzt `deviate_net: None` | `engine/src/self_play/arena.rs:353` und `:558` |

Die Arme g2-b02 bis g2-b05 passen in ihrer g2-Form damit nicht mehr: b03 und b04 tauschen Klassen, die es nicht
mehr gibt, b02 braeuchte eine Vergleichsklasse, die im g3-Korpus schon liegt, b05 siehe par.10.2. Seit
2026-12-20: b05 faellt, b02 bis b04 haengen an Diag-1 (par.10.5, "Weg zur Antwort" Nr. 2 und 3).

### par.10.2 Lesart von par.3: Rauschen, kein Versatz (HERLEITUNG des Koordinators)

Die Messung aus par.3 steht und wiederholt sich am g3-Korpus (par.10.3). Die Folgerung "die Wertziele aller
Stellungen davor tragen das" (par.3) ist zu stark:

- Die abweichende Seite haengt nur am Partie-Seed (`deviation_site`, `engine/src/self_play/deviate.rs:216`: reine
  Funktion von `game_seed` und `prob`, ohne Spielzustand). Fuer eine Stellung VOR der Abweichstelle ist deshalb
  jede Seite gleich wahrscheinlich die spaeter abweichende (par.3: 390 zu 384). Im Mittel ueber die Partien
  verschiebt das ihr Wertziel nicht; es kommt Streuung dazu.
- Groesse der Streuung: die Margin streut mit rund 22 Punkten je Partie (par.10.3), ein Versatz von 3,84 Punkten
  sind (3,84 / 22)^2 = rund 3 % der Zielvarianz. Die Rechnung nimmt gleiche Kosten je Abweichung an; streuen die
  Kosten stark, ist der Anteil groesser (Diag-2 misst die Verteilung; am g3-Korpus mit -2,82 Punkten und der
  Streuung zwischen den Kostenschichten rund 2 %, untere Schranke, par.10.4b). Gegenprobe ohne diese Annahme: die Margin
  der Weg-C-Partien streut mit 21,55 und 22,79, die der Hauptpartien ohne Abweichung mit 18,81 und 22,71
  (par.10.3, s1 und s2); ein einheitlicher Aufschlag ist daran nicht abzulesen.
- Betroffen sind die Records mit `rel` -1, rund 22 % der Records einer Weg-C-Partie (par.10.3).
- Einen echten Versatz traegt nur der Record mit `rel` 0 (Zustand vor dem abweichenden Zug, am Zug ist die Seite,
  die gleich abweicht): einer je Partie bei rund 210 Records je Partie.
- Nicht gerechnet: die Nichtlinearitaet des Sieg-Ziels in klar entschiedenen Stellungen.

Folge (Einschaetzung, nichts gemessen): K1 (Rate), K2 (Maske) und der Arm g2-b05 beheben einen Schaden am
Wertkopf, den es in dieser Groesse kaum gibt (seit 2026-12-20 gestrichen, par.10.5 "Weg zur Antwort" Nr. 2). Was par.3 NICHT misst, ist die Verteilungsverschiebung: rund 78 %
der Records einer Weg-C-Partie liegen HINTER der Abweichung (`rel` +1). Ob diese Stellungen anders sind als
normale, fragt Diag-1.

### par.10.3 Zaehlung am g3-Korpus (2026-12-19, beschreibend, VORLAEUFIG)

Inline-Zaehlung ohne Sonde im Baum und ohne Artefakt; sie dient der Planung und wird mit Diag-2 ueber alle
Dateien und mit Datei-Bootstrap wiederholt (wiederholt 2026-12-20: par.10.4b, -2,82 statt -3,73). Grundmenge: je 60 gleichmaessig ueber die sortierte Dateiliste
gezogene Dateien von `data/selfplay_g2-b90s{1,2}-policy_*.pkl` (je Seed 1.100 Dateien, jede 18.) und
`data/selfplay_g2-b90s{1,2}-excursion_*.pkl` (701 und 700 Dateien, jede 11.). Endstand `scores_unclamped`,
abweichende Seite aus `deviation.player`.

| Groesse | s1 | s2 | Einheit |
| --- | --- | --- | --- |
| Klasse `policy`: Partien, davon ohne `deviation` | 600, 2 | 600, 9 | Partien |
| Margin der abweichenden Seite | -4,70 (n 598) | -2,74 (n 591) | Punkte je Partie |
| Standardfehler dazu (je Partie, KEIN Datei-Bootstrap) | 0,88 | 0,94 | Punkte |
| Streuung dieser Margin | 21,55 | 22,79 | Punkte |
| Anteil Records mit `rel` -1 | 0,225 | 0,214 | Mittel der Anteile je Partie |
| Runde der Abweichung R1 / R2 / R3 / R4 | 261 / 171 / 112 / 54 | 272 / 169 / 105 / 45 | Partien |
| Klasse `excursion`: Hauptpartien, davon mit `deviation` | 298, 0 | 300, 0 | Partien |
| Ausfluege (`_x1`) | 302 | 300 | Teilpartien |
| Records Hauptpartien / Ausfluege | 62.182 / 41.482 | 62.107 / 41.841 | Records |
| Streuung der Margin der Hauptpartien (Brett 0 minus Brett 1) | 18,81 | 22,71 | Punkte |

Gepoolt aus beiden Zeilen nachgerechnet: -3,73 Punkte je Partie (n 1.189), gegen -3,84 (n 774) am Erzeuger
g1-b58 in par.3. Die Ausfluege stellen rund 40 % der Records ihrer Klasse.

Felder an einer Datei nachgesehen (`selfplay_g2-b90s1-policy_20261212_1713_g5510.pkl`, 10 Partien, 2.099
Records): jede Partie hat genau einen Record `rel` 0; er traegt `played_action`, `valid_actions`,
`root_child_q` (gleich lang, in 10 von 10 ohne Luecke; die REIHENFOLGE ist die von `policy`, nicht die von
`valid_actions`, par.10.4a Nr. 1), `policy` (Aktion und Anteil) und `root_q`. In
`selfplay_g2-b90s1-excursion_20261212_0903_g3510.pkl`: 5 Hauptpartien mit je genau einem Record
`excursion_branch_site`, 5 Ausfluege mit `excursion_branch` und `deviation` (source excursion) auf jedem Record.

### par.10.4 Erste Schritte: drei Diagnosen ohne Training (Diag-2 gemessen, par.10.4b; Diag-3 gemessen, par.10.4d; Diag-1 gemessen, par.10.4f)

Gemeinsam: Grundmenge ist der g3-Korpus des Erzeugers g2-b90 (beide Seeds); CI je Datei gebootstrapt wie in
par.3; jede Sonde schriebe ihr Artefakt mit `laufzeit`-Block nach `evaluations/artifacts/`. Reihenfolge nach
Kosten: Diag-2 und Diag-3 lesen nur Records, Diag-1 braucht in Stufe (b) Inferenz.

**Diag-2, Verteilung der Abweichkosten.** Frage: wie sehen die Abweichzuege aus, plausibler Fehler oder Unsinn?
Bekannt ist bisher nur das Mittel. Grundmenge: die Records mit `rel` 0 der Klasse `policy`, einer je Partie.
Messgroessen je Abweichung: Q-Verlust = groesster Eintrag von `root_child_q` minus Eintrag des gespielten Zugs;
Rang des gespielten Zugs in `root_child_q`; Anteil des gespielten Zugs im Suchziel (`policy`); Zahl der legalen
Zuege; alles je Runde. Dazu die Margin der abweichenden Seite je Terzil des Q-Verlusts (bindet die Schaetzung der
Suche an die gemessenen Kosten) und die Wiederholung von par.3 ueber alle Dateien. Beschreibend, ohne Leseregel:
das Ergebnis waere die Vorgabe fuer K5/K7 (was eine Abweichung treffen soll). Skala, Sicht und der Wert
unbesuchter Kinder von `root_child_q` sind nachgelesen, der Zuschnitt ist danach angepasst: par.10.4a (die
fruehere Angabe "in 2 von 10 Faellen gleich dem groessten Eintrag" ist dort zurueckgenommen). Mitzulesen
(HERLEITUNG): die Auswahlregel "bester von sechs Zufallskandidaten nach einer
Netzbewertung, Suchzug ausgeschlossen" (`deviation_best_action`, `engine/src/self_play/deviate.rs:297`; EIN
Aufrufer fuer Weg C und Ausflug, `engine/src/self_play/game_loop.rs:464`) waehlt Zuege, die der Wertkopf hoch
bewertet und die Suche nicht gewaehlt hat. Das sind Gegenbeispiele fuer den WERTKOPF und passt schlecht zur
Ausrichtung vom 2026-12-03 "Weg C dient der Policy" (par.7).

**Diag-3, Paar Hauptpartie und Ausflug.** Frage: ordnet die Wertseite Geschwisterzuege richtig? Das ist die
Groesse, die die Suche verbraucht. Jeder Ausflug startet in Stellung A seiner Hauptpartie (`excursion_branch`,
`excursion_branch_site`); die Hauptpartie spielt dort den Suchzug, der Ausflug die Abweichung. Grundmenge: alle
Paare der Klasse `excursion`, rund 7.000 (HOCHRECHNUNG aus 602 Ausfluegen in 120 von 1.401 Dateien). Messgroessen
je Paar, aus Sicht der Seite am Zug in A: (a) gemessen, Sieg und Margin im Ausflug minus in der Hauptpartie;
(b) vorhergesagt, Eintrag der Abweichung minus Eintrag des Suchzugs in `root_child_q` des Records A (die Abweichung
ist `played_action` des ersten Ausflugs-Records; Skala von `root_child_q` wie bei Diag-2 vorher nachlesen).
Ausgewertet wuerde die Steigung von (a) auf (b). Die verdeckte
Information wird im Ausflug neu gemischt (`excursion_reshuffle`); die Paare teilen also keinen Zufall, das
Einzelpaar ist Rauschen, nur das Mittel traegt. **Leseregel (Fassung des Koordinators):** Steigung mit CI ueber 0
und 1 im CI = die Ordnung der Suche gilt auch fuer Abweichzuege; gemessene Kosten deutlich groesser als
vorhergesagt (Steigung ueber 1 oder Mittel von (a) unter dem von (b), CI getrennt) = die Wertseite ueberschaetzt
genau die Zuege, die die Auswahlregel zieht, und der Ausflug liefert dem Wertkopf Stoff, den normales Spiel nicht
liefert; CI der Steigung schliesst 0 ein = bei diesem n nicht aufloesbar. Als Bericht dazu: Runde der
Abzweigstellen und Record-Anteil je Runde in Ausfluegen gegen Hauptpartien, denn Ausfluege sind Teilpartien ab der
Abzweigstelle und verschieben das Fenster zu spaeten Runden. Ein Befund "der Ausflug hilft" ist damit vermengt.

**Diag-1, Neuheitstest.** Frage: sind Stellungen hinter einer Abweichung fuer das Netz anders als normale? Stufe
(a) aus den Records: Fehler der Erzeuger-Suche gegen den Ausgang (`root_win_p` gegen `winner`; Bedeutung des
Felds vor dem Lauf im Code nachlesen, UNGEPRUEFT). Stufe (b) mit Inferenz: Policy-Kreuzentropie und Brier eines
vorhandenen g3-Netzes auf den 100 Dateien des g3-Val-Satzes. Schichtung: `rel` -1 gegen +1, Abstand zur
Abweichstelle in Drafting-Entscheiden (1-5, 6-20, ueber 20); Vergleich immer in derselben Runde gegen Records der
Hauptpartien ohne Abweichung. Messgroesse: Differenz der mittleren Fehler (hinter der Abweichung minus normal),
Einheit nats bzw. Brier je Record. **Leseregel (Fassung des Koordinators; geschaerft in par.10.4e):** CI der Differenz im Abstand 1-5
schliesst fuer Policy UND Wert 0 ein = die Stellungen sind nicht messbar anders, die Abdeckung durch Weg C ist
nicht belegt, K7 wird darauf nicht gebaut; CI ganz ueber 0 = sie sind anders, dann lohnt der Vergleich mit vollem
Kontrast (par.10.5). Einschraenkung: jedes vorhandene Entity-Netz ist MIT Weg C trainiert; ein Nullbefund in (b)
kann heissen "nie neu" oder "durch das Training vertraut". Ein Netz ohne Weg C gibt es in der Entity-Linie nicht.
Vorwissen (HERLEITUNG, nichts gemessen): das Spiel streut schon durch Beutel und Fabriken, und ein Fehler von
rund 4 Punkten bei 22 Punkten Streuung liegt vermutlich innerhalb der normalen Stellungsverteilung; erwartet wird
ein kleiner Effekt in beide Richtungen.

### par.10.4a Diag-2: Vorab-Pruefung und Bau (2026-12-19; Ergebnis par.10.4b)

**Vorab-Pruefung im Code (geprueft, Fundstellen je Punkt).** Sie aendert den Zuschnitt von Diag-2 gegenueber
par.10.4 in zwei Punkten (Nr. 1 und Nr. 3).

1. **Reihenfolge.** `root_child_q` laeuft in der Reihenfolge von `policy`, nicht in der von `valid_actions`
   (`engine/src/self_play/net_drafting_policy.rs:196-209`, `engine/src/net_mcts/root_report.rs:749-766`). An der
   Datei `selfplay_g2-b90s1-policy_*` Nr. 301 der sortierten Liste weicht die Aktionsfolge von `policy` in 9 von
   10 Records mit `rel` 0 von der in `valid_actions` ab. Der gespielte Zug ist also in der Aktionsliste von
   `policy` zu suchen. **Damit ist die Angabe in par.10.4 hinfaellig**, in 2 von 10 Faellen sei der gespielte
   Zug gleich dem groessten Eintrag: sie war mit dem Index aus `valid_actions` gerechnet. Dasselbe gilt fuer
   Diag-3.
2. **Sicht und Skala.** Ein Eintrag ist das completed-Q der Suche aus Sicht der Seite am Zug
   (`engine/src/net_mcts/gumbel.rs:295-305`, `:337-350`), auf der Blattwert-Skala 0 bis 1. Der Erzeuger ist ein
   E[u]-Export (`..._moments_leafeu.onnx`, `models/entity_g3_generation.recipe.json`); dort ist der Wert 0,5 +
   E[u] und keine reine Siegwahrscheinlichkeit (`engine/src/net_mcts/leaf_eval.rs:22-23`). UNGEPRUEFT: ob die
   Rundenstauchung der Spec (`leaf_value_round_scale` in `models/g2-b90s1.spec.json`) Q-Verluste verschiedener
   Runden unvergleichbar macht; bis dahin wird der Q-Verlust nur innerhalb einer Runde gelesen. (Nachgelesen
   2026-12-20: ja, Differenzen sind je Runde und je Seed verschieden gestaucht, par.10.4c Nr. 2.)
3. **Unbesuchte Kinder.** Jedes Kind, das die Suche nicht besucht hat, traegt denselben Sammelwert `v_mix`
   (`gumbel.rs:343-347`); die Erzeugung lief mit einer Welt (`NUM_DETERMINIZATIONS` 1,
   `engine/src/net_mcts/determinize.rs:224`, das Rezept setzt die Umgebungsvariable nicht), der Wert ist also
   exakt gleich. Besuchszahlen stehen nicht im Record. Folge: **der Q-Verlust ist nur fuer besuchte Kinder eine
   Schaetzung des Zugs.** Die Sonde trennt deshalb besucht und unbesucht; als unbesucht gilt ein Zug, dessen
   Wert der haeufigste mehrfach vorkommende Wert des Vektors ist. Grenze der Regel: ein einzelnes unbesuchtes
   Kind ist so nicht erkennbar (die Sonde zaehlt diese Faelle).
4. **Bezugspunkt.** Der Suchzug steht im Record mit `rel` 0 nicht (`played_action` ist die Abweichung), und er
   ist nicht zwingend der groesste Eintrag (Zugwahl mit `tau_tiebreak_q` 2: hoechstes Q unter den
   Halving-Ueberlebenden, `net_drafting_policy.rs:239-250`). Der Q-Verlust gegen den groessten Eintrag ist damit
   eine obere Schranke des Verlusts gegen den Suchzug.

**Bau.** `tools/probes/deviation_cost_distribution.py`, nur lesend, `--workers` Leseprozesse, Datei-Bootstrap
(Ziehungen aus `tools/probes/value_residual_report.py`). Ausgabe je Gesamt, Seed und Runde der Abweichung:
Wiederholung von par.3 (Margin der abweichenden Seite, sitzbereinigt, Siegquote, Punkte je Seite); Anteil der
Abweichungen auf ein besuchtes Kind; fuer besuchte: Q-Verlust, Rang unter den besuchten, Anteil ohne Verlust;
fuer unbesuchte: Abstand von `v_mix` zum besten Eintrag (keine Schaetzung des Zugs); Anteil und Rang des
gespielten Zugs im Suchziel; Zahl der legalen Zuege; Margin je Terzil des Q-Verlusts (nur besuchte) und je Terzil
des Anteils im Suchziel (alle). Aufruf:

```
python -u tools/probes/deviation_cost_distribution.py --corpus "s1=data/selfplay_g2-b90s1-policy_*.pkl" --corpus "s2=data/selfplay_g2-b90s2-policy_*.pkl" --workers 2 --out evaluations/artifacts/g3_deviation_cost_distribution.json
```

**Probelauf (Funktionsprobe, KEIN Ergebnis).** Jede 110. Datei je Seed, 20 Dateien, 200 Partien, davon 198 mit
Abweichung und Q-Vektor, 2 ohne `deviation`. Laufzeit 9,2 s Wanduhr mit 2 Prozessen, GEBREMST (neben einer Arena
mit 14 Threads); daraus rund 17 min fuer die 2.200 Dateien (HOCHRECHNUNG). Das Artefakt
`evaluations/artifacts/g3_deviation_cost_distribution.json` traegt bis zum vollen Lauf diesen Probelauf
(`inputs.every` 110) und ist bis dahin keine Quelle. Was der Probelauf ueber die FORM der Daten zeigt
(VORLAEUFIG, n 198 Abweichungen): 50 Abweichstellen haben 2 besuchte Kinder, 114 haben 16; 83
tragen keinen mehrfachen Wert (davon 1 mit mehr Kandidaten als 16, also ein nicht erkennbares unbesuchtes Kind);
3 haben Gleichstaende unter besuchten Kindern. Seit 2026-12-20 traegt das Artefakt den vollen Lauf (par.10.4b).

### par.10.4b Diag-2: Ergebnis (2026-12-20, beschreibend)

**Lauf.** Artefakt `evaluations/artifacts/g3_deviation_cost_distribution.json`, voller Lauf auf der zweiten
Maschine (Anweisung `tools/chains/entity_g3_diag2_remote.md`, Git-Stand `407a8eae`), 8 Leseprozesse statt der 2
in par.10.4a, sonst Aufruf wie dort; Datei-Bootstrap 2.000 Ziehungen, Einheit Datei. Laufzeit 260,4 s Wanduhr,
1.708,6 s CPU, 0,012 s je Partie; eine Nebenlast ist im Artefakt nicht vermerkt. Grundmenge: alle 2.200 Dateien
der Klasse `policy` (1.100 je Seed), 22.000 fertige Partien; davon 21.776 mit Abweichstelle und Q-Vektor, 224
(1,0 %) ohne `deviation`. Einheit: eine Abweichung je Partie; Margin in Punkten je Partie (`scores_unclamped`,
abweichende Seite minus andere).

**1. Wiederholung von par.3 am g3-Korpus.**

| Groesse | gesamt (n 21.776) | s1 (n 10.890) | s2 (n 10.886) | Einheit |
| --- | --- | --- | --- | --- |
| Margin der abweichenden Seite | **-2,82** [-3,09; -2,53] | -2,78 [-3,18; -2,39] | -2,86 [-3,28; -2,46] | Punkte je Partie |
| dto. sitzbereinigt (D_adj wie par.3) | -2,82 [-3,09; -2,53] | -2,78 | -2,86 | Punkte je Partie |
| Siegquote der abweichenden Seite | 45,2 % [44,5; 45,8] | 45,6 % | 44,8 % | Partien |
| Streuung der Margin | 21,68 | 21,53 | 21,84 | Punkte |

Je Runde der Abweichung: R1 -2,97 [-3,39; -2,54] (n 9.892), R2 -2,45 [-2,95; -1,91] (n 5.936), R3 -3,01
[-3,64; -2,36] (n 4.119), R4 -2,77 [-3,75; -1,76] (n 1.829). Anteil der Records vor der Abweichstelle 0,217
[0,215; 0,220] (Mittel der Anteile je Partie), wie par.10.3.

Nach der Leseregel von par.3: Verschiebung vorhanden (CI ganz unter 0), die Schwelle -3 nicht erreicht (obere
Grenze -2,53). Kleiner als par.3 (-3,84, n 774, anderer Erzeuger g1-b58; die CIs ueberlappen) und als die
Inline-Zaehlung par.10.3 (-3,73, n 1.189, ohne Datei-Bootstrap). Die Rundenstaffel von par.3 (R2 -4,99, R4 -5,15,
ohne CI) wiederholt sich nicht: die Kosten sind ueber die Runden flach.

**2. Wo die Abweichungen landen** (Grundmenge 21.776 Abweichungen).

- 60,5 % [59,9; 61,1] treffen ein besuchtes Kind, 39,5 % ein unbesuchtes.
- Legale Zuege: Median 35, p25 2, p75 87, Max 165. Mindestens ein Viertel der Abweichstellen hat 2 legale Zuege;
  dort ist die Abweichung der einzige andere Zug. 5.964 Stellen (27,4 %) haben 2 besuchte Kinder.
- Anteil des gespielten Zugs im Suchziel `policy`: Median 0,00015, p75 0,153, p90 0,385, Mittel 0,103; Rang im
  Suchziel Median 6, p90 73.
- Besuchte (n 13.172): Q-Verlust Median 0,0185, p25 0,0064, p75 0,0436, p90 0,082, Max 0,389, Mittel 0,032;
  Gleichstand mit dem groessten Eintrag 3,2 % [2,9; 3,5]; Rang unter den besuchten Median 2, p90 10; Anteil im
  Suchziel Median 0,082.
- Unbesuchte (n 8.604): Anteil im Suchziel Median 1,6e-7, p90 8,7e-5; Abstand von `v_mix` zum besten Eintrag
  Median 0,032 (keine Schaetzung des Zugs, par.10.4a Nr. 3).
- Q-Verlust der besuchten je Runde, Median: R1 0,012, R2 0,022, R3 0,025, R4 0,024. Ob der niedrige R1-Wert die
  Rundenstauchung ist (R1-Faktor 0,4141 in `leaf_value_round_scale`, `models/g2-b90s1.spec.json`), ist
  UNGEPRUEFT (par.10.4a Nr. 2). Nachtrag 2026-12-20: die Stauchung wirkt so auf die Q-Differenzen (par.10.4c
  Nr. 2); die Q-Verlust-Terzile unten sind damit ueber Runden mit verschiedenem Massstab gepoolt.
- Unsichere Zuordnung: 59 Stellen ohne besuchtes Kind, 98 mit mehr Kandidaten als 16 (ein unbesuchtes Kind nicht
  erkennbar), 190 mit Gleichstand unter besuchten; zusammen 347 (1,6 %), nicht ausgeschlossen.

**3. Kosten nach Art der Abweichung** (Margin der abweichenden Seite, Punkte je Partie; Terzilgrenzen ueber alle
Runden gepoolt).

| Schicht | n | Margin | Siegquote |
| --- | --- | --- | --- |
| besuchtes Kind | 13.172 | -1,98 [-2,33; -1,61] | nicht erhoben |
| unbesuchtes Kind | 8.604 | **-4,10** [-4,55; -3,66] | nicht erhoben |
| besucht, Q-Verlust unter 0,0095 (Terzil 1) | 4.391 | -0,88 [-1,53; -0,22] | 49,6 % [48,1; 51,1] |
| besucht, Q-Verlust 0,0095 bis 0,0323 (Terzil 2) | 4.390 | -1,48 [-2,09; -0,86] | 47,7 % [46,2; 49,2] |
| besucht, Q-Verlust ueber 0,0323 (Terzil 3) | 4.391 | -3,57 [-4,20; -2,92] | 43,1 % [41,7; 44,5] |
| alle, Anteil im Suchziel unter 1,2e-6 (Terzil 1) | 7.259 | -4,12 [-4,59; -3,63] | 42,6 % [41,5; 43,8] |
| alle, Anteil 1,2e-6 bis 0,051 (Terzil 2) | 7.258 | -3,22 [-3,72; -2,74] | 43,9 % [42,8; 45,0] |
| alle, Anteil ueber 0,051 (Terzil 3) | 7.259 | -1,10 [-1,58; -0,60] | 49,0 % [47,9; 50,1] |

Nachgerechnet aus den ersten beiden Zeilen: 0,605 x -1,98 + 0,395 x -4,10 = -2,82; die unbesuchten 39,5 % tragen
57 % der Kosten.

**Lesart** (Diag-2 hat keine Leseregel; Einschaetzungen sind markiert):

- **Die Suche ordnet die Kosten (gemessen):** Margin und Siegquote fallen monoton mit dem Q-Verlust und steigen
  monoton mit dem Anteil im Suchziel. Die Schaetzung der Suche ist also an die gemessenen Kosten gebunden.
- Auch das unterste Q-Verlust-Terzil kostet -0,88 Punkte (CI ganz unter 0) bei einem mittleren Q-Verlust von
  0,004. HERLEITUNG, nicht geprueft: entweder unterschaetzt das Q eines wenig besuchten Kinds dessen Kosten, oder
  der Suchzug ist besser, als sein Q zeigt; ohne Besuchszahlen im Record nicht trennbar.
- **Zur Frage "plausibler Fehler oder Unsinn" (par.10.4), Einschaetzung des Koordinators:** rund 60 % der
  Abweichungen sind Zuege, die die Suche angesehen und knapp verworfen hat (Rang 2 unter den besuchten im
  Median). Rund 40 % sind Zuege, die die Suche nie besucht hat und denen das Suchziel praktisch kein Gewicht
  gibt; sie kosten gut das Doppelte. Unsinn ist keine der beiden Gruppen (die teuerste Schicht kostet rund
  4 Punkte bei 22 Punkten Streuung). Die unbesuchte Gruppe fuehrt aber in Stellungen, die weder die Suche noch
  die Policy von sich aus ansteuert (par.7, Ausrichtung zu K7).
- **Zu par.10.2 (HERLEITUNG):** mit der Kostenstreuung zwischen den Schichten ergibt dieselbe Rechnung rund 2 %
  der Zielvarianz statt 3 % (Mittel der quadrierten Schichtkosten 9,8 Punkte^2 gegen 21,68^2 = 470). Die Streuung
  innerhalb der Schichten ist nicht messbar, der Wert ist daher eine untere Schranke. Die Lesart "Rauschen, kein
  Versatz" bleibt.
- **Vorgabe fuer K5/K7 (HERLEITUNG, nichts gebaut):** K5 ("aus der Suchverteilung ziehen") verlegte die
  Abweichungen in das oberste Terzil des Suchanteils, in dem eine Abweichung unter der heutigen Auswahlregel
  -1,10 Punkte kostet, und unbesuchte Zuege fielen fast ganz weg. Ob das der Policy mehr oder weniger nuetzt,
  misst Diag-2 nicht: Kosten sind kein Nutzen.

### par.10.4c Diag-3: Vorab-Pruefung und Bau (2026-12-20; Ergebnis par.10.4d)

**Vorab-Pruefung im Code (geprueft, Fundstellen je Punkt).**

1. **Einheit von (a) und (b).** Ein Eintrag von `root_child_q` ist beim E[u]-Export 0,5 + E[u] mit u(x) =
   1/(1 + exp(-k x)) - 0,5 (`tools/eu_offline_metric.py` `utility`, k = `MARGIN_UTILITY_K` 0,25 in `config.py`);
   x ist die effektive Endmargin aus Sicht des Ziehers (geklemmte `scores`, bei Gleichstand +1/-1 nach
   `winner`, `engine/py/corpus_dataset.py` `effective_margin_of_step`). Die Sonde rechnet (a) deshalb als
   Differenz von 1/(1 + exp(-k x)) zwischen Ausflug und Hauptpartie (`a_u`), in derselben Einheit wie (b); dazu
   Margin in Punkten und Sieg als Nebengroessen. Ohne diese Umrechnung waere die Schwelle "1 im CI" der Leseregel
   (par.10.4) nicht definiert.
2. **Rundenstauchung (beantwortet die offene Frage aus par.10.4a Nr. 2).** Die Suche staucht den Netzwert je
   Runde des BEWERTETEN Zustands auf 0,5 + s_r (v - 0,5) (`engine/src/net_mcts/leaf_value.rs:58-71`, angewandt auf
   den Netzwert vor den Zustands-Korrekturen, `engine/src/net_mcts/node.rs:904-911`). s_r aus
   `leaf_value_round_scale`: s1 0,4141 / 0,9655 / 1,0446 / 1,0483 / 1,0116, s2 0,6954 / 1,0063 / 1,0979 / 1,1142 /
   1,0285 (Runde 1-5, gelesen aus `models/g2-b90s1.spec.json` und `..s2.spec.json`). Differenzen in
   `root_child_q` sind in Runde 1 also gestaucht (bei s1 auf rund 0,41), und die beiden Erzeuger stauchen
   verschieden. Die Q-Verluste von Diag-2 sind damit ueber Runden und Seeds nicht direkt vergleichbar (die
   Runden-Mediane dort, 0,012 in R1 gegen 0,022-0,025 in R2-R4, passen dazu). Die Sonde teilt (b) durch s_r der
   Runde von A (`b_main_u`). Das ist eine Naeherung, HERLEITUNG: Blaetter hinter dem Rundenende tragen den Faktor
   der Folgerunde, und die Zustands-Korrekturen der Spec sind nicht nachgerechnet.
3. **Paare.** Der Ausflug spielt ab seinem ersten Halbzug argmax (`engine/src/self_play/excursion.rs:70`
   `EXCURSION_TAU_ARGMAX_FROM_MOVE`), die Abweichung genau am ersten Halbzug (`:54`, `:97-99`). Paarung ueber
   `excursion_branch.main_game_id` des Ausflugs und den Record mit `excursion_branch_site` der Hauptpartie (par.9).
   Die Abweichung des Ausflugs schliesst den Suchzug DER AUSFLUGS-SUCHE aus, die in der neu gemischten Welt
   laeuft; ob sie deshalb gelegentlich gleich dem Suchzug der Hauptpartie ist, zaehlt die Sonde
   (`pair_deviation_equals_search`) und laesst solche Paare weg. Die Hauptpartie spielt ebenfalls ab Halbzug 1
   argmax (`tau_argmax_from_move` 1 in `data/manifest_g2-b90s1-excursion_20261212_063209.json`, Zeilen 19 und
   324; s2-Manifest nicht nachgelesen). Beide Fortsetzungen unterscheiden sich damit nicht in der Zugwahl-Regel,
   sondern im neu gemischten verdeckten Bestand und im Zug in A.
4. **Unbesuchte Abweichungen** tragen in A `v_mix` (par.10.4a Nr. 3): dort ist (b) keine Schaetzung; die Steigung
   wird nur ueber Paare mit BESUCHTER Abweichung gerechnet, fuer unbesuchte stehen nur die Mittel.
5. **Zweite Schaetzung von (b).** Der erste Ausflugs-Record traegt eine eigene Suche in der neu gemischten Welt;
   dort ist Eintrag der Abweichung minus Eintrag des Hauptpartie-Suchzugs (`b_exc_u`) eine zweite Schaetzung mit
   anderem Rauschen.

**Was das fuer die Leseregel heisst (Vorschlag des Koordinators; vom Nutzer bestaetigt 2026-12-20 mit der Freigabe
des Hauptlaufs, par.10.5 "Weg zur Antwort" Nr. 5).**
Die OLS-Steigung von (a) auf (b) wird durch das Rauschen in (b) zu 0 hin verduennt; "1 im CI" kann daran
scheitern, ohne dass die Ordnung falsch ist. Vorschlag: entscheidend ist die Steigung mit `b_exc_u` als
Instrument (cov(a, b_exc) / cov(b_main, b_exc), traegt nur bei unabhaengigen Fehlern der beiden Suchen,
HERLEITUNG); die OLS-Steigung steht daneben. Die drei Ausgaenge der Leseregel in par.10.4 bleiben, gelesen auf
`a_u` und `b_main_u` der Paare mit besuchter Abweichung.

**Bau.** `tools/probes/excursion_pair_cost.py`, nur lesend, Bausteine aus `deviation_cost_distribution.py`
(Erkennung unbesuchter Kinder, Datei-Bootstrap); Bootstrap-Einheit Datei der Hauptpartie, Steigungen aus Summen
je Datei. Ausgabe gesamt, je Seed und je Runde der Abzweigstelle: Mittel von `a_u`, `a_margin`, `a_win`; Anteil
besuchter Abweichungen; fuer besuchte Mittel von (a) und (b), Differenz, OLS- und Instrument-Steigung; fuer
unbesuchte Mittel von (a) und Abstand von `v_mix`; Runde der Abzweigstellen und Record-Anteile je Runde in
Ausfluegen gegen Hauptpartien (Bericht aus par.10.4). Grundmenge: `data/selfplay_g2-b90s1-excursion_*.pkl` 701
Dateien (679.355.490 Byte), `..s2-excursion_*.pkl` 700 Dateien (674.011.468 Byte), gezaehlt 2026-12-20. Aufruf:

```
python -u tools/probes/excursion_pair_cost.py --corpus "s1=data/selfplay_g2-b90s1-excursion_*.pkl" --corpus "s2=data/selfplay_g2-b90s2-excursion_*.pkl" --spec "s1=models/g2-b90s1.spec.json" --spec "s2=models/g2-b90s2.spec.json" --workers 8 --out evaluations/artifacts/g3_excursion_pair_cost.json
```

**Stand:** Probelauf und Hauptlauf gelaufen (zweite Maschine, 2026-12-20, Anweisung
`tools/chains/entity_g3_diag3_remote.md`; Hauptlauf vom Nutzer freigegeben); Ergebnis par.10.4d.

**Probelauf (Funktionsprobe, KEIN Ergebnis).** `--every 70 --bootstrap 500 --workers 8`, 21 Dateien (s1 11, s2
10), Artefakt `evaluations/artifacts/g3_excursion_pair_cost_probe.json`. Die Paarbildung traegt:
- 101 Hauptpartien, 101 Ausfluege (rund 4,8 je Datei, passt zu par.10.3), alle 101 Paare aus derselben Datei;
- 99 Paare `ok`, 2 mit Abweichung gleich dem Suchzug der Hauptpartie (weggelassen, Punkt 3 oben);
- 0 Ausfluege ohne Hauptpartie, 0 Abzweigstellen ohne Ausflug, 0 Spielerwechsel, 0 ohne Q, 0 Partien mit
  fehlender oder doppelter Abzweigstelle oder unfertigem Ende (die Zaehler fehlen im Artefakt, die Sonde fuehrt
  sie als `Counter`, `tools/probes/excursion_pair_cost.py:111`);
- `legal_equal_share` 1,0: in A hat der Ausflug in jedem Paar dieselbe Zahl legaler Zuege wie die Hauptpartie.

Form der Daten, nicht zu lesen: 66 von 99 Abweichungen (2/3) waren in der Hauptpartie besucht; Abzweigstellen in
Runde 1-4 mit 26 / 43 / 22 / 8 Paaren, keine in Runde 5. Die beiden Schaetzungen von (b) korrelieren mit 0,98
(Paare mit besuchter Abweichung, n 66), Instrument und OLS liegen also nahe beieinander (-0,79 gegen -0,71, CI
-1,8 bis 2,5; bei n 66 ohne Aussage). Laufzeit 2,6 s Wanduhr, 8 Threads, 0,026 s je Paar.

Planung Hauptlauf, HERLEITUNG aus dem Probelauf (linear in der Dateizahl): 1.401 Dateien geben rund 6.700 Paare,
davon rund 4.500 mit besuchter Abweichung, in rund 3 Minuten Wanduhr; die CI-Breite der Steigungen faellt mit
rund 1/sqrt(68) auf etwa ein Achtel (von rund 4,3 auf rund 0,5).

### par.10.4d Diag-3: Ergebnis (2026-12-20)

**Lauf.** Zweite Maschine, alle 1.401 Dateien der Klasse `excursion` (s1 701, s2 700), Bootstrap 2.000 Ziehungen
ueber die Datei der Hauptpartie, Artefakt `evaluations/artifacts/g3_excursion_pair_cost.json`; 100,5 s Wanduhr,
645,4 s CPU, 8 Threads, 0,0146 s je Paar, Nebenlast nicht vermerkt.

**Paarbildung.** 7.002 Hauptpartien, 7.000 Ausfluege; 0 Ausfluege ohne Hauptpartie, 2 Abzweigstellen ohne
Ausflug; 6.872 Paare `ok` und 128 mit Abweichung gleich dem Suchzug der Hauptpartie (zusammen 7.000); 0
Spielerwechsel, 0 ohne Q, `legal_equal_share` 1,0. 99 der 7.000 Paare liegen in verschiedenen Dateien (Ausflug
nicht in der Datei seiner Hauptpartie); der Bootstrap zaehlt sie zur Datei der Hauptpartie.

**Gemessene Kosten** (n 6.872 Paare; Einheit je Paar, aus Sicht der Seite am Zug in A; Ausflug minus Hauptpartie):

| Teilmenge | n | Margin (Punkte) | Sieg | `a_u` | vorhergesagt (`b_main_u` bzw. `v_mix`-Abstand) |
|---|---|---|---|---|---|
| alle | 6.872 | -2,54 [-3,12; -1,95] | -4,4 Pp. [-5,9; -2,9] | -0,043 [-0,055; -0,031] | - |
| Abweichung in A besucht (67,1 %) | 4.612 | -2,00 [-2,72; -1,31] | - | -0,0315 [-0,046; -0,017] | -0,0563 [-0,0578; -0,0547] |
| Abweichung in A unbesucht | 2.260 | -3,66 [-4,72; -2,59] | - | -0,067 [-0,089; -0,045] | -0,047 [-0,049; -0,045] |

Zum Vergleich Diag-2 (ungepaart, Klasse `policy`, andere Grundmenge, par.10.4b): -2,82 gesamt, -1,98 besucht,
-4,10 unbesucht. Die Groessenordnung stimmt ueberein.

**Steigung von `a_u` auf `b_main_u`** (nur besuchte Abweichungen; entscheidend die Instrument-Steigung, Leseregel
par.10.4c):

| Teilmenge | n | Instrument | OLS | Korrelation der beiden (b) |
|---|---|---|---|---|
| gesamt | 4.612 | **0,43 [0,14; 0,72]** | 0,40 [0,11; 0,68] | 0,94 |
| s1 | 2.265 | 0,62 [0,18; 1,06] | 0,59 [0,18; 1,01] | 0,95 |
| s2 | 2.347 | 0,17 [-0,26; 0,58] | 0,13 [-0,25; 0,50] | 0,93 |
| Runde 1 | 959 | 0,21 [-0,29; 0,73] | 0,21 [-0,29; 0,73] | 0,98 |
| Runde 2 | 1.706 | 0,69 [0,13; 1,24] | 0,59 [0,08; 1,11] | 0,92 |
| Runde 3 | 1.346 | 0,69 [0,08; 1,28] | 0,56 [-0,01; 1,08] | 0,91 |
| Runde 4 | 601 | 0,09 [-0,59; 0,77] | 0,25 [-0,40; 0,89] | 0,94 |

Abzweigstellen nur in Runde 1-4 (1.658 / 2.533 / 1.885 / 796 Paare). Record-Anteil je Runde 1-5:
- Hauptpartien 19,7 / 22,1 / 21,6 / 20,4 / 16,1 %;
- Ausfluege 4,4 / 16,3 / 25,8 / 29,5 / 24,1 %.

Der Ausflug verschiebt das Fenster also zu spaeten Runden, wie par.10.4 erwartet.

**Nach der Leseregel.** Gesamt liegt das CI der Instrument-Steigung ueber 0, schliesst die 1 aber AUS. Das ist
keiner der drei Ausgaenge von par.10.4:
- Ausgang 1 ("1 im CI") ist es nicht.
- Ausgang 3 (CI schliesst 0 ein) ist es nicht.
- Ausgang 2 ("Kosten deutlich groesser als vorhergesagt") ist es erst recht nicht: die Kosten sind KLEINER als
  vorhergesagt (`a_u` minus `b_main_u` +0,025 [+0,010; +0,039], CI getrennt), und die Steigung liegt unter 1.

In den Teilmengen:
- s1 sowie Runde 2 und 3 erfuellen Ausgang 1.
- s2 sowie Runde 1 und 4 sind nicht aufloesbar.

Der Fall "Ordnung traegt, Betraege kleiner als vorhergesagt" ist in der Leseregel nicht vorgesehen.

**Einordnung (Nutzer 2026-12-20, "So einordnen", auf den Vorschlag des Koordinators).** Fuer die Frage von
par.10.4 zaehlt der Fall wie Ausgang 1: die Ordnung der Suche gilt auch fuer Abweichzuege, und der Ausflug liefert
dem Wertkopf keine Gegenbeispiele im Sinn von Ausgang 2. Der Abstand der Steigung zu 1 (0,43) ist eine offene
Kalibrierungsfrage der SUCHE (Lesart unten, Erklaerungen (i) und (ii)), kein Befund ueber den Ausflug.

**Lesart** (Einschaetzungen markiert):
- Die Wertseite ordnet Abweichzuege gegen den Suchzug richtig herum (Steigung ueber 0, Kosten negativ). Ein Beleg,
  dass sie gerade die gezogenen Zuege UEBERschaetzt, wie ihn Ausgang 2 als Stoff fuer den Wertkopf verlangt hat,
  liegt nicht vor.
- Steigung 0,43: je Einheit vorhergesagter Q-Differenz kommen rund 0,43 an (HERLEITUNG). Die Daten trennen zwei
  Erklaerungen nicht:
  - (i) Die Suche ueberzeichnet die Abstaende zwischen Geschwistern. Dazu passt, dass die Division durch s_r
    (par.10.4c Nr. 2) eine Naeherung ist: s1 hat in Runde 1 s_r 0,41, und Runde 1 hat die flachste Steigung.
  - (ii) Es bleibt Verduennung. Das Instrument korrigiert nur Fehler, die die beiden Suchen NICHT teilen; beide
    laufen mit demselben Netz auf fast derselben Stellung (Korrelation 0,94). Ein gemeinsamer Netzfehler steckt
    in beiden Schaetzungen und verduennt auch die Instrument-Steigung (HERLEITUNG).
- s1 0,62 gegen s2 0,17: die CIs ueberlappen, ein Test auf den Unterschied ist nicht gerechnet. Die beiden
  Erzeuger stauchen verschieden (par.10.4c Nr. 2).
- Unbesuchte Abweichungen kosten im Mittel mehr als der `v_mix`-Abstand vorhersagt (-0,067 gegen -0,047). Die CIs
  beruehren sich, das ist nicht aufgeloest.
- Fuer F2 (par.10.5): der Rundenmix ist gemessen (oben). Ob die Ausflugs-Records dem Wertkopf nuetzen, misst
  Diag-3 nicht.

### par.10.4e Diag-1: Vorab-Pruefung und Bau (2026-12-20; Ergebnis par.10.4f)

**Vorab-Pruefung im Code (geprueft, Fundstellen je Punkt).**

1. **`root_win_p` (Stufe a).** Besuchsmittel von `win_p_leaf[player_who_acted]` (`engine/src/net_mcts/node.rs:87-89`,
   Backprop `engine/src/net_mcts/gumbel.rs:454`). Die Wurzel traegt `player_who_acted` = Seite am Zug
   (`engine/src/net_mcts.rs:665` und `:675`), das Feld gilt also aus Sicht des Ziehers. Quelle ist `value_p`, die
   Siegwahrscheinlichkeit des Margin-Kopfs, ohne Zustands-Korrekturen und ohne Kalibrierung
   (`engine/src/net_mcts/leaf_eval.rs:13-35`). Der g3-Erzeuger ist ein Moments-Export, und Momente gibt es nur
   zusammen mit `value_p` (`engine/src/net.rs:1274`). Der Brier-Wert von `root_win_p` gegen den Sieg ist damit
   definiert; die frueher offene Bedeutung des Felds (par.10.4) ist geklaert.
2. **Netz und Datenweg (Stufe b).** Netz g3-b18sN (Champion g3-b18s2; Rezeptklasse `b16`, 920er-Breite mit
   Loeser-Eingaengen), Datenweg wie `tools/probes/tiling_module_fidelity.py` (`apply_recipe_env`, Val-Cache
   `.cache_e2ee562e0f4b`, dort an g3-b18 schon benutzt). Die Netze der b30-Linie laufen ohne Loeser-Eingaenge
   (`MOSAIC_NO_SOLVER_INPUTS` 1 in Klasse `b30`, `models/entity_g3_train.recipe.json`) und passen nicht auf
   diesen Cache. Policy-Fehler wie `policy_loss` in `engine/py/train_losses.py:320-348` (maskierte log_softmax,
   nur Zeilen mit pol_w > 0); die Sonde gibt zusaetzlich die KL (Kreuzentropie minus Entropie des Suchziels),
   weil die Kreuzentropie auch die Entropie des Ziels mitmisst. Wert: `value_p` gegen `wdl_outcome`
   (`engine/py/neural_net.py:2238-2250` Ausgangsnamen).
3. **Abstand.** Records tragen kein Zugzaehler-Feld; der Abstand wird je Partie als Zahl der Drafting-Entscheide
   (Zeilen mit pol_w > 0, beide Seiten) seit dem Record mit `rel` 0 gezaehlt (Records stehen in Entscheid-
   Reihenfolge; `deviation` steht auf jedem Record einer abweichenden Partie, `engine/src/self_play/excursion.rs`
   `deviation_field`).
4. **Gruppen.** Referenz `normal` = Partien ohne `deviation` und ohne `excursion_branch` (Hauptpartien der Klasse
   `excursion`). Weg C: vor, an und hinter der Stelle; hinter der Stelle nach Abstand 1-5, 6-20, ueber 20 und im
   Abstand 1-5 nach Seite. Ausfluege getrennt, gleiche Abstaende.
5. **Schaerfere Gegenpruefung.** Stellungen hinter einer Abweichung sind im Mittel einseitiger (eine Seite hat
   rund 2,8 Punkte verloren, par.10.4b), einseitige Stellungen sind leichter vorherzusagen. Neben der Differenz
   je Runde (`diff_round`) rechnet die Sonde deshalb dieselbe Differenz in Schichten Runde x Sicherheit des Netzes
   (|value_p - 0,5| in 5 Stufen, `diff_round_conf`).

**Bau.** `tools/probes/deviation_novelty.py`, nur lesend. Je Gruppe und Kennzahl (`ce`, `kl`, `brier_net`,
`brier_search`): n, Mittel, Differenz gegen `normal` je Runde gewichtet mit der Rundenverteilung der Gruppe, dieselbe
in Runde x Sicherheit, Differenzen je Runde; CI Datei-Bootstrap ueber alle Dateien. Pruefungen: Runde jedes Records
gegen die Cache-Zeile (Abbruch), Ausgang `wdl_outcome` gegen `winner`/`player` des Records (gezaehlt). Aufruf:

```
python -X utf8 -u tools/probes/deviation_novelty.py --version g3-b18s2 --recipe-class b16 --device cpu --out evaluations/artifacts/g3_deviation_novelty_g3-b18s2.json
```

Zweiter Lauf mit `--version g3-b18s1` (anderer Trainings-Seed, gleiche Dateien).

**Leseregel (Vorschlag des Koordinators, ergaenzt die Fassung von par.10.4; vom Nutzer bestaetigt 2026-12-20:
"Bestaetigen, starten", vor dem vollen Lauf).** Entscheidend ist
`diff_round_conf` der Gruppe `wegc_after_d1_5`, fuer `ce` (Policy) und `brier_net` (Wert), an BEIDEN Netzen:
- CI ganz ueber 0 fuer mindestens einen Kopf an beiden Netzen = die Stellungen sind fuer diesen Kopf anders;
  weiter nach par.10.5 "Weg zur Antwort" Nr. 3 (Faktor im g4-Versuchsplan).
- CI schliesst 0 ein ODER liegt ganz unter 0, fuer beide Koepfe = nicht messbar neu (unter 0: leichter als
  normal, also keine neue Abdeckung); Weg C faellt nach Nr. 3.
- Die Seeds widersprechen sich (ein Netz ueber 0, das andere nicht) = nicht aufgeloest; dann entscheidet
  Nr. 1 (Beweislast): ohne Nachweis faellt Weg C.

Fuer den Ausflug gilt dieselbe Regel auf `exc_after_d1_5`. `diff_round`, `kl` und `brier_search` (Stufe a) stehen
als Bericht daneben. Einschraenkung aus par.10.4 bleibt: beide Netze sind mit Weg C trainiert.

**Stand:** gebaut und kompiliert; die Rechenbausteine sind an einem Handbeispiel geprueft (Gruppen, Abstand mit
eingeschobenem Nicht-Entscheid, gewichtete Differenz).

**Probelauf (Funktionsprobe, KEIN Ergebnis).** Hauptmaschine, 2026-12-20, ohne Nebenlast (keine Python- oder
Cargo-Prozesse vor dem Start), `--every 20 --bootstrap 200`, g3-b18s2 auf der CPU (6 torch-Threads); Artefakt
`evaluations/artifacts/g3_deviation_novelty_probe.json`. Ergebnis der Funktionsprobe:
- 5 Dateien, 10.033 Records: 40 Weg-C-Partien, 5 normale, 5 Ausfluege.
- 0 Rundenabweichungen Record/Cache; `wdl_outcome` stimmt an allen 10.033 Records mit `winner` gegen `player`
  ueberein.
- 13,2 s Wanduhr. Fuer alle 100 Dateien rund 4-5 Minuten je Netz (HERLEITUNG, linear in der Dateizahl).

Das Netz g3-b18s2 laeuft im A1-Blattmodus (Ausgaenge `margin_round_logits`, `value_p_main`). `value_p` liest dort
den Block der Runde (`engine/py/neural_net.py:2385-2396`), also den Blattwert, den auch die Suche sieht; der
Hauptausgang steht als `value_p_main` daneben und geht nicht in die Kennzahl ein.

### par.10.4f Diag-1: Ergebnis (2026-12-20)

**Lauf.** Hauptmaschine, ohne Nebenlast (vor dem Start keine Python- oder Cargo-Prozesse, keine laufende Kette),
CPU, 6 torch-Threads, Datei-Bootstrap 2000 Ziehungen. Artefakte `evaluations/artifacts/g3_deviation_novelty_g3-b18s2.json`
(101,4 s Wanduhr, 300,0 s CPU) und `..._g3-b18s1.json` (99,2 s, 294,7 s). Die Schaetzung "4-5 Minuten" aus dem
Probelauf war zu hoch; das Laden des Caches ist fest und faellt im Probelauf staerker ins Gewicht.

**Zaehler (beide Netze gleich).** 100 Dateien, 197.992 Records, 1.000 Partien: 690 mit Weg-C-Abweichung, 160 normale
(150 Hauptpartien der Klasse `excursion` und 10 Partien der Klasse `policy` ohne Abweichung), 150 Ausfluege.
0 Rundenabweichungen Record/Cache; `wdl_outcome` stimmt an allen 197.992 Records mit `winner` gegen `player` ueberein.
Alle drei Klassen spielen argmax ab Halbzug 1 (`tau_argmax_from_move` 1, Manifeste `data/manifest_g2-b90s1-{policy,
dice-v2-r1,excursion}_*.json` und `data/manifest_g2-b90s2-policy_*.json`, je Zeile 19). Ein Unterschied
der Zugwahl zwischen den Klassen erklaert den Versatz unten also nicht.

**Entscheidende Groesse** (`diff_round_conf`, Gruppe minus `normal`, Schichten Runde x Sicherheit; Einheit nats je
Drafting-Record bzw. Brier je Record; CI 95 % Datei-Bootstrap):

| Gruppe | n (Policy / Wert) | Policy `ce` g3-b18s2 | Policy `ce` g3-b18s1 | Wert `brier_net` g3-b18s2 | Wert `brier_net` g3-b18s1 |
|---|---|---|---|---|---|
| Weg C, 1-5 Entscheide dahinter | 3.450 / 3.244 | +0,188 [+0,153; +0,226] | +0,185 [+0,148; +0,223] | +0,017 [+0,001; +0,033] | +0,018 [+0,002; +0,034] |
| Ausflug, 1-5 Entscheide dahinter | 750 / 856 | +0,079 [-0,004; +0,159] | +0,052 [-0,035; +0,136] | -0,001 [-0,025; +0,025] | -0,002 [-0,025; +0,021] |

Referenz `normal`: Policy 1,214 nats (n 25.335), Brier 0,172 (n 33.122), g3-b18s2.

**Bericht daneben (g3-b18s2; g3-b18s1 weicht in keiner Zeile um mehr als 0,03 nats bzw. 0,003 Brier ab):**
- Policy nach Abstand (`ce`, `diff_round_conf`): vor der Stelle +0,050 [+0,026; +0,074]; an der Stelle +0,161;
  6-20 Entscheide dahinter +0,126 [+0,098; +0,151]; ueber 20 Entscheide -0,055 [-0,068; -0,040].
- KL (Kreuzentropie minus Entropie des Ziels) im Abstand 1-5: +0,152 [+0,117; +0,190]. Der Abstand liegt also am
  Netz, nicht an einem breiteren Suchziel.
- Seite im Abstand 1-5 (`ce`): Gegner der abweichenden Seite am Zug +0,235 [+0,182; +0,292], abweichende Seite
  +0,137 [+0,097; +0,178].
- Ausflug an seiner Abzweigstelle: `ce` +0,82 [+0,65; +1,00], n 150. Dort steht die erste eigene Suche des Ausflugs
  in der neu gemischten Welt (par.10.4c Nr. 5).
- Stufe a, Suche gegen Ausgang (`brier_search`): Weg C 1-5 Entscheide dahinter +0,014 [-0,004; +0,031]. Der
  Schaetzfehler der Erzeuger-Suche ist dort nicht messbar hoeher.

**Lesung nach der Leseregel (par.10.4e).**
- **Weg C: die Stellungen sind ANDERS.** Fuer die Policy liegt die CI an beiden Netzen ganz ueber 0, mit rund
  +0,19 nats (rund 15 % der Referenz von 1,21 nats); fuer den Wert knapp ebenfalls (Untergrenze +0,001/+0,002).
  Damit greift par.10.5 "Weg zur Antwort" Nr. 3, Fall "anders".
- **Ausflug: NICHT messbar neu.** Die CI schliesst fuer Policy und Wert an beiden Netzen 0 ein. Damit ist der
  Mechanismus "Vielfalt" fuer den Ausflug nicht belegt; das Urteil ueber die Klasse folgt daraus NICHT (Korrektur
  unten, "Antwort auf die Kernfrage"). Grenze: n 750 Drafting-Records aus 150 Ausfluegen, CI rund doppelt so breit
  wie bei Weg C; die Punktschaetzung (+0,05 bis +0,08 nats) liegt aber auch unter der von Weg C.

**Einschraenkungen (HERLEITUNG, nicht gemessen).**
1. **Klassenversatz.** Schon VOR der Abweichung liegen Weg-C-Partien um +0,05 nats ueber `normal`; die Referenz
   stammt aus einer anderen Klasse. Ziehe ich den Versatz ab, bleiben im Abstand 1-5 rund +0,14 nats
   (0,188 - 0,050 an g3-b18s2, 0,185 - 0,052 an g3-b18s1; ohne CI, weil das Artefakt keine Summen je Datei traegt).
   Das Urteil "anders" haengt nicht am Versatz.
2. **"Anders" heisst schlechter vorhergesagt, nicht nuetzlich.** Diag-1 zeigt, dass die Abweichung das Netz in
   Stellungen fuehrt, die es schlechter trifft, obwohl es mit Weg C trainiert ist. Ob Training auf diesen Stellungen
   das Spiel staerker macht, misst nur der Faktor (Nr. 1). Der Effekt klingt nach rund 20 Entscheiden ab und kehrt
   sich danach um.
3. **Beide Netze sind mit Weg C trainiert** (par.10.4). Ein Netz ohne Weg C traefe die Stellungen vermutlich noch
   schlechter; die gemessene Differenz ist damit eher eine Untergrenze.

**Antwort auf die Kernfrage, Stand 2026-12-20** (nach par.10.5 "Weg zur Antwort"):
- **Ausflug: bleibt bis zu einem Kontrast, wie Weg C** (KORRIGIERT 2026-12-20; die erste Fassung lautete
  "faellt", Klasse aus der g4-Erzeugung, Code-Rueckbau). Nutzer auf den Hinweis *"hat aber der ausflug nicht schon
  mal getragen?"*, auf den Korrekturvorschlag dann *"Ja, korrigieren"*. Grund:
  - Es gibt einen Arena-Nachweis der gesuchten Art, nur in der 2D-Linie: Fenster ohne Ausflug-Klasse gegen mit,
    Seed 20261041 26:44 (McNemar p 0,035, Paardifferenz -0,51 [-0,92; -0,11]), Seed 20261040 77:83 (p 0,766);
    Verdikt dort "die Ausflug-Klasse traegt" (`PREREG_v28_window.md` par.10, Tabelle der Ablationen b03/b04,
    gelesen). Die erste Fassung hat diesen Befund aus par.2 (a) nicht gewogen.
  - Diag-1 und Diag-3 streichen je einen Mechanismus (Vielfalt, Gegenbeispiele), nicht die Lesart, die v28 nennt:
    Wertziele aus spaltenreichem, unverzerrtem Material; die Ausflug-Klasse war dort die spaltenreichste (0,858
    volle Spalten je Seite, `PREREG_v28_window.md` Zeilen 53-56). Das ist eine Lesart, kein gemessener
    Mechanismus. Zu ihr passt (HERLEITUNG) die gemessene Verschiebung zu spaeten Runden (par.10.4d). Nach Nr. 1
    koennen Diagnosen nur Mechanismen streichen; dieser ist nicht gestrichen.
  - Uebertragbar ist v28 nicht ohne Weiteres (HERLEITUNG): andere Linie (2D, Erzeuger v27-b01 mit 100 Sims, heute
    Entity mit 400), nur einer von zwei Seeds signifikant, und der Arm ohne Klasse hatte 400 Dateien weniger (2.547
    statt 2.947, `PREREG_v28_window.md` Zeilen 41 und 429), Klasse und Menge sind dort vermischt. Gegen die
    Mengen-Lesart spricht `PREREG_v33_window.md` par.6d (mehr Schwarm kein Hebel).
  - Folge: die Klasse `excursion` bleibt in der Erzeugung, der Code bleibt stehen, kein Rueckbau. Der Kontrast fuer
    die Entity-Linie steht in par.10.6 (Abschnitt "Ausflug-Kontrast"), verschoben wie der zu Weg C.
- **Weg C: bleibt als Faktor, nicht als Bestand.** Weg C an/aus kommt als Faktor mit vollem Kontrast in den
  g4-Versuchsplan, an Stelle der Arme g2-b02 bis g2-b04. Diese fallen als Arme; ihre Nummern bleiben vergeben.
  Der Faktor ist seit 2026-12-20 ein Trainings-Kontrast auf einem vorhandenen Korpus und braucht keine eigene
  Erzeugung (par.10.6). Zeigt der Faktor keinen Nutzen, faellt Weg C nach Nr. 1.
- **Optimieren (F3)** wartet auf das Ergebnis des Faktors (Nr. 4). Vorgaben dafuer: Diag-2 (unbesuchte Zuege kosten
  -4,10 Punkte) und dieser Befund (die neuen Stellungen liegen in den ersten rund 20 Entscheiden, beim Gegner
  staerker als bei der abweichenden Seite).

### par.10.5 Fragen im neuen Zuschnitt und offene Entscheide

- **F1** bleibt: bringt Weg C im Fenster etwas? Neu ist der Weg: die Vergleichsklasse liegt im Korpus
  (Hauptpartien der Klasse `excursion`), und der taugliche Test waere ein Faktor mit VOLLEM Kontrast im
  Versuchsplan der Generation, kein Teiltausch. Massstab: ein Haupteffekt loest dort rund einen Punkt auf
  (`se_registriert` 0,48 Punkte je Partie, 16 Arenen zu 200 Paaren, `PREREG_entity_g3_experiment_plan.md`
  par.13a); ein Tausch von 4.000 aus 26.000 Partien mit 2 Seeds (par.5, par.6) tut das nach par.6 selbst nicht.
  Seit Diag-1 (par.10.4f) ist das der Weg: Faktor Weg C an/aus im g4-Versuchsplan, "Weg zur Antwort" Nr. 3;
  seit 2026-12-20 als Trainings-Kontrast auf vorhandenem Korpus, verschoben nach g4 oder spaeter (par.10.6).
- **F2** neu gefasst: was bringt der Ausflug BEIDEN Koepfen? Mitzufuehren sind der Rundenmix (Diag-3, gemessen par.10.4d) und die
  Waehrung des Vergleichs (je Partie, je Record oder je CPU-Stunde; ein Ausflug ist eine Teilpartie).
- **F3** bleibt: K7 und jeder Motor-Umbau erst nach Diag-2 (liegt seit 2026-12-20 vor, par.10.4b: Vorgabe, wohin
  eine Abweichung heute faellt und was sie kostet; ueber den Nutzen sagt sie nichts).
- **Bisher nicht gestellt:** (1) fehlt ohne Abweichung ueberhaupt Vielfalt (Diag-1); (2) was kostet die
  Verteilungsverschiebung auf der Hauptlinie; (3) gegen WEN soll der Nutzen sichtbar sein: die Spiegel-Arena kann
  null zeigen (par.7), die vorhandenen Kanten gegen andersartige Gegner (Anker, Tessa) sind dafuer nicht gelesen;
  (4) Dosis: zwischen 5 % (KataGo, par.2) und 100 % liegt kein Messpunkt; (5) Beweislast: kein Arm hat eine
  Leseregel, und "bleibt nur bei Nachweis" (par.1) wurde bisher als stilles Behalten gelebt (seit 2026-12-20
  aufgeloest, "Weg zur Antwort" Nr. 1 unten).

**Weg zur Antwort (umgestellt 2026-12-20).** Nutzer: *"das war die aufgabe der prereg die frage zu beantworten ob
die klasse bleibt und was sie genau bringt. wenn sie bleibt war die frage ob sie optimiert werden muss/kann"*, auf
den Vorschlag des Koordinators dann *"Umstellen, Diag-1 bauen"*. Die Prereg beantwortet die Kernfrage selbst; die
frueheren "offenen Nutzer-Entscheide" Nr. 1 bis 3 folgen aus Auftrag und Befunden und sind hier aufgeloest.

1. **Beweislast.** Es gilt der Massstab aus par.1: eine Abweichung bleibt nur, wenn ihr Nutzen nachgewiesen ist.
   Ohne Nachweis fallen Weg C (Klassen `policy` und `dice` mit `deviate_prob` 1,0) und der Ausflug (Klasse
   `excursion`). Ein Nachweis ist ein Arena-Ergebnis eines Trainings mit gegen ohne, als Faktor mit vollem Kontrast
   im Versuchsplan einer Generation (F1). Diagnosen ohne Training weisen keinen Nutzen nach; sie koennen nur einen
   Mechanismus streichen und damit den Faktor ersparen. Ein Nachweis aus der 2D-Linie (par.2 (a), Ausflug in v28)
   ist kein Nachweis fuer die Entity-Linie, haelt die Klasse aber bis zu ihrem eigenen Kontrast (Korrektur
   2026-12-20, par.10.4f).
2. **Stand der Mechanismen.**
   - Schaden durch Weg C am Wertkopf: klein, rund 2 % der Zielvarianz (HERLEITUNG, par.10.2; Kosten par.10.4b).
     K1 (Rate), K2 (Maske) und der Arm g2-b05 fallen damit; gebaut war keiner (par.10.1), zurueckzubauen ist
     nichts, die Nummer g2-b05 bleibt vergeben.
   - Ausflug fuer den Wertkopf: der Mechanismus "Gegenbeispiele" ist nicht belegt (par.10.4d, Einordnung des
     Nutzers). Gemessen ist nur die Verschiebung zu spaeten Runden.
   - Vielfalt (Diag-1, par.10.4f): hinter einer Weg-C-Abweichung sind die Stellungen fuer das Netz anders
     (Policy +0,19 nats, beide Netze), hinter einem Ausflug nicht messbar.
   - Ausflug als spaltenreiches Material (Lesart aus v28, par.10.4f): weder belegt noch gestrichen.
3. **Diag-1 entscheidet den naechsten Schritt** (Leseregel par.10.4e, bestaetigt; Ergebnis par.10.4f: Weg C
   "anders", Ausflug "nicht messbar anders"):
   - "nicht messbar anders" (Policy UND Wert): kein Mechanismus bleibt; Weg C und Ausflug fallen nach Nr. 1, die
     Arme g2-b02 bis g2-b04 ebenso. Die Einschraenkung aus par.10.4 (jedes Entity-Netz ist mit Weg C trainiert)
     bleibt dabei bestehen: der Nullbefund kann auch "durch das Training vertraut" heissen. Nach Nr. 1 traegt das
     keinen Nachweis; wer den Fall pruefen will, braucht den Faktor aus F1.
   - "anders" (fuer mindestens einen Kopf): Weg C an/aus kommt als Faktor in den g4-Versuchsplan, an Stelle der
     Arme g2-b02 bis g2-b04. Seit 2026-12-20 als TRAININGS-Kontrast auf einem vorhandenen Korpus (par.10.6), ohne
     eigene Erzeugung. Die frueher hier genannte Voraussetzung (eine Schicht ohne Weg C in der g4-Erzeugung) gilt nur
     noch fuer den Zwischenweg in par.10.6. Fuer den Ausflug galt zuerst "nicht messbar anders, faellt"; korrigiert
     2026-12-20: die Klasse bleibt bis zu ihrem eigenen Kontrast (par.10.4f, par.10.6 "Ausflug-Kontrast").
4. **Optimieren (F3) erst, wenn Weg C bleibt.** Vorgabe ist Diag-2 (par.10.4b): 40 % der Abweichungen treffen
   unbesuchte Zuege (-4,10 Punkte), besuchte kosten -1,98. Kosten senken ist kein Nutzen; ein Umbau (K5, K7) waere
   ein eigener Faktor.
5. **Leseregeln.** Diag-3 bestaetigt 2026-12-20 (Nutzer: "Hauptlauf freigeben" auf die Frage nach Freigabe mit der
   Instrument-Steigung als entscheidender Leseregel), Fassung par.10.4c. Diag-1 bestaetigt 2026-12-20 ("Bestaetigen,
   starten"), Fassung par.10.4e.

### par.10.6 F1 ohne neue Erzeugung: Trainings-Kontrast auf dem vorhandenen Korpus (2026-12-20, VERSCHOBEN nach g4 oder spaeter, nichts gebaut)

**Anlass.** Nutzer auf den Vorschlag "Faktor mit voller Erzeugung" (par.10.4f): *"du willst das ich zweimal 56k self
play fahre? gibt es da nicht eine billigere variante?"*, auf den Gegenvorschlag dann *"Eintragen und pruefen"*.

**Verschoben (Nutzer-Entscheid 2026-12-20):** *"schreib es auf. wir verschieben es nach g4 oder weiter. so wichtig
ist es nicht"*. Damit gilt:
- Nichts wird jetzt gebaut oder gestartet. Fenster und Leseregel unten sind Vorschlag des Koordinators und vom
  Nutzer NICHT bestaetigt; wer den Kontrast aufnimmt, legt beides vor dem Start zur Bestaetigung vor.
- Bis dahin bleibt Weg C in der Erzeugung, wie er ist (Folgerung des Koordinators: der Kontrast braucht einen
  Korpus mit Weg C, und ohne Kontrast gibt es keinen Grund, die Erzeugung zu aendern). Die Beweislast aus par.10.5
  "Weg zur Antwort" Nr. 1 greift erst mit dem Ergebnis des Kontrasts.
- Fuer den Ausflug gilt dasselbe (Korrektur 2026-12-20, par.10.4f): die Klasse bleibt in der Erzeugung, ihr
  Kontrast (Abschnitt "Ausflug-Kontrast" unten) ist ebenso verschoben.
- Optimieren (F3, K7) wartet weiter auf das Ergebnis des Kontrasts.

**Idee.** Diag-1 verortet den einzigen belegten Mechanismus von Weg C: Stellungen, die das Netz schlechter trifft,
in den ersten rund 20 Drafting-Entscheiden hinter der Abweichung (par.10.4f). Dieser Teil laesst sich in jedem
Korpus mit Weg C abschalten, indem man genau diese Zeilen aus dem Training nimmt. Eine Erzeugung ohne Weg C ist
dafuer nicht noetig.

**Arme** (gleicher Korpus, gleiche Rezeptklasse, gleiche Schrittzahl, 2 Seeds je Arm):
- **ohne (W-):** Zeilen-Gewicht 0 fuer alle Records einer Weg-C-Partie hinter der Abweichstelle bis einschliesslich
  des 20. Drafting-Entscheids danach (Abstand wie in Diag-1, `tools/probes/deviation_novelty.py` `assign_groups`).
  Gewicht 0 auf Policy UND Wert.
- **mit (W+):** dieselbe Zahl Zeilen je Runde zufaellig auf Gewicht 0, gezogen aus allen Zeilen ausser dem Fenster.
  Damit sind Menge und Rundenmix in beiden Armen gleich; die Arme unterscheiden sich nur darin, ob die Stellungen
  hinter der Abweichung im Training sind.
- **Warum das Fenster und nicht alle Records hinter der Abweichung** (Abweichung vom Vorschlag im Chat, dort "ohne
  die Records hinter der Abweichung"): hinter 20 Entscheiden sind die Stellungen fuer das Netz NICHT neu, sondern
  leichter als normal (par.10.4f). Alle Records dahinter waeren am g3-Val-Satz 54 % der Policy-Zeilen und 56 % der
  Wert-Zeilen. Beide Arme liefen dann auf weniger als der Haelfte des Korpus, und ein Ergebnis bei halber Menge
  muss fuer die volle Menge nicht gelten. Das Fenster sind 9,2 % der Policy-Zeilen (13.800 von 150.276) und 7,0 %
  der Wert-Zeilen (13.581 von 193.396). Grundmenge: die 100 Dateien des g3-Val-Satzes, gezaehlt in
  `evaluations/artifacts/g3_deviation_novelty_g3-b18s2.json`. Fuer das Trainingsfenster ist das eine HERLEITUNG;
  der Maskenbauer zaehlt es nach.
- **Rundenlage des Fensters** (gleiche Grundmenge, Policy-Zeilen R1 bis R5): 5.649 / 4.120 / 2.595 / 1.383 / 53.
  41 % liegen in Runde 1. Das gehoert zur Lesung: Runde 1 entscheidet weder Sieg noch Margin (Projekt-Befund).

**Leseregel (Vorschlag des Koordinators, nicht bestaetigt; vor dem Start vorzulegen).** Gepaarte Arena W+ gegen W-,
je Seed-Paar, Blockgroesse 5, Margin je Partie auf Block-Ebene, beide Seeds zusammen:
- W+ signifikant vor W- (CI der Margin ganz ueber 0) = Weg C nuetzt ueber diese Stellungen; Weg C bleibt, F3
  (Optimieren) wird frei.
- CI schliesst 0 ein oder W- vorn = kein Nachweis; Weg C faellt nach par.10.5 "Weg zur Antwort" Nr. 1.
- Die sechs Standard-Kennzahlen je Seite und als Differenz, dazu Brier und Policy-Kreuzentropie am Val-Satz
  beider Arme (Bericht, nicht entscheidend).

**Was der Kontrast nicht misst (HERLEITUNG).**
1. Die Records VOR der Abweichung tragen in beiden Armen den Ausgang einer Partie, in der spaeter abgewichen
   wurde (Kosten rund 2,8 Punkte je Partie, par.10.4b). Ein echtes "ohne Weg C" waere dort sauberer; der Schaden
   am Wert ist klein (par.10.2).
2. Wirkungen ueber Generationen (ein Netz ohne Weg C als naechster Erzeuger) misst er nicht.
3. Er misst nur den Nutzen, der ueber die neuen Stellungen laeuft. Ein anderer Mechanismus ist nicht belegt
   (par.10.5 "Weg zur Antwort" Nr. 2).

**Wo er laufen kann.**
- **Allein** auf dem g3-Korpus, sofort: 4 Trainings (2 Arme x 2 Seeds) plus 2 Arenen. Rund 14 bis 16 GPU-Stunden
  (HERLEITUNG aus "16 Trainings rund 55 bis 65 GPU-Stunden", `PREREG_entity_g3_experiment_plan.md` Zeile 454 und
  626). Die Aufloesung ist dabei grober als im Versuchsplan.
- **Als Faktor im g4-Versuchsplan** auf dem g4-Korpus, das weiter mit Weg C erzeugt wird. Plan T4 hat 4 Faktoren in
  8 Laeufen (`PREREG_entity_g4_experiment_plan.md` par.5). Ein fuenfter Faktor in 8 Laeufen ergaebe Aufloesung III,
  unter der Mindestaufloesung IV. Er passt also nur an Stelle eines Kandidaten oder im 16er-Plan (mit T5: 6 Faktoren
  in 16 Laeufen, Aufloesung IV, HERLEITUNG aus der Standard-Tafel 2^(6-2)). Dort loest ein Haupteffekt rund 0,9
  Punkte auf (ebd. par.5).
- **Zwischenweg, nur falls der Kontrast traegt und die Frage ueber Generationen bleibt:** ein Teil der Klasse
  `policy` mit `deviate_prob` 0 in der g4-Erzeugung, ohne zusaetzliche Partien.

**Baubedarf (geprueft im Code, Fundstellen je Punkt).**
- **Es gibt heute keine Zeilenauswahl von aussen.** Das Training gewichtet Zeilen nur ueber Felder, die beim
  Cache-Bau oder je Epoche entstehen: `pol_w` wirkt nur auf die Policy (`engine/py/train_losses.py:342-347`), das
  Wertgewicht wird in `rw` gefaltet und wirkt nur auf die Wert-Verluste (`fold_value_weight`, ebd. 351-360), die
  M1c-Maske `value_subsample_w` nur auf den Margin-Wert (`engine/py/corpus_dataset.py:1633-1634`, abgetrennt in
  `train_losses.py:251-255`). Dateiausschluss gibt es (`MOSAIC_DATA_EXCLUDE`), Zeilenausschluss nicht (Kartierung
  durch einen Agenten, die tragenden Stellen selbst gelesen).
- **Zeile zu Record:** der Cache traegt keine Partie- oder Record-Kennung (Agenten-Befund, nicht selbst gelesen).
  Die Zuordnung leistet `file_row_ranges` (`tools/checkpoint_val_eval.py:286-325`): Zeilenbereich je Datei in
  Monolith-Reihenfolge, geprueft gegen die Datei-Bloecke. Diag-1 hat damit 197.992 Records ohne Rundenabweichung
  zugeordnet (par.10.4f).
- **Zu bauen, drei Teile:**
  1. Ein Maskenbauer (`tools/` oder `engine/py/`), der fuer den Trainings-Monolithen beide Masken als `.npy`
     schreibt (W- Fenster, W+ gezogen je Runde mit festem Seed), die Fensterzeilen zaehlt und die Runde jeder Zeile
     gegen den Cache prueft. Die Trainingsdateien stehen sortiert (`train_files = sorted(shuffled[n_val:])`,
     `train.py:1791`, gelesen); ob der Datensatz in genau dieser Reihenfolge gebaut wird, prueft der Maskenbauer
     ueber die Rundenabgleiche je Datei.
  2. Ein Baustein `engine/py/row_mask.py` mit `row_mask_config_error` (Laenge gleich Datensatz, nur 0/1) und
     dem Anhaengen der Maske an den Batch nach dem Muster `value_subsample_w`. Gefaltet in `pol_w` (Policy) und in
     `rw` (Wert), nur im Training, nicht in der Validierung.
  3. In `train.py` nur Option, eine Vorab-Pruefung und ein Aufruf (Richtwert hoechstens rund 15 Zeilen, CLAUDE.md
     "Ausfuehrungsdateien wachsen nicht mit jedem Arm"). Das Manifest traegt Pfad und SHA-256 der Maske. Abnahme
     "Default aus heisst bitgleich": SHA-256 der Gewichte nach einer Epoche mit festem Seed, mit und ohne Bau.
- **Nebenwirkung, mitzudenken:** Policy und Wert normieren je Batch auf die Summe der Gewichte
  (`train_losses.py:347`). Ein gemaskter Batch hat damit weniger wirksame Zeilen bei gleicher Lernrate. In beiden
  Armen ist das gleich (gleiche Zahl Nullen je Runde); gegen ein ungemasktes Standardtraining sind beide Arme um rund
  7-9 % Daten aermer.

#### Ausflug-Kontrast (eingetragen 2026-12-20 mit der Korrektur in par.10.4f; VERSCHOBEN wie der Weg-C-Kontrast, nichts gebaut)

**Im g4-Trainingsplan seit 2026-12-23** als g4-b15 (mit) gegen g4-b16 (ohne), Form Zeilenmaske
(`PREREG_entity_g4_experiment_plan.md` par.12 Nr. 6; Nutzer: *"Ja, aufnehmen"*). Fuer beide Kontraste (Weg C und
Ausflug) gilt die bestaetigte Leseregel dort in Nr. 7; die Vorschlaege in diesem Abschnitt sind damit abgeloest.

Frage: traegt die Klasse `excursion` in der Entity-Linie, wie in v28 in der 2D-Linie (par.10.4f)? Fenster und
Leseregel sind Vorschlag des Koordinators, NICHT bestaetigt; vor dem Start vorzulegen.

**Was die Ausflug-Dateien enthalten.** Eine Datei der Klasse `excursion` traegt die Hauptpartien (ohne Weg C, die
Gruppe `normal` in Diag-1) UND die Ausflugs-Partien (`_x1`, Gruppe `exc_*`). Im 26k-Fenster sind 1.100 von 2.600
Dateien Ausflug-Dateien (`data/window_entity_g3_26k.txt`, gezaehlt: 200 `g1-b58-g3-excursion`, 350 und 350
`g2-b90s1/s2-excursion`, 200 `v35-b16-g3-excursion`), im Val-Satz 30 von 100. Anteile am Val-Satz (Grundmenge 100
Dateien, Einheit Records, `evaluations/artifacts/g3_deviation_novelty_g3-b18s2.json`, Gruppen zerlegen die Zeilen
vollstaendig):

| Teil | Policy-Zeilen (von 150.276) | Wert-Zeilen (von 193.396) |
| --- | --- | --- |
| Ausflugs-Records (`exc_site` + `exc_after`) | 15.627 = 10,4 % | 21.609 = 11,2 % |
| Hauptpartien ohne Weg C (`normal`) | 25.335 = 16,9 % | 33.122 = 17,1 % |
| zusammen = was ein Dateischnitt entfernt | 27,3 % | 28,3 % |

Dass `normal` nur aus Hauptpartien der Ausflug-Dateien besteht, ist HERLEITUNG (die uebrigen Klassen laufen mit
`deviate_prob` 1,0, par.2); der Maskenbauer zaehlt es nach. Fuer das Trainingsfenster sind die Anteile hoeher
(42 % der Dateien statt 30 %, HERLEITUNG).

**Zwei Formen.**
- **Dateischnitt (wie v28, nichts zu bauen):** Ausflug-Dateien per `MOSAIC_DATA_EXCLUDE` aus dem Training, im
  Vergleichsarm gleich viele Zeilen anderer Dateien. Nachteil: entfernt die einzigen Partien ohne Weg C mit,
  vermischt also Ausflug und Hauptpartie, und beide Arme liefen auf rund 70 % des Korpus (am Trainingsfenster
  weniger). Die Mengenfrage aus v28 waere damit zwar ausgeglichen, die Klassenfrage aber nicht sauber.
- **Zeilenmaske (empfohlen, HERLEITUNG):** nur die Ausflugs-Records (`excursion_branch` im Record) auf Gewicht 0,
  im Vergleichsarm dieselbe Zahl Zeilen je Runde ausserhalb, Hauptpartien bleiben in beiden Armen. Das sind rund
  10-11 % der Zeilen am Val-Satz. Braucht denselben Maskenbauer wie der Weg-C-Kontrast oben (zweite Maske, sonst
  gleicher Bau); laufen beide zusammen, sind es 2 Faktoren auf einem Bau.

**Leseregel (Vorschlag, nicht bestaetigt).** Wie beim Weg-C-Kontrast: gepaarte Arena mit gegen ohne, Blockgroesse
5, Margin je Partie auf Block-Ebene, beide Seeds zusammen; CI ganz ueber 0 = die Klasse traegt auch in der
Entity-Linie und bleibt; sonst kein Nachweis, die Klasse faellt nach par.10.5 "Weg zur Antwort" Nr. 1, der
Code-Rueckbau (`engine/src/self_play/excursion.rs`, Teile mit Weg C vorher klaeren, `deviation_field` steht im
selben Modul) wird dann ein eigener Schritt mit Anker-Pruefung. Bericht: die sechs Standard-Kennzahlen, darunter
die Spaltenauslastung, weil die v28-Lesart dort ansetzt.

### par.10.7 Kartierung Suche gegen Prior (2026-12-22, vorregistriert, nichts gemessen)

**Stand 2026-12-28:** die Kartierung ist ohne den Lauf fuer ihre Nr. 1, 2 und 4 geschlossen (dort par.8); gemessen ist nur
der Anteil erzwungener Stellen unten. Die unten genannte K7-Bauform nach deren Lauf kommt nicht.

Anlass: Nutzer 2026-12-22, Weg C und Ausflug seien *"noch nicht sauber kartiert bzw. mit messungen gestuetzt"*.
Die Kartierung steht in einer eigenen Prereg (Nutzer: "Eigene Prereg"), `PREREG_search_prior_divergence_map.md`,
gemeinsam mit `PREREG_targeted_branching.md` und `PREREG_adaptive_sims.md`. Fuer diese Datei liefert sie:
- ob die blind gezogenen Weg-C-Stellen (`deviate.rs:216-230`) Diskrepanz treffen, gegen eine Zufallsziehung und
  gegen die Obergrenze einer Ziehung nach KL; daraus der Spielraum fuer K7 (dort par.6 Nr. 1 und 2);
- den Anteil erzwungener Abweichungen mit genau einer Alternative (`legal=2 candidates=1`, dort par.6 Nr. 3).
Beides ist Vorgabe fuer F3 (par.10.5 Nr. 4), kein Nutzennachweis; der Nachweis bleibt beim Kontrast in par.10.6.

**Erster Befund (2026-12-22, dort par.7b, Vollzaehlung g4-Korpus Seed 1):** 25,9 % [25,1; 26,7] der 10.882
Weg-C-Stellen der Klasse policy (dice: 25,0 % von 1.975) haben genau eine Alternative; die Auswahl unter bis zu 6
Kandidaten (`deviate.rs:81-89`) laeuft dort leer. 85,6 % dieser Stellen sind die Mondwahl (`choose_moon_top`), 12,5 % die
Zweierwahl Aufhoeren/Weiterziehen am Kuppelstapel. Damit ist rund jede vierte Weg-C-Abweichung die Gegenwahl einer
Zweierentscheidung. Vorgabe fuer F3 (Nutzer-Entscheid offen): Stellen mit weniger als 3 legalen Aktionen
ueberspringen oder neu ziehen. Ob die Gegenwahl dort schadet oder nuetzt, ist nicht gemessen; Diag-2 (par.10.4b)
trennt die Kosten nicht nach Aktionsart.

**Nutzer-Entscheid 2026-12-22 zur Richtung von F3:** *"ich denk weg c sollte sich mehr damit beschäftigen tiefer
einzutauchen wo netz und suche auseinanderliegen. dann stellt sich die frage Stellen mit weniger als 3 legalen
Aktionen in Weg C zu überspringen vielleicht gar nicht mehr. und wenn sie sich doch stellt, neu ziehen"*. Daraus:
- Die Optimierung von Weg C geht in Richtung K7 (par.7): die Stelle nach der Diskrepanz von Suche und Prior waehlen,
  nicht blind aus dem Seed. Der Spielraum dafuer kommt aus der Kartierung (`PREREG_search_prior_divergence_map.md`
  par.6 Nr. 2), die Bauform wird nach deren Lauf vorregistriert.
- Ein eigener Umbau "Stellen unter 3 legalen Aktionen ueberspringen" am heutigen Weg C entfaellt. Bleibt die Frage
  in der K7-Bauform bestehen, wird an solchen Stellen NEU GEZOGEN, nicht uebersprungen.
- HERLEITUNG, nicht gemessen, warum sie sich womoeglich nicht stellt: K7 spielt den Favoriten des Priors, waehlt also
  nicht unter Zufallskandidaten. Eine Zweierwahl ist dort nur dann eine Stelle, wenn Prior und Suche sich an ihr
  widersprechen, und dann ist die Gegenwahl genau der Zug, den das Netz selbst spielen wuerde.
- Unveraendert: der Nachweis eines Nutzens bleibt beim Kontrast (par.10.6); K7 ist ein eigener Faktor, kein Bestand.

**Nachtrag 2026-12-22, Richtung offen bis zum Kontrast.** Auf die Frage "nach Diskrepanz oder fuer mehr
Vielfalt?" (Gegenvorschlag: Ausflug als Diskrepanz-Arm, Weg C als gezielte Vielfalt fuer den Wertkopf) entschied der
Nutzer: *"Erst den Trainings-Kontrast abwarten. grundidee ist die gefahr etwas abzufangen wenn das netz nicht gegen
sich selbst spielt und somit stellungen bewerten muss die weniger bekannt sind. und halt das netz prinzipiell
stabiler aufzusetzen und das maximum an trainingseffekt rauszuholen."* Daraus:
- Die Richtung von F3 (K7 nach Diskrepanz, oder Vielfalt) wird erst NACH dem Kontrast aus par.10.6 festgelegt; der
  obere Entscheid desselben Tages gilt bis dahin als Arbeitsrichtung, nicht als Bauauftrag. Die Neuzieh-Regel fuer
  Stellen unter 3 legalen Aktionen bleibt fuer jede Bauform.
- **Zweck in Nutzerworten, Massstab fuer die Lesart des Kontrasts:** Stellungen abfangen, die das Netz nur gegen
  einen fremden Gegner sieht (Robustheit ausserhalb des Selbstspiels), ein stabileres Netz, und das Maximum an
  Trainingswirkung. Ein Kontrast, der nur das Selbstspiel misst, beantwortet den ersten Punkt nicht; dafuer sind die
  Reaktions-Messungen R1 und R2 (par.7) und Gegner ausserhalb der eigenen Linie (z.B. die eingefrorene Tessa) die
  Quelle. Geprueft 2026-12-22: die Leseregel von par.10.6 deckt das NICHT ab, sie liest nur die gepaarte Arena
  W+ gegen W- (Zeile "Gepaarte Arena W+ gegen W-" in par.10.6), also zwei Netze derselben Linie gegeneinander; R2
  ist ungebaut (par.7, "R2 bleibt ungebaut"). Vorschlag fuer die Fassung vor dem Start (nicht bestaetigt): beide
  Arme zusaetzlich gegen einen festen fremden Gegner (eingefrorene Tessa, Anker `hv1_anchor_seg2`), gepaart je
  Seed, Margin auf Block-Ebene; Robustheit gilt als gezeigt, wenn W+ dort mit CI ueber 0 vor W- liegt, auch wenn
  die Spiegel-Arena null zeigt. ABGELOEST durch par.10.8 (Nutzer: *"ich denk das lässt sich nicht einfach über die
  arena lösen. wir wissen schlicht nicht wie unterschiedlich die netze spielen"*).

**Rollen-Entscheid 2026-12-22 (Nutzer):** *"mag sein dass vielfalt punkte kostet, aber ich hoff mal dass das netz
auch daraus lernt (siege und niederlagen). dann lass es mal so stehen mit ausflug für diskrepanz und umgebauter weg c
für vielfalt."* Damit:
- **Ausflug = Diskrepanz-Arm**, Bauform wie heute (`excursion_kl_weight` 1, `PREREG_targeted_branching.md`).
- **Weg C = Vielfalt-Arm, umgebaut.** K7 (Abweichen nach Diskrepanz) entfaellt fuer Weg C. Die Bauform des Umbaus
  ist vorregistriert in `PREREG_deviation_diversity_rebuild.md` (2026-12-22); feste Vorgabe daraus: an Stellen unter
  3 legalen Aktionen neu ziehen (par.7b der Kartierung: rund 25 % der heutigen Stellen sind Zweierwahlen, fast immer
  die Mondwahl).
- **Nachtrag 2026-12-24:** der Rollen-Entscheid bleibt. Die Basislinie zeigt keinen Vielfalt-Mangel, trotzdem soll der
  UMGEBAUTE Weg C geprueft werden (Nutzer: *"wir wollten ja den umgebauten weg c überprüfen"*). Weil g4-b06/b07 nur
  Zeilen im fertigen Korpus maskieren, braucht das eine eigene Neuerzeugung der Policy-Klasse mit dem umgebauten
  Weg C (`PREREG_deviation_diversity_rebuild.md` par.8).
- **Kosten sind zugelassen.** Vielfalt darf Punkte in der Partie kosten; der Nutzen soll ueber das Lernen aus dem
  Ausgang solcher Partien kommen. Gemessen wird er nicht in der Arena allein, sondern an fremden Stellungen
  (par.10.8).

### par.10.8 Robustheit auf fremden Stellungen: Messung ohne Arena (2026-12-22, Leseregel bestaetigt, nichts gebaut)

**Frage.** Bewertet ein Netz, das mit Vielfalt trainiert ist (Arm W+), Stellungen besser, die es im eigenen
Selbstspiel nicht sieht, als dasselbe Training ohne (W-)? Und waechst sein Fehler langsamer, je fremder die
Stellung ist? Anlass: Nutzer 2026-12-22, eine Arena reiche dafuer nicht, *"wir wissen schlicht nicht wie
unterschiedlich die netze spielen"*. Die Messung ersetzt darum den Gegner durch eine Leiter von Stellungsmengen mit
wachsender Fremdheit und misst dort Fehler, nicht Siege.

**Testmengen (Fremdheitsleiter), alle schon in `data/` (gezaehlt 2026-12-22 nach Praefix), keine neuen Partien:**

| Stufe | Quelle | Dateien vorhanden | fremd, weil |
| --- | --- | --- | --- |
| F0 | g4-Korpus Seed 1, zurueckgehaltene Hauptpartien ohne Abweichung (`selfplay_g3-b31s1-excursion`, Hauptpartien) | 704 | Referenz: eigene Verteilung |
| F1 | Vorgeneration g2-b90 (`selfplay_g2-b90s1-*`, `s2-*`) | 900 | aehnlicher Spieler, anderer Stand |
| F2 | fruehe Generation g1-b58 (`selfplay_g1-b58-g3-*`, nur diese tragen exakte Felder, Baufrage Nr. 2) | 400 | schwaecherer Spieler derselben Linie |
| F3 | Tessa v35-b16 (`selfplay_v35-b16-policy-s400-k12`, ueber die Bruecke, Baufrage Nr. 3) | 150 | andere Netzlinie (2D), anderer Stil |

Die zuerst vorgesehenen P-Stufen (Stellungen aus F0 nach 1, 3 oder 5 Zufallszuegen) ENTFALLEN (Nutzer 2026-12-22,
"Ja, herausnehmen", Grund Baufrage Nr. 5: sie liegen nahe an der Trainingsverteilung von W+ und messen eher
Wiedererkennen als Robustheit). F1 bis F3 sind echte fremde Spieler; ihre Fremdheit ist nicht dosiert, die Stufen
ordnen sie nur grob.

**Ziel je Stellung (der heikle Teil).** Der Partieausgang taugt bei fremden Partien nur bedingt als Ziel: er haengt
am Spieler, der die Partie zu Ende spielte (Tessa, g1-b58), nicht an der Stellung. Darum zwei Ziele:
1. **Referenzwert (fuehrend):** Wert und Suchverteilung einer festen, starken Referenzsuche, die KEINER der beiden
   Arme ist (Vorschlag: Erzeuger g3-b31 mit dem Mehrfachen der Rezept-Sims, Zahl vor dem Lauf festlegen). Er misst,
   ob ein Netz die Stellung so sieht wie eine gruendliche Suche.
2. **Partieausgang (Nebengroesse):** Brier gegen `wdl_outcome`, nur in F0 voll gueltig (dort spielt derselbe
   Erzeuger zu Ende); in F1 bis F3 berichtet, nicht entscheidend.
Gegenprobe fuer das Referenzziel, wo moeglich: an Stellungen der Runde 5 der exakte Loeserwert
(`r5_net_solver`), damit ein systematischer Fehler der Referenzsuche nicht als Robustheit durchgeht. Geprueft:
nur eingeschraenkt erreichbar, als Bericht (Baufrage Nr. 4).

**Messgroessen je Arm und Stufe** (Einheit: Wert je Stellung, Grundmenge Drafting-Stellungen mit mehr als einer
legalen Aktion, je Stufe gleich viele Stellungen aus festen Dateien):
- Wertfehler: Brier von `value_p` gegen die Referenz-Siegwahrscheinlichkeit; dazu die Kalibrierungs-Steigung.
- Policy-Fehler: KL(Referenz-Suchziel || Prior des Arms).
- Zugwahl unter Suche: Anteil, in dem die Suche des Arms (Rezept-Sims) denselben Zug waehlt wie die Referenz. Das
  ist die Groesse, die beim Spielen zaehlt; die beiden oberen sagen, warum.
- **Fremdheitsaufschlag:** Fehler in Stufe X minus Fehler in F0, je Arm. Robustheit heisst: W+ hat den kleineren
  Aufschlag.

**Kontrast.** W+ gegen W- gepaart an DENSELBEN Stellungen, je Seed-Paar; CI Datei-Bootstrap (Datei der Herkunft),
beide Seeds zusammen. Die Arme sind die des Trainings-Kontrasts aus par.10.6 (W+ mit, W- ohne Vielfalt).

**Leseregel (Vorschlag des Koordinators, vom Nutzer bestaetigt 2026-12-22: "Leseregel so freigeben").** Die
Schwellen sind Setzungen, keine gemessenen Werte; gelesen wird die CI. Geaendert 2026-12-22 (Nutzer "Ja,
herausnehmen"): P5 faellt aus der Entscheidung, die Schwellen gelten fuer die drei Stufen F1 bis F3.
- Robustheit gezeigt: Fremdheitsaufschlag des Wertfehlers bei W+ kleiner als bei W- mit CI ganz unter 0, in
  mindestens zwei der drei fremden Stufen (F1 bis F3), und die Zugwahl-Uebereinstimmung in denselben Stufen
  nicht schlechter (CI schliesst 0 ein oder liegt darueber).
- Robustheit gezeigt, aber Preis zu hoch: wie oben, aber F0 bei W+ schlechter mit CI ganz ueber 0 UND die Arena W+
  gegen W- mit CI ganz unter 0. Bericht an den Nutzer, kein automatischer Ausgang (Nutzer: Vielfalt darf kosten).
- Kein Nachweis: Aufschlag-Differenz schliesst 0 in mindestens zwei der drei Stufen ein.
- (Zusatz des Koordinators, vom Nutzer bestaetigt 2026-12-22: "Zusatz bestätigen") F3 gilt nur mit abgezogenem
  Brueckenfehler (Baufrage Nr. 3); ist der Brueckenfehler auf F0 selbst signifikant
  von 0 verschieden und groesser als der Aufschlag in F3, wird F3 nur berichtet und die Entscheidung faellt auf F1
  und F2 (dann beide noetig).
- Die Arena W+ gegen W- bleibt Kostenmessung, nicht Nutzenmessung.

**Was die Messung nicht sagt (HERLEITUNG).**
- Eine kleinere Abweichung von der Referenz ist nur dann Robustheit, wenn die Referenz recht hat; die
  Loeser-Gegenprobe deckt nur Runde 5.
- F1 bis F3 pruefen "Stellungen nach anderem Stil", nicht "Stellungen nach groben Fehlern"; die zweite Art ist mit
  dem Wegfall der P-Stufen nicht abgedeckt.
- Das Ergebnis gilt fuer diese Fremdheitsleiter, nicht fuer jeden denkbaren Gegner.

**Kosten:** siehe Baufrage Nr. 6 (rund 10.000 Referenzsuchen, etwa 70 min, HERLEITUNG; vor dem Lauf an 200
Stellungen messen, `docs/measured_runtimes.md`).

**Bau (nichts gebaut).** Bausteine und Engine-Einstiege: siehe "Baufragen geklaert". Neu zu schreiben ist nur die
Sonde selbst: Stellungsauswahl je Stufe, Zustand je Quelle (exakt oder ueber die Bruecke), Referenzsuche, Arme ueber
`net_heads_states_json_batch` und eine Arena-Suche je Arm fuer die Zugwahl, Paarung je Stellung und Auswertung.

**Baufragen geklaert (2026-12-22, im Code und an je einer Datei je Quelle geprueft).**
1. **Referenzsuche auf gespeicherten Zustaenden: vorhanden.** `net_search_root_report_states_json_batch`
   (`engine/src/lib.rs:1618-1635`) ist die Arena-Suche auf gespeicherten Drafting-Zustaenden, Netz und Spec einmal
   geladen, je Zustand eigener Seed; Gleichheit mit der Arena belegt der Test `root_report_chosen_equals_arena_choice`.
   Sie verlangt die exakten Felder (`json_to_state_exact`). Vorbild fuer genau diesen Gebrauch ist
   `tools/probes/single_pass_target_quality_probe.py` (Referenz mit 16-fachen Sims, Zustand aus `state` plus
   `state_exact_fields` plus `log_exact: []`, dort `union_state_json`). Prior und Wert der Arme ohne Suche liefert
   `net_heads_states_json_batch` (`lib.rs:2875`) direkt aus dem Zustand, also ohne Trainings-Cache; die Arme
   brauchen dafuer einen ONNX-Export.
2. **Exakte Felder je Quelle** (je erste Datei, Drafting-Records mit `state_exact_fields`): g3-b31s1 1.279 von
   1.279, g2-b90s1 1.549 von 1.549, `g1-b58-g3-policy` 1.579 von 1.579, aber `g1-b58-policy` 0 von 1.598 und Tessa
   `v35-b16-policy-s400-k12` 0 von 1.531. F2 nimmt darum `selfplay_g1-b58-g3-*` (400 Dateien) statt aller g1-b58.
3. **Tessa ohne exakte Felder: ueber eine Bruecke moeglich.** `state_json_to_exact_json` (`lib.rs:2739-2758`)
   rekonstruiert den Zustand mit `json_to_state` und determinisiert dabei die verdeckte Information per Seed; laut
   Code-Kommentar "dieselbe Klasse wie `determinize_root_hidden_info` der Suche, kein Orakelwissen". UNGEPRUEFT:
   ob die Bruecke Wissen verliert, das der Spieler rechtmaessig hat (z.B. bekannte Bloecke im Kuppelstapel). Darum
   Pflicht-Gegenprobe: F0 einmal exakt und einmal ueber die Bruecke; der Unterschied ist der Brueckenfehler und
   wird von F3 abgezogen bzw. neben F3 berichtet. Den Entity-Encoder braucht es fuer Tessa nicht eigens, die Merkmale
   rechnet die Engine aus dem Zustand.
4. **Loeser-Gegenprobe: nur eingeschraenkt.** `round5::exact_round5_outcome` ist von Python aus nur ueber die
   Diagnose des Bootstrap-Horizonts erreichbar (`lib.rs:3146-3198`, Zustand in der Tiling-Phase, Uebergang 4 nach 5),
   nicht fuer Drafting-Stellungen der Runde 5. Die Gegenprobe der Referenz faellt damit auf Rundenende-4-Zustaende;
   als Pflicht taugt sie nicht, als Bericht ja.
5. **P-Stufen (Zufallszuege): teuer und VERZERRT.** Es gibt keinen Python-Einstieg "Aktion aus `valid_actions`
   anwenden": `PyGame` kennt nur typisierte Zuege (`apply_stone` mit ganzer Mondreihenfolge, `apply_dome`, ...;
   `engine/src/py.rs:440-600`), die Teilentscheide der Records (`choose_moon_top`, `choose_dome_slot`, ...) bilden
   sich darauf nicht eins zu eins ab. Schwerer wiegt (HERLEITUNG): Weg C IST eine zufaellige Abweichung. Stellungen
   nach Zufallszuegen liegen deshalb nahe an der Trainingsverteilung von W+ und bevorzugen W+ per Konstruktion; sie
   messen dann nicht Robustheit, sondern Wiedererkennen. ENTSCHIEDEN (Nutzer 2026-12-22, "Ja, herausnehmen"):
   P-Stufen entfallen, die Entscheidung tragen F1 bis F3, Schwelle "in mindestens zwei der drei" (Leseregel oben
   nachgezogen).
6. **Kosten (HERLEITUNG aus einer Messung).** Die Vorbild-Sonde brauchte 0,886 s Wanduhr je Stellung fuer zwei
   Referenzen mit 16-fachen Sims plus zwei Arme mit einfachen Sims, alle Kerne, g2-b90-Netz
   (`evaluations/artifacts/single_pass_target_quality_main.json`, `laufzeit`). Unter der Annahme, dass die Zeit mit
   den Sims waechst, kostet eine 16-fache Referenz rund 0,42 s je Stellung. 4 Stufen (F0 bis F3) zu je 2.000
   Stellungen plus 2.000 Brueckenstellungen aus F0 ergeben rund 10.000 Suchen, etwa 70 min; die Arme ueber
   `net_heads_states_json_batch` fallen daneben nicht ins Gewicht. Ob das g3-Netz gleich schnell ist, ist
   UNGEPRUEFT; vor dem Lauf an 200 Stellungen messen.

### par.10.9 Dritte Vielfalt-Klasse: die Wuerfel-Eroeffnung (2026-12-23, uebernommen aus `PREREG_entity_dice_opening_class.md`)

Nutzer 2026-12-23: *"ist eigentlich ein vielfalts thema"*. Weg C bringt fremde Stellungen in der Mitte der Partie, der Ausflug
ueber Nebenpartien, die Wuerfel-Klasse (`policy-dice-v2-r1`) ueber die Eroeffnung. Die Frage ist fuer alle drei dieselbe:
bringt die Klasse mehr als gewoehnliche Partien derselben Rechenzeit? Zweck der Klasse laut Nutzer 2026-12-02: das Netz soll
auf eine ungewohnte Eroeffnung des Gegners reagieren koennen.

- **Menge im g4-Fenster:** 480 von 5.200 Dateien (`data/window_entity_g4_52k.txt`, gezaehlt; Grundmenge ganzes Fenster samt
  Val, Einheit Dateien zu 10 Partien).
- **VORSCHLAG des Koordinators, nicht entschieden, nichts gebaut:** dieselbe Zeilenmaske wie fuer Weg C und Ausflug
  (`PREREG_entity_g4_experiment_plan.md` par.12 Nr. 4 und 6): alle Zeilen der Wuerfel-Dateien auf Gewicht 0 gegen gleich viele
  geschichtet gezogene Zeilen anderer Klassen, Leseregel dort Nr. 7. Start erst nach den Verdikten zu Weg C und Ausflug.
- **Die "Reaktion"** (alter Plan (b): Arena gegen einen Gegner mit Wuerfel-Eroeffnung, nur im Self-Play verdrahtet) liesse
  sich ohne Arena-Bau mit der Messung aus par.10.8 pruefen, mit Stellungen aus Wuerfel-Partien als weiterer Stufe.

## par.11 Nachtrag 2026-12-25: Stand der Kontraste aus dem g4-Plan

Quelle: `PREREG_entity_g4_experiment_plan.md`, dort selbst gelesen.
- **Ausflug (g4-b15 gegen g4-b16), par.12i dort:** gepaarte Arena gepoolt +0,12 Punkte je Partie, z +0,18 (80 Bloecke, 800
  Partien); in Schritt 2 erfuellt keine der drei Groessen (Trainingseffekt, Vielfalt, Diskrepanz) "besser". **Verdikt dort:
  die Ausflug-Klasse entfaellt ab der g5-Erzeugung**, Lesart "Nutzen nicht nachgewiesen", nicht "schaedlich"; die laufenden
  g4-Zellen behalten sie. Damit greift der Rueckbau aus par.10.6: der Erzeugungs-Code des Ausflugs faellt mit dem g5-Rezept
  (Regel "Rueckbau gehoert zum Verdikt", CLAUDE.md), nicht vorher. Zurueckgebaut 2026-12-28.
- **Weg C (g4-b06 gegen g4-b07), par.12j dort: GESTRICHEN, nicht gefahren** (Nutzer 2026-12-25: *"Nein, streichen"*; Grund
  die kleine Dosis, rund 2,6 Prozent der Trainingszeilen, HERLEITUNG dort). **Ob Weg C ueberhaupt nuetzt, bleibt ungemessen**;
  das ist weder ein Verdikt dafuer noch dagegen. F1 fuer Weg C ist damit nicht beantwortet.
- **Umbau Weg C:** gebaut und abgenommen (`PREREG_deviation_diversity_rebuild.md` par.9), die Neuerzeugung der Policy-Klasse
  (14.400 Partien, `MOSAIC_DEVIATE_MIN_LEGAL` 3, Basis-Seed 20420000) ist abgenommen (par.12e dort: 14.032 Weg-C-Stellen, keine
  mit weniger als 3 Optionen). Offen war nur **g4-b18 gegen g4-b08**: misst umgebaut gegen alt, nicht mit gegen ohne (Ergebnis par.12).
- **Folge fuer F3 (par.10.5 Nr. 4):** F3 sollte erst nach dem Ergebnis des Weg-C-Kontrasts kommen. Dieser Kontrast entfaellt;
  ob F3 ohne Nutzenbeleg weiterverfolgt wird, ist ein Nutzer-Entscheid.
- Erledigt und dort registriert: Robustheits-Messung (par.10.8, `PREREG_foreign_position_baseline.md` ENTSCHIEDEN).

## par.12 Nachtrag 2026-12-26: g4-b18 gegen g4-b08

Quelle: `PREREG_entity_g4_experiment_plan.md` par.12o. Umgebauter gegen alten Weg C, 800 Partien gepaart: +0,45 Punkte je Partie, SE 0,72, z +0,62. **Kein
Unterschied nachgewiesen.** Damit ist fuer Weg C in g4 weder der Nutzen (g4-b06/b07 gestrichen) noch ein Vorteil des Umbaus gemessen.

**Entscheid 2026-12-26 (Nutzer: *"Ja, mit Knopf behalten"*):** Weg C bleibt in g5, mit dem Knopf des Umbaus
(`PREREG_deviation_diversity_rebuild.md` par.12). Der Nutzen von Weg C bleibt ungemessen. Der Vielfalt-Waechter (`PREREG_corpus_diversity_watch.md`) zeigt am
g4-Korpus keine Warnung; kostet ein Wegfall von Weg C in g5 Vielfalt, zeigt der Waechter es am g5-Korpus.