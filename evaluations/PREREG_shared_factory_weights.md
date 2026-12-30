<!-- STATUS: OFFEN | Frage: Traegt eine Netzform, in der gleichrangige Dinge (vier kleine Fabriken, offene und gezogene Kuppelplatten) dieselben Gewichte benutzen, ohne schwaecher zu spielen? | Beleg: Entwurf, nichts gebaut. Grund ist Ordnung im Aufbau (Nutzer 2026-12-30), Massstab darum "kein Rueckschritt" (par.6). Stufe 1 aendert nur das Netz (par.3), Stufe 2 die Stapelwahl samt Zugnummern (par.8). -->
<!-- OFFEN: Nutzer-Freigabe fuer Bau und Training g4-b25 (par.5); Bau samt Pflichttests (par.4); Arenen und Verdikt (par.6); Nutzer-Entscheid offen, ob Stufe 2 vor der g5-Erzeugung kommt (par.8) -->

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

- **Unveraendert:** Eingangsvektor, Zugnummern, Korpus, Cache, Ziele, Wertkoepfe, Zell-Trunk. Der Ein-/Ausgabevertrag der Engine bleibt.
- **Groesse (gerechnet, nicht gebaut):** 91.121 Gewichte weniger von rund 2,54 Mio., also 3,6 Prozent; Rechenschritte je Auswertung bis rund 120.000 MEHR, weil Leser und Zugkoepfe je Ding laufen
  (die gezogenen Platten nur bei offener Stapelwahl). **Der Gewinn ist der Aufbau, nicht Groesse oder Tempo.**
- **Die Breiten 64 und 32 sind Setzungen,** keine Messwerte. Ein Rueckschritt in par.6 waere darum zuerst ein Urteil ueber diese Breiten.
- **Ein Arm fuer beide Sorten:** es ist EINE Idee und ein Umbau. Preis: bei einem Rueckschritt ist nicht zu sehen, welche Sorte schuld ist; dann folgt ein Arm nur mit den Fabriken.
- **Verworfen:** alles als Tokens im Zell-Trunk (mehr Rechenlast, zweite Aenderung im selben Arm); nur den Eingang teilen (die Zugausgaenge blieben ungleich); vorher sortieren
  (macht die Eingabe einheitlich, springt aber bei kleinen Aenderungen und laesst die Gewichte ungeteilt).

## par.4 Bau und Pflichttests

| Ort | Aenderung |
| --- | --- |
| `engine/py/shared_items.py` (neu) | Leser, Umschreiben der Auslage, Zugkoepfe, Einsortieren der 451 Zuege, Warmstart, Vorab-Pruefung; die Platztabelle der Fabriken kommt aus `factory_permutation.py`, nicht als Kopie |
| `engine/py/neural_net.py` | Bauform-Option am Entity-Netz, Marker im Checkpoint (Muster `entity_row_info_marker`), Wiederaufbau aus dem Checkpoint |
| `train.py`, `export_onnx.py` | Option bzw. Bauform durchreichen, Marker in den ONNX-Metadaten |
| `engine/src/shared_items.rs` (neu), `entity_infer.rs` | eigener Rechenkern: Form am Marker erkennen, Leser und Zugkoepfe rechnen; ohne Marker der heutige Weg |
| Werkzeuge mit festem Blick auf `policy_head.2` / `flat_branch.0` | `tools/checkpoint_val_eval.py`, `tools/search_trace_export.py`, `tools/export_actor_critic_onnx.py`: koennen die Form oder lehnen sie mit klarer Meldung ab |

Pflicht vor dem Training:

1. Alle 24 Nummerierungen der Fabriken und alle 6 der Auslage an echten Stellungen, auch mit offener Mondreihenfolge; dazu Tausche gezogener Platten: Wert gleich, Zugempfehlungen genau mitgetauscht
   (bis auf Rechengenauigkeit), schon am untrainierten Netz. Dabei faellt auf, falls ein weiterer Eingang eine Platznummer traegt.
