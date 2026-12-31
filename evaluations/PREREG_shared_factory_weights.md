<!-- STATUS: OFFEN | Frage: Traegt eine Netzform, in der Fabriken und Kuppelplatten eigene Tokens neben den Zellen sind und gleichrangige Dinge dieselben Gewichte benutzen, ohne schwaecher zu spielen? | Beleg: Bau und Training als g4-b25 vom Nutzer freigegeben, Tokens im selben Schritt (par.9). Grund ist Ordnung im Aufbau, Massstab darum "kein Rueckschritt" (par.6). Arena: kein Rueckschritt nachgewiesen, +0,25, z 0,3, 800 Partien (par.6b); Fabriknummer und Reihenfolge der Auslage sind dem neuen Netz nachweislich egal. Uebernommen als Grundform (Nutzer 2026-12-31). Folgearm g4-b26 im Bau: Musterreihen, grosse Fabrik, Wertungsplatten, 13 gezogene Platten (par.10). -->
<!-- OFFEN: g4-b26 samt 13 gezogenen Platten und neuem Cache (par.10, par.8a); nach g4-b26 `permute_factories` und das quadrierte Ziel ausbauen (par.7) -->

# Vorregistrierung: gemeinsame Gewichte fuer Fabriken und Kuppelplatten

## par.1 Anlass

Nutzer 2026-12-30: *"geht nicht immer darum ob es schneller oder besser spielt. ich will ebenfalls eine saubere nachvollziehbare aufbau der architektur"*, danach *"bereite die prereg
für gemeinsame fabrik-gewichte vor"*. Regel dazu: `CLAUDE.md`, "Saubere Architektur ist ein eigener Grund".

Welche Nummer eine kleine Fabrik hat, bedeutet im Spiel nichts. Heute hat jede Fabrik eigene Eingangs- und eigene Zuggewichte; die Gleichheit muesste das Netz aus Beispielen lernen
und hat es nicht (`PREREG_factory_permutation_augmentation.md` par.4a, 500 Stellungen, Champion g4-b20s2: in 32 Prozent wechselt beim Umnummerieren mindestens einmal der beste Zug, der
Wert schwankt im Mittel um 5,2 Prozentpunkte). Das Vertauschen im Training (g4-b24) UEBT die Gleichheit; diese Bauform stellt sie her.

Nutzer am selben Tag zum Entwurf: *"ich denk wir wollten die eingänge sowieso anpassen für die kuppelplatten."* Vorgemerkt war die Stapelwahl in zwei Schritten
(`PREREG_entity_input_sight_gaps.md` par.7c, "WIEDERVORLAGE g5"). Beim Nachlesen fiel auf, dass die offene Auslage denselben Mangel hat wie die Fabriken (par.2).

## par.2 Was heute im Netz steht (am Code und am Checkpoint g4-b20s2 gelesen, 2026-12-30)

| Ding | Eingang | Zuege | Bedeutet die Nummer etwas? |
| --- | --- | --- | --- |
| 4 kleine Fabriken | je 28 Werte: Sonnenseite und Chip 12, Mondstapel 15, offene Mondreihenfolge 1 | je 41: 5 Farben x 8 Ziele, 1 Bonuschip | nein |
| 3 offene Kuppelplatten | je 10 Werte: 4 Felder x (belegt, Farbe als EINE Zahl k/5), dazu Spezial / Wild | je 9 Slots (328-354) | nein; die Auslage ist eine Liste, beim Nehmen ruecken die anderen nach (`game.rs`, `dome_display.remove`) |
| bis zu 4 gezogene Stapelplatten nach dem Aufhoeren | je 28 Werte: 4 Felder x 7 (5 Farben, Wild, Spezial) | je 9 Slots (355-390) | nein, Rang nach `tile_id`; ab der fuenften Platte fallen die Zuege zusammen |

Jede Nummer hat heute eigene Spalten in `flat_branch.0` (512 x 1.127) und eigene Zeilen in `policy_head.2` (451 x 256). Zusammen sind das 254 der 1.127 Eingangswerte und 227 der
451 Zuege.

Dieselbe Kuppelplatte steht ausserdem je nach Ort anders im Eingang: in der Auslage mit einer Zahl je Farbe, in der Zwischenstufe mit einem Platz je Farbe, beim Stapelwissen als Design-Maske. Eine
Zahl je Farbe behauptet eine Reihenfolge der Farben, die es nicht gibt.

Grosse Fabrik, Mondzuege und die neun Slots des Bretts haben eine eigene Bedeutung und bleiben, wie sie sind.

## par.3 Bauform, Stufe 1 (nur das Netz)

