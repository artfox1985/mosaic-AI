<!-- STATUS: ENTSCHIEDEN | Frage: Entlastet die geometrische Einhuellende den Value-Kopf und spielt das Netz dadurch stabiler? | Beleg: JA auf den Arena-Groessen (par.13), Rezeptbestandteil seit v24-b07. **par.14 GEFAHREN 2026-09-23**, dasselbe Netz beidseits, nur die Spec getauscht: mit Knopf **462:338, Block-z +3,94**; die Form haelt auch ohne ihn, der Knopf ist **0,4 volle Spalten** je Partie wert. **Nutzer-Entscheid: der Knopf bleibt an** (par.14c). Ab v33 laeuft Schwarm a ohne Knopf (par.14d); die Vielfaltssonde zeigt dort nur +1,1 Prozent Zustaende (par.14e), v34-Entscheid offen. **Entity-Linie g4: 0,5 schlaegt 1,0 (+3,72, z +5,6), 0 schlaegt 0,5 (g4-b20: +2,62, z +4,2); der Champion spielt ohne (par.15).** -->

# Vorregistrierung: das geometrische Gelaender (Dreiecks-Einhuellende)

**Angelegt 2026-08-31, Nutzer-Auftrag:** *"mach das geometrische gelaender
als eigenen prereg. das werden wir gut gebrauchen koennen fuer die ersten
runden wo der value head keine ahnung hat."* Loest den Merkposten
"Einhuellende im 2D-Encoder" ab (Nutzer-Frage 2026-08-24, bis heute
unregistriert) und buendelt ihn mit dem Rundenabklingen aus
`PREREG_search_depth_column_optimum.md` par.2m.

## par.1 Die Frage

Der Value-Kopf beziffert den Plattenlohn zu leise (R5-Steigung 0,0886 statt
~1). Alle bisherigen Wege wollten IHN reparieren. Dieser hier fragt anders:
**laesst sich die fruehe Zugwahl geometrisch stuetzen, ohne den defekten
Kanal zu benutzen?** Die Einhuellende ist eine reine Geometrie -- sie
braucht keine Bewertung des Plattenlohns, um zu sagen, welche Zellen einem
erreichbaren Zielbild dienen.

## par.2 Warum FRUEH, und warum abklingend (vier Gruende, jeder belegt)

1. **Frueh entscheidet es sich.** Die Ketten-Diagnose
   (`PREREG_heuristic_v2_long_rows.md` par.3b.8) zeigt, dass Abweichungen
   sich ueber die Vollendungskette multiplizieren (0,6^k); die Versorgung
   wird in Runde 1-2 verspielt, nicht in Runde 5.
2. **Dort ist der Bewerter am schwaechsten.** Der Ownership-Kopf trennt in
   Runde 1 mit AUC **0,698** gegen **0,886** in Runde 5
   (`PREREG_ownership_selector.md` par.9.4).
3. **Spaet braucht es nichts.** Ab Runde 5 rechnet die exakte
   Alpha-Beta-Suche (`round5.rs`). Ein Gelaender dort ist im besten Fall
   wirkungslos und im schlechtesten eine Stoerung des exakten Loesers --
   deshalb ist das Abklingen keine Feinheit, sondern **Pflicht** (par.4).
4. **Es umgeht den defekten Kanal.** Die Huelle ist geometrisch; sie haengt
   nicht an der Groesse, die der Kopf zu leise beziffert.

## par.3 Was die Einhuellende IST -- und die drei getrennten Bausteine

**Sie ist eine MACHBARKEITSHUELLE, keine Brettregel.** Alle 36 Zellen sind
legal bebaubar; das Dreieck `r + c <= 5` (21 Zellen, Zeilen 6/5/4/3/2/1)
beschreibt, was praktisch erreichbar ist: die gemessenen Fuellraten je
Rasterzeile sind 4,88 / 4,70 / 2,88 / 2,23 / 1,71 / 1,31 und haben exakt
dieselbe Neigung (`PREREG_heuristic_v2_long_rows.md` par.3a).

**Es gibt GENAU ZWEI Huellen, gespiegelt ueber die SPALTEN-Achse**
(Nutzer-Berichtigung 2026-08-31): Anker in Spalte 0 oder in Spalte 5. Die
Spiegelung ueber die ZEILEN-Achse ergibt zwar geometrisch ebenfalls
21-Zellen-Dreiecke, aber keine spielbare Huelle -- sie legte die breite Zeile
nach UNTEN, und genau dagegen stehen die Fuellraten: 4,88 oben gegen 1,31
unten. Die Huelle ist nach oben verankert, weil die oberen Musterreihen
zuverlaessig liefern und die unteren nicht. Wer hier vier Orientierungen
zaehlt, zaehlt geometrische Konstruktionen und nicht Optionen des Spielers.

| Baustein | Stand |
| --- | --- |
| **(a) Huellen-Trimm der Ownership-Loss-Maske** | REGISTRIERT (Lehrer-Prereg, Nachtrag 6) -- nicht Gegenstand dieser Datei |
| **(b) Einhuellende als 2D-Eingabeebene** | Merkposten seit 2026-08-24, hier erstmals registriert |
| **(c) Rundenabklingendes Gelaender** | neu (par.2m des Suchtiefen-Strangs), hier erstmals registriert |
| **(d) Huelle als TILING-Ziel** in den fruehen Runden statt Sofortpunkte | neu (Nutzer 2026-08-31), par.3b |
| **(e) Huelle als Eingriff in die SUCHE** (Prior/Utility auf Platzierungszuege) | neu (Nutzer 2026-08-31), par.3b |

## par.3b DIE HUELLE MUSS IN DIE SUCHE UND INS TILING GREIFEN (Nutzer 2026-08-31)

Nutzer: *"diese muss aktiv in die Suche wie auch das Tiling eingreifen.
Maximieren der Tiling-Punkte in den ersten 2-3 Runden bringt nicht wirklich
was. Die meisten Punkte kommen ab Runde 4."*

**Damit sind es fuenf Bausteine, nicht drei** -- (d) Tiling-Ziel und (e)
Such-Eingriff kommen dazu. Und sie sind nicht optional: eine Huelle, die nur
als Eingabeebene existiert, kann vom Loeser ueberstimmt werden, der danach
platziert.

**Die Mechanik, die sie ueberstimmt, ist benannt und gemessen:**
`best_first_step_inner` waehlt nach reinen SOFORTPUNKTEN
(`tiling_solver.rs:49-56`) und wirft draft-seitige Absicht weg -- derselbe
Befund, den der Split-Test als kleinere Haelfte des Durchbruchs ausgewiesen
hat. Wer die Huelle ins Netz gibt, aber den Loeser weiter auf Sofortpunkte
optimieren laesst, baut zwei Instanzen mit gegenlaeufigem Ziel.

**WANN die Punkte fallen -- gemessen 2026-08-31, und in zwei Anlaeufen
richtig gestellt** (80 Partien / 160 Seiten aus `v22-b05-value-argmax`;
Artefakt `round_point_profile_b05.json`):

Der erste Anlauf hat den Punktestand je Runde gebinnt und kam auf "ab Runde 4
fallen 52,8 Prozent". **Diese Zahl ist zurueckgezogen**: die
Wertungsplatten werden erst NACH Spielende gebucht (`apply_end_scoring`,
game.rs:981, Nutzer-Hinweis), ihre Pauschale steckt also im
Runde-5-Zuwachs. Die Kurve vermischte damit Platzierungspunkte und
Endwertung.

Direkt gemessen, ueber die Summe von `scoring_tile_points` auf den AKTIVEN
`scoring_tile_ids`:

| Groesse | je Seite |
| --- | --- |
| Endstand | 44,23 |
| davon **Endwertung (Platten)** | **4,67 = 10,6 Prozent** |
| davon k1 (Spalten), wenn aktiv | 3,98 (in 58 von 160 Seiten) |

**Das ist die eigentliche Pointe fuer diesen Arm, und sie ist schaerfer als
die Rundenkurve:** die Platten zahlen **einmal, ganz am Ende**. Waehrend der
Runden 1 bis 4 wird von ihrem Wert NICHTS gebucht -- ein Zug-fuer-Zug-
Punktemaximierer sieht das ganze Spiel ueber kein Plattensignal, und fuer
Spalten ist es zusaetzlich eine Stufe (siehe unten). Die 10,6 Prozent decken
sich mit dem Leitstern ("rund 10 Punkte je Partie bleiben liegen").

**Die Regelmechanik erklaert es, und zwar schaerfer als eine glatte Kurve
(Nutzer-Berichtigung 2026-08-31):** k1 der ENGINE ist eine STUFE, kein
Verlauf. `score_vertical_rows` zaehlt die VOLLSTAENDIGEN Spalten und zahlt
7 Punkte je Stueck (scoring.rs:709-712) -- die ersten fuenf Zellen einer
Spalte bringen exakt **null**, die sechste bringt **alle sieben**.

Der quadratische Ausdruck `7*(f/6)^2` steht in `scoring_progress`
(scoring.rs:160-166) und ist ein SHAPING-Term, nicht die Wertung: ein
glatter Fortschritts-Ersatz, dessen Exponent 2 laut Funktionskommentar EINE
fast fertige Linie gegenueber vielen halbfertigen bevorzugt. Er ist zudem der
eingefrorene Elo-Anker-Term und wird nicht angefasst. Wer ihn mit der Regel
verwechselt, unterschaetzt den Effekt: die echte Auszahlung ist nicht
"frueh wenig", sondern **frueh nichts**.

Damit ist die Aussage nicht mehr nur quantitativ, sondern kategorisch: ein
Loeser, der nach Sofortpunkten waehlt, sieht beim Spaltenbau bis zur
Vollendung UEBERHAUPT KEIN Signal. Er kann die Huelle nicht beruecksichtigen,
weil sie in seiner Zielfunktion gar nicht vorkommt -- genau deshalb ist (d)
Pflicht und nicht Kuer.

**Folge fuer das Abklingprofil (par.4.1):** es ist nicht frei waehlbar,
sondern soll der gemessenen Kurve folgen -- Huelle dominiert, solange die
Sofortpunkte klein sind (Runden 1-3), und tritt zurueck, wenn die Wertung
selbst die richtige Richtung vorgibt (ab Runde 4, exakt 0 in Runde 5, wo der
Loeser exakt rechnet).

## par.3a Warum (b) NICHT trivial ist -- und wo der Einwand sitzt

Der naheliegende Einwand: eine Ebene "Dreiecks-Zugehoerigkeit je Zelle" ist
**konstant** und traegt damit keine Information. Er ist fuer den flachen
Zweig richtig und fuer den Conv-Zweig falsch:

* Der **Flach-Zweig** sieht ohnehin absolute Positionen -- dort waere die
  Ebene tatsaechlich redundant.
* Der **Conv-Zweig** ist translations-equivariant. `Mosaic2DNet` faehrt zwei
  3x3-Lagen mit `padding=1` und KEINEN Koordinaten-Kanal (geprueft
  2026-08-31: `NUM_PLANES_CHANNELS = 2*16 + 19 + 25 + 1 + 2`, alles Brett-,
  Spielzustands- und Spezialfeld-Kanaele). Eine geometrische Ebene ist fuer
  ihn ein **absoluter Positions-Prior**, den er aus den vorhandenen Kanaelen
  nicht ohne Weiteres synthetisiert.

**Das ist eine HERLEITUNG, keine Messung** -- und sie ist der Grund, warum
Stufe 0 unten zuerst prueft, ob der Kopf die Huellen-Zugehoerigkeit heute
schon implizit kennt. Faellt das positiv aus, ist (b) erledigt, bevor
irgendetwas gebaut wird.

**Die Orientierung ist der zweite Grund, warum die Ebene nicht konstant
ist:** welche der ZWEI Huellen ein Spieler verfolgt, ist eine WAHL -- und die
faellt frueh, mit den ersten Platzierungen. Zwei Ebenen (Anker Spalte 0,
Anker Spalte 5) plus der Brettzustand sagen damit etwas ueber PASSUNG, nicht
nur ueber Geometrie: welche der beiden Huellen zum bereits gebauten Brett
passt, ist eine Zustandsfrage, keine Konstante.

## par.3c GEGENGLEICHE GEWICHTUNG: Huelle runter, Value-Kopf rauf (Nutzer 2026-08-31)

Nutzer: *"Der Tiling-Solver hat eigentlich den Value-Head als Faktor fuer die
Weitsicht bekommen. Das hat aber bis dato nur wenig durchgeschlagen. Mit der
Einhuellenden, deren Einfluss ueber die Runden abnimmt, und dem Value-Head,
dessen Gewicht dann gegengleich zunimmt, laesst sich das vermutlich sauber
adressieren."*

**Der Value-Kopf IST verdrahtet, und warum er wenig durchschlaegt, steht im
Code (geprueft 2026-08-31):** `NET_TILING_TIEBREAK_ENABLED = true`
(tiling_solver.rs:857) multipliziert `punkte * value` ueber die
`NET_TILING_TOPK = 12` besten Abschluesse. Der zugehoerige Befund
(`tiling_candidate_spread.json`, v18_best, 142 Stellungen aus den Runden 2-4
mit mehr als einem Kandidaten, 51 Faelle mit Auswahlaenderung): die
Multiplikation hat in **0 von 51 Faellen** einen echten Punktvorsprung
ueberstimmt; die mediane Value-Spreizung unter den Top-12 liegt bei **0,017**
(IQR 0,010 bis 0,028). Der Kommentar im Code sagt es selbst: sie wirkt
"ausschliesslich als Stichentscheid zwischen Abschluessen mit (nahezu)
IDENTISCHEN Punkten".

**Daraus folgt mehr als eine Gewichtsfrage:** ein Faktor, der 0,017 breit
ist, kann einen Punkt nicht kippen -- egal, mit welchem Gewicht man ihn
versieht. Wer den Value-Kopf spaet WIRKLICH entscheiden lassen will, muss die
KOMBINATIONSFORM aendern (additiv auf vergleichbarer Skala oder als
Rangkriterium), nicht nur einen Multiplikator drehen. Das ist der Grund,
warum "mehr Value-Gewicht" bisher nicht durchschlug, und er ist gemessen,
nicht vermutet.

**Der Zuschnitt, den der Nutzer vorschlaegt, passt genau auf die gemessenen
Kurven:**

| Runde | Sofortpunkte | Value-Kopf | Huelle |
| --- | --- | --- | --- |
| 1-2 | klein und strukturell blind (Spalten zahlen erst bei Vollendung, Platten erst am Ende) | am schwaechsten (Spalten-AUC 0,698) | **traegt** |
| 3-4 | wachsend | wird verlaesslich | klingt ab |
| 5 | Endwertung faellt | AUC 0,886 -- aber der exakte Loeser rechnet ohnehin | **null** |

Die beiden Gewichte sind damit nicht zwei unabhaengige Knoepfe, sondern EIN
Regler: die Huelle vertritt die Weitsicht dort, wo der Bewerter sie noch
nicht hat, und tritt ab, sobald er sie hat. Das ist zugleich die
inhaltliche Begruendung fuer das Abklingprofil aus par.4.1 -- es folgt der
Verlaesslichkeitskurve des Kopfes, nicht einer gewaehlten Zahl.

**Was daran zu registrieren bleibt, bevor gebaut wird:** die Kombinationsform
(par.4.2 verlangt Potentialform fuer alles, was ins ZIEL geht -- ein
Auswahlkriterium im Loeser ist etwas anderes und braucht seine eigene
Begruendung), die Stuetzstellen des Profils, und ob der Punkte-Term frueh
ueberhaupt bleiben soll. Alle drei sind eigene Entscheide, keine
Implementierungsdetails.

## par.3d DER REGLER, SAUBER ZUGESCHNITTEN (registriert 2026-08-31)

Auf Nutzer-Auftrag ("dann halt das mal sauber fest") wird aus der Idee ein
entscheidbarer Zuschnitt. Die Auswahl unter den `top_k_tilings`-Kandidaten
bekommt die Form

```
score(kandidat, runde r) = w_p(r) * punkte + w_e(r) * huelle + w_v(r) * value
```

mit der harten Auflage **w_e(5) = 0** (in Runde 5 rechnet `round5.rs`
exakt) und der Leitidee, dass w_e und w_v gegenlaeufig verlaufen.

### (i) Kombinationsform -- der Kern, und er ist NICHT frei

| Form | Stand |
| --- | --- |
| **A: multiplikativ** (`punkte * value`, heutiger Bestand) | **AUSGESCHLOSSEN** fuer eine echte Value-Fuehrung: gemessen 0 von 51 Faellen, in denen sie einen Punktvorsprung ueberstimmt haette (par.3c). Sie bleibt, was sie ist -- ein Stichentscheid unter Punktgleichheit |
| **B: additiv auf ANGEGLICHENER Skala** | der Kandidat. Punkte sind ganzzahlig und je Stellung verschieden gespreizt, `value` liegt in [0,1] mit ~0,017 Spannweite -- ein Gewicht auf rohen Skalen waere Willkuer. Angleichung je Stellung ueber die Spannweite INNERHALB der Kandidatenmenge (beide Groessen auf ihre eigene Spreizung normiert), dann ist w_v interpretierbar |
| **C: lexikografisch mit Toleranzband** | Punkte entscheiden, solange der Vorsprung ueber einer Schwelle liegt; darunter entscheidet Value/Huelle. Einfacher zu begruenden, aber die Schwelle ist ein weiterer freier Parameter |

**Vor der Wahl steht eine Messung, und sie ist billig:** die 0,017 stammen
von `v18_best`, einem PLATTENBLINDEN Netz
(`evaluations/artifacts/tiling_candidate_spread.json` -- **diese Datei liegt
NICHT im Baum** (Pruefung 2026-09-01; nur das Werkzeug
`tools/tiling_candidate_spread.py` existiert). Die Zahlen 0,017 und "0 von 51"
sind damit im Repo unbelegt; warum sie nicht einfach neu erzeugt werden
koennen, steht in par.3e). Ob ein
spaltenfaehiger Kopf unter denselben Kandidaten breiter streut, ist offen
und mit dem vorhandenen Werkzeug in einem Lauf zu klaeren:
`tools/tiling_candidate_spread.py --model v23-b01_brierbest --k 12`.
**Vorab festgelegte Lesart:** bleibt die Spreizung in derselben
Groessenordnung (unter ~0,05), ist Form A endgueltig tot und B oder C
Pflicht; waechst sie deutlich, koennte schon eine Skalen-Angleichung ohne
Formwechsel reichen.

### (ii) Das Profil -- Stuetzstellen statt Kurvenanpassung

w_e faellt monoton von Runde 1 auf 0 in Runde 5, w_v steigt gegenlaeufig.
Registriert werden STUETZSTELLEN, keine Formel: je Runde ein Wertepaar, das
im Lauf-Manifest steht und damit nachpruefbar ist. Die Form folgt der
gemessenen Verlaesslichkeit des Kopfes (Spalten-AUC 0,698 in R1 gegen 0,886
in R5), nicht einer gewaehlten Funktion -- ein Vorschlag als Ausgangspunkt,
zu bestaetigen oder zu ersetzen:

| Runde | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- |
| w_e | 1,0 | 0,75 | 0,5 | 0,25 | **0** |
| w_v | 0 | 0,25 | 0,5 | 0,75 | 1,0 |

### (iii) Bleibt der Punkte-Term frueh?