2. Python, ONNX und eigener Rechenkern stimmen ueberein (Selbstpruefung beim Laden wie bei `entity_row_info`).
3. Ohne die Option bitgleich: SHA-256 der Gewichte nach einer Epoche mit festem Seed; alte Netze laden und rechnen wie zuvor.
4. Rust-Tests, beide Ankerpruefungen, zehn Partien des Champions gleich zum Stand davor.
5. Laufzeit je Auswertung im eigenen Rechenkern gegen g4-b20, exklusiv gemessen.

6. Die umgeschriebene Auslage gleicht fuer alle 18 Designs dem Farbmuster, das `pending_stage.rs` fuer dieselbe Platte schreibt.

**Warmstart, teilweise:** Zell-Trunk, Fusion, Wertkoepfe, die 873 uebrigen Eingangsspalten und die 224 uebrigen Zugzeilen kommen unveraendert aus dem Startnetz. Frisch sind Leser und Zugkoepfe
(rund 48.000 Gewichte) und die 96 neuen Eingangsspalten (49.152). Der Rumpf muss Fabriken und Platten also neu sehen lernen: der Start ist deutlich kaelter, als die Zahl der frischen Gewichte
vermuten laesst.

## par.5 Trainingsarm (Vorschlag, Nutzer-Freigabe offen)

- **Arm:** g4-b25s1 und s2, wie g4-b20 (Fenster ohne ST, Linien-Teile, warm von g3-b31sN, 4 Epochen, derselbe Fenster-Cache), einziger Unterschied die Netzform. Ohne `permute_factories`:
  mit fest eingebauter Gleichheit bewirkt das Vertauschen nichts mehr.
- **Folge fuer g4-b24:** der Cache traegt das quadrierte Policy-Ziel. `MOSAIC_POLICY_TARGET_SQUARED` bleibt darum bis zum Ende dieses Arms, auch wenn g4-b24 negativ ausgeht.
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
`shared_items.py`, `shared_items.rs` und die Option ausgebaut.

## par.7 Verhaeltnis zu g4-b24

Beide Arme beantworten Verschiedenes und haengen nicht voneinander ab. g4-b24 fragt, ob gelernte Gleichheit Spielstaerke bringt; das ist fuer diese Prereg ein Hinweis, keine Bedingung.
Die fruehere Fassung dort ("erst sinnvoll, wenn par.5 traegt") ist durch die Nutzer-Anweisung vom 2026-12-30 ueberholt.

## par.8 Stufe 2: Stapelwahl in zwei Schritten (eigene Aenderung, eigener Entscheid)

Entwurf aus `PREREG_entity_input_sight_gaps.md` par.7c: erst die gezogene Platte ueber ihr Design (18 Zuege), dann der Slot (9 Zuege). Damit entfallen der Deckel von vier Platten und der Rang.

- **Passt zu Stufe 1:** Leser und Zugkopf bleiben; die Plattenwahl wird ein Ausgang je Platte, danach steht die gewaehlte Platte schon heute im Zwischenstufen-Block.
- **Warum getrennt:** Stufe 2 aendert Zugfolge, Partiedaten und Suche. Der heutige Korpus kennt die neuen Zuege nicht, sie braucht also eine neue Erzeugung, einen Versionssprung und ein Tor fuer alte Netze.
- **Zeitpunkt:** entweder VOR der g5-Erzeugung oder erst mit g6. Der g5-Plan (par.6) stellt sie bisher zurueck.
- **Offene Kopplung:** erzeugen wuerde weiter der Champion g4-b20, der die neuen Zuege nie gelernt hat. Entweder werden seine 36 Stapelzuege auf die zwei Schritte umgerechnet, oder ein g4-Netz mit den neuen
  Zuegen muss vorher her. Welcher Weg traegt, ist ungeprueft.
- **Groessenordnung des Nutzens:** der Deckel greift in rund 0,16 Prozent der Drafting-Entscheide (Ueberschlag dort, ueber zwei Korpora). Auch hier ist der Grund die Ordnung.
- **Empfehlung:** Stufe 1 jetzt, Stufe 2 mit g6. So haengt g5 nicht an einem Umbau von Suche und Partiedaten.