1. **Leser je Sorte** (ein Satz Gewichte je Sorte): Fabrik 28 -> 64 -> 32, Kuppelplatte 28 -> 64 -> 32, je mit ReLU.
2. **Eine Schreibweise je Platte:** die 10 Auslage-Werte werden im Netz in dieselben 28 Werte umgeschrieben, die die Zwischenstufe schon benutzt (feste Rechnung ohne Gewichte, wie bei
   `entity_row_info`). Offene und gezogene Platten laufen dann durch DENSELBEN Leser.
3. **Eingang:** drei Summen (Fabriken, offene Platten, gezogene Platten) ersetzen die 254 Einzelwerte. Eine Summe haengt nicht von der Reihenfolge ab. `flat_branch.0` liest dann
   873 + 3 x 32 = 969 Werte.
4. **Zugkopf je Sorte:** die 256 Merkmale des Policy-Kopfs plus der Merkmalsvektor DIESES Dings -> 64 -> 41 Zuege (Fabrik) bzw. 9 Slots (Platte). Die uebrigen 224 Zuege behalten ihre
   eigenen Zeilen.

Daraus folgt fuer jede Stellung, ohne Lernen: umnummerierte Fabriken oder Platten ergeben denselben Wert und dieselben, nur mitgetauschten Zugempfehlungen (HERLEITUNG; in par.4 als Test verlangt).

- **Unveraendert:** Eingangsvektor, Zugnummern, Korpus, Cache, Ziele, Wertkoepfe, Zell-Trunk. Der Ein-/Ausgabevertrag der Engine bleibt. Der Zell-Trunk liest seit par.9 zusaetzlich die Dinge.
- **Groesse (gerechnet):** 90.993 Gewichte weniger von rund 2,54 Mio., also 3,6 Prozent, und rund 27.000 Rechenschritte weniger je Auswertung; der Beitrag der Stellung im Zugkopf
  wird dafuer einmal gerechnet und zu jedem Ding addiert. **Der Gewinn ist der Aufbau, nicht Groesse oder Tempo.**
- **Die Breiten 64 und 32 sind Setzungen,** keine Messwerte. Ein Rueckschritt in par.6 waere darum zuerst ein Urteil ueber diese Breiten.
- **Ein Arm fuer beide Sorten:** es ist EINE Idee und ein Umbau. Preis: bei einem Rueckschritt ist nicht zu sehen, welche Sorte schuld ist; dann folgt ein Arm nur mit den Fabriken.
- **Tokens im Zell-Trunk:** im ersten Entwurf verworfen, seit dem Nutzer-Entscheid Teil von g4-b25 (par.9).
- **Verworfen:** nur den Eingang teilen (die Zugausgaenge blieben ungleich); vorher sortieren
  (macht die Eingabe einheitlich, springt aber bei kleinen Aenderungen und laesst die Gewichte ungeteilt).

## par.4 Bau und Pflichttests

| Ort | Aenderung |
| --- | --- |
| `engine/py/shared_items.py` (neu) | Leser, Umschreiben der Auslage, Zugkoepfe, Einsortieren der 451 Zuege, Warmstart, Vorab-Pruefung; die Platztabelle der Fabriken kommt aus `factory_permutation.py`, nicht als Kopie |
| `engine/py/neural_net.py` | Bauform-Option am Entity-Netz, Marker im Checkpoint (Muster `entity_row_info_marker`), Wiederaufbau aus dem Checkpoint |
| `train.py`, `export_onnx.py` | Option bzw. Bauform durchreichen, Marker in den ONNX-Metadaten |
| `engine/src/entity_infer/shared_items.rs` (neu), `entity_infer.rs` | eigener Rechenkern: Form am Marker erkennen, Leser und Zugkoepfe rechnen; ohne Marker der heutige Weg |
| Werkzeuge mit festem Blick auf `policy_head.2` / `flat_branch.0` | `tools/checkpoint_val_eval.py`, `tools/search_trace_export.py`, `tools/export_actor_critic_onnx.py`: koennen die Form oder lehnen sie mit klarer Meldung ab |

Pflicht vor dem Training:

1. Alle 24 Nummerierungen der Fabriken und alle 6 der Auslage an echten Stellungen, auch mit offener Mondreihenfolge; dazu Tausche gezogener Platten: Wert gleich, Zugempfehlungen genau mitgetauscht
   (bis auf Rechengenauigkeit), schon am untrainierten Netz. Dabei faellt auf, falls ein weiterer Eingang eine Platznummer traegt.