Offen, und bewusst nicht vorentschieden. Dafuer spricht, dass Sofortpunkte
auch frueh nicht wertlos sind (Strafleisten-Vermeidung haengt daran);
dagegen, dass sie beim Spaltenbau bis zur Vollendung nachweislich NULL
Information tragen und die Huelle genau dort fuehren soll. Ein Arm mit
w_p(1..2) = 0 ist die schaerfste Fassung der Nutzer-These
("Maximieren der Tiling-Punkte in den ersten 2-3 Runden bringt nicht
wirklich was") und waere als eigener Arm zu fahren, nicht als Default.

### (iv) Reihenfolge

1. Spreizungs-Messung auf b01 (oben, ein Lauf, entscheidet (i)).
2. Stufe 0 aus par.5 (weiss der Kopf die Huelle schon?).
3. Erst dann bauen -- Form, Profil und Punkte-Frage sind dann alle drei
   entschieden statt geraten.

## par.4 PFLICHT-AUFLAGEN (ohne sie wird nichts gebaut)

1. **Abklingen bis NULL in Runde 5.** Der exakte Loeser bekommt keinen
   Gelaender-Term. Profil (Vorschlag, in Stufe 2 festzulegen): voll in R1,
   dann monoton fallend, ab R5 exakt 0.
2. **Potentialform, wenn ueberhaupt ein Term ins Ziel geht.** Shaping auf
   Wertungsplatten war in diesem Projekt mehrfach H0, und die Injektionslinie
   gilt als zu Ende gemessen. Neu waere hier ausschliesslich die
   POTENTIALFORM (Ng/Harada/Russell -- die einzige nachweislich
   politik-erhaltende Bauform, `RESEARCH_heuristic_methodology_external`
   4.6). Ein nicht-potentialfoermiger Term ist eine Wiederholung eines
   geschlossenen Wegs und wird nicht registriert.
3. **Additiv im Encoder.** Neue Ebenen haengen HINTEN an
   (`NUM_PLANES_CHANNELS` waechst), binaere vor `NUM_BINARY_PLANES_CHANNELS`,
   wertetragende dahinter. Alt-ONNX muessen spielbar bleiben; Cache-Key,
   Paritaets-Gate und ONNX-Export ziehen im selben Zug nach (Praezedenz:
   77 -> 79 bei den Spezialfeld-Kanaelen, `PREREG_special_tile_yield.md`
   par.4a).
4. **Traeger ist ein spaltenfaehiges Netz.** Alle frueheren
   Huellen-Messungen liefen auf plattenblinden Koepfen. Der Arm faehrt
   fruehestens auf v23.

## par.5 STUFENPLAN mit Toren

**Stufe 0 -- weiss der Kopf es schon? (netzfrei bis auf Vorwaertspaesse,
kein Bau, Stunden).** Auf gespeicherten Zustaenden pruefen, ob sich die
Huellen-Zugehoerigkeit einer Zelle aus den vorhandenen Ownership-/
Value-Ausgaben ABLESEN laesst (Diskriminierung innerhalb/ausserhalb der
Huelle, je Runde getrennt). Vorab festgelegte Lesart: **liegt die
Trennung in Runde 1-2 bereits hoch, ist (b) gegenstandslos** -- dann fehlt
dem Netz nicht die Geometrie, sondern ihre Bewertung, und der Strang faellt
zurueck auf die Betrags-Schiene. Instrumente vorhanden
(`tools/probes/ownership_column_intent.py`, `column_build_prior_mass.py`).

**Stufe 1 -- Eingabeebene (b).** ZWEI binaere Ebenen (Anker Spalte 0, Anker
Spalte 5), additiv. Tor: **Paritaets-Gate zuerst** (Netz ohne die
Ebenen bitgleich), dann Offline-Vergleich auf demselben Fenster; ein
Staerkeurteil faellt erst in Stufe 3.

**Stufe 2 -- rundenabklingendes Gelaender (c).** Potentialform, Profil nach
par.4.1. Getrennt registrieren, sobald Stufe 1 steht -- die Form des
Potentials und das Abklingprofil sind eigene Entscheide.

**Stufe 3 -- Arena.** Value-/Zielaenderungen brauchen Arena-Gating; es gibt
keinen validierten Offline-Praediktor (`docs/working_rules.md`). Gepaart,
Block-Ebene, sechs Standard-Kennzahlen, `laufzeit`-Block.

## par.6 Entscheidungsmass, vorab

**Primaer: volle Spalten je Partie und Seite am argmax-Instrument**, gegen
denselben Traeger ohne Gelaender, gepaart. Das ist die Kampagnen-Groesse und
zugleich Tor 2 der Generationen-Schleife (`docs/generation_loop.md`).

**Sekundaer, als Mechanismus-Nachweis: die kosten-gewichtete
Huellen-Abdeckung.** Sie ist die Leitkennzahl der Einhuellenden
(Lehrer-Prereg par.3b.8): Mensch 0,84, Maschinen 0,54-0,62. Bewegt sich die
Spaltenzahl OHNE diese Groesse, wirkt etwas anderes als das Gelaender.

**Nicht das Entscheidungsmass:** Offline-Value-Masse allein. Die
Orakelmetriken haben Architektur-Staerke in diesem Projekt schon einmal
falsch vorhergesagt.

## par.7 Registriertes Risiko

Der ehrliche Gegenwind steht in par.4.2: Shaping-Terme auf Wertungsplatten
waren mehrfach H0. Wer diesen Arm faehrt, faehrt gegen eine Grundrate. Was
ihn davon unterscheidet, ist zweierlei und nicht mehr -- die Potentialform
(politik-erhaltend statt Ziel-verzerrend) und ein Traeger, der Spalten
ueberhaupt bauen kann. Faellt der Arm negativ aus, ist das der Befund: dann
traegt auch die geometrische Umgehung den fruehen Engpass nicht, und es
bleibt die Betrags-Schiene.

## par.3e Das Spreizungs-Artefakt fehlt, und das Werkzeug kann b01 nicht laden (Pruefung 2026-09-01)

`evaluations/artifacts/tiling_candidate_spread.json` existiert im Baum nicht;
`tools/tiling_candidate_spread.py` existiert. Zwei Gruende, warum die Zahl
nicht einfach nachgemessen wurde:

1. **Der Checkpoint fehlt:** das Werkzeug laedt `models/alphazero_<name>.pth`
   (Zeile 59); `alphazero_v18_best.pth` liegt nicht mehr in `models/`. Die
   Erstmessung (0,017 Spreizung, 0 von 51 gekippt) ist damit im Repo nicht
   reproduzierbar und gilt als UNBELEGTE Erinnerung, nicht als Befund.
2. **Das Werkzeug ist flach:** es baut `MosaicNet` mit `state_to_tensor`
   (Zeilen 51-62), also den Flach-Encoder. `v23-b01_brierbest` ist ein
   `Mosaic2DNet`; die registrierte Messung "Spreizung auf b01" (par.3d iv)
   braucht daher zuerst eine kleine Werkzeug-Anpassung (2D-Encoder laden,
   Eingabeform vom Modell nehmen). Das ist ein Bau, kein Handgriff, und wird
   hier nicht nebenbei erledigt.

Folge fuer par.3d (i): Form A ist NICHT "gemessen ausgeschlossen", sondern
aufgrund einer nicht mehr belegbaren Messung an einem plattenblinden Netz
als unwahrscheinlich eingestuft. Die Entscheidung zwischen A, B und C faellt
erst nach der b01-Messung; bis dahin ist keine Form gesetzt.

## par.3f SPREIZUNG GEMESSEN: b01 streut 2,6- bis 3,6-mal breiter, kippt aber trotzdem fast nie einen Punktvorsprung (2026-09-02, Nachtprogramm N6)

`tools/tiling_candidate_spread.py` (seit 2026-09-01 2D-faehig, Flach-Eingabe
wird wie im Rust-Pfad auf die Modellbreite gekuerzt; seit 2026-09-02 zaehlt
es ECHTE Kippungen eines Punktvorsprungs getrennt von Wechseln unter
punktgleichen Kandidaten), k=12, 400 Stellungen je Satz. Artefakte
`evaluations/artifacts/tiling_candidate_spread_{b01_v1,b01_v3,v18_2d_v1}.json`.

| Netz | Satz | Stellungen mit Auswahl (R2-4) | Value-Spreizung Median [IQR] | Wechsel Punkte x Value | davon echte Kippungen eines Punktvorsprungs |
| --- | --- | --- | --- | --- | --- |
| `v18_2d` (plattenblind, aus dem Backup) | frozen_v1 | 142 | **0,018** [0,011, 0,033] | 51 | **0** |
| `v23-b01_brierbest` | frozen_v1 | 142 | **0,048** [0,023, 0,089] | 48 | **1** (1 Punkt) |
| `v23-b01_brierbest` | frozen_v3 | 192 | **0,065** [0,028, 0,110] | 83 | **4** (Median 1, Max 2 Punkte) |

**Die Erstmessung ist damit rekonstruiert:** die "0,017 Spreizung, 0 von 51"
aus par.3c waren 0,018 und "51 Wechsel, 0 echte Kippungen" an einem
plattenblinden Netz derselben Aera (dort `v18_best`, hier `v18_2d`; der flache
Checkpoint existiert nicht mehr). Die Formulierung "0 von 51 Faellen einen
Punktvorsprung gekippt" war in der Sache richtig, aber die 51 waren Wechsel
zwischen PUNKTGLEICHEN Kandidaten, kein Nenner aus Vorspruengen.

**Verdikt nach der vorab festgelegten Lesart (par.3d i):** die Spreizung des
spaltenfaehigen Kopfs liegt mit 0,05-0,065 an der registrierten Grenze
(~0,05), also in derselben Groessenordnung, nicht "deutlich groesser". Und der
entscheidende Punkt steht in der letzten Spalte: selbst mit dreifacher
Spreizung kippt die multiplikative Form in 1 von 142 bzw. 4 von 192
Stellungen einen Punktvorsprung, und nur um 1-2 Punkte. **Form A ist als
Value-Fuehrung endgueltig tot; B (additiv auf angeglichener Skala) oder C
(lexikografisch mit Toleranzband) ist Pflicht.** Eine reine Skalen-Angleichung
ohne Formwechsel reicht nicht. Nebenbefund: b01 streut auf dem eigenen
Aera-Satz (v3) breiter als auf dem alten (v1), also hat der Satzwechsel
(`frozen_v3`) hier Substanz.

## par.5a STUFE 0 OPERATIONALISIERT, VOR dem Lauf (2026-09-02, 22:55)

Anlass: Nutzer 2026-09-02, *"von der einhuellenden erwart ich mir einiges"*;
mit par.3f (Form A tot) ist Stufe 0 der naechste Schritt und netzfrei bis auf
Vorwaertspaesse.

**Werkzeug:** `tools/probes/envelope_head_discrimination_probe.py`.
Zustaende `frozen_eval_set_v3.pkl` (b01-Aera, 360 je Runde), Netze als ONNX:
`v23-b01_brierbest` (spaltenfaehig), `v22-b05` (Vorgaenger), `v18_2d`
(plattenblind, Referenz). Je Zustand und Brett: Belegung aus `dome_grid`,
Huellen-Orientierung bestpassend (HULL_LEFT r+c<=5 oder HULL_RIGHT r>=c,
kleinere Abweichung; leeres Brett: Vereinigung beider), Ownership-Kopf
(36 Werte je Seite, Sigmoid). **Messgroesse:** AUC von P(belegt) unter den
OFFENEN Zellen, innen gegen aussen, je Runde gemittelt ueber die Bretter;
Block-SE ueber die Quelldateien der frozen-Records; dazu die Mittelwerte
innen/aussen.

**Lesart, vorab festgelegt (Praezisierung von par.5 "hoch"):**
- AUC >= 0,75 in Runde 1 UND 2 beim spaltenfaehigen b01: der Kopf kennt die
  Geometrie bereits -- Baustein (b) (Huellen-Ebenen als Eingabe) ist
  gegenstandslos, der Strang geht direkt zu (c), dem rundenabklingenden
  Gelaender in Suche und Tiling (par.3b/3d), und zur Formwahl B/C.
- AUC <= 0,60 in Runde 1-2: die Geometrie fehlt dem Kopf, (b) bleibt Stufe 1.
- dazwischen: teilweise; (b) und (c) bleiben beide auf dem Plan, Reihenfolge
  nach par.3d (iv).
- Kontrolle: liegt v18_2d (plattenblind) in derselben Hoehe wie b01, misst
  die AUC nur Brettgeometrie (offene Zellen liegen bei fruehen Brettern fast
  alle innen oder aussen), nicht Gelerntes -- dann ist die Groesse als
  Stufe-0-Mass untauglich und wird als solche registriert.

## par.5b STUFE 0 GEMESSEN, ERSTFASSUNG MIT FALSCHER ZWEITER HUELLE (2026-09-03, 00:41; berichtigt in par.5c)

**Diese Tabelle ist ueberholt:** sie wurde mit `HULL_RIGHT = r >= c` gerechnet
(Reihen-Spiegelung), die Quelle definiert `r <= c` (Spalten-Spiegelung);
Nutzer-Frage "unterscheidet es linke und rechte Huelle?" hat es aufgedeckt.
Mit der falschen Huelle war die Vereinigung beider Orientierungen fast das
ganze Brett, weshalb in Runde 1 nur 190 Bretter zaehlbar waren. Gueltig ist
par.5c. Der Text bleibt als Erstfassung stehen.

### Erstfassung (falsche zweite Huelle)

`evaluations/artifacts/envelope_head_discrimination.json` (48 s, frozen_v3,
1.800 Zustaende; 539 Bretter je Netz ohne beide Klassen, meist leere oder
volle Bretter, ausgelassen):

| Runde | Bretter | b01 AUC (Block-SE) | b05 AUC | v18_2d AUC (plattenblind) | b01 P(belegt) innen / aussen |
| --- | --- | --- | --- | --- | --- |
| 1 | 190 | **0,728** (0,016) | 0,746 | 0,607 (0,027) | 0,66 / 0,42 |
| 2 | 711 | **0,850** (0,008) | 0,853 | 0,526 | 0,66 / 0,35 |
| 3 | 720 | 0,775 (0,009) | 0,769 | 0,571 | 0,54 / 0,29 |
| 4 | 720 | 0,771 (0,006) | 0,757 | 0,562 | 0,40 / 0,17 |
| 5 | 720 | 0,713 (0,007) | 0,709 | 0,549 | 0,24 / 0,09 |

**Kontrolle bestanden:** das plattenblinde v18_2d liegt bei 0,53-0,61 mit
P(belegt) rund 0,50 auf beiden Seiten -- sein Ownership-Kopf ist
uninformativ, die AUC misst also Gelerntes, nicht Brettgeometrie.

**Verdikt nach par.5a:** Runde 2 liegt mit 0,850 klar ueber 0,75, Runde 1 mit
0,728 knapp darunter (Block-SE 0,016, also nicht signifikant unter der
Schwelle, aber auch nicht darueber). Formal "dazwischen": (b) und (c)
bleiben auf dem Plan. Inhaltlich ist das Bild eindeutig genug, um die
Reihenfolge zu setzen: **der Kopf kennt die Huelle** -- er gibt Zellen
innerhalb der Dreiecks-Huelle ab Runde 2 rund die doppelte
Belegungswahrscheinlichkeit wie Zellen ausserhalb, und zwar bei b05 genauso
wie bei b01 (das Wissen kam mit der Spalten-Linie, nicht erst mit v23).
Damit ist Baustein (b) (Huellen-Ebenen als Eingabe) der schwaechere Hebel:
was fehlt, ist nicht die Geometrie, sondern dass sie in Suche und Tiling
ZAEHLT -- also Baustein (c), das rundenabklingende Gelaender, mit Formwahl
B oder C aus par.3f. (b) bleibt registriert fuer den Fall, dass (c) an
Runde 1 scheitert, wo die Trennung am schwaechsten ist.

**Naechster Schritt (Stufe 2 vorgezogen vor Stufe 1):** Registrierung des
Gelaenders als Potentialform mit Stuetzstellen nach par.3d (ii), Formwahl B
oder C, Paritaets-Gate, dann Arena. Das ist ein Bau und braucht eine eigene
Registrierung vor dem ersten Handgriff.

## par.5c STUFE 0 MIT BERICHTIGTER HUELLE: der Kopf kennt die Huelle schon in Runde 1 (2026-09-03, 01:00)

`evaluations/artifacts/envelope_head_discrimination_v2.json`; zweite Huelle
`r <= c` (heuristic_v2.rs `triangle_deviation`, Stand 65b48af^, Zeilen
507-508), Orientierung je Brett bestpassend, dazu die AUC je Orientierung.

| Runde | Bretter | b01 AUC (Block-SE) | b05 | v18_2d | Orientierung (links / rechts / gleich / leer) | b01 AUC links / rechts |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 472 | **0,899** (0,009) | 0,910 | 0,522 | 29 / 1 / 50 / 640 | 0,886 / (n=1) |
| 2 | 711 | **0,851** (0,007) | 0,852 | 0,523 | 369 / 27 / 324 / 0 | 0,858 / 0,699 |
| 3 | 720 | 0,795 (0,009) | 0,786 | 0,557 | 552 / 66 / 102 | 0,804 / 0,789 |
| 4 | 720 | 0,796 (0,005) | 0,781 | 0,541 | 578 / 77 / 65 | 0,805 / 0,791 |
| 5 | 720 | 0,732 (0,006) | 0,724 | 0,527 | 563 / 125 / 32 | 0,735 / 0,733 |

**Verdikt nach par.5a, jetzt eindeutig:** AUC 0,90 in Runde 1 und 0,85 in
Runde 2, beide ueber 0,75, Kontrolle plattenblind bei 0,52. **Der
Ownership-Kopf kennt die Huelle von der ersten Runde an**, bei b05 wie bei
b01. Auch die rechte Huelle: sobald ein Brett sie erkennbar macht (ab Runde
3, 66 bis 125 Bretter), trennt der Kopf dort genauso (0,79 gegen 0,80); in
Runde 2 mit 27 Brettern schwaecher (0,70). Rechts-orientierte Bretter sind
in dieser Aera selten (17 Prozent in Runde 5): die Handheuristik der
Startkuppel und die Linie bauen ueberwiegend links.

**Folge fuer den Stufenplan:** Baustein (b) (Huellen-Ebenen als Eingabe) ist
nach der vorab festgelegten Lesart GEGENSTANDSLOS -- dem Netz fehlt nicht
die Geometrie, sondern ihre Bewertung. Der Strang geht direkt zu Baustein
(c), dem rundenabklingenden Gelaender in Suche und Tiling, mit Formwahl B
oder C (par.3f). Stufe 1 entfaellt, Stufe 2 wird die naechste Registrierung.

**Nebenfund mit Reichweite:** die falsche zweite Huelle steckte seit dem
2026-08-29 in `tools/probes/triangle_hull_coverage_probe.py` und damit in
den Stufe-D2-Zahlen der Lehrer-Prereg (kosten-gewichtete Huelle Mensch
0,838, Lehrer 0,600, b04 0,573, b06 0,620) und in `hull_coverage_server_logs`.
Betroffen sind nur Bretter, deren bestpassende Orientierung rechts ist;
Neurechnung fuer Lehrer und Mensch-Logs laeuft, b04r2 und b06 liegen nicht
mehr im Baum (Berichtigung in `PREREG_heuristic_v2_long_rows.md`).


## par.8.6 VORSCHLAG (zu bestaetigen): der Value-Anteil im Tiling wird Form B in Punkteeinheiten (Nutzer 2026-09-03: "die momentane implementierung des value heads im tiling ist schwach")

Heute (par.3f): `Punkte * P(Sieg)` unter den Top-12, faktisch ein
Stichentscheid unter Punktgleichen, weil P(Sieg) unter den Kandidaten nur
0,02 bis 0,07 streut. Das ist Form A, und sie ist tot. par.3d (i) verlangt B
(additiv auf angeglichener Skala) oder C (lexikografisch mit Toleranzband).
Die angeglichene Skala gibt es seit `saturating_score_utility` par.6b ohne
neuen Kopf: die **Margen-Vorhersage in Punkten**,
`M(s) = 50 * atanh(p_own(s)) - 50 * atanh(p_opp(s))` aus Punkte- und
Gegnerpunkte-Kopf (Steigung 0,97 auf Plattenpunkten), ausgewertet am
Endzustand jedes Tiling-Kandidaten -- derselbe Forward-Pass, der heute
P(Sieg) liefert.

**Vorgeschlagene Tiling-Zielfunktion in Runde 1-4 (ersetzt 8.3 und den
Stichentscheid):**

```
score(k) = Punkte(k) + W_TILE * w_e(r) * dH_kosten(k) + W_VAL * w_v(r) * M(k)
w_v(r)   = 1 - w_e(r)                        # gegenlaeufig, par.3c; Profil bleibt
```

- Alle drei Terme in Punkten: Sofortpunkte des Abschlusses, Huellen-Gewinn
  (in Kosteneinheiten, per `W_TILE` in Punkte uebersetzt), vorhergesagte
  Endmarge nach dem Abschluss. `W_VAL = 1` heisst: ein vorhergesagter
  Endpunkt zaehlt wie ein sofortiger; Arme **0,5 / 1,0**.
- Profil unveraendert (Nutzer): `w_e` aus der Verlaesslichkeit des
  Value-Kopfs (par.8.5), `w_v` sein Komplement. In Runde 1 fuehrt die
  Geometrie (w_v 0), in Runde 4 die Vorhersage (w_v 0,67), in Runde 5
  rechnet der Loeser exakt (beide 0).
- Der multiplikative Stichentscheid `NET_TILING_TIEBREAK_ENABLED` wird bei
  `W_VAL > 0` nicht mehr gebraucht und uebersprungen; bei `W_VAL = 0` und
  `W_TILE = 0` bleibt der Bestandspfad bitgleich.
- Knopf `MOSAIC_ENVELOPE_TILING_VALUE_W` (= `W_VAL`), Default 0.
- Was M NICHT kann: Streuung. Das ist derselbe bedingte Folgearm wie bei
  K1 (sigma-Kopf), nicht Voraussetzung.

**Messung:** ein zusaetzlicher Arm **V** (nur `W_VAL`, ohne Huelle) neben S,
T, S+T aus 8.4, plus **T+V** als gemeinsamer Tiling-Arm; dieselben
Instrumente und Verdikte. Damit trennt der Zuschnitt, ob im Tiling die
Geometrie, die Margen-Vorhersage oder beides traegt.

**Vorpruefung, PFLICHT vor dem Bau (Nutzer-Einwand 2026-09-03):** die
Schwaeche der Form A war nicht die Skala allein, sondern die Streuung --
P(Sieg) liegt unter den zwoelf Abschluessen derselben Stellung nur 0,02 bis
0,07 auseinander (par.3f), weil alle zwoelf dieselbe Partie fortsetzen. Ob
die Margen-Vorhersage `M(k)` unter denselben zwoelf Kandidaten um MEHR als
einen Punkt streut, ist ungemessen. Deshalb vorab: `tools/tiling_candidate_
spread.py` um die Marge aus Punkte- und Gegnerpunkte-Kopf erweitern (Ausgaben
3 und 6 des Netzes, Ruecktransformation `50 * atanh`) und auf frozen_v1 und
frozen_v3 mit b01 messen: Median und IQR der Spreizung von `M` unter den
Top-12, und wie oft `Punkte + M` einen anderen Kandidaten waehlt als `Punkte`
allein (echte Kippungen eines Punktvorsprungs, wie in par.3f gezaehlt).
**Lesart vorab:** Median-Spreizung von `M` unter 1 Punkt heisst, Form B in
Punkteeinheiten ist ebenso ein Stichentscheid wie Form A -- dann bleibt fuer
den Value im Tiling nur Form C (lexikografisch mit Toleranzband) oder der
Verzicht, und 8.6 wird nicht gebaut. Spreizung von mehreren Punkten heisst,
der Term kann Punktvorspruenge kippen, und 8.6 geht in den Bau.

**Vorpruefung GEFAHREN (2026-09-03, `tiling_candidate_spread_b01_{v1,v3}_margin.json`,
Werkzeug um `margin_batch` erweitert): BESTANDEN.**

| Satz | Stellungen R2-4 | Spreizung M unter Top-12, Median [IQR] | `Punkte + M` kippt Punktvorsprung | zum Vergleich: P(Sieg)-Spreizung, Kippungen |
| --- | --- | --- | --- | --- |
| frozen_v1 | 142 | **6,8 Punkte** [2,9; 12,0], Max 53 | **22 von 142** (Median 1 Punkt) | 0,048, 1 von 142 |
| frozen_v3 | 192 | **9,9 Punkte** [5,0; 15,7], Max 61 | **25 von 192** (Median 1 Punkt) | 0,065, 4 von 192 |

Die Margen-Vorhersage streut unter denselben zwoelf Abschluessen um 7 bis 10
Punkte, waehrend P(Sieg) um 0,05 streut -- derselbe Forward-Pass, zwei Koepfe,
und nur einer davon unterscheidet die Kandidaten. `Punkte + M` waehlt in 13
bis 15 Prozent der Stellungen einen anderen Abschluss als die Sofortpunkte
allein und kippt dabei Vorspruenge von typischerweise einem Punkt; das ist
die Grössenordnung, in der ein Tiling-Term ueberhaupt wirken kann. Form B in
Punkteeinheiten ist damit KEIN Stichentscheid, sondern ein Entscheider, und
8.6 ist bauwuerdig. (Nebenbefund zur Nutzer-These: der Value-Kopf sieht die
Kandidaten nicht auseinander, der Punkte-Kopf schon -- der Massstab, nicht
das Sehen.)

**Status: ENTSCHIEDEN (Nutzer 2026-09-03, 16:50: "Mach das so").** Gebaut
als Knopf `MOSAIC_ENVELOPE_TILING_VALUE_W` (= `W_VAL`, Default 0, Spec-
Pflichtfeld `envelope_tiling_value_w`), zusaetzlich zu 8.3 (nicht statt):
`score(k) = Punkte + W_TILE * w_e * dH + W_VAL * (1 - w_e) * M(k)`, `M(k)`
aus `self_play::net_tiling_margin_value` (Punkte- und Gegnerpunkte-Kopf am
Endzustand des Kandidaten, `50 * atanh`, ein Vorwaertspass je Kandidat),
Runde 1-4, bei `W_VAL > 0` ohne multiplikativen Stichentscheid. Arme: **V**
(`W_VAL` 0,5 / 1,0, `W_TILE` 0) und **T+V** (`W_TILE` 1,0 mit `W_VAL` 1,0);
Instrumente und Verdikte wie 8.4. Messung nach der K3-Kette (S/T/S+T) und
der K1-Champion-Kante.

## par.8 BAU-ABSATZ K3 fuer v24: das Gelaender in Suche (e) und Tiling (d), Stufe 2 vorgezogen (registriert 2026-09-03, VOR dem Bau)

Kontext: `PREREG_v24_window.md` par.8, Such-Knopf K3; Stufe 0 (par.5c) hat
Baustein (b) erledigt, par.3f die Formfrage (A tot). Dieser Absatz legt
fest, was gebaut wird, bevor ein Handgriff passiert. Zwei Werte sind
Vorschlaege und als Nutzer-Entscheid markiert (par.8.5).

### 8.1 Die Groesse, die das Gelaender liest

`H(brett)` = kosten-gewichteter Huellen-Fuellanteil in [0, 1]: Summe der
Zeilengewichte `r + 1` ueber die belegten Zellen INNERHALB der bestpassenden
Huelle, geteilt durch 56 (Gesamtkost einer Huelle), MINUS Summe der
Zeilengewichte der belegten Zellen AUSSERHALB, geteilt durch 56. Beide
Orientierungen (`r + c <= 5` und `r <= c`, par.5c-Berichtigung), die mit der
kleineren Abweichung zaehlt; leeres Brett: `H = 0`. Das ist die Leitkennzahl
der Einhuellenden (Lehrer-Prereg par.3b.14: Lehrer 0,68, Mensch 0,86), in
der Engine neu als `envelope.rs` mit denselben Definitionen wie die
Python-Sonde und einem Paritaetstest gegen deren Zahlen auf drei Brettern.

### 8.2 (e) Such-Eingriff: Potential am Blattwert, zero-sum, abklingend

Bauform wie die bestehenden Blatt-Additive (`floor_shaping`,
`long_row_init_shaping_w`, net_mcts.rs:1885-1920): eine reine
Zustandsfunktion, die am netzbewerteten Blatt addiert wird, Nullsumme
zwischen den Spielern, geklammert auf [0, 1], bei Gewicht 0 vollstaendig
uebersprungen (byte-identisch).

```
phi(s)   = w_e(runde(s)) * (H(brett_0) - H(brett_1))          # aus Sicht Spieler 0
shift    = C_HULL * tanh(phi(s))
value_0 += shift ; value_1 -= shift ; beide clamp(0, 1)
```

- Profil `w_e` nach par.3d (ii), als Stuetzstellen im Manifest:
  R1 1,0 / R2 0,75 / R3 0,5 / R4 0,25 / **R5 0** (Pflicht-Auflage par.4.1:
  der exakte Loeser bekommt nichts).
- Potentialform (Pflicht-Auflage par.4.2): `phi` haengt nur vom Zustand ab,
  nicht vom Zug; die Differenz zur Wurzel ist das, was die Suche sieht. Das
  ist die Form, in der dieses Projekt seine Shaping-Terme baut; dass sie in
  einer SUCHE nicht dieselbe Politik-Erhaltung garantiert wie PBRS auf
  Returns, ist eine Herleitung und wird als Vorbehalt registriert -- deshalb
  entscheidet die Arena, nicht die Theorie.
- Knopf `MOSAIC_ENVELOPE_SEARCH_C` (= `C_HULL`), Default **0.0 = aus**;
  Profil `MOSAIC_ENVELOPE_PROFILE` als fuenf Kommazahlen, Default
  `1,0.75,0.5,0.25,0`. Beide in `SearchConfig::from_env`, Knopf-Registratur,
  `engine_config` des Manifests.
- Arme: `C_HULL` **0,1 / 0,2** (Groessenordnung des Floor-Terms 0,3 und der
  K1-Zuschlaege; eine volle Huellen-Differenz bewegt den Blattwert dann um
  hoechstens 0,1 bzw. 0,2).

### 8.3 (d) Tiling-Eingriff: Huellen-Gewinn neben den Sofortpunkten

Ort: `best_first_step_exact_or_valued` (tiling_solver.rs:1388-1400), als
neuer Zweig vor dem Netz-Stichentscheid, Runden 1-4, Bauform wie Task #100
(`best_first_step_plate_valued`: Punkte plus gewichtete Zusatzgroesse, dann
Argmax):

```
score(kandidat) = punkte(kandidat) + W_TILE * w_e(runde) * dH_kosten(kandidat)
dH_kosten       = Summe (r+1) der NEU gefuellten Zellen innerhalb der Huelle
                  - Summe (r+1) der NEU gefuellten Zellen ausserhalb
```

- `dH_kosten` ist in Zellenkosten-Einheiten (eine Zelle der Zeile 6 kostet 6,
  der Zeile 1 kostet 1); `W_TILE` uebersetzt Kosten in Punkte-Aequivalente.
- Knopf `MOSAIC_ENVELOPE_TILING_W` (= `W_TILE`), Default **0.0 = aus**
  (dann Bestandspfad, byte-identisch); Arme **0,5 / 1,0** Punkte je
  Kosteneinheit.
- **Reihenfolge gegenueber dem Netz-Stichentscheid (Nutzer-Hinweis
  2026-09-03):** heute waehlt `NET_TILING_TIEBREAK_ENABLED` in Runde 2-4 unter
  den Top-12 nach `Punkte * P(Sieg)` (Modus 0) bzw. `P(Sieg)` (Modus 1), und
  par.3f hat gemessen, dass das nur ein Stichentscheid unter punktgleichen
  Abschluessen ist. Mit K3 gilt: **zuerst** der huellen-bereinigte Score
  `Punkte + W_TILE * w_e * dH_kosten` (Argmax), **danach** der bestehende
  Stichentscheid nur noch unter Kandidaten mit gleichem bereinigtem Score
  (Modus 0 wird zu `score * P(Sieg)`, Modus 1 bleibt `P(Sieg)`). Der Value-
  Stichentscheid rueckt damit hinter die Geometrie, nicht davor; da der
  Huellen-Term echte Gleichstaende seltener macht, bekommt er weniger zu
  entscheiden -- gewollt, weil er nach par.3f ohnehin nie einen
  Punktvorsprung kippt. Bei `W_TILE = 0` und in Runde 5 ist der Pfad
  bitgleich zum Bestand.
- Der Punkte-Term bleibt in allen Runden (par.3d iii, Default); der
  schaerfere Arm `w_p(R1..R2) = 0` ist ein eigener Arm K3-P0 und wird nur
  gefahren, wenn (d) mit Punkten traegt.

### 8.4 Messung und Verdikt (vorab, par.6)

Drei Arme gegen denselben Traeger ohne Gelaender (`v23-b01_brierbest`, spaeter
das beste v24-Netz): **S** (nur Suche, `C_HULL` 0,1 und 0,2), **T** (nur
Tiling, `W_TILE` 0,5 und 1,0), **S+T** (0,1 mit 1,0). Je Arm:

1. **Primaer:** volle Spalten je Partie und Seite am argmax-Instrument
   @400, 200 Partien, Seed 20260931, gepaart gegen die Kontrolle (Block-SE,
   Bezug b01 0,5150). Das ist Tor 2.
2. **Staerke:** gepaarte Arena, dasselbe Netz mit gegen ohne Gelaender
   (`paired_arena_env_ab --env-name MOSAIC_ENVELOPE_SEARCH_C ...`), 2 x 80,
   Blockgroesse 5, `--log-games`, n >= 150 Paare oder Replikation. Das ist
   der Tausch-Waechter aus der Suchtiefe (mehr Spalten, weniger Siege).
3. **Mechanismus:** kosten-gewichtete Huellen-Abdeckung aus den Logs
   (berichtigte Sonde). Steigen Spalten ohne Huelle, wirkt etwas anderes.
4. Sechs Standard-Kennzahlen, `laufzeit`-Block, Paritaets-Gate vorab: alle
   Knoepfe 0 muessen Golden-Selbsttest und Anker-Invarianz bitgleich lassen.

| Befund | Verdikt |
| --- | --- |
| Spalten signifikant ueber Kontrolle UND Siege nicht signifikant darunter, Huelle steigt | K3 traegt; Kandidat fuer das v24-Erzeugungsrezept (Generator baut spaltenreicher) UND fuer den Spielbetrieb, getrennt zu entscheiden |
| Spalten steigen, Siege fallen signifikant | Tausch, wie bei der Suchtiefe; registrieren, nicht uebernehmen; Profil-Frage (schnelleres Abklingen) als Folgearm |
| Spalten unbewegt | par.7: die geometrische Umgehung traegt den fruehen Engpass nicht, es bleibt die Betrags-Schiene (K1) |
| S traegt, T nicht (oder umgekehrt) | der tragende Baustein geht allein weiter; der andere wird geschlossen |

Kosten: Bau rund 3 bis 4 h (Modul `envelope.rs`, zwei Knoepfe, Profil,
Tests, Wheel, Anker); je Arm rund 25 min argmax plus 30 min Arena;
fuenf Arme rund 5 h CPU.

### 8.5 Offen vor dem ersten Handgriff (Nutzer-Entscheid)

1. ~~**Gewichte**~~ **ENTSCHIEDEN (Nutzer 2026-09-03): `C_HULL` 0,1 / 0,2 und
   `W_TILE` 0,5 / 1,0 bleiben.**
2. ~~**Profil** bestaetigen~~ **ENTSCHIEDEN (Nutzer 2026-09-03): "ich wuerd
   das profil abhaengig machen vom value head."** Also keine Hand-
   Stuetzstellen, sondern eine Regel, die aus der gemessenen
   Verlaesslichkeit des Value-Kopfs je Runde folgt:

   ```
   rho(r)  = Spearman(Value-Kopf, tatsaechliche Endmarge) in Runde r,
             Spieler am Zug, auf frozen_v3 (360 Zustaende je Runde)
   w_e(r)  = (rho(5) - rho(r)) / (rho(5) - rho(1))      # R1 = 1, R5 = 0
   ```

   Gemessen am Traeger `v23-b01_brierbest`
   (`evaluations/artifacts/value_head_reliability_by_round.json`, kein
   Orakel, Bezug ist der echte Ausgang der gespielten Partie):

   | Runde | rho (Value vs Endmarge) | w_e |
   | --- | --- | --- |
   | 1 | 0,143 | **1,00** |
   | 2 | 0,201 | **0,92** |
   | 3 | 0,390 | **0,67** |
   | 4 | 0,641 | **0,33** |
   | 5 | 0,881 | **0** (Auflage par.4.1) |

   Der Kopf traegt frueh fast nichts (0,14 in Runde 1), ab Runde 4 viel
   (0,64) und in Runde 5 fast alles (0,88); das Gelaender tritt genau
   gegenlaeufig zurueck. b05 hat dieselbe Kurve (0,17 / 0,17 / 0,37 / 0,65 /
   0,84), die Form ist also eine Eigenschaft der Linie, nicht eines
   Checkpoints. **Regel:** das Profil wird JE TRAEGER aus dieser Messung neu
   berechnet (ein Lauf, unter einer Minute), steht als fuenf Zahlen in
   `MOSAIC_ENVELOPE_PROFILE` und damit im Manifest; ein Hand-Profil ist kein
   Default mehr. **Vorbehalt, registriert:** die niedrige Korrelation in
   Runde 1-2 misst teils echte Spielunsicherheit, nicht nur Kopfschwaeche;
   fuer den Zweck des Gelaenders (dort fuehren, wo der Kopf nicht traegt) ist
   das dieselbe Sache.

   Damit ist K3 vollstaendig baureif; kein Punkt dieses Absatzes ist mehr
   offen.

## par.8.7 K3-P: das Potential auf dem PROJIZIERTEN Brett (Nutzer 2026-09-03, 21:00: "die Huelle wird kommen ... hast du noch nicht den richtigen Hebel gefunden")

**Warum (e) nichts bewegt hat (strukturell, am Code geprueft) -- und was
das NICHT heisst:** Das Drafting legt fest, was dem Tiling zur Verfuegung
steht (Nutzer 2026-09-03); dort wird die Huelle entschieden. `H(brett)` in
par.8.1 liest aber nur die BELEGTEN Zellen des Kuppelrasters
(`envelope::occupancy`, `DomeSpace::is_filled`). Zellen werden nur in der Tiling-Phase gefuellt
(`DomeGrid::place_tile`, aufgerufen aus dem Tiling); waehrend des Draftings
wandern Steine in die MUSTERREIHEN, das Raster bleibt gleich. Ein Suchbaum
ueber Draft-Zuege sieht also an allen Blaettern dasselbe `H0 - H1` (bis auf
Blaetter jenseits des Rundenendes), das Potential ist im Baum konstant und
die Selektion sieht nichts davon -- gemessen in par.9: S 0,1 in allen 160
Partien mit demselben Sieger wie die Kontrolle. Das ist kein Nullbefund der
Huelle, sondern der falsche Hebel (dieselbe Lehre wie B1 bei den langen
Reihen: Initiierung erzwingbar, Vollendung nicht -- hier: das Raster ist
das Ergebnis, die Musterreihen sind die Entscheidung).

**Der Hebel:** dieselbe Groesse auf dem projizierten Brett. Musterreihe `r`
mit Farbe `c` und `k` von `r + 1` Steinen landet beim Tiling in Rasterzeile
`r`, in einer Zelle, die `c` annimmt (`DomeSpace::accepts`: Normal mit
`required_color == c` oder Wild, leer, nicht gesperrt). Projektion:

```
occ_proj(r, c') = 1                             fuer belegte Zellen
                = (k / (r + 1)) / n             fuer jede der n annehmenden Zellen der Reihe r
                                                (Musterreihe r nicht leer, Farbe c, n >= 1)
H_proj          = H nach par.8.1 ueber occ_proj (gebrochene Belegung: Abweichung
                  Summe |Huelle - occ|, Anteile Summe occ * (r + 1) / 56)
```

Ein Draft-Zug, der eine Reihe innerhalb der Huelle beginnt oder fuellt,
hebt `H_proj` sofort um `(k/(r+1)) * (r+1)/56 = k/56` je Stein (bei n = 1);
ausserhalb senkt er es. Das Potential aendert sich also mit JEDEM Draft-Zug,
und die Differenz zur Wurzel ist genau der Beitrag des Zugs zur Huelle.

**Bau:** `envelope::projected_occupancy`/`envelope_score_projected`, Schalter
`MOSAIC_ENVELOPE_PROJECTED=1` (prozessweit, OnceLock; unkritisch fuer den
Spiegelmatch, weil der Term je Seite ueber `envelope_search_c` aus der
SearchConfig gegated ist -- die Kontrollseite mit `c = 0` sieht ihn nie),
der Such-Term (e) rechnet dann `H_proj` statt `H`. Der Tiling-Term (d)
bleibt auf dem Raster (dort ist die Projektion ohnehin realisiert).
Default 0 = Bestand (byte-identisch), Paritaets-Gate wie par.8.4.

**Arme (vorab):** `C_HULL` **0,2 / 0,5 / 1,0** mit `MOSAIC_ENVELOPE_PROJECTED=1`,
Profil unveraendert. Groessenordnung: ein Stein bewegt `H_proj` um 1/56 =
0,018, eine ganze Reihe 5 um 0,09; bei `C = 0,5` ergibt eine Reihe innerhalb
gegen ausserhalb der Huelle rund 0,09 Blattwert -- die Groesse einer
Spalte im K1-Term. Instrumente und Verdikte wie par.8.4; primaer das
argmax-Spaltenprofil (b01 0,515), dazu Huellen-Deckung H und Runden-1/2-
Stabilitaet (Nutzer-Ziel: "die ersten Runden stabiler") als H am Ende von
Runde 2 aus den Arena-Logs.

## par.8.8 K3-B: die Huelle als Vorzugsschicht, inklusive Kuppelplatten (Nutzer 2026-09-03, 21:15: "Werden die Kuppelplatten entsprechend gelegt, um die Huelle zu unterstuetzen?")

**Antwort auf die Frage: bisher NEIN.** K3 (par.8.2/8.3) und K3-P (par.8.7)
lassen die Kuppelplatten-Wahl unberuehrt; sie wirkt nur mittelbar (eine
Platte in der Huelle schafft annehmende Zielzellen, die H_proj heben). Die
Maschinerie fuer eine direkte Lenkung gibt es aber seit dem Plattenbauer
(`plate_builder.rs`, Nutzer-Vorgabe 2026-08-24: "die notwendigen/
vorteilhaften kuppelplatten sollten dann ebenfalls dementsprechend gelegt
werden"): `dome_preference_for_cells_weighted` bewertet Slot und Rotation
einer Platte danach, welche ihrer vier Zellen in der Zielmenge liegen, wie
die Zielkarte sie gewichtet und ob die geforderte Farbe zur Farbe der
zugehoerigen Musterreihe passt (`column_build::cell_value`, Jackpot bei
Uebereinstimmung). Dasselbe fuer Draft (`preference_move_for_cells_weighted`)
und Tiling (`tiling_preference_for_cells_weighted`).

**Bau: `MOSAIC_PLATTENBAU=8` = Huellen-Bauer.** Zielmenge = die 21 Zellen der
bestpassenden Dreiecks-Huelle (Orientierung per Kostenvergleich der beiden
Kandidaten wie bei jedem Bauer, `target_index_generic`, Seed-Streuung bei
Gleichstand), Zielkarte = Zellenkosten `r + 1` (par.8.1: Zeile 5 zaehlt
sechsfach). Alle drei Vorzuege ueber die generische Zellen-Mechanik, kein
neuer Code in den Bewertungen. Wie jeder Bauer ist das eine
UEBERSTEUERUNG des Netzzugs, wo der Bauer einen Vorschlag hat (Runde 1-4),
kein Blattwert-Term -- das ist bewusst die Bauform des hv2-Lehrers, dessen
Huelle 0,68 Deckung erreicht (Lehrer-Prereg par.3b.14).

**Messung (vorab):** prozessweiter Knopf, also NICHT Netz-gegen-Netz im
selben Prozess (Spiegel). Instrumente: (1) argmax-Profil @400, 200 Partien,
Seed 20260931 (b01 0,515 volle Spalten, H am Ende rund 0,49 in der Arena):
volle Spalten, Huellen-Deckung H am Ende und **nach Runde 2** (Nutzer-Ziel:
stabile fruehe Runden), Punkte; (2) Staerke gegen `Heuristik_hv1_anchor`@150
per `net_arena_match` (die Heuristik-Seite kennt den Bauer nicht) mit und
ohne Bauer, gleiche Seeds, 2 x 80, Blockgroesse 5; (3) als Generator-Frage:
liefert der Bauer ein Korpus, das dem Netz die Huelle beibringt -- das ist
die Frage von v24 (Arm b02/b03 der v24-Prereg), nicht dieser Messung.
Verdikt wie par.8.4; zusaetzlich: steigt H nach Runde 2 signifikant ohne
Punktverlust, ist der Bauer der Kandidat fuer die v24-Erzeugung
("stabilere erste Runden"), auch wenn die Spalten unbewegt bleiben.

Reihenfolge: K3-P (par.8.7) und K3-B (par.8.8) werden nach der Nachtkette
gebaut (Wheel-Wechsel waehrend laufender Laeufe ist nicht moeglich) und in
EINEM Bau mit Paritaets-Gate abgenommen; dann Messung beider.

## par.9 GEMESSEN (2026-09-03): K3 in der Bauform par.8.2/8.3 bewegt nichts -- falscher Hebel, nicht falsches Ziel

**Aufbau:** wie par.8.4, am `v23-b01_brierbest` gegen dasselbe Netz mit Spec
"alle Knoepfe 0" (`k1_off.spec.json`), Brett-Tausch per zweitem Lauf, Seed
20261002, 6 Arme x 2 x 80, Blockgroesse 5, `MOSAIC_STACK_DRAW_RESEARCH=1`,
Profil = b01-Kurve (par.8.5). Artefakte `paired_arena_env_k3_b01_{first,second}_s02.json`
(5.523 + rund 5.500 s exklusiv), `k3_b01_swap_eval_s02.json`,
`columns_k3_b01_{first,second}_s02.json`, `tor2a_k3{s01,s02,t05,t10,st}_v23b01.json`
(je rund 1.510 s). Abbruch-Vorfall der zweiten Richtung (Spec-Datei
waehrend des Laufs geaendert): Chronik 17:32, Neustart identisch.

| Arm | Siege Knopf : Basislinie (160 Paare) | diskordant | Margin (Block-SE) | Spalten Arena, Knopf minus Kontrolle (Block-SE) | H Arena (SE) | argmax volle Spalten (b01 0,515) |
| --- | --- | --- | --- | --- | --- | --- |
| S 0,1 | 80 : 80 | **0 / 0** | -0,07 (0,32) | +0,019 (0,019) | +0,005 (0,003) | 0,510 |
| S 0,2 | 78 : 82 | 0 / 2 | -0,29 (0,43) | +0,019 (0,014) | +0,010 (0,003) | 0,525 |
| T 0,5 | 78 : 82 | 5 / 7 | -0,38 (0,85) | -0,031 (0,029) | -0,002 (0,008) | 0,517 |
| T 1,0 | 81 : 79 | 8 / 7 | -0,32 (0,98) | -0,019 (0,032) | 0,000 (0,010) | 0,512 |
| S+T | 81 : 79 | 8 / 7 | -0,67 (1,17) | -0,019 (0,032) | +0,003 (0,011) | 0,505 |

**Verdikt (par.8.4, Zeile 3): Spalten unbewegt, Siege unbewegt, Huelle
unbewegt.** Der Such-Eingriff (e) aendert bei C_HULL 0,1 in KEINER der 160
Partien den Sieger und bei 0,2 in zweien; der Grund ist strukturell (par.8.7):
das Raster fuellt sich nur im Tiling, im Draft-Suchbaum ist H konstant, das
Potential faellt in der Differenz zur Wurzel weg. **Berichtigung (Nutzer
2026-09-03, 21:40): daraus folgt NICHT, dass die Huelle im Drafting
wirkungslos waere -- das Gegenteil gilt: im Drafting wird festgelegt, was
dem Tiling zur Verfuegung steht (welche Farbe in welcher Musterreihe, also
welche Rasterzelle ueberhaupt erreichbar wird). Wirkungslos war der
MESSFUEHLER, der nur das Raster las und die Draft-Entscheidung deshalb nicht
sah. Der Hebel gehoert ins Drafting: par.8.7 projiziert die Musterreihen in
H, par.8.8 setzt den Draft-Vorzug direkt auf die Huellenzellen.** Der Tiling-Eingriff (d)
kippt 12-15 von 160 Partien ohne Richtung, weil er nur unter Fast-
Gleichstaenden der Sofortpunkte entscheidet. **Das ist KEIN Verdikt ueber die
Huelle** (Nutzer 2026-09-03: "die Huelle wird kommen ... noch nicht den
richtigen Hebel gefunden"), sondern ueber diese zwei Hebel; die Fortsetzung
sind par.8.7 (Potential auf dem projizierten Brett) und par.8.8 (Huellen-
Bauer mit Kuppel-Vorzug). par.7 ("geometrische Umgehung traegt den fruehen
Engpass nicht") bleibt damit OFFEN, nicht bestaetigt.

### 8.7a ERSTE ZAHLEN K3-P (2026-09-03, 23:25; argmax @400, 200 Partien, Seed 20260931; Staerke folgt)

| Arm | volle Spalten (b01 0,515) | Punkte | Huelle H_end kosten-gew. | Halbzeit H | aussen je Seite | neu in Huelle R1 / R2 | stabil ab R1 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Kontrolle (K3 S 0,1 = b01-identisch) | 0,510 | 46,3 | 0,659 | 0,389 | 2,92 | 0,978 / 0,905 | 0,92 |
| K3-P C 0,2 | 0,455 | 46,3 | 0,665 | 0,413 | 2,65 | 0,991 / 0,936 | 0,94 |
| K3-P C 0,5 | 0,480 | 47,7 | 0,687 | 0,432 | 2,38 | 0,987 / 0,965 | 0,94 |
| **K3-P C 1,0** | **0,555** | **47,7** | **0,703** | **0,444** | **2,15** | 0,999 / 0,984 | 0,95 |
| Huellen-Bauer (par.8.8) | 0,275 | 40,4 | 0,677 | 0,398 | 2,27 | 0,940 / 0,873 | 0,54 |

Artefakte `tor2a_k3p{02,05,10}_v23b01.json`, `tor2a_k3b_v23b01.json`,
`triangle_hull_coverage_tor2a-*.json`. Lesart vorlaeufig: das projizierte
Potential bewegt die Huelle monoton mit C (Ende +0,044, Halbzeit +0,055,
Runde-2-Neusteine in der Huelle 0,905 -> 0,984) und kostet weder Spalten noch
Punkte; das ist der erste Hebel dieser Prereg, der in die gewuenschte
Richtung wirkt. Der Huellen-Bauer (8.8) als Uebersteuerung hebt die Huelle
ebenfalls, zerstoert aber Spalten, Punkte und Staerke (gegen hv1@150 von
131:29 auf 68:92) -- als Ersatz des Netzzugs zu grob; die Kuppelplatten-
Lenkung gehoert als Bewertung in die Suche (siehe Erreichbarkeit, 8.9).
Verdikt nach der K3-P-Arena (Kette B Schritt 8).

## par.8.9 K3-R: Erreichbarkeit als dritte Projektion (Nutzer 2026-09-03, 23:30: "und macht Erreichbarkeit nicht ebenfalls Sinn?")

**Ja, und sie ist die Groesse, die das Drafting wirklich entscheidet.** Drei
Projektionen desselben H stehen nebeneinander:

| Projektion | liest | misst | Stand |
| --- | --- | --- | --- |
| Raster (par.8.1/8.2) | belegte Zellen | was schon liegt | im Draft-Suchbaum konstant, wirkungslos (par.9) |
| Musterreihen (par.8.7, K3-P) | belegte + anteilig gebundene Zellen | was das gesammelte Material werden wird | bewegt die Huelle monoton (8.7a) |
| Ownership-Kopf (K3-O, geplant) | 36 gelernte Feldwahrscheinlichkeiten | was das Netz bei seinem Spiel legen WIRD (Eintreten) | Kopf kennt die Huelle ab Runde 1 (par.5c, AUC 0,90) |
| **Erreichbarkeit (K3-R)** | belegte + gebundene + noch VOLLENDBARE Zellen | was dem Tiling noch offensteht | berechnetes Praedikat vorhanden (`column_build::cell_is_completable`, `plate_builder::achievable_column_fill`, "Erreichbarkeit als Mass statt als Tor") |

**Bekannte Befunde zur Erreichbarkeit als Ziel:** `reachability_target`
(ENTSCHIEDEN 2026-08-20): der Ownership-Kopf mit Vollendbarkeits-Ziel statt
Endbrett trug nicht (k1 +0,23, Block-t 1,11). `v23_reachability_recheck`
(ENTSCHIEDEN 2026-09-01): der v23-Kopf kartiert 14,6 Prozent der laut
Praedikat vollendbaren Zellen tot, und nur 7 Prozent davon werden doch
gefuellt -- der Kopf ist strenger als das Praedikat und hat recht. Also: als
TRAININGSZIEL war Erreichbarkeit kein Gewinn; als POTENTIAL im Blattwert ist
sie ungemessen, und dort sitzt der Unterschied zum Eintreten: ein Potential
auf "Eintreten" belohnt, was das Netz ohnehin tut; ein Potential auf
"Erreichbarkeit" belohnt, die Huelle OFFEN zu halten -- keine Farbe in
Zeile r zu binden, die dort keine Huellenzelle bedient, und Kuppelplatten so
zu legen, dass Huellenzellen die noch verfuegbaren Farben annehmen. **Das ist
die Bewertungs-Form der Kuppelplatten-Lenkung** (par.8.8 hat sie als
Uebersteuerung versucht und die Staerke zerstoert).

**Bau (vorab):** `occ_reach(r, c)` = 1 belegt; `k/(r+1)/n` gebunden (wie
8.7); fuer leere Huellenzellen ohne gebundene Reihe `w_r`, wenn
`cell_is_completable(player, r, c, verbleibend)` (Kuppelplatte liegt, Farbe
noch im Vorrat, Musterreihe frei oder farbgleich), sonst 0; Zellen ausserhalb
der Huelle nur belegt/gebunden (Erreichbarkeit ausserhalb ist kein Verlust).
`w_r` = 0,25 (eine offene Option zaehlt ein Viertel eines Steins; **ENTSCHIEDEN,
Nutzer 2026-09-03, 23:40: "passt"**; Knopf `MOSAIC_ENVELOPE_REACH_W`). Orientierung:
je Huelle eigene Belegung, H mit fester Orientierung, Maximum der beiden
(die beste noch offene Huelle). GEBAUT 2026-09-03 (`envelope_score_reach`,
`envelope_score_ownership`, `search_shift_state`, Modus 0..3), Bau-Abnahme
und Messung nach Kette B. Schalter `MOSAIC_ENVELOPE_PROJECTED=2`, Arme C 0,5 / 1,0.
Instrumente wie 8.7a plus "tote Huelle Runde 3/4" aus der Sonde
(`tote_huelle_r4_gewichtet_mittel`: heute 0,013).

**K3-O** (Ownership-Projektion, `MOSAIC_ENVELOPE_PROJECTED=3`): `occ_own` =
sigmoid der 36 Ego-Logits, dieselbe H-Rechnung; misst, ob das Netz seine
eigene Vorhersage in die Huelle lenken kann. Beide nach der K3-P-Arena.

### 8.6a GEMESSEN (2026-09-04, 07:00): der Value-Anteil im Tiling bewegt nichts

Aufbau wie 8.4 am `v23-b01_brierbest` gegen Spec aus, Seed 20261005, Arme V
0,5 / V 1,0 / T+V (W_TILE 1,0 + W_VAL 1,0), 2 x 80, Blockgroesse 5; argmax
@400 Seed 20260931. Artefakte `paired_arena_env_k3v_b01_{first,second}_s05.json`,
`k3v_b01_swap_eval_s05.json`, `columns_k3v_b01_*_s05.json`,
`tor2a_k3v{05,10}_v23b01.json`, `tor2a_k3tv_v23b01.json`.

| Arm | Siege Knopf : Basislinie | diskordant, p | Margin (Block-SE) | Spalten Arena (SE) | H Arena (SE) | argmax Spalten (b01 0,515) | Punkte argmax |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V 0,5 | 82 : 78 | 6 / 4, 0,75 | -0,42 (0,56) | -0,019 (0,014) | +0,001 (0,007) | 0,4925 | 46,5 |
| V 1,0 | 84 : 76 | 8 / 4, 0,39 | +0,19 (0,66) | -0,006 (0,017) | -0,001 (0,007) | 0,485 | 46,6 |
| T+V | 80 : 80 | 9 / 9, 1,00 | -0,52 (0,76) | 0,000 (0,024) | +0,021 (0,010) | 0,4975 | 47,0 |

**Verdikt:** Nullbefund in allen Groessen; der Term kippt 10-18 von 160
Partien ohne Richtung. Die Vorpruefung (Spreizung 7-10 Punkte) hat gezeigt,
dass die Marge die Kandidaten UNTERSCHEIDET -- die Wahl nach ihr fuehrt aber
zu keinem anderen Ergebnis als die Sofortpunkte. Im Tiling ist zu wenig zu
entscheiden (par.3f: Fast-Gleichstaende), und der Entscheid liegt im Draft.
8.6 bleibt gebaut (Default 0) und geht nicht ins Rezept.

### 8.6b WIEDERHOLUNG REGISTRIERT (2026-09-14, VOR dem Lauf): dieselbe Frage am heutigen Netz und an der heutigen Basislinie

**Anlass, und er ist ein Fehler von mir.** Der Nutzer fragte, ob der Value-Anteil
im Tiling "mit abfallendem Profil" drin sei, und beauftragte danach den A/B:
*"takte den A/B term in die kette von heute ein. dann haben wir eine gute
ausgangsbasis."* Diesem Auftrag lag meine Auskunft zugrunde, der Term sei
**ungemessen**. Das war falsch: 8.6a steht seit dem 2026-09-04 direkt darueber.
Die Fehlauskunft entstand, weil eine ergebnislose Suche als Abwesenheitsbeleg
behandelt wurde (Einzelheiten und die Korrektur der zweiten betroffenen Stelle:
`PREREG_round_transition_search_sampling.md` par.7). Der Nutzer hat den
Wiederholungslauf nach der Richtigstellung ausdruecklich bestaetigt: *"bleiben
drin. die maschine braucht eh was zum laufen."*

**Die Sachfrage, am Code geprueft** (envelope.rs:1398-1400): der Value-Anteil
hat KEIN eigenes abfallendes Profil, sondern haengt am KOMPLEMENT der Huelle.

    points + w_tile * w_e * cost_delta + w_val * (1 - w_e) * margin

Mit dem Champion-Profil [1,0 0,92 0,67 0,33 0,0] steigt sein Gewicht ueber die
Runden 0 -> 0,08 -> 0,33 -> 0,67 -> 1,0, waehrend die Huelle abfaellt: frueh
zaehlt, was geometrisch erreichbar bleibt, spaet die konkrete Endmarge.
Eingeschaltet wird er allein durch `w_val`, denn `is_off()` ist
`w_tile == 0 UND w_val == 0` (envelope.rs:1420-1421, Test :1850).

**Was die Wiederholung sachlich traegt** -- zwei geaenderte Voraussetzungen,
kein Zweifel am Handwerk von 8.6a:

1. **Anderes Netz.** 8.6a lief am `v23-b01_brierbest`. Der Term fragt den
   Value-Kopf nach einer MARGE; seither ist der Value-Kopf durch die
   Phase-0-Diagnose gegangen (Tau +0,338, Orakel-Rangfolge relativ geheilt,
   Betrag weiter gedaempft). Ein Term, der auf Margen-Unterschiede zwischen
   Fast-Gleichstaenden angewiesen ist, haengt genau an dieser Groesse.
2. **Andere Basislinie.** 8.6a mass gegen eine Spec mit `envelope_search_c` 0,0,
   `envelope_hull_form` 1, `envelope_projection_mode` 0, `special_row6_w` 0,0.
   Die heutige Champion-Spec hat alle vier anders (1,0 / 2 / 1 / 1,0). Die
   Huelle unter dem Term ist eine andere, und `w_e` ist der Faktor, der den
   Value-Anteil gewichtet.

**Was dagegen spricht, und es ist das Staerkere:** die Begruendung des
Nullbefunds war strukturell, nicht netzabhaengig -- *"Im Tiling ist zu wenig zu
entscheiden (par.3f: Fast-Gleichstaende), und der Entscheid liegt im Draft."*
Das gilt unveraendert. Der Lauf ist deshalb als AUFRAEUM-Lauf gefahren, nicht
als Hoffnung, und er belegt eine Maschine, die sonst leer stuende.

**LESART VORAB, bindend:** ein zweiter Nullbefund SCHLIESST den Term. Dann steht
8.6 nicht mehr als Vorschlag im Baum, sondern als entschieden (gebaut,
Default 0, zweimal gemessen, an zwei Netzen und zwei Basislinien). Traegt eine
der beiden Dosen gepaart ueber der Aufloesung, ist das ein Befund ueber den
GEHEILTEN Value-Kopf und gehoert zu den v30-Rezept-Knoepfen.

**AUFBAU** (tools/night_v29_envelope_value_ab.sh, Anschluss an die Nachtkette
vom 2026-09-14): Modell beidseitig `alphazero_v28-b02_brierbest`, Specs
`env_val_{off,05,10}.spec.json` aus der Champion-Spec abgeleitet, beim Bau
geprueft auf genau ein Feld Unterschied (13 Felder je Datei). Zwei Arme a 80
Paare, Seeds 20261098 und 20261099, Blockgroesse 5, --log-games, SPRT weit
(alpha = beta = 0,001), a-Seite traegt den Knopf. Standard-Kennzahlen je Lauf.

**KOSTEN, vorab benannt:** bei `w_val != 0` ruft der Tiling-Solver je Kandidat
den `margin_evaluator` (tiling_solver.rs:1648), bei `w_val == 0` nicht. Die Arme
sind also teurer als die Basislinie; `laufzeit.s_je_partie` aus beiden
Artefakten gehoert in die Auswertung. Ein Kostentor ist NICHT gesetzt: der Term
steht nicht zur Rezept-Aufnahme an, solange er nicht traegt.

### 8.6c ERGEBNIS DER WIEDERHOLUNG (2026-09-15): zweiter Nullbefund, der Term ist GESCHLOSSEN

Aufbau wie in 8.6b registriert: `alphazero_v28-b02_brierbest` beidseitig @400 c_puct 1,5,
Specs aus der Champion-Spec abgeleitet mit genau einem Feld Unterschied, je 80 Paare,
Blockgroesse 5, SPRT weit (alpha = beta = 0,001), **kein Frueh-Stopp, beide Laeufe bis zum
Deckel**. a = Knopf, b = aus.

| Groesse | V 0,5 (Seed 20261098) | V 1,0 (Seed 20261099) |
| --- | --- | --- |
| Siege | **80 : 80** | **81 : 79** |
| McNemar p | **1,000** | **1,000** |
| gepaarte Differenz | +0,000 [-0,171, +0,171] | +0,025 [-0,123, +0,173] |
| Sweeps a / b, Splits | 6 / 6, 68 | 5 / 4, 71 |
| eigene Punkte | 51,075 / 51,275 (-0,200) | 53,837 / 54,076 (-0,239) |
| Marge | -0,200 | -0,239 |
| volle Spalten (n = 160 / 159 je Seite) | +0,050 (SE 0,061/0,060) | **-0,063** (SE 0,062/0,063) |
| Spalten >= 4 | -0,006 | +0,050 |
| Reihen voll | 0,000 | -0,006 |
| Strafleiste | +0,350 | +0,013 |
| Spezialfelder | +0,013 | -0,006 |
| Laufzeit je Partie | 12,548 s (+2,1 Prozent) | 12,725 s (+3,6 Prozent) |

**Keine Groesse ist ueber der Aufloesung, und die vollen Spalten haben in den beiden Dosen
ENTGEGENGESETZTE Vorzeichen** (+0,050 bei 0,5, -0,063 bei 1,0). Das ist Rauschen, nicht eine
Wirkung, die mit der Dosis waechst -- der Gegenbeweis zur Struktur, die K4 im selben Zeitraum
gezeigt hat (dort skalierte der Schaden sauber mit der Dosis, par.7c/7d in
`PREREG_round_estimate_leaf_term.md`).

**VERDIKT nach der vorab registrierten Lesart aus 8.6b: der Term ist GESCHLOSSEN.** Er ist
gebaut, steht auf Default 0 und ist jetzt zweimal gemessen -- 2026-09-04 am `v23-b01` gegen eine
Spec mit `envelope_search_c` 0,0 / Huellenform 1 / Projektion 0 (par.8.6a), und 2026-09-15 am
`v28-b02` gegen die heutige Champion-Spec (1,0 / 2 / 1 / row6 1,0). Zwei Netze, zwei
Basislinien, vier Arme, kein Signal. 8.6 ist kein offener Vorschlag mehr.

**Und die Kosten belegen die Begruendung von 8.6a.** Der Term ruft bei `w_val != 0` je
Tiling-Kandidat den `margin_evaluator`, also das Netz (tiling_solver.rs:1648). Trotzdem kostet
er nur +2,1 und +3,6 Prozent Wanduhr gegenueber der Basislinie ohne Term (12,286 s je Partie,
`k4_kosten_ohne_s20261093`). Dazu spielen die Seiten fast identisch: 5 bis 6 Sweeps je Seite
gegen rund 70 Splits. **Beides sagt dasselbe: es gibt im Tiling kaum Kandidaten mit echter
Wahl** -- genau das, was 8.6a als Ursache benannt hat (*"Im Tiling ist zu wenig zu entscheiden
(par.3f: Fast-Gleichstaende), und der Entscheid liegt im Draft"*). (Die Kostenzahl ist ein
HINWEIS, kein Beleg: die thread-lokale Memoisierung des Loesers kann Aufrufe verbilligen.)

**Was das fuer die Rundenprofil-Frage bedeutet, die diesen Lauf ausgeloest hat:** die Antwort
auf *"ist der Value-Kopf mit abfallendem Profil drin?"* bleibt die aus 8.6b -- er haengt am
KOMPLEMENT der Huelle, steigt also ueber die Runden, waehrend die Huelle faellt. Diese Bauform
ist damit zweimal gemessen und traegt nicht. Sie ist NICHT zu verwechseln mit dem offenen
Vorschlag bei K4, dem gerade ein Rundenprofil FEHLT (par.7d dort): dort waere das Profil eine
Daempfung fuer einen Term, der zu stark wirkt -- hier ist der Term zu schwach, um ueberhaupt
gemessen zu werden.

### 8.7b K3-P ARENA (2026-09-04, 04:12-07:00; Seed 20261007, 3 Arme x 2 x 80, Blockgroesse 5, gegen Spec aus)

| Arm | Siege Knopf : Basislinie (160 Paare) | diskordant, McNemar p | Block-Diff Siege (SE, t) | Punkte Knopf (Kontrolle 48,3) | Margin (Block-SE) | Spalten Arena, Knopf minus Kontrolle (SE) | H Arena (SE) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C 0,2 | 88 : 72 | 36 / 28, 0,38 | +0,050 (0,047; 1,07) | 48,6 | +1,51 (1,97) | +0,062 (0,068) | +0,002 (0,019) |
| C 0,5 | 92 : 68 | 44 / 32, 0,21 | +0,075 (0,054; 1,40) | 51,6 | +3,35 (2,33) | +0,111 (0,066) | **+0,077 (0,022)** |
| C 1,0 | 95 : 65 | 45 / 30, 0,11 | +0,094 (0,057; 1,65) | 50,1 | +3,23 (2,04) | +0,102 (0,060) | **+0,102 (0,017)** |

Artefakte `paired_arena_env_k3p_b01_{first,second}_s07.json`,
`k3p_b01_swap_eval_s07.json`, `columns_k3p_b01_{first,second}_s07.json`.

**Lesart (vorlaeufig, gegen 8.4):** alle drei Groessen zeigen in dieselbe
Richtung und wachsen mit C: Siege +8 / +12 / +15 von 160 (einzeln nicht
signifikant, monoton), Margin +1,5 / +3,4 / +3,2, Spalten in der Arena
+0,06 / +0,11 / +0,10 (t 0,9-1,7), Huelle in der Arena +0,08 / +0,10 bei
C 0,5 / 1,0 (t 3,5 und 6,2) -- zusammen mit 8.7a (argmax: Huelle +0,044,
Spalten 0,555, Punkte +0,9 bei C 1,0). Das ist der erste Hebel dieser Prereg,
bei dem Huelle, Spalten, Punkte und Siege gemeinsam steigen. Fuer Zeile 1
der Tabelle fehlt die Signifikanz bei den Siegen: naechster Schritt
Replikation C 1,0 mit eigenem Seed und ein Arm C 2,0 (Monotonie ausreizen),
dazu K3-R/K3-O (Kette C). Kein Tausch: nichts faellt.

### 8.9a GEMESSEN (2026-09-04, 07:05-11:38, Kette C): Erreichbarkeit und Ownership heben die Huelle, kosten aber Spalten oder Punkte -- K3-P bleibt der beste Hebel

Wheel mit K3-R/K3-O (518 Tests gruen), Anker-Drift GRUEN
(`anchor_drift_20260904_k3ro.json`), Netz-Pfad-Paritaet REPRODUZIERT
(`k3ro_net_path_parity_repro.json`). argmax @400, 200 Partien, Seed 20260931
(je rund 1.600 s); Arena Seed 20261008, 4 Arme x 2 x 80 gegen Spec aus
(`paired_arena_env_k3ro_b01_{first,second}_s08.json`, `k3ro_b01_swap_eval_s08.json`,
`columns_k3ro_b01_*_s08.json`); Huellen-Sonden `triangle_hull_coverage_tor2a-k3{r,o}{05,10}-v23b01.json`.

| Arm | Spalten argmax (b01 0,515) | Punkte argmax (46,5) | H_end (0,659) | Halbzeit H (0,389) | aussen (2,92) | Siege (160 Paare) | Margin (SE) | Spalten Arena (SE) | H Arena (SE) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| K3-R C 0,5 (w_r 0,25) | 0,492 | 45,5 | 0,674 | 0,416 | 2,48 | 82 : 78 | -0,01 (1,70) | -0,108 (0,107) | +0,038 (0,022) |
| K3-R C 1,0 | **0,393** | 45,0 | 0,683 | 0,434 | 2,19 | 91 : 69 (p 0,25) | +0,02 (2,05) | **-0,138 (0,092)** | +0,072 (0,020) |
| K3-O C 0,5 | 0,475 | **43,9** | 0,660 | 0,400 | 2,68 | 86 : 74 | +1,91 (2,31) | -0,042 (0,094) | +0,022 (0,023) |
| K3-O C 1,0 | 0,470 | **43,9** | 0,665 | 0,413 | 2,56 | 87 : 73 | +1,54 (2,61) | +0,041 (0,104) | +0,037 (0,020) |
| zum Vergleich K3-P C 1,0 (8.7a/b) | **0,555** | **47,7** | **0,703** | **0,444** | **2,15** | 95 : 65 (p 0,11) | +3,23 (2,04) | +0,102 (0,060) | +0,102 (0,017) |

**Lesart:** Die Erreichbarkeits-Projektion hebt die Huelle (Arena +0,07 bei
C 1,0, t 3,6) und die Siege leicht (91:69), kauft das aber mit Spalten
(argmax 0,393, Arena -0,14): das Potential belohnt OFFENE Huellenzellen und
haelt damit Optionen offen, statt sie zu einer Spalte zu verdichten -- das
Gegenteil dessen, was der Engpass "Vollendung" braucht. Die Ownership-
Projektion bewegt die Huelle kaum (+0,001 bis +0,006 am Ende) und kostet
Punkte (43,9): sie belohnt, was das Netz ohnehin erwartet (Eintreten), und
das ist wenig. **K3-P (gebundenes Material projiziert) bleibt der einzige
Hebel, bei dem Huelle, Spalten, Punkte und Siege gemeinsam steigen.**
K3-R und K3-O bleiben gebaut (Modus 2/3, Default 0), gehen nicht weiter.
Naechster Schritt: Kette D (Replikation K3-P C 1,0, Arm C 2,0,
Betriebspunkt @100).

### 8.9b WIEDERVORLAGE v24 (Nutzer 2026-09-04, 13:05: "das Erreichbarkeits-Potential ist noch nicht so implementiert, dass es einen sauberen Effekt generiert -- wird erst mit v24 schlagend")

**Der Konstruktionsfehler von K3-R, am Code abgelesen** (`envelope_score_reach`:
eine leere, vollendbare Huellenzelle bekommt `w_r` NUR, solange
`occ[r][c] == 0`; sobald die Reihe `r` gebunden ist, zaehlt die Zelle
`k/(r+1)/n` und verliert das `w_r`): der ERSTE Stein in Reihe `r` (n = 1)
aendert das Potential um `1/(r+1) - w_r`, bei `w_r = 0,25` also
+0,75 / +0,25 / +0,08 / **0 / -0,05 / -0,08** fuer die Reihen 0..5. Das
Potential BESTRAFT das Beginnen der langen Reihen 4 und 5 innerhalb der
Huelle -- genau der Zellen, die Spalten vollenden. Das erklaert, warum K3-R
die Huelle hebt (Optionen bleiben offen) und die Spalten senkt (argmax 0,393,
Arena -0,14). Erreichbarkeit als eigenstaendige Belohnung honoriert
Optionalitaet; der Engpass "Vollendung" braucht das Gegenteil.

**Was Erreichbarkeit stattdessen leisten kann (drei Bausteine, fuer v24):**

1. **Als Modulator des gebundenen Materials, nicht als Belohnung leerer
   Zellen (K3-P2).** Belohnt wird weiter nur Material, das gebunden ist
   (K3-P). Erreichbarkeit entscheidet, WO es zaehlt: eine gebundene Reihe
   `r`, deren Huellenzellen noch keine Kuppelplatte tragen, zaehlt auf den
   leeren Huellenzellen der Zeile mit `w_slot` (Vorschlag 0,5 -- die
   passende Platte kann noch kommen), statt wie heute 0 (keine annehmende
   Zelle). Damit wird das Beginnen einer Huellenreihe VOR der Platte
   belohnt, und das Legen einer passenden Platte hebt das Potential sofort
   von `w_slot` auf 1 (die Bewertungs-Form der Kuppelplatten-Lenkung, ohne
   Uebersteuerung). Kein Term fuer leere Reihen.
2. **Tote Huellenzellen als Abzug (K3-D).** Eine Huellenzelle, die durch
   eine Platte mit falscher Farbe oder durch den Restvorrat unerfuellbar
   wird (`cell_is_completable == false`), zaehlt `-w_dead * (r+1)/56`.
   Bestraft nur Zerstoerung, belohnt keine Optionalitaet. Heute selten
   (tote Huelle Runde 4 kosten-gewichtet 0,013 bei b01), also klein --
   aber genau der Fall, den eine falsch gelegte Kuppelplatte erzeugt.
3. **Runden-Profil fuer die Erreichbarkeit umkehren.** Offene Optionen
   sind in Runde 1-2 wertvoll und ab Runde 4 wertlos (nichts kommt mehr
   nach); die Vollendung ist es umgekehrt. Falls 1 nicht reicht: `w_slot`
   mit `w_e(r)` abklingen lassen, waehrend der K3-P-Anteil bleibt.

**Warum erst v24:** K3-P (C 1,0) ist der Rezept-Kandidat fuer die
v24-Erzeugung; die Bausteine 1-3 aendern das, was im v24-Korpus steht, und
werden deshalb als v24-ARME registriert (par.8 der v24-Prereg), gemessen
am v24-Netz mit dem v24-Material -- nicht mehr am b01. Bau je Baustein unter
einer Stunde (dieselbe Projektions-Mechanik, Modus 4 und 5), Messung wie
8.7a/8.7b. Nichts davon wird vor dem v24-Start gebaut.

### 8.7c K3-P REPLIKATION C 1,0 (2026-09-04, 11:39-13:15, Kette D; Seed 20261009, Kontrolle / C 1,0 / C 2,0, 2 x 80, Blockgroesse 5, gegen Spec aus)

| Arm | Siege Knopf : Basislinie (160 Paare) | diskordant, p | Block-Diff Siege (SE, t) | Punkte Knopf (45,3) | Margin (SE) | Spalten Arena (SE) | H Arena (SE) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C 1,0 | **96 : 64** | 46 / 30, 0,085 | +0,100 (0,051; 1,97) | 49,4 | +3,74 (2,16) | +0,088 (0,077) | **+0,162 (0,018)** |
| C 2,0 | 88 : 72 | 45 / 37, 0,44 | +0,050 (0,059; 0,85) | 48,4 | +3,38 (2,21) | +0,022 (0,073) | +0,179 (0,015) |

**C 1,0 gepoolt ueber beide Seeds (20261007 + 20261009, 320 Paare): 191 : 129
gegen 160 : 160, diskordant 91 / 60, McNemar p = 0,014, Block-Differenz
+0,097 je Partie (SE 0,038, t 2,54, 64 Bloecke), Margin +3,48 (SE 1,48);
die beiden Seeds sind deckungsgleich (+0,094 und +0,100, z = -0,08).**
Artefakte `paired_arena_env_k3p_b01_{first,second}_s09.json`,
`k3p_b01_swap_eval_s09.json`, `columns_k3p_b01_*_s09.json`.

**Verdikt nach par.8.4, Zeile 1, ERFUELLT fuer K3-P C 1,0:** Siege signifikant
vorn (p = 0,014 auf 320 Paaren, beide Seeds gleich), Spalten NICHT unter der
Kontrolle (Arena +0,10 und +0,09, argmax 0,555 gegen 0,515), Huelle steigt
(Arena +0,10 und +0,16, argmax 0,703 gegen 0,659), Punkte +2 bis +4.
**K3 traegt -- in der Bauform "Potential auf dem projizierten Brett",
C_HULL 1,0, Profil aus dem Value-Kopf.** Kandidat fuer das v24-
Erzeugungsrezept UND fuer den Spielbetrieb (getrennt zu entscheiden, par.8.4);
C 2,0 ist bei den Siegen schwaecher (88:72) bei noch hoeherer Huelle -- die
Monotonie endet zwischen 1,0 und 2,0, C 1,0 bleibt der Arm. Offen vor dem
Rezept: der Betriebspunkt @100 (Kette D Schritt 3) und die Champion-Kante
(Spielbetrieb).

### 8.7d C 2,0 am Instrument und K3-P im ERZEUGUNGS-Betriebspunkt @100 (2026-09-04, 13:15-14:06, Kette D)

| Messung | ohne Knopf | K3-P C 1,0 | K3-P C 2,0 |
| --- | --- | --- | --- |
| argmax @400, 200 Partien, Seed 20260931: volle Spalten | 0,515 | 0,555 | **0,635** (+-0,068; Seiten mit voller Spalte 203 von 400) |
| dito Punkte / volle Reihen | 46,8 / 0,148 | 47,7 / 0,193 | 49,7 / 0,205 |
| dito Huelle H_end / Halbzeit / aussen | 0,659 / 0,389 / 2,92 | 0,703 / 0,444 / 2,15 | 0,731 / 0,463 / 1,83 |
| **Erzeugungs-Betriebspunkt @100** (Pilot-Rezept par.6b, 400 Partien value-argmax, Seed 20260910): volle Spalten | **0,726** (Pilot, v24 par.7) | **0,775** (+-0,055) | -- |
| dito Seiten mit voller Spalte | 403 von 800 (50 %) | **440 von 800 (55 %)** | -- |
| dito Punkte / volle Reihen / Strafleiste | 49,7 / 0,094 / 5,40 | 51,0 / 0,143 / 5,61 | -- |
| dito Huelle H_end / Halbzeit / aussen / neu in Huelle R2 / stabil ab R1 | 0,685 / 0,413 / 2,82 / 0,907 / 0,91 | **0,718 / 0,456 / 2,36 / 0,974 / 0,95** | -- |
| dito Symmetrie-Trennung (Sieger minus Verlierer, Block-Mittel, SE) | +0,512 (0,047) | +0,455 (0,044) | -- |

Rohkorpora `selfplay_tor2a-k3p20-v23b01_*` und `selfplay_pilot24k3p-value-argmax_*`
liegen seit dem 2026-09-04 21:15 nur noch im restic-Snapshot d775926d
(Nutzer-Freigabe 19:45, Beleg per `restic find`). Artefakte `tor2a_k3p20_v23b01.json`, `triangle_hull_coverage_tor2a-k3p20-v23b01.json`,
`pilot24k3p_sanity_value_argmax.json`, `pilot24k3p_symmetry_value_argmax.json`,
`triangle_hull_coverage_pilot24{,k3p}-value-argmax.json`; Laufzeiten 1.636 s
(argmax) und 1.309 s (400 Partien @100, 3,27 s je Partie, threads 11).

**Lesart:** Am Instrument steigen Spalten und Huelle mit C weiter (C 2,0:
0,635 Spalten, Huelle 0,731), in der Arena sind die Siege bei C 2,0 aber
schwaecher als bei C 1,0 (8.7c) -- fuer den SPIELBETRIEB ist C 1,0 der Arm,
fuer den GENERATOR koennte C 2,0 das spaltenreichere Material liefern; das
ist eine v24-Frage (par.8.9b-Liste), nicht mehr diese Messung. **Im
Erzeugungs-Betriebspunkt @100 haelt der Effekt:** +0,05 Spalten je Seite,
+5 Prozentpunkte Seiten mit voller Spalte, +1,3 Punkte, Huelle +0,033 am
Ende und +0,043 zur Halbzeit, Runde-2-Steine in der Huelle 0,907 -> 0,974,
Orientierung stabil ab Runde 1 0,91 -> 0,95 (Nutzer-Ziel "stabile erste
Runden"). Die Symmetrie-Trennung sinkt leicht (0,51 -> 0,46, innerhalb einer
SE), weil BEIDE Seiten mehr bauen; Tor 0 (Trennung > 0, Seiten mit voller
Spalte > 35 %) bleibt weit erfuellt. **K3-P C 1,0 ist damit
Rezept-Kandidat fuer die v24-Erzeugung** (`PREREG_v24_window.md` par.6a,
Zeile "Knoepfe": `MOSAIC_ENVELOPE_PROJECTED=1`, `MOSAIC_ENVELOPE_SEARCH_C=1.0`
in der Umgebung der Value-Laeufe; ob auch die Sockel-Klasse, ist Nutzer-
Entscheid). Champion-Kante fuer den Spielbetrieb laeuft.

## par.10 CHAMPION-KANTE mit K3-P (Nutzer-Wunsch 2026-09-04, 13:30; gefahren 14:06-14:14)

`tools/paired_gating.py`, `v23-b01_brierbest` mit `MOSAIC_ENVELOPE_PROJECTED=1
MOSAIC_ENVELOPE_SEARCH_C=1.0` (Profil b01-Kurve) gegen `v21_2d_brierbest` mit
Spec "alle Knoepfe 0" (`k3v_off.spec.json`), @400/@400, Blockgroesse 5, SPRT
H1 p = 0,65, Deckel 200 Paare, **Seed 20261004 = Seed der Bezugskante ohne
Knopf** (`saturating_score_utility` par.17: 214:186 nach 200 Paaren).
Artefakt `paired_gating_result_v23-b01_k3p10_vs_v21_2d_brierbest.json`.

| Kante | Ergebnis | Paare | SPRT | Vorzeichentest p | gepaarte Differenz, 95%-KI |
| --- | --- | --- | --- | --- | --- |
| **b01 + K3-P C 1,0 gegen v21** | **38 : 12** | 25 (Fruehstopp, LLR +3,22 > +2,94) | **signifikant besser** | 0,0023 | +1,04 [+0,53, +1,55] |
| b01 ohne Knopf, dieselben ersten 25 Paare | 30 : 20 | 25 | -- | -- | -- |
| b01 ohne Knopf, volle Kante | 214 : 186 | 200 | kein Entscheid | 0,20 | +0,14 [-0,06, +0,34] |
| zum Vergleich b01 + K1 (par.17 dort) | 77 : 83 | 80 | H0 | 0,77 | -0,08 |

Laufzeit 492 s (9,8 s je Partie, threads 10, exklusiv). Informative Paare:
A gewinnt beide 15, B beide 2, geteilt 8.

**Lesart:** die erste Kante, die den Champion SCHLAEGT statt auf Augenhoehe
zu stehen -- allerdings ein Fruehstopp nach 25 Paaren; `promotion_checklist.md`
Punkt 2 verlangt bei Fruehstopp unter 150 Paaren eine Replikations-Zeile
mit eigenem Seed (laeuft: Seed 20261010, Artefakt `..._s10.json`). Erst
danach ist die Kante ein Beleg. **Vor einer Promotion** braeuchte es
ausserdem: den Projektions-Modus als Feld der `SearchConfig`/Spec-Datei
(heute prozessweiter Env-Knopf `MOSAIC_ENVELOPE_PROJECTED`; ein Champion ist
Modell PLUS Spec, und eine Spec muss das Suchverhalten VOLLSTAENDIG
festlegen), die Anker-Kante mit festem n = 150 und die uebrigen Punkte der
Checkliste. Nutzer-Entscheid.

### 10a REPLIKATION der Champion-Kante (2026-09-04, 14:16-15:23, Seed 20261010, Deckel 200 Paare)

| Kante | Ergebnis | Paare | SPRT | Vorzeichentest p | gepaarte Differenz, 95%-KI | Punkte A / B |
| --- | --- | --- | --- | --- | --- | --- |
| b01 + K3-P C 1,0 gegen v21, Seed 20261010 | **221 : 179** (55,3 %) | 200 (Deckel) | kein Entscheid (LLR +1,36) | 0,055 | +0,21 [+0,01, +0,41] | 50,0 / 47,4 |
| dieselbe Kante, Seed 20261004 (par.10) | 38 : 12 | 25 (Fruehstopp) | signifikant | 0,002 | +1,04 | 57,8 / 48,1 |
| **gepoolt, beide Seeds** | **259 : 191 (57,6 %)** | 225 | -- | **0,003** (informativ 80 / 46) | -- | -- |
| Bezug: b01 ohne Knopf gegen v21, Seed 20261004 | 214 : 186 (53,5 %) | 200 | kein Entscheid | 0,20 | +0,14 [-0,06, +0,34] | 50,5 / 47,5 |

Artefakt `paired_gating_result_v23-b01_k3p10_vs_v21_2d_brierbest_s10.json`
(4.150 s, 10,4 s je Partie, threads 10, exklusiv).

**Verdikt:** Der 38:12-Start war eine gluecklich gezogene Stichprobe; mit
eigenem Seed liegt die Kante bei 55 Prozent, das KI der gepaarten Differenz
schliesst die Null knapp aus, und gepoolt ueber 225 Paare ist der Vorsprung
gegen den Champion signifikant (p = 0,003) -- Champion-Strenge (n >= 150
Paare) erfuellt. Gegenueber b01 ohne Knopf (53,5 %) ist der Zuwachs klein
(rund 2 bis 4 Prozentpunkte) und auf dieser Basis nicht getrennt belegbar;
belegt ist: b01 + K3-P schlaegt v21, b01 allein steht auf Augenhoehe.
Fuer das v24-REZEPT reicht das (`PREREG_v24_window.md` par.6b': der Knopf
verbessert das Material und kostet keine Staerke); fuer eine PROMOTION
(Spielbetrieb) bleibt der Nutzer-Entscheid samt Checkliste und dem
Projektions-Modus als Spec-Feld.

## par.11 PROMOTION: `v23-b01_k3p10` ist Champion (Nutzer 2026-09-04, 19:20; abgearbeitet nach `docs/promotion_checklist.md`)

| Schritt | Ergebnis |
| --- | --- |
| Bau | Projektions-Modus als Spec-Pflichtfeld `envelope_projection_mode` (519 Tests gruen, Commit 0e87ddd); Server uebersetzt die Champion-Spec in Env-Knoepfe; Anker-Drift GRUEN, Netz-Pfad-Paritaet REPRODUZIERT (`anchor_drift_20260904_promotion.json`, `promotion_net_path_parity_repro.json`) |
| 1 set_champion | `models/champion.txt`: v21_2d_brierbest -> **v23-b01_k3p10**; Modell = Kopie von b01_brierbest, Spec Modus 1 / C 1,0 / Profil b01-Kurve |
| 2 Gating-Kanten | 38:12 (Seed 20261004, SPRT nach 25 Paaren) und Replikation 221:179 (Seed 20261010, 200 Paare) gegen v21, beide in `elo_history.csv` |
| 3 Anker-Kante | **128:22 gegen Heuristik_hv1_anchor@150** (n=150 fest, Seed-Basis 900001, Cross-Aera; `anchor_arena_v23-b01_k3p10.json`); b01 ohne Knopf: 127:23 |
| 4 Champion-2-Kante | **32:8 gegen v22-b05** (SPRT nach 20 Paaren, p 0,0005, Seed 20261011; `paired_gating_result_v23-b01_k3p10_vs_v22-b05.json`). Abweichung: v20_2d_opp_brierbest liegt nicht im Baum, v22-b05 ist der Elo-Knoten mit zwei Kanten zu b01. **Nutzer-Entscheid 2026-09-04, 20:50: v20 wird NICHT zurueckgeholt, die Kante gegen v22-b05 gilt als Champion-2-Kante** |
| Elo | **1292 [1253, 1335]**, alle Knoten mit dem Anker verbunden; v21 1232, b01 ohne Knopf 1263 |
| 5b Anzeige-Kalibrierung | frozen_v3 (Anzeige-Fit): A -0,1080, B 0,5587; frozen_v1 (Trend): B 0,6092, A +0,2678 (`platt_fit_v23-b01_k3p10_frozenv{1,3}.json`); in `server.py` eingetragen |
| 5c sigma/Prior-Balance | Gesamt **2,92** (Schwelle 3 nicht ueberschritten, c_visit/c_scale-Familie bleibt zu); je Runde 2,57 / 2,83 / 3,88 / 2,99 (`gumbel_scale_calibration_v23-b01_k3p10.json`) |
| 5d Paritaets-Fixture | neu erzeugt, Hash `a274e3ad68f4ad91`, im frischen Prozess gruen |
| Artefakt | `models/frozen_champions/v23-b01_k3p10/` mit model.onnx/.pth, spec.json, Wheel `mosaic_rust_k3p_20260904.whl`; Golden Probe (Tool `build_frozen_golden_probe.py`, Seed-Basis 916001) und manifest.json folgen |
| 6 Docs | STATUS Abschnitt 4, `archive/history.md`, diese Prereg, Chronik |

**Einordnung:** der erste Champion-Wechsel seit v21 (2026-08-20) und der
erste, der nicht aus einem neuen Netz, sondern aus einem SUCH-Knopf am
bestehenden Generator-Netz kommt. `v23-b01_brierbest` selbst blieb auf
Augenhoehe mit v21 (214:186); der Knopf hebt es auf 259:191 gepoolt. Fuer
Erzeugung (v24 par.6b') und Spielbetrieb gilt dieselbe Konfiguration.

## par.8.10 TILING-WAHLFREIHEIT GEMESSEN (14:48): die Huelle laesst sich im Tiling kaum bewegen, der Hebel liegt bei den Kuppelplatten

Anlass: Nutzer 2026-09-05, "Huelle nur im Drafting hat keinen Sinn, ueberleg
dir einen Mechanismus, der im Tiling ebenfalls wirkt", und "die meisten Punkte
kommen ab Runde 3" (Server-Logs: nach zwei Runden 5-10 Punkte je Seite,
Endstaende 37-84, Endwertung allein 4-30).

**Sonde** `tools/probes/tiling_hull_choice_probe.py` (Artefakt
`tiling_hull_choice_probe.json`): 200 Tiling-Zustaende (erster je Partie,
Runde, Spieler) aus zwei argmax-Dateien der v24-Erzeugung, alle Abschluesse
des Loesers je Zustand (`tiling_candidates_json`, k 64), je Abschluss Punkte
und H (Raster nach dem Rundentiling, wie der gemessene W_TILE-Zweig).

| Runde | Zustaende mit Wahl (>= 2 Abschluesse) | huellenbester Abschluss weicht vom punktbesten ab | davon ausserhalb der Top-12 nach Punkten | Punktkosten des huellenbesten (Mittel / max) | Huellengewinn (Kosteneinheiten, Mittel) |
| --- | --- | --- | --- | --- | --- |
| 1 | 8 von 40 | 0 | 0 | -- | -- |
| 2 | 37 von 40 | 10 | 0 | 1,8 / 5 | 3,1 |
| 3 | 40 von 40 | 11 | 3 | 2,6 / 8 | 2,2 |
| 4 | 38 von 40 | 3 | 2 | 9,3 / 12 | 8,7 |
| 5 | 34 von 40 | 10 | 2 | 2,8 / 8 | 4,5 (Runde 5 ist per Profil aus) |

Volle Spalten unterscheiden sich zwischen huellen- und punktbestem Abschluss
in 2 von 200 Zustaenden (die Spaltensumme ist per Konstruktion invariant:
jeder Stein geht in irgendeine Spalte).

**Lesart.** (1) In Runde 1 gibt es im Tiling nichts zu lenken: 8 von 40
Zustaenden haben ueberhaupt eine Wahl, und nie weicht der huellenbeste
Abschluss ab. (2) In Runde 2-3 weicht er in rund einem Viertel der Zustaende
ab, kostet dort 2-3 Punkte und bringt 2-3 Kosteneinheiten Huelle (von 56).
Der gemessene W_TILE-Zweig (8.7b: T 0,5 / 1,0) hat mit `1,0 * w_e * dH` in
Runde 2 rund 3 Punkte Bonus je Kosteneinheit gezahlt, also diese Faelle sehr
wahrscheinlich gekippt -- und in der Arena trotzdem nichts bewegt (81:79,
Spalten -0,019, H 0,000). Die Obergrenze erklaert das: rund 10 von 40
Zustaenden je Runde x rund 3 von 56 Kosteneinheiten = **etwa +0,01 H je
Partie**, gegen +0,16 H, die K3-P in der Suche bewegt. Das Top-12-Filter
kostet fast nichts (0-3 Faelle je Runde ausserhalb). (3) Das Tiling
entscheidet nur, in WELCHE annehmende Zelle einer Zeile der Stein geht; welche
Zellen welche Farbe annehmen, legen die KUPPELPLATTEN fest, und welche Farben
gesammelt werden, legt der Draft fest. Beides passiert in der Engine in der
Drafting-Phase (waehrend des Tilings werden keine Platten gelegt,
tiling_solver.rs Modulkopf) und wird vom K3-P-Potential erreicht.

**Konsequenz (EINGESCHRAENKT 2026-09-05, par.8.12):** ein staerkerer H-Term im Tiling ist kein Hebel (Obergrenze
gemessen) -- das gilt fuer die Huellen-Form H, nicht fuer die Nachbarschafts-Geometrie, siehe par.8.12. Der Hebel fuer "Geometrie frueh, Punkte spaet" ist die
Plattenwahl in Runde 1-2, und dafuer ist par.8.9b Baustein 1 (K3-P2,
Modulator: gebundene Reihe ohne annehmende Huellenzelle zaehlt mit `w_slot`
auf den leeren Huellenzellen ihrer Zeile, die passende Platte hebt sie auf 1)
die registrierte Form -- als v25-Such-Knopf am Siegernetz der v24-Arme zu
messen. Zusaetzlich denkbar, nicht registriert: Punkte im Tiling mit
`(1 - w_e)` daempfen (Runde 1-2 fast punktblind, Runde 4-5 Punkte), weil die
Punkte ohnehin erst ab Runde 3 fallen; die Obergrenze oben gilt aber auch
dafuer.

**Nachtrag par.8.10 (14:53), Abgleich mit den Server-Logs und `docs/domain_knowledge.md`
Abschnitt 2/9:** der Abstand zum Menschen liegt nicht in den Platzierungspunkten
(54,9 gegen 56,8 je Partie ueber 19 Logs), sondern bei Kuppel-Bonus (8,9 gegen
1,6) und Endwertung (19,7 gegen 4,2; Spalten 9,6 gegen 0,7, Eckplatten 5,1
gegen 1,4). Beides ist Geometrie, die die Plattenwahl (Draft) und die
Spaltenvollendung festlegen -- nicht die Zellwahl im Tiling (Obergrenze oben).
Der Mechanismus, den der Nutzer sucht, sitzt also bei den Kuppelplatten:
Typ-Sicht (v24-b04) fuer den Bonus, K3-P2 (8.9b) fuer die Plattenwahl in
Runde 1-2, K3-P (bestehend) fuer das Material.

## par.8.11 K3-P2 GEBAUT (2026-09-05, 17:22; Nutzer: "ja bau k3-p2"), Messung OFFEN

**Bauform (par.8.9b Baustein 1, exakt wie registriert):** Projektions-Modus
`envelope_projection_mode = 4` (`MOSAIC_ENVELOPE_PROJECTED=4`,
`envelope.rs::projected_occupancy_slot` / `envelope_score_projected_slot`).
Wie K3-P (Modus 1) legt jede gebundene Musterreihe `r` mit `k` Steinen ihre
Masse `k/(r+1)` gleich verteilt auf die annehmenden Zielzellen der
Rasterzeile `r`. Hat die Reihe KEINE annehmende Zelle (die Kuppelplatte fuer
diese Zellen liegt noch nicht oder passt nicht), zaehlt sie statt 0 mit dem
Faktor `w_slot` (`MOSAIC_ENVELOPE_SLOT_W`, Default 0,5, Vorschlag aus
par.8.9b) gleich verteilt auf die Zellen der Zeile `r`, die in der Huelle
liegen und noch keine Kuppelplatte tragen. Je Orientierung eigene Belegung,
`H` darauf wie K3-P (Huellenwahl nach `deviation_frac`), Maximum ueber beide
Orientierungen (wie K3-R: die beste Huelle, die noch offen ist). Leere Reihen
bekommen nichts; tragen alle Huellenzellen der Zeile nicht passende Platten,
zaehlt die Reihe 0 wie in K3-P (das ist der K3-D-Fall, Baustein 2, nicht
gebaut). Greift die Regel nirgends, ist `H_slot` bitgleich `H_proj`;
`w_slot = 0` ist exakt K3-P.

**Warum diese Form (par.8.10):** das Beginnen einer Huellenreihe VOR der
passenden Platte wird belohnt, das Legen der passenden Platte hebt das
Potential von `w_slot` auf 1 -- die Lenkung der Plattenwahl in Runde 1-2 in
Bewertungsform, ohne die Uebersteuerung des Huellen-Bauers (par.8.8).

**Gebaut:** `envelope.rs` (Modus 4, `slot_weight`, Unit-Test
`slot_projection_counts_bound_row_without_target_on_tileless_hull_cells`:
gebundene Reihe 2 ohne Platte -> `H_slot = 1/56`, mit passender Platte ->
`H_slot == H_proj = 2/56`, `w_slot = 0` == K3-P), Spec-Waechter `net_mcts.rs`
(0..4), `knob_registry.rs` (`MOSAIC_ENVELOPE_SLOT_W`), `engine_config`
(`envelope_slot_w`), Spec-Datei `models/k3p2_c10.spec.json` (Champion-Spec
mit Modus 4, C 1,0). Der Vertragshash aendert sich NICHT (er haengt nur an
INPUT_SIZE, Planes, Aktionen, Koepfen; lib.rs `contract_canonical_string`).
**`cargo test` GRUEN (21:01, 522 Tests, darunter der neue Modus-4-Test; der Spec-Waechter-Test
musste von 'Modus 4 scheitert' auf 'MAX+1 scheitert, 4 wird angenommen' umgestellt werden),
Wheel 744 mit K3-P2 gebaut 21:01 (`engine/target/wheels`), Installation ueber die Nachtkette
nach dem b05-Training (744-Kontrakt `20b442a8164f748d`).

**Messplan (vorregistriert, Knopf = eigener Spieler wie beim Champion-Knoten):**
1. argmax-Instrument @400, 200 Partien, Seed 20260931, am Siegernetz der
   v24-Arme (Generatorwahl-Regel), Spec `k3p2_c10` gegen Spec `v23-b01_k3p10`
   (K3-P, C 1,0) und gegen `k3v_off`; Kennzahlen wie Tor 2a (volle Spalten,
   Punkte, Zeilen, Strafleiste, Huelle) PLUS Kuppel-Bonus je Partie.
2. Gepaarte Arena 2 x 80 in beiden Richtungen (Seed 20261014, Blockgroesse
   5), K3-P2 gegen K3-P am selben Netz; Spalten aus `arena_column_probe.py`,
   Punktbilanz aus `tools/probes/arena_points_probe.py` (neu: Kuppel-Bonus,
   Tiling, Strafe, Endwertung nach Kategorie je Seite aus den Partie-Logs).
3. Entscheid: K3-P2 ersetzt K3-P im Spielbetrieb nur, wenn die Arena haelt
   UND der Kuppel-Bonus oder die vollen Spalten steigen; Vorlage an den
   Nutzer. Dosis `w_slot` erst danach (0,25 / 0,5 / 1,0), nicht vorab.

**Kennzahl Kuppel-Bonus je Partie, Referenz aus den b01-Tor-2b-Logs
(`points_v24b01_vs_b01_s14.json`, 2 x 80 Partien, beide Seiten K3-P C 1,0):**
siehe Artefakt; Mensch-Referenz aus den Server-Logs 8,9 je Partie (par.8.10).

## par.12 SCHLIESSKRITERIUM (Nutzer 2026-09-05, 17:43; Kopf wieder OFFEN)

Der Kopf stand seit 2026-09-04 23:39 auf ENTSCHIEDEN, weil die urspruengliche
Frage ("hilft ein geometrisches Gelaender?") mit K3-P bejaht war. Der Nutzer
hat das am 2026-09-05 zurueckgenommen und das Ziel praezisiert, woertlich:

> "der prereg wird erst dann geschlossen wenn die einhuellende wirklich
> sauber implementiert ist und den value head messbar entlastet in den
> ersten runden und dadurch stabiler spielt"

Daraus folgen drei Bedingungen, die ALLE erfuellt sein muessen, bevor der
Kopf wieder auf ENTSCHIEDEN geht:

1. **Sauber implementiert.** Die Bausteine aus par.8.9b sind gebaut und
   gemessen, nicht nur K3-P: K3-P2 (gebaut, par.8.11), tote Huellenzellen
   K3-D (Baustein 2, offen), Rundenprofil der Erreichbarkeit (Baustein 3,
   nur falls 1 nicht reicht). Kein Konstruktionsfehler der Art von K3-R
   (par.8.9b: Bestrafung des Beginnens langer Reihen) bleibt im aktiven
   Modus.
2. **Entlastet den Value-Kopf in den ersten Runden messbar.** Zu messen als
   Zustandsgroesse, nicht nur als Arena-Ergebnis: die Verlaesslichkeit des
   Value-Kopfs je Runde (par.8.5, `value_head_reliability_by_round.json`,
   rho(1..2)) und die Uebereinstimmung Suche gegen Kopf in Runde 1-2 mit
   Knopf gegen ohne Knopf, am selben Netz. Die konkreten Groessen und
   Schwellen werden VOR der Messung hier registriert (par.12a, noch nicht
   geschrieben) -- nichts davon ist heute festgelegt.
3. **Spielt dadurch stabiler.** Stabilitaet heisst geringere Streuung, nicht
   nur hoehere Siegquote: Streuung des Endstands und der vollen Spalten je
   Partie ueber Seeds, sowie die Knopf-Wechselwirkung, die bei v24-b01 das
   Vorzeichen gewechselt hat (v24 par.9b: +0,045 bei b01, -0,075 bei
   v24-b01). Ein Knopf, der je Netz neu geeicht werden muss, ist nicht
   stabil.

Was bis dahin gilt: K3-P bleibt Champion-Knopf und Rezeptbestandteil
(par.11), die Prereg ist OFFEN mit der Frage aus dem Kopf.

### par.12a MESSGROESSEN FUER DAS SCHLIESSKRITERIUM (VORSCHLAG 20:39, 2026-09-05; Nutzer-Entscheid offen)

Ein Such-Knopf aendert den Value-Kopf nicht; "entlasten" muss deshalb auf ZWEI
Kanaelen gemessen werden -- an der Suche desselben Netzes (Knopf an gegen aus)
und am Kopf der FOLGEGENERATION, die auf Knopf-Material trainiert wurde.
Alle Groessen auf dem eingefrorenen Bewertungssatz `frozen_v3`
(`PREREG_frozen_v3_eval_set.md`: 1.800 Zustaende, 360 je Runde, Orakel @5000;
gegen Zirkularitaet das v21-Orakel, par.9 dort), Runden 1-2 als Ziel, Runden
3-4 als Gegenprobe, Runde 5 ausgenommen (exakter Loeser).

**Bedingung 2, Kanal A -- die Suche entscheidet in Runde 1-2 besser (gleiches
Netz, Knopf an gegen aus):**
- **A1 Orakel-Treffer der Suche:** Anteil der Zustaende, in denen der Zug der
  Suche (@400, argmax der Besuche, Champion-Sims) in den Top-3 des Orakels
  liegt, je Runde. Kriterium: Runde 1 UND Runde 2 mit Knopf hoeher als der
  GEMESSENE Rauschboden dieser Groesse (par.12b), Runde 3-4 nicht unter den
  Rauschboden gefallen. Werkzeug: die Orakel-
  Bruecke von `frozen_v3` misst heute PRIOR gegen Orakel (`tools/oracle_metrics.py`,
  `prior_mass_on_oracle_top3`, Kendall-tau); die SUCH-Variante (Besuchsverteilung
  statt Prior) ist zu ergaenzen -- ein Schalter, kein Neubau (UNGEPRUEFT).
- **A2 Wurzelwert gegen Orakelwert:** Spearman zwischen dem Wurzelwert der Suche
  und dem Orakel-Wert @5000 je Runde, mit gegen ohne Knopf. Kriterium: in
  Runde 1-2 ueber dem Rauschboden hoeher, in 3-4 nicht darunter gefallen. Nimmt den Ausgang aus der Rechnung
  (par.8.5 Zeile 36: Runde 1-2 misst teils echte Spielunsicherheit, nicht nur
  Kopfschwaeche -- gegen den Ausgang hat rho(1) eine Decke, gegen das Orakel
  nicht in gleichem Mass).

**Bedingung 2, Kanal B -- der Kopf der Folgegeneration ist frueh verlaesslicher:**
- **B1 rho(r) = Spearman(Value-Kopf, Endmarge)** je Runde auf `frozen_v3`,
  genau die Groesse aus par.8.5 (`value_head_reliability_by_round.json`,
  Bezug `v23-b01_brierbest`: 0,143 / 0,201 / 0,390 / 0,641 / 0,881). Kriterium:
  rho(1) UND rho(2) des auf Knopf-Material trainierten Netzes ueber dem
  Vorgaenger um mehr als den Rauschboden (par.12b), rho(3..5) nicht darunter.
  SOFORT messbar, ohne Bau: v24-b01 und v24-b02 sind auf K3-P-Material
  trainiert; Bezug ist v23-b01. Zwei Arme sind zwei Rezepte, keine Seeds --
  deshalb zuerst par.12b.
- **B2 rho_orakel(r) = Spearman(Value-Kopf, Orakel-Wert @5000)** je Runde,
  gleiche Netze, gleiches Kriterium (Rauschboden par.12b). Trennt "Kopf kennt die Stellung"
  von "die Stellung ist noch offen".

**Bedingung 3 -- stabiler:**
- **C1 Streuung statt Mittel:** in den gepaarten Abnahme-Arenen (2 x 80,
  Blockgroesse 5) die Block-Standardabweichung der gepaarten Punktemarge und
  der vollen Spalten je Seite, Knopf an gegen aus. Kriterium: mit Knopf nicht
  groesser als ohne, gemessen an derselben Partienzahl; die Aufloesung dieses
  Vergleichs (wie stark zwei Streuungen identischer Konfiguration voneinander
  abweichen) wird in par.12b aus vorhandenen Arena-Artefakten bestimmt, nicht
  gesetzt.
- **C2 Vorzeichen-Konsistenz der Knopf-Wechselwirkung:** die Differenz der
  vollen Spalten am argmax-Instrument (Knopf an minus aus) hat fuer ALLE Arme
  einer Generation dasselbe Vorzeichen. Stand 2026-09-05: b01 +0,045, v24-b01
  -0,075, v24-b02 +0,095 -- **verletzt**. Ein Knopf, der je Netz neu geeicht
  werden muss, ist nicht stabil (par.12 Bedingung 3).
- **C3 Seed-Streuung des argmax-Instruments:** drei Seeds je Arm, Spannweite
  der vollen Spalten mit Knopf nicht groesser als ohne.

**Reihenfolge und Kosten (Vorschlag):** par.12b (Rauschboden) zuerst, dann
B1/B2 (vorhandene Netze, vorhandener Satz, Minuten CPU je Netz), dann C2 aus
den laufenden Abnahmen (faellt ohnehin an), dann A1/A2 und C1/C3 im Zug der
K3-P2- und K4-Messungen am v24-Siegernetz (par.8.11 bzw.
`round_estimate_leaf_term` par.5). **Schwellen werden GEMESSEN, nicht
gesetzt** (Nutzer 20:44: "die schwellen muessten wir messen nicht raten");
die erste Fassung dieses Absatzes trug geratene Zahlen (+5 Prozentpunkte,
+0,05, Verhaeltnis 1,0), sie sind gestrichen.

**Was par.12a NICHT ist:** kein Ersatz fuer Tor 1 und Tor 2. Ein Knopf, der
diese Groessen bewegt und Siege oder Spalten kostet, schliesst die Prereg
nicht (Klausel des Leitsterns: ein Plattenzuwachs, der Siege kostet, ist kein
Erfolg).

### par.12b RAUSCHBODEN DER MESSGROESSEN (zu messen VOR der ersten Knopf-Bewertung; Verfahren registriert 20:44, Zahlen offen)

Jede Groesse aus par.12a bekommt ihre Schwelle aus zwei gemessenen
Streuungen, und die Schwelle ist die groessere von beiden:

1. **Zustands-Rauschen (Stichprobe):** dieselbe Bewertung desselben Netzes
   auf `frozen_v3`, Block-Bootstrap ueber die 360 Zustaende je Runde (36
   Bloecke a 10 Zustaende in Satz-Reihenfolge, 1.000 Ziehungen). Liefert je
   Groesse und Runde die Standardabweichung des Masses; die Schwelle fuer eine
   DIFFERENZ zweier Bewertungen ist die 95-Prozent-Spanne dieser Differenz
   unter der Nullhypothese (gleiches Netz, zwei Block-Ziehungen). Kosten: die
   Bewertung selbst (Minuten je Netz), der Bootstrap ist reine Arithmetik.
2. **Netz-zu-Netz-Rauschen ohne Zieleffekt:** die Spannweite der Groesse
   ueber Netze, die NICHT gebaut wurden, um den fruehen Value-Kopf zu
   veraendern, und deren fruehe Runden deshalb als "gleich bis auf Rezept-
   Rauschen" gelten: `v23-b01_brierbest`, `v23-b05`, `v23-b07` (Relabel),
   dazu die v24-Arme mit gleichem Material und verschiedenem Zielrezept
   (`v24-b01`, `v24-b02`). Das ist eine OBERE Schranke des Rauschens (die
   Netze unterscheiden sich im Rezept), keine Seed-Streuung -- echte Seed-
   Paare desselben Rezepts gibt es fuer diese Groesse nicht
   ([[project_training_seed_variance]]: Seed wirkt 4-6x staerker als Knoepfe).
   Wer diese Schranke ueberschreitet, hat mehr bewegt als jeder Rezeptwechsel
   der Linie.
3. **Arena-Streuung (C1):** aus den vorhandenen gepaarten Arena-Artefakten
   identischer Konfiguration (Referenz 5,75 Prozentpunkte Siegquote bei
   n = 400, `working_rules.md`) die Block-Standardabweichung der Marge und der
   vollen Spalten je Seite berechnen; die Aufloesung eines Streuungs-
   VERGLEICHS ist die Spannweite dieser Block-SD ueber die vorhandenen
   Artefakte gleicher Konfiguration.

**GEMESSEN, Punkt 3 (2026-09-06, 13:20; `tools/probes/arena_block_sd_probe.py`,
`arena_block_sd_par12b.json`, reine Arithmetik ueber vorhandene Artefakte,
Bloecke a 5):** ueber 17 gepaarte Gating-Artefakte (@400, Deckel 200 Paare,
v24-Abnahmen und Champion-Kanten) liegt die Block-SD der gepaarten Punktemarge
bei **10,7 bis 14,3 Punkten (Median 12,0; Verhaeltnis max/min 1,34)**, die
Block-SD des Paarsieg-Anteils bei 0,21 bis 0,35; ueber 20 Seiten der
Tor-2b-Arenen (2 x 80, Seed 20261014, `columns_*_s14.json`) liegt die Block-SD
der vollen Spalten je Seite bei **0,23 bis 0,46 (Median 0,33; Verhaeltnis
max/min 2,0)**. Aufloesung eines Streuungs-VERGLEICHS (C1) damit: eine
Block-SD der Marge gilt erst ab Faktor 1,34, eine der Spalten erst ab Faktor
2,0 als verschieden -- alles darunter ist innerhalb der Spannweite
identischer Aufbauten. Punkte 1 und 2 (frozen_v3) folgen in der
Knopf-Messkette am Champion (Nutzer 13:15: "miss den rauschboden mit").

**GEMESSEN, Punkte 1 und 2 (2026-09-06, 20:46; `tools/probes/value_head_reliability_probe.py`,
`value_head_reliability_par12b.json`; frozen_v3 1.800 Zustaende, 360 je Runde, Block-
Bootstrap 36 x 10 mit 1.000 Ziehungen; sieben Netze v23-b01, v24-b01..b06, alle
`_brierbest`; 66 s auf der GPU, neben dem deterministischen argmax-Schritt der
Knopf-Kette):**

| Runde | rho(Value, Marge) v23-b01 | Bootstrap-SD | 95-%-Spanne einer Differenz (H0) | Netz-Spannweite ueber 7 Netze | rho(Value, Orakel @5000) v23-b01 | SD | Differenz-Spanne | Netz-Spannweite |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 0,190 | 0,047 | [-0,13, +0,13] | 0,020 | 0,802 (n 236) | 0,026 | [-0,06, +0,07] | 0,018 |
| 2 | 0,293 | 0,043 | [-0,12, +0,12] | 0,032 | 0,908 (n 237) | 0,020 | [-0,05, +0,06] | 0,029 |
| 3 | 0,485 | 0,045 | [-0,13, +0,14] | 0,016 | 0,929 (n 215) | 0,016 | [-0,05, +0,04] | 0,011 |
| 4 | 0,695 | 0,030 | [-0,08, +0,08] | 0,021 | 0,933 (n 227) | 0,012 | [-0,03, +0,03] | 0,009 |
| 5 | 0,857 | 0,016 | [-0,04, +0,04] | 0,013 | (Orakel ausgenommen) | | | |

Lesart: (1) **Schwelle fuer B1 (rho gegen Marge) in Runde 1-2: rund +-0,13** (die
groessere der beiden Streuungen ist das Zustands-Rauschen; die Netz-Spannweite
ueber sieben Netze ist mit 0,02-0,03 kleiner als eine Bootstrap-SD -- die
Warmstart-Linie hat in dieser Groesse praktisch keine Netz-zu-Netz-Streuung,
passend zum Kapazitaetsbefund identischer Trunks). (2) **Schwelle fuer B2 (rho gegen
Orakel): rund +-0,06 in Runde 1-2, +-0,04 in Runde 3-4.** (3) Damit gilt: kein v24-Arm
bewegt rho(1..2) ueber den Rauschboden hinaus (Spannweite 0,02-0,03 gegen Schwelle
0,13); B1/B2 sind fuer die v24-Generation NICHT bewegt.
**VORBEHALT:** die rho-Werte dieser Sonde (v23-b01 0,190 / 0,293 / 0,485 / 0,695 /
0,857) weichen vom Altartefakt `value_head_reliability_by_round.json` (0,143 / 0,201 /
0,390 / 0,641 / 0,881) ab; dessen Erzeuger liegt nicht im Baum, seine Definition
(Marge geklammert oder nicht, Value-Ausgabe, Sicht) ist nicht rekonstruierbar. Der
Rauschboden gilt INNERHALB dieser Sonde; par.8.5 (w_e-Profil) bleibt auf dem
Altartefakt, bis der Unterschied geklaert ist.

**Regel:** eine Groesse gilt erst dann als bewegt, wenn ihre Differenz beide
Rauschboeden (1 und 2) ueberschreitet; C1 gilt als "nicht groesser", wenn das
Verhaeltnis innerhalb der Spannweite aus 3 liegt. Die gemessenen Zahlen
werden HIER eingetragen, bevor K3-P2 oder K4 an diesen Groessen bewertet
werden; ein Knopf, der vor der Rauschboden-Messung laeuft, wird nur an Tor 1
und Tor 2 beurteilt.

**Werkzeuge:** Bewertung auf `frozen_v3` (Orakel-Bruecke der
`frozen_v3_eval_set`-Prereg, `tools/oracle_metrics.py`; der Erzeuger von
`value_head_reliability_by_round.json` ist beim naechsten Lauf zu benennen --
das Artefakt nennt sein Werkzeug nicht), Block-Bootstrap als kleine Sonde
(zu bauen, reine Arithmetik), Arena-Block-SD aus den JSON-Artefakten.

### par.8.11a K3-P2 AM CHAMPION v24-b06 (gefahren 2026-09-06, 20:43-21:35, Kette `night_k3_knobs_b06.sh`)

Netz `alphazero_v24-b06_brierbest.onnx` auf beiden Seiten; Arm = Spec `k3p2_c10`
(Modus 4, w_slot 0,5), Kontrolle = Champion-Spec (Modus 1); Instrument
`k3_p2_v24b06.json`, Arena `paired_arena_env_k3p2_b06_vs_k3p_{first,second}_s14.json`.

| Groesse | K3-P2 | Kontrolle K3-P |
| --- | --- | --- |
| argmax @400, volle Spalten (200 Partien, Seed 20260931) | **0,4525** (KI +-0,065), Punkte 46,4 | 0,4975 (`tor2a_v24b06.json`) |
| Arena 2 x 80, Siege | **71 : 89** (Brett 0: 34:46, Brett 1: 37:43) | |
| Arena, volle Spalten je Seite (Brett 0 / Brett 1) | 0,700 / 0,551 | 0,637 / 0,705 |
| Arena, Punkte | 47,3 / 44,4 | 47,0 / 47,8 |
| Kuppel-Bonus je Partie | 3,9 / 3,4 | 3,7 / 4,0 |
| lange Reihen begonnen / vollendet | 4,28/2,80 und 4,24/2,72 | 4,29/2,73 und 4,18/2,69 |

**Verdikt (Tor 1/2, Rauschboden par.12b Punkt 3 fuer C1):** K3-P2 traegt am Champion
b06 NICHT -- weniger Siege (71:89), am Instrument -0,045 Spalten (innerhalb der KI),
in der Arena eine Richtung darueber, eine darunter, Kuppel-Bonus und lange Reihen
unveraendert. Die Platzhalter-Regel ist damit am 744er-Champion so wirkungslos wie
die Raster-Form (par.9) und schwaecher als K3-P allein. Ob b05 oder ein anderes
v24-Netz anders reagiert, ist Nutzer-Entscheid (13:15: "wir ueberlegen uns ob und
welches v24 netz wir dann nachziehen").

## par.8.12 NUTZER-KORREKTUR ZUM TILING (22:25, 2026-09-05): rundenmyopisch, Punkte fallen spaet -- par.8.10 gilt nur fuer H

**Nutzer, woertlich:** *"tiling ist greedy und geht immer auf punktemaximierung.
die meisten punkte fallen erst in runde 4-5. sprich tiling muss hier mehr auf
die geometrie und die potentiellen nachbarn gehen als auf die reinen punkte."*

**Am Code und an den Logs geprueft:**
- Der Tiling-Loeser maximiert den RUNDENscore der laufenden Runde
  (`tiling_solver.rs`, `solve_round_final_score` / `best_first_step_exact`:
  exakter DFS ueber Platzierungen und Chips, Ziel = Punkte dieser Runde). Er
  sieht keine Folgerunde. Der Eingriff aus par.8.3 (W_TILE) und par.8.6 (W_VAL)
  bewertet nur die Top-K-Abschluesse dieses Loesers um; die Punkte bleiben der
  fuehrende Term.
- Platzierungspunkte je Runde und Seite in den Abnahme-Arenen 2026-09-05
  (`points_v24b01_vs_b01_s14.json`, `points_v24b02_vs_b01_s14.json`, je 80
  Partien, vier Seiten):

| Runde | 1 | 2 | 3 | 4 | 5 | Endwertung |
| --- | --- | --- | --- | --- | --- | --- |
| Tiling-Punkte je Seite | 2,7-2,8 | 8,2-8,5 | 11,2-11,5 | 11,4-13,3 | 15,6-16,8 | 4,4-7,0 |
| Kuppel-Bonus | 0 | 0,1 | 0,5-0,9 | 1,3-1,8 | 1,2-1,6 | |

  Runden 4-5 tragen rund 55 % der Platzierungspunkte, Runden 1-2 rund 22 %.
  Die Punkte einer Platzierung kommen aus der NACHBARSCHAFT ("+3 Pkt, 3
  vertikal"): was in Runde 1-2 gelegt wird, bestimmt, welche Nachbarn in
  Runde 4-5 zaehlen. Ein Loeser, der in Runde 1 die 2,7 Punkte maximiert,
  optimiert den kleinsten Posten und legt dabei die Geometrie des groessten
  fest.

**Was par.8.10 gesagt hat und was nicht:** dort wurde gemessen, wie weit die
HUELLE H im Tiling bewegt werden kann (Obergrenze rund +0,01 H je Partie).
Das gilt fuer H -- eine kosten-gewichtete Dreiecks-Form -- und nur innerhalb
der Top-12 punktnahen Abschluesse. Es sagt NICHTS ueber die Nachbarschafts-
Geometrie (welche Zellen spaeter zusammenhaengende Cluster bilden) und
nichts ueber Abschluesse, die in Runde 1-2 bewusst Punkte liegen lassen.
Meine Konsequenz "der Hebel liegt nicht im Tiling" war zu weit gefasst;
korrigiert.

**Was daraus zu bauen und VORHER zu messen waere (Vorschlag, nichts
entschieden):**
1. **Messung zuerst (Sonde, Minuten CPU):** an den Draft-Endzustaenden echter
   Partien (Replayer, Runde 1-3) alle punktnahen UND alle punktfernen
   Abschluesse aufzaehlen (`top_k_tilings` mit grossem K) und je Abschluss
   ein Nachbarschafts-Potential berechnen: fuer jede neu belegte Zelle die
   Zahl der noch fuellbaren Nachbarzellen (`cell_is_completable`, Restvorrat)
   in Zeile und Spalte, gewichtet mit den Punkten, die ein spaeterer Stein
   dort durch diese Nachbarschaft erhielte. Frage: wie oft weicht der
   potential-beste Abschluss vom punkt-besten ab, wie viele Punkte kostet er
   HEUTE, und wie viele Nachbarn gewinnt er? Referenz: die Mensch-Logs
   (`static/log/`), in denen die Endwertung 19,7 gegen 4,2 liegt (par.8.10).
2. **Bauform, falls die Sonde Spielraum zeigt:** Score(k) = (1 - w_e) x Punkte(k)
   + w_e x G(k) mit G als Nachbarschafts-Potential in Punkt-Einheiten und dem
   bestehenden Rundenprofil w_e (frueh Geometrie, spaet Punkte, Runde 5 exakt).
   Das ist die Umkehr des heutigen Terms: heute Punkte plus kleiner
   Geometrie-Zuschlag, dann Geometrie mit Punkte-Zuschlag in Runde 1-2. Knopf
   je Seite ueber die Spec (`envelope_tiling_geo_w`), Default aus, Paritaets-
   Gate, Messung wie par.8.3 (argmax-Instrument, gepaarte Arena, Kuppel-Bonus
   und Endwertung je Partie aus `arena_points_probe.py`).
3. **Warum der Value-Kopf das nicht ersetzt (par.8.6a):** W_VAL liess das Netz
   die Kandidaten bewerten und blieb ein Nullbefund -- der Kopf ist in Runde
   1-2 am unzuverlaessigsten (rho 0,14 / 0,20, par.8.5), also genau dort
   blind, wo die Geometrie entschieden wird.

**Einordnung zum Schliesskriterium par.12:** "sauber implementiert" (Bedingung
1) schliesst damit den Tiling-Eingriff ein -- nicht als H-Zuschlag, sondern als
Geometrie-fuehrende Auswahl in den fruehen Runden.

### par.8.12a ERGEBNIS DER TILING-GEOMETRIE-SONDE (gefahren 2026-09-06, 03:06; `tiling_geometry_probe_human.json`, `..._arena.json`)

Sonde `tools/probes/tiling_geometry_probe.py` (K 32, exakter Loeser): 20 Server-Partien
Mensch gegen KI (340 Rundenenden, 0 Divergenzen, 9,8 s) und die b01-Arena der
b01-Abnahme (160 Partien, 2.885 Rundenenden, 1 Divergenz, 70 s; Seiten NetzA/NetzB
sind je Richtung v24-b01 und b01 GEMISCHT, weil die Sonde nach Brett zaehlt).
Masse: G4 (leere 4-Nachbarn der neuen Zellen), Gline (leere Zellen in Zeile und Spalte)
-- Obergrenzen-NAEHERUNG ohne Farb- und Vorratspruefung.

| Seite | Runde | punktbester Abschluss: Punkte | geometriebester weicht ab | kostet Pkt / gewinnt Gline | gespielt: Pkt gegen pbest | gespielt: Gline gegen pbest | gespielt = pbest (zugeordnet) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Mensch | 1 | 5,4 | 35 % | 2,3 / +4,0 | -0,03 | +0,18 | 0,94 (34/34) |
| Mensch | 2 | 8,6 | 74 % | 2,2 / +4,1 | **-1,39** | **+0,55** | 0,30 (33/34) |
| Mensch | 3 | 14,8 | 41 % | 6,3 / +3,6 | -0,85 | -0,85 | 0,73 (33/34) |
| Mensch | 4 | 22,9 | 85 % | 12,2 / +4,6 | -0,33 | -0,30 | 0,89 (27/34) |
| Mensch | 5 | 18,8 | 79 % | 7,6 / +2,3 | -0,58 | -0,21 | 0,74 (19/34) |
| KI (Server) | 1 | 3,0 | 91 % | 1,0 / +2,0 | 0,00 | -0,12 | 0,85 (34/34) |
| KI (Server) | 2 | 9,2 | 94 % | 3,3 / +2,8 | 0,00 | 0,00 | 1,00 (34/34) |
| KI (Server) | 3 | 14,3 | 94 % | 3,6 / +1,8 | 0,00 | -0,09 | 0,94 (34/34) |
| KI (Server) | 4 | 17,1 | 85 % | 3,3 / +2,8 | -0,12 | -0,21 | 0,94 (34/34) |
| KI (Server) | 5 | 16,2 | 27 % | 3,0 / +2,8 | -0,33 | +0,11 | 0,78 (18/34) |
| Netze A / B | 1 | 2,9 / 2,6 | 45 / 30 % | 1,1 / +2,1 und 1,0 / +2,0 | 0,00 / 0,00 | -0,38 / -0,01 | 0,73 / 0,90 (309/309) |
| Netze A / B | 2 | 8,6 / 8,6 | 65 / 66 % | 3,5 / +3,4 und 3,6 / +3,0 | -0,01 / 0,00 | -0,11 / -0,25 | 0,89 / 0,80 |
| Netze A / B | 3 | 12,2 / 12,1 | 82 / 74 % | 5,4 / +3,9 und 5,2 / +3,6 | -0,07 / -0,08 | +0,02 / -0,71 | 0,87 / 0,80 |
| Netze A / B | 4 | 14,7 / 15,0 | 66 / 61 % | 5,4 / +3,5 und 4,8 / +3,7 | -0,20 / -0,24 | -0,43 / -0,06 | 0,84 / 0,88 (203 bzw. 205 von 308) |
| Netze A / B | 5 | 18,6 / 17,8 | 62 / 46 % | 5,4 / +3,2 und 5,5 / +3,0 | -0,30 / -0,20 | -0,08 / -0,08 | 0,87 / 0,84 (156 bzw. 157 von 207) |

**Lesart (Sonde, keine Entscheidung):**
- Der Server-KI und den Netzen kostet der gespielte Abschluss in Runde 1-3
  praktisch nichts gegen den punktbesten (0,00 bis -0,08); in Runde 4-5
  0,1-0,3 Punkte (dort bleiben 30-50 % der Abschluesse unzugeordnet, weil
  der Endzustand nach Runde 5 die Zellen bis zum Spielende einschliesst).
- **Der Mensch laesst Punkte liegen, aber kauft damit nach diesen Massen
  KEINE Nachbarschaft:** -1,39 Punkte in Runde 2 bei +0,55 Gline, in Runde
  3-5 -0,3 bis -0,9 Punkte bei NEGATIVEM Gline gegen den punktbesten. Nur
  Runde 1-2 zeigt das erwartete Muster (Gline +0,18 / +0,55), klein und bei
  n = 34 Rundenenden je Runde. Die These "der Mensch optimiert im Tiling die
  Geometrie statt der Punkte" traegt an G4/Gline NICHT; was der Mensch in der
  Endwertung gewinnt (par.8.10: 19,7 gegen 4,2), muss anders zustande kommen
  (Drafting, Plattenwahl, Reihenwahl -- nicht der Tiling-Abschluss).
- Der geometriebeste Abschluss ist im Angebot fast immer ein anderer als der
  punktbeste (Netze 45-82 %), und er kostet in Runde 1-2 nur 1-3,6 Punkte fuer
  +2 bis +3,4 Gline; ab Runde 3 5 Punkte und mehr. Wenn ueberhaupt, liegt der
  Spielraum fuer Punkt 2 aus par.8.12 in Runde 1-2.
- VORBEHALT: G4/Gline zaehlen leere Zellen ohne Farb- und Vorratspruefung;
  ein Nachbarschafts-Potential mit `cell_is_completable` (Vorschlag Punkt 1)
  ist nicht gemessen. Verdikt zur Bauform (Punkt 2): offen beim Nutzer.

## par.8.13 NUTZER-BEOBACHTUNG (2026-09-06, 00:25): angefangene lange Reihen ohne passende Kuppelplatte bleiben liegen

**Nutzer, woertlich (aus einer Server-Partie):** *"es scheint dass das netz etwas
feststeckt wenn es anfaengt die unteren reihen zu fuellen aber dann noch keine
passende kuppelplatte hat um die musterreihe abzulegen. sprich da liegt dann 5
runden lang eine angefangene musterreihe in reihe 5 und/oder 6. das ist nicht
sinn und zweck der uebung. damit blockiert der eine falsche zug die zukuenftigen
zuege. auch hier ist es legitim/besser wenn ausserhalb der einhuellenden gelegt
wird um die musterreihen 5/6 rasch wieder voll zu bekommen fuer die einhuellende."*

**Zahlen aus den Abnahme-Arenen 2026-09-05** (Record-Felder `long_rows_started`,
`long_rows_completed`, `long_rows_cleared_unplaceable` je Partie und Seite,
2 x 80 Partien je Paar; Definition "lange Reihe" im Motor, hier nicht neu
geprueft):

| Seite | begonnen | vollendet | unplatzierbar geraeumt | am Partieende offen |
| --- | --- | --- | --- | --- |
| v23-b01 (vier Sitze) | 4,24-4,35 | 2,67-2,83 | 0,21-0,36 | 1,16-1,29 |
| v24-b01 (zwei Sitze) | 4,20-4,33 | 2,60-2,88 | 0,33-0,35 | 1,13-1,25 |
| v24-b02 (zwei Sitze) | 4,15-4,39 | 2,60-2,80 | 0,35-0,36 | 1,20-1,23 |

Je Seite und Partie bleiben rund **1,2 begonnene lange Reihen bis zum Ende
offen** und 0,3 werden als unplatzierbar geraeumt: von 4,3 begonnenen werden
2,7 vollendet, also **rund 35 % der begonnenen langen Reihen nie**. Das ist
ueber alle drei Netze gleich, unabhaengig vom Knopf -- der Befund liegt also
nicht am Knopf, sondern am Zusammenspiel Reihenstart und Plattenwahl. Wie
lange eine offene Reihe im Mittel liegt (Runden), ist NICHT gemessen
(Record-Felder zaehlen nur Endstaende).

**Warum das die Einhuellende betrifft, in beide Richtungen:**
1. **Risiko K3-P2 (par.8.11):** die Platzhalter-Regel belohnt genau den Zustand
   "Reihe begonnen, Platte fehlt noch" mit `w_slot` -- und zwar in JEDER Runde,
   in der die Reihe liegt. Kommt die passende Platte nie, zahlt der Term
   weiter fuer eine blockierte Reihe. K3-P2 koennte den beobachteten Fehler
   also VERSTAERKEN. Messpflicht vor jedem Verdikt zu K3-P2: Zahl der am
   Ende offenen langen Reihen und der unplatzierbar geraeumten mit gegen ohne
   Knopf (die Felder liegen in jedem Arena-Record, keine neue Sonde noetig);
   steigt sie, ist die Regel so nicht tragfaehig -- Variante dann: der
   Platzhalter klingt mit dem Alter der Reihe ab (Runden ohne annehmende
   Zelle) oder kippt nach einer Runde ins Negative.
2. **Ausserhalb legen ist legitim (Nutzer):** heute bestraft H jeden Stein
   ausserhalb der Huelle (Anteil ausserhalb geht negativ ein, par.8.1). Fuer
   eine blockierte Reihe 5/6 ist das Legen ausserhalb aber der Weg, die Reihe
   fuer die Huelle wieder frei zu bekommen. Vorschlag (nicht registriert als
   Bau): der Aussen-Abzug entfaellt fuer Steine, die eine seit >= 1 Runde
   annahmelose gebundene Reihe schliessen -- oder allgemeiner, der Term
   bewertet das Freiwerden der Reihe (Kapazitaet fuer die naechste Runde)
   statt nur die Zelle.
3. **Was zuerst zu messen ist (Replayer, wie par.8.12):** je Rundenende und
   Reihe 5/6: Alter der offenen Reihe in Runden, ob eine annehmende Zelle
   existiert, ob eine passende Platte in Auslage oder Stapel sichtbar ist;
   Vergleich Mensch gegen KI aus den Server-Logs (der Mensch raeumt nach
   Nutzer-Beobachtung schneller). Ergaenzung der Tiling-Geometrie-Sonde
   um diese Felder, Lauf im naechsten CPU-freien Fenster nach der laufenden.

**Einordnung:** das ist die Vollendungs-Luecke aus
[[project_column_completion_structural_weakness]] und B1 ("Initiierung
erzwingbar, Vollendung nicht") von der Reihen-Seite gesehen: die Reihe ist
begonnen, aber die Geometrie (Platte) fehlt. Sie gehoert zu Bedingung 1 des
Schliesskriteriums (par.12: sauber implementiert).

## par.8.14 BAUSTEIN K3-F "REIHE FREIRAEUMEN" (Nutzer-Vorgabe 2026-09-06, 00:32; Messung 03:12/09:22, GEBAUT und GETESTET 10:06, Wheel installiert, Anker GRUEN; Messung am Siegernetz offen)

**Nutzer, woertlich:** *"es laesst sich ja ablesen ob mit der momentan gelegten
musterreihe die huelle geschlossen werden kann oder nicht. wenn nicht -> prio
fuers schliessen dieser reihe damit sie rasch wieder so bespielt werden kann
um in die huelle zu passen."*

**Das Praedikat "Reihe kann die Huelle noch bedienen" (aus vorhandenen
Bausteinen):** fuer eine gebundene Musterreihe `r` mit Farbe `c` und die
Orientierung der bestpassenden Huelle:
1. Es gibt in Rasterzeile `r` eine Huellenzelle, die `c` heute annimmt
   (`DomeSpace::accepts`, wie in `projected_occupancy`) -> JA.
2. Sonst: es gibt in Zeile `r` eine Huellenzelle OHNE Kuppelplatte
   (`get_space == None`, wie in `projected_occupancy_slot`, K3-P2) UND eine
   Platte mit `c`-annehmender Zelle an dieser Position kann noch kommen
   (Vorrat: `dome_pool_mask` / Restpool; Praedikat fuer Platten analog
   `column_build::cell_is_completable` fuer Steine -- UNGEPRUEFT, ob es das
   fuer Platten schon gibt) -> JA, mit Wartezeit.
3. Sonst -> NEIN: die Reihe ist fuer die Huelle verloren, solange sie liegt.
   Jeder weitere Stein darin und jede Runde Wartezeit blockiert die Zeile.

**Der Term (Vorschlag):** fuer Reihen mit Praedikat NEIN wird das Potential
umgepolt, von "Huellenbeitrag" auf "Freiraeumen":
- ihre Masse `k/(r+1)` zaehlt NICHT mehr als Beitrag zur Huelle (heute: 0,
  weil keine annehmende Huellenzelle; mit K3-P2: `w_slot` auf plattenlosen
  Zellen -- das waere hier falsch, siehe par.8.13),
- Steine, die eine solche Reihe VOLLENDEN oder ihr naeherbringen, zaehlen
  positiv mit `w_flush * k/(r+1)` (Fuellgrad in Stein-Einheiten wie die
  Projektion, Kosten `r+1` wie ueberall), gleichgueltig, WO der Stein am
  Rundenende landet -- der Aussen-Abzug von H entfaellt fuer diese Steine
  (par.8.13 Punkt 2, Nutzer: "auch hier ist es legitim/besser wenn
  ausserhalb der einhuellenden gelegt wird").
- Ergebnis: die Suche bevorzugt Draft-Zuege, die die blockierte Reihe
  schliessen (auch mit "falscher" Farbe fuer die Huelle), damit sie am
  Rundenende geraeumt wird und in der naechsten Runde wieder fuer die Huelle
  bespielbar ist. Genau die Prioritaet, die der Nutzer beschreibt.

**Wo es hingehoert:** dieselbe Projektions-Mechanik wie K3-P/K3-P2
(`envelope.rs`, Zeilen-Schleife ueber `pattern_lines`), als eigener Knopf
`MOSAIC_ENVELOPE_FLUSH_W` (w_flush, Default 0 = bitidentisch), wirksam in den
Modi 1 und 4; Spec-Pflichtfeld je Seite, Registry, Paritaets-Gate. Bau rund
eine Stunde plus cargo test; K3-P2 und K3-F gemeinsam an einem Netz messen
ist ein Kreuzprodukt -- Reihenfolge: K3-P2 allein, dann K3-F allein, dann
beide, jeweils mit der Kennzahl "offene lange Reihen am Ende" aus den
Arena-Records (par.8.13) neben Spalten und Siegen.

**Vorher messen (billig, aus vorhandenen Logs):** wie oft liegt am Rundenende
eine gebundene Reihe 5/6 mit Praedikat NEIN, wie viele Runden bleibt sie,
Mensch gegen KI (Server-Logs) -- Ergaenzung der Tiling-Geometrie-Sonde, Lauf
nach der laufenden Sonde. Ohne diese Zahl ist die Dosis `w_flush` geraten.

**Messinstrument GEBAUT (2026-09-06, 00:58; `tools/probes/tiling_geometry_probe.py`,
Block `reihen_alter`, additiv zur par.8.12-Messung):** an jedem Rundenende
(Zustand vor dem Tiling) fuer jede gebundene, unvollstaendige Reihe 5/6 das
Praedikat oben, in Python nachgebaut: `ja` = Huellenzelle der Zeile nimmt die
Farbe heute an (`DomeSpace::accepts`-Logik auf dem State-JSON); `ja_wartend`
= plattenlose Huellenzelle der Zeile UND eine Platte, deren Zelle an dieser
Position die Farbe annimmt, liegt noch in Auslage, angefangenem Stapelzug
oder verdecktem Stapel (`dome_pool_mask` gegen den 18er-Katalog aus dome.rs);
sonst `nein`. Huelle = bestpassende Orientierung je Rundenende. Dazu
Episoden je Reihe (Beginn, Alter in Rundenenden, Ende `voll` / `offen_am_ende`),
je blockierter Episode: ab welcher Runde, wie viele Rundenenden blockiert,
ob eine Zelle der Zeile AUSSERHALB der Huelle die Farbe angenommen haette
(Aussen-Legen, par.8.13). Zusammenfassung je Seite (Mensch, KI, NetzA/B) und
Reihenlaenge. Der eingereihte Lauf (`cpu_queue_after_b04.sh`: 19 Mensch-Logs,
dann b01-Arena 160 Partien) faehrt die Ergaenzung mit; Zahlen folgen hier.
Reihenfolge (Nutzer 00:50): erst diese Zahlen, dann K3-F.

**ERGEBNIS (gefahren 2026-09-06, 03:06, im selben Lauf wie par.8.12a; Block
`reihen_alter` in `tiling_geometry_probe_human.json` und `..._arena.json`):**

| Seite | Reihe | Episoden | am Rundenende voll | am Ende offen | Rest (siehe Vorbehalt) | Episoden je blockiert | blockierte Rundenenden je blockierter Episode | voll wenn je blockiert / nie blockiert | Anteil `nein` an den unvollstaendigen Rundenenden | Aussen-Legen bei `nein` moeglich | blockiert ab Runde 1 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Mensch | 5 | 85 | 0,52 | 0,13 | 0,35 | 0,17 | 1,0 | 0,36 / 0,55 | 14 von 89 = 0,16 | 0,93 | 0 von 14 |
| Mensch | 6 | 72 | 0,29 | 0,15 | 0,56 | **0,69** | 1,7 | 0,14 / 0,64 | **87 von 114 = 0,76** | 1,00 | 1 von 50 (17 ab Runde 2) |
| KI (Server) | 5 | 85 | 0,31 | 0,19 | 0,51 | 0,33 | 1,3 | 0,00 / 0,46 | 36 von 123 = 0,29 | 0,86 | 1 von 28 |
| KI (Server) | 6 | 44 | 0,20 | 0,39 | 0,41 | 0,34 | 1,9 | 0,07 / 0,28 | 29 von 113 = 0,26 | 0,69 | 2 von 15 |
| Netze A / B | 5 | 665 / 709 | 0,47 / 0,42 | 0,15 / 0,16 | 0,38 / 0,42 | 0,21 / 0,20 | 1,7 / 1,4 | 0,32 / 0,51 und 0,13 / 0,49 | 238 von 974 = 0,24 und 204 von 1.042 = 0,20 | 0,61 / 0,73 | 5 von 142 und 4 von 144 |
| Netze A / B | 6 | 547 / 493 | 0,37 / 0,29 | 0,23 / 0,23 | 0,41 / 0,48 | **0,58 / 0,57** | 2,1 / 2,2 | **0,16 / 0,65 und 0,15 / 0,48** | **665 von 1.085 = 0,61 und 602 von 1.059 = 0,57** | 0,71 / 0,69 | 60 von 317 und 59 von 279 |

**Lesart fuer K3-F:**
- **Reihe 6 ist der Fall.** Bei den Netzen ist mehr als jede zweite
  6er-Episode irgendwann blockiert (Praedikat `nein`), an rund 60 % ihrer
  unvollstaendigen Rundenenden kann die Reihe die Huelle nicht mehr bedienen,
  und eine je blockierte 6er-Reihe wird am Rundenende nur zu 15-16 % voll
  gegen 48-65 % bei nie blockierten. Geometrisch zwingend: die Dreiecks-
  Huelle hat in Zeile 6 genau EINE Zelle, die Reihe passt also nur mit einer
  Farbe (oder Wild) in die Huelle. Reihe 5 ist zu rund 20 % betroffen.
- Blockade beginnt frueh: rund ein Fuenftel der blockierten 6er-Episoden ist
  schon ab Runde 1 blockiert (60 von 317, 59 von 279), die Reihen liegen dann
  2,1-2,2 blockierte Rundenenden. Das ist der Hebel des Freiraeumens.
- **Aussen-Legen ist fast immer moeglich:** an 61-73 % (Netze) bzw. 86-100 %
  (Mensch, KI) der blockierten Rundenenden nimmt eine Zelle der Zeile
  AUSSERHALB der Huelle die Farbe an -- der Nutzer-Vorschlag aus par.8.13
  ("ausserhalb legen, um die Reihe freizubekommen") hat also fast immer einen
  Ort; K3-F darf den Aussen-Abzug fuer diese Steine fallen lassen.
- Mensch gegen KI: der Mensch blockiert die 6er-Reihe nach diesem Praedikat
  SEHR oft (0,69 der Episoden, 0,76 der Rundenenden) -- VORBEHALT: das
  Praedikat setzt die bestpassende Dreiecks-Huelle voraus; wer nicht auf die
  Huelle baut, hat eine willkuerliche Orientierung und darum haeufig `nein`.
  Fuer den Mensch-Vergleich ist die Kennzahl deshalb nur mit Vorsicht lesbar;
  fuer die Netze (die mit K3-P auf die Huelle bauen) traegt sie.

**FASSUNG 2 (gefahren 2026-09-06, 09:22, `tiling_geometry_probe_{human,arena}_v2.json`; Episodenende am
Zellgewinn der Rasterzeile klassifiziert, ersetzt die Spalten "voll" / "Rest" der Tabelle oben):**

| Seite | Reihe | Episoden | gelegt gesamt | davon voll am Rundenende | davon erst per Chip im Tiling | geraeumt (unplatzierbar) | am Ende offen | gelegt wenn je blockiert / nie blockiert |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Mensch | 5 | 85 | 0,92 | 0,61 | 0,32 | 0,01 | 0,07 | 0,64 / 0,97 |
| Mensch | 6 | 72 | 0,69 | 0,31 | **0,40** | 0,21 | 0,10 | 0,60 / 0,91 |
| KI (Server) | 5 | 85 | 0,66 | 0,33 | 0,33 | 0,18 | 0,17 | 0,14 / 0,91 |
| KI (Server) | 6 | 44 | 0,27 | 0,23 | 0,07 | **0,39** | 0,34 | 0,13 / 0,35 |
| Netze A / B | 5 | 665 / 709 | 0,70 / 0,65 | 0,54 / 0,46 | 0,22 / 0,26 | 0,18 / 0,21 | 0,12 / 0,14 | 0,32 / 0,80 und 0,23 / 0,76 |
| Netze A / B | 6 | 547 / 493 | 0,53 / 0,50 | 0,43 / 0,43 | 0,15 / 0,17 | 0,28 / 0,30 | 0,19 / 0,20 | **0,27 / 0,90 und 0,22 / 0,86** |

Lesart: (1) Die Chip-Vollendung im Tiling ist ein grosser Posten (Netze 15-26 %
der Episoden, Mensch bei Reihe 6 sogar 40 %) -- Fassung 1 hatte sie als "Rest"
verdeckt. (2) **Eine je blockierte 6er-Reihe wird bei den Netzen nur zu 22-27 %
gelegt, eine nie blockierte zu 86-90 %**; bei Reihe 5 0,23-0,32 gegen
0,76-0,80. Das ist die Zahl, die K3-F begruendet: die Blockade (Praedikat NEIN)
ist der Praediktor dafuer, ob die Reihe ueberhaupt noch ins Raster kommt. (3)
Geraeumt (voll, aber unplatzierbar) werden bei den Netzen 28-30 % der 6er-
Episoden, beim Menschen 21 %, bei der Server-KI 39 %. (4) Der Mensch legt
blockierte 6er trotzdem zu 60 % (Netze 22-27 %) -- er raeumt frei, genau die
Prioritaet, die der Nutzer in par.8.14 beschreibt; die Netze lassen sie liegen.
Vorbehalt fuer den Mensch-Vergleich wie oben (Huellen-Orientierung).

**GEBAUT (Code, 2026-09-06 03:25; UNGETESTET -- kein Rust-Build neben der laufenden
b05-Abnahme; `cargo test` und Wheel im CPU-freien Fenster nach der b03-Abnahme):**
- `envelope.rs`: `row_can_serve_hull` (Praedikat: annehmende ODER plattenlose
  Huellenzelle in der Rasterzeile; die Vorrats-Pruefung "Platte kann noch
  kommen" macht die Engine NICHT, nur die Sonde), `projected_occupancy_flush`
  (Modi 1 und 4, feste Orientierung: NEIN-Reihen legen nichts aufs Brett, Bonus
  `w_flush * k/(r+1) * (r+1)/56`), `envelope_score_flush` (Maximum ueber beide
  Orientierungen wie K3-P2), Zweig in `search_shift_state` nur bei `w_flush > 0`
  (bei 0 exakt die Bestandspfade: bitidentisch), Unit-Test
  `flush_projection_rewards_completing_rows_that_cannot_serve_hull` (Reihe 6
  Rot, K3-P -3/56 gegen K3-F +3/56, halbe Dosis, JA-Fall, plattenloser Fall).
- Knopf: **Spec-PFLICHTFELD `envelope_flush_w` je Seite** (Welle-1-Regel,
  wie `envelope_projection_mode`; anders als K3-P2, dessen `w_slot` nur ein
  Env-Knopf ist -- K3-F braucht die Seite, weil beide Seiten denselben Modus
  fahren koennen), Env-Default `MOSAIC_ENVELOPE_FLUSH_W` 0,0 fuer
  `SearchConfig::from_env`; Registry, `engine_config`, `knobs.md`,
  `freeze_heuristic.py`, `server.py`-Abbildung nachgezogen; Inline-Specs der
  Tests und das Beispiel `rotation_divergence_910002_probe.rs` tragen das Feld.
- **Offen, bewusst:** die lebenden `models/*.spec.json` bekommen das Feld ERST
  nach der b03-Abnahme (`tools/spec_add_field.py envelope_flush_w 0.0`) --
  die laufenden Ketten lesen die Specs bei jedem Start neu, und das alte
  714er-/744er-Wheel lehnt ein unbekanntes Feld hart ab. Bis dahin: KEIN
  Wheel aus HEAD bauen und installieren. Eingefrorene Artefakt-Specs
  bleiben unangetastet (eigenes Wheel).
- **GETESTET UND INSTALLIERT (2026-09-06, 10:06):** `cargo test --release` GRUEN
  (523 Tests, darunter `flush_projection_rewards_completing_rows_that_cannot_serve_hull`),
  Wheel `mosaic_rust-0.1.0-cp314-cp314-win_amd64.whl` (10:06) in die Basis
  installiert, Kontrakt unveraendert `20b442a8164f748d` (w_flush ist kein
  Vertragsbestandteil), `engine_config` traegt `envelope_flush_w` 0,0.
  **Anker-Drift GRUEN** (`anchor_drift_live_wheel_20260906_k3f.json`, 1.763
  Schritte Feld fuer Feld gleich) und **Konservierung GRUEN**
  (`anchor_conservation_artifact_wheel_20260906.json`). Die acht lebenden
  `models/*.spec.json` tragen `envelope_flush_w: 0.0` (`tools/spec_add_field.py`).
  Zwei Bau-Stolperer, behoben: der Regex-Nachzug in den Inline-Test-Specs
  traf einen Spec-String ohne Folgekomma (Feld rutschte in ein `assert!`,
  rustfmt prueft Makro-Inhalte nicht); der bash-PATH braucht die Python-DLL
  in POSIX-Form (`cygpath -u`), sonst STATUS_DLL_NOT_FOUND.
- **EINGETAKTET (2026-09-06, 13:33; Nutzer 13:15: "miss den rauschboden mit, starte mit
  dem champion ... vier arme sind ok"):** `tools/night_k3_knobs_champion.sh`, wartet
  hinter der b06-Abnahme auf freie CPU. Schritt 0: Rauschboden par.12b Punkte 1-2
  (`tools/probes/value_head_reliability_probe.py`: rho je Runde auf frozen_v3
  fuer v23-b01 und die sechs v24-Arme, Block-Bootstrap 36 x 10 mit 1.000
  Ziehungen, B2 gegen das Orakel, Netz-Spannweite). Dann vier Arme am Champion
  (`alphazero_v23-b01_brierbest.onnx` mit Champion-Spec als Kontrolle): K3-P2
  (`k3p2_c10`), K3-F 1,0 (`k3f_w10`), K3-F 0,5 (`k3f_w05`), beide (`k3p2f_w10`),
  je argmax-Instrument @400 (200 Partien, Seed 20260931; Bezug 0,555) und gepaarte
  Arena 2 x 80 mit Logs (Seed 20261014), Spalten- und Kuppel-Bonus-Sonden;
  Kennzahlen Siege, Spalten, Kuppel-Bonus, lange Reihen begonnen/vollendet.
  Erwartet rund 3,7 h CPU. Welches v24-Netz danach nachgezogen wird, entscheidet
  der Nutzer (b05 als Generator spielt ohne K3-P; Kandidat b06 nach Abnahme).
- Messplan (unveraendert par.8.14 oben): K3-P2 allein, K3-F allein, beide,
  am v24-Siegernetz, Kennzahl "offene lange Reihen am Ende" neben Spalten und
  Siegen; Dosis-Vorschlag aus der Messung: `w_flush` 1,0 (die Reihe zaehlt,
  als laege sie in der Huelle) und 0,5 als zweiter Arm -- Nutzer-Entscheid.

**ENTSCHIEDEN (Nutzer 2026-09-06, 00:50, woertlich "bau k3 f nach der
messung"):** Bau ERST nach der Messung. Reihenfolge damit: (1) Tiling-
Geometrie-Sonde um Alter und Haeufigkeit blockierter Reihen 5/6 (Praedikat
NEIN) ergaenzen, Mensch gegen KI, Lauf im naechsten CPU-freien Fenster;
(2) Zahlen hier in par.8.14 registrieren; (3) dann K3-F bauen (Dosis
`w_flush` aus der Messung, nicht geraten).

**GEMESSEN AM CHAMPION v24-b06, Arm K3-F 1,0 (gefahren 2026-09-06, 21:35-22:27, Kette
`night_k3_knobs_b06.sh`; Netz `alphazero_v24-b06_brierbest.onnx` auf beiden Seiten; Arm =
Spec `k3f_w10` (Modus 1, C 1,0, `envelope_flush_w` 1,0), Kontrolle = Champion-Spec (Modus 1,
w_flush 0); Instrument `k3_f10_v24b06.json`, Arena
`paired_arena_env_k3f10_b06_vs_k3p_{first,second}_s14.json`, Sonden `columns_...`,
`points_k3f10_b06_vs_k3p_s14.json`; Auswerter `tools/k3_arm_summary.py f10`):**

| Groesse | K3-F 1,0 | Kontrolle K3-P |
| --- | --- | --- |
| argmax @400, volle Spalten (200 Partien, Seed 20260931) | **0,4625** (KI +-0,066), Punkte 47,6, Strafleiste 5,8 | 0,4975 (`tor2a_v24b06.json`) |
| Arena 2 x 80, Siege | **74 : 86** (Brett 0: 37:43, Brett 1: 37:43; Vorzeichentest p 0,39) | |
| Arena, volle Spalten je Seite (Brett 0 / Brett 1) | 0,600 / 0,532 (SE 0,08) | 0,613 / 0,608 |
| Arena, Punkte | 42,9 / 45,7 | 45,7 / 48,2 (Marge -2,8 / -2,4 gegen den Arm) |
| Kuppel-Bonus je Partie | 3,7 / 3,7 | 3,6 / 4,1 |
| lange Reihen begonnen / vollendet / geraeumt (aus den Records, je Seite) | **4,53 / 2,95 / 0,16** und **4,54 / 3,06 / 0,21** | 4,15 / 2,61 / 0,21 und 4,00 / 2,67 / 0,26 |
| offen am Ende (Herleitung: begonnen - vollendet - geraeumt) | 1,42 / 1,27 | 1,33 / 1,07 |

**Verdikt (Tor 1/2):** K3-F 1,0 traegt am Champion b06 NICHT: weniger Siege (74:86,
nicht signifikant, aber in beiden Richtungen 37:43), Punkte je Seite 2,4-2,8 unter der
Kontrolle, am Instrument -0,035 Spalten (innerhalb der KI), in der Arena in beiden
Richtungen darunter (Brett 1 -0,076, unter einer SE). **Die Mechanik wirkt aber wie
gebaut:** der Arm vollendet je Seite 0,3-0,4 lange Reihen mehr (2,95 / 3,06 gegen
2,61 / 2,67) und raeumt weniger unplatzierbar (0,16 / 0,21 gegen 0,21 / 0,26) -- er
beginnt dafuer auch rund 0,4-0,5 lange Reihen mehr, sodass am Ende NICHT weniger offen
liegen (1,3-1,4 gegen 1,1-1,3). Lesart: bei Dosis 1,0 kauft die Prioritaet "Reihe
freiraeumen" ihre Vollendungen mit Punkten (Aussen-Legen ohne Huellenbeitrag) und mit
Spalten, und der Vorteil "Zeile wieder bespielbar" kommt in der Partie nicht mehr zu
Geld. Kuppel-Bonus unveraendert. Dosis 0,5 und die Kombination mit K3-P2 (par.8.14a)
folgen aus der Kette; C1 (par.12) wird an diesem Arm nicht bewertet (Tor 1/2 negativ).

## par.8.15 HUELLENFORM: gemessene Huelle und zweite Zelle in Zeile 6 (Nutzer 2026-09-06, 23:05)

**Anlass:** K3-F 1,0 am Champion (par.8.14) vollendet mehr lange Reihen, zahlt aber mit
Punkten; Nutzer 22:49: *"das ist eventuell ein allgemeines problem mit der huelle oder
aufgezwungenen knoepfen."* Auf die Frage, welche Huellenform noetig ist, um das zu trennen,
wurden drei Kontrollen vorgeschlagen (gemessene Huelle aus den Logs; Form mit zwei Zellen in
Zeile 6 bei gleichen Kosten; Placebo-Huelle). **Nutzer, woertlich (23:05):** *"ja mach die
gemessene huelle. und ich wuerde sagen wir koennen die form etwas anpassen. du nimmst einfach
die zweite zelle in reihe 6 hinzu. sollte das thema gut entschaerfen. spielt dann auch noch
mit den spezialfliesen zusammen."*

**Hintergrund (par.3, `envelope.rs:44-63`):** die Huelle ist das Dreieck `r + c <= 5`
(links) bzw. `r <= c` (rechts), 21 Zellen, Kosten 56 (Summe r+1), hergeleitet aus den
Fuellraten je Rasterzeile 4,88 / 4,70 / 2,88 / 2,23 / 1,71 / 1,31 -- also aus ZEILENSUMMEN;
die Verteilung innerhalb der Zeile ist nirgends belegt. In Zeile 6 hat das Dreieck genau eine
Zelle ((5,0) bzw. (5,5)); die Reihe passt nur mit einer Farbe, und genau dort waren bei den
Netzen 57-58 % der Episoden blockiert (par.8.14).

### Teil A: Sonde "gemessene Huelle" (reine Log-Arithmetik, Lauf im naechsten CPU-freien Fenster)

`tools/probes/measured_hull_probe.py` (gebaut 2026-09-06, synthetisch getestet):
- Quellen: Server-Logs Mensch gegen KI (`static/log/game_*.log`, 22 Partien mit Endwertung
  laut Verzeichnis) und Arena-Artefakte mit Logs (`paired_arena_env_*_s14.json`: b06 Tor 2b
  gegen b01 und die Knopf-Arme am Champion, je Seite mit Spec-Etikett). Endzustand je Partie
  per Replayer (`analyze_game_log.run`, wie `tiling_geometry_probe.py`).
- Je Seite: Belegung des 6x6-Rasters am Spielende (`triangle_hull_coverage_probe.occupancy`),
  Orientierung = kleinere Dreiecks-Abweichung, rechts-orientierte Bretter an der senkrechten
  Achse gespiegelt (c -> 5-c, wie par.3: die zwei Huellen sind Spiegelbilder ueber die
  Spalten-Achse). Dann Fuellhaeufigkeit je Zelle, Gruppen Mensch / KI / Netz je Spec /
  Gewinner / Verlierer / alle.
- **Gemessene Huelle** = die Zellmenge mit maximaler Summe der Fuellhaeufigkeit unter der
  Kostenschranke 56 (exakter 0/1-Rucksack ueber 36 Zellen, Kosten r+1), dazu dieselbe
  Rechnung bei 62 (= Dreieck plus eine Zelle in Zeile 6). Bericht: Ueberdeckung mit dem
  Dreieck, welche Zellen hinzukommen und wegfallen, Haeufigkeit der Zeile-6-Zellen (5,0),
  (5,1), (5,2) und der Zeile-5-Zellen, P((5,1) belegt | (5,0) belegt), Zeilensummen gegen
  die par.3-Raten als Plausibilitaetspruefung.
- **Lesart (vorab):** kommt bei 56 das Dreieck heraus (>= 19 von 21 Zellen gleich), ist die
  Form nicht das Problem, und Teil B ist ein Arm ohne Datenrueckhalt. Liegt (5,1) in der
  62er-Huelle oder verdraengt (5,1) eine Dreieckszelle schon bei 56, stuetzt die Messung die
  Nutzer-Form. Kein Tor, ein Richtwert; Mensch-Zahlen mit dem Vorbehalt aus par.8.14
  (Orientierung des Menschen ist nicht huellengetrieben).

### Teil B: Huellenform mit zweiter Zelle in Zeile 6, als KNOPF (nicht als stille Aenderung)

**Nutzer-Form:** Dreieck plus die zweite Zelle der Rasterzeile 6, links (5,1), rechts (5,4);
22 Zellen, Kosten 62. Nichts faellt weg (Nutzer: "einfach hinzu").

**Bauform (Koordinator-Entscheid, Begruendung unten):** `MOSAIC_ENVELOPE_HULL_FORM`, 1 =
Dreieck (Default, bitidentisch), 2 = Nutzer-Form; **Spec-Pflichtfeld je Seite
`envelope_hull_form`** (Welle-1-Regel wie `envelope_projection_mode`), Registry,
`engine_config`, `knobs.md`, `server.py`, `freeze_heuristic.py`, `claude_play.py`, Inline-
Test-Specs, Beispiel; lebende Specs bekommen das Feld im Bau-Fenster per
`tools/spec_add_field.py envelope_hull_form 1`. Wirksam im Such-Term (e) auf allen
Projektions-Modi (Orientierungswahl, Abweichung, Anteile, Platzhalter K3-P2, Freiraeumen
K3-F, Normierung 56 -> 62). Der Tiling-Zweig (d) und der Huellen-Bauer (`plate_builder.rs`,
Modus 8) bleiben auf dem Dreieck (beide nicht im Champion aktiv; Nachzug als eigener Schritt,
wenn Teil B traegt). Warum Knopf statt Aenderung: Champion `v24-b06`, sein Elo-Knoten und
der Tor-2a-Bezug 0,4975 sind mit dem Dreieck gemessen; eine stille Formaenderung wuerde
jede Knopf-Messung ab morgen gegen einen anderen Bezug laufen lassen (Regel: Tor-Aenderungen
werden registriert, nie still). Als Arm ist die Form gegen das Dreieck messbar wie die
K3-Arme; traegt sie, wird sie Champion-Spec wie K3-P (par.11).

**Messung (nach dem Bau, exklusiv; Muster par.8.11a):** Arm = Champion-Spec mit
`envelope_hull_form` 2 gegen Champion-Spec (Form 1) am selben Netz, argmax-Instrument @400
(200 Partien, Seed 20260931, Bezug 0,4975) und gepaarte Arena 2 x 80 (Seed 20261014, Logs);
Kennzahlen Siege, Punkte, volle Spalten, Kuppel-Bonus, lange Reihen begonnen/vollendet/
geraeumt, **dazu die Blockade-Quote der Reihe 6 aus der Reihen-Alter-Sonde (par.8.14,
Praedikat mit der jeweiligen Huellenform)** -- das ist die Groesse, die die Form direkt
bewegen soll. Danach K3-F 0,5 auf der neuen Form als Kreuzarm, falls K3-F 0,5 allein
(par.8.14) nicht traegt. **Zusammenspiel mit K5** (`special_tile_yield` par.9): mit zwei
Huellenzellen in Zeile 6 hat das Spezialfeld zwei Kandidatenplaetze statt einem; K5 bekommt
die Form als Parameter, Bau nach den K3-Armen wie registriert.

**Reihenfolge:** Teil A und `cargo test`/Wheel/Anker fuer Teil B im CPU-freien Fenster nach
der Knopf-Kette (rund 00:10), Code fuer Teil B vorher (Subagent, ohne Build). Dann Messung
Teil B (rund 50 min) VOR den neun Partien oder danach -- Nutzer-Entscheid, sonst danach.

**GEMESSEN AM CHAMPION v24-b06, Arm K3-F 0,5 (gefahren 2026-09-06, 22:27-23:20; Arm = Spec
`k3f_w05` (`envelope_flush_w` 0,5), sonst wie oben; Instrument `k3_f05_v24b06.json`, Arena
`paired_arena_env_k3f05_b06_vs_k3p_{first,second}_s14.json`; Auswerter `k3_arm_summary.py f05`):**

| Groesse | K3-F 0,5 | Kontrolle K3-P |
| --- | --- | --- |
| argmax @400, volle Spalten (200 Partien, Seed 20260931) | **0,5450** (KI +-0,071), Punkte 49,2, Strafleiste 5,6 | 0,4975 (`tor2a_v24b06.json`) |
| Arena 2 x 80, Siege | **77 : 83** (Brett 0: 40:40, Brett 1: 37:43; Vorzeichentest p 0,69) | |
| Arena, volle Spalten je Seite (Brett 0 / Brett 1) | **0,487 / 0,525** (SE 0,08) | 0,675 / 0,600 |
| Arena, Punkte | 44,2 / 42,9 | 45,9 / 47,0 (Marge -1,7 / -4,2 gegen den Arm) |
| Kuppel-Bonus je Partie | 3,8 / 3,7 | 3,6 / 3,9 |
| lange Reihen begonnen / vollendet / geraeumt (Records, je Seite) | 4,38 / 2,83 / 0,19 und 4,54 / 3,01 / 0,26 | 4,29 / 2,81 / 0,33 und 3,94 / 2,56 / 0,19 |
| offen am Ende (Herleitung) | 1,36 / 1,27 | 1,15 / 1,19 |

**Verdikt (Tor 1/2):** K3-F 0,5 traegt am Champion b06 NICHT: Siege gleichauf bis leicht
dagegen (77:83), Punkte 1,7-4,2 je Seite darunter, und in der Arena liegen die vollen
Spalten in BEIDEN Richtungen unter der Kontrolle (Brett 0 -0,19, mehr als zwei SE). Das
argmax-Instrument (beide Seiten K3-F 0,5) zeigt dagegen +0,0475 ueber dem Bezug (innerhalb
der KI +-0,071) -- Instrument und Arena widersprechen sich hier in der Richtung; die Arena
(Arm gegen Kontrolle am selben Netz) ist das Mass von Tor 2b, das Instrument das von Tor 2a.
Die Reihen-Wirkung ist bei halber Dosis nur noch in einer Richtung sichtbar (vollendet
3,01 gegen 2,56 auf Brett 1, 2,83 gegen 2,81 auf Brett 0). Damit ist K3-F in beiden Dosen
am Champion negativ; als Such-Knopf allein ist es kein Rezept. Weiterverfolgt wird es (a)
als Erzeugungs-Knopf (`PREREG_v25_window.md` par.10, Nutzer 22:45) und (b) auf der Huellenform
mit zweiter Zelle in Zeile 6 (par.8.15 Teil B), weil die Blockade der Reihe 6 an der
Ein-Zellen-Spitze des Dreiecks haengt. Kombination K3-P2 + K3-F 1,0 (par.8.14a) laeuft.

### par.8.14a KOMBINATION K3-P2 + K3-F 1,0 AM CHAMPION v24-b06 (gefahren 2026-09-06/07, 23:20-00:22; Arm = Spec `k3p2f_w10`: Modus 4, w_slot 0,5, `envelope_flush_w` 1,0; Kontrolle Champion-Spec; Instrument `k3_p2f10_v24b06.json`, Arena `paired_arena_env_k3p2f10_b06_vs_k3p_{first,second}_s14.json`; Auswerter `k3_arm_summary.py p2f10`)

| Groesse | K3-P2 + K3-F 1,0 | Kontrolle K3-P |
| --- | --- | --- |
| argmax @400, volle Spalten (200 Partien, Seed 20260931) | **0,4400** (KI +-0,064), Punkte 46,7, Strafleiste 5,8 | 0,4975 (`tor2a_v24b06.json`) |
| Arena 2 x 80, Siege | **69 : 91** (Brett 0: 33:47, Brett 1: 36:44; Vorzeichentest p 0,10) | |
| Arena, volle Spalten je Seite (Brett 0 / Brett 1) | 0,412 / 0,487 (SE 0,08) | 0,512 / 0,537 |
| Arena, Punkte | 40,4 / 43,1 | 46,1 / 45,1 (Marge -5,7 / -1,9 gegen den Arm) |
| Arena, Strafleiste | 12,6 / 12,0 | 9,3 / 10,9 |
| Kuppel-Bonus je Partie | 3,1 / 3,7 | 2,9 / 3,6 |
| lange Reihen begonnen / vollendet / geraeumt (Records, je Seite) | 4,53 / **3,04** / 0,25 und 4,42 / **3,12** / 0,19 | 4,15 / 2,45 / 0,31 und 3,98 / 2,36 / 0,31 |

**Verdikt (Tor 1/2):** die Kombination ist der schwaechste der vier Arme: 69:91, Punkte bis
5,7 je Seite darunter, Strafleiste 1-3 Steine hoeher, Spalten in beiden Richtungen und am
Instrument (-0,0575, am Rand der KI) darunter. Die Reihen-Mechanik ist am staerksten
sichtbar (vollendet +0,6 / +0,8 je Seite), und sie kostet am meisten. Die Effekte von K3-P2
und K3-F addieren sich in den Kosten, nicht im Nutzen.

**Bilanz der vier Knopf-Arme am Champion v24-b06 (par.8.11a, 8.14, 8.14a):** K3-P2 71:89,
K3-F 1,0 74:86, K3-F 0,5 77:83, beide 69:91 -- kein Arm gewinnt, keiner haelt die Spalten
der Kontrolle. Der Champion-Knopf bleibt K3-P (Modus 1, C 1,0) allein. Die Reihen-
Vollendung laesst sich per Such-Knopf erzwingen (+0,3 bis +0,8 je Seite), wird aber in
jeder Dosis mit Punkten bezahlt; Konsequenz und Nutzer-Lesart in `PREREG_v25_window.md`
par.10 (Such-Knopf als Verstaerker, nicht als Lehrer; K3-F als Erzeugungs-Kandidat) und
par.8.15 (Huellenform als naechster Arm). Rauschboden-Bezug: C1 (par.12) wird an keinem
der vier Arme bewertet, weil alle an Tor 1/2 scheitern (Regel par.12b).

### par.8.15a ERGEBNIS TEIL A: die gemessene Huelle (gefahren 2026-09-07, 00:26-00:28, 124 s; `tools/probes/measured_hull_probe.py`, `measured_hull_probe.json`)

502 Partien = 1.004 Seiten: 22 Server-Partien (Mensch gegen KI) und sechs b06-Arena-Artefakte
(Tor 2b gegen b01, K3-P2-Arm, K3-F-1,0-Arm; je Seite mit Spec-Etikett). Endbrett je Seite,
Orientierung nach kleinerer Dreiecks-Abweichung (links 475 von 492 bei den Gewinnern),
rechts an der senkrechten Achse gespiegelt. "Gemessene Huelle" = Zellmenge mit maximaler
Summe der Fuellhaeufigkeit unter Kostenschranke (exakter Rucksack, Kosten r+1).

| Gruppe | Seiten | Huelle bei Kosten 56: gleich mit Dreieck | hinzu / weg | Huelle bei 62: hinzu / weg | (5,1) drin | (5,0) | (5,1) | P((5,1) \| (5,0)) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Mensch | 22 | 20 / 21 | (1,5) / (2,3) | **(1,5), (5,1) / (2,3)** | **ja** | **0,955** | **0,909** | **0,952** |
| Server-KI | 22 | 20 / 21 | (1,5), (2,4) / (5,0) | (1,5), (2,4), (2,5), (3,4) / (5,0) | nein | 0,318 | 0,136 | -- |
| Netz v24-b06 Champion-Spec | 320 | 20 / 21 | (1,5) / (2,3) | (1,5), (2,5) / -- | nein | 0,616 | 0,362 | 0,528 |
| Netz mit K3-F 1,0 | 160 | 19 / 21 | (1,5), **(5,1)** / (2,3), (5,0) | (1,5), **(5,1)** / (2,3) | **ja** | 0,500 | **0,525** | 0,637 |
| Netz v23-b01 Champion-Spec | 320 | 20 / 21 | (1,5), (2,5) / (5,0) | (1,5), (2,5) / -- | nein | 0,622 | 0,444 | -- |
| alle | 1.004 | 20 / 21 | (1,5) / (2,3) | (1,5), (2,5) / -- | nein | 0,598 | 0,424 | 0,595 |
| Gewinnerseiten | 492 | 20 / 21 | (1,5) / (2,3) | (1,5), (2,5) / -- | nein | 0,687 | 0,516 | -- |

**Befund 1: die Dreiecksform ist bestaetigt, nicht widerlegt.** Bei Kosten 56 deckt sich die
gemessene Huelle in 20 von 21 Zellen mit dem Dreieck; getauscht wird durchgaengig (2,3) gegen
(1,5), also eine Zelle innerhalb der oberen Zeilen. Die Zeilensummen (alle: 4,53 / 4,59 /
3,00 / 2,38 / 1,79 / 1,29) reproduzieren die par.3-Raten (4,88 / 4,70 / 2,88 / 2,23 / 1,71 /
1,31) auf 0,1 bis 0,35 genau. Die Herleitung aus Zeilensummen hat also auch innerhalb der
Zeile getroffen.

**Befund 2: die zweite Zelle der Zeile 6 ist MENSCH-Verhalten, nicht Netz-Verhalten.** Der
Mensch belegt (5,0) zu 0,955 und (5,1) zu 0,909 und hat, wenn (5,0) liegt, in 95 % der
Partien auch (5,1) -- seine 62er-Huelle enthaelt (5,1). Die Netze belegen (5,0) zu 0,62 und
(5,1) nur zu 0,36 (bedingt 0,53); ihr Rucksack kauft bei 62 lieber (2,5) in Zeile 3
(Kosten 3) als (5,1) (Kosten 6). Der Mensch baut die linken zwei Spalten praktisch voll
(Spalte 0: 1,00/1,00/1,00/0,95/0,95/0,95; Spalte 1: 1,00/1,00/0,86/0,91/1,00/0,91), die
Netze fallen nach unten ab (Spalte 0: 0,97 bis 0,62; Spalte 1: 0,97 bis 0,36).
**Damit ist die Nutzer-Form ein ZIEL, keine Beschreibung des Ist-Zustands** -- sie bildet
ab, was der Mensch tut und die Netze nicht. Das ist genau die Rolle, die K3-P fuer die
Spalten hatte, und der Grund, sie als Knopf zu messen statt sie aus der Messung abzuleiten.

**Befund 3: K3-F 1,0 verschiebt die Endbretter messbar in die Nutzer-Form.** Der einzige
Netz-Arm, dessen gemessene 62er-Huelle (5,1) enthaelt, ist der mit K3-F: (5,1) 0,525 gegen
0,362 der Kontrolle, (5,0) dafuer 0,500 gegen 0,616. Der Knopf verlagert also Masse von der
Spitze auf das Paar -- genau die Mechanik, die par.8.14 beschreibt. Er hat es in der Arena
nur mit Punkten bezahlt. Die Form ohne den Knopf zu geben ist der naechste Arm (Teil B).

**Folgerung fuer Teil B (keine Aenderung am Plan):** die Form 2 wird gemessen wie
registriert; die 56er-Rechnung liefert zusaetzlich einen Kandidaten fuer eine dritte Form
(Dreieck ohne (2,3), dafuer (1,5) -- kostenneutral, 21 Zellen), der hier NICHT gebaut wird.
Vorbehalt: die Mensch-Zahlen stammen aus 22 Partien gegen wechselnde KI-Staerken, und die
Rucksack-Rechnung optimiert die Haeufigkeitssumme, nicht den Punktertrag.

### par.8.15b ERGEBNIS TEIL B: Huellenform 2 am Champion v24-b06 -- der erste Arm, der traegt (gefahren 2026-09-07, 00:55-01:49, `tools/hull_form_arm.sh`)

Netz `alphazero_v24-b06_brierbest.onnx` auf beiden Seiten; Arm = Spec `hullform2` (Champion-Spec
plus `envelope_hull_form` 2, sonst zeichengleich), Kontrolle = Champion-Spec (Form 1).
Instrument `k3_hull2_v24b06.json`, Arena `paired_arena_env_k3hull2_b06_vs_k3p_{first,second}_s14.json`,
Sonden `columns_...`, `points_...`, `tiling_geometry_hull2_v2.json`; Auswerter `k3_arm_summary.py hull2`.

| Groesse | Huellenform 2 | Kontrolle (Dreieck) |
| --- | --- | --- |
| argmax @400, volle Spalten (200 Partien, Seed 20260931) | **0,5725** (KI +-0,071), Punkte 48,7, Strafleiste 5,8 | 0,4975 (`tor2a_v24b06.json`) |
| Arena 2 x 80, Siege | **85 : 75** (Brett 0: 46:34, Brett 1: 39:41; Vorzeichentest p 0,48) | |
| Arena, volle Spalten je Seite (Brett 0 / Brett 1) | **0,787 / 0,700** (SE 0,090) | 0,625 / 0,550 (SE 0,086 / 0,087) |
| Arena, Punkte | 49,5 / 45,5 | 47,5 / 46,2 (Marge +2,0 / -0,8) |
| **Kuppel-Bonus je Partie** | **4,7 / 4,6** | 3,8 / 3,6 |
| lange Reihen begonnen / vollendet / geraeumt | 4,53 / **2,99** / 0,20 und 4,51 / **3,01** / 0,34 | 4,09 / 2,71 / 0,17 und 4,12 / 2,55 / 0,26 |
| offen am Ende (Herleitung) | 1,34 / 1,16 | 1,21 / 1,31 |

**Verdikt: der erste positive Arm der Knopf-Kette.** Alle vier vorherigen Arme (K3-P2 71:89,
K3-F 1,0 74:86, K3-F 0,5 77:83, beide 69:91) lagen bei den Siegen UND den Spalten unter der
Kontrolle. Die Huellenform 2 dreht beides:

1. **Volle Spalten in BEIDEN Richtungen deutlich darueber**: +0,162 und +0,150. Das ist die
   Groesse, um die die ganze Kampagne gefuehrt wird, und der erste Knopf, der sie hebt statt
   sie zu kosten. Vorbehalt zur Signifikanz: die Standardfehler je Seite sind rund 0,09, die
   Differenz zweier Seiten traegt damit rund 0,125 -- die Einzelrichtung ist NICHT
   signifikant, aber beide Richtungen zeigen gleich stark in dieselbe Richtung, und der
   Rauschboden par.12b Punkt 3 nennt fuer die Block-SD der Spalten eine Spannweite von
   0,23 bis 0,46 ueber identische Aufbauten (Verhaeltnis 2,0).
2. **Kuppel-Bonus +0,9 bis +1,0 je Partie** (4,7/4,6 gegen 3,8/3,6). Das ist der groesste
   Sprung dieser Groesse in der ganzen Generation -- die sechs v24-Arme lagen alle zwischen
   3,5 und 4,3 (`special_tile_yield` par.9), der Mensch bei 8,9. **Mechanisch erwartbar:**
   die zweite Huellenzelle in Zeile 6 gibt der Spezialplatte einen zweiten Zielplatz, und
   genau das war die Begruendung fuer K5 (par.9 Punkt 1 dort). Die Form liefert also einen
   Teil dessen, wofuer K5 gebaut werden sollte, ohne eigenen Term.
3. **Lange Reihen vollendet +0,28 bis +0,46** je Seite, ohne den Punktepreis, den K3-F dafuer
   zahlte. Die Reihe 6 passt jetzt mit zwei Farben in die Huelle statt mit einer.
4. **Siege 85:75, nicht signifikant** (p 0,48), aber erstmals auf der richtigen Seite; Punkte
   in einer Richtung +2,0, in der anderen -0,8.
5. **Instrument +0,075** gegen Bezug 0,4975 -- knapp ueber der eigenen KI von 0,071, also am
   Rand der Aufloesung, und in derselben Richtung wie die Arena. Bei den vier
   Vorgaenger-Armen widersprachen sich Instrument und Arena regelmaessig (K3-F 0,5:
   Instrument +0,048, Arena -0,19).

**Was NICHT belegt ist, ausdruecklich:** die Siege. 85:75 ist ein Zufallsbefund im Sinne der
Projekt-Strenge (n >= 150 Paare ODER Replikation, `generation_loop.md`), und die
Spalten-Differenz je Einzelrichtung liegt unter ihrem Standardfehler. Der Befund traegt, weil
DREI unabhaengige Groessen (Spalten, Kuppel-Bonus, Reihen-Vollendung) in beiden Richtungen
gleichsinnig zeigen -- nicht weil eine davon fuer sich signifikant waere.

**Ein Messfehler im eigenen Aufbau, benannt:** die Reihen-Alter-Sonde
(`tiling_geometry_hull2_v2.json`) rechnet ihr Blockade-Praedikat mit der DREIECKS-Huelle
(Python-Nachbau in `tiling_geometry_probe.py`), sie kennt Form 2 nicht; ausserdem mischt der
Lauf ueber beide Arena-Richtungen Arm und Kontrolle je Seitenname. Ihre Zahlen (Reihe 6 je
blockiert 0,69 / 0,67) sind darum fuer den ARM-Vergleich unbrauchbar und stehen hier nur als
Kontext. Wer die Blockade-Wirkung der Form messen will, muss das Praedikat der Sonde um die
Form erweitern -- registriert als Nacharbeit, nicht gemacht.

**Naechster Schritt (Vorschlag, Nutzer-Entscheid):** Replikation mit einem zweiten Seed
(20261013, rund 28 min) -- das ist die Champion-Strenge und der billigste Weg, aus einem
gleichsinnigen Dreiklang einen Beleg zu machen. Traegt sie, ist die Form ein Kandidat fuer
die Champion-Spec (wie K3-P am 2026-09-04) und fuer die v25-Erzeugung
(`PREREG_v25_window.md` par.11 E). Danach erst K5, weil die Form einen Teil seiner Wirkung
schon liefert und der Baustein sonst gegen einen bewegten Bezug gemessen wuerde.

### par.8.15c REPLIKATION DER HUELLENFORM, Seed 20261013 (gefahren 2026-09-07, 05:37-06:00)

Gleicher Aufbau wie par.8.15b, nur der Basis-Seed wechselt (20261013 statt 20261014).
Gefahren unter dem NEUEN Wheel (alle sechs Bausteine, Kontrakt unveraendert
20b442a8164f748d, Anker beidseitig gruen).

| Groesse | Huellenform 2 | Kontrolle (Dreieck) |
| --- | --- | --- |
| Arena 2 x 80, Siege | **92 : 68** (Brett 0: 42:38, Brett 1: 50:30; p 0,069) | |
| volle Spalten je Seite | **0,838 / 0,863** | 0,613 / 0,350 |
| Punkte | 49,0 / 49,5 | 45,6 / 43,2 |
| Kuppel-Bonus je Partie | **4,5 / 5,0** | 3,4 / 2,3 |

**Gepoolt ueber beide Seeds (320 Paare): 177 : 143, p = 0,065.** Die Siege bleiben damit
knapp unter der Signifikanz, aber die Richtung ist ueber zwei unabhaengige Seeds und vier
Arena-Richtungen konstant.

**Die Spalten sind der harte Teil des Befunds.** Vier Richtungen, vier Mal darueber:
0,787 / 0,700 (Seed 14) und 0,838 / 0,863 (Seed 13) gegen 0,625 / 0,550 und 0,613 / 0,350.
Die groesste Einzeldifferenz (0,863 gegen 0,350) betraegt mehr als das Doppelte und liegt
weit ausserhalb der Block-SD-Spannweite identischer Aufbauten (0,23 bis 0,46, par.12b
Punkt 3). Ebenso der Kuppel-Bonus: 4,5 bis 5,0 gegen 2,3 bis 3,4 -- der Wert von 5,0 ist der
hoechste, der in dieser Kampagne je fuer ein Netz gemessen wurde (Mensch 8,9, alle
v24-Arme 3,5 bis 4,3).

**Verdikt:** Die Huellenform 2 ist der erste Baustein seit K3-P, der Spalten HEBT statt sie
zu kosten, und der einzige, der zugleich den Kuppel-Bonus deutlich bewegt. Champion-Strenge
im Sinne von `generation_loop.md` (zwei unabhaengige Seeds) ist fuer die SPALTEN erfuellt,
fuer die SIEGE nicht (p 0,065 gepoolt). **Konsequenz, Nutzer-Entscheid:** entweder als
Champion-Spec-Kandidat behandeln wie K3-P am 2026-09-04 (dann braucht es ein Gating mit
SPRT gegen den Champion, rund 1,2 h), oder direkt in die v25-Erzeugung nehmen und die
Staerke-Frage dort mitmessen.

**Nebenbefund:** dieser Lauf ist zugleich der Praxis-Nachweis fuer die Log-Aenderungen
dieser Nacht -- die Arena-Logs tragen die neue Pass-Zeile, das Symbol 🎴 und die
Chip-Angabe, und die Spalten-Sonde hat beide Artefakte ohne Divergenz replayt
(`columns_*_s13.json`, Verdikt GRUEN).

### par.8.15d VORAB: wie der Spec-Entscheid zur Huellenform gelesen wird (2026-09-07, 10:02, VOR den K5-Zahlen)

**Anlass:** der Entscheid wiegt seit dem Kampagnen-Beschluss vom 2026-09-07 schwerer als ein
gewoehnlicher Knopf-Entscheid. `PREREG_v25_window.md` par.18 friert die Spec fuer drei
Generationen ein; was jetzt hineingeht, bleibt bis v27 drin.

**Der Fallstrick, der vorher benannt gehoert.** `tools/paired_gating.py` faehrt SPRT mit
H1 p = 0,65 (`SPRT_P1`, Zeile 161). Das ist ein Test auf DEUTLICH staerker. Die Huellenform
liegt gepoolt bei 177:143, also 55,3 Prozent. Ein SPRT gegen 0,65 wird bei diesem wahren
Wert innerhalb von 200 Paaren sehr wahrscheinlich KEIN Verdikt oder H0 liefern -- und wer
das als "die Form ist widerlegt" liest, hat den Test falsch herum gelesen.

**Die Praezedenz sagt genau das** (par.10a, K3-P): die Replikation der K3-P-Kante lag bei
**221:179 = 55,3 Prozent**, exakt auf dem Niveau der Huellenform, ueber 200 Paare, **SPRT
ohne Entscheid (LLR +1,36)**. Getragen hat den Entscheid nicht das SPRT, sondern der
gepoolte Vorzeichentest (p 0,003 ueber 225 Paare) und das gepaarte KI, das die Null knapp
ausschloss. K3-P ist heute Champion-Spec.

**Der Unterschied, der nicht verschwiegen wird:** K3-P hatte bei der Aufnahme 450 Partien
Beleg, die Huellenform hat 320. Ihr Vorzeichentest steht bei p 0,065 und ist damit NICHT
auf dem Niveau, auf dem K3-P aufgenommen wurde. Genau diese Luecke schliesst das Gating.

### Vorab festgelegte Lesart (Superioritaet und Unbedenklichkeit getrennt)

Die Huellenform wird nicht als Staerke-Knopf begruendet, sondern als **Spalten-Knopf**: sie
ist der erste Baustein seit K3-P, der volle Spalten HEBT statt sie zu kosten (vier von vier
Richtungen, groesste Differenz 0,863 gegen 0,350). Der Leitstern verlangt spalten- UND
siegverstaerkend; fuer die Aufnahme in die Spec muss sie also die Spalten heben und die
Siege NICHT kosten.

| Befund nach dem Gating | Folge |
| --- | --- |
| Spalten in mindestens 3 von 4 Richtungen ueber der Kontrolle **und** gepoolte Siegquote nicht signifikant unter 50 % | **Aufnahme in die Spec**, als Spalten-Knopf ohne Staerke-Anspruch |
| zusaetzlich Vorzeichentest ueber alle Seeds p < 0,05 | Aufnahme **und** als Staerke-Gewinn ausgewiesen |
| gepoolte Siegquote signifikant unter 50 % **oder** Spalten kippen | **abgelehnt**, Spec bleibt beim Dreieck |

**Die Schwaeche dieser Regel, ausdruecklich benannt:** eine Unbedenklichkeits-Regel kann
etwas aufnehmen, das gar nichts tut. Der Waechter dagegen ist das Spalten-Kriterium -- es
ist eine POSITIVE Anforderung, keine blosse Abwesenheit von Schaden. Ohne den
Spalten-Befund traegt die Regel nicht.

**Aufbau:** `tools/gate_hull_form_spec.sh` (gebaut 2026-09-07), 200 Paare Deckel, @400,
Blockgroesse 5, **Seed 20261015** -- ein DRITTER Seed, weil 20261014 und 20261013 die
beiden Arm-Messungen tragen. Kosten nach der K3-P-Praezedenz rund 1,2 h.

**Welcher Arm gefahren wird, entscheidet K5** (`PREREG_special_tile_yield.md` par.9a):
haelt K5 den Kuppel-Bonus und hebt ihn weiter, ohne Siege oder Spalten zu kosten, ist der
Kandidat `models/hullform2_k5w10.spec.json`; sonst `models/hullform2.spec.json`. Nur EIN
Kandidat wird gegatet -- zwei waeren zwei Faktoren und die doppelte Rechenzeit.

### par.8.15e VERDIKT: die Huellenform besteht, mit Staerke-Anspruch (Gating 2026-09-07, 14:37-15:44)

Gefahren nach par.8.15d: `tools/gate_hull_form_spec.sh`, `hullform2.spec.json` gegen die
Champion-Spec am SELBEN Netz, **dritter Seed 20261015**, Deckel 200 Paare, @400,
Blockgroesse 5, threads 10, exklusiv. Einfaktorialitaet vor dem Lauf belegt
(`envelope_hull_form`).

| Messung | Arm : Champion | Quote | Vorzeichentest |
| --- | --- | --- | --- |
| Arm-Arena Seed 20261014 (par.8.15b) | 85 : 75 | 0,531 | p 0,477 |
| Arm-Arena Seed 20261013 (par.8.15c) | 92 : 68 | 0,575 | p 0,069 |
| **Gating Seed 20261015** | **214 : 186** | **0,535** | p 0,177 |
| **gepoolt, 3 Seeds, 720 Partien** | **391 : 329** | **0,543** | **p 0,0229** |

**Gepoolte Siegquote 0,543, 95%-KI [0,507; 0,579] -- das Intervall schliesst 0,5 AUS.**
Gepaarte Differenz des Gatings +0,140, KI [-0,054; +0,334]. Der SPRT lief in den Deckel
ohne Entscheid, genau wie in par.8.15d vorhergesagt: gegen eine Alternativhypothese von
0,65 kann eine wahre Quote um 0,54 kein Verdikt erzeugen. Wer das SPRT allein liest, liest
den Test falsch herum.

**Damit ist die ZWEITE Zeile der Vorab-Tabelle erfuellt** (par.8.15d): Spalten in vier von
vier gemessenen Richtungen ueber der Kontrolle, Siegquote nicht unter 50 %, UND
Vorzeichentest ueber alle Seeds unter 0,05. **Aufnahme in die Spec, und als
Staerke-Gewinn ausgewiesen** -- nicht nur als Spalten-Knopf.

**Einordnung an der Praezedenz:** K3-P wurde bei 259:191 = 0,576 ueber 450 Partien
(p 0,003) aufgenommen. Die Huellenform liegt bei 0,543 ueber 720 Partien (p 0,023) --
schwaecher im Effekt, breiter im Beleg. Sie ist damit die erste Spec-Aenderung seit K3-P,
die den Champion nachweislich schlaegt.

**Vorbehalt, der genannt gehoert:** die drei Zeilen stammen aus ZWEI Werkzeugen
(`paired_arena_env_ab` fuer die beiden Arm-Arenen, `paired_gating` fuer das Gating). Beide
sind gepaart, @400, gleiches Netz, nur die Spec unterscheidet sich; die Poolung ist
verteidigbar, aber sie ist eine Poolung ueber Aufbauten, nicht ueber Wiederholungen
desselben Aufbaus. Das Gating allein traegt den Staerke-Anspruch NICHT (p 0,177).

**Nicht getan, weil es die Leiter veraendert:** eine Elo-Kante fuer die Huellenform ist
nicht eingetragen. `paired_gating` schlaegt den Befehl vor; ob eine Spec-Variante einen
eigenen Leiterknoten bekommt, ist ein Nutzer-Entscheid (Praezedenz: die K3-P-Kante wurde
eingetragen).

### par.8.15f AUFGENOMMEN als EIGENE Entitaet `v24-b07` (Nutzer-Freigabe 2026-09-07 "rein in die spec", Namensregel vom selben Tag)

**Erster Anlauf war falsch und ist zurueckgenommen.** Der Koordinator hat die beiden Felder
zunaechst IN `models/v24-b06_brierbest.spec.json` geschrieben. Nutzer dazu: *"tja jetzt
weisst warum ich eigentlich immer eigene bxx nummern wollt. damit sowas nicht passiert."*
Der Einwand trifft: ein Champion ist Modell PLUS Spec, also haette derselbe Name
`v24-b06` -- der Name an einem Elo-Knoten mit 1309 und an jedem Artefakt dieser Nacht --
ploetzlich einen anderen Spieler bezeichnet. Die b06-Spec ist auf ihren Messzustand
zurueckgesetzt (`envelope_hull_form: 1`, `special_row6_w: 0.0`, geprueft).

**Die neue Konfiguration heisst `v24-b07`** und ist selbsttragend:

| Artefakt | Inhalt |
| --- | --- |
| `models/alphazero_v24-b07_brierbest.onnx` | **bytegleiche Kopie** von b06 (SHA-256-Praefix `3a8e2bc1580ed876`, geprueft) |
| `models/v24-b07_brierbest.spec.json` | b06-Spec plus `envelope_hull_form: 2` und `special_row6_w: 1.0`; **inhaltsgleich mit dem gemessenen Arm** `hullform2_k5w10.spec.json`, nach dem Schreiben gegengeprueft |

**b07 hat KEINE eigene `.pth`.** Sie waere eine Luege: b07 ist kein Trainingsblock, sondern
dieselben Gewichte unter anderer Spec. Wer die Gewichte trainieren will, nimmt b06.

**Die Belege, die an b07 haengen** (alle gegen b06 mit seiner eigenen Spec gemessen):
Huellenform 391:329 ueber drei Seeds, p 0,023, KI der Siegquote [0,507; 0,579]; K5
siegneutral ueber 500 Partien; Instrument 0,6900 volle Spalten gegen 0,4975 des Champions.

**Der eingefrorene Champion ist unberuehrt.** `models/frozen_champions/v24-b06/` traegt eine
eigene `spec.json` plus den Inhalt im Manifest (geprueft); sein Spec-Inhalt kennt die beiden
Felder gar nicht und spielt auf den Defaults. Das ist richtig: er ist der Beleg dessen, was
gemessen wurde.

### Was daraus folgt und noch offen ist

1. **Elo-Knoten `v24-b07`.** Die Kante gegen b06 ist gemessen (214:186 aus dem Gating,
   Seed 20261015). Eintragen aendert die Leiter und ist **Nutzer-Entscheid**; der Befehl
   waere `python tools/elo_tracker.py add --player-a v24-b07 --sims-a 400 --player-b
   v24-b06 --sims-b 400 --wins-a 214 --wins-b 186 --n 400`.
2. **Paritaets-Fixture.** `docs/promotion_checklist.md` 5d verlangt sie bei jedem
   CHAMPION-Wechsel. Ob b07 einer ist -- gleiche Gewichte, andere Spec --, ist in der
   Checkliste nicht vorgesehen. Die Fixture prueft die DEFAULT-Knopfstellung, und die hat
   sich nicht bewegt. **Ungeprueft; vor dem naechsten Push zu klaeren.**
3. **v25 erzeugt mit b07**, nicht mit b06. Die Befehle in `PREREG_v25_window.md` sind
   nachgezogen.

### par.12c EINGETAKTET (Nutzer 2026-09-11, 19:20: "takte das fuer v28 noch ein")

Als Schritt 8 des v28-Programms (`PREREG_v28_window.md` par.8), in dieser Reihenfolge und nur
in CPU-freien Fenstern (kein Bau, keine Messung neben einer Arena):

1. **Bau K3-D** (par.8.9b Baustein 2): tote Huellenzellen (`cell_is_completable == false`)
   zaehlen `-w_dead * (r+1) / Gesamtkosten` (56 bzw. 62 je Huellenform); Spec-Feld `dead_cell_w`,
   Default 0 = bitidentisch. **Dazu die Jokerfeld-Regel als EIGENER Knopf** (Anlass: Nutzerfrage
   2026-09-11 zur Platte "Mehrfarbige Felder", 2 Punkte je Jokerfeld nur bei Vollbelegung; eine
   Jokerplatte am Huellenrand hat Zellen ausserhalb, deren Belegung heute (r+1)/62 * w_e kostet):
   Zellen ausserhalb der Huelle, die zu einer BEREITS GELEGTEN Kuppelplatte gehoeren, zaehlen
   mit Faktor `w_out_placed` (Default 0 = Bestand; 1 = keine Abweichung). Beides in
   `envelope.rs` fuer alle Projektionsmodi, Registratur-Eintrag, Netz-Paritaets-Fixture des
   Champions unveraendert (Default), Anker-Drift gruen (der Anker ist netzlos).
2. **C2 Vorzeichen-Konsistenz an den v28-Armen** (par.12a): volle Spalten am argmax-Instrument
   (`self_play.py --deterministic --no-root-noise` @400, `corpus_sanity_check.py`), Knopf an
   minus aus, fuer b01 und b02 (b03/b04 nach ihrem Training). Kriterium unveraendert: gleiches
   Vorzeichen fuer alle Arme; Schwelle aus par.12b.
3. **A1/A2 am Champion** (par.12a Kanal A): Such-Variante der Orakel-Bruecke bauen
   (`tools/oracle_metrics.py`: Besuchsverteilung der Suche @400 statt Prior, ein Schalter; UNGEPRUEFT,
   ob es ein Schalter bleibt), dann auf `frozen_v3` Knopf an gegen aus am amtierenden Champion:
   A1 Orakel-Top-3-Treffer je Runde, A2 Spearman Wurzelwert gegen Orakelwert je Runde; Schwellen
   par.12b. K3-D und der Jokerfeld-Knopf werden in derselben Messung als dritte und vierte
   Einstellung mitgefahren (aus / K3-P Bestand / plus K3-D / plus Jokerfeld).
4. **Verdikt** nach par.12: alle drei Bedingungen erfuellt -> ENTSCHIEDEN; sonst bleibt die
   Prereg OFFEN mit K3-P und Huellenform 2 als Rezeptbestandteil, und die gemessenen Zahlen
   stehen hier. Kosten: Bau rund 2 h plus 1 h, Messungen rund 2 h CPU (ANNAHMEN).

**Baustand 2026-09-11, 20:20 (par.12c Punkt 1 GEBAUT):** `engine/src/envelope.rs` Abschnitt
par.12c: `dead_hull_mass_in` (tote Huellenzellen ueber `column_build::cell_is_completable`,
`column_build.rs:563`), `outside_wild_mass_in` (nur JOKERFELDER, `SpaceType::Wild`, gelegter
Platten ausserhalb der Huelle; die erste Fassung des Agenten nahm jede gelegte Platte und damit
jeden Aussenstein, weil ein Stein immer auf einer Platte liegt, und wurde vor dem Kompilieren
eingeengt), `cell_knob_shift_in`, `mode_scores_with_cells` fuer alle Projektionsmodi;
`search_shift_state` um `dead_cell_w`, `out_wild_w` erweitert; SearchConfig-Felder OPTIONAL mit
Default 0 (die eingefrorenen Artefakt-Specs tragen sie nicht und laden weiter), Env
`MOSAIC_DEAD_CELL_W` / `MOSAIC_OUT_WILD_W`, Registratur, `docs/knobs.md`, `server.py` und
`tools/claude_play.py` Spec-Abbildung. Tiling-Seite bewusst nicht angefasst (`tiling_solver.rs`
liest schon die Huellenform nicht; Praezedenz). Tests: Bit-Identitaet bei 0 an den drei
Paritaets-Brettern in beiden Huellenformen, Abzug genau (r+1)/Gesamtkosten, Jokerfeld-Nachlass
nur fuer Wild-Zellen; 576 Engine-Tests gruen, Wheel gebaut und installiert, Netz-Paritaets-
Fixture unveraendert, Anker-Drift GRUEN (`anchor_drift_live_wheel_20260911_k3d.json`).
Messungen (Punkte 2 und 3) folgen nach der Ablations-Kette.

**C2 GEMESSEN (par.12c Punkt 2; 2026-09-12, 07:31-09:49, `tools/night_v28_measure.sh`, exklusiv,
je Lauf rund 2.050 s):** argmax-Instrument @400, 200 Partien, Seed 20260931, deterministisch,
ohne Wurzelrauschen, `MOSAIC_STACK_DRAW_RESEARCH=1`; Knopf AN = Champion-Spec
(`frozen_champions/v27-b01/spec.json`: K3-P c 1,0, Huellenform 2, K5 1,0; dead_cell_w und
out_wild_w fehlen = 0), AUS = `models/k3v_off.spec.json`. Grundmenge je Lauf 400 Seiten aus
200 Partien, Einheit volle Spalten je Seite (`corpus_sanity_check.py`, Artefakte
`c2_v28b01_on.json` usw.):

| Arm | Knopf an | Knopf aus | Differenz | Punkte an / aus |
| --- | --- | --- | --- | --- |
| v28-b01 | 0,8625 (KI +-0,070) | 0,7225 (+-0,074) | **+0,140** | 54,95 / 52,38 |
| v28-b02 | 0,8950 (+-0,075) | 0,6675 (+-0,074) | **+0,228** | 54,60 / 52,18 |

**C2 ERFUELLT fuer die v28-Generation:** beide Arme dasselbe Vorzeichen, beide Differenzen
ueber der Lauf-KI, Punkte in derselben Richtung (+2,6 / +2,4), Strafleiste unbewegt (5,0-5,1).
Der Stand vom 2026-09-05 (b01 +0,045, v24-b01 -0,075, v24-b02 +0,095: verletzt) gilt fuer die
v24-Aera; an den v28-Netzen ist die Knopf-Wechselwirkung nicht nur vorzeichenstabil, sondern
groesser als damals. Hinweis zur Lesart: das Instrument ist deterministisch und laeuft ohne
Wurzelrauschen, die KI ist die Spielstreuung ueber 200 Partien, nicht die Seed-Streuung (C3,
drei Seeds je Arm, bleibt ungemessen).

**A1/A2 GEMESSEN (par.12c Punkt 3; 2026-09-12, 09:49-10:13, `tools/night_envelope_bridge.sh`,
exklusiv, je Einstellung 343-371 s):** Such-Variante der Orakel-Bruecke (`tools/oracle_metrics.py
--search-sims 400`, Besuchsverteilung @400 ohne Wurzelrauschen, Seed je Zustand aus dem Orakel-
Label) am Champion v28-b02 auf `frozen_v3`; Grundmenge je Runde die Orakel-gelabelten Drafting-
Zustaende (R1 236, R2 237, R3 215, R4 227; Runde 5 exakter Loeser beidseits, Selbsttest 1,0),
Einheit A1 = Anteil der Zustaende, deren Suchzug in den Orakel-Top-3 liegt; A2 = Spearman
Wurzelwert gegen Orakelwert @5000 (beide Sicht des Spielers am Zug). Artefakte
`search_bridge_frozen_v3_v28-b02_<aus|bestand|k3d|jokerfeld>.json`, 0 Fehler:

| Einstellung | A1 R1 | A1 R2 | A1 R3 | A1 R4 | A2 R1 | A2 R2 | A2 R3 | A2 R4 | A1 / A2 R1-4 gepoolt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| aus (k3v_off) | 0,674 | 0,641 | 0,674 | 0,683 | 0,791 | 0,896 | 0,891 | 0,915 | 0,668 / 0,873 |
| Bestand (K3-P, Huellenform 2, K5) | 0,644 | 0,620 | 0,660 | 0,656 | 0,676 | 0,807 | 0,823 | 0,902 | 0,645 / 0,815 |
| plus K3-D (dead_cell_w 1) | 0,648 | 0,658 | 0,642 | 0,643 | 0,681 | 0,746 | 0,786 | 0,893 | 0,648 / 0,788 |
| plus Jokerfeld (out_wild_w 1) | 0,644 | 0,624 | 0,665 | 0,670 | 0,678 | 0,806 | 0,833 | 0,903 | 0,650 / 0,820 |

**Lesart:** das Kriterium aus par.12a ("Runde 1 UND 2 mit Knopf HOEHER als der Rauschboden") ist
in keiner Runde und keiner Einstellung erfuellt; mit Knopf liegt die Suche in JEDER Runde unter
der Einstellung ohne Knopf, bei A2 in Runde 1 um 0,115 (0,791 gegen 0,676), bei A1 um 0,03
(rund 7 von 236 Zustaenden). Der Zustands-Bootstrap aus par.12b Punkt 1 wurde deshalb NICHT
gerechnet: er koennte "nicht hoeher" nur in "signifikant niedriger" verwandeln, das Verdikt
aendert er nicht (die Artefakte tragen keine Zustandszeilen; ein Nachlauf mit Zustandsdump
kostet 4 x 6 min, falls die Schaerfe gebraucht wird). K3-D und Jokerfeld bewegen A1 nicht und
A2 nur nach unten (K3-D R2 0,746).

**Warum das nicht "der Knopf schadet" heisst, und warum das Kriterium hier an seine Grenze
kommt:** das Orakel ist die v21-Suche @5000 OHNE Huelle (`PREREG_frozen_v3_eval_set.md` par.9),
also plattenblind in genau dem Sinn, den der Knopf korrigieren soll. Ein Knopf, der die Wurzel
absichtlich um c*tanh(w_e*(H0-H1)) verschiebt, MUSS die Rangkorrelation zu einem Orakel senken,
das diese Verschiebung nicht kennt (A2); und ein Knopf, der Zuege Richtung Spalten dreht, MUSS
seltener in den Top-3 eines Orakels liegen, das Spalten nicht hoeher bewertet (A1). Kanal A
misst damit Uebereinstimmung mit plattenblindem Spiel ([[feedback_dont_calibrate_to_plate_blind_play]]),
nicht "entscheidet besser". Die Groessen, die den Knopf tragen, sind die Arena-Groessen: Tor 1
und Tor 2b der v25-v28-Champions (alle mit K3-P), C2 an beiden v28-Armen (+0,14 / +0,23 volle
Spalten), Plattenpunkte. **Stand par.12 nach Punkt 4: Bedingung C2 erfuellt, Kanal A NICHT
erfuellt, Kanal B ungemessen; die Prereg bleibt OFFEN mit K3-P und Huellenform 2 als
Rezeptbestandteil.** Ob das Schliesskriterium mit einem huellenblinden Orakel ueberhaupt
erreichbar ist oder par.12 auf die Arena-Groessen umgestellt wird, ist ein Nutzer-Entscheid.

## par.13 VERDIKT (Nutzer-Entscheid 2026-09-12, 10:40: "mach das so")

**Umstellung des Schliesskriteriums auf die Arena-Groessen.** Bedingung 2 aus par.12 ("entlastet
den Value-Kopf messbar in den ersten Runden", Kanal A/B) ist mit dem vorhandenen Orakel nicht
entscheidbar: das v21-Orakel @5000 kennt die Huelle nicht, und ein Knopf, der die Wurzel
absichtlich verschiebt, MUSS die Uebereinstimmung damit senken (par.12c, A1/A2 gemessen am
2026-09-12: mit Knopf in jeder Runde unter ohne). Kanal B (rho des Value-Kopfs der
Folgegeneration) hat den Rauschboden nie ueberschritten (par.12b). Der Nutzer stellt das
Kriterium deshalb auf die Groessen um, die den Spieler tatsaechlich messen: Tor 1, Tor 2b,
Plattenpunkte und die Vorzeichen-Konsistenz C2.

**Was auf diesen Groessen belegt ist (alles im Baum registriert):**

- Huellenform 2 als Champion-Knopf: gepoolt ueber drei Seeds 391:329 = 0,543, p 0,023
  (par.8.15e/f), seit 2026-09-07 als v24-b07 in der Spec; K3-P c 1,0 als Champion-Knopf par.11;
  K5 (special_row6_w 1,0) in derselben Spec.
- Vier Champions in Folge mit dieser Spec (v25-b01, v26-b01, v27-b01, v28-b02) bestehen Tor 1
  gegen ihren Vorgaenger und bauen mehr volle Spalten (Tor 2b: 1,005 gegen 0,855 bei v27,
  1,02 gegen 0,90 bei v28 im Segment 2; `PREREG_v27_window.md`, `PREREG_v28_window.md` par.10).
- C2 an beiden v28-Armen erfuellt: Knopf an minus aus +0,140 (b01) und +0,228 (b02) volle
  Spalten je Seite am argmax-Instrument, Punkte +2,6 / +2,4, gleiches Vorzeichen, ueber der
  Lauf-KI (par.12c).
- Sauber implementiert (Bedingung 1): K3-P2 (par.8.11), K3-D und Jokerfeld-Regel (par.12c
  Punkt 1) sind gebaut, Default 0 bitidentisch; K3-R ist aus dem aktiven Modus entfernt.

**Was NICHT belegt ist und mit diesem Verdikt bewusst offen bleibt:** Kanal A/B als
Zustandsgroessen (nur mit einem Orakel MIT Huelle messbar, nicht gebaut); C1 (Block-Streuung
mit gegen ohne Knopf) und C3 (Seed-Spannweite des argmax-Instruments) ungemessen; K3-D und
Jokerfeld haben keinen Arena-Arm (A1/A2 zeigen sie bei Bestand, par.12c) und bleiben Knoepfe
ohne Rezeptwirkung.

**ENTSCHIEDEN: die geometrische Einhuellende (K3-P c 1,0, Huellenform 2, K5) ist
Rezeptbestandteil und bleibt es; keine weiteren Arme aus dieser Prereg.** Die Frage im Kopf
("entlastet den Value-Kopf") ist auf den Arena-Groessen mit JA beantwortet; als Zustandsgroesse
bleibt sie unbeantwortet, und das steht hier.

**Nachtrag 2026-09-12, 11:45 (Nutzer: "takte 1 und 2 nach der hv2-Gegenprobe ein. dann haben
wir es wirklich sauber durch"):** K3-D und die Jokerfeld-Regel bekommen doch eine Messung am
Spieler, damit "Knopf ohne Arm" nicht der Endzustand bleibt. `tools/night_k3d_joker_instrument.sh`
(Stufe H von `tools/night_v28_tail.sh`, exklusiv nach der hv2-Gegenprobe): v28-b02 am
argmax-Instrument wie C2 (200 Partien @400, Seed 20260931, deterministisch, ohne Wurzelrauschen),
je Knopf ein Lauf mit `out_wild_on.spec.json` bzw. `k3d_on.spec.json` gegen den vorhandenen
Bezug `c2_v28b02_on.json` (Champion-Spec, gleicher Seed). Zielgroessen, vorab: Jokerfeld ->
Punkte des Kriteriums "Mehrfarbige Felder" (k3, `scoring.rs` id 3; im Bezug `c2_v28b02_on` 3,92
Punkte +-0,68 bei 79 aktiven Partien; die erste Fassung dieses Absatzes nannte 4,90, das war der
b01-Lauf, korrigiert 12:55) mit vollen Spalten als Waechter; K3-D -> volle Spalten (Bezug 0,895 +-0,075)
und Teilspalten >= 3 (Bezug 3,3). Lesart: bewegt ein Knopf seine Zielgroesse ueber die Lauf-KI
ohne die Spalten zu kosten, bekommt er eine gepaarte Arena als eigene Spec-Nummer (200 Paare);
sonst bleibt er Knopf ohne Rezeptwirkung, und par.13 gilt unveraendert. Kosten je Lauf rund
35 min (C2-Laufzeit).

**ERGEBNIS des Nachtrags (2026-09-12, 12:09-13:26, `tools/night_k3d_joker_instrument.sh`; der
Jokerfeld-Lauf lief neben dem cargo-Build des Nutzer-Pushes, deterministisches Instrument, Laufzeit
gebremst zu lesen: 41 min statt ~35; K3-D 36 min):** Bezug `c2_v28b02_on` (Champion-Spec, gleicher
Seed 20260931, 200 Partien, 400 Seiten).

| Einstellung | volle Spalten | Teilspalten >= 3 | Punkte | Strafleiste | Mehrfarbige Felder (k3, 79 aktive Partien) |
| --- | --- | --- | --- | --- | --- |
| Champion-Spec (Bezug) | 0,895 (+-0,075) | 3,23 | 54,60 (+-1,65) | 5,14 | 3,92 (+-0,68) |
| plus Jokerfeld (out_wild_w 1) | 0,873 (+-0,074) | 3,25 | 54,41 | 4,91 | 4,35 (+-0,70) |
| plus K3-D (dead_cell_w 1) | 0,888 (+-0,077) | 3,26 | 54,86 | 4,92 | 3,94 |

Jokerfeld: Zielgroesse +0,43 Punkte bei den Mehrfarbigen Feldern, Intervalle je +-0,7, Spalten
-0,02; K3-D: Spalten -0,01, Teilspalten +0,04, Punkte +0,3. **Kein Knopf bewegt seine Zielgroesse
ueber die Lauf-KI; beide bleiben Knoepfe ohne Rezeptwirkung, keine Arena, par.13 unveraendert.**
Artefakte `c2_v28b02_jokerfeld.json`, `c2_v28b02_k3d.json`. Damit ist der Nachtrag erledigt
und die Prereg bleibt ENTSCHIEDEN.


## par.14 VORREGISTRIERT 2026-09-22: wie viel vom Dreieck ist der KNOPF, wie viel der PRIOR?

**Anlass, Nutzer nach den Claude-Partien g08-g10:** *"eine Anmerkung war dass das Netz tendenziell
immer entlang einer dreiecksmatrix spielt"* -- und auf die Rueckfrage, ob die Huelle noch als Knopf
wirkt oder die Spielweise eingelernt ist: *"War eigentlich nur ein proxy um das Netz in eine
moegliche Form zu leiten."*

**Das ist die entscheidende Umdeutung.** Die Huelle war GERUEST. Ein Geruest baut man ab, sobald es
traegt -- und ob es traegt, ist genau die hier registrierte Frage.

### Bestand, am Code geprueft (2026-09-22)

* **Der Knopf ist aktiv.** Die Champion-Spec `v31-b01` traegt `envelope_search_c: 1.0` und
  `envelope_hull_form: 2` ("Dreieck plus die zweite Zelle der Rasterzeile 6", 22 Zellen,
  `knob_registry.rs`).
* **Er wirkt allein am NETZ-Blattwert** (`net_mcts.rs:3659`, nur wenn `env_c != 0.0`):
  `shift = C_HULL * tanh(w_e(Runde) * (H(Brett 0) - H(Brett 1)))`, Nullsumme, geklammert, mit dem
  Rundenprofil `[1,0; 0,92; 0,67; 0,33; 0,0]` -- in Runde 5 also AUS. Der Heuristik-Pfad liest ihn
  strukturell nicht.
* **Das Netz SIEHT die Huelle nicht.** In `features.rs` kommt sie nicht vor, in
  `engine/py/neural_net.py` gibt es keinen Huellen-Kopf (beides gegreppt, 0 Treffer). Es gab nie
  ein Huellen-Trainingsziel.

**Daraus folgt der Aufbau der Frage:** die Form kann nur ueber zwei Wege im Spiel sein -- als
Such-Term (Knopf) und als NACHAHMUNG, weil jeder Korpus seit v24 von einem Generator mit aktivem
Knopf stammt. Die Aufteilung zwischen beiden ist NIE gemessen worden; alle bisherigen A/B
verglichen Formen und Dosen, nie "Knopf aus gegen Knopf an" am heutigen Netz.

### Aufbau (VORAB)

**Ein Faktor, belegt:** `models/hull_off.spec.json` ist eine Kopie der Champion-Spec mit
`envelope_search_c: 0.0`; der Vergleich der beiden JSON ergibt **genau ein** abweichendes Feld
(geprueft beim Anlegen).

1. **Staerke:** `tools/paired_gating.py`, **dasselbe Netz** `v31-b01_brierbest` auf beiden Seiten,
   Spec-Dateien `frozen_champions/v31-b01/spec.json` gegen `hull_off.spec.json`, Blockgroesse 5,
   `--log-games`, **zwei Seeds** (Praezedenz `tiebreak_on_vs_off`, `rt_leaf_on_vs_off`).
2. **Form:** `tools/probes/triangle_hull_coverage_probe.py` auf den geloggten Partien BEIDER Arme.
   GRUNDMENGE: Partien des Laufs, EINHEIT: Anteil der je Runde NEU belegten Zellen innerhalb der
   Huelle, plus Fuellstaende Huelle/Aussen und Dreiecks-Abweichung je Runde.
3. Die sechs Standard-Kennzahlen (CLAUDE.md) aus denselben Logs.

### Lesart, VORAB festgelegt

| Form ohne Knopf | Staerke ohne Knopf | Schluss |
| --- | --- | --- |
| haelt | haelt | **Das Geruest hat getragen und kann weg.** Ein Knopf weniger im Rezept. |
| haelt | faellt | Der Knopf tut etwas anderes als die FORM -- er bleibt, und was er tut, ist offen. |
| faellt | haelt | Die Form war Kosmetik der Suche, nicht Ursache der Staerke. Knopf kann weg, die Beobachtung aus den Claude-Partien erklaert sich als Such-Artefakt. |
| faellt | faellt | Das Geruest traegt noch. Bleibt. |

**"Faellt" bei der Staerke** heisst nach der Hausregel: signifikanter Verlust bei n >= 150 Paaren
oder in der Replikation (McNemar, Block-z auf DIFFERENZIERTEN Blockwerten). **"Faellt" bei der
Form** ist KEIN Signifikanztest, sondern ein Richtwert -- die Sonde liefert Profile, keine Tore
(so schon in `PREREG_heuristic_v2_long_rows.md` par.3b.8 Stufe D festgelegt).

### Kosten

Gemessen am Praezedenzlauf `tiebreak_on_vs_off` (400 Partien, 10 Threads): **6.183 s Wanduhr,
15,46 s je Partie**. Zwei Seeds also rund **3,5 h**, die Sonde danach Minuten.

**Eingeplant NACH der v32-Erzeugung** (die belegt die Maschine bis etwa 23:15 des 2026-09-22).
Nicht gestartet.

### Nebenbefund beim Vorbereiten

`tools/gate_hull_form_spec.sh` ist auf `models/alphazero_v24-b06_brierbest.onnx` genagelt, und das
Netz liegt nicht mehr im Baum -- dieselbe Klasse toter Default wie in par.8h Fund 8 der
Aufraeum-Prereg. Fuer diesen Lauf wird es nicht gebraucht (`paired_gating` bekommt die Specs
direkt), aber das Skript ist in seinem jetzigen Zustand nicht lauffaehig.

#### Zweiter Nebenbefund (2026-09-23, beim Startklarmachen): ABLESUNG 3 hat kein Instrument

par.14a sagt zur Gegner-Reaktion "Instrument steht ebenfalls schon:
`tools/probes/opponent_disruption_analysis.py`". **Das ist am 2026-09-23 geprueft und trifft
nicht zu.** Vier Befunde, jeder einzeln nachgestellt:

1. **Das Skript lief ueberhaupt nicht.** `BASIS` war `parent.parent`, zeigt seit dem Umzug der
   Datei von `tools/` nach `tools/probes/` aber auf `tools/`. Der Importpfad wurde damit
   `tools/tools` (ModuleNotFoundError beim ersten Aufruf), die Artefaktsuche haette danach in
   `tools/evaluations` gegriffen: EIN fehlendes `.parent`, zwei Defekte. **Berichtigt** am
   2026-09-23 auf `parent.parent.parent`, beide Verwendungen stimmen wieder.
2. **Es hat keine Kommandozeile.** `main()` ist auf die zwei Artefakte
   `paired_arena_env_opp_disruption_run1/run2` genagelt; auf die Artefakte dieses Laufs kann
   man es nicht zeigen lassen.
3. **Es liest ein anderes Artefaktformat.** `load()` erwartet `d["games"]` als Dict mit den
   Armen `"0"` und `"1"` (Bauform `paired_arena_env_ab`). `paired_gating` schreibt `games` als
   FLACHE Liste von 400 Partien -- am Artefakt `gating_v31-b01_vs_v30-b02_s20261400.json`
   nachgesehen.
4. **Die Seitenerkennung bricht, wenn beide Seiten Netze sind.**
   `ni = next((i for i, n in enumerate(namen) if "euristik" not in n), 0)` sucht die Seite, die
   NICHT "Heuristik" heisst. Das Feld `names` traegt in einem `paired_gating`-Artefakt aber
   `["NetzA", "NetzB"]` (400 von 400 Partien im genannten Artefakt), also greift der Default und
   Seite B wird still zur "Gegner"-Seite erklaert. Das ist die bekannte Falle
   `project_selfplay_log_parsing_traps` ("beide Seiten heissen Netz").
   **Reparierbar ist es:** dasselbe Artefakt traegt je Partie `side_names`
   (z.B. `["v31-b01", "v30-b02"]`) und `board0_name`. Die Seite ist also ablesbar, nur nicht an
   dem Feld, in das dieses Skript schaut.

**Der tragende Punkt ist aber kein Werkzeugfehler, sondern ein Bauform-Unterschied.** Die
Ursprungsmessung (`PREREG_opponent_disruption.md`) fuhr ZWEI Arme gegen DENSELBEN, festen
Gegner (eine Heuristik, die den Knopf strukturell nicht liest). "Gegner-Plattenpunkte" war dort
ein fester Bezugspunkt, ueber die Arme hinweg vergleichbar. **par.14 faehrt dagegen Kopf an
Kopf**: dasselbe Netz, Spec A huellen-an gegen Spec B huellen-aus. Einen dritten, festen Gegner
gibt es nicht -- der "Gegner" des huellen-an-Arms IST der huellen-aus-Arm. Damit faellt
Ablesung 3 in ihrer registrierten Lesart mit den sechs Standard-Kennzahlen je Seite zusammen,
die ohnehin Pflicht sind (CLAUDE.md).

#### Dritter Nebenbefund: auch ABLESUNG 1 passt nicht auf die Eingabe, die dieser Lauf erzeugt

`tools/probes/triangle_hull_coverage_probe.py` liest **Korpus-Dateien** (`--pattern` als Glob
ueber `data/*.pkl`, Records via `corpus_io.load_records`), nicht Arena-Artefakte. Es braucht die
Brettzustaende JE RUNDE ("Brett nach dem Runden-Tiling = erster Record der Folgerunde"), um sein
Runden-Profil zu bilden.

**Was das Gating-Artefakt traegt, am Bestandsartefakt nachgesehen:** `dome_grid` (das
ENDBRETT je Seite, Zelle fuer Zelle mit `filled`), `score_geo` mit `col_fill`/`row_fill`,
`floor_per_round`, `long_rows_*`, und `log` als Textzeilen. **Per-Runden-BRETTER sind NICHT
darin** -- rundenweise liegt nur die Strafleiste vor.

**ZURUECKGENOMMEN AM SELBEN TAG, eine Stunde spaeter.** Ich hatte hier geschrieben, Ablesung 1
brauche einen neu zu bauenden Endbrett-Auswerter. **Das ist falsch, und ein einziger weiterer
Grep hat es widerlegt** -- dieselbe Lehre wie `feedback_check_existing_tools_first`
(arena.py-Praezedenz), diesmal innerhalb einer Stunde zweimal am selben Absatz.

**Der Endbrett-Weg ist laengst gebaut und laeuft in dieser Kette bereits mit.**
`tools/probes/arena_column_probe.py:142` importiert `triangle_hull_coverage_probe` **als
Bibliothek** und rechnet in `:147-164` aus `dome_grid` des Arena-Artefakts:
`huelle_innen` (kosten-gewichteter Fuellanteil der bestpassenden Huelle), `huelle_aussen`
(Steine ausserhalb, normiert auf 56), `huelle_H` (= innen minus aussen) und
`huelle_orientierung`. Die Sonde hat also zwei Einstiege: den Korpus-Weg ueber `--pattern`
(Runden-Profil, braucht `.pkl`) und den Artefakt-Weg als Bibliothek (Endbrett, braucht nur das
Gating-JSON).

**Was davon stehen bleibt und was nicht:**

* **Faellt:** "Ablesung 1 hat kein Instrument". Sie hat eines, und `arena_column_probe.py` wird
  in der Sonden-Kette ohnehin je Seed aufgerufen (dort als Tor 2b). Die Formzahlen fallen ohne
  jede Zusatzarbeit an.
* **Bleibt:** das RUNDEN-Profil (Anteil der je Runde NEU belegten Huellenzellen) ist aus einem
  Arena-Artefakt nicht zu gewinnen -- rundenweise liegt dort nur `floor_per_round`. Dafuer
  braeuchte es `.pkl`-Korpora, also eigene `self_play`-Laeufe je Spec, eine andere Bauform mit
  eigener Laufzeit.

**NACHTRAG 2026-09-23, nach par.14c: der Preis des Zuschnitts ist jetzt gemessen.** Die
huellenfreie Haelfte kaeme von einem Spieler, der gegen sich selbst mit Knopf 338:462 verliert
(Block-z +3,94 fuer den Knopf) und **0,4 volle Spalten je Partie weniger** baut. Das widerlegt
den Zuschnitt NICHT -- sein Ziel ist diverses Material, nicht besseres --, aber es benennt, was
er kostet: 2.650 der 4.000 Sockel-Partien kaemen aus schwaecherem Spiel, und zwar schwaecher in
genau der Groesse, auf die die Kampagne zielt. **Der Nutzer-Entscheid "der Knopf bleibt an"
(par.14c) betrifft das REZEPT und schliesst diesen Zuschnitt nicht automatisch mit; ob er
kommt, ist offen.**

**Einschaetzung (als solche markiert, kein Befund):** fuer die Torfrage aus par.14b reicht das
Endbrett. Ob die Huelle frueh oder spaet gefuellt wird, ist eine Verfeinerung, die den Entscheid
"teilen oder nicht" nicht traegt.

**Eine echte Unstimmigkeit bleibt und ist NICHT geprueft:** der Endbrett-Weg normiert auf
**56**, die Gesamtkosten des DREIECKS (`arena_column_probe.py:150`), und `best_hull` waehlt
zwischen `HULL_LEFT` und `HULL_RIGHT` des Dreiecks. Die Spec der Erzeugung faehrt aber
`envelope_hull_form 2`, also 22 Zellen mit Gesamtkosten **62** (`knob_registry.rs:107`;
Gegenrechnung Summe (r+1): 6+10+12+12+10+6 = 56 fuers Dreieck, plus 6 fuer die Zusatzzelle
(5,1) bzw. (5,4) = 62). **Gemessen wird die Form also gegen das Dreieck, geformt hat der Knopf
gegen Form 2.** Der Unterschied ist EINE Zelle von 22; ob er die Ablesung traegt oder nicht,
ist hier ausdruecklich offen und sollte beim Auswerten benannt werden, statt still
durchzulaufen.

**Offen, Nutzer-Entscheid:** Ablesung 3 auf "Plattenpunkte je Seite aus denselben Logs"
zurueckstufen und ausdruecklich vermerken, dass "Gegner" hier der andere Arm ist -- ODER eine
zweite Messung mit festem Drittgegner registrieren (eigene Bauform, eigene Kosten). **Die
Ablesungen 1 (Form) und 2 (Staerke) sind davon nicht beruehrt**; sie sind es, die den Zuschnitt
aus par.14b gaten.

### par.14a ZWEI BENANNTE NUTZNIESSER (Nutzer 2026-09-22, nach dem Vorregistrieren)

Der Nutzer hat zwei Folgen genannt, falls die Form ohne Knopf haelt. Beide sind HYPOTHESEN mit
einem Messweg, keine Befunde -- und sie sind NICHT dieselbe Sache.

**(a) *"Wenn es haelt koennte es auch fuer die self plays helfen. Diverses Spiel geht dann nach
oben."*** Der Knopf zieht die Suche auf EINE Zielform; ohne ihn deckt der Korpus mehr
Brettzustaende ab. Der Value-Kopf lernt aus Zustaenden, also ist Abdeckung sein Rohstoff.
**Instrument steht schon:** `tools/probes/corpus_state_diversity_probe.py` (kanonische Form je
Record und Seite ist die 36-Bit-Maske der gefuellten Kuppelfelder plus die Runde -- bewusst das
BRETT, nicht der ganze Zustand, weil Fabriken und Beutel ohnehin je Partie wuerfeln).
**Reichweite, ausdruecklich: das kann v32 NICHT mehr betreffen.** Die v32-Erzeugung laeuft seit
2026-09-22 09:44 mit aktivem Knopf. Es ist eine v33-Frage.

**(b) *"Das Netz spielt eventuell noch immer so, aber es kann besser auf den Gegner reagieren."***
**Hier gehoert der Term genau gelesen, und er ist NICHT gegnerblind:**
`shift = C_HULL * tanh(w_e(Runde) * (H(Brett 0) - H(Brett 1)))` vergleicht BEIDE Bretter und ist
nullsummig. Der Knopf ignoriert den Gegner also nicht.

**Was er stattdessen tut, und das traegt die Hypothese trotzdem:** er zwingt den Vergleich auf
EINE Achse -- Huellendeckung --, unabhaengig davon, ob diese Achse die Stellung entscheidet. Das
ist ein Zug konstanter Richtung auf den Blattwert, der mit dem konkurriert, was der Value-Kopf
ueber die konkrete Stellung gelernt hat. Fuehrt der Gegner die Partie auf eine andere Achse
(Spalten, Spezialfelder, Strafleiste), zieht der Term weiter Richtung Huelle. **Sein Gewicht
faellt ueber die Runden** (Profil 1,0 / 0,92 / 0,67 / 0,33 / 0,0), der Effekt sitzt also in R1-R4
und ist in R5 per Konstruktion null.

**Instrument steht ebenfalls schon:** `tools/probes/opponent_disruption_analysis.py` wertet die
GEGNER-Plattenpunkte aus gepaarten Logs aus, Nebenmessung eigene Punkte, Boden, Siege.

### Was das fuer den registrierten Lauf aendert: nichts am Aufbau, drei Ablesungen statt einer

Der Lauf aus par.14 faehrt `--log-games`. Aus DENSELBEN Logs kommen damit ohne Zusatzkosten:

1. **Form** -- `triangle_hull_coverage_probe.py` (Huellendeckung je Runde).
2. **Staerke** -- McNemar und Block-z aus `paired_gating`.
3. **Gegner-Reaktion** -- `opponent_disruption_analysis.py` (Gegner-Plattenpunkte).

**Vorbehalt, vorab:** Hypothese (b) sagt "besser reagieren", und die Zielgroesse dafuer ist
umstritten -- weniger Gegnerpunkte KANN auch heissen, dass die eigene Punktequelle leidet. Darum
wird die Gegner-Plattenpunkt-Zahl NIE allein gelesen, sondern immer neben den eigenen Punkten und
der Marge (sechs Standard-Kennzahlen, CLAUDE.md).

**Und die Gegenprobe zu (a), damit die Vielfalt nicht schoengeredet wird:** mehr Abdeckung ist
kein Selbstzweck. `project_search_depth_column_tradeoff` haelt fest, dass genau hier ein TAUSCH
sitzt -- 25 bis 100 Sims bauen rund 0,6 Spalten gegen 0,34 ab 250, aber @25 verliert 11:29. Eine
Vielfalts-Verbesserung, die Staerke kostet, ist in dieser Kampagne schon einmal gemessen worden.

### par.14b DER BENANNTE ABNEHMER VON (a): ein GETEILTER Sockel in v33 (Nutzer 2026-09-23)

par.14a(a) hielt die Vielfalts-Hypothese fest und schob sie als v33-Frage weiter. Der Nutzer hat
sie am 2026-09-23 in einen konkreten Zuschnitt gegossen, waehrend der v32-Fensterbau lief:

> *"je nachdem wie unser verglich ausgeht denke ich an 1350 von den 4000 spielen im sockel mit
> huellenknopf zu machen und 2650 ohne knopf. dann kann g-1 sowie g-2 ebenfalls immer mit huelle
> spielen"* -- zur Absicht: *"ich will dem netz damit bewusst diverses material zeigen"* -- und
> zum Traegerkanal: *"und wir haben policy und value partien. value traegt nicht die form."*

**Das Ziel ist ausdruecklich NICHT die Abschaffung des Knopfs**, sondern Material mit zwei
Spielweisen darin. Damit ist der Abnehmer der Sonde benannt, BEVOR ihr Ergebnis vorliegt
(CLAUDE.md, Rueckwaerts-Pruefung, hier in die Gegenrichtung angewandt).

#### Zwei Bestandspruefungen, am 2026-09-23 gemacht

1. **Alle Erzeugungen der Rotation liefen huellen-an.** `models/v31_generation.spec.json` traegt
   `envelope_search_c: 1.0`. G-1 und G-2 eines v33-Fensters sind also ohne jedes Zutun
   huellen-an; der Satz "dann kann g-1 sowie g-2 ebenfalls immer mit huelle spielen" beschreibt
   den Ist-Zustand und verlangt nichts.
   **Berichtigung im selben Zug:** `PREREG_v32_window.md` par.6 zaehlt den Spec-Inhalt auf und
   schliesst mit "alles uebrige 0", ohne `envelope_search_c` zu nennen; die Datei traegt dort
   1,0. Die Aufzaehlung sagt an dieser Stelle das Gegenteil der Datei und ist nachgezogen.
2. **Der Nutzer-Satz "value traegt nicht die form" ist am Code bestaetigt.**
   `engine/py/corpus_dataset.py:1618`: `if not file_policy_carrier: pol_w = 0.0` -- maskiert wird
   AUSSCHLIESSLICH das Policy-Gewicht, Value, Punkte und `root_q` bleiben in jedem Record.
   Die Form als nachgeahmte Spielweise laeuft damit ueber den Policy-Kanal.
   **Die Kehrseite gehoert daneben:** der Value-Kopf trainiert weiter auf ZUSTAENDEN aus
   huellengeformtem Spiel, auch aus den Value-Klassen. Er wird von einem Sockel-Schnitt nur
   insoweit erreicht, wie der Sockel selbst Zustaende beisteuert.

#### Drei Festlegungen, die VOR die Erzeugung gehoeren

1. **Trennbarkeit (Nutzer 2026-09-23: *"trennbarkeit macht sinn"*).** Die beiden Haelften
   muessen am DATEINAMEN unterscheidbar sein, also zwei Laeufe mit eigener Klassen-Endung und
   eigener Spec-Datei, nicht ein Lauf, der mittendrin umschaltet. Bei `--per-file 10` sind das
   **135 Dateien** (huellen-an) und **265 Dateien** (huellen-aus). Ein Lauf mit Umschaltung
   traegt das Merkmal in KEINEM Record; das ist
   `feedback_record_field_must_precede_generation`, und die Unterscheidung waere hinterher nicht
   mehr herstellbar.
2. **Tor 2a wechselt die Grundmenge.** Tor 2a haelt `sp_voll` der neuen Policy-Klasse gegen die
   des Vorgaengers. Ist die neue Klasse eine Mischung und die des Vorgaengers zu 100 Prozent
   huellen-an, zaehlen die beiden Seiten Verschiedenes. Entweder Tor 2a auf dem
   huellen-an-Teil messen (vergleichbar, dann n = 1.350 Partien statt 4.000), oder auf der
   Mischung und den Wechsel der Grundmenge ausdruecklich in den Bericht schreiben. Stilles
   Weglassen waere ein Regelbruch (CLAUDE.md, Zusatz 2 zu REGEL 0).
3. **Was die Sonde freigeben kann, und was nicht.** par.14 misst DASSELBE Netz mit Knopf gegen
   ohne Knopf zur SPIELZEIT. Sie beantwortet, ob die Form haelt, wenn man einem auf
   huellengeformtem Material trainierten Netz den Knopf wegnimmt. Die hier registrierte Frage
   geht einen Schritt weiter: was passiert, wenn das MATERIAL aufhoert, durchgaengig
   huellengeformt zu sein. Die Sonde ist damit ein TOR vor diesem Zuschnitt (faellt die Form
   samt Staerke, wird nicht geteilt), kein Beleg fuer ihn.

#### Die Dosis, je Kanal getrennt -- und eine Berichtigung

Die Intervention ist die huellenfreie Haelfte: **2.650 Partien = 265 Dateien**. Sie faellt fuer
die beiden Koepfe sehr verschieden aus, und zwar GENAU WEGEN des Nutzer-Befunds oben:

| Kanal | Grundmenge | huellenfreier Anteil |
| --- | --- | --- |
| Policy-Kopf (traegt die Form) | 580 Traegerdateien | **265 / 580 = 45,7 %** |
| Value-Kopf (lernt Zustaende) | 2.947 Fensterdateien | **265 / 2.947 = 9,0 %** |

Die 580 sind in v32 gezaehlt (Kettenausgabe 2026-09-23: 400 neu + 135 G-1 + 45 G-2). **Dass v33
denselben Traegerzuschnitt behaelt, ist eine ANNAHME**, kein gemessener Wert; aendert er sich,
aendert sich die erste Zeile.

**Berichtigung meiner eigenen ersten Einordnung im Chat:** ich hatte 1.350 als Dosis gerechnet
(das ist die Haelfte MIT Knopf) und gegen das ganze Fenster gehalten, und daraus "eine sehr
kleine erste Dosis" geschlossen. Beides falsch: die Dosis ist 2.650, und die Grundmenge des
Kanals, um den es geht, sind die Policy-Traeger. Auf diesem Kanal ist der Schnitt **fast
haelftig**, nicht klein. Derselbe Fehlertyp wie die beiden Faelle in der Uebergabe vom
2026-09-23: eine Zahl gegen eine andere gehalten, ohne die Grundmengen beider Seiten
hinzuschreiben.

#### Offen, beim Anlegen der v33-Fenster-Prereg zu entscheiden

* **Fuer welchen Kopf die Vielfalt gedacht ist.** Der Sockel-Schnitt liefert dem Policy-Kopf
  45,7 Prozent huellenfreies Material, dem Value-Kopf 9,0 Prozent. par.14a(a) hatte die
  Hypothese ueber die ZUSTANDS-Abdeckung begruendet ("der Value-Kopf lernt aus Zustaenden, also
  ist Abdeckung sein Rohstoff") -- das ist der Kanal, der beim Sockel-Schnitt am wenigsten
  abbekommt. Wer auch dort Vielfalt will, muss die Schwarm-Klassen mitteilen; der Nutzer hat
  bisher nur den Sockel genannt.
* Der Klassenname der huellen-aus-Haelfte (die Endung wandert in Fensterlisten,
  `MOSAIC_DATA_EXCLUDE` und Traegermanifest).
* Ob die huellen-aus-Haelfte Policy-Traeger wird. Der Traegerstatus ist eine eigene Achse
  (`corpus_dataset.py`); faellt die Antwort anders aus, faellt die 45,7 mit ihr.
* Die Vielfalts-Messung selbst: `tools/probes/corpus_state_diversity_probe.py` auf beiden
  Haelften, gleiche Zaehlweise, gleicher n. Erst dann ist "diverses Material" eine Zahl und
  nicht eine Absicht.

### par.14c ERGEBNIS: der Knopf bleibt (gefahren 2026-09-23, 13:15:57 bis 17:09:22 = 3 h 53 min)

`tools/hull_probe_par14.sh`, exklusiv, Exit 0. **Dasselbe Netz** `alphazero_v31-b01_brierbest.onnx`
auf beiden Seiten, 400 Sims, c_puct 1,5, Blockgroesse 5, Deckel 200 Paare, `--log-games`, zwei
Seeds. **Einfaktorialitaet vom Skript selbst geprueft und protokolliert**: `envelope_search_c`
an 1,0 gegen aus 0,0, **abweichende Felder: 1**. Beide Seeds liefen in den Deckel, kein
SPRT-Entscheid (LLR +3,553 und +4,791).

#### Ablesung 2 -- STAERKE: sie faellt ohne Knopf, auf beiden Seeds

| Seed | Stand (hull_on : hull_off) | Anteil | Mittel | sd | **Block-z** | McNemar |
| --- | --- | --- | --- | --- | --- | --- |
| 20261280 | 229:171 | 57,25 % | 0,5725 | 0,1768 | **+2,59** | p = 0,0087 |
| 20261281 | 233:167 | 58,25 % | 0,5825 | 0,1767 | **+2,95** | p = 0,0027 |
| **gepoolt** | **462:338** aus 800 | **57,75 %** | 0,5775 | 0,1757 | **+3,94** | |

Block-z auf DIFFERENZIERTEN Blockwerten mit Summenprobe, dieselbe an v31 geeichte Rechnung wie
in `PREREG_v32_window.md` par.10. **Beide Seeds liegen EINZELN ueber 1,96** -- ein festerer
Befund als Tor 1 desselben Tages, der auf einem Seed ruhte.

#### Ablesung 1 -- FORM: sie wird duenner, sie bricht nicht weg

| | hull_on (1280 / 1281) | hull_off (1280 / 1281) | Differenz |
| --- | --- | --- | --- |
| Fuellstand Huelle, kosten-gewichtet | 0,7933 / 0,7919 | 0,7216 / 0,7189 | **-0,072 / -0,073** |
| Steine ausserhalb | 0,1787 / 0,1781 | 0,1815 / 0,1857 | +0,003 / +0,008 |
| `huelle_H` (innen minus aussen) | 0,6147 / 0,6138 | 0,5401 / 0,5332 | -0,075 / -0,081 |

**Ohne Knopf spielt das Netz weiterhin in der Huelle** -- 0,72 statt 0,79 bei praktisch
unveraendertem Aussenanteil. Es faellt nicht in formloses Spiel zurueck. Der eingelernte Prior
traegt also den groesseren Teil der Form; der Knopf legt rund 7 Punkte Fuellung drauf.

**Vorbehalt, vorher angemeldet und hier wiederholt:** die Formzahlen sind gegen das DREIECK
(Gesamtkosten 56) normiert (`arena_column_probe.py:150`), waehrend die Spec
`envelope_hull_form 2` faehrt (22 Zellen, Gesamtkosten 62). Beide Arme sind identisch gemessen,
der VERGLEICH ist also sauber; das absolute Niveau bezieht sich aufs Dreieck.

#### Was der Knopf statt der Form tut: er baut SPALTEN

| Kennzahl je Seite | hull_on (1280 / 1281) | hull_off (1280 / 1281) | Differenz |
| --- | --- | --- | --- |
| **volle Spalten** | **1,1425 / 1,1450** | **0,7650 / 0,7250** | **-0,378 / -0,420** |
| Spalten >= 4 | 2,4225 / 2,4100 | 2,2200 / 2,2500 | -0,203 / -0,160 |
| lange Reihen vollendet | 3,1600 / 3,1375 | 2,9525 / 2,9800 | -0,208 / -0,158 |
| eigene Punkte | 60,06 / 58,88 | 56,26 / 54,84 | **-3,80 / -4,05** |
| **Strafleiste** | 8,1225 / 8,2100 | 6,5125 / 6,1425 | **-1,61 / -2,07** |
| Margin | +3,80 / +4,05 | -3,80 / -4,05 | |

**Der Knopf ist rund 0,4 volle Spalten je Partie wert** -- die Zielgroesse der ganzen Kampagne.
Und er kauft sie sichtbar: ohne ihn ist die STRAFLEISTE niedriger (6,5 statt 8,1). Der Arm mit
Knopf nimmt also mehr Strafpunkte in Kauf, um Spalten zu schliessen, und zahlt unterm Strich
trotzdem 4 Punkte mehr. Das ist derselbe Tausch, den
`project_search_depth_column_tradeoff` an der Suchtiefe beschreibt, hier am Huellen-Term.

#### Verdikt nach der VORAB festgelegten Tabelle (par.14)

Form haelt (weitgehend), Staerke faellt -- das ist die Zeile **"Der Knopf tut etwas anderes als
die FORM: er bleibt, und was er tut, ist offen."** Dieser Lauf beantwortet das Offene gleich
mit: **er baut Spalten.**

**NUTZER-ENTSCHEID 2026-09-23: *"dann bleibt der knopf an."*** Damit ist die Frage aus par.14
geschlossen: das Geruest kann NICHT weg. `envelope_search_c 1,0` bleibt Rezeptbestandteil in
Champion-Spec und Erzeugungs-Spec.

**Was damit NICHT entschieden ist:** der geteilte Sockel aus par.14b. Er war als
Vielfalts-Massnahme gedacht, nicht als Abschaffung des Knopfs, und sein Preis ist jetzt
beziffert statt vermutet -- siehe dort.

### par.14d NUTZER-ENTSCHEID 2026-09-25: der Sockel bleibt ganz, ein SCHWARM laeuft ohne Knopf

Auf die Vorlage beim Champion-Wechsel v31 -> v32 (der Preis aus par.14c, dazu die Frage, ob die
huellenfreie Haelfte Policy-Traeger wird): *"fuer 1 machst 4000 schwarm spiele ohne
huellenknopf. welche von den 2 x 4000 wir nehmen koennen wir uns noch ueberlegen"*, praezisiert
*"nur haben wir 8000 spiele im schwarm, einmal mit ausflug, einmal mit strang"*.

**Damit ersetzt:** der geteilte Sockel aus par.14b (1.350 an / 2.650 aus).

| Klasse | Partien | Huellenknopf | Policy-Traeger |
| --- | --- | --- | --- |
| Sockel | 4.000 | **an** (unveraendert) | ja |
| Schwarm, eine der beiden Klassen | 4.000 | **aus** | nein (value-only) |
| Schwarm, die andere | 4.000 | an | nein |

**Was das an par.14b aendert:**

* **Die Policy imitiert kein huellenfreies Spiel.** Der Traegerkanal (580 Dateien in v32) bleibt
  zu 100 Prozent huellen-an. Der Preis aus par.14c (462:338, 0,4 volle Spalten) faellt damit
  nicht auf den Kanal, der die Form nachahmt.
* **Die Vielfalt geht an den Kanal, auf den die Hypothese in par.14a(a) urspruenglich zielte**,
  die Zustandsabdeckung des Value-Kopfs. Grundmenge Fensterdateien, Einheit Dateien zu je 10
  Partien: **hoechstens 400 von 2.947 = 13,6 Prozent**, und das nur, wenn die GANZE Klasse ins
  Fenster geht und das v33-Fenster die v32-Groesse behaelt. Beides ist UNGEPRUEFT -- wie viele
  Dateien einer neuen Value-Klasse ins Fenster kommen, legt erst der Zuschnitt fest.
* **Tor 2a bleibt unberuehrt**: es misst den Sockel, und der ist wie bisher huellen-an. Die
  Grundmengen-Frage aus par.14b Punkt 2 entfaellt.
* **Trennbarkeit ist geschenkt**: die Klasse hat ohnehin eigene Endung und eigenen Lauf. Neu ist
  nur eine zweite Spec-Datei fuer diese eine Klasse, in der `envelope_search_c` auf 0,0 steht.

**ENTSCHIEDEN 2026-09-25: `value-tempc` (Schwarm a) laeuft ohne Huellenknopf,
`value-excursion` (Schwarm b) bleibt huellen-an.** Koordinator-Empfehlung auf Nutzer-Frage
(*"das war die frage an deine einschaetzung"*), Nutzer: *"ja, trag es ein"*.

**Begruendung: die Rollen, fuer die die beiden Klassen gebaut sind** (`PREREG_v25_window.md`,
Zusammensetzung der Value-Masse): der Ausflug liefert "saubere Ziele aus abweichenden
Stellungen" -- er weicht einmal ab und spielt danach argmax zu Ende, sein Ziel ist also der Wert
der Stellung unter dem Spiel des Champions. Der temperierte Schwarm liefert "breite Abdeckung,
verzerrte Ziele", mit aktionsabhaengiger Temperatur (Modus 2, T 0,2-0,8, berichtigt in par.14e) im ganzen Pfad. Ohne Knopf spielt dasselbe Netz messbar
anders (par.14c: 0,4 volle Spalten und 4 Punkte je Partie weniger). Im Ausflug wuerde das Ziel
damit zum Wert unter einem spaltenaermeren Spiel -- eine systematische Verzerrung in genau der
Groesse, auf die die Kampagne zielt, und in der EINZIGEN Klasse mit unverzerrten Zielen. Im
temperierten Schwarm sind die Ziele ohnehin verzerrt; dort kostet der Schnitt am wenigsten.

**Der Gegenpunkt, ausdruecklich festgehalten:** der Vielfaltsgewinn faellt im temperierten
Schwarm vermutlich KLEINER aus, weil die Verschiebung durch den Knopf in der Temperatur
teilweise untergeht. UNGEMESSEN. (Die Annahme, die Temperatur "verwische" stark, ist in par.14e
berichtigt: Modus 2, T 0,2-0,8, schaerfer als die Besuchsverteilung.)

**Abnahme, daran geknuepft:** die Vielfaltssonde (`tools/probes/corpus_state_diversity_probe.py`)
auf dem huellenfreien temperierten Schwarm von v33 gegen den temperierten Schwarm von G-1 (die
v32-Erzeugung, huellen-an). **Vorbehalt:** die beiden unterscheiden sich AUCH im Generator
(`v32-b01` gegen `v31-b01`), der Vergleich ist also nicht rein einfaktoriell. **Zeigt die Sonde
praktisch keinen Unterschied, war der temperierte Schwarm der falsche Ort** -- dann steht fuer
v34 die Frage, den Ausflug trotz Zielverzerrung zu nehmen oder die Idee fallen zu lassen.
**Noch zu klaeren beim Anlegen der Abnahme:** das Werkzeug nimmt zwei VERZEICHNISSE
(`<dir_a> <dir_b>`), die Korpora liegen aber nach Klasse benannt flach in `data/`.

**Fuer die Erzeugung heisst das:** eine zweite Spec-Datei, identisch mit der Erzeugungs-Spec bis
auf `envelope_search_c: 0.0`, NUR am Aufruf von Schwarm a; Sockel und Schwarm b behalten die
bisherige. Das Lauf-Manifest haelt die Spec seit 2026-09-25 mit Inhalt und sha256 fest
(`selfplay_manifest.py` `spec_file`), die Klassen sind also auch hinterher auseinanderzuhalten.

### par.14e ERGEBNIS der Vielfaltssonde (gefahren 2026-09-26)

`tools/probes/corpus_state_diversity_probe.py` auf `v32-b01-value-tempc-nohull` (v33-Erzeugung,
ohne Knopf) gegen `v31-b01-value-tempc` (v32-Erzeugung, mit Knopf), je 4.000 Partien, Einheit
verschiedene (Runde, Brettmaske)-Zustaende: **100.894 gegen 99.775 = +1,1 Prozent**; verschiedene
Endbretter 96,7 gegen 95,9 Prozent von je 8.000 Seiten. Artefakt
`evaluations/artifacts/diversity_v32-b01-tempc-nohull_vs_v31-b01-tempc.json`, 4.482,8 s.

**Lesart nach par.14d: praktisch kein Unterschied.**

**BERICHTIGUNG 2026-09-26 (am Code geprueft):** "Temperatur 2" in par.14d und hier war eine
Fehllesung. `--action-temp 2` ist der MODUS 2 der aktionsabhaengigen Temperatur, nicht T = 2:
`self_play.rs:467-496` `action_temp_smooth`, T logarithmisch von 0,2 bei 2 Aktionen bis 0,8 bei
72 Aktionen, gekappt, Gewichte `visits^(1/T)`. Alle T liegen unter 1, die Zugwahl ist also
SCHAERFER als die rohe Besuchsverteilung, nur weicher als argmax, und haengt allein an der
Aktionszahl der Entscheidung, nicht an der Runde. Die Erklaerung "die Temperatur verwischt den
Knopf" ist damit nicht getragen; warum der Knopf hier kaum Vielfalt bringt, ist OFFEN. Eine
naheliegende Herleitung (ungeprueft): der Knopf verschiebt vor allem, WELCHE Seite gebaut wird
(Huellenwahl, `PREREG_tie_mirror.md`), und die Brettmasken-Vielfalt misst nicht die Seite,
sondern die Zahl verschiedener Belegungen. Der Vorbehalt (verschiedene Generatoren) koennte einen Knopf-Effekt nur dann
verdecken, wenn der Generatorwechsel die Vielfalt gleichzeitig in die Gegenrichtung verschoben hat;
UNGEPRUEFT, eine Kontrolle mit dem reinen Generatorwechsel (v30 -> v31, beide mit Knopf) ist nicht
gefahren.

**Offen fuer v34 (Nutzer-Entscheid):** ob Schwarm a wieder mit Knopf laeuft. Die Frage aus
par.14a(a), ob huellenfreies Spiel dem Value-Kopf Abdeckung bringt, ist an diesem Ort mit
"kaum" beantwortet; der andere Ort (Ausflug) ist in par.14d aus einem Grund der Ziel-Verzerrung
ausgeschlossen worden.

## par.15 Entity-Linie, Netz g4-b19 (2026-12-26): die halbe Huelle schlaegt die volle

`envelope_search_c` 0,5 gegen 1,0 am selben Netz: +3,72 Punkte je Partie, z +5,64, 464 : 336 (800 Partien, zwei Netze). Volle Spalten
bleiben gleich, die Strafleiste faellt um rund einen Punkt. **Damit gilt der Satz aus par.14c ("das Geruest kann NICHT weg", 1,0 als
Rezeptbestandteil) fuer die v-Linie, nicht fuer die Entity-Linie ab g4.** Zahlen, Grenzen und der offene Test mit 0:
`PREREG_entity_g4_experiment_plan.md` par.12m.

**Folgetest 0 gegen 0,5 am selben Netz (2026-12-26):** +1,66 Punkte je Partie zugunsten 0, z +2,83, 422 : 378 (800 Partien, zwei Netze),
knapp, Entscheid beim Nutzer; volle Spalten 1,26 gegen 1,39 je Brett. Voller Bericht `PREREG_entity_g4_experiment_plan.md` par.12p.

**An g4-b20 bestaetigt (2026-12-27):** 0 gegen 0,5 am selben Netz +2,62 Punkte je Partie, z +4,2, 441 : 359 (800 Partien, zwei Netze); der Champion
spielt ohne Huelle. Bericht ebenda par.12s.