2. Python, ONNX und eigener Rechenkern stimmen ueberein (Selbstpruefung beim Laden wie bei `entity_row_info`).
3. Ohne die Option bitgleich: SHA-256 der Gewichte nach einer Epoche mit festem Seed; alte Netze laden und rechnen wie zuvor.
4. Rust-Tests, beide Ankerpruefungen, zehn Partien des Champions gleich zum Stand davor.
5. Laufzeit je Auswertung im eigenen Rechenkern gegen g4-b20, exklusiv gemessen.

6. Die umgeschriebene Auslage gleicht fuer alle 18 Designs dem Farbmuster, das `pending_stage.rs` fuer dieselbe Platte schreibt.

**Warmstart, teilweise:** Zell-Trunk, Fusion, Wertkoepfe, die 873 uebrigen Eingangsspalten und die 224 uebrigen Zugzeilen kommen unveraendert aus dem Startnetz. Frisch sind Leser, Zugkoepfe und die neuen
Eingangsspalten (Zahlen in par.9). Der Rumpf muss Fabriken und Platten also neu sehen lernen, und elf neue Tokens stoeren am Anfang auch die Zellen: der Start ist deutlich kaelter, als die Zahl der
frischen Gewichte vermuten laesst.

**Alle Pflichttests bestanden (2026-12-30):**

| Nr. | Ergebnis |
| --- | --- |
| 1, 6 | `tools/tests/test_shared_items.py`, 9 Tests gruen: alle 24 und 6 Nummerierungen, alle 18 Designs, leere Plaetze unsichtbar |
| 2 | eigener Rechenkern gegen tract an 400 echten Stellungen: Policy hoechstens 1,1e-6 Abweichung; Python gegen onnxruntime 2,4e-7 |
| 3 | eine Epoche, Seed 7, ohne Option: SHA-256 der Gewichte vorher und nachher `9c3e8723ccf31ef2`, mit Option anders |
| 4 | Rust 585 gruen, 6 ausgelassen; zehn Champion-Partien gleich; Konservierung `hv1_anchor_seg2` GRUEN (1.763 Schritte); Drift gegen `hv1_engine2` ROT allein durch das ausgebaute Record-Feld `moon_order_target`, ohne dieses Feld GRUEN (1.755 Schritte) |
| 5 | ein Thread, je Auswertung: Stapel zu 8 Stellungen 6.173 und 6.149 statt 7.331 und 6.902 je Sekunde, also 12 bis 19 Prozent mehr Zeit (gerechnet waren 14). Einzeln 4.885 und 4.857 statt 5.605 und 4.072, zu unruhig fuer eine Aussage. Netze: die beiden Ein-Epochen-Netze aus Nr. 3 |

Wheel-SHA-256 `84335df38c059c19`. Beim Test fiel auf, dass `renumber` in `factory_permutation_probe.py` die Fabrik einer offenen Mondreihenfolge im Record-Feld `pending_stage` stehen liess; behoben.

## par.5 Trainingsarm

Freigegeben, Nutzer 2026-12-30: *"Ja, bauen und trainieren"* (Stufe 1, g4-b25, zwei Seeds).

- **Arm:** g4-b25s1 und s2, wie g4-b20 (Fenster ohne ST, Linien-Teile, warm von g3-b31sN, 4 Epochen, derselbe Fenster-Cache), einziger Unterschied die Netzform. Ohne `permute_factories`:
  mit fest eingebauter Gleichheit bewirkt das Vertauschen nichts mehr.
- **Folge fuer g4-b24:** der Cache traegt das quadrierte Policy-Ziel. `MOSAIC_POLICY_TARGET_SQUARED` bleibt darum bis zum Ende dieses Arms und des Folgearms (par.10), auch wenn g4-b24 negativ ausgeht.
- **Warum im g4-Fenster:** Korpus, Cache und zwei Vergleichsnetze liegen vor, und das Ergebnis steht vor dem g5-Training. Alternative: als eigene g5-Zelle gegen g5-b01; dann lernt der Arm auf dem
  ungeschaerften Ziel, kommt aber erst nach der g5-Erzeugung, und g5 selbst traegt noch die alte Form.
- **Bekannte Schieflage:** g4-b20 startet vollstaendig warm, g4-b25 nur teilweise. Bei gleich vielen Epochen geht das zu Lasten der neuen Form. Ein Rueckschritt mit in der letzten Epoche noch klar
  fallendem Val-Policy-Verlust heisst "zu kurz trainiert", nicht "Form schlechter"; ueber laengeres Training entscheidet dann der Nutzer.
- **Kosten:** g4-b20 brauchte 14.857 / 13.203 s je Seed (GEBREMST), zwei Arenen zu rund 1 bis 1,2 h. Dazu der Bau.

## par.6 Messung und Leseregel (vor dem Start festgelegt)

Arena g4-b25sN gegen g4-b20sN, 200 Paare je Seed, Block 5, feste Laenge, @400, beide Seiten in derselben Suchform. Es entscheidet die Margin je Partie, gepoolt ueber 80 Bloecke.

| Ergebnis | Folge |
| --- | --- |
| z <= -2 | Rueckschritt: nicht uebernehmen; vorher die Schieflage aus par.5 pruefen |
| -2 < z < 2 | kein Rueckschritt nachgewiesen: Vorschlag Uebernahme als Grundform wegen des Aufbaus, Nutzer-Entscheid |
| z >= 2 | Uebernahme als Grundform, zusaetzlich ein Hinweis auf Staerke |

- **Was diese Arena nicht sieht:** der Standardfehler der Margin lag in einer Arena gleichen Umfangs bei 0,57 Punkten je Partie (t182 / t183, 800 Partien, 80 Bloecke). Ein Rueckschritt bis rund 1,1 Punkte
  kann also unentdeckt bleiben. Im mittleren Fall wird die untere Grenze des 95-%-Intervalls mitberichtet.
- **Dazu berichtet:** Val-Verluste gegen g4-b20 (gleicher Val-Cache), die sechs Standard-Kennzahlen, die Sonde `factory_permutation_probe.py` am neuen Netz (erwartet: Abstand null) und dieselbe Frage fuer die Auslage am ALTEN Netz (bisher ungemessen), Laufzeit je Partie.

**Bei Uebernahme** wird g5 in dieser Form trainiert (warm aus g4-b25; das Netz fuer die g5-Erzeugung bleibt davon unberuehrt), und `--permute-factories` wird ausgebaut. **Bei Ablehnung** werden
`shared_items.py`, `entity_infer/shared_items.rs` und die Option ausgebaut.

### par.6a Zwischenstand Seed 1 (2026-12-31, KEIN Verdikt)

t188, Arena-Seed 20261532, 400 Partien, 40 Bloecke, 14 Threads, GEBREMST (Training Seed 2 auf der Karte): g4-b25s1 gegen g4-b20s1 **207:193**, Margin **+0,33** Punkte je Partie, SE 1,13, z +0,3. Kennzahlen b25 / b20:
eigene Punkte 72,53 / 72,19; Strafleiste 8,15 / 7,84; volle Spalten 1,37 / 1,23, >= 4 2,44 / 2,37, >= 3 3,46 / 3,47; volle Reihen 0,217 / 0,245, Fuellung 19,03 / 18,90, lange Reihen vollendet 3,04 / 2,98;
Wertungsplatten +0,13 (z 0,3), davon Aeussere Felder +0,45 (z 3,0; eine von acht Platten, ohne Korrektur fuer die Zahl der Vergleiche). Saldo je Runde b25 minus b20: Runde 1 -0,28, Runde 4 -1,06, Runde 5 +1,17.
Policy-Verlust auf dem Val-Cache in Epoche 4: 1,0773 gegen 1,0840. Laufzeit 3.931 s Wanduhr (9,8 s je Partie), 17.553 CPU-s.

### par.6b ERGEBNIS ueber beide Seeds (2026-12-31): kein Rueckschritt nachgewiesen

Grundmenge 800 Partien (je Seed 200 Paare, 40 Bloecke), Einheit Punkte je Partie, g4-b25sN minus g4-b20sN, beide Seiten ohne ST.

| | Siege b25 : b20 | Margin | SE (Block) | z |
| --- | --- | --- | --- | --- |
| t188, Seed 1 | 207 : 193 | +0,33 | 1,13 | +0,3 |
| t189, Seed 2 (Arena-Seed 20261533) | 201 : 199 | +0,17 | 0,95 | +0,2 |
| gepoolt, 80 Bloecke | **408 : 392** | **+0,25** | 0,74 | **+0,3** |

**Nach der Leseregel (par.6, mittlere Zeile): Vorschlag Uebernahme als Grundform wegen des Aufbaus, Nutzer-Entscheid.** Das 95-%-Intervall reicht von rund -1,2 bis +1,7: ein Rueckschritt bis etwa 1,2 Punkte je
Partie ist nicht ausgeschlossen, ein Gewinn nicht nachgewiesen.

**Entscheid Nutzer 2026-12-31:** *"Ja übernimmt b25 und fang mit dem Bau von b26 an"*. g4-b25 ist Grundform.

- **Kennzahlen Seed 2, b25 / b20** (Seed 1 in par.6a): eigene Punkte 72,90 / 72,73; Strafleiste 7,94 / 7,53; volle Spalten 1,33 / 1,35, >= 4 2,42 / 2,36, >= 3 3,41 / 3,46; volle Reihen 0,280 / 0,215, Fuellung 18,99 / 18,99,
  lange Reihen vollendet 3,07 / 3,11.
- **Gepoolt:** Strafleiste +0,36 Punkte je Partie mehr als b20 (z 1,2; in beiden Seeds gleiche Richtung, nicht gesichert). Wertungsplatten -0,25 (z -0,9), einzeln Aeussere Felder +0,26 (z 2,4), Vertikale Reihen -0,64
  (z -1,7), die uebrigen sechs unter |z| 1,4; bei acht Vergleichen kein Befund.
- **Val-Verluste, Epoche 4, gleicher Val-Cache, Seed 1 / Seed 2:** Policy 1,0773 / 1,0740 gegen 1,0840 / 1,0826 (besser in beiden Seeds); Wert 4,1196 / 4,1367 gegen 4,1230 / 4,1222 und Brier 0,1749 / 0,1770 gegen
  0,1752 / 0,1753 (Seed 1 gleich, Seed 2 schlechter).
- **Sonden** (Mittel ueber beide Seeds; `value_range` = Spannweite des Werts ueber die Vertauschungen):

| Vertauscht wird | Netz | Stellungen | Spannweite Wert | bester Zug wechselt |
| --- | --- | --- | --- | --- |
| Nummer der kleinen Fabriken | g4-b20 | 500 | 0,052 | 32 % |
| Nummer der kleinen Fabriken | g4-b25 | 500 | 0,0000004 | 0,8 % (4 Stellungen) |
| Reihenfolge der Kuppel-Auslage | g4-b20 | 400 | 0,027 | 16 % |
| Reihenfolge der Kuppel-Auslage | g4-b25 | 400 | 0,0000003 | 0 % |

  Die Bauform haelt also, was sie soll. In den 4 Stellungen weichen auch die Zugwahrscheinlichkeiten nur in der Groessenordnung 1e-7 ab; vermutlich liegen dort zwei Zuege praktisch gleichauf (HERLEITUNG, nicht
  einzeln nachgesehen). Artefakte: `factory_permutation_probe_g4-b25.json`, `display_order_probe_g4-b25.json`, `display_order_probe_g4-b20.json`.
- **Laufzeit t189:** 2.814 s Wanduhr (7,0 s je Partie), 13.107 CPU-s, 14 Threads, Karte frei.

## par.7 Verhaeltnis zu g4-b24

Beide Arme beantworten Verschiedenes und haengen nicht voneinander ab. g4-b24 fragt, ob gelernte Gleichheit Spielstaerke bringt; das ist fuer diese Prereg ein Hinweis, keine Bedingung.
Die fruehere Fassung dort ("erst sinnvoll, wenn par.5 traegt") ist durch die Nutzer-Anweisung vom 2026-12-30 ueberholt.

**Ergebnis g4-b24 (2026-12-30):** kein Gewinn (Margin -0,12, z -0,2, `PREREG_factory_permutation_augmentation.md` par.5c). `permute_factories` und `MOSAIC_POLICY_TARGET_SQUARED` werden ausgebaut, sobald die Trainings
von g4-b25 und g4-b26 durch sind; b25 und b26 lesen dasselbe Rezept.

## par.8 Stufe 2: Stapelwahl in zwei Schritten (UEBERHOLT, abgeloest durch par.8a)

Entwurf aus `PREREG_entity_input_sight_gaps.md` par.7c: erst die gezogene Platte ueber ihr Design (18 Zuege), dann der Slot (9 Zuege). Damit entfallen der Deckel von vier Platten und der Rang.

- **Passt zu Stufe 1:** Leser und Zugkopf bleiben; die Plattenwahl wird ein Ausgang je Platte, danach steht die gewaehlte Platte schon heute im Zwischenstufen-Block.
- **Warum getrennt:** Stufe 2 aendert Zugfolge, Partiedaten und Suche. Der heutige Korpus kennt die neuen Zuege nicht, sie braucht also eine neue Erzeugung, einen Versionssprung und ein Tor fuer alte Netze.
- **Zeitpunkt:** entweder VOR der g5-Erzeugung oder erst mit g6. Der g5-Plan (par.6) stellt sie bisher zurueck.
- **Offene Kopplung:** erzeugen wuerde weiter der Champion g4-b20, der die neuen Zuege nie gelernt hat. Entweder werden seine 36 Stapelzuege auf die zwei Schritte umgerechnet, oder ein g4-Netz mit den neuen
  Zuegen muss vorher her. Welcher Weg traegt, ist ungeprueft.
- **Groessenordnung des Nutzens:** der Deckel greift in rund 0,16 Prozent der Drafting-Entscheide (Ueberschlag dort, ueber zwei Korpora). Auch hier ist der Grund die Ordnung.
- **Empfehlung:** Stufe 1 jetzt, Stufe 2 mit g6. So haengt g5 nicht an einem Umbau von Suche und Partiedaten.

### par.8a Statt der zwei Schritte: 13 gezogene Platten (ENTSCHIEDEN 2026-12-30, Nutzer: *"ja für g5 einplanen"*; noch nicht gebaut)

Nutzer: *"macht es dann nicht gleich sinn die 4 gezogenen kuppelplatten auf 13 zu erhöhen (das maximum). 4 war ein handwert"*. Beides geprueft: der Stapel hat in Runde 1 genau 13 Platten (Test in
`game.rs`), und am Deckel steht im Code "Ungeprüfter erster Wert" (`features.rs`, `MAX_PENDING_STACK_TILES`); er sollte die Zugnummern klein halten.

- **Wie oft es zaehlt:** 125 Dateien des g4-Fensters (Zufallsauswahl), 242.021 Records, davon 5.469 mit Stapelwahl: in 285 (5,2 Prozent) stehen mehr als 4 verschiedene Platten zur Wahl, das hoechste gesehene war 12.
  Bezogen auf alle Records sind das 0,12 Prozent. Dort ist heute jede Platte ab der fuenften fuer das Netz dieselbe wie die vierte.
- **Was die neue Bauform daran aendert:** Leser und Zugkopf der Platten gelten fuer jede Anzahl. 13 statt 4 kostet KEIN neues Gewicht, und der Rang hat im Netz keine Bedeutung mehr. Damit entfaellt
  der Grund fuer die zwei Schritte: kein zusaetzlicher Zwischenknoten, keine geaenderte Zugfolge.
- **Alte Partien bleiben brauchbar:** die Records tragen den ungedeckelten Rang (`action_dict.rs`, `pending_index`), gedeckelt wird erst bei der Zugnummer. Es braucht keine neue Erzeugung.
  Nachgesehen an 142 Records mit mehr als 4 Platten (70 Dateien des g4-Fensters, Zufallsauswahl): in allen 142 stehen die gezogenen Platten einzeln mit Design und Farbfeldern im Zustand, die Raenge laufen
  lueckenlos von 0 bis zur letzten Platte, und jeder Zug hat seinen eigenen Zielwert. Das Record-Format bleibt, wie es ist.
- **Wann es vorkommt** (Vermutung des Nutzers: vor allem mit der Wertungsplatte Spezialfelder; 227 Dateien des g4-Fensters, Zufallsauswahl, 2.270 Partien, 9.836 Stapelwahlen, davon 480 mit mehr als
  4 Platten in 379 Partien): mit Spezialfeldern in 19,4 Prozent der Partien (164 von 845), ohne in 15,1 (215 von 1.425); mit Vertikalen Reihen 20,1 gegen 14,6. Viel staerker trennt der Punktestand: bei
  434 der 480 tiefen Wahlen (90 Prozent) steht der Spieler im Moment der Wahl auf 0 Punkten, sonst bei 657 von 9.356 (7 Prozent). Bei 0 Punkten kostet Weiterziehen nichts. Der Stand ist der NACH dem Ziehen.
- **Grenze der Zielwerte:** die Suche, die sie erzeugt hat, lief mit einem Netz, das ab der fuenften Platte nicht unterscheidet (gleicher Netz-Vorschlag). Das gilt auch fuer g5-Partien des Champions g4-b20.
- **Was es braucht:** 81 neue Zugnummern hinten angehaengt (451 bis 466 sind in `features.rs` fuer Chip-Zuege vergeben, beim Bau pruefen), 9 weitere Musterplaetze im Eingang (oder die Muster aus der schon vorhandenen Design-Maske), einen neuen Trainings-Cache, Engine und Wheel (Stufe Y), und
  eine Weiche an der Netzbreite, damit alte Netze beim Deckel 4 bleiben.
- **Warum nicht in g4-b25:** der g4-Cache ist mit 451 Zugnummern gebaut, und g4-b20 kennt die neuen nicht; der Vergleich haette zwei Unterschiede.
- **Bedingung:** g4-b25 ist als Grundform uebernommen; ohne gemeinsame Gewichte braeuchten die 81 Zuege eigene, selten geuebte Gewichte. Dann neu entscheiden.
- **Zeitpunkt: g4-b26** (Nutzer 2026-12-30: *"Ja, in b26 vorziehen"*, vorher g5). Der Cache dafuer wird aus den vorhandenen g4-Partien neu gebaut; ein voller Bau samt Fuegen kostete bei g4-b18
  8.186 s, GEBREMST (`docs/measured_runtimes.md`). g5 uebernimmt die Form.

## par.9 Ausbau: Fabriken und Platten als eigene Bausteine neben den Zellen (ENTSCHIEDEN: gleich in g4-b25)

Nutzer 2026-12-30: *"war sowieso nicht die idee weniger im flachvektor zu haben und mehr in den zellen?"* Ja: der erste Entwurf (`PREREG_entity_attention_architecture.md` par.3.1) sah Tokens fuer Fabriken,
Musterreihen und Platten vor. Gebaut wurden zuerst nur die 36 Zellen, weil Eingaenge und Engine so unveraendert blieben (dort par.4, "Gebaut als").

- **Beleg, dass der Weg traegt:** die Musterreihen auf den Zell-Tokens (g3-b30, ohne Loeser-Eingaben) brachten gepaart +9,97 Punkte Margin je Partie gegen g3-b20 (z 10,5, 80 Bloecke;
  `PREREG_entity_net_tiling.md` par.4i-h-8). Das gilt fuer Musterreihen; auf Fabriken und Platten ist es eine Uebertragung (HERLEITUNG).
- **Bauform (gebaut in Python und Rust):** je Sorte ein Leser 28 -> 64 -> 48 (Breite des Rumpfs). Die 11 Dinge gehen als weitere Tokens durch denselben Rumpf wie die 36 Zellen (47 statt 36), ohne
  Platznummer; ein gelernter Versatz unterscheidet gezogene von offenen Platten. Summen und Zugkoepfe lesen die Dinge NACH dem Rumpf. Eine Platte sieht dann die Zellen, auf die sie passt, bevor ihr
  Zugkopf rechnet. Umnummerieren bleibt folgenlos. Der Flach-Zweig liest 873 + 3 x 48 = 1.017 Werte. Diese Zahlen ersetzen die aus par.3.
- **Gewichte:** 62.241 weniger als g4-b20; frisch sind 52.418 in Lesern und Zugkoepfen und 73.728 neue Eingangsspalten.
- **Leere Plattenplaetze sind ausgeblendet** (Nutzer 2026-12-30: *"ja ausblenden"*): kein Token liest sie, ihre Merkmale nach dem Rumpf sind 0. Eine leere Fabrik bleibt sichtbar, sie sagt etwas ueber
  den Stand der Runde.
- **Kosten:** rund 13 Prozent mehr Rechenschritte je Auswertung (gerechnet aus den Schichtgroessen: 4.1 auf 4.7 Mio.; allein die Aufmerksamkeit waechst auf das 1,7-Fache). Das trifft
  den Prozessor in Arena und Self-Play; was es je Partie kostet, ist zu messen. Der Rechenkern kennt heute fest 36 Tokens und
  muss dafuer umgebaut werden. Warmstart wie par.4, die Rumpf-Gewichte bleiben ladbar.
- **Entscheid, Nutzer 2026-12-30:** *"Ja, ganzer Schritt"*: gleich als g4-b25, gemessen gegen g4-b20 nach par.6. Bei einem Rueckschritt ist die Form aus par.3 (ohne Tokens) der Rueckfall; dass man
  dann nicht sieht, welcher Teil schuld ist, ist in Kauf genommen.

## par.10 Folgearm g4-b26: Musterreihen, grosse Fabrik, Wertungsplatten (geplant, nichts gebaut)

Nutzer 2026-12-30 auf den Vorschlag, als Naechstes Musterreihen, grosse Fabrik und Wertungsplatten aus dem Flachvektor zu nehmen: *"plan das ein für b26"*. Ein groesseres Netz ist NICHT Teil davon
(Nutzer: *"seh ich derzeit keinen nutzen"*).

| Ding | Tokens | Werte heute im Flachvektor (`features.rs`) | Nummer bedeutsam? |
| --- | --- | --- | --- |
| Musterreihe, beide Spieler | 12 | Fuellstand und 5 Farben (Abschnitt 5), Phantom-Anteil (14), mit Chips abschliessbar (Reihen 2 bis 6) | ja: Reihe r fasst r Steine und speist Brettzeile r |
| grosse Fabrik | 1 | 5 Farben Sonnenseite (4), 5 Farben Mondseite (8) | nur eine |
| Wertungsplatte im Spiel | 3 von 8 | Auswahl-Maske (2), Endwertungspunkte je Spieler (6b) | Typ ja, Platz nein |

- **Bauform:** je Sorte ein Leser, Tokens wie in par.9. Reihen bekommen eine gelernte Reihen- und Spielerkennung, Wertungsplatten eine Kennung ihres Typs. Alle genannten Werte verlassen den
  Flachvektor, auch die Endwertungspunkte beider Spieler: sie stehen dann nur noch im Token ihrer Wertungsplatte (Nutzer 2026-12-30: *"wird bei b26 der flachvektor entsprechend gekürzt? damit wir keine
  duplikate haben?"*). Die Reihen-Info auf den Zellen (`entity_row_info`) bleibt, sie ist gemessen und traegt; das ist die eine bewusste Doppelung.
- **Im Flachvektor bleibt:** Runde, Phase, Punktestaende, Beutel und Turm, Stapelwissen, Strafleiste, Chipvorrat, Geometrie je Spieler: Angaben zur ganzen Stellung.
- **Dazu 13 statt 4 gezogene Kuppelplatten** (par.8a; Nutzer: *"Ja, in b26 vorziehen"*): 9 weitere Plaetze, 81 weitere Zugnummern, eigener Fenster-Cache.
- **Kosten (gerechnet):** 63 Tokens ohne die 9 neuen Plaetze, rund 37 Prozent mehr Rechenschritte je Auswertung als g4-b20 (g4-b25: rund 14). Mit ihnen waeren es fest gerechnet 72 Tokens; die neuen
  sind fast immer leer. Der Rechenkern soll leere Plaetze darum auslassen statt nur ausblenden; beim Bau festlegen und die Laufzeit messen. Erst nach der Laufzeitmessung von g4-b25 ist klar, was das je Partie heisst.
- **Beim Bau zu klaeren:** wie das Netz die drei gewaehlten Wertungsplatten aus der Maske holt (acht Tokens mit fast immer fuenf leeren waeren die einfache, teurere Form); ob die Zuege der grossen Fabrik
  und die Mondaktion einen eigenen Zugkopf bekommen. Pflichttest: kein Wert steht zugleich in einem Token und im Flach-Zweig.
- **Zugkopf fuer Fabrik und Reihe zusammen:** ein Steinzug betrifft eine Fabrik UND eine Musterreihe. Mit Reihen als Tokens kann der Zugkopf beide lesen; beim Bau mit einplanen.
- **Nebenfrage, vorab festgelegt** (Nutzer: *"sollte das eine bessere verknüpfung sein um mehr punkte aus den wertungsplatten zu holen"*): Summe der Punkte aus den drei Wertungsplatten je Partie, g4-b26 minus
  g4-b25, je Block gepaart, 80 Bloecke; z >= 2 stuetzt die Vermutung. Dazu je Kriterium beschreibend. Die Uebernahme entscheidet weiter die Margin.
- **Auswertung der 13 Platten, vorab festgelegt:** auf Val-Stellungen mit mehr als 4 verschiedenen gezogenen Platten die Policy-Kreuzentropie gegen das ungedeckelte Suchziel, g4-b26 gegen g4-b25, je Seed,
  Mittel und SE ueber Partien. g4-b25 verteilt die Masse seiner gemeinsamen Zugnummern dabei gleichmaessig auf die Platten, die sie sich teilen. Vor der Messung n nennen; reicht der Val-Satz nicht, ist das
  Ergebnis "nicht aufloesbar". Die Arena kann den Teil allein nicht zeigen (0,12 Prozent der Records), er bleibt als Korrektheits-Aenderung unabhaengig vom Ausgang.
- **Zwei Aenderungen in einem Arm:** bewusst. Die 13 Platten sind so selten, dass ein deutlicher Arena-Unterschied den neuen Tokens zugeschrieben wird (HERLEITUNG). Faellt g4-b26 durch, werden die 13
  Platten auf der Form g4-b25 weitergefuehrt.
- **Bedingung:** g4-b25 ist als Grundform uebernommen (par.6). Faellt g4-b25 durch, wird dieser Arm neu entschieden.
- **Messung:** zwei Seeds, warm von g3-b31sN wie g4-b25, dieselben Partien, neuer Cache mit den zusaetzlichen Zugnummern; Arena gegen g4-b25sN mit der Leseregel aus par.6. Vorgemerkt: t190 / t191, Arena-Seeds 20261534 / 20261535.
- **Folge:** `MOSAIC_POLICY_TARGET_SQUARED` bleibt bis zum Ende von g4-b26 (gleiches Ziel wie g4-b25), der alte Fenster-Cache bis zum Ende von g4-b25.
